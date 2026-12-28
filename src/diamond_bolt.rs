//! DiamondBoltItem is a throwable spear, not ammunition. We transport the
//! one actual item (damage + all components) into a genuine native trident.
//! Its native flight, channeling, loyalty and pickup already match the Java
//! DiamondBoltProjectile closely. No copied returning projectile.
use mod_api::*;
use std::{collections::HashMap,sync::{Arc,Mutex}};
const ITEM:&str="annoying_villagers_nclr:diamond_bolt";
const MAX_DAMAGE:u32=1561;
const USE:i32=72000;
const CHARGE:i32=10;
#[derive(Clone,Copy)]struct Spin{level:LevelRef,until:i64}
#[derive(Default)]struct State{hands:HashMap<u128,Hand>,spins:HashMap<u128,Spin>}
#[derive(Clone,Default)]pub struct DiamondBolt{state:Arc<Mutex<State>>}
fn enchant(s:&ItemStack,id:&str)->u32{s.enchantments().iter().find(|(k,_)|k==id).map(|(_,n)|*n).unwrap_or(0)}
fn spent(s:&ItemStack)->bool{s.damage()>=MAX_DAMAGE-1}
fn wet(h:&dyn ServerHost,o:EntityRef)->bool{
 if o.is_in_water(h)==Some(true){return true}
 o.level(h).zip(o.eye_position(h)).is_some_and(|(l,p)|l.is_raining(h)==Some(true)&&l.can_see_sky(h,p.map(|x|x.floor()as i32))==Some(true))
}
fn slot(hand:Hand)->EquipmentSlot{if hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand}}
fn nbt(item:Compound,owner:u128,v:[f64;3],rot:[f32;2],creative:bool)->Compound{
 Compound::from([
  ("Owner".into(),Tag::IntArray(vec![(owner>>96)as i32,(owner>>64)as i32,(owner>>32)as i32,owner as i32])),
  ("item".into(),Tag::Compound(item)),("Motion".into(),Tag::List(v.map(|x|Tag::Double(x.to_bits())).to_vec())),
  ("Rotation".into(),Tag::List(rot.map(|x|Tag::Float(x.to_bits())).to_vec())),("life".into(),Tag::Short(0)),
  ("pickup".into(),Tag::Byte(if creative{2}else{1})),("inGround".into(),Tag::Byte(0)),("DealtDamage".into(),Tag::Byte(0)),
  ("HasBeenShot".into(),Tag::Byte(1)),
 ])
}
fn throw(h:&mut dyn ServerHost,p:PlayerRef,hand:Hand,held:&ItemStack)->bool{
 let o=p.entity();let Some(l)=o.level(h)else{return false};let (Some(mut at),Some(dir),Some(rot),Some(dim))=(o.eye_position(h),o.view_vector(h),o.rotation(h),l.dimension().id(h))else{return false};
 let creative=p.game_mode(h)==Some(GameMode::Creative);let mut stack=held.clone();if !creative{stack.set_damage(stack.damage()+1);}
 if stack.set_count(1).is_err(){return false}let Some(item)=stack.to_nbt(h)else{return false};
 at[1]-=0.1;let start=at;let at=std::array::from_fn(|i|at[i]+dir[i]*0.15);
 if !l.is_loaded(h,at.map(|x|x.floor()as i32))||!l.clip(h,start,at,ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss){return false}
 // Use exactly one journaled inventory extraction. Native summon inside the
 // same root transaction carries the real stack; false summon rolls payment
 // back. On accepted spawn do not create secondary drops or a duplicate refund.
 let source=ItemPlace::PlayerHand{player:p.uuid(),hand};let resource=ItemResource::of(held);
 let v=dir.map(|x|x*2.5);let tag=nbt(item,p.uuid(),v,rot,creative);
 h.transaction(|h,tx|{
  if !creative&&source.extract(h,tx,&resource,1)!=1{return Err(())}
  if h.summon(&dim,"minecraft:trident",at,tag).is_some(){Ok(())}else{Err(())}
 }).is_ok()
}
impl DiamondBolt{
 pub fn register(&self,r:&mut dyn Registrar){let key=r.item_key(ITEM);r.item_part(key,BoltUse(self.clone()));}
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn stopped(&self,side:HostSide,e:&LivingEntityUseItemStopEvent<'_>){let HostSide::Server(h)=side else{return};if e.cancelled||e.stack.item().id(h)!=ITEM{return}
  let p=if let Some(id)=e.entity{h.players().server_players().into_iter().find(|p|p.entity().id()==id as u32)}else{h.players().acting_player()};
  if let Some(p)=p{if let Ok(mut s)=self.state.lock(){if s.hands.len()>=64{s.hands.clear()}s.hands.insert(p.uuid(),e.hand);}}
 }
 pub fn tick(&self,h:&mut dyn ServerHost){
  let spins=self.state.lock().map(|s|s.spins.clone()).unwrap_or_default();
  for (u,s) in spins{
   let keep=h.entity_by_uuid(EntityUuid(u)).filter(|o|o.level(h)==Some(s.level)&&o.is_alive(h)==Some(true)).and_then(|o|{
    if s.level.game_time(h)? >=s.until{return None}
    let p=h.players().server_players().into_iter().find(|p|p.uuid()==u&&matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative)))?;
    let at=o.position(h)?;let es=s.level.entities_in(h,[at[0]-1.,at[1]-0.2,at[2]-1.],[at[0]+1.,at[1]+1.8,at[2]+1.])?;
    for t in es.into_iter().take(16){if t.id()==o.id()||!super::skills::safe_target(h,t)||super::friends(h,o,t){continue}let Some(q)=t.eye_position(h)else{continue};
     if !s.level.clip(h,[at[0],at[1]+0.9,at[2]],q,ClipBlock::Collider,ClipFluid::None).is_some_and(|b|b.miss){continue}
     if t.hurt(h,"minecraft:player_attack",8.,Some(o),Some(o))==Some(true){if let Some(v)=o.velocity(h){let _=o.set_velocity(h,v.map(|x|x*0.35));}return None}
    }
    let _=p;Some(())
   });if keep.is_none(){if let Ok(mut st)=self.state.lock(){st.spins.remove(&u);}}
  }
 }
}
struct BoltUse(DiamondBolt);
#[mod_api::horizon_part]
impl ItemPart for BoltUse{
 fn use_duration(&self,_:&dyn Host,e:&mut UseDurationEvent<'_>){e.duration=USE;}
 fn use_animation(&self,_:&dyn ClientHost,e:&mut UseAnimationEvent<'_>){*e.animation=UseAnimation::Trident;}
 fn release_using(&self,side:HostSide,event:&mut ReleaseUsingEvent<'_>){
  let HostSide::Server(h)=side else{return};if event.used||event.time_left>USE-CHARGE||event.stack.item().id(h)!=ITEM{return}
  let Some(p)=(if let Some(id)=event.entity{h.players().server_players().into_iter().find(|p|p.entity().id()==id as u32)}else{h.players().acting_player()})else{return};
  if p.game_mode(h)==Some(GameMode::Spectator){return}let o=p.entity();let Some(l)=h.living(o)else{return};
  let saved=self.0.state.lock().ok().and_then(|mut s|s.hands.remove(&p.uuid()));
  let hand=saved.or_else(||l.used_item_hand(h)).or_else(||{
   let main=l.equipment(h,EquipmentSlot::MainHand).is_some_and(|s|s==*event.stack);let off=l.equipment(h,EquipmentSlot::OffHand).is_some_and(|s|s==*event.stack);
   match (main,off){(true,false)=>Some(Hand::Main),(false,true)=>Some(Hand::Off),_=>None}
  });let Some(hand)=hand else{return};
  let Some(held)=l.equipment(h,slot(hand)).filter(|s|s==event.stack&&s.count()==1&&!spent(s))else{return};
  let riptide=enchant(&held,"minecraft:riptide").min(3);
  if riptide>0{
   if !wet(h,o)||o.vehicle(h).is_some(){return}
   let (Some(level),Some(dir))=(o.level(h),o.view_vector(h))else{return};let Some(now)=level.game_time(h)else{return};
   if !self.0.state.lock().is_ok_and(|s|s.spins.len()<16||s.spins.contains_key(&p.uuid())){return}
   if p.game_mode(h)!=Some(GameMode::Creative){let _=l.hurt_and_break(h,slot(hand),1);}
   let strength=3.*(1.+f64::from(riptide))/4.;let mut velocity=dir.map(|v|v*strength);if o.on_ground(h)==Some(true){velocity[1]+=1.2;}let _=o.push(h,velocity);
   if let Ok(mut s)=self.0.state.lock(){s.spins.insert(p.uuid(),Spin{level,until:now+20});}
   let _=o.play_sound(h,match riptide{1=>"minecraft:item.trident.riptide_1",2=>"minecraft:item.trident.riptide_2",_=>"minecraft:item.trident.riptide_3"},1.,1.);
  }else if throw(h,p,hand,&held){let _=o.play_sound(h,"minecraft:item.trident.throw",1.,1.);}else{return}
  event.used=true;
 }
}
#[test]fn native_bolt_stack_and_owner_not_a_copy(){
 let payload=Compound::from([("id".into(),Tag::String(ITEM.into())),("count".into(),Tag::Int(1)),("components".into(),Tag::compound([("minecraft:damage",Tag::Int(2))]))]);
 let x=nbt(payload.clone(),0x12345678123456781234567812345678,[0.,0.,2.5],[0.,0.],false);
 assert!(matches!(x.get(&"item".into()),Some(Tag::Compound(y))if y==&payload));assert_eq!(x.get(&"pickup".into()),Some(&Tag::Byte(1)));assert_eq!(nbt(payload,1,[0.;3],[0.;2],true).get(&"pickup".into()),Some(&Tag::Byte(2)));
}
