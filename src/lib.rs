mod player_motion;
mod player_third;
mod npc_rods;
mod hook_gun;
mod fracture_fx;
mod rig_hitbox;
mod rig_pose;
mod rig_warden;
mod npc_combo;
mod rig_combo;
mod rig_legendary;
mod weapon_fx;
mod diamond_rules;
mod diamond;
mod additions;use additions::IRON;
mod choreo;
mod fx;
mod bars;
mod poison;
mod combat_rules;
mod combat_schedule;
mod reinforcements;
mod signal_firework;
mod encounters;
mod rare_spawn;
mod progression;
mod invasion;
mod boss_phase;
mod shadow_pillars;
mod ranged_npc;
mod heart_trial;
mod greg_escape;
mod null_weapons;
mod null_skeletons;
mod player_null;
mod reaper_dragons;
mod enchanted_arrows;
mod npc_bow;
mod obsidian_blocks;
mod enchant_bed;
mod blue_phase;
mod blue_tridents;
mod blue_chest;
mod blue_combat;
mod hero_life;
mod possession;
mod rare_gear;
mod elite_knocked;
mod villager_society;
mod player_ender_eye;
mod golem_arms;
mod inventory_viewer;
mod black_fire;
mod rig_stun;
mod arsenal;
mod bedrock_extras;
mod bedrock_combat;
mod animation_cast;
mod mustard_squad;
mod universal_guard;
mod combat_loot;
mod guard_balance;
mod noninfectious;
mod combat_feedback;
mod hazards;
mod transport;
mod snake;
mod diamond_bolt;
mod earth;
mod legendary;
mod woopie;
mod legendary_awaken;
mod native_stats;
mod armor_rules;
mod ender_aegis;
mod player_dragon;
mod ground_stuck;
mod end_fire;
mod vacuum_slice;
mod blue_sauces;
mod blue_effect;
mod elite;
mod commanded;
mod blades;
mod poses;
mod tactics;
mod render;
mod character_visuals;
mod armor;
mod skills;
mod glaive_form;
mod voice_catalog;
mod dialogue;
mod story;
mod tiers;
mod equipment;
// First compatible gameplay slice. Bounded server-only combat; no Java classes or mixins.
use std::collections::{HashSet, VecDeque};
use std::sync::Mutex;
use mod_api::{ClipBlock, ClipFluid, EntityJoinLevelEvent, EntityRef, EquipmentSlot, Flow, GameMode, Hand, Hooks,
    Identifier, ItemStack, Host, HostSide, InteractionResult, Text, ServerHost, ServerTickEvent, ServerTickPhase};

const SCOUT: &str = "annoying_villagers_nclr:villager_scout";
const CAPTAIN: &str = "annoying_villagers_nclr:villager_scout_captain";
const KNIGHT: &str = "annoying_villagers_nclr:villager_knight";
const RAIDER: &str = "annoying_villagers_nclr:shadow_raider";
const ELITE: &str = "annoying_villagers_nclr:elite_raider";
const MAX_PENDING: usize = 128;
const MAX_PLAYERS: usize = 8;
const MAX_SCAN: usize = 96;
const MAX_FIGHTERS: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Team { Guard, Players, Raider, Herobrine, Special }
const BBQ:&str="annoying_villagers_nclr:bbq";
fn hostile(a:Team,b:Team)->bool{a!=b}
const HUMAN:&str="minecraft:player";
fn npc(k:&str)->bool{k!=HUMAN && k!=BBQ && !null_weapons::is_weapon(k) && k!=null_skeletons::KIND && !possession::corpse(k) && !elite_knocked::controlled(k) && !matches!(k,reaper_dragons::DRAGON|reaper_dragons::CRYSTAL) && team(k).is_some()}
fn team(kind: &str) -> Option<Team> {
    if let Some(t)=animation_cast::team(kind){return Some(t)}
    if elite_knocked::controlled(kind)||possession::corpse(kind)||skills::is_boss(kind)||null_weapons::is_weapon(kind)||(kind==null_skeletons::KIND||matches!(kind,reaper_dragons::DRAGON|reaper_dragons::CRYSTAL)){return Some(Team::Herobrine);}
    if bedrock_extras::guard(kind){return Some(Team::Guard);}
    if bedrock_extras::raider(kind){return Some(Team::Raider);}
    match kind { IRON | SCOUT | CAPTAIN | KNIGHT |
        "annoying_villagers_nclr:red_villager_knight" |
        "annoying_villagers_nclr:blue_villager_knight" |
        "annoying_villagers_nclr:green_villager_knight" |
        "annoying_villagers_nclr:purple_villager_knight" => Some(Team::Guard),
        "annoying_villagers_nclr:player_low" | "annoying_villagers_nclr:player_mid" |
        "annoying_villagers_nclr:player_high" => Some(Team::Players),
        RAIDER | ELITE => Some(Team::Raider),
        BBQ | "annoying_villagers_nclr:blue_demon" | "annoying_villagers_nclr:angry_steve" => Some(Team::Special),
        HUMAN | "annoying_villagers_nclr:steve" | "annoying_villagers_nclr:alex" | "annoying_villagers_nclr:chris" | "annoying_villagers_nclr:jev" => Some(Team::Players), _=>None }
}
fn team_for(h:&dyn ServerHost,e:EntityRef,k:&str)->Option<Team>{if k==reaper_dragons::DRAGON{if let Some(u)=player_dragon::owner(h,e){return Some(if h.entity_by_uuid(mod_api::EntityUuid(u)).is_some_and(|o|villager_society::disguise(h,o)){Team::Guard}else{Team::Players})}}if villager_society::disguise(h,e)||villager_society::ally_mount(h,e){Some(Team::Guard)}else{team(k)}}
fn vanilla_hostile(h:&dyn Host,k:&str)->bool{
    k.starts_with("minecraft:")&&(vanilla_monster(k)||h.entity_type_is_enemy(k))
}
fn vanilla_monster(k:&str)->bool{
    matches!(k,"minecraft:zombie"|"minecraft:zombie_villager"|"minecraft:husk"|"minecraft:drowned"|"minecraft:skeleton"|"minecraft:stray"|"minecraft:bogged"|"minecraft:parched"|"minecraft:wither_skeleton"|"minecraft:creeper"|"minecraft:spider"|"minecraft:cave_spider"|"minecraft:witch"|"minecraft:phantom"|"minecraft:slime"|"minecraft:magma_cube"|"minecraft:blaze"|"minecraft:breeze"|"minecraft:ghast"|"minecraft:silverfish"|"minecraft:endermite"|"minecraft:guardian"|"minecraft:elder_guardian"|"minecraft:pillager"|"minecraft:vindicator"|"minecraft:evoker"|"minecraft:illusioner"|"minecraft:ravager"|"minecraft:vex"|"minecraft:hoglin"|"minecraft:zoglin"|"minecraft:piglin_brute"|"minecraft:shulker"|"minecraft:warden"|"minecraft:wither"|"minecraft:ender_dragon"|"minecraft:creaking")
}
fn golem_actor(k:&str)->bool{k==IRON||bedrock_extras::golem(k)||animation_cast::golem(k)}
fn manual_actor(k:&str)->bool{golem_actor(k)||animation_cast::manual(k)||bedrock_extras::raider(k)||matches!(team(k),Some(Team::Guard|Team::Players))}
fn friends(h:&dyn ServerHost,a:EntityRef,b:EntityRef)->bool{
 if commanded::friendly(h,a,b){return true}
 let (ka,kb)=(kind_of(h,a),kind_of(h,b));
 if let Some((ka,kb))=ka.as_deref().zip(kb.as_deref()){
  if animation_cast::hard_allies(ka,kb){return true}
  if (animation_cast::manual(ka)&&vanilla_hostile(h,kb))||(animation_cast::manual(kb)&&vanilla_hostile(h,ka)){return false}
  if let Some(v)=animation_cast::friendly(ka,kb){return v}
 }
 match (ka.as_deref().and_then(|k|team_for(h,a,k)),kb.as_deref().and_then(|k|team_for(h,b,k))){(Some(x),Some(y))=>x==y,_=>tactics::allied(ka,kb)}
}
fn target_eligible(h:&dyn ServerHost,attacker:&str,side:Team,tier:Option<tiers::Tier>,target:&str,faction:Option<Team>,retaliated:bool,player_attackable:bool,d2:f64)->bool{
 if !d2.is_finite()||target=="minecraft:armor_stand"||(target==HUMAN&&!player_attackable){return false}
 if animation_cast::hard_allies(attacker,target){return false}
 let vanilla_enemy=faction.is_none()&&vanilla_hostile(h,target);
 // Animation characters retain canon allies, but should fight vanilla monsters
 // rather than blindly excluding every entity without a mod faction.
 if animation_cast::manual(attacker)&&vanilla_enemy{return true}
 animation_cast::enemy(attacker,target,retaliated).unwrap_or_else(||bedrock_extras::extra_enemy(attacker,target)||enemy_candidate(side,tier,faction,vanilla_enemy,retaliated,target==HUMAN,player_attackable,d2))
}
// One eligibility policy for selecting new enemies and abandoning old native AI targets.
fn enemy_candidate(side:Team,tier:Option<tiers::Tier>,faction:Option<Team>,vanilla_enemy:bool,retaliated:bool,is_player:bool,player_attackable:bool,d2:f64)->bool {
    if !d2.is_finite() || (is_player&&!player_attackable) {return false;}
    if let Some(t)=tier {
        return tiers::willing(t,faction,vanilla_enemy,retaliated,is_player,player_attackable,d2);
    }
    if faction.is_none() && (vanilla_enemy||retaliated){return true;}
    match side {
        Team::Guard|Team::Players => faction.is_some_and(|b|hostile(side,b)) || (faction.is_none()&&vanilla_enemy),
        Team::Raider|Team::Herobrine|Team::Special => faction.is_some_and(|b|hostile(side,b)) || (is_player&&player_attackable),
    }
}
#[test]
fn faction_enemy_policy_keeps_creative_and_allies_safe() {
    for side in [Team::Guard,Team::Players,Team::Raider,Team::Herobrine,Team::Special] {
        assert!(!enemy_candidate(side,None,Some(Team::Players),false,true,true,false,9.));
        assert!(!enemy_candidate(side,None,Some(side),false,true,false,false,9.));
    }
    assert!(enemy_candidate(Team::Guard,None,None,true,false,false,false,9.));
    assert!(enemy_candidate(Team::Herobrine,None,None,true,false,false,false,9.));
    assert!(vanilla_monster("minecraft:zombie"));assert!(vanilla_monster("minecraft:skeleton"));assert!(!vanilla_monster("minecraft:villager"));
    assert!(enemy_candidate(Team::Herobrine,None,Some(Team::Guard),false,false,false,false,9.));
    assert!(enemy_candidate(Team::Raider,None,Some(Team::Players),false,false,true,true,9.));
    assert!(!enemy_candidate(Team::Players,Some(tiers::Tier::High),Some(Team::Players),false,true,true,true,9.));
    assert!(!enemy_candidate(Team::Guard,None,Some(Team::Raider),false,false,false,false,f64::NAN));
}

fn loadout(kind:&str)->(&'static str,Option<&'static str>){
    if let Some(kit)=animation_cast::kit(kind){return kit;}
    if let Some(kit)=bedrock_extras::loadout(kind){return kit;}
    if skills::is_boss(kind){
        return match kind{
            "annoying_villagers_nclr:null"=>("annoying_villagers_nclr:null_weapon",None),
            "annoying_villagers_nclr:herobrine_clone"=>("annoying_villagers_nclr:obsidian_weapon",None),
            "annoying_villagers_nclr:shadow_herobrine_clone"=>("annoying_villagers_nclr:shadow_obsidian_pillar",None),
            "annoying_villagers_nclr:transporter_herobrine_clone"=>("annoying_villagers_nclr:transporter_fragment",None),
            "annoying_villagers_nclr:herobrine_greg"=>("minecraft:air",Some("annoying_villagers_nclr:broken_diamond_helmet")),
            "annoying_villagers_nclr:herobrine_7"=>("annoying_villagers_nclr:shadow_obsidian_weapon",None),
            "annoying_villagers_nclr:reaper_herobrine"=>("annoying_villagers_nclr:ender_slayer_scythe",None),
            "annoying_villagers_nclr:swordsman_herobrine"=>("annoying_villagers_nclr:demoniac_voltage_reaver",None),
            "annoying_villagers_nclr:glaive_herobrine"=>("annoying_villagers_nclr:ender_glaive",None),
            "annoying_villagers_nclr:sledgehammer_herobrine"=>("annoying_villagers_nclr:obsidian_sledgehammer",None),
            "annoying_villagers_nclr:aegis_herobrine"=>("annoying_villagers_nclr:ender_aegis",None),
            "annoying_villagers_nclr:armored_herobrine"=>("annoying_villagers_nclr:shadow_obsidian_sword",Some("annoying_villagers_nclr:herobrine_obsidian_diamond_helmet")),
            _=>("annoying_villagers_nclr:shadow_obsidian_sword",None)
        }
    }
    match kind {
        SCOUT=>("minecraft:iron_sword",Some("annoying_villagers_nclr:villager_scout_helmet_fix")),
        CAPTAIN=>("minecraft:diamond_sword",Some("annoying_villagers_nclr:villager_scout_helmet_fix")),
        KNIGHT|"annoying_villagers_nclr:red_villager_knight"=>("annoying_villagers_nclr:red_steel_axe",Some("annoying_villagers_nclr:red_villager_knight_helmet_fix")),
        "annoying_villagers_nclr:blue_villager_knight"=>("annoying_villagers_nclr:diamond_spear",Some("annoying_villagers_nclr:blue_villager_knight_helmet_fix")),
        "annoying_villagers_nclr:green_villager_knight"=>("annoying_villagers_nclr:exterminator_battleaxe_green",Some("annoying_villagers_nclr:green_villager_knight_helmet_fix")),
        "annoying_villagers_nclr:purple_villager_knight"=>("annoying_villagers_nclr:netherite_spear",Some("annoying_villagers_nclr:purple_villager_knight_helmet_fix")),
        "annoying_villagers_nclr:player_low"=>("minecraft:stone_sword",None),
        "annoying_villagers_nclr:player_mid"=>("minecraft:iron_sword",Some("minecraft:iron_helmet")),
        "annoying_villagers_nclr:player_high"=>("minecraft:diamond_sword",Some("minecraft:diamond_helmet")),
        "annoying_villagers_nclr:blue_demon"=>("annoying_villagers_nclr:blue_demon_trident",None),
        "annoying_villagers_nclr:angry_steve"=>("annoying_villagers_nclr:legendary_sword",None),
        "annoying_villagers_nclr:steve"=>("minecraft:diamond_sword",None),
        "annoying_villagers_nclr:alex"=>("minecraft:diamond_axe",None),
        "annoying_villagers_nclr:chris"=>("annoying_villagers_nclr:netherite_sabre",None),
        "annoying_villagers_nclr:jev"=>("annoying_villagers_nclr:jev_pencil",Some("annoying_villagers_nclr:jev_glasses")),
        ELITE=>("annoying_villagers_nclr:netherite_greataxe",Some("minecraft:netherite_helmet")),
        _=>("annoying_villagers_nclr:iron_greataxe",None)
    }
}
fn other_equipment(kind:&str)->Vec<(EquipmentSlot,&'static str)>{
    if let Some(gear)=bedrock_extras::gear(kind){return gear;}
    use EquipmentSlot::{OffHand,Chest,Legs,Feet};
    match kind{
        "annoying_villagers_nclr:armored_herobrine"=>vec![(Chest,"annoying_villagers_nclr:herobrine_obsidian_diamond_chestplate")],
        "annoying_villagers_nclr:herobrine_greg"=>vec![(Chest,"annoying_villagers_nclr:broken_diamond_chestplate"),(Legs,"annoying_villagers_nclr:broken_diamond_leggings"),(Feet,"annoying_villagers_nclr:broken_diamond_boots")],
        SCOUT=>vec![(Chest,"annoying_villagers_nclr:classic_golden_chestplate"),(Legs,"annoying_villagers_nclr:classic_golden_leggings"),(Feet,"annoying_villagers_nclr:classic_golden_boots")],
        CAPTAIN=>vec![(OffHand,"minecraft:ender_pearl"),(Chest,"minecraft:diamond_chestplate"),(Legs,"minecraft:diamond_leggings"),(Feet,"minecraft:diamond_boots")],
        "annoying_villagers_nclr:player_low"=>vec![(Chest,"minecraft:iron_chestplate")],
        "annoying_villagers_nclr:player_mid"=>vec![(Chest,"minecraft:iron_chestplate"),(Legs,"minecraft:iron_leggings"),(Feet,"minecraft:iron_boots")],
        "annoying_villagers_nclr:player_high"=>vec![(OffHand,"minecraft:shield"),(Chest,"minecraft:diamond_chestplate"),(Legs,"minecraft:diamond_leggings"),(Feet,"minecraft:diamond_boots")],
        "annoying_villagers_nclr:blue_demon"=>vec![(OffHand,"annoying_villagers_nclr:blue_demon_trident"),(Chest,"annoying_villagers_nclr:blue_demon_chestplate")],
        // Ep20: Grave fights bareheaded in an actual diamond chestplate.
        // Spawn gear uses the normal enchantment/drop path; old mobs retain gear.
        animation_cast::GRAVE=>vec![(Chest,"minecraft:diamond_chestplate")],
        "annoying_villagers_nclr:jev"=>vec![(OffHand,"annoying_villagers_nclr:jev_book")],
        "annoying_villagers_nclr:alex"|"annoying_villagers_nclr:chris"=>vec![(OffHand,"minecraft:ender_pearl")],
        _=>{
            let chest=match kind{
               KNIGHT|"annoying_villagers_nclr:red_villager_knight"=>"annoying_villagers_nclr:red_villager_knight_chestplate",
               "annoying_villagers_nclr:blue_villager_knight"=>"annoying_villagers_nclr:blue_villager_knight_chestplate",
               "annoying_villagers_nclr:green_villager_knight"=>"annoying_villagers_nclr:green_villager_knight_chestplate",
               "annoying_villagers_nclr:purple_villager_knight"=>"annoying_villagers_nclr:purple_villager_knight_chestplate",
               _=>return Vec::new()
            };
            vec![(OffHand,"minecraft:ender_pearl"),(Chest,chest),(Legs,"annoying_villagers_nclr:villager_knight_leggings"),(Feet,"annoying_villagers_nclr:villager_knight_boots")]
        }
    }
}
fn strike_damage(kind: &str) -> f32 { if let Some(p)=guard_balance::profile(kind){return p.damage;} if let Some(d)=animation_cast::damage(kind){return d} if let Some(t)=tiers::tier(kind){return tiers::damage(t)} match kind { IRON=>13., bedrock_extras::AXE_GOLEM=>17., bedrock_extras::ENCHANT_GOLEM=>15., bedrock_extras::SQUALL=>14., bedrock_extras::BLUE_KNIGHT=>9., bedrock_extras::MAGE=>4., bedrock_extras::IGNITER=>5., bedrock_extras::GUARD=>8., bedrock_extras::COPPER_SCOUT=>5., bedrock_extras::IRON_SCOUT=>6., bedrock_extras::ARCHER=>4., "annoying_villagers_nclr:steve"=>9.,k if k.ends_with("_villager_knight")=>7., SCOUT=>4.0, CAPTAIN=>7.0, KNIGHT=>9.0, ELITE=>10.0, _=>6.0 } }
fn dist2(a: [f64;3], b: [f64;3]) -> f64 { let d=[a[0]-b[0],a[1]-b[1],a[2]-b[2]]; d.iter().map(|x|x*x).sum() }
// NCLR API 1 has no fractional collision-resolved move_self. For flying
// controlled entities, sweep their bounds over small loaded steps, then
// use the engine's checked teleport (which carries a vehicle's passengers).
fn compat_fly_step(h:&mut dyn ServerHost,e:EntityRef,delta:[f64;3])->bool{
    let (Some(at),Some(level),Some(bb))=(e.position(h),e.level(h),e.bounding_box(h))else{return false};
    let distance=delta.iter().map(|v|v*v).sum::<f64>().sqrt();
    if !distance.is_finite()||distance>4.||distance<0.001||e.vehicle(h).is_some(){return false}
    let steps=(distance/0.2).ceil() as usize;
    let mut destination=at;
    for i in 1..=steps{
        let d=delta.map(|x|x*i as f64/steps as f64);
        let q:[f64;3]=std::array::from_fn(|j|at[j]+d[j]);
        let bounds=[bb[0][0]+d[0]+0.001,bb[0][1]+d[1]+0.001,bb[0][2]+d[2]+0.001,bb[1][0]+d[0]-0.001,bb[1][1]+d[1]-0.001,bb[1][2]+d[2]-0.001];
        if !level.is_loaded(h,q.map(|v|v.floor() as i32))||level.has_collisions(h,bounds)!=Some(false){break}
        destination=q;
    }
    if dist2(at,destination)<0.000001{return false}
    e.teleport_to(h,destination,None)
}
fn kind_of(host: &dyn mod_api::Host, ent: EntityRef) -> Option<String> { ent.kind(host).map(|k|k.id(host)) }
fn make_stack(host: &dyn mod_api::Host, id: &str) -> Option<ItemStack> { host.item_key(&Identifier::parse(id).ok()?).map(ItemStack::of) }

#[derive(Default)]
struct VillageCombat { player_motion:player_motion::PlayerMotion, player_third:player_third::PlayerThird, npc_rods:std::sync::Arc<npc_rods::NpcRods>,npc_combo:npc_combo::Combos, legendary_fx:std::sync::Arc<rig_legendary::Fx>, weapon_fx:std::sync::Arc<weapon_fx::Fx>,fracture_fx:std::sync::Arc<fracture_fx::Fx>,hook_gun:std::sync::Arc<hook_gun::HookGun>, progression:progression::Progression, reinforcements:reinforcements::Reinforcements, bedrock_combat:bedrock_combat::Combat, animation_cast:animation_cast::Combat, universal_guard:universal_guard::Defenses, signals:signal_firework::SignalFirework, phases:boss_phase::BossPhases, shadow:shadow_pillars::ShadowPillars, ranged:ranged_npc::RangedNpc, heart:heart_trial::HeartTrial, greg:greg_escape::GregEscape, null_arms:null_weapons::NullWeapons, null_hole:hazards::NullHole, transport:transport::Transport, snakes:snake::Snakes, diamond_bolt:diamond_bolt::DiamondBolt, earth:earth::Earth, legendary:legendary::Legendary,woopie:woopie::Woopie, null_skeletons:null_skeletons::NullSkeletons, player_null:player_null::PlayerNull, reaper_dragons:reaper_dragons::ReaperDragons, enchanted_arrows:enchanted_arrows::EnchantedArrows, obsidian_blocks:obsidian_blocks::ObsidianBlocks, blue_phase:blue_phase::BluePhase, blue_tridents:blue_tridents::BlueTridents, blue_chest:blue_chest::BlueChest, blue_combat:blue_combat::BlueCombat, hero_life:hero_life::HeroLife, possession:possession::Possession, rare_gear:rare_gear::RareGear, elite_knocked:elite_knocked::EliteKnocked, blue_sauces:blue_sauces::BlueSauces, ender_eye:player_ender_eye::Eye, golem_arms:golem_arms::GolemArms, inventory_viewer:inventory_viewer::Viewer, black_fire:black_fire::BlackFire, stun:rig_stun::Stuns, arsenal:arsenal::Arsenal, aegis:ender_aegis::EnderAegis, player_dragon:player_dragon::PlayerDragons, ground_stuck:ground_stuck::GroundStuck, electrify:blue_effect::Electrify, melee:combat_schedule::MeleeCadence, fx:fx::Fx, eggs:poison::Eggs, elite:elite::Elite, blades:blades::Blades, shields:tactics::Shields, pending: Mutex<VecDeque<(u32, String)>>, skins: render::SkinRenderers, skills: skills::Skills, story: story::Story, equipment: equipment::Equipment }

#[mod_api::horizon_mod]
impl Hooks for VillageCombat {
    fn server_about_to_start(&self,_:&mut dyn ServerHost,_:&mut mod_api::ServerAboutToStartEvent){poses::reset_server();dialogue::reset();self.melee.reset();self.hook_gun.reset();self.npc_rods.reset();self.npc_combo.reset();self.progression.reset();self.signals.reset();self.bedrock_combat.reset();self.animation_cast.reset();self.universal_guard.reset();self.phases.reset();self.shadow.reset();self.ranged.reset();self.heart.reset();self.greg.reset();self.null_arms.reset();self.null_hole.reset();self.transport.reset();self.snakes.reset();self.diamond_bolt.reset();self.earth.reset();self.legendary.reset();self.woopie.reset();self.null_skeletons.reset();self.player_null.reset();self.reaper_dragons.reset();self.enchanted_arrows.reset();self.obsidian_blocks.reset();self.blue_phase.reset();self.blue_tridents.reset();self.blue_chest.reset();self.blue_combat.reset();self.hero_life.reset();self.possession.reset();self.rare_gear.reset();self.elite_knocked.reset();self.blue_sauces.reset();self.ender_eye.reset();self.golem_arms.reset();self.inventory_viewer.reset();self.blades.orders.reset();self.black_fire.reset();self.stun.reset();self.arsenal.reset();self.aegis.reset();self.player_dragon.reset();self.ground_stuck.reset();self.electrify.reset();self.skills.vacuum.reset();}
    fn server_stopped(&self,_:&mut dyn ServerHost,_:&mut mod_api::ServerStoppedEvent){poses::reset_server();dialogue::reset();self.melee.reset();self.hook_gun.reset();self.npc_rods.reset();self.npc_combo.reset();self.progression.reset();self.signals.reset();self.bedrock_combat.reset();self.animation_cast.reset();self.universal_guard.reset();self.phases.reset();self.shadow.reset();self.ranged.reset();self.heart.reset();self.greg.reset();self.null_arms.reset();self.null_hole.reset();self.transport.reset();self.snakes.reset();self.diamond_bolt.reset();self.earth.reset();self.legendary.reset();self.woopie.reset();self.null_skeletons.reset();self.player_null.reset();self.reaper_dragons.reset();self.enchanted_arrows.reset();self.obsidian_blocks.reset();self.blue_phase.reset();self.blue_tridents.reset();self.blue_chest.reset();self.blue_combat.reset();self.hero_life.reset();self.possession.reset();self.rare_gear.reset();self.elite_knocked.reset();self.blue_sauces.reset();self.ender_eye.reset();self.golem_arms.reset();self.inventory_viewer.reset();self.blades.orders.reset();self.black_fire.reset();self.stun.reset();self.arsenal.reset();self.aegis.reset();self.player_dragon.reset();self.ground_stuck.reset();self.electrify.reset();self.skills.vacuum.reset();}
    fn player_changed_dimension(&self,h:&mut dyn ServerHost,e:&mut mod_api::PlayerChangedDimensionEvent<'_>){self.progression.dimension(h,e);}
 fn play_level_sound_at_entity(&self,h:mod_api::HostSide,e:&mut mod_api::PlayLevelSoundAtEntityEvent<'_>)->Flow{
 let response=match &h{mod_api::HostSide::Server(s)=>combat_feedback::entity(&**s,e.entity,e.sound),mod_api::HostSide::Client(c)=>combat_feedback::entity(*c,e.entity,e.sound)};if let Some(flow)=response{return flow}
 if !elite::ambient(&e.sound.to_string()){return Flow::Continue}
 let skip=match h{mod_api::HostSide::Server(s)=>elite::muted(s,e.entity),mod_api::HostSide::Client(c)=>elite::muted(c,e.entity)};
 if skip{Flow::Cancel}else{Flow::Continue}
 }
 fn play_level_sound_at_position(&self,h:mod_api::HostSide,e:&mut mod_api::PlayLevelSoundAtPositionEvent<'_>)->Flow{
 let response=match &h{mod_api::HostSide::Server(s)=>combat_feedback::position(&**s,e.level,e.position,e.sound),mod_api::HostSide::Client(c)=>combat_feedback::position(*c,e.level,e.position,e.sound)};if let Some(flow)=response{return flow}
 if !elite::ambient(&e.sound.to_string()){return Flow::Continue}
 let skip=match h{mod_api::HostSide::Server(s)=>elite::at(s,e.level,e.position),mod_api::HostSide::Client(c)=>elite::at(c,e.level,e.position)};
 if skip{Flow::Cancel}else{Flow::Continue}
 }
 fn living_incoming_damage(&self,h:&mut dyn mod_api::LevelRandomHost,e:&mut mod_api::LivingIncomingDamageEvent<'_>)->Flow{if self.npc_combo.duplicate_damage(e)||self.npc_rods.duplicate_damage(e)||self.npc_combo.protection.blocks_summon_melee(h,e){return Flow::Cancel}if (matches!(e.kind,golem_arms::KIND|black_fire::KIND|vacuum_slice::KIND)||hazards::controlled(e.kind))&&!matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world"){return Flow::Cancel}if self.npc_combo.protection.blocks(h,e.entity,e.kind,e.source.damage_type){self.universal_guard.incoming(e,true);return Flow::Cancel}if self.stun.block(e)||self.player_dragon.defend(e)||self.null_hole.defend(e){self.universal_guard.incoming(e,true);return Flow::Cancel}if matches!(self.elite_knocked.defend(e),Flow::Cancel)||matches!(self.blue_combat.defend(e),Flow::Cancel)||matches!(self.blue_phase.defend(e),Flow::Cancel)||matches!(self.enchanted_arrows.defend(e),Flow::Cancel)||matches!(self.phases.defend(e),Flow::Cancel)||matches!(self.greg.defend(e),Flow::Cancel)||matches!(self.null_arms.defend(h,e),Flow::Cancel)||matches!(self.null_skeletons.defend(h,e),Flow::Cancel)||matches!(self.reaper_dragons.defend(e),Flow::Cancel)||matches!(self.shadow.defend(h,e),Flow::Cancel){self.universal_guard.incoming(e,true);Flow::Cancel}else{let r=self.elite.defend(e);self.universal_guard.incoming(e,matches!(r,Flow::Cancel));r}}

    fn register(&self,registrar:&mut dyn mod_api::Registrar,ctx:&mod_api::RegistrationContext){self.player_motion.register(ctx);self.blue_sauces.register(registrar);self.blue_phase.register(registrar);self.blue_tridents.register(registrar);self.null_hole.register(registrar);self.transport.register(registrar);self.snakes.register(registrar);self.diamond_bolt.register(registrar);self.earth.register(registrar);self.legendary.register(registrar);self.blue_chest.register(registrar);self.blue_combat.register(registrar);self.possession.register(registrar);self.rare_gear.register(registrar);self.inventory_viewer.register(registrar);self.black_fire.register(registrar);self.aegis.register(registrar);self.player_dragon.register(registrar);self.ground_stuck.register(registrar);end_fire::register(registrar);self.elite_knocked.register(registrar);enchant_bed::register(registrar);self.obsidian_blocks.register(registrar);self.enchanted_arrows.register(registrar);self.reaper_dragons.register(registrar);self.reinforcements.register(registrar);self.bedrock_combat.register(registrar);self.animation_cast.register(registrar);self.universal_guard.register(registrar);self.weapon_fx.register(registrar);self.legendary_fx.register(registrar);self.fracture_fx.register(registrar);self.hook_gun.register(registrar);self.npc_rods.register(registrar);self.phases.register(registrar);self.greg.register(registrar);self.fx.register(registrar);self.eggs.register(registrar);self.blades.register(registrar);self.skins.poses.register(registrar);self.skills.register(registrar);self.story.register(registrar);}
    fn critical_hit(&self,h:&mut dyn ServerHost,event:&mut mod_api::CriticalHitEvent<'_>){self.earth.critical(h,event);self.stun.critical(h,event);}
    fn server_stopping(&self,h:&mut dyn ServerHost,_:&mut mod_api::ServerStoppingEvent){self.hook_gun.stopping(h);self.npc_rods.stopping(h);self.story.stop_player_rods();self.stun.stopping(h);self.arsenal.stopping(h);}
    fn attack_entity(&self,h:&mut dyn ServerHost,e:&mut mod_api::AttackEntityEvent<'_>)->Flow{if matches!(self.earth.attack(h,e),Flow::Cancel){return Flow::Cancel}if matches!(self.player_dragon.attack(h,e,&self.reaper_dragons,&self.transport),Flow::Cancel){return Flow::Cancel}if matches!(self.snakes.attack(h,e,&self.transport),Flow::Cancel){return Flow::Cancel}self.golem_arms.attack(h,e)}
    fn player_input(&self,_:&mut dyn ServerHost,e:&mut mod_api::PlayerInputEvent<'_>){self.player_dragon.input(e);}
    fn living_shield_block(&self,_:&mut dyn mod_api::LevelRandomHost,e:&mut mod_api::LivingShieldBlockEvent<'_>){self.golem_arms.shield(e);self.aegis.blocked(e);self.universal_guard.shield(e);}
    fn living_damage_post(&self,_:&mut dyn mod_api::LevelRandomHost,event:&mut mod_api::LivingDamagePostEvent<'_>){if !self.ground_stuck.anchored(event.entity as u32){self.stun.post(event,self.npc_combo.critical_target(event));}self.fx.hit(event);self.blades.hit(event);self.skills.damage_post(event);self.phases.hit(event);self.greg.hit(event);self.player_null.hit(event);self.blue_phase.hit(event);self.blue_chest.hit(event);self.rare_gear.damage_post(event);}
    fn living_change_target(&self,h:&dyn Host,e:&mut mod_api::LivingChangeTargetEvent<'_>)->Flow{commanded::target_change(h,e);if kind_of(h,e.mob.entity()).is_some_and(|k|golem_actor(&k)||animation_cast::manual(&k)||bedrock_extras::raider(&k)){*e.new_target=None;}Flow::Continue}
    fn mob_effect_remove(&self,h:&mut dyn ServerHost,e:&mut mod_api::MobEffectRemoveEvent)->Flow{self.ground_stuck.removed(h,e);Flow::Continue}
    fn mob_effect_applicable(&self,h:&mut dyn ServerHost,e:&mut mod_api::MobEffectApplicableEvent)->Option<mod_api::EffectApplicable>{if e.effect.id(h)==commanded::EFFECT&&!kind_of(h,e.entity.entity()).is_some_and(|k|commanded::allowed(&k)){return Some(mod_api::EffectApplicable::Deny)}if kind_of(h,e.entity.entity()).as_deref()==Some(blue_phase::BLUE)&&e.effect.id(h)!="minecraft:glowing"&&e.effect.category(h).is_some_and(|v|v!=mod_api::EffectCategory::Beneficial){Some(mod_api::EffectApplicable::Deny)}else{None}}
    fn should_apply_effect_tick_this_tick(&self,h:&dyn mod_api::Host,e:&mut mod_api::ShouldApplyEffectTickThisTickEvent){blue_effect::should(h,e);possession::should(h,e);commanded::should(h,e);ground_stuck::should(h,e);end_fire::should(h,e);}
    fn apply_effect_tick(&self,h:&dyn mod_api::Host,e:&mut mod_api::ApplyEffectTickEvent<'_>){self.electrify.observe(h,e);possession::tick_effect(h,e);self.blades.orders.observe(h,e);self.ground_stuck.observe(h,e);end_fire::tick(h,e);}
    fn living_damage_pre(&self,h:&mut dyn mod_api::LevelRandomHost,event:&mut mod_api::LivingDamagePreEvent<'_>){if self.npc_combo.protection.blocks(h,event.entity,event.kind,event.source.damage_type){event.container.set_new_damage(0.);return}self.blue_phase.pre(event);self.hero_life.pre(event);self.elite_knocked.pre(event);self.ground_stuck.pre(event);}
    fn ender_pearl_teleport(&self,h:&mut dyn ServerHost,e:&mut mod_api::EnderPearlTeleportEvent<'_>)->Flow{self.ground_stuck.pearl(h,e);Flow::Continue}
    fn living_use_totem(&self,_:&mut dyn mod_api::LevelRandomHost,e:&mut mod_api::LivingUseTotemEvent<'_>)->Flow{self.hero_life.totem(e);Flow::Continue}
    fn living_death(&self,host:&mut dyn ServerHost,event:&mut mod_api::LivingDeathEvent<'_>)->Flow{
        self.npc_combo.forget_entity(event.entity);
        if npc_combo::supports_actor(event.kind){if let Some(o)=host.entity(event.entity){self.npc_combo.protection.stop(host,o);}}
        if npc_rods::supports(event.kind){if let Some(e)=host.entity(event.entity){let now=e.level(host).and_then(|l|l.game_time(host)).unwrap_or(0).max(0)as u64;let _=self.npc_rods.pause(host,e,now);}}
        if let Some(f)=enchant_bed::save(host,event).or_else(||additions::save(host,event)){return f}
        if matches!(self.hero_life.death(host,event),Flow::Cancel){return Flow::Cancel}
        if matches!(self.blue_phase.death(host,event),Flow::Cancel){return Flow::Cancel}
        if matches!(self.story.death(host,event),Flow::Cancel){return Flow::Cancel}
        if matches!(self.phases.death(host,event),Flow::Cancel){return Flow::Cancel}
        if matches!(self.greg.death(host,event),Flow::Cancel){return Flow::Cancel}
        let result=self.skills.death(host,event,self.progression.current());
        if !matches!(result,Flow::Cancel){mustard_squad::died(host,event);villager_society::death(host,event);self.signals.captain_death(host,event);self.elite_knocked.death(host,event);self.possession.death(host,event);if let Some(e)=host.entity(event.entity){combat_loot::ensure(host,e,event.kind);}self.equipment.capture(host,event);rare_spawn::death(host,event);self.heart.death(host,event);self.null_arms.death(host,event);self.null_skeletons.death(host,event);self.reaper_dragons.death(host,event);self.blue_sauces.death(host,event);invasion::death(host,event);}
        result
    }
    fn get_equipment_drop_chance(&self,host:&mut dyn ServerHost,event:&mut mod_api::GetEquipmentDropChanceEvent<'_>){if npc_rods::temporary(host,&event.stack){event.chance=0.;return}if matches!(event.kind,blue_sauces::BBQ|blue_phase::BLUE){event.chance=blue_sauces::BlueSauces::drop_chance(host,event);}else if elite_knocked::controlled(event.kind)||elite_knocked::delayed_drop(host,event){event.chance=0.0;}else if possession::corpse(event.kind){event.chance=possession::drop_chance(host,event);}else if null_weapons::is_weapon(event.kind)||matches!(event.kind,reaper_dragons::DRAGON|reaper_dragons::CRYSTAL){event.chance=0.0;}else{self.equipment.drop_chance(host,event);if hook_gun::equipped_drop(host,event){event.chance=1.0;}}}
    fn living_experience_drop(&self,_:&mut dyn ServerHost,event:&mut mod_api::LivingExperienceDropEvent<'_>)->Flow{if elite_knocked::controlled(event.kind)||possession::corpse(event.kind)||(matches!(event.kind,golem_arms::KIND|black_fire::KIND|vacuum_slice::KIND)||hazards::controlled(event.kind)){event.amount=0;}else if event.kind==SCOUT{event.amount=8;}else if event.kind==CAPTAIN{event.amount=0;}else if event.kind==null_skeletons::KIND{event.amount=2;}else if matches!(event.kind,blue_phase::BLUE|blue_sauces::BBQ){event.amount=0;}Flow::Continue}
    fn living_drops(&self,host:&mut dyn ServerHost,event:&mut mod_api::LivingDropsEvent<'_>)->Flow{if npc_rods::supports(event.kind){event.drops.retain(|d|!npc_rods::temporary(host,&d.stack));}if (matches!(event.kind,golem_arms::KIND|black_fire::KIND|vacuum_slice::KIND)||hazards::controlled(event.kind))||null_weapons::is_weapon(event.kind)||elite_knocked::controlled(event.kind)||matches!(event.kind,reaper_dragons::DRAGON|reaper_dragons::CRYSTAL){return Flow::Cancel;}let flow=self.equipment.drops(host,event);if !matches!(flow,Flow::Cancel){self.null_arms.drops(host,event);inventory_viewer::drop_bag(host,event);combat_loot::wear_drops(host,event);}flow}
    fn standalone_models(&self,_:&mod_api::RegistrationContext,e:&mut mod_api::StandaloneModelsEvent<'_>){npc_rods::standalone_models(e);}
    fn client_level_unload(&self,_:&mut dyn mod_api::ClientHost,_:&mut mod_api::ClientLevelUnloadEvent<'_>){self.player_motion.clear();self.player_third.clear();self.hook_gun.clear_visuals();self.skins.poses.clear();self.legendary_fx.clear();}
    fn client_disconnecting(&self,_:&dyn mod_api::ClientHost,_:&mut mod_api::ClientDisconnectingEvent){self.player_motion.clear();self.player_third.clear();self.skins.poses.clear();self.legendary_fx.clear();}
    fn client_tick_post(&self,h:&mut dyn mod_api::ClientHost,_:&mut mod_api::ClientTickPostEvent){self.player_third.tick(h,self.player_motion.enabled());}
    // A cancelled player_pre need not receive player_post. Clear every frame
    // before drawing, and after the actual world draw (including held layers).
    fn render_frame_pre(&self,_:&mut dyn mod_api::ClientHost,_:&mut mod_api::RenderFramePreEvent){self.player_third.end_draw();}
    fn render_player_pre(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::RenderPlayerPreEvent<'_>)->Flow{
        self.player_third.begin_draw(h,e,self.player_motion.enabled());Flow::Continue
    }
    fn render_player_post(&self,_:&dyn mod_api::ClientHost,e:&mut mod_api::RenderPlayerPostEvent<'_>){if e.who.local{self.player_third.end_draw();}}
    fn living_model_posed(&self,_:&dyn mod_api::LoopContext,e:&mut mod_api::LivingModelPosedEvent<'_>){if self.player_motion.enabled(){self.player_third.posed(e)}}
    fn render_hand(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::RenderHandEvent<'_,'_>)->Flow{self.player_motion.render(h,e)}
    fn render_level_stage(&self,h:&dyn mod_api::ClientHost,e:&mut mod_api::RenderLevelStageEvent<'_>){self.weapon_fx.draw(h,e);self.fracture_fx.draw(h,e);self.legendary_fx.draw(h,e);self.hook_gun.draw(h,e);self.npc_rods.draw(h,e);}
    fn right_click_item(&self,mut side:mod_api::HostSide,event:&mut mod_api::RightClickItemEvent<'_>)->Flow{if let HostSide::Server(h)=&mut side{if let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player){if self.stun.player_locked(*h,p.entity())&&(universal_guard::weapon(&event.click.stack.item().id(*h))||story::is_grapple_rod(&event.click.stack.item().id(*h))){*event.cancellation_result=InteractionResult::Consume;return Flow::Cancel}}}if let Some(f)=self.hook_gun.click(&mut side,event,&self.stun){return f;}if let Some(f)=self.universal_guard.click(&mut side,event){return f;}
        // A failed active cast (cooldown/invalid target) must not fall
        // through into the engine's default weapon shield-use animation.
        let active=match &side{HostSide::Server(h)=>event.click.hand==Hand::Main&&universal_guard::active_skill(&event.click.stack.item().id(*h)),_=>false};
        let cast=match &side{
          HostSide::Server(h) if active=>{
            let id=event.click.stack.item().id(*h);
            h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player)
              .filter(|p|p.has_item_cooldown(*h,&id)!=Some(true))
              .map(|p|(weapon_fx::profile(&id,p.entity().is_shift_key_down(*h)==Some(true)),id))
          },_=>None};
        let flow=if let Some(flow)=self.legendary.click(&mut side,event).or_else(||self.woopie.click(&mut side,event)).or_else(||self.earth.click(&mut side,event)).or_else(||self.transport.item(&mut side,event)).or_else(||self.snakes.click(&mut side,event,&self.transport)).or_else(||self.blue_tridents.electric.click(&mut side,event)).or_else(||self.player_dragon.click(&mut side,event,&self.reaper_dragons,&self.transport)).or_else(||self.arsenal.click(&mut side,event,&self.stun,&self.ranged,&self.inventory_viewer)).or_else(||self.black_fire.click(&mut side,event)).or_else(||self.golem_arms.click(&mut side,event)).or_else(||self.ender_eye.click(&mut side,event)).or_else(||self.player_null.click(&mut side,event)).or_else(||self.heart.click(&mut side,event,self.progression.current())).or_else(||self.reinforcements.click(&mut side,event)).or_else(||additions::use_weapon(&mut side,event)).or_else(||self.eggs.click(&mut side,event)).or_else(||self.blades.click(&mut side,event)).or_else(||self.story.click(&mut side,event)){flow}else{self.skills.click(side.reborrow(),event)};
        if matches!(flow,Flow::Cancel){
          if let (Some((kind,id)),HostSide::Server(h))=(cast,&mut side){
            if let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player){
              if p.has_item_cooldown(*h,&id)==Some(true){weapon_fx::emit(*h,p.entity(),kind);}
            }
          }
        }
        if active&&matches!(flow,Flow::Continue){
          if let HostSide::Server(h)=&mut side{
            if let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player){
              let id=event.click.stack.item().id(*h);
              if p.has_item_cooldown(*h,&id)==Some(true){let _=p.action_bar(*h,Text::translate("message.annoying_villagers_nclr.skill_cooldown",vec![]));}
            }
          }
          *event.cancellation_result=InteractionResult::Consume;Flow::Cancel
        }else{flow}
    }
    // The pinned SDK uses compatible living templates for these two
    // custom companions. Do not expose their unrelated vanilla trade or taming UI.
    fn entity_interact(&self,mut side:mod_api::HostSide,event:&mut mod_api::EntityInteractEvent<'_>)->Option<mod_api::InteractionResult>{
        if let Some(r)=self.transport.interact(&mut side,event){return Some(r)}
        if let Some(r)=self.player_dragon.interact(&mut side,event){return Some(r)}
        if let Some(r)=self.arsenal.claw(&mut side,event){return Some(r)}
        if let Some(r)=bedrock_extras::interact(&mut side,event,&self.ranged){return Some(r)}
        if animation_cast::manual(event.kind){
          if event.kind==animation_cast::ENTITY_303 {if let mod_api::HostSide::Server(h)=&mut side{if let Some(player)=h.players().acting_player(){let _=player.action_bar(*h,mod_api::Text::literal("实体303：使用心相试炼印记，面对自己的内心。"));}}}
          return Some(mod_api::InteractionResult::Consume);
        }
        if npc_rods::supports(event.kind){if let mod_api::HostSide::Server(h)=&mut side{
            if event.stack.is_some_and(|s|s.item().id(*h)=="annoying_villagers_nclr:inventory_viewer")&&event.entity>0{
                if let Some(o)=h.entity(event.entity as u32){
                    let now=o.level(*h).and_then(|l|l.game_time(*h)).unwrap_or(0).max(0)as u64;
                    if !self.npc_rods.pause(*h,o,now){if let Some(p)=h.players().acting_player(){let _=p.action_bar(*h,mod_api::Text::literal("NPC 正在恢复原副手物品，请稍后再试"));}return Some(mod_api::InteractionResult::SuccessServer)}
                }
            }
        }}
        if let Some(r)=self.inventory_viewer.interact(side,event,&self.ranged){return Some(r)}
        ((matches!(event.kind,IRON|BBQ|golem_arms::KIND|black_fire::KIND|vacuum_slice::KIND)||noninfectious::migrated(event.kind)||hazards::controlled(event.kind))||null_weapons::is_weapon(event.kind)||possession::corpse(event.kind)||elite_knocked::controlled(event.kind)).then_some(mod_api::InteractionResult::Consume)
    }
    fn menu_closed(&self,_:&mut dyn ServerHost,event:&mut mod_api::MenuClosedEvent){self.inventory_viewer.closed(event);}
    fn living_equipment_change(&self,h:&mut dyn ServerHost,e:&mut mod_api::LivingEquipmentChangeEvent<'_>){
        if self.npc_combo.protection.has(e.entity)&&matches!(e.slot,"mainhand"|"offhand")&&e.from.map(|s|s.item().id(h))!=e.to.map(|s|s.item().id(h)){
            if let Some(o)=h.entity(e.entity){self.npc_combo.protection.stop(h,o);}else{self.npc_combo.protection.forget(e.entity);}
        }
        villager_society::equipment(h,e);
    }
    fn right_click_block(&self,mut side:mod_api::HostSide,event:&mut mod_api::RightClickBlockEvent<'_>)->Flow{if let Some(flow)=self.transport.block(&mut side,event){return flow;}if let Some(flow)=villager_society::toggle(&mut side,event){return flow;}if let Some(flow)=self.blue_tridents.special(&mut side,event).or_else(||enchant_bed::place(&mut side,event)){flow}else{self.signals.click(side,event)}}
    fn living_entity_use_item_start(&self,mut side:mod_api::HostSide,e:&mut mod_api::LivingEntityUseItemStartEvent<'_>)->Flow{self.universal_guard.started(side.reborrow(),e);self.aegis.start(side,e);Flow::Continue}
    fn living_entity_use_item_stop(&self,mut side:mod_api::HostSide,e:&mut mod_api::LivingEntityUseItemStopEvent<'_>)->Flow{self.universal_guard.stopped(side.reborrow(),e);self.aegis.stop(side.reborrow(),e);self.rare_gear.stopped(side.reborrow(),e);self.diamond_bolt.stopped(side.reborrow(),e);self.blue_tridents.stopped(side,e);Flow::Continue}
    fn entity_struck_by_lightning(&self,h:&mut dyn ServerHost,e:&mut mod_api::EntityStruckByLightningEvent)->Flow{self.blue_tridents.struck(h,e);Flow::Continue}
    fn hears_projectile_impacts(&self,_:&dyn mod_api::Host,event:&mut mod_api::HearsProjectileImpactsEvent){if self.hook_gun.hears()||self.eggs.watching()||self.story.hears()||self.shadow.hears()||self.ranged.hears()||self.reaper_dragons.hears()||self.enchanted_arrows.hears()||self.obsidian_blocks.hears()||self.blue_tridents.hears()||self.rare_gear.hears()||self.aegis.hears()||self.player_dragon.hears(){event.hears=true;}}
    fn entity_shoot_bow(&self,host:&mut dyn ServerHost,event:&mut mod_api::EntityShootBowEvent<'_>){self.enchanted_arrows.shoot(host,event);}
    fn projectile_impact(&self,host:&mut dyn ServerHost,event:&mut mod_api::ProjectileImpactEvent<'_>)->Flow{if matches!(self.hook_gun.impact(host,event),Flow::Cancel)||matches!(self.reaper_dragons.impact(host,event),Flow::Cancel)||matches!(self.aegis.impact(host,event,&self.stun),Flow::Cancel)||matches!(self.blue_tridents.impact(host,event),Flow::Cancel){return Flow::Cancel;}self.rare_gear.impact(host,event);self.eggs.impact(event);self.story.impact(host,event);self.enchanted_arrows.impact(host,event);if matches!(self.obsidian_blocks.impact(host,event,&self.stun),Flow::Cancel){return Flow::Cancel;}if matches!(self.shadow.impact(host,event),Flow::Cancel){Flow::Cancel}else{self.ranged.impact(host,event)}}

    fn register_entity_renderers(&self,_:&mod_api::RegistrationContext,event:&mut mod_api::RegisterEntityRenderersEvent<'_>){self.skins.register(event);self.obsidian_blocks.renderers(event);event.renderers.register(hook_gun::KIND.to_owned(),self.hook_gun.clone());}
    fn register_entity_render_state_modifiers(&self,_:&mod_api::RegistrationContext,event:&mut mod_api::RegisterEntityRenderStateModifiersEvent<'_>){self.skins.modifiers(event);}

    fn entity_leave_level(&self,_:&mut dyn ServerHost,event:&mut mod_api::EntityLeaveLevelEvent<'_>){self.npc_combo.forget_entity(event.entity);self.stun.leave(event.entity);self.legendary.leave(event.entity);}
    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
        self.npc_combo.forget_entity(event.entity);
        if event.kind==legendary_awaken::NPC{if let Some(e)=host.entity(event.entity){self.legendary.join(host,e);}}
        if npc_combo::supports_actor(event.kind){if let Some(o)=host.entity(event.entity){self.npc_combo.protection.stop(host,o);}}
        if event.kind.starts_with("annoying_villagers_nclr:"){if let Some(e)=host.entity(event.entity){if let Some(m)=host.mob(e){let _=m.set_can_pick_up_loot(host,false);}noninfectious::join(host,e,event.kind);}}
        if event.loaded_from_disk && tiers::tier(event.kind)==Some(tiers::Tier::High){self.shields.schedule(event.entity,None,0);}
        if self.hook_gun.join(host,event){return Flow::Cancel;}self.npc_rods.join(event);self.story.observe_load(event.kind,event.entity,event.loaded_from_disk);self.phases.join(event);self.shadow.join(event);self.ranged.join(event);self.heart.join(event);self.greg.join(event);self.null_arms.join(event);self.null_hole.join(event);self.transport.join(event);self.snakes.join(event);self.earth.join(event);self.null_skeletons.join(event);self.player_null.join(event);self.reaper_dragons.join(event);self.enchanted_arrows.join(event);self.obsidian_blocks.join(event);self.blue_phase.join(event);self.blue_tridents.join(event);self.blue_combat.join(event);self.hero_life.join(event);self.possession.join(event);self.elite_knocked.join(event);self.blue_sauces.join(event);self.ender_eye.join(event);self.golem_arms.join(event);self.black_fire.join(host,event);self.stun.join(event);self.arsenal.join(event);self.aegis.join(event);self.player_dragon.join(event);self.skills.vacuum.join(event);self.ground_stuck.join(event);
        if !event.loaded_from_disk && (npc(event.kind)||event.kind==BBQ) {
            if let Ok(mut pending)=self.pending.lock() { if pending.len() < MAX_PENDING { pending.push_back((event.entity,event.kind.to_owned())); } }
        }
        Flow::Continue
    }
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickStart{world_running:true}|ServerTickPhase::ServerTickEnd{world_running:true}){self.npc_combo.protection.clock(event.context.tick.get());}
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd{world_running:true}) { return; }
        let tick=event.context.tick.get();
        self.progression.tick(host,tick);self.signals.tick(host);self.phases.tick(host,tick);self.heart.tick(host,tick);self.greg.tick(host,tick);self.null_arms.tick(host,tick);self.null_hole.tick(host,tick);self.transport.tick(host,tick);self.snakes.tick(host,tick,&self.transport);self.diamond_bolt.tick(host);self.legendary.tick(host,tick,&self.earth);self.woopie.tick(host);self.earth.tick(host,tick,&self.stun);self.bedrock_combat.tick(host,tick);self.animation_cast.tick(host,tick);self.universal_guard.tick(host);self.null_skeletons.tick(host,tick);self.player_null.tick(host,tick);self.reaper_dragons.tick(host,tick,&self.npc_combo,&self.legendary_fx,&self.transport);self.enchanted_arrows.tick(host,tick);self.obsidian_blocks.tick(host,tick,&self.stun,&self.npc_combo);self.blue_tridents.tick(host,tick);self.blue_chest.tick(host,tick,&self.blue_tridents);self.blue_phase.tick(host,tick,&self.story,&self.blue_tridents);self.blue_combat.tick(host,tick,&self.blue_tridents);self.hero_life.tick(host,tick);self.possession.tick(host,tick);self.rare_gear.tick(host,tick);self.elite_knocked.tick(host,tick);self.blue_sauces.tick(host,tick,&self.blue_tridents);self.ender_eye.tick(host,tick);self.golem_arms.tick(host,tick);self.inventory_viewer.tick(host);self.black_fire.tick(host);self.stun.tick(host,tick);self.obsidian_blocks.finish_stuns(host,&self.stun);self.arsenal.tick(host);self.aegis.tick(host,tick);self.player_dragon.tick(host,tick,&self.reaper_dragons);self.ground_stuck.tick(host,tick);self.electrify.flush(host);self.skills.vacuum.tick(host,&self.stun);
        encounters::tick(host,tick,self.progression.current());
        invasion::tick(host,tick,self.progression.current(),&self.greg);
        self.fx.tick(host,tick);self.eggs.tick(host,tick);self.elite.tick(host,tick);
        let commanded=self.blades.orders.tick(host,tick);
        self.npc_rods.tick(host,tick,|h,o|commanded.contains(&o.id())||self.inventory_viewer.busy(o.id())||self.hero_life.transforming(h,o)||self.animation_cast.active(h,o)||self.snakes.active(h,o)||self.bedrock_combat.active(h,o)||self.null_skeletons.summoning(h,o)||self.null_arms.extra_active(h,o)||self.null_hole.active(h,o)||self.skills.barrage_active(h,o));
        self.npc_combo.tick(host,tick,&self.legendary_fx,&self.legendary,&self.earth,&self.stun,&self.arsenal,&self.ranged,&self.inventory_viewer,&self.black_fire,&self.obsidian_blocks,&self.skills,&self.snakes,|h,o|self.npc_rods.busy(h,o)||commanded.contains(&o.id())||self.inventory_viewer.busy(o.id())||self.hero_life.transforming(h,o)||self.animation_cast.active(h,o)||self.bedrock_combat.active(h,o)||self.null_skeletons.summoning(h,o)||self.null_arms.extra_active(h,o)||self.null_hole.active(h,o)||self.skills.barrage_active(h,o));

        poses::sync_server(host,tick);
        self.blades.tick(host,tick);self.shields.tick(host,tick);
        self.skills.tick(host,tick);self.shadow.tick(host,tick,&self.skills);self.ranged.tick(host,tick);self.story.tick(host,tick);self.hook_gun.tick(host,tick);self.equipment.tick(host,tick);
        // Release the mutex before any host call. Host callbacks may reenter this package.
        let pending:Vec<_>=self.pending.lock().map(|mut q|{ let n=q.len().min(8);q.drain(..n).collect() }).unwrap_or_default();
        for (id,expected) in pending {
            let Some(entity)=host.entity(id) else {continue};
            if kind_of(host,entity).as_deref()!=Some(&expected) { continue; }
            // Some SDK mob handles lack a known UUID until a writable host
            // assigns one. Materialize it before persistent combat tracking.
            let _=entity.uuid(host);
            let Some(living)=host.living(entity) else{continue};
            if matches!(expected.as_str(),IRON|BBQ){if let Some(mob)=host.mob(entity){let _=mob.set_persistence_required(host);}continue}
            guard_balance::migrate(host,entity,&expected);
            let (weapon,hat)=loadout(&expected);
            if weapon!="minecraft:air"{if let Some(stack)=make_stack(host,weapon){let _=living.set_equipment(host,EquipmentSlot::MainHand,Some(stack));}}else{let _=living.set_equipment(host,EquipmentSlot::MainHand,None);}
            if let Some(stack)=hat.and_then(|id|make_stack(host,id)){let _=living.set_equipment(host,EquipmentSlot::Head,Some(stack));}
            for (slot,id) in other_equipment(&expected){ if let Some(stack)=make_stack(host,id){let _=living.set_equipment(host,slot,Some(stack));} }
            hero_life::seed(host,entity,&expected);elite_knocked::seed_guard(host,entity);villager_society::seed(host,entity,&expected);
            ranged_npc::seed(host,entity,&expected);if villager_society::has_bow(host,entity){let _=ranged_npc::migrate_bag(host,entity);}
            combat_loot::enchant_gear(host,entity,&expected);combat_loot::ensure(host,entity,&expected);
            if let Some(mob)=host.mob(entity){ let _=mob.set_can_pick_up_loot(host,false);if bedrock_extras::guard(&expected)||bedrock_extras::raider(&expected)||animation_cast::manual(&expected){let _=mob.set_persistence_required(host);}}
            self.skills.voice(host,entity,&expected,skills::Voice::Spawn);
        }
        if tick % 5 != 0 { return; }
        // Inspect a bounded neighbourhood around each non-spectating online player.
        let mut players=host.players().server_players();
        // Use one epoch for both the five-tick defensive pass and the ten-tick
        // offensive pass. Advancing twice per attack scan would starve half
        // the candidates when the list is a multiple of the budget.
        let epoch=tick/10;
        players.sort_by_key(|p|p.uuid());
        let attackable_players:HashSet<_>=players.iter().filter(|p|matches!(p.game_mode(host),Some(GameMode::Survival|GameMode::Adventure))).map(|p|p.entity().id()).collect();
        players.retain(|p| !matches!(p.game_mode(host),Some(GameMode::Spectator)|None));
        let (player_start,scan_epoch,fighter_epoch)=combat_schedule::region_phase(epoch,players.len(),MAX_SCAN,MAX_FIGHTERS);
        if !players.is_empty(){players.rotate_left(player_start);}
        let mut bars=bars::View::default();
        let mut updated=HashSet::new();
        for player in players.into_iter().take(MAX_PLAYERS) {
            if matches!(player.game_mode(host), Some(GameMode::Spectator)|None) {continue;}
            let Some(level)=player.level(host) else {continue};
            let Some(pos)=player.entity().position(host) else {continue};
            let radius=28.0;
            let Some(mut entities)=level.entities_in(host,[pos[0]-radius,pos[1]-14.0,pos[2]-radius],[pos[0]+radius,pos[1]+14.0,pos[2]+radius]) else{continue};
            entities.sort_by_key(|e|e.id());
            combat_schedule::rotate_window(&mut entities,scan_epoch,MAX_SCAN);
            let nearby: Vec<_>=entities.into_iter().take(MAX_SCAN).filter_map(|e|{
                if e.is_alive(host)!=Some(true) {return None;}
                let p=e.position(host)?; let k=kind_of(host,e)?; Some((e,p,k))
            }).collect();
            if tick%10==0{bars.collect(host,player,pos,&nearby);}
            let shots:Vec<_>=nearby.iter().filter(|(_,_,k)|matches!(k.as_str(),"minecraft:arrow"|"minecraft:spectral_arrow"|"minecraft:trident")).take(16).filter_map(|(e,p,_)|Some((e.id(),*p,e.velocity(host)?))).collect();
            if tick%10!=0 && shots.is_empty(){continue}
            let mut alarms=Vec::new();
            for (ally,pos,faction) in nearby.iter().filter_map(|(e,p,k)|Some((e,p,team_for(host,*e,k)?))).take(MAX_FIGHTERS){
                if faction==Team::Players && kind_of(host,*ally).as_deref()==Some(HUMAN) && !attackable_players.contains(&ally.id()){continue}
                if let Some(a)=host.living(*ally).and_then(|l|l.last_attacker(host)){
                    alarms.push((a.id(),*pos,faction));
                }
            }
            if tick%20==0{for (e,_,k) in nearby.iter().filter(|(_,_,k)|null_weapons::is_weapon(k)).take(8){self.null_arms.observe(host,*e,k);}}
            if tick%20==0{for (e,_,k) in nearby.iter().filter(|(_,_,k)|k.starts_with("annoying_villagers_nclr:")){if let Some(m)=host.mob(*e){if m.can_pick_up_loot(host)==Some(true){let _=m.set_can_pick_up_loot(host,false);}}}}
            let mut fighters:Vec<_>=nearby.iter().filter(|(e,_,k)|(npc(k)||k==BBQ)&&!commanded.contains(&e.id())).collect();
            fighters.sort_by_key(|(e,_,_)|e.id());
            combat_schedule::rotate_window(&mut fighters,fighter_epoch,MAX_FIGHTERS);
            for (entity,at,kind) in fighters {
                if updated.len()>=MAX_FIGHTERS {break;}
                if kind=="annoying_villagers_nclr:bbq"{if !blue_sauces::controlled(host,*entity)&&tick%10==0&&updated.insert(entity.id()){additions::rescue(host,*entity,*at,&nearby)}continue}
                if kind==HUMAN{continue}if kind==bedrock_extras::ARCHER&&bedrock_extras::captive(host,*entity){bedrock_extras::ensure_effect(host,*entity);continue}
                if commanded.contains(&entity.id()){continue}
                let Some(side)=team_for(host,*entity,kind) else{continue};
                if !updated.insert(entity.id())||self.inventory_viewer.busy(entity.id()) {continue;}
                if tick%20==0{guard_balance::migrate(host,*entity,kind);combat_loot::enchant_gear(host,*entity,kind);combat_loot::ensure(host,*entity,kind);}
                let Some(rider_mob)=host.mob(*entity) else{continue};if rider_mob.can_pick_up_loot(host)==Some(true){let _=rider_mob.set_can_pick_up_loot(host,false);}let mounted=villager_society::mount(host,*entity);let mob=mounted.and_then(|e|host.mob(e)).unwrap_or(rider_mob);
                // Scripted transition is advanced separately; no ordinary AI while
                // an entity has been immobilised or is riding another entity.
                if self.npc_rods.busy(host,*entity){continue;}
                if tick%10==0 && ((kind=="annoying_villagers_nclr:blue_demon"&&self.blue_phase.active(host,*entity))||self.story.observe(host,*entity,kind,&nearby)){continue;}
                if self.npc_combo.busy(host,*entity)||self.reaper_dragons.summoning(host,*entity)||self.null_skeletons.summoning(host,*entity)||self.null_arms.extra_active(host,*entity){continue;}
                if self.animation_cast.observe(host,*entity,kind,tick)||self.animation_cast.active(host,*entity){continue;}
                if self.elite_knocked.protect_guard(host,*entity)||self.null_hole.active(host,*entity)||self.snakes.active(host,*entity)||self.bedrock_combat.active(host,*entity){continue;}
                if hero_life::hero(kind){self.hero_life.observe(host,*entity);if self.hero_life.transforming(host,*entity){continue;}}
                self.null_arms.observe(host,*entity,kind);
                if self.heart.observe(host,*entity,kind,tick)||self.phases.observe(host,*entity,kind)||self.greg.observe(host,*entity,kind){continue;}
                if tick%10==0&&matches!(kind.as_str(),"annoying_villagers_nclr:glaive_herobrine"|"annoying_villagers_nclr:sledgehammer_herobrine"|"annoying_villagers_nclr:swordsman_herobrine"){glaive_form::observe(host,*entity);}
                ranged_npc::observe(host,*entity,kind,&nearby,tick);
                if rider_mob.no_ai(host)==Some(true)||mob.no_ai(host)==Some(true)||entity.is_passenger(host)==Some(true)&&mounted.is_none()&&!reaper_dragons::mounted_owner(host,*entity)||self.skills.barrage_active(host,*entity){continue;}
                if (kind!=IRON&&!bedrock_extras::golem(kind)&&self.elite.intercept(host,*entity,kind,&shots,tick,&self.shields))||tick%10!=0{continue}
                if kind=="annoying_villagers_nclr:blue_demon"{if entity.vehicle(host).is_some(){continue}if entity.is_in_water(host)==Some(true){story::effect(host,*entity,"minecraft:dolphins_grace",30,0);story::effect(host,*entity,"minecraft:water_breathing",30,0);}}
                let mut target=None;
                let retaliate=host.living(*entity).and_then(|l|l.last_attacker(host)).or_else(||mustard_squad::owner_attacker(host,*entity)).or_else(||story::Story::partner(host,*entity,&nearby).and_then(|p|host.living(p)).and_then(|l|l.last_attacker(host))).map(|e|e.id());
                let tier=tiers::tier(kind);
                let mut rank=0;
                let mut best=f64::INFINITY;
                for (other,op,okind) in &nearby {
                    if other.id()==entity.id()||matches!(okind.as_str(),golem_arms::KIND|black_fire::KIND|vacuum_slice::KIND)||hazards::controlled(okind)||null_weapons::is_weapon(okind) {continue;}
                    let d=dist2(*at,*op);
                    if friends(host,*entity,*other)&&!(retaliate==Some(other.id())&&team_for(host,*other,okind).is_none()&&!animation_cast::hard_allies(kind,okind)&&!commanded::friendly(host,*entity,*other)){continue;}
                    if d>400.0{continue}
                    let faction=team_for(host,*other,okind);
                    
                    if okind==HUMAN&&!attackable_players.contains(&other.id()){continue;}
                    if !target_eligible(host,kind,side,tier,okind,faction,retaliate==Some(other.id()),attackable_players.contains(&other.id()),d){continue;}
                    let assist=tactics::support(side,tier)&&alarms.iter().any(|(a,pos,f)|*f==side&&*a==other.id()&&dist2(*pos,*at)<=144.0);
                    let score=2*tactics::rank(side,tier,retaliate==Some(other.id()),assist)+tactics::vessel_priority(side,okind)+if kind==blue_phase::BLUE{blue_combat::target_priority(okind,retaliate==Some(other.id()))}else{0};
                    if (score>rank || (score==rank && d<best)) && host.living(*other).is_some(){
                        rank=score;best=d;target=Some((*other,*op));
                    }
                }
                if matches!(side,Team::Raider|Team::Herobrine|Team::Special)||mounted.is_some(){
                    if let Some(current)=mob.target(host).map(|l|l.entity()){
                        let valid=current.id()!=entity.id()&&current.level(host)==Some(level)&&current.is_alive(host)==Some(true)
                            &&kind_of(host,current).zip(current.position(host)).is_some_and(|(k,p)|{
                                let f=team_for(host,current,&k);let d=dist2(*at,p);
                                d<=2304.&&!matches!(k.as_str(),golem_arms::KIND|black_fire::KIND|vacuum_slice::KIND)&&!hazards::controlled(&k)&&!null_weapons::is_weapon(&k)&&!(k==HUMAN&&!attackable_players.contains(&current.id()))&&target_eligible(host,kind,side,tier,&k,f,retaliate==Some(current.id()),attackable_players.contains(&current.id()),d)
                            });
                        if !valid||mounted.is_some(){let _=mob.set_target(host,None);if !valid{let _=mob.stop(host);}}
                    }
                }
                if target.is_none()&&elite::veteran(kind){
                    if let Some(other)=mob.target(host).map(|l|l.entity()).or_else(||retaliate.and_then(|id|host.entity(id))){
                        if let (Some(op),Some(ok))=(other.position(host),kind_of(host,other)){
                            let d=dist2(*at,op);
                            if d>400.&&combat_rules::pearl(d)&&other.level(host)==Some(level)&&other.is_alive(host)==Some(true)&&enemy_candidate(side,tier,team_for(host,other,&ok),team_for(host,other,&ok).is_none()&&vanilla_hostile(host,&ok),retaliate==Some(other.id()),ok==HUMAN,attackable_players.contains(&other.id()),d){
                                self.elite.act(host,*entity,kind,other,d,tick);
                            }
                        }
                    }
                }
                if matches!(kind.as_str(),"annoying_villagers_nclr:herobrine_greg"|"annoying_villagers_nclr:transporter_herobrine_clone"){self.transport.support(host,*entity,&nearby,target.map(|(e,_)|e));}
                if kind=="annoying_villagers_nclr:herobrine_greg"{self.greg.support(host,*entity,target,&nearby);continue;}
                if let Some((other,op))=target {
                    // Villagers' brain does not provide a hostile melee goal; bounded path navigation
                    // and attributed manual hits supply that gameplay on this older SDK.
                    let _=mob.look_at(host,op);
                    if kind==blue_phase::BLUE{self.skills.combat(host,*entity,kind,other,best);if self.blue_combat.engage(host,*entity,other,best,tick){continue;}}
                    if kind==null_weapons::NULL{self.null_arms.engage(host,*entity,other);self.null_skeletons.engage(host,*entity,other);if self.null_hole.engage(host,*entity,other)||self.null_arms.try_extra(host,*entity,other){continue;}}
                    if kind==reaper_dragons::REAPER&&self.reaper_dragons.engage(host,*entity,other){continue;}
                    if kind=="annoying_villagers_nclr:swordsman_herobrine"&&self.snakes.npc(host,*entity,other,&self.transport,&self.npc_combo,tick,strike_damage(kind)){continue;}
                    if self.legendary.npc(host,*entity,other,&self.npc_combo,&self.legendary_fx,tick,strike_damage(kind)){continue;}
                    if self.animation_cast.engage(host,*entity,kind,other,tick){continue;}
                    if self.bedrock_combat.engage(host,*entity,kind,other,tick,&self.shields){continue;}
                    if self.npc_rods.engage(host,*entity,kind,other,tick,&self.ranged){continue;}
                    if self.ranged.engage(host,*entity,kind,other){continue;}
                    if kind=="annoying_villagers_nclr:glaive_herobrine"&&self.skills.glaive_ultimate(host,*entity,other,best,tick,strike_damage(kind),&self.npc_combo){continue;}
                    if kind=="annoying_villagers_nclr:sledgehammer_herobrine"&&self.skills.sledge_ultimate(host,*entity,other,best,tick,strike_damage(kind),&self.npc_combo){continue;}
                    if kind==shadow_pillars::SHADOW{
                        self.skills.combat(host,*entity,kind,other,best);
                        if self.skills.barrage_active(host,*entity)||self.shadow.engage(host,*entity,other){continue;}
                    }
                    if kind==IRON||bedrock_extras::golem(kind)||animation_cast::golem(kind){let _=mob.set_target(host,None);}else if self.elite.act(host,*entity,kind,other,best,tick){continue}
                    if kind!=shadow_pillars::SHADOW{self.skills.combat(host,*entity,kind,other,best);}
                    self.story.combat(host,*entity,kind,other,best);
                    if !manual_actor(kind)&&!npc_combo::supports_actor(kind) {
                        if let Some(living)=host.living(other){let _=mob.set_target(host,Some(living));}
                    } else {
                        if self.skills.barrage_active(host,*entity){continue;}
                        // Native zombie/pillager melee goals must not double a
                        // scripted normal swing. Approach via bounded navigation.
                        if npc_combo::supports_actor(kind)&&mounted.is_none(){let _=mob.set_target(host,None);}
                        let visible=level.clip(host,[at[0],at[1]+1.3,at[2]],[op[0],op[1]+1.1,op[2]],ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss);
                        if entity.known_uuid(host).is_some_and(|uuid|self.melee.recovering(uuid,tick)) {
                            // Do not start a fresh normal melee or tactical leap
                            // during recovery; separate boss-special state stays intact.
                            mob.stop(host);continue;
                        }
                        if visible && tier.is_some_and(|t|tactics::fight(host,*entity,t,*at,op,best,tick,&self.shields)){continue}
                        let normal_reach=if golem_actor(kind){3.6}else if mounted.is_some(){2.8}else{npc_combo::approach_reach(host,*entity,kind)};
                        if best > normal_reach*normal_reach || !visible { let _=mob.move_to(host,if visible{additions::flank(kind,*at,op,&nearby)}else{op},tiers::tier(kind).map(tiers::speed).unwrap_or(if guard_balance::profile(kind).is_some(){1.30}else{1.12})); }
                        else if !golem_actor(kind)&&(mounted.is_none()||npc_combo::supports_actor(kind)){
                            if !self.npc_combo.begin(host,*entity,other,kind,tick,strike_damage(kind)){let _=mob.move_to(host,op,tiers::tier(kind).map(tiers::speed).unwrap_or(1.12));}
                        }
                        else if let Some(combo_beat)=entity.known_uuid(host).and_then(|uuid|self.melee.admit(uuid,tick,tiers::tier(kind).map(tiers::delay).or_else(||guard_balance::profile(kind).map(|p|p.delay)).unwrap_or(if kind==IRON||bedrock_extras::golem(kind)||animation_cast::golem(kind){30}else{20}))) {
                            if let Some(living)=host.living(*entity) {let _=living.swing(host,Hand::Main,true);}
                            poses::send(host,*entity,poses::STRIKE);
                            let combo=kind=="annoying_villagers_nclr:steve"&&combo_beat; if other.hurt(host,"minecraft:mob_attack",if combo{12.}else{strike_damage(kind)},Some(*entity),Some(*entity))==Some(true)&&(kind==IRON||bedrock_extras::golem(kind)||animation_cast::golem(kind)||combo){let _=other.set_velocity(host,[0.,if combo{0.32}else{0.52},0.]);}
                        }
                    }
                }
            }
        }
        if tick%10==0{bars.flush(host);}
    }
}
