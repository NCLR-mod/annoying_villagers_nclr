use mod_api::*;
use std::{collections::VecDeque,sync::Mutex};
const EFFECT:&str="annoying_villagers_nclr:electrify";
fn mix(mut v:u64)->u64{v^=v>>30;v=v.wrapping_mul(0xbf58476d1ce4e5b9);v^=v>>27;v=v.wrapping_mul(0x94d049bb133111eb);v^(v>>31)}
pub fn should(h:&dyn Host,e:&mut ShouldApplyEffectTickThisTickEvent){if e.effect.id(h)==EFFECT{e.apply=true;}}
#[derive(Default)]
pub struct Electrify{stops:Mutex<VecDeque<(u32,u128)>>}
impl Electrify{
 pub fn reset(&self){if let Ok(mut q)=self.stops.lock(){q.clear();}}
 pub fn observe(&self,h:&dyn Host,e:&mut ApplyEffectTickEvent<'_>){
    if e.effect.id(h)!=EFFECT{return;}
    let Some(now)=h.level(e.dimension).and_then(|l|l.game_time(h))else{if e.amplifier>1{e.hurt("minecraft:generic",5.);}return;};
    let now=now as u64;let holder=e.holder.entity();let id=u64::from(holder.id());
    let roll=mix(now^id.wrapping_mul(0x9e3779b97f4a7c15));
    if e.amplifier>1||roll%10==0{e.hurt("minecraft:generic",if e.amplifier>1{5.}else{0.2});}
    // Older NCLR effect callbacks are read-only. Resolve the same living
    // entity on the writable server tick, with identity and effect checks.
    if e.entity.is_some()&&now%20==0&&(roll>>12)%10<3{
     if let Some(uuid)=holder.known_uuid(h){if let Ok(mut q)=self.stops.lock(){if q.len()<64&&!q.contains(&(holder.id(),uuid)){q.push_back((holder.id(),uuid));}}}
    }
 }
 pub fn flush(&self,h:&mut dyn ServerHost){
    let queued=self.stops.lock().map(|mut q|q.drain(..).collect::<Vec<_>>()).unwrap_or_default();
    let Some(key)=h.effect_key(EFFECT)else{return};
    for (id,uuid) in queued{
     let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&e.is_alive(h)==Some(true))else{continue};
     if !h.living(e).is_some_and(|l|l.effect(h,key).is_some()){continue}
     if let Some(m)=h.mob(e){let _=m.stop(h);let _=e.set_velocity(h,[0.;3]);}
    }
 }
}
