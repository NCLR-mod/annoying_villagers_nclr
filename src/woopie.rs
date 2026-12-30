//! Woopie sword's original vanilla-player abilities (GPL-3.0-only).
//! Source: PlaIsMe/AnnoyingLib @ d9aadbfe012bc4f3387ffe63e817ea42ec28b598,
//! WoopieTheSwordItem.java blob 725f41bc264be9d771acc572de8f18ee98cc0cd3.
//! Native blast/velocity replicate the mechanics; original Effekseer renderer
//! and Better Combat stab are unavailable, so use native gust and swing.
use mod_api::*;
use std::{collections::HashSet, sync::Mutex};

pub const ITEM: &str = "annoying_villagers_nclr:woopie_the_sword";
const MAX_CASTS: usize = 16;
const MAX_RUSH_TARGETS: usize = 64;
const RUSH_SPEED: f64 = 2.2;
const WIND_RADIUS: f32 = 2.;
type V = [f64; 3];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    Thrust,
    Rush,
}
impl Mode {
    fn cooldown(self) -> i32 {
        match self {
            Self::Thrust => 600,
            Self::Rush => 300,
        }
    }
    fn end(self) -> i64 {
        match self {
            Self::Thrust => 10,
            Self::Rush => 8,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Step {
    strike: bool,
    wind: bool,
    motion: bool,
    rush_hits: bool,
}
fn step(mode: Mode, previous: i64, age: i64) -> Step {
    if age <= previous || age < 1 || age > mode.end() {
        return Step::default();
    }
    match mode {
        Mode::Thrust => Step {
            strike: previous < 5 && age >= 5,
            wind: previous < 10 && age >= 10,
            ..Step::default()
        },
        Mode::Rush => Step {
            motion: age <= 6,
            rush_hits: true,
            ..Step::default()
        },
    }
}
fn horizontal(v: V) -> Option<V> {
    let n = v[0].hypot(v[2]);
    (n.is_finite() && n > 1e-6).then(|| [v[0] / n * RUSH_SPEED, 0., v[2] / n * RUSH_SPEED])
}
fn forward_wind(hand: V, look: V) -> V {
    [
        hand[0] + 3.5 * look[0],
        hand[1] + 1.2 * look[1],
        hand[2] + 3.5 * look[2],
    ]
}
fn expanded(bb: [V; 2]) -> [V; 2] {
    [
        [bb[0][0] - 1.35, bb[0][1] - 0.75, bb[0][2] - 1.35],
        [bb[1][0] + 1.35, bb[1][1] + 0.75, bb[1][2] + 1.35],
    ]
}
fn valid(h: &dyn ServerHost, o: EntityRef, t: EntityRef) -> bool {
    o.id() != t.id()
        && o.level(h) == t.level(h)
        && super::skills::safe_target(h, t)
        && !super::friends(h, o, t)
}
fn look_target(h: &dyn ServerHost, o: EntityRef, reach: f64) -> Option<EntityRef> {
    let (l, a, d) = (o.level(h)?, o.eye_position(h)?, o.view_vector(h)?);
    let end = std::array::from_fn(|i| a[i] + d[i] * reach);
    let wall = l.clip(h, a, end, ClipBlock::Collider, ClipFluid::None)?;
    l.ray_trace_entities(h, a, wall.location, 0.1, Some(o))?
        .into_iter()
        .filter(|hit| hit.distance <= reach && valid(h, o, hit.entity))
        .min_by(|a, b| a.distance.total_cmp(&b.distance))
        .map(|v| v.entity)
}
fn hand_pos(h: &dyn ServerHost, o: EntityRef) -> Option<V> {
    let (a, d) = (o.eye_position(h)?, o.view_vector(h)?);
    Some([
        a[0] + d[0] * 0.85,
        a[1] + d[1] * 0.85 - 0.55,
        a[2] + d[2] * 0.85,
    ])
}
fn blast_settings(particle: &str) -> ExplosionSettings {
    ExplosionSettings {
        small_particle: Some(particle.into()),
        large_particle: Some(particle.into()),
        block_particles: Some(Vec::new()),
        sound: Some("annoying_villagers_nclr:woopie_wind".into()),
        ..Default::default()
    }
}
pub(super) fn wind(h: &mut dyn ServerHost, o: EntityRef, at: V) {
    let Some(l) = o.level(h) else { return };
    if !at.iter().all(|x| x.is_finite()) || !l.is_loaded(h, at.map(|v| v.floor() as i32)) {
        return;
    }
    // Real native exposure, damage attribution and knockback; NONE keeps ALL
    // blocks intact. No fake projectile, manual duplicate damage or fire.
    if matches!(
        l.explode(
            h,
            Some(o),
            at,
            WIND_RADIUS,
            false,
            ExplosionInteraction::None,
            blast_settings("minecraft:gust_emitter_small")
        ),
        Err(ExplodeError::InvalidParticle)
    ) {
        let _ = l.explode(
            h,
            Some(o),
            at,
            WIND_RADIUS,
            false,
            ExplosionInteraction::None,
            blast_settings("minecraft:cloud"),
        );
    }
}
fn attack_damage(h: &dyn ServerHost, o: EntityRef) -> Option<f32> {
    h.living(o)?
        .attribute_value(h, "minecraft:attack_damage")
        .filter(|v| v.is_finite() && *v > 0.)
        .map(|v| v.min(1000.) as f32)
}
struct Cast {
    owner: u128,
    id: u32,
    level: LevelRef,
    start: i64,
    last: i64,
    mode: Mode,
    dir: V,
    equipped: ItemStack,
    slot: usize,
    hit: HashSet<u128>,
}
#[derive(Default)]
pub struct Woopie {
    casts: Mutex<Vec<Cast>>,
}
impl Woopie {
    pub fn reset(&self) {
        if let Ok(mut s) = self.casts.lock() {
            s.clear()
        }
    }
    pub fn click(&self, side: &mut HostSide, e: &mut RightClickItemEvent<'_>) -> Option<Flow> {
        let HostSide::Server(h) = side else {
            return None;
        };
        let h = &mut **h;
        if e.click.hand != Hand::Main || e.click.stack.item().id(h) != ITEM {
            return None;
        }
        *e.cancellation_result = InteractionResult::SuccessServer;
        let Some(p) = h
            .players()
            .server_players()
            .into_iter()
            .find(|p| p.uuid() == e.click.player)
        else {
            return Some(Flow::Cancel);
        };
        let o = p.entity();
        if !matches!(
            p.game_mode(h),
            Some(GameMode::Survival | GameMode::Adventure | GameMode::Creative)
        ) || o.is_alive(h) != Some(true)
            || p.has_item_cooldown(h, ITEM) != Some(false)
        {
            return Some(Flow::Cancel);
        }
        let (Some(l), Some(level), Some(slot)) = (h.living(o), o.level(h), p.selected_slot(h))
        else {
            return Some(Flow::Cancel);
        };
        if !l
            .equipment(h, EquipmentSlot::MainHand)
            .is_some_and(|s| &s == e.click.stack)
        {
            return Some(Flow::Cancel);
        }
        let Some(start) = level.game_time(h) else {
            return Some(Flow::Cancel);
        };
        if !self
            .casts
            .lock()
            .is_ok_and(|s| s.len() < MAX_CASTS && !s.iter().any(|c| c.owner == p.uuid()))
        {
            return Some(Flow::Cancel);
        }
        let mode = if o.is_shift_key_down(h) == Some(true) {
            Mode::Rush
        } else {
            Mode::Thrust
        };
        let mut dir = [0.; 3];
        if mode == Mode::Rush {
            if o.is_passenger(h) == Some(true) {
                return Some(Flow::Cancel);
            }
            let (Some(a), Some(look)) = (o.position(h), o.view_vector(h)) else {
                return Some(Flow::Cancel);
            };
            let facing = look_target(h, o, 12.)
                .and_then(|t| t.position(h))
                .and_then(|b| horizontal(std::array::from_fn(|i| b[i] - a[i])))
                .or_else(|| horizontal(look))
                .or_else(|| {
                    o.rotation(h).and_then(|[yaw, _]| {
                        let r = f64::from(yaw).to_radians();
                        horizontal([-r.sin(), 0., r.cos()])
                    })
                });
            let Some(v) = facing else {
                return Some(Flow::Cancel);
            };
            dir = v;
        }
        if !p.set_item_cooldown(h, ITEM, mode.cooldown()) {
            return Some(Flow::Cancel);
        }
        let _ = l.swing(h, Hand::Main, true);
        if p.game_mode(h) != Some(GameMode::Creative) {
            let _ = l.hurt_and_break(h, EquipmentSlot::MainHand, 1);
        }
        let Some(equipped) = l
            .equipment(h, EquipmentSlot::MainHand)
            .filter(|s| s.item().id(h) == ITEM)
        else {
            return Some(Flow::Cancel);
        };
        let cast = Cast {
            owner: p.uuid(),
            id: o.id(),
            level,
            start,
            last: 0,
            mode,
            dir,
            equipped,
            slot: slot as usize,
            hit: HashSet::new(),
        };
        let admitted = self.casts.lock().is_ok_and(|mut s| {
            if s.len() >= MAX_CASTS || s.iter().any(|c| c.owner == p.uuid()) {
                false
            } else {
                s.push(cast);
                true
            }
        });
        if admitted && mode == Mode::Rush {
            if let Some(at) = hand_pos(h, o) {
                wind(h, o, at)
            }
        }
        Some(Flow::Cancel)
    }
    pub fn tick(&self, h: &mut dyn ServerHost) {
        let old = self
            .casts
            .lock()
            .map(|mut s| std::mem::take(&mut *s))
            .unwrap_or_default();
        if old.is_empty() {
            return;
        }
        let players = h.players().server_players();
        let mut keep = Vec::new();
        for mut c in old {
            let Some(p) = players
                .iter()
                .copied()
                .find(|p| p.uuid() == c.owner && p.entity().id() == c.id)
            else {
                continue;
            };
            let o = p.entity();
            if o.level(h) != Some(c.level)
                || o.is_alive(h) != Some(true)
                || !matches!(
                    p.game_mode(h),
                    Some(GameMode::Survival | GameMode::Adventure | GameMode::Creative)
                )
                || p.selected_slot(h).map(|v| v as usize) != Some(c.slot)
                || !h
                    .living(o)
                    .and_then(|l| l.equipment(h, EquipmentSlot::MainHand))
                    .is_some_and(|s| s == c.equipped)
                || (c.mode == Mode::Rush && o.is_passenger(h) == Some(true))
            {
                continue;
            }
            let Some(now) = c.level.game_time(h) else {
                continue;
            };
            let age = now - c.start;
            if age < 0 || age > c.mode.end() {
                continue;
            }
            let s = step(c.mode, c.last, age);
            c.last = age.max(c.last);
            if s.strike {
                if let (Some(t), Some(d)) = (look_target(h, o, 5.), attack_damage(h, o)) {
                    let _ = t.hurt(h, "minecraft:player_attack", d * 2.1, Some(o), Some(o));
                }
            }
            if s.wind {
                if let (Some(at), Some(look)) = (hand_pos(h, o), o.view_vector(h)) {
                    wind(h, o, forward_wind(at, look))
                }
            }
            if s.motion {
                // EntityRef::set_velocity refuses players; this is the actual
                // native player motion packet, preserving current vertical speed.
                if let Some(v) = o.velocity(h) {
                    let _ = p.set_velocity(h, [c.dir[0], v[1], c.dir[2]]);
                }
            }
            if s.rush_hits {
                if let (Some(bb), Some(d)) = (o.bounding_box(h), attack_damage(h, o)) {
                    let [lo, hi] = expanded(bb);
                    if let Some(targets) = c.level.entities_in(h, lo, hi) {
                        for t in targets.into_iter().take(MAX_RUSH_TARGETS) {
                            if c.hit.len() >= MAX_RUSH_TARGETS {
                                break;
                            }
                            if !valid(h, o, t) {
                                continue;
                            }
                            let Some(u) = t.known_uuid(h) else { continue };
                            if !c.hit.insert(u) {
                                continue;
                            }
                            let _ = t.hurt(h, "minecraft:player_attack", d, Some(o), Some(o));
                        }
                    }
                }
            }
            if age < c.mode.end() {
                keep.push(c)
            }
        }
        if let Ok(mut s) = self.casts.lock() {
            s.extend(keep);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_thrust_timeline_and_cooldown() {
        assert_eq!(Mode::Thrust.cooldown(), 600);
        let steps = (1..=10)
            .map(|age| step(Mode::Thrust, age - 1, age))
            .collect::<Vec<_>>();
        assert_eq!(steps.iter().filter(|s| s.strike).count(), 1);
        assert!(steps[4].strike);
        assert_eq!(steps.iter().filter(|s| s.wind).count(), 1);
        assert!(steps[9].wind);
        assert_eq!(step(Mode::Thrust, 5, 5), Step::default());
        assert_eq!(step(Mode::Thrust, 9, 11), Step::default());
    }
    #[test]
    fn original_rush_six_motion_eight_hit_ticks() {
        assert_eq!(Mode::Rush.cooldown(), 300);
        let steps = (1..=8)
            .map(|age| step(Mode::Rush, age - 1, age))
            .collect::<Vec<_>>();
        assert_eq!(steps.iter().filter(|s| s.motion).count(), 6);
        assert_eq!(steps.iter().filter(|s| s.rush_hits).count(), 8);
        assert_eq!(step(Mode::Rush, 7, 7), Step::default());
        assert_eq!(step(Mode::Rush, 8, 9), Step::default());
    }
    #[test]
    fn velocity_and_hitbox_match_source() {
        let v = horizontal([3., 99., 4.]).unwrap();
        assert!((v[0].hypot(v[2]) - 2.2).abs() < 1e-12);
        assert_eq!(v[1], 0.);
        assert!(horizontal([0., 1., 0.]).is_none());
        assert!(horizontal([f64::NAN, 0., 0.]).is_none());
        assert_eq!(
            expanded([[1., 2., 3.], [4., 5., 6.]]),
            [[-0.3500000000000001, 1.25, 1.65], [5.35, 5.75, 7.35]]
        );
        assert_eq!(forward_wind([0.; 3], [0.6, 0.8, 0.]), [2.1, 0.96, 0.]);
        assert_eq!(WIND_RADIUS, 2.);
        let cfg = blast_settings("minecraft:gust_emitter_small");
        assert_eq!(
            cfg.sound.as_deref(),
            Some("annoying_villagers_nclr:woopie_wind")
        );
        assert!(cfg.block_particles.unwrap().is_empty());
    }
}
