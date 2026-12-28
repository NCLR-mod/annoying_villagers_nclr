use super::{Team, poses, team};
use mod_api::*;
use std::{collections::HashMap, sync::Mutex};
pub fn veteran(k: &str) -> bool {
    super::npc(k)
        && !matches!(
            k,
            super::SCOUT
                | super::RAIDER
                | "annoying_villagers_nclr:player_low"
                | "annoying_villagers_nclr:player_mid"
        )
}
pub fn ambient(s: &str) -> bool {
    matches!(
        s,
        "minecraft:entity.villager.ambient"
            | "minecraft:entity.zombie.ambient"
            | "minecraft:entity.zombie_villager.ambient"
    )
}
pub fn muted(h: &dyn Host, e: EntityRef) -> bool {
    super::kind_of(h, e).is_some_and(|k| super::npc(&k))
}
pub fn at(h: &dyn Host, l: LevelRef, p: [f64; 3]) -> bool {
    l.entities_in(h, p.map(|x| x - 0.15), p.map(|x| x + 0.15))
        .is_some_and(|v| {
            v.into_iter()
                .take(8)
                .any(|e| e.position(h).is_some_and(|x| super::dist2(x, p) < 0.0225) && muted(h, e))
        })
}
#[derive(Default)]
struct State {
    jump: u64,
    shot: u32,
    apple: u64,
    pearl: u64,
    guard: u64,
    eat: u64,
    until: u64,
    target: u32,
    last: u64,
    id: u32,
}
#[derive(Default)]
pub struct Elite {
    data: Mutex<HashMap<u128, State>>,
}
fn sound(h: &mut dyn ServerHost, e: EntityRef, key: &str) {
    if let (Some(l), Some(p)) = (e.level(h), e.position(h)) {
        let _ = l.play_sound(h, key, p, SoundSource::Hostile, 0.65, 1.);
    }
}
impl Elite {
    pub fn defend(&self, evt: &LivingIncomingDamageEvent<'_>) -> Flow {
        if evt.entity <= 0
            || (evt.source.causing <= 0 && evt.source.direct <= 0)
            || !veteran(evt.kind)
            || !matches!(
                evt.source.damage_type,
                "minecraft:mob_attack"
                    | "minecraft:player_attack"
                    | "minecraft:arrow"
                    | "minecraft:trident"
            )
        {
            return Flow::Continue;
        }
        if let Ok(mut q) = self.data.lock() {
            for s in q.values_mut() {
                if s.id == evt.entity as u32
                    && ((s.target != 0 && s.target == evt.source.causing as u32)
                        || (s.shot != 0 && s.shot == evt.source.direct as u32))
                    && s.until != 0
                {
                    s.until = 0;
                    return Flow::Cancel;
                }
            }
        }
        Flow::Continue
    }
    pub fn tick(&self, h: &mut dyn ServerHost, n: u64) {
        let mut tasks = vec![];
        if let Ok(mut q) = self.data.lock() {
            q.retain(|uuid, s| {
                if s.until <= n {
                    s.until = 0
                }
                if s.eat != 0 {
                    if s.eat <= n {
                        tasks.push((*uuid, s.id, true));
                        s.eat = 0
                    } else if (s.eat - n) % 8 == 0 {
                        tasks.push((*uuid, s.id, false))
                    }
                }
                n.saturating_sub(s.last) < 1500
            });
        }
        for (uuid, id, done) in tasks {
            let Some(e) = h
                .entity(id)
                .filter(|e| e.known_uuid(h) == Some(uuid) && e.is_alive(h) == Some(true))
            else {
                continue;
            };
            if !done {
                sound(h, e, "minecraft:entity.generic.eat");
                continue;
            }
            let kind=super::kind_of(h,e).unwrap_or_default();
            let stack=if super::combat_loot::supplies(&kind){super::combat_loot::take(h,e,"minecraft:enchanted_golden_apple").or_else(||super::combat_loot::take(h,e,"minecraft:golden_apple"))}else{super::make_stack(h,"minecraft:golden_apple")};
            if let (Some(l), Some(stack)) = (h.living(e), stack)
            {
                if !matches!(l.apply_consume_effect(h, &stack, 0), Ok(Some(true))) {
                    for (key, time, amp) in [
                        ("minecraft:regeneration", 100, 1),
                        ("minecraft:absorption", 2400, 0),
                    ] {
                        if let Some(k) = h.effect_key(key) {
                            let _ = l
                                .add_effect(h, &ActiveEffect::new(k, time, amp, false, true, true));
                        }
                    }
                }
                sound(h, e, "minecraft:entity.player.burp");
            }
        }
    }
    pub fn act(
        &self,
        h: &mut dyn ServerHost,
        e: EntityRef,
        k: &str,
        target: EntityRef,
        d: f64,
        n: u64,
    ) -> bool {
        if !veteran(k) {
            return false;
        }
        let (Some(uuid), Some(l), Some(m), Some(level), Some(a), Some(b)) = (
            e.known_uuid(h),
            h.living(e),
            h.mob(e),
            e.level(h),
            e.eye_position(h),
            target.position(h),
        ) else {
            return false;
        };
        if m.no_ai(h) == Some(true) || e.is_passenger(h) == Some(true) {
            return false;
        }
        let weak = matches!((l.health(h),l.max_health(h)),(Some(x),Some(y)) if super::combat_rules::hungry(x,y));
        let aim = [b[0], b[1] + 0.7, b[2]];
        let clear = level
            .clip(h, a, aim, ClipBlock::Collider, ClipFluid::None)
            .is_some_and(|hit| hit.miss);
        let shield = k == "annoying_villagers_nclr:player_high"
            && l.equipment(h, EquipmentSlot::OffHand)
                .is_some_and(|s| super::tactics::is_shield(&s.item().id(h)));
        let limited=super::combat_loot::supplies(k);
        let apple_available=!limited||super::combat_loot::has(h,e,"minecraft:golden_apple")||super::combat_loot::has(h,e,"minecraft:enchanted_golden_apple");
        let pearl_available=!limited||super::combat_loot::has(h,e,"minecraft:ender_pearl");
        let action = {
            let Ok(mut q) = self.data.lock() else {
                return false;
            };
            if q.len() >= 256 && !q.contains_key(&uuid) {
                return false;
            }
            let s = q.entry(uuid).or_default();
            s.id = e.id();
            s.last = n;
            if s.eat > n {
                return true;
            }
            if weak && apple_available && n >= s.apple {
                s.eat = n + 32;
                s.apple = n + 600;
                poses::EAT
            } else if clear && d <= 16. && !shield && n >= s.guard {
                s.shot = 0;
                s.target = target.id();
                s.until = n + 10;
                s.guard = n + 50;
                poses::PARRY
            } else if clear && !weak && pearl_available && super::combat_rules::pearl(d) && n >= s.pearl {
                s.pearl = n + 200;
                poses::PEARL
            } else if clear && d > 8. && d < 100. && n >= s.jump {
                let (go, delay) = super::combat_rules::jump_roll(n, e.id());
                if !go {
                    return false;
                }
                s.jump = n + delay;
                0
            } else {
                return false;
            }
        };
        if action == 0 {
            if e.on_ground(h) == Some(true)
                && e.is_in_water(h) != Some(true)
                && e.is_in_lava(h) != Some(true)
                && l.used_item_hand(h).is_none()
                && level.has_collisions(
                    h,
                    [
                        a[0] - 0.3,
                        a[1] + 0.25,
                        a[2] - 0.3,
                        a[0] + 0.3,
                        a[1] + 1.45,
                        a[2] + 0.3,
                    ],
                ) == Some(false)
            {
                m.jump(h);
            }
            return false;
        }
        if action == poses::PEARL {
            let dx = b[0] - a[0];
            let dz = b[2] - a[2];
            let r = dx.hypot(dz);
            let pitch = -((b[1] - a[1] + 0.1 + 0.008 * r * r).atan2(r)).to_degrees() as f32;
            let _ = e.set_rotation(h, (-dx.atan2(dz)).to_degrees() as f32, pitch);
            let (Some(stack), Ok(ty)) = (
                if limited{super::combat_loot::take(h,e,"minecraft:ender_pearl")}else{super::make_stack(h, "minecraft:ender_pearl")},
                Identifier::parse("minecraft:ender_pearl"),
            ) else {
                return false;
            };
            if h.spawn_projectile_from_rotation(l, &ty, &stack, 0., 1.5, 0.)
                .is_none()
            {
                if limited{super::combat_loot::refund(h,e,stack);}
                if let Ok(mut q) = self.data.lock() {
                    if let Some(s) = q.get_mut(&uuid) {
                        s.pearl = n + 40
                    }
                }
                return false;
            }
            l.swing(h, Hand::Off, true);
            sound(h, e, "minecraft:entity.ender_pearl.throw");
        } else {
            m.stop(h);
            if matches!(team(k), Some(Team::Raider | Team::Special | Team::Herobrine)) {
                m.set_target(h, None);
            }
            if action == poses::EAT {
                sound(h, e, "minecraft:entity.generic.eat");
            }
        }
        poses::send(h, e, action);
        true
    }
}
impl Elite {
    pub fn intercept(
        &self,
        h: &mut dyn ServerHost,
        e: EntityRef,
        k: &str,
        shots: &[(u32, [f64; 3], [f64; 3])],
        n: u64,
        shields: &super::tactics::Shields,
    ) -> bool {
        if !veteran(k) {
            return false;
        }
        let Some(uuid) = e.known_uuid(h) else {
            return false;
        };
        if let Ok(q) = self.data.lock() {
            if let Some(s) = q.get(&uuid) {
                if s.eat > n || s.until > n {
                    return true;
                }
                if s.guard > n {
                    return false;
                }
            }
        }
        if shots.is_empty() {
            return false;
        }
        let (Some(bb), Some(level), Some(eye), Some(m), Some(l)) = (
            e.bounding_box(h),
            e.level(h),
            e.eye_position(h),
            h.mob(e),
            h.living(e),
        ) else {
            return false;
        };
        let Some((_, id, pos)) = shots
            .iter()
            .filter_map(|&(id, p, v)| Some((super::combat_rules::incoming(p, v, bb)?, id, p)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
        else {
            return false;
        };
        if !level
            .clip(h, eye, pos, ClipBlock::Collider, ClipFluid::None)
            .is_some_and(|x| x.miss)
        {
            return false;
        }
        {
            let Ok(mut q) = self.data.lock() else {
                return false;
            };
            if q.len() >= 256 && !q.contains_key(&uuid) {
                return false;
            }
            let s = q.entry(uuid).or_default();
            s.id = e.id();
            s.last = n;
            s.shot = id;
            s.target = 0;
            s.until = n + 10;
            s.guard = n + 30;
        }
        m.look_at(h, pos);
        m.stop(h);
        let shield = l
            .equipment(h, EquipmentSlot::OffHand)
            .is_some_and(|s| super::tactics::is_shield(&s.item().id(h)));
        let mut pose = poses::PARRY;
        if shield && l.used_item_hand(h).is_none() && l.start_using_item(h, Hand::Off) {
            if shields.schedule(e.id(), Some(uuid), n + 10) {
                pose = poses::BLOCK
            } else {
                l.release_using_item(h);
            }
        }
        poses::send(h, e, pose);
        true
    }
}
