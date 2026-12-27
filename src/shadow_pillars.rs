//! Three DarkOb reserves of full Shadow Herobrine. Item displays represent
//! the original hovering short pillars; firing swaps a display for a real
//! registered thrown projectile. All authoritative charges live on the boss.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const SHADOW:&str="annoying_villagers_nclr:shadow_herobrine";
const PILLAR:&str="annoying_villagers_nclr:dark_obsidian_pillar_projectile";
const STATE:&str="av_darkob_state_v1_";
const MARKER:&str="av_darkob_display_v1_";
const LIMIT:usize=12;
const ALL:u8=0b111;
const TELEGRAPH:i64=40;
const PARRY:i64=40;
#[derive(Clone,Copy,Debug,Default,Eq,PartialEq)]
struct Saved{revision:u64,mask:u8,ready:i64,fire:i64,parry:i64,second:bool}
impl Saved{
    fn tag(self)->String{format!("{STATE}{}_{}_{}_{}_{}_{}",self.revision,self.mask,self.ready,self.fire,self.parry,u8::from(self.second))}
    fn parse(s:&str)->Option<Self>{
        let mut p=s.strip_prefix(STATE)?.split('_');
        let revision=p.next()?.parse().ok()?;let mask=p.next()?.parse().ok()?;
        let ready=p.next()?.parse().ok()?;let fire=p.next()?.parse().ok()?;let parry=p.next()?.parse().ok()?;
        let second=match p.next()?{"0"=>false,"1"=>true,_=>return None};
        (p.next().is_none()&&mask<=ALL&&ready>=0&&fire>=0&&parry>=0).then_some(Self{revision,mask,ready,fire,parry,second})
    }
    fn touch(&mut self){self.revision=self.revision.saturating_add(1);}
    fn cooldown(&mut self,now:i64,seed:u128){self.ready=now.saturating_add(200+((seed as u64^now as u64)%400) as i64);}
    fn consume(&mut self,slot:usize,now:i64,seed:u128){
        self.mask&=!(1<<slot);if self.mask==0{self.cooldown(now,seed);}self.touch();
    }
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Link{id:u32,uuid:u128}
fn link(h:&dyn Host,e:EntityRef)->Option<Link>{Some(Link{id:e.id(),uuid:e.known_uuid(h)?})}
fn resolve(h:&dyn ServerHost,l:Link)->Option<EntityRef>{h.entity(l.id).filter(|e|e.known_uuid(h)==Some(l.uuid))}
#[derive(Clone,Copy)]
struct Entry{owner:Link,target:Option<Link>,markers:[Option<Link>;3],saved:Saved,dirty:bool,now:i64}
#[derive(Clone,Copy)]
struct Counter{owner:Link,target:Link,marker:Link,slot:usize}
#[derive(Default)]
struct Runtime{entries:HashMap<u128,Entry>,cleanup:VecDeque<u32>,loaded_owners:VecDeque<u32>,counter:VecDeque<Counter>,tick:u64,flight_until:u64}
#[derive(Default)]
pub struct ShadowPillars{state:Mutex<Runtime>}
fn marker_tag(owner:u128,slot:usize)->String{format!("{MARKER}{owner:032x}_{slot}")}
fn parse_marker(s:&str)->Option<(u128,usize)>{
    let (uuid,slot)=s.strip_prefix(MARKER)?.split_once('_')?;
    if uuid.len()!=32{return None;}
    let id=u128::from_str_radix(uuid,16).ok()?;let slot=slot.parse::<usize>().ok()?;
    (id!=0&&slot<3).then_some((id,slot))
}
fn point(eye:[f64;3],yaw:f32,slot:usize)->[f64;3]{
    if slot==0{return [eye[0],eye[1]+2.,eye[2]];}
    let (s,c)=(yaw as f64).to_radians().sin_cos();
    let sign=if slot==1{-2.}else{2.};
    [eye[0]+sign*c,eye[1],eye[2]+sign*s]
}
fn eligible(h:&dyn ServerHost,owner:EntityRef,target:EntityRef)->bool{
    owner.level(h)==target.level(h)&&owner.is_alive(h)==Some(true)&&super::skills::safe_target(h,target)
        &&!super::friends(h,owner,target)&&owner.position(h).zip(target.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=24.*24.)
}
fn target(h:&dyn ServerHost,owner:EntityRef,e:Entry)->Option<EntityRef>{
    e.target.and_then(|t|resolve(h,t)).filter(|&t|eligible(h,owner,t))
}
fn sound(h:&mut dyn ServerHost,e:EntityRef,id:&str){
    if let (Some(level),Some(at))=(e.level(h),e.position(h)){let _=level.play_sound(h,id,at,SoundSource::Hostile,0.65,1.);}
}
fn position(h:&dyn Host,owner:EntityRef,slot:usize)->Option<[f64;3]>{
    let yaw=owner.rotation(h)?[0];if !yaw.is_finite(){return None;}
    Some(point(owner.eye_position(h)?,yaw,slot))
}
fn make_marker(h:&mut dyn ServerHost,owner:EntityRef,uuid:u128,slot:usize)->Option<Link>{
    let (level,at)=(owner.level(h)?,position(h,owner,slot)?);
    if !level.is_loaded(h,at.map(|v|v.floor() as i32)){return None;}
    let item=super::make_stack(h,PILLAR)?;
    let dim=level.dimension().id(h)?;
    let id=h.summon(&dim,"minecraft:item_display",at,Compound::new())?;
    let e=h.entity(id)?;
    if !e.add_tag(h,&marker_tag(uuid,slot)){let _=e.discard(h);return None;}
    let (Some(display),Some(uuid))=(h.display(e),e.uuid(h))else{let _=e.discard(h);return None;};
    if display.set_item(h,Some(item)).ok()!=Some(true){let _=e.discard(h);return None;}
    let _=display.set_item_context(h,ItemDisplayContext::Fixed);
    let _=display.set_transformation(h,Transformation{scale:[0.8;3],..Transformation::IDENTITY});
    let _=display.set_teleport_duration(h,2);Some(Link{id:e.id(),uuid})
}
fn discard_marker(h:&mut dyn ServerHost,l:Link,owner:u128,slot:usize){
    if let Some(e)=resolve(h,l).filter(|e|super::kind_of(h,*e).as_deref()==Some("minecraft:item_display")&&e.tags(h).is_some_and(|t|t.iter().any(|s|parse_marker(s)==Some((owner,slot))))){let _=e.discard(h);}
}
fn fire(h:&mut dyn ServerHost,owner:EntityRef,target:EntityRef,at:[f64;3])->bool{
    if !eligible(h,owner,target)||!owner.level(h).is_some_and(|l|l.is_loaded(h,at.map(|v|v.floor() as i32))){return false;}
    let Some(to)=target.eye_position(h)else{return false;};
    let d=std::array::from_fn::<_,3,_>(|i|to[i]-at[i]);
    let len=d.iter().map(|x|x*x).sum::<f64>().sqrt();if !len.is_finite()||len<0.01{return false;}
    let yaw=(-d[0].atan2(d[2])).to_degrees() as f32;
    let pitch=(-d[1].atan2(d[0].hypot(d[2]))).to_degrees() as f32;
    let (Some(l),Some(item),Ok(kind))=(h.living(owner),super::make_stack(h,PILLAR),Identifier::parse(PILLAR))else{return false;};
    let _=owner.set_rotation(h,yaw,pitch);
    let Some(p)=h.spawn_projectile_from_rotation(l,&kind,&item,0.,2.,0.)else{return false;};
    let e=p.entity();
    if !e.teleport_to(h,at,Some([yaw,pitch]))||!e.set_velocity(h,d.map(|x|2.*x/len)){
        let _=e.discard(h);return false;
    }
    true
}
impl ShadowPillars{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=Runtime::default();}}
    pub fn join(&self,event:&EntityJoinLevelEvent<'_>){
        if !event.loaded_from_disk{return;}
        if let Ok(mut s)=self.state.lock(){
            match event.kind{
                "minecraft:item_display"=>if s.cleanup.len()<256{s.cleanup.push_back(event.entity);},
                SHADOW=>if s.loaded_owners.len()<128{s.loaded_owners.push_back(event.entity);},
                PILLAR=>{s.flight_until=s.tick.saturating_add(400);},
                _=>{}
            }
        }
    }
    pub fn engage(&self,h:&mut dyn ServerHost,owner:EntityRef,t:EntityRef)->bool{
        if !eligible(h,owner,t){return false;}
        let _=owner.uuid(h);let _=t.uuid(h);
        let (Some(o),Some(t),Some(now))=(link(h,owner),link(h,t),owner.level(h).and_then(|l|l.game_time(h)))else{return false;};
        let form=super::boss_phase::form(h,owner);if form==1{return false;}
        let has=self.state.lock().is_ok_and(|s|s.entries.contains_key(&o.uuid));
        let init=if has{None}else{
            let Some(tags)=owner.tags(h)else{return false;};
            let stored=tags.iter().filter_map(|s|Saved::parse(s)).max_by_key(|s|s.revision).unwrap_or_default();
            if tags.iter().any(|t|t.starts_with(STATE))&&!tags.iter().any(|t|Saved::parse(t).is_some()){return false;}
            Some(Entry{owner:o,target:Some(t),markers:[None;3],saved:stored,dirty:false,now})
        };
        self.state.lock().is_ok_and(|mut s|{
            if let Some(init)=init{if s.entries.len()>=LIMIT{return false;}s.entries.entry(o.uuid).or_insert(init);}
            let Some(e)=s.entries.get_mut(&o.uuid)else{return false;};
            e.owner=o;e.target=Some(t);e.now=now;
            if form==2&&!e.saved.second{e.saved.second=true;e.saved.ready=now;e.saved.touch();e.dirty=true;}
            e.saved.mask!=0||now>=e.saved.ready
        })
    }
    pub fn defend(&self,r:&mut dyn LevelRandomHost,event:&LivingIncomingDamageEvent<'_>)->Flow{
        if event.kind!=SHADOW||event.entity<=0||event.source.causing<=0||event.source.causing==event.entity{return Flow::Continue;}
        let candidate=self.state.lock().ok().and_then(|s|s.entries.values().find(|e|e.owner.id==event.entity as u32&&e.saved.second&&e.now>=e.saved.parry&&e.target.is_some_and(|t|t.id==event.source.causing as u32)
                &&e.markers.iter().enumerate().any(|(i,l)|l.is_some()&&e.saved.mask&(1<<i)!=0)).copied());
        let Some(candidate)=candidate else{return Flow::Continue;};
        // Original takes its DarkOb parry branch on approximately half of hits.
        let Some(mut random)=r.random()else{return Flow::Continue;};
        let parry=random.next_int_bound(2)==Ok(0);if !r.set_random(random)||!parry{return Flow::Continue;}
        self.state.lock().map(|mut s|{
            if s.counter.len()>=LIMIT{return Flow::Continue;}
            let Some(e)=s.entries.get_mut(&candidate.owner.uuid)else{return Flow::Continue;};
            if !e.saved.second||e.now<e.saved.parry||e.target!=candidate.target{return Flow::Continue;}
            let Some(t)=e.target else{return Flow::Continue;};
            let Some(slot)=(0..3).find(|i|e.saved.mask&(1<<i)!=0&&e.markers[*i].is_some())else{return Flow::Continue;};
            let Some(marker)=e.markers[slot].take()else{return Flow::Continue;};
            e.saved.parry=e.now.saturating_add(PARRY);
            e.saved.consume(slot,e.now,e.owner.uuid);e.dirty=true;
            let counter=Counter{owner:e.owner,target:t,marker,slot};s.counter.push_back(counter);
            Flow::Cancel
        }).unwrap_or(Flow::Continue)
    }
    fn persist(&self,h:&mut dyn ServerHost,owner:EntityRef,id:u128){
        let Some(e)=self.state.lock().ok().and_then(|s|s.entries.get(&id).copied()).filter(|e|e.dirty)else{return;};
        let Some(tags)=owner.tags(h)else{return;};
        let tag=e.saved.tag();
        if !tags.iter().any(|t|t==&tag)&&!owner.add_tag(h,&tag){return;}
        for old in tags.iter().filter(|t|Saved::parse(t).is_some()&&**t!=tag){let _=owner.remove_tag(h,old);}
        if let Ok(mut s)=self.state.lock(){if let Some(current)=s.entries.get_mut(&id){if current.saved.revision==e.saved.revision{current.dirty=false;}}}
    }
    fn clear(&self,h:&mut dyn ServerHost,e:Entry,now:i64){
        let markers=self.state.lock().ok().and_then(|mut s|s.entries.get_mut(&e.owner.uuid).map(|v|{
            let markers=v.markers;v.markers=[None;3];v.saved.mask=0;v.saved.ready=now;v.saved.fire=0;v.saved.touch();v.dirty=true;markers
        })).unwrap_or([None;3]);
        for (i,m) in markers.into_iter().enumerate(){if let Some(m)=m{discard_marker(h,m,e.owner.uuid,i);}}
    }
    fn remove(&self,h:&mut dyn ServerHost,e:Entry){
        let removed=self.state.lock().ok().and_then(|mut s|s.entries.remove(&e.owner.uuid)).unwrap_or(e);
        for (i,m) in removed.markers.into_iter().enumerate(){if let Some(m)=m{discard_marker(h,m,e.owner.uuid,i);}}
    }
    fn attach_marker(&self,h:&mut dyn ServerHost,owner:EntityRef,id:u128,slot:usize,now:i64,summon:bool)->bool{
        let Some(marker)=make_marker(h,owner,id,slot)else{return false;};
        let accepted=self.state.lock().is_ok_and(|mut s|{
            let Some(e)=s.entries.get_mut(&id)else{return false;};
            if e.markers[slot].is_some()||!summon&&e.saved.mask&(1<<slot)==0{return false;}
            e.markers[slot]=Some(marker);
            if summon{
                if e.saved.mask==0{e.saved.fire=now.saturating_add(TELEGRAPH);}
                e.saved.mask|=1<<slot;e.saved.touch();e.dirty=true;
            }
            true
        });
        if !accepted{discard_marker(h,marker,id,slot);}
        accepted
    }
    fn active(&self,id:u128)->Option<Entry>{self.state.lock().ok()?.entries.get(&id).copied()}
    pub fn hears(&self)->bool{self.state.lock().is_ok_and(|s|!s.counter.is_empty()||s.flight_until>s.tick)}
    pub fn impact(&self,h:&mut dyn ServerHost,event:&ProjectileImpactEvent<'_>)->Flow{
        if event.kind!=PILLAR{return Flow::Continue;}
        if let Some(id)=event.entity{
            let Some(t)=h.entity(id)else{return Flow::Continue;};
            if !super::skills::safe_target(h,t)||h.entity(event.owner).is_some_and(|o|super::friends(h,o,t)){return Flow::Cancel;}
            // Original applies a long stun; native slowness is the compatibility equivalent.
            super::story::effect(h,t,"minecraft:slowness",40,1);
        }
        Flow::Continue
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,skills:&super::skills::Skills){
        let (cleanup,loaded,counters)=self.state.lock().map(|mut s|{
            s.tick=tick;let n=s.cleanup.len().min(16);let clean=s.cleanup.drain(..n).collect::<Vec<_>>();
            let n=s.loaded_owners.len().min(16);let loaded=s.loaded_owners.drain(..n).collect::<Vec<_>>();
            let n=s.counter.len().min(2);let c=s.counter.drain(..n).collect::<Vec<_>>();
            (clean,loaded,c)
        }).unwrap_or_default();
        for id in cleanup{
            if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some("minecraft:item_display")&&e.tags(h).is_some_and(|t|t.iter().any(|s|parse_marker(s).is_some()))){let _=e.discard(h);}
        }
        // Recreate cosmetic reserves when the tagged owner returns, even
        // before it reacquires a target. Old saved display entities are removed.
        for id in loaded{
            let Some(o)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(SHADOW))else{continue;};
            let (Some(owner),Some(tags),Some(now))=(link(h,o),o.tags(h),o.level(h).and_then(|l|l.game_time(h)))else{continue;};
            let Some(saved)=tags.iter().filter_map(|t|Saved::parse(t)).max_by_key(|s|s.revision)else{continue;};
            if let Ok(mut s)=self.state.lock(){
                if let Some(v)=s.entries.get_mut(&owner.uuid){v.owner=owner;v.target=None;}
                else if s.entries.len()<LIMIT{s.entries.insert(owner.uuid,Entry{owner,target:None,markers:[None;3],saved,dirty:false,now});}
            }
        }
        let entries=self.state.lock().map(|s|s.entries.values().copied().collect::<Vec<_>>()).unwrap_or_default();
        let mut budget=3usize;let mut fired=false;
        for c in counters{
            budget=budget.saturating_sub(1);
            if let (Some(o),Some(t))=(resolve(h,c.owner),resolve(h,c.target)){
                if super::boss_phase::form(h,o)==2&&h.mob(o).is_some_and(|m|m.no_ai(h)!=Some(true)){
                    // Retaliatory shot uses the visible reserve, never an unattached or stale entity.
                    if let Some(at)=resolve(h,c.marker).filter(|m|m.level(h)==o.level(h)).and_then(|m|m.position(h)){
                        fired|=fire(h,o,t,at);super::poses::send(h,o,super::poses::PARRY);
                    }
                }
            }
            discard_marker(h,c.marker,c.owner.uuid,c.slot);
        }
        for entry in entries{
            let id=entry.owner.uuid;
            let Some(owner)=resolve(h,entry.owner).filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(SHADOW))else{self.remove(h,entry);continue;};
            let Some(level)=owner.level(h)else{continue;};
            let Some(now)=level.game_time(h)else{continue;};
            if let Ok(mut s)=self.state.lock(){if let Some(e)=s.entries.get_mut(&id){e.now=now;}}
            let form=super::boss_phase::form(h,owner);
            if form==1{
                if entry.saved.mask!=0||entry.markers.iter().any(Option::is_some){self.clear(h,entry,now);}
                self.persist(h,owner,id);continue;
            }
            if form==2&&!entry.saved.second{
                if let Ok(mut s)=self.state.lock(){if let Some(e)=s.entries.get_mut(&id){e.saved.second=true;e.saved.ready=now;e.saved.touch();e.dirty=true;}}
            }
            let Some(current)=self.active(id)else{continue;};
            let target=target(h,owner,current);
            let can_cast=h.mob(owner).is_some_and(|m|m.no_ai(h)!=Some(true))&&owner.is_passenger(h)!=Some(true)&&!skills.barrage_active(h,owner);
            if can_cast&&current.saved.mask==0&&now>=current.saved.ready&&target.is_some(){
                let mut made=false;for slot in 0..3{made|=self.attach_marker(h,owner,id,slot,now,true);}
                if made{sound(h,owner,"annoying_villagers_nclr:obsidian_place");}
                else if let Ok(mut s)=self.state.lock(){if let Some(e)=s.entries.get_mut(&id){e.saved.ready=now.saturating_add(40);e.saved.touch();e.dirty=true;}}
            }
            if tick%2==0{
                let Some(current)=self.active(id)else{continue;};
                for slot in 0..3{
                    if current.saved.mask&(1<<slot)==0{continue;}
                    let mut linked=current.markers[slot].and_then(|m|resolve(h,m));
                    if linked.is_some_and(|m|m.level(h)!=Some(level)){
                        if let Some(marker)=current.markers[slot]{discard_marker(h,marker,id,slot);}
                        linked=None;
                    }
                    if linked.is_none(){
                        if let Ok(mut s)=self.state.lock(){if let Some(e)=s.entries.get_mut(&id){e.markers[slot]=None;}}
                        let _=self.attach_marker(h,owner,id,slot,now,false);
                        linked=self.active(id).and_then(|e|e.markers[slot]).and_then(|m|resolve(h,m));
                    }
                    if let Some(m)=linked{
                        if let Some(at)=position(h,owner,slot).filter(|p|level.is_loaded(h,p.map(|v|v.floor() as i32))){let _=m.teleport_to(h,at,None);}
                    }else if now>current.saved.fire.saturating_add(100){
                        if let Ok(mut s)=self.state.lock(){if let Some(e)=s.entries.get_mut(&id){e.saved.consume(slot,now,id);e.dirty=true;}}
                    }
                }
            }
            let Some(current)=self.active(id)else{continue;};
            if let Some(t)=target.filter(|_|can_cast&&current.saved.mask!=0){
                if let Some(m)=h.mob(owner){let _=m.stop(h);let _=m.set_target(h,None);}
                let _=owner.set_velocity(h,[0.;3]);
                if now>=current.saved.fire{
                    // Up, left, right. Global cap; any leftover charge remains for next tick.
                    for slot in [0,2,1]{
                        if budget==0{break;}
                        let reserved=self.state.lock().ok().and_then(|mut s|{
                            let e=s.entries.get_mut(&id)?;
                            if e.saved.mask&(1<<slot)==0{return None;}
                            let marker=e.markers[slot].take()?;
                            e.saved.consume(slot,now,id);e.dirty=true;
                            Some(marker)
                        });
                        let Some(m)=reserved else{continue;};
                        let success=resolve(h,m).filter(|e|e.level(h)==Some(level)).and_then(|e|e.position(h)).is_some_and(|at|fire(h,owner,t,at));
                        budget-=1;fired|=success;
                        // Spend attempts even if the host refuses a projectile, rather
                        // than endlessly firing from a stalled visual marker.
                        discard_marker(h,m,id,slot);
                    }
                }
            }
            self.persist(h,owner,id);
        }
        if fired{if let Ok(mut s)=self.state.lock(){s.flight_until=tick.saturating_add(400);}}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn slots_rotate_and_persist(){
        let eye=[10.,64.,20.];assert_eq!(point(eye,0.,0),[10.,66.,20.]);assert_eq!(point(eye,0.,1),[8.,64.,20.]);assert_eq!(point(eye,0.,2),[12.,64.,20.]);
        assert!((point(eye,90.,1)[2]-18.).abs()<0.001);
        let mut s=Saved{mask:ALL,..Saved::default()};s.consume(0,100,123);
        assert_eq!(s.mask,6);assert_eq!(s.ready,0);s.consume(2,100,123);s.consume(1,100,123);assert_eq!(s.mask,0);assert!((300..700).contains(&s.ready));
        assert_eq!(Saved::parse(&s.tag()),Some(s));assert!(Saved::parse("av_darkob_state_v1_1_8_0_0_0_0").is_none());
    }
    #[test]fn display_tags_are_owned_and_bounded(){
        assert_eq!(parse_marker(&marker_tag(42,2)),Some((42,2)));assert!(parse_marker(&marker_tag(42,3)).is_none());assert!(parse_marker(&marker_tag(0,1)).is_none());assert!(parse_marker("av_other_display").is_none());
    }
}
