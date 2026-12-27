//! The seven full Herobrine vessels in Java 3.0.7 survive their first lethal
//! hit, summon four low-shadow clones, and enter their second form after the
//! clones' sacrificial healing. Persist the ritual on the entities, not on
//! ephemeral numeric IDs; no Java animation runtime or permanent terrain edits.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const PHASE:&str="av_vessel_ritual_v1_";
pub const SECOND:&str="av_vessel_second_form_v1";
const MEMBER:&str="av_vessel_ritual_clone_v1_";
const CLONE:&str="annoying_villagers_nclr:low_shadow_herobrine_clone";
const SUMMON_AT:i64=20;
const HEAL_AT:i64=70;
const MIN_END:i64=80;
const CAP:i64=600;
const BOSS_LIMIT:usize=16;
const MEMBER_LIMIT:usize=BOSS_LIMIT*4;
const QUERY_LIMIT:usize=256;
pub fn supported(k:&str)->bool{
    matches!(k,"annoying_villagers_nclr:shadow_herobrine"|"annoying_villagers_nclr:null"|
        "annoying_villagers_nclr:glaive_herobrine"|"annoying_villagers_nclr:reaper_herobrine"|
        "annoying_villagers_nclr:swordsman_herobrine"|"annoying_villagers_nclr:sledgehammer_herobrine"|
        "annoying_villagers_nclr:aegis_herobrine")
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Phase{start:i64,summoned:bool,pulse:i64}
impl Phase{
    fn tag(self)->String{format!("{PHASE}{}_{}_{}",self.start,u8::from(self.summoned),self.pulse)}
    fn parse(tag:&str)->Option<Self>{
        let mut fields=tag.strip_prefix(PHASE)?.split('_');
        let start=fields.next()?.parse().ok()?;let summoned=match fields.next()?{"0"=>false,"1"=>true,_=>return None};
        let pulse=fields.next()?.parse().ok()?;
        if fields.next().is_some()||start<0||!(-1..=CAP/20).contains(&pulse)||!summoned&&pulse!=-1{return None;}
        Some(Self{start,summoned,pulse})
    }
    fn elapsed(self,now:i64)->i64{now.saturating_sub(self.start).max(0)}
    fn pulse_due(self,now:i64)->Option<i64>{
        let age=self.elapsed(now);
        if self.summoned&&age>=HEAL_AT&&age<CAP{
            let index=(age-HEAL_AT)/20;
            if index>self.pulse{return Some(index);}
        }
        None
    }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Member{owner:u128,end:i64}
impl Member{
    fn tag(self)->String{format!("{MEMBER}{:032x}_{}",self.owner,self.end)}
    fn parse(tag:&str)->Option<Self>{
        let (owner,end)=tag.strip_prefix(MEMBER)?.split_once('_')?;
        if owner.len()!=32{return None;}
        let owner=u128::from_str_radix(owner,16).ok()?;let end=end.parse().ok()?;
        (owner!=0&&end>=0).then_some(Self{owner,end})
    }
}
fn loaded(tags:&[String])->Option<Phase>{tags.iter().filter_map(|tag|Phase::parse(tag)).max_by_key(|p|(p.start,p.summoned,p.pulse))}
fn member(h:&dyn Host,e:EntityRef)->Option<Member>{e.tags(h)?.iter().find_map(|t|Member::parse(t))}
fn update(h:&mut dyn ServerHost,e:EntityRef,old:&[String],next:Phase)->bool{
    let tag=next.tag();
    if !old.iter().any(|t|t==&tag)&&!e.add_tag(h,&tag){return false;}
    for stale in old.iter().filter(|s|Phase::parse(s).is_some()&&**s!=tag){let _=e.remove_tag(h,stale);}
    true
}
pub fn form(h:&dyn Host,e:EntityRef)->u8{
    let tags=e.tags(h).unwrap_or_default();
    if tags.iter().any(|s|s==SECOND){2}else if loaded(&tags).is_some(){1}else{0}
}
fn at_threshold(health:f32)->bool{health.is_finite()&&health>0.&&health<=1.}
fn administrative(source:&str)->bool{matches!(source,"minecraft:generic_kill"|"minecraft:out_of_world")}
fn pose_lock(h:&mut dyn ServerHost,e:EntityRef){
    if let Some(m)=h.mob(e){
        if m.no_ai(h)!=Some(true){let _=m.set_no_ai(h,true);}
        let _=m.set_target(h,None);let _=m.stop(h);
    }
}
fn announce(h:&mut dyn ServerHost,e:EntityRef,k:&str,begin:bool){
    let (Some(level),Some(at))=(e.level(h),e.position(h))else{return;};
    let text=if begin{"HIM 正在召集献祭分身！击败分身可阻止恢复。"}else{"HIM 已进入第二形态"};
    let sound=if begin&&k.ends_with(":shadow_herobrine"){"annoying_villagers_nclr:shadow_herobrine_say_on_phase_2"}
        else if begin{"annoying_villagers_nclr:herobrine_understood"}
        else{"annoying_villagers_nclr:elite_herobrine_say_second_form_release"};
    let _=level.play_sound(h,sound,at,SoundSource::Hostile,0.8,1.);
    for p in h.players().server_players().into_iter().take(32){if p.level(h)==Some(level)&&p.entity().position(h).is_some_and(|q|super::dist2(q,at)<48.*48.){
        let _=p.action_bar(h,Text::literal(text));
    }}
}
fn weapon(h:&mut dyn ServerHost,e:EntityRef,k:&str){
    if k.ends_with(":null"){return;} // Null upgrades its floating weapons upstream, not the carried adapter.
    let id=if k.ends_with(":shadow_herobrine"){"annoying_villagers_nclr:shadow_obsidian_pillar"}else{super::loadout(k).0};
    let (Some(l),Some(mut stack))=(h.living(e),super::make_stack(h,id))else{return;};
    let tier=if k.ends_with(":shadow_herobrine"){5}else{3};
    let enchantments=Tag::compound([("minecraft:sharpness",Tag::Int(tier)),("minecraft:sweeping_edge",Tag::Int(tier)),("minecraft:knockback",Tag::Int(3))]);
    let patch=Compound::from([("minecraft:enchantments".into(),enchantments)]);
    if stack.apply_components(&patch).is_ok(){let _=l.set_equipment(h,EquipmentSlot::MainHand,Some(stack));}
}
fn nearby_members(h:&dyn ServerHost,level:LevelRef,at:[f64;3],owner:u128)->Option<Vec<EntityRef>>{
    let es=level.entities_in(h,[at[0]-16.,at[1]-12.,at[2]-16.],[at[0]+16.,at[1]+12.,at[2]+16.])?;
    if es.len()>QUERY_LIMIT{return None;}
    Some(es.into_iter().filter(|&e|e.is_alive(h)==Some(true)&&super::kind_of(h,e).as_deref()==Some(CLONE)&&member(h,e).is_some_and(|m|m.owner==owner)).take(4).collect())
}
fn offsets(yaw:f32)->[(f64,f64);4]{
    let (s,c)=(yaw as f64).to_radians().sin_cos();
    [(-3.*s,3.*c),(3.*c,3.*s),(-3.*c,-3.*s),(3.*s,-3.*c)]
}
#[derive(Default)]
struct Runtime{bosses:HashMap<u32,u128>,members:HashMap<u32,(u128,Member)>,loaded:VecDeque<u32>,near_death:VecDeque<u32>}
#[derive(Default)]
pub struct BossPhases{state:Mutex<Runtime>,particle:Mutex<Option<ParticleKey>>}
impl BossPhases{
    pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut p)=self.particle.lock(){*p=Some(r.particle_key("minecraft:portal"));}}
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=Runtime::default();}}
    pub fn join(&self,event:&EntityJoinLevelEvent<'_>){
        if event.loaded_from_disk&&(supported(event.kind)||event.kind==CLONE){
            if let Ok(mut s)=self.state.lock(){if s.loaded.len()<256&&!s.loaded.contains(&event.entity){s.loaded.push_back(event.entity);}}
        }
    }
    // Fallback for a crowded chunk whose load callback overflowed the queue.
    // Every active ritual near a player must eventually recover its NoAI.
    pub fn observe(&self,h:&mut dyn ServerHost,e:EntityRef,k:&str)->bool{
        if !supported(k){return false;}
        if self.state.lock().is_ok_and(|s|s.bosses.contains_key(&e.id())){return true;}
        let (Some(uuid),Some(tags))=(e.known_uuid(h),e.tags(h))else{return false;};
        if loaded(&tags).is_none(){return false;}
        if !self.track_boss(e.id(),uuid){let _=self.finish(h,e,k,&tags,&[]);}
        true
    }
    fn track_boss(&self,id:u32,uuid:u128)->bool{
        self.state.lock().is_ok_and(|mut s|{
            if !s.bosses.contains_key(&id)&&s.bosses.len()>=BOSS_LIMIT{return false;}
            s.bosses.insert(id,uuid);true
        })
    }
    fn track_member(&self,e:EntityRef,uuid:u128,m:Member)->bool{
        self.state.lock().is_ok_and(|mut s|{
            if !s.members.contains_key(&e.id())&&s.members.len()>=MEMBER_LIMIT{return false;}
            s.members.insert(e.id(),(uuid,m));true
        })
    }
    fn forget(&self,id:u32){if let Ok(mut s)=self.state.lock(){s.bosses.remove(&id);}}
    fn begin(&self,h:&mut dyn ServerHost,e:EntityRef,kind:&str,lethal:bool)->bool{
        let (Some(uuid),Some(l),Some(tags),Some(now))=(e.known_uuid(h),h.living(e),e.tags(h),e.level(h).and_then(|l|l.game_time(h)))else{return false;};
        if tags.iter().any(|t|t==SECOND){return false;}
        if loaded(&tags).is_some(){
            if lethal&&self.track_boss(e.id(),uuid)&&l.set_health(h,1.){pose_lock(h,e);return true;}
            return false;
        }
        if !lethal&&!l.health(h).is_some_and(at_threshold){return false;}
        if tags.iter().any(|t|t.starts_with(PHASE))||now<0||h.mob(e).is_none_or(|m|m.no_ai(h)==Some(true)){return false;}
        if !self.track_boss(e.id(),uuid){return false;}
        let phase=Phase{start:now,summoned:false,pulse:-1};
        if !e.add_tag(h,&phase.tag()){self.forget(e.id());return false;}
        if !l.set_health(h,1.){
            let _=e.remove_tag(h,&phase.tag());self.forget(e.id());return false;
        }
        pose_lock(h,e);
        announce(h,e,kind,true);
        true
    }
    pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>)->Flow{
        if !supported(event.kind)||event.cancelled||administrative(event.source.damage_type){return Flow::Continue;}
        let Some(e)=h.entity(event.entity)else{return Flow::Continue};
        if self.begin(h,e,event.kind,true){Flow::Cancel}else{Flow::Continue}
    }
    pub fn hit(&self,event:&LivingDamagePostEvent<'_>){
        if event.entity<=0||!supported(event.kind)||administrative(event.source.damage_type)||event.container.health_damage()<=0.{return;}
        if let Ok(mut s)=self.state.lock(){let id=event.entity as u32;if s.near_death.len()<128&&!s.near_death.contains(&id){s.near_death.push_back(id);}}
    }
    pub fn defend(&self,event:&LivingIncomingDamageEvent<'_>)->Flow{
        if supported(event.kind)&&event.entity>0&&!administrative(event.source.damage_type)
            &&self.state.lock().is_ok_and(|s|s.bosses.contains_key(&(event.entity as u32))){Flow::Cancel}
        else{Flow::Continue}
    }
    fn summon(&self,h:&mut dyn ServerHost,e:EntityRef,level:LevelRef,at:[f64;3],owner:u128,phase:Phase){
        let yaw=e.rotation(h).map(|p|p[0]).unwrap_or(0.);
        let tag=Member{owner,end:phase.start.saturating_add(CAP)};
        let angle=if yaw.is_finite(){yaw}else{0.};
        for (x,z) in offsets(angle){
            let column=[(at[0]+x).floor()+0.5,at[1].floor(),(at[2]+z).floor()+0.5];
            let Some(site)=super::reinforcements::safe_column(h,level,column)else{continue;};
            let Some(clone)=level.spawn_mob(h,CLONE,site,SpawnReason::Event)else{continue;};
            let Some(uuid)=clone.known_uuid(h)else{let _=clone.discard(h);continue;};
            if !clone.add_tag(h,&tag.tag())||!self.track_member(clone,uuid,tag){
                let _=clone.discard(h);continue;
            }
            pose_lock(h,clone);
            if let Some(m)=h.mob(clone){let _=m.set_persistence_required(h);}
            if let Some(p)=self.particle.lock().ok().and_then(|p|*p){
                let _=level.send_particles(h,&ParticleOptions::simple(p),None,site,[0.4,0.7,0.4],0.04,16);
            }
        }
    }
    fn pulse(&self,h:&mut dyn ServerHost,boss:EntityRef,level:LevelRef,clones:&[EntityRef]){
        let Some(l)=h.living(boss)else{return;};
        for &clone in clones{
            let (Some(c),Some(health),Some(max))=(h.living(clone),l.health(h),l.max_health(h))else{continue;};
            let Some(hp)=c.health(h)else{continue;};
            // Full health consumes remaining ritual clones; otherwise each
            // surviving clone contributes exactly 2% of max health per pulse.
            if health>=max{let _=clone.discard(h);continue;}
            pose_lock(h,clone);
            let consumed=if hp<=4.{clone.discard(h)}else{c.set_health(h,hp-2.)};
            if !consumed{continue;}
            let _=l.set_health(h,(health+max*0.02).min(max));
            if let (Some(from),Some(to),Some(key))=(clone.eye_position(h),boss.eye_position(h),self.particle.lock().ok().and_then(|p|*p)){
                let points:Vec<_>=(1..=12).map(|i|{
                    let a=f64::from(i)/12.;std::array::from_fn(|axis|from[axis]+(to[axis]-from[axis])*a)
                }).collect();
                let _=level.send_particles_at(h,&ParticleOptions::simple(key),None,&points,[0.05,0.05,0.05],0.02,1);
            }
        }
    }
    fn finish(&self,h:&mut dyn ServerHost,e:EntityRef,k:&str,tags:&[String],clones:&[EntityRef])->bool{
        if !tags.iter().any(|t|t==SECOND)&&!e.add_tag(h,SECOND){return false;}
        // Keep the recovery tag until the SDK accepts restoring AI.
        // A transient refusal must not leave an inert boss indefinitely.
        let Some(m)=h.mob(e)else{return false;};
        if m.no_ai(h)!=Some(false)&&!m.set_no_ai(h,false){return false;}
        for tag in tags.iter().filter(|t|Phase::parse(t).is_some()){let _=e.remove_tag(h,tag);}
        for &clone in clones{if clone.is_alive(h)==Some(true){let _=clone.discard(h);}}
        weapon(h,e,k);
        announce(h,e,k,false);
        self.forget(e.id());
        true
    }
    pub fn tick(&self,h:&mut dyn ServerHost,now_tick:u64){
        if now_tick%5!=0{return;}
        let (ids,damaged)=self.state.lock().map(|mut s|{
            let n=s.loaded.len().min(32);let ids=s.loaded.drain(..n).collect::<Vec<_>>();
            let n=s.near_death.len().min(32);let damaged=s.near_death.drain(..n).collect::<Vec<_>>();
            (ids,damaged)
        }).unwrap_or_default();
        for id in damaged{
            let Some(e)=h.entity(id).filter(|e|e.is_alive(h)==Some(true))else{continue;};
            if let Some(k)=super::kind_of(h,e).filter(|k|supported(k)){let _=self.begin(h,e,&k,false);}
        }
        for id in ids{
            let Some(e)=h.entity(id)else{continue};
            let (Some(k),Some(uuid),Some(tags))=(super::kind_of(h,e),e.known_uuid(h),e.tags(h))else{continue};
            if supported(&k)&&loaded(&tags).is_some(){
                if !self.track_boss(id,uuid){let _=self.finish(h,e,&k,&tags,&[]);}
            }else if k==CLONE{if let Some(m)=tags.iter().find_map(|t|Member::parse(t)){if !self.track_member(e,uuid,m){let _=e.discard(h);}}}
        }
        let active=self.state.lock().map(|s|s.bosses.clone()).unwrap_or_default();
        for (id,owner) in active{
            let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(owner)&&e.is_alive(h)==Some(true))else{self.forget(id);continue};
            let (Some(k),Some(tags),Some(level),Some(at))=(super::kind_of(h,e),e.tags(h),e.level(h),e.position(h))else{continue;};
            let Some(mut phase)=loaded(&tags)else{self.forget(id);continue;};
            let Some(now)=level.game_time(h)else{continue;};
            let age=phase.elapsed(now);
            if tags.iter().any(|t|t==SECOND){
                let _=self.finish(h,e,&k,&tags,&[]);
                continue;
            }
            pose_lock(h,e);
            if age>=SUMMON_AT&&!phase.summoned&&age<CAP{
                phase.summoned=true;
                // Save the once-only marker before summoning, so reloading a
                // world cannot duplicate all four ritual members.
                if update(h,e,&tags,phase){self.summon(h,e,level,at,owner,phase);}
                continue;
            }
            if age<MIN_END&&phase.pulse_due(now).is_none(){continue;}
            let near=nearby_members(h,level,at,owner);
            if age>=CAP||age>=MIN_END&&near.as_ref().is_some_and(Vec::is_empty){
                let _=self.finish(h,e,&k,&tags,near.as_deref().unwrap_or(&[]));continue;
            }
            if let (Some(pulse),Some(clones))=(phase.pulse_due(now),near.as_ref()){
                phase.pulse=pulse;
                if update(h,e,&tags,phase){self.pulse(h,e,level,clones);}
            }
        }
        if now_tick%20!=0{return;}
        let members=self.state.lock().map(|s|s.members.clone()).unwrap_or_default();
        let mut remove=Vec::new();
        for (id,(uuid,tag)) in members{
            let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&e.is_alive(h)==Some(true))else{remove.push(id);continue;};
            let expiry=e.level(h).and_then(|l|l.game_time(h)).is_some_and(|now|now>=tag.end);
            let inactive=h.entity_by_uuid(EntityUuid(tag.owner)).is_some_and(|owner|owner.is_alive(h)==Some(false)||owner.tags(h).is_some_and(|tags|tags.iter().any(|t|t==SECOND)||loaded(&tags).is_none()));
            if expiry||inactive{let _=e.discard(h);remove.push(id);}
        }
        if let Ok(mut s)=self.state.lock(){for id in remove{s.members.remove(&id);}}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn ritual_state_persists_once_only_and_pulse_timing(){
        let mut p=Phase{start:100,summoned:false,pulse:-1};assert_eq!(Phase::parse(&p.tag()),Some(p));assert_eq!(p.pulse_due(200),None);
        p.summoned=true;assert_eq!(p.pulse_due(169),None);assert_eq!(p.pulse_due(170),Some(0));
        p.pulse=0;assert_eq!(p.pulse_due(175),None);assert_eq!(p.pulse_due(190),Some(1));
        assert_eq!(p.pulse_due(700),None);assert_eq!(p.elapsed(99),0);
        assert!(Phase::parse("av_vessel_ritual_v1_100_0_9").is_none());
    }
    #[test]fn ritual_member_id_is_checked_and_formation_is_four_distinct(){
        let tag=Member{owner:u128::MAX,end:900};assert_eq!(Member::parse(&tag.tag()),Some(tag));assert!(Member::parse("av_vessel_ritual_clone_v1_0_900").is_none());
        let spots=offsets(75.);for (i,(x,z)) in spots.iter().enumerate(){assert!((x*x+z*z-9.).abs()<0.001);for (a,b) in spots.iter().skip(i+1){assert!((x-a).powi(2)+(z-b).powi(2)>8.);}}
    }
    #[test]fn original_full_forms_only(){
        assert!(supported("annoying_villagers_nclr:null"));assert!(supported("annoying_villagers_nclr:shadow_herobrine"));assert!(!supported(CLONE));
        assert!(!supported("annoying_villagers_nclr:herobrine_greg"));assert!(administrative("minecraft:generic_kill"));
        assert!(at_threshold(1.));assert!(at_threshold(0.5));assert!(!at_threshold(0.));assert!(!at_threshold(1.1));assert!(!at_threshold(f32::NAN));
    }
}
