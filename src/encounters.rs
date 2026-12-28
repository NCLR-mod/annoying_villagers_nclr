//! Overworld survival encounters for villager-template NPCs. The pinned
//! engine classifies the villager template as Misc, which natural spawning
//! skips. Keep the existing template and entity IDs rather than swapping to a
//! zombie and changing its AI or save semantics.
use mod_api::*;
use super::progression::Stage;
const INTERVAL: u64 = 20 * 90;
const MAX_LOCAL: usize = 8;
const MAX_QUERY: usize = 256;
const SCOUT: &str = "annoying_villagers_nclr:villager_scout";
const CAPTAIN: &str = "annoying_villagers_nclr:villager_scout_captain";
const LOW: &str = "annoying_villagers_nclr:player_low";
const MID: &str = "annoying_villagers_nclr:player_mid";
const HIGH: &str = "annoying_villagers_nclr:player_high";

fn plan(roll:u64, stage:Stage, difficulty:&str, local:usize) -> Vec<&'static str>{
    if !matches!(difficulty,"easy"|"minecraft:easy"|"normal"|"minecraft:normal"|"hard"|"minecraft:hard"){return vec![];}
    let room=MAX_LOCAL.saturating_sub(local);
    if room==0{return vec![];}
    // Original world progression: early iconic travellers, then scouts and
    // lower Herobrine vessels, finally knight patrols and Greg. Heavy elite
    // bosses are reserved for the later dedicated invasion event.
    let choices=match (stage,roll%8) {
        (Stage::Easy,0)=>vec!["annoying_villagers_nclr:steve"],
        (Stage::Easy,1)=>vec!["annoying_villagers_nclr:alex"],
        (Stage::Easy,2)=>vec!["annoying_villagers_nclr:chris"],
        (Stage::Easy,_)=>vec![LOW],
        (Stage::Medium,0)=>vec![CAPTAIN,SCOUT],
        (Stage::Medium,1)=>vec![SCOUT,super::bedrock_extras::COPPER_SCOUT],
        (Stage::Medium,2)=>vec![SCOUT,super::bedrock_extras::IRON_SCOUT],
        (Stage::Medium,3)=>vec!["annoying_villagers_nclr:low_herobrine_clone"],
        (Stage::Medium,4)=>vec!["annoying_villagers_nclr:low_shadow_herobrine_clone"],
        (Stage::Medium,5|6)=>vec![MID],
        (Stage::Medium,_)=>vec![LOW],
        (Stage::Hard,0)=>vec!["annoying_villagers_nclr:herobrine_greg"],
        (Stage::Hard,1)=>vec!["annoying_villagers_nclr:red_villager_knight","annoying_villagers_nclr:green_villager_knight"],
        (Stage::Hard,2)=>vec!["annoying_villagers_nclr:herobrine_clone"],
        (Stage::Hard,3)=>vec!["annoying_villagers_nclr:shadow_herobrine_clone"],
        (Stage::Hard,4)=>vec![HIGH],
        (Stage::Hard,5)=>vec![CAPTAIN,SCOUT],
        (Stage::Hard,6) if roll%32==6=>vec![super::bedrock_extras::AXE_GOLEM],
        (Stage::Hard,6) if roll%32==14=>vec![super::bedrock_extras::ENCHANT_GOLEM],
        (Stage::Hard,6)=>vec![MID],
        (Stage::Hard,7) if roll%32==7=>vec![super::bedrock_extras::BLUE_KNIGHT],
        (Stage::Hard,_)=>vec!["annoying_villagers_nclr:blue_villager_knight"],
    };
    choices.into_iter().take(room.min(2)).collect()
}
fn columns(origin:[f64;3],rotation:usize)->Vec<[f64;3]>{
    let origin=[origin[0].floor()+0.5,origin[1].floor(),origin[2].floor()+0.5];
    let mut offsets=vec![(20.,0.),(-20.,0.),(0.,20.),(0.,-20.),(15.,15.),(-15.,15.),(15.,-15.),(-15.,-15.)];
    let n=offsets.len();offsets.rotate_left(rotation%n);
    offsets.into_iter().map(|(x,z)|[origin[0]+x,origin[1],origin[2]+z]).collect()
}
pub(super) fn enabled(h:&dyn ServerHost,l:LevelRef)->bool{
    matches!(l.game_rule(h,"minecraft:spawn_mobs"),Ok(Some(GameRuleValue::Bool(true))))
        && matches!(l.game_rule(h,"minecraft:spawn_monsters"),Ok(Some(GameRuleValue::Bool(true))))
}
pub fn tick(h:&mut dyn ServerHost,tick:u64,stage:Stage){
    if tick==0 || tick%INTERVAL!=0{return;}
    // At most one encounter per interval across all loaded dimensions and players.
    let mut players=h.players().server_players();
    players.retain(|p|matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))
        && p.dimension(h).is_some_and(|d|d.to_string()=="minecraft:overworld")
        && p.entity().is_alive(h)==Some(true));
    players.sort_by_key(|p|p.uuid());
    if players.is_empty(){return;}
    let epoch=tick/INTERVAL;
    let p=players[(epoch as usize)%players.len()];
    let (Some(level),Some(origin))=(p.level(h),p.entity().position(h))else{return};
    if !enabled(h,level){return;}
    let Some(difficulty)=level.difficulty(h) else{return};
    if !matches!(difficulty,"easy"|"minecraft:easy"|"normal"|"minecraft:normal"|"hard"|"minecraft:hard"){return;}
    let Some(near)=level.entities_in(h,[origin[0]-48.,origin[1]-24.,origin[2]-48.],[origin[0]+48.,origin[1]+24.,origin[2]+48.])else{return};
    if near.len()>MAX_QUERY{return;}
    let mut count=0;let mut blue_near=false;for e in near{if e.is_alive(h)!=Some(true){continue}if let Some(k)=super::kind_of(h,e){if super::npc(&k){count+=1;}if k=="annoying_villagers_nclr:blue_demon"{blue_near=true;}}}
    let roll=epoch.wrapping_mul(0x9E3779B97F4A7C15) ^ p.uuid() as u64;
    let storm_night=level.is_thundering(h)==Some(true)&&level.day_time(h).is_some_and(|t|(13000..23000).contains(&t.rem_euclid(24000)));
    let now=level.game_time(h);
    let wanted=if stage==Stage::Hard&&storm_night&&!blue_near&&count<MAX_LOCAL&&roll%16==0&&now.is_some_and(|n|super::rare_spawn::available(h,n)){vec![super::rare_spawn::BLUE]}else{plan(roll,stage,difficulty,count)};
    if wanted.is_empty(){return;}
    // Never materialize a patrol directly on anybody, including spectators or
    // creative players. Use only dry, loaded, collision-tested surface columns.
    let other_positions:Vec<_>=h.players().server_players().into_iter().filter(|v|v.level(h)==Some(level)).filter_map(|v|v.entity().position(h)).collect();
    let mut sites=vec![];
    for column in columns(origin,(roll>>12) as usize){
        let Some(site)=super::reinforcements::safe_column(h,level,column)else{continue};
        let block=site.map(|v|v.floor() as i32);
        if level.can_see_sky(h,[block[0],block[1]+1,block[2]])!=Some(true){continue;}
        if other_positions.iter().any(|q|super::dist2(*q,site)<144.){continue;}
        sites.push(site);
        if sites.len()>=wanted.len(){break;}
    }
    for (kind,site) in wanted.into_iter().zip(sites){if super::bedrock_extras::golem(kind)&&level.has_collisions(h,[site[0]-0.7,site[1],site[2]-0.7,site[0]+0.7,site[1]+2.7,site[2]+0.7])!=Some(false){continue}if kind==super::rare_spawn::BLUE{if let Some(now)=now{let _=super::rare_spawn::spawn(h,level,site,now);}}else{let _=level.spawn_mob(h,kind,site,SpawnReason::Patrol);}}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn population_difficulty_and_progression_limits(){
        for stage in [Stage::Easy,Stage::Medium,Stage::Hard]{for roll in 0..8{assert!(plan(roll,stage,"peaceful",0).is_empty());assert!(plan(roll,stage,"unknown",0).is_empty());assert!(plan(roll,stage,"hard",8).is_empty());assert!(plan(roll,stage,"normal",7).len()<=1);assert!(plan(roll,stage,"hard",0).len()<=2);}}
        for roll in 0..8{assert!(!plan(roll,Stage::Easy,"hard",0).iter().any(|k|k.contains("herobrine")||k.contains("villager_scout")));assert!(!plan(roll,Stage::Medium,"hard",0).contains(&HIGH));}
        assert_eq!(plan(0,Stage::Medium,"normal",0),vec![CAPTAIN,SCOUT]);assert!(plan(4,Stage::Hard,"normal",0).contains(&HIGH));
    }
    #[test]fn patrol_columns_stay_away_from_player(){
        let at=[100.9,64.0,-100.9];for order in 0..8 {let points=columns(at,order);assert_eq!(points.len(),8);for p in points{assert!(super::super::dist2(at,p)>18.*18.);assert!(super::super::dist2(at,p)<24.*24.);}}
    }
}
