//! Equipment rewards and reversible player attribute bonuses.
//! Death snapshots are bounded and are used only inside the actual drops hook.
use mod_api::{
    AttributeModifier, AttributeOperation, EquipmentSlot, Flow, GameRuleValue,
    GetEquipmentDropChanceEvent, Identifier, ItemDrop, ItemStack, LivingDeathEvent,
    LivingDropsEvent, ModifierLifetime, ServerHost,
};
use std::collections::HashMap;
use std::sync::Mutex;
const NS: &str = "annoying_villagers_nclr:";
const JEV: &str = "annoying_villagers_nclr:jev";
const GUN: &str = "annoying_villagers_nclr:hook_gun";
#[derive(Clone)]
struct Snapshot {
    kind: String,
    uuid: Option<u128>,
    position: [f64; 3],
    items: Vec<ItemStack>,
    expires: u64,
}
#[derive(Default)]
struct State {
    now: u64,
    deaths: HashMap<u32, Snapshot>,
}
#[derive(Default)]
pub struct Equipment {
    state: Mutex<State>,
}
fn eligible(kind: &str, item: &str) -> bool {
    if !super::npc(kind) {
        return false;
    }
    if super::inventory_viewer::supports(kind){return item!="minecraft:air";}
    if item=="minecraft:bow"&&super::ranged_npc::supports(kind){return true;}
    if item.starts_with(NS) {
        return true;
    }
    if !item.starts_with("minecraft:") || item == "minecraft:ender_pearl" {
        return false;
    }
    let (main, head) = super::loadout(kind);
    item == main
        || Some(item) == head
        || super::other_equipment(kind)
            .iter()
            .any(|(_, id)| *id == item)
}
fn unmatched<T: PartialEq>(equipped: &[T], rolled: &[T]) -> Vec<usize> {
    let mut used = vec![false; rolled.len()];
    let mut missing = Vec::new();
    for (i, item) in equipped.iter().enumerate() {
        if let Some(j) = rolled
            .iter()
            .enumerate()
            .find_map(|(j, other)| (!used[j] && item == other).then_some(j))
        {
            used[j] = true;
        } else {
            missing.push(i);
        }
    }
    missing
}
const WEAPONS: &[&str] = &[
    "red_steel_axe_spear_long",
    "red_steel_axe_spear_short",
    "red_steel_axe_spear_middle",
    "red_steel_axe_forked",
    "heavy_attack_legendary_sword",
    "great_sword_skill",
    "dnax_hooked_sword_ability",
    "blackscratcher_bottom",
    "blackscratcher_top",
    "black_fire_sword",
    "blackscratcher",
    "blue_demon_trident",
    "blue_flame_sword",
    "captain_blade",
    "centranos_sword",
    "clow_sword",
    "crafting_table",
    "darkness_sword",
    "demoniac_voltage_reaver",
    "diamond_spear",
    "dnax_hooked_sword",
    "earth_axe",
    "ender_glaive",
    "ender_slayer_scythe",
    "exterminator_battleaxe",
    "exterminator_battleaxe_green",
    "flanker_hooked_sword",
    "giant_netherite_axe",
    "giant_red_axe",
    "great_sword",
    "hacker_sword",
    "holy_llama_hammer",
    "hook_gun",
    "iron_double_bladed_halberd",
    "iron_greataxe",
    "iron_halberd",
    "iron_twin_blade_katana",
    "jev_pencil",
    "knight_greatblade",
    "ladder",
    "legendary_sword",
    "netherite_falchion",
    "netherite_greataxe",
    "netherite_knife",
    "netherite_sabre",
    "netherite_spear",
    "null_axe",
    "null_sword",
    "null_weapon",
    "obsidian_cleaver",
    "obsidian_sledgehammer",
    "obsidian_weapon",
    "paladin_sword",
    "raider_axe",
    "red_axe",
    "red_steel_axe",
    "ruby_knight_sword",
    "ruby_sword",
    "samantha_the_killer_axe",
    "scout_sabre",
    "shadow_obsidian_pillar",
    "shadow_obsidian_sword",
    "shadow_obsidian_weapon",
    "spear_axe",
    "thunder_diamond_blade",
    "trapdoor",
    "wooden_door",
    "woopie_the_sword",
];
fn shield(id: &str) -> bool {
    matches!(
        id.strip_prefix(NS),
        Some("ender_aegis" | "gem_shield" | "heater_shield" | "netherite_shield")
    )
}
fn desired_bonuses(weapon: &str, off: &str, armor: &[&str]) -> [f64; 4] {
    let attack = if super::native_stats::ATTACK.contains(&weapon){0.}else{match weapon {
        "annoying_villagers_nclr:legendary_sword" => 2.0,
        "annoying_villagers_nclr:blue_demon_trident" => 1.0,
        "annoying_villagers_nclr:shadow_obsidian_sword"
        | "annoying_villagers_nclr:ender_glaive"
        | "annoying_villagers_nclr:ender_slayer_scythe"
        | "annoying_villagers_nclr:demoniac_voltage_reaver"
        | "annoying_villagers_nclr:obsidian_sledgehammer" => 1.5,
        _ if weapon
            .strip_prefix(NS)
            .is_some_and(|w| WEAPONS.contains(&w)) =>
        {
            1.0
        }
        _ => 0.0,
    }};
    let pieces = armor
        .iter()
        .enumerate()
        .filter(|(i, id)| id.starts_with(NS) && !super::native_stats::ARMOR.contains(id) && super::armor::armor_asset(id, *i).is_some())
        .count() as f64;
    let defense = pieces * 1.5;
    let speed = if weapon == "annoying_villagers_nclr:blue_demon_trident"
        || armor.contains(&"annoying_villagers_nclr:blue_demon_chestplate")
    {
        0.08
    } else {
        0.0
    };
    [
        attack,
        defense
            + if shield(weapon) || shield(off) {
                1.0
            } else {
                0.0
            },
        speed,
        pieces * 2.0,
    ]
}
impl Equipment {
    pub fn capture(&self, host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) {
        if !super::npc(event.kind)||event.kind==super::blue_phase::BLUE {
            return;
        }
        let Some(e) = host.entity(event.entity) else {
            return;
        };
        let (Some(level), Some(pos), Some(l)) = (e.level(host), e.position(host), host.living(e))
        else {
            return;
        };
        // Respect the world rule and fail closed if the rule is unavailable.
        if !matches!(
            level.game_rule(host, "minecraft:mob_drops"),
            Ok(Some(GameRuleValue::Bool(true)))
        ) {
            return;
        }
        let uuid = e.known_uuid(host);
        let mut items = Vec::new();
        for slot in [
            EquipmentSlot::MainHand,
            EquipmentSlot::OffHand,
            EquipmentSlot::Head,
            EquipmentSlot::Chest,
            EquipmentSlot::Legs,
            EquipmentSlot::Feet,
        ] {
            if let Some(item) = l.equipment(host, slot) {
                if eligible(event.kind, &item.item().id(host)) {
                    items.push(item);
                }
            }
        }
        items.extend(super::ranged_npc::loot_ammo(host,e,event.kind));
        items.extend(super::npc_bow::loot(host,e));
        if event.kind=="annoying_villagers_nclr:herobrine_greg"&&super::greg_escape::reward(host,e)&&!items.iter().any(|s|s.item().id(host)=="annoying_villagers_nclr:transporter_fragment"){
            if let Some(fragment)=super::make_stack(host,"annoying_villagers_nclr:transporter_fragment"){items.push(fragment);}
        }
        if event.kind == JEV && !items.iter().any(|s| s.item().id(host) == GUN) {
            if let Some(gun) = super::make_stack(host, GUN) {
                items.push(gun);
            }
        }
        if let Some(key) = uuid.and_then(|u| super::additions::spoils(event.kind, u)) {
            let id = format!("{NS}{key}");
            if !items.iter().any(|s| s.item().id(host) == id) {
                if let Some(s) = super::make_stack(host, &id) {
                    items.push(s);
                }
            }
        }
        if items.is_empty() {
            return;
        }
        if let Ok(mut s) = self.state.lock() {
            let now = s.now;
            s.deaths.retain(|_, v| v.expires > now);
            if s.deaths.len() < 128 {
                let expires = now + 200;
                s.deaths.insert(
                    event.entity,
                    Snapshot {
                        kind: event.kind.to_owned(),
                        uuid,
                        position: pos,
                        items,
                        expires,
                    },
                );
            }
        }
    }
    pub fn drop_chance(
        &self,
        host: &mut dyn ServerHost,
        event: &mut GetEquipmentDropChanceEvent<'_>,
    ) {
        if eligible(event.kind, &event.stack.item().id(host)) {
            event.chance = 1.0;
        }
    }
    pub fn drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        let snapshot = self
            .state
            .lock()
            .ok()
            .and_then(|mut s| s.deaths.remove(&event.entity));
        let Some(snapshot) = snapshot else {
            return Flow::Continue;
        };
        if snapshot.kind != event.kind {
            return Flow::Continue;
        }
        if let (Some(expected), Some(actual)) = (
            snapshot.uuid,
            host.entity(event.entity).and_then(|e| e.known_uuid(host)),
        ) {
            if expected != actual {
                return Flow::Continue;
            }
        }
        // A matching rolled item accounts for one equipped stack. Match by item key,
        // because vanilla can randomize durability on equipment as it drops.
        let equipped: Vec<_> = snapshot.items.iter().map(|item| item.item()).collect();
        let rolled: Vec<_> = event.drops.iter().map(|drop| drop.stack.item()).collect();
        let missing = unmatched(&equipped, &rolled);
        for i in missing {
            if event.drops.len() >= 128 {
                break;
            }
            event.drops.push(ItemDrop::new(
                snapshot.items[i].clone(),
                snapshot.position,
                [0.0, 0.1, 0.0],
                10,
            ));
        }
        Flow::Continue
    }
    pub fn tick(&self, host: &mut dyn ServerHost, now: u64) {
        if let Ok(mut s) = self.state.lock() {
            s.now = now;
            if now % 100 == 0 {
                s.deaths.retain(|_, v| v.expires > now);
            }
        }
        if now % 10 != 0 {
            return;
        }
        for player in host.players().server_players().into_iter().take(128) {
            let Some(l) = host.living(player.entity()) else {
                continue;
            };
            let weapon = l
                .equipment(host, EquipmentSlot::MainHand)
                .map(|x| x.item().id(host))
                .unwrap_or_default();
            let off = l
                .equipment(host, EquipmentSlot::OffHand)
                .map(|x| x.item().id(host))
                .unwrap_or_default();
            let slots = [
                EquipmentSlot::Head,
                EquipmentSlot::Chest,
                EquipmentSlot::Legs,
                EquipmentSlot::Feet,
            ];
            let armor: Vec<String> = slots
                .into_iter()
                .map(|slot| {
                    l.equipment(host, slot)
                        .map(|x| x.item().id(host))
                        .unwrap_or_default()
                })
                .collect();
            let refs: Vec<&str> = armor.iter().map(String::as_str).collect();
            super::additions::sets(host, player.entity(), &refs);
            let bonuses = desired_bonuses(&weapon, &off, &refs);
            for (i, (attribute, name, operation)) in [
                (
                    "minecraft:attack_damage",
                    "annoying_villagers_nclr:equipment_attack",
                    AttributeOperation::AddValue,
                ),
                (
                    "minecraft:armor",
                    "annoying_villagers_nclr:equipment_defense",
                    AttributeOperation::AddValue,
                ),
                (
                    "minecraft:movement_speed",
                    "annoying_villagers_nclr:equipment_speed",
                    AttributeOperation::AddMultipliedTotal,
                ),
                (
                    "minecraft:armor_toughness",
                    "annoying_villagers_nclr:equipment_toughness",
                    AttributeOperation::AddValue,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                let Ok(id) = Identifier::parse(name) else {
                    continue;
                };
                let Some(modifiers) = l.attribute_modifiers(host, attribute) else {
                    continue;
                };
                let prior = modifiers.iter().find(|m| m.id == id);
                if bonuses[i] == 0.0 {
                    if prior.is_some() {
                        let _ = l.remove_attribute_modifier(host, attribute, &id);
                    }
                    continue;
                }
                if prior.is_some_and(|m| m.amount == bonuses[i] && m.operation == operation) {
                    continue;
                }
                let _ = l.replace_attribute_modifier(
                    host,
                    attribute,
                    AttributeModifier::new(id, bonuses[i], operation),
                    ModifierLifetime::Transient,
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gear_bonuses_require_held_or_worn_mod_equipment() {
        assert_eq!(
            desired_bonuses("minecraft:diamond_sword", "", &["", "", "", ""]),
            [0., 0., 0., 0.]
        );
        assert_eq!(
            desired_bonuses(
                "annoying_villagers_nclr:blue_demon_trident",
                "",
                &["", "annoying_villagers_nclr:blue_demon_chestplate", "", ""]
            ),
            [0., 0., 0.08, 0.]
        );
        assert_eq!(
            desired_bonuses(
                "annoying_villagers_nclr:legendary_sword",
                "",
                &[
                    "annoying_villagers_nclr:ruby_helmet",
                    "annoying_villagers_nclr:ruby_chestplate",
                    "annoying_villagers_nclr:ruby_leggings",
                    "annoying_villagers_nclr:ruby_boots"
                ]
            ),
            [0., 6., 0., 8.]
        );
        assert_eq!(
            desired_bonuses("", "", &["", "minecraft:diamond_chestplate", "", ""]),
            [0., 0., 0., 0.]
        );
    }
    #[test]
    fn weapon_and_shield_coverage() {
        for w in WEAPONS {
            let id=format!("{NS}{w}");let a=desired_bonuses(&id,"",&[])[0];if super::super::native_stats::ATTACK.contains(&id.as_str()){assert_eq!(a,0.);}else{assert!(a>=1.);}
        }
        let a = "annoying_villagers_nclr:gem_shield";
        let b = "annoying_villagers_nclr:ender_aegis";
        assert_eq!(desired_bonuses(a, b, &[]), [0., 1., 0., 0.]);
        assert_eq!(
            desired_bonuses("annoying_villagers_nclr:null_weapon", a, &[]),
            [0., 1., 0., 0.]
        );
        assert_eq!(
            desired_bonuses(
                "minecraft:shield",
                "annoying_villagers_nclr:legendary_sword",
                &[]
            ),
            [0.; 4]
        );
    }
    #[test]
    fn dropped_stacks_are_counted_once_without_duplicates() {
        assert_eq!(
            unmatched(&["trident", "trident", "chest"], &["trident"]),
            vec![1, 2]
        );
        assert!(unmatched(&["trident", "chest"], &["chest", "trident"]).is_empty());
        assert_eq!(unmatched(&["gun"], &[]), vec![0]);
        assert!(unmatched::<&str>(&[], &["gun"]).is_empty());
    }
    #[test]
    fn drops_do_not_touch_other_mobs() {
        assert!(!eligible(
            "minecraft:zombie",
            "annoying_villagers_nclr:legendary_sword"
        ));
        assert!(eligible(
            "annoying_villagers_nclr:blue_demon",
            "annoying_villagers_nclr:blue_demon_trident"
        ));
        assert!(eligible(
            "annoying_villagers_nclr:player_high",
            "minecraft:diamond_sword"
        ));
        assert!(!eligible(
            "annoying_villagers_nclr:blue_demon",
            "minecraft:diamond_sword"
        ));
    }
}

#[test]
fn registered_living_loadouts_have_drops() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data/annoying_villagers_nclr/horizon");
    let mut n = 0;let mut controlled=0;
    for entry in std::fs::read_dir(base.join("entity_type")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_stem().unwrap().to_str().unwrap();
        if name.ends_with("_projectile") {
            continue;
        }
        let kind = format!("{NS}{name}");
        if matches!(kind.as_str(),super::golem_arms::KIND|super::black_fire::KIND|super::vacuum_slice::KIND)||super::hazards::controlled(&kind){assert!(!super::npc(&kind));assert!(!eligible(&kind,"minecraft:iron_ingot"));continue;}
        assert!(super::team(&kind).is_some(), "{name}");
        if super::null_weapons::is_weapon(&kind){
            assert!(!super::npc(&kind));assert!(!eligible(&kind,&kind));assert!(base.join(format!("item/{name}.json")).exists());
            controlled+=1;continue;
        }
        if matches!(kind.as_str(),super::reaper_dragons::DRAGON|super::reaper_dragons::CRYSTAL){assert!(!super::npc(&kind));continue;}
        if kind==super::null_skeletons::KIND{assert!(!super::npc(&kind));assert!(!eligible(&kind,"minecraft:diamond_sword"));continue;}
        if super::possession::corpse(&kind)||super::elite_knocked::controlled(&kind){assert!(!super::npc(&kind));continue;}
        if kind==super::BBQ||kind==super::IRON{continue}
        let (main, head) = super::loadout(&kind);
        for id in std::iter::once(main)
            .chain(head)
            .chain(super::other_equipment(&kind).into_iter().map(|(_, id)| id))
        {
            if id == "minecraft:ender_pearl" {
                continue;
            }
            assert!(eligible(&kind, id), "{name} {id}");
            if let Some(key) = id.strip_prefix(NS) {
                assert!(base.join(format!("item/{key}.json")).exists(), "{key}");
            }
        }
        n += 1;
    }
    assert_eq!(n, 37);assert_eq!(controlled,5);
}
