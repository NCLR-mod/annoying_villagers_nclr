//! Source rig attack windows with independently implemented mobile-compatible
//! body poses, actual native trident throws, wall-clipped beam and lightning.
//! One admitted action per owner; no native melee while a scripted window runs.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const BLUE:&str=super::blue_phase::BLUE;
const LOCK:&str="av_blue_combat_lock_v1";
const SWAP:&str="av_blue_swap_v1_";
const SWORD:&str="annoying_villagers_nclr:legendary_sword";
const MAX:usize=16;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Move{
 Basic(u8),Sword(u8),SwordSpecial(u8),SwordUlt(u8),Throw(u8),Dash,Jump,Spin,Field,Thunder,LegendThrow,
}
impl Move{
 fn len(self)->u8{ match self{Self::Basic(n)=>[23,38,32,17,27,44][n as usize],Self::Sword(n)=>[50,44,44,39,41][n as usize],Self::SwordSpecial(n)=>[25,53,46][n as usize],Self::SwordUlt(n)=>[40,45][n as usize],Self::Throw(n)=>[28,43,23,43,40,42,30][n as usize],Self::Dash=>29,Self::Jump=>41,Self::Spin=>14,Self::Field|Self::Thunder=>100,Self::LegendThrow=>47} }
 fn windows(self)->&'static [(u8,u8)]{match self{
  Self::Basic(0)=>&[(5,15)],Self::Basic(1)=>&[(10,13),(14,25)],Self::Basic(2)=>&[(10,20)],Self::Basic(3)=>&[(5,15)],Self::Basic(4)=>&[(15,25)],Self::Basic(5)=>&[(6,8),(8,10),(10,12),(12,14),(14,16),(16,18),(25,35)],
  Self::Sword(0)=>&[(12,20)],Self::Sword(1)=>&[(10,18)],Self::Sword(2)=>&[(9,19)],Self::Sword(3)=>&[(5,15)],Self::Sword(4)=>&[(3,15)],Self::SwordSpecial(0)=>&[(3,16)],Self::SwordSpecial(1)=>&[(2,6),(16,18),(19,25)],Self::SwordSpecial(2)=>&[(10,20)],Self::SwordUlt(0)=>&[(10,20)],Self::SwordUlt(1)=>&[(11,15)],
  Self::Throw(0)=>&[(4,6)],Self::Throw(1)|Self::LegendThrow=>&[(10,13),(14,16)],Self::Throw(2)=>&[(6,10),(10,14)],Self::Throw(3)=>&[(11,24)],Self::Throw(4)=>&[(15,25)],Self::Throw(5)=>&[(7,27)],Self::Throw(6)=>&[(7,9),(9,12)],Self::Dash=>&[(7,20)],Self::Jump=>&[(5,15),(18,25),(28,35)],Self::Spin=>&[],_=>&[]}}
 fn pose(self)->u16{match self{
  Self::Basic(n)=>166+u16::from(n),Self::Sword(n)=>142+u16::from(n),Self::SwordSpecial(0)=>210,Self::SwordSpecial(1)=>211,Self::SwordSpecial(_)=>248,
  Self::SwordUlt(0)=>233,Self::SwordUlt(_)=>249,Self::Throw(n)=>238+u16::from(n),Self::Dash=>218,Self::Jump=>219,Self::Spin=>246,
  Self::Field=>237,Self::Thunder=>245,Self::LegendThrow=>247
 }}
 fn invulnerable(self)->bool{matches!(self,Self::Field|Self::Thunder|Self::SwordUlt(_)|Self::SwordSpecial(0|1))}
 fn ranged(self)->bool{matches!(self,Self::Throw(_)|Self::LegendThrow|Self::Field|Self::Thunder)}
}
#[derive(Clone,Copy)]struct Action{id:u32,uuid:u128,target:u128,start:u64,kind:Move,mask:u8}
#[derive(Default)]struct State{actions:HashMap<u32,Action>,ready:HashMap<u128,u64>,previous:HashMap<u128,Move>,loads:VecDeque<u32>}
#[derive(Default)]pub struct BlueCombat{state:Mutex<State>,spark:Mutex<Option<ParticleKey>>}
fn has(h:&dyn Host,e:EntityRef,tag:&str)->bool{e.tags(h).is_some_and(|s|s.iter().any(|v|v==tag))}
fn valid(h:&dyn ServerHost,e:EntityRef,t:EntityRef)->bool{e.id()!=t.id()&&e.level(h)==t.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,e,t)&&!super::kind_of(h,t).is_some_and(|k|super::null_weapons::is_weapon(&k))}
fn resolve(h:&dyn ServerHost,a:Action)->Option<EntityRef>{h.entity(a.id).filter(|e|e.known_uuid(h)==Some(a.uuid)&&e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(BLUE))}
fn ray_box(a:[f64;3],b:[f64;3],bounds:[[f64;3];2])->bool{let(mut lo,mut hi)=(0.0_f64,1.0_f64);for i in 0..3{let d=b[i]-a[i];let x=bounds[0][i]-0.35;let y=bounds[1][i]+0.35;if d.abs()<1e-8{if a[i]<x||a[i]>y{return false}}else{let p=(x-a[i])/d;let q=(y-a[i])/d;lo=lo.max(p.min(q));hi=hi.min(p.max(q));if lo>hi{return false}}}true}
fn lock(h:&mut dyn ServerHost,e:EntityRef)->bool{let Some(m)=h.mob(e)else{return false};if m.no_ai(h)==Some(true)&&!has(h,e,LOCK){return false}if !has(h,e,LOCK)&&!e.add_tag(h,LOCK){return false}let _=m.set_target(h,None);let _=m.stop(h);if !m.set_no_ai(h,true){let _=e.remove_tag(h,LOCK);return false}true}
fn unlock(h:&mut dyn ServerHost,e:EntityRef){if has(h,e,LOCK){if !matches!(super::blue_phase::form(h,e),1|2|4){if let Some(m)=h.mob(e){let _=m.set_no_ai(h,false);}}let _=e.remove_tag(h,LOCK);}}
pub fn target_priority(kind:&str,retaliate:bool)->u8{
 if retaliate{return 100}if kind.contains("herobrine")||kind=="annoying_villagers_nclr:null"{40}
 else if matches!(kind,"minecraft:player"|"minecraft:villager"|"annoying_villagers_nclr:angry_steve"){20}
 else if kind.contains("villager_knight")||kind.contains("villager_scout")||matches!(kind,"minecraft:pillager"|"minecraft:vindicator"|"minecraft:evoker"|"minecraft:illusioner"){10}else{0}
}
fn select(sword:bool,d:f64,roll:f32,index:u8)->Move{
 if roll<0.15{return if sword{match index%3{0=>Move::SwordUlt(0),1=>Move::SwordUlt(1),_=>Move::Field}}else if index%2==0{Move::Field}else{Move::Thunder}}
 if d>16.{return if sword{Move::LegendThrow}else{Move::Throw(index%7)}}
 if roll<0.30{if sword{return if index%4==3{Move::LegendThrow}else{Move::SwordSpecial(index%4)}}return match index%10{0=>Move::Dash,1=>Move::Jump,2=>Move::Spin,i=>Move::Throw(i-3)}}
 if sword{Move::Sword(index%5)}else{Move::Basic(index%6)}
}
impl BlueCombat{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut s)=self.spark.lock(){*s=Some(r.particle_key("minecraft:electric_spark"));}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==BLUE{if let Ok(mut s)=self.state.lock(){if s.loads.len()<64{s.loads.push_back(e.entity);}}}}
 pub fn defend(&self,e:&LivingIncomingDamageEvent<'_>)->Flow{if e.kind==BLUE&&!matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world")&&self.state.lock().is_ok_and(|s|s.actions.get(&(e.entity as u32)).is_some_and(|a|a.kind.invulnerable())){Flow::Cancel}else{Flow::Continue}}
 pub fn active(&self,h:&dyn Host,e:EntityRef)->bool{self.state.lock().is_ok_and(|s|s.actions.get(&e.id()).is_some_and(|a|e.known_uuid(h)==Some(a.uuid)))}
 fn roll_weapon(&self,h:&mut dyn ServerHost,e:EntityRef){
  if super::blue_phase::form(h,e)!=3{return}let Some(l)=e.level(h)else{return};let Some(now)=l.game_time(h)else{return};let tags=e.tags(h).unwrap_or_default();
  if tags.iter().filter_map(|s|s.strip_prefix(SWAP)?.parse::<i64>().ok()).any(|end|end>now){return}
  if super::blue_phase::roll_weapons(h,e){let next=now+600+l.with_random(h,|r|r.next_int_bound(300).unwrap_or(150)).unwrap_or(150)as i64;let tag=format!("{SWAP}{next}");if e.add_tag(h,&tag){for old in tags.iter().filter(|t|t.starts_with(SWAP)){let _=e.remove_tag(h,old);}}}
 }
 pub fn engage(&self,h:&mut dyn ServerHost,e:EntityRef,t:EntityRef,d:f64,now:u64)->bool{
  if !valid(h,e,t)||matches!(super::blue_phase::form(h,e),1|2|4){return false}
  if self.active(h,e){return true}let (Some(u),Some(tu),Some(l),Some(p),Some(q),Some(m))=(e.uuid(h),t.uuid(h),e.level(h),e.position(h),t.position(h),h.mob(e))else{return false};
  self.roll_weapon(h,e);
  let available=self.state.lock().is_ok_and(|mut s|{s.ready.retain(|_,v|*v>now);s.actions.len()<MAX&&!s.ready.contains_key(&u)});
  let line=l.clip(h,e.eye_position(h).unwrap_or(p),t.eye_position(h).unwrap_or(q),ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss);
  if !available||!line||d>324.{let _=m.set_target(h,None);if d>9.||!line{let _=m.move_to(h,q,1.2);}else{let _=m.stop(h);}return true}
  let sword=super::skills::stack_is(h,e,EquipmentSlot::MainHand,SWORD);let roll=l.with_random(h,|r|r.next_float()).unwrap_or(0.5);let index=l.with_random(h,|r|r.next_int_bound(60).unwrap_or(0)).unwrap_or((now%60)as i32)as u8;
  let mut kind=select(sword,d,roll,index);if d>64.&&matches!(kind,Move::Field|Move::SwordUlt(_)){kind=if sword{Move::LegendThrow}else{Move::Throw(index%7)};}
  if self.state.lock().is_ok_and(|s|s.previous.get(&u)==Some(&kind)){kind=select(sword,d,roll,index.wrapping_add(1));}if d>56.25&&kind==Move::Throw(2){kind=Move::Throw(3);}
  if d>10.24&&!kind.ranged()&&!matches!(kind,Move::Dash|Move::Jump|Move::SwordSpecial(0|1)){let _=m.set_target(h,None);let _=m.move_to(h,q,1.2);return true}
  if !lock(h,e){return false}
  if let Ok(mut s)=self.state.lock(){s.actions.insert(e.id(),Action{id:e.id(),uuid:u,target:tu,start:now,kind,mask:0});s.ready.insert(u,now+u64::from(kind.len())+12);s.previous.insert(u,kind);if s.previous.len()>128{s.previous.retain(|u,_|*u==e.known_uuid(h).unwrap_or(0));}}else{unlock(h,e);return false}
  if kind.invulnerable(){let _=e.play_sound(h,"annoying_villagers_nclr:electrify",0.85,0.9);}
  if let Some(living)=h.living(e){let _=living.swing(h,Hand::Main,true);}
  super::poses::send(h,e,kind.pose());
  true
 }
 fn sparks(&self,h:&mut dyn ServerHost,l:LevelRef,p:[f64;3],r:f64){if let Some(k)=self.spark.lock().ok().and_then(|s|*s){let _=l.send_particles(h,&ParticleOptions::simple(k),None,p,[r,0.3,r],0.07,12);}}
 fn beam(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef){
  let (Some(l),Some(p),Some(q))=(o.level(h),o.eye_position(h),t.eye_position(h))else{return};let d=super::dist2(p,q).sqrt();if d<0.01{return}
  let end=std::array::from_fn(|i|p[i]+(q[i]-p[i])/d*7.5);let Some(hit)=l.clip(h,p,end,ClipBlock::Collider,ClipFluid::None)else{return};let end=hit.location;
  if let Some(k)=self.spark.lock().ok().and_then(|s|*s){let points=(0..17).map(|i|std::array::from_fn(|j|p[j]+(end[j]-p[j])*i as f64/16.)).collect::<Vec<_>>();let _=l.send_particles_at(h,&ParticleOptions::simple(k),None,&points,[0.06;3],0.02,2);}
  let low=std::array::from_fn(|i|p[i].min(end[i])-0.5);let high=std::array::from_fn(|i|p[i].max(end[i])+0.5);
  if let Some(es)=l.entities_in(h,low,high){for a in es.into_iter().take(32){if valid(h,o,a)&&a.bounding_box(h).is_some_and(|b|ray_box(p,end,b)){let _=a.hurt(h,"minecraft:indirect_magic",6.,Some(o),Some(o));super::story::effect(h,a,"annoying_villagers_nclr:electrify",60,1);}}}
 }
 fn ring(&self,h:&mut dyn ServerHost,o:EntityRef,l:LevelRef,p:[f64;3],radius:f64){
  if let Some(k)=self.spark.lock().ok().and_then(|s|*s){let points=(0..24).map(|i|{let a=i as f64*std::f64::consts::TAU/24.;[p[0]+a.cos()*radius,p[1]+0.1,p[2]+a.sin()*radius]}).collect::<Vec<_>>();let _=l.send_particles_at(h,&ParticleOptions::simple(k),None,&points,[0.05;3],0.02,1);}
  let outer=radius+0.5;let inner=radius-0.5;
  if let Some(es)=l.entities_in(h,[p[0]-outer,p[1]-1.,p[2]-outer],[p[0]+outer,p[1]+2.,p[2]+outer]){for t in es.into_iter().take(32){if !valid(h,o,t){continue}let Some(q)=t.position(h)else{continue};let dx=q[0]-p[0];let dz=q[2]-p[2];let d=dx.hypot(dz);if d>=inner&&d<=outer&&l.clip(h,p,q,ClipBlock::Collider,ClipFluid::None).is_some_and(|v|v.miss){if t.hurt(h,"minecraft:mob_attack",2.,Some(o),Some(o))==Some(true){let _=t.set_velocity(h,[dx/d.max(0.1)*0.6,0.15,dz/d.max(0.1)*0.6]);}}}}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64,tridents:&super::blue_tridents::BlueTridents){
  let loads=self.state.lock().map(|mut s|{let n=s.loads.len().min(8);s.loads.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();for id in loads{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(BLUE)){if !self.active(h,e){unlock(h,e);}}}
  let actions=self.state.lock().map(|s|s.actions.clone()).unwrap_or_default();let mut finished=Vec::new();
  for (id,mut a) in actions{
   let Some(o)=resolve(h,a)else{finished.push(id);continue};if matches!(super::blue_phase::form(h,o),1|2|4)||o.is_passenger(h)==Some(true){unlock(h,o);finished.push(id);continue}
   let elapsed=now.saturating_sub(a.start);if elapsed>=u64::from(a.kind.len()){unlock(h,o);finished.push(id);continue}let age=elapsed as u8;
   let target=h.entity_by_uuid(EntityUuid(a.target)).filter(|t|valid(h,o,*t));if target.is_none()&&!a.kind.invulnerable(){unlock(h,o);finished.push(id);continue}
   let Some(l)=o.level(h)else{continue};let Some(p)=o.position(h)else{continue};if let Some(t)=target{if let (Some(m),Some(q))=(h.mob(o),t.position(h)){let _=m.look_at(h,q);}}
   if a.kind.invulnerable()&&age%8==0{self.sparks(h,l,[p[0],p[1]+1.,p[2]],0.8);}
   if let Some(t)=target{
    let shot=match (a.kind,age){(Move::Throw(0),1)=>Some((true,false,0)),(Move::Throw(1),12)|(Move::LegendThrow,8)=>Some((false,true,0)),(Move::Throw(3),9)=>Some((true,true,1)),(Move::Throw(4),14)=>Some((true,false,2)),(Move::Throw(5),3)=>Some((false,true,0)),(Move::Throw(5),5)=>Some((true,false,0)),(Move::Throw(6),4)=>Some((true,true,0)),_=>None};
    if let Some((main,off,mode))=shot{if main{tridents.boss_throw(h,o,t,EquipmentSlot::MainHand,mode);}if off{tridents.boss_throw(h,o,t,EquipmentSlot::OffHand,mode);}}
    if matches!(a.kind,Move::Dash|Move::Jump|Move::SwordSpecial(0|1)|Move::Throw(5|6))&&age==3{if let Some(q)=t.position(h){let dx=q[0]-p[0];let dz=q[2]-p[2];let n=dx.hypot(dz).max(0.01);if n>1.5{let _=o.set_velocity(h,[dx/n*0.65,if matches!(a.kind,Move::Jump|Move::SwordSpecial(1)|Move::Throw(6)){0.45}else{0.1},dz/n*0.65]);}}}
    if a.kind==Move::Throw(2)&&(6..16).contains(&age){if age==6{let _=o.play_sound(h,"annoying_villagers_nclr:electric_shoot",1.,1.);}self.beam(h,o,t);}
    if matches!(a.kind,Move::Basic(4))&&age==16{if let Some(q)=t.position(h).filter(|q|super::dist2(p,*q)<=16.){tridents.strike_at(h,o,q,1.5,5.);}}
    let Some(q)=t.position(h)else{continue};let distance=super::dist2(p,q);for (i,(from,to)) in a.kind.windows().iter().copied().enumerate(){let bit=1<<i;if a.mask&bit!=0||age<from||age>to||distance>if matches!(a.kind,Move::Sword(_)|Move::SwordSpecial(_)|Move::SwordUlt(_)){12.25}else{10.24}{continue}
      if !l.clip(h,o.eye_position(h).unwrap_or(p),t.eye_position(h).unwrap_or(q),ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss){continue}a.mask|=bit;
      let damage=h.living(o).and_then(|living|living.attribute_value(h,"minecraft:attack_damage")).unwrap_or(10.).clamp(1.,24.)as f32;
      if let Some(living)=h.living(o){let _=living.swing(h,if i%2==0{Hand::Main}else{Hand::Off},true);}
      if t.hurt(h,"minecraft:mob_attack",damage,Some(o),Some(o))==Some(true)&&matches!(a.kind,Move::Sword(3)){let _=t.set_velocity(h,[0.,0.65,0.]);}
    }
    if matches!(a.kind,Move::Spin)&&matches!(age,4|5|6|7|8|10){self.sparks(h,l,p,1.2);let _=o.play_sound(h,"minecraft:item.trident.return",0.5,1.1);}
   }
   if a.kind==Move::SwordUlt(0)&&age>=10&&age<=20&&age%2==0{if age==10{super::fracture_fx::emit(h,o,p,2.5);}self.ring(h,o,l,p,1.+f64::from(age-10)/2.);}
   if a.kind==Move::Field&&age==20{tridents.boss_fields(h,o);}
   if a.kind==Move::Thunder&&age==20{tridents.relaunch(h,o,target);}
   if a.kind==Move::Thunder&&age==80{tridents.lightning(h,o,false);}
   if let Ok(mut s)=self.state.lock(){if let Some(x)=s.actions.get_mut(&id){x.mask=a.mask;}}
  }
  if let Ok(mut s)=self.state.lock(){for i in finished{s.actions.remove(&i);}}
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn source_blue_attack_windows(){assert_eq!(Move::Basic(5).windows().len(),7);assert_eq!(Move::Throw(2).len(),23);assert_eq!(Move::Field.len(),100);assert!(Move::Thunder.invulnerable());assert_eq!(Move::Sword(0).windows(),&[(12,20)]);}
 #[test]fn all_blue_dedicated_actions_get_exact_source_pose(){
  for m in (0..6).map(Move::Basic).chain((0..5).map(Move::Sword)).chain((0..3).map(Move::SwordSpecial)).chain((0..2).map(Move::SwordUlt)).chain((0..7).map(Move::Throw)).chain([Move::Dash,Move::Jump,Move::Spin,Move::Field,Move::Thunder,Move::LegendThrow]){
   let spec=super::super::rig_combo::by_code(m.pose()).unwrap();assert_eq!(spec.duration,m.len(),"{m:?}");assert!(super::super::rig_pose::sample(m.pose(),0.).is_some());
  }
 }
 #[test]fn beam_collision(){assert!(ray_box([0.,1.,0.],[7.5,1.,0.],[[2.,0.,-0.2],[3.,2.,0.2]]));assert!(!ray_box([0.,1.,0.],[2.,1.,0.],[[3.,0.,-0.2],[4.,2.,0.2]]));}
}
