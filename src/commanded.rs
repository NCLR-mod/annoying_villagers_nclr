use super::{Team, dist2, kind_of, team};
use mod_api::{EntityRef, EquipmentSlot, Hand, LevelRef, ServerHost};
use std::{collections::HashSet, sync::Mutex};
#[derive(Default)]
pub struct Orders(Mutex<Vec<Order>>);
struct Order {
    mob: u32,
    uuid: u128,
    owner: u128,
    level: LevelRef,
    left: u16,
}
fn rank(id: u32, ids: [Option<u32>; 3]) -> usize {
    ids.iter().position(|v| *v == Some(id)).unwrap_or(3)
}
impl Orders {
    pub fn bind(&self, host: &mut dyn ServerHost, e: EntityRef, owner: u128, dual: bool) {
        let (Some(m), Some(uuid), Some(level)) = (host.mob(e), e.known_uuid(host), e.level(host))
        else {
            return;
        };
        if let Ok(mut q) = self.0.lock() {
            q.retain(|x| x.uuid != uuid);
            if q.len() >= 16 {
                return;
            }
            q.push(Order {
                mob: e.id(),
                uuid,
                owner,
                level,
                left: if dual { 200 } else { 100 },
            });
        } else {
            return;
        }
        m.set_target(host, None);
    }
    pub fn tick(&self, host: &mut dyn ServerHost, now: u64) -> HashSet<u32> {
        let mut q = self
            .0
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        let mut busy = HashSet::new();
        if q.is_empty() {
            return busy;
        }
        let players = host.players().server_players();
        let ids: Vec<_> = q.iter().map(|x| x.mob).collect();
        q.retain_mut(|o| {
            let Some(e) = host
                .entity(o.mob)
                .filter(|e| e.known_uuid(host) == Some(o.uuid) && e.is_alive(host) == Some(true))
            else {
                return false;
            };
            let Some(m) = host.mob(e) else { return false };
            let owner = players
                .iter()
                .find(|p| p.uuid() == o.owner)
                .map(|p| p.entity())
                .filter(|a| a.level(host) == Some(o.level) && a.is_alive(host) == Some(true));
            if o.left == 0 || owner.is_none() || e.level(host) != Some(o.level) {
                m.set_target(host, None);
                m.stop(host);
                return false;
            }
            o.left -= 1;
            busy.insert(o.mob);
            if now % 5 != 0 {
                return true;
            }
            let (Some(at), Some(l), Some(a)) = (
                e.position(host),
                host.living(e),
                owner.and_then(|a| host.living(a)),
            ) else {
                return true;
            };
            let priorities = [
                a.last_hurt_mob(host).map(|x| x.0.id()),
                a.last_attacker(host).map(|x| x.id()),
                l.last_attacker(host).map(|x| x.id()),
            ];
            let mut best = None;
            let mut key = (4, f64::INFINITY);
            if let Some(es) = o
                .level
                .entities_in(host, at.map(|v| v - 24.), at.map(|v| v + 24.))
            {
                for other in es.into_iter().take(64) {
                    if ids.contains(&other.id()) || other.is_alive(host) != Some(true) {
                        continue;
                    }
                    let Some(k) = kind_of(host, other) else {
                        continue;
                    };
                    if k == "minecraft:player" || super::tactics::allied(kind_of(host,e),Some(k.clone()))
                        || !matches!(team(&k), Some(Team::Guard | Team::Raider | Team::Special | Team::Herobrine))
                            && !(team(&k).is_none() && host.entity_type_is_enemy(&k))
                    {
                        continue;
                    }
                    let Some(p) = other.position(host) else {
                        continue;
                    };
                    let score = (rank(other.id(), priorities), dist2(at, p));
                    if score.1 <= 576. && score < key && host.living(other).is_some() {
                        key = score;
                        best = Some((other, p));
                    }
                }
            }
            if let Some((target, pos)) = best {
                let living = host.living(target);
                m.set_target(host, living);
                m.look_at(host, pos);
                let kind = kind_of(host, e).unwrap_or_default();
                if matches!(team(&kind), Some(Team::Guard | Team::Players)) {
                    if key.1 > 7.84 {
                        m.move_to(host, pos, 1.1);
                    } else if now % 20 == 0
                        && o.level
                            .clip(
                                host,
                                [at[0], at[1] + 1., at[2]],
                                [pos[0], pos[1] + 1., pos[2]],
                                mod_api::ClipBlock::Collider,
                                mod_api::ClipFluid::None,
                            )
                            .is_some_and(|h| h.miss)
                    {
                        l.swing(host, Hand::Main, true);
                        super::poses::send(host, e, super::poses::STRIKE);
                        let _ = target.hurt(
                            host,
                            "minecraft:mob_attack",
                            super::strike_damage(&kind),
                            Some(e),
                            Some(e),
                        );
                    }
                }
            } else {
                m.set_target(host, None);
            }
            true
        });
        if let Ok(mut pending) = self.0.lock() {
            pending.extend(q);
            pending.truncate(16);
        }
        busy
    }
}
pub fn disarm(host: &mut dyn ServerHost, e: EntityRef, dir: [f64; 3], time: i64) {
    if host.mob(e).is_none() || e.is_alive(host) != Some(true) {
        return;
    }
    let Some(l) = host.living(e) else { return };
    let Some(stack) = l.equipment(host, EquipmentSlot::MainHand) else {
        return;
    };
    let roll = (time as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ u64::from(e.id()).wrapping_mul(0x517cc1b727220a95);
    if roll >> 63 == 0 {
        return;
    }
    if !matches!(
        l.set_equipment(host, EquipmentSlot::MainHand, None),
        Ok(true)
    ) {
        return;
    }
    if let Ok(Some(item)) = l.drop(host, stack.clone(), true, false) {
        let side = if roll & (1 << 62) == 0 { 0.45 } else { -0.45 };
        item.set_velocity(host, [side * dir[2], 0.35, -side * dir[0]]);
    } else {
        let _ = l.set_equipment(host, EquipmentSlot::MainHand, Some(stack));
    }
}
#[test]
fn owner_goals() {
    let ids = [Some(10), Some(20), Some(30)];
    assert_eq!([10, 20, 30, 40].map(|i| rank(i, ids)), [0, 1, 2, 3]);
}
