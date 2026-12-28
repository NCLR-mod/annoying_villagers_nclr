//! DNAx obedience from original ObedienceMobEffect. Only its actual
//! vanilla monster classes can be controlled. Native status and persistent
//! owner tag agree; no external scoreboard teams are mutated.
use mod_api::*;
use std::{collections::{HashMap,HashSet},sync::Mutex};
pub const EFFECT:&str="annoying_villagers_nclr:obedience";
const OWNER:&str="av_obedience_owner_v1_";
const MAX:usize=32;
#[derive(Default)]pub struct Orders(Mutex<HashMap<u32,u128>>);
#[cfg(test)]
fn rank(id:u32,ids:[Option<u32>;3])->usize{ids.iter().position(|v|*v==Some(id)).unwrap_or(3)}
pub fn allowed(k:&str)->bool{matches!(k,
 "minecraft:zombie"|"minecraft:husk"|"minecraft:drowned"|"minecraft:zombie_villager"|"minecraft:zombified_piglin"|
 "minecraft:skeleton"|"minecraft:stray"|"minecraft:bogged"|"minecraft:wither_skeleton"|"minecraft:parched"|
 "minecraft:creeper"|"minecraft:spider"|"minecraft:cave_spider"|"minecraft:piglin"|"minecraft:piglin_brute"|
 "minecraft:pillager"|"minecraft:vindicator"|"minecraft:evoker"|"minecraft:illusioner"|"minecraft:vex")}
fn parse(s:&str)->Option<u128>{let v=s.strip_prefix(OWNER)?;if v.len()!=32{return None}u128::from_str_radix(v,16).ok().filter(|u|*u!=0)}
fn tag_owner(h:&dyn Host,e:EntityRef)->Option<u128>{let tags=e.tags(h)?;let mut ids=tags.iter().filter_map(|s|parse(s));let u=ids.next()?;if ids.any(|other|other!=u){None}else{Some(u)}}
fn has_effect(h:&dyn Host,e:EntityRef)->bool{h.effect_key(EFFECT).zip(h.living(e)).is_some_and(|(k,l)|l.effect(h,k).is_some_and(|v|v.duration!=0))}
pub fn owner(h:&dyn Host,e:EntityRef)->Option<u128>{let tag=tag_owner(h,e)?;if has_effect(h,e){Some(tag)}else{None}}
pub fn friendly(h:&dyn Host,a:EntityRef,b:EntityRef)->bool{
 let (oa,ob)=(owner(h,a),owner(h,b));oa.is_some_and(|u|b.known_uuid(h)==Some(u)||ob==Some(u))||ob.is_some_and(|u|a.known_uuid(h)==Some(u))
}
pub fn target_change(h:&dyn Host,e:&mut LivingChangeTargetEvent<'_>){
 let (Some(u),Some(t))=(owner(h,e.mob.entity()),*e.new_target)else{return};
 if t.entity().known_uuid(h)==Some(u)||owner(h,t.entity())==Some(u){*e.new_target=None}
}
pub fn should(h:&dyn Host,e:&mut ShouldApplyEffectTickThisTickEvent){if e.effect.id(h)==EFFECT{e.apply=true;}}
fn clear(h:&mut dyn ServerHost,e:EntityRef){
 for t in e.tags(h).unwrap_or_default().iter().filter(|t|t.starts_with(OWNER)){let _=e.remove_tag(h,t);}
 if let Some(m)=h.mob(e){let _=m.set_target(h,None);let _=m.stop(h);}
 if let (Some(k),Some(l))=(h.effect_key(EFFECT),h.living(e)){if l.effect(h,k).is_some(){let _=l.remove_effect(h,k);}}
}
fn valid(h:&dyn ServerHost,controlled:EntityRef,owner:EntityRef,t:EntityRef)->bool{
 t.id()!=controlled.id()&&t.id()!=owner.id()&&t.is_alive(h)==Some(true)&&controlled.level(h)==t.level(h)&&
 owner.known_uuid(h).is_some_and(|u|super::commanded::owner(h,t)!=Some(u))&&
 super::kind_of(h,t).is_some_and(|k|!matches!(k.as_str(),super::golem_arms::KIND|super::black_fire::KIND|super::vacuum_slice::KIND)&&h.entity_type_is_enemy(&k))&&h.living(t).is_some()
}
impl Orders{
 pub fn reset(&self){if let Ok(mut q)=self.0.lock(){q.clear();}}
 pub fn observe(&self,h:&dyn Host,e:&ApplyEffectTickEvent<'_>){
  if e.effect.id(h)!=EFFECT{return}let t=e.holder.entity();if let Some(uuid)=t.known_uuid(h){if let Ok(mut q)=self.0.lock(){if q.len()<MAX||q.contains_key(&t.id()){q.insert(t.id(),uuid);}}}
 }
 pub fn bind(&self,h:&mut dyn ServerHost,e:EntityRef,owner:EntityRef,dual:bool){
  if e.id()==owner.id()||e.is_alive(h)!=Some(true)||owner.is_alive(h)!=Some(true)||e.level(h)!=owner.level(h)||!super::kind_of(h,e).is_some_and(|k|allowed(&k)){return}
  let (Some(m),Some(l),Some(uuid),Some(ou),Some(key))=(h.mob(e),h.living(e),e.uuid(h),owner.uuid(h),h.effect_key(EFFECT))else{return};
  if !self.0.lock().is_ok_and(|q|q.len()<MAX||q.contains_key(&e.id())){return}
  let tag=format!("{OWNER}{ou:032x}");let tags=e.tags(h).unwrap_or_default();let had=tags.iter().any(|s|s==&tag);
  if !had&&!e.add_tag(h,&tag){return}
  if !l.add_effect(h,&ActiveEffect::new(key,if dual{200}else{100},0,false,true,true))&&!has_effect(h,e){if !had{let _=e.remove_tag(h,&tag);}return}
  for t in tags.iter().filter(|t|t.starts_with(OWNER)&&**t!=tag){let _=e.remove_tag(h,t);}
  if let Ok(mut q)=self.0.lock(){q.insert(e.id(),uuid);}
  if m.target(h).is_some_and(|t|t.entity().id()==owner.id()){let _=m.set_target(h,None);}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64)->HashSet<u32>{
  let active=self.0.lock().map(|q|q.clone()).unwrap_or_default();let mut busy=HashSet::new();
  for (id,uuid) in active{
   let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&e.is_alive(h)==Some(true))else{if let Ok(mut q)=self.0.lock(){q.remove(&id);}continue};
   let Some(u)=owner(h,e)else{clear(h,e);if let Ok(mut q)=self.0.lock(){q.remove(&id);}continue};
   let Some(o)=h.entity_by_uuid(EntityUuid(u)).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==e.level(h)&&h.living(*o).is_some())else{clear(h,e);if let Ok(mut q)=self.0.lock(){q.remove(&id);}continue};
   if !super::kind_of(h,e).is_some_and(|k|allowed(&k)){clear(h,e);if let Ok(mut q)=self.0.lock(){q.remove(&id);}continue}
   busy.insert(id);let Some(m)=h.mob(e)else{continue};
   if m.target(h).is_some_and(|t|{let t=t.entity();t.id()==o.id()||owner(h,t)==Some(u)}){let _=m.set_target(h,None);}
   if now%5!=0{continue}
   let (Some(at),Some(level),Some(ol),Some(el))=(e.position(h),e.level(h),h.living(o),h.living(e))else{continue};
   let priorities=[ol.last_hurt_mob(h).map(|x|x.0.id()),ol.last_attacker(h).map(|x|x.id()),el.last_attacker(h).map(|x|x.id())];
   let mut target=priorities.into_iter().flatten().find_map(|i|h.entity(i).filter(|t|valid(h,e,o,*t)));
   if target.is_none(){if let Some(es)=level.entities_in(h,at.map(|v|v-24.),at.map(|v|v+24.)){
    target=es.into_iter().take(64).filter(|t|valid(h,e,o,*t)).filter_map(|t|Some((super::dist2(at,t.position(h)?),t))).filter(|(d,_)|*d<=576.).min_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,t)|t);
   }}
   if let Some(t)=target{if m.target(h).is_none_or(|x|x.entity().id()!=t.id()){let lt=h.living(t);let _=m.set_target(h,lt);}}
  }
  busy
 }
}
pub fn disarm(host: &mut dyn ServerHost, e: EntityRef, dir: [f64; 3], time: i64) {
    if host.mob(e).is_none() || e.is_alive(host) != Some(true) {
        return;
    }
    let Some(l) = host.living(e) else { return };
    let Some(stack) = l.equipment(host, EquipmentSlot::MainHand) else {
        return;
    };
    let roll = (time as u64).wrapping_mul(0x9E3779B97F4A7C15)
        ^ u64::from(e.id()).wrapping_mul(0x517cc1b727220a95);
    if roll >> 63 == 0 {
        return;
    }
    if !matches!(
        l.set_equipment(host, EquipmentSlot::MainHand, None),
        Ok(true)
    ) {
        return;
    }
    if let Ok(Some(item)) = l.drop(host, stack.clone(), true, false) {
        let side = if roll & (1 << 62) == 0 { 0.45 } else { -0.45 };
        item.set_velocity(host, [side * dir[2], 0.35, -side * dir[0]]);
    } else {
        let _ = l.set_equipment(host, EquipmentSlot::MainHand, Some(stack));
    }
}
#[test]
fn owner_goals() {
    let ids = [Some(10), Some(20), Some(30)];
    assert_eq!([10, 20, 30, 40].map(|i| rank(i, ids)), [0, 1, 2, 3]);
}

#[test]fn source_obedience_species_and_owner(){
 for id in ["minecraft:zombie","minecraft:creeper","minecraft:bogged","minecraft:piglin_brute","minecraft:vex"]{assert!(allowed(id));}
 for id in ["minecraft:player","minecraft:warden","minecraft:witch","annoying_villagers_nclr:shadow_herobrine"]{assert!(!allowed(id));}
 assert_eq!(parse(&format!("{OWNER}{:032x}",123)),Some(123));assert!(parse(&format!("{OWNER}12")).is_none());
}
