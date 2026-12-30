//! Blue Demon 3.0.7: first 1-HP trigger starts the 70-tick Trident
//! Festival, then the 600-tick transformation and 1HP/2tick heal. The
//! final 1-HP trigger starts the 200-tick death ceremony, not a second life.
//! Persistent elapsed ticks advance only while the boss is loaded.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const BLUE:&str="annoying_villagers_nclr:blue_demon";
pub const SECOND:&str="av_blue_second";
pub const FINAL_READY:&str="av_blue_final_ready_v2";
const OLD:&str="av_blue_transition";
const OLD_PROGRESS:&str="av_blue_progress_";
const PHASE:&str="av_blue_stage_v2_";
const TRANSFORM_DONE:&str="av_blue_transform_done_v2";
const FESTIVAL:i64=70;
const TRANSFORM:i64=600;
const FINAL:i64=200;
const CAP:usize=16;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Phase{stage:u8,age:i64,killer:u128}
impl Phase{
    fn tag(self)->String{format!("{PHASE}{}_{}_{:032x}",self.stage,self.age,self.killer)}
    fn parse(t:&str)->Option<Self>{let mut p=t.strip_prefix(PHASE)?.split('_');let stage=p.next()?.parse().ok()?;let age=p.next()?.parse().ok()?;let id=p.next()?;if id.len()!=32{return None;}let killer=u128::from_str_radix(id,16).ok()?;let cap=match stage{1=>FESTIVAL,2=>TRANSFORM,4=>FINAL,_=>return None};(p.next().is_none()&&(0..=cap).contains(&age)).then_some(Self{stage,age,killer})}
}
fn has(h:&dyn Host,e:EntityRef,t:&str)->bool{e.tags(h).is_some_and(|v|v.iter().any(|s|s==t))}
fn phase(h:&dyn Host,e:EntityRef)->Option<Phase>{let t=e.tags(h)?;t.iter().filter_map(|v|Phase::parse(v)).filter(|p|p.stage==4||!t.iter().any(|v|v==TRANSFORM_DONE)).max_by_key(|p|(p.stage,p.age))}
pub fn form(h:&dyn Host,e:EntityRef)->u8{phase(h,e).map(|p|p.stage).unwrap_or(if has(h,e,OLD){2}else if has(h,e,SECOND)||has(h,e,TRANSFORM_DONE){3}else{0})}
fn save(h:&mut dyn ServerHost,e:EntityRef,p:Phase)->bool{
    let Some(tags)=e.tags(h)else{return false;};let tag=p.tag();if !tags.contains(&tag)&&!e.add_tag(h,&tag){return false;}
    for t in tags.iter().filter(|s|Phase::parse(s).is_some()&&**s!=tag){let _=e.remove_tag(h,t);}true
}
fn clean(h:&mut dyn ServerHost,e:EntityRef){for t in e.tags(h).unwrap_or_default().iter().filter(|s|Phase::parse(s).is_some()||*s==OLD||s.starts_with(OLD_PROGRESS)){let _=e.remove_tag(h,t);}}
// Source BlueDemonEntity: festival switches at 70t, transform pose is
// held until the 20t stand-up clip, final death begins with the matching
// equipment clip, then switches at dieTick 10 to its held pose.
fn phase_animation(p:Phase,trident:bool)->Option<(u16,i64)>{
 use super::poses::*;
 match p.stage{
  1 if p.age<FESTIVAL=>Some((BLUE_CEREMONY_FESTIVAL,p.age)),
  2 if p.age<TRANSFORM-20=>Some((BLUE_CEREMONY_TRANSFORM,p.age)),
  2 if p.age<TRANSFORM=>Some((BLUE_TRANSFORM_END,p.age-(TRANSFORM-20))),
  4 if p.age<10=>Some((if trident{BLUE_CEREMONY_DEATH}else{BLUE_DEATH_START},p.age)),
  4 if p.age<FINAL=>Some((if trident{BLUE_CEREMONY_TRANSFORM}else{BLUE_DEATH_HOLD},p.age-10)),
  _=>None,
 }
}
fn sync_animation(h:&mut dyn ServerHost,e:EntityRef,p:Phase){
 let trident=p.stage==4&&super::skills::stack_is(h,e,EquipmentSlot::MainHand,"annoying_villagers_nclr:blue_demon_trident");
 if let Some((a,t))=phase_animation(p,trident){super::poses::send_blue_phase(h,e,a,t);}
}
fn admin(k:&str)->bool{matches!(k,"minecraft:generic_kill"|"minecraft:out_of_world")}
fn sound(h:&mut dyn ServerHost,e:EntityRef,id:&str){let _=super::dialogue::play(h,e,id,true);}
fn lock_actor(h:&mut dyn ServerHost,e:EntityRef){if let Some(m)=h.mob(e){let _=m.set_target(h,None);let _=m.stop(h);if m.no_ai(h)!=Some(true){let _=m.set_no_ai(h,true);}}if let Some(v)=e.velocity(h){let _=e.set_velocity(h,[0.,v[1],0.]);}}
fn enchant(h:&dyn Host,id:&str,list:&[(&str,i32)])->Option<ItemStack>{let mut s=super::make_stack(h,id)?;let patch=Compound::from([("minecraft:enchantments".into(),Tag::compound(list.iter().map(|&(id,n)|(id,Tag::Int(n)))))]);s.apply_components(&patch).ok()?;Some(s)}
fn equip_second(h:&mut dyn ServerHost,e:EntityRef)->bool{
    let Some(l)=h.living(e)else{return false;};let weapon=[("minecraft:sharpness",5),("minecraft:smite",5),("minecraft:sweeping_edge",5)];let armor=[("minecraft:protection",5),("minecraft:projectile_protection",5),("minecraft:fire_protection",5),("minecraft:blast_protection",5)];
    let (Some(s),Some(t),Some(c))=(enchant(h,"annoying_villagers_nclr:legendary_sword",&weapon),enchant(h,"annoying_villagers_nclr:blue_demon_trident",&weapon),enchant(h,"annoying_villagers_nclr:blue_demon_chestplate",&armor))else{return false;};
    l.set_equipment(h,EquipmentSlot::MainHand,Some(s)).ok()==Some(true)&&l.set_equipment(h,EquipmentSlot::OffHand,Some(t)).ok()==Some(true)&&l.set_equipment(h,EquipmentSlot::Chest,Some(c)).ok()==Some(true)
}
pub fn roll_weapons(h:&mut dyn ServerHost,e:EntityRef)->bool{
 let Some(l)=h.living(e)else{return false};
 let weapon=[("minecraft:sharpness",5),("minecraft:smite",5),("minecraft:sweeping_edge",5)];
 let main=if super::skills::stack_is(h,e,EquipmentSlot::MainHand,"annoying_villagers_nclr:blue_demon_trident"){"annoying_villagers_nclr:legendary_sword"}else{"annoying_villagers_nclr:blue_demon_trident"};
 let (Some(a),Some(b))=(enchant(h,main,&weapon),enchant(h,"annoying_villagers_nclr:blue_demon_trident",&weapon))else{return false};
 l.set_equipment(h,EquipmentSlot::MainHand,Some(a)).ok()==Some(true)&&l.set_equipment(h,EquipmentSlot::OffHand,Some(b)).ok()==Some(true)
}
#[derive(Default)]struct State{active:HashMap<u32,u128>,queue:VecDeque<u32>,hit:VecDeque<(u32,i32)>}
#[derive(Default)]pub struct BluePhase{state:Mutex<State>,particle:Mutex<Option<ParticleKey>>}
impl BluePhase{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
    pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut p)=self.particle.lock(){*p=Some(r.particle_key("minecraft:electric_spark"));}}
    fn queue(&self,id:u32){if let Ok(mut s)=self.state.lock(){if s.queue.len()<128&&!s.queue.contains(&id){s.queue.push_back(id);}}}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==BLUE{self.queue(e.entity);}}
    fn track(&self,h:&mut dyn ServerHost,e:EntityRef)->bool{let Some(u)=e.uuid(h)else{return false;};self.state.lock().is_ok_and(|mut s|{if s.active.len()>=CAP&&!s.active.contains_key(&e.id()){return false;}s.active.insert(e.id(),u);true})}
    fn migrate(&self,h:&mut dyn ServerHost,e:EntityRef){
        if let Some(l)=h.living(e){if l.max_health(h).is_some_and(|v|v<300.){let _=l.set_attribute_base(h,"minecraft:max_health",300.);}let _=l.set_attribute_base(h,"minecraft:step_height",2.);}
        if has(h,e,OLD)&&phase(h,e).is_none(){let age=e.tags(h).unwrap_or_default().iter().filter_map(|t|t.strip_prefix(OLD_PROGRESS)?.parse::<i64>().ok()).max().unwrap_or(0).max(0);let p=if age<FESTIVAL{Phase{stage:1,age,killer:0}}else{Phase{stage:2,age:(age-FESTIVAL).min(TRANSFORM),killer:0}};if save(h,e,p){for t in e.tags(h).unwrap_or_default().iter().filter(|s|*s==OLD||s.starts_with(OLD_PROGRESS)){let _=e.remove_tag(h,t);}}}
        if phase(h,e).is_some(){let _=self.track(h,e);}
    }
    fn begin(&self,h:&mut dyn ServerHost,e:EntityRef,causing:i32)->bool{
        if has(h,e,FINAL_READY){return false;}
        if phase(h,e).is_some(){if let Some(l)=h.living(e){let _=l.set_health(h,1.);return true;}return false;}
        self.migrate(h,e);if phase(h,e).is_some(){if let Some(l)=h.living(e){let _=l.set_health(h,1.);return true;}return false;}
        if !self.track(h,e){return false;}let killer=if causing>0{h.entity(causing as u32).and_then(|a|a.known_uuid(h)).unwrap_or(0)}else{0};let stage=if has(h,e,SECOND)||has(h,e,TRANSFORM_DONE){4}else{1};
        let p=Phase{stage,age:0,killer};if !save(h,e,p){return false;}let Some(l)=h.living(e)else{return false;};
        if !l.set_health(h,1.){clean(h,e);return false;}if stage==1{let _=e.add_tag(h,SECOND);sound(h,e,"blue_demon_say_trident_festival");}
        lock_actor(h,e);sync_animation(h,e,p);true
    }
    pub fn death(&self,h:&mut dyn ServerHost,e:&LivingDeathEvent<'_>)->Flow{
        if e.kind!=BLUE||e.cancelled||admin(e.source.damage_type){return Flow::Continue;}if h.entity(e.entity).is_some_and(|ent|self.begin(h,ent,e.source.causing)){Flow::Cancel}else{Flow::Continue}
    }
    pub fn hit(&self,e:&LivingDamagePostEvent<'_>){if e.kind==BLUE&&e.entity>0&&e.container.health_damage()>0.&&!admin(e.source.damage_type){if let Ok(mut s)=self.state.lock(){if s.hit.len()<64{s.hit.push_back((e.entity as u32,e.source.causing));}}}}
    pub fn defend(&self,e:&LivingIncomingDamageEvent<'_>)->Flow{
        if e.kind!=BLUE||admin(e.source.damage_type){return Flow::Continue;}
        if matches!(e.source.damage_type,"minecraft:fall"|"minecraft:cactus"|"minecraft:drown"|"minecraft:lightning_bolt"|"minecraft:wither"|"minecraft:trident"|"minecraft:wither_skull"){return Flow::Cancel;}
        if e.entity>0&&self.state.lock().is_ok_and(|s|s.active.contains_key(&(e.entity as u32))){Flow::Cancel}else{Flow::Continue}
    }
    pub fn pre(&self,e:&mut LivingDamagePreEvent<'_>){if e.kind==BLUE&&!admin(e.source.damage_type)&&e.container.new_damage()>15.{e.container.set_new_damage(15.);}}
    pub fn active(&self,h:&dyn Host,e:EntityRef)->bool{matches!(form(h,e),1|2|4)}
    fn sparks(&self,h:&mut dyn ServerHost,e:EntityRef,r:f64,count:i32){if let (Some(l),Some(p),Some(k))=(e.level(h),e.position(h),self.particle.lock().ok().and_then(|p|*p)){let _=l.send_particles(h,&ParticleOptions::simple(k),None,[p[0],p[1]+1.,p[2]],[r,0.5,r],0.12,count);}}
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,story:&super::story::Story,tridents:&super::blue_tridents::BlueTridents){
        let (queue,hits)=self.state.lock().map(|mut s|{let n=s.queue.len().min(8);let m=s.hit.len().min(16);(s.queue.drain(..n).collect::<Vec<_>>(),s.hit.drain(..m).collect::<Vec<_>>())}).unwrap_or_default();
        for id in queue{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(BLUE)){self.migrate(h,e);}}
        for (id,killer) in hits{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(BLUE)&&e.is_alive(h)==Some(true)){if h.living(e).and_then(|l|l.health(h)).is_some_and(|hp|hp<=1.){let _=self.begin(h,e,killer);}}}
        if tick%2!=0{return;}
        let entries=self.state.lock().map(|s|s.active.clone()).unwrap_or_default();let mut remove=Vec::new();
        for (id,u) in entries{let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(u)&&e.is_alive(h)==Some(true))else{remove.push(id);continue;};let Some(mut p)=phase(h,e)else{remove.push(id);continue;};lock_actor(h,e);sync_animation(h,e,p);if tick%10==0{self.sparks(h,e,if p.stage==1{2.5}else{1.3},if p.stage==4{20}else{12});}
            match p.stage{
                1=>{p.age=(p.age+2).min(FESTIVAL);match p.age{6|8=>tridents.ensure_festival(h,e),10=>{tridents.ensure_festival(h,e);tridents.fields(h,e,story);tridents.relaunch(h,e,None);},24=>tridents.relaunch(h,e,None),70=>{tridents.lightning(h,e,true);p.stage=2;p.age=0;sync_animation(h,e,p);},_=>{}}let _=save(h,e,p);},
                2=>{if p.age<TRANSFORM{if let Some(l)=h.living(e){let _=l.heal(h,1.);}if p.age>=400&&p.age%50==0{tridents.boss_fields(h,e);}if p.age==580{sound(h,e,"blue_demon_say_phase_2_release");}if p.age==590{let _=equip_second(h,e);super::story::effect(h,e,"minecraft:resistance",300,4);}p.age=(p.age+2).min(TRANSFORM);let _=save(h,e,p);}
                    if p.age>=TRANSFORM&&(has(h,e,TRANSFORM_DONE)||e.add_tag(h,TRANSFORM_DONE)){let _=equip_second(h,e);let _=e.add_tag(h,SECOND);clean(h,e);super::poses::send(h,e,super::poses::CLEAR);if let Some(m)=h.mob(e){let _=m.set_no_ai(h,false);}remove.push(id);}
                },
                4=>{if p.age%5<=1{if let (Some(l),Some(at))=(e.level(h),e.position(h)){if l.with_random(h,|r|r.next_float()<0.5).unwrap_or(false){tridents.strike_at(h,e,at,1.5,5.);}}}if p.age<FINAL{p.age=(p.age+2).min(FINAL);let _=save(h,e,p);}if p.age>=FINAL&&(has(h,e,FINAL_READY)||e.add_tag(h,FINAL_READY)){let killer=if p.killer!=0{h.entity_by_uuid(EntityUuid(p.killer))}else{None};super::poses::send(h,e,super::poses::CLEAR);let _=e.hurt(h,"minecraft:generic_kill",10000.,killer,killer);if e.is_alive(h)!=Some(true){remove.push(id);}}},
                _=>remove.push(id),
            }
        }
        if let Ok(mut s)=self.state.lock(){for id in remove{s.active.remove(&id);}}
    }
}
#[cfg(test)]mod tests{use super::*;#[test]fn exact_source_stage_windows_and_save(){assert_eq!((FESTIVAL,TRANSFORM,FINAL),(70,600,200));for p in [Phase{stage:1,age:70,killer:0},Phase{stage:2,age:600,killer:99},Phase{stage:4,age:200,killer:99}]{assert_eq!(Phase::parse(&p.tag()),Some(p));}assert!(Phase::parse(&Phase{stage:2,age:601,killer:0}.tag()).is_none());}}

#[test]fn original_blue_ceremony_phase_windows_and_resume(){
 use super::poses::*;
 let p=|stage,age|Phase{stage,age,killer:0};
 assert_eq!(phase_animation(p(1,69),false),Some((BLUE_CEREMONY_FESTIVAL,69)));
 assert_eq!(phase_animation(p(2,0),false),Some((BLUE_CEREMONY_TRANSFORM,0)));
 assert_eq!(phase_animation(p(2,579),false),Some((BLUE_CEREMONY_TRANSFORM,579)));
 assert_eq!(phase_animation(p(2,580),false),Some((BLUE_TRANSFORM_END,0)));
 assert_eq!(phase_animation(p(2,599),false),Some((BLUE_TRANSFORM_END,19)));
 assert_eq!(phase_animation(p(2,600),false),None);
 assert_eq!(phase_animation(p(4,9),true),Some((BLUE_CEREMONY_DEATH,9)));
 assert_eq!(phase_animation(p(4,9),false),Some((BLUE_DEATH_START,9)));
 assert_eq!(phase_animation(p(4,10),true),Some((BLUE_CEREMONY_TRANSFORM,0)));
 assert_eq!(phase_animation(p(4,180),false),Some((BLUE_DEATH_HOLD,170)));
 assert_eq!(phase_animation(p(4,200),false),None);
}
