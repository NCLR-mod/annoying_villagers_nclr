//! Chestplate charge is derived from post-armour health damage, not hit count.
//! The original armour key is adapted to a deliberate crouch transition.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const ITEM:&str="annoying_villagers_nclr:blue_demon_chestplate";
const CHARGE:&str="BlueDemonChestCharge";
const BUFF:&str="BlueDemonChestBuffTicks";
const OWNER:&str="av_blue_chest_wearer_v1";
const DURATION:i32=600;
const MAX:i32=100;
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
struct Chest{charge:i32,ticks:i32,owner:u128}
fn data(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(d))=>d.clone(),_=>Compound::new()}}
fn decode(d:&Compound)->Chest{
 let number=|key:&str|match d.get(&key.into()){Some(Tag::Int(n))=>*n,_=>0};
 let owner=match d.get(&OWNER.into()){Some(Tag::String(s))=>u128::from_str_radix(&s.to_string_lossy(),16).unwrap_or(0),_=>0};
 Chest{charge:number(CHARGE).clamp(0,MAX),ticks:number(BUFF).clamp(0,DURATION),owner}
}
fn encode(mut d:Compound,v:Chest)->Compound{
 d.insert(CHARGE.into(),Tag::Int(v.charge.clamp(0,MAX)));
 if v.ticks>0{d.insert(BUFF.into(),Tag::Int(v.ticks.min(DURATION)));d.insert(OWNER.into(),Tag::String(format!("{:032x}",v.owner).as_str().into()));}
 else{d.remove(&BUFF.into());d.remove(&OWNER.into());}d
}
fn write(h:&dyn Host,s:&mut ItemStack,v:Chest)->bool{
 let orig=decode(&data(s));if s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(encode(data(s),v)))])).is_err(){return false}
 if v.charge>=MAX||v.ticks>0{s.set_glint_override(h,Some(true));}else if orig.charge>=MAX||orig.ticks>0{s.set_glint_override(h,None);}true
}
fn add(c:i32,damage:f32)->i32{if damage.is_finite()&&damage>0.{c.saturating_add((damage.ceil()as i32).max(1)).min(MAX)}else{c}}
fn reactive(roll:f32)->Option<i32>{if roll<=0.2{Some(2)}else if roll<=0.6{Some(1)}else{None}}
#[derive(Clone,Copy)]struct Hit{victim:u32,attacker:u32,damage:f32}
#[derive(Default)]struct State{queue:VecDeque<Hit>,crouched:HashMap<u128,bool>}
#[derive(Default)]pub struct BlueChest{state:Mutex<State>}
impl BlueChest{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
 pub fn register(&self,r:&mut dyn Registrar){let key=r.item_key(ITEM);r.item_part(key,ChestTooltip);}
 pub fn hit(&self,e:&LivingDamagePostEvent<'_>){
  if e.kind!="minecraft:player"||e.container.health_damage()<=0.{return}if let Ok(mut s)=self.state.lock(){if s.queue.len()<96{s.queue.push_back(Hit{victim:e.entity as u32,attacker:e.source.causing as u32,damage:e.container.health_damage()});}}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64,tridents:&super::blue_tridents::BlueTridents){
  let hits=self.state.lock().map(|mut s|s.queue.drain(..).collect::<Vec<_>>()).unwrap_or_default();let players=h.players().server_players();let mut seen=HashMap::new();
  for p in players.into_iter().take(24){let o=p.entity();let Some(l)=h.living(o)else{continue};let crouch=o.is_shift_key_down(h)==Some(true);let before=self.state.lock().ok().and_then(|s|s.crouched.get(&p.uuid()).copied()).unwrap_or(crouch);seen.insert(p.uuid(),crouch);
   // Clear active buffs on removed chestplates, even if the user moved them
   // to the hotbar or swaps with a second chestplate.
   if now%10==0{for (slot,mut stack) in p.inventory_slots(h).unwrap_or_default(){if slot!=38&&stack.item().id(h)==ITEM{let mut v=decode(&data(&stack));if v.ticks>0{v.ticks=0;v.owner=0;if write(h,&mut stack,v){let _=p.update_inventory_slot(h,slot,stack);}}}}}
   let Some(mut stack)=l.equipment(h,EquipmentSlot::Chest).filter(|s|s.item().id(h)==ITEM)else{continue};let mut v=decode(&data(&stack));let orig=v;
   if v.ticks>0&&v.owner!=p.uuid(){v.ticks=0;v.owner=0;}
   for hit in hits.iter().filter(|x|x.victim==o.id()){
    if v.ticks<=0{v.charge=add(v.charge,hit.damage);}else if let Some(t)=h.entity(hit.attacker).filter(|t|t.id()!=o.id()&&super::skills::safe_target(h,*t)&&!super::friends(h,o,*t)&&t.level(h)==o.level(h)){
     if let Some(amp)=o.level(h).and_then(|level|level.with_random(h,|r|reactive(r.next_float()))).flatten(){super::story::effect(h,t,"annoying_villagers_nclr:electrify",20,amp);}
    }
   }
   let activated=v.ticks<=0&&v.charge>=MAX&&crouch&&!before;if activated{v.charge=0;v.ticks=DURATION;v.owner=p.uuid();let _=o.play_sound(h,"annoying_villagers_nclr:electrify",0.8,1.);}
   if v.ticks>0&&now%10==0&&!activated{v.ticks=(v.ticks-10).max(0);if v.ticks==0{v.owner=0;}}
   if v!=orig&&(!write(h,&mut stack,v)||p.update_inventory_slot(h,38,stack).is_err()){continue}
   if now%2==0&&v.ticks>0{tridents.absorb_nearby(h,o);}
  }
  if let Ok(mut s)=self.state.lock(){s.crouched=seen;}
 }
}
struct ChestTooltip;
#[mod_api::horizon_part]
impl ItemPart for ChestTooltip{
 fn tooltip(&self,_:&dyn ClientHost,e:&mut TooltipEvent<'_>){let v=decode(&data(e.stack));e.lines.push((Text::translate("tooltip.annoying_villagers_nclr.blue_chest_charge",vec![Text::literal(v.charge.to_string())]),0x55f7ffff));if v.ticks>0{e.lines.push((Text::translate("tooltip.annoying_villagers_nclr.blue_chest_active",vec![Text::literal(((v.ticks+19)/20).to_string())]),0x55f7ffff));}e.lines.push((Text::translate("tooltip.annoying_villagers_nclr.blue_chest_controls",vec![]),0xaaaaaaff));}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn charge_actual_damage_and_buff_probabilities(){assert_eq!(add(0,0.1),1);assert_eq!(add(8,3.2),12);assert_eq!(add(99,5.),100);assert_eq!(add(2,0.),2);assert_eq!(reactive(0.2),Some(2));assert_eq!(reactive(0.21),Some(1));assert_eq!(reactive(0.61),None);}
 #[test]fn charge_preserves_unrelated_nbt_and_clamps(){let old=Compound::from([("other".into(),Tag::Int(42))]);let v=Chest{charge:201,ticks:600,owner:5};let d=encode(old,v);assert_eq!(decode(&d),Chest{charge:100,ticks:600,owner:5});assert!(matches!(d.get(&"other".into()),Some(Tag::Int(42))));}
}
