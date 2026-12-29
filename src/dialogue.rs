//! Quiet NPC dialogue: the authoritative server selects one clip, plays it,
//! and tells only nearby players the translation paired to that exact clip.
use mod_api::*;
use std::{collections::HashMap,sync::{LazyLock,Mutex}};
const MAX_ACTORS:usize=256;
const MAX_DIMENSIONS:usize=16;
const RANGE:f64=32.;
const VOICE_VOLUME:f32=0.35;
#[derive(Clone)]struct Recent{next:i64,at:i64,event:String}
#[derive(Default)]struct Gate{actors:HashMap<(u128,String),Recent>,rooms:HashMap<String,i64>}
impl Gate{
 fn admit(&mut self,uuid:u128,dim:&str,now:i64,event:&str,duration:u16,urgent:bool)->bool{
  if uuid==0||dim.is_empty()||now<0{return false}
  let key=(uuid,dim.to_owned());
  if self.rooms.get(dim).is_some_and(|t|now<*t){return false}
  if let Some(a)=self.actors.get(&key){
   if now<a.next&&(!urgent||a.event==event){return false}
   if now<a.at.saturating_add(40){return false}
  }
  self.actors.retain(|_,a|a.next>now);self.rooms.retain(|_,t|*t>now);
  if (!self.actors.contains_key(&key)&&self.actors.len()>=MAX_ACTORS)||(!self.rooms.contains_key(dim)&&self.rooms.len()>=MAX_DIMENSIONS){return false}
  let spoken=i64::from(duration.max(20));
  self.rooms.insert(dim.to_owned(),now.saturating_add(spoken+20));
  self.actors.insert(key,Recent{next:now.saturating_add((spoken+60).max(280)),at:now,event:event.to_owned()});true
 }
}
static GATE:LazyLock<Mutex<Gate>>=LazyLock::new(||Mutex::new(Gate::default()));
pub fn reset(){if let Ok(mut g)=GATE.lock(){*g=Gate::default();}}
/// urgent cues bypass an actor's routine cooldown only for a different line;
/// they never overlap another spoken clip. Suppressed sound emits no chat.
pub fn play(h:&mut dyn ServerHost,e:EntityRef,event:&str,urgent:bool)->bool {
 let event=event.strip_prefix("annoying_villagers_nclr:").unwrap_or(event);
 let Some(choices)=super::voice_catalog::variants(event)else{return false};
 let (Some(level),Some(pos),Some(uuid),Some(kind))=(e.level(h),e.position(h),e.known_uuid(h),e.kind(h).map(|k|k.id(h))) else{return false};
 if !kind.starts_with("annoying_villagers_nclr:")||!pos.iter().all(|p|p.is_finite()){return false}
 let Some(now)=level.game_time(h)else{return false};let dim=level.dimension_id();
 let viewers:Vec<_>=h.players().server_players().into_iter().filter(|p|p.level(h)==Some(level)&&p.entity().position(h).is_some_and(|q|super::dist2(q,pos)<=RANGE*RANGE)).take(32).collect();
 if viewers.is_empty(){return false}
 let i=level.with_random(h,|r|r.next_int_bound(choices.len() as i32).unwrap_or(0)).unwrap_or(0).max(0)as usize;
 let Some(&clip)=choices.get(i)else{return false};let Some(&(duration,sound,caption))=super::voice_catalog::CLIPS.get(clip as usize)else{return false};
 if !GATE.lock().is_ok_and(|mut g|g.admit(uuid,&dim,now,event,duration,urgent)){return false}
 if !level.play_sound(h,sound,pos,SoundSource::Hostile,VOICE_VOLUME,1.){return false}
 let actor=Text::translate(format!("entity.{}",kind.replace(':',".")),vec![]);
 let text=Text::translate("message.annoying_villagers_nclr.dialogue_line",vec![actor,Text::translate(caption,vec![])]);
 for p in viewers{let _=p.tell(h,text.clone());}
 true
}
#[test]fn speech_gate_prevents_overlap_and_repeated_actor_lines(){
 let mut g=Gate::default();assert!(g.admit(1,"overworld",100,"steve_say",160,false));
 assert!(!g.admit(2,"overworld",120,"alex_say",40,false));assert!(g.admit(2,"nether",120,"alex_say",40,false));
 assert!(!g.admit(1,"overworld",280,"steve_say",30,true));assert!(g.admit(1,"overworld",280,"steve_say_on_death",40,true));
 assert!(!g.admit(2,"overworld",320,"alex_say",40,false));assert!(g.admit(2,"overworld",340,"alex_say",40,false));
 assert!(!g.admit(0,"overworld",1000,"x",40,false));
}
#[test]fn every_voice_variant_is_one_exact_caption(){
 let mut seen=std::collections::HashSet::new();for &(ticks,sound,text) in super::voice_catalog::CLIPS{assert!(ticks>=20);assert!(sound.starts_with("annoying_villagers_nclr:dialogue_clip_"));assert!(text.starts_with("dialogue.annoying_villagers_nclr.clip_"));assert!(seen.insert(sound));assert_eq!(&sound[sound.len()-3..],&text[text.len()-3..]);}
 assert!(super::voice_catalog::variants("blue_demon_say").unwrap().len()>1);assert!(super::voice_catalog::variants("blade_clash").is_none());
}
