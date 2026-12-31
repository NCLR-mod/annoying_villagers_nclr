//! Source BlackFireEntity modes: real short-lived owned flame entity.
//! The normal use is the source 0.55 speed projectile; sneaking selects
//! the existing source's sword-follow mode as a mobile control adaptation.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const KIND:&str="annoying_villagers_nclr:black_fire";
const ITEM:&str="annoying_villagers_nclr:black_fire_sword";
const TAG:&str="av_black_fire_v1_";
const MAX:usize=16;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Mode{Projectile,Follow}
impl Mode{fn spec(self)->(f64,f32,u64){match self{Self::Projectile=>(0.55,6.,5),Self::Follow=>(0.,2.,10)}}}
#[derive(Clone,Copy,Debug,PartialEq)]struct Saved{owner:u128,start:i64,mode:Mode,dir:[i16;3]}
impl Saved{
 fn tag(self)->String{format!("{TAG}{:032x}_{}_{}_{}_{}_{}",self.owner,self.start,if self.mode==Mode::Follow{1}else{0},self.dir[0],self.dir[1],self.dir[2])}
 fn parse(s:&str)->Option<Self>{let mut it=s.strip_prefix(TAG)?.split('_');let u=it.next()?;if u.len()!=32{return None}let owner=u128::from_str_radix(u,16).ok()?;let start=it.next()?.parse::<i64>().ok()?;let mode=match it.next()?{"0"=>Mode::Projectile,"1"=>Mode::Follow,_=>return None};
  let dir=[it.next()?.parse::<i16>().ok()?,it.next()?.parse::<i16>().ok()?,it.next()?.parse::<i16>().ok()?];
  let len=dir.iter().map(|&v|(f64::from(v)/10000.).powi(2)).sum::<f64>();(owner!=0&&start>=0&&it.next().is_none()&&(0.98..=1.02).contains(&len)).then_some(Self{owner,start,mode,dir})
 }
 fn direction(self)->[f64;3]{self.dir.map(|v|f64::from(v)/10000.)}
}
#[derive(Default)]pub struct BlackFire{active:Mutex<HashMap<u32,u128>>,loaded:Mutex<VecDeque<u32>>,particles:Mutex<Vec<ParticleKey>>}
fn holding(h:&dyn Host,e:EntityRef)->bool{super::skills::stack_is(h,e,EquipmentSlot::MainHand,ITEM)}
fn quantize_direction(dir:[f64;3])->Option<[i16;3]>{
 let len=dir[0].hypot(dir[1]).hypot(dir[2]);
 if !len.is_finite()||len<0.000001{return None}
 Some(dir.map(|v|(10000.*v/len).round().clamp(-10000.,10000.) as i16))
}
fn sword_pos(h:&dyn Host,e:EntityRef)->Option<[f64;3]>{let p=e.eye_position(h)?;let v=e.view_vector(h)?;Some([p[0]+0.85*v[0],p[1]+0.85*v[1]-0.55,p[2]+0.85*v[2]])}
fn info(h:&dyn Host,e:EntityRef)->Option<Saved>{e.tags(h)?.iter().find_map(|t|Saved::parse(t))}
fn configure(h:&mut dyn ServerHost,e:EntityRef)->bool{let Some(m)=h.mob(e)else{return false};let ok=m.set_no_ai(h,true)&&e.set_no_gravity(h,true)&&e.set_no_physics(h,true)&&e.set_invulnerable(h,true);let _=m.set_can_pick_up_loot(h,false);let _=e.set_silent(h,true);ok}
impl BlackFire{
 // The same live, tagged native entity serves player use and the NPC rig
 // hook. No player cooldown is written by an NPC; its combo scheduler owns
 // the ultimate gate. Register only successfully configured entity UUIDs.
 fn spawn(&self,h:&mut dyn ServerHost,level:LevelRef,at:[f64;3],saved:Saved)->Option<EntityRef>{
  if at.iter().any(|v|!v.is_finite())||Saved::parse(&saved.tag()).is_none()||!level.is_loaded(h,at.map(|x|x.floor()as i32))||!self.active.lock().is_ok_and(|a|a.len()<MAX){return None}
  let body=level.spawn_mob(h,KIND,at,SpawnReason::MobSummoned)?;
  if !configure(h,body)||!body.add_tag(h,&saved.tag()){let _=body.discard(h);return None}
  let Some(uuid)=body.uuid(h)else{let _=body.discard(h);return None};
  if !self.active.lock().is_ok_and(|mut a|{if a.len()>=MAX{false}else{a.insert(body.id(),uuid);true}}){let _=body.discard(h);return None}
  Some(body)
 }
 pub fn npc_ready(&self,h:&dyn Host,o:EntityRef)->bool{
  holding(h,o)&&o.is_alive(h)==Some(true)&&self.active.lock().is_ok_and(|a|a.len()<MAX)
 }
 pub fn npc_projectile(&self,h:&mut dyn ServerHost,o:EntityRef,at:[f64;3])->bool{
  if !self.npc_ready(h,o){return false}
  let (Some(owner),Some(level),Some(dir))=(o.uuid(h),o.level(h),o.view_vector(h))else{return false};
  let Some(now)=level.game_time(h)else{return false};
  let Some(dir)=quantize_direction(dir)else{return false};
  if self.spawn(h,level,at,Saved{owner,start:now,mode:Mode::Projectile,dir}).is_none(){return false}
  let _=level.play_sound(h,"annoying_villagers_nclr:black_fire",at,SoundSource::Hostile,1.,1.);
  true
 }
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut keys)=self.particles.lock(){*keys=["minecraft:smoke","minecraft:large_smoke","minecraft:soul_fire_flame"].into_iter().map(|k|r.particle_key(k)).collect();}}
 pub fn reset(&self){if let Ok(mut a)=self.active.lock(){a.clear()}if let Ok(mut q)=self.loaded.lock(){q.clear()}}
 pub fn join(&self,_:&mut dyn ServerHost,e:&EntityJoinLevelEvent<'_>){
  if e.kind==KIND{if let Ok(mut q)=self.loaded.lock(){if q.len()<64{q.push_back(e.entity)}}}
 }
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h:&mut dyn ServerHost=&mut **h;if e.click.stack.item().id(h)!=ITEM{return None}
  *e.cancellation_result=InteractionResult::SuccessServer;
  if e.click.hand!=Hand::Main{return Some(Flow::Cancel)}
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Some(Flow::Cancel)};
  let o=p.entity();if !holding(h,o)||p.game_mode(h)==Some(GameMode::Spectator)||p.has_item_cooldown(h,ITEM)==Some(true)||!self.active.lock().is_ok_and(|a|a.len()<MAX){return Some(Flow::Cancel)}
  let (Some(level),Some(at),Some(dir),Some(l))=(o.level(h),sword_pos(h,o),o.view_vector(h),h.living(o))else{return Some(Flow::Cancel)};
  let Some(now)=level.game_time(h)else{return Some(Flow::Cancel)};
  let mode=if o.is_shift_key_down(h)==Some(true){Mode::Follow}else{Mode::Projectile};
  let saved=Saved{owner:p.uuid(),start:now,mode,dir:dir.map(|x|(x*10000.).round().clamp(-10000.,10000.)as i16)};
  let Some(body)=self.spawn(h,level,at,saved)else{return Some(Flow::Cancel)};
  if !p.set_item_cooldown(h,ITEM,300){let _=body.discard(h);if let Ok(mut a)=self.active.lock(){a.remove(&body.id());}return Some(Flow::Cancel)}
  let _=l.swing(h,Hand::Main,true);let _=level.play_sound(h,"annoying_villagers_nclr:black_fire",at,SoundSource::Players,1.,1.);
  Some(Flow::Cancel)
 }
 pub fn tick(&self,h:&mut dyn ServerHost){
  let queue=self.loaded.lock().map(|mut q|{let n=q.len().min(8);q.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();
  for id in queue{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(KIND)){let Some(uuid)=e.uuid(h)else{continue};
   if self.active.lock().is_ok_and(|a|a.get(&id)==Some(&uuid)){continue}
   if info(h,e).is_none()||!configure(h,e)||!self.active.lock().is_ok_and(|mut a|{if a.len()>=MAX{false}else{a.insert(id,uuid);true}}){let _=e.discard(h);}
  }}
  let entries=self.active.lock().map(|m|m.clone()).unwrap_or_default();let keys=self.particles.lock().map(|m|m.clone()).unwrap_or_default();let mut budget=32;
  for (id,uuid) in entries{
   let body=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&super::kind_of(h,*e).as_deref()==Some(KIND));
   let progress=body.and_then(|e|{let s=info(h,e)?;let l=e.level(h)?;let now=l.game_time(h)?;let age=now.saturating_sub(s.start);if age<0||age>40{return None}if age==0{return Some(())}
    let o=h.entity_by_uuid(EntityUuid(s.owner)).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==Some(l))?;
    if s.mode==Mode::Follow&&!holding(h,o){return None}
    let (speed,damage,interval)=s.mode.spec();let at=e.position(h)?;let next=if s.mode==Mode::Follow{sword_pos(h,o)?}else{let d=s.direction();std::array::from_fn(|i|at[i]+d[i]*speed)};
    if !l.is_loaded(h,next.map(|v|v.floor()as i32))||s.mode==Mode::Projectile&&!l.clip(h,at,next,ClipBlock::Collider,ClipFluid::None).is_some_and(|p|p.miss){return None}
    let _=e.teleport_to(h,next,None);let _=e.set_velocity(h,[0.;3]);
    if age%2==0{for (i,k) in keys.iter().enumerate(){let _=l.send_particles(h,&ParticleOptions::simple(*k),None,next,[0.42,0.35,0.42],0.025,if i==0{6}else{3});}}
    if (age==1||age>0&&age as u64%interval==0)&&budget>0{let lo=[next[0]-1.,next[1]-0.25,next[2]-1.];let hi=[next[0]+1.,next[1]+1.75,next[2]+1.];
     if let Some(es)=l.entities_in(h,lo,hi){for t in es.into_iter().take(16){if budget==0{break}if t.id()==o.id()||!super::skills::safe_target(h,t)||super::friends(h,o,t){continue}
      let Some(q)=t.position(h)else{continue};if !l.clip(h,next,[q[0],q[1]+0.5,q[2]],ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss){continue}
      budget-=1;if t.hurt(h,"minecraft:indirect_magic",damage,Some(e),Some(o))==Some(true){if t.fire_ticks(h).unwrap_or(0)<80{let _=t.set_remaining_fire_ticks(h,80);}
       let dx=q[0]-next[0];let dz=q[2]-next[2];let len=dx.hypot(dz).max(0.001);let _=t.push(h,[dx*0.65/len,0.25,dz*0.65/len]);}
     }}
    }if age>=40{None}else{Some(())}
   });
   if progress.is_none(){if let Some(e)=body{let _=e.discard(h);}if let Ok(mut a)=self.active.lock(){a.remove(&id);}}
  }
 }
}
#[test]fn source_fire_modes_and_saved_owner(){assert_eq!(Mode::Projectile.spec(),(0.55,6.,5));assert_eq!(Mode::Follow.spec(),(0.,2.,10));let s=Saved{owner:42,start:500,mode:Mode::Projectile,dir:[10000,0,0]};assert_eq!(Saved::parse(&s.tag()),Some(s));assert!(Saved::parse(&Saved{dir:[0;3],..s}.tag()).is_none());}

#[test]fn npc_fire_direction_and_real_saved_entity_tag(){
 for dir in [[1.,0.,0.],[3.,4.,0.],[-0.5,0.2,-0.1]]{
  let saved=Saved{owner:73,start:99,mode:Mode::Projectile,dir:quantize_direction(dir).unwrap()};
  assert_eq!(Saved::parse(&saved.tag()),Some(saved));
  let v=saved.direction();assert!(v[0]*dir[0]+v[1]*dir[1]+v[2]*dir[2]>0.);
 }
 assert!(quantize_direction([0.;3]).is_none());assert!(quantize_direction([f64::NAN,1.,0.]).is_none());
}
