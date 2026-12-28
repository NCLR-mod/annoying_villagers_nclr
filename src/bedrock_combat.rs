//! Individually recognizable Bedrock-inspired easter-egg mechanics.
//! The public author description identifies the mob names but not precise
//! combat statistics; these are independent balanced NCLR designs.
use mod_api::*;
use std::{collections::{HashMap,HashSet},sync::Mutex};
use super::bedrock_extras::{MAGE,IGNITER,GUARD,SQUALL,ENCHANT_GOLEM};
#[derive(Clone,Copy,Debug,Eq,PartialEq)]enum Spell{Mage,Fire,Wind,Spark}
impl Spell{
 fn params(self)->(u64,u64,f64){match self{Self::Mage=>(14,100,12.),Self::Fire=>(16,120,10.),Self::Wind=>(20,160,8.),Self::Spark=>(12,120,5.)}}
 fn from(k:&str)->Option<Self>{Some(match k{MAGE=>Self::Mage,IGNITER=>Self::Fire,SQUALL=>Self::Wind,ENCHANT_GOLEM=>Self::Spark,_=>return None})}
}
#[derive(Clone,Copy)]struct Cast{owner:u128,id:u32,target:u128,level:LevelRef,start:u64,spell:Spell}
#[derive(Default)]struct State{tick:u64,casts:HashMap<u128,Cast>,cooldowns:HashMap<u128,u64>}
#[derive(Default)]pub struct Combat{state:Mutex<State>,keys:Mutex<Vec<ParticleKey>>}
fn valid(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
 o.id()!=t.id()&&o.level(h)==t.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,o,t)
}
fn clear(h:&dyn ServerHost,o:EntityRef,t:EntityRef,l:LevelRef)->bool{
 o.eye_position(h).zip(t.eye_position(h)).is_some_and(|(a,b)|l.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss))
}
impl Combat{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut s)=self.keys.lock(){*s=["minecraft:witch","minecraft:flame","minecraft:cloud","minecraft:electric_spark"].into_iter().map(|id|r.particle_key(id)).collect();}}
 pub fn active(&self,h:&dyn Host,e:EntityRef)->bool{e.known_uuid(h).is_some_and(|u|self.state.lock().is_ok_and(|s|s.casts.contains_key(&u)))}
 fn particles(&self,h:&mut dyn ServerHost,l:LevelRef,at:[f64;3],spell:Spell,count:i32,spread:f64){
  let i=match spell{Spell::Mage=>0,Spell::Fire=>1,Spell::Wind=>2,Spell::Spark=>3};if let Some(k)=self.keys.lock().ok().and_then(|s|s.get(i).copied()){let _=l.send_particles(h,&ParticleOptions::simple(k),None,at,[spread;3],0.035,count);}
 }
 pub fn engage(&self,h:&mut dyn ServerHost,o:EntityRef,k:&str,t:EntityRef,tick:u64,shields:&super::tactics::Shields)->bool{
  let (Some(a),Some(b),Some(level))=(o.position(h),t.position(h),o.level(h))else{return false};let dist=super::dist2(a,b);
  if k==GUARD{return super::tactics::fight(h,o,super::tiers::Tier::High,a,b,dist,tick,shields)}
  let Some(spell)=Spell::from(k)else{return false};if self.active(h,o){return true}
  let (_,cd,range)=spell.params();if dist>range*range||!valid(h,o,t)||!clear(h,o,t,level){return false}
  let (Some(owner),Some(target))=(o.known_uuid(h),t.uuid(h))else{return false};
  let admitted=self.state.lock().is_ok_and(|mut s|{s.cooldowns.retain(|_,v|*v>tick);if s.casts.len()>=16||s.cooldowns.contains_key(&owner){false}else{s.cooldowns.insert(owner,tick+cd);s.casts.insert(owner,Cast{owner,id:o.id(),target,level,start:tick,spell});true}});
  if admitted{super::poses::send(h,o,super::poses::STRIKE);let _=o.play_sound(h,match spell{Spell::Mage=>"annoying_villagers_nclr:electrify",Spell::Fire=>"minecraft:item.firecharge.use",Spell::Wind=>"annoying_villagers_nclr:woopie_wind",Spell::Spark=>"annoying_villagers_nclr:electrify"},0.8,0.8);}
  admitted
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  let casts=self.state.lock().map(|mut s|{s.tick=tick;s.casts.clone()}).unwrap_or_default();let mut finished=Vec::new();let mut budget=40u8;
  for (u,c) in casts{
   let (Some(o),Some(t))=(h.entity(c.id).filter(|e|e.known_uuid(h)==Some(c.owner)&&e.level(h)==Some(c.level)&&e.is_alive(h)==Some(true)),h.entity_by_uuid(EntityUuid(c.target)))else{finished.push(u);continue};
   if !valid(h,o,t)||h.mob(o).is_none_or(|m|m.no_ai(h)==Some(true)){finished.push(u);continue}
   let (Some(a),Some(b))=(o.position(h),t.position(h))else{finished.push(u);continue};if let Some(m)=h.mob(o){let _=m.look_at(h,b);let _=m.stop(h);let _=m.set_target(h,None);}
   let age=tick.saturating_sub(c.start);let (delay,_,range)=c.spell.params();
   if age<delay{if age%4==0{self.particles(h,c.level,[a[0],a[1]+1.,a[2]],c.spell,8,0.45);}continue}
   finished.push(u);if super::dist2(a,b)>range*range||!clear(h,o,t,c.level){continue}
   match c.spell{
    Spell::Mage|Spell::Fire=>{if budget==0{continue}budget-=1;let _=t.hurt(h,"minecraft:indirect_magic",if c.spell==Spell::Mage{6.}else{4.},Some(o),Some(o));if c.spell==Spell::Mage{super::story::effect(h,t,"minecraft:slowness",40,1);}else{let fire=t.fire_ticks(h).unwrap_or(0).max(80);let _=t.set_remaining_fire_ticks(h,fire);}self.particles(h,c.level,[b[0],b[1]+1.,b[2]],c.spell,18,0.55);},
    Spell::Wind|Spell::Spark=>{let r=if c.spell==Spell::Wind{6.}else{4.};
     self.particles(h,c.level,[a[0],a[1]+0.8,a[2]],c.spell,20,r*0.65);
     let mut struck=HashSet::new();if let Some(es)=c.level.entities_in(h,[a[0]-r,a[1]-2.,a[2]-r],[a[0]+r,a[1]+3.,a[2]+r]){for t in es.into_iter().take(24){if budget==0{break}if !valid(h,o,t)||!clear(h,o,t,c.level)||!struck.insert(t.id()){continue}
      let Some(p)=t.position(h)else{continue};let x=p[0]-a[0];let z=p[2]-a[2];let d=x.hypot(z);if d>r{continue}budget-=1;
      if t.hurt(h,"minecraft:indirect_magic",if c.spell==Spell::Wind{5.}else{6.},Some(o),Some(o))==Some(true){let f=if c.spell==Spell::Wind{1.2}else{0.45};let _=t.push(h,[x/d.max(0.01)*f,if c.spell==Spell::Wind{0.55}else{0.25},z/d.max(0.01)*f]);if c.spell==Spell::Spark{super::story::effect(h,t,"annoying_villagers_nclr:electrify",30,0);}}
     }}
    }
   }
  }
  if let Ok(mut s)=self.state.lock(){for u in finished{s.casts.remove(&u);}}
 }
}
#[test]fn distinct_spell_roles(){assert_eq!(Spell::from(MAGE),Some(Spell::Mage));assert_eq!(Spell::from(IGNITER).unwrap().params(),(16,120,10.));assert_eq!(Spell::from(SQUALL).unwrap().params(),(20,160,8.));assert!(Spell::from(GUARD).is_none());}
