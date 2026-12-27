//! Overworld survival encounters for villager-template NPCs. The pinned
//! engine classifies the villager template as Misc, which natural spawning
//! skips. Keep the existing template and entity IDs rather than swapping to a
//! zombie and changing its AI or save semantics.
use mod_api::*;
const INTERVAL: u64 = 20 * 90;
const MAX_LOCAL: usize = 8;
const MAX_QUERY: usize = 256;
const SCOUT: &str = "annoying_villagers_nclr:villager_scout";
const CAPTAIN: &str = "annoying_villagers_nclr:villager_scout_captain";
const LOW: &str = "annoying_villagers_nclr:player_low";
const MID: &str = "annoying_villagers_nclr:player_mid";
const HIGH: &str = "annoying_villagers_nclr:player_high";

fn plan(roll:u64, difficulty:&str, local:usize) -> Vec<&'static str>{
    let level=match difficulty { "easy"|"minecraft:easy"=>1,"normal"|"minecraft:normal"=>2,"hard"|"minecraft:hard"=>3,_=>return vec![] };
    let room=MAX_LOCAL.saturating_sub(local);
    if room==0{return vec![];}
    // Alternate scout expeditions and travellers. High-tier travellers stay rare;
    // named bosses are never created by this compatibility encounter system.
    let choices=match roll%8 {
        0 if level==3 => vec![HIGH],
        1 if level>=2 => vec![CAPTAIN,SCOUT],
        2|3 if level>=2 => vec![MID],
        4|5 => vec![LOW],
        _ => vec![SCOUT,SCOUT],
    };
    choices.into_iter().take(room.min(2)).collect()
}
fn columns(origin:[f64;3],rotation:usize)->Vec<[f64;3]>{
    let origin=[origin[0].floor()+0.5,origin[1].floor(),origin[2].floor()+0.5];
    let mut offsets=vec![(20.,0.),(-20.,0.),(0.,20.),(0.,-20.),(15.,15.),(-15.,15.),(15.,-15.),(-15.,-15.)];
    let n=offsets.len();offsets.rotate_left(rotation%n);
    offsets.into_iter().map(|(x,z)|[origin[0]+x,origin[1],origin[2]+z]).collect()
}
fn enabled(h:&dyn ServerHost,l:LevelRef)->bool{
    matches!(l.game_rule(h,"minecraft:spawn_mobs"),Ok(Some(GameRuleValue::Bool(true))))
        && matches!(l.game_rule(h,"minecraft:spawn_monsters"),Ok(Some(GameRuleValue::Bool(true))))
}
pub fn tick(h:&mut dyn ServerHost,tick:u64){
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
    let count=near.into_iter().filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).is_some_and(|k|super::npc(&k))).count();
    let roll=epoch.wrapping_mul(0x9E3779B97F4A7C15) ^ p.uuid() as u64;
    let wanted=plan(roll,difficulty,count);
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
    for (kind,site) in wanted.into_iter().zip(sites){let _=level.spawn_mob(h,kind,site,SpawnReason::Patrol);}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn population_difficulty_and_boss_limits(){
        for roll in 0..8 {assert!(plan(roll,"peaceful",0).is_empty());assert!(plan(roll,"unknown",0).is_empty());assert!(plan(roll,"hard",8).is_empty());assert!(plan(roll,"normal",7).len()<=1);assert!(plan(roll,"hard",0).len()<=2);assert!(!plan(roll,"easy",0).contains(&HIGH));}
        assert!(plan(0,"hard",0).contains(&HIGH));assert_eq!(plan(1,"normal",0),vec![CAPTAIN,SCOUT]);
    }
    #[test]fn patrol_columns_stay_away_from_player(){
        let at=[100.9,64.0,-100.9];for order in 0..8 {let points=columns(at,order);assert_eq!(points.len(),8);for p in points{assert!(super::super::dist2(at,p)>18.*18.);assert!(super::super::dist2(at,p)<24.*24.);}}
    }
}
