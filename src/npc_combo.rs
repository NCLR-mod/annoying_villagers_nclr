//! Server-authoritative normal rig attack chains for independently controlled
//! humanoid NPCs. The attack window, not start-of-animation, admits damage.
use mod_api::*;
use super::rig_combo::{self,Spec,Style};
use std::{collections::{HashMap,HashSet},sync::Mutex};
const MAX_ACTIVE:usize=24;
const MAX_STATES:usize=128;
const NORMALS_PER_CHAIN:u8=3;
#[derive(Clone,PartialEq,Eq)]
struct Signature{main:String,off:String,style:Style}
fn signature(h:&dyn Host,e:EntityRef,kind:&str)->Option<Signature>{
 let l=h.living(e)?;
 let id=|slot|l.equipment(h,slot).map(|s|s.item().id(h)).unwrap_or_default();
 let main=id(EquipmentSlot::MainHand);let off=id(EquipmentSlot::OffHand);
 if !rig_combo::melee_item(&main){return None}
 let style=rig_combo::classify(&main,&off,kind);Some(Signature{main,off,style})
}
#[derive(Clone)]
struct State{owner:u128,target_id:u32,target:u128,kind:String,sig:Signature,spec:Spec,start:u64,chain:u8,next_index:u8,attempted:u8,visual:u8,active:bool,last:u64,damage:f32,forward:[f64;2],trail:[Option<super::rig_pose::Edge>;2]}
impl State{
 fn age(&self,now:u64)->u64{now.saturating_sub(self.start)}
 fn window_open(&self,i:usize,now:u64)->bool{let w=self.spec.windows[i];let age=self.age(now);(u64::from(w.start)..u64::from(w.end)).contains(&age)&&self.attempted&(1<<i)==0}
 fn chain_ready(&self,now:u64)->bool{self.chain<NORMALS_PER_CHAIN&&self.age(now)>=u64::from(self.spec.release())}
 fn finished(&self,now:u64)->bool{self.age(now)>=u64::from(self.spec.duration)}
 fn start_next(&mut self,now:u64){self.spec=rig_combo::next(self.sig.style,self.next_index);self.next_index=(self.spec.index+1)%rig_combo::sequence(self.sig.style).len()as u8;self.chain+=1;self.start=now;self.attempted=0;self.visual=0;self.last=now;self.trail=[None;2];}
}
#[derive(Default)]
pub struct Combos{states:Mutex<HashMap<u32,State>>,active_ids:Mutex<HashSet<u32>>,authorized_hit:Mutex<Option<(u32,u32)>>}
/// Humanoid vanilla-template raiders and most HIM forms can use the source
/// combo controller. Keep dedicated flying/dragon/giant controllers intact.
pub fn supports_actor(k:&str)->bool{
 super::npc(k)&&!super::golem_actor(k)&&!matches!(k,
 "annoying_villagers_nclr:null"|"annoying_villagers_nclr:blue_demon"|
 "annoying_villagers_nclr:reaper_herobrine"|"annoying_villagers_nclr:warden_herobrine")
}
fn native_duplicate(active:bool,authorized:Option<(u32,u32)>,attacker:u32,target:u32)->bool{
 active&&authorized!=Some((attacker,target))
}
fn max_approach(style:Style)->f64{
 [false,true].into_iter().map(|jump|{let s=rig_combo::approach_spec(style,jump);super::rig_pose::closing_distance(s.code,s.release())}).fold(0.,f64::max)
}
pub fn approach_reach(h:&dyn Host,e:EntityRef,kind:&str)->f64{signature(h,e,kind).map_or(2.8,|s|rig_combo::reach(s.style)+max_approach(s.style))}
fn pick_approach(style:Style,gap:f64,roll:u64)->Option<Spec>{
 let jump=rig_combo::approach_spec(style,true);let dash=rig_combo::approach_spec(style,false);
 let covers=|s:Spec|super::rig_pose::closing_distance(s.code,s.release())+0.1>=gap;
 if (roll%100<35||!covers(dash))&&covers(jump){Some(jump)}
 else if covers(dash){Some(dash)}else{None}
}
fn target_valid(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
 t.id()!=o.id()&&o.is_alive(h)==Some(true)&&t.is_alive(h)==Some(true)&&o.level(h)==t.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,o,t)&&h.living(t).is_some()
}
fn visible_within(h:&dyn ServerHost,o:EntityRef,t:EntityRef,range:f64)->bool{
 let (Some(l),Some(a),Some(b),Some(from))=(o.level(h),o.position(h),t.position(h),o.eye_position(h))else{return false};
 if super::dist2(a,b)>range.powi(2)||(a[1]-b[1]).abs()>2.2{return false}
 l.clip(h,from,[b[0],b[1]+t.dimensions(h).map(|d|d[1]*0.5).unwrap_or(0.9),b[2]],ClipBlock::Collider,ClipFluid::None).is_some_and(|v|v.miss)
}
fn in_reach(h:&dyn ServerHost,o:EntityRef,t:EntityRef,style:Style)->bool{visible_within(h,o,t,rig_combo::reach(style))}
fn face(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef){
 if let Some(m)=h.mob(o){m.stop(h);let _=m.set_target(h,None);if let Some(at)=t.position(h){let _=m.look_at(h,at);}}
}
// Apply the actual source horizontal root delta, using the fixed NCLR SDK's
// swept block collisions and ground support. Never move through walls, into
// unloaded chunks, or across a drop; mounted actors keep their normal physics.
fn root_step(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,spec:Spec,age:u64,locked_forward:[f64;2]){
 if age==0||o.vehicle(h).is_some()||o.is_passenger(h)==Some(true){return}
 let (Some(at),Some(target),Some(level),Some(bb))=(o.position(h),t.position(h),o.level(h),o.bounding_box(h))else{return};
 let forward=[target[0]-at[0],target[2]-at[2]];
 let Some(mut delta)=super::rig_pose::root_delta(spec.code,(age-1)as f32,age as f32,locked_forward)else{return};
 let aerial=rig_combo::vertical(spec.code);
 let distance=forward[0].hypot(forward[1]);
 let min_distance=(o.dimensions(h).map(|d|d[0]as f64).unwrap_or(0.6)+t.dimensions(h).map(|d|d[0]as f64).unwrap_or(0.6))*0.5+0.15;
 let towards=(delta[0]*forward[0]+delta[2]*forward[1])/distance.max(0.001);
 let allowed=(distance-min_distance).max(0.);
 if towards>allowed&&towards>0.{let excess=towards-allowed;delta[0]-=forward[0]/distance*excess;delta[2]-=forward[1]/distance*excess;}
 let n=delta[0].hypot(delta[2]).hypot(delta[1]);if n<0.001{return}
 let steps=(n/0.12).ceil()as usize;let mut dst=at;
 for i in 1..=steps{
  let d=delta.map(|v|v*i as f64/steps as f64);
  let q=[at[0]+d[0],at[1]+d[1],at[2]+d[2]];
  let bounds=[bb[0][0]+d[0]+0.001,bb[0][1]+d[1]+0.001,bb[0][2]+d[2]+0.001,bb[1][0]+d[0]-0.001,bb[1][1]+d[1]-0.001,bb[1][2]+d[2]-0.001];
  let floor=[bounds[0]+0.02,at[1]-0.35,bounds[2]+0.02,bounds[3]-0.02,at[1],bounds[5]-0.02];
  if !level.is_loaded(h,q.map(|x|x.floor()as i32))||level.has_collisions(h,bounds)!=Some(false)||(!aerial&&level.has_collisions(h,floor)!=Some(true)){break}
  dst=q;
 }
 if super::dist2(at,dst)>0.000001{if o.teleport_to(h,dst,None)&&aerial{let _=o.set_velocity(h,[0.;3]);}}
}
fn motion_direction(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->[f64;2]{
 if let (Some(a),Some(b))=(o.position(h),t.position(h)){
  let d=[b[0]-a[0],b[2]-a[2]];if d[0].hypot(d[1])>0.001{return d;}
 }
 o.view_vector(h).map(|d|[d[0],d[2]]).unwrap_or([0.,1.])
}
fn kick_target(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
 let (Some(a),Some(b))=(o.position(h),t.position(h))else{return false};
 super::dist2(a,b)<=2.65f64.powi(2)&&(a[1]-b[1]).abs()<1.5
}
fn finisher_code(roll:u64,near:bool)->Option<u8>{
 if !near{return None}let roll=roll%100;
 if roll<10{Some(176)}else if roll<25{Some(172+(roll%4)as u8)}else{None}
}
fn evade_code(roll:u64)->Option<u8>{let r=roll%100;(r<15).then_some([178,180,182,183][(r%4)as usize])}
fn start_pose(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,spec:Spec){face(h,o,t);super::poses::send(h,o,spec.code);}
impl Combos{
 pub fn reset(&self){if let Ok(mut m)=self.states.lock(){m.clear();}if let Ok(mut m)=self.active_ids.lock(){m.clear();}if let Ok(mut v)=self.authorized_hit.lock(){*v=None;}}
 /// Suppress only native melee for an actor currently controlled by the rig;
 /// every actual scheduled hit has a one-call authorization keyed to victim.
 pub fn duplicate_damage(&self,e:&LivingIncomingDamageEvent<'_>)->bool{
  if e.source.causing<=0||e.source.causing!=e.source.direct||e.entity<=0||!matches!(e.source.damage_type,"minecraft:mob_attack"|"minecraft:mob_attack_no_aggro"){return false}
  let a=e.source.causing as u32;let t=e.entity as u32;
  let active=self.active_ids.lock().is_ok_and(|ids|ids.contains(&a));
  let allowed=self.authorized_hit.lock().ok().and_then(|v|*v);
  native_duplicate(active,allowed,a,t)
 }
 pub fn busy(&self,h:&dyn Host,o:EntityRef)->bool{self.states.lock().is_ok_and(|s|s.get(&o.id()).is_some_and(|v|v.active&&o.known_uuid(h)==Some(v.owner)))}
 /// False means the actor is not a valid combo actor or global capacity is
 /// occupied. It must not fall through into an instant melee strike.
 pub fn begin(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,kind:&str,now:u64,damage:f32)->bool{
  let (Some(owner),Some(target),Some(sig))=(o.known_uuid(h),t.known_uuid(h),signature(h,o,kind))else{return false};
  if !target_valid(h,o,t)||!damage.is_finite()||damage<=0.{return false}
  let reach=rig_combo::reach(sig.style);
  let gap=match (o.position(h),t.position(h)){(Some(a),Some(b))=>(super::dist2(a,b).sqrt()-reach).max(0.),_=>return false};
  if !visible_within(h,o,t,reach+max_approach(sig.style)){return false}
  let approach=if gap>0.01{pick_approach(sig.style,gap,(owner as u64)^now)}else{None};
  if gap>0.01&&approach.is_none(){return false}
  let spec={
   let Ok(mut map)=self.states.lock()else{return false};
   if map.get(&o.id()).is_some_and(|s|s.active&&s.owner==owner){return true}
   if map.values().filter(|v|v.active).count()>=MAX_ACTIVE{return false}
   if map.len()>=MAX_STATES{map.retain(|_,v|v.active||now.saturating_sub(v.last)<1200);}
   if map.len()>=MAX_STATES&&!map.contains_key(&o.id()){return false}
   let index=map.get(&o.id()).filter(|s|s.owner==owner&&s.sig==sig&&now.saturating_sub(s.last)<1200).map_or(0,|s|s.next_index);
   if approach.is_some()&&map.get(&o.id()).is_some_and(|s|s.owner==owner&&now.saturating_sub(s.last)<30){return false}
   let normal=rig_combo::next(sig.style,index);let spec=approach.unwrap_or(normal);
   let next_index=if approach.is_some(){index}else{(normal.index+1)%rig_combo::sequence(sig.style).len()as u8};
   map.insert(o.id(),State{owner,target_id:t.id(),target,kind:kind.into(),sig,spec,start:now,chain:1,next_index,attempted:0,visual:0,active:true,last:now,damage,forward:motion_direction(h,o,t),trail:[None;2]});
   spec
  };
  if let Ok(mut ids)=self.active_ids.lock(){ids.insert(o.id());}
  start_pose(h,o,t,spec);true
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64,blocked:impl Fn(&dyn ServerHost,EntityRef)->bool){
  let mut map=self.states.lock().map(|mut q|std::mem::take(&mut *q)).unwrap_or_default();
  let mut trail_budget=12usize;
  map.retain(|id,s|{
   if !s.active{return now.saturating_sub(s.last)<1200}
   let Some(o)=h.entity(*id).filter(|e|e.known_uuid(h)==Some(s.owner)&&e.is_alive(h)==Some(true))else{return false};
   let t=h.entity(s.target_id).filter(|e|e.known_uuid(h)==Some(s.target)&&target_valid(h,o,*e));
   if blocked(h,o)||h.mob(o).is_none_or(|m|m.no_ai(h)==Some(true))||o.is_passenger(h)==Some(true)||signature(h,o,&s.kind).as_ref()!=Some(&s.sig)||t.is_none(){
    s.active=false;s.last=now;if !blocked(h,o)&&h.mob(o).is_some_and(|m|m.no_ai(h)==Some(false)){super::poses::send(h,o,super::poses::CLEAR);}return true
   }
   let t=t.unwrap();face(h,o,t);root_step(h,o,t,s.spec,s.age(now),s.forward);
   // Sample precisely the same original weapon-bearing anchors as the
   // animation. Only active attack windows emit trail strips, with a shared
   // per-tick budget; dual weapons have independent ribbons.
   let age=s.age(now);
   if let Some(at)=o.position(h){
    for i in 0..2{
     let hand=if i==0{rig_combo::RIGHT}else{rig_combo::LEFT};
     let item=if i==0{&s.sig.main}else{&s.sig.off};
     let current=if rig_combo::melee_item(item)&&!item.is_empty()&&!rig_combo::kick(s.spec.code)&&!rig_combo::dodge(s.spec.code){
      super::rig_pose::blade_edge(s.spec.code,age as f32,i==1,s.sig.style,at,s.forward)
     }else{None};
     let active=s.spec.windows.iter().any(|w|w.hands&hand!=0&&age>=u64::from(w.start)&&age<u64::from(w.end));
     if active&&age%2==0&&trail_budget>0{
      if let (Some(prev),Some(next))=(s.trail[i],current){
       let kind=super::weapon_fx::profile(item,false);
       super::weapon_fx::emit_trail(h,o,kind,prev,next);trail_budget-=1;
      }
     }
     s.trail[i]=current;
    }
   }
   // Exact original window bounds. If the target dodges a swing, damage is
   // never delivered after its window closes, and no native damage is added.
   for i in 0..s.spec.windows.len(){
    let window=s.spec.windows[i];let age=s.age(now);
    if age>=u64::from(window.start)&&age<u64::from(window.end)&&s.visual&(1<<i)==0{
     s.visual|=1<<i;
     if window.hands&(rig_combo::RIGHT|rig_combo::LEFT)!=0{if let Some(l)=h.living(o){
      let _=l.swing(h,if window.hands&rig_combo::RIGHT!=0{Hand::Main}else{Hand::Off},true);
      if window.hands==(rig_combo::RIGHT|rig_combo::LEFT){let _=l.swing(h,Hand::Off,true);}
     }
     // Bone-driven blade ribbons replace the approximate forward crescent.
     }else{let _=o.play_sound(h,"minecraft:entity.player.attack.knockback",0.65,1.15);}

    }
    if s.window_open(i,now)&&in_reach(h,o,t,s.sig.style)&&(!rig_combo::kick(s.spec.code)||kick_target(h,o,t)){
     s.attempted|=1<<i;
     // Share the actor's existing balance across the original multiple
     // contact windows. No extra damage from a merely decorative swing.
     let finisher=s.chain==NORMALS_PER_CHAIN&&s.kind=="annoying_villagers_nclr:steve";
     let damage=(if finisher{12.0}else{s.damage})*rig_combo::damage_multiplier(s.spec.code)/s.spec.windows.len()as f32;
     if let Ok(mut permit)=self.authorized_hit.lock(){*permit=Some((o.id(),t.id()));}
     let hit=t.hurt(h,"minecraft:mob_attack",damage,Some(o),Some(o))==Some(true);
     if let Ok(mut permit)=self.authorized_hit.lock(){*permit=None;}
     if hit&&finisher{let _=t.push(h,[0.,0.32,0.]);}
    }
   }
   if s.chain_ready(now)&&in_reach(h,o,t,s.sig.style){
    s.start_next(now);s.forward=motion_direction(h,o,t);
    // Kick is an alternative third strike at close range, not an extra
    // unavoidable hit. Source special/ultimate chances are 15%/10%.
    if s.chain==NORMALS_PER_CHAIN{
     let roll=((s.owner as u64).wrapping_mul(6364136223846793005)^now.wrapping_mul(1442695040888963407))%100;
     if let Some(code)=finisher_code(roll,rig_combo::supports_kicks(s.sig.style)&&kick_target(h,o,t)){s.spec=rig_combo::by_code(code).unwrap();}
    }
    start_pose(h,o,t,s.spec);
   }else if s.finished(now){
    let roll=((s.owner as u64).wrapping_mul(1103515245)^now.wrapping_mul(2654435761))%100;
    if !rig_combo::dodge(s.spec.code)&&s.chain==NORMALS_PER_CHAIN&&in_reach(h,o,t,s.sig.style)
      &&let Some(code)=evade_code(roll){
       s.spec=rig_combo::by_code(code).unwrap();s.start=now;s.attempted=0;s.visual=0;s.forward=motion_direction(h,o,t);s.trail=[None;2];
       start_pose(h,o,t,s.spec);
    }else{s.active=false;s.last=now;}
   }
   true
  });
  if let Ok(mut ids)=self.active_ids.lock(){*ids=map.iter().filter(|(_,s)|s.active).map(|(&id,_)|id).collect();}
  if let Ok(mut q)=self.states.lock(){q.extend(map);}
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn source_kicks_evasion_and_finisher_probabilities(){
  let combo=rig_combo::by_code(176).unwrap();
  assert_eq!((combo.duration,combo.windows.len(),combo.release()),(28,5,17));
  assert!(combo.windows.iter().all(|w|w.hands==rig_combo::LEFT_FOOT&&w.end==w.start+1));
  assert_eq!((0..100).filter(|r|finisher_code(*r,true).is_some()).count(),25);
  assert!(finisher_code(0,false).is_none());assert!(!rig_combo::supports_kicks(Style::Legendary));assert!(rig_combo::supports_kicks(Style::Basic));assert_eq!((0..100).filter(|r|evade_code(*r).is_some()).count(),15);
  for code in 178..=183{assert!(rig_combo::by_code(code).unwrap().windows.is_empty());}
 }

 #[test]fn source_chain_is_three_attacks_with_real_contact_windows(){
  let style=Style::Basic;let spec=rig_combo::next(style,0);let mut s=State{owner:1,target_id:2,target:3,kind:"test".into(),sig:Signature{main:"minecraft:iron_sword".into(),off:String::new(),style},spec,start:100,chain:1,next_index:1,attempted:0,visual:0,active:true,last:100,damage:5.,forward:[0.,1.],trail:[None;2]};
  assert!(!s.window_open(0,102));assert!(s.window_open(0,103));assert!(s.window_open(0,107));assert!(!s.window_open(0,108));
  s.attempted=1;assert!(!s.window_open(0,104));
  assert!(!s.chain_ready(107));assert!(s.chain_ready(108));s.start_next(108);
  assert_eq!((s.chain,s.spec.index,s.attempted),(2,1,0));assert!(s.chain_ready(116));s.start_next(116);
  assert_eq!((s.chain,s.spec.index),(3,2));assert!(!s.chain_ready(121));assert!(!s.finished(127));assert!(s.finished(128));
 }
 #[test]fn native_damage_gate_preserves_only_authorized_contact(){
  assert!(supports_actor(crate::RAIDER));assert!(supports_actor("annoying_villagers_nclr:shadow_herobrine"));
  assert!(!supports_actor(crate::IRON));assert!(!supports_actor("annoying_villagers_nclr:null"));assert!(!supports_actor("annoying_villagers_nclr:blue_demon"));
  assert!(native_duplicate(true,None,7,8));assert!(!native_duplicate(true,Some((7,8)),7,8));assert!(native_duplicate(true,Some((7,9)),7,8));assert!(!native_duplicate(false,None,7,8));
 }
 #[test]fn source_dash_and_jump_have_real_windows_and_bounds(){
  let s=rig_combo::approach_spec(Style::Basic,false);let j=rig_combo::approach_spec(Style::Basic,true);
  assert_eq!((s.code,s.duration,s.windows[0].start,s.release()),(186,13,3,8));
  assert_eq!((j.code,j.duration,j.release()),(187,13,8));
  assert!(rig_combo::vertical(j.code));assert!(!rig_combo::vertical(s.code));
  assert!(!rig_combo::vertical(203)); // source dual longsword jump stays horizontal
  for code in 184..=219{let a=rig_combo::by_code(code).unwrap();assert!(!a.windows.is_empty());assert!(a.release()<=a.duration);assert!(super::super::rig_pose::closing_distance(code,a.release())<=3.);}
  assert!(pick_approach(Style::Basic,4.,0).is_none());
 }
 #[test]fn weapon_signature_and_dual_classification(){
  assert_eq!(rig_combo::classify("minecraft:iron_sword","minecraft:diamond_sword","x"),Style::DualBasic);
  assert_eq!(rig_combo::classify("minecraft:iron_sword","minecraft:shield","x"),Style::Basic);
  assert_eq!(rig_combo::classify("annoying_villagers_nclr:earth_axe","","x"),Style::Axe);
  assert!(!rig_combo::melee_item("minecraft:bow"));
 }
}
