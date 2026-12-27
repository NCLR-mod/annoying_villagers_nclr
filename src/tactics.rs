use super::{Team, team, tiers::Tier};
use mod_api::{EntityRef, EquipmentSlot, Hand, ServerHost};

pub fn allied(a: Option<String>, b: Option<String>) -> bool {
    let (Some(a), Some(b)) = (a, b) else {
        return false;
    };
    if a == b {
        return true;
    }
    match team(&a) {
        
        Some(t) => team(&b) == Some(t),
        _ => false,
    }
}
pub fn support(_side: Team, tier: Option<Tier>) -> bool {
    matches!(tier, None | Some(Tier::High))
}
pub fn rank(side: Team, tier: Option<Tier>, direct: bool, assist: bool) -> u8 {
    if tier.is_some() {
        return super::tiers::priority(tier, direct, assist);
    }
    if !support(side, tier) {
        return 0;
    }
    if direct {
        2
    } else if assist {
        1
    } else {
        0
    }
}
#[derive(PartialEq, Debug)]
pub enum Action {
    Engage,
    Retreat,
    Block,
}
fn choose(t: Tier, d: f64, weak: bool, shield: bool, phase: u64) -> Action {
    if weak && d <= 25. && t != Tier::High && (t == Tier::Low || phase < 2) {
        return Action::Retreat;
    }
    if t == Tier::High && shield && d <= 16. && (phase == 0 || (weak && phase == 1)) {
        return Action::Block;
    }
    Action::Engage
}
pub fn fight(
    host: &mut dyn ServerHost,
    e: EntityRef,
    t: Tier,
    at: [f64; 3],
    op: [f64; 3],
    d: f64,
    tick: u64,
    shields: &Shields,
) -> bool {
    let (Some(l), Some(mob)) = (host.living(e), host.mob(e)) else {
        return false;
    };
    let weak = matches!((l.health(host),l.max_health(host)),(Some(h),Some(m)) if m>0. && h<=m*0.3);
    let shield = t == Tier::High
        && l.equipment(host, EquipmentSlot::OffHand)
            .is_some_and(|s| is_shield(&s.item().id(host)));
    let phase = (tick / 10 + u64::from(e.id())) % 5;
    match choose(t, d, weak, shield, phase) {
        Action::Block => {
            if l.item_use_remaining(host).unwrap_or(0) > 0 {
                return l.used_item_hand(host) == Some(Hand::Off);
            }
            if !l.start_using_item(host, Hand::Off) {
                return false;
            }
            if !shields.schedule(e.id(), e.known_uuid(host), tick + 10) {
                l.release_using_item(host);
                return false;
            }
            super::poses::send(host, e, super::poses::BLOCK);
            mob.stop(host);
            true
        }
        Action::Retreat => {
            let dx = at[0] - op[0];
            let dz = at[2] - op[2];
            let len = dx.hypot(dz);
            if len < 0.01 {
                return false;
            }
            let dest = [at[0] + dx * 4. / len, at[1], at[2] + dz * 4. / len];
            if !e
                .level(host)
                .is_some_and(|level| level.is_loaded(host, dest.map(|x| x.floor() as i32)))
            {
                return false;
            }
            mob.move_to(host, dest, 1.15)
        }
        Action::Engage => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shield_requires_range_and_equipment() {
        assert_eq!(choose(Tier::High, 9., false, true, 0), Action::Block);
        assert_eq!(choose(Tier::High, 9., false, true, 1), Action::Engage);
        assert_eq!(choose(Tier::High, 9., true, true, 1), Action::Block);
        assert_eq!(choose(Tier::High, 9., true, false, 0), Action::Engage);
        assert_eq!(choose(Tier::High, 17., true, true, 0), Action::Engage);
        assert_eq!(choose(Tier::High, 9., true, true, 2), Action::Engage);
    }
    #[test]
    fn retreat_is_tier_dependent() {
        assert_eq!(choose(Tier::Low, 9., true, false, 3), Action::Retreat);
        assert_eq!(choose(Tier::Mid, 9., true, false, 3), Action::Engage);
        assert_eq!(choose(Tier::Mid, 9., true, false, 0), Action::Retreat);
        assert_eq!(choose(Tier::Low, 26., true, false, 0), Action::Engage);
    }
    #[test]
    fn team_filter() {
        let id = |s: &str| Some(format!("annoying_villagers_nclr:{s}"));
        assert!(!allied(id("player_mid"), id("villager_knight")));
        assert!(!allied(id("shadow_raider"), id("blue_demon")));
        assert!(allied(id("bbq"),id("blue_demon")));
        assert!(allied(id("null"), id("armored_herobrine")));
        assert!(allied(id("steve"), id("jev")));
        assert!(!allied(id("player_low"), id("blue_demon")));
        assert!(allied(
            Some("minecraft:player".into()),
            Some("minecraft:player".into())
        ));
        assert!(rank(Team::Raider, None, true, false) > rank(Team::Raider, None, false, true));
        assert_eq!(rank(Team::Players, None, false, true), 1);
    }
}

#[derive(Default)]
pub struct Shields(std::sync::Mutex<Vec<(u32, Option<u128>, u64)>>);
impl Shields {
    pub fn schedule(&self, id: u32, uuid: Option<u128>, due: u64) -> bool {
        let Ok(mut q) = self.0.lock() else {
            return false;
        };
        q.retain(|(key, _, _)| *key != id);
        if q.len() >= 64 {
            return false;
        }
        q.push((id, uuid, due));
        true
    }
    pub fn tick(&self, host: &mut dyn ServerHost, now: u64) {
        let mut due = Vec::new();
        if let Ok(mut q) = self.0.lock() {
            q.retain(|entry| {
                if entry.2 <= now {
                    due.push(*entry);
                    false
                } else {
                    true
                }
            })
        }
        for (id, uuid, _) in due {
            let Some(e) = host.entity(id) else { continue };
            if uuid.is_some() && uuid != e.known_uuid(host) {
                continue;
            }
            if !super::kind_of(host, e).is_some_and(|k| super::elite::veteran(&k)) {
                continue;
            }
            let Some(l) = host.living(e) else { continue };
            if l.used_item_hand(host) == Some(Hand::Off)
                && l.equipment(host, EquipmentSlot::OffHand)
                    .is_some_and(|s| is_shield(&s.item().id(host)))
            {
                l.release_using_item(host);
            }
        }
    }
}
#[test]
fn bounded_release_queue() {
    let q = Shields::default();
    for i in 0..64 {
        assert!(q.schedule(i, None, 10))
    }
    assert!(!q.schedule(64, None, 10));
    assert!(q.schedule(1, Some(7), 20));
    assert_eq!(q.0.lock().unwrap().len(), 64);
}

pub fn is_shield(id: &str) -> bool {
    matches!(
        id,
        "minecraft:shield"
            | "annoying_villagers_nclr:ender_aegis"
            | "annoying_villagers_nclr:gem_shield"
            | "annoying_villagers_nclr:heater_shield"
            | "annoying_villagers_nclr:netherite_shield"
    )
}

// FactionTargetGoal in 2.0.9 adds these targets alongside existing goals.
pub fn vessel_priority(side: Team, kind: &str) -> u8 {
    if side == Team::Herobrine
        && kind != super::HUMAN
        && (matches!(team(kind),Some(Team::Guard|Team::Players))
            || matches!(
                kind,
                "annoying_villagers_nclr:jev" | "annoying_villagers_nclr:blue_demon"
            ))
    {
        1
    } else {
        0
    }
}
#[test]
fn vessel_target_goal() {
    for k in [
        "jev",
        "player_low",
        "player_mid",
        "player_high",
        "blue_demon",
        "villager_scout",
        "red_villager_knight",
    ] {
        let id = format!("annoying_villagers_nclr:{k}");
        assert_eq!(vessel_priority(Team::Herobrine, &id), 1);
        assert_eq!(vessel_priority(Team::Raider, &id), 0);
    }
    assert_eq!(vessel_priority(Team::Herobrine, "minecraft:player"), 0);
}
