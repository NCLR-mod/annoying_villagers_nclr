//! Five independent boss-owned Null weapons, using supported real mob types.
//! The Java 3.0.7 weapons are damage-immune Monsters whose health mirrors
//! their held tool durability (not targetable health-bar minions). Keep their
//! physical entity/UUID/held item while replacing the Java flying AI with a
//! bounded NCLR orbit/release controller and the project's own item renderer.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const NULL:&str="annoying_villagers_nclr:null";
pub const KINDS:[&str;5]=[
    "annoying_villagers_nclr:null_sword","annoying_villagers_nclr:null_axe",
    "annoying_villagers_nclr:null_pickaxe","annoying_villagers_nclr:null_shovel",
    "annoying_villagers_nclr:null_hoe",
];
const OWNER_CLAIM:&str="av_null_slot_v1_";
const MEMBER:&str="av_null_weapon_owner_v1_";
const RELEASE:&str="av_null_weapon_release_v1_";
const SECOND:&str="av_null_weapon_form2_v1";
const MAX_OWNERS:usize=8;
const MAX_LOOSE:usize=MAX_OWNERS*5*2;
const REPLACE_AFTER:i64=200;
const RELEASE_INTERVAL:i64=120;
const STRIKE_RANGE2:f64=12.25;
pub fn is_weapon(kind:&str)->bool{KINDS.contains(&kind)}
fn role(kind:&str)->Option<usize>{KINDS.iter().position(|&k|k==kind)}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Link{id:u32,uuid:u128}
fn link(h:&mut dyn ServerHost,e:EntityRef)->Option<Link>{Some(Link{id:e.id(),uuid:e.uuid(h)?})}
fn resolve(h:&dyn ServerHost,l:Link)->Option<EntityRef>{h.entity(l.id).filter(|e|e.known_uuid(h)==Some(l.uuid))}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Claim{role:usize,revision:u32,uuid:u128}
impl Claim{
    fn tag(self)->String{format!("{OWNER_CLAIM}{}_{}_{:032x}",self.role,self.revision,self.uuid)}
    fn parse(s:&str)->Option<Self>{
        let mut p=s.strip_prefix(OWNER_CLAIM)?.split('_');let role=p.next()?.parse().ok()?;let revision=p.next()?.parse().ok()?;
        let id=p.next()?;if id.len()!=32{return None;}let uuid=u128::from_str_radix(id,16).ok()?;
        (p.next().is_none()&&role<5&&uuid!=0).then_some(Self{role,revision,uuid})
    }
}
fn claims(tags:&[String])->[Option<Claim>;5]{
    let mut out=[None;5];for c in tags.iter().filter_map(|t|Claim::parse(t)){
        let old:Option<Claim>=out[c.role];if old.is_none_or(|o|(c.revision,c.uuid)>(o.revision,o.uuid)){out[c.role]=Some(c);}
    }
    out
}
fn save_claim(h:&mut dyn ServerHost,owner:EntityRef,c:Claim)->bool{
    let Some(tags)=owner.tags(h)else{return false;};let tag=c.tag();
    if !tags.iter().any(|t|t==&tag)&&!owner.add_tag(h,&tag){return false;}
    for t in tags.iter().filter(|t|Claim::parse(t).is_some_and(|old|old.role==c.role)&&**t!=tag){let _=owner.remove_tag(h,t);}
    true
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Member{owner:u128,role:usize}
impl Member{
    fn tag(self)->String{format!("{MEMBER}{:032x}_{}",self.owner,self.role)}
    fn parse(s:&str)->Option<Self>{
        let (id,role)=s.strip_prefix(MEMBER)?.split_once('_')?;if id.len()!=32{return None;}
        let owner=u128::from_str_radix(id,16).ok()?;let role=role.parse().ok()?;
        (owner!=0&&role<5).then_some(Self{owner,role})
    }
}
fn member(h:&dyn Host,e:EntityRef)->Option<Member>{
    let kind=super::kind_of(h,e)?;let role=role(&kind)?;
    e.tags(h)?.iter().filter_map(|t|Member::parse(t)).find(|m|m.role==role)
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Release{target:u128,until:i64}
impl Release{
    fn tag(self)->String{format!("{RELEASE}{:032x}_{}",self.target,self.until)}
    fn parse(s:&str)->Option<Self>{
        let (id,until)=s.strip_prefix(RELEASE)?.split_once('_')?;if id.len()!=32{return None;}
        let target=u128::from_str_radix(id,16).ok()?;let until=until.parse().ok()?;
        (target!=0&&until>=0).then_some(Self{target,until})
    }
}
fn save_release(h:&mut dyn ServerHost,e:EntityRef,r:Option<Release>)->bool{
    let Some(tags)=e.tags(h)else{return false;};let current=r.map(Release::tag);
    if let Some(tag)=current.as_ref(){if !tags.iter().any(|t|t==tag)&&!e.add_tag(h,tag){return false;}}
    let mut ok=true;
    for old in tags.iter().filter(|t|Release::parse(t).is_some()&&current.as_ref()!=Some(*t)){ok&=e.remove_tag(h,old);}
    ok
}
fn tombstone(owner:u128)->Option<ConfigPath>{ConfigPath::new(&format!("null-retired-owner-v1-{owner:032x}.dat")).ok()}
pub(crate) fn retired(h:&dyn ServerHost,owner:u128)->bool{tombstone(owner).is_some_and(|p|h.world_data_files().read(&p).is_ok_and(|v|v==[1]))}
pub fn retire(h:&dyn ServerHost,owner:u128)->bool{tombstone(owner).is_some_and(|p|h.world_data_files().write(&p,&[1]).is_ok())}
#[derive(Clone,Copy,Default)]
struct Slot{claim:Option<Claim>,entity:Option<Link>,missing:Option<i64>,release:Option<Release>,swing:Option<i64>,next_attack:i64,spin_until:i64,next_spin:i64}
#[derive(Clone,Copy)]
struct Extra{level:LevelRef,start:i64,target:Link,forward:[f64;2],hit:bool,critical:bool}
#[derive(Clone,Copy)]
struct Owner{link:Link,slots:[Slot;5],target:Option<Link>,next_release:i64,form:u8,extra:Option<Extra>}
#[derive(Clone,Copy)]
struct Loose{entity:Link,member:Member}
#[derive(Clone)]
struct Death{owner:Link,pos:[f64;3],items:Vec<ItemStack>,dropped:bool,expires:u64}
#[derive(Clone,Copy)]
struct Parry{owner:Link,weapon:Link,attacker:Link,role:usize}
#[derive(Default)]
struct State{owners:HashMap<u128,Owner>,loose:HashMap<u128,Loose>,queue:VecDeque<u32>,deaths:HashMap<u32,Death>,parries:VecDeque<Parry>,tick:u64}
#[derive(Default)]
pub struct NullWeapons{state:Mutex<State>}
pub(crate) fn orbit(at:[f64;3],role:usize,now:i64,seed:u128)->[f64;3]{
    let phase=(now.rem_euclid(1256) as f64)*0.045+(role as f64)*std::f64::consts::TAU/5.+(seed as u64%628) as f64*0.01;
    [at[0]+phase.cos()*3.,at[1]+1.05+(phase*1.7).sin()*0.65,at[2]+phase.sin()*3.]
}
pub(crate) fn safe_flight(h:&dyn ServerHost,l:LevelRef,at:[f64;3])->bool{
    l.is_loaded(h,at.map(|x|x.floor() as i32))&&l.has_collisions(h,[at[0]-0.31,at[1],at[2]-0.31,at[0]+0.31,at[1]+1.8,at[2]+0.31])==Some(false)
}
pub(crate) fn configure(h:&mut dyn ServerHost,e:EntityRef,r:usize,second:bool)->bool{
    let (Some(l),Some(m))=(h.living(e),h.mob(e))else{return false;};
    if m.no_ai(h)!=Some(true)&&!m.set_no_ai(h,true){return false;}
    let _=m.set_target(h,None);let _=m.set_can_pick_up_loot(h,false);let _=m.set_persistence_required(h);
    if e.no_gravity(h)!=Some(true)&&!e.set_no_gravity(h,true){return false;}
    if !e.set_invulnerable(h,true){return false;}
    let mut stack=if let Some(s)=l.equipment(h,EquipmentSlot::MainHand).filter(|s|s.item().id(h)==KINDS[r]){s}else{
        let Some(s)=super::make_stack(h,KINDS[r])else{return false;};
        if l.set_equipment(h,EquipmentSlot::MainHand,Some(s.clone())).ok()!=Some(true){return false;}s
    };
    if second&&!e.tags(h).is_some_and(|t|t.iter().any(|tag|tag==SECOND)){
        let ench:&[(&str,i32)]=match r{
            0=>&[("minecraft:sharpness",5),("minecraft:sweeping_edge",5)],
            1=>&[("minecraft:smite",5),("minecraft:fire_aspect",2)],
            2=>&[("minecraft:efficiency",5),("minecraft:unbreaking",3)],
            3=>&[("minecraft:unbreaking",5),("minecraft:mending",1)],
            _=>&[("minecraft:knockback",5)],
        };
        let patch=Compound::from([("minecraft:enchantments".into(),Tag::compound(ench.iter().map(|&(id,n)|(id,Tag::Int(n)))))]);
        if stack.apply_components(&patch).is_ok()&&l.set_equipment(h,EquipmentSlot::MainHand,Some(stack.clone())).ok()==Some(true){let _=e.add_tag(h,SECOND);}
    }
    if let Some(max)=h.max_damage(stack.item()){let remaining=max.saturating_sub(stack.damage()).clamp(1,100);let _=l.set_health(h,remaining as f32);}
    true
}
pub(crate) fn move_tool(h:&mut dyn ServerHost,e:EntityRef,level:LevelRef,target:[f64;3],released:bool){
    let Some(at)=e.position(h)else{return;};
    if !safe_flight(h,level,target){return;}
    let d:[f64;3]=std::array::from_fn(|i|target[i]-at[i]);
    let len=d.iter().map(|v|v*v).sum::<f64>().sqrt();
    if !len.is_finite()||len<0.03{return;}
    if len>12.&&!released{let _=e.teleport_to(h,target,None);return;}
    let step=if released{1.4}else{0.9};
    let delta=d.map(|v|v*(step/len).min(1.));
    let _=super::compat_fly_step(h,e,delta);let _=e.set_velocity(h,[0.;3]);
    let yaw=(-d[0].atan2(d[2])).to_degrees() as f32;
    let pitch=(-d[1].atan2(d[0].hypot(d[2]))).to_degrees() as f32;
    let _=e.set_rotation(h,yaw,pitch);
}
fn valid_target(h:&dyn ServerHost,owner:EntityRef,target:EntityRef)->bool{
    owner.level(h)==target.level(h)&&owner.is_alive(h)==Some(true)&&super::skills::safe_target(h,target)
        &&!super::friends(h,owner,target)&&!super::kind_of(h,target).is_some_and(|k|is_weapon(&k))
        &&owner.position(h).zip(target.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=32.*32.)
}
pub(crate) fn strike(h:&mut dyn ServerHost,owner:EntityRef,weapon:EntityRef,target:EntityRef,r:usize)->bool{
    if !valid_target(h,owner,target)||weapon.level(h)!=target.level(h){return false;}
    let (Some(level),Some(a),Some(b),Some(l))=(weapon.level(h),weapon.eye_position(h),target.eye_position(h),h.living(weapon))else{return false;};
    if super::dist2(a,b)>STRIKE_RANGE2||!level.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss){return false;}
    let Some(stack)=l.equipment(h,EquipmentSlot::MainHand).filter(|s|s.item().id(h)==KINDS[r])else{return false;};
    // Source base attack 0, modified by the held item and its enchantments.
    // Use the engine's actual attributes and enchantment preview; fallback
    // to the native netherite role value when the template cannot read it.
    let base=l.attribute_value(h,"minecraft:attack_damage").filter(|d|d.is_finite()&&*d>0.).unwrap_or([7.,9.,5.,5.5,1.][r]) as f32;
    let resource=ItemResource::of(&stack);
    let bonus=resource.attack_damage_bonus(h,l,target,base).unwrap_or(0.);
    let amount=(base+bonus).clamp(1.,20.);
    let player=super::kind_of(h,owner).as_deref()==Some("minecraft:player");
    let damage=if player{"minecraft:player_attack"}else{"minecraft:mob_attack"};
    if target.hurt(h,damage,amount,Some(if player{weapon}else{owner}),Some(owner))!=Some(true){return false;}
    let flame=stack.enchantments().iter().find(|(id,_)|id=="minecraft:fire_aspect").map(|(_,n)|*n).unwrap_or(0);
    if flame>0{let _=target.set_remaining_fire_ticks(h,(flame*80).min(320) as i32);}
    // NCLR Native26.3 does not expose EnchantmentHelper.modifyKnockback.
    // Preserve vanilla Knockback I/II using the equipped stack's actual level;
    // arbitrary data-driven enchantment knockback effects cannot be queried here.
    if let Some(k)=stack.enchantments().iter().find(|(id,_)|id=="minecraft:knockback").map(|(_,n)|*n as f32).filter(|k|k.is_finite()&&*k>0.){
        if super::kind_of(h,target).as_deref()!=Some("minecraft:player"){
            let dx=b[0]-a[0];let dz=b[2]-a[2];let n=dx.hypot(dz).max(0.01);let strength=f64::from(k).min(5.)*0.18;
            let _=target.set_velocity(h,[dx/n*strength,0.2,dz/n*strength]);
        }
    }
    true
}
// Source first-form recalls previous live weapons, chooses a different
// one when possible; form two releases each remaining weapon then recalls
// all on the next special. A transformation cannot release.
fn release_plan(available:u8,released:u8,form:u8)->(u8,u8){
 let a=available&31;let r=released&a;let free=a&!r;
 match form{1=>(0,0),0=>(r,if free!=0{free}else{a}),_=>(if free==0{r}else{0},free)}
}
impl NullWeapons{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){
        if e.kind==NULL||is_weapon(e.kind){
            if let Ok(mut s)=self.state.lock(){if s.queue.len()<256&&!s.queue.contains(&e.entity){s.queue.push_back(e.entity);}}
        }
    }
    fn load_owner(&self,h:&mut dyn ServerHost,e:EntityRef)->bool{
        let Some(link)=link(h,e)else{return false;};
        if self.state.lock().is_ok_and(|mut s|{if let Some(v)=s.owners.get_mut(&link.uuid){v.link=link;true}else{false}}){return true;}
        let (Some(tags),Some(now))=(e.tags(h),e.level(h).and_then(|l|l.game_time(h)))else{return false;};
        let stored=claims(&tags);
        self.state.lock().is_ok_and(|mut s|{
            if let Some(v)=s.owners.get_mut(&link.uuid){v.link=link;return true;}
            if s.owners.len()>=MAX_OWNERS{return false;}
            let slots=std::array::from_fn(|i|Slot{claim:stored[i],missing:stored[i].map(|_|now),next_spin:now+100,..Slot::default()});
            s.owners.insert(link.uuid,Owner{link,slots,target:None,next_release:now+60,form:0,extra:None});true
        })
    }
    pub fn defend(&self,h:&mut dyn LevelRandomHost,event:&LivingIncomingDamageEvent<'_>)->Flow{
        if matches!(event.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world"){return Flow::Continue;}
        if is_weapon(event.kind){return Flow::Cancel;}
        if event.kind!=NULL||event.entity<=0{return Flow::Continue;}
        if matches!(event.source.damage_type,"minecraft:fall"|"minecraft:cactus"|"minecraft:wither"|"minecraft:drown"|"minecraft:wither_skull"|"minecraft:dragon_breath"|"minecraft:on_fire"|"minecraft:in_fire"){return Flow::Cancel;}
        // The archived source rolls 25% before full transformation and 50%
        // in form 2. Require an actual, still orbiting weapon and a known
        // eligible attacker; do not give an invisible block with no reserves.
        let candidate=self.state.lock().ok().and_then(|s|s.owners.values().find(|o|
            o.link.id==event.entity as u32&&o.form!=1&&o.target.is_some_and(|t|event.source.causing>0&&t.id==event.source.causing as u32)
            &&o.slots.iter().any(|slot|slot.entity.is_some()&&slot.release.is_none())).copied());
        let Some(candidate)=candidate else{return Flow::Continue;};
        let slots:Vec<_>=candidate.slots.iter().enumerate().filter_map(|(r,s)|if s.release.is_none(){s.entity.map(|w|(r,w))}else{None}).collect();
        let Some(mut random)=h.random()else{return Flow::Continue;};
        let chance=if candidate.form==2{0.5}else{0.25};
        let block=random.next_float()<chance;
        let index=random.next_int_bound(slots.len() as i32).unwrap_or(0) as usize;
        if !h.set_random(random)||!block{return Flow::Continue;}
        let (role,weapon)=slots[index];let Some(attacker)=candidate.target else{return Flow::Continue;};
        self.state.lock().map(|mut s|{
            if s.parries.len()>=16||s.owners.get(&candidate.link.uuid).is_none_or(|o|o.slots[role].entity!=Some(weapon)||o.slots[role].release.is_some()){return Flow::Continue;}
            s.parries.push_back(Parry{owner:candidate.link,weapon,attacker,role});Flow::Cancel
        }).unwrap_or(Flow::Continue)
    }
    pub fn observe(&self,h:&mut dyn ServerHost,e:EntityRef,k:&str){
        if k==NULL{
            if e.known_uuid(h).is_some_and(|id|self.state.lock().is_ok_and(|s|s.owners.contains_key(&id))){return;}
            let _=self.load_owner(h,e);
        }else if is_weapon(k){
            if e.known_uuid(h).is_some_and(|id|self.state.lock().is_ok_and(|s|s.loose.contains_key(&id)||s.owners.values().any(|o|o.slots.iter().any(|slot|slot.entity.is_some_and(|l|l.uuid==id))))){return;}
            self.attach(h,e);
        }
    }
    pub fn engage(&self,h:&mut dyn ServerHost,e:EntityRef,target:EntityRef){
        if !valid_target(h,e,target){return;}
        let _=self.load_owner(h,e);let (Some(owner),Some(t))=(e.known_uuid(h),link(h,target))else{return;};
        if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&owner){o.target=Some(t);}}
    }
    fn attach(&self,h:&mut dyn ServerHost,e:EntityRef){
        if super::player_null::is_player_weapon(h,e){return;}
        let Some(m)=member(h,e)else{let _=e.discard(h);return;};let Some(w)=link(h,e)else{return;};
        if let Some(owner)=h.entity_by_uuid(EntityUuid(m.owner)).filter(|o|super::kind_of(h,*o).as_deref()==Some(NULL)&&o.is_alive(h)==Some(true)){
            let Some(tags)=owner.tags(h)else{return;};
            let c=claims(&tags)[m.role];
            if c.is_some_and(|claim|claim.uuid!=w.uuid){let _=e.discard(h);return;}
            if c.is_none()&&!save_claim(h,owner,Claim{role:m.role,revision:0,uuid:w.uuid}){let _=e.discard(h);return;}
            let _=self.load_owner(h,owner);
            let second=super::boss_phase::form(h,owner)==2;
            if !configure(h,e,m.role,second){return;}
            let claim=c.unwrap_or(Claim{role:m.role,revision:0,uuid:w.uuid});
            let release=e.tags(h).and_then(|t|t.iter().filter_map(|s|Release::parse(s)).max_by_key(|x|x.until));
            let now=owner.level(h).and_then(|l|l.game_time(h)).unwrap_or(0);
            if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&m.owner){
                if o.slots[m.role].entity==Some(w)&&o.slots[m.role].claim==Some(claim){s.loose.remove(&w.uuid);return;}
                o.slots[m.role]=Slot{claim:Some(claim),entity:Some(w),release,spin_until:now+20,next_spin:now+180,..Slot::default()};
                s.loose.remove(&w.uuid);return;
            }}
        }else if retired(h,m.owner){let _=e.discard(h);return;}
        // Owner unloaded: park the weapon instead of attacking or creating a
        // duplicate. Its owner claim decides the canonical slot on reload.
        let _=configure(h,e,m.role,false);let _=e.set_velocity(h,[0.;3]);
        if let Ok(mut s)=self.state.lock(){if s.loose.len()<MAX_LOOSE||s.loose.contains_key(&w.uuid){s.loose.insert(w.uuid,Loose{entity:w,member:m});}}
    }
    fn create(&self,h:&mut dyn ServerHost,owner:EntityRef,o:Owner,level:LevelRef,r:usize,now:i64)->Option<Slot>{
        let at=owner.position(h)?;
        if !super::encounters::enabled(h,level){return None;}
        let desired=orbit(at,r,now,o.link.uuid);
        let site=[desired,[at[0]+2.,at[1]+0.5,at[2]],[at[0]-2.,at[1]+0.5,at[2]],[at[0],at[1]+2.,at[2]+2.]].into_iter().find(|&p|safe_flight(h,level,p))?;
        let e=level.spawn_mob(h,KINDS[r],site,SpawnReason::MobSummoned)?;
        let Some(w)=link(h,e)else{let _=e.discard(h);return None;};
        let m=Member{owner:o.link.uuid,role:r};
        let claim=Claim{role:r,revision:o.slots[r].claim.map(|c|c.revision.saturating_add(1)).unwrap_or(0),uuid:w.uuid};
        if !e.add_tag(h,&m.tag())||!configure(h,e,r,o.form==2)||!save_claim(h,owner,claim){let _=e.discard(h);return None;}
        super::poses::send(h,e,super::poses::NULL_SPIN);
        Some(Slot{claim:Some(claim),entity:Some(w),spin_until:now+100,next_spin:now+180,..Slot::default()})
    }
    fn available_weapon(h:&dyn ServerHost,o:&Owner,r:usize,level:LevelRef)->Option<EntityRef>{
        let slot=o.slots.get(r)?;
        let l=slot.entity?;
        if slot.claim.is_none_or(|c|c.uuid!=l.uuid||c.role!=r){return None}
        let w=resolve(h,l)?;
        (w.is_alive(h)==Some(true)&&w.level(h)==Some(level)&&member(h,w)==Some(Member{owner:o.link.uuid,role:r})).then_some(w)
    }
    fn choose_release(&self,h:&mut dyn ServerHost,owner:EntityRef,o:&mut Owner,target:EntityRef,now:i64)->bool{
        if o.form==1||!valid_target(h,owner,target){return false}
        let (Some(uuid),Some(level))=(target.known_uuid(h),owner.level(h))else{return false};
        let available:[Option<EntityRef>;5]=std::array::from_fn(|r|Self::available_weapon(h,o,r,level));
        let mask=available.iter().enumerate().fold(0u8,|m,(i,v)|m|if v.is_some(){1<<i}else{0});
        if mask==0{return false}
        let released=o.slots.iter().enumerate().fold(0u8,|m,(i,s)|m|if s.release.is_some(){1<<i}else{0});
        let (recall,candidates)=release_plan(mask,released,o.form);
        // Source START hook recalls live released weapons immediately. Only
        // forget the release once the persistent native tag removal succeeds.
        let mut recalled=false;
        for r in 0..5{
            if recall&(1<<r)==0{continue}
            let Some(w)=available[r]else{continue};
            if !save_release(h,w,None){return recalled}
            o.slots[r].release=None;o.slots[r].swing=None;recalled=true;
            if let (Some(at),Some(dims))=(owner.position(h),owner.dimensions(h)){
                let p=[at[0],at[1]+dims[1]as f64*0.65,at[2]];
                if safe_flight(h,level,p){let _=w.teleport_to(h,p,None);let _=w.set_velocity(h,[0.;3]);}
            }
        }
        if candidates==0{return recalled}
        let roles:Vec<_>=(0..5).filter(|r|candidates&(1<<r)!=0).collect();
        let Some(index)=level.with_random(h,|r|r.next_int_bound(roles.len()as i32)).and_then(Result::ok)else{return recalled};
        let Some(&r)=roles.get(index as usize)else{return recalled};
        let Some(e)=available[r]else{return recalled};
        let Some(span)=level.with_random(h,|r|r.next_int_bound(301)).and_then(Result::ok)else{return recalled};
        let until=if o.form==2{i64::MAX}else{now.saturating_add(300+i64::from(span))};
        let release=Release{target:uuid,until};
        if !save_release(h,e,Some(release)){return recalled}
        o.slots[r].release=Some(release);o.slots[r].spin_until=now+100;o.slots[r].swing=None;o.slots[r].next_attack=now;
        super::poses::send(h,e,super::poses::NULL_SPIN);
        true
    }
    pub fn extra_active(&self,h:&dyn ServerHost,e:EntityRef)->bool{
        e.known_uuid(h).is_some_and(|u|self.state.lock().is_ok_and(|s|s.owners.get(&u).is_some_and(|o|o.link.id==e.id()&&o.extra.is_some())))
    }
    pub fn try_extra(&self,h:&mut dyn ServerHost,e:EntityRef,target:EntityRef)->bool{
        if self.extra_active(h,e){return true}
        if super::poses::server_pose(h,e).is_some()||!valid_target(h,e,target)||!h.mob(e).is_some_and(|m|m.no_ai(h)!=Some(true)){return false}
        let (Some(u),Some(level),Some(t),Some(at),Some(to))=(e.known_uuid(h),e.level(h),link(h,target),e.position(h),target.position(h))else{return false};
        let Some(now)=level.game_time(h)else{return false};
        let Some(mut o)=self.state.lock().ok().and_then(|s|s.owners.get(&u).copied())else{return false};
        if o.link.id!=e.id()||o.form==1||o.form!=super::boss_phase::form(h,e)||now<o.next_release||!super::encounters::enabled(h,level){return false}
        if !(0..5).any(|r|Self::available_weapon(h,&o,r,level).is_some()){return false}
        // The source profile has two specials sharing 15%; retain the existing
        // per-boss 120t adaptation and a 20t roll interval, never free releases
        // during another attack. The existing black-hole special is separate.
        if !level.with_random(h,|r|r.next_float()<0.075).unwrap_or(false){
            if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u){o.next_release=now+20;}}
            return false
        }
        let d=[to[0]-at[0],to[2]-at[2]];let n=d[0].hypot(d[1]);
        let forward=if n.is_finite()&&n>0.001{[d[0]/n,d[1]/n]}else{[0.,1.]};
        let critical=level.with_random(h,|r|r.next_float()<0.1).unwrap_or(false);
        super::poses::send(h,e,super::poses::NULL_RELEASE);
        if super::poses::server_pose(h,e)!=Some((super::poses::NULL_RELEASE,now)){return false}
        // START hook exactly: one canonical native weapon release or the
        // source recall-all action, not a new fake weapon or delayed spawn.
        let did=self.choose_release(h,e,&mut o,target,now);
        if !did{super::poses::send(h,e,super::poses::CLEAR);o.next_release=now+20;}else{
            o.next_release=now+RELEASE_INTERVAL;
            o.extra=Some(Extra{level,start:now,target:t,forward,hit:false,critical});
        }
        if let Ok(mut s)=self.state.lock(){if s.owners.get(&u).is_some_and(|old|old.link==o.link){s.owners.insert(u,o);}}
        did
    }
    fn tick_extra(&self,h:&mut dyn ServerHost){
        let casts=self.state.lock().map(|s|s.owners.iter().filter_map(|(&u,o)|o.extra.map(|c|(u,o.link,c))).collect::<Vec<_>>()).unwrap_or_default();
        for (u,l,mut c) in casts{
            let actor=resolve(h,l).filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(NULL));
            let active=actor.is_some_and(|e|{
                let code=super::poses::NULL_RELEASE;
                if e.level(h)!=Some(c.level)||super::boss_phase::form(h,e)==1||!h.mob(e).is_some_and(|m|m.no_ai(h)!=Some(true))||super::poses::server_pose(h,e)!=Some((code,c.start)){return false}
                let Some(age)=c.level.game_time(h).and_then(|n|n.checked_sub(c.start)).filter(|n|(0..20).contains(n))else{return false};
                if let Some(m)=h.mob(e){m.stop(h);let _=m.set_target(h,None);}let _=e.set_velocity(h,[0.;3]);
                if (1..4).contains(&age)&&!c.hit{
                    if let Some(t)=resolve(h,c.target).filter(|t|valid_target(h,e,*t)){
                        if let (Some(at),Some(bb))=(e.position(h),t.bounding_box(h)){
                            let direction=e.body_yaw(h).filter(|x|x.is_finite()).map(|x|{let a=f64::from(x).to_radians();[-a.sin(),a.cos()]}).unwrap_or(c.forward);
                            let scale=h.living(e).and_then(|l|l.attribute_value(h,"minecraft:scale")).unwrap_or(1.);
                            if e.eye_position(h).zip(t.eye_position(h)).is_some_and(|(a,b)|c.level.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss))&&super::rig_hitbox::null_release_fist(age as f32,at,direction,scale,bb){
                                let damage=h.living(e).and_then(|l|l.attribute_value(h,"minecraft:attack_damage")).unwrap_or(12.).clamp(1.,40.) as f32*if c.critical{1.5}else{1.};
                                if t.hurt(h,"minecraft:mob_attack",damage,Some(e),Some(e))==Some(true){c.hit=true;}
                            }
                        }
                    }
                }
                true
            });
            if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&u).filter(|o|o.link==l){o.extra=active.then_some(c);}}
            if !active{if let Some(e)=actor{if super::poses::server_pose(h,e)==Some((super::poses::NULL_RELEASE,c.start)){super::poses::send(h,e,super::poses::CLEAR);}}}
        }
    }
    fn cleanup_owner(&self,h:&mut dyn ServerHost,uuid:u128){
        let o=self.state.lock().ok().and_then(|mut s|s.owners.remove(&uuid));
        if let Some(o)=o{for slot in o.slots{if let Some(e)=slot.entity.and_then(|l|resolve(h,l)).filter(|e|member(h,*e).is_some_and(|m|m.owner==uuid)){let _=e.discard(h);}}}
        let loose=self.state.lock().map(|s|s.loose.values().filter(|x|x.member.owner==uuid).copied().collect::<Vec<_>>()).unwrap_or_default();
        for m in loose{if let Some(e)=resolve(h,m.entity){let _=e.discard(h);}if let Ok(mut s)=self.state.lock(){s.loose.remove(&m.entity.uuid);}}
    }
    pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
        if event.kind!=NULL||event.cancelled{return;}
        let Some(e)=h.entity(event.entity)else{return;};let (Some(owner),Some(pos),Some(tags))=(link(h,e),e.position(h),e.tags(h))else{return;};
        let mut items=Vec::new();
        if e.level(h).is_some_and(|l|matches!(l.game_rule(h,"minecraft:mob_drops"),Ok(Some(GameRuleValue::Bool(true))))){
            for claim in claims(&tags).into_iter().flatten(){
                if let Some(w)=h.entity_by_uuid(EntityUuid(claim.uuid)).filter(|w|member(h,*w)==Some(Member{owner:owner.uuid,role:claim.role})){
                    if let Some(stack)=h.living(w).and_then(|l|l.equipment(h,EquipmentSlot::MainHand)).filter(|s|s.item().id(h)==KINDS[claim.role]){items.push(stack);}
                }
            }
        }
        if let Ok(mut s)=self.state.lock(){if s.deaths.len()<MAX_OWNERS*2{
            let expires=s.tick+200;s.deaths.insert(owner.id,Death{owner,pos,items,dropped:false,expires});
        }}
    }
    pub fn drops(&self,h:&mut dyn ServerHost,event:&mut LivingDropsEvent<'_>){
        if event.kind!=NULL{return;}
        let d=self.state.lock().ok().and_then(|mut s|{
            let d=s.deaths.get_mut(&event.entity)?;if d.dropped{return None;}d.dropped=true;Some(d.clone())
        });
        let Some(d)=d else{return;};
        if h.entity(event.entity).and_then(|e|e.known_uuid(h)).is_some_and(|id|id!=d.owner.uuid){return;}
        for stack in d.items{
            if event.drops.len()>=128{break;}
            if !event.drops.iter().any(|x|x.stack.item()==stack.item()){
                event.drops.push(ItemDrop::new(stack,d.pos,[0.,0.1,0.],10));
            }
        }
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
        self.tick_extra(h);
        if tick%5!=0{return;}
        let (queue,deaths,loose,parries)=self.state.lock().map(|mut s|{
            s.tick=tick;let n=s.queue.len().min(32);let q=s.queue.drain(..n).collect::<Vec<_>>();
            let n=s.parries.len().min(4);let parries=s.parries.drain(..n).collect::<Vec<_>>();
            (q,s.deaths.values().cloned().collect::<Vec<_>>(),s.loose.values().copied().collect::<Vec<_>>(),parries)
        }).unwrap_or_default();
        for p in parries{
            let (Some(o),Some(w),Some(t))=(resolve(h,p.owner),resolve(h,p.weapon),resolve(h,p.attacker))else{continue;};
            if !valid_target(h,o,t)||member(h,w)!=Some(Member{owner:p.owner.uuid,role:p.role})||o.level(h)!=w.level(h){continue;}
            if let (Some(level),Some(at))=(o.level(h),o.position(h)){
                let _=w.teleport_to(h,[at[0],at[1]+0.5,at[2]],None);
                let _=level.play_sound(h,"annoying_villagers_nclr:obsidian_hit",at,SoundSource::Hostile,0.7,1.);
                super::poses::send(h,w,super::poses::NULL_STRIKE);
            }
        }
        for d in deaths{
            if resolve(h,d.owner).is_some_and(|e|e.is_alive(h)==Some(true)){
                if let Ok(mut s)=self.state.lock(){s.deaths.remove(&d.owner.id);}continue;
            }
            let saved=retire(h,d.owner.uuid);
            self.cleanup_owner(h,d.owner.uuid);
            if saved||tick>=d.expires{if let Ok(mut s)=self.state.lock(){s.deaths.remove(&d.owner.id);}}
        }
        for id in queue{if let Some(e)=h.entity(id){if let Some(k)=super::kind_of(h,e){if k==NULL{let _=self.load_owner(h,e);}else if is_weapon(&k){self.attach(h,e);}}}}
        if tick%20==0{
            for m in loose{
                let Some(e)=resolve(h,m.entity)else{if let Ok(mut s)=self.state.lock(){s.loose.remove(&m.entity.uuid);}continue;};
                if h.entity_by_uuid(EntityUuid(m.member.owner)).is_some()||retired(h,m.member.owner){self.attach(h,e);}
            }
        }
        let mut spawn_budget=2;let mut hits=3;
        let mut owners=self.state.lock().map(|s|s.owners.values().copied().collect::<Vec<_>>()).unwrap_or_default();owners.sort_by_key(|o|o.link.uuid);
        if owners.len()>1{let n=owners.len();owners.rotate_left((tick/5) as usize%n);}
        for mut o in owners{
            let Some(owner)=resolve(h,o.link).filter(|e|e.is_alive(h)==Some(true))else{
                // A dimension change rebuilds the entity's numeric handle.
                if let Some(e)=h.entity_by_uuid(EntityUuid(o.link.uuid)).filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(NULL)){
                    let _=self.load_owner(h,e);continue;
                }
                if retired(h,o.link.uuid){self.cleanup_owner(h,o.link.uuid);}else{
                    // Drop the runtime owner only; loaded weapons keep their
                    // tags and park until a canonical owner becomes resident.
                    for slot in o.slots{if let Some(w)=slot.entity.and_then(|l|resolve(h,l)){self.attach(h,w);}}
                    if let Ok(mut s)=self.state.lock(){s.owners.remove(&o.link.uuid);}
                }
                continue;
            };
            let (Some(level),Some(at))=(owner.level(h),owner.position(h))else{continue;};let Some(now)=level.game_time(h)else{continue;};
            let form=super::boss_phase::form(h,owner);
            if form!=o.form{
                if form==1{
                    for slot in &mut o.slots{
                        if let Some(e)=slot.entity.and_then(|l|resolve(h,l)){let _=save_release(h,e,None);super::poses::send(h,e,super::poses::NULL_SPIN);}
                        slot.release=None;slot.swing=None;slot.spin_until=now+100;
                    }
                }else if form==2{
                    for (r,slot) in o.slots.iter().enumerate(){if let Some(e)=slot.entity.and_then(|l|resolve(h,l)){let _=configure(h,e,r,true);}}
                    o.next_release=now+20;
                }
                o.form=form;
            }
            if o.target.and_then(|t|resolve(h,t)).is_none_or(|t|!valid_target(h,owner,t)){
                o.target=h.mob(owner).and_then(|m|m.target(h)).map(|l|l.entity()).filter(|&t|valid_target(h,owner,t)).and_then(|e|link(h,e));
            }
            for r in 0..5{
                let m=Member{owner:o.link.uuid,role:r};
                let mut weapon=o.slots[r].entity.and_then(|l|resolve(h,l)).filter(|e|e.is_alive(h)==Some(true)&&member(h,*e)==Some(m));
                if weapon.is_none(){
                    if let Some(c)=o.slots[r].claim{
                        weapon=h.entity_by_uuid(EntityUuid(c.uuid)).filter(|e|e.is_alive(h)==Some(true)&&member(h,*e)==Some(m));
                    }
                    if let Some(e)=weapon{
                        if let Some(l)=link(h,e){o.slots[r].entity=Some(l);o.slots[r].missing=None;let _=configure(h,e,r,o.form==2);
                            o.slots[r].release=e.tags(h).and_then(|t|t.iter().filter_map(|s|Release::parse(s)).max_by_key(|p|p.until));}
                    }else{
                        let since=*o.slots[r].missing.get_or_insert(now);
                        if spawn_budget>0&&(o.slots[r].claim.is_none()||now.saturating_sub(since)>=REPLACE_AFTER)&&o.form!=1{
                            if let Some(slot)=self.create(h,owner,o,level,r,now){o.slots[r]=slot;weapon=slot.entity.and_then(|l|resolve(h,l));spawn_budget-=1;}
                        }
                    }
                }
                let Some(w)=weapon else{continue;};
                if w.level(h)!=Some(level){
                    // A local teleport cannot change dimensions. Retire the
                    // verified old member before admitting a replacement.
                    if w.discard(h){o.slots[r].entity=None;o.slots[r].release=None;o.slots[r].swing=None;o.slots[r].missing=Some(now.saturating_sub(REPLACE_AFTER));}
                    else{let _=w.set_velocity(h,[0.;3]);}
                    continue;
                }
                let slot=&mut o.slots[r];
                if slot.release.is_some_and(|p|p.until<=now)||o.form==1||h.mob(owner).is_none_or(|m|m.no_ai(h)==Some(true)){
                    let _=save_release(h,w,None);slot.release=None;slot.swing=None;
                }
                let mut t=slot.release.and_then(|p|h.entity_by_uuid(EntityUuid(p.target))).filter(|&t|valid_target(h,owner,t));
                if let Some(old)=slot.release.filter(|_|t.is_none()){
                    // Released source weapons seek another eligible target
                    // rather than attack a stale, allied or unloaded handle.
                    if let Some(next)=o.target.and_then(|t|resolve(h,t)).filter(|&t|valid_target(h,owner,t)){
                        if let Some(uuid)=next.known_uuid(h){
                            let replacement=Release{target:uuid,until:old.until};
                            if save_release(h,w,Some(replacement)){slot.release=Some(replacement);slot.swing=None;t=Some(next);}
                        }
                    }
                    if t.is_none(){let _=save_release(h,w,None);slot.release=None;slot.swing=None;}
                }
                let at_wanted=if let Some(t)=t{
                    t.eye_position(h).map(|p|[p[0],p[1]-0.6,p[2]]).unwrap_or_else(||orbit(at,r,now,o.link.uuid))
                }else{orbit(at,r,now,o.link.uuid)};
                move_tool(h,w,level,at_wanted,t.is_some());
                if w.fire_ticks(h).unwrap_or(0)>0{let _=w.set_remaining_fire_ticks(h,0);}
                if slot.release.is_none()&&slot.swing.is_none()&&now>=slot.next_spin{
                    slot.spin_until=now+100;slot.next_spin=now+180+((now as u64^o.link.uuid as u64^r as u64)%321) as i64;
                    super::poses::send(h,w,super::poses::NULL_SPIN);
                }
                if let Some(t)=t{
                    let in_range=w.eye_position(h).zip(t.eye_position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=STRIKE_RANGE2);
                    if slot.swing.is_some_and(|due|now>=due)&&hits>0{
                        if in_range{let _=strike(h,owner,w,t,r);}
                        hits-=1;slot.swing=None;slot.next_attack=now+20;
                    }else if slot.swing.is_none()&&now>=slot.next_attack&&in_range{
                        slot.swing=Some(now+8);super::poses::send(h,w,super::poses::NULL_STRIKE);
                    }
                }
            }
            // Releases are now exclusively the real NULL_EXTRA_ATTACK
            // START hook in try_extra; existing released weapons still tick.
            if let Ok(mut s)=self.state.lock(){if s.owners.get(&o.link.uuid).is_some_and(|old|old.link==o.link){s.owners.insert(o.link.uuid,o);}}
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn source_release_selection_and_recall_masks(){
        assert_eq!(release_plan(31,1,0),(1,30));assert_eq!(release_plan(1,1,0),(1,1));
        assert_eq!(release_plan(31,3,2),(0,28));assert_eq!(release_plan(31,31,2),(31,0));
        assert_eq!(release_plan(31,3,1),(0,0));assert_eq!(release_plan(0,31,2),(0,0));
        assert_eq!(release_plan(5,9,0),(1,4)); // missing stale slot is never released
    }
    #[test]fn five_roles_and_canonical_replacement(){
        for (i,k) in KINDS.iter().enumerate(){assert_eq!(role(k),Some(i));let c=Claim{role:i,revision:2,uuid:33+i as u128};assert_eq!(Claim::parse(&c.tag()),Some(c));}
        let a=Claim{role:0,revision:1,uuid:9};let b=Claim{role:0,revision:2,uuid:3};
        assert_eq!(claims(&[a.tag(),b.tag()])[0],Some(b));assert!(Claim::parse("av_null_slot_v1_5_1_00000000000000000000000000000001").is_none());
        let m=Member{owner:5,role:4};assert_eq!(Member::parse(&m.tag()),Some(m));assert!(Member::parse("av_null_weapon_owner_v1_0_4").is_none());
    }
    #[test]fn release_roundtrip_and_orbit_geometry(){
        let r=Release{target:42,until:i64::MAX};assert_eq!(Release::parse(&r.tag()),Some(r));
        assert!(Release::parse("av_null_weapon_release_v1_0000000000000000000000000000002a_-1").is_none());
        let origin=[0.,64.,0.];let pos:Vec<_>=(0..5).map(|i|orbit(origin,i,200,1)).collect();
        for (i,p) in pos.iter().enumerate(){assert!((p[0].hypot(p[2])-3.).abs()<1e-6);for q in pos.iter().skip(i+1){assert!(super::super::dist2(*p,*q)>9.);}}
    }
}
