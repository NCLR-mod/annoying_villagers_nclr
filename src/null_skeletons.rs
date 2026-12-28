//! Null form-two skeletons. The two actor slots are persistent UUID claims;
//! unloaded members are not replaced immediately, and retired owners cannot
//! leave hostile summons behind. The skeleton template supplies native path AI.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const KIND:&str="annoying_villagers_nclr:null_skeleton";
const OWNER:&str="av_null_skeleton_owner_v1_";
const CLAIM:&str="av_null_skeleton_slot_v1_";
const CAP:usize=8;
const MISSING_GRACE:u64=200;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Link{id:u32,uuid:u128}
fn link(h:&mut dyn ServerHost,e:EntityRef)->Option<Link>{Some(Link{id:e.id(),uuid:e.uuid(h)?})}
fn resolve(h:&dyn ServerHost,l:Link)->Option<EntityRef>{h.entity(l.id).filter(|e|e.known_uuid(h)==Some(l.uuid))}
fn parse_uuid(s:&str)->Option<u128>{(s.len()==32).then_some(())?;let id=u128::from_str_radix(s,16).ok()?;(id!=0).then_some(id)}
fn claim(s:&str)->Option<(usize,u128)>{let (slot,id)=s.strip_prefix(CLAIM)?.split_once('_')?;let r=slot.parse::<usize>().ok()?;(r<2).then_some((r,parse_uuid(id)?))}
fn stored(e:EntityRef,h:&dyn Host)->[Option<u128>;2]{let mut out=[None;2];for (r,id) in e.tags(h).unwrap_or_default().iter().filter_map(|t|claim(t)){out[r]=Some(id);}out}
fn member(e:EntityRef,h:&dyn Host)->Option<u128>{e.tags(h)?.iter().find_map(|s|parse_uuid(s.strip_prefix(OWNER)?))}
fn set_claim(h:&mut dyn ServerHost,e:EntityRef,r:usize,id:Option<u128>)->bool{
    let Some(tags)=e.tags(h)else{return false;};let tag=id.map(|u|format!("{CLAIM}{r}_{u:032x}"));
    if let Some(s)=tag.as_ref(){if !tags.contains(s)&&!e.add_tag(h,s){return false;}}
    for t in tags.iter().filter(|t|claim(t).is_some_and(|(i,_)|i==r)&&tag.as_ref()!=Some(*t)){if !e.remove_tag(h,t){return false;}}
    true
}
#[derive(Clone,Copy,Default)]
struct Slot{uuid:Option<u128>,link:Option<Link>,missing:Option<u64>}
#[derive(Clone,Copy)]
struct Owner{link:Link,slots:[Slot;2],target:Option<Link>,next:u64}
#[derive(Default)]
struct State{owners:HashMap<u128,Owner>,members:HashMap<u128,(u128,Link)>,queue:VecDeque<u32>,now:u64}
#[derive(Default)]
pub struct NullSkeletons{state:Mutex<State>}
fn delay(now:u64,id:u32)->u64{600+(now+u64::from(id))%601}
fn valid(h:&dyn ServerHost,owner:EntityRef,t:EntityRef)->bool{
    owner.level(h)==t.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,owner,t)
      &&!super::kind_of(h,t).is_some_and(|k|super::null_weapons::is_weapon(&k))
      &&owner.position(h).zip(t.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=576.)
}
fn clear_position(h:&dyn ServerHost,level:LevelRef,p:[f64;3])->bool{
    level.is_loaded(h,p.map(|v|v.floor()as i32))&&level.has_collisions(h,[p[0]-0.3,p[1],p[2]-0.3,p[0]+0.3,p[1]+2.,p[2]+0.3])==Some(false)
      &&level.has_collisions(h,[p[0]-0.28,p[1]-0.3,p[2]-0.28,p[0]+0.28,p[1],p[2]+0.28])==Some(true)
}
fn nearby(h:&dyn ServerHost,owner:EntityRef)->Option<[f64;3]>{let (l,p)=(owner.level(h)?,owner.position(h)?);for (x,z) in [(2.,0.),(-2.,0.),(0.,2.),(0.,-2.)]{let q=[p[0]+x,p[1],p[2]+z];if clear_position(h,l,q){return Some(q);}}None}
fn enchanted(h:&dyn Host,id:&str,ench:&[(&str,i32)])->Option<ItemStack>{
    let mut s=super::make_stack(h,id)?;
    let patch=Compound::from([("minecraft:enchantments".into(),Tag::compound(ench.iter().map(|&(id,n)|(id,Tag::Int(n)))))]);
    s.apply_components(&patch).ok()?;Some(s)
}
fn equip(h:&mut dyn ServerHost,e:EntityRef)->bool{
    let (Some(l),Some(m))=(h.living(e),h.mob(e))else{return false;};
    let Some(s)=enchanted(h,"minecraft:diamond_sword",&[("minecraft:fire_aspect",1),("minecraft:unbreaking",1),("minecraft:knockback",1),("minecraft:sharpness",1)])else{return false;};
    let Some(helmet)=enchanted(h,"minecraft:diamond_helmet",&[("minecraft:thorns",1),("minecraft:unbreaking",1),("minecraft:protection",1)])else{return false;};
    let _=m.set_persistence_required(h);let _=m.set_can_pick_up_loot(h,false);let _=l.set_attribute_base(h,"minecraft:step_height",2.);let _=l.set_health(h,30.);
    l.set_equipment(h,EquipmentSlot::MainHand,Some(s)).ok()==Some(true)&&l.set_equipment(h,EquipmentSlot::Head,Some(helmet)).ok()==Some(true)
}
impl NullSkeletons{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==KIND||e.kind==super::null_weapons::NULL{if let Ok(mut s)=self.state.lock(){if s.queue.len()<128&&!s.queue.contains(&e.entity){s.queue.push_back(e.entity);}}}}
    fn observe(&self,h:&mut dyn ServerHost,e:EntityRef){
        let Some(l)=link(h,e)else{return;};
        if super::kind_of(h,e).as_deref()==Some(super::null_weapons::NULL){
            let claims=stored(e,h);if let Ok(mut s)=self.state.lock(){let now=s.now;if let Some(o)=s.owners.get_mut(&l.uuid){o.link=l;}else if s.owners.len()<CAP{s.owners.insert(l.uuid,Owner{link:l,slots:claims.map(|id|Slot{uuid:id,missing:id.map(|_|now),link:None}),target:None,next:now+delay(now,l.id)});}}
        }else if let Some(u)=member(e,h){
            if super::null_weapons::retired(h,u){let _=e.discard(h);return;}
            if let Ok(mut s)=self.state.lock(){if s.members.len()<CAP*4||s.members.contains_key(&l.uuid){s.members.insert(l.uuid,(u,l));}}
        }else{let _=e.discard(h);}
    }
    pub fn engage(&self,h:&mut dyn ServerHost,e:EntityRef,t:EntityRef){
        if super::boss_phase::form(h,e)!=2||!valid(h,e,t){return;}
        self.observe(h,e);let (Some(o),Some(t))=(e.known_uuid(h),link(h,t))else{return;};if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&o){o.target=Some(t);}}
    }
    pub fn defend(&self,_h:&dyn LevelRandomHost,e:&LivingIncomingDamageEvent<'_>)->Flow{
        if e.source.causing<=0||e.entity<=0{return Flow::Continue;}
        self.state.lock().map(|s|{
            let source=e.source.causing as u32;let victim=e.entity as u32;
            if s.members.values().any(|(u,l)|l.id==victim&&s.owners.get(u).is_some_and(|o|o.link.id==source)){return Flow::Cancel;}
            if s.members.values().any(|(u,l)|l.id==source&&s.owners.get(u).is_none_or(|o|o.target.is_none_or(|t|t.id!=victim)||super::team(e.kind)==Some(super::Team::Herobrine))){return Flow::Cancel;}
            Flow::Continue
        }).unwrap_or(Flow::Continue)
    }
    pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
        if event.kind!=KIND{return;}
        let Some(e)=h.entity(event.entity)else{return;};let Some(u)=e.known_uuid(h)else{return;};
        let claim=self.state.lock().ok().and_then(|s|s.members.get(&u).and_then(|(o,_)|s.owners.get(o).and_then(|owner|owner.slots.iter().position(|s|s.uuid==Some(u)).map(|r|(*o,owner.link,r)))));
        let Some((owner,l,r))=claim else{return;};let Some(entity)=resolve(h,l)else{return;};
        if set_claim(h,entity,r,None){if let Ok(mut s)=self.state.lock(){let now=s.now;s.members.remove(&u);if let Some(o)=s.owners.get_mut(&owner){if o.slots[r].uuid==Some(u){o.slots[r]=Slot::default();o.next=now+delay(now,l.id);}}}}
    }
    pub fn tick(&self,h:&mut dyn ServerHost,now:u64){
        let queue=self.state.lock().map(|mut s|{s.now=now;let n=s.queue.len().min(8);s.queue.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();
        for id in queue{if let Some(e)=h.entity(id){if super::kind_of(h,e).is_some_and(|k|k==KIND||k==super::null_weapons::NULL){self.observe(h,e);}}}
        if now%10!=0{return;}
        let (owners,members)=self.state.lock().map(|s|(s.owners.clone(),s.members.clone())).unwrap_or_default();
        let mut updated=HashMap::new();let mut retained=HashMap::new();let mut created=0;
        for (&uuid,(owner,l)) in &members{
            let Some(e)=resolve(h,*l)else{continue;};
            if super::null_weapons::retired(h,*owner){let _=e.discard(h);continue;}
            if !owners.contains_key(owner){if let Some(m)=h.mob(e){let _=m.set_target(h,None);let _=m.set_no_ai(h,true);}}
            retained.insert(uuid,(*owner,*l));
        }
        for (uuid,mut owner) in owners{
            let Some(e)=resolve(h,owner.link)else{continue;};
            if e.is_alive(h)!=Some(true)||super::null_weapons::retired(h,uuid){continue;}
            let target=owner.target.and_then(|t|resolve(h,t)).filter(|t|valid(h,e,*t));
            let form=super::boss_phase::form(h,e);if target.is_none()||form!=2{owner.target=None;}
            for r in 0..2{
                let slot=&mut owner.slots[r];
                if let Some(u)=slot.uuid{
                    let actual=retained.get(&u).filter(|(o,_)|*o==uuid).map(|(_,l)|*l);
                    if let Some(l)=actual{slot.link=Some(l);slot.missing=None;}
                    if let Some(mob)=slot.link.and_then(|l|resolve(h,l)){
                        if mob.is_alive(h)!=Some(true)||h.living(mob).and_then(|l|l.health(h)).is_some_and(|hp|hp<=5.){
                            let _=mob.hurt(h,"minecraft:generic_kill",100.,None,None);if set_claim(h,e,r,None){*slot=Slot::default();owner.next=now+delay(now,e.id());}continue;
                        }
                        if let Some(m)=h.mob(mob){if m.no_ai(h)==Some(true){let _=m.set_no_ai(h,false);}
                            let d=mob.position(h).zip(e.position(h)).map(|(a,b)|super::dist2(a,b)).unwrap_or(f64::INFINITY);
                            if d>600.{if let Some(p)=nearby(h,e){let _=mob.teleport_to(h,p,None);}}
                            if let Some(t)=target.filter(|_|form==2){let living=h.living(t);let _=m.set_target(h,living);if let Some(p)=t.position(h){let _=m.move_to(h,p,1.2);}}
                            else{let _=m.set_target(h,None);if d>324.{if let Some(p)=e.position(h){let _=m.move_to(h,p,2.);}}else{let _=m.stop(h);}}
                        }
                    }else{
                        let missing=*slot.missing.get_or_insert(now);slot.link=None;
                        if now.saturating_sub(missing)>=MISSING_GRACE&&set_claim(h,e,r,None){*slot=Slot::default();owner.next=now+delay(now,e.id());}
                    }
                }
            }
            // Stale reloaded actors cannot become a third slot after replacement.
            for (&u,(_,l)) in retained.iter().filter(|(_, (o,_))|*o==uuid){if !owner.slots.iter().any(|s|s.uuid==Some(u)){if let Some(m)=resolve(h,*l){let _=m.discard(h);}}}
            if form==2&&target.is_some()&&owner.next<=now&&created<2{
                if let Some(r)=owner.slots.iter().position(|s|s.uuid.is_none()){
                    owner.next=now+delay(now,e.id());
                    if let (Some(level),Some(p))=(e.level(h),nearby(h,e)){
                        if let Some(m)=level.spawn_mob(h,KIND,p,SpawnReason::MobSummoned){
                            if let Some(l)=link(h,m){if m.add_tag(h,&format!("{OWNER}{uuid:032x}"))&&equip(h,m)&&set_claim(h,e,r,Some(l.uuid)){
                                owner.slots[r]=Slot{uuid:Some(l.uuid),link:Some(l),missing:None};retained.insert(l.uuid,(uuid,l));created+=1;
                                if let Some(mob)=h.mob(m){let living=target.and_then(|t|h.living(t));let _=mob.set_target(h,living);}
                            }else{let _=m.discard(h);}}else{let _=m.discard(h);}
                        }
                    }
                }
            }
            updated.insert(uuid,owner);
        }
        if let Ok(mut s)=self.state.lock(){s.owners=updated;s.members=retained;}
    }
}
#[cfg(test)]mod tests{use super::*;
#[test]fn claims_are_bounded_and_uuid_valid(){assert_eq!(claim(&format!("{CLAIM}1_{:032x}",17)),Some((1,17)));assert_eq!(claim(&format!("{CLAIM}2_{:032x}",17)),None);assert_eq!(claim(&format!("{CLAIM}0_{:032x}",0)),None);}
#[test]fn source_cooldown_bounds(){for n in 0..1600{assert!((600..=1200).contains(&delay(n,33)));}}}
