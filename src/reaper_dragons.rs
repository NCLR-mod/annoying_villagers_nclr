//! Reaper's three role-bound dragons use one 3.0.7 entity ID and real HP.
//! NCLR 0.2 has no dragon-living template or vanilla EndCrystal spawn; use a
//! controlled living body plus an attackable custom crystal passenger. No
//! block-destroying meteor explosions, no forced chunks, no decorative HP.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const REAPER:&str="annoying_villagers_nclr:reaper_herobrine";
pub const DRAGON:&str="annoying_villagers_nclr:herobrine_dragon";
pub const CRYSTAL:&str="annoying_villagers_nclr:reaper_dragon_crystal";
pub(crate) const METEOR:&str="annoying_villagers_nclr:dragon_meteorite_projectile";
const MEMBER:&str="av_reaper_dragon_owner_v1_";
const CLAIM:&str="av_reaper_dragon_slot_v1_";
const CROWN:&str="av_reaper_crystal_dragon_v1_";
const DELAY:&str="av_reaper_dragon_cooldown_v1_";
const INIT:&str="av_reaper_thunder_initial_v1";
const MAX_OWNERS:usize=6;
const ROLES:[&str;3]=["雷龙","陨石龙","治疗龙"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Link{id:u32,uuid:u128}
fn link(h:&mut dyn ServerHost,e:EntityRef)->Option<Link>{Some(Link{id:e.id(),uuid:e.uuid(h)?})}
fn resolve(h:&dyn ServerHost,l:Link)->Option<EntityRef>{h.entity(l.id).filter(|e|e.known_uuid(h)==Some(l.uuid))}
fn uuid(s:&str)->Option<u128>{(s.len()==32).then_some(())?;let v=u128::from_str_radix(s,16).ok()?;(v!=0).then_some(v)}
fn parse(s:&str,prefix:&str)->Option<(usize,u128)>{let (r,u)=s.strip_prefix(prefix)?.split_once('_')?;let r=r.parse::<usize>().ok()?;(r<3).then_some((r,uuid(u)?))}
fn claims(h:&dyn Host,e:EntityRef)->[Option<u128>;3]{let mut r=[None;3];for (i,u) in e.tags(h).unwrap_or_default().iter().filter_map(|t|parse(t,CLAIM)){r[i]=Some(u);}r}
fn member(h:&dyn Host,e:EntityRef)->Option<(usize,u128)>{e.tags(h)?.iter().find_map(|t|parse(t,MEMBER))}
fn tagged(h:&mut dyn ServerHost,e:EntityRef,prefix:&str,value:Option<String>,role:Option<usize>)->bool{
    let Some(tags)=e.tags(h)else{return false;};if let Some(v)=value.as_ref(){if !tags.contains(v)&&!e.add_tag(h,v){return false;}}
    let mut ok=true;for t in tags.iter().filter(|s|s.starts_with(prefix)&&value.as_ref()!=Some(*s)&&role.is_none_or(|r|parse(s,prefix).is_some_and(|(i,_)|i==r))){ok&=e.remove_tag(h,t);}ok
}
fn set_claim(h:&mut dyn ServerHost,e:EntityRef,r:usize,u:Option<u128>)->bool{tagged(h,e,CLAIM,u.map(|u|format!("{CLAIM}{r}_{u:032x}")),Some(r))}
fn ready(h:&dyn Host,e:EntityRef)->i64{e.tags(h).unwrap_or_default().iter().filter_map(|s|s.strip_prefix(DELAY)?.parse().ok()).max().unwrap_or(0)}
fn cooldown(form:u8,now:i64,id:u128)->i64{let (a,b)=if form==2{(2400,2400)}else{(4800,2400)};now+a+((now as u64^id as u64)%b)as i64}
fn candidate(form:u8,low:bool,init:bool,slots:[Option<u128>;3])->Option<usize>{
    if !init&&slots[0].is_none(){return Some(0);}
    if form==2{return slots.iter().position(Option::is_none);}
    let r=usize::from(low);slots[r].is_none().then_some(r)
}
fn valid(h:&dyn ServerHost,owner:EntityRef,target:EntityRef)->bool{owner.level(h)==target.level(h)&&super::skills::safe_target(h,target)&&!super::friends(h,owner,target)&&!super::kind_of(h,target).is_some_and(|k|super::null_weapons::is_weapon(&k))&&owner.position(h).zip(target.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=56.*56.)}
fn scythe_bonus(h:&dyn ServerHost,owner:EntityRef)->f32{
    h.living(owner).and_then(|l|l.equipment(h,EquipmentSlot::MainHand)).filter(|s|s.item().id(h)=="annoying_villagers_nclr:ender_slayer_scythe").and_then(|s|s.enchantments().iter().find(|(id,_)|id=="minecraft:sharpness").map(|(_,n)|*n)).filter(|n|*n>0).map(|n|0.5+0.5*n.min(10)as f32).unwrap_or(0.)
}
pub(crate) fn clear(h:&dyn ServerHost,l:LevelRef,p:[f64;3])->bool{
    l.is_loaded(h,p.map(|v|v.floor()as i32))&&l.has_collisions(h,[p[0]-1.375,p[1],p[2]-1.375,p[0]+1.375,p[1]+2.75,p[2]+1.375])==Some(false)
}
pub(crate) fn spawn_pos(h:&dyn ServerHost,e:EntityRef)->Option<[f64;3]>{let (l,p)=(e.level(h)?,e.position(h)?);for y in [2.,5.,8.,12.]{for (x,z) in [(3.0,0.),(-3.,0.),(0.,3.),(0.,-3.),(0.,0.)]{let q=[p[0]+x,p[1]+y,p[2]+z];if clear(h,l,q){return Some(q);}}}None}
pub(crate) fn fly(h:&mut dyn ServerHost,e:EntityRef,l:LevelRef,p:[f64;3],speed:f64){
    if !clear(h,l,p){return;}let Some(a)=e.position(h)else{return;};let d:[f64;3]=std::array::from_fn(|i|p[i]-a[i]);let n=d.iter().map(|v|v*v).sum::<f64>().sqrt();if !n.is_finite()||n<0.04{return;}
    let next=d.map(|v|v*(speed/n).min(1.));let q=std::array::from_fn(|i|a[i]+next[i]);if !clear(h,l,q){return;}
    let _=super::compat_fly_step(h,e,next);let _=e.set_velocity(h,[0.;3]);let yaw=(-d[0].atan2(d[2])).to_degrees()as f32;let pitch=(-d[1].atan2(d[0].hypot(d[2]))).to_degrees()as f32;let _=e.set_rotation(h,yaw,pitch.clamp(-45.,45.));
}
pub(crate) fn orbit(at:[f64;3],r:usize,n:i64,u:u128)->[f64;3]{let a=(n.rem_euclid(4000)as f64)*0.025+r as f64*std::f64::consts::TAU/3.+(u%628)as f64*0.01;[at[0]+a.cos()*10.,at[1]+12.+(a*1.7).sin()*2.,at[2]+a.sin()*10.]}
// Original DragonOrbitLeaderGoal: independent, changing ring, not a fixed
// circle around the rider. Five-tick NCLR scheduler advances at most five
// source steps; no catch-up loop after a gap, teleport or reload.
const ORBIT_MIN:f64=20.;
const ORBIT_MAX:f64=50.;
const ORBIT_CATCH:f64=180.;
#[derive(Clone,Copy,Debug)]
struct OrbitState{
 dragon:u128,leader:u128,last:i64,rng:u64,angle:f64,sign:f64,
 radius:f64,radius_to:f64,omega:f64,omega_to:f64,height:f64,height_to:f64,
 amp:f64,wave_speed:f64,wave:f64,jitter:f64,jitter_to:f64,ttl:u16,
}
impl OrbitState{
 fn random(&mut self)->f64{
  let mut n=self.rng;n^=n<<13;n^=n>>7;n^=n<<17;self.rng=n;
  (n>>11) as f64/(1u64<<53) as f64
 }
 fn range(&mut self,a:f64,b:f64)->f64{a+(b-a)*self.random()}
 fn new(dragon:u128,leader:u128,now:i64)->Self{
  let rng=((dragon as u64)^(dragon>>64)as u64^leader as u64^(leader>>64)as u64^now as u64)|1;
  let mut p=Self{dragon,leader,last:now,rng,angle:0.,sign:1.,radius:20.,radius_to:20.,omega:0.045,omega_to:0.045,height:14.,height_to:14.,amp:2.,wave_speed:0.018,wave:0.,jitter:0.,jitter_to:0.,ttl:80};
  p.angle=p.range(0.,std::f64::consts::TAU);p.sign=if p.random()<0.5{-1.}else{1.};
  p.radius=p.range(ORBIT_MIN,ORBIT_MAX);p.radius_to=p.radius;
  p.omega=p.range(0.045,0.11);p.omega_to=p.omega;
  p.height=14.+p.range(0.,14.).floor();p.height_to=p.height;
  p.amp=p.range(2.,7.);p.wave_speed=p.range(0.018,0.045);
  p.wave=p.range(0.,std::f64::consts::TAU);
  p.ttl=80+p.range(0.,140.).floor() as u16;
  p.jitter=p.range(-6.,6.);p.jitter_to=p.jitter;p
 }
 fn reroll(&mut self){
  if self.random()<0.30{self.sign=-self.sign}
  self.radius_to=self.range(20.,50.);self.omega_to=self.range(0.04,0.13);
  self.height_to=14.+self.range(0.,18.).floor();
  self.amp=self.range(2.,8.);self.wave_speed=self.range(0.016,0.05);
  if self.random()<0.35{self.angle=self.range(0.,std::f64::consts::TAU)}
  self.ttl=70+self.range(0.,160.).floor()as u16;
  self.jitter_to=self.range(-10.,10.);
 }
 fn advance(&mut self,now:i64){
  let n=now.saturating_sub(self.last).clamp(0,5);
  for _ in 0..n{
   self.angle=(self.angle+self.sign*self.omega).rem_euclid(std::f64::consts::TAU);
   self.wave=(self.wave+self.wave_speed).rem_euclid(std::f64::consts::TAU);
   self.ttl=self.ttl.saturating_sub(1);
   if self.ttl==0||self.random()<1./220.{self.reroll()}
   self.radius+=0.08*(self.radius_to-self.radius);
   self.omega+=0.08*(self.omega_to-self.omega);
   self.height+=0.08*(self.height_to-self.height);
   self.jitter+=0.05*(self.jitter_to-self.jitter);
  }
  self.last=now;
 }
 fn goal(&self,at:[f64;3],dp:[f64;3])->Option<([f64;3],bool)>{
  if !at.into_iter().chain(dp).all(f64::is_finite){return None}
  let off:[f64;3]=std::array::from_fn(|i|dp[i]-at[i]);
  let distance=(off[0]*off[0]+off[1]*off[1]+off[2]*off[2]).sqrt();
  let y=at[1]+self.height+self.wave.sin()*self.amp+self.jitter;
  if distance>=ORBIT_CATCH{return Some(([at[0],y+6.,at[2]],true))}
  let (x,z)=if distance<ORBIT_MIN*0.80||distance>ORBIT_MAX*1.35{
   let outward=if distance>1e-4{[off[0]/distance,off[2]/distance]}else{[1.,0.]};
   (at[0]+outward[0]*self.radius_to,at[2]+outward[1]*self.radius_to)
  }else{(at[0]+self.angle.cos()*self.radius,at[2]+self.angle.sin()*self.radius)};
  Some(([x,y,z],false))
 }
}
fn advance_orbit(old:&mut Option<OrbitState>,dragon:u128,leader:u128,now:i64)->OrbitState{
 let mut state=old.filter(|p|p.dragon==dragon&&p.leader==leader&&now>=p.last&&now.saturating_sub(p.last)<=10)
  .unwrap_or_else(||OrbitState::new(dragon,leader,now));
 state.advance(now);*old=Some(state);state
}
// Source uses native dimension type and noCollision. A bounded, loaded-only
// probe is used here instead of the Java navigation and 49-position search.
// This never generates/loads a chunk; unknown state means do not move.
fn orbit_bounds(h:&dyn ServerHost,l:LevelRef,x:f64,z:f64)->Option<(i32,i32,bool)>{
 if !x.is_finite()||!z.is_finite()||x.abs()>30_000_000.||z.abs()>30_000_000.{return None}
 let t=l.dimension_type(h)?;
 let min=t.min_y.checked_add(6)?;let mut max=t.min_y.checked_add(t.height)?.checked_sub(6)?;
 let [bx,bz]=[x.floor()as i32,z.floor()as i32];
 let chunk=l.chunk_ref(h,[bx.div_euclid(16),bz.div_euclid(16)])?;
 if !chunk.loaded(h){return None}
 if t.has_ceiling{
  let heights=chunk.heightmap(h,Heightmap::MotionBlockingNoLeaves)?;
  if heights.len()!=256{return None}
  let roof=i32::from(heights[(bx.rem_euclid(16)+16*bz.rem_euclid(16))as usize]);
  max=max.min(roof.saturating_sub(5)); // original 2.75 body +2 clearance, floored
 }
 if max<min{return None}
 Some((min,max,t.has_ceiling))
}
fn y_candidates(y:f64,min:i32,max:i32,down:bool)->impl Iterator<Item=i32>{
 let base=y.floor().clamp(f64::from(min),f64::from(max))as i32;
 let sign=if down{-1}else{1};
 [0,sign,-sign,2*sign,-2*sign,4*sign,-4*sign,8*sign,-8*sign].into_iter()
  .filter_map(move|d|base.checked_add(d)).filter(move|y|*y>=min&&*y<=max)
}
fn orbit_free(h:&dyn ServerHost,l:LevelRef,p:[f64;3])->bool{
 // Check every horizontal chunk touching the actual body before asking
 // collision or fluid queries, including negative chunk boundaries.
 for x in [p[0]-1.375,p[0]+1.375]{for z in [p[2]-1.375,p[2]+1.375]{
  if !l.is_loaded(h,[x.floor()as i32,p[1].floor()as i32,z.floor()as i32]){return false}
 }}
 if !clear(h,l,p){return false}
 // AABB-wide liquid query is not exposed: use actual center feet/head
 // rather than claim full Java containsAnyLiquid equivalence.
 [p[1],p[1]+2.5].into_iter().all(|y|l.fluid_state(h,[p[0].floor()as i32,y.floor()as i32,p[2].floor()as i32]).is_some_and(|f|f.is_empty()))
}
// The existing combat target is valid inside 56 blocks of the rider, not
// the dragon. Keep its source orbit inside 50 blocks of the target so
// vertical seat height cannot cause the current target to drop each loop.
const RIDER_ORBIT_LIMIT:f64=50.;
fn rider_goal(at:[f64;3],mut goal:[f64;3])->[f64;3]{
 let dy=(goal[1]-at[1]).clamp(-48.,48.);
 let dx=goal[0]-at[0];let dz=goal[2]-at[2];
 let n=dx.hypot(dz);
 let max=(RIDER_ORBIT_LIMIT*RIDER_ORBIT_LIMIT-dy*dy).sqrt();
 if n>max{goal[0]=at[0]+dx*max/n;goal[2]=at[2]+dz*max/n}
 goal[1]=at[1]+dy;goal
}
fn orbit_leader<T:Copy>(owner:T,target:Option<T>,mounted:bool)->Option<T>{
 if mounted{target}else{Some(owner)}
}
fn safe_orbit_goal(h:&dyn ServerHost,l:LevelRef,p:[f64;3],rider_center:Option<[f64;3]>)->Option<[f64;3]>{
 let (min,max,down)=orbit_bounds(h,l,p[0],p[2])?;
 y_candidates(p[1],min,max,down).map(|y|[p[0],f64::from(y),p[2]])
  .find(|&q|rider_center.is_none_or(|at|super::dist2(at,q)<=RIDER_ORBIT_LIMIT.powi(2))&&orbit_free(h,l,q))
}
fn swept_orbit_box(a:[f64;3],b:[f64;3],height:f64)->[f64;6]{
 [a[0].min(b[0])-1.375,a[1].min(b[1]),a[2].min(b[2])-1.375,
  a[0].max(b[0])+1.375,a[1].max(b[1])+height,a[2].max(b[2])+1.375]
}
fn swept_orbit_clear(h:&dyn ServerHost,l:LevelRef,a:[f64;3],b:[f64;3],height:f64)->bool{
 let r=swept_orbit_box(a,b,height);
 if !r.into_iter().all(f64::is_finite){return false}
 for x in [r[0],r[3]]{for z in [r[2],r[5]]{
  if !l.is_loaded(h,[x.floor()as i32,r[1].floor()as i32,z.floor()as i32]){return false}
 }}
 l.has_collisions(h,r)==Some(false)
}
fn npc_orbit(h:&mut dyn ServerHost,d:EntityRef,l:LevelRef,leader:EntityRef,riding:bool,now:i64,state:&mut Option<OrbitState>){
 let (Some(dragon),Some(center),Some(at),Some(dp))=(d.known_uuid(h),leader.known_uuid(h),leader.position(h),d.position(h))else{*state=None;return};
 if leader.level(h)!=Some(l)||d.level(h)!=Some(l){*state=None;return}
 let p=advance_orbit(state,dragon,center,now);
 if let Some((goal,catch_up))=p.goal(at,dp){
  // When the 20-50 block ring is outside the client's loaded area, favor a
  // loaded leader column; never teleport to or request an unloaded chunk.
  let goal=if riding{rider_goal(at,goal)}else{goal};
  let center=riding.then_some(at);
  let dest=safe_orbit_goal(h,l,goal,center).or_else(||safe_orbit_goal(h,l,[at[0],goal[1],at[2]],center));
  if let Some(dest)=dest{
   // Preserve port's tested direct-step speed, apply source catch-up factor.
   // Refuse even the short step if its body overlaps an unloaded chunk.
   let delta:[f64;3]=std::array::from_fn(|i|dest[i]-dp[i]);
   let n=delta.iter().map(|v|v*v).sum::<f64>().sqrt();
   let speed=if catch_up{1.2*1.65}else{1.2};
   if n.is_finite()&&n>0.04{
    let q=std::array::from_fn(|i|dp[i]+delta[i]*(speed/n).min(1.));
    if orbit_free(h,l,q)&&swept_orbit_clear(h,l,dp,q,if riding{4.5}else{2.75}){fly(h,d,l,dest,speed);}
   }
  }
 }
}
// Source breathHoverTimeToLiveTicks is independent of the 100-tick
// thunder beam; meteorite hovers for 20 ticks after the projectile spawns.
const THUNDER_HOVER:i64=110;
const METEOR_HOVER:i64=20;
#[derive(Clone,Copy,Debug)]
pub(crate) struct AttackHover{dragon:u128,target:Link,level:LevelRef,start:i64,end:i64,anchor:[f64;3]}
fn hover_anchor(mut at:[f64;3],ground:bool)->Option<[f64;3]>{
 if !at.into_iter().all(f64::is_finite){return None}
 if ground{at[1]+=10.;}
 Some(at)
}
fn hover_active(start:i64,end:i64,now:i64)->bool{now>=start&&now<end}
fn hover_goal(mut anchor:[f64;3],age:i64)->[f64;3]{
 // Java uses tickCount; use elapsed hover age for a continuous local phase.
 anchor[1]+=(age as f64*0.25).sin()*0.25;anchor
}
fn angular_step(from:f32,to:f32,max:f32)->f32{
 from+((to-from+180.).rem_euclid(360.)-180.).clamp(-max,max)
}
fn hover_delta(from:[f64;3],to:[f64;3],ticks:u8)->Option<[f64;3]>{
 let delta:[f64;3]=std::array::from_fn(|i|to[i]-from[i]);
 let n=delta.iter().map(|v|v*v).sum::<f64>().sqrt();
 if !n.is_finite()||n<0.001{return None}
 let speed=0.12*f64::from(ticks.clamp(1,5));
 Some(delta.map(|v|v*(speed/n).min(1.)))
}
impl AttackHover{
 pub(crate) fn begin(h:&mut dyn ServerHost,d:EntityRef,t:EntityRef,now:i64,thunder:bool)->Option<Self>{
  let level=d.level(h)?;
  if t.level(h)!=Some(level)||t.is_alive(h)!=Some(true){return None}
  let dragon=d.known_uuid(h)?;
  let anchor=hover_anchor(d.position(h)?,d.on_ground(h)==Some(true))?;
  let target=link(h,t)?;
  Some(Self{dragon,target,level,start:now,end:now.checked_add(if thunder{THUNDER_HOVER}else{METEOR_HOVER})?,anchor})
 }
 pub(crate) fn target(self,h:&dyn ServerHost,d:EntityRef,now:i64)->Option<EntityRef>{
  if !hover_active(self.start,self.end,now)||d.known_uuid(h)!=Some(self.dragon)||d.level(h)!=Some(self.level)||d.is_alive(h)!=Some(true){return None}
  resolve(h,self.target).filter(|t|t.level(h)==Some(self.level)&&t.is_alive(h)==Some(true))
 }
 pub(crate) fn step(self,h:&mut dyn ServerHost,d:EntityRef,t:EntityRef,now:i64,ticks:u8){
  if self.target(h,d,now)!=Some(t){return}
  let Some(at)=d.position(h)else{return};
  let ticks=ticks.clamp(1,5);
  let goal=hover_goal(self.anchor,now-self.start);
  if let Some(delta)=hover_delta(at,goal,ticks){
   let q=std::array::from_fn(|i|at[i]+delta[i]);
   // No flying through unloaded terrain or squeezing a rider into blocks.
   if let Some(passengers)=d.passengers(h){
    if orbit_free(h,self.level,q)&&swept_orbit_clear(h,self.level,at,q,if passengers.is_empty(){2.75}else{4.5}){
     let _=super::compat_fly_step(h,d,delta);
     let _=d.set_velocity(h,[0.;3]);
    }
   }
  }
  if let (Some(a),Some(b),Some([yaw,pitch]))=(d.eye_position(h),t.eye_position(h),d.rotation(h)){
   let delta:[f64;3]=std::array::from_fn(|i|b[i]-a[i]);
   if delta.into_iter().all(f64::is_finite)&&yaw.is_finite()&&pitch.is_finite()&&delta.iter().any(|v|v.abs()>0.0001){
    let want_yaw=(-delta[0].atan2(delta[2])).to_degrees()as f32;
    let want_pitch=(-delta[1].atan2(delta[0].hypot(delta[2]))).to_degrees()as f32;
    let _=d.set_rotation(h,angular_step(yaw,want_yaw,10.*f32::from(ticks)),angular_step(pitch,want_pitch,6.*f32::from(ticks)).clamp(-90.,90.));
   }
  }
 }
}
pub(crate) fn body(h:&mut dyn ServerHost,e:EntityRef){if let Some(m)=h.mob(e){if m.no_ai(h)!=Some(true){let _=m.set_no_ai(h,true);}let _=m.set_persistence_required(h);let _=m.set_can_pick_up_loot(h,false);let _=m.set_target(h,None);}if e.no_gravity(h)!=Some(true){let _=e.set_no_gravity(h,true);}}
fn owned(h:&dyn ServerHost,owner:u128,r:usize,id:u128)->Option<EntityRef>{h.entity_by_uuid(EntityUuid(id)).filter(|e|super::kind_of(h,*e).as_deref()==Some(DRAGON)&&member(h,*e)==Some((r,owner))&&e.is_alive(h)==Some(true))}
fn crystal(h:&dyn ServerHost,dragon:EntityRef)->Option<EntityRef>{let id=dragon.known_uuid(h)?;dragon.passengers(h)?.into_iter().find(|&e|super::kind_of(h,e).as_deref()==Some(CRYSTAL)&&e.is_alive(h)==Some(true)&&e.tags(h).is_some_and(|t|t.iter().any(|s|s.strip_prefix(CROWN).and_then(uuid)==Some(id))))}
fn mount_crystal(h:&mut dyn ServerHost,d:EntityRef)->bool{
    if crystal(h,d).is_some()||d.passengers(h).is_some_and(|p|!p.is_empty()){return false;}let (Some(l),Some(p),Some(u))=(d.level(h),d.position(h),d.known_uuid(h))else{return false;};
    let Some(e)=l.spawn_mob(h,CRYSTAL,[p[0],p[1]+2.8,p[2]],SpawnReason::MobSummoned)else{return false;};
    let Some((r,owner))=member(h,d)else{let _=e.discard(h);return false;};if !e.add_tag(h,&format!("{CROWN}{u:032x}"))||!e.add_tag(h,&format!("{MEMBER}{r}_{owner:032x}")){let _=e.discard(h);return false;}body(h,e);if !e.start_riding(h,d,true){let _=e.discard(h);return false;}true
}
pub(crate) fn retire_actor(h:&mut dyn ServerHost,e:EntityRef){for p in e.passengers(h).unwrap_or_default(){if super::kind_of(h,p).as_deref()==Some(CRYSTAL){let _=p.discard(h);}else{let _=p.stop_riding(h);}}let _=e.discard(h);}
#[derive(Clone,Copy,Default)]
struct Slot{uuid:Option<u128>,entity_id:Option<u32>,missing:i64,rise:i64,beam:i64,attack:i64,orbit:Option<OrbitState>,hover:Option<AttackHover>}
// Original ReaperHerobrineEntity starts the authored 58-tick ULT and
// completePendingDragonSummon runs exactly at frame 22. Keep ownership
// until the entire animation ends, independently of the 5-tick dragon AI.
#[derive(Clone,Copy,Debug,PartialEq)]
struct Summon{role:usize,start:u64,pose_start:i64,level:LevelRef,fired:bool,forward:[f64;2]}
const SUMMON_CODE:u16=159;
const SUMMON_HOOK:u64=22;
const SUMMON_DURATION:u64=58;
fn summon_hook(start:u64,now:u64,fired:bool)->bool{!fired&&now.checked_sub(start)==Some(SUMMON_HOOK)}
// The authored horizontal root remains bounded by real loaded blocks and
// the caster's collision shape. Never use a decorative teleport across walls.
fn summon_root(h:&mut dyn ServerHost,e:EntityRef,cast:Summon,age:u64){
 if age==0||e.on_ground(h)!=Some(true){return}
 let (Some(at),Some(bb),Some(delta))=(e.position(h),e.bounding_box(h),super::rig_pose::root_delta(SUMMON_CODE,(age-1)as f32,age as f32,cast.forward))else{return};
 let n=delta[0].hypot(delta[2]);if n<0.001{return}
 let steps=(n/0.12).ceil()as usize;let mut dst=at;
 for i in 1..=steps{
  let d=delta.map(|v|v*i as f64/steps as f64);
  let q=std::array::from_fn(|j|at[j]+d[j]);
  let bounds=[bb[0][0]+d[0]+0.001,bb[0][1]+0.001,bb[0][2]+d[2]+0.001,bb[1][0]+d[0]-0.001,bb[1][1]-0.001,bb[1][2]+d[2]-0.001];
  let floor=[bounds[0]+0.02,at[1]-0.35,bounds[2]+0.02,bounds[3]-0.02,at[1],bounds[5]-0.02];
  if !cast.level.is_loaded(h,q.map(|v|v.floor()as i32))||cast.level.has_collisions(h,bounds)!=Some(false)||cast.level.has_collisions(h,floor)!=Some(true){break}
  dst=q;
 }
 if super::dist2(at,dst)>0.000001{let _=e.teleport_to(h,dst,None);}
}
// Three original LEFT_HAND clips, one real dragon command on frame five.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Command{role:usize,start:u64,pose_start:i64,level:LevelRef,target:Link,dragon:Link,mount:Link,fired:bool}
fn command_pose(role:usize)->u16{super::poses::REAPER_COMMAND_THUNDER+role as u16}
const COMMAND_DURATION:u64=10;
const COMMAND_HOOK:u64=5;
fn command_hook(start:u64,now:u64,fired:bool)->bool{!fired&&now.checked_sub(start)==Some(COMMAND_HOOK)}
fn command_delay(roll:i32)->i64{200+i64::from(roll.clamp(0,200))}
pub(crate) fn mounted_owner(h:&dyn ServerHost,e:EntityRef)->bool{
 if super::kind_of(h,e).as_deref()!=Some(REAPER)||super::boss_phase::form(h,e)!=2{return false}
 let (Some(u),Some(d))=(e.known_uuid(h),e.vehicle(h))else{return false};
 let Some((r,owner))=member(h,d)else{return false};
 r<2&&owner==u&&d.level(h)==e.level(h)&&d.is_alive(h)==Some(true)&&
 super::kind_of(h,d).as_deref()==Some(DRAGON)&&claims(h,e)[r]==d.known_uuid(h)&&
 d.passengers(h).is_some_and(|p|p.contains(&e))
}
fn command_dragon(h:&dyn ServerHost,e:EntityRef,u:u128,r:usize,slot:Slot,now:i64)->Option<EntityRef>{
 let d=owned(h,u,r,slot.uuid?)?;
 if d.level(h)!=e.level(h)||slot.rise>now||slot.hover.is_some_and(|v|hover_active(v.start,v.end,now))||r==2&&!d.passengers(h).is_some_and(|p|p.is_empty()){return None}
 Some(d)
}
#[derive(Clone,Copy)]
struct Owner{link:Link,slots:[Slot;3],target:Option<Link>,pending:Option<Summon>,next:i64,init:bool,mount_at:i64,recall:i64,command:Option<Command>,command_next:i64}
// Original HerobrineDragonEntity / DragonMeteoriteEntity: launch ahead
// of the current look vector, then travel to a fixed point at 1.8/tick.
const METEOR_SPEED:f64=1.8;
const METEOR_LIFE:i64=100;
const MAX_METEORS:usize=24;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum MeteorStep{Travel,Arrive,Expire,ExternalMove}
fn meteor_spawn(eye:[f64;3],look:[f64;3],width:f64,scale:f64)->Option<[f64;3]>{
 if !eye.iter().chain(look.iter()).all(|v|v.is_finite())||!width.is_finite()||!scale.is_finite()||width<=0.||scale<=0.{return None}
 let n=look.iter().map(|v|v*v).sum::<f64>().sqrt();let forward=(width*0.6).max(1.)+7.5*scale;
 if n<1e-4||!n.is_finite()||forward>64.{return None}
 let mut at=std::array::from_fn(|i|eye[i]+look[i]*forward/n);at[1]-=scale;
 at.iter().all(|v|v.is_finite()).then_some(at)
}
fn meteor_aim(mut at:[f64;3],height:f64)->Option<[f64;3]>{
 if !at.iter().all(|v|v.is_finite())||!height.is_finite()||height<=0.{return None}at[1]+=height*0.5;Some(at)
}
fn meteor_velocity(at:[f64;3],aim:[f64;3])->Option<[f64;3]>{
 let delta:[f64;3]=std::array::from_fn(|i|aim[i]-at[i]);let n=delta.iter().map(|v|v*v).sum::<f64>().sqrt();
 (n>1e-4&&n.is_finite()).then(||delta.map(|v|v*METEOR_SPEED/n))
}
fn meteor_step(last:[f64;3],at:[f64;3],aim:[f64;3],born:i64,now:i64)->MeteorStep{
 if !last.iter().chain(at.iter()).chain(aim.iter()).all(|v|v.is_finite())||now<born||now.saturating_sub(born)>=METEOR_LIFE{return MeteorStep::Expire}
 if super::dist2(last,at)>9.{return MeteorStep::ExternalMove}
 if super::dist2(at,aim)<1.{MeteorStep::Arrive}else{MeteorStep::Travel}
}
fn meteor_loaded(h:&dyn ServerHost,l:LevelRef,a:[f64;3],b:[f64;3])->bool{
 let d=super::dist2(a,b).sqrt();if !d.is_finite()||d>65.{return false}
 let n=d.ceil().max(1.)as usize;(0..=n).all(|i|{let p:[f64;3]=std::array::from_fn(|j|a[j]+(b[j]-a[j])*i as f64/n as f64);l.is_loaded(h,p.map(|v|v.floor()as i32))})
}
fn accept_meteor_impact(done:&mut HashMap<u128,u64>,uuid:u128,tick:u64)->bool{
 if uuid==0||done.contains_key(&uuid)||done.len()>=96{return false}
 done.insert(uuid,tick.saturating_add(120));true
}
#[derive(Clone,Copy)]struct MeteorFlight{projectile:Link,dragon:Link,owner:Link,level:LevelRef,aim:[f64;3],vel:[f64;3],last:[f64;3],born:i64,player:bool}
#[derive(Clone,Copy)]struct MeteorHit{level:LevelRef,at:[f64;3],owner:Link,dragon:Link,player:bool}
fn meteor_owner(h:&mut dyn ServerHost,d:EntityRef)->Option<(EntityRef,bool)>{
 if super::kind_of(h,d).as_deref()!=Some(DRAGON)||d.is_alive(h)!=Some(true){return None}
 let (u,player)=if let Some(u)=super::player_dragon::owner(h,d){(u,true)}else{let (r,u)=member(h,d)?;if r!=1{return None}(u,false)};
 let o=h.entity_by_uuid(EntityUuid(u))?;if o.is_alive(h)!=Some(true)||o.level(h)!=d.level(h){return None}
 if player{if !super::player_dragon::meteor_claim(h,d,u){return None}}
 else if claims(h,o)[1]!=d.known_uuid(h){return None}
 Some((o,player))
}
#[derive(Default)]
struct Runtime{owners:HashMap<u128,Owner>,queue:VecDeque<u32>,actors:HashMap<u128,Link>,tick:u64,meteor_hits:VecDeque<MeteorHit>,meteor_flights:HashMap<u32,MeteorFlight>,meteor_done:HashMap<u128,u64>}
#[derive(Default)]
pub struct ReaperDragons{state:Mutex<Runtime>,particles:Mutex<Option<[ParticleKey;3]>>}
impl ReaperDragons{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=Runtime::default();}}
    pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut p)=self.particles.lock(){*p=Some([r.particle_key("minecraft:electric_spark"),r.particle_key("minecraft:portal"),r.particle_key("minecraft:explosion")]);}}
    fn particles(&self,h:&mut dyn ServerHost,l:LevelRef,kind:usize,at:[f64;3],count:i32){if let Some(p)=self.particles.lock().ok().and_then(|v|v.as_ref().map(|v|v[kind])){let _=l.send_particles(h,&ParticleOptions::simple(p),None,at,[0.25,0.25,0.25],0.03,count);}}
    pub fn hears(&self)->bool{self.state.lock().is_ok_and(|s|s.owners.values().any(|o|o.slots[1].uuid.is_some())||!s.meteor_hits.is_empty()||!s.meteor_flights.is_empty())}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if matches!(e.kind,REAPER|DRAGON|CRYSTAL){if let Ok(mut s)=self.state.lock(){if s.queue.len()<128{s.queue.push_back(e.entity);}}}}
    fn track(&self,h:&mut dyn ServerHost,e:EntityRef){if let Some(l)=link(h,e){if let Ok(mut s)=self.state.lock(){if s.actors.len()<MAX_OWNERS*12||s.actors.contains_key(&l.uuid){s.actors.insert(l.uuid,l);}}}}
    fn clean_actors(&self,h:&mut dyn ServerHost){
        let actors=self.state.lock().map(|s|s.actors.clone()).unwrap_or_default();let mut keep=HashMap::new();
        for (id,l) in actors{let Some(e)=resolve(h,l)else{continue;};if e.is_alive(h)!=Some(true){continue;}
            if super::player_dragon::owner(h,e).is_some(){continue}let Some((r,u))=member(h,e)else{retire_actor(h,e);continue;};
            let dragon=if super::kind_of(h,e).as_deref()==Some(CRYSTAL){e.tags(h).and_then(|tags|tags.iter().find_map(|t|uuid(t.strip_prefix(CROWN)?)))}else{Some(id)};
            if dragon.is_none()||super::null_weapons::retired(h,u)||h.entity_by_uuid(EntityUuid(u)).is_some_and(|o|claims(h,o)[r]!=dragon){retire_actor(h,e);continue;}
            keep.insert(id,l);
        }
        if let Ok(mut s)=self.state.lock(){s.actors=keep;}
    }
    fn observe(&self,h:&mut dyn ServerHost,e:EntityRef){
        match super::kind_of(h,e).as_deref(){
            Some(REAPER)=>{let Some(l)=link(h,e)else{return;};let claims=claims(h,e);let Some(now)=e.level(h).and_then(|l|l.game_time(h))else{return;};let init=e.tags(h).is_some_and(|t|t.iter().any(|s|s==INIT));let next=ready(h,e);if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&l.uuid){o.link=l;}else if s.owners.len()<MAX_OWNERS{s.owners.insert(l.uuid,Owner{link:l,slots:claims.map(|u|Slot{uuid:u,missing:now+200,..Slot::default()}),target:None,pending:None,next,init,mount_at:now,recall:0,command:None,command_next:0});}}},
            Some(DRAGON)=>{if super::player_dragon::owner(h,e).is_some(){return}self.track(h,e);let Some((r,u))=member(h,e)else{retire_actor(h,e);return;};if super::null_weapons::retired(h,u){retire_actor(h,e);return;}body(h,e);if let Some(o)=h.entity_by_uuid(EntityUuid(u)).filter(|e|super::kind_of(h,*e).as_deref()==Some(REAPER)){if claims(h,o)[r]!=e.known_uuid(h){retire_actor(h,e);}}},
            Some(CRYSTAL)=>{self.track(h,e);let dragon=e.tags(h).and_then(|t|t.iter().find_map(|s|uuid(s.strip_prefix(CROWN)?)));if dragon.is_none(){let _=e.discard(h);return;}if let Some((r,u))=member(h,e){if r!=2||super::null_weapons::retired(h,u)||h.entity_by_uuid(EntityUuid(u)).is_some_and(|o|claims(h,o)[2]!=dragon){let _=e.discard(h);return;}}else{let _=e.discard(h);return;}body(h,e);if let Some(d)=dragon.and_then(|u|h.entity_by_uuid(EntityUuid(u))){if super::kind_of(h,d).as_deref()!=Some(DRAGON)||member(h,d).is_none_or(|(r,_)|r!=2){let _=e.discard(h);}else if e.vehicle(h)!=Some(d)&&d.passengers(h).is_some_and(|p|p.is_empty()){let _=e.start_riding(h,d,true);}}},
            _=>{}
        }
    }
    pub fn summoning(&self,h:&dyn Host,e:EntityRef)->bool{
        e.known_uuid(h).is_some_and(|u|self.state.lock().is_ok_and(|s|s.owners.get(&u).is_some_and(|o|o.link.id==e.id()&&o.pending.is_some())))
    }
    fn start_summon(&self,h:&mut dyn ServerHost,o:EntityRef,role:usize,target:Option<EntityRef>,tick:u64,level:LevelRef,now:i64,combos:&super::npc_combo::Combos)->Option<Summon>{
        if combos.busy(h,o)||super::poses::server_pose(h,o).is_some()||o.vehicle(h).is_some()||o.is_passenger(h)==Some(true){return None}
        let owner=o.known_uuid(h)?;
        combos.protection.begin(h,o,REAPER,SUMMON_CODE,tick);
        if !combos.protection.owns(h,o,owner,tick,SUMMON_CODE){combos.protection.stop_matching(h,o,owner,tick,SUMMON_CODE);return None}
        let yaw=f64::from(o.body_yaw(h).filter(|y|y.is_finite()).unwrap_or(0.)).to_radians();
        let forward=target.and_then(|t|o.position(h).zip(t.position(h))).map(|(a,b)|[b[0]-a[0],b[2]-a[2]]).filter(|d|d[0].hypot(d[1])>0.001).unwrap_or([-yaw.sin(),yaw.cos()]);
        if target.is_some(){let face=(-forward[0].atan2(forward[1])).to_degrees()as f32;let _=o.set_rotation(h,face,0.);let _=o.set_head_yaw(h,face);}
        if let Some(m)=h.mob(o){let _=m.stop(h);let _=m.set_target(h,None);}
        super::poses::send(h,o,SUMMON_CODE);
        if super::poses::server_pose(h,o)!=Some((SUMMON_CODE,now)){
            combos.protection.stop_matching(h,o,owner,tick,SUMMON_CODE);return None
        }
        let _=o.play_sound(h,"minecraft:entity.ender_dragon.growl",1.2,1.);
        if let Some(at)=o.position(h){self.particles(h,level,1,at,16);}
        Some(Summon{role,start:tick,pose_start:now,level,fired:false,forward})
    }
    fn advance_summons(&self,h:&mut dyn ServerHost,tick:u64,combos:&super::npc_combo::Combos,fx:&super::rig_legendary::Fx){
        let pending:Vec<_>=self.state.lock().map(|s|s.owners.iter().filter_map(|(&u,o)|Some((u,o.link,o.pending?))).collect()).unwrap_or_default();
        for (u,link,mut cast) in pending{
            let actor=resolve(h,link);
            let age=tick.checked_sub(cast.start);
            let active=age.is_some_and(|n|n<SUMMON_DURATION)&&actor.is_some_and(|e|
                e.is_alive(h)==Some(true)&&e.level(h)==Some(cast.level)&&super::boss_phase::form(h,e)!=1&&
                h.mob(e).is_some_and(|m|m.no_ai(h)==Some(false))&&e.vehicle(h).is_none()&&e.is_passenger(h)!=Some(true)&&
                !combos.busy(h,e)&&combos.protection.owns(h,e,u,cast.start,SUMMON_CODE)&&
                super::poses::server_pose(h,e)==Some((SUMMON_CODE,cast.pose_start)));
            // An interrupted or missed-frame cast never spawns a delayed dragon.
            if !active||age.is_some_and(|n|n>SUMMON_HOOK&&!cast.fired){
                if let Some(e)=actor{
                    combos.protection.stop_matching(h,e,u,cast.start,SUMMON_CODE);
                    if super::poses::server_pose(h,e)==Some((SUMMON_CODE,cast.pose_start)){super::poses::send(h,e,super::poses::CLEAR);}
                }else{combos.protection.forget_matching(link.id,u,cast.start,SUMMON_CODE);}
                if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){if o.pending.is_some_and(|p|p.start==cast.start){o.pending=None;}}}
                continue;
            }
            let e=actor.unwrap();
            if let Some(m)=h.mob(e){let _=m.stop(h);let _=m.set_target(h,None);}
            summon_root(h,e,cast,age.unwrap_or(0));
            if summon_hook(cast.start,tick,cast.fired){
                // Commit the hook before spawning; reentrant join callbacks
                // cannot spawn twice. Failed placement retries in a new cast.
                cast.fired=true;
                if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){o.pending=Some(cast);}}
                if let Some(at)=e.position(h){fx.reaper_slam(h,e,at);}
                if claims(h,e)[cast.role].is_none(){
                    if let Some(now)=cast.level.game_time(h){
                        if let Some(slot)=self.create(h,e,u,cast.role,now){
                            if cast.role==0{let _=e.add_tag(h,INIT);}
                            if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){
                                o.slots[cast.role]=slot;if cast.role==0{o.init=true;}
                            }}
                        }
                    }
                }
            }
        }
    }
    fn advance_commands(&self,h:&mut dyn ServerHost,tick:u64,combos:&super::npc_combo::Combos,portals:&super::transport::Transport){
        let pending:Vec<_>=self.state.lock().map(|s|s.owners.iter().filter_map(|(&u,o)|Some((u,o.link,o.command?,o.slots))).collect()).unwrap_or_default();
        for (u,owner,mut c,slots) in pending{
            let actor=resolve(h,owner);let age=tick.checked_sub(c.start);
            let active=age.is_some_and(|n|n<COMMAND_DURATION)&&actor.is_some_and(|e|
                e.is_alive(h)==Some(true)&&e.level(h)==Some(c.level)&&mounted_owner(h,e)&&
                e.vehicle(h).zip(resolve(h,c.mount)).is_some_and(|(a,b)|a==b)&&
                h.mob(e).is_some_and(|m|m.no_ai(h)==Some(false))&&!combos.busy(h,e)&&
                super::poses::server_pose(h,e)==Some((command_pose(c.role),c.pose_start))&&
                resolve(h,c.target).is_some_and(|t|valid(h,e,t)));
            if !active||age.is_some_and(|n|n>COMMAND_HOOK&&!c.fired){
                if let Some(e)=actor{if super::poses::server_pose(h,e)==Some((command_pose(c.role),c.pose_start)){super::poses::send(h,e,super::poses::CLEAR);}}
                if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){if o.command.is_some_and(|p|p.start==c.start){o.command=None;}}}
                continue
            }
            if !command_hook(c.start,tick,c.fired){continue}
            c.fired=true;
            // Commit before native callbacks, including spawn/join; never replay.
            if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){o.command=Some(c);}}
            let (Some(e),Some(t),Some(now),Some(d))=(actor,resolve(h,c.target),c.level.game_time(h),resolve(h,c.dragon))else{continue};
            if command_dragon(h,e,u,c.role,slots[c.role],now)!=Some(d){continue}
            match c.role{
                0=>{let Some(hover)=AttackHover::begin(h,d,t,now,true)else{continue};let _=d.play_sound(h,"minecraft:entity.ender_dragon.shoot",1.5,0.8);
                    if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){o.slots[0].beam=now+100;o.slots[0].attack=now+320;o.slots[0].hover=Some(hover);o.slots[0].rise=0;}}}
                1=>{let Some(hover)=AttackHover::begin(h,d,t,now,false)else{continue};if self.meteor(h,d,t,portals){let _=d.play_sound(h,"minecraft:entity.ender_dragon.shoot",1.5,1.);
                    if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){o.slots[1].attack=now+280;o.slots[1].hover=Some(hover);o.slots[1].rise=0;}}}}
                2=>{if mount_crystal(h,d){if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){o.slots[2].attack=now+600;}}}}
                _=>{}
            }
        }
    }
    fn start_command(&self,h:&mut dyn ServerHost,e:EntityRef,t:EntityRef,u:u128,o:&mut Owner,now:i64,tick:u64,l:LevelRef,combos:&super::npc_combo::Combos){
        if o.command_next==0{
            if let Some(Ok(a))=l.with_random(h,|r|r.next_int_bound(41)){o.command_next=now+40+i64::from(a);}
            return
        }
        if now<o.command_next||o.command.is_some()||o.pending.is_some()||combos.busy(h,e)||super::poses::server_pose(h,e).is_some(){return}
        let available:Vec<_>=(0..3).filter_map(|r|Some((r,command_dragon(h,e,u,r,o.slots[r],now)?))).collect();
        o.command_next=now+20;
        if available.is_empty()||!l.with_random(h,|r|r.next_float()<0.8).unwrap_or(false){return}
        let Some(Ok(index))=l.with_random(h,|r|r.next_int_bound(available.len() as i32))else{return};
        let Some(&(role,d))=available.get(index as usize)else{return};
        let (Some(dragon),Some(target),Some(mount),Some(Ok(roll)))=(link(h,d),link(h,t),e.vehicle(h).and_then(|v|link(h,v)),l.with_random(h,|r|r.next_int_bound(201)))else{return};
        if !valid(h,e,t)||!mounted_owner(h,e){return}
        super::poses::send(h,e,command_pose(role));
        if super::poses::server_pose(h,e)!=Some((command_pose(role),now)){return}
        o.command=Some(Command{role,start:tick,pose_start:now,level:l,target,dragon,mount,fired:false});
        o.command_next=now+COMMAND_DURATION as i64+command_delay(roll);
    }
    pub fn engage(&self,h:&mut dyn ServerHost,e:EntityRef,t:EntityRef)->bool{
        if !valid(h,e,t){return false;}self.observe(h,e);let (Some(u),Some(t))=(e.known_uuid(h),link(h,t))else{return false;};let active=self.state.lock().map(|mut s|{if let Some(o)=s.owners.get_mut(&u){o.target=Some(t);o.pending.is_some()||o.recall>0}else{false}}).unwrap_or(false);
        active||mounted_owner(h,e)
    }
    pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
        let Some(e)=h.entity(event.entity)else{return;};
        if event.kind==REAPER{if let Some(u)=e.known_uuid(h){let _=super::null_weapons::retire(h,u);for (r,id) in claims(h,e).into_iter().enumerate(){if let Some(d)=id.and_then(|id|owned(h,u,r,id)){retire_actor(h,d);}}}return;}
        if event.kind==DRAGON{let Some((r,u))=member(h,e)else{return;};let Some(o)=h.entity_by_uuid(EntityUuid(u))else{return;};if claims(h,o)[r]!=e.known_uuid(h){return;}if let Some(now)=o.level(h).and_then(|l|l.game_time(h)){let until=cooldown(super::boss_phase::form(h,o),now,u);let _=tagged(h,o,DELAY,Some(format!("{DELAY}{until}")),None);let _=set_claim(h,o,r,None);if let Ok(mut s)=self.state.lock(){if let Some(v)=s.owners.get_mut(&u){v.slots[r]=Slot::default();v.next=until;}}}for p in e.passengers(h).unwrap_or_default(){if super::kind_of(h,p).as_deref()==Some(CRYSTAL){let _=p.discard(h);}}}
    }
    pub fn defend(&self,e:&mut LivingIncomingDamageEvent<'_>)->Flow{
        if e.kind==REAPER&&matches!(e.source.damage_type,"minecraft:fall"|"minecraft:cactus"|"minecraft:wither"|"minecraft:drown"|"minecraft:wither_skull"|"minecraft:dragon_breath"){return Flow::Cancel;}
        if e.kind==DRAGON&&matches!(e.source.damage_type,"minecraft:fall"|"minecraft:on_fire"|"minecraft:in_fire"){return Flow::Cancel;}
        if e.kind==CRYSTAL&&matches!(e.source.damage_type,"minecraft:fall"|"minecraft:on_fire"|"minecraft:in_fire"|"minecraft:in_wall"){return Flow::Cancel;}
        if e.kind==DRAGON&&e.source.causing>0&&self.state.lock().is_ok_and(|s|s.owners.values().any(|o|o.link.id==e.source.causing as u32&&o.slots.iter().any(|slot|slot.entity_id==Some(e.entity as u32)))){return Flow::Cancel;}
        Flow::Continue
    }
    fn create(&self,h:&mut dyn ServerHost,o:EntityRef,u:u128,r:usize,now:i64)->Option<Slot>{
        let l=o.level(h)?;let pos=spawn_pos(h,o)?;if !super::encounters::enabled(h,l){return None;}
        let d=l.spawn_mob(h,DRAGON,pos,SpawnReason::MobSummoned)?;let Some(id)=d.uuid(h)else{retire_actor(h,d);return None;};
        if !d.add_tag(h,&format!("{MEMBER}{r}_{u:032x}"))||!set_claim(h,o,r,Some(id)){retire_actor(h,d);return None;}
        body(h,d);let _=d.set_custom_name(h,Some(Text::literal(format!("Herobrine · {}",ROLES[r]))));let _=d.set_custom_name_visible(h,true);if let Some(l)=h.living(d){let _=l.set_health(h,150.);}
        if r==2{let _=mount_crystal(h,d);}self.particles(h,l,1,pos,30);let _=d.play_sound(h,"minecraft:entity.ender_dragon.growl",1.5,0.8);Some(Slot{uuid:Some(id),entity_id:Some(d.id()),rise:now+120,missing:now+200,attack:now+140,..Slot::default()})
    }
    pub(crate) fn ray_beam(&self,h:&mut dyn ServerHost,owner:EntityRef,d:EntityRef,t:EntityRef){
        if !valid(h,owner,t){return;}let (Some(l),Some(a),Some(b))=(d.level(h),d.eye_position(h),t.eye_position(h))else{return;};
        let Some(hit)=l.clip(h,a,b,ClipBlock::Collider,ClipFluid::None)else{return;};let end=hit.location;
        if let Some(key)=self.particles.lock().ok().and_then(|p|p.as_ref().map(|v|v[0])){let ps:Vec<_>=(1..=10).map(|i|std::array::from_fn(|j|a[j]+(end[j]-a[j])*i as f64/10.)).collect();let _=l.send_particles_at(h,&ParticleOptions::simple(key),None,&ps,[0.06;3],0.01,1);}
        if let Some(hits)=l.ray_trace_entities(h,a,end,0.45,Some(d)){for hit in hits.into_iter().filter(|x|x.entity.id()!=d.id()).take(4){if valid(h,owner,hit.entity){let amount=2.+scythe_bonus(h,owner);let _=hit.entity.hurt(h,"minecraft:indirect_magic",amount,Some(d),Some(owner));}}}
    }
    pub(crate) fn meteor(&self,h:&mut dyn ServerHost,d:EntityRef,t:EntityRef,portals:&super::transport::Transport)->bool{
        if !self.state.lock().is_ok_and(|s|s.meteor_flights.len()<MAX_METEORS){return false}
        let (Some((o,player)),Some(level),Some(living),Some(eye),Some(view),Some([width,_]),Some(tp),Some([_,height]),Ok(kind),Some(ammo))=(meteor_owner(h,d),d.level(h),h.living(d),d.eye_position(h),d.view_vector(h),d.dimensions(h),t.position(h),t.dimensions(h),Identifier::parse(METEOR),super::make_stack(h,METEOR))else{return false};
        if t.level(h)!=Some(level)||t.is_alive(h)!=Some(true)||t==o||super::friends(h,o,t){return false}
        let scale=living.attribute_value(h,"minecraft:scale").unwrap_or(width/2.75);
        let (Some(at),Some(aim),Some(born),Some(dragon),Some(owner))=(meteor_spawn(eye,view,width,scale),meteor_aim(tp,height),level.game_time(h),link(h,d),link(h,o))else{return false};
        // Original source chooses the actual portal center as a fixed point,
        // not the exit or a homing target. Native collision and the existing
        // guarded blast remain authoritative, with the direct point fallback.
        let aim=portals.meteor_aim(h,d,o,t).filter(|p|meteor_loaded(h,level,at,*p)&&meteor_velocity(at,*p).is_some()).unwrap_or(aim);
        let Some(vel)=meteor_velocity(at,aim)else{return false};
        if !meteor_loaded(h,level,eye,at)||!level.clip(h,eye,at,ClipBlock::Collider,ClipFluid::None).is_some_and(|r|r.miss){return false}
        let yaw=(-vel[0].atan2(vel[2])).to_degrees()as f32;let pitch=(-vel[1].atan2(vel[0].hypot(vel[2]))).to_degrees()as f32;
        let Some(p)=h.spawn_projectile_from_rotation(living,&kind,&ammo,0.,METEOR_SPEED as f32,0.).map(|p|p.entity())else{return false};
        let Some(projectile)=link(h,p)else{let _=p.discard(h);return false};
        // Set native projectile state, not the dragon's rotation. The hover
        // from preview.135 remains responsible for turning the dragon.
        if !p.teleport_to(h,at,Some([yaw,pitch]))||!p.set_no_gravity(h,true)||p.no_gravity(h)!=Some(true)||!p.set_velocity(h,vel){let _=p.discard(h);return false}
        let f=MeteorFlight{projectile,dragon,owner,level,aim,vel,last:at,born,player};
        if !self.state.lock().is_ok_and(|mut s|{if s.meteor_flights.len()>=MAX_METEORS||s.meteor_flights.contains_key(&p.id()){false}else{s.meteor_flights.insert(p.id(),f);true}}){let _=p.discard(h);return false}
        true
    }
    fn finish_meteor(&self,projectile:Link,hit:Option<MeteorHit>){
        if let Ok(mut s)=self.state.lock(){
            if s.meteor_flights.get(&projectile.id).is_some_and(|f|f.projectile==projectile){s.meteor_flights.remove(&projectile.id);}
            if let Some(hit)=hit{let tick=s.tick;
                if accept_meteor_impact(&mut s.meteor_done,projectile.uuid,tick){
                    if s.meteor_hits.len()<32{s.meteor_hits.push_back(hit);}
                }
            }
        }
    }
    pub fn impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>)->Flow{
        if e.kind!=METEOR{return Flow::Continue}
        let Some(d)=h.entity(e.owner)else{return Flow::Continue};let Some((o,player))=meteor_owner(h,d)else{return Flow::Continue};
        if let Some(t)=e.entity.and_then(|id|h.entity(id)){if t==o||t==d||super::friends(h,o,t){return Flow::Cancel}}
        let (Some(p),Some(level),Some(owner),Some(dragon))=(h.entity(e.projectile),d.level(h),link(h,o),link(h,d))else{return Flow::Continue};
        if super::kind_of(h,p).as_deref()!=Some(METEOR)||p.level(h)!=Some(level){return Flow::Continue}
        let Some(projectile)=link(h,p)else{return Flow::Continue};if self.state.lock().is_ok_and(|s|s.meteor_flights.get(&e.projectile).is_some_and(|f|f.projectile!=projectile||f.dragon!=dragon||f.owner!=owner||f.level!=level)){return Flow::Continue}
        let at=if e.entity.is_none()&&!player{std::array::from_fn(|i|e.at[i]+0.18*f64::from(e.face[i]))}else{e.at};
        self.finish_meteor(projectile,at.iter().all(|v|v.is_finite()).then_some(MeteorHit{level,at,owner,dragon,player}));
        Flow::Continue
    }
    fn tick_meteor_flights(&self,h:&mut dyn ServerHost){
        let flights=self.state.lock().map(|s|s.meteor_flights.values().copied().collect::<Vec<_>>()).unwrap_or_default();
        for mut f in flights{
            let Some(p)=resolve(h,f.projectile)else{self.finish_meteor(f.projectile,None);continue};
            if super::kind_of(h,p).as_deref()!=Some(METEOR){self.finish_meteor(f.projectile,None);continue}
            let alive=p.level(h)==Some(f.level)&&resolve(h,f.dragon).and_then(|d|meteor_owner(h,d)).is_some_and(|(o,player)|resolve(h,f.owner)==Some(o)&&player==f.player);
            let (Some(at),Some(now))=(p.position(h),f.level.game_time(h))else{let _=p.discard(h);self.finish_meteor(f.projectile,None);continue};
            if !alive||!meteor_loaded(h,f.level,at,at){let _=p.discard(h);self.finish_meteor(f.projectile,None);continue}
            match meteor_step(f.last,at,f.aim,f.born,now){
                MeteorStep::Expire=>{let _=p.discard(h);self.finish_meteor(f.projectile,None);}
                // A native portal or other genuine external teleport may
                // have changed its path. Do not overwrite that motion.
                MeteorStep::ExternalMove=>{self.finish_meteor(f.projectile,None);}
                MeteorStep::Arrive=>{if p.discard(h){self.finish_meteor(f.projectile,Some(MeteorHit{level:f.level,at,owner:f.owner,dragon:f.dragon,player:f.player}));}}
                MeteorStep::Travel=>{
                    let next=std::array::from_fn(|i|at[i]+f.vel[i]);
                    if !meteor_loaded(h,f.level,at,next)||!p.set_velocity(h,f.vel){let _=p.discard(h);self.finish_meteor(f.projectile,None);continue}
                    f.last=at;if let Ok(mut s)=self.state.lock(){if s.meteor_flights.get(&p.id()).is_some_and(|old|old.projectile==f.projectile){s.meteor_flights.insert(p.id(),f);}}
                }
            }
        }
    }
    fn meteor_blast(&self,h:&mut dyn ServerHost,hit:MeteorHit){
        let MeteorHit{level:l,at,owner,dragon,player}=hit;
        let (Some(o),Some(d))=(resolve(h,owner),resolve(h,dragon))else{return};
        if o.level(h)!=Some(l)||d.level(h)!=Some(l)||!l.is_loaded(h,at.map(|v|v.floor()as i32))||meteor_owner(h,d)!=Some((o,player)){return}
        if player{let _=l.play_sound(h,"minecraft:entity.generic.explode",at,SoundSource::Players,1.2,0.8);}
        else{self.particles(h,l,2,at,8);let _=l.play_sound(h,"minecraft:entity.generic.explode",at,SoundSource::Hostile,1.5,0.7);}
        // Preserve each existing port blast radius, damage, safety/filter
        // and sound. Original wider blast + terrain effects are a separate
        // restoration; this release changes only launch and flight.
        if let Some(es)=l.entities_in(h,at.map(|v|v-3.),at.map(|v|v+3.)){for t in es.into_iter().take(16){
            let ok=if player{super::player_dragon::target_ok(h,o,t)}else{valid(h,o,t)&&t.eye_position(h).is_some_and(|p|l.clip(h,at,p,ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss))};
            if ok&&t.position(h).is_some_and(|p|super::dist2(at,p)<=9.){let amount=if player{12.}else{12.+scythe_bonus(h,o)};let _=t.hurt(h,"minecraft:indirect_magic",amount,Some(d),Some(o));}
        }}
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,combos:&super::npc_combo::Combos,fx:&super::rig_legendary::Fx,portals:&super::transport::Transport){
        let (queue,meteors)=self.state.lock().map(|mut s|{s.tick=tick;s.meteor_done.retain(|_,until|*until>tick);let n=s.queue.len().min(8);let m=s.meteor_hits.len().min(2);(s.queue.drain(..n).collect::<Vec<_>>(),s.meteor_hits.drain(..m).collect::<Vec<_>>())}).unwrap_or_default();
        for id in queue{if let Some(e)=h.entity(id){self.observe(h,e);}}
        if tick%20==0{self.clean_actors(h);}
        for hit in meteors{self.meteor_blast(h,hit);}
        self.tick_meteor_flights(h);
        self.advance_summons(h,tick,combos,fx);
        self.advance_commands(h,tick,combos,portals);
        if tick%5!=0{return;}
        let owners=self.state.lock().map(|s|s.owners.clone()).unwrap_or_default();let mut saved=HashMap::new();let mut started=false;
        for (u,mut o) in owners{
            if super::null_weapons::retired(h,u){for (r,s) in o.slots.iter().enumerate(){if let Some(d)=s.uuid.and_then(|id|owned(h,u,r,id)){retire_actor(h,d);}}continue;}let Some(e)=resolve(h,o.link)else{continue;};if e.is_alive(h)!=Some(true){continue;}let (Some(l),Some(at),Some(now))=(e.level(h),e.position(h),e.level(h).and_then(|l|l.game_time(h)))else{continue;};let form=super::boss_phase::form(h,e);let target=o.target.and_then(|t|resolve(h,t)).filter(|&t|valid(h,e,t));if target.is_none(){o.target=None;}
            let can_act=form!=1&&h.mob(e).is_some_and(|m|m.no_ai(h)!=Some(true));let actual=claims(h,e);
            for r in 0..3{if o.slots[r].uuid!=actual[r]{o.slots[r]=Slot{uuid:actual[r],missing:now+200,..Slot::default()};}if let Some(id)=actual[r]{if let Some(d)=owned(h,u,r,id){o.slots[r].missing=now+200;o.slots[r].entity_id=Some(d.id());if d.level(h)!=Some(l){retire_actor(h,d);let _=set_claim(h,e,r,None);o.slots[r]=Slot::default();}}else if now>=o.slots[r].missing{if set_claim(h,e,r,None){o.slots[r]=Slot::default();o.next=cooldown(form,now,u);let _=tagged(h,e,DELAY,Some(format!("{DELAY}{}",o.next)),None);}}}}
            if can_act&&!started&&o.pending.is_none()&&now>=o.next&&o.recall==0{
                let low=h.living(e).is_some_and(|x|x.health(h).zip(x.max_health(h)).is_some_and(|(hp,max)|hp<=max/2.));
                if let Some(r)=candidate(form,low,o.init,o.slots.map(|s|s.uuid)){
                    if let Some(cast)=self.start_summon(h,e,r,target,tick,l,now,combos){o.pending=Some(cast);o.next=now+60;started=true;}
                }
            }
            if form!=2{if e.vehicle(h).is_some_and(|v|super::kind_of(h,v).as_deref()==Some(DRAGON)){let _=e.stop_riding(h);}o.recall=0;}
            else if can_act&&target.is_some()&&o.pending.is_none()&&now>=o.mount_at&&o.recall==0{
                if e.vehicle(h).is_some(){let _=e.stop_riding(h);o.mount_at=now+1200+((now as u64^u as u64)%2401)as i64;}
                else if (0..2).any(|r|o.slots[r].uuid.and_then(|id|owned(h,u,r,id)).is_some()){o.recall=now+120;o.mount_at=now+1200+((now as u64^u as u64)%2401)as i64;}
            }
            let mounted=mounted_owner(h,e);
            if mounted{ o.recall=0;if can_act{if let Some(t)=target{self.start_command(h,e,t,u,&mut o,now,tick,l,combos);}} }
            else{o.command_next=0;}
            if o.recall>0&&now>=o.recall{o.recall=0;}
            let recalled=if o.recall>0{(0..2).find(|&r|o.slots[r].uuid.and_then(|id|owned(h,u,r,id)).is_some())}else{None};
            let healer=o.slots[2].uuid.and_then(|id|owned(h,u,2,id));let healing=healer.and_then(|d|crystal(h,d));
            for r in 0..3{let slot=&mut o.slots[r];let Some(d)=slot.uuid.and_then(|id|owned(h,u,r,id))else{continue;};
                if d.position(h).is_some_and(|p|l.is_loaded(h,p.map(|v|v.floor()as i32))&&l.has_collisions(h,[p[0]-1.375,p[1],p[2]-1.375,p[0]+1.375,p[1]+2.75,p[2]+1.375])==Some(true)){if let Some(q)=spawn_pos(h,e){if d.teleport_to(h,q,None){slot.orbit=None;slot.hover=None;slot.beam=0;}}}
                if recalled==Some(r){slot.orbit=None;slot.hover=None;slot.beam=0;let q=[at[0]+3.,at[1]+0.1,at[2]];fly(h,d,l,q,0.9);if d.position(h).is_some_and(|p|super::dist2(at,p)<25.)&&e.start_riding(h,d,true){o.recall=0;}continue;}
                let hover=slot.hover.and_then(|v|v.target(h,d,now).filter(|&t|valid(h,e,t)).map(|t|(v,t))).filter(|_|can_act);
                if hover.is_none(){slot.hover=None;slot.beam=0;}
                if slot.rise>now{slot.orbit=None;fly(h,d,l,[at[0]+3.,at[1]+15.,at[2]],0.65);}
                else if let Some((v,t))=hover{
                    slot.orbit=None;v.step(h,d,t,now,5);
                    if r==0&&slot.beam>now{self.ray_beam(h,e,d,t);}
                }
                else if let Some(leader)=orbit_leader(e,target,mounted){let riding=e.vehicle(h)==Some(d);npc_orbit(h,d,l,leader,riding,now,&mut slot.orbit);}
                else{slot.orbit=None;}
                if r!=2&&healing.is_some_and(|c|c.position(h).zip(d.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=1024.))&&tick%10==0{if let Some(lv)=h.living(d){let _=lv.heal(h,1.);}}
                if !mounted&&r==2&&form==2&&healing.is_none()&&can_act&&target.is_some()&&now>=slot.attack{if mount_crystal(h,d){slot.attack=now+600;}}
                if slot.rise>now||!can_act||target.is_none(){continue;}let t=target.unwrap();
                if !mounted&&now>=slot.attack&&r<2&&slot.hover.is_none(){
                    if let Some(hover)=AttackHover::begin(h,d,t,now,r==0){
                        if r==0{slot.beam=now+100;slot.attack=now+320;slot.hover=Some(hover);slot.rise=0;let _=d.play_sound(h,"minecraft:entity.ender_dragon.shoot",1.5,0.8);}
                        else if self.meteor(h,d,t,portals){slot.attack=now+280;slot.hover=Some(hover);slot.rise=0;let _=d.play_sound(h,"minecraft:entity.ender_dragon.shoot",1.5,1.);}
                    }
                }
            }
            saved.insert(u,o);
        }
        if let Ok(mut s)=self.state.lock(){s.owners=saved;}
    }
}
#[cfg(test)]mod tests{use super::*;
#[test]fn source_summon_uses_exact_frame_and_full_lock(){
 assert_eq!(super::super::rig_combo::by_code(SUMMON_CODE).unwrap().duration,u8::try_from(SUMMON_DURATION).unwrap());
 assert!(super::super::rig_combo::by_code(SUMMON_CODE).unwrap().windows.is_empty());
 assert!(super::super::rig_legendary::invulnerable(SUMMON_CODE));
 assert!(super::super::rig_pose::sample(SUMMON_CODE,22.).is_some());
 assert!(!summon_hook(100,121,false));assert!(summon_hook(100,122,false));
 assert!(!summon_hook(100,122,true));assert!(!summon_hook(100,123,false));
}
#[test]fn stage_summon_order(){assert_eq!(candidate(0,true,false,[None;3]),Some(0));assert_eq!(candidate(0,false,true,[Some(1),None,None]),None);assert_eq!(candidate(0,true,true,[Some(1),None,None]),Some(1));assert_eq!(candidate(2,false,true,[Some(1),Some(2),None]),Some(2));}
#[test]fn native_recovery_windows(){for n in 0..2400{assert!((4800..7200).contains(&(cooldown(0,n,19)-n)));assert!((2400..4800).contains(&(cooldown(2,n,19)-n)));}}}

#[test]fn mounted_command_timing_source_exact(){
 for role in 0..3 {assert!(super::poses::reaper_command(command_pose(role)));assert!(super::rig_pose::sample(command_pose(role),5.).is_some());}
 assert_eq!(COMMAND_DURATION,10);
 assert!(!command_hook(100,104,false));assert!(command_hook(100,105,false));assert!(!command_hook(100,105,true));assert!(!command_hook(100,106,false));
 assert_eq!(command_delay(0),200);assert_eq!(command_delay(200),400);
}

#[cfg(test)]
mod orbit_tests{
 use super::*;
 #[test]fn original_orbit_ranges_timer_and_independent_state(){
  let mut a=None;let mut b=None;
  let p=advance_orbit(&mut a,123,456,100);let q=advance_orbit(&mut b,124,456,100);
  assert!((20. ..50.).contains(&p.radius)&& (0.045..0.11).contains(&p.omega));
  assert!((14. ..=27.).contains(&p.height)&&(80..=219).contains(&p.ttl));
  assert!((2. ..7.).contains(&p.amp)&&(-6. ..6.).contains(&p.jitter));
  assert_ne!(p.angle,q.angle);
  let mut p=p;
  for t in 101..2000{
   p.advance(t);assert!((20. ..=50.).contains(&p.radius)&&(0.04..=0.13).contains(&p.omega));
   assert!((14. ..=31.).contains(&p.height)&&p.ttl>0&&p.ttl<=229);
   assert!(p.angle>=0.&&p.angle<std::f64::consts::TAU);
  }
  let p=advance_orbit(&mut a,123,456,105);assert_eq!(p.last,105);
  let reset=advance_orbit(&mut a,123,789,110);assert_eq!(reset.leader,789);
  let reset=advance_orbit(&mut a,125,789,115);assert_eq!(reset.dragon,125);
  let reset=advance_orbit(&mut a,125,789,60);assert_eq!(reset.last,60);
 }
 #[test]fn original_ring_outward_catch_up_and_nonfinite_guard(){
  let mut p=OrbitState::new(1,2,3);p.radius=30.;p.radius_to=40.;p.angle=0.;p.height=20.;p.wave=0.;p.jitter=0.;
  let at=[10.,60.,20.];
  assert_eq!(p.goal(at,at),Some(([50.,80.,20.],false)));
  assert_eq!(p.goal(at,[10.,60.,30.]),Some(([10.,80.,60.],false)));
  assert_eq!(p.goal(at,[10.,60.,55.]),Some(([40.,80.,20.],false)));
  assert_eq!(p.goal(at,[10.,60.,100.]),Some(([10.,80.,60.],false)));
  assert_eq!(p.goal(at,[190.,60.,20.]),Some(([10.,86.,20.],true)));
  assert!(p.goal(at,[f64::NAN,0.,0.]).is_none());
 }
 #[test]fn mounted_formation_uses_target_and_keeps_real_target_live(){
  assert_eq!(orbit_leader(1,Some(2),false),Some(1));
  assert_eq!(orbit_leader(1,Some(2),true),Some(2));
  assert_eq!(orbit_leader(1,None,true),None);
  let at=[0.,64.,0.];
  let p=rider_goal(at,[50.,94.,0.]);
  assert!((p[0]-40.).abs()<1e-9);assert_eq!(p[1],94.);
  assert!(super::super::dist2(at,p)<=2500.+1e-8);
  let p=rider_goal(at,[10.,140.,20.]);
  assert!(super::super::dist2(at,p)<=2500.+1e-8);
  assert_eq!(p[1],112.);
 }
 #[test]fn vertical_search_bounded_source_preference(){
  assert_eq!(y_candidates(60.8,0,120,false).collect::<Vec<_>>(),vec![60,61,59,62,58,64,56,68,52]);
  assert_eq!(y_candidates(60.8,0,120,true).collect::<Vec<_>>(),vec![60,59,61,58,62,56,64,52,68]);
  assert_eq!(y_candidates(127.,6,120,true).collect::<Vec<_>>(),vec![120,119,118,116,112]);
  assert_eq!(y_candidates(-100.,-58,314,false).collect::<Vec<_>>(),vec![-58,-57,-56,-54,-50]);
  assert_eq!(swept_orbit_box([0.,60.,0.],[2.,61.,-1.],4.5),[-1.375,60.,-2.375,3.375,65.5,1.375]);
 }
}

#[cfg(test)]
mod attack_hover_tests{
 use super::*;
 #[test]fn source_ground_lift_and_separate_hover_window(){
  assert_eq!(hover_anchor([1.,64.,2.],true),Some([1.,74.,2.]));
  assert_eq!(hover_anchor([1.,64.,2.],false),Some([1.,64.,2.]));
  assert_eq!((THUNDER_HOVER,METEOR_HOVER),(110,20));
  assert!(hover_active(100,210,200)&&hover_active(100,210,209));
  assert!(!hover_active(100,210,210)&&!hover_active(100,210,99));
  assert!(hover_anchor([f64::NAN,64.,0.],true).is_none());
 }
 #[test]fn anchor_bob_holds_horizontal_position(){
  for n in 0..1000{let q=hover_goal([7.,64.,-3.],n);assert_eq!((q[0],q[2]),(7.,-3.));assert!((q[1]-64.).abs()<=0.25);}
 }
 #[test]fn bounded_movement_and_swept_rider_clearance(){
  for n in 1..=5{let a=hover_delta([0.;3],[0.,10.,0.],n).unwrap();assert!((a[1]-0.12*f64::from(n)).abs()<1e-9);}
  assert_eq!(hover_delta([0.;3],[0.,0.05,0.],5),Some([0.,0.05,0.]));
  assert!(hover_delta([0.;3],[f64::NAN,0.,0.],5).is_none());
  assert_eq!(swept_orbit_box([0.,64.,0.],[0.,64.6,0.],4.5),[-1.375,64.,-1.375,1.375,69.1,1.375]);
 }
 #[test]fn turn_uses_source_shortest_arc_and_max_step(){
  assert_eq!(angular_step(179.,-179.,10.),181.);
  assert_eq!(angular_step(-179.,179.,10.),-181.);
  assert_eq!(angular_step(0.,135.,10.),10.);
  assert_eq!(angular_step(0.,-80.,6.),-6.);
 }
}

#[cfg(test)]
mod meteor_flight_tests{
 use super::*;
 #[test]fn source_muzzle_respects_actual_look_width_and_scale(){
  let at=meteor_spawn([1.,20.,3.],[0.,0.,1.],2.75,1.).unwrap();assert_eq!(at,[1.,19.,12.15]);
  let at=meteor_spawn([0.,10.,0.],[2.,0.,0.],1.,2.).unwrap();assert_eq!(at,[16.,8.,0.]);
  assert!(meteor_spawn([0.;3],[0.;3],2.75,1.).is_none());assert!(meteor_spawn([0.;3],[0.,0.,1.],1.,f64::NAN).is_none());
 }
 #[test]fn fixed_mid_body_aim_and_source_speed(){
  assert_eq!(meteor_aim([4.,60.,9.],2.),Some([4.,61.,9.]));
  let v=meteor_velocity([0.;3],[3.,4.,0.]).unwrap();assert!((v[0]-1.08).abs()<1e-9&&(v[1]-1.44).abs()<1e-9);assert!((v.iter().map(|x|x*x).sum::<f64>().sqrt()-1.8).abs()<1e-9);
  assert!(meteor_velocity([0.;3],[0.;3]).is_none());
 }
 #[test]fn arrival_uses_source_strict_radius_and_no_retarget(){
  assert_eq!(meteor_step([7.2,0.,0.],[9.,0.,0.],[9.8,0.,0.],5,10),MeteorStep::Arrive);
  assert_eq!(meteor_step([7.2,0.,0.],[9.,0.,0.],[10.,0.,0.],5,10),MeteorStep::Travel);
  assert_eq!(meteor_step([0.;3],[1.8,0.,0.],[40.,0.,0.],5,6),MeteorStep::Travel);
 }
 #[test]fn native_impact_and_fixed_point_share_one_bounded_receipt(){
  let mut done=HashMap::new();assert!(accept_meteor_impact(&mut done,1,5));assert!(!accept_meteor_impact(&mut done,1,6));assert!(!accept_meteor_impact(&mut done,0,6));
  assert_eq!(done[&1],125);done.retain(|_,end|*end>125);assert!(accept_meteor_impact(&mut done,1,125));
  for i in 2..=96{assert!(accept_meteor_impact(&mut done,i,125));}assert!(!accept_meteor_impact(&mut done,97,125));
 }
 #[test]fn portal_or_other_external_movement_does_not_reset_velocity_and_lifetime_is_bounded(){
  assert_eq!(meteor_step([0.;3],[20.,0.,0.],[20.,0.,0.],0,1),MeteorStep::ExternalMove);
  assert_eq!(meteor_step([0.;3],[0.;3],[4.,0.,0.],10,9),MeteorStep::Expire);
  assert_eq!(meteor_step([0.;3],[0.;3],[4.,0.,0.],10,110),MeteorStep::Expire);
  assert_eq!(meteor_step([0.;3],[f64::NAN,0.,0.],[4.,0.,0.],10,11),MeteorStep::Expire);
 }
}
