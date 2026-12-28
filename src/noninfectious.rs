//! Former villager-backed custom combat actors. NCLR V2.2.1's zombie_killed
//! converts by Species::Villager and skips LivingConversionEvent.Pre entirely.
//! A neutral, humanoid, non-infectable trader template removes that path.
//! Strip only the inherited trader goals, while leaving movement/float/look.
use mod_api::{EntityRef,ServerHost};
const KINDS:&[&str]=&[
    "annoying_villagers_nclr:alex",
    "annoying_villagers_nclr:animation_boop",
    "annoying_villagers_nclr:animation_dinnerbone",
    "annoying_villagers_nclr:animation_entity_303",
    "annoying_villagers_nclr:animation_grave",
    "annoying_villagers_nclr:animation_joe",
    "annoying_villagers_nclr:animation_mrfudgemonkeyz",
    "annoying_villagers_nclr:animation_mustard",
    "annoying_villagers_nclr:animation_notch",
    "annoying_villagers_nclr:animation_villager_king",
    "annoying_villagers_nclr:bedrock_copper_scout",
    "annoying_villagers_nclr:bedrock_enchanted_blue_knight",
    "annoying_villagers_nclr:bedrock_green_archer",
    "annoying_villagers_nclr:bedrock_iron_scout",
    "annoying_villagers_nclr:blue_villager_knight",
    "annoying_villagers_nclr:chris",
    "annoying_villagers_nclr:elite_herobrine_knocked",
    "annoying_villagers_nclr:green_villager_knight",
    "annoying_villagers_nclr:infected_chris",
    "annoying_villagers_nclr:infected_player_npc",
    "annoying_villagers_nclr:infected_the_most_moist_burrit0",
    "annoying_villagers_nclr:jev",
    "annoying_villagers_nclr:player_high",
    "annoying_villagers_nclr:player_low",
    "annoying_villagers_nclr:player_mid",
    "annoying_villagers_nclr:purple_villager_knight",
    "annoying_villagers_nclr:red_villager_knight",
    "annoying_villagers_nclr:steve",
    "annoying_villagers_nclr:villager_knight",
    "annoying_villagers_nclr:villager_scout",
    "annoying_villagers_nclr:villager_scout_captain",
];
pub fn migrated(kind:&str)->bool{KINDS.contains(&kind)}
fn keep_goal(id:&str)->bool{matches!(id,"float"|"stroll"|"look_at_player"|"random_look_around")}
pub fn join(h:&mut dyn ServerHost,e:EntityRef,k:&str){
 if !migrated(k){return}
 let Some(m)=h.mob(e)else{return};
 // Native goal registration is per loaded instance, not persistent. Repeat on join.
 if let Some(goals)=m.goals(h){for g in goals{if !keep_goal(g.id){let _=m.remove_goal(h,g.id);}}}
 if let Some(goals)=m.target_goals(h){for g in goals{let _=m.remove_target_goal(h,g.id);}}
 let _=m.set_persistence_required(h);
}
#[test]fn migrant_scope_and_neutral_goals(){
 assert_eq!(KINDS.len(),31);assert!(migrated("annoying_villagers_nclr:red_villager_knight"));
 assert!(!migrated("minecraft:villager")&&!migrated("minecraft:wandering_trader"));
 assert!(keep_goal("float")&&keep_goal("stroll")&&!keep_goal("DrinkItem")&&!keep_goal("panic")&&!keep_goal("avoid_entity"));
}
