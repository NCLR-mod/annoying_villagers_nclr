use super::{Team, choreo, poses, team};
use mod_api::*;
use std::sync::Mutex;
#[derive(Default)]
pub struct Fx {
    keys: Mutex<Option<[ParticleKey; 7]>>,
    hits: Mutex<Vec<(u32, u32, bool)>>,
    echoes: Mutex<Vec<(LevelRef, [f64; 3], usize, u64)>>,
}
impl Fx {
    pub fn register(&self, r: &mut dyn Registrar) {
        let v = [
            "minecraft:crit",
            "minecraft:electric_spark",
            "minecraft:flame",
            "minecraft:portal",
            "minecraft:enchanted_hit",
            "minecraft:sweep_attack",
            "minecraft:end_rod",
        ]
        .map(|n| r.particle_key(n));
        if let Ok(mut keys) = self.keys.lock() {
            *keys = Some(v)
        }
    }
    pub fn hit(&self, e: &LivingDamagePostEvent<'_>) {
        if e.source.causing <= 0
            || e.entity <= 0
            || e.container.health_damage() <= 0.
            || e.source.causing == e.entity
        {
            return;
        }
        let melee = matches!(
            e.source.damage_type,
            "minecraft:mob_attack" | "minecraft:player_attack" | "minecraft:player_attack_sweep"
        );
        if !melee
            && !matches!(
                e.source.damage_type,
                "minecraft:magic"
                    | "minecraft:trident"
                    | "minecraft:thrown"
                    | "minecraft:arrow"
                    | "minecraft:indirect_magic"
            )
        {
            return;
        }
        if let Ok(mut q) = self.hits.lock() {
            let id = e.source.causing as u32;
            if q.len() < 12 && !q.iter().any(|v| v.0 == id) {
                q.push((id, e.entity as u32, melee))
            }
        }
    }
    pub fn tick(&self, h: &mut dyn ServerHost, n: u64) {
        let Some(keys) = self.keys.lock().ok().and_then(|g| *g) else {
            return;
        };
        let mut after = vec![];
        if let Ok(mut q) = self.echoes.lock() {
            q.retain(|v| {
                if v.3 <= n {
                    after.push(*v);
                    false
                } else {
                    true
                }
            })
        }
        for (level, at, i, _) in after {
            if level.is_loaded(h, at.map(|v| v.floor() as i32)) {
                let _ = level.send_particles_at(
                    h,
                    &ParticleOptions::simple(keys[i]),
                    None,
                    &choreo::ring(at, 1.5),
                    [0.02; 3],
                    0.015,
                    1,
                );
            }
        }
        let list = self
            .hits
            .lock()
            .map(|mut q| std::mem::take(&mut *q))
            .unwrap_or_default();
        let mut used = 0;
        for (a, b, melee) in list {
            if used >= 4 {
                break;
            }
            let (Some(e), Some(v)) = (h.entity(a), h.entity(b)) else {
                continue;
            };
            let Some(kind) = super::kind_of(h, e) else {
                continue;
            };
            let npc = team(&kind).filter(|_|kind!=super::HUMAN);
            if npc.is_none() && kind != "minecraft:player" {
                continue;
            }
            let w = h
                .living(e)
                .and_then(|l| l.equipment(h, EquipmentSlot::MainHand))
                .map(|s| s.item().id(h))
                .unwrap_or_default();
            if npc.is_none() && !w.starts_with("annoying_villagers_nclr:") {
                continue;
            }
            let (Some(level), Some(p), Some(q)) = (e.level(h), e.position(h), v.position(h)) else {
                continue;
            };
            if v.level(h) != Some(level) {
                continue;
            }
            let k = kind.rsplit(':').next().unwrap_or("");
            let heavy = w.contains("hammer") || w.ends_with("axe") || k == "sledgehammer_herobrine";
            let i = if k == "blue_demon" || w.contains("trident") || w.contains("thunder") {
                1
            } else if k == "angry_steve" || w.contains("fire") || w.contains("flame") {
                2
            } else if npc == Some(Team::Herobrine) || w.contains("obsidian") || w.contains("ender_")
            {
                3
            } else if k == "steve" || w.contains("legendary") {
                6
            } else {
                0
            };
            let style = if heavy {
                2
            } else {
                ((n / 3 + u64::from(a)) % 2) as i32
            };
            if melee && super::dist2(p, q) < 25. {
                if matches!(npc, Some(Team::Raider | Team::Special | Team::Herobrine)) {
                    poses::send(h, e, poses::STRIKE)
                }
                let _ = level.send_particles_at(
                    h,
                    &ParticleOptions::simple(keys[i]),
                    None,
                    &choreo::crescent(p, q, style),
                    [0.018; 3],
                    0.012,
                    1,
                );
                let _ = level.send_particles(
                    h,
                    &ParticleOptions::simple(keys[5]),
                    None,
                    [q[0], q[1] + 1., q[2]],
                    [0.; 3],
                    0.,
                    1,
                );
            }
            let _ = level.send_particles(
                h,
                &ParticleOptions::simple(keys[if i == 0 { 4 } else { i }]),
                None,
                [q[0], q[1] + 0.95, q[2]],
                [0.2, 0.28, 0.2],
                0.1,
                7,
            );
            if heavy || !melee {
                let _ = level.send_particles_at(
                    h,
                    &ParticleOptions::simple(keys[i]),
                    None,
                    &choreo::ring(q, 0.72),
                    [0.01; 3],
                    0.012,
                    1,
                );
                if let Ok(mut q2) = self.echoes.lock() {
                    if q2.len() < 8 {
                        q2.push((level, q, i, n + 2));
                    }
                }
            }
            used += 1;
        }
    }
}
