//! Optional Heart Trial, independently adapted from the public gameplay
//! description of a combat trial unlocking a sword/heavy strike. This is
//! not a claim to reproduce the unavailable NetEase implementation.
use mod_api::*;
use super::progression::Stage;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const TOKEN:&str="annoying_villagers_nclr:heart_trial_sigil";
const TAG:&str="av_heart_trial_member_v1_";
const REWARDS:[&str;2]=["annoying_villagers_nclr:legendary_sword","annoying_villagers_nclr:heavy_attack_legendary_sword"];
const WAVES:[&[&str];3]=[
    &["annoying_villagers_nclr:low_herobrine_clone","annoying_villagers_nclr:low_shadow_herobrine_clone"],
    &["annoying_villagers_nclr:herobrine_clone","annoying_villagers_nclr:shadow_herobrine_clone"],
    &["annoying_villagers_nclr:shadow_herobrine"],
];
const LIMIT:i64=20*60*10;
const WORLD_RADIUS:f64=28.;
const MAX_MEMBERS:usize=32;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
#[repr(u8)]
enum Status{Waiting=0,Spawning=1,Fighting=2,Complete=3,Claimed=4,Failed=5}
impl Status{
    fn from(n:u8)->Option<Self>{Some(match n{0=>Self::Waiting,1=>Self::Spawning,2=>Self::Fighting,3=>Self::Complete,4=>Self::Claimed,5=>Self::Failed,_=>return None})}
    fn active(self)->bool{matches!(self,Self::Waiting|Self::Spawning|Self::Fighting)}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Trial{nonce:u64,status:Status,wave:u8,defeated:u8,reward:u8,origin:[i32;3],due:i64,deadline:i64,members:[u128;2]}
impl Trial{
    fn new(nonce:u64,origin:[i32;3],now:i64)->Self{
        Self{nonce,status:Status::Waiting,wave:0,defeated:0,reward:0,origin,due:now.saturating_add(40),deadline:now.saturating_add(LIMIT),members:[0;2]}
    }
    fn kinds(self)->&'static [&'static str]{WAVES[self.wave as usize]}
    fn expected(self)->u8{(1<<self.kinds().len())-1}
    fn at(self)->[f64;3]{[f64::from(self.origin[0])+0.5,f64::from(self.origin[1]),f64::from(self.origin[2])+0.5]}
    fn encode(self)->Vec<u8>{
        let mut v=Vec::with_capacity(73);
        v.push(1);v.extend(self.nonce.to_le_bytes());v.extend([self.status as u8,self.wave,self.defeated,self.reward]);
        for n in self.origin{v.extend(n.to_le_bytes());}
        v.extend(self.due.to_le_bytes());v.extend(self.deadline.to_le_bytes());
        for id in self.members{v.extend(id.to_le_bytes());}v
    }
    fn decode(v:&[u8])->Option<Self>{
        if v.len()!=73||v[0]!=1{return None;}
        let t=Self{nonce:u64::from_le_bytes(v[1..9].try_into().ok()?),status:Status::from(v[9])?,wave:v[10],defeated:v[11],reward:v[12],
            origin:[i32::from_le_bytes(v[13..17].try_into().ok()?),i32::from_le_bytes(v[17..21].try_into().ok()?),i32::from_le_bytes(v[21..25].try_into().ok()?)],
            due:i64::from_le_bytes(v[25..33].try_into().ok()?),deadline:i64::from_le_bytes(v[33..41].try_into().ok()?),
            members:[u128::from_le_bytes(v[41..57].try_into().ok()?),u128::from_le_bytes(v[57..73].try_into().ok()?)]};
        if t.nonce==0||t.wave>=3||t.reward>3||t.due<0||t.deadline<0||t.defeated&!t.expected()!=0{return None;}
        if matches!(t.status,Status::Complete|Status::Claimed)&&(t.wave!=2||t.defeated!=t.expected()){return None;}
        if t.status==Status::Claimed&&t.reward!=3||!matches!(t.status,Status::Complete|Status::Claimed)&&t.reward!=0{return None;}
        if t.status==Status::Fighting{
            let n=t.kinds().len();
            if t.members[..n].contains(&0)||t.members[n..].iter().any(|id|*id!=0)||(n==2&&t.members[0]==t.members[1]){return None;}
        }
        Some(t)
    }
    fn member_death(mut self,id:u128,now:i64)->Option<Self>{
        if self.status!=Status::Fighting||id==0||now>=self.deadline{return None;}
        let index=self.members.iter().position(|m|*m==id)?;
        if self.defeated&(1<<index)!=0{return None;}
        self.defeated|=1<<index;
        if self.defeated==self.expected(){
            if self.wave==2{self.status=Status::Complete;}
            else{self.wave+=1;self.status=Status::Waiting;self.defeated=0;self.members=[0;2];self.due=now.saturating_add(60);}
        }
        Some(self)
    }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Member{owner:u128,nonce:u64,wave:u8,deadline:i64}
impl Member{
    fn tag(self)->String{format!("{TAG}{:032x}_{}_{}_{}",self.owner,self.nonce,self.wave,self.deadline)}
    fn parse(s:&str)->Option<Self>{
        let mut p=s.strip_prefix(TAG)?.split('_');let id=p.next()?;if id.len()!=32{return None;}
        let owner=u128::from_str_radix(id,16).ok()?;let nonce=p.next()?.parse().ok()?;let wave=p.next()?.parse().ok()?;let deadline=p.next()?.parse().ok()?;
        (p.next().is_none()&&owner!=0&&nonce>0&&wave<3&&deadline>=0).then_some(Self{owner,nonce,wave,deadline})
    }
    fn matches(self,owner:u128,t:Trial)->bool{self.owner==owner&&self.nonce==t.nonce&&self.wave==t.wave&&self.deadline==t.deadline}
}
fn path(owner:u128)->Option<ConfigPath>{ConfigPath::new(&format!("heart-trial-v1-{owner:032x}.dat")).ok()}
fn read(h:&dyn ServerHost,owner:u128)->Result<Option<Trial>,()>{
    let p=path(owner).ok_or(())?;
    match h.world_data_files().read(&p){Ok(v)=>Trial::decode(&v).map(Some).ok_or(()),Err(ConfigFileError::NotFound)=>Ok(None),Err(_)=>Err(())}
}
fn save(h:&dyn ServerHost,owner:u128,t:Trial)->bool{
    path(owner).is_some_and(|p|h.world_data_files().write(&p,&t.encode()).is_ok())
}
fn now(h:&dyn ServerHost)->Option<i64>{h.level("minecraft:overworld")?.game_time(h)}
fn member(h:&dyn Host,e:EntityRef)->Option<Member>{e.tags(h)?.iter().find_map(|s|Member::parse(s))}
fn message(h:&mut dyn ServerHost,owner:u128,text:String){
    if let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==owner){let _=p.action_bar(h,Text::literal(text));}
}
fn sites(h:&dyn ServerHost,level:LevelRef,t:Trial)->Vec<[f64;3]>{
    if !super::encounters::enabled(h,level)||matches!(level.difficulty(h),None|Some("peaceful"|"minecraft:peaceful")){return vec![];}
    let at=t.at();
    let Some(near)=level.entities_in(h,[at[0]-24.,at[1]-12.,at[2]-24.],[at[0]+24.,at[1]+12.,at[2]+24.])else{return vec![];};
    if near.len()>256||near.iter().filter(|&&e|e.is_alive(h)==Some(true)&&super::kind_of(h,e).is_some_and(|k|super::npc(&k))).count()+t.kinds().len()>8{return vec![];}
    let players:Vec<_>=h.players().server_players().into_iter().filter(|p|p.level(h)==Some(level)).filter_map(|p|p.entity().position(h)).collect();
    let mut places=Vec::new();
    for (x,z) in [(8.,0.),(-8.,0.),(0.,8.),(0.,-8.),(6.,6.),(-6.,6.),(6.,-6.),(-6.,-6.)]{
        let column=[at[0]+x,at[1],at[2]+z];
        let Some(site)=super::reinforcements::safe_column(h,level,column)else{continue;};
        let pos=site.map(|v|v.floor() as i32);
        if level.can_see_sky(h,[pos[0],pos[1]+1,pos[2]])!=Some(true)||players.iter().any(|p|super::dist2(*p,site)<16.){continue;}
        places.push(site);if places.len()==t.kinds().len(){break;}
    }
    places
}
#[derive(Clone,Copy)]
struct Track{id:u32,uuid:u128,member:Member}
#[derive(Clone,Copy)]
struct Death{track:Track,administrative:bool}
#[derive(Default)]
struct Runtime{members:HashMap<u32,Track>,loaded:VecDeque<u32>,deaths:VecDeque<Death>}
#[derive(Default)]
pub struct HeartTrial{state:Mutex<Runtime>}
impl HeartTrial{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=Runtime::default();}}
    pub fn join(&self,event:&EntityJoinLevelEvent<'_>){
        if event.loaded_from_disk&&WAVES.iter().any(|wave|wave.contains(&event.kind)){if let Ok(mut s)=self.state.lock(){if s.loaded.len()<128{s.loaded.push_back(event.entity);}}}
    }
    fn track(&self,e:EntityRef,uuid:u128,m:Member)->bool{
        self.state.lock().is_ok_and(|mut s|{
            if s.members.len()>=MAX_MEMBERS&&!s.members.contains_key(&e.id()){return false;}
            s.members.insert(e.id(),Track{id:e.id(),uuid,member:m});true
        })
    }
    // Bounded nearby scan fallback if mass chunk loading overflowed the
    // entity-join queue. Only tagged trial members may be retired.
    pub fn observe(&self,h:&mut dyn ServerHost,e:EntityRef,k:&str,tick:u64)->bool{
        if tick%20!=0||!WAVES.iter().any(|wave|wave.contains(&k)){return false;}
        if self.state.lock().is_ok_and(|s|s.members.contains_key(&e.id())){return false;}
        let (Some(m),Some(time))=(member(h,e),now(h))else{return false;};
        let valid=time<m.deadline&&match read(h,m.owner){
            Ok(Some(t))=>t.status.active()&&m.matches(m.owner,t),
            Ok(None)=>false,
            Err(())=>true, // transient storage refusal is not proof of an obsolete entity
        };
        if valid&&e.uuid(h).is_some_and(|uuid|self.track(e,uuid,m)){false}
        else{e.discard(h)}
    }
    pub fn click(&self,side:&mut HostSide,event:&mut RightClickItemEvent<'_>,stage:Stage)->Option<Flow>{
        let HostSide::Server(h)=side else{return None};let h=&mut **h;
        if event.click.stack.item().id(h)!=TOKEN{return None;}
        let owner=event.click.player;
        let p=h.players().server_players().into_iter().find(|p|p.uuid()==owner)?;
        if stage!=Stage::Hard||!matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){
            message(h,owner,"心相试炼需要高级世界阶段及生存/冒险模式".into());return Some(Flow::Cancel);
        }
        let (Some(level),Some(pos),Some(l),Some(time))=(p.level(h),p.entity().position(h),h.living(p.entity()),now(h))else{return Some(Flow::Cancel);};
        if time<0||p.dimension(h).is_none_or(|d|d.to_string()!="minecraft:overworld")||p.entity().is_alive(h)!=Some(true){return Some(Flow::Cancel);}
        let old=match read(h,owner){Ok(old)=>old,Err(())=>{message(h,owner,"无法读取试炼记录，已保留印记".into());return Some(Flow::Cancel);}};
        if let Some(t)=old{
            if t.status==Status::Claimed||t.status==Status::Complete{message(h,owner,"此存档的心相试炼已经完成".into());return Some(Flow::Cancel);}
            if t.status.active()&&time<t.deadline{message(h,owner,format!("心相试炼正在进行：第 {} / 3 轮",t.wave+1));return Some(Flow::Cancel);}
        }
        if old.is_some_and(|t|t.nonce==u64::MAX){return Some(Flow::Cancel);}
        let nonce=old.map(|t|t.nonce+1).unwrap_or(1).max(time.max(0) as u64);
        let t=Trial::new(nonce,pos.map(|v|v.floor() as i32),time);
        if sites(h,level,t).len()!=t.kinds().len(){message(h,owner,"请在开阔的地面开启试炼，周围需有安全落点".into());return Some(Flow::Cancel);}
        let slot=if event.click.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};
        let Some(held)=l.equipment(h,slot).filter(|s|s.item().id(h)==TOKEN&&s==event.click.stack)else{return Some(Flow::Cancel);};
        let remainder=if held.count()==1{Some(None)}else{let mut s=held.clone();s.set_count(held.count()-1).ok().map(|_|Some(s))};
        let Some(remainder)=remainder else{return Some(Flow::Cancel);};
        // A provisional record cannot spawn a wave unless the actual token
        // write succeeds and the final Waiting record has been persisted.
        if !save(h,owner,Trial{status:Status::Spawning,..t}){message(h,owner,"无法保存试炼，印记未消耗".into());return Some(Flow::Cancel);}
        if l.set_equipment(h,slot,remainder).ok()!=Some(true){
            let _=save(h,owner,Trial{status:Status::Failed,..t});message(h,owner,"印记扣费失败，试炼已取消".into());return Some(Flow::Cancel);
        }
        if !save(h,owner,t){
            let mut refund=held;let returned=refund.set_count(1).is_ok()&&p.give_stack(h,refund).is_ok();
            let _=save(h,owner,Trial{status:Status::Failed,..t});
            message(h,owner,if returned{"试炼保存失败，印记已返还"}else{"试炼保存失败，印记未能返还"}.into());
            return Some(Flow::Cancel);
        }
        message(h,owner,"心相试炼：三轮挑战开始，留在印记附近，击败所有挑战者".into());
        let _=level.play_sound(h,"minecraft:block.beacon.activate",t.at(),SoundSource::Players,1.,1.);
        *event.cancellation_result=InteractionResult::SuccessServer;Some(Flow::Cancel)
    }
    pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
        if event.cancelled||!WAVES.iter().any(|wave|wave.contains(&event.kind)){return;}
        let Some(e)=h.entity(event.entity)else{return;};
        let (Some(m),Some(uuid))=(member(h,e),e.known_uuid(h))else{return;};
        // The SDK death hook is cancellable by later mods. Confirm that
        // the previously identified entity really died before issuing a win.
        let record=Death{track:Track{id:e.id(),uuid,member:m},administrative:matches!(event.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world")};
        if let Ok(mut s)=self.state.lock(){if s.deaths.len()<128&&!s.deaths.iter().any(|d|d.track.uuid==uuid){s.deaths.push_back(record);}}
    }
    fn record_death(&self,h:&mut dyn ServerHost,d:Death,time:i64){
        if h.entity(d.track.id).is_some_and(|e|e.known_uuid(h)==Some(d.track.uuid)&&e.is_alive(h)==Some(true)){return;}
        let m=d.track.member;
        let Ok(Some(t))=read(h,m.owner)else{return;};
        if !m.matches(m.owner,t)||t.status!=Status::Fighting{return;}
        if d.administrative{
            let _=save(h,m.owner,Trial{status:Status::Failed,..t});message(h,m.owner,"试炼因挑战者被移除而终止".into());return;
        }
        if let Some(next)=t.member_death(d.track.uuid,time){if save(h,m.owner,next){
            if next.status==Status::Complete{message(h,m.owner,"心相试炼完成！即将发放传奇之剑与重击奖励。".into());}
            else if next.status==Status::Waiting{message(h,m.owner,format!("第 {} 轮通过，准备下一轮！",t.wave+1));}
        }}
    }
    fn cleanup_trial(&self,h:&mut dyn ServerHost,owner:u128,t:Trial){
        let Some(level)=h.level("minecraft:overworld")else{return;};let at=t.at();
        let Some(near)=level.entities_in(h,[at[0]-40.,at[1]-20.,at[2]-40.],[at[0]+40.,at[1]+20.,at[2]+40.])else{return;};
        for e in near.into_iter().take(256){
            if member(h,e).is_some_and(|m|m.owner==owner&&m.nonce==t.nonce){let _=e.discard(h);}
        }
    }
    fn spawn(&self,h:&mut dyn ServerHost,p:PlayerRef,t:Trial,time:i64){
        let owner=p.uuid();let Some(level)=p.level(h)else{return;};
        let places=sites(h,level,t);
        if places.len()!=t.kinds().len(){let _=save(h,owner,Trial{due:time.saturating_add(100),..t});return;}
        if !save(h,owner,Trial{status:Status::Spawning,..t}){return;}
        let mut ids=[0;2];let mut spawned=Vec::new();let mut rollback_ok=true;
        let marker=Member{owner,nonce:t.nonce,wave:t.wave,deadline:t.deadline};
        for (index,(&kind,site)) in t.kinds().iter().zip(places).enumerate(){
            let Some(e)=level.spawn_mob(h,kind,site,SpawnReason::Event)else{break;};
            let Some(uuid)=e.uuid(h)else{rollback_ok&=e.discard(h);break;};
            if !e.add_tag(h,&marker.tag())||!self.track(e,uuid,marker){rollback_ok&=e.discard(h);break;}
            if let Some(m)=h.mob(e){let _=m.set_persistence_required(h);}
            ids[index]=uuid;spawned.push(e);
        }
        if spawned.len()!=t.kinds().len(){
            for e in spawned{rollback_ok&=e.discard(h);}
            // Retry only when every partially spawned entity was retired.
            // Otherwise fail closed rather than duplicating a wave.
            let next=if rollback_ok{Trial{due:time.saturating_add(100),..t}}else{Trial{status:Status::Failed,..t}};
            let _=save(h,owner,next);return;
        }
        let live=Trial{status:Status::Fighting,members:ids,defeated:0,..t};
        if !save(h,owner,live){for e in spawned{let _=e.discard(h);}return;}
        message(h,owner,format!("心相试炼 第 {} / 3 轮：{} 名挑战者！",t.wave+1,t.kinds().len()));
        let _=level.play_sound(h,"minecraft:entity.warden.emerge",t.at(),SoundSource::Hostile,0.7,1.);
    }
    fn claim(&self,h:&mut dyn ServerHost,p:PlayerRef,mut t:Trial){
        let owner=p.uuid();
        for (i,id) in REWARDS.iter().enumerate(){
            if t.reward&(1<<i)!=0{continue;}
            let Some(stack)=super::make_stack(h,id)else{return;};
            let next=Trial{reward:t.reward|(1<<i),..t};
            // Write each claim marker before the grant. Known write refusals
            // give nothing; restore the marker on refusal. Crash ambiguity
            // is fail-closed (never duplicate a unique reward).
            if !save(h,owner,next){return;}
            if p.give_stack(h,stack).is_err(){let _=save(h,owner,t);return;}
            t=next;
        }
        if t.reward==3&&save(h,owner,Trial{status:Status::Claimed,..t}){
            message(h,owner,"试炼奖励已领取：传奇之剑与重击之剑".into());
        }
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
        if tick%20!=0{return;}
        let Some(time)=now(h)else{return;};
        let (loaded,members,deaths)=self.state.lock().map(|mut s|{
            let n=s.loaded.len().min(16);let loaded=s.loaded.drain(..n).collect::<Vec<_>>();
            let n=s.deaths.len().min(32);let deaths=s.deaths.drain(..n).collect::<Vec<_>>();
            (loaded,s.members.clone(),deaths)
        }).unwrap_or_default();
        for death in deaths{self.record_death(h,death,time);}
        for id in loaded{
            let Some(e)=h.entity(id)else{continue;};
            if let (Some(uuid),Some(m))=(e.known_uuid(h),member(h,e)){
                let valid=time<m.deadline&&match read(h,m.owner){Ok(Some(t))=>t.status.active()&&m.matches(m.owner,t),Ok(None)=>false,Err(())=>true};
                if !valid||!self.track(e,uuid,m){let _=e.discard(h);}
            }
        }
        // Remove only our own expired or obsolete trial NPCs, even while the
        // trial owner is offline; leave untagged patrols untouched.
        for (id,r) in members{
            let Some(e)=h.entity(r.id).filter(|e|e.known_uuid(h)==Some(r.uuid)&&e.is_alive(h)==Some(true))else{if let Ok(mut s)=self.state.lock(){s.members.remove(&id);}continue;};
            let obsolete=time>=r.member.deadline||read(h,r.member.owner).ok().flatten().is_some_and(|t|!t.status.active()||!r.member.matches(r.member.owner,t));
            if obsolete{let _=e.discard(h);if let Ok(mut s)=self.state.lock(){s.members.remove(&id);}}
        }
        // Modest polling rate for world files; nearby death events update
        // the records immediately. Stable rotation gives every player turns.
        if tick%40!=0{return;}
        let mut players=h.players().server_players();players.sort_by_key(|p|p.uuid());
        let n=players.len();if n==0{return;}players.rotate_left((tick/40) as usize%n);
        for p in players.into_iter().take(8){
            let owner=p.uuid();let Ok(Some(t))=read(h,owner)else{continue;};
            if t.status==Status::Complete&&p.entity().is_alive(h)==Some(true){self.claim(h,p,t);continue;}
            if !t.status.active(){continue;}
            if time>=t.deadline||t.status==Status::Spawning{
                if save(h,owner,Trial{status:Status::Failed,..t}){self.cleanup_trial(h,owner,t);message(h,owner,"心相试炼中断或超时，可以重新使用印记".into());}
                continue;
            }
            let present=p.dimension(h).is_some_and(|d|d.to_string()=="minecraft:overworld")&&p.entity().position(h).is_some_and(|at|super::dist2(at,t.at())<=WORLD_RADIUS*WORLD_RADIUS)&&matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure));
            if present&&t.status==Status::Waiting&&time>=t.due{self.spawn(h,p,t,time);}
            else if present&&tick%200==0&&t.status==Status::Fighting{
                message(h,owner,format!("心相试炼 第 {} / 3 轮，剩余 {} 名，{} 秒",t.wave+1,t.kinds().len().saturating_sub(t.defeated.count_ones() as usize),(t.deadline-time).max(0)/20));
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn three_waves_only_actual_matching_member_deaths(){
        let mut t=Trial::new(1,[0,64,0],100);assert_eq!(Trial::decode(&t.encode()),Some(t));assert!(t.member_death(1,200).is_none());
        t.status=Status::Fighting;t.members=[10,11];assert!(t.member_death(99,200).is_none());
        t=t.member_death(10,201).unwrap();assert_eq!(t.defeated,1);assert!(t.member_death(10,202).is_none());
        t=t.member_death(11,203).unwrap();assert_eq!(t.wave,1);assert_eq!(t.status,Status::Waiting);
        t.status=Status::Fighting;t.members=[12,13];t=t.member_death(12,300).unwrap();t=t.member_death(13,301).unwrap();
        assert_eq!(t.wave,2);t.status=Status::Fighting;t.members=[14,0];t=t.member_death(14,400).unwrap();assert_eq!(t.status,Status::Complete);
        assert!(t.member_death(14,401).is_none());assert_eq!(Trial::decode(&t.encode()),Some(t));
    }
    #[test]fn corrupt_trials_and_stale_member_tags_are_refused(){
        let mut t=Trial::new(1,[0,64,0],100);let mut b=t.encode();b[0]=2;assert!(Trial::decode(&b).is_none());
        t.status=Status::Fighting;t.members=[8,8];assert!(Trial::decode(&t.encode()).is_none());
        t.status=Status::Complete;assert!(Trial::decode(&t.encode()).is_none());t.status=Status::Fighting;
        let m=Member{owner:42,nonce:1,wave:0,deadline:t.deadline};assert_eq!(Member::parse(&m.tag()),Some(m));assert!(m.matches(42,t));assert!(!m.matches(43,t));
        t.wave=1;assert!(!m.matches(42,t));assert!(Member::parse("av_heart_trial_member_v1_bad").is_none());
    }
}
