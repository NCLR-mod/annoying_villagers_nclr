//! Ground Stuck: real status, grounded persistent anchor, doubled damage and
//! source hammer knockout into a real moving entity. In Horizon we keep the
//! feet safely at the support top instead of putting the body inside a solid.
use mod_api::*;
use std::{collections::{HashMap,HashSet,VecDeque},sync::Mutex};
pub const EFFECT:&str="annoying_villagers_nclr:ground_stuck";
const HAMMER:&str="annoying_villagers_nclr:obsidian_sledgehammer";
const MARK:&str="av_ground_anchor_v1_";
const MAX:usize=32;
#[derive(Clone,Copy)]struct Anchor{uuid:u128,level:LevelRef,at:[f64;3],amp:i32}
#[derive(Clone)]struct Knock{uuid:u128,source:u128,level:LevelRef,start:u64,last:[f64;3],hit:HashSet<u32>}
#[derive(Clone,Copy)]struct Hit{victim:u32,uuid:u128,attacker:u32,amp:i32}
#[derive(Default)]struct State{active:HashMap<u32,Anchor>,seen:HashMap<u32,(u128,i32)>,hits:Vec<Hit>,knocked:HashMap<u32,Knock>,cleanup:VecDeque<u32>}
#[derive(Default)]pub struct GroundStuck{state:Mutex<State>,particles:Mutex<Option<ParticleKey>>}
fn chance(amp:i32)->f32{(0.35/(amp.clamp(0,255)as f32+1.)).max(0.03)}
fn record(dim:&str,p:[f64;3])->String{let a=p.map(|v|(v*1000.).round()as i64);format!("{MARK}{dim}|{}|{}|{}",a[0],a[1],a[2])}
fn parse(s:&str,dim:&str)->Option<[f64;3]>{
 let mut it=s.strip_prefix(MARK)?.split('|');if it.next()?!=dim{return None}
 let p=[it.next()?.parse::<i64>().ok()?,it.next()?.parse::<i64>().ok()?,it.next()?.parse::<i64>().ok()?];
 (it.next().is_none()&&p.iter().all(|v|v.unsigned_abs()<=30_000_000_000)).then_some(p.map(|v|v as f64/1000.))
}
fn surface(h:&dyn Host,l:LevelRef,p:[f64;3])->Option<[f64;3]>{
 let r=l.clip(h,[p[0],p[1]+0.35,p[2]],[p[0],p[1]-1.5,p[2]],ClipBlock::Collider,ClipFluid::None)?;
 if r.miss||r.inside||r.face!=BlockFace::Up||!l.is_loaded(h,r.block)||p[1]-r.location[1]>1.5{return None}
 Some([p[0],r.location[1]+0.02,p[2]])
}
fn marker(h:&dyn Host,e:EntityRef,dim:&str)->Option<[f64;3]>{e.tags(h)?.iter().find_map(|s|parse(s,dim))}
fn flag(h:&dyn Host,e:EntityRef)->bool{h.effect_key(EFFECT).zip(h.living(e)).is_some_and(|(k,l)|l.effect(h,k).is_some())}
pub fn clear(h:&mut dyn ServerHost,e:EntityRef){
 for t in e.tags(h).unwrap_or_default().iter().filter(|t|t.starts_with(MARK)){let _=e.remove_tag(h,t);}
 if let (Some(k),Some(l))=(h.effect_key(EFFECT),h.living(e)){if l.effect(h,k).is_some(){let _=l.remove_effect(h,k);}}
}
pub fn apply(h:&mut dyn ServerHost,e:EntityRef,amp:i32){if !super::skills::safe_target(h,e){return}if let (Some(l),Some(k))=(h.living(e),h.effect_key(EFFECT)){let _=l.add_effect(h,&ActiveEffect::new(k,160,amp.clamp(0,5),false,false,false));}}
pub fn should(h:&dyn Host,e:&mut ShouldApplyEffectTickThisTickEvent){if e.effect.id(h)==EFFECT{e.apply=true}}
impl GroundStuck{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.loaded_from_disk{if let Ok(mut s)=self.state.lock(){if s.cleanup.len()<128{s.cleanup.push_back(e.entity);}}}}
 pub fn removed(&self,h:&mut dyn ServerHost,e:&MobEffectRemoveEvent){if e.effect.id(h)!=EFFECT||e.cancelled{return}let t=e.entity.entity();for tag in t.tags(h).unwrap_or_default().iter().filter(|s|s.starts_with(MARK)){let _=t.remove_tag(h,tag);}if let Ok(mut s)=self.state.lock(){s.active.remove(&t.id());}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut p)=self.particles.lock(){*p=Some(r.particle_key("minecraft:ash"));}}
 pub fn observe(&self,h:&dyn Host,e:&mut ApplyEffectTickEvent<'_>){
  if e.effect.id(h)!=EFFECT{return}let t=e.holder.entity();let Some(uuid)=t.known_uuid(h)else{return};
  if let Ok(mut s)=self.state.lock(){if s.knocked.contains_key(&t.id()){e.keep=false;return}if s.seen.len()<MAX||s.seen.contains_key(&t.id()){s.seen.insert(t.id(),(uuid,e.amplifier));}if s.active.get(&t.id()).is_some_and(|a|a.uuid==uuid){e.set_delta_movement([0.;3]);e.stop_navigation();}}
 }
 pub fn anchored(&self,id:u32)->bool{self.state.lock().is_ok_and(|s|s.active.contains_key(&id))}
 pub fn pre(&self,e:&mut LivingDamagePreEvent<'_>){
  if e.container.new_damage()<=0.||matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world"){return}
  if let Ok(mut s)=self.state.lock(){if let Some(a)=s.active.get(&(e.entity as u32)).copied(){let damage=e.container.new_damage()*2.;if damage.is_finite(){e.container.set_new_damage(damage);}
   if s.hits.len()<64{s.hits.push(Hit{victim:e.entity as u32,uuid:a.uuid,attacker:e.source.causing.max(0)as u32,amp:a.amp});}
  }}
 }
 pub fn pearl(&self,h:&mut dyn ServerHost,e:&EnderPearlTeleportEvent<'_>){if e.cancelled{return}if flag(h,e.owner){clear(h,e.owner);if let Ok(mut s)=self.state.lock(){s.active.remove(&e.owner.id());}}}
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  let (seen,mut anchors,hits,mut knocks,cleanup)=if let Ok(mut s)=self.state.lock(){let n=s.cleanup.len().min(12);(std::mem::take(&mut s.seen),s.active.clone(),std::mem::take(&mut s.hits),std::mem::take(&mut s.knocked),s.cleanup.drain(..n).collect::<Vec<_>>())}else{return};
  for id in cleanup{if let Some(t)=h.entity(id){if t.tags(h).is_some_and(|v|v.iter().any(|x|x.starts_with(MARK)))&&!flag(h,t){clear(h,t);}}}
  // A hammer hit can release the target as a physical launched body.
  for hit in hits{let Some(a)=anchors.get(&hit.victim).copied().filter(|a|a.uuid==hit.uuid)else{continue};
   let Some(t)=h.entity(hit.victim).filter(|t|t.known_uuid(h)==Some(hit.uuid)&&t.is_alive(h)==Some(true)&&flag(h,*t))else{continue};
   let attacker=h.entity(hit.attacker).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==Some(a.level)&&super::skills::stack_is(h,*o,EquipmentSlot::MainHand,HAMMER));
   let roll=a.level.with_random(h,|r|r.next_float()).unwrap_or(1.);
   if let Some(o)=attacker.filter(|_|roll<chance(hit.amp)){let (Some(at),Some(u))=(t.position(h),o.uuid(h))else{continue};let yaw=o.rotation(h).unwrap_or([0.,0.])[0]as f64;let ang=yaw.to_radians();clear(h,t);let _=t.set_velocity(h,[-ang.sin()*3.,1.3,ang.cos()*3.]);anchors.remove(&hit.victim);
    if knocks.len()<MAX{knocks.insert(t.id(),Knock{uuid:a.uuid,source:u,level:a.level,start:tick,last:at,hit:HashSet::new()});}
    super::poses::send(h,t,super::poses::STUN_DOWN);
   }else if super::kind_of(h,t).is_some_and(|k|super::rig_stun::supported(&k)){super::poses::send(h,t,if tick&1==0{super::poses::STUN_LEFT}else{super::poses::STUN_RIGHT});}
  }
  let mut next=HashMap::new();
  let pending=anchors.iter().map(|(&id,a)|(id,(a.uuid,a.amp))).chain(seen.into_iter()).collect::<HashMap<_,_>>();
  for (id,(uuid,amp)) in pending{
   let Some(t)=h.entity(id).filter(|t|t.known_uuid(h)==Some(uuid)&&t.is_alive(h)==Some(true))else{continue};
   if knocks.contains_key(&id)||!flag(h,t)||!super::skills::safe_target(h,t)||t.vehicle(h).is_some(){clear(h,t);continue}
   let (Some(l),Some(p))=(t.level(h),t.position(h))else{continue};let Some(dim)=l.dimension().id(h)else{continue};
   let old=anchors.get(&id).copied().filter(|a|a.uuid==uuid&&a.level==l);
   let saved=marker(h,t,&dim);
   let Some(at)=old.map(|a|a.at).or(saved).or_else(||surface(h,l,p))else{clear(h,t);continue};
   if t.tags(h).is_some_and(|v|v.iter().any(|tag|tag.starts_with(MARK)))&&old.is_none()&&saved.is_none(){clear(h,t);continue}
   if surface(h,l,at).is_none_or(|v|(v[1]-at[1]).abs()>0.125){clear(h,t);continue}
   let player=super::kind_of(h,t).as_deref()==Some("minecraft:player");
   if super::dist2(p,at)>if player{16.}else{6.25}{clear(h,t);continue}
   let bb=t.bounding_box(h).unwrap_or([[p[0]-0.3,p[1],p[2]-0.3],[p[0]+0.3,p[1]+1.8,p[2]+0.3]]);let b=[bb[0][0]-p[0]+at[0]+0.01,bb[0][1]-p[1]+at[1]+0.01,bb[0][2]-p[2]+at[2]+0.01,bb[1][0]-p[0]+at[0]-0.01,bb[1][1]-p[1]+at[1]-0.01,bb[1][2]-p[2]+at[2]-0.01];if l.has_collisions(h,b)!=Some(false){clear(h,t);continue}
   if old.is_none()&&saved.is_none(){
    if !t.add_tag(h,&record(&dim,at)){clear(h,t);continue}
    if let Some(k)=self.particles.lock().ok().and_then(|k|*k){let _=l.send_particles(h,&ParticleOptions::simple(k),None,at,[0.5,0.1,0.5],0.03,24);}
    if !super::kind_of(h,t).is_some_and(|k|super::rig_stun::supported(&k)){for (id,a) in [("minecraft:nausea",0),("minecraft:slowness",1),("minecraft:mining_fatigue",1)]{super::story::effect(h,t,id,40,a);}}
   }
   let _=t.set_velocity(h,[0.;3]);let _=t.reset_fall_distance(h);if super::dist2(p,at)>0.0025{if !t.teleport_to(h,at,None){clear(h,t);continue}}
   if let Some(m)=h.mob(t){let _=m.stop(h);}if tick%20==0&&super::kind_of(h,t).is_some_and(|k|super::rig_stun::supported(&k)){super::poses::send(h,t,if tick&1==0{super::poses::STUN_LEFT}else{super::poses::STUN_RIGHT});}
   next.insert(id,Anchor{uuid,level:l,at,amp});
  }
  knocks.retain(|&id,k|{
   let Some(t)=h.entity(id).filter(|t|t.known_uuid(h)==Some(k.uuid)&&t.is_alive(h)==Some(true)&&t.level(h)==Some(k.level))else{return false};let age=tick.saturating_sub(k.start);
   if age>=60||age>4&&t.on_ground(h)==Some(true){super::poses::send(h,t,super::poses::CLEAR);return false}
   let Some(pos)=t.position(h)else{return false};if let Some(m)=h.mob(t){let _=m.stop(h);}
   let v=t.velocity(h).unwrap_or([0.;3]);if super::dist2(k.last,pos)>0.01&&k.hit.len()<32{
    let lo=std::array::from_fn(|i|pos[i].min(k.last[i])-0.6);let hi=std::array::from_fn(|i|pos[i].max(k.last[i])+1.2);
    if let Some(es)=k.level.entities_in(h,lo,hi){for victim in es.into_iter().take(8){if victim.id()==t.id()||victim.known_uuid(h)==Some(k.source)||!super::skills::safe_target(h,victim)||!k.hit.insert(victim.id()){continue}let d=h.living(t).and_then(|l|l.attribute_value(h,"minecraft:attack_damage")).unwrap_or(4.);if victim.hurt(h,"minecraft:thrown",(d*0.75).max(4.)as f32,Some(t),Some(t))==Some(true){let n=v[0].hypot(v[2]).max(0.01);let _=victim.push(h,[v[0]*0.8/n,0.15,v[2]*0.8/n]);}}}
   }k.last=pos;true
  });
  if let Ok(mut s)=self.state.lock(){s.active=next;s.knocked=knocks;}
 }
}
#[test]fn source_ground_knockout_and_anchor(){assert!((chance(0)-0.35).abs()<1e-6);assert!((chance(5)-0.35/6.).abs()<1e-6);assert_eq!(chance(255),0.03);let p=[2.25,64.02,-3.1];let s=record("minecraft:overworld",p);assert_eq!(parse(&s,"minecraft:overworld"),Some(p));assert!(parse(&s,"minecraft:the_nether").is_none());}
