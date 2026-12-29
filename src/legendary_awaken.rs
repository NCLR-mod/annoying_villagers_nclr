//! Angry Steve's original server-side LegendaryAwakenTicks (30 s) triggered
//! by the real frame-11 EXTRA_ULT hook, not a one-time health threshold.
use mod_api::*;
use std::{collections::HashMap,sync::Mutex};
pub const NPC:&str="annoying_villagers_nclr:angry_steve";
const DURATION:u32=600;
const LIMIT:usize=64;
const LEGACY:&str="av_steve_awake_";
const EFFECTS:[(&str,i32);5]=[("minecraft:speed",2),("minecraft:jump_boost",2),("minecraft:resistance",2),("minecraft:strength",2),("minecraft:regeneration",0)];
static REMAIN:AttachmentType<u32>=AttachmentType{
 namespace:"annoying_villagers_nclr",name:"angry_steve_legendary_awaken_v1",default:||0,
 codec:Some(AttachmentCodec{
  encode:|v|Ok([("remaining".into(),Tag::Int((*v).min(DURATION)as i32))].into()),
  decode:|d|match d.get(&"remaining".into()){
   Some(Tag::Int(v)) if (0..=DURATION as i32).contains(v)=>Ok(*v as u32),_=>Err(AttachmentError::Decode)
  }
 }),copy_on_death:false,sync:false
};
fn source_strength_bonus(amplifier:i32,duration:i32)->f32{if amplifier>=2&&duration!=0{9.}else{0.}}
fn advance_remaining(remaining:u32)->u32{remaining.saturating_sub(1)}
fn legacy_remaining(tags:&[String])->Option<u32>{
 tags.iter().filter_map(|s|s.strip_prefix(LEGACY)).filter_map(|s|s.parse::<u32>().ok())
  .max().map(|passed|DURATION.saturating_sub(passed))
}
#[derive(Default)]pub struct AwakeState(Mutex<HashMap<u32,u128>>);
impl AwakeState{
 pub fn reset(&self){if let Ok(mut m)=self.0.lock(){m.clear();}}
 pub fn leave(&self,id:u32){if let Ok(mut m)=self.0.lock(){m.remove(&id);}}
 fn track(&self,o:EntityRef,uuid:u128)->bool{
  self.0.lock().is_ok_and(|mut m|{if m.len()>=LIMIT&&!m.contains_key(&o.id()){false}else{m.insert(o.id(),uuid);true}})
 }
 pub fn active(&self,h:&mut dyn ServerHost,o:EntityRef)->bool{
  let holder=Holder::Entity(o.id());
  let mut marker=REMAIN.get_existing(h,holder).ok().flatten();
  if marker.is_none()&&o.tags(h).is_some_and(|tags|tags.iter().any(|s|s.starts_with(LEGACY))){
   self.join(h,o);marker=REMAIN.get_existing(h,holder).ok().flatten();
  }
  if !marker.is_some_and(|n|n>0){return false}
  if let Some(uuid)=o.known_uuid(h){let _=self.track(o,uuid);}
  true
 }
 pub fn strength_bonus(&self,h:&mut dyn ServerHost,o:EntityRef)->f32{
  if !self.active(h,o){return 0.}
  h.effect_key("minecraft:strength").zip(h.living(o))
   .and_then(|(k,l)|l.effect(h,k))
   .map_or(0.,|e|source_strength_bonus(e.amplifier,e.duration))
 }
 pub fn join(&self,h:&mut dyn ServerHost,o:EntityRef){
  if super::kind_of(h,o).as_deref()!=Some(NPC){return}
  let Some(uuid)=o.known_uuid(h).filter(|u|*u!=0)else{return};
  let holder=Holder::Entity(o.id());
  let Ok(existing)=REMAIN.get_existing(h,holder)else{return};
  let tags=o.tags(h).unwrap_or_default();
  let mut left=existing.unwrap_or(0);
  // Previous builds stored elapsed loaded ticks in a tag. Migrate only the
  // old timer, not the unrelated historical one-shot story mark.
  if existing.is_none(){if let Some(n)=legacy_remaining(&tags){
   if REMAIN.set(h,holder,n).is_err(){return}left=n;
  }}
  for s in tags.iter().filter(|s|s.starts_with(LEGACY)){let _=o.remove_tag(h,s);}
  // A zero record prevents an obsolete elapsed-zero tag from renewing a cast.
  if left>0&&self.track(o,uuid){super::skills::awakening_model(h,o,true);}
  else if left==0{super::skills::awakening_model(h,o,false);}
 }
 pub fn start(&self,h:&mut dyn ServerHost,o:EntityRef)->bool{
  if super::kind_of(h,o).as_deref()!=Some(NPC)||!super::skills::stack_is(h,o,EquipmentSlot::MainHand,"annoying_villagers_nclr:legendary_sword"){return false}
  let Some(uuid)=o.known_uuid(h).filter(|u|*u!=0)else{return false};
  let holder=Holder::Entity(o.id());let Ok(old)=REMAIN.get_existing(h,holder)else{return false};
  if old.is_some_and(|v|v>0){return false}
  if !self.track(o,uuid){return false}
  if REMAIN.set(h,holder,DURATION).is_err()||REMAIN.get_existing(h,holder).ok().flatten()!=Some(DURATION){self.leave(o.id());return false}
  super::skills::awakening_model(h,o,true);
  // No player-only attack-speed bonus or player-item recovery tag.
  true
 }
 pub fn tick(&self,h:&mut dyn ServerHost){
  let old=self.0.lock().map(|mut m|std::mem::take(&mut *m)).unwrap_or_default();let mut keep=HashMap::new();
  for (id,uuid) in old{
   let Some(o)=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(NPC))else{continue};
   let holder=Holder::Entity(id);
   let Ok(Some(left))=REMAIN.get_existing(h,holder)else{continue};
   if left==0{super::skills::awakening_model(h,o,false);continue}
   let next=advance_remaining(left);
   if REMAIN.set(h,holder,next).is_err(){continue}
   if let Some(l)=h.living(o){for (name,amp) in EFFECTS{
    if let Some(key)=h.effect_key(name){let _=l.add_effect(h,&ActiveEffect::new(key,2,amp,false,false,true));}
   }}
   if next>0{
    if next%10==0{super::skills::awakening_model(h,o,true);}
    keep.insert(id,uuid);
   }else{super::skills::awakening_model(h,o,false);}
  }
  if let Ok(mut m)=self.0.lock(){m.extend(keep);}
 }
}
#[test]fn original_duration_effects_and_migration(){
 assert_eq!(legacy_remaining(&["av_steve_awake_200".into(),"av_steve_awake_210".into()]),Some(390));
 assert_eq!(legacy_remaining(&["av_steve_awake_600".into()]),Some(0));
 assert_eq!(legacy_remaining(&["av_steve_awakened".into()]),None);
 assert_eq!((0..600).fold(600,|left,_|advance_remaining(left)),0);
 assert_eq!((0..599).fold(600,|left,_|advance_remaining(left)),1);
 assert_eq!(source_strength_bonus(2,2),9.);assert_eq!(source_strength_bonus(1,2),0.);assert_eq!(source_strength_bonus(2,0),0.);
 assert_eq!(EFFECTS[2],("minecraft:resistance",2));assert_eq!(EFFECTS[3],("minecraft:strength",2));assert_eq!(EFFECTS[4],("minecraft:regeneration",0));
}
