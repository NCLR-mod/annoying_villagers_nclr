use mod_api::*;
use std::sync::Mutex;
const EGG: &str = "annoying_villagers_nclr:poison_egg";
const SHOT: &str = "annoying_villagers_nclr:poison_egg_skill_projectile";
struct Cloud {
    level: LevelRef,
    at: [f64; 3],
    age: u8,
    seen: Vec<u32>,
}
#[derive(Default)]
struct Tracker {
    shots: Vec<(u32, u32, LevelRef, u64,bool)>,
    splashes: Vec<(LevelRef,[f64;3])>,
    clouds: Vec<Cloud>,
    time: u64,
}
#[derive(Default)]
pub struct Eggs {
    state: Mutex<Tracker>,
    particle: Mutex<Option<ParticleKey>>,
}
impl Eggs {
    pub fn register(&self, r: &mut dyn Registrar) {
        let k = r.particle_key("minecraft:happy_villager");
        if let Ok(mut p) = self.particle.lock() {
            *p = Some(k)
        }
    }
    pub fn click(&self, side: &mut HostSide, ev: &mut RightClickItemEvent<'_>) -> Option<Flow> {
        let HostSide::Server(h) = side else {
            return None;
        };
        let h = &mut **h;
        let potion=ev.click.stack.item().id(h)==super::diamond::POTION;let item=if potion{super::diamond::POTION}else{EGG};if ev.click.stack.item().id(h) != item {
            return None;
        }
        let p = h
            .players()
            .server_players()
            .into_iter()
            .find(|p| p.uuid() == ev.click.player)?;
        let mode = p.game_mode(h)?;
        if mode == GameMode::Spectator {
            return Some(Flow::Cancel);
        }
        let e = p.entity();
        let l = h.living(e)?;
        let level = e.level(h)?;
        let pos = e.position(h)?;
        let slot = if ev.click.hand == Hand::Main {
            EquipmentSlot::MainHand
        } else {
            EquipmentSlot::OffHand
        };
        let stack = l.equipment(h, slot)?;
        if stack.item().id(h) != item || stack.count() == 0 {
            return Some(Flow::Cancel);
        }
        if self.state.lock().ok()?.shots.len() >= 64 {
            return Some(Flow::Cancel);
        }
        let ty = Identifier::parse(if potion{super::diamond::SHOT}else{SHOT}).ok()?;
        let ammo = super::make_stack(h, item)?;
        if mode != GameMode::Creative {
            let left = if stack.count() == 1 {
                None
            } else {
                let mut rem = stack.clone();
                if rem.set_count(stack.count() - 1).is_err() {
                    return Some(Flow::Cancel);
                }
                Some(rem)
            };
            if !matches!(l.set_equipment(h, slot, left), Ok(true)) {
                return Some(Flow::Cancel);
            }
        }
        let Some(projectile) = h.spawn_projectile_from_rotation(l, &ty, &ammo, 0., if potion{0.65}else{1.5}, 1.) else {
            if mode != GameMode::Creative {
                let _ = l.set_equipment(h, slot, Some(stack));
            }
            return Some(Flow::Cancel);
        };
        if let Ok(mut s) = self.state.lock() {
            let until = s.time + 200;
            s.shots
                .push((projectile.entity().id(), e.id(), level, until,potion));
        }
        let _ = level.play_sound(
            h,
            if potion{"minecraft:entity.splash_potion.throw"}else{"minecraft:entity.egg.throw"},
            pos,
            SoundSource::Players,
            0.5,
            1.,
        );
        l.swing(h, ev.click.hand, true);
        *ev.cancellation_result = InteractionResult::SuccessServer;
        Some(Flow::Cancel)
    }
    pub fn watching(&self) -> bool {
        self.state.lock().is_ok_and(|s| !s.shots.is_empty())
    }
    pub fn impact(&self, ev: &ProjectileImpactEvent<'_>) {
        if ev.cancelled {
            return;
        }
        if let Ok(mut s) = self.state.lock() {
            if let Some(i) = s
                .shots
                .iter()
                .position(|v| v.0 == ev.projectile && v.1 == ev.owner)
            {
                let (_, _, level, _,potion) = s.shots.swap_remove(i);if potion{if s.splashes.len()<64{s.splashes.push((level,ev.at));}return}
                if super::combat_rules::toxic(s.time, ev.projectile) && s.clouds.len() < 24 {
                    s.clouds.push(Cloud {
                        level,
                        at: ev.at,
                        age: 0,
                        seen: vec![],
                    })
                }
            }
        }
    }
    pub fn tick(&self, h: &mut dyn ServerHost, n: u64) {
        let (mut clouds,spots) = {
            let Ok(mut s) = self.state.lock() else { return };
            s.time = n;
            s.shots.retain(|v| v.3 > n);
            (std::mem::take(&mut s.clouds),std::mem::take(&mut s.splashes))
        };
        let sparkle=self.particle.lock().ok().and_then(|v|*v);super::diamond::tick(h,n,spots,sparkle);if clouds.is_empty() {
            return;
        }
        let key = self.particle.lock().ok().and_then(|v| *v);
        clouds.retain_mut(|c| {
            if !c.level.is_loaded(h, c.at.map(|x| x.floor() as i32)) {
                return false;
            }
            let r = 3. - 0.05 * f64::from(c.age);
            let [x, y, z] = c.at;
            if c.age % 2 == 0 {
                if let Some(k) = key {
                    let _ = c.level.send_particles(
                        h,
                        &ParticleOptions::simple(k),
                        None,
                        c.at,
                        [r * 0.5, 0.15, r * 0.5],
                        0.,
                        8,
                    );
                }
            }
            if c.age % 5 == 0 {
                if let Some(es) =
                    c.level
                        .entities_in(h, [x - r, y - 0.3, z - r], [x + r, y + 0.6, z + r])
                {
                    for e in es.into_iter().take(24) {
                        if super::kind_of(h,e).is_some_and(|k|super::team(&k)==Some(super::Team::Players)) || c.seen.contains(&e.id()) || !super::skills::safe_target(h, e) {
                            continue;
                        }
                        let Some(p) = e.position(h) else { continue };
                        if (p[0] - x).hypot(p[2] - z) > r {
                            continue;
                        }
                        if let (Some(l), Some(key)) =
                            (h.living(e), h.effect_key("minecraft:poison"))
                        {
                            let _ =
                                l.add_effect(h, &ActiveEffect::new(key, 20, 0, false, true, true));
                            c.seen.push(e.id());
                        }
                    }
                }
            }
            c.age += 1;
            c.age < 20
        });
        if let Ok(mut s) = self.state.lock() {
            s.clouds.extend(clouds);
            s.clouds.truncate(24)
        }
    }
}
