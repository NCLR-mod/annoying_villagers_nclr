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
struct Cast{level:LevelRef,start:i64,forward:[f64;2],target:Option<Link>,struck:u8,critical:bool}
#[derive(Clone,Copy)]
struct Owner{link:Link,slots:[Slot;2],target:Option<Link>,next:u64,cast:Option<Cast>}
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
fn forward(h:&dyn Host,e:EntityRef)->Option<[f64;2]>{
 let v=e.view_vector(h)?;let n=v[0].hypot(v[2]);
 if n.is_finite()&&n>1e-6{return Some([v[0]/n,v[2]/n])}
 let yaw=f64::from(e.body_yaw(h)?).to_radians();yaw.is_finite().then(||[-yaw.sin(),yaw.cos()])
}
fn front_spawn(at:[f64;3],dir:[f64;2])->Option<[f64;3]>{
 let n=dir[0].hypot(dir[1]);if !n.is_finite()||n<1e-6||at.iter().any(|v|!v.is_finite()){return None}
 Some([at[0]+2.*dir[0]/n,at[1],at[2]+2.*dir[1]/n])
}
fn summon_site(h:&dyn ServerHost,l:LevelRef,p:[f64;3])->bool{
 l.is_loaded(h,p.map(|v|v.floor()as i32))&&l.has_collisions(h,[p[0]-0.3,p[1],p[2]-0.3,p[0]+0.3,p[1]+2.4,p[2]+0.3])==Some(false)
}
fn cast_age(start:i64,now:i64)->Option<i64>{let age=now.checked_sub(start)?;(0..57).contains(&age).then_some(age)}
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
            let claims=stored(e,h);if let Ok(mut s)=self.state.lock(){let now=s.now;if let Some(o)=s.owners.get_mut(&l.uuid){o.link=l;}else if s.owners.len()<CAP{s.owners.insert(l.uuid,Owner{link:l,slots:claims.map(|id|Slot{uuid:id,missing:id.map(|_|now),link:None}),target:None,next:now+delay(now,l.id),cast:None});}}
        }else if let Some(u)=member(e,h){
            if super::null_weapons::retired(h,u){let _=e.discard(h);return;}
            if let Ok(mut s)=self.state.lock(){if s.members.len()<CAP*4||s.members.contains_key(&l.uuid){s.members.insert(l.uuid,(u,l));}}
        }else{let _=e.discard(h);}
    }
    pub fn engage(&self,h:&mut dyn ServerHost,e:EntityRef,t:EntityRef){
        if super::boss_phase::form(h,e)!=2||!valid(h,e,t){return;}
        self.observe(h,e);let (Some(o),Some(t))=(e.known_uuid(h),link(h,t))else{return;};if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&o){o.target=Some(t);}}
    }
    pub fn summoning(&self,h:&dyn ServerHost,e:EntityRef)->bool{
        let Some(uuid)=e.known_uuid(h)else{return false};
        self.state.lock().is_ok_and(|s|s.owners.get(&uuid).is_some_and(|o|o.link.id==e.id()&&o.cast.is_some()))
    }
    fn start_cast(&self,h:&mut dyn ServerHost,e:EntityRef,o:&mut Owner,target:Option<EntityRef>)->bool{
        if o.cast.is_some()||super::poses::server_pose(h,e).is_some()||!h.mob(e).is_some_and(|m|m.no_ai(h)!=Some(true)){return false}
        let (Some(level),Some(dir))=(e.level(h),forward(h,e))else{return false};
        if !super::encounters::enabled(h,level){return false}
        let Some(start)=level.game_time(h)else{return false};
        let crit=level.with_random(h,|r|r.next_double()<0.1).unwrap_or(false);
        let target=target.and_then(|t|link(h,t));
        super::poses::send(h,e,super::poses::NULL_SUMMON);
        if super::poses::server_pose(h,e)!=Some((super::poses::NULL_SUMMON,start)){return false}
        o.cast=Some(Cast{level,start,forward:dir,target,struck:0,critical:crit});
        true
    }
    fn tick_casts(&self,h:&mut dyn ServerHost,now:u64){
        let casts=self.state.lock().map(|s|s.owners.iter().filter_map(|(&id,o)|o.cast.map(|c|(id,o.link,c))).collect::<Vec<_>>()).unwrap_or_default();
        let mut spawned=0;
        for (uuid,l,mut cast) in casts{
            let actor=resolve(h,l).filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(super::null_weapons::NULL));
            let mut made=None;let mut cooldown=None;
            let active=actor.is_some_and(|e|{
                let code=super::poses::NULL_SUMMON;
                if e.level(h)!=Some(cast.level)||super::boss_phase::form(h,e)!=2||!h.mob(e).is_some_and(|m|m.no_ai(h)!=Some(true))||super::poses::server_pose(h,e)!=Some((code,cast.start)){return false}
                let Some(age)=cast.level.game_time(h).and_then(|t|cast_age(cast.start,t))else{return false};
                if let Some(m)=h.mob(e){m.stop(h);let _=m.set_target(h,None);}let _=e.set_velocity(h,[0.;3]);
                let Some(at)=e.position(h)else{return false};
                let target=cast.target.and_then(|t|resolve(h,t)).filter(|t|valid(h,e,*t));
                if let Some((i,_))=super::rig_hitbox::null_summon_window(age as f32){
                    let bit=1<<i;
                    if cast.struck&bit==0{
                        if let Some(t)=target{
                            let scale=h.living(e).and_then(|l|l.attribute_value(h,"minecraft:scale")).unwrap_or(1.);
                            let dir=e.body_yaw(h).filter(|x|x.is_finite()).map(|x|{let a=f64::from(x).to_radians();[-a.sin(),a.cos()]}).unwrap_or(cast.forward);
                            if e.eye_position(h).zip(t.eye_position(h)).is_some_and(|(a,b)|cast.level.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss))&&t.bounding_box(h).is_some_and(|bb|super::rig_hitbox::null_summon_contact(age as f32,at,dir,scale,bb)){
                                let damage=h.living(e).and_then(|l|l.attribute_value(h,"minecraft:attack_damage")).unwrap_or(12.).clamp(1.,40.) as f32*if cast.critical{1.5}else{1.};
                                if t.hurt(h,"minecraft:mob_attack",damage,Some(e),Some(e))==Some(true){cast.struck|=bit;}
                            }
                        }
                    }
                }
                if age==30&&cast.struck&4==0{
                    cast.struck|=4;
                    // Source goal uses exactly tick 30; never spawn on an
                    // arbitrary later frame or replace an existing UUID.
                    cooldown=Some(now+cast.level.with_random(h,|r|600+r.next_int_bound(601).unwrap_or(0) as u64).unwrap_or_else(||delay(now,e.id())));
                    if spawned<2&&super::encounters::enabled(h,cast.level){
                        if let Some(r)=stored(e,h).iter().position(|s|s.is_none()){
                            if let Some(p)=front_spawn(at,cast.forward).filter(|p|summon_site(h,cast.level,*p)){
                                if let Some(m)=cast.level.spawn_mob(h,KIND,p,SpawnReason::MobSummoned){
                                    if let Some(ml)=link(h,m){
                                        if m.add_tag(h,&format!("{OWNER}{uuid:032x}"))&&equip(h,m)&&set_claim(h,e,r,Some(ml.uuid)){
                                            made=Some((r,ml));spawned+=1;
                                            if let Some(t)=target{if let Some(mob)=h.mob(m){let living=h.living(t);let _=mob.set_target(h,living);}}
                                        }else{let _=m.discard(h);}
                                    }else{let _=m.discard(h);}
                                }
                            }
                        }
                    }
                }
                true
            });
            if let Ok(mut s)=self.state.lock(){
                if let Some(o)=s.owners.get_mut(&uuid).filter(|o|o.link==l){
                    o.cast=active.then_some(cast);
                    if let Some(d)=cooldown{o.next=d;}
                    if let Some((r,ml))=made{o.slots[r]=Slot{uuid:Some(ml.uuid),link:Some(ml),missing:None};}
                }
                if let Some((_,ml))=made{s.members.insert(ml.uuid,(uuid,ml));}
            }
            if !active{if let Some(e)=actor{if super::poses::server_pose(h,e)==Some((super::poses::NULL_SUMMON,cast.start)){super::poses::send(h,e,super::poses::CLEAR);}}}
        }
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
        self.tick_casts(h,now);
        if now%10!=0{return;}
        let (owners,members)=self.state.lock().map(|s|(s.owners.clone(),s.members.clone())).unwrap_or_default();
        let mut updated=HashMap::new();let mut retained=HashMap::new();let mut started=0;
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
            if form==2&&owner.cast.is_none()&&owner.next<=now&&started<2&&owner.slots.iter().any(|s|s.uuid.is_none()){
                if self.start_cast(h,e,&mut owner,target){started+=1;}
            }
            updated.insert(uuid,owner);
        }
        if let Ok(mut s)=self.state.lock(){s.owners=updated;s.members=retained;}
    }
}
#[cfg(test)]mod tests{use super::*;
#[test]fn claims_are_bounded_and_uuid_valid(){assert_eq!(claim(&format!("{CLAIM}1_{:032x}",17)),Some((1,17)));assert_eq!(claim(&format!("{CLAIM}2_{:032x}",17)),None);assert_eq!(claim(&format!("{CLAIM}0_{:032x}",0)),None);}
#[test]fn summoned_pose_clock_and_facing_are_exact(){
 assert_eq!(cast_age(100,129),Some(29));assert_eq!(cast_age(100,130),Some(30));assert_eq!(cast_age(100,156),Some(56));
 assert_eq!(cast_age(100,157),None);assert_eq!(cast_age(100,99),None);
 assert_eq!(front_spawn([2.,4.,8.],[0.,1.]),Some([2.,4.,10.]));
 assert_eq!(front_spawn([2.,4.,8.],[-3.,0.]),Some([0.,4.,8.]));
 assert!(front_spawn([2.,4.,8.],[0.,0.]).is_none());
}
#[test]fn source_cooldown_bounds(){for n in 0..1600{assert!((600..=1200).contains(&delay(n,33)));}}}
