//! Short-lived, genuinely registered combat entities. Electric-phase follows
//! the held blade and applies the actual status; electric-area uses the source
//! zone effect. Null's charged black hole uses a bounded 140-tick physical pull.
use mod_api::*;
use std::{collections::{HashMap,HashSet,VecDeque},sync::{Arc,Mutex}};
pub const PHASE:&str="annoying_villagers_nclr:electric_phase";
pub const AREA:&str="annoying_villagers_nclr:electric_area";
pub const HOLE:&str="annoying_villagers_nclr:black_hole";
const BLADE:&str="annoying_villagers_nclr:thunder_diamond_blade";
const EFFECT:&str="annoying_villagers_nclr:electrify";
const NULL:&str=super::null_weapons::NULL;
const TAG:&str="av_hazard_v1_";
const MAX_ELECTRIC:usize=64;
const MAX_HOLES:usize=8;
pub fn controlled(k:&str)->bool{matches!(k,PHASE|AREA|HOLE|super::transport::KIND|super::snake::KIND|super::earth::WALL|super::earth::FLOAT|super::earth::SHOT|super::earth::SHOCK)}
type V=[f64;3];
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn len(v:V)->f64{v.into_iter().map(|x|x*x).sum::<f64>().sqrt()}
fn scale(v:V,f:f64)->V{v.map(|x|x*f)}
fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn visible(h:&dyn ServerHost,l:LevelRef,a:V,b:V)->bool{l.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss)}
fn center(h:&dyn Host,e:EntityRef)->Option<V>{let p=e.position(h)?;Some([p[0],p[1]+e.dimensions(h).map(|d|d[1]/2.).unwrap_or(0.),p[2]])}
fn valid(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
 t.id()!=o.id()&&t.level(h)==o.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,o,t)&&!super::kind_of(h,t).is_some_and(|k|controlled(&k)||super::null_weapons::is_weapon(&k))
}
fn configure(h:&mut dyn ServerHost,e:EntityRef)->bool{
 let Some(m)=h.mob(e)else{return false};
 let ok=m.set_no_ai(h,true)&&e.set_no_gravity(h,true)&&e.set_no_physics(h,true)&&e.set_invulnerable(h,true);
 let _=m.set_can_pick_up_loot(h,false);let _=e.set_silent(h,true);let _=e.set_velocity(h,[0.;3]);ok
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]enum Kind{Phase,Area,Hole}
impl Kind{
 fn id(self)->&'static str{match self{Self::Phase=>PHASE,Self::Area=>AREA,Self::Hole=>HOLE}}
 fn code(self)->u8{match self{Self::Phase=>0,Self::Area=>1,Self::Hole=>2}}
 fn life(self)->i64{match self{Self::Phase=>20,Self::Area=>100,Self::Hole=>140}}
 fn pulse(self,age:i64)->bool{age==1||match self{Self::Phase=>age%7==0,Self::Area=>age%10==0,Self::Hole=>true}}
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]struct Saved{owner:u128,start:i64,kind:Kind,radius:u8}
impl Saved{
 fn tag(self)->String{format!("{TAG}{:032x}_{}_{}_{}",self.owner,self.start,self.kind.code(),self.radius)}
 fn parse(s:&str)->Option<Self>{
  let mut p=s.strip_prefix(TAG)?.split('_');let u=p.next()?;if u.len()!=32{return None}
  let owner=u128::from_str_radix(u,16).ok()?;let start=p.next()?.parse().ok()?;let kind=match p.next()?{"0"=>Kind::Phase,"1"=>Kind::Area,"2"=>Kind::Hole,_=>return None};let radius=p.next()?.parse().ok()?;
  (owner!=0&&start>=0&&p.next().is_none()&&match kind{Kind::Phase=>radius==10,Kind::Area=>(10..=30).contains(&radius),Kind::Hole=>radius==60}).then_some(Self{owner,start,kind,radius})
 }
}
fn info(h:&dyn Host,e:EntityRef)->Option<Saved>{e.tags(h)?.iter().find_map(|s|Saved::parse(s)).filter(|s|super::kind_of(h,e).as_deref()==Some(s.kind.id()))}
fn body(h:&mut dyn ServerHost,o:EntityRef,k:Kind,at:V,r:f64)->Option<(EntityRef,u128)>{
 let l=o.level(h)?;let now=l.game_time(h)?;let owner=o.uuid(h)?;
 if !at.iter().all(|x|x.is_finite())||!l.is_loaded(h,at.map(|x|x.floor()as i32)){return None}
 let s=Saved{owner,start:now,kind:k,radius:(r*10.).round()as u8};if Saved::parse(&s.tag()).is_none(){return None}
 let e=l.spawn_mob(h,k.id(),at,SpawnReason::MobSummoned)?;
 if !configure(h,e)||!e.add_tag(h,&s.tag()){let _=e.discard(h);return None}
 let Some(uuid)=e.uuid(h)else{let _=e.discard(h);return None};Some((e,uuid))
}
fn sword_at(h:&dyn Host,o:EntityRef)->Option<V>{let v=o.view_vector(h)?;let eye=o.eye_position(h)?;Some([eye[0]+v[0]*0.85,eye[1]+v[1]*0.85-0.55,eye[2]+v[2]*0.85])}
fn holding(h:&dyn Host,o:EntityRef)->bool{super::skills::stack_is(h,o,EquipmentSlot::MainHand,BLADE)||super::skills::stack_is(h,o,EquipmentSlot::OffHand,BLADE)}
#[derive(Default)]struct Bodies{entries:HashMap<u32,u128>,loaded:VecDeque<u32>}
fn enqueue(s:&Mutex<Bodies>,event:&EntityJoinLevelEvent<'_>,max:usize){if let Ok(mut s)=s.lock(){if s.loaded.len()<max*2{s.loaded.push_back(event.entity)}}}
fn register(s:&Mutex<Bodies>,h:&mut dyn ServerHost,o:EntityRef,k:Kind,at:V,r:f64,max:usize)->bool{
 if !s.lock().is_ok_and(|s|s.entries.len()<max){return false}
 let Some((e,u))=body(h,o,k,at,r)else{return false};if let Ok(mut s)=s.lock(){if s.entries.len()<max{s.entries.insert(e.id(),u);return true}}
 let _=e.discard(h);false
}
fn load(s:&Mutex<Bodies>,h:&mut dyn ServerHost,max:usize,accept:impl Fn(Kind)->bool){
 let q=s.lock().map(|mut s|{let n=s.loaded.len().min(12);s.loaded.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();
 for id in q{let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).is_some_and(|k|[Kind::Phase,Kind::Area,Kind::Hole].into_iter().any(|v|accept(v)&&k==v.id())))else{continue};let Some(u)=e.uuid(h)else{continue};
  if s.lock().is_ok_and(|s|s.entries.get(&id)==Some(&u)){continue}
  let ok=info(h,e).is_some_and(|a|accept(a.kind)&&e.level(h).and_then(|l|l.game_time(h)).is_some_and(|n|n>=a.start&&n-a.start<a.kind.life()));
  if !ok||!configure(h,e)||!s.lock().is_ok_and(|mut s|{if s.entries.len()>=max{false}else{s.entries.insert(id,u);true}}){let _=e.discard(h);}
 }
}
fn forget(s:&Mutex<Bodies>,h:&mut dyn ServerHost,id:u32,e:Option<EntityRef>){if let Some(e)=e{let _=e.discard(h);}if let Ok(mut s)=s.lock(){s.entries.remove(&id);}}
#[derive(Clone,Default)]pub struct Electric{bodies:Arc<Mutex<Bodies>>,spark:Arc<Mutex<Option<ParticleKey>>>}
impl Electric{
 pub fn reset(&self){if let Ok(mut s)=self.bodies.lock(){*s=Bodies::default()}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut k)=self.spark.lock(){*k=Some(r.particle_key("minecraft:electric_spark"));}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if matches!(e.kind,PHASE|AREA){enqueue(&self.bodies,e,MAX_ELECTRIC)}}
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h=&mut **h;if e.click.stack.item().id(h)!=BLADE{return None}
  *e.cancellation_result=InteractionResult::SuccessServer;if e.click.hand!=Hand::Main{return Some(Flow::Cancel)}
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Some(Flow::Cancel)};
  let o=p.entity();if !holding(h,o)||p.game_mode(h)==Some(GameMode::Spectator)||p.has_item_cooldown(h,BLADE)==Some(true){return Some(Flow::Cancel)}
  let (Some(l),Some(at),Some(living),Some(eye))=(o.level(h),sword_at(h,o),h.living(o),o.eye_position(h))else{return Some(Flow::Cancel)};
  if !visible(h,l,eye,at)||!register(&self.bodies,h,o,Kind::Phase,at,1.,MAX_ELECTRIC){return Some(Flow::Cancel)}
  let _=p.set_item_cooldown(h,BLADE,300);let _=living.hurt_and_break(h,EquipmentSlot::MainHand,1);let _=living.swing(h,Hand::Main,true);
  Some(Flow::Cancel)
 }
 pub fn areas(&self,h:&mut dyn ServerHost,o:EntityRef,locations:Vec<(V,f64)>){
  let Some(u)=o.known_uuid(h)else{return};
  let entries=self.bodies.lock().map(|s|s.entries.clone()).unwrap_or_default();
  for (id,uuid) in entries{if let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)){if info(h,e).is_some_and(|a|a.owner==u&&a.kind==Kind::Area){forget(&self.bodies,h,id,Some(e));}}}
  for (at,r) in locations.into_iter().take(21){if !register(&self.bodies,h,o,Kind::Area,at,r,MAX_ELECTRIC){break}}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  load(&self.bodies,h,MAX_ELECTRIC,|k|k!=Kind::Hole);
  let entries=self.bodies.lock().map(|s|s.entries.clone()).unwrap_or_default();
  let key=self.spark.lock().ok().and_then(|k|*k);let mut damaged=HashSet::new();let mut budget=96u16;
  let mut entries:Vec<_>=entries.into_iter().collect();entries.sort_by_key(|x|x.0);if !entries.is_empty(){let i=(tick/5) as usize%entries.len();entries.rotate_left(i)}
  for (id,uuid) in entries{
   let e=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&matches!(super::kind_of(h,*e).as_deref(),Some(PHASE|AREA)));
   let active=e.and_then(|e|{let s=info(h,e)?;let l=e.level(h)?;let age=l.game_time(h)?.saturating_sub(s.start);if age<=0{return Some(())}if age>s.kind.life(){return None}
    let o=h.entity_by_uuid(EntityUuid(s.owner)).filter(|o|o.level(h)==Some(l)&&o.is_alive(h)==Some(true))?;
    let at=if s.kind==Kind::Phase{if !holding(h,o){return None}let at=sword_at(h,o)?;if !l.is_loaded(h,at.map(|x|x.floor()as i32))||!visible(h,l,o.eye_position(h)?,at){return None}if !e.teleport_to(h,at,None){return None}at}else{e.position(h)?};
    let r=f64::from(s.radius)/10.;let (dy,top,dur,amp)=if s.kind==Kind::Phase{(0.25,1.75,20,0)}else{(1.,2.5,12,2)};
    if age==1&&s.kind==Kind::Phase{let _=l.play_sound(h,"annoying_villagers_nclr:electrify",at,SoundSource::Neutral,0.6,1.);}
    if age%if s.kind==Kind::Phase{10}else{5}==0{if let Some(k)=key{let _=l.send_particles(h,&ParticleOptions::simple(k),None,[at[0],at[1]+0.2,at[2]],[r*0.6,0.25,r*0.6],0.,if s.kind==Kind::Phase{1}else{4});}}
    if s.kind.pulse(age)&&budget>0{if let Some(es)=l.entities_in(h,[at[0]-r,at[1]-dy,at[2]-r],[at[0]+r,at[1]+top,at[2]+r]){
      for t in es.into_iter().take(24){if budget==0{break}if !valid(h,o,t)||!center(h,t).is_some_and(|p|visible(h,l,[at[0],at[1]+0.2,at[2]],p))||!damaged.insert((s.owner,t.id(),s.kind.code())){continue}
       budget-=1;if s.kind==Kind::Area{let _=t.set_velocity(h,[0.;3]);}super::story::effect(h,t,EFFECT,dur,amp);
      }
    }}
    if age>=s.kind.life(){None}else{Some(())}
   });
   if active.is_none(){forget(&self.bodies,h,id,e);}
  }
 }
}
const CHARGE:i64=60;
const RELEASE:i64=30;
#[derive(Clone,Copy)]struct Charge{uuid:u128,target:u128,start:i64,hit:bool,cast:bool,critical:bool,particle_mask:u16}
#[derive(Default)]struct HoleState{charges:HashMap<u32,Charge>,next:HashMap<u128,i64>}
#[derive(Default)]pub struct NullHole{bodies:Mutex<Bodies>,state:Mutex<HoleState>,smoke:Mutex<Vec<ParticleKey>>}
// Source timed radial convergence, using the current portal provider.
fn charge_burst(age:i64)->Option<(u16,i32,f64,f64)>{
 let i=[1,4,8,12,16,20,24,28].iter().position(|&t|t==age)?;
 let progress=(age as f64/36.).clamp(0.,1.);
 Some((1<<i,12+(progress*12.)as i32,5.-3.75*progress,0.12+0.08*progress))
}
fn charge_direction(h:&dyn Host,o:EntityRef,look:V)->[f64;2]{
 if let Some(yaw)=o.body_yaw(h).filter(|v|v.is_finite()){let a=f64::from(yaw).to_radians();return [-a.sin(),a.cos()]}
 let n=look[0].hypot(look[2]);if n>1e-6{[look[0]/n,look[2]/n]}else{[0.,1.]}
}
fn charge_particles(h:&mut dyn ServerHost,l:LevelRef,key:ParticleKey,hand:V,age:i64,count:i32,radius:f64,pull:f64){
 let points=l.with_random(h,|r|(0..count).map(|_|{
  let theta=std::f64::consts::TAU*r.next_double();let y=2.*r.next_double()-1.;let rad=(1.-y*y).max(0.).sqrt();
  [radius*rad*theta.cos(),radius*y,radius*rad*theta.sin()]
 }).collect::<Vec<V>>()).unwrap_or_default();
 let options=ParticleOptions::simple(key);
 for offset in points{let _=l.send_particles(h,&options,None,add(hand,offset),scale(offset,-pull),1.,0);}
 if age==28{let _=l.play_sound(h,"minecraft:entity.firework_rocket.blast",hand,SoundSource::Hostile,0.7,0.7);}
}
fn pull(v:V,delta:V,r:f64,item:bool)->Option<V>{
 let d=len(delta);if !d.is_finite()||d<=1e-5||d>r{return None}let closeness=1.-(d/r).clamp(0.,1.);
 let strength=0.075*if item{1.15+closeness}else{1.+closeness*0.75};let speed=if item{1.35}else{1.15};
 let next=add(scale(v,if item{0.965}else{0.985}),scale(delta,strength/d));let mag=len(next);if !mag.is_finite(){return None}Some(if mag>speed{scale(next,speed/mag)}else{next})
}
impl NullHole{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=HoleState::default()}if let Ok(mut s)=self.bodies.lock(){*s=Bodies::default()}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut k)=self.smoke.lock(){*k=["minecraft:large_smoke","minecraft:portal","minecraft:smoke"].into_iter().map(|k|r.particle_key(k)).collect();}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==HOLE{enqueue(&self.bodies,e,MAX_HOLES)}else if e.kind==NULL{if let Ok(mut s)=self.state.lock(){s.charges.remove(&e.entity);}}}
 pub fn active(&self,h:&dyn Host,e:EntityRef)->bool{e.known_uuid(h).is_some_and(|u|self.state.lock().is_ok_and(|s|s.charges.get(&e.id()).is_some_and(|a|a.uuid==u)))}
 pub fn defend(&self,e:&LivingIncomingDamageEvent<'_>)->bool{e.kind==NULL&&!matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world")&&self.state.lock().is_ok_and(|s|s.charges.contains_key(&(e.entity as u32)))}
 pub fn engage(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
  if self.active(h,o){return true}
  let (Some(l),Some(u),Some(v),Some(p),Some(q))=(o.level(h),o.known_uuid(h),t.known_uuid(h),o.position(h),t.position(h))else{return false};
  if !valid(h,o,t)||super::dist2(p,q)>100.||!h.mob(o).is_some_and(|m|m.no_ai(h)!=Some(true))||!self.bodies.lock().is_ok_and(|s|s.entries.len()<MAX_HOLES){return false}
  let Some(now)=l.game_time(h)else{return false};let mut state=match self.state.lock(){Ok(s)=>s,Err(_)=>return false};
  if state.charges.len()>=MAX_HOLES{return false}
  // Source ultimate selection is probabilistic. Delay first use and bound
  // subsequent selection so eight simultaneous bosses remain mobile-safe.
  if state.next.len()>128{state.next.retain(|_,end|*end>now);}
  let ready=state.next.entry(u).or_insert(now+100);if *ready>now{return false}
  *ready=now+20;drop(state);if !l.with_random(h,|r|r.next_float()<0.075).unwrap_or(false){return false}
  let critical=l.with_random(h,|r|r.next_float()<0.3).unwrap_or(false);
  if !self.state.lock().is_ok_and(|mut state|{if state.charges.len()>=MAX_HOLES{false}else{state.next.insert(u,now+300);state.charges.insert(o.id(),Charge{uuid:u,target:v,start:now,hit:false,cast:false,critical,particle_mask:0});true}}){return false}
  super::poses::send(h,o,super::poses::NULL_CHARGE);let _=o.play_sound(h,"minecraft:entity.wither.ambient",1.2,0.6);true
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  load(&self.bodies,h,MAX_HOLES,|k|k==Kind::Hole);
  let keys=self.smoke.lock().map(|k|k.clone()).unwrap_or_default();
  let charges=self.state.lock().map(|s|s.charges.clone()).unwrap_or_default();
  for (id,mut a) in charges{
   let owner=h.entity(id).filter(|e|e.known_uuid(h)==Some(a.uuid)&&e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(NULL));
   let keep=owner.and_then(|o|{
    let l=o.level(h)?;let age=l.game_time(h)?.saturating_sub(a.start);if age>=CHARGE||age<0{return None}
    if !h.mob(o).is_some_and(|m|m.no_ai(h)!=Some(true)){return None}
    if let Some(m)=h.mob(o){let _=m.stop(h);let _=m.set_target(h,None);}let _=o.set_velocity(h,[0.;3]);
    let target=h.entity_by_uuid(EntityUuid(a.target)).filter(|t|valid(h,o,*t));
    let eye=o.eye_position(h)?;let at=o.position(h)?;let dir=o.view_vector(h)?;let facing=charge_direction(h,o,dir);
    let actor_scale=h.living(o).and_then(|v|v.attribute_value(h,"minecraft:scale")).unwrap_or(1.).clamp(0.3,4.);
    let to=target.and_then(|t|center(h,t));
    if let Some(p)=to{if let Some(m)=h.mob(o){let _=m.look_at(h,p);}}
    if let Some((bit,count,radius,pull))=charge_burst(age){
     if a.particle_mask&bit==0{
      a.particle_mask|=bit;
      if let (Some(k),Some(hand))=(keys.get(1),super::rig_hitbox::null_hand(age as f32,at,facing,actor_scale)){
       charge_particles(h,l,*k,hand,age,if age==28{count*2}else{count},radius,pull);
      }
     }
    }
    if (22..38).contains(&age)&&!a.hit{
     if let (Some(t),Some(p))=(target,to){
      if visible(h,l,eye,p)&&t.bounding_box(h).is_some_and(|bb|super::rig_hitbox::null_elbow(age as f32,at,facing,actor_scale,bb)){
       let damage=h.living(o).and_then(|l|l.attribute_value(h,"minecraft:attack_damage")).unwrap_or(12.).clamp(1.,40.) as f32*1.5*if a.critical{1.5}else{1.};
       if t.hurt(h,"minecraft:mob_attack",damage,Some(o),Some(o))==Some(true){a.hit=true;}
      }
     }
    }
    if age>=RELEASE&&!a.cast{
     a.cast=true;
     let hand=super::rig_hitbox::null_hand(36.,at,facing,actor_scale)?;
     if !visible(h,l,eye,hand)||!l.is_loaded(h,hand.map(|x|x.floor()as i32)){return Some(())}
     let desired=to.filter(|_|target.and_then(|t|t.position(h)).is_some_and(|p|super::dist2(p,at)<=100.)).unwrap_or_else(||add(hand,scale(dir,4.)));
     let hit=l.clip(h,hand,desired,ClipBlock::Collider,ClipFluid::None)?;
     let delta=sub(desired,hand);let n=len(delta);
     let at=if hit.miss{desired}else if n<=0.001{hit.location}else{sub(hit.location,scale(delta,0.35/n))};
     if register(&self.bodies,h,o,Kind::Hole,at,6.,MAX_HOLES){
      let _=l.play_sound(h,"minecraft:entity.wither.break_block",at,SoundSource::Hostile,1.,0.5);
      if let Some(k)=keys.first(){let _=l.send_particles(h,&ParticleOptions::simple(*k),None,at,[0.8;3],0.18,48);}
      if let Some(k)=keys.get(1){let _=l.send_particles(h,&ParticleOptions::simple(*k),None,at,[1.4;3],0.12,64);}
     }
    }Some(())
   });
   if let Ok(mut s)=self.state.lock(){if keep.is_some(){s.charges.insert(id,a);}else{s.charges.remove(&id);}}if keep.is_none(){if let Some(o)=owner{super::poses::send(h,o,super::poses::CLEAR);}}
  }
  let entries=self.bodies.lock().map(|s|s.entries.clone()).unwrap_or_default();let mut budget=96u16;
  let mut entries:Vec<_>=entries.into_iter().collect();entries.sort_by_key(|x|x.0);if !entries.is_empty(){let n=entries.len();entries.rotate_left(tick as usize%n)}
  for (id,uuid) in entries{
   let body=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&super::kind_of(h,*e).as_deref()==Some(HOLE));
   let keep=body.and_then(|e|{let s=info(h,e)?;let l=e.level(h)?;let age=l.game_time(h)?.saturating_sub(s.start);if age<=0{return Some(())}if age>=Kind::Hole.life(){return None}
    let o=h.entity_by_uuid(EntityUuid(s.owner)).filter(|o|o.level(h)==Some(l)&&o.is_alive(h)==Some(true))?;
    let at=e.position(h)?;let r=6.;if age%2==0&&age<100{for k in &keys{let _=l.send_particles(h,&ParticleOptions::simple(*k),None,at,[1.8;3],0.04,4);}}
    if budget>0{if let Some(entities)=l.entities_in(h,at.map(|x|x-r),at.map(|x|x+r)){
     for t in entities.into_iter().take(48){if budget==0{break}
      let is_item=super::kind_of(h,t).as_deref()==Some("minecraft:item")&&h.item_entity(t).is_some();if !is_item&&!valid(h,o,t){continue}
      let Some(p)=center(h,t)else{continue};if !visible(h,l,at,p){continue}let d=sub(at,p);let Some(v)=t.velocity(h).and_then(|v|pull(v,d,r,is_item))else{continue};
      budget-=1;let _=t.set_velocity(h,v);
      if !is_item{let _=t.reset_fall_distance(h);if len(d)<=2.{let _=t.hurt(h,"minecraft:indirect_magic",2.,Some(e),Some(o));}}
     }
    }}Some(())
   });
   if keep.is_none(){forget(&self.bodies,h,id,body);}
  }
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn source_zone_pulses_and_save(){for (k,r,life)in [(Kind::Phase,10,20),(Kind::Area,15,100),(Kind::Hole,60,140)]{let s=Saved{owner:5,start:40,kind:k,radius:r};assert_eq!(Saved::parse(&s.tag()),Some(s));assert_eq!(k.life(),life);assert!(k.pulse(1))}assert!(Kind::Phase.pulse(7));assert!(!Kind::Phase.pulse(8));assert!(Kind::Area.pulse(10));assert_eq!((RELEASE,CHARGE),(30,60));}
 #[test]fn original_charge_hooks_and_count(){
  assert_eq!((0..60).filter(|&t|charge_burst(t).is_some()).collect::<Vec<_>>(),vec![1,4,8,12,16,20,24,28]);
  let (bit,count,r,p)=charge_burst(28).unwrap();assert_eq!((bit,count),(128,21));
  assert!(r<5.&&r>1.25&&p>0.12&&p<0.2);assert!(charge_burst(30).is_none());
 }
 #[test]fn black_hole_pull_is_bounded_and_preserves_real_item(){assert_eq!(pull([0.;3],[7.,0.,0.],6.,false),None);assert_eq!(pull([0.;3],[0.;3],6.,true),None);assert!(pull([0.;3],[1.,0.,0.],6.,false).unwrap()[0]>0.075);assert!(len(pull([10.,0.,0.],[1.,0.,0.],6.,false).unwrap())<=1.150001);assert!(len(pull([10.,0.,0.],[1.,0.,0.],6.,true).unwrap())<=1.350001);}
}
