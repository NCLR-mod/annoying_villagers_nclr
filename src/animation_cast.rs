//! Independent encounter mechanics inspired by MrFudgeMonkeyz's animation.
//! These are not a port of third-party fan mods and exact stats are our design.
use mod_api::*;
use std::{collections::{HashMap,HashSet},sync::Mutex};
use super::Team;
pub const MUSTARD:&str="annoying_villagers_nclr:animation_mustard";
pub const CONSTRUCT:&str="annoying_villagers_nclr:animation_mustard_golem";
pub const HOTDOG:&str="annoying_villagers_nclr:animation_mustard_hotdog";
pub const BERRY:&str="annoying_villagers_nclr:animation_mustard_blueberry";
pub const DOUG:&str="annoying_villagers_nclr:animation_mustard_doug";
pub const NETHERITE:&str="annoying_villagers_nclr:animation_mustard_netherite";
pub const JOE:&str="annoying_villagers_nclr:animation_joe";
pub const NOTCH:&str="annoying_villagers_nclr:animation_notch";
pub const RED:&str="annoying_villagers_nclr:animation_red_zombie";
pub const SOLDIER:&str="annoying_villagers_nclr:animation_trained_zombie";
pub const BOOP:&str="annoying_villagers_nclr:animation_boop";
pub const DINNERBONE:&str="annoying_villagers_nclr:animation_dinnerbone";
pub const KING:&str="annoying_villagers_nclr:animation_villager_king";
pub const ENTITY_303:&str="annoying_villagers_nclr:animation_entity_303";
pub const FUDGE:&str="annoying_villagers_nclr:animation_mrfudgemonkeyz";
pub const GRAVE:&str="annoying_villagers_nclr:animation_grave";
const OWNER:&str="av_animation_summon_owner_";
const UNTIL:&str="av_animation_summon_until_";
const MAX_CASTS:usize=16;
const MAX_COOLDOWNS:usize=128;
const MAX_HITS:usize=32;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Group{Exile,Undead,Creator,Joe,Royal,Boop,Mentor,Rebel}
fn group(k:&str)->Option<Group>{Some(match k{MUSTARD|CONSTRUCT|HOTDOG|BERRY|DOUG|NETHERITE=>Group::Exile,RED|SOLDIER=>Group::Undead,NOTCH|DINNERBONE=>Group::Creator,JOE=>Group::Joe,KING=>Group::Royal,BOOP|FUDGE=>Group::Boop,ENTITY_303=>Group::Mentor,GRAVE=>Group::Rebel,_=>return None})}
pub fn manual(k:&str)->bool{group(k).is_some()}
pub fn team(k:&str)->Option<Team>{Some(match group(k)?{Group::Royal=>Team::Guard,Group::Boop=>Team::Players,Group::Undead|Group::Rebel=>Team::Raider,_=>Team::Special})}
pub fn golem(k:&str)->bool{matches!(k,CONSTRUCT|HOTDOG|BERRY|DOUG|NETHERITE)}
pub fn hard_allies(a:&str,b:&str)->bool{
 if let (Some(x),Some(y))=(group(a),group(b)){return x==y||matches!((x,y),(Group::Joe,Group::Exile)|(Group::Exile,Group::Joe)|(Group::Creator,Group::Boop)|(Group::Boop,Group::Creator))}
 match group(a).or_else(||group(b)){
  Some(Group::Royal)=>super::team(if manual(a){b}else{a})==Some(Team::Guard),
  Some(Group::Boop)=>super::team(if manual(a){b}else{a})==Some(Team::Players),
  Some(Group::Undead)=>matches!(if manual(a){b}else{a},"minecraft:zombie"|"minecraft:husk"|"minecraft:zombie_villager"|"minecraft:drowned"),
  _=>false,
 }
}
// Story characters are independent factions. No gratuitous attack on the
// actual player by Notch, Joe or Mustard; a direct attacker can provoke them.
fn proactive(a:&str,b:&str)->bool{
 let Some(role)=group(a)else{return false};
 if hard_allies(a,b){return false}
 let bt=super::team(b);
 let bg=group(b);
 let him=bt==Some(Team::Herobrine);
 let zombie=bg==Some(Group::Undead)||super::vanilla_monster(b);
 let illager=bt==Some(Team::Raider);
 let guard=bt==Some(Team::Guard)||matches!(b,"minecraft:villager"|"minecraft:iron_golem");
 match role {
  Group::Exile=>him||zombie||guard,
  Group::Joe=>him||zombie,
  Group::Creator=>a==NOTCH&&(him||zombie),
  Group::Undead=>him||guard||bt==Some(Team::Players)||bg==Some(Group::Exile),
  Group::Royal=>him||zombie||illager||bg==Some(Group::Exile),
  Group::Boop=>him||zombie||illager,
  Group::Mentor=>super::vanilla_monster(b),
  Group::Rebel=>guard||him||zombie||matches!(b,"annoying_villagers_nclr:steve"|"annoying_villagers_nclr:chris"),
 }
}
pub fn enemy(a:&str,b:&str,retaliated:bool)->Option<bool>{
 if !manual(a)&&!manual(b){return None}
 if hard_allies(a,b){return Some(false)}
 Some(retaliated||if manual(a){proactive(a,b)}else{proactive(b,a)})
}
pub fn friendly(a:&str,b:&str)->Option<bool>{
 if !manual(a)&&!manual(b){None}else{Some(hard_allies(a,b)||(!proactive(a,b)&&!proactive(b,a)))}
}
pub fn kit(k:&str)->Option<(&'static str,Option<&'static str>)>{Some(match k{
 MUSTARD=>("minecraft:iron_ingot",None),CONSTRUCT|HOTDOG|BERRY|DOUG|NETHERITE|JOE|DINNERBONE|BOOP=>("minecraft:air",None),
 NOTCH=>("annoying_villagers_nclr:bedrock_weapon",None),RED=>("minecraft:iron_sword",None),
 SOLDIER=>("minecraft:stone_sword",None),KING=>("minecraft:golden_sword",None),ENTITY_303=>("minecraft:air",None),FUDGE=>("minecraft:chest",None),GRAVE=>("annoying_villagers_nclr:diamond_longsword",Some("minecraft:diamond_helmet")),_=>return None})}
pub fn damage(k:&str)->Option<f32>{Some(match k{MUSTARD=>5.,CONSTRUCT=>15.,HOTDOG=>12.,BERRY=>10.,DOUG=>9.,NETHERITE=>18.,JOE=>9.,NOTCH=>12.,RED=>9.,SOLDIER=>5.,BOOP=>4.,DINNERBONE=>5.,KING=>8.,ENTITY_303=>12.,FUDGE=>5.,GRAVE=>10.,_=>return None})}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Move{Forge,Slam,Inflate,Judgment,Command,Charge,Dance,Bless,Rally,Stasis,Chest,Ambush,Flame,Arc,Bulwark,Crusher}
impl Move{
 fn from(k:&str)->Option<Self>{Some(match k{MUSTARD=>Self::Forge,CONSTRUCT=>Self::Slam,HOTDOG=>Self::Flame,BERRY=>Self::Arc,DOUG=>Self::Bulwark,NETHERITE=>Self::Crusher,JOE=>Self::Inflate,NOTCH=>Self::Judgment,RED=>Self::Command,SOLDIER=>Self::Charge,BOOP=>Self::Dance,DINNERBONE=>Self::Bless,KING=>Self::Rally,ENTITY_303=>Self::Stasis,FUDGE=>Self::Chest,GRAVE=>Self::Ambush,_=>return None})}
 fn params(self)->(u64,u64,f64){match self{Self::Forge=>(24,180,14.),Self::Slam=>(16,100,6.),Self::Inflate=>(24,120,8.),Self::Judgment=>(22,140,14.),Self::Command=>(18,200,12.),Self::Charge=>(10,70,6.),Self::Dance=>(12,100,8.),Self::Bless=>(20,160,12.),Self::Rally=>(20,180,10.),Self::Stasis=>(18,140,12.),Self::Chest=>(12,90,8.),Self::Ambush=>(14,110,10.),Self::Flame=>(14,100,6.5),Self::Arc=>(12,85,12.),Self::Bulwark=>(12,85,5.),Self::Crusher=>(24,135,6.)}}
 fn particle(self)->usize{match self{Self::Forge|Self::Slam=>0,Self::Inflate=>1,Self::Judgment|Self::Bless=>2,Self::Command|Self::Charge=>3,Self::Dance|Self::Rally=>4,Self::Stasis=>2,Self::Chest=>0,Self::Ambush=>3,Self::Flame=>5,Self::Arc=>2,Self::Bulwark=>4,Self::Crusher=>0}}
}
#[derive(Clone,Copy)]struct Cast{uuid:u128,id:u32,target:u128,level:LevelRef,start:u64,m:Move}
#[derive(Default)]struct State{casts:HashMap<u128,Cast>,cooldowns:HashMap<u128,u64>}
#[derive(Default)]pub struct Combat{state:Mutex<State>,keys:Mutex<Vec<ParticleKey>>}
fn valid(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
 if o.id()==t.id()||o.level(h)!=t.level(h)||!super::skills::safe_target(h,t){return false}
 let (Some(a),Some(b))=(super::kind_of(h,o),super::kind_of(h,t))else{return false};
 if super::null_weapons::is_weapon(&b)||super::possession::corpse(&b)||super::elite_knocked::controlled(&b){return false}
 let retaliated=h.living(o).and_then(|l|l.last_attacker(h)).is_some_and(|e|e.id()==t.id())||super::mustard_squad::owner_attacker(h,o).is_some_and(|e|e.id()==t.id());
 !hard_allies(&a,&b)&&(super::vanilla_hostile(h,&b)||enemy(&a,&b,retaliated)==Some(true))
}
fn clear(h:&dyn ServerHost,o:EntityRef,t:EntityRef,l:LevelRef)->bool{
 o.eye_position(h).zip(t.eye_position(h)).is_some_and(|(a,b)|l.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss))
}
fn marker(h:&dyn Host,e:EntityRef,prefix:&str)->Option<String>{e.tags(h)?.into_iter().find_map(|t|t.strip_prefix(prefix).map(|x|x.to_owned()))}
pub(crate) fn summon_owner(h:&dyn Host,e:EntityRef)->Option<u128>{u128::from_str_radix(&marker(h,e,OWNER)?,16).ok()}
pub(crate) fn summon_until(h:&dyn Host,e:EntityRef)->Option<i64>{marker(h,e,UNTIL)?.parse().ok()}
pub(crate) fn mark_summon(h:&mut dyn ServerHost,e:EntityRef,owner:u128,until:i64)->bool{e.add_tag(h,&format!("{OWNER}{owner:032x}"))&&e.add_tag(h,&format!("{UNTIL}{until}"))}
fn scale(h:&mut dyn ServerHost,e:EntityRef,v:f64){if let Some(l)=h.living(e){let _=l.set_attribute_base(h,"minecraft:scale",v);}}
fn summon(h:&mut dyn ServerHost,o:EntityRef,l:LevelRef,k:&str,a:[f64;3],limit:usize)->usize{
 let (Some(owner),Some(now),Some(near))=(o.known_uuid(h),l.game_time(h),l.entities_in(h,a.map(|n|n-22.),a.map(|n|n+22.)))else{return 0};
 if near.len()>192{return 0}
 let count=near.iter().filter(|e|super::kind_of(h,**e).as_deref()==Some(k)&&summon_owner(h,**e)==Some(owner)).count();
 let total=near.iter().filter(|e|super::kind_of(h,**e).as_deref()==Some(k)).count();
 let want=limit.saturating_sub(count).min(4usize.saturating_sub(total));
 let mut spawned=0;
 for (x,z) in [(3.,0.),(-3.,0.),(0.,3.),(0.,-3.),(3.,3.),(-3.,-3.)]{
  if spawned>=want{break}
  let Some(p)=super::reinforcements::safe_column(h,l,[a[0].floor()+0.5+x,a[1].floor(),a[2].floor()+0.5+z])else{continue};
  if k==CONSTRUCT&&l.has_collisions(h,[p[0]-0.7,p[1],p[2]-0.7,p[0]+0.7,p[1]+2.7,p[2]+0.7])!=Some(false){continue}
  if let Some(e)=l.spawn_mob(h,k,p,SpawnReason::MobSummoned){
   if e.add_tag(h,&format!("{OWNER}{owner:032x}"))&&e.add_tag(h,&format!("{UNTIL}{}",now.saturating_add(1200))){spawned+=1;}else{let _=e.discard(h);}
  }
 }
 spawned
}
impl Combat{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut k)=self.keys.lock(){*k=["minecraft:cloud","minecraft:splash","minecraft:electric_spark","minecraft:angry_villager","minecraft:happy_villager","minecraft:flame"].into_iter().map(|x|r.particle_key(x)).collect();}}
 pub fn active(&self,h:&dyn Host,e:EntityRef)->bool{e.known_uuid(h).is_some_and(|u|self.state.lock().is_ok_and(|s|s.casts.contains_key(&u)))}
 pub fn observe(&self,h:&mut dyn ServerHost,e:EntityRef,k:&str,tick:u64)->bool{
  if !manual(k){return false}
  if golem(k)||k==SOLDIER{
   if let Some(until)=summon_until(h,e){let now=e.level(h).and_then(|l|l.game_time(h));if now.is_some_and(|n|n>=until){let _=e.discard(h);return true}}
  }
  if k==JOE&&!self.active(h,e){scale(h,e,1.0);}
  if golem(k)&&summon_owner(h,e).is_some()&&!self.active(h,e){
   let Some(owner)=super::mustard_squad::owner(h,e)else{if let Some(m)=h.mob(e){let _=m.stop(h);let _=m.set_target(h,None);}return true};
   let (Some(a),Some(b),Some(l),Some(m))=(e.position(h),owner.position(h),e.level(h),h.mob(e))else{return true};
   if k==HOTDOG&&tick%20==0{super::story::effect(h,e,"minecraft:fire_resistance",45,0);}
   if k==DOUG {
    let _=m.set_target(h,None);
    if super::dist2(a,b)>16.{let _=m.move_to(h,b,1.12);return true}
    if tick%20==0{super::story::effect(h,owner,"minecraft:resistance",35,0);super::story::effect(h,e,"minecraft:resistance",35,0);}
    if let Some(es)=l.entities_in(h,b.map(|x|x-5.5),b.map(|x|x+5.5)){
      let target=es.into_iter().take(24).filter(|t|valid(h,e,*t)&&clear(h,e,*t,l)).filter_map(|t|Some((super::dist2(a,t.position(h)?),t))).filter(|(d,_)|*d<=25.).min_by(|x,y|x.0.total_cmp(&y.0)).map(|(_,t)|t);
      if let Some(t)=target{if self.engage(h,e,k,t,tick){return true}}
    }
    let _=m.stop(h);return true
   }
   if super::dist2(a,b)>196.{let _=m.set_target(h,None);let _=m.move_to(h,b,1.12);return true}
  }
  false
 }
 fn particles(&self,h:&mut dyn ServerHost,l:LevelRef,p:[f64;3],m:Move,n:i32,spread:f64){if let Some(k)=self.keys.lock().ok().and_then(|s|s.get(m.particle()).copied()){let _=l.send_particles(h,&ParticleOptions::simple(k),None,p,[spread;3],0.04,n);}}
 pub fn engage(&self,h:&mut dyn ServerHost,o:EntityRef,k:&str,t:EntityRef,tick:u64)->bool{
  let Some(m)=Move::from(k)else{return false};
  if self.active(h,o){return true}
  let (Some(a),Some(b),Some(l),Some(uuid),Some(target))=(o.position(h),t.position(h),o.level(h),o.known_uuid(h),t.uuid(h))else{return false};
  let (_,cd,r)=m.params();
  if super::dist2(a,b)>r*r||!valid(h,o,t)||!clear(h,o,t,l){return false}
  if m==Move::Inflate&&l.has_collisions(h,[a[0]-1.04,a[1]+0.05,a[2]-1.04,a[0]+1.04,a[1]+2.08,a[2]+1.04])!=Some(false){return false}
  let admit=self.state.lock().is_ok_and(|mut s|{
   s.cooldowns.retain(|_,v|*v>tick);
   if s.casts.len()>=MAX_CASTS||s.cooldowns.len()>=MAX_COOLDOWNS||s.cooldowns.contains_key(&uuid){return false}
   s.cooldowns.insert(uuid,tick+cd);s.casts.insert(uuid,Cast{uuid,id:o.id(),target,level:l,start:tick,m});true});
  if admit{
   super::poses::send(h,o,super::poses::STRIKE);
   if m==Move::Inflate{scale(h,o,2.6);}
   let _=o.play_sound(h,match m{Move::Forge|Move::Slam|Move::Bulwark|Move::Crusher=>"minecraft:entity.iron_golem.attack",Move::Flame=>"minecraft:item.firecharge.use",Move::Arc=>"annoying_villagers_nclr:electrify",Move::Inflate=>"minecraft:entity.puffer_fish.blow_up",Move::Judgment|Move::Bless|Move::Stasis=>"minecraft:block.beacon.activate",Move::Chest=>"minecraft:block.chest.open",Move::Command|Move::Charge=>"minecraft:entity.zombie.ambient",_=>"minecraft:entity.villager.celebrate"},0.9,0.85);
  }
  admit
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64){
  let casts=self.state.lock().map(|s|s.casts.clone()).unwrap_or_default();
  let mut finished=Vec::new();let mut budget=MAX_HITS;
  for (u,c) in casts{
   let Some(o)=h.entity(c.id).filter(|e|e.known_uuid(h)==Some(c.uuid)&&e.level(h)==Some(c.level)&&e.is_alive(h)==Some(true))else{finished.push(u);continue};
   let stop=|h:&mut dyn ServerHost,e:EntityRef|{if c.m==Move::Inflate{scale(h,e,1.);}};
   let Some(t)=h.entity_by_uuid(EntityUuid(c.target))else{finished.push(u);stop(h,o);continue};
   if !valid(h,o,t)||h.mob(o).is_none_or(|m|m.no_ai(h)==Some(true)){finished.push(u);stop(h,o);continue}
   let (Some(a),Some(b))=(o.position(h),t.position(h))else{finished.push(u);stop(h,o);continue};
   if let Some(m)=h.mob(o){let _=m.look_at(h,b);let _=m.stop(h);let _=m.set_target(h,None);}
   let age=now.saturating_sub(c.start);let (delay,_,r)=c.m.params();
   if age<delay{if age%4==0{self.particles(h,c.level,[a[0],a[1]+0.8,a[2]],c.m,8,0.45);}continue}
   finished.push(u);stop(h,o);
   if super::dist2(a,b)>r*r||!clear(h,o,t,c.level){continue}
   self.particles(h,c.level,[b[0],b[1]+0.7,b[2]],c.m,18,0.65);
   match c.m{
    Move::Forge|Move::Command=>{
     let n=if c.m==Move::Forge{super::mustard_squad::summon(h,o,c.level,a)}else{summon(h,o,c.level,SOLDIER,a,2)};
     if n==0&&budget>0{budget-=1;let _=t.hurt(h,"minecraft:mob_attack",if c.m==Move::Forge{5.}else{7.},Some(o),Some(o));}
     super::story::effect(h,o,"minecraft:resistance",60,0);
    }
    Move::Judgment=>{
     if budget==0{continue}budget-=1;
     let _=t.hurt(h,"minecraft:indirect_magic",18.,Some(o),Some(o));super::story::effect(h,t,"minecraft:slowness",60,1);
     let _=t.push(h,[0.,0.65,0.]);
    }
    Move::Charge=>{
     if budget==0{continue}budget-=1;let _=t.hurt(h,"minecraft:mob_attack",7.,Some(o),Some(o));super::story::effect(h,o,"minecraft:speed",40,0);
    }
    Move::Dance=>{
     if budget==0{continue}budget-=1;
     // Disorient the enemy, then make a safe nearby blink instead of passing
     // through unloaded chunks or overwriting blocks.
     super::story::effect(h,t,"minecraft:slowness",45,2);let _=t.hurt(h,"minecraft:indirect_magic",5.,Some(o),Some(o));
     for (x,z) in [(3.,0.),(-3.,0.),(0.,3.),(0.,-3.)]{
      if let Some(p)=super::reinforcements::safe_column(h,c.level,[a[0].floor()+x+0.5,a[1].floor(),a[2].floor()+z+0.5]){if o.teleport_to(h,p,None){let _=o.reset_fall_distance(h);break}}
     }
    }
    Move::Bless|Move::Rally=>{
     let mut seen=HashSet::new();if let Some(es)=c.level.entities_in(h,a.map(|v|v-8.),a.map(|v|v+8.)){
      for e in es.into_iter().take(32){if budget==0{break}if !seen.insert(e.id())||e.is_alive(h)!=Some(true)||!super::kind_of(h,e).is_some_and(|k|super::kind_of(h,o).is_some_and(|ok|hard_allies(&ok,&k)||e.id()==o.id())){continue}
       budget-=1;super::story::effect(h,e,"minecraft:regeneration",80,0);super::story::effect(h,e,if c.m==Move::Bless{"minecraft:resistance"}else{"minecraft:strength"},80,0);
      }
     }
     if budget>0{budget-=1;let _=t.hurt(h,"minecraft:indirect_magic",if c.m==Move::Bless{6.}else{7.},Some(o),Some(o));}
    }
    Move::Stasis=>{
     // The series' mentor scene is a mental-space trial; do not fake a new
     // dimension or teleport the player into an unloaded world.
     if budget==0{continue}budget-=1;
     super::story::effect(h,t,"minecraft:darkness",45,0);super::story::effect(h,t,"minecraft:slowness",50,2);
     let _=t.hurt(h,"minecraft:indirect_magic",10.,Some(o),Some(o));
    }
    Move::Chest=>{
     if budget==0{continue}budget-=1;
     let _=t.hurt(h,"minecraft:mob_attack",7.,Some(o),Some(o));let x=b[0]-a[0];let z=b[2]-a[2];let d=x.hypot(z).max(0.05);
     let _=t.push(h,[x/d*0.8,0.25,z/d*0.8]);super::story::effect(h,o,"minecraft:speed",50,1);
    }
    Move::Ambush=>{
     if budget==0{continue}budget-=1;
     let side=[(a[2]-b[2]),0.,(b[0]-a[0])];let n=side[0].hypot(side[2]).max(0.05);
     for sign in [-1.,1.]{
      let p=[b[0]+side[0]/n*2.5*sign,b[1],b[2]+side[2]/n*2.5*sign];
      if let Some(q)=super::reinforcements::safe_column(h,c.level,p){if c.level.clip(h,[q[0],q[1]+1.3,q[2]],[b[0],b[1]+1.,b[2]],ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss)&&o.teleport_to(h,q,None){let _=o.reset_fall_distance(h);break}}
     }
     if o.position(h).is_some_and(|p|super::dist2(p,b)<=3.5*3.5)&&clear(h,o,t,c.level){let _=t.hurt(h,"minecraft:mob_attack",10.,Some(o),Some(o));}else{super::story::effect(h,o,"minecraft:speed",40,0);}
    }
    Move::Arc=>{
     if budget==0{continue}budget-=1;let _=t.hurt(h,"minecraft:indirect_magic",10.,Some(o),Some(o));super::story::effect(h,t,"annoying_villagers_nclr:electrify",50,0);
     let mut chain=HashSet::from([t.id()]);
     if let Some(es)=c.level.entities_in(h,b.map(|x|x-4.),b.map(|x|x+4.)){
      for e in es.into_iter().take(24){if budget==0||chain.len()>=3{break}
       if !valid(h,o,e)||!clear(h,o,e,c.level)||!e.position(h).is_some_and(|p|super::dist2(b,p)<=16.)||!chain.insert(e.id()){continue}
       budget-=1;let _=e.hurt(h,"minecraft:indirect_magic",5.,Some(o),Some(o));super::story::effect(h,e,"annoying_villagers_nclr:electrify",30,0);
      }
     }
    }
    Move::Flame|Move::Bulwark|Move::Crusher=>{
     let radius=match c.m{Move::Flame=>6.5,Move::Bulwark=>5.,_=>6.};
     if c.m==Move::Bulwark{if let Some(master)=super::mustard_squad::owner(h,o){if master.position(h).is_some_and(|p|super::dist2(a,p)<=36.){super::story::effect(h,master,"minecraft:resistance",80,1);}}}
     if c.m==Move::Flame{super::story::effect(h,o,"minecraft:fire_resistance",80,0);}
     self.particles(h,c.level,[a[0],a[1]+0.6,a[2]],c.m,26,radius*0.45);
     let mut seen=HashSet::new();
     if let Some(es)=c.level.entities_in(h,[a[0]-radius,a[1]-2.,a[2]-radius],[a[0]+radius,a[1]+3.,a[2]+radius]){
      for e in es.into_iter().take(24){if budget==0{break}
       if !valid(h,o,e)||!clear(h,o,e,c.level)||!seen.insert(e.id()){continue}
       let Some(p)=e.position(h)else{continue};let x=p[0]-a[0];let z=p[2]-a[2];let d=x.hypot(z);if d>radius{continue}
       budget-=1;let dmg=match c.m{Move::Flame=>9.,Move::Bulwark=>5.,_=>19.};
       if e.hurt(h,"minecraft:mob_attack",dmg,Some(o),Some(o))==Some(true){
        let f=if c.m==Move::Bulwark{1.45}else{0.85};let _=e.push(h,[x/d.max(0.05)*f,if c.m==Move::Crusher{0.7}else{0.25},z/d.max(0.05)*f]);
        if c.m==Move::Flame{let fire=e.fire_ticks(h).unwrap_or(0).max(80);let _=e.set_remaining_fire_ticks(h,fire);}
        if c.m==Move::Crusher{super::story::effect(h,e,"minecraft:slowness",40,1);}
       }
      }
     }
    }
    Move::Slam|Move::Inflate=>{
     let radius=if c.m==Move::Inflate{7.}else{5.};let mut seen=HashSet::new();
     self.particles(h,c.level,[a[0],a[1]+0.6,a[2]],c.m,28,radius*0.6);
     if let Some(es)=c.level.entities_in(h,[a[0]-radius,a[1]-3.,a[2]-radius],[a[0]+radius,a[1]+4.,a[2]+radius]){
      for e in es.into_iter().take(32){if budget==0{break}if !seen.insert(e.id())||!valid(h,o,e)||!clear(h,o,e,c.level){continue}
       let Some(p)=e.position(h)else{continue};let x=p[0]-a[0];let z=p[2]-a[2];let d=x.hypot(z);if d>radius{continue}
       budget-=1;if e.hurt(h,"minecraft:mob_attack",if c.m==Move::Inflate{16.}else{12.},Some(o),Some(o))==Some(true){
        let f=if c.m==Move::Inflate{1.65}else{0.85};let _=e.push(h,[x/d.max(0.05)*f,if c.m==Move::Inflate{0.8}else{0.45},z/d.max(0.05)*f]);
       }
      }
     }
    }
   }
  }
  if let Ok(mut s)=self.state.lock(){for u in finished{s.casts.remove(&u);}s.cooldowns.retain(|_,v|*v>now);}
 }
}
#[test]fn animation_factions_and_roles(){
 assert_eq!(enemy(MUSTARD,CONSTRUCT,true),Some(false));
 for k in [MUSTARD,CONSTRUCT,HOTDOG,BERRY,DOUG,NETHERITE,JOE,NOTCH,KING,BOOP,ENTITY_303,GRAVE]{assert_eq!(enemy(k,"minecraft:zombie",false),Some(true));}
 assert_eq!(enemy(RED,"minecraft:zombie",true),Some(false));
 for k in [HOTDOG,BERRY,DOUG,NETHERITE]{assert!(golem(k));assert_eq!(enemy(MUSTARD,k,true),Some(false));assert_eq!(enemy(k,JOE,false),Some(false));assert!(Move::from(k).is_some());}
 assert_eq!(enemy(JOE,MUSTARD,false),Some(false));
 assert_eq!(enemy(NOTCH,"minecraft:player",false),Some(false));
 assert_eq!(enemy(NOTCH,"minecraft:player",true),Some(true));
 assert_eq!(enemy(RED,SOLDIER,true),Some(false));
 assert_eq!(enemy(RED,"minecraft:villager",false),Some(true));
 assert_eq!(enemy(MUSTARD,super::SCOUT,false),Some(true));
 assert_eq!(enemy(JOE,"annoying_villagers_nclr:shadow_herobrine",false),Some(true));
 assert_eq!(enemy(BOOP,"minecraft:player",true),Some(false));
 assert_eq!(enemy(KING,super::SCOUT,false),Some(false));
 assert_eq!(enemy("annoying_villagers_nclr:shadow_herobrine",JOE,false),Some(true));
 assert_eq!(enemy(ENTITY_303,"minecraft:player",false),Some(false));
 assert_eq!(enemy(GRAVE,super::SCOUT,false),Some(true));
 assert_eq!(enemy(FUDGE,BOOP,true),Some(false));
 assert_eq!(Move::from(JOE),Some(Move::Inflate));assert_ne!(Move::from(NOTCH),Move::from(RED));
}
