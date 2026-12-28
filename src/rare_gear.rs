//! Reusable enchanted pearl and bedrock weapon from the source loot chains.
//! The pearl flies as a native zero-damage custom snowball (source arrow
//! subtype is not exposed for a custom entity), with a checked teleport
//! after impact. It never spawns a vanilla consumable pearl.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::{Arc,Mutex}};
pub const PEARL:&str="annoying_villagers_nclr:enchanted_ender_pearl";
pub const PROJECTILE:&str="annoying_villagers_nclr:enchanted_ender_pearl_projectile";
pub const BEDROCK:&str="annoying_villagers_nclr:bedrock_weapon";
const TAG:&str="av_enchanted_pearl_owner_v1_";
const MAX:usize=64;
#[derive(Clone,Copy)]struct Flight{owner:u128,uuid:u128,expires:u64}
#[derive(Clone,Copy)]struct Hit{owner:u128,level:LevelRef,at:[f64;3]}
#[derive(Default)]struct State{armour:VecDeque<(u32,u32)>,now:u64,flights:HashMap<u32,Flight>,queue:VecDeque<Hit>,hands:HashMap<u128,Hand>}
#[derive(Clone,Default)]pub struct RareGear{state:Arc<Mutex<State>>,spark:Arc<Mutex<Option<ParticleKey>>>}
fn owner_tag(tag:&str)->Option<u128>{let s=tag.strip_prefix(TAG)?;if s.len()!=32{return None}let n=u128::from_str_radix(s,16).ok()?;(n!=0).then_some(n)}
fn from_entity(h:&dyn Host,e:EntityRef)->Option<u128>{e.tags(h)?.iter().find_map(|t|owner_tag(t))}
fn position(h:&dyn ServerHost,l:LevelRef,at:[f64;3])->Option<[f64;3]>{
 for (x,z) in [(0.,0.),(1.,0.),(-1.,0.),(0.,1.),(0.,-1.),(1.,1.),(-1.,-1.),(-1.,1.),(1.,-1.)]{
  for y in [0.,1.,-1.,2.,-2.]{let q=[at[0]+x,at[1]+y,at[2]+z];if super::story::safe_spot(h,l,q)&&l.fluid_state(h,q.map(|v|v.floor()as i32)).is_some_and(|f|f.is_empty()){return Some(q)}}
 }None
}
impl RareGear{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
 pub fn register(&self,r:&mut dyn Registrar){let p=r.item_key(PEARL);r.item_part(p,PearlUse(self.clone()));let b=r.item_key(BEDROCK);r.item_part(b,Bedrock);if let Ok(mut s)=self.spark.lock(){*s=Some(r.particle_key("minecraft:portal"));}}
 pub fn stopped(&self,side:HostSide,e:&LivingEntityUseItemStopEvent<'_>){let HostSide::Server(h)=side else{return};if !e.cancelled&&e.entity.is_none()&&e.stack.item().id(h)==PEARL{if let Some(p)=h.players().acting_player(){if let Ok(mut s)=self.state.lock(){if s.hands.len()<32||s.hands.contains_key(&p.uuid()){s.hands.insert(p.uuid(),e.hand);}}}}}
 pub fn hears(&self)->bool{self.state.lock().is_ok_and(|s|!s.flights.is_empty())}
 pub fn impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>){
  if e.cancelled||e.kind!=PROJECTILE{return}
  let tracked=self.state.lock().ok().and_then(|mut s|s.flights.remove(&e.projectile));
  let actual=h.entity(e.projectile);let owner=tracked.filter(|f|actual.is_none_or(|a|a.known_uuid(h)==Some(f.uuid))).map(|f|f.owner).or_else(||actual.and_then(|p|from_entity(h,p)));let Some(owner)=owner else{return};
  let Some(p)=h.entity_by_uuid(EntityUuid(owner))else{return};let Some(l)=p.level(h)else{return};if l.dimension().id(h).as_deref()!=Some(e.dimension){return}
  let q=if let Some(t)=e.entity.and_then(|id|h.entity(id)).and_then(|e|e.position(h)){[t[0].floor()+0.5,t[1].floor()+1.,t[2].floor()+0.5]}else{[f64::from(e.block[0])+0.5,f64::from(e.block[1])+1.,f64::from(e.block[2])+0.5]};
  if let Ok(mut s)=self.state.lock(){if s.queue.len()<MAX{s.queue.push_back(Hit{owner,level:l,at:q});}}
 }
 pub fn damage_post(&self,e:&LivingDamagePostEvent<'_>){
  // Native ItemPart.hurt_enemy hears a player's hit on a mob only. The
  // complementary successful PvP and mob-attacker paths use the same
  // durability helper, without reapplying on ordinary player-to-mob hits.
  if e.container.health_damage()>0.&&e.source.causing!=0&&e.entity!=e.source.causing&&(e.source.damage_type=="minecraft:mob_attack"||e.kind=="minecraft:player"&&e.source.damage_type=="minecraft:player_attack"){if let Ok(mut s)=self.state.lock(){if s.armour.len()<64{s.armour.push_back((e.source.causing as u32,e.entity as u32));}}}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64){
  let armour=self.state.lock().map(|mut s|{let n=s.armour.len().min(16);s.armour.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();for (from,to) in armour{if let (Some(a),Some(t))=(h.entity(from),h.entity(to)){if a.level(h)==t.level(h)&&super::skills::stack_is(h,a,EquipmentSlot::MainHand,BEDROCK)&&super::skills::safe_target(h,t){damage_armor(h,t);}}}
  let hits=self.state.lock().map(|mut s|{s.now=now;s.flights.retain(|_,f|f.expires>now);let n=s.queue.len().min(12);s.queue.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();
  for v in hits{let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==v.owner&&p.level(h)==Some(v.level)&&p.game_mode(h)!=Some(GameMode::Spectator))else{continue};let o=p.entity();let Some(at)=o.position(h)else{continue};if o.is_alive(h)!=Some(true)||super::dist2(at,v.at)>14400.{continue}
   let Some(q)=position(h,v.level,v.at)else{let _=p.action_bar(h,Text::translate("tooltip.annoying_villagers_nclr.pearl_unsafe",vec![]));continue};
   if o.teleport_to(h,q,None){super::ground_stuck::clear(h,o);let _=o.reset_fall_distance(h);let _=v.level.play_sound(h,"minecraft:entity.enderman.teleport",q,SoundSource::Players,1.,1.);if let Some(k)=self.spark.lock().ok().and_then(|k|*k){let _=v.level.send_particles(h,&ParticleOptions::simple(k),None,q,[0.7;3],0.1,32);}}
  }
 }
}
struct PearlUse(RareGear);
#[mod_api::horizon_part]
impl ItemPart for PearlUse{
 fn use_duration(&self,_:&dyn Host,e:&mut UseDurationEvent<'_>){e.duration=72000;}
 fn use_animation(&self,_:&dyn ClientHost,e:&mut UseAnimationEvent<'_>){*e.animation=UseAnimation::Bow;}
 fn tooltip(&self,_:&dyn ClientHost,e:&mut TooltipEvent<'_>){e.lines.push((Text::translate("tooltip.annoying_villagers_nclr.pearl",vec![Text::literal((100u32.saturating_sub(e.stack.damage())).to_string())]),0x9bffd0ff));}
 fn release_using(&self,side:HostSide,e:&mut ReleaseUsingEvent<'_>){
  let HostSide::Server(h)=side else{return};if e.used{return}
  let p=if let Some(id)=e.entity{h.players().server_players().into_iter().find(|p|p.entity().id()==id as u32)}else{h.players().acting_player()};let Some(p)=p else{return};if p.has_item_cooldown(h,PEARL)==Some(true)||p.game_mode(h)==Some(GameMode::Spectator){return}
  if !self.0.state.lock().is_ok_and(|s|s.flights.len()<MAX){return}let o=p.entity();let Some(l)=h.living(o)else{return};let hand=self.0.state.lock().ok().and_then(|mut s|s.hands.remove(&p.uuid())).or_else(||l.used_item_hand(h)).unwrap_or(Hand::Main);
  let (slot,es)=if hand==Hand::Off{(40,EquipmentSlot::OffHand)}else{let Some(n)=p.selected_slot(h)else{return};(n as u32,EquipmentSlot::MainHand)};
  let Some(mut item)=l.equipment(h,es).filter(|s|s.item().id(h)==PEARL)else{return};let Ok(ty)=Identifier::parse(PROJECTILE)else{return};
  let Some(projectile)=h.spawn_projectile_from_rotation(l,&ty,&item,0.,2.6,0.).map(|p|p.entity())else{return};
  let Some(uuid)=projectile.uuid(h)else{let _=projectile.discard(h);return};if !projectile.add_tag(h,&format!("{TAG}{:032x}",p.uuid())){let _=projectile.discard(h);return}
  if p.game_mode(h)!=Some(GameMode::Creative){item.set_damage(item.damage()+1);let ok=if item.damage()>=100{p.set_inventory_slot(h,slot,None).is_ok()}else{p.update_inventory_slot(h,slot,item).is_ok()};if !ok{let _=projectile.discard(h);return}}
  if let Ok(mut s)=self.0.state.lock(){let expires=s.now+200;s.flights.insert(projectile.id(),Flight{owner:p.uuid(),uuid,expires});}
  let _=p.set_item_cooldown(h,PEARL,20);let _=o.play_sound(h,"minecraft:entity.ender_pearl.throw",1.,1.);e.used=true;
 }
}
fn damage_armor(h:&mut dyn ServerHost,target:EntityRef){
 let Some(l)=h.living(target)else{return};let n=target.level(h).and_then(|level|level.with_random(h,|r|1+r.next_int_bound(2).unwrap_or(0))).unwrap_or(1);
 for slot in [EquipmentSlot::Feet,EquipmentSlot::Legs,EquipmentSlot::Chest,EquipmentSlot::Head]{let _=l.hurt_and_break(h,slot,n);}
}
struct Bedrock;
#[mod_api::horizon_part]
impl ItemPart for Bedrock{
 fn hurt_enemy(&self,h:&mut dyn ServerHost,e:&mut HurtEnemyEvent<'_>){
  if let Some(target)=h.entity(e.entity){damage_armor(h,target);}
 }
 fn can_perform_action(&self,_:&dyn Host,e:&mut CanPerformActionEvent<'_>){if matches!(e.ability,"shears_dig"|"sword_sweep"|"axe_dig"|"axe_strip"|"axe_scrape"|"axe_wax_off"|"shovel_dig"|"shovel_flatten"|"hoe_dig"|"hoe_till"){e.can_perform=true;}}
 fn tooltip(&self,_:&dyn ClientHost,e:&mut TooltipEvent<'_>){e.lines.push((Text::translate("tooltip.annoying_villagers_nclr.bedrock_weapon",vec![]),0xaaaaaaff));}
}
#[cfg(test)]mod tests{use super::*;#[test]fn pearl_owner_tags_strict(){assert_eq!(owner_tag("av_enchanted_pearl_owner_v1_00000000000000000000000000000001"),Some(1));assert!(owner_tag("av_enchanted_pearl_owner_v1_0").is_none());}}
