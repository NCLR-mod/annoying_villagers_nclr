//! Four persistent sauce roles for Blue Demon. Source uses one BBQ entity
//! type with four roles, actual ally UUIDs and a final death-escape loot
//! distribution. A lost/unloaded ally never multiplies the reward.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const BBQ:&str="annoying_villagers_nclr:bbq";
const BLUE:&str=super::blue_phase::BLUE;
const TRIDENT:&str="annoying_villagers_nclr:blue_demon_trident";
const CHEST:&str="annoying_villagers_nclr:blue_demon_chestplate";
const MEMBER:&str="av_blue_sauce_owner_v1_";
const CLAIM:&str="av_blue_sauce_slot_v1_";
const FIRST:&str="av_blue_sauce_initial_v1";
const FULL:&str="av_blue_sauce_full_v1_";
const ESCAPE:&str="av_blue_sauce_escape_v1";
const LEAVE:&str="av_blue_leave_v1_";
const REWARDED:&str="av_blue_sauce_death_rewards_v1";
const NAMES:[&str;4]=["BBQ 酱","蜂蜜芥末酱","酱油","甜洋葱酱"];
const MAX:usize=6;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]struct Link{id:u32,uuid:u128}
fn link(h:&mut dyn ServerHost,e:EntityRef)->Option<Link>{Some(Link{id:e.id(),uuid:e.uuid(h)?})}
fn resolve(h:&dyn ServerHost,l:Link)->Option<EntityRef>{h.entity(l.id).filter(|e|e.known_uuid(h)==Some(l.uuid)&&e.is_alive(h)==Some(true))}
fn uuid(s:&str)->Option<u128>{(s.len()==32).then_some(())?;let u=u128::from_str_radix(s,16).ok()?;(u!=0).then_some(u)}
fn parse(s:&str,prefix:&str)->Option<(usize,u128)>{let (r,u)=s.strip_prefix(prefix)?.split_once('_')?;let r=r.parse::<usize>().ok()?;(r<4).then_some((r,uuid(u)?))}
fn member(h:&dyn Host,e:EntityRef)->Option<(usize,u128)>{e.tags(h)?.iter().find_map(|s|parse(s,MEMBER))}
pub fn controlled(h:&dyn Host,e:EntityRef)->bool{member(h,e).is_some()}
pub fn escaping(h:&dyn Host,e:EntityRef)->bool{e.tags(h).is_some_and(|t|t.iter().any(|s|s==ESCAPE))}
fn claims(h:&dyn Host,e:EntityRef)->[Option<u128>;4]{let mut v=[None;4];for (r,u) in e.tags(h).unwrap_or_default().iter().filter_map(|t|parse(t,CLAIM)){v[r]=Some(u);}v}
fn set_claim(h:&mut dyn ServerHost,e:EntityRef,r:usize,u:u128)->bool{let Some(tags)=e.tags(h)else{return false;};let tag=format!("{CLAIM}{r}_{u:032x}");if !tags.contains(&tag)&&!e.add_tag(h,&tag){return false;}for old in tags.iter().filter(|t|parse(t,CLAIM).is_some_and(|(i,_)|i==r)&&**t!=tag){let _=e.remove_tag(h,old);}true}
fn owner_has(h:&dyn Host,e:EntityRef,tag:&str)->bool{e.tags(h).is_some_and(|tags|tags.iter().any(|s|s==tag))}
fn known(h:&dyn ServerHost,u:u128,r:usize,c:Option<u128>)->Option<EntityRef>{h.entity_by_uuid(EntityUuid(c?)).filter(|e|member(h,*e)==Some((r,u))&&e.is_alive(h)==Some(true)&&!escaping(h,*e))}
fn valid(h:&dyn ServerHost,leader:EntityRef,t:EntityRef)->bool{leader.level(h)==t.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,leader,t)&&!super::kind_of(h,t).is_some_and(|k|super::null_weapons::is_weapon(&k))&&leader.position(h).zip(t.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=576.)}
fn choose(h:&dyn ServerHost,e:EntityRef)->Option<EntityRef>{let l=h.living(e)?;[h.mob(e).and_then(|m|m.target(h).map(|v|v.entity())),l.last_hurt_mob(h).map(|v|v.0),l.last_attacker(h)].into_iter().flatten().find(|&t|valid(h,e,t))}
fn setup(h:&mut dyn ServerHost,e:EntityRef,r:usize){if let Some(m)=h.mob(e){let _=m.set_persistence_required(h);let _=m.set_can_pick_up_loot(h,false);}if let Some(l)=h.living(e){let _=l.set_attribute_base(h,"minecraft:armor",10.);let _=l.set_attribute_base(h,"minecraft:attack_damage",7.);let _=l.set_attribute_base(h,"minecraft:follow_range",24.);let _=l.set_attribute_base(h,"minecraft:attack_knockback",1.);}let _=e.set_custom_name(h,Some(Text::literal(NAMES[r])));let _=e.set_custom_name_visible(h,true);}
fn spawn(h:&mut dyn ServerHost,e:EntityRef,u:u128,r:usize,full:bool)->Option<u128>{let (l,at)=(e.level(h)?,e.position(h)?);if !super::encounters::enabled(h,l){return None;}
    let angle=(u%628)as f64*0.01+r as f64*std::f64::consts::TAU/4.;let radii=if full{[20.,18.,6.,3.5]}else{[3.5,3.,4.,5.]};
    for radius in radii{let column=[at[0]+angle.cos()*radius,at[1],at[2]+angle.sin()*radius];let Some(p)=super::reinforcements::safe_column(h,l,column)else{continue;};let Some(s)=l.spawn_mob(h,BBQ,p,SpawnReason::MobSummoned)else{continue;};let Some(id)=s.uuid(h)else{let _=s.discard(h);continue;};
        if !s.add_tag(h,&format!("{MEMBER}{r}_{u:032x}"))||!set_claim(h,e,r,id){let _=s.discard(h);continue;}
        setup(h,s,r);if let Some(l)=h.living(s){let _=l.set_health(h,75.);if matches!(r,1|2){if let Some(item)=super::make_stack(h,TRIDENT){let _=l.set_equipment(h,EquipmentSlot::MainHand,Some(item));}}}
        return Some(id);
    }None
}
#[derive(Clone,Copy,Default)]struct Slot{missing:i64,attack:i64}
#[derive(Clone,Copy)]struct Boss{link:Link,slots:[Slot;4],leave:i64}
#[derive(Default)]struct Runtime{owners:HashMap<u128,Boss>,actors:HashMap<u128,Link>,queue:VecDeque<u32>}
#[derive(Default)]pub struct BlueSauces{state:Mutex<Runtime>,spark:Mutex<Option<ParticleKey>>}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]struct Reward{trident_mask:u8,chest:Option<usize>,raw_tridents:u8}
fn reward(alive:u8,held:u8)->Reward{
    let n=alive.count_ones();let mut missing=2u8.saturating_sub((held&alive&0b0110).count_ones()as u8);let mut t=0;
    let chest=if n>=3&&alive&8!=0{Some(3)}else if n==3&&alive&1!=0{Some(0)}else{None};
    for r in [3,0]{if missing>0&&alive&(1<<r)!=0{t|=1<<r;missing-=1;}}
    Reward{trident_mask:t,chest,raw_tridents:missing}
}
fn give(h:&mut dyn ServerHost,e:EntityRef,id:&str,slot:EquipmentSlot)->bool{let (Some(l),Some(mut s))=(h.living(e),super::make_stack(h,id))else{return false;};super::combat_loot::enchant_new(h,BLUE,&mut s,id==CHEST);l.equipment(h,slot).is_none()&&l.set_equipment(h,slot,Some(s)).ok()==Some(true)}
fn drop_raw(h:&mut dyn ServerHost,e:EntityRef,id:&str,count:u8){for _ in 0..count{if let Some(mut s)=super::make_stack(h,id){super::combat_loot::wear_stack(h,Some(e),BLUE,&mut s);let _=e.spawn_at_location(h,s,0.1);}}}
impl BlueSauces{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=Runtime::default();}}
    pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut p)=self.spark.lock(){*p=Some(r.particle_key("minecraft:electric_spark"));}}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if matches!(e.kind,BLUE|BBQ){if let Ok(mut s)=self.state.lock(){if s.queue.len()<128&&!s.queue.contains(&e.entity){s.queue.push_back(e.entity);}}}}
    pub fn observe(&self,h:&mut dyn ServerHost,e:EntityRef){
        match super::kind_of(h,e).as_deref(){Some(BLUE)=>{let Some(b)=link(h,e)else{return;};let Some(now)=e.level(h).and_then(|l|l.game_time(h))else{return;};let tags=e.tags(h).unwrap_or_default();let mut leave=tags.iter().filter_map(|s|s.strip_prefix(LEAVE)?.parse::<i64>().ok()).max().unwrap_or(0);if leave<=0{leave=now+1200*(60+(b.uuid%241)as i64);if !e.add_tag(h,&format!("{LEAVE}{leave}")){return;}}
            if let Ok(mut s)=self.state.lock(){if let Some(o)=s.owners.get_mut(&b.uuid){o.link=b;}else if s.owners.len()<MAX{s.owners.insert(b.uuid,Boss{link:b,slots:[Slot{missing:now+200,attack:now};4],leave});}}},
            Some(BBQ)=>{let Some((r,u))=member(h,e)else{return;};if !escaping(h,e){if super::null_weapons::retired(h,u)||h.entity_by_uuid(EntityUuid(u)).is_some_and(|o|claims(h,o)[r]!=e.known_uuid(h)){let _=e.discard(h);return;}}setup(h,e,r);if let Some(l)=link(h,e){if let Ok(mut s)=self.state.lock(){if s.actors.len()<MAX*12||s.actors.contains_key(&l.uuid){s.actors.insert(l.uuid,l);}}}},_=>{}
        }
    }
    fn fx(&self,h:&mut dyn ServerHost,e:EntityRef){if let (Some(l),Some(p),Some(k))=(e.level(h),e.position(h),self.spark.lock().ok().and_then(|p|*p)){let _=l.send_particles(h,&ParticleOptions::simple(k),None,p,[0.3,0.4,0.3],0.08,8);}}
    pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
        if event.kind!=BLUE{return;}let Some(e)=h.entity(event.entity)else{return;};let Some(u)=e.known_uuid(h)else{return;};
        if owner_has(h,e,REWARDED){return;}let _=super::null_weapons::retire(h,u);
        if !owner_has(h,e,super::blue_phase::FINAL_READY){for (r,id) in claims(h,e).into_iter().enumerate(){if let Some(a)=known(h,u,r,id){let _=a.discard(h);}}return;}
        if !e.add_tag(h,REWARDED){return;}
        let mut allies=[None;4];let mut alive=0u8;let mut held=0u8;
        for (r,id) in claims(h,e).into_iter().enumerate(){if let Some(a)=known(h,u,r,id){if r==3{if let Some(l)=h.living(a){if l.equipment(h,EquipmentSlot::MainHand).is_some_and(|s|super::blue_tridents::carried(&s)){let _=l.set_equipment(h,EquipmentSlot::MainHand,None);}}}if a.add_tag(h,ESCAPE){allies[r]=Some(a);alive|=1<<r;if h.living(a).and_then(|l|l.equipment(h,EquipmentSlot::MainHand)).is_some_and(|s|s.item().id(h)==TRIDENT){held|=1<<r;}}}}
        if let Some(v)=e.vehicle(h){if controlled(h,v){let _=e.stop_riding(h);}}
        let drops=e.level(h).is_some_and(|l|matches!(l.game_rule(h,"minecraft:mob_drops"),Ok(Some(GameRuleValue::Bool(true)))));
        let plan=reward(alive,held);let mut raw_t=plan.raw_tridents;let mut raw_c=u8::from(plan.chest.is_none());
        if drops{for r in 0..4{if plan.trident_mask&(1<<r)!=0&&!allies[r].is_some_and(|a|give(h,a,TRIDENT,EquipmentSlot::MainHand)){raw_t+=1;}}
            if let Some(r)=plan.chest{if !allies[r].is_some_and(|a|give(h,a,CHEST,EquipmentSlot::OffHand)){raw_c=1;}}
            drop_raw(h,e,TRIDENT,raw_t);drop_raw(h,e,CHEST,raw_c);
        }
        // Survivors keep actual equipment and can be chased after the leader's
        // death; non-resident old claims are retired and cannot grant copies.
        for a in allies.into_iter().flatten(){if let Some(m)=h.mob(a){let _=m.set_target(h,None);let _=m.stop(h);}self.fx(h,a);}
    }
    pub fn drop_chance(h:&dyn ServerHost,e:&GetEquipmentDropChanceEvent<'_>)->f32{
        if e.kind==BBQ&&h.entity(e.entity).is_some_and(|a|escaping(h,a))&&matches!(e.stack.item().id(h).as_str(),TRIDENT|CHEST)&&!super::blue_tridents::carried(e.stack){1.}else{0.}
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,tridents:&super::blue_tridents::BlueTridents){
        let queue=self.state.lock().map(|mut s|{let n=s.queue.len().min(12);s.queue.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();for id in queue{if let Some(e)=h.entity(id){self.observe(h,e);}}
        if tick%5!=0{return;}
        let (owners,actors)=self.state.lock().map(|s|(s.owners.clone(),s.actors.clone())).unwrap_or_default();let mut keep=HashMap::new();let mut live_actors=HashMap::new();let mut creates=0;
        for (id,l) in actors{let Some(a)=resolve(h,l)else{continue;};let Some((r,u))=member(h,a)else{continue;};
            if escaping(h,a){if tick%40==0{super::poses::send(h,a,super::poses::SAUCE_BBQ+r as u16);}if let (Some(level),Some(at),Some(m))=(a.level(h),a.position(h),h.mob(a)){
                    let nearest=h.players().server_players().into_iter().filter(|p|p.level(h)==Some(level)&&matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))).filter_map(|p|p.entity().position(h)).min_by(|p,q|super::dist2(at,*p).total_cmp(&super::dist2(at,*q)));
                    if let Some(p)=nearest.filter(|p|super::dist2(at,*p)<=576.){let dx=at[0]-p[0];let dz=at[2]-p[2];let n=dx.hypot(dz).max(0.1);let q=[at[0]+dx/n*10.,at[1],at[2]+dz/n*10.];let _=m.move_to(h,q,1.55);}else{let _=m.stop(h);}
                }}else if super::null_weapons::retired(h,u)||h.entity_by_uuid(EntityUuid(u)).is_some_and(|e|claims(h,e)[r]!=Some(id)){let _=a.discard(h);continue;}live_actors.insert(id,l);
        }
        for (u,mut b) in owners{
            let Some(e)=resolve(h,b.link)else{continue;};let (Some(l),Some(at),Some(now))=(e.level(h),e.position(h),e.level(h).and_then(|l|l.game_time(h)))else{continue;};let form=super::blue_phase::form(h,e);let cs=claims(h,e);
            if now>=b.leave&&form!=4{
                if e.discard(h){super::rare_spawn::release(h,u);let _=super::null_weapons::retire(h,u);for (r,id) in cs.into_iter().enumerate(){if let Some(a)=known(h,u,r,id){let _=a.discard(h);}}}continue;
            }
            let full=form==3;let target=choose(h,e);
            for r in 0..4{let slot=&mut b.slots[r];let mut a=known(h,u,r,cs[r]);let flag=if full{format!("{FULL}{r}")}else{FIRST.to_owned()};
                let allow=(r==0&&form<=1)||full;
                if a.is_none()&&allow&&!owner_has(h,e,&flag)&&creates<2&&(cs[r].is_none()||now>=slot.missing){if let Some(id)=spawn(h,e,u,r,full){let _=e.add_tag(h,&flag);a=known(h,u,r,Some(id));creates+=1;}}
                let Some(a)=a else{continue;};slot.missing=now+200;if allow&&!owner_has(h,e,&flag){if e.add_tag(h,&flag)&&full&&r==0{let _=e.remove_tag(h,"av_saved_by_bbq");}}
                if tick%40==0{super::poses::send(h,a,super::poses::SAUCE_BBQ+r as u16);}
                let (Some(m),Some(p))=(h.mob(a),a.position(h))else{continue;};
                if a.level(h)!=Some(l){let _=a.discard(h);continue;}
                if form==2||form==4||b.leave-now<40{
                    if a.passengers(h).is_some_and(|list|list.contains(&e)){let _=e.stop_riding(h);}
                    let q=if form==4{let angle=r as f64*std::f64::consts::TAU/4.+now as f64*0.16;[at[0]+angle.cos()*1.6,at[1],at[2]+angle.sin()*1.6]}else{let dx=p[0]-at[0];let dz=p[2]-at[2];let n=dx.hypot(dz).max(0.1);[p[0]+dx/n*8.,p[1],p[2]+dz/n*8.]};let _=m.set_target(h,None);let _=m.move_to(h,q,1.35);continue;
                }
                if r==0{if tick%10==0{super::additions::rescue(h,a,p,&[(e,at,BLUE.to_owned())]);}if a.passengers(h).is_some_and(|list|!list.is_empty()){continue;}}
                if matches!(r,1|2){if let Some(t)=target{let Some(q)=t.position(h)else{continue;};let d=super::dist2(p,q);let living=h.living(t);let _=m.set_target(h,living);if d>3.5{let _=m.move_to(h,q,1.2);}else if now>=slot.attack&&l.clip(h,a.eye_position(h).unwrap_or(p),t.eye_position(h).unwrap_or(q),ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss){
                            slot.attack=now+12;if t.hurt(h,"minecraft:mob_attack",7.,Some(a),Some(a))==Some(true){if l.with_random(h,|r|r.next_float()<0.35).unwrap_or(false){super::story::effect(h,t,"annoying_villagers_nclr:electrify",20,1);}self.fx(h,t);}
                        }continue;}}
                if r==3&&tridents.sweet_support(h,e,a){continue;}
                let d=super::dist2(at,p);if d>144.{let _=m.move_to(h,at,1.3);}else if d<4.&&form==3{let q=[at[0]+3.0*(r as f64*1.57).cos(),at[1],at[2]+3.0*(r as f64*1.57).sin()];let _=m.move_to(h,q,1.05);}else if r!=0{let _=m.stop(h);}
            }
            keep.insert(u,b);
        }
        if let Ok(mut s)=self.state.lock(){s.owners=keep;s.actors=live_actors;}
    }
}
#[cfg(test)]mod tests{use super::*;
#[test]fn source_sauce_reward_distribution(){assert_eq!(reward(0b1111,0b0110),Reward{trident_mask:0,chest:Some(3),raw_tridents:0});assert_eq!(reward(0b0111,0b0110),Reward{trident_mask:0,chest:Some(0),raw_tridents:0});assert_eq!(reward(0b1001,0),Reward{trident_mask:0b1001,chest:None,raw_tridents:0});assert_eq!(reward(0,0),Reward{trident_mask:0,chest:None,raw_tridents:2});for a in 0..16{for held in 0..16{let r=reward(a,held);assert_eq!(r.raw_tridents as u32+r.trident_mask.count_ones()+(a&held&6).count_ones(),2);assert_eq!(r.trident_mask&!a,0);}}}}
