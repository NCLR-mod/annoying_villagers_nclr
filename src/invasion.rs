//! Bounded, save-resilient Greg night invasion. Based on the author's published
//! progression description and the archived 3.0.7 Greg source.
//! Collision-limited portal placement deliberately preserves player buildings.
use mod_api::*;
use std::collections::HashSet;
use super::progression::Stage;
const GREG:&str="annoying_villagers_nclr:herobrine_greg";
const PLAN:&str="av_greg_invasion_plan_v1_";
pub(crate) const USED:&str="av_greg_invasion_used_v1";
pub(crate) const RECALL:&str="av_greg_invasion_recall_v1_";
const MEMBER:&str="av_invasion_member_v1_";
const OWNER:&str="av_greg_invasion_owner_v1_";
const ALLY:&str="av_greg_invasion_ally_v1_";
const TRACKED:&str="av_greg_invasion_tracked_v1";
pub(crate) const EARLY:&str="av_greg_invasion_early_recall_v1";
const NIGHT_START:i64=13000;
const LAST_ARRIVAL:i64=22200;
const WARNING:i64=600;
const MAX_LOCAL:usize=8;
const MAX_QUERY:usize=256;
const ELITES:[&str;5]=["annoying_villagers_nclr:swordsman_herobrine","annoying_villagers_nclr:aegis_herobrine","annoying_villagers_nclr:glaive_herobrine","annoying_villagers_nclr:reaper_herobrine","annoying_villagers_nclr:sledgehammer_herobrine"];
const LOW_SHADOW:&str="annoying_villagers_nclr:low_shadow_herobrine_clone";
const NULL:&str="annoying_villagers_nclr:null";
const SHADOW:&str="annoying_villagers_nclr:shadow_herobrine";
#[derive(Clone,Copy,Debug,PartialEq)]
struct Formation{kind:&'static str,forward:f64,side:f64}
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
// Source 3.0.7: 25% Shadow, 25% Null, 50% elite formation.
// In the elite branch, five multi-member patterns each occupy 10%, solo 50%.
// All elite draws are without replacement, and low shadow is the only escort.
fn formation(branch:u64,pattern:u64,seed:u64)->Vec<Formation>{
    let at=|kind,forward,side|Formation{kind,forward,side};
    let single=match branch%4{0=>Some(SHADOW),2=>Some(NULL),_=>None};
    if let Some(kind)=single{return vec![at(kind,3.,0.)];}
    let mut elites=ELITES.to_vec();let mut random=seed;
    let mut elite=||{random=mix(random.wrapping_add(0x9e3779b97f4a7c15));let i=(random%elites.len()as u64)as usize;elites.swap_remove(i)};
    match pattern%10{
        0=>vec![at(elite(),3.,1.),at(elite(),3.,-1.),at(elite(),4.,0.)],
        1=>vec![at(LOW_SHADOW,3.,1.),at(elite(),3.,-1.),at(elite(),4.,0.)],
        2=>vec![at(elite(),3.,1.),at(elite(),3.,-1.)],
        3=>vec![at(LOW_SHADOW,3.,1.),at(LOW_SHADOW,3.,-1.),at(elite(),4.,0.)],
        4=>vec![at(elite(),3.,1.),at(LOW_SHADOW,3.,-1.)],
        _=>vec![at(elite(),3.,0.)],
    }
}
fn companions(roll:u64,room:usize)->Vec<Formation>{let list=formation(mix(roll^0xa9f7),mix(roll^0xc348),mix(roll^0x4dd6));if list.len()>room{Vec::new()}else{list}}
fn offset(at:[f64;3],yaw:f32,forward:f64,side:f64)->[f64;3]{let (s,c)=(yaw as f64).to_radians().sin_cos();[at[0]-s*forward+c*side,at[1],at[2]+c*forward+s*side]}
fn recall_until(now:i64,roll:u64)->i64{now.saturating_add((5+(roll%11) as i64)*60*20)}
fn notice(h:&mut dyn ServerHost,level:LevelRef,at:[f64;3],text:String){
    for p in h.players().server_players().into_iter().take(32){if p.level(h)==Some(level)&&p.entity().position(h).is_some_and(|q|super::dist2(q,at)<=64.*64.){let _=p.action_bar(h,Text::literal(text.clone()));}}
}
fn replace_plan(h:&mut dyn ServerHost,e:EntityRef,old:Option<&str>,new:Plan)->bool{
    let tag=plan_tag(new);if old==Some(tag.as_str()){return true}if !e.add_tag(h,&tag){return false}if let Some(old)=old{let _=e.remove_tag(h,old);}true
}
fn parse_uuid(s:&str)->Option<u128>{(s.len()==32).then_some(())?;let u=u128::from_str_radix(s,16).ok()?;(u!=0).then_some(u)}
fn dead_path(uuid:u128)->Option<ConfigPath>{ConfigPath::new(&format!("greg-invasion-companion-dead-v1-{uuid:032x}.dat")).ok()}
pub fn mark_dead(h:&mut dyn ServerHost,u:u128){if let Some(path)=dead_path(u){let _=h.world_data_files().write(&path,&[1]);}}
pub fn replace_member(h:&mut dyn ServerHost,original:EntityRef,replacement:EntityRef){
 let Some(owner)=original.tags(h).unwrap_or_default().iter().find_map(|t|t.strip_prefix(OWNER).and_then(parse_uuid))else{return};
 let Some(u)=replacement.uuid(h)else{return};if replacement.add_tag(h,&format!("{OWNER}{owner:032x}")){if let Some(g)=h.entity_by_uuid(EntityUuid(owner)){let _=g.add_tag(h,&format!("{ALLY}{u:032x}"));}}
}
pub fn death(h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
    let Some(e)=h.entity(event.entity)else{return;};if !e.tags(h).is_some_and(|tags|tags.iter().any(|t|t.strip_prefix(OWNER).and_then(parse_uuid).is_some())){return;}
    if let Some(path)=e.known_uuid(h).and_then(dead_path){let _=h.world_data_files().write(&path,&[1]);}
}
fn refresh_cohort(h:&mut dyn ServerHost,e:EntityRef,now:i64){
    let Some(tags)=e.tags(h)else{return;};if !tags.iter().any(|t|t==TRACKED)||tags.iter().any(|t|t==EARLY||t==super::greg_escape::CANCELLED||t.starts_with(super::greg_escape::STATE)){return;}
    let mut alive=0;for (t,id) in tags.iter().filter_map(|t|t.strip_prefix(ALLY).and_then(parse_uuid).map(|id|(t,id))){
        let dead=dead_path(id).is_some_and(|p|h.world_data_files().read(&p).is_ok_and(|v|v==[1]));
        if dead{if !e.remove_tag(h,t){alive+=1;}}else{alive+=1;}
    }
    if alive==0&&e.add_tag(h,&format!("{RECALL}{now}")){let _=e.add_tag(h,EARLY);}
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
    let kinds=companions(roll,MAX_LOCAL.saturating_sub(local));if kinds.is_empty(){return false;}
    let present:Vec<_>=h.players().server_players().into_iter().filter(|p|p.level(h)==Some(level)).filter_map(|p|p.entity().position(h)).collect();
    let yaw=greg.rotation(h).map(|r|r[0]).unwrap_or(0.);let mut sites=Vec::new();
    // Prefer source portal positions; safely search nearby alternatives rather
    // than reproduce clearSummonSpace's destructive block edits.
    for member in &kinds{
        let preferred=offset(at,yaw,member.forward,member.side);
        let site=[(0.,0.),(1.,0.),(-1.,0.),(0.,1.),(0.,-1.),(2.,0.),(-2.,0.),(0.,2.),(0.,-2.)].into_iter().find_map(|(x,z)|{
            let col=[(preferred[0]+x).floor()+0.5,at[1].floor(),(preferred[2]+z).floor()+0.5];
            let q=super::reinforcements::safe_column(h,level,col)?;
            if present.iter().any(|p|super::dist2(*p,q)<4.)||sites.iter().any(|p|super::dist2(*p,q)<0.75){None}else{Some(q)}
        });
        let Some(site)=site else{return false;};sites.push(site);
    }
    if !greg.add_tag(h,USED){return false;}
    let expiry=recall_until(now,roll);let member=format!("{MEMBER}{expiry}");let mut spawned=0;
    for (kind,site) in kinds.into_iter().zip(sites){if let Some(e)=level.spawn_mob(h,kind.kind,site,SpawnReason::Event){
        if let Some(id)=e.uuid(h){if e.add_tag(h,&member)&&e.add_tag(h,&format!("{OWNER}{uuid:032x}"))&&greg.add_tag(h,&format!("{ALLY}{id:032x}")){let _=e.set_rotation(h,yaw,0.);spawned+=1;continue;}}let _=e.discard(h);
    }}
    if spawned==0{let _=greg.remove_tag(h,USED);return false;}
    let _=greg.add_tag(h,TRACKED);let _=greg.add_tag(h,&format!("{RECALL}{expiry}"));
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
            if kind==GREG&&visited.insert(e.id()){refresh_cohort(h,e,now);if !escape.recall_if_due(h,e,now){gregs.push(e);}}
        }
        if !overworld||stage!=Stage::Hard||started||!matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){continue;}
        let day=daytime.div_euclid(24000);let night=daytime.rem_euclid(24000);
        if !(NIGHT_START..LAST_ARRIVAL).contains(&night){continue;}
        for greg in gregs{if try_greg(h,greg,level,local,now,day,night){let _=escape.observe(h,greg,GREG);started=true;break;}}
    }
}

#[cfg(test)]mod tests{
    use super::*;
    #[test]fn schedule_is_bounded_persistent_and_gives_warning(){for r in 0..9999{let plan=plan_for(r,3,13000);assert_eq!(parse_plan(&plan_tag(plan)),Some(plan));if plan.due>=0{assert!(plan.due>=13600&&plan.due<LAST_ARRIVAL);assert_eq!(r&1,0);}}assert_eq!(plan_for(0,3,22000).due,-1);assert!(parse_plan("av_greg_invasion_plan_v1_1_5_0").is_none());}
    #[test]fn companions_use_source_patterns_and_caps(){
        assert_eq!(formation(0,0,42)[0].kind,SHADOW);assert_eq!(formation(2,0,42)[0].kind,NULL);
        for p in 0..10{let f=formation(1,p,42);let count=f.iter().filter(|m|ELITES.contains(&m.kind)).count();let shadow=f.iter().filter(|m|m.kind==LOW_SHADOW).count();assert_eq!((count,shadow),match p{0=>(3,0),1=>(2,1),2=>(2,0),3=>(1,2),4=>(1,1),_=>(1,0)});let kinds:HashSet<_>=f.iter().filter(|m|ELITES.contains(&m.kind)).map(|m|m.kind).collect();assert_eq!(kinds.len(),count);}
        for r in 0..1000{for room in 0..8{let list=companions(r,room);assert!(list.len()<=3&&list.len()<=room);if room>=3{assert!(!list.is_empty());}}assert!((6000..=18000).contains(&(recall_until(10,r)-10)));}
        let south=offset([0.,64.,0.],0.,3.,1.);assert_eq!(south,[1.,64.,3.]);
    }
}
