//! The six confirmed source Herobrine death routes release an actual,
//! immobilized possessed body, with the original harmful effect and delayed
//! reward. No external skins are downloaded and no repeated loot on reload.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const NPC:&str="annoying_villagers_nclr:infected_player_npc";
pub const CHRIS:&str="annoying_villagers_nclr:infected_chris";
pub const BURRITO:&str="annoying_villagers_nclr:infected_the_most_moist_burrit0";
const EFFECT:&str="annoying_villagers_nclr:herobrine";
const FROM:&str="av_possessed_by_v1_";
const MADE:&str="av_possession_released_v1";
const PAID:&str="av_possession_rewarded_v1";
const ARMOR:&str="av_possession_armor_v1_";
const MAX:usize=64;
const BURRITO_GEAR:&str="av_burrito_gear_v1";
pub fn corpse(k:&str)->bool{matches!(k,NPC|CHRIS|BURRITO)}
fn kind(h:&dyn Host,e:EntityRef)->Option<String>{super::kind_of(h,e)}
fn origin(k:&str)->Option<&'static str>{match k.strip_prefix("annoying_villagers_nclr:")?{"null"=>Some("null"),"shadow_herobrine"=>Some("shadow_herobrine"),"herobrine_clone"=>Some("herobrine_clone"),"shadow_herobrine_clone"=>Some("shadow_herobrine_clone"),"low_herobrine_clone"|"low_shadow_herobrine_clone"=>Some("low_herobrine_clone"),"herobrine_7"=>Some("herobrine_7"),"armored_herobrine"=>Some("armored_herobrine"),_=>None}}
fn armor_tag(slot:EquipmentSlot)->Option<String>{Some(format!("{ARMOR}{}",match slot{EquipmentSlot::Head=>"head",EquipmentSlot::Chest=>"chest",EquipmentSlot::Legs=>"legs",EquipmentSlot::Feet=>"feet",_=>return None}))}
pub fn drop_chance(h:&dyn ServerHost,e:&GetEquipmentDropChanceEvent<'_>)->f32{if armor_tag(e.slot).is_some_and(|t|h.entity(e.entity).is_some_and(|a|has(h,a,&t))){1.0}else{0.0}}
fn has(h:&dyn Host,e:EntityRef,t:&str)->bool{e.tags(h).is_some_and(|v|v.iter().any(|s|s==t))}
fn mix(mut x:u64)->u64{x^=x>>30;x=x.wrapping_mul(0xbf58476d1ce4e5b9);x^=x>>27;x=x.wrapping_mul(0x94d049bb133111eb);x^(x>>31)}
pub fn should(h:&dyn Host,e:&mut ShouldApplyEffectTickThisTickEvent){if e.effect.id(h)==EFFECT{e.apply=true;}}
pub fn tick_effect(h:&dyn Host,e:&mut ApplyEffectTickEvent<'_>){
 if e.effect.id(h)!=EFFECT{return}if e.food.is_some(){e.add_exhaustion(0.1);}
 let Some(now)=h.level(e.dimension).and_then(|l|l.game_time(h))else{return};let r=mix(now as u64^u64::from(e.holder.entity().id()).wrapping_mul(0x9e3779b97f4a7c15));
 if r%20==0{let damage=0.5+((r>>16)%1001)as f32/1000.;if e.health<=damage{e.hurt("minecraft:generic_kill",10000.);}else{e.hurt("minecraft:generic",damage);}}
}
fn rewards(from:&str)->&'static [(&'static str,u32)]{match from{
 "null"=>&[("minecraft:diamond",2),("minecraft:ender_pearl",4),("minecraft:compass",1),("minecraft:emerald",1),("minecraft:enchanted_book",3),("minecraft:enchanted_golden_apple",2),("minecraft:netherite_ingot",1),("minecraft:ender_eye",1),("minecraft:music_disc_11",1)],
 "shadow_herobrine"=>&[("annoying_villagers_nclr:shadow_obsidian",6),("minecraft:ender_eye",3),("minecraft:enchanted_book",3),("minecraft:coal",1),("annoying_villagers_nclr:enchanted_ender_pearl",1),("annoying_villagers_nclr:herobrine_ender_eye",1)],
 "herobrine_7"=>&[("annoying_villagers_nclr:shadow_obsidian",6),("minecraft:ender_eye",3),("minecraft:enchanted_book",1),("minecraft:coal",1),("annoying_villagers_nclr:shadow_obsidian_pillar",1),("annoying_villagers_nclr:enchanted_ender_pearl",1)],
 "low_herobrine_clone"=>&[("minecraft:obsidian",2),("minecraft:iron_ingot",1),("minecraft:diamond",2),("minecraft:crying_obsidian",2),("minecraft:netherite_scrap",1),("minecraft:ender_pearl",1),("minecraft:golden_apple",1)],
 "armored_herobrine"=>&[("annoying_villagers_nclr:shadow_obsidian",5),("minecraft:ender_eye",2),("minecraft:splash_potion",1),("minecraft:enchanted_book",1),("minecraft:diamond_block",1),("minecraft:iron_sword",1),("annoying_villagers_nclr:enchanted_ender_pearl",1),("annoying_villagers_nclr:shadow_obsidian_sword",1),("annoying_villagers_nclr:shadow_obsidian_sword",1)],
 "infected_chris"=>&[("annoying_villagers_nclr:obsidian",3),("annoying_villagers_nclr:bedrock_weapon",1),("minecraft:oak_sign",1),("minecraft:obsidian",2),("minecraft:netherite_ingot",1),("minecraft:ender_pearl",1),("minecraft:enchanted_golden_apple",1),("minecraft:ender_eye",2),("annoying_villagers_nclr:enchanted_ender_pearl",1),("minecraft:enchanted_book",1)],
 "herobrine_clone"|"shadow_herobrine_clone"=>if from=="herobrine_clone"{&[("minecraft:diamond",2),("minecraft:music_disc_11",1),("minecraft:iron_ingot",1),("minecraft:emerald",2),("minecraft:enchanted_golden_apple",2),("minecraft:netherite_ingot",1),("minecraft:ender_pearl",1),("minecraft:ender_eye",1),("minecraft:tnt",2),("minecraft:enchanted_book",1),("annoying_villagers_nclr:obsidian_weapon",1),("annoying_villagers_nclr:enchanted_ender_pearl",1)]}else{&[("minecraft:diamond",2),("minecraft:music_disc_11",1),("minecraft:iron_ingot",1),("minecraft:emerald",2),("minecraft:enchanted_golden_apple",2),("minecraft:netherite_ingot",1),("minecraft:ender_pearl",1),("minecraft:ender_eye",1),("minecraft:tnt",2),("minecraft:enchanted_book",1),("annoying_villagers_nclr:shadow_obsidian_weapon",1),("annoying_villagers_nclr:enchanted_ender_pearl",1)]},
 _=>&[],
}}
fn reward_stack(h:&dyn Host,id:&str)->Option<ItemStack>{
 super::make_stack(h,id).or_else(||match id{
 "annoying_villagers_nclr:enchanted_ender_pearl"=>super::make_stack(h,"minecraft:ender_pearl"),
 "annoying_villagers_nclr:shadow_obsidian"|"annoying_villagers_nclr:obsidian"=>super::make_stack(h,"minecraft:obsidian"),
 "annoying_villagers_nclr:bedrock_weapon"=>super::make_stack(h,"annoying_villagers_nclr:obsidian_weapon"),
 _=>None})
}
fn give_rewards(h:&mut dyn ServerHost,e:EntityRef,from:&str){
 if has(h,e,PAID)||!e.add_tag(h,PAID){return}
 if !e.level(h).is_some_and(|l|matches!(l.game_rule(h,"minecraft:mob_drops"),Ok(Some(GameRuleValue::Bool(true))))){return}
 let pool=["minecraft:sharpness","minecraft:protection","minecraft:power","minecraft:unbreaking","minecraft:efficiency","minecraft:knockback","minecraft:smite","minecraft:looting"];
 let Some(level)=e.level(h)else{return};
 for (id,n) in rewards(from){if *id=="minecraft:enchanted_book"{for _ in 0..*n{if let Some(mut s)=reward_stack(h,id){let (i,v)=level.with_random(h,|r|(r.next_int_bound(pool.len()as i32).unwrap_or(0)as usize,5+r.next_int_bound(5).unwrap_or(0))).unwrap_or((0,5));let _=s.apply_components(&Compound::from([("minecraft:stored_enchantments".into(),Tag::compound([(pool[i],Tag::Int(v))]))]));let _=e.spawn_at_location(h,s,0.1);}}}
 else if let Some(mut s)=reward_stack(h,id){if s.set_count(*n).is_ok(){super::combat_loot::wear_stack(h,Some(e),NPC,&mut s);let _=e.spawn_at_location(h,s,0.1);}}
 }
}
#[derive(Default)]struct State{actors:HashMap<u32,u128>,queue:VecDeque<u32>}
#[derive(Default)]pub struct Possession{state:Mutex<State>,spark:Mutex<Option<ParticleKey>>}
impl Possession{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut s)=self.spark.lock(){*s=Some(r.particle_key("minecraft:ash"));}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if corpse(e.kind){if let Ok(mut s)=self.state.lock(){if s.queue.len()<128{s.queue.push_back(e.entity);}}}}
 fn observe(&self,h:&mut dyn ServerHost,e:EntityRef){
  let Some(u)=e.uuid(h)else{return};let admitted=self.state.lock().is_ok_and(|mut s|{if s.actors.len()>=MAX&&!s.actors.contains_key(&e.id()){false}else{s.actors.insert(e.id(),u);true}});
  if let Some(m)=h.mob(e){let _=m.set_no_ai(h,true);let _=m.set_target(h,None);let _=m.set_can_pick_up_loot(h,false);let _=m.set_persistence_required(h);}
  if kind(h,e).as_deref()==Some(BURRITO)&&!has(h,e,BURRITO_GEAR){if let Some(l)=h.living(e){let mut ok=true;for (slot,id) in [(EquipmentSlot::Head,"annoying_villagers_nclr:broken_diamond_helmet"),(EquipmentSlot::Chest,"annoying_villagers_nclr:broken_diamond_chestplate")]{if l.equipment(h,slot).is_none(){ok&=super::make_stack(h,id).is_some_and(|s|l.set_equipment(h,slot,Some(s)).ok()==Some(true));}}if ok{let _=e.add_tag(h,BURRITO_GEAR);}}}
  if !admitted{if let (Some(l),Some(k))=(h.living(e),h.effect_key(EFFECT)){let _=l.add_effect(h,&ActiveEffect::new(k,1200,0,false,false,true));}}
 }
 pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
  let Some(e)=h.entity(event.entity)else{return};
  if corpse(event.kind){
   if let Some(from)=e.tags(h).unwrap_or_default().iter().find_map(|t|t.strip_prefix(FROM).map(str::to_owned)).or_else(||(event.kind==BURRITO).then_some("armored_herobrine".to_owned())){give_rewards(h,e,&from);}
   if e.level(h).is_some_and(|l|matches!(l.game_rule(h,"minecraft:mob_drops"),Ok(Some(GameRuleValue::Bool(true))))){if let Some(l)=h.living(e){for slot in [EquipmentSlot::Head,EquipmentSlot::Chest,EquipmentSlot::Legs,EquipmentSlot::Feet]{if let Some(tag)=armor_tag(slot).filter(|t|has(h,e,t)){if let Some(item)=l.equipment(h,slot){if l.set_equipment(h,slot,None).ok()==Some(true){let _=e.remove_tag(h,&tag);let mut item=item;super::combat_loot::wear_stack(h,Some(e),event.kind,&mut item);let _=e.spawn_at_location(h,item,0.1);}}}}}}return
  }
  let Some(from)=origin(event.kind)else{return};if event.cancelled||matches!(event.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world")||has(h,e,MADE){return}
  let (Some(l),Some(p))=(e.level(h),e.position(h))else{return};
  if !self.state.lock().is_ok_and(|s|s.actors.len()<MAX)||!l.is_loaded(h,p.map(|x|x.floor()as i32)){give_rewards(h,e,from);return}
  if !e.add_tag(h,MADE){return}
  let chris=from=="herobrine_clone"&&l.with_random(h,|r|r.next_float()<0.2).unwrap_or(false);
  let from=if chris{"infected_chris"}else{from};let id=if chris{CHRIS}else if from=="armored_herobrine"{BURRITO}else{NPC};
  let Some(body)=l.spawn_mob(h,id,p,SpawnReason::Conversion)else{give_rewards(h,e,from);return};
  if !body.add_tag(h,&format!("{FROM}{from}")){let _=body.discard(h);give_rewards(h,e,from);return}
  self.observe(h,body);if chris{if let (Some(l),Some(k))=(h.living(body),h.effect_key(EFFECT)){let _=l.add_effect(h,&ActiveEffect::new(k,3000,1,false,false,true));}}let _=body.set_custom_name(h,Some(Text::literal(if chris{"被附身的 Chris"}else if id==BURRITO{"被附身的 TheMostMoistBurrit0"}else{"被附身的玩家"})));let _=body.set_custom_name_visible(h,true);
  // Only actual source-clone corpse variants inherit armour. Move the
  // stack before the original entity's equipment snapshot; never copy it.
  if !chris&&matches!(from,"herobrine_clone"|"shadow_herobrine_clone"|"low_herobrine_clone"){
   if let (Some(a),Some(b))=(h.living(e),h.living(body)){for slot in [EquipmentSlot::Head,EquipmentSlot::Chest,EquipmentSlot::Legs,EquipmentSlot::Feet]{
    if let Some(item)=a.equipment(h,slot){if b.set_equipment(h,slot,Some(item)).ok()==Some(true){if a.set_equipment(h,slot,None).ok()!=Some(true){let _=b.set_equipment(h,slot,None);}else if let Some(tag)=armor_tag(slot){if !body.add_tag(h,&tag){if let Some(s)=b.equipment(h,slot){if b.set_equipment(h,slot,None).ok()==Some(true){let _=a.set_equipment(h,slot,Some(s));}}}}}}
   }}
  }
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64){
  let q=self.state.lock().map(|mut s|{let n=s.queue.len().min(8);s.queue.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();
  for i in q{if let Some(e)=h.entity(i).filter(|e|kind(h,*e).is_some_and(|k|corpse(&k))){self.observe(h,e);}}
  if now%10!=0{return}
  let actors=self.state.lock().map(|s|s.actors.clone()).unwrap_or_default();let mut remove=Vec::new();
  for (id,u) in actors{let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(u)&&e.is_alive(h)==Some(true))else{remove.push(id);continue};
   if let (Some(l),Some(k))=(h.living(e),h.effect_key(EFFECT)){if l.effect(h,k).is_none_or(|e|e.duration>=0&&e.duration<=12){let _=l.add_effect(h,&ActiveEffect::new(k,22,0,false,false,true));}}
   if let (Some(l),Some(p),Some(k))=(e.level(h),e.position(h),self.spark.lock().ok().and_then(|s|*s)){let _=l.send_particles(h,&ParticleOptions::simple(k),None,[p[0],p[1]+1.,p[2]],[0.6,0.8,0.6],0.02,8);}
  }
  if let Ok(mut s)=self.state.lock(){for id in remove{s.actors.remove(&id);}}
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn source_death_rewards(){assert_eq!(origin("annoying_villagers_nclr:null"),Some("null"));assert_eq!(rewards("null").iter().map(|(_,n)|*n).sum::<u32>(),16);assert!(rewards("unknown").is_empty());assert_eq!(rewards("low_herobrine_clone").iter().map(|(_,n)|*n).sum::<u32>(),10);assert_eq!(origin("annoying_villagers_nclr:armored_herobrine"),Some("armored_herobrine"));assert_eq!(rewards("armored_herobrine").iter().map(|(_,n)|*n).sum::<u32>(),14);}}
