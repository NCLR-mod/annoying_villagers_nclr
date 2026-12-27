//! Bounded, save-resilient Greg night invasion. Based on the author's published
//! progression description and HerobrineVessels Greg/WorldEvents recall timing.
//! This is an independent Horizon adaptation; portal/recall cinematics and the
//! lethal-hit escape remain separate future work.
use mod_api::*;
use std::collections::HashSet;
use super::progression::Stage;
const GREG:&str="annoying_villagers_nclr:herobrine_greg";
const PLAN:&str="av_greg_invasion_plan_v1_";
pub(crate) const USED:&str="av_greg_invasion_used_v1";
pub(crate) const RECALL:&str="av_greg_invasion_recall_v1_";
const MEMBER:&str="av_invasion_member_v1_";
const NIGHT_START:i64=13000;
const LAST_ARRIVAL:i64=22200;
const WARNING:i64=600;
const MAX_LOCAL:usize=8;
const MAX_QUERY:usize=256;
const HIGH:[&str;8]=[
    "annoying_villagers_nclr:null","annoying_villagers_nclr:shadow_herobrine",
    "annoying_villagers_nclr:armored_herobrine","annoying_villagers_nclr:glaive_herobrine",
    "annoying_villagers_nclr:reaper_herobrine","annoying_villagers_nclr:swordsman_herobrine",
    "annoying_villagers_nclr:sledgehammer_herobrine","annoying_villagers_nclr:aegis_herobrine",
];
const REGULAR:[&str;3]=[
    "annoying_villagers_nclr:herobrine_clone","annoying_villagers_nclr:shadow_herobrine_clone",
    "annoying_villagers_nclr:transporter_herobrine_clone",
];
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Plan {day:i64,due:i64,warned:bool}
fn mix(mut v:u64)->u64{v^=v>>30;v=v.wrapping_mul(0xbf58476d1ce4e5b9);v^=v>>27;v=v.wrapping_mul(0x94d049bb133111eb);v^(v>>31)}
fn roll_for(uuid:u128,day:i64)->u64{mix(uuid as u64^(uuid>>64) as u64^(day as u64).rotate_left(17))}
fn plan_for(roll:u64,day:i64,night:i64)->Plan{
    // Actual source rolls 50% at night and chooses an arrival time in [13100,22200).
    // A late-loaded Greg still gives the source's full 600-tick warning, or skips the night.
    let due=(13100+((roll>>9)%9100) as i64).max(night+WARNING);
    Plan{day,due:if roll&1==0 && due<LAST_ARRIVAL{due}else{-1},warned:false}
}
fn plan_tag(plan:Plan)->String{format!("{PLAN}{}_{}_{}",plan.day,plan.due,u8::from(plan.warned))}
fn parse_plan(tag:&str)->Option<Plan>{let mut p=tag.strip_prefix(PLAN)?.split('_');let day=p.next()?.parse().ok()?;let due=p.next()?.parse().ok()?;let warned=match p.next()?{"0"=>false,"1"=>true,_=>return None};if p.next().is_some()||due!=-1&&!(NIGHT_START..LAST_ARRIVAL).contains(&due){return None}Some(Plan{day,due,warned})}
fn companions(roll:u64,room:usize)->Vec<&'static str>{
    if room<2{return vec![];}
    let high=1+(roll%3) as usize;let regular=1+((roll>>7)%3) as usize;
    let mut list=Vec::new();for i in 0..high.max(regular){
        if i<high{list.push(HIGH[(((roll>>13) as usize)+i)%HIGH.len()]);}
        if i<regular{list.push(REGULAR[(((roll>>21) as usize)+i)%REGULAR.len()]);}
    }list.truncate(room.min(6));list
}
fn recall_until(now:i64,roll:u64)->i64{now.saturating_add((5+(roll%11) as i64)*60*20)}
fn notice(h:&mut dyn ServerHost,level:LevelRef,at:[f64;3],text:String){
    for p in h.players().server_players().into_iter().take(32){if p.level(h)==Some(level)&&p.entity().position(h).is_some_and(|q|super::dist2(q,at)<=64.*64.){let _=p.action_bar(h,Text::literal(text.clone()));}}
}
fn replace_plan(h:&mut dyn ServerHost,e:EntityRef,old:Option<&str>,new:Plan)->bool{
    let tag=plan_tag(new);if old==Some(tag.as_str()){return true}if !e.add_tag(h,&tag){return false}if let Some(old)=old{let _=e.remove_tag(h,old);}true
}
fn try_greg(h:&mut dyn ServerHost,greg:EntityRef,level:LevelRef,local:usize,now:i64,day:i64,night:i64)->bool{
    if !super::encounters::enabled(h,level)||matches!(level.difficulty(h),None|Some("peaceful"|"minecraft:peaceful")){return false;}
    let (Some(uuid),Some(at),Some(tags))=(greg.known_uuid(h),greg.position(h),greg.tags(h))else{return false};
    if tags.iter().any(|s|s==USED||s==super::greg_escape::CANCELLED||s.starts_with(super::greg_escape::STATE)){return false;}
    let old=tags.iter().filter_map(|s|parse_plan(s).filter(|p|p.day==day).map(|p|(s,p))).max_by_key(|(_,p)|(p.warned,p.due)).map(|(s,_)|s);
    let roll=roll_for(uuid,day);
    let mut plan=if let Some(old)=old{parse_plan(old).unwrap()}else{
        let new=plan_for(roll,day,night);
        if !replace_plan(h,greg,None,new){return false;}
        // Remove expired per-night decisions; preserve the lifetime marker.
        for stale in tags.iter().filter(|s|s.starts_with(PLAN)){let _=greg.remove_tag(h,stale);}
        return false;
    };
    if plan.due<0{return false;}
    if !plan.warned&&night>=plan.due-WARNING {
        // Never skip the telegraph if the chunk was unloaded during the original time.
        plan.due=plan.due.max(night+WARNING);if plan.due>=LAST_ARRIVAL{plan.due=-1;replace_plan(h,greg,old.map(String::as_str),plan);return false;}
        plan.warned=true;if replace_plan(h,greg,old.map(String::as_str),plan){notice(h,level,at,"Greg 正召集 Herobrine 军团！阻止他可取消入侵。".into());}return false;
    }
    if !plan.warned||night<plan.due||night>=LAST_ARRIVAL{return false;}
    let kinds=companions(roll,MAX_LOCAL.saturating_sub(local));if kinds.len()<2{return false;}
    let present:Vec<_>=h.players().server_players().into_iter().filter(|p|p.level(h)==Some(level)).filter_map(|p|p.entity().position(h)).collect();
    let offsets=[(6.,0.),(-6.,0.),(0.,6.),(0.,-6.),(6.,6.),(-6.,6.),(6.,-6.),(-6.,-6.)];
    let mut sites=Vec::new();
    for (x,z) in offsets{let column=[at[0].floor()+0.5+x,at[1].floor(),at[2].floor()+0.5+z];
        let Some(site)=super::reinforcements::safe_column(h,level,column)else{continue};
        let block=site.map(|v|v.floor() as i32);
        if level.can_see_sky(h,[block[0],block[1]+1,block[2]])!=Some(true)||present.iter().any(|p|super::dist2(*p,site)<16.){continue;}
        sites.push(site);if sites.len()>=kinds.len(){break;}
    }
    if sites.len()<2||!greg.add_tag(h,USED){return false;}
    let expiry=recall_until(now,roll);let member=format!("{MEMBER}{expiry}");let mut spawned=0;
    for (kind,site) in kinds.into_iter().zip(sites){if let Some(e)=level.spawn_mob(h,kind,site,SpawnReason::Event){
        if e.add_tag(h,&member){spawned+=1;}else{let _=e.discard(h);}
    }}
    if spawned==0{let _=greg.remove_tag(h,USED);return false;}
    let _=greg.add_tag(h,&format!("{RECALL}{expiry}"));
    if let Some(old)=old{let _=greg.remove_tag(h,old);}
    notice(h,level,at,format!("Herobrine 入侵！{spawned} 名分身现身，约 {} 分钟后撤离。",(expiry-now)/1200));true
}

pub fn tick(h:&mut dyn ServerHost,tick:u64,stage:Stage,escape:&super::greg_escape::GregEscape){
    if tick%40!=0{return;}
    let mut players=h.players().server_players();players.sort_by_key(|p|p.uuid());let len=players.len();if len==0{return;}
    players.rotate_left((tick/40) as usize%len);let mut visited=HashSet::new();let mut started=false;
    for p in players.into_iter().take(8){
        let (Some(level),Some(at))=(p.level(h),p.entity().position(h))else{continue};
        let overworld=p.dimension(h).is_some_and(|x|x.to_string()=="minecraft:overworld");
        let (Some(now),Some(daytime))=(level.game_time(h),level.day_time(h))else{continue};
        let Some(near)=level.entities_in(h,[at[0]-48.,at[1]-20.,at[2]-48.],[at[0]+48.,at[1]+20.,at[2]+48.])else{continue};
        if near.len()>MAX_QUERY{continue;}
        let mut local=0;let mut gregs=Vec::new();
        for e in near{
            if e.is_alive(h)!=Some(true){continue;}
            let Some(kind)=super::kind_of(h,e)else{continue;};if !super::npc(&kind){continue;}
            local+=1;
            if super::skills::is_boss(&kind){
                // An expiry tag follows the actual member through reloads. Unloaded chunks
                // are not forced open, and unrelated existing mobs are never discarded.
                if e.tags(h).is_some_and(|tags|tags.iter().any(|s|s.strip_prefix(MEMBER).and_then(|v|v.parse::<i64>().ok()).is_some_and(|expiry|expiry<=now))){let uuid=if matches!(kind.as_str(),super::null_weapons::NULL|super::reaper_dragons::REAPER){e.known_uuid(h)}else{None};if e.discard(h){if let Some(uuid)=uuid{let _=super::null_weapons::retire(h,uuid);}}local-=1;continue;}
            }
            if kind==GREG&&visited.insert(e.id()){if !escape.recall_if_due(h,e,now){gregs.push(e);}}
        }
        if !overworld||stage!=Stage::Hard||started||!matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){continue;}
        let day=daytime.div_euclid(24000);let night=daytime.rem_euclid(24000);
        if !(NIGHT_START..LAST_ARRIVAL).contains(&night){continue;}
        for greg in gregs{if try_greg(h,greg,level,local,now,day,night){started=true;break;}}
    }
}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn schedule_is_bounded_persistent_and_gives_warning(){for r in 0..9999{let plan=plan_for(r,3,13000);assert_eq!(parse_plan(&plan_tag(plan)),Some(plan));if plan.due>=0{assert!(plan.due>=13600&&plan.due<LAST_ARRIVAL);assert_eq!(r&1,0);}}assert_eq!(plan_for(0,3,22000).due,-1);assert!(parse_plan("av_greg_invasion_plan_v1_1_5_0").is_none());}
    #[test]fn companions_include_high_and_regular_with_caps(){for r in 0..1000{for room in 0..10{let list=companions(r,room);assert!(list.len()<=6&&list.len()<=room);if room>=2{assert!(list.iter().any(|k|HIGH.contains(k)));assert!(list.iter().any(|k|REGULAR.contains(k)));}}assert!((6000..=18000).contains(&(recall_until(10,r)-10)));}}
}
