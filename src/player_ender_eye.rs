//! Herobrine Ender Eye: the Java main-hand shadow machine gun and offhand
//! three-pillar ability. A short player-owned, dimension-bound cast is
//! paid for with actual inventory durability before any projectiles fire.
use mod_api::*;
use std::{collections::VecDeque,sync::Mutex};
const EYE:&str="annoying_villagers_nclr:herobrine_ender_eye";
const SHOT:&str="annoying_villagers_nclr:obsidian_skill_projectile";
const PILLAR:&str="annoying_villagers_nclr:dark_obsidian_pillar_projectile";
const MARK:&str="av_eye_pillar_v1_";
const CAP:usize=8;
#[derive(Clone,Copy)]struct Marker{id:u32,uuid:u128,at:[f64;3]}
#[derive(Clone,Copy)]enum Mode{Barrage{left:u8},Pillars{markers:[Option<Marker>;3]}}
#[derive(Clone,Copy)]struct Cast{player:u128,level:LevelRef,mode:Mode,due:u64}
#[derive(Default)]struct State{tick:u64,casts:Vec<Cast>,cleanup:VecDeque<u32>}
#[derive(Default)]pub struct Eye{state:Mutex<State>}
fn params(hand:Hand)->(u32,i32,u64){if hand==Hand::Main{(10,1200,1)}else{(5,200,10)}}
fn point(eye:[f64;3],yaw:f32,n:usize)->[f64;3]{if n==0{return [eye[0],eye[1]+2.,eye[2]]}let (s,c)=(f64::from(yaw).to_radians()).sin_cos();let sign=if n==1{-2.}else{2.};[eye[0]+sign*c,eye[1],eye[2]+sign*s]}
fn marker(h:&mut dyn ServerHost,o:EntityRef,level:LevelRef,uuid:u128,n:usize)->Option<Marker>{
 let at=point(o.eye_position(h)?,o.rotation(h)?[0],n);if !level.is_loaded(h,at.map(|x|x.floor()as i32)){return None}
 let dim=level.dimension().id(h)?;let item=super::make_stack(h,PILLAR)?;
 let id=h.summon(&dim,"minecraft:item_display",at,Compound::new())?;let e=h.entity(id)?;
 if !e.add_tag(h,&format!("{MARK}{uuid:032x}_{n}")){let _=e.discard(h);return None;}
 let (Some(d),Some(eid))=(h.display(e),e.uuid(h))else{let _=e.discard(h);return None};
 if d.set_item(h,Some(item)).ok()!=Some(true){let _=e.discard(h);return None}
 let _=d.set_item_context(h,ItemDisplayContext::Fixed);let _=d.set_transformation(h,Transformation{scale:[0.8;3],..Transformation::IDENTITY});
 Some(Marker{id,uuid:eid,at})
}
fn remove(h:&mut dyn ServerHost,m:Marker)->bool{
 let Some(e)=h.entity(m.id).filter(|e|e.known_uuid(h)==Some(m.uuid)&&super::kind_of(h,*e).as_deref()==Some("minecraft:item_display")&&e.tags(h).is_some_and(|s|s.iter().any(|t|t.starts_with(MARK))))else{return false};
 e.discard(h)
}
fn fire(h:&mut dyn ServerHost,o:EntityRef,id:&str,at:[f64;3],to:[f64;3],speed:f64)->bool{
 let d=std::array::from_fn::<_,3,_>(|i|to[i]-at[i]);let len=d.iter().map(|v|v*v).sum::<f64>().sqrt();if len<0.01||!len.is_finite(){return false}
 let (Some(l),Some(level),Some(stack),Ok(ty))=(h.living(o),o.level(h),super::make_stack(h,id),Identifier::parse(id))else{return false};
 // Never teleport through a solid wall, spawn into an unloaded chunk or
 // launch a side-pillar from an obstructed position.
 let Some(eye)=o.eye_position(h)else{return false};if !level.is_loaded(h,at.map(|x|x.floor()as i32))||!level.clip(h,eye,at,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss){return false}
 let Some(p)=h.spawn_projectile_from_rotation(l,&ty,&stack,0.,speed as f32,0.).map(|p|p.entity())else{return false};
 let yaw=(-d[0].atan2(d[2])).to_degrees()as f32;let pitch=(-d[1].atan2(d[0].hypot(d[2]))).to_degrees()as f32;
 if !p.teleport_to(h,at,Some([yaw,pitch]))||!p.set_velocity(h,d.map(|x|x*speed/len)){let _=p.discard(h);return false}true
}
fn pay(h:&mut dyn ServerHost,p:PlayerRef,hand:Hand,n:u32)->bool{
 if p.game_mode(h)==Some(GameMode::Creative){return true}
 let (slot,equip)=if hand==Hand::Off{(40,EquipmentSlot::OffHand)}else{let Some(s)=p.selected_slot(h)else{return false};(s as u32,EquipmentSlot::MainHand)};
 let Some(mut s)=h.living(p.entity()).and_then(|l|l.equipment(h,equip)).filter(|s|s.item().id(h)==EYE)else{return false};
 let dmg=s.damage().saturating_add(n);if dmg>=300{p.set_inventory_slot(h,slot,None).is_ok()}else{s.set_damage(dmg);p.update_inventory_slot(h,slot,s).is_ok()}
}
impl Eye{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.loaded_from_disk&&e.kind=="minecraft:item_display"{if let Ok(mut s)=self.state.lock(){if s.cleanup.len()<128{s.cleanup.push_back(e.entity)}}}}
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h:&mut dyn ServerHost=&mut **h;
  if e.click.stack.item().id(h)!=EYE{return None}
  *e.cancellation_result=InteractionResult::SuccessServer;
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Some(Flow::Cancel)};
  let o=p.entity();let Some(level)=o.level(h)else{return Some(Flow::Cancel)};
  if p.has_item_cooldown(h,EYE)==Some(true)||p.game_mode(h)==Some(GameMode::Spectator)||!self.state.lock().is_ok_and(|s|s.casts.len()<CAP&&!s.casts.iter().any(|c|c.player==p.uuid())){return Some(Flow::Cancel)}
  let hand=e.click.hand;let (cost,cool,delay)=params(hand);let mode=if hand==Hand::Main{Mode::Barrage{left:20}}else{
   let markers=std::array::from_fn(|i|marker(h,o,level,p.uuid(),i));if markers.iter().all(Option::is_none){return Some(Flow::Cancel)}Mode::Pillars{markers}
  };
  if !p.set_item_cooldown(h,EYE,cool)||!pay(h,p,hand,cost){if let Mode::Pillars{markers}=mode{for m in markers.into_iter().flatten(){let _=remove(h,m);}}return Some(Flow::Cancel)}
  if let Ok(mut s)=self.state.lock(){let due=s.tick.saturating_add(delay);s.casts.push(Cast{player:p.uuid(),level,mode,due})}
  if let Some(l)=h.living(o){let _=l.swing(h,hand,true);}
  let _=o.play_sound(h,"annoying_villagers_nclr:obsidian_hit",0.8,1.);Some(Flow::Cancel)
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  let (cleanup,due)=if let Ok(mut s)=self.state.lock(){s.tick=tick;let n=s.cleanup.len().min(16);let clean=s.cleanup.drain(..n).collect::<Vec<_>>();
   let mut due=Vec::new();let mut budget=4;let n=s.casts.len();if n>1{s.casts.rotate_left(1);}
   s.casts.retain(|c|{let cost=match c.mode{Mode::Barrage{..}=>2,Mode::Pillars{..}=>3};if c.due<=tick&&budget>=cost{budget-=cost;due.push(*c);false}else{true}});(clean,due)
  }else{return};
  for id in cleanup{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some("minecraft:item_display")&&e.tags(h).is_some_and(|s|s.iter().any(|t|t.starts_with(MARK)))){let _=e.discard(h);}}
  for mut c in due{
   let owner=h.players().server_players().into_iter().find(|p|p.uuid()==c.player&&p.game_mode(h)!=Some(GameMode::Spectator)).map(|p|p.entity()).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==Some(c.level));
   if let Some(o)=owner{if let (Some(eye),Some(dir))=(o.eye_position(h),o.view_vector(h)){
    let to=std::array::from_fn(|i|eye[i]+dir[i]*16.);
    match c.mode{
     Mode::Barrage{left}=>{let _=o.set_velocity(h,[0.;3]);for i in 0..2{let at=std::array::from_fn(|k|eye[k]+dir[k]*(0.3+0.7*f64::from(i)));let _=fire(h,o,SHOT,at,to,2.5);}
      if left>1{c.mode=Mode::Barrage{left:left-1};c.due=tick+1;if let Ok(mut s)=self.state.lock(){if s.casts.len()<CAP{s.casts.push(c);}}}
     }
     Mode::Pillars{markers}=>{for m in markers.into_iter().flatten(){if remove(h,m){let _=fire(h,o,PILLAR,m.at,to,2.);}}}
    }
    continue
   }}
   if let Mode::Pillars{markers}=c.mode{for m in markers.into_iter().flatten(){let _=remove(h,m);}}
  }
 }
}
#[test]fn source_eye_costs_and_geometry(){assert_eq!(params(Hand::Main),(10,1200,1));assert_eq!(params(Hand::Off),(5,200,10));assert_eq!(point([0.;3],0.,0),[0.,2.,0.]);assert_eq!(point([0.;3],0.,1),[-2.,0.,0.]);assert_eq!(point([0.;3],0.,2),[2.,0.,0.]);}
