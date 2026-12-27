use super::skills::{safe_target, stack_is};
use mod_api::{
    ClipBlock, ClipFluid, EntityRef, EquipmentSlot, Flow, Hand, HostSide, InteractionResult,
    LevelRef, LivingDamagePostEvent, ParticleKey, ParticleOptions, PlayerRef, Registrar,
    RightClickItemEvent, ServerHost,
};
use std::sync::Mutex;
type V = [f64; 3];
const DNA: &str = "annoying_villagers_nclr:dnax_hooked_sword";
const FLANK: &str = "annoying_villagers_nclr:flanker_hooked_sword";
#[cfg(test)]
const FIRE: &str = "annoying_villagers_nclr:black_fire_sword";
const LIGHT: &str = "annoying_villagers_nclr:thunder_diamond_blade";
const BLUE: &str = "annoying_villagers_nclr:blue_flame_sword";
const HACK: &str = "annoying_villagers_nclr:hacker_sword";
fn advance(p: V, v: V, s: f64) -> V {
    std::array::from_fn(|i| p[i] + v[i] * s)
}
fn interval(speed: f64) -> u16 {
    (20. / speed.clamp(0.1, 100.)).ceil().max(4.) as u16
}
fn pulse(age: u16, electric: bool) -> bool {
    age == 1 || age % (if electric { 7 } else { 5 }) == 0
}
fn chance(now: u64, id: u32, seed: u32) -> bool {
    let mut x = (now as u32).wrapping_mul(1664525) ^ id.rotate_left(13) ^ seed;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    x % 10 == 0
}
struct Cast {
    slot: Option<usize>,
    owner: u128,
    level: LevelRef,
    id: &'static str,
    age: u16,
    period: u16,
    pos: V,
    dir: V,
}
struct Shock {
    entity: u32,
    uuid: u128,
    level: LevelRef,
    left: u8,
}
#[derive(Default)]
pub struct Blades {
    pub orders: super::commanded::Orders,
    casts: Mutex<Vec<Cast>>,
    shocks: Mutex<Vec<Shock>>,
    hits: Mutex<Vec<(u32, u32)>>,
    particles: Mutex<[Option<ParticleKey>; 3]>,
}
fn sword_pos(host: &dyn ServerHost, e: EntityRef) -> Option<V> {
    let mut p = advance(e.eye_position(host)?, e.view_vector(host)?, 0.85);
    p[1] -= 0.55;
    Some(p)
}
pub(crate) fn strike(host: &mut dyn ServerHost, p: PlayerRef, reach: f64) -> Option<EntityRef> {
    let e = p.entity();
    if let Some(l) = host.living(e) {
        l.swing(host, Hand::Main, true);
    }
    let (Some(level), Some(from), Some(dir)) =
        (e.level(host), e.eye_position(host), e.view_vector(host))
    else {
        return None;
    };
    let Some(wall) = level.clip(
        host,
        from,
        advance(from, dir, reach),
        ClipBlock::Collider,
        ClipFluid::None,
    ) else {
        return None;
    };
    let Some(hits) = level.ray_trace_entities(host, from, wall.location, 0.1, Some(e)) else {
        return None;
    };
    if let Some(hit) = hits
        .into_iter()
        .filter(|h| h.distance <= reach && safe_target(host, h.entity) && !super::friends(host,e,h.entity))
        .min_by(|a, b| a.distance.total_cmp(&b.distance))
    {
        if matches!(p.attack(host, hit.entity), Ok(true)) {
            return Some(hit.entity);
        }
    }
    None
}
impl Blades {
    pub fn register(&self, r: &mut dyn Registrar) {
        let keys = [
            "minecraft:smoke",
            "minecraft:flame",
            "minecraft:electric_spark",
        ]
        .map(|k| r.particle_key(k));
        if let Ok(mut guard) = self.particles.lock() {
            *guard = keys.map(Some)
        }
    }
    pub fn hit(&self, e: &LivingDamagePostEvent<'_>) {
        if e.source.causing > 0
            && e.source.direct == e.source.causing
            && e.entity > 0
            && e.container.health_damage() > 0.
            && matches!(
                e.source.damage_type,
                "minecraft:player_attack" | "minecraft:mob_attack"
            )
        {
            if let Ok(mut hits) = self.hits.lock() {
                if hits.len() < 64 {
                    hits.push((e.source.causing as u32, e.entity as u32));
                }
            }
        }
    }
    pub fn click(&self, side: &mut HostSide, event: &mut RightClickItemEvent<'_>) -> Option<Flow> {
        let HostSide::Server(h) = side else {
            return None;
        };
        let host = &mut **h;
        if event.click.hand != Hand::Main {
            return None;
        }
        let actual=event.click.stack.item().id(host); let id = match actual.as_str() {
            LIGHT => LIGHT,
            DNA => DNA,
            FLANK => FLANK,
            HACK => HACK,
            _ => return None,
        };
        let p = host
            .players()
            .server_players()
            .into_iter()
            .find(|p| p.uuid() == event.click.player)?;
        if matches!(p.game_mode(host), None | Some(mod_api::GameMode::Spectator)) {
            return None;
        }
        let e = p.entity();
        let l = host.living(e)?;
        if p.has_item_cooldown(host, id) == Some(true)
            || !stack_is(host, e, EquipmentSlot::MainHand, &actual)
        {
            return None;
        }
        let level = e.level(host)?;
        let pos = sword_pos(host, e)?;
        let dir = e.view_vector(host)?;
        if !level
            .clip(
                host,
                e.eye_position(host)?,
                pos,
                ClipBlock::Collider,
                ClipFluid::None,
            )?
            .miss
        {
            return None;
        }
        if id == FLANK || id == DNA {
            let dual = stack_is(host, e, EquipmentSlot::OffHand, DNA);
            if let Some(target) = strike(host, p, 5.) {
                if id == DNA {
                    self.orders.bind(host, target, e, dual)
                } else {
                    let t = level.game_time(host).unwrap_or_default();
                    super::commanded::disarm(host, target, dir, t);
                }
            }
            let _ = p.set_item_cooldown(host, id, if id == DNA { 300 } else { 900 });
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Some(Flow::Cancel);
        }
        let period = interval(
            l.attribute_value(host, "minecraft:attack_speed")
                .unwrap_or(2.6),
        );
        let task = Cast {
            slot: p.selected_slot(host),
            owner: p.uuid(),
            level,
            id,
            age: 0,
            period,
            pos,
            dir,
        };
        {
            let mut q = self.casts.lock().ok()?;
            if q.len() >= 32 || q.iter().any(|c| c.owner == task.owner && c.id == id) {
                return None;
            }
            q.push(task);
        }
        let _ = p.set_item_cooldown(host, id, if id == HACK { 240 } else { 300 });
        if id == HACK {
            let _ = strike(host, p, 3.);
        } else {
            l.swing(host, Hand::Main, true);
            if id == LIGHT {
                let _ = l.hurt_and_break(host, EquipmentSlot::MainHand, 1);
            }
        }
        *event.cancellation_result = InteractionResult::SuccessServer;
        Some(Flow::Cancel)
    }
    pub fn tick(&self, host: &mut dyn ServerHost, now: u64) {
        let hits = self
            .hits
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        for (a, b) in hits {
            let (Some(owner), Some(victim)) = (host.entity(a), host.entity(b)) else {continue;};
            if owner.level(host)==victim.level(host)&&stack_is(host,owner,EquipmentSlot::MainHand,DNA)&&host.living(owner).and_then(|l|l.last_hurt_mob(host)).is_some_and(|x|x.0.id()==victim.id()){
                let dual=stack_is(host,owner,EquipmentSlot::OffHand,DNA);self.orders.bind(host,victim,owner,dual);
            }
            if !chance(now,b,a){continue;}
            if stack_is(host, owner, EquipmentSlot::MainHand, BLUE)
                && owner.level(host) == victim.level(host)
                && safe_target(host, victim) && !super::friends(host,owner,victim)
                && victim.fire_ticks(host).unwrap_or(0) < 40
            {
                victim.set_remaining_fire_ticks(host, 40);
            }
        }
        let mut shocks = self
            .shocks
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        let casts = self
            .casts
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        if casts.is_empty() && shocks.is_empty() {
            return;
        }
        let players = host.players().server_players();
        let keys = self.particles.lock().map(|g| *g).unwrap_or_default();
        let mut remaining = Vec::new();
        for mut c in casts {
            let Some(&p) = players.iter().find(|p| p.uuid() == c.owner) else {
                continue;
            };
            let e = p.entity();
            if e.is_alive(host) != Some(true) || e.level(host) != Some(c.level) {
                continue;
            }
            c.age += 1;
            if c.id == HACK {
                if c.slot != p.selected_slot(host)
                    || matches!(p.game_mode(host), None | Some(mod_api::GameMode::Spectator))
                    || !stack_is(host, e, EquipmentSlot::MainHand, HACK)
                {
                    continue;
                }
                if c.age % c.period == 0 {
                    let _ = strike(host, p, 3.);
                }
                if c.age < c.period * 3 {
                    remaining.push(c)
                }
                continue;
            }
            let electric = c.id == LIGHT;
            if electric {
                if !stack_is(host, e, EquipmentSlot::MainHand, LIGHT)
                    && !stack_is(host, e, EquipmentSlot::OffHand, LIGHT)
                {
                    continue;
                }
                let Some(pos) = sword_pos(host, e) else {
                    continue;
                };
                c.pos = pos;
            } else {
                let next = advance(c.pos, c.dir, 0.55);
                if !c.level.is_loaded(host, next.map(|v| v.floor() as i32))
                    || !clear(host, c.level, c.pos, next)
                {
                    continue;
                }
                c.pos = next;
            }
            let at = c.pos;
            for (i, key) in keys.iter().enumerate() {
                if (i == 2) == electric {
                    if let Some(k) = key {
                        let _ = c.level.send_particles(
                            host,
                            &ParticleOptions::simple(*k),
                            None,
                            at,
                            [0.32; 3],
                            0.03,
                            if i == 0 { 5 } else { 3 },
                        );
                    }
                }
            }
            if pulse(c.age, electric) {
                let [x, y, z] = at;
                if let Some(entities) = c.level.entities_in(
                    host,
                    [x - 1., y - 0.25, z - 1.],
                    [x + 1., y + 1.75, z + 1.],
                ) {
                    for target in entities.into_iter().take(16) {
                        if target.id() == e.id() || !safe_target(host, target) || super::friends(host,e,target) {
                            continue;
                        }
                        let Some(q) = target.position(host) else {
                            continue;
                        };
                        if !clear(host, c.level, at, [q[0], q[1] + 0.6, q[2]]) {
                            continue;
                        }
                        if electric {
                            let Some(uuid) = target.known_uuid(host) else {
                                continue;
                            };
                            if let Some(s) = shocks.iter_mut().find(|s| s.uuid == uuid) {
                                s.left = 20
                            } else if shocks.len() < 64 {
                                shocks.push(Shock {
                                    entity: target.id(),
                                    uuid,
                                    level: c.level,
                                    left: 20,
                                })
                            }
                        } else if target.hurt(host, "minecraft:magic", 6., Some(e), Some(e))
                            == Some(true)
                        {
                            if target.fire_ticks(host).unwrap_or(0) < 80 {
                                target.set_remaining_fire_ticks(host, 80);
                            }
                            let dx = q[0] - x;
                            let dz = q[2] - z;
                            let len = dx.hypot(dz).max(0.001);
                            target.push(host, [0.65 * dx / len, 0.25, 0.65 * dz / len]);
                        }
                    }
                }
            }
            if c.age < (if electric { 20 } else { 40 }) {
                remaining.push(c)
            }
        }
        shocks.retain_mut(|s| {
            let Some(e) = host.entity(s.entity) else {
                return false;
            };
            if e.known_uuid(host) != Some(s.uuid)
                || e.level(host) != Some(s.level)
                || !safe_target(host, e)
            {
                return false;
            }
            if chance(now, s.entity, 0x51a3) {
                let _ = e.hurt(host, "minecraft:generic", 0.2, None, None);
            }
            s.left -= 1;
            s.left > 0
        });
        if let Ok(mut q) = self.shocks.lock() {
            *q = shocks
        }
        if let Ok(mut q) = self.casts.lock() {
            q.extend(remaining);
            q.truncate(32)
        }
    }
}
fn clear(host: &dyn ServerHost, l: LevelRef, a: V, b: V) -> bool {
    l.clip(host, a, b, ClipBlock::Collider, ClipFluid::None)
        .is_some_and(|hit| hit.miss)
}
#[test]
fn original_intervals() {
    assert_eq!(
        (1..=20).filter(|&t| pulse(t, true)).collect::<Vec<_>>(),
        [1, 7, 14]
    );
    assert_eq!(
        (1..=40).filter(|&t| pulse(t, false)).collect::<Vec<_>>(),
        [1, 5, 10, 15, 20, 25, 30, 35, 40]
    );
    assert_eq!(interval(2.6), 8);
    assert_eq!(interval(8.), 4);
    assert_eq!(advance([0.; 3], [1., 0., 0.], 0.55 * 40.), [22., 0., 0.]);
}
#[test]
fn blade_items_registered() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data/annoying_villagers_nclr/horizon/item");
    for id in [DNA, FLANK, HACK, LIGHT, BLUE, FIRE] {
        assert!(
            root.join(format!("{}.json", id.split_once(':').unwrap().1))
                .exists()
        );
    }
}
#[test]
fn chance_distribution() {
    let n = (0..10000).filter(|&t| chance(t, 27, 5)).count();
    assert!((880..1120).contains(&n), "{n}");
}
