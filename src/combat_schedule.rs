//! Fair, bounded combat work and per-NPC melee cadence.
use std::{collections::HashMap, sync::Mutex};

/// Call after sorting candidates by a stable key. Over successive epochs the
/// window covers every candidate instead of permanently favouring the first N.
pub fn rotate_window<T>(items: &mut [T], epoch: u64, limit: usize) {
    if limit == 0 || items.len() <= limit { return; }
    let start = ((u128::from(epoch) * limit as u128) % items.len() as u128) as usize;
    items.rotate_left(start);
}

/// Give every active player neighbourhood a turn at the global fighter budget;
/// hold each raw-entity window long enough to traverse its fighter subwindows.
pub fn region_phase(epoch: u64, players: usize, scan_limit: usize, fighter_limit: usize) -> (usize, u64, u64) {
    let players = players.max(1) as u64;
    let rounds = scan_limit.div_ceil(fighter_limit.max(1)).max(1) as u64;
    let visit = epoch / players;
    ((epoch % players) as usize, visit / rounds, visit % rounds)
}

const MAX_MELEE_CLOCKS: usize = 512;
struct Clock { until: u64, strikes: u8, recovery: bool }
#[derive(Default)]
pub struct MeleeCadence(Mutex<HashMap<u128, Clock>>);
impl MeleeCadence {
    pub fn reset(&self){if let Ok(mut clocks)=self.0.lock(){clocks.clear();}}
    /// A third normal attack opens a deliberate recovery window. The original
    /// project documents the three-hit rhythm but not one universal duration;
    /// use the existing attack delay plus a bounded half-delay (0.4–1.2s).
    pub fn recovering(&self,uuid:u128,now:u64)->bool{
        self.0.lock().is_ok_and(|clocks|clocks.get(&uuid).is_some_and(|clock|clock.recovery&&clock.until>now))
    }
    /// The attack timer is tied to the entity UUID, not a shared world-tick
    /// modulus; otherwise round-robin scheduling can make some NPCs never hit.
    /// Expired entries are safe to remove, including after unloading a chunk.
    pub fn admit(&self, uuid: u128, now: u64, delay: u64) -> Option<bool> {
        let Ok(mut clocks) = self.0.lock() else { return None };
        if let Some(clock) = clocks.get_mut(&uuid) {
            if clock.until > now { return None; }
            if now.saturating_sub(clock.until) > 1200 { clock.strikes = 0; }
            clock.strikes = (clock.strikes + 1) % 3;
            clock.recovery = clock.strikes == 0;
            let gap=if clock.recovery {(delay/2).clamp(8,24)}else{0};
            clock.until = now.saturating_add(delay.max(1)).saturating_add(gap);
            return Some(clock.recovery);
        }
        if clocks.len() >= MAX_MELEE_CLOCKS {
            clocks.retain(|_, clock| clock.until > now);
        }
        if clocks.len() >= MAX_MELEE_CLOCKS { return None; }
        clocks.insert(uuid, Clock { until: now.saturating_add(delay.max(1)), strikes: 1, recovery:false });
        Some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn all_entities_and_players_get_a_window() {
        for (total, limit) in [(32_usize, 16_usize), (97, 96), (200, 96), (21, 16), (13, 8)] {
            let mut covered = HashSet::new();
            for epoch in 0..total.div_ceil(limit) {
                let mut ids: Vec<_> = (0_usize..total).collect();
                rotate_window(&mut ids, epoch as u64, limit);
                let window: HashSet<_> = ids.into_iter().take(limit).collect();
                assert_eq!(window.len(), limit);
                covered.extend(window);
            }
            assert_eq!(covered.len(), total);
        }
    }

    #[test]
    fn nested_windows_do_not_starve_dense_regions() {
        let mut covered = HashSet::new();
        for epoch in 0..(3 * 2 * 6) {
            let (player, scan_epoch, fighter_epoch) = region_phase(epoch, 3, 96, 16);
            let mut raw: Vec<_> = (0..192).collect();
            rotate_window(&mut raw, scan_epoch, 96);
            raw.truncate(96);
            raw.sort_unstable();
            rotate_window(&mut raw, fighter_epoch, 16);
            covered.extend(raw.into_iter().take(16).map(|entity| (player, entity)));
        }
        assert_eq!(covered.len(), 3 * 192);
    }

    #[test]
    fn melee_clock_is_independent_per_entity_and_schedule_phase() {
        let cd = MeleeCadence::default();
        assert_eq!(cd.admit(10, 10, 20), Some(false));
        assert_eq!(cd.admit(20, 10, 30), Some(false));
        assert_eq!(cd.admit(10, 20, 20), None);
        assert_eq!(cd.admit(10, 30, 20), Some(false));
        assert_eq!(cd.admit(20, 30, 30), None);
        assert_eq!(cd.admit(20, 40, 30), Some(false));
        assert_eq!(cd.admit(99, 41, 20), Some(false));
        assert_eq!(cd.admit(10, 60, 20), Some(true));
        assert!(cd.recovering(10,70));
        assert!(!cd.recovering(20,70));
        assert_eq!(cd.admit(10, 80, 20), None);
        assert!(!cd.recovering(10,90));
        assert_eq!(cd.admit(10, 90, 20), Some(false));
    }

    #[test]
    fn recovery_is_per_uuid_and_cleared_on_world_restart(){
        let c=MeleeCadence::default();assert_eq!(c.admit(3,10,10),Some(false));assert_eq!(c.admit(3,20,10),Some(false));assert_eq!(c.admit(3,30,10),Some(true));assert!(c.recovering(3,47));assert!(!c.recovering(4,47));assert!(!c.recovering(3,48));c.reset();assert_eq!(c.admit(3,1,10),Some(false));
    }
    #[test]
    fn expired_clocks_release_capacity() {
        let cd = MeleeCadence::default();
        for id in 0..MAX_MELEE_CLOCKS as u128 { assert!(cd.admit(id, 1, 10).is_some()); }
        assert!(cd.admit(9999, 2, 10).is_none());
        assert!(cd.admit(9999, 11, 10).is_some());
        assert_eq!(cd.0.lock().unwrap().len(), 1);
    }
}
