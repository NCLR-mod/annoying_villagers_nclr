//! The actual wide Ender Glaive slice: source 36 ticks, 1.60 speed,
//! downward 24 degrees, oriented blade volume and one-hit UUID guard.
//! Landing cuts produce an actual line of End Fire in air; this mobile
//! adaptation deliberately never destroys pre-existing terrain.
use mod_api::*;
use std::{collections::{HashMap,HashSet,VecDeque},sync::Mutex};
pub const KIND:&str="annoying_villagers_nclr:vacuum_slice";
const MAX:usize=8;
const HALF:f64=4.25;
const THICK:f64=0.55;
const CUT:f64=4.5;
type V=[f64;3];
fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn mul(a:V,b:f64)->V{a.map(|v|v*b)}
fn dot(a:V,b:V)->f64{(0..3).map(|i|a[i]*b[i]).sum()}
fn norm(a:V)->Option<V>{let n=dot(a,a).sqrt();(n>0.001&&n.is_finite()).then(||mul(a,1./n))}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn horizontal(v:V)->V{norm([v[0],0.,v[2]]).unwrap_or([0.,0.,1.])}
fn velocity(dir:V)->V{let f=horizontal(dir);let a=24f64.to_radians();[f[0]*a.cos()*1.6,-a.sin()*1.6,f[2]*a.cos()*1.6]}
fn inside(rel:V,f:V,r:V,n:V,hw:f64,hh:f64)->bool{let d=dot(rel,f);d>=-HALF-hw&&d<=1.6+HALF+hw&&dot(rel,r).abs()<=HALF+hw&&dot(rel,n).abs()<=THICK+hh}
#[derive(Clone)]struct Slice{uuid:u128,owner:u128,level:LevelRef,age:u8,v:V,sharp:f32,fire:i32,knock:f64,hit:HashSet<u128>}
#[derive(Default)]struct State{items:HashMap<u32,Slice>,cleanup:VecDeque<u32>}
#[derive(Default)]pub struct Vacuum{state:Mutex<State>,keys:Mutex<Vec<ParticleKey>>}
impl Vacuum{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut k)=self.keys.lock(){*k=["minecraft:campfire_cosy_smoke","minecraft:electric_spark","minecraft:portal"].into_iter().map(|id|r.particle_key(id)).collect();}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==KIND{if let Ok(mut s)=self.state.lock(){if s.cleanup.len()<64{s.cleanup.push_back(e.entity);}}}}
 pub fn shoot(&self,h:&mut dyn ServerHost,o:EntityRef,target:Option<EntityRef>)->bool{
  if !self.state.lock().is_ok_and(|s|s.items.len()<MAX){return false}
  let (Some(l),Some(pos),Some(uid))=(o.level(h),o.position(h),o.uuid(h))else{return false};
  let start=o.bounding_box(h).map(|bb|std::array::from_fn(|i|(bb[0][i]+bb[1][i])*0.5)).unwrap_or([pos[0],pos[1]+0.9,pos[2]]);
  let dir=target.and_then(|t|t.position(h)).map(|p|sub(p,pos)).or_else(||o.view_vector(h)).unwrap_or([0.,0.,1.]);let v=velocity(dir);
  let Some(e)=l.spawn_mob(h,KIND,start,SpawnReason::MobSummoned)else{return false};let Some(uuid)=e.uuid(h)else{let _=e.discard(h);return false};
  if !h.mob(e).is_some_and(|m|m.set_no_ai(h,true))||!e.set_no_gravity(h,true)||!e.set_no_physics(h,true)||!e.set_invulnerable(h,true){let _=e.discard(h);return false}
  let _=e.set_silent(h,true);let yaw=(-v[0].atan2(v[2])).to_degrees()as f32;let pitch=(-v[1].atan2(v[0].hypot(v[2]))).to_degrees()as f32;let _=e.set_rotation(h,yaw,pitch);let _=e.set_velocity(h,[0.;3]);
  let ench=h.living(o).and_then(|l|l.equipment(h,EquipmentSlot::MainHand)).map(|s|s.enchantments()).unwrap_or_default();let get=|name:&str|ench.iter().find(|(k,_)|k==name).map(|(_,n)|(*n).min(10)).unwrap_or(0);let sharp=get("minecraft:sharpness");let fire=get("minecraft:fire_aspect");
  let s=Slice{uuid,owner:uid,level:l,age:0,v,sharp:if sharp>0{0.5+sharp as f32*0.5}else{0.},fire:if fire>0{fire as i32*80}else if get("minecraft:flame")>0{100}else{0},knock:get("minecraft:knockback")as f64*0.5,hit:HashSet::new()};
  if let Ok(mut state)=self.state.lock(){state.items.insert(e.id(),s);true}else{let _=e.discard(h);false}
 }
 fn harm(h:&mut dyn ServerHost,s:&mut Slice,e:EntityRef,o:EntityRef,t:EntityRef,multi:f32,stun:&super::rig_stun::Stuns)->bool{
  if s.hit.len()>=64||t.id()==o.id()||!super::skills::safe_target(h,t)||super::friends(h,o,t){return false}let Some(uid)=t.uuid(h)else{return false};if s.hit.contains(&uid){return false}
  if t.hurt(h,"minecraft:indirect_magic",(10.+s.sharp)*multi,Some(e),Some(o))!=Some(true){return false}s.hit.insert(uid);
  if s.fire>0{let fire=s.fire.max(t.fire_ticks(h).unwrap_or(0));let _=t.set_remaining_fire_ticks(h,fire);}if s.knock>0.{let dir=horizontal(s.v);let _=t.push(h,[dir[0]*s.knock,0.15,dir[2]*s.knock]);}
  stun.react(h,t);true
 }
 fn ground(&self,h:&mut dyn ServerHost,s:&mut Slice,e:EntityRef,o:EntityRef,at:V,r:V,stun:&super::rig_stun::Stuns,budget:&mut u8){
  let l=s.level;let center=l.clip(h,add(at,[0.,2.5,0.]),sub(at,[0.,8.,0.]),ClipBlock::Collider,ClipFluid::None).filter(|x|!x.miss).map(|x|add(x.location,[0.,0.01,0.])).unwrap_or(at);
  let keys=self.keys.lock().map(|k|k.clone()).unwrap_or_default();let mut visited=HashSet::new();
  for i in 0..=12{let offset=-CUT+2.*CUT*f64::from(i)/12.;let p=add(center,mul(r,offset));
   let Some(hit)=l.clip(h,add(p,[0.,2.5,0.]),sub(p,[0.,8.,0.]),ClipBlock::Collider,ClipFluid::None).filter(|h|!h.miss)else{continue};
   let above=[hit.block[0],hit.block[1]+1,hit.block[2]];if visited.insert(above)&&l.with_random(h,|r|r.next_float()<0.5).unwrap_or(false){let _=super::end_fire::place(h,l,above);}
   if i%3==0{if let Some(k)=keys.first(){let _=l.send_particles(h,&ParticleOptions::simple(*k),None,hit.location,[0.15,0.03,0.15],0.01,3);}}
  }
  let forward=horizontal(s.v);
  if let Some(es)=l.entities_in(h,[center[0]-6.,center[1]-1.,center[2]-6.],[center[0]+6.,center[1]+3.,center[2]+6.]){for t in es.into_iter().take(24){if *budget==0{break}
   let Some(bb)=t.bounding_box(h)else{continue};let p=std::array::from_fn(|i|(bb[0][i]+bb[1][i])*0.5);let rel=sub(p,center);let hw=(bb[1][0]-bb[0][0])*0.5;
   if dot(rel,r).abs()<=CUT+hw&&dot(rel,forward).abs()<=1.5+hw&&rel[1]>-1.&&rel[1]<3.&&l.clip(h,add(center,[0.,0.2,0.]),p,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss)&&Self::harm(h,s,e,o,t,0.75,stun){*budget-=1}
  }}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,stun:&super::rig_stun::Stuns){
  let (items,cleanup)=if let Ok(mut s)=self.state.lock(){let n=s.cleanup.len().min(8);(std::mem::take(&mut s.items),s.cleanup.drain(..n).collect::<Vec<_>>())}else{return};
  for id in cleanup{if !items.contains_key(&id){if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(KIND)){let _=e.discard(h);}}}
  let mut next=HashMap::new();let mut budget=32;
  for (id,mut s)in items{
   let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(s.uuid)&&e.level(h)==Some(s.level))else{continue};
   let Some(o)=h.entity_by_uuid(EntityUuid(s.owner)).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==Some(s.level))else{let _=e.discard(h);continue};
   let Some(start)=e.position(h)else{let _=e.discard(h);continue};s.age=s.age.saturating_add(1);let end=add(start,s.v);if s.age>36||!s.level.is_loaded(h,end.map(|v|v.floor()as i32)){let _=e.discard(h);continue}
   let Some(f)=norm(s.v)else{let _=e.discard(h);continue};let flat=horizontal(f);let r=[-flat[2],0.,flat[0]];let n=norm(cross(r,f)).unwrap_or([0.,1.,0.]);
   let a=add(start,mul(f,HALF));let b=add(end,mul(f,HALF));let mut impact=None::<(f64,V)>;
   for i in 0..=12{let offset=-HALF+2.*HALF*f64::from(i)/12.;let side=mul(r,offset);let x=add(a,side);let y=add(b,side);if !s.level.is_loaded(h,y.map(|v|v.floor()as i32)){continue}
    if let Some(hit)=s.level.clip(h,x,y,ClipBlock::Collider,ClipFluid::None).filter(|v|!v.miss){let dist=super::dist2(x,hit.location);if impact.is_none_or(|(d,_)|dist<d){impact=Some((dist,sub(hit.location,side)));}}
   }
   if let Some((_,p))=impact{self.ground(h,&mut s,e,o,p,r,stun,&mut budget);let _=e.discard(h);continue}
   if budget>0{if let Some(es)=s.level.entities_in(h,start.map(|v|v-7.),end.map(|v|v+7.)){for t in es.into_iter().take(32){if budget==0{break}let Some(bb)=t.bounding_box(h)else{continue};let p=std::array::from_fn(|i|(bb[0][i]+bb[1][i])*0.5);
    if inside(sub(p,start),f,r,n,(bb[1][0]-bb[0][0])*0.5,(bb[1][1]-bb[0][1])*0.5)&&s.level.clip(h,start,p,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss)&&Self::harm(h,&mut s,e,o,t,1.,stun){budget-=1}
   }}}
   let _=e.teleport_to(h,end,None);let _=e.set_velocity(h,[0.;3]);next.insert(id,s);
  }
  if let Ok(mut state)=self.state.lock(){state.items.extend(next);}
 }
}
#[test]fn source_slice_geometry(){let v=velocity([0.,1.,1.]);assert!((dot(v,v).sqrt()-1.6).abs()<1e-8);assert!(v[1]<0.);let f=norm(v).unwrap();let r=[-1.,0.,0.];let n=norm(cross(r,f)).unwrap();assert!(inside([4.,0.,0.],f,r,n,0.3,0.9));assert!(!inside([6.,0.,0.],f,r,n,0.3,0.9));}
