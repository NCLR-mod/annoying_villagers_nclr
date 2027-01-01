//! Selected source RigStunController behavior on supported ordinary NPCs.
//! The pinned SDK exposes native no-AI and real damage events; never seize
//! the no-AI state of a boss, transformation or an unrelated already-frozen mob.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const MARK:&str="av_rig_stun_v1_";
const MAX:usize=24;
const COMBO_HITS:u8=3;const COMBO_WINDOW:u64=40;const FLINCH_TICKS:u64=8;const FLINCH_IMMUNITY:u64=30;
const MAX_STREAKS:usize=192;
const MAX_ESCAPE_CHARGES:usize=192;
const ESCAPE_CHECK_RETRY:i64=5;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Reaction{Backward,Left,Right,Down,DownBack,DownLeft,DownRight,Super,Landing,Flinch,WakeLeft,WakeRight}
impl Reaction{
 fn spec(self)->(u64,u16,bool){match self{Self::Backward=>(21,super::poses::STUN_BACK,false),Self::Left=>(19,super::poses::STUN_LEFT,false),Self::Right=>(17,super::poses::STUN_RIGHT,false),Self::Down=>(78,super::poses::STUN_DOWN,true),Self::DownBack=>(47,super::poses::STUN_DOWN_BACK,true),Self::DownLeft=>(78,super::poses::STUN_DOWN_LEFT,true),Self::DownRight=>(78,super::poses::STUN_DOWN_RIGHT,true),Self::Super=>(50,super::poses::STUN_SUPER,true),Self::Landing=>(17,super::poses::STUN_LANDING,false),Self::Flinch=>(FLINCH_TICKS,super::poses::STUN_FLINCH,false),Self::WakeLeft=>(12,super::poses::STUN_WAKE_LEFT,false),Self::WakeRight=>(12,super::poses::STUN_WAKE_RIGHT,false)}}
 fn recovering(self)->bool{matches!(self,Self::WakeLeft|Self::WakeRight)}
}
#[derive(Clone,Copy)]struct Motion{level:LevelRef,forward:[f64;2],last:i64}
#[derive(Clone,Copy)]struct Stun{uuid:u128,until:i64,chain:u8,pose:Reaction,motion:Option<Motion>,escape_check:Option<i64>}
// A temporary source escape opportunity, not an unconditional dodge cooldown.
#[derive(Clone,Copy)]struct EscapeCharge{uuid:u128,level:LevelRef,until:i64,contact:i64,last_seen:u64}
fn extend_escape(old_until:i64,now:i64)->i64{let remaining=old_until.saturating_sub(now).max(0);if remaining<100{now.saturating_add(remaining).saturating_add(20)}else{old_until}}
fn escape_due(s:Stun,now:i64)->bool{s.pose.spec().2&&now<s.until&&s.escape_check.is_some_and(|at|now>=at)}
fn chain_for(old:Option<Stun>,forced:Option<Reaction>)->u8{if matches!(forced,Some(Reaction::Landing|Reaction::Flinch)){1}else if forced.is_some(){4}else{old.filter(|o|!o.pose.recovering()).map(|o|o.chain.saturating_add(1)).unwrap_or(1)}}
#[derive(Clone)]struct Critical{owner:u128,kind:String,tick:u64}
#[derive(Clone)]struct Hit{id:u32,kind:String,critical:Option<(u32,u128)>,rig_critical:Option<u128>,fall:bool,attacker:Option<u32>,tick:u64}
#[derive(Clone,Copy,Default)]struct Streak{attacker:u128,first:u64,last:u64,count:u8,immune_until:u64}
fn record_hit(s:&mut Streak,attacker:u128,now:u64)->bool{
 if attacker==0||now<s.immune_until{return false}
 if s.count>0&&s.attacker==attacker&&s.last==now{return false}
 if s.count==0||s.attacker!=attacker||now.saturating_sub(s.first)>COMBO_WINDOW{
   s.attacker=attacker;s.first=now;s.last=now;s.count=1;return false
 }
 s.last=now;s.count=s.count.saturating_add(1);
 if s.count>=COMBO_HITS{s.count=0;s.immune_until=now+FLINCH_TICKS+FLINCH_IMMUNITY;true}else{false}
}
// A confirmed source launcher is applied after the next damage reaction pass:
// installing a stun resets velocity, so applying it earlier would erase the lift.
#[derive(Clone,Copy)]struct Launch{uuid:u128,level:LevelRef,tick:u64,speed:f64}
fn launch_velocity(current:[f64;3],speed:f64)->Option<[f64;3]>{
 if !current.iter().all(|v|v.is_finite())||!speed.is_finite()||speed<=0.{return None}
 Some([current[0],current[1].max(speed),current[2]])
}
fn launch_due(queued:u64,now:u64)->bool{now>queued&&now.saturating_sub(queued)<=2}
#[derive(Default)]struct State{launches:HashMap<u32,Launch>,escapes:HashMap<u32,EscapeCharge>,streaks:HashMap<u128,Streak>,tick:u64,active:HashMap<u32,Stun>,critical:HashMap<u32,Critical>,hits:Vec<Hit>,cleanup:VecDeque<u32>}
#[derive(Default)]pub struct Stuns(Mutex<State>);
pub fn supported(k:&str)->bool{super::villager_society::soldier(k)||k==super::KNIGHT||super::tiers::tier(k).is_some()}
fn combo_supported(k:&str)->bool{
 k=="minecraft:player"||((super::manual_actor(k)||matches!(super::team(k),Some(super::Team::Raider)))&&!super::golem_actor(k)&&!super::skills::is_boss(k))
}
fn tag(until:i64)->String{format!("{MARK}{until}")}
fn marked(h:&dyn Host,e:EntityRef)->bool{e.tags(h).is_some_and(|t|t.iter().any(|s|s.starts_with(MARK)))}
fn restore(h:&mut dyn ServerHost,e:EntityRef){
 if !marked(h,e){return}if let Some(m)=h.mob(e){let _=m.set_no_ai(h,false);}for s in e.tags(h).unwrap_or_default().iter().filter(|s|s.starts_with(MARK)){let _=e.remove_tag(h,s);}super::poses::send(h,e,super::poses::CLEAR);
}
fn stable_reaction(old:Option<Reaction>,forced:Option<Reaction>)->bool{
 old.is_some_and(|s|s.spec().2||matches!(s,Reaction::Landing|Reaction::Flinch)) ||
 (forced==Some(Reaction::Landing)&&old.is_some())
}
fn knockdown_roll(roll:u8)->Reaction{match roll%4{0=>Reaction::DownLeft,1=>Reaction::DownRight,2=>Reaction::DownBack,_=>Reaction::Down}}
fn next_reaction(chain:u8,previous:Option<Reaction>,roll:u8)->Reaction{match chain{1=>Reaction::Backward,2=>if roll%2==0{Reaction::Left}else{Reaction::Right},3=>if previous==Some(Reaction::Left){Reaction::Right}else{Reaction::Left},_=>knockdown_roll(roll)}}
fn motion_forward(h:&dyn Host,e:EntityRef)->[f64;2]{
 let v=e.view_vector(h).map(|v|[v[0],v[2]]).filter(|f|f.iter().all(|v|v.is_finite())&&f[0].hypot(f[1])>0.001);
 v.unwrap_or_else(||e.body_yaw(h).filter(|v|v.is_finite()).map(|v|{let a=f64::from(v).to_radians();[-a.sin(),a.cos()]}).unwrap_or([0.,1.]))
}
// A source reaction has authored local X/Z root movement; the sprite
// subtracts it from each limb. Apply it once per actual server game tick,
// never catch up missed ticks, and stop at loaded collision/ground bounds.
fn reaction_step(h:&mut dyn ServerHost,e:EntityRef,level:LevelRef,delta:[f64;3]){
 if e.is_passenger(h)==Some(true)||e.vehicle(h).is_some(){return}
 let (Some(at),Some(bb))=(e.position(h),e.bounding_box(h))else{return};
 let d=delta[0].hypot(delta[2]);if !d.is_finite()||d<0.001||d>0.551{return}
 let n=(d/0.12).ceil() as usize;let grounded=e.on_ground(h)==Some(true);
 let mut dst=at;
 for i in 1..=n{
  let v=delta.map(|x|x*i as f64/n as f64);
  let q=[at[0]+v[0],at[1],at[2]+v[2]];
  let b=[bb[0][0]+v[0]+0.001,bb[0][1]+0.001,bb[0][2]+v[2]+0.001,bb[1][0]+v[0]-0.001,bb[1][1]-0.001,bb[1][2]+v[2]-0.001];
  let floor=[b[0]+0.02,at[1]-0.35,b[2]+0.02,b[3]-0.02,at[1],b[5]-0.02];
  let loaded=[(b[0],b[2]),(b[0],b[5]),(b[3],b[2]),(b[3],b[5])].into_iter().all(|(x,z)|level.is_loaded(h,[x.floor()as i32,at[1].floor()as i32,z.floor()as i32]));
  if !loaded||level.has_collisions(h,b)!=Some(false)||(grounded&&level.has_collisions(h,floor)!=Some(true)){break}
  dst=q;
 }
 if super::dist2(at,dst)>0.000001{let velocity=e.velocity(h);if e.teleport_to(h,dst,None)&&!grounded{if let Some(v)=velocity{let _=e.set_velocity(h,[0.,v[1],0.]);}}}
}
fn reaction_interval(start:i64,until:i64,last:i64,now:i64)->Option<(f32,f32)>{
 if now<=last||now<=start||now>until{return None}
 let elapsed=now.saturating_sub(start);
 Some(((elapsed-1)as f32,elapsed as f32))
}
fn elapsed_step(stun:Stun,now:i64)->Option<(f32,f32)>{
 let m=stun.motion?;let duration=stun.pose.spec().0 as i64;
 reaction_interval(stun.until.saturating_sub(duration),stun.until,m.last,now)
}
impl Stuns{
 pub fn reset(&self){if let Ok(mut s)=self.0.lock(){*s=State::default()}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if supported(e.kind)||combo_supported(e.kind){if let Ok(mut s)=self.0.lock(){s.escapes.remove(&e.entity);if e.loaded_from_disk&&s.cleanup.len()<128{s.cleanup.push_back(e.entity)}}}}
 pub fn leave(&self,id:u32){if let Ok(mut s)=self.0.lock(){s.escapes.remove(&id);s.launches.remove(&id);}}
 pub fn queue_launch(&self,h:&dyn ServerHost,e:EntityRef,tick:u64,speed:f64){
  if e.is_alive(h)!=Some(true)||e.is_passenger(h)==Some(true)||e.vehicle(h).is_some()||!matches!(speed,1.85|2.85){return}
  let (Some(uuid),Some(level))=(e.known_uuid(h),e.level(h))else{return};
  if let Ok(mut s)=self.0.lock(){
   if s.launches.len()>=96&&!s.launches.contains_key(&e.id()){return}
   let speed=s.launches.get(&e.id()).filter(|v|v.uuid==uuid&&v.level==level&&v.tick==tick).map_or(speed,|v|v.speed.max(speed));
   s.launches.insert(e.id(),Launch{uuid,level,tick,speed});
  }
 }
 /// Called only for a confirmed hostile tracked obsidian contact. The source
 /// increments AVNpc/SmartNpc escape opportunity by 20 if below 100, then
 /// decreases it each mob tick. We use actual level time and the existing
 /// bounded five-tick contact sweep rather than a new unbounded scan.
 pub fn obsidian_contact(&self,h:&dyn ServerHost,e:EntityRef,tick:u64){
  if e.is_alive(h)!=Some(true)||!super::kind_of(h,e).is_some_and(|k|supported(&k)){return}
  let (Some(uuid),Some(level))=(e.known_uuid(h),e.level(h))else{return};let Some(now)=level.game_time(h)else{return};
  if let Ok(mut s)=self.0.lock(){
   if s.escapes.len()>=MAX_ESCAPE_CHARGES&&!s.escapes.contains_key(&e.id()){return}
   let old=s.escapes.get(&e.id()).copied().filter(|v|v.uuid==uuid&&v.level==level&&now>=v.contact);
   if old.is_some_and(|v|v.contact==now){return}
   let until=extend_escape(old.map_or(now,|v|v.until),now);
   s.escapes.insert(e.id(),EscapeCharge{uuid,level,until,contact:now,last_seen:tick});
  }
 }
 pub fn stopping(&self,h:&mut dyn ServerHost){let active=self.0.lock().map(|s|s.active.clone()).unwrap_or_default();for (id,s) in active{if let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(s.uuid)){restore(h,e)}}self.reset();}
 pub fn critical(&self,h:&mut dyn ServerHost,e:&CriticalHitEvent<'_>){
  if !e.critical||!supported(e.target_kind){return}let Some(p)=h.players().acting_player()else{return};
  if let Ok(mut s)=self.0.lock(){let tick=s.tick;if s.critical.len()<32{s.critical.insert(p.entity().id(),Critical{owner:p.uuid(),kind:e.target_kind.into(),tick});}}
 }
 pub fn post(&self,e:&LivingDamagePostEvent<'_>,rig_critical:Option<u128>){
  if e.entity<=0||(!supported(e.kind)&&!combo_supported(e.kind))||!e.container.health_damage().is_finite()||e.container.health_damage()<=0.{return}
  if let Ok(mut s)=self.0.lock(){if s.hits.len()>=64{return}let tick=s.tick;
   let active=s.active.get(&(e.entity as u32)).is_some_and(|v|v.pose!=Reaction::Flinch);let fall=e.source.damage_type=="minecraft:fall"&&e.container.health_damage()>1.;
   let critical=if e.source.causing>0&&e.source.direct==e.source.causing&&e.source.damage_type=="minecraft:player_attack"{
    s.critical.remove(&(e.source.causing as u32)).filter(|v|v.kind==e.kind&&tick.saturating_sub(v.tick)<=1).map(|v|(e.source.causing as u32,v.owner))
   }else{None};
   let attacker=(combo_supported(e.kind)&&e.source.causing>0&&e.source.causing==e.source.direct&&e.source.causing!=e.entity&&matches!(e.source.damage_type,"minecraft:player_attack"|"minecraft:player_attack_sweep"|"minecraft:mob_attack"|"minecraft:mob_attack_no_aggro")).then_some(e.source.causing as u32);
   // RigDamageContext in the original triggers stun on a true NPC
   // critical, unlike vanilla player criticals (only 30%). Require
   // positive post-health damage and a supported NPC; ordinary player
   // flinch stays on the requested three-contact path.
   let rig_critical=rig_critical.filter(|_|supported(e.kind));
   if active||fall||critical.is_some()||rig_critical.is_some()||attacker.is_some(){s.hits.push(Hit{id:e.entity as u32,kind:e.kind.to_owned(),critical,rig_critical,fall,attacker,tick});}
  }
 }
 pub fn block(&self,e:&LivingIncomingDamageEvent<'_>)->bool{
  if matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world"){return false}
  self.0.lock().is_ok_and(|s|{
   let direct=e.source.causing>0&&e.source.direct==e.source.causing&&s.active.contains_key(&(e.source.causing as u32));
   let protected=e.source.causing>0&&s.active.get(&(e.entity as u32)).is_some_and(|a|a.pose.spec().2)&&!matches!(e.source.damage_type,"minecraft:explosion"|"minecraft:player_explosion"|"minecraft:magic"|"minecraft:indirect_magic"|"minecraft:sonic_boom");
   direct||protected
  })
 }
 pub fn react(&self,h:&mut dyn ServerHost,e:EntityRef){self.apply(h,e,None);}
 /// Original BlockProjectileEntity calls applyStun only if not already stunned.
 pub fn react_if_unstunned(&self,h:&mut dyn ServerHost,e:EntityRef){
  if self.0.lock().is_ok_and(|s|!s.active.get(&e.id()).is_some_and(|v|e.known_uuid(h)==Some(v.uuid))){self.react(h,e);}
 }
 pub fn knockdown_forward(&self,h:&mut dyn ServerHost,e:EntityRef){self.apply(h,e,Some(Reaction::Down));}
 pub fn knockdown(&self,h:&mut dyn ServerHost,e:EntityRef,strong:bool){
  let roll=e.level(h).and_then(|l|l.with_random(h,|r|r.next_int_bound(4).unwrap_or(3))).unwrap_or(3)as u8;
  self.apply(h,e,Some(if strong{Reaction::Super}else{knockdown_roll(roll)}));
 }
 fn apply(&self,h:&mut dyn ServerHost,e:EntityRef,forced:Option<Reaction>){
  if !super::kind_of(h,e).is_some_and(|k|supported(&k)||forced==Some(Reaction::Flinch)&&combo_supported(&k))||e.is_alive(h)!=Some(true)||e.is_passenger(h)==Some(true){return}
  let (Some(m),Some(level),Some(uuid))=(h.mob(e),e.level(h),e.uuid(h))else{return};let Some(now)=level.game_time(h)else{return};
  let old=self.0.lock().ok().and_then(|s|s.active.get(&e.id()).copied()).filter(|s|s.uuid==uuid);
  if stable_reaction(old.map(|s|s.pose),forced)||old.is_none()&&(m.no_ai(h)!=Some(false)||!self.0.lock().is_ok_and(|s|s.active.len()<MAX)){return}
  let chain=chain_for(old,forced);
  let kind=forced.unwrap_or_else(||next_reaction(chain,old.map(|s|s.pose),level.with_random(h,|r|r.next_int_bound(4).unwrap_or(3)).unwrap_or(3)as u8));
  let _=self.install(h,e,uuid,level,now,chain,kind);
 }
 fn install(&self,h:&mut dyn ServerHost,e:EntityRef,uuid:u128,level:LevelRef,now:i64,chain:u8,kind:Reaction)->bool{
  let (Some(m),Some(l))=(h.mob(e),h.living(e))else{return false};
  let (duration,pose,down)=kind.spec();let until=now.saturating_add(duration as i64);let marker=tag(until);let tags=e.tags(h).unwrap_or_default();
  if !tags.contains(&marker)&&!e.add_tag(h,&marker){return false}
  if m.no_ai(h)!=Some(true)&&!m.set_no_ai(h,true){let _=e.remove_tag(h,&marker);return false}
  for t in tags.iter().filter(|s|s.starts_with(MARK)&&**s!=marker){let _=e.remove_tag(h,t);}
  if l.used_item_hand(h).is_some(){let _=l.release_using_item(h);}let _=m.stop(h);let _=m.set_target(h,None);let _=e.set_velocity(h,[0.;3]);
  let motion=super::poses::authored_reaction(pose).then(||Motion{level,forward:motion_forward(h,e),last:now});
  let escape_check=down.then(||now.saturating_add(5+level.with_random(h,|r|r.next_int_bound(5).unwrap_or(0)).unwrap_or(0)as i64));
  if let Ok(mut s)=self.0.lock(){s.active.insert(e.id(),Stun{uuid,until,chain,pose:kind,motion,escape_check});}else{return false}
  super::poses::send(h,e,pose);true
 }
 fn try_escape(&self,h:&mut dyn ServerHost,e:EntityRef,prior:Stun,now:i64)->bool{
  if !escape_due(prior,now){return false}
  let Some(level)=e.level(h)else{return false};
  let ready=self.0.lock().is_ok_and(|mut s|{
   let Some(active)=s.active.get_mut(&e.id()).filter(|a|a.uuid==prior.uuid&&a.until==prior.until&&a.pose==prior.pose&&a.escape_check==prior.escape_check)else{return false};
   active.escape_check=Some(now.saturating_add(ESCAPE_CHECK_RETRY));
   s.escapes.get(&e.id()).is_some_and(|c|c.uuid==prior.uuid&&c.level==level&&now>=c.contact&&now<c.until)
  });
  if !ready{return false}
  // A stale copied state, outside no-AI owner, moved dimension or recycled
  // entity ID must not consume another NPC's escape or overwrite its pose.
  if e.is_alive(h)!=Some(true)||e.is_passenger(h)==Some(true)||e.vehicle(h).is_some()||h.effect_key(super::ground_stuck::EFFECT).zip(h.living(e)).is_some_and(|(k,l)|l.effect(h,k).is_some())||!super::kind_of(h,e).is_some_and(|k|supported(&k))||e.known_uuid(h)!=Some(prior.uuid)||prior.motion.is_none_or(|m|m.level!=level)
   ||!e.tags(h).is_some_and(|tags|tags.contains(&tag(prior.until)))||h.mob(e).is_none_or(|m|m.no_ai(h)!=Some(true)){return false}
  let left=level.with_random(h,|r|r.next_int_bound(2).unwrap_or(0)==0).unwrap_or(true);
  let wake=if left{Reaction::WakeLeft}else{Reaction::WakeRight};
  if !self.install(h,e,prior.uuid,level,now,prior.chain,wake){return false}
  if let Ok(mut s)=self.0.lock(){s.escapes.remove(&e.id());}
  true
 }
 fn flinch(&self,h:&mut dyn ServerHost,e:EntityRef,attacker:EntityRef,tick:u64){
  let (Some(u),Some(a),Some(kind))=(e.known_uuid(h),attacker.known_uuid(h),super::kind_of(h,e))else{return};
  if e.level(h)!=attacker.level(h)||super::friends(h,e,attacker)||!combo_supported(&kind){return}
  // Avoid globally changing unrelated vanilla PvP/mob combat.
  if kind=="minecraft:player"&&!super::kind_of(h,attacker).is_some_and(|k|k.starts_with("annoying_villagers_nclr:")&&super::npc(&k)){return}
  let trigger=self.0.lock().is_ok_and(|mut s|{
   if s.active.contains_key(&e.id()){return false}
   if s.streaks.len()>=MAX_STREAKS&&!s.streaks.contains_key(&u){s.streaks.retain(|_,v|tick<=v.immune_until||tick.saturating_sub(v.last)<=COMBO_WINDOW);}
   if s.streaks.len()>=MAX_STREAKS&&!s.streaks.contains_key(&u){return false}
   record_hit(s.streaks.entry(u).or_default(),a,tick)
  });
  if !trigger{return}
  if kind=="minecraft:player"{
   let (Some(l),Some(level))=(h.living(e),e.level(h))else{return};let Some(now)=level.game_time(h)else{return};
   let admit=self.0.lock().is_ok_and(|mut s|{if s.active.len()>=MAX{return false}s.active.insert(e.id(),Stun{uuid:u,until:now+FLINCH_TICKS as i64,chain:1,pose:Reaction::Flinch,motion:None,escape_check:None});true});
   if !admit{return}
   if l.used_item_hand(h).is_some(){let _=l.release_using_item(h);}
   if l.effects(h).is_some_and(|v|!v.iter().any(|f|f.id.id(h)=="minecraft:slowness")){super::story::effect(h,e,"minecraft:slowness",FLINCH_TICKS as i32,2);}
   if let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==u){let _=p.action_bar(h,Text::translate("message.annoying_villagers_nclr.hitstun",vec![]));}
  }else{self.apply(h,e,Some(Reaction::Flinch));}
 }
 pub fn player_locked(&self,h:&dyn Host,e:EntityRef)->bool{self.0.lock().is_ok_and(|s|s.active.get(&e.id()).is_some_and(|a|a.pose==Reaction::Flinch&&e.known_uuid(h)==Some(a.uuid)))}
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  let (active,hits,cleanup,launches)=if let Ok(mut s)=self.0.lock(){s.tick=tick;s.escapes.retain(|_,v|tick.saturating_sub(v.last_seen)<=140);s.streaks.retain(|_,v|tick<=v.immune_until||tick.saturating_sub(v.last)<=COMBO_WINDOW);s.critical.retain(|_,c|tick.saturating_sub(c.tick)<=2);let n=s.cleanup.len().min(16);(s.active.clone(),std::mem::take(&mut s.hits),s.cleanup.drain(..n).collect::<Vec<_>>(),std::mem::take(&mut s.launches))}else{return};
  for id in cleanup{if !active.contains_key(&id){if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).is_some_and(|k|supported(&k)||combo_supported(&k))){restore(h,e);}}}
  for (id,s) in active{
   let e=h.entity(id).filter(|e|e.known_uuid(h)==Some(s.uuid)&&e.is_alive(h)==Some(true));
   let current=e.and_then(|e|e.level(h)).and_then(|l|l.game_time(h));
   let motion_valid=e.is_some_and(|e|s.motion.is_none_or(|m|e.level(h)==Some(m.level)));
   if motion_valid{if let (Some(e),Some(now))=(e,current){if self.try_escape(h,e,s,now){continue}}}
   if let (Some(e),Some(now),Some(m))=(e,current,s.motion){
    if motion_valid&&marked(h,e)&&h.mob(e).is_some_and(|m|m.no_ai(h)==Some(true)){
     if let Some((from,to))=elapsed_step(s,now){
      if let Some(delta)=super::rig_pose::root_delta(s.pose.spec().1,from,to,m.forward){reaction_step(h,e,m.level,delta);}
      if let Ok(mut q)=self.0.lock(){if let Some(a)=q.active.get_mut(&id).filter(|a|a.uuid==s.uuid&&a.until==s.until){if let Some(m)=&mut a.motion{m.last=now;}}}
     }
    }
   }
   if !motion_valid||current.is_none_or(|n|n>=s.until){
    if let Some(e)=e{restore(h,e);}if let Ok(mut q)=self.0.lock(){q.active.remove(&id);}
   }
  }
  for hit in hits{let Some(e)=h.entity(hit.id).filter(|e|super::kind_of(h,*e).as_deref()==Some(&hit.kind)&&e.is_alive(h)==Some(true))else{continue};
   if let Some(uuid)=hit.rig_critical{
    // A recycled network ID is not the original contact. Do not fall
    // back to a weaker by-kind lookup for a mismatched rig target.
    if e.known_uuid(h)==Some(uuid){self.apply(h,e,None);}
    continue
   }
   if let Some(a)=hit.attacker.and_then(|id|h.entity(id)){self.flinch(h,e,a,hit.tick);}
   if hit.fall{self.apply(h,e,Some(Reaction::Landing));continue}
   let already=self.0.lock().is_ok_and(|s|s.active.get(&hit.id).is_some_and(|v|v.pose!=Reaction::Flinch));let verified_critical=hit.critical.is_some_and(|(id,u)|h.entity(id).is_some_and(|p|p.known_uuid(h)==Some(u)&&p.level(h)==e.level(h)&&h.living(p).and_then(|l|l.last_hurt_mob(h)).is_some_and(|v|v.0.id()==e.id())));
   if already||verified_critical&&e.level(h).and_then(|l|l.with_random(h,|r|r.next_float()<0.3)).unwrap_or(false){self.apply(h,e,None);}
  }
  for (id,launch) in launches{
   if !launch_due(launch.tick,tick){continue}
   let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(launch.uuid)&&e.level(h)==Some(launch.level)&&e.is_alive(h)==Some(true)&&e.is_passenger(h)!=Some(true)&&e.vehicle(h).is_none())else{continue};
   if let Some(v)=e.velocity(h).and_then(|v|launch_velocity(v,launch.speed)){let _=e.set_velocity(h,v);}
  }
 }
}
#[test]fn source_reactions(){assert_eq!(Reaction::Super.spec().0,50);assert_eq!(Reaction::Down.spec().0,78);assert_eq!(next_reaction(3,Some(Reaction::Left),1),Reaction::Right);assert_eq!(next_reaction(4,None,3),Reaction::Down);assert!(!supported("annoying_villagers_nclr:shadow_herobrine"));}

#[test]fn three_real_contacts_flinch_and_immunity_is_victim_wide(){
 let mut s=Streak::default();assert!(!record_hit(&mut s,10,1));assert!(!record_hit(&mut s,10,1));
 assert!(!record_hit(&mut s,10,9));assert!(record_hit(&mut s,10,17));
 for t in 18..55{assert!(!record_hit(&mut s,19,t));}
 assert!(!record_hit(&mut s,19,55));assert!(!record_hit(&mut s,19,56));assert!(record_hit(&mut s,19,57));
 let mut a=Streak::default();assert!(!record_hit(&mut a,1,0));assert!(!record_hit(&mut a,1,8));assert!(!record_hit(&mut a,2,9));assert!(!record_hit(&mut a,2,80));
 assert_eq!(Reaction::Flinch.spec().0,8);assert!(!Reaction::Flinch.spec().2);
}

#[test]fn source_knockdown_rolls_and_animation_duration_agree(){
 use super::poses::*;
 let expected=[(STUN_DOWN_LEFT,78),(STUN_DOWN_RIGHT,78),(STUN_DOWN_BACK,47),(STUN_DOWN,78)];
 for (roll,(code,ticks)) in expected.into_iter().enumerate(){
  let r=next_reaction(4,None,roll as u8);assert_eq!((r.spec().1,r.spec().0),(code,ticks));assert!(r.spec().2);
 }
 assert_eq!(Reaction::Super.spec(),(50,STUN_SUPER,true));
 assert_eq!(Reaction::Landing.spec(),(17,STUN_LANDING,false));
 assert_eq!(Reaction::Flinch.spec().0,8);
}

#[test]fn reaction_motion_is_one_actual_tick_and_never_catches_up(){
 assert_eq!(reaction_interval(100,147,100,101),Some((0.,1.)));
 assert_eq!(reaction_interval(100,147,101,101),None);
 assert_eq!(reaction_interval(100,147,101,118),Some((17.,18.)));
 assert_eq!(reaction_interval(100,147,146,147),Some((46.,47.)));
 assert_eq!(reaction_interval(100,147,146,148),None);
 assert_eq!(reaction_interval(100,147,100,99),None);
}

#[test]fn falling_does_not_replace_active_stun_as_in_source(){
 assert!(!stable_reaction(None,Some(Reaction::Landing)));
 assert!(stable_reaction(Some(Reaction::Left),Some(Reaction::Landing)));
 assert!(stable_reaction(Some(Reaction::DownBack),None));
 assert!(stable_reaction(Some(Reaction::Super),None));
 assert!(!stable_reaction(Some(Reaction::Right),None));
}

#[test]fn escape_opportunity_decays_and_source_cap_is_not_a_free_dodge(){
 assert_eq!(extend_escape(100,100),120);
 assert_eq!(extend_escape(120,105),140);
 assert_eq!(extend_escape(210,105),210);
 assert_eq!(extend_escape(204,105),224);
 assert_eq!(extend_escape(140,160),180);
}
#[test]fn wakeup_checks_only_active_knockdown_and_restarts_chain_after_recovery(){
 let down=Stun{uuid:1,until:178,chain:4,pose:Reaction::Down,motion:None,escape_check:Some(107)};
 assert!(!escape_due(down,106));assert!(escape_due(down,107));assert!(escape_due(down,177));assert!(!escape_due(down,178));
 let wake=Stun{pose:Reaction::WakeLeft,until:119,escape_check:None,..down};
 assert!(!escape_due(wake,108));assert_eq!(wake.pose.spec(),(12,super::poses::STUN_WAKE_LEFT,false));
 assert_eq!(Reaction::WakeRight.spec(),(12,super::poses::STUN_WAKE_RIGHT,false));
 assert_eq!(chain_for(Some(wake),None),1);assert!(!stable_reaction(Some(wake.pose),None));
 assert!(stable_reaction(Some(wake.pose),Some(Reaction::Landing)));
}

#[test]fn original_strong_launch_only_on_two_moves_and_preserves_vertical_momentum(){
 assert_eq!(super::rig_combo::source_launch(145),Some(2.85));
 assert_eq!(super::rig_combo::source_launch(164),Some(1.85));
 assert_eq!((0..=255).filter(|c|super::rig_combo::source_launch(*c).is_some()).collect::<Vec<_>>(),[145,164]);
 assert_eq!(launch_velocity([0.4,-0.3,-0.2],2.85),Some([0.4,2.85,-0.2]));
 assert_eq!(launch_velocity([0.4,3.1,-0.2],1.85),Some([0.4,3.1,-0.2]));
 assert!(launch_velocity([f64::NAN,0.,0.],2.85).is_none());
 assert!(!launch_due(10,10));assert!(launch_due(10,11));assert!(launch_due(10,12));assert!(!launch_due(10,13));
}
