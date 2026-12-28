//! Steve/Alex/Chris original one-time native totem recovery and equipment
//! transition (TotemUsingEvent.java). The source uses full recovery and
//! actual enchanted weapons, not a permanent invulnerability stage.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const STEVE:&str="annoying_villagers_nclr:steve";
const ALEX:&str="annoying_villagers_nclr:alex";
const CHRIS:&str="annoying_villagers_nclr:chris";
const TOTEM:&str="minecraft:totem_of_undying";
const READY:&str="av_hero_totem_ready_v1";
const DONE:&str="av_hero_totem_done_v1";
const AGE:&str="av_hero_totem_age_v1_";
const STATS:&str="av_hero_source_stats_v1";
const MAX:usize=64;
pub fn hero(k:&str)->bool{matches!(k,STEVE|ALEX|CHRIS)}
fn has(h:&dyn Host,e:EntityRef,t:&str)->bool{e.tags(h).is_some_and(|v|v.iter().any(|s|s==t))}
fn age(h:&dyn Host,e:EntityRef)->Option<u8>{e.tags(h)?.iter().filter_map(|s|s.strip_prefix(AGE)?.parse::<u8>().ok().filter(|v|*v<=20)).max()}
fn save_age(h:&mut dyn ServerHost,e:EntityRef,a:u8)->bool{
 let Some(tags)=e.tags(h)else{return false};let latest=format!("{AGE}{a}");if !tags.contains(&latest)&&!e.add_tag(h,&latest){return false}for t in tags.iter().filter(|s|s.starts_with(AGE)&&**s!=latest){let _=e.remove_tag(h,t);}true
}
fn done(h:&mut dyn ServerHost,e:EntityRef){if has(h,e,DONE)||e.add_tag(h,DONE){for t in e.tags(h).unwrap_or_default().iter().filter(|t|t.starts_with(AGE)){let _=e.remove_tag(h,t);}}}
const SWORD_CHRIS:[(&str,i32);3]=[("minecraft:knockback",5),("minecraft:sharpness",5),("minecraft:unbreaking",5)];
const SWORD_STEVE:[(&str,i32);2]=[("minecraft:sharpness",5),("minecraft:smite",5)];
const SWORD_ALEX:[(&str,i32);4]=[("minecraft:sharpness",5),("minecraft:fire_aspect",2),("minecraft:knockback",2),("minecraft:unbreaking",5)];
const ARMOR:[(&str,i32);4]=[("minecraft:protection",5),("minecraft:projectile_protection",5),("minecraft:fire_protection",5),("minecraft:blast_protection",5)];
const CHRIS_ARMOR:[(&str,i32);2]=[("minecraft:protection",5),("minecraft:unbreaking",5)];
const BOOTS:[(&str,i32);3]=[("minecraft:protection",5),("minecraft:unbreaking",5),("minecraft:frost_walker",2)];
fn stack(h:&dyn Host,id:&str,ench:&[(&str,i32)])->Option<ItemStack>{let mut s=super::make_stack(h,id)?;s.apply_components(&Compound::from([("minecraft:enchantments".into(),Tag::compound(ench.iter().map(|&(k,n)|(k,Tag::Int(n)))))] )).ok()?;Some(s)}
fn equip(h:&mut dyn ServerHost,e:EntityRef,slot:EquipmentSlot,id:&str,ench:&[(&str,i32)])->bool{let (Some(l),Some(s))=(h.living(e),stack(h,id,ench))else{return false};l.set_equipment(h,slot,Some(s)).ok()==Some(true)}
pub fn seed(h:&mut dyn ServerHost,e:EntityRef,k:&str){
 if !hero(k){return}if k==ALEX{let _=equip(h,e,EquipmentSlot::MainHand,"annoying_villagers_nclr:thunder_diamond_blade",&SWORD_ALEX);}
 if k==CHRIS{let _=equip(h,e,EquipmentSlot::MainHand,"minecraft:diamond_sword",&SWORD_CHRIS);let _=equip(h,e,EquipmentSlot::Head,"minecraft:diamond_helmet",&CHRIS_ARMOR);let _=equip(h,e,EquipmentSlot::Chest,"minecraft:diamond_chestplate",&CHRIS_ARMOR);let _=equip(h,e,EquipmentSlot::Feet,"minecraft:diamond_boots",&BOOTS);}
 if let Some(m)=h.mob(e){let _=m.set_persistence_required(h);}
}
fn ready_totem(h:&mut dyn ServerHost,e:EntityRef)->bool{
 let Some(l)=h.living(e)else{return false};let old=l.equipment(h,EquipmentSlot::OffHand);
 if old.as_ref().is_some_and(|s|s.item().id(h)==TOTEM){let _=e.add_tag(h,READY);return true}
 if has(h,e,READY){return false}
 let Some(s)=super::make_stack(h,TOTEM)else{return false};
 if !e.add_tag(h,READY){return false}
 // Preserve a real offhand bow in the existing custody journal. Other
 // occupied slots are returned as their real original stack, never copied.
 let stash=old.as_ref().is_some_and(|s|s.item().id(h)=="minecraft:bow")&&!super::npc_bow::has(h,e);
 if stash&&!old.as_ref().is_some_and(|bow|super::npc_bow::seed(h,e,bow.clone())){let _=e.remove_tag(h,READY);return false}
 if l.set_equipment(h,EquipmentSlot::OffHand,Some(s)).ok()!=Some(true){if stash{super::npc_bow::undo_seed(h,e);}let _=e.remove_tag(h,READY);return false}
 if !stash{if let Some(s)=old{
  if s.item().id(h)=="annoying_villagers_nclr:hook_gun"&&e.tags(h).is_some_and(|t|t.iter().any(|s|s.starts_with("av_hook_restore_"))){
   // A temporary hook gun is a visual/action tool, not real spare loot.
   // Restore only the known original slot from the checked Story journal.
   if let Some(tag)=e.tags(h).unwrap_or_default().into_iter().find(|t|t.starts_with("av_hook_restore_")){let restore=match tag.strip_prefix("av_hook_restore_"){Some("pearl")=>super::make_stack(h,"minecraft:ender_pearl"),Some("book")=>super::make_stack(h,"annoying_villagers_nclr:jev_book"),_=>None};if let Some(item)=restore{let _=e.spawn_at_location(h,item,0.1);}let _=e.remove_tag(h,&tag);}
  }else{let _=e.spawn_at_location(h,s,0.1);}
 }}
 true
}
#[derive(Clone,Copy)]struct Used{id:u32,hand:Hand}
#[derive(Default)]struct State{retries:HashMap<u32,u8>,queue:VecDeque<u32>,used:VecDeque<Used>,actors:HashMap<u32,u128>}
#[derive(Default)]pub struct HeroLife{state:Mutex<State>}
impl HeroLife{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if hero(e.kind){if let Ok(mut s)=self.state.lock(){if s.queue.len()<128{s.queue.push_back(e.entity);}}}}
 pub fn observe(&self,h:&mut dyn ServerHost,e:EntityRef){
  let Some(u)=e.uuid(h)else{return};if let Ok(mut s)=self.state.lock(){if s.actors.len()<MAX||s.actors.contains_key(&e.id()){s.actors.insert(e.id(),u);}}
  if !has(h,e,STATS){if let Some(l)=h.living(e){if let Some(old)=l.health(h){let _=l.set_attribute_base(h,"minecraft:max_health",50.);if old>50.{let _=l.set_health(h,50.);}}let _=l.set_attribute_base(h,"minecraft:movement_speed",0.35);let _=l.set_attribute_base(h,"minecraft:knockback_resistance",1.);let _=l.set_attribute_base(h,"minecraft:step_height",1.);let _=e.add_tag(h,STATS);}}
 }
 pub fn pre(&self,e:&mut LivingDamagePreEvent<'_>){if hero(e.kind)&&!matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world")&&e.container.new_damage()>7.5{e.container.set_new_damage(7.5);}}
 pub fn totem(&self,e:&LivingUseTotemEvent<'_>){if hero(e.kind)&&e.item==TOTEM&&!e.cancelled&&e.entity>0{if let Ok(mut s)=self.state.lock(){if s.used.len()<MAX&&!s.used.iter().any(|x|x.id==e.entity as u32){s.used.push_back(Used{id:e.entity as u32,hand:e.hand});}}}}
 pub fn death(&self,h:&mut dyn ServerHost,e:&LivingDeathEvent<'_>)->Flow{
  if !hero(e.kind)||e.cancelled||matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world"){return Flow::Continue}
  let Some(a)=h.entity(e.entity)else{return Flow::Continue};if has(h,a,DONE)||age(h,a).is_some()||has(h,a,READY){return Flow::Continue}
  let Some(l)=h.living(a)else{return Flow::Continue};if l.equipment(h,EquipmentSlot::OffHand).is_some_and(|s|s.item().id(h)==TOTEM){return Flow::Continue}
  if ready_totem(h,a)&&l.set_health(h,1.){self.observe(h,a);Flow::Cancel}else{Flow::Continue}
 }
 pub fn transforming(&self,h:&dyn Host,e:EntityRef)->bool{age(h,e).is_some()&&!has(h,e,DONE)}
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64){
  let (q,used)=self.state.lock().map(|mut s|{let n=s.queue.len().min(12);let m=s.used.len().min(12);(s.queue.drain(..n).collect::<Vec<_>>(),s.used.drain(..m).collect::<Vec<_>>())}).unwrap_or_default();
  for id in q{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).is_some_and(|k|hero(&k))){self.observe(h,e);}}
  for u in used{let Some(e)=h.entity(u.id).filter(|e|super::kind_of(h,*e).is_some_and(|k|hero(&k))&&e.is_alive(h)==Some(true))else{continue};let Some(l)=h.living(e)else{continue};let slot=if u.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};if l.equipment(h,slot).is_some_and(|s|s.item().id(h)==TOTEM)||has(h,e,DONE)||age(h,e).is_some(){continue}if save_age(h,e,0){self.observe(h,e);}}
  let actors=self.state.lock().map(|s|s.actors.clone()).unwrap_or_default();let mut remove=Vec::new();
  for (id,u) in actors{let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(u)&&e.is_alive(h)==Some(true))else{remove.push(id);continue};let (Some(k),Some(l))=(super::kind_of(h,e),h.living(e))else{continue};if !hero(&k){remove.push(id);continue}
   if has(h,e,DONE){continue}
   if let Some(mut a)=age(h,e){
    if let Some(m)=h.mob(e){let _=m.stop(h);let _=m.set_target(h,None);}
    if a==0{
     let main_restored=super::npc_bow::restore(h,e);
     if !main_restored{let attempts=self.state.lock().map(|mut s|{let n=s.retries.entry(id).or_default();*n=n.saturating_add(1);*n}).unwrap_or(21);if attempts<20{continue}}
     let max=l.max_health(h).unwrap_or(50.);let _=l.set_health(h,max);
     let ok=match k.as_str(){
      STEVE=>equip(h,e,EquipmentSlot::OffHand,"minecraft:diamond_sword",&SWORD_STEVE),
      ALEX=>equip(h,e,EquipmentSlot::OffHand,"annoying_villagers_nclr:thunder_diamond_blade",&SWORD_ALEX)&&(!main_restored||equip(h,e,EquipmentSlot::MainHand,"annoying_villagers_nclr:thunder_diamond_blade",&SWORD_ALEX)),
      _=>equip(h,e,EquipmentSlot::OffHand,"minecraft:diamond_sword",&SWORD_CHRIS),
     };if !ok{continue}if let Ok(mut s)=self.state.lock(){s.retries.remove(&id);}super::poses::send(h,e,super::poses::PARRY);if k!=STEVE{done(h,e);continue}
    }
    a=a.saturating_add(1).min(20);
    if a==10{if !equip(h,e,EquipmentSlot::Head,"annoying_villagers_nclr:compressed_diamond_helmet",&ARMOR){continue}let _=e.play_sound(h,"minecraft:item.armor.equip_diamond",1.,1.);}
    if a==20{if !equip(h,e,EquipmentSlot::Chest,"annoying_villagers_nclr:compressed_diamond_chestplate",&ARMOR){continue}let _=e.play_sound(h,"minecraft:item.armor.equip_diamond",1.,1.);done(h,e);}else{let _=save_age(h,e,a);}
   }else if now%5==0&&l.health(h).is_some_and(|hp|hp<=20.)&&!has(h,e,READY){let _=ready_totem(h,e);}
  }
  if let Ok(mut s)=self.state.lock(){for id in remove{s.actors.remove(&id);s.retries.remove(&id);}}
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn source_totem_heroes_and_enchants(){assert!(hero(STEVE)&&hero(ALEX)&&hero(CHRIS));assert!(!hero("minecraft:player"));assert_eq!(SWORD_CHRIS[0],("minecraft:knockback",5));assert_eq!(ARMOR.len(),4);}}
