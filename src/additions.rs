use super::{
    dist2,
    skills::{safe_target, stack_is},
    story::effect,
};
use mod_api::*;
pub const IRON: &str = "annoying_villagers_nclr:iron_golem_warrior";
const BLUE: &str = "annoying_villagers_nclr:blue_demon";
pub fn rescue(
    h: &mut dyn ServerHost,
    e: EntityRef,
    at: [f64; 3],
    near: &[(EntityRef, [f64; 3], String)],
) {
    let Some(m) = h.mob(e) else { return };
    if let Some(b) = e.passengers(h).unwrap_or_default().first().copied() {
        if super::kind_of(h, b).as_deref() != Some(BLUE) {
            return;
        }
        let Some(l) = h.living(b) else { return };
        if let (Some(hp), Some(max)) = (l.health(h), l.max_health(h)) {
            if hp >= max * 0.45 || hp <= 0. {
                b.stop_riding(h);
                return;
            }
            l.set_health(h, (hp + 2.).min(max));
            if let Some(p) = l.last_attacker(h).and_then(|a| a.position(h)) {
                let r = dist2(at, p).sqrt().max(1.);
                m.move_to(
                    h,
                    [
                        at[0] + (at[0] - p[0]) * 8. / r,
                        at[1],
                        at[2] + (at[2] - p[2]) * 8. / r,
                    ],
                    1.35,
                );
            }
        }
        return;
    }
    for (b, p, k) in near {
        if k != BLUE
            || dist2(at, *p) > 144.
            || b.vehicle(h).is_some()
            || b.tags(h)
                .unwrap_or_default()
                .iter()
                .any(|s| s == "av_saved_by_bbq")
        {
            continue;
        }
        let Some(l) = h.living(*b) else { continue };
        if l.health(h)
            .zip(l.max_health(h))
            .is_some_and(|(x, y)| x > 1. && x < y * 0.24)
        {
            if dist2(at, *p) > 4. {
                m.move_to(h, *p, 1.3);
            } else if b.start_riding(h, e, true) {
                b.add_tag(h, "av_saved_by_bbq");
            }
            break;
        }
    }
}
pub fn use_weapon(side: &mut HostSide, ev: &mut RightClickItemEvent<'_>) -> Option<Flow> {
    let HostSide::Server(host) = side else {
        return None;
    };
    let h = &mut **host;
    if ev.click.hand != Hand::Main {
        return None;
    }
    let id = ev.click.stack.item().id(h);
    let k = id.strip_prefix("annoying_villagers_nclr:")?;
    let (reach, damage, cd, launch) = match k {
        "red_steel_axe_spear_long" => (6., 6., 36, 0.14),
        "red_steel_axe_spear_middle" => (5., 7., 32, 0.18),
        "red_steel_axe_spear_short" => (4., 8., 28, 0.2),
        "red_steel_axe_forked" => (4., 6., 40, -0.55),
        "great_sword_skill" | "great_sword" => (4., 9., 60, 0.58),
        "heavy_attack_legendary_sword" => (4.5, 12., 90, 0.4),
        "blackscratcher_top" | "blackscratcher_bottom" => (3.5, 5., 25, -0.22),
        _ => return None,
    };
    let p = h
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.uuid() == ev.click.player)?;
    let e = p.entity();
    if p.has_item_cooldown(h, &id) == Some(true)
        || p.game_mode(h) == Some(GameMode::Spectator)
        || !stack_is(h, e, EquipmentSlot::MainHand, &id)
    {
        return Some(Flow::Cancel);
    }
    let level = e.level(h)?;
    let eye = e.eye_position(h)?;
    let dir = e.view_vector(h)?;
    let end = std::array::from_fn(|i| eye[i] + reach * dir[i]);
    let block = level.clip(h, eye, end, ClipBlock::Collider, ClipFluid::None)?;
    let t = level
        .ray_trace_entities(h, eye, block.location, 0.25, Some(e))?
        .into_iter()
        .filter(|x| x.distance <= reach && safe_target(h, x.entity) && !super::friends(h,e,x.entity))
        .min_by(|a, b| a.distance.total_cmp(&b.distance))?
        .entity;
    p.set_item_cooldown(h, &id, cd);
    h.living(e)?.swing(h, Hand::Main, true);
    if t.hurt(h, "minecraft:player_attack", damage, Some(e), Some(e)) == Some(true) {
        let v = if launch < 0. {
            [dir[0] * launch, 0.15, dir[2] * launch]
        } else {
            [dir[0] * 0.25, launch, dir[2] * 0.25]
        };
        t.set_velocity(h, v);
    }
    *ev.cancellation_result = InteractionResult::SuccessServer;
    Some(Flow::Cancel)
}
const BED: &str = "av_bed@";
// Existing preview saves may already have a legacy one-use protection marker.
// The actual placed Enchant Bed no longer creates that approximate marker.
pub fn save(h: &mut dyn ServerHost, ev: &LivingDeathEvent<'_>) -> Option<Flow> {
    if ev.cancelled || matches!(ev.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world") || ev.kind != "minecraft:player" {
        return None;
    }
    let p = h
        .players()
        .server_players()
        .into_iter()
        .find(|p| p.entity().id() == ev.entity)?;
    let e = p.entity();
    let t = e.tags(h)?.into_iter().find(|t| t.starts_with(BED))?;
    let mut split = t.strip_prefix(BED)?.split('@');
    if split.next()? != p.dimension(h)?.to_string() {
        return None;
    }
    let mut next = || split.next()?.parse::<f64>().ok().filter(|x| x.is_finite());
    let q = [next()?, next()?, next()?];
    if !super::story::safe_spot(h, e.level(h)?, q) {
        return None;
    }
    let l = h.living(e)?;
    if !e.remove_tag(h, &t) {
        return None;
    }
    if !l.set_health(h, 6.) {
        e.add_tag(h, &t);
        return None;
    }
    e.teleport_to(h, q, None);
    e.reset_fall_distance(h);
    e.clear_fire(h);
    effect(h, e, "minecraft:resistance", 60, 3);
    let _ = p.action_bar(h, Text::literal("附魔床保护已消耗，请重新绑定"));
    Some(Flow::Cancel)
}
pub fn flank(
    k: &str,
    at: [f64; 3],
    target: [f64; 3],
    near: &[(EntityRef, [f64; 3], String)],
) -> [f64; 3] {
    let side = match k.strip_prefix("annoying_villagers_nclr:") {
        Some("blue_villager_knight") => 1.,
        Some("green_villager_knight") => -1.,
        _ => return target,
    };
    if !near
        .iter()
        .any(|(_, p, s)| s.ends_with(":purple_villager_knight") && dist2(at, *p) < 144.)
    {
        return target;
    }
    let dx = target[0] - at[0];
    let dz = target[2] - at[2];
    let r = dx.hypot(dz).max(1.);
    [
        target[0] + side * dz / r * 1.65,
        target[1],
        target[2] - side * dx / r * 1.65,
    ]
}
pub fn spoils(k: &str, seed: u128) -> Option<&'static str> {
    let choices: &[&str] = match k.strip_prefix("annoying_villagers_nclr:")? {
        "red_villager_knight" | "villager_knight" => &[
            "red_steel_axe_forked",
            "red_steel_axe_spear_long",
            "red_steel_axe_spear_middle",
            "red_steel_axe_spear_short",
        ],
        "steve" => &["great_sword_skill"],
        "angry_steve" => &["heavy_attack_legendary_sword"],
        "jev" => &["advanced_fishing_rod", "tony_the_fishing_rod"],
        "chris" => &["blackscratcher_top", "blackscratcher_bottom"],
        "alex" => &["dnax_hooked_sword_ability"],
        "iron_golem_warrior" => &["enchant_bed_item"],
        _ => return None,
    };
    let roll = seed as u64 ^ (seed >> 64) as u64;
    if roll % 3 != 0 {
        return None;
    }
    Some(choices[(roll / 3) as usize % choices.len()])
}
