//! Greg's separate low-health escape (Java 3.0.7): call reinforcements after
//! 20 ticks, then escape over 70 ticks; a genuine hooked fishing bobber has
//! one 80% chance to interrupt it. Bounded mobile adapter, no terrain edits.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const GREG:&str="annoying_villagers_nclr:herobrine_greg";
const LOW:&str="annoying_villagers_nclr:low_herobrine_clone";
const SHADOW_LOW:&str="annoying_villagers_nclr:low_shadow_herobrine_clone";
pub(crate) const STATE:&str="av_greg_escape_v1_";
pub const CANCELLED:&str="av_greg_escape_hooked_v1";
const ESCORT:&str="av_greg_escape_escort_v1_";
const LIMIT:usize=8;
const SUMMON:i64=20;
const END:i64=90;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Plan{start:i64,night:bool,spawned:bool}
impl Plan{
    fn tag(self)->String{format!("{STATE}{}_{}_{}",self.start,u8::from(self.night),u8::from(self.spawned))}
    fn parse(tag:&str)->Option<Self>{
        let mut p=tag.strip_prefix(STATE)?.split('_');let start=p.next()?.parse().ok()?;
        let night=match p.next()?{"0"=>false,"1"=>true,_=>return None};let spawned=match p.next()?{"0"=>false,"1"=>true,_=>return None};
        (p.next().is_none()&&start>=0).then_some(Self{start,night,spawned})
    }
}
fn plan(tags:&[String])->Option<Plan>{tags.iter().filter_map(|t|Plan::parse(t)).max_by_key(|p|(p.start,p.spawned))}
fn update(h:&mut dyn ServerHost,e:EntityRef,tags:&[String],p:Plan)->bool{
    let tag=p.tag();if !tags.iter().any(|t|t==&tag)&&!e.add_tag(h,&tag){return false;}
    for old in tags.iter().filter(|s|Plan::parse(s).is_some()&&**s!=tag){let _=e.remove_tag(h,old);}
    true
}
fn night(t:i64)->bool{(13000..24000).contains(&t.rem_euclid(24000))}
fn troops(roll:u64,night:bool,capacity:usize)->Vec<&'static str>{
    let result=if night{
        match roll%5{0=>vec!["annoying_villagers_nclr:herobrine_clone"],1=>vec!["annoying_villagers_nclr:shadow_herobrine_clone"],
            2=>vec!["annoying_villagers_nclr:herobrine_7"],3=>vec!["annoying_villagers_nclr:armored_herobrine"],_=>vec![SHADOW_LOW;10+((roll>>13)%10)as usize]}
    }else{
        let kind=|i|if (roll>>(8+i))&1u64==0u64{LOW}else{SHADOW_LOW};
        let mut v=vec![kind(0),kind(1)];if roll%10>=7{v.push(kind(2));}v
    };
    result.into_iter().take(capacity.min(12)).collect()
}
fn admin(source:&str)->bool{matches!(source,"minecraft:generic_kill"|"minecraft:out_of_world")}
fn pose(h:&mut dyn ServerHost,e:EntityRef){
    if let Some(m)=h.mob(e){if m.no_ai(h)!=Some(true){let _=m.set_no_ai(h,true);}let _=m.set_target(h,None);let _=m.stop(h);}
}
fn announce_at(h:&mut dyn ServerHost,level:LevelRef,at:[f64;3],text:&str){
    for p in h.players().server_players().into_iter().take(32){if p.level(h)==Some(level)&&p.entity().position(h).is_some_and(|q|super::dist2(q,at)<48.*48.){let _=p.action_bar(h,Text::literal(text));}}
}
fn announce(h:&mut dyn ServerHost,e:EntityRef,text:&str){
    if let (Some(level),Some(at))=(e.level(h),e.position(h)){announce_at(h,level,at,text);}
}
fn escort_tag(owner:u128,end:i64)->String{format!("{ESCORT}{owner:032x}_{end}")}
fn parse_escort(tag:&str)->Option<(u128,i64)>{
    let (id,end)=tag.strip_prefix(ESCORT)?.split_once('_')?;if id.len()!=32{return None;}
    let id=u128::from_str_radix(id,16).ok()?;let end=end.parse().ok()?;(id!=0&&end>=0).then_some((id,end))
}
pub fn reward(h:&dyn Host,e:EntityRef)->bool{e.tags(h).is_some_and(|t|t.iter().any(|s|s==CANCELLED))}
#[derive(Clone)]
struct Active{uuid:u128,seen:Vec<u32>}
#[derive(Default)]
struct Runtime{active:HashMap<u32,Active>,combat:HashMap<u32,u128>,loaded:VecDeque<u32>,damaged:VecDeque<u32>,escorts:HashMap<u32,(u128,i64)>}
#[derive(Default)]
pub struct GregEscape{state:Mutex<Runtime>,particle:Mutex<Option<ParticleKey>>}
impl GregEscape{
    pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut p)=self.particle.lock(){*p=Some(r.particle_key("minecraft:portal"));}}
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=Runtime::default();}}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.loaded_from_disk&&matches!(e.kind,GREG|SHADOW_LOW){
        if let Ok(mut s)=self.state.lock(){if s.loaded.len()<128{s.loaded.push_back(e.entity);}}
    }}
    fn track(&self,id:u32,uuid:u128)->bool{self.state.lock().is_ok_and(|mut s|{
        if s.active.len()>=LIMIT&&!s.active.contains_key(&id){return false;}
        s.active.entry(id).or_insert(Active{uuid,seen:vec![]});true
    })}
    fn forget(&self,id:u32){if let Ok(mut s)=self.state.lock(){s.active.remove(&id);s.combat.remove(&id);}}
    fn begin(&self,h:&mut dyn ServerHost,e:EntityRef,lethal:bool)->bool{
        let (Some(uuid),Some(tags),Some(level),Some(l))=(e.uuid(h),e.tags(h),e.level(h),h.living(e))else{return false;};
        if tags.iter().any(|s|s==CANCELLED||s==super::invasion::USED)&&plan(&tags).is_none(){return false;}
        if tags.iter().any(|s|s==CANCELLED){return false;}
        if plan(&tags).is_some(){return lethal&&self.track(e.id(),uuid)&&l.set_health(h,1.);}
        if !lethal&&!l.health(h).is_some_and(|hp|hp>0.&&hp<=2.){return false;}
        let (Some(now),Some(day))=(level.game_time(h),level.day_time(h))else{return false;};
        if now<0||!self.track(e.id(),uuid){return false;}
        let p=Plan{start:now,night:night(day),spawned:false};
        if !e.add_tag(h,&p.tag()){self.forget(e.id());return false;}
        if !l.set_health(h,1.){let _=e.remove_tag(h,&p.tag());self.forget(e.id());return false;}
        // A low-health escape replaces a pending invasion; not a second raid.
        let _=e.add_tag(h,super::invasion::USED);pose(h,e);
        announce(h,e,"Greg 正在召唤逃离传送门，钓鱼竿可打断！");
        true
    }
    pub fn death(&self,h:&mut dyn ServerHost,e:&LivingDeathEvent<'_>)->Flow{
        if e.kind!=GREG||e.cancelled||admin(e.source.damage_type){return Flow::Continue;}
        if h.entity(e.entity).is_some_and(|ent|self.begin(h,ent,true)){Flow::Cancel}else{Flow::Continue}
    }
    pub fn hit(&self,e:&LivingDamagePostEvent<'_>){if e.kind==GREG&&e.entity>0&&!admin(e.source.damage_type)&&e.container.health_damage()>0.{
        if let Ok(mut s)=self.state.lock(){if s.damaged.len()<32&&!s.damaged.contains(&(e.entity as u32)){s.damaged.push_back(e.entity as u32);}}
    }}
    pub fn defend(&self,e:&mut LivingIncomingDamageEvent<'_>)->Flow{
        if e.kind!=GREG||e.entity<=0||admin(e.source.damage_type){return Flow::Continue;}
        if self.state.lock().is_ok_and(|s|s.active.contains_key(&(e.entity as u32))||s.combat.contains_key(&(e.entity as u32))){return Flow::Cancel;}
        // Original Greg always takes one point outside the invulnerable
        // portal/combat window; a hooked Greg also takes one per valid hit.
        if e.container.new_damage()>0.{e.container.set_new_damage(1.);}
        Flow::Continue
    }
    fn unlock(&self,h:&mut dyn ServerHost,e:EntityRef,tags:&[String])->bool{
        if !tags.iter().any(|t|t==CANCELLED)&&!e.add_tag(h,CANCELLED){return false;}
        let Some(m)=h.mob(e)else{return false;};
        if m.no_ai(h)!=Some(false)&&!m.set_no_ai(h,false){return false;}
        for old in tags.iter().filter(|s|Plan::parse(s).is_some()){let _=e.remove_tag(h,old);}
        self.forget(e.id());announce(h,e,"Greg 的逃离被打断，可以击败他！");true
    }
    pub fn recall_if_due(&self,h:&mut dyn ServerHost,e:EntityRef,now:i64)->bool{
        let Some(tags)=e.tags(h)else{return false;};
        if tags.iter().any(|t|t==CANCELLED)||plan(&tags).is_some(){return false;}
        if !tags.iter().any(|t|t.strip_prefix(super::invasion::RECALL).and_then(|x|x.parse::<i64>().ok()).is_some_and(|n|n>=0&&n<=now)){return false;}
        let Some(uuid)=e.uuid(h)else{return false;};
        if !self.track(e.id(),uuid){return false;}
        // The combat recall starts a 61-tick escape, not another reinforcement wave.
        let duration=if tags.iter().any(|t|t==super::invasion::EARLY){80}else{61};let p=Plan{start:now.saturating_sub(END-duration),night:true,spawned:true};
        if !e.add_tag(h,&p.tag()){self.forget(e.id());return false;}
        pose(h,e);announce(h,e,"Greg 正在结束入侵，开始撤离传送门！");
        true
    }
    pub fn observe(&self,h:&mut dyn ServerHost,e:EntityRef,k:&str)->bool{
        if k==SHADOW_LOW{
            if self.state.lock().is_ok_and(|s|s.escorts.contains_key(&e.id())){return false;}
            if let Some((_,end))=e.tags(h).and_then(|tags|tags.iter().find_map(|t|parse_escort(t))){
                if e.level(h).and_then(|l|l.game_time(h)).is_some_and(|now|now>=end){return e.discard(h);}
                if let Some(uuid)=e.uuid(h){
                    if !self.state.lock().is_ok_and(|mut s|{if s.escorts.len()>=48{false}else{s.escorts.insert(e.id(),(uuid,end));true}}){return e.discard(h);}
                }
            }
            return false;
        }
        if k!=GREG{return false;}
        if self.state.lock().is_ok_and(|s|s.active.contains_key(&e.id())){return true;}
        let (Some(tags),Some(uuid))=(e.tags(h),e.known_uuid(h))else{return false;};
        if plan(&tags).is_none(){if tags.iter().any(|t|t.starts_with(super::invasion::RECALL))&&!tags.iter().any(|t|t==CANCELLED){if let Ok(mut s)=self.state.lock(){if s.combat.len()<LIMIT||s.combat.contains_key(&e.id()){s.combat.insert(e.id(),uuid);}}}return e.level(h).and_then(|l|l.game_time(h)).is_some_and(|n|self.recall_if_due(h,e,n));}
        if !self.track(e.id(),uuid){let _=self.unlock(h,e,&tags);}
        true
    }
    /// Source Greg follows a Herobrine supporter, staying within 10 blocks
    /// when safe or 18 with a threat; avoids enemies within twelve blocks.
    /// Use only actors already in the bounded combat neighbourhood.
    pub fn support(&self,h:&mut dyn ServerHost,e:EntityRef,enemy:Option<(EntityRef,[f64;3])>,near:&[(EntityRef,[f64;3],String)]){
        let (Some(m),Some(at),Some(level))=(h.mob(e),e.position(h),e.level(h))else{return;};
        let _=m.set_target(h,None);
        let ally=near.iter().filter(|(a,_,k)|a.id()!=e.id()&&(super::skills::is_boss(k)||k==super::elite_knocked::KNOCKED)&&k!=GREG&&a.is_alive(h)==Some(true)&&a.vehicle(h).is_none())
            .min_by(|a,b|{let u=e.known_uuid(h).unwrap_or(0);let x=super::elite_knocked::protected_by(h,a.0,u);let y=super::elite_knocked::protected_by(h,b.0,u);y.cmp(&x).then_with(||super::dist2(at,a.1).total_cmp(&super::dist2(at,b.1))) });
        let threat=enemy.map(|(_,p)|p);let danger=threat.is_some_and(|p|super::dist2(at,p)<144.);
        if danger{
            let p=threat.unwrap();let dx=at[0]-p[0];let dz=at[2]-p[2];let n=dx.hypot(dz).max(0.01);
            let q=if let Some((_,a,_))=ally{let d=[a[0]-p[0],a[2]-p[2]];let len=d[0].hypot(d[1]).max(0.01);[a[0]+d[0]/len*7.,a[1],a[2]+d[1]/len*7.]}else{[at[0]+dx/n*10.,at[1],at[2]+dz/n*10.]};
            if let Some(site)=super::reinforcements::safe_column(h,level,q.map(|v|v.floor())){let _=m.move_to(h,site,1.3);}else{let _=m.move_to(h,q,1.25);}return;
        }
        if let Some((_,p,_))=ally{let max=if threat.is_some(){18.}else{10.};if super::dist2(at,*p)>max*max{let _=m.move_to(h,*p,1.15);}else{let _=m.stop(h);}if let Some(t)=threat{let _=m.look_at(h,t);}else{let _=m.look_at(h,*p);}}
        else if let Some(p)=threat{let _=m.stop(h);let _=m.look_at(h,p);}
    }
    fn particles(&self,h:&mut dyn ServerHost,e:EntityRef,count:i32){
        if let (Some(level),Some(at),Some(key))=(e.level(h),e.position(h),self.particle.lock().ok().and_then(|k|*k)){
            let _=level.send_particles(h,&ParticleOptions::simple(key),None,[at[0],at[1]+0.4,at[2]],[0.6,0.8,0.6],0.04,count);
        }
    }
    fn summon(&self,h:&mut dyn ServerHost,e:EntityRef,level:LevelRef,at:[f64;3],owner:u128,p:Plan){
        if !super::encounters::enabled(h,level)||matches!(level.difficulty(h),None|Some("peaceful"|"minecraft:peaceful")){return;}
        let Some(near)=level.entities_in(h,[at[0]-20.,at[1]-12.,at[2]-20.],[at[0]+20.,at[1]+12.,at[2]+20.])else{return;};
        if near.len()>256{return;}
        let count=near.iter().filter(|&&e|e.is_alive(h)==Some(true)&&super::kind_of(h,e).is_some_and(|k|super::npc(&k))).count();
        let roll=owner as u64^p.start as u64;let list=troops(roll,p.night,12usize.saturating_sub(count));
        let players:Vec<_>=h.players().server_players().into_iter().filter(|p|p.level(h)==Some(level)).filter_map(|p|p.entity().position(h)).collect();
        let mut spots=Vec::new();let horde=list.len()>3;let yaw=e.rotation(h).map(|r|r[0]).unwrap_or(0.);let (sin,cos)=(yaw as f64).to_radians().sin_cos();
        let offsets=if horde{
            // Source random placement inside radius20. Spread the mobile cap
            // over two rings and use deterministic phase per escape.
            (0..24).map(|i|{let angle=std::f64::consts::TAU*(i%12)as f64/12.+(roll%628)as f64*0.01;let radius=if i<12{8.}else{16.};(angle.cos()*radius,angle.sin()*radius)}).collect::<Vec<_>>()
        }else{
            let local=if p.night{vec![(1.,0.),(3.,0.),(3.,1.),(3.,-1.)]}else{vec![(0.,1.),(0.,-1.),(1.,0.),(3.,0.),(3.,1.),(3.,-1.),(0.,3.),(0.,-3.)]};
            local.into_iter().map(|(f,s)|(-sin*f+cos*s,cos*f+sin*s)).collect()
        };
        for (x,z) in offsets{
            let column=[(at[0]+x).floor()+0.5,at[1].floor(),(at[2]+z).floor()+0.5];
            let Some(site)=super::reinforcements::safe_column(h,level,column)else{continue;};
            if players.iter().any(|q|super::dist2(*q,site)<4.)||spots.iter().any(|p|super::dist2(*p,site)<0.75){continue;}spots.push(site);if spots.len()>=list.len(){break;}
        }
        for (kind,site) in list.into_iter().zip(spots){
            let Some(clone)=level.spawn_mob(h,kind,site,SpawnReason::Reinforcement)else{continue;};
            let _=clone.set_rotation(h,yaw,0.);
            if kind==SHADOW_LOW{
                let Some(id)=clone.uuid(h)else{let _=clone.discard(h);continue;};let end=p.start.saturating_add(END+10);
                if !clone.add_tag(h,&escort_tag(owner,end))||!self.state.lock().is_ok_and(|mut s|{if s.escorts.len()>=48{false}else{s.escorts.insert(clone.id(),(id,end));true}}){let _=clone.discard(h);}
            }
        }
        let _=level.play_sound(h,"annoying_villagers_nclr:herobrine_understood",at,SoundSource::Hostile,0.8,1.);
        self.particles(h,e,26);
    }
    fn hooked(&self,h:&mut dyn ServerHost,e:EntityRef,level:LevelRef,at:[f64;3])->bool{
        let Some(near)=level.entities_in(h,at.map(|v|v-8.),at.map(|v|v+8.))else{return false;};
        if near.len()>128{return false;}
        let hooks:Vec<_>=near.into_iter().filter_map(|hook|h.fishing_hook(hook)).take(8).collect();
        for hook in hooks{
            if hook.hooked_in(h)!=Some(e){continue;}
            let Some(player)=hook.player_owner(h)else{continue;};
            if !super::skills::safe_target(h,player){continue;}
            let id=hook.entity().id();
            let fresh=self.state.lock().is_ok_and(|mut s|{
                let Some(a)=s.active.get_mut(&e.id())else{return false;};
                if a.seen.len()>=16||a.seen.contains(&id){false}else{a.seen.push(id);true}
            });
            if fresh&&level.with_random(h,|r|r.next_float()<0.8).unwrap_or(false){return true;}
        }
        false
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
        if tick%5!=0{return;}
        let (loaded,damaged)=self.state.lock().map(|mut s|{
            let n=s.loaded.len().min(16);let loaded=s.loaded.drain(..n).collect::<Vec<_>>();
            let n=s.damaged.len().min(16);let damaged=s.damaged.drain(..n).collect::<Vec<_>>();(loaded,damaged)
        }).unwrap_or_default();
        for id in damaged{if let Some(e)=h.entity(id).filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(GREG)){let _=self.begin(h,e,false);}}
        for id in loaded{
            let Some(e)=h.entity(id)else{continue;};
            let (Some(k),Some(tags),Some(uuid))=(super::kind_of(h,e),e.tags(h),e.known_uuid(h))else{continue;};
            if k==GREG{let _=self.observe(h,e,&k);}
            else if k==SHADOW_LOW{if let Some((_,end))=tags.iter().find_map(|t|parse_escort(t)){if let Ok(mut s)=self.state.lock(){if s.escorts.len()<48{s.escorts.insert(id,(uuid,end));}}}}
        }
        let active=self.state.lock().map(|s|s.active.clone()).unwrap_or_default();
        for (id,record) in active{
            let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(record.uuid)&&e.is_alive(h)==Some(true))else{self.forget(id);continue;};
            let (Some(tags),Some(level),Some(at))=(e.tags(h),e.level(h),e.position(h))else{continue;};
            let Some(mut p)=plan(&tags)else{self.forget(id);continue;};
            let Some(now)=level.game_time(h)else{continue;};
            let age=now.saturating_sub(p.start).max(0);
            if tags.iter().any(|t|t==CANCELLED){let _=self.unlock(h,e,&tags);continue;}
            pose(h,e);
            if age>=END{
                if e.discard(h){self.forget(id);announce_at(h,level,at,"Greg 已撤离");}
                else if age>=END+100{let _=self.unlock(h,e,&tags);}
                continue;
            }
            if age>=SUMMON&&!p.spawned{p.spawned=true;if update(h,e,&tags,p){self.summon(h,e,level,at,record.uuid,p);}continue;}
            if p.spawned&&self.hooked(h,e,level,at){let _=self.unlock(h,e,&tags);continue;}
            if tick%10==0{self.particles(h,e,12);}
        }
        if tick%20==0{
            let combat=self.state.lock().map(|s|s.combat.clone()).unwrap_or_default();let mut stale=Vec::new();for (id,u) in combat{if !h.entity(id).is_some_and(|e|e.known_uuid(h)==Some(u)&&e.is_alive(h)==Some(true)&&e.tags(h).is_some_and(|t|t.iter().any(|s|s.starts_with(super::invasion::RECALL))&&!t.iter().any(|s|s==CANCELLED))){stale.push(id);}}if let Ok(mut s)=self.state.lock(){for id in stale{s.combat.remove(&id);}}
            let escorts=self.state.lock().map(|s|s.escorts.clone()).unwrap_or_default();
            for (id,(uuid,end)) in escorts{
                let ent=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&e.is_alive(h)==Some(true));
                let done=ent.is_none()||ent.is_some_and(|e|e.level(h).and_then(|l|l.game_time(h)).is_some_and(|n|n>=end));
                if done{if let Some(e)=ent{let _=e.discard(h);}if let Ok(mut s)=self.state.lock(){s.escorts.remove(&id);}}
            }
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn day_and_night_escape_troops_respect_caps(){
        for roll in 0..100{assert!((2..=3).contains(&troops(roll,false,8).len()));assert!((1..=8).contains(&troops(roll,true,8).len()));assert!(troops(roll,true,0).is_empty());assert!(troops(roll,false,1).len()<=1);}
        assert!(!night(12999));assert!(night(13000));assert!(night(23000));assert!(!night(24000));assert_eq!(troops(4,true,12).len(),10);assert_eq!(troops(1|(9<<13),true,12).len(),12);
    }
    #[test]fn escape_state_and_escort_ownership(){
        let p=Plan{start:20,night:true,spawned:false};assert_eq!(Plan::parse(&p.tag()),Some(p));assert!(Plan::parse("av_greg_escape_v1_10_2_0").is_none());
        assert_eq!(parse_escort(&escort_tag(3,90)),Some((3,90)));assert!(parse_escort(&escort_tag(0,90)).is_none());
    }
}
