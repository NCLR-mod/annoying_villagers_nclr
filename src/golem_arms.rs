//! Original Destruction Eye: one actual three-arm construct attached to the
//! current owner, five attacks selected from ground/sprint/air state, and
//! native shield guarding. Three-frame source windows become server ticks.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const KIND:&str="annoying_villagers_nclr:golem_arms";
const EYE:&str="annoying_villagers_nclr:destruction_eye";
const OWNER:&str="av_destruction_arms_owner_v1_";
const MAX:usize=8;
#[derive(Clone,Copy,PartialEq,Eq)]enum Attack{One,Two,Three,Run,Air}
impl Attack{
 fn spec(self)->(u64,&'static [(u64,u64)]){match self{Self::One=>(40,&[(10,15),(18,23)]),Self::Two=>(43,&[(10,15),(15,20)]),Self::Three=>(37,&[(10,15)]),Self::Run=>(40,&[(8,13)]),Self::Air=>(33,&[(7,12)])}}
 fn pose(self)->u8{super::poses::ARMS_ONE+match self{Self::One=>0,Self::Two=>1,Self::Three=>2,Self::Run=>3,Self::Air=>4}}
}
#[derive(Clone,Copy)]struct Strike{kind:Attack,start:u64,target:u32,uuid:u128,hit:u8}
#[derive(Clone,Copy)]struct Arms{body:u32,uuid:u128,owner:u32,level:LevelRef,guard:bool,release:u8,guard_start:u64,finish:u64,index:u8,strike:Option<Strike>}
#[derive(Default)]struct State{tick:u64,items:HashMap<u128,Arms>,cleanup:VecDeque<u32>}
#[derive(Default)]pub struct GolemArms{state:Mutex<State>}
fn holding(h:&dyn Host,o:EntityRef)->bool{super::skills::stack_is(h,o,EquipmentSlot::MainHand,EYE)}
fn guard(h:&dyn Host,o:EntityRef)->bool{holding(h,o)&&h.living(o).is_some_and(|l|l.used_item_hand(h)==Some(Hand::Main))}
fn linked(h:&dyn ServerHost,a:Arms,owner:u128)->Option<EntityRef>{
 h.entity(a.body).filter(|e|e.known_uuid(h)==Some(a.uuid)&&e.level(h)==Some(a.level)&&super::kind_of(h,*e).as_deref()==Some(KIND)&&e.tags(h).is_some_and(|ts|ts.iter().any(|t|t==&format!("{OWNER}{owner:032x}"))))
}
fn spawn(h:&mut dyn ServerHost,p:PlayerRef,level:LevelRef)->Option<Arms>{
 let o=p.entity();let at=o.position(h)?;let e=level.spawn_mob(h,KIND,at,SpawnReason::MobSummoned)?;
 let m=h.mob(e);let ok=m.is_some_and(|m|m.set_no_ai(h,true))&&e.set_no_gravity(h,true)&&e.set_invulnerable(h,true)&&e.set_no_physics(h,true)&&e.add_tag(h,&format!("{OWNER}{:032x}",p.uuid()));
 if !ok{let _=e.discard(h);return None}let _=e.set_silent(h,true);if let Some(m)=m{let _=m.set_can_pick_up_loot(h,false);let _=m.set_persistence_required(h);}
 let Some(uuid)=e.uuid(h)else{let _=e.discard(h);return None};
 Some(Arms{body:e.id(),uuid,owner:o.id(),level,guard:false,release:0,guard_start:0,finish:0,index:0,strike:None})
}
fn use_hit(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,kind:Attack)->bool{
 if !super::skills::safe_target(h,t)||super::friends(h,o,t)||o.level(h)!=t.level(h)||!holding(h,o){return false}
 let (Some(level),Some(a),Some(b),Some(dir))=(o.level(h),o.eye_position(h),t.eye_position(h),o.view_vector(h))else{return false};
 let d=std::array::from_fn::<_,3,_>(|i|b[i]-a[i]);let len=super::dist2(a,b).sqrt();let max=if kind==Attack::Run{5.5}else{4.8};
 if len>max||len<0.05||d.iter().zip(dir).map(|(v,w)|v*w).sum::<f64>()<len*0.15||!level.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss){return false}
 // Actual game damage is attributed to the player, not a dummy reward source.
 if t.hurt(h,"minecraft:player_attack",12.,Some(o),Some(o))==Some(true){if let Some(l)=h.living(o){let _=l.hurt_and_break(h,EquipmentSlot::MainHand,1);}let _=o.play_sound(h,"minecraft:entity.iron_golem.attack",1.,1.);true}else{false}
}
impl GolemArms{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.loaded_from_disk&&e.kind==KIND{if let Ok(mut s)=self.state.lock(){if s.cleanup.len()<64{s.cleanup.push_back(e.entity)}}}}
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};if e.click.stack.item().id(*h)!=EYE{return None}
  if e.click.hand==Hand::Off{*e.cancellation_result=InteractionResult::SuccessServer;return Some(Flow::Cancel)}None
 }
 pub fn attack(&self,h:&mut dyn ServerHost,e:&AttackEntityEvent<'_>)->Flow{
  let Some(p)=h.players().acting_player()else{return Flow::Continue};let o=p.entity();if !holding(h,o){return Flow::Continue}
  if guard(h,o)||e.kind==KIND||e.entity<=0{return Flow::Cancel}
  let Some(t)=h.entity(e.entity as u32).filter(|t|super::skills::safe_target(h,*t)&&!super::friends(h,o,*t)&&t.level(h)==o.level(h))else{return Flow::Cancel};
  let Some(uuid)=t.uuid(h)else{return Flow::Cancel};let air=o.on_ground(h)!=Some(true);let run=o.is_sprinting(h)==Some(true);
  let action=if let Ok(mut s)=self.state.lock(){let now=s.tick;if let Some(a)=s.items.get_mut(&p.uuid()){
   if a.guard||a.finish>now||a.strike.is_some(){None}else{
    let k=if air{Attack::Air}else if run{Attack::Run}else{let i=a.index%3;a.index=(a.index+1)%3;[Attack::One,Attack::Two,Attack::Three][i as usize]};
    a.strike=Some(Strike{kind:k,start:now,target:t.id(),uuid,hit:0});Some((*a,k))
   }
  }else{None}}else{None};
  if let Some((a,k))=action{if let Some(body)=linked(h,a,p.uuid()){super::poses::send(h,body,k.pose());}}
  Flow::Cancel
 }
 pub fn shield(&self,e:&mut LivingShieldBlockEvent<'_>){
  // Native block component handles bypass tags, projectile piercing and the
  // actual held item. Never force a native block of a bypassed damage source.
  if e.kind=="minecraft:player"&&e.original_blocked&&e.block.blocked&&self.state.lock().is_ok_and(|s|s.items.values().any(|a|a.owner==e.entity as u32&&a.guard)){e.block.shield_damage=1}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  let (old,cleanup)=if let Ok(mut s)=self.state.lock(){s.tick=tick;let n=s.cleanup.len().min(8);(s.items.clone(),s.cleanup.drain(..n).collect::<Vec<_>>())}else{return};
  for id in cleanup{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(KIND)&&e.tags(h).is_some_and(|ts|ts.iter().any(|t|t.starts_with(OWNER)))){let _=e.discard(h);}}
  let mut next=HashMap::new();
  for p in h.players().server_players().into_iter().take(16){
   let o=p.entity();let Some(level)=o.level(h)else{continue};if !holding(h,o)||o.is_alive(h)!=Some(true)||p.game_mode(h)==Some(GameMode::Spectator)||next.len()>=MAX{continue}
   let a=old.get(&p.uuid()).copied().filter(|a|a.level==level&&a.owner==o.id()&&linked(h,*a,p.uuid()).is_some());
   if let Some(a)=old.get(&p.uuid()).copied(){if a.level!=level||a.owner!=o.id(){if let Some(e)=linked(h,a,p.uuid()){let _=e.discard(h);}}}
   let Some(mut a)=a.or_else(||spawn(h,p,level))else{continue};let Some(body)=linked(h,a,p.uuid())else{continue};
   if let (Some(at),Some(rot))=(o.position(h),o.rotation(h)){let _=body.teleport_to(h,at,Some(rot));let _=body.set_velocity(h,[0.;3]);}
   let requested=guard(h,o);
   if requested{
    a.release=0;a.strike=None;if !a.guard{a.guard=true;a.guard_start=tick;super::poses::send(h,body,super::poses::ARMS_GUARD_START);}
    else if tick.saturating_sub(a.guard_start)>=10&&(tick-a.guard_start-10)%20==0{super::poses::send(h,body,super::poses::ARMS_GUARD);}
   }else if a.guard{
    a.release=a.release.saturating_add(1);if a.release>=2{a.guard=false;a.release=0;a.finish=tick+10;super::poses::send(h,body,super::poses::ARMS_FINISH);}
   }else if let Some(mut s)=a.strike{
    let age=tick.saturating_sub(s.start);let (duration,windows)=s.kind.spec();
    if age>=duration{a.strike=None;super::poses::send(h,body,super::poses::CLEAR);}
    else {for (i,&(from,to)) in windows.iter().enumerate(){if age>=from&&age<=to&&s.hit&(1<<i)==0{
     if let Some(target)=h.entity(s.target).filter(|e|e.known_uuid(h)==Some(s.uuid)){if use_hit(h,o,target,s.kind){s.hit|=1<<i;}}
    }}a.strike=Some(s);}
   }
   next.insert(p.uuid(),a);
  }
  for (u,a) in old{if !next.contains_key(&u){if let Some(e)=linked(h,a,u){let _=e.discard(h);}}}
  if let Ok(mut s)=self.state.lock(){s.items=next;}
 }
}
#[test]fn arms_source_attack_timing(){assert_eq!(Attack::One.spec(),(40,&[(10,15),(18,23)][..]));assert_eq!(Attack::Two.spec().0,43);assert_eq!(Attack::Air.spec().1[0],(7,12));assert_eq!(Attack::Run.pose(),super::poses::ARMS_ONE+3);}
