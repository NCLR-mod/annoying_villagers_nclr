//! Selected source RigStunController behavior on supported ordinary NPCs.
//! The pinned SDK exposes native no-AI and real damage events; never seize
//! the no-AI state of a boss, transformation or an unrelated already-frozen mob.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const MARK:&str="av_rig_stun_v1_";
const MAX:usize=24;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Reaction{Backward,Left,Right,Down,Super,Landing}
impl Reaction{
 fn spec(self)->(u64,u8,bool){match self{Self::Backward=>(21,super::poses::STUN_BACK,false),Self::Left=>(19,super::poses::STUN_LEFT,false),Self::Right=>(17,super::poses::STUN_RIGHT,false),Self::Down=>(78,super::poses::STUN_DOWN,true),Self::Super=>(50,super::poses::STUN_DOWN,true),Self::Landing=>(17,super::poses::STUN_BACK,false)}}
}
#[derive(Clone,Copy)]struct Stun{uuid:u128,until:i64,chain:u8,pose:Reaction}
#[derive(Clone)]struct Critical{owner:u128,kind:String,tick:u64}
#[derive(Clone)]struct Hit{id:u32,kind:String,critical:Option<(u32,u128)>,fall:bool}
#[derive(Default)]struct State{tick:u64,active:HashMap<u32,Stun>,critical:HashMap<u32,Critical>,hits:Vec<Hit>,cleanup:VecDeque<u32>}
#[derive(Default)]pub struct Stuns(Mutex<State>);
pub fn supported(k:&str)->bool{super::villager_society::soldier(k)||k==super::KNIGHT||super::tiers::tier(k).is_some()}
fn tag(until:i64)->String{format!("{MARK}{until}")}
fn marked(h:&dyn Host,e:EntityRef)->bool{e.tags(h).is_some_and(|t|t.iter().any(|s|s.starts_with(MARK)))}
fn restore(h:&mut dyn ServerHost,e:EntityRef){
 if !marked(h,e){return}if let Some(m)=h.mob(e){let _=m.set_no_ai(h,false);}for s in e.tags(h).unwrap_or_default().iter().filter(|s|s.starts_with(MARK)){let _=e.remove_tag(h,s);}super::poses::send(h,e,super::poses::CLEAR);
}
fn next_reaction(chain:u8,previous:Option<Reaction>,roll:bool)->Reaction{match chain{1=>Reaction::Backward,2=>if roll{Reaction::Left}else{Reaction::Right},3=>if previous==Some(Reaction::Left){Reaction::Right}else{Reaction::Left},_=>Reaction::Down}}
impl Stuns{
 pub fn reset(&self){if let Ok(mut s)=self.0.lock(){*s=State::default()}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.loaded_from_disk&&supported(e.kind){if let Ok(mut s)=self.0.lock(){if s.cleanup.len()<128{s.cleanup.push_back(e.entity)}}}}
 pub fn stopping(&self,h:&mut dyn ServerHost){let active=self.0.lock().map(|s|s.active.clone()).unwrap_or_default();for (id,s) in active{if let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(s.uuid)){restore(h,e)}}self.reset();}
 pub fn critical(&self,h:&mut dyn ServerHost,e:&CriticalHitEvent<'_>){
  if !e.critical||!supported(e.target_kind){return}let Some(p)=h.players().acting_player()else{return};
  if let Ok(mut s)=self.0.lock(){let tick=s.tick;if s.critical.len()<32{s.critical.insert(p.entity().id(),Critical{owner:p.uuid(),kind:e.target_kind.into(),tick});}}
 }
 pub fn post(&self,e:&LivingDamagePostEvent<'_>){
  if e.entity<=0||!supported(e.kind)||e.container.health_damage()<=0.{return}
  if let Ok(mut s)=self.0.lock(){if s.hits.len()>=64{return}let tick=s.tick;
   let active=s.active.contains_key(&(e.entity as u32));let fall=e.source.damage_type=="minecraft:fall"&&e.container.health_damage()>1.;
   let critical=if e.source.causing>0&&e.source.direct==e.source.causing&&e.source.damage_type=="minecraft:player_attack"{
    s.critical.remove(&(e.source.causing as u32)).filter(|v|v.kind==e.kind&&tick.saturating_sub(v.tick)<=1).map(|v|(e.source.causing as u32,v.owner))
   }else{None};
   if active||fall||critical.is_some(){s.hits.push(Hit{id:e.entity as u32,kind:e.kind.to_owned(),critical,fall});}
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
 pub fn knockdown(&self,h:&mut dyn ServerHost,e:EntityRef,strong:bool){self.apply(h,e,Some(if strong{Reaction::Super}else{Reaction::Down}));}
 fn apply(&self,h:&mut dyn ServerHost,e:EntityRef,forced:Option<Reaction>){
  if !super::kind_of(h,e).is_some_and(|k|supported(&k))||e.is_alive(h)!=Some(true)||e.is_passenger(h)==Some(true){return}
  let (Some(m),Some(l),Some(level),Some(uuid))=(h.mob(e),h.living(e),e.level(h),e.uuid(h))else{return};let Some(now)=level.game_time(h)else{return};
  let old=self.0.lock().ok().and_then(|s|s.active.get(&e.id()).copied()).filter(|s|s.uuid==uuid);
  if old.is_some_and(|s|s.pose.spec().2||s.pose==Reaction::Landing)||old.is_none()&&(m.no_ai(h)!=Some(false)||!self.0.lock().is_ok_and(|s|s.active.len()<MAX)){return}
  let chain=if forced==Some(Reaction::Landing){1}else if forced.is_some(){4}else{old.map(|o|o.chain.saturating_add(1)).unwrap_or(1)};
  let kind=forced.unwrap_or_else(||next_reaction(chain,old.map(|s|s.pose),level.with_random(h,|r|r.next_boolean()).unwrap_or(false)));
  let (duration,pose,_)=kind.spec();let until=now.saturating_add(duration as i64);let marker=tag(until);let tags=e.tags(h).unwrap_or_default();
  if !tags.contains(&marker)&&!e.add_tag(h,&marker){return}
  if m.no_ai(h)!=Some(true)&&!m.set_no_ai(h,true){let _=e.remove_tag(h,&marker);return}
  for t in tags.iter().filter(|s|s.starts_with(MARK)&&**s!=marker){let _=e.remove_tag(h,t);}
  if l.used_item_hand(h).is_some(){let _=l.release_using_item(h);}let _=m.stop(h);let _=m.set_target(h,None);let _=e.set_velocity(h,[0.;3]);
  if let Ok(mut s)=self.0.lock(){s.active.insert(e.id(),Stun{uuid,until,chain,pose:kind});}super::poses::send(h,e,pose);
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  let (active,hits,cleanup)=if let Ok(mut s)=self.0.lock(){s.tick=tick;s.critical.retain(|_,c|tick.saturating_sub(c.tick)<=2);let n=s.cleanup.len().min(16);(s.active.clone(),std::mem::take(&mut s.hits),s.cleanup.drain(..n).collect::<Vec<_>>())}else{return};
  for id in cleanup{if !active.contains_key(&id){if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).is_some_and(|k|supported(&k))){restore(h,e);}}}
  for (id,s) in active{
   let e=h.entity(id).filter(|e|e.known_uuid(h)==Some(s.uuid)&&e.is_alive(h)==Some(true));
   if e.is_none_or(|e|e.level(h).and_then(|l|l.game_time(h)).is_none_or(|n|n>=s.until)){
    if let Some(e)=e{restore(h,e);}if let Ok(mut q)=self.0.lock(){q.active.remove(&id);}
   }
  }
  for hit in hits{let Some(e)=h.entity(hit.id).filter(|e|super::kind_of(h,*e).as_deref()==Some(&hit.kind)&&e.is_alive(h)==Some(true))else{continue};
   if hit.fall{self.apply(h,e,Some(Reaction::Landing));continue}
   let already=self.0.lock().is_ok_and(|s|s.active.contains_key(&hit.id));let verified_critical=hit.critical.is_some_and(|(id,u)|h.entity(id).is_some_and(|p|p.known_uuid(h)==Some(u)&&p.level(h)==e.level(h)&&h.living(p).and_then(|l|l.last_hurt_mob(h)).is_some_and(|v|v.0.id()==e.id())));
   if already||verified_critical&&e.level(h).and_then(|l|l.with_random(h,|r|r.next_float()<0.3)).unwrap_or(false){self.apply(h,e,None);}
  }
 }
}
#[test]fn source_reactions(){assert_eq!(Reaction::Super.spec().0,50);assert_eq!(Reaction::Down.spec().0,78);assert_eq!(next_reaction(3,Some(Reaction::Left),false),Reaction::Right);assert_eq!(next_reaction(4,None,true),Reaction::Down);assert!(!supported("annoying_villagers_nclr:shadow_herobrine"));}
