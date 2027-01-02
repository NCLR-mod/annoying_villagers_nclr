//! Server-authoritative normal rig attack chains for independently controlled
//! humanoid NPCs. The attack window, not start-of-animation, admits damage.
use mod_api::*;
use super::rig_combo::{self,Spec,Style};
use super::rig_hitbox;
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
 if !rig_combo::null_role(kind)&&!rig_combo::melee_item(&main){return None}
 let style=rig_combo::classify(&main,&off,kind);Some(Signature{main,off,style})
}
#[derive(Clone)]
struct State{owner:u128,mount:Option<(u32,u128)>,target_id:u32,target:u128,kind:String,sig:Signature,spec:Spec,start:u64,chain:u8,next_index:u8,attempted:u16,visual:u16,slam_frames:u128,obsidian_frames:u128,active:bool,last:u64,damage:f32,forward:[f64;2],vertical_origin:Option<f64>,trail:[Option<super::rig_pose::Edge>;2],hit_targets:[Vec<u128>;16],last_ult:u64}
impl State{
 fn claim_slam(&mut self,age:u64)->Option<super::rig_legendary::HeavySlam>{
  let hook=super::rig_legendary::heavy_slam_frame(self.spec.code,age)?;
  let bit=1u128.checked_shl(age.try_into().ok()?)?;
  if self.slam_frames&bit!=0{return None}self.slam_frames|=bit;Some(hook)
 }
 fn claim_obsidian(&mut self,age:u64)->Option<super::obsidian_blocks::FistHook>{
  let hook=if self.sig.style==Style::Fist&&rig_combo::obsidian_weapon(&self.sig.main){
   super::obsidian_blocks::fist_hook(self.spec.code,age)
  }else if rig_combo::obsidian_sword_profile(&self.sig.main,self.sig.style){
   super::obsidian_blocks::sword_hook(self.sig.style,self.spec.code,age)
  }else{None}?;
  let bit=1u128.checked_shl(age.try_into().ok()?)?;
  if self.obsidian_frames&bit!=0{return None}self.obsidian_frames|=bit;Some(hook)
 }
 fn claim_obsidian_slam(&mut self,age:u64)->Option<f64>{
  if !rig_combo::obsidian_sword_profile(&self.sig.main,self.sig.style){return None}
  let offset=super::obsidian_blocks::sword_slam_offset(self.sig.style,self.spec.code,age)?;
  let bit=1u128.checked_shl(age.try_into().ok()?)?;
  if self.slam_frames&bit!=0{return None}self.slam_frames|=bit;Some(offset)
 }
 fn claim_glaive_slice(&mut self,age:u64)->bool{
  if !rig_combo::glaive_role(&self.kind,&self.sig.main,self.sig.style)||!rig_combo::glaive_slice_hook(self.spec.code,age){return false}
  let bit=1u128<<age;if self.slam_frames&bit!=0{return false}
  self.slam_frames|=bit;true
 }
 // Dedicated bitset prevents the frame-20 slam and action consumption
 // from stealing one another. Bit 127 is an admitted form action.
 fn claim_sledge_hook(&mut self,age:u64)->bool{
  if !rig_combo::sledge_role(&self.kind,&self.sig.main,self.sig.style)
   ||(!rig_combo::sledge_consume(self.spec.code,age)&&rig_combo::sledge_wave(self.spec.code,age).is_none()){return false}
  let bit=1u128<<age;
  if self.obsidian_frames&bit!=0{return false}
  self.obsidian_frames|=bit;true
 }
 fn claim_black_fire(&mut self,age:u64)->bool{
  if !rig_combo::black_fire_hook(self.spec.code,age)||self.slam_frames&(1u128<<age)!=0{return false}
  self.slam_frames|=1u128<<age;true
 }
 fn age(&self,now:u64)->u64{now.saturating_sub(self.start)}
 fn window_open(&self,i:usize,now:u64)->bool{let w=self.spec.windows[i];let age=self.age(now);(u64::from(w.start)..u64::from(w.end)).contains(&age)&&self.attempted&(1<<i)==0}
 fn chain_ready(&self,now:u64)->bool{self.mount.is_none()&&self.chain<NORMALS_PER_CHAIN&&self.age(now)>=u64::from(if super::rig_legendary::invulnerable(self.spec.code){self.spec.duration}else{self.spec.release()})}
 fn finished(&self,now:u64)->bool{self.age(now)>=u64::from(self.spec.duration)}
 fn start_next(&mut self,now:u64){let seq=rig_combo::equipped_sequence(&self.kind,&self.sig.main,&self.sig.off,self.sig.style);self.spec=seq[self.next_index as usize%seq.len()];self.next_index=(self.spec.index+1)%seq.len()as u8;self.chain+=1;self.start=now;self.vertical_origin=None;self.attempted=0;self.visual=0;self.slam_frames=0;self.obsidian_frames=0;self.last=now;self.trail=[None;2];self.hit_targets=std::array::from_fn(|_|Vec::new());}
}
// A scoped contact belongs to this one native hurt call, not another entity
// of the same kind or another attack in the same tick. Its UUID is captured
// from the real ServerHost before invoking hurt; guest damage hooks expose
// IDs but cannot read an arbitrary live entity handle.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct HitPermit{attacker:u32,target:u32,target_uuid:u128,critical:bool,confirmed:bool}
impl HitPermit{
 fn matches(self,attacker:u32,target:u32)->bool{self.attacker==attacker&&self.target==target}
 fn direct_contact(self,attacker:i32,direct:i32,target:i32,kind:&str)->bool{
  attacker>0&&target>0&&attacker==direct&&kind=="minecraft:mob_attack"&&self.matches(attacker as u32,target as u32)
 }
 fn critical_target(self,attacker:i32,direct:i32,target:i32,kind:&str)->Option<u128>{
  (self.critical&&self.direct_contact(attacker,direct,target,kind)).then_some(self.target_uuid)
 }
 fn confirm(&mut self,attacker:i32,direct:i32,target:i32,kind:&str,health:f32){
  if health.is_finite()&&health>0.&&self.direct_contact(attacker,direct,target,kind){self.confirmed=true;}
 }
 fn pair(self)->(u32,u32){(self.attacker,self.target)}
}
#[derive(Default)]
pub struct Combos{pub protection:super::rig_legendary::Protection,states:Mutex<HashMap<u32,State>>,active_ids:Mutex<HashSet<u32>>,authorized_hit:Mutex<Option<HitPermit>>}
/// Humanoid vanilla-template raiders and most HIM forms can use the source
/// combo controller. Keep dedicated flying/dragon/giant controllers intact.
pub fn supports_actor(k:&str)->bool{
 super::npc(k)&&!super::golem_actor(k)&&!matches!(k,
 "annoying_villagers_nclr:blue_demon"|
 "annoying_villagers_nclr:reaper_herobrine"|"annoying_villagers_nclr:warden_herobrine")
}
fn native_duplicate(active:bool,authorized:Option<(u32,u32)>,attacker:u32,target:u32)->bool{
 active&&authorized!=Some((attacker,target))
}
fn max_approach(kind:&str,sig:&Signature)->f64{
 [false,true].into_iter().map(|jump|{let s=rig_combo::role_approach(kind,&sig.main,sig.style,jump);super::rig_pose::closing_distance(s.code,s.release())}).fold(0.,f64::max)
}
pub fn approach_reach(h:&dyn Host,e:EntityRef,kind:&str)->f64{signature(h,e,kind).map_or(2.8,|s|rig_combo::reach(s.style)+max_approach(kind,&s))}
fn pick_approach(kind:&str,main:&str,style:Style,gap:f64,roll:u64)->Option<Spec>{
 let jump=rig_combo::role_approach(kind,main,style,true);let dash=rig_combo::role_approach(kind,main,style,false);
 let covers=|s:Spec|super::rig_pose::closing_distance(s.code,s.release())+0.1>=gap;
 if (roll%100<35||!covers(dash))&&covers(jump){Some(jump)}
 else if covers(dash){Some(dash)}else{None}
}
fn mount_identity(h:&dyn ServerHost,o:EntityRef)->Option<(u32,u128)>{
 let m=super::villager_society::mount(h,o)?;
 if o.is_passenger(h)!=Some(true)||m.level(h)!=o.level(h)||m.is_alive(h)!=Some(true)||h.mob(m).is_none_or(|m|m.no_ai(h)!=Some(false)){return None}
 Some((m.id(),m.known_uuid(h)?))
}
fn same_mount(expected:Option<(u32,u128)>,actual:Option<(u32,u128)>,passenger:bool)->bool{
 match expected{Some(id)=>passenger&&actual==Some(id),None=>!passenger}
}
fn target_valid(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
 t.id()!=o.id()&&o.vehicle(h)!=Some(t)&&o.is_alive(h)==Some(true)&&t.is_alive(h)==Some(true)&&o.level(h)==t.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,o,t)&&h.living(t).is_some()
}
fn visible_within(h:&dyn ServerHost,o:EntityRef,t:EntityRef,range:f64)->bool{
 let (Some(l),Some(a),Some(b),Some(from))=(o.level(h),o.position(h),t.position(h),o.eye_position(h))else{return false};
 if super::dist2(a,b)>range.powi(2)||(a[1]-b[1]).abs()>2.2{return false}
 l.clip(h,from,[b[0],b[1]+t.dimensions(h).map(|d|d[1]*0.5).unwrap_or(0.9),b[2]],ClipBlock::Collider,ClipFluid::None).is_some_and(|v|v.miss)
}
fn in_reach(h:&dyn ServerHost,o:EntityRef,t:EntityRef,style:Style)->bool{visible_within(h,o,t,rig_combo::reach(style))}
fn face(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef){
 if let Some(m)=h.mob(o){m.stop(h);let _=m.set_target(h,None);if let Some(at)=t.position(h){let _=m.look_at(h,at);if let Some(p)=o.position(h){let dx=at[0]-p[0];let dz=at[2]-p[2];if dx.hypot(dz)>0.01{let yaw=(-dx.atan2(dz)).to_degrees()as f32;let _=o.set_rotation(h,yaw,0.);let _=o.set_head_yaw(h,yaw);}}}}
}
// Apply the actual source horizontal root delta, using the fixed NCLR SDK's
// swept block collisions and ground support. Never move through walls, into
// unloaded chunks, or across a drop; mounted actors keep their normal physics.
fn root_step(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,spec:Spec,age:u64,locked_forward:[f64;2],vertical_origin:Option<f64>){
 if age==0||o.vehicle(h).is_some()||o.is_passenger(h)==Some(true){return}
 let (Some(at),Some(target),Some(level),Some(bb))=(o.position(h),t.position(h),o.level(h),o.bounding_box(h))else{return};
 let forward=[target[0]-at[0],target[2]-at[2]];
 let vertical=rig_combo::vertical(spec.code);
 let mut delta=super::rig_pose::root_delta(spec.code,(age-1)as f32,age as f32,locked_forward).unwrap_or([0.;3]);
 if vertical{let Some(y)=vertical_origin.zip(super::rig_pose::vertical_offset(spec.code,age as f32)).map(|(a,b)|a+b)else{return};delta[1]=(y-at[1]).clamp(-3.,3.);}
 let aerial=vertical||(rig_combo::jump_on_start(spec.code)&&o.on_ground(h)!=Some(true));
 let distance=forward[0].hypot(forward[1]);
 let min_distance=(o.dimensions(h).map(|d|d[0]as f64).unwrap_or(0.6)+t.dimensions(h).map(|d|d[0]as f64).unwrap_or(0.6))*0.5+0.15;
 let towards=(delta[0]*forward[0]+delta[2]*forward[1])/distance.max(0.001);
 let allowed=(distance-min_distance).max(0.);
 if towards>allowed&&towards>0.{let excess=towards-allowed;delta[0]-=forward[0]/distance*excess;delta[2]-=forward[1]/distance*excess;}
 let n=delta[0].hypot(delta[2]).hypot(delta[1]);if vertical{let _=o.set_velocity(h,[0.;3]);}if n<0.001{return}
 let steps=(n/0.12).ceil()as usize;let mut dst=at;
 for i in 1..=steps{
  let d=delta.map(|v|v*i as f64/steps as f64);
  let q=[at[0]+d[0],at[1]+d[1],at[2]+d[2]];
  let bounds=[bb[0][0]+d[0]+0.001,bb[0][1]+d[1]+0.001,bb[0][2]+d[2]+0.001,bb[1][0]+d[0]-0.001,bb[1][1]+d[1]-0.001,bb[1][2]+d[2]-0.001];
  let floor=[bounds[0]+0.02,at[1]-0.35,bounds[2]+0.02,bounds[3]-0.02,at[1],bounds[5]-0.02];
  if !level.is_loaded(h,q.map(|x|x.floor()as i32))||level.has_collisions(h,bounds)!=Some(false)||(!aerial&&level.has_collisions(h,floor)!=Some(true)){break}
  dst=q;
 }
 if super::dist2(at,dst)>0.000001{let v=o.velocity(h);if o.teleport_to(h,dst,None)&&aerial{if vertical{let _=o.set_velocity(h,[0.;3]);}else if let Some(v)=v{let _=o.set_velocity(h,[0.,v[1],0.]);}}}
}
fn actor_scale(h:&dyn ServerHost,o:EntityRef)->f64{
 h.living(o).and_then(|l|l.attribute_value(h,"minecraft:scale")).unwrap_or(1.).clamp(0.3,4.)
}
fn collateral_valid(h:&dyn ServerHost,o:EntityRef,t:EntityRef,attacker:&str,at:[f64;3])->bool{
 if !target_valid(h,o,t){return false}
 let (Some(kind),Some(pos))=(super::kind_of(h,t),t.position(h))else{return false};
 let Some(side)=super::team_for(h,o,attacker)else{return false};
 super::target_eligible(h,attacker,side,super::tiers::tier(attacker),&kind,super::team_for(h,t,&kind),false,true,super::dist2(at,pos))
}
fn body_direction(h:&dyn ServerHost,o:EntityRef,fallback:[f64;2])->[f64;2]{
 if let Some(yaw)=o.body_yaw(h).filter(|v|v.is_finite()){
  let a=f64::from(yaw).to_radians();[-a.sin(),a.cos()]
 }else{fallback}
}
fn predict(h:&dyn ServerHost,o:EntityRef,t:EntityRef,spec:Spec)->bool{
 let (Some(at),Some(target),Some(bounds))=(o.position(h),t.position(h),t.bounding_box(h))else{return false};
 let gap=(o.dimensions(h).map(|d|d[0]).unwrap_or(0.6)+t.dimensions(h).map(|d|d[0]).unwrap_or(0.6))*0.5+0.15;
 rig_hitbox::predicts(spec,at,target,motion_direction(h,o,t),actor_scale(h,o),bounds,gap)
}
fn choose_normal(h:&dyn ServerHost,o:EntityRef,t:EntityRef,kind:&str,sig:&Signature,index:u8)->Option<Spec>{
 let seq=rig_combo::equipped_sequence(kind,&sig.main,&sig.off,sig.style);
 (0..seq.len()).map(|n|seq[(index as usize+n)%seq.len()]).find(|s|predict(h,o,t,*s))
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
fn finisher_code(roll:u64,near:bool)->Option<u16>{
 if !near{return None}let roll=roll%100;
 if roll<10{Some(176)}else if roll<25{Some(172+(roll%4)as u16)}else{None}
}
fn extra_finisher(style:Style,roll:u64)->Option<Spec>{
 let r=roll%100;
 // Preserve the existing 10% ultimate / 15% special distribution; within
 // the in-range special choices use the source weapon's extra animation
 // alongside four kick moves. Dash/jump already live in the approach path.
 if (10..25).contains(&r)&&(style==Style::Aegis||(r-10)%5==0){rig_combo::extra_spec(style)}else{None}
}
fn role_finisher(kind:&str,main:&str,style:Style,roll:u64)->Option<Spec>{
 if !rig_combo::null_role(kind)&&style==Style::Fist&&rig_combo::obsidian_weapon(main){let r=roll%100;return (10..25).contains(&r).then(||rig_combo::by_code(if r%2==0{rig_combo::OBSIDIAN_EXTRA}else{rig_combo::OBSIDIAN_WALL}).unwrap())}
 if let Some(extra)=rig_combo::role_extra(kind,main,style){
  return (10..25).contains(&(roll%100)).then_some(extra)
 }
 extra_finisher(style,roll)
}
fn equipped_finisher(kind:&str,main:&str,off:&str,style:Style,roll:u64)->Option<Spec>{
 // Source FIST_EXTRA has an obsidian projectile hook, which is a no-op
 // for ordinary unarmed providers. The actual obsidian provider has
 // its own authored special below through role_finisher.
 if !rig_combo::null_role(kind)&&style==Style::Fist&&rig_combo::true_unarmed(main){
  let r=roll%100;return ((10..25).contains(&r)&&(r-10)%5==0).then(||rig_combo::by_code(rig_combo::FIST_EXTRA).unwrap())
 }
 if style==Style::Legendary&&rig_combo::woopie_dual(main,off){return if (10..25).contains(&(roll%100)){rig_combo::by_code(248)}else{None}}
 if rig_combo::earth_axe(main)&&style==Style::Axe{return ((10..25).contains(&(roll%100))&&(roll%100-10)%5==0).then(||rig_combo::by_code(rig_combo::EARTH_AXE_EXTRA).unwrap())}
 if (rig_combo::red_axe(main)||rig_combo::source_axe(main))&&style==Style::Axe{return extra_finisher(Style::Sword,roll)}
 // CRAFTING_TABLE uses greatsword extra while retaining the kick choices.
 if rig_combo::crafting_table(main)&&style==Style::Tachi{return extra_finisher(Style::Greatsword,roll)}
 // Original sword profile has a right/left-handed throw and shared wall.
 // Restore both authored alternatives within the existing bounded budget.
 if rig_combo::obsidian_sword_profile(main,style){let r=roll%100;return (10..25).contains(&r).then(||rig_combo::by_code(if r%2==1{rig_combo::OBSIDIAN_WALL}else if style==Style::DualObsidian{rig_combo::DUAL_OBSIDIAN_EXTRA}else{rig_combo::OBSIDIAN_EXTRA}).unwrap())}
 role_finisher(kind,main,style,roll)
}
fn legendary_ult_allowed(kind:&str,dual:bool,code:u16)->bool{
 if dual{rig_combo::woopie_ult(code)||(kind==super::legendary_awaken::NPC&&code==249)}
 else{kind==super::legendary_awaken::NPC&&matches!(code,233|249)}
}
fn start_woopie_wind(h:&mut dyn ServerHost,o:EntityRef,code:u16,forward:[f64;2]){
 // Source woopieRushStartHook chooses the actual equipped Woopie hand.
 let left=super::skills::stack_is(h,o,EquipmentSlot::OffHand,super::woopie::ITEM);
 if !left&&!super::skills::stack_is(h,o,EquipmentSlot::MainHand,super::woopie::ITEM){return}

 let Some(at)=o.position(h)else{return};
 let Some(p)=super::rig_pose::weapon_point(code,0.,left,at,forward,0.)else{return};
 let scale=actor_scale(h,o);
 let mut p=std::array::from_fn(|i|at[i]+(p[i]-at[i])*scale);
 if code==rig_combo::WOOPIE_FLY{let _=o.set_velocity(h,[0.;3]);p[1]=at[1]+0.05;}
 super::woopie::wind(h,o,p);
}
fn evade_code(roll:u64)->Option<u16>{let r=roll%100;(r<15).then_some([179,178,181,180,182,183][(r%6)as usize])}
fn null_evade_code(roll:u64)->Option<u16>{let r=roll%100;(r<15).then_some([180,181,182,183][(r%4)as usize])}
fn face_mount(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef){
 face(h,o,t);
 if let Some(vehicle)=super::villager_society::mount(h,o){if let Some(m)=h.mob(vehicle){m.stop(h);let _=m.set_target(h,None);if let Some(at)=t.position(h){let _=m.look_at(h,at);}}}
}
fn snake_blocks_combo(active:bool,code:u16)->bool{active&&!rig_combo::swordsman_ult(code)}
fn start_pose(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,spec:Spec){if spec.code==rig_combo::MOUNT_ATTACK{face_mount(h,o,t)}else{face(h,o,t)};if rig_combo::jump_on_start(spec.code)&&o.on_ground(h)==Some(true){if let Some(m)=h.mob(o){let _=m.jump(h);}}super::poses::send(h,o,spec.code);}
impl Combos{
 /// Scoped real block contact: do not suppress the original mobAttack as a
 /// stray native melee swing while its owner is playing a combo.
 pub fn obsidian_block_hit(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
  let Some(uuid)=t.known_uuid(h)else{return false};
  if !self.authorized_hit.lock().is_ok_and(|mut p|{if p.is_some(){return false}*p=Some(HitPermit{attacker:o.id(),target:t.id(),target_uuid:uuid,critical:false,confirmed:false});true}){return false}
  let hit=t.hurt(h,"minecraft:mob_attack",1.,Some(o),Some(o))==Some(true);
  if let Ok(mut p)=self.authorized_hit.lock(){*p=None;}
  hit
 }
 pub fn reset(&self){self.protection.reset();if let Ok(mut m)=self.states.lock(){m.clear();}if let Ok(mut m)=self.active_ids.lock(){m.clear();}if let Ok(mut v)=self.authorized_hit.lock(){*v=None;}}
 /// Suppress only native melee for an actor currently controlled by the rig;
 /// every actual scheduled hit has a one-call authorization keyed to victim.
 pub fn duplicate_damage(&self,e:&LivingIncomingDamageEvent<'_>)->bool{
  if e.source.causing<=0||e.source.causing!=e.source.direct||e.entity<=0||!matches!(e.source.damage_type,"minecraft:mob_attack"|"minecraft:mob_attack_no_aggro"){return false}
  let a=e.source.causing as u32;let t=e.entity as u32;
  let active=self.active_ids.lock().is_ok_and(|ids|ids.contains(&a));
  let allowed=self.authorized_hit.lock().ok().and_then(|v|v.map(HitPermit::pair));
  native_duplicate(active,allowed,a,t)
 }
 /// Rig damage context is only visible while its own authorized native hit
 /// is posting. A zero-health/blocked contact is rejected by Stuns::post.
 pub fn critical_target(&self,e:&LivingDamagePostEvent<'_>)->Option<u128>{
  self.authorized_hit.lock().ok().and_then(|mut v|v.as_mut().and_then(|p|{
   p.confirm(e.source.causing,e.source.direct,e.entity,e.source.damage_type,e.container.health_damage());
   p.critical_target(e.source.causing,e.source.direct,e.entity,e.source.damage_type)
  }))
 }
 pub fn forget_entity(&self,id:u32){self.protection.forget(id);if let Ok(mut m)=self.states.lock(){m.remove(&id);}if let Ok(mut m)=self.active_ids.lock(){m.remove(&id);}}
 pub fn busy(&self,h:&dyn Host,o:EntityRef)->bool{self.states.lock().is_ok_and(|s|s.get(&o.id()).is_some_and(|v|v.active&&o.known_uuid(h)==Some(v.owner)))}
 /// False means the actor is not a valid combo actor or global capacity is
 /// occupied. It must not fall through into an instant melee strike.
 pub fn begin(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,kind:&str,now:u64,damage:f32)->bool{
  let (Some(owner),Some(target),Some(sig))=(o.known_uuid(h),t.known_uuid(h),signature(h,o,kind))else{return false};
  if !target_valid(h,o,t)||!damage.is_finite()||damage<=0.{return false}
  let mount=mount_identity(h,o);
  if o.is_passenger(h)==Some(true)&&mount.is_none(){return false}
  if let Some(mount)=mount{
   if !visible_within(h,o,t,2.8){return false}
   let spec=rig_combo::by_code(rig_combo::MOUNT_ATTACK).unwrap();
   if !predict(h,o,t,spec){return false}
   {
    let Ok(mut map)=self.states.lock()else{return false};
    if let Some(s)=map.get(&o.id()).filter(|s|s.owner==owner){
     if s.active{return s.mount==Some(mount)}
     if now.saturating_sub(s.last)<8{return true}
    }
    if map.values().filter(|v|v.active).count()>=MAX_ACTIVE{return false}
    if map.len()>=MAX_STATES{map.retain(|_,v|v.active||now.saturating_sub(v.last)<1200);}
    if map.len()>=MAX_STATES&&!map.contains_key(&o.id()){return false}
    let index=map.get(&o.id()).filter(|s|s.owner==owner&&s.sig==sig).map_or(0,|s|s.next_index);
    let last_ult=map.get(&o.id()).filter(|s|s.owner==owner).map_or(0,|s|s.last_ult);
    map.insert(o.id(),State{owner,mount:Some(mount),target_id:t.id(),target,kind:kind.into(),sig,spec,start:now,chain:0,next_index:index,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:now,damage,forward:motion_direction(h,o,t),vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult});
   }
   if let Ok(mut ids)=self.active_ids.lock(){ids.insert(o.id());}
   start_pose(h,o,t,spec);return true
  }
  let reach=rig_combo::reach(sig.style);
  let gap=match (o.position(h),t.position(h)){(Some(a),Some(b))=>(super::dist2(a,b).sqrt()-reach).max(0.),_=>return false};
  if !visible_within(h,o,t,reach+max_approach(kind,&sig)){return false}
  let approach=if gap>0.01{
    let preferred=pick_approach(kind,&sig.main,sig.style,gap,(owner as u64)^now);
    preferred.filter(|s|predict(h,o,t,*s)).or_else(||[false,true].into_iter().map(|j|rig_combo::role_approach(kind,&sig.main,sig.style,j)).find(|s|predict(h,o,t,*s)))
  }else{None};
  if gap>0.01&&approach.is_none(){return false}
  let spec={
   let Ok(mut map)=self.states.lock()else{return false};
   if map.get(&o.id()).is_some_and(|s|s.active&&s.owner==owner){return true}
   if map.values().filter(|v|v.active).count()>=MAX_ACTIVE{return false}
   if map.len()>=MAX_STATES{map.retain(|_,v|v.active||now.saturating_sub(v.last)<1200);}
   if map.len()>=MAX_STATES&&!map.contains_key(&o.id()){return false}
   let index=map.get(&o.id()).filter(|s|s.owner==owner&&s.sig==sig&&now.saturating_sub(s.last)<1200).map_or(0,|s|s.next_index);
   if approach.is_some()&&map.get(&o.id()).is_some_and(|s|s.owner==owner&&now.saturating_sub(s.last)<30){return false}
   let last_ult=map.get(&o.id()).filter(|s|s.owner==owner).map_or(0,|s|s.last_ult);
   let spec=if let Some(spec)=approach{spec}else{let Some(normal)=choose_normal(h,o,t,kind,&sig,index)else{return false};normal};
   let next_index=if approach.is_some(){index}else{(spec.index+1)%rig_combo::equipped_sequence(kind,&sig.main,&sig.off,sig.style).len()as u8};
   map.insert(o.id(),State{owner,mount:None,target_id:t.id(),target,kind:kind.into(),sig,spec,start:now,chain:1,next_index,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:now,damage,forward:motion_direction(h,o,t),vertical_origin:o.position(h).map(|a|a[1]),trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult});
   spec
  };
  if let Ok(mut ids)=self.active_ids.lock(){ids.insert(o.id());}
  self.protection.begin(h,o,kind,spec.code,now);if rig_combo::vertical(spec.code)&&!self.protection.has(o.id()){self.protection.stop(h,o);self.forget_entity(o.id());return false}start_pose(h,o,t,spec);true
 }
 pub fn begin_legendary_ultimate(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,now:u64,damage:f32,code:u16,fx:&super::rig_legendary::Fx)->bool{
  let Some(kind)=super::kind_of(h,o)else{return false};let kind=kind.as_str();
  if !supports_actor(kind)||(!matches!(code,233|249)&&!rig_combo::woopie_ult(code))||!target_valid(h,o,t)||!visible_within(h,o,t,8.)||!damage.is_finite()||damage<=0.{return false}
  let (Some(owner),Some(target),Some(sig),Some(spec))=(o.known_uuid(h),t.known_uuid(h),signature(h,o,kind),rig_combo::by_code(code))else{return false};
  let dual=rig_combo::woopie_dual(&sig.main,&sig.off);
  if sig.style!=Style::Legendary||!legendary_ult_allowed(kind,dual,code)||o.is_passenger(h)==Some(true)||o.vehicle(h).is_some()||h.mob(o).is_none_or(|m|m.no_ai(h)==Some(true)){return false}
  {
   let Ok(mut map)=self.states.lock()else{return false};
   if map.get(&o.id()).is_some_and(|s|s.active&&s.owner==owner)||map.values().filter(|v|v.active).count()>=MAX_ACTIVE{return false}
   if map.len()>=MAX_STATES{map.retain(|_,v|v.active||now.saturating_sub(v.last)<1200);}
   if map.len()>=MAX_STATES&&!map.contains_key(&o.id()){return false}
   let index=map.get(&o.id()).filter(|s|s.owner==owner&&s.sig==sig).map_or(0,|s|s.next_index);
   map.insert(o.id(),State{owner,mount:None,target_id:t.id(),target,kind:kind.into(),sig,spec,start:now,chain:NORMALS_PER_CHAIN,next_index:index,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:now,damage,forward:motion_direction(h,o,t),vertical_origin:o.position(h).map(|a|a[1]),trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:now});
  }
  if super::rig_legendary::invulnerable(code){
   self.protection.begin(h,o,kind,code,now);
   if !self.protection.has(o.id()){self.protection.stop(h,o);self.forget_entity(o.id());return false;}
  }
  if let Ok(mut ids)=self.active_ids.lock(){ids.insert(o.id());}
  start_pose(h,o,t,spec);if code==233{fx.start_ultimate(h,o);}
  if rig_combo::woopie_ult(code){let direction=motion_direction(h,o,t);start_woopie_wind(h,o,code,direction);}
  true
 }
 // Reuse the existing skill's range and cooldown admission, but start an
 // actual source animation and scoped immunity instead of shooting instantly.
 pub fn begin_elite_ultimate(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,now:u64,damage:f32,code:u16)->bool{
  let Some(kind)=super::kind_of(h,o)else{return false};
  if !rig_combo::elite_ult(code)||!target_valid(h,o,t)||!visible_within(h,o,t,16.)||!damage.is_finite()||damage<=0.{return false}
  let (Some(owner),Some(target),Some(sig),Some(spec))=(o.known_uuid(h),t.known_uuid(h),signature(h,o,&kind),rig_combo::by_code(code))else{return false};
  if !rig_combo::elite_ult_role(code,&kind,&sig.main,sig.style)||o.is_passenger(h)!=Some(false)||o.vehicle(h).is_some()||h.mob(o).is_none_or(|m|m.no_ai(h)!=Some(false))||super::boss_phase::form(h,o)==1{return false}
  {
   let Ok(mut map)=self.states.lock()else{return false};
   if map.get(&o.id()).is_some_and(|s|s.active&&s.owner==owner)||map.values().filter(|v|v.active).count()>=MAX_ACTIVE{return false}
   if map.len()>=MAX_STATES{map.retain(|_,v|v.active||now.saturating_sub(v.last)<1200);}
   if map.len()>=MAX_STATES&&!map.contains_key(&o.id()){return false}
   if !super::glaive_form::prepare(h,o,spec.duration){return false}
   let index=map.get(&o.id()).filter(|s|s.owner==owner&&s.sig==sig).map_or(0,|s|s.next_index);
   map.insert(o.id(),State{owner,mount:None,target_id:t.id(),target,kind:kind.clone(),sig,spec,start:now,chain:NORMALS_PER_CHAIN,next_index:index,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:now,damage,forward:motion_direction(h,o,t),vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:now});
  }
  self.protection.begin(h,o,&kind,code,now);
  if !self.protection.has(o.id()){self.protection.stop(h,o);self.forget_entity(o.id());super::glaive_form::stop(h,o);return false}
  if let Ok(mut ids)=self.active_ids.lock(){ids.insert(o.id());}
  start_pose(h,o,t,spec);true
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64,legendary_fx:&super::rig_legendary::Fx,legendary:&super::legendary::Legendary,earth:&super::earth::Earth,stun:&super::rig_stun::Stuns,arsenal:&super::arsenal::Arsenal,ranged:&super::ranged_npc::RangedNpc,viewer:&super::inventory_viewer::Viewer,black_fire:&super::black_fire::BlackFire,obsidian:&super::obsidian_blocks::ObsidianBlocks,skills:&super::skills::Skills,snakes:&super::snake::Snakes,blocked:impl Fn(&dyn ServerHost,EntityRef)->bool){
  let mut map=self.states.lock().map(|mut q|std::mem::take(&mut *q)).unwrap_or_default();
  let mut trail_budget=12usize;let mut sweep_budget=24usize;let mut attract_budget=64usize;
  map.retain(|id,s|{
   if !s.active{return now.saturating_sub(s.last)<1200}
   let Some(o)=h.entity(*id).filter(|e|e.known_uuid(h)==Some(s.owner)&&e.is_alive(h)==Some(true))else{self.protection.forget(*id);return false};
   let t=h.entity(s.target_id).filter(|e|e.known_uuid(h)==Some(s.target)&&target_valid(h,o,*e));
   if blocked(h,o)||snake_blocks_combo(snakes.active(h,o),s.spec.code)||h.mob(o).is_none_or(|m|m.no_ai(h)==Some(true))||!same_mount(s.mount,mount_identity(h,o),o.is_passenger(h)==Some(true))||signature(h,o,&s.kind).as_ref()!=Some(&s.sig)||t.is_none(){
    if super::rig_legendary::invulnerable(s.spec.code){self.protection.stop(h,o);}if rig_combo::elite_ult(s.spec.code){super::glaive_form::stop(h,o);}s.active=false;s.last=now;if !blocked(h,o)&&h.mob(o).is_some_and(|m|m.no_ai(h)==Some(false)){super::poses::send(h,o,super::poses::CLEAR);}return true
   }
   let t=t.unwrap();if s.mount.is_some(){face_mount(h,o,t)}else{face(h,o,t)};
   let old=o.position(h).unwrap_or([0.;3]);root_step(h,o,t,s.spec,s.age(now),s.forward,s.vertical_origin);
   if rig_combo::woopie_rush_motion(s.spec.code,s.age(now)){
    let n=s.forward[0].hypot(s.forward[1]);
    if n.is_finite()&&n>0.001&&let Some(v)=o.velocity(h){
     let _=o.set_velocity(h,[2.2*s.forward[0]/n,v[1],2.2*s.forward[1]/n]);
    }
   }
   let at=o.position(h).unwrap_or(old);
   let facing=body_direction(h,o,s.forward);
   let scale=actor_scale(h,o);
   let target_box=t.bounding_box(h);
   // Sample precisely the same original weapon-bearing anchors as the
   // animation. Only active attack windows emit trail strips, with a shared
   // per-tick budget; dual weapons have independent ribbons.
   let age=s.age(now);
   if let Some(offset)=s.claim_obsidian_slam(age){
    if let Some(look)=o.view_vector(h){if let Some(p)=super::obsidian_blocks::sword_slam_position(at,look,o.rotation(h).map_or(f32::NAN,|r|r[0]),offset){legendary_fx.obsidian_small_slam(h,o,p);}}
   }
   if let Some(hook)=s.claim_obsidian(age){obsidian.fist(h,o,t,&s.sig.main,s.spec.code,at,facing,scale,hook,now,legendary_fx);}
   if s.spec.code==rig_combo::NULL_JUMP&&matches!(age,1|7|9|10|11){let bit=1u128<<age;if s.slam_frames&bit==0{s.slam_frames|=bit;legendary_fx.null_jump_hook(h,o,age);}}
   if s.claim_glaive_slice(age)&&super::glaive_form::hook(h,o){
    // Source EnderGlaiveItem uses the current native owner look and bounding
    // box center; the existing real vacuum entity preserves enchantments.
    if skills.vacuum.shoot(h,o,None){let _=o.play_sound(h,"annoying_villagers_nclr:blade_clash",0.7,1.);}
   }
   if s.claim_sledge_hook(age){
    if rig_combo::sledge_consume(s.spec.code,age)&&super::glaive_form::hook(h,o){
     s.obsidian_frames|=1u128<<127;
     if s.spec.code==rig_combo::SLEDGE_EXTRA_ULT{let _=o.play_sound(h,"annoying_villagers_nclr:obsidian_hit",1.,1.);}
    }
    if s.obsidian_frames&(1u128<<127)!=0{
     if let Some((inner,radius,count))=rig_combo::sledge_wave(s.spec.code,age){skills.sledge_npc_wave(h,o,inner,radius,count);}
    }
   }
   if s.claim_black_fire(age){
    // Claim once even if native spawn is refused. Sample the source
    // weapon anchor rather than the player's generic eye/hand offset.
    if let Some(p)=super::rig_pose::weapon_point(s.spec.code,age as f32+1.,false,at,facing,0.){
     let p=std::array::from_fn(|i|at[i]+(p[i]-at[i])*scale);
     black_fire.npc_projectile(h,o,p);
    }
   }
   if rig_combo::diamond_attractor_hook(s.spec.code,age)&&s.slam_frames&(1u128<<age)==0{
    s.slam_frames|=1u128<<age;arsenal.npc_attract(h,o,stun,ranged,viewer,&mut attract_budget);
   }
   if rig_combo::earth_axe_hook(s.spec.code,age)&&s.slam_frames&(1u128<<age)==0{
    s.slam_frames|=1u128<<age;
    if s.spec.code==rig_combo::EARTH_AXE_ULT{earth.npc_wall(h,o);}
    else if let Some(p)=super::rig_pose::weapon_point(s.spec.code,20.,false,at,facing,0.){
     let mut anchor=std::array::from_fn(|i|at[i]+(p[i]-at[i])*scale);anchor[1]+=0.5;
     earth.npc_lift(h,o,anchor);
    }
   }
   if let Some(down)=rig_combo::descent_hook(s.spec.code,age){if o.on_ground(h)==Some(false){if let Some(v)=o.velocity(h){let _=o.set_velocity(h,[v[0],v[1].min(down),v[2]]);}}}
   if super::rig_legendary::ghost_frame(s.spec.code,age)&&s.slam_frames&(1u128<<age)==0{
    s.slam_frames|=1u128<<age;legendary_fx.ghost(h,o,&s.kind,s.spec.code,age,scale);
   }
   if super::rig_legendary::slam_frame(s.spec.code,age){legendary_fx.slam(h,o,at,facing,scale);}
    if let Some(hook)=s.claim_slam(age){
     if s.spec.code!=rig_combo::SLEDGE_ULT||s.obsidian_frames&(1u128<<127)!=0{
      legendary_fx.heavy_slam(h,o,s.spec.code,age,at,facing,scale,hook);
     }
    }
   if super::rig_legendary::ult_ring_frame(s.spec.code,age){if let Some(center)=legendary_fx.ult_slam(h,o,at,facing,scale){legendary.npc_ring_at_hook(h,o,center,earth);}}
   if super::rig_legendary::ult_awaken_frame(s.spec.code,age){legendary.awaken_at_hook(h,o);}
   // Original RigPoseUtil: sample the right weapon at frame 4, transform
   // local (0,0,-4.3), then add +0.5 world Y. Only fire on frame 15.
   if rig_combo::woopie_thrust_wind(s.spec.code,age)&&s.slam_frames&(1<<15)==0{
    s.slam_frames|=1<<15;
    if let Some(p)=super::rig_pose::weapon_point(s.spec.code,4.,false,at,facing,-4.3){
     let mut p=std::array::from_fn(|i|at[i]+(p[i]-at[i])*scale);p[1]+=0.5;
     super::woopie::wind(h,o,p);
    }
   }
   if let Some(at)=o.position(h){
    for i in 0..2{
     let hand=if i==0{rig_combo::RIGHT}else{rig_combo::LEFT};
     let item=if i==0{&s.sig.main}else{&s.sig.off};
     let current=if !rig_combo::null_role(&s.kind)&&rig_combo::melee_item(item)&&!item.is_empty()&&!rig_combo::kick(s.spec.code)&&!rig_combo::dodge(s.spec.code){
      super::rig_pose::blade_edge(s.spec.code,age as f32,i==1,if s.mount.is_some(){Style::Basic}else{s.sig.style},at,facing)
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
     }else{let sound=if s.spec.code==rig_combo::BLACK_FIRE_ULT{"minecraft:entity.player.attack.sweep"}else{"minecraft:entity.player.attack.knockback"};let _=o.play_sound(h,sound,0.65,1.15);}

    }
    // The original empty collider window contributes timing/sound only;
    // never scan or fake a contact before its real projectile hook.
    if s.spec.code==rig_combo::BLACK_FIRE_ULT{continue}
    if age>=u64::from(window.start)&&age<u64::from(window.end){
     let finisher=s.chain==NORMALS_PER_CHAIN&&s.kind=="annoying_villagers_nclr:steve"&&!rig_combo::woopie_single(&s.sig.main,s.sig.style)&&s.spec.code!=rig_combo::DUAL_AXE_ULT&&s.spec.code!=rig_combo::FIST_EXTRA&&!(rig_combo::specialized_ultimate_pool(&s.sig.main,s.sig.style).is_some()&&(rig_combo::special(s.spec.code)||rig_combo::kick(s.spec.code)));
     // Keep the established per-combo damage budget while allowing distinct
     // source windows to contact each victim separately. Critical is source 1.5x.
     // Manual attributed damage does not read the attacker's native Strength modifier.
      // Apply only the verified source Angry Steve awakening's actual effect once.
      let awakening=legendary.npc_strength_bonus(h,o);
      let base=((if finisher{12.0}else{s.damage})+awakening)*rig_combo::damage_multiplier(s.spec.code)/s.spec.windows.len()as f32;
     let primary=s.window_open(i,now)&&visible_within(h,o,t,rig_combo::reach(s.sig.style)+0.35)&&(!rig_combo::kick(s.spec.code)||kick_target(h,o,t))
       &&target_box.is_some_and(|bb|rig_hitbox::contact(s.spec.code,i,age as f32,at,old,facing,scale,bb));
     let mut victims=Vec::new();
     if primary{s.attempted|=1<<i;victims.push(t);}
     if sweep_budget>0&&s.hit_targets[i].len()<8{
      let reach=(rig_combo::reach(s.sig.style)+0.35).min(4.5);
      if let Some(level)=o.level(h){
       if let Some(near)=level.entities_in(h,[at[0]-reach,at[1]-2.2,at[2]-reach],[at[0]+reach,at[1]+2.5,at[2]+reach]){
        for v in near.into_iter().take(24){
         if sweep_budget==0||victims.len()>=4{break}
         if v==t||!collateral_valid(h,o,v,&s.kind,at)||!visible_within(h,o,v,reach){continue}
         let Some(uuid)=v.known_uuid(h)else{continue};if s.hit_targets[i].contains(&uuid){continue}
         sweep_budget-=1;
         if v.bounding_box(h).is_some_and(|bb|rig_hitbox::contact(s.spec.code,i,age as f32,at,old,facing,scale,bb)){victims.push(v);}
        }
       }
      }
     }
     for victim in victims{
      let Some(uuid)=victim.known_uuid(h)else{continue};
      if s.hit_targets[i].contains(&uuid)||s.hit_targets[i].len()>=8{continue}
      s.hit_targets[i].push(uuid);
      let crit=o.level(h).and_then(|l|l.with_random(h,|r|r.next_float()<rig_combo::critical_chance(s.spec.code))).unwrap_or(false);
      let damage=base*if crit{1.5}else{1.};
      // The original controller bypasses hurt cooldown only for a spec with
      // multiple contact windows. NCLR separates the damage cooldown.
      let old_cd=if s.spec.windows.len()>1{victim.damage_cooldown_time(h).filter(|v|*v>0)}else{None};
      let reset=old_cd.is_some_and(|_|victim.set_damage_cooldown_time(h,0));
      if let Ok(mut permit)=self.authorized_hit.lock(){*permit=Some(HitPermit{attacker:o.id(),target:victim.id(),target_uuid:uuid,critical:crit,confirmed:false});}
      let hit=victim.hurt(h,"minecraft:mob_attack",damage,Some(o),Some(o))==Some(true);
      let confirmed=self.authorized_hit.lock().ok().and_then(|mut permit|permit.take()).is_some_and(|p|p.matches(o.id(),victim.id())&&p.target_uuid==uuid&&p.confirmed);
      if hit&&confirmed{
       if let Some(speed)=rig_combo::source_launch(s.spec.code){stun.queue_launch(h,victim,now,speed);}
       if s.spec.code==rig_combo::DIAMOND_BLASTER_ULT{super::arsenal::npc_blaster_hit(h,o,victim,stun);}
       if s.spec.code==rig_combo::SLEDGE_ULT{super::ground_stuck::apply(h,victim,0);}
      }
      if reset{let _=victim.set_damage_cooldown_time(h,old_cd.unwrap_or(0));}
      if hit&&crit{let _=victim.play_sound(h,"minecraft:entity.player.attack.crit",0.8,1.);}
      if hit&&finisher{let _=victim.push(h,[0.,0.32,0.]);}
     }
    }
   }
   // Source flight at frame 12 explicitly plays LEGENDARY_SWORD_ULT.
   // Switch the permit, pose clock, and contact windows together before
   // the next tick. No intermediate normal/evade or duplicate wind burst.
   if rig_combo::woopie_followup(s.spec.code,age){
    self.protection.stop(h,o);
    let next=rig_combo::by_code(233).unwrap();
    self.protection.begin(h,o,&s.kind,next.code,now);
    if !self.protection.has(o.id()){self.protection.stop(h,o);s.active=false;s.last=now;super::poses::send(h,o,super::poses::CLEAR);return true}
    s.spec=next;s.start=now;s.last=now;s.attempted=0;s.visual=0;s.slam_frames=0;s.obsidian_frames=0;
    s.forward=motion_direction(h,o,t);s.vertical_origin=None;s.trail=[None;2];s.hit_targets=std::array::from_fn(|_|Vec::new());
    start_pose(h,o,t,next);legendary_fx.start_ultimate(h,o);return true
   }
   if s.chain_ready(now)&&in_reach(h,o,t,s.sig.style){
    if super::rig_legendary::invulnerable(s.spec.code){self.protection.stop(h,o);}
    let Some(next)=choose_normal(h,o,t,&s.kind,&s.sig,s.next_index)else{s.active=false;s.last=now;return true};
    s.start_next(now);s.spec=next;s.next_index=(next.index+1)%rig_combo::equipped_sequence(&s.kind,&s.sig.main,&s.sig.off,s.sig.style).len()as u8;s.forward=motion_direction(h,o,t);
    // Kick is an alternative third strike at close range, not an extra
    // unavoidable hit. Source special/ultimate chances are 15%/10%.
    if s.chain==NORMALS_PER_CHAIN&&!rig_combo::null_role(&s.kind){
     let roll=((s.owner as u64).wrapping_mul(6364136223846793005)^now.wrapping_mul(1442695040888963407))%100;
     // Source heavy finishers with actual colliders and no unsupported
     // special-case hooks; scripted legendary/obsidian/Aegis/Blue stay in
     // their own controllers.
     let mut heavy=false;
     if roll<10&&(s.last_ult==0||now.saturating_sub(s.last_ult)>=120){
      let single=rig_combo::woopie_single(&s.sig.main,s.sig.style);
      let candidate=if single{
       let pick=o.level(h).and_then(|l|l.with_random(h,|r|r.next_int_bound(5).unwrap_or(0))).unwrap_or((roll%5)as i32);
       Some(rig_combo::woopie_single_ultimate(pick as u32))
      }else if let Some(pool)=rig_combo::specialized_ultimate_pool(&s.sig.main,s.sig.style){
       let count=pool.len() as i32;
       let pick=o.level(h).and_then(|l|l.with_random(h,|r|r.next_int_bound(count).unwrap_or(0))).unwrap_or((roll%count as u64)as i32);
       pool.get(pick as usize).and_then(|code|rig_combo::by_code(*code))
      }else if rig_combo::dual_axe(&s.sig.main,&s.sig.off,s.sig.style){
       let pick=o.level(h).and_then(|l|l.with_random(h,|r|r.next_int_bound(2).unwrap_or(0))).unwrap_or((roll%2)as i32);
       Some(rig_combo::dual_axe_ultimate(pick as u32))
      }else{rig_combo::heavy_spec(s.sig.style)};
      // Wind and dash have their own source motion/explosion, so generic
      // static reach prediction cannot rule them out. Entry already checked
      // in_reach, line of sight, target identity and actual equipment.
      if let Some(ult)=candidate.filter(|v|if v.code==rig_combo::EARTH_AXE_ULT{earth.npc_wall_ready(h,o)}else if v.code==rig_combo::BLACK_FIRE_ULT{rig_combo::black_fire(&s.sig.main)&&black_fire.npc_ready(h,o)&&in_reach(h,o,t,s.sig.style)}else if v.code==rig_combo::DIAMOND_ATTRACTOR_ULT{rig_combo::diamond_attractor(&s.sig.main)&&in_reach(h,o,t,s.sig.style)}else{(single&&matches!(v.code,rig_combo::WOOPIE_THRUST|rig_combo::WOOPIE_RUSH))||(rig_combo::obsidian_ultimate(v.code)&&in_reach(h,o,t,s.sig.style))||predict(h,o,t,*v)}){
       // New obsidian ultimates require the verified scoped immunity permit.
       if rig_combo::obsidian_ultimate(ult.code){
        self.protection.begin(h,o,&s.kind,ult.code,now);
        if self.protection.has(o.id()){s.spec=ult;s.last_ult=now;heavy=true;}else{self.protection.stop(h,o);}
       }else{s.spec=ult;s.last_ult=now;heavy=true;}
      }
     }
     if !heavy{
      // Source extra weapon moves are alternatives, not free additional
      // attacks; reject predictions without actual collider contact.
      if let Some(extra)=equipped_finisher(&s.kind,&s.sig.main,&s.sig.off,s.sig.style,roll).filter(|v|predict(h,o,t,*v)){
       // Aegis's source extra attack owns immunity for all its 33 ticks.
       // Start its real scoped permit before selecting the clip; if the
       // attachment cannot be verified, retain the prior normal attack.
       if super::rig_legendary::invulnerable(extra.code){
        self.protection.begin(h,o,&s.kind,extra.code,now);
        if self.protection.has(o.id()){s.spec=extra;}else{self.protection.stop(h,o);}
       }else{s.spec=extra;}
      }else if let Some(code)=finisher_code(roll,!rig_combo::obsidian_weapon(&s.sig.main)&&rig_combo::role_extra(&s.kind,&s.sig.main,s.sig.style).is_none()&&rig_combo::supports_kicks(s.sig.style)&&kick_target(h,o,t)){
       let kick=rig_combo::by_code(code).unwrap();if predict(h,o,t,kick){s.spec=kick;}
      }
     }
    }
    start_pose(h,o,t,s.spec);
    // Source Hacker afterimage hook at frame zero would otherwise be missed
    // because the next server tick is already frame one.
    if s.spec.code==rig_combo::HACKER_ULT{
     s.slam_frames|=1;let scale=actor_scale(h,o);legendary_fx.ghost(h,o,&s.kind,s.spec.code,0,scale);
    }
    if rig_combo::woopie_single(&s.sig.main,s.sig.style)&&s.spec.code==rig_combo::WOOPIE_RUSH{
     start_woopie_wind(h,o,s.spec.code,s.forward);
    }
   }else if s.finished(now){
    if rig_combo::elite_ult(s.spec.code){super::glaive_form::stop(h,o);}
    if super::rig_legendary::invulnerable(s.spec.code){self.protection.stop(h,o);}
    let roll=((s.owner as u64).wrapping_mul(1103515245)^now.wrapping_mul(2654435761))%100;
    if s.mount.is_none()&&!rig_combo::elite_ult(s.spec.code)&&!rig_combo::dodge(s.spec.code)&&s.chain==NORMALS_PER_CHAIN&&in_reach(h,o,t,s.sig.style)
      &&let Some(code)=if rig_combo::null_role(&s.kind){null_evade_code(roll)}else{evade_code(roll)}{
       s.spec=rig_combo::by_code(code).unwrap();s.start=now;s.attempted=0;s.visual=0;s.slam_frames=0;s.obsidian_frames=0;s.vertical_origin=None;s.forward=motion_direction(h,o,t);s.trail=[None;2];s.hit_targets=std::array::from_fn(|_|Vec::new());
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
  let style=Style::Basic;let spec=rig_combo::next(style,0);let mut s=State{owner:1,mount:None,target_id:2,target:3,kind:"test".into(),sig:Signature{main:"minecraft:iron_sword".into(),off:String::new(),style},spec,start:100,chain:1,next_index:1,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:100,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:0};
  assert!(!s.window_open(0,102));assert!(s.window_open(0,103));assert!(s.window_open(0,107));assert!(!s.window_open(0,108));
  s.attempted=1;assert!(!s.window_open(0,104));
  assert!(!s.chain_ready(107));assert!(s.chain_ready(108));s.slam_frames=1;s.start_next(108);assert_eq!(s.slam_frames,0);
  assert_eq!((s.chain,s.spec.index,s.attempted),(2,1,0));assert!(s.chain_ready(116));s.start_next(116);
  assert_eq!((s.chain,s.spec.index),(3,2));assert!(!s.chain_ready(121));assert!(!s.finished(127));assert!(s.finished(128));
 }
 #[test]fn legendary_approach_plays_through_full_source_recovery(){
  let style=Style::Legendary;
  for (code,duration) in [(210,25),(211,53)]{
   let spec=rig_combo::by_code(code).unwrap();
   let mut s=State{owner:1,mount:None,target_id:2,target:3,kind:"test".into(),sig:Signature{main:"annoying_villagers_nclr:legendary_sword".into(),off:String::new(),style},spec,start:100,chain:1,next_index:0,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:100,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:0};
   assert!(!s.chain_ready(100+u64::from(spec.release())));assert!(!s.chain_ready(100+duration-1));assert!(s.chain_ready(100+duration));
   s.start_next(100+duration);assert!(!crate::rig_legendary::invulnerable(s.spec.code));
  }
 }
 #[test]fn native_damage_gate_preserves_only_authorized_contact(){
  assert!(supports_actor(crate::RAIDER));assert!(supports_actor("annoying_villagers_nclr:shadow_herobrine"));
  assert!(!supports_actor(crate::IRON));assert!(supports_actor("annoying_villagers_nclr:null"));assert!(!supports_actor("annoying_villagers_nclr:blue_demon"));
  assert!(native_duplicate(true,None,7,8));assert!(!native_duplicate(true,Some((7,8)),7,8));assert!(native_duplicate(true,Some((7,9)),7,8));assert!(!native_duplicate(false,None,7,8));
 }
 #[test]fn source_dash_and_jump_have_real_windows_and_bounds(){
  let s=rig_combo::approach_spec(Style::Basic,false);let j=rig_combo::approach_spec(Style::Basic,true);
  assert_eq!((s.code,s.duration,s.windows[0].start,s.release()),(186,13,3,8));
  assert_eq!((j.code,j.duration,j.release()),(187,13,8));assert_eq!(rig_combo::critical_chance(187),0.2);assert_eq!(rig_combo::critical_chance(70),0.1);
  assert!(rig_combo::jump_on_start(j.code));assert!(!rig_combo::jump_on_start(s.code));assert!(!rig_combo::vertical(j.code));
  assert!(!rig_combo::jump_on_start(203)); // source dual longsword special stays horizontal
  for code in 184..=219{let a=rig_combo::by_code(code).unwrap();assert!(!a.windows.is_empty());assert!(a.release()<=a.duration);assert!(super::super::rig_pose::closing_distance(code,a.release())<=3.);}
  assert!(pick_approach("test","minecraft:iron_sword",Style::Basic,4.,0).is_none());
 }
 #[test]fn original_heavy_multihit_does_not_overflow_window_masks(){
  let s=rig_combo::heavy_spec(Style::Greatsword).unwrap();assert_eq!(s.windows.len(),15);
  assert_eq!(s.release(),40);assert_eq!(rig_combo::damage_multiplier(s.code),2.5);
  let mask=(1u16<<s.windows.len())-1;assert_eq!(mask.count_ones(),15);assert!(rig_combo::heavy_spec(Style::Legendary).is_none());
 }
 #[test]fn weapon_signature_and_dual_classification(){
  assert_eq!(rig_combo::classify("minecraft:iron_sword","minecraft:diamond_sword","x"),Style::DualBasic);
  assert_eq!(rig_combo::classify("minecraft:iron_sword","minecraft:shield","x"),Style::Basic);
  assert_eq!(rig_combo::classify("annoying_villagers_nclr:earth_axe","","x"),Style::Axe);
  assert!(!rig_combo::melee_item("minecraft:bow"));
 }
}


#[test]fn rig_critical_scope_matches_only_the_confirmed_direct_contact(){
 let p=HitPermit{attacker:7,target:8,target_uuid:12345,critical:true,confirmed:false};
 assert_eq!(p.critical_target(7,7,8,"minecraft:mob_attack"),Some(12345));
 assert_eq!(p.critical_target(7,7,9,"minecraft:mob_attack"),None);
 assert_eq!(p.critical_target(9,9,8,"minecraft:mob_attack"),None);
 assert_eq!(p.critical_target(7,99,8,"minecraft:mob_attack"),None);
 assert_eq!(p.critical_target(7,7,8,"minecraft:thorns"),None);
 assert_eq!(HitPermit{critical:false,..p}.critical_target(7,7,8,"minecraft:mob_attack"),None);
 let mut q=p;q.confirm(7,7,8,"minecraft:mob_attack",0.);assert!(!q.confirmed);
 q.confirm(7,7,9,"minecraft:mob_attack",4.);assert!(!q.confirmed);
 q.confirm(7,9,8,"minecraft:mob_attack",4.);assert!(!q.confirmed);
 q.confirm(7,7,8,"minecraft:mob_attack",f32::NAN);assert!(!q.confirmed);
 q.confirm(7,7,8,"minecraft:mob_attack",4.);assert!(q.confirmed);
}

#[test]fn extra_finishers_are_style_specific_and_keep_ultimate_slot(){
 for style in [Style::Greatsword,Style::Greataxe,Style::Sword,Style::Longsword,Style::DualSword,Style::DualLongsword,Style::Spear,Style::Dagger,Style::Tachi]{
  let codes:Vec<_>=(0..100).filter_map(|r|extra_finisher(style,r).map(|s|s.code)).collect();
  assert_eq!(codes,vec![rig_combo::extra_spec(style).unwrap().code;3]);
  assert!((0..10).all(|r|extra_finisher(style,r).is_none()));
 }
 assert!((0..100).all(|r|extra_finisher(Style::Legendary,r).is_none()));
}

#[test]fn aegis_special_uses_full_source_special_slot_without_stealing_ultimate(){
 assert_eq!((0..100).filter_map(|r|extra_finisher(Style::Aegis,r).map(|s|s.code)).collect::<Vec<_>>(),vec![62;15]);
 assert!((0..10).all(|r|extra_finisher(Style::Aegis,r).is_none()));
}

#[test]fn him_role_specials_require_the_authored_weapon_and_keep_ultimate_slot(){
 let glaive=("annoying_villagers_nclr:glaive_herobrine","annoying_villagers_nclr:ender_glaive",Style::Spear,129);
 let hammer=("annoying_villagers_nclr:sledgehammer_herobrine","annoying_villagers_nclr:obsidian_sledgehammer",Style::Greataxe,111);
 for (kind,item,style,code) in [glaive,hammer]{
  assert_eq!((0..100).filter_map(|r|role_finisher(kind,item,style,r).map(|s|s.code)).collect::<Vec<_>>(),vec![code;15]);
  assert!(rig_combo::role_extra("annoying_villagers_nclr:steve",item,style).is_none());
  assert!(rig_combo::role_extra(kind,"minecraft:iron_sword",style).is_none());
  assert_eq!(rig_combo::sequence(style).len(),5);
 }
}
#[test]fn hammer_claims_all_three_real_ground_slam_frames_once(){
 let spec=rig_combo::by_code(111).unwrap();let mut s=State{owner:1,mount:None,target_id:2,target:3,kind:"test".into(),sig:Signature{main:"annoying_villagers_nclr:obsidian_sledgehammer".into(),off:String::new(),style:Style::Greataxe},spec,start:0,chain:1,next_index:0,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:0,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:0};
 let mut hits=Vec::new();
 for age in 0..51{if let Some(h)=s.claim_slam(age){hits.push(age);assert_eq!((h.count,h.fracture_radius),(35,2.));}assert!(s.claim_slam(age).is_none());}
 assert_eq!(hits,[10,17,28]);
 s.start_next(51);assert_eq!(s.slam_frames,0);
 let g=rig_combo::by_code(129).unwrap();assert_eq!((g.duration,g.windows[0].start,g.windows[0].end),(31,1,8));
 assert_eq!(rig_combo::damage_multiplier(111),1.5);assert_eq!(rig_combo::critical_chance(111),0.3);
}

#[test]fn swordsman_role_uses_actual_five_clips_and_extra_without_changing_generic_sword(){
 let kind="annoying_villagers_nclr:swordsman_herobrine";
 let main="annoying_villagers_nclr:demoniac_voltage_reaver";
 let seq=rig_combo::role_sequence(kind,main,Style::Sword);
 assert_eq!(seq.iter().map(|s|(s.code,s.duration,s.windows[0].start,s.windows[0].end)).collect::<Vec<_>>(),[(69,21,4,16),(74,33,4,16),(75,36,4,15),(79,30,5,20),(80,54,13,25)]);
 assert_eq!(rig_combo::role_sequence("annoying_villagers_nclr:steve",main,Style::Sword)[0].code,88);
 assert_eq!(rig_combo::role_sequence(kind,"minecraft:iron_sword",Style::Sword)[0].code,88);
 for s in seq{assert_eq!(rig_combo::by_code(s.code).unwrap().index,s.index);assert_eq!(rig_combo::damage_multiplier(s.code),1.2);assert_eq!(rig_combo::critical_chance(s.code),0.1);}
 let e=rig_combo::role_extra(kind,main,Style::Sword).unwrap();assert_eq!((e.code,e.duration,e.windows[0].start,e.windows[0].end),(93,52,7,18));
 assert_eq!((0..100).filter_map(|r|role_finisher(kind,main,Style::Sword,r).map(|s|s.code)).collect::<Vec<_>>(),vec![93;15]);
 for (code,age,count,radius) in [(75,9,50,3.5),(80,16,35,2.),(93,7,35,2.)]{
  let hook=super::rig_legendary::heavy_slam_frame(code,age).unwrap();assert_eq!((hook.count,hook.fracture_radius),(count,radius));
  assert!(super::rig_legendary::heavy_slam_frame(code,age-1).is_none());
 }
}

#[test]fn swordsman_approach_uses_source_motion_window_and_hop(){
 let k="annoying_villagers_nclr:swordsman_herobrine";let m="annoying_villagers_nclr:demoniac_voltage_reaver";
 let dash=rig_combo::role_approach(k,m,Style::Sword,false);let jump=rig_combo::role_approach(k,m,Style::Sword,true);
 assert_eq!((dash.code,dash.duration,dash.windows[0].start,dash.windows[0].end),(105,44,3,15));
 assert_eq!((jump.code,jump.duration,jump.windows[0].start,jump.windows[0].end),(117,26,5,17));
 assert_eq!(rig_combo::role_approach("test",m,Style::Sword,false).code,192);
 assert_eq!(rig_combo::role_approach(k,"minecraft:iron_sword",Style::Sword,true).code,193);
 assert!(!rig_combo::jump_on_start(dash.code));assert!(rig_combo::jump_on_start(jump.code));assert!(!rig_combo::vertical(jump.code));
 assert!(rig_combo::approach(dash.code)&&rig_combo::approach(jump.code));
 assert_eq!(rig_combo::damage_multiplier(jump.code),1.5);assert_eq!(rig_combo::critical_chance(jump.code),0.3);
 for (spec,age,radius,count) in [(dash,9,2.,35),(jump,10,2.5,45)]{
  let hook=super::rig_legendary::heavy_slam_frame(spec.code,age).unwrap();assert_eq!((hook.count,hook.fracture_radius),(count,radius));
  assert!(super::rig_legendary::heavy_slam_frame(spec.code,age-1).is_none());
 }
 assert!(pick_approach(k,m,Style::Sword,10.,0).is_none());
}

#[test]fn glaive_role_normal_and_approach_use_exact_source_windows(){
 let k="annoying_villagers_nclr:glaive_herobrine";let m="annoying_villagers_nclr:ender_glaive";
 let seq=rig_combo::role_sequence(k,m,Style::Spear);
 assert_eq!(seq.iter().map(|s|s.code).collect::<Vec<_>>(),[12,13,14,15,16]);
 let expected=[(42,vec![(3,9),(11,18)]),(41,vec![(12,20)]),(50,vec![(13,18),(19,27)]),(47,vec![(10,18),(21,30)]),(42,vec![(2,4),(5,10),(11,20)])];
 for (s,(duration,windows)) in seq.iter().zip(expected){assert_eq!(s.duration,duration);assert_eq!(s.windows.iter().map(|w|(w.start,w.end)).collect::<Vec<_>>(),windows);assert_eq!(rig_combo::by_code(s.code).unwrap().index,s.index);}
 assert_eq!(rig_combo::role_sequence("test",m,Style::Spear)[0].code,124);
 assert_eq!(rig_combo::role_sequence(k,"minecraft:trident",Style::Spear)[0].code,124);
 let d=rig_combo::role_approach(k,m,Style::Spear,false);let j=rig_combo::role_approach(k,m,Style::Spear,true);
 assert_eq!((d.code,d.duration,d.windows.len()),(17,44,3));assert_eq!((j.code,j.duration,j.windows.len()),(18,40,3));
 assert_eq!(d.windows.iter().map(|w|(w.start,w.end)).collect::<Vec<_>>(),[(10,13),(14,20),(22,28)]);
 assert_eq!(j.windows.iter().map(|w|(w.start,w.end)).collect::<Vec<_>>(),[(1,5),(6,9),(10,18)]);
 assert!(rig_combo::jump_on_start(18));assert!(!rig_combo::jump_on_start(17));assert_eq!(rig_combo::descent_hook(18,8),Some(-0.6));assert_eq!(rig_combo::descent_hook(18,7),None);assert_eq!(rig_combo::descent_hook(117,8),None);
 assert_eq!((rig_combo::damage_multiplier(15),rig_combo::critical_chance(15)),(1.2,0.3));assert_eq!((rig_combo::damage_multiplier(18),rig_combo::critical_chance(18)),(1.5,0.5));
 let hook=super::rig_legendary::heavy_slam_frame(18,13).unwrap();assert_eq!((hook.count,hook.fracture_radius),(45,2.5));
 assert_eq!(rig_combo::role_extra(k,m,Style::Spear).unwrap().code,129);
}

#[test]fn sledgehammer_role_uses_exact_source_normals_approaches_and_slams(){
 let k="annoying_villagers_nclr:sledgehammer_herobrine";let m="annoying_villagers_nclr:obsidian_sledgehammer";
 let seq=rig_combo::role_sequence(k,m,Style::Greataxe);
 assert_eq!(seq.iter().map(|s|s.code).collect::<Vec<_>>(),[24,25,26,27,28]);
 let expected=[(42,vec![(3,15)]),(33,vec![(3,14)]),(46,vec![(14,25)]),(35,vec![(3,18)]),(32,vec![(3,7),(8,16)])];
 for (s,(duration,windows)) in seq.iter().zip(expected){assert_eq!(s.duration,duration);assert_eq!(s.windows.iter().map(|w|(w.start,w.end)).collect::<Vec<_>>(),windows);assert_eq!(rig_combo::by_code(s.code).unwrap().index,s.index);}
 assert_eq!(rig_combo::role_sequence("test",m,Style::Greataxe)[0].code,106);
 assert_eq!(rig_combo::role_sequence(k,"minecraft:axe",Style::Greataxe)[0].code,106);
 let d=rig_combo::role_approach(k,m,Style::Greataxe,false);let j=rig_combo::role_approach(k,m,Style::Greataxe,true);
 assert_eq!((d.code,d.duration,d.windows[0].start,d.windows[0].end),(29,38,11,20));
 assert_eq!((j.code,j.duration,j.windows[0].start,j.windows[0].end),(19,45,16,25));
 assert!(rig_combo::approach(19)&&rig_combo::approach(29));assert!(rig_combo::jump_on_start(19));assert!(!rig_combo::jump_on_start(29));assert!(!rig_combo::vertical(19));
 for (code,age,count,radius) in [(26,15,35,1.2),(28,11,35,2.),(19,25,45,3.)]{
  let h=super::rig_legendary::heavy_slam_frame(code,age).unwrap();assert_eq!((h.count,h.fracture_radius),(count,radius));
  assert!(super::rig_legendary::heavy_slam_frame(code,age-1).is_none());assert!(super::rig_legendary::heavy_slam_frame(code,age+1).is_none());
 }
 assert_eq!((rig_combo::damage_multiplier(24),rig_combo::critical_chance(24)),(1.2,0.1));
 assert_eq!((rig_combo::damage_multiplier(28),rig_combo::critical_chance(28)),(1.5,0.3));
 assert_eq!((rig_combo::damage_multiplier(19),rig_combo::critical_chance(19)),(1.5,0.4));
 assert_eq!(rig_combo::role_extra(k,m,Style::Greataxe).unwrap().code,111);
}

#[test]fn source_reaper_role_preserves_scythe_tree_and_extra(){
 let k="annoying_villagers_nclr:reaper_herobrine";let m="annoying_villagers_nclr:ender_slayer_scythe";
 let seq=rig_combo::role_sequence(k,m,Style::Spear);
 assert_eq!(seq.iter().map(|s|s.code).collect::<Vec<_>>(),[81,87,135,141,147]);
 let expected=[(42,vec![(12,20)]),(33,vec![(3,15)]),(29,vec![(4,11),(12,20)]),(64,vec![(12,20)]),(40,vec![(10,22)])];
 for (s,(duration,windows)) in seq.iter().zip(expected){
  assert_eq!(s.duration,duration);assert_eq!(s.windows.iter().map(|w|(w.start,w.end)).collect::<Vec<_>>(),windows);
  assert_eq!(rig_combo::by_code(s.code).unwrap().index,s.index);
 }
 assert_eq!(rig_combo::role_sequence("test",m,Style::Spear)[0].code,124);
 assert_eq!(rig_combo::role_sequence(k,"minecraft:trident",Style::Spear)[0].code,124);
 let d=rig_combo::role_approach(k,m,Style::Spear,false);let j=rig_combo::role_approach(k,m,Style::Spear,true);
 assert_eq!((d.code,d.duration,d.windows[0].start,d.windows[0].end),(152,43,12,20));
 assert_eq!((j.code,j.duration,j.windows[0].start,j.windows[0].end),(153,43,11,18));
 assert!(rig_combo::approach(d.code)&&rig_combo::approach(j.code));assert!(rig_combo::jump_on_start(j.code));assert!(!rig_combo::jump_on_start(d.code));assert!(!rig_combo::vertical(j.code));
 let e=rig_combo::role_extra(k,m,Style::Spear).unwrap();
 assert_eq!((e.code,e.duration),(158,32));assert_eq!(e.windows.iter().map(|w|(w.start,w.end)).collect::<Vec<_>>(),[(3,5),(6,8),(9,11),(12,14),(15,22)]);
 assert!(rig_combo::special(e.code));assert_eq!(role_finisher(k,m,Style::Spear,10).unwrap().code,e.code);
 for roll in [0,9,25,99]{assert!(role_finisher(k,m,Style::Spear,roll).is_none());}
 assert_eq!((rig_combo::damage_multiplier(141),rig_combo::critical_chance(141)),(1.2,0.2));
 assert_eq!((rig_combo::damage_multiplier(147),rig_combo::critical_chance(147)),(1.2,0.3));
 assert_eq!((rig_combo::damage_multiplier(158),rig_combo::critical_chance(158)),(1.,0.3));
 for s in seq.iter().copied().chain([d,j,e]){assert!(rig_combo::reaper_code(s.code));assert_eq!(rig_combo::by_code(s.code).unwrap().duration,s.duration);}
}
#[test]fn null_actor_controller_uses_only_authored_normal_and_steps(){
 assert!(supports_actor("annoying_villagers_nclr:null"));
 assert!(!supports_actor("annoying_villagers_nclr:blue_demon"));
 assert_eq!((0..100).filter(|r|null_evade_code(*r).is_some()).count(),15);
 assert!((0..100).filter_map(null_evade_code).all(|v|(180..=183).contains(&v)));
}

#[test]fn woopie_dual_extra_is_the_authored_legendary_special_not_a_kick(){
 let main="annoying_villagers_nclr:legendary_sword";let off="annoying_villagers_nclr:woopie_the_sword";
 assert_eq!((0..100).filter_map(|r|equipped_finisher("x",main,off,Style::Legendary,r).map(|s|s.code)).collect::<Vec<_>>(),vec![248;15]);
 assert!((0..100).all(|r|equipped_finisher("x",main,"",Style::Legendary,r).is_none()));
}

#[test]fn woopie_ultimate_admission_matches_actual_dual_profile(){
 let npc=super::legendary_awaken::NPC;
 assert!(legendary_ult_allowed(npc,true,rig_combo::WOOPIE_FLY));
 assert!(legendary_ult_allowed(npc,true,rig_combo::WOOPIE_RUSH));
 assert!(legendary_ult_allowed(npc,true,249));
 assert!(!legendary_ult_allowed(npc,true,233));
 assert!(!legendary_ult_allowed(npc,false,rig_combo::WOOPIE_FLY));
 assert!(legendary_ult_allowed(npc,false,233));
 assert!(legendary_ult_allowed("annoying_villagers_nclr:steve",true,rig_combo::WOOPIE_RUSH));
 assert!(!legendary_ult_allowed("annoying_villagers_nclr:steve",true,249));
}

#[test]fn red_axe_uses_source_sword_extra_only_in_special_slot(){
 let m="annoying_villagers_nclr:red_axe";
 assert_eq!((0..100).filter_map(|r|equipped_finisher("x",m,"",Style::Axe,r).map(|s|s.code)).collect::<Vec<_>>(),vec![251;3]);
 assert!((0..100).all(|r|equipped_finisher("x","minecraft:diamond_axe","",Style::Axe,r).is_none()));
}

#[test]fn earth_axe_source_slots_and_timed_hooks(){
 let m="annoying_villagers_nclr:earth_axe";
 assert_eq!(rig_combo::classify(m,"minecraft:diamond_axe","x"),Style::Axe);
 assert_eq!(rig_combo::specialized_ultimate_pool(m,Style::Axe),Some(&[rig_combo::EARTH_AXE_ULT,176][..]));
 assert_eq!(equipped_finisher("x",m,"",Style::Axe,10).unwrap().code,rig_combo::EARTH_AXE_EXTRA);
 assert!(equipped_finisher("x",m,"",Style::Axe,11).is_none());
 let a=rig_combo::by_code(rig_combo::EARTH_AXE_EXTRA).unwrap();
 assert_eq!((a.duration,a.windows[0].start,a.windows[0].end,a.windows[0].hands),(33,6,8,rig_combo::RIGHT));
 assert!(rig_combo::by_code(rig_combo::EARTH_AXE_ULT).unwrap().windows.is_empty());
 for age in 0..33 {assert_eq!(rig_combo::earth_axe_hook(a.code,age),age==20);assert_eq!(rig_combo::earth_axe_hook(rig_combo::EARTH_AXE_ULT,age),age==4);}
 assert!(super::rig_pose::weapon_point(a.code,20.,false,[0.;3],[0.,1.],0.).is_some());
 assert!(super::rig_pose::sample(rig_combo::EARTH_AXE_ULT,4.).is_some());
}

#[test]fn black_fire_hook_claimed_once_and_never_after_window(){
 let spec=rig_combo::by_code(rig_combo::BLACK_FIRE_ULT).unwrap();
 let mut s=State{owner:1,mount:None,target_id:2,target:3,kind:"test".into(),sig:Signature{main:"annoying_villagers_nclr:black_fire_sword".into(),off:String::new(),style:Style::Sword},spec,start:100,chain:NORMALS_PER_CHAIN,next_index:0,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:100,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:100};
 assert!(!s.chain_ready(104));let mut frames=Vec::new();
 for age in 0..=30{if s.claim_black_fire(age){frames.push(age);}assert!(!s.claim_black_fire(age));}
 assert_eq!(frames,[8]);assert!(!s.claim_black_fire(u64::MAX));assert!(s.finished(130));
 s.start_next(131);assert_eq!(s.slam_frames,0);assert!(!s.claim_black_fire(8));
}

#[test]fn crafting_table_special_slot_uses_original_greatsword_extra(){
 let m="annoying_villagers_nclr:crafting_table";
 let kind="annoying_villagers_nclr:steve";
 let picks:Vec<_>=(0..100).filter_map(|r|equipped_finisher(kind,m,"",Style::Tachi,r).map(|s|s.code)).collect();
 assert_eq!(picks,[250,250,250]);
 assert!(rig_combo::supports_kicks(Style::Tachi));
 assert_eq!(equipped_finisher(kind,"annoying_villagers_nclr:diamond_laevateinn","",Style::Tachi,10).unwrap().code,255);
 assert!(equipped_finisher(kind,m,"",Style::Tachi,9).is_none());
}

#[test]fn exact_fist_extra_only_in_special_selection(){
 for main in ["","minecraft:air","annoying_villagers_nclr:diamond_claw","annoying_villagers_nclr:blackscratcher"]{
  let found=(0..100).filter_map(|r|equipped_finisher("npc",main,"",Style::Fist,r).map(|s|s.code)).collect::<Vec<_>>();
  assert_eq!(found,[rig_combo::FIST_EXTRA;3]);
 }
 for id in ["annoying_villagers_nclr:obsidian_weapon","annoying_villagers_nclr:shadow_obsidian_weapon","annoying_villagers_nclr:shadow_obsidian_pillar"]{assert_eq!((0..100).filter_map(|r|equipped_finisher("npc",id,"",Style::Fist,r).map(|s|s.code)).collect::<Vec<_>>(),(10..25).map(|r|if r%2==0{rig_combo::OBSIDIAN_EXTRA}else{rig_combo::OBSIDIAN_WALL}).collect::<Vec<_>>());}
 assert!((0..100).all(|r|equipped_finisher("npc","other:diamond_claw","",Style::Fist,r).is_none()));
 assert_eq!(equipped_finisher("npc","annoying_villagers_nclr:great_sword","",Style::Sword,10).unwrap().code,251);
}

#[test]fn obsidian_original_hooks_claim_once_per_attack_and_only_for_true_profile(){
 let spec=rig_combo::by_code(64).unwrap();
 let mut s=State{owner:1,mount:None,target_id:2,target:3,kind:"npc".into(),sig:Signature{main:"annoying_villagers_nclr:obsidian_weapon".into(),off:String::new(),style:Style::Fist},spec,start:0,chain:1,next_index:1,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:0,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:0};
 assert!(s.claim_obsidian(3).is_none());assert!(s.claim_obsidian(4).is_some());assert!(s.claim_obsidian(4).is_none());
 s.start_next(10);assert_eq!(s.spec.code,65);assert!(s.claim_obsidian(4).is_some());
 s.slam_frames=0;s.sig.main="annoying_villagers_nclr:diamond_claw".into();assert!(s.claim_obsidian(4).is_none());
 s.sig.main="annoying_villagers_nclr:obsidian_weapon".into();s.spec=rig_combo::by_code(287).unwrap();
 assert!(s.claim_obsidian(14).is_some());assert!(s.claim_obsidian(14).is_none());
}

#[test]fn obsidian_sword_same_frame_wall_and_slam_are_independently_claimed(){
 let sword="annoying_villagers_nclr:shadow_obsidian_sword";
 let pillar="annoying_villagers_nclr:shadow_obsidian_pillar";
 let spec=rig_combo::by_code(234).unwrap();
 let mut s=State{owner:1,mount:None,target_id:2,target:3,kind:"npc".into(),sig:Signature{main:sword.into(),off:String::new(),style:Style::Obsidian},spec,start:0,chain:1,next_index:1,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:0,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:0};
 for age in [10,17,28]{
  assert_eq!(s.claim_obsidian_slam(age),Some(1.4));
  assert_eq!(s.claim_obsidian(age),Some(super::obsidian_blocks::FistHook::Wall));
  assert!(s.claim_obsidian(age).is_none());assert!(s.claim_obsidian_slam(age).is_none());
 }
 s.start_next(50);assert_eq!((s.slam_frames,s.obsidian_frames),(0,0));
 s.sig.style=Style::DualObsidian;s.sig.off=sword.into();s.sig.main=pillar.into();s.spec=rig_combo::by_code(235).unwrap();
 assert_eq!(s.claim_obsidian(25),Some(super::obsidian_blocks::FistHook::LongCircle));
 assert_eq!(s.claim_obsidian_slam(25),Some(1.));assert!(s.claim_obsidian(25).is_none());
 s.sig.main="other:shadow_obsidian_sword".into();s.slam_frames=0;s.obsidian_frames=0;
 assert!(s.claim_obsidian(25).is_none());assert!(s.claim_obsidian_slam(25).is_none());
}

#[test]fn original_sword_extra_finisher_restores_both_choices_bounded(){
 let s="annoying_villagers_nclr:shadow_obsidian_sword";let p="annoying_villagers_nclr:shadow_obsidian_pillar";
 for (main,off,style,throw) in [(s,"",Style::Obsidian,rig_combo::OBSIDIAN_EXTRA),(s,s,Style::DualObsidian,rig_combo::DUAL_OBSIDIAN_EXTRA),(p,s,Style::DualObsidian,rig_combo::DUAL_OBSIDIAN_EXTRA)]{
  let got=(0..100).filter_map(|r|equipped_finisher("npc",main,off,style,r).map(|x|x.code)).collect::<Vec<_>>();
  let expected=(10..25).map(|r|if r%2==0{throw}else{rig_combo::OBSIDIAN_WALL}).collect::<Vec<_>>();
  assert_eq!(got,expected);
 }
}

#[test]fn original_mounted_contact_and_lifecycle(){
 let spec=rig_combo::by_code(rig_combo::MOUNT_ATTACK).unwrap();
 assert_eq!((spec.duration,spec.windows.len(),spec.windows[0].start,spec.windows[0].end,spec.windows[0].hands),(12,1,2,6,rig_combo::RIGHT));
 assert!(same_mount(Some((7,18)),Some((7,18)),true));
 assert!(!same_mount(Some((7,18)),Some((7,20)),true));
 assert!(!same_mount(Some((7,18)),Some((8,18)),true));
 assert!(!same_mount(Some((7,18)),None,false));
 assert!(!same_mount(None,Some((7,18)),true));
 assert!(same_mount(None,None,false));
 let set:std::collections::HashSet<_>=(0..100).filter_map(evade_code).collect();
 assert_eq!(set,(178..=183).collect());
 let mut s=State{owner:1,mount:Some((7,18)),target_id:2,target:3,kind:"npc".into(),sig:Signature{main:"minecraft:iron_sword".into(),off:String::new(),style:Style::Sword},spec,start:100,chain:0,next_index:1,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:100,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:0};
 assert!(!s.window_open(0,101));assert!(s.window_open(0,102));s.attempted=1;assert!(!s.window_open(0,103));
 assert!(!s.chain_ready(112));assert!(s.finished(112));
}

#[cfg(test)]
#[test]fn glaive_source_ultimates_have_separate_exact_windows_and_hook(){
 let role="annoying_villagers_nclr:glaive_herobrine";
 let main="annoying_villagers_nclr:ender_glaive";
 for (code,duration,start,end,hook) in [(rig_combo::GLAIVE_ULT,49,17,22,23),(rig_combo::GLAIVE_EXTRA_ULT,54,23,26,27)]{
  let spec=rig_combo::by_code(code).unwrap();
  assert_eq!(spec.duration,duration);assert_eq!(spec.windows.len(),1);
  assert_eq!((spec.start(),spec.release(),spec.windows[0].hands),(start,end,rig_combo::RIGHT));
  assert_eq!(rig_combo::damage_multiplier(code),2.);
  assert_eq!(rig_combo::critical_chance(code),0.7);
  assert!(super::rig_legendary::invulnerable(code));
  let mut s=State{owner:1,mount:None,target_id:2,target:3,kind:role.into(),sig:Signature{main:main.into(),off:String::new(),style:Style::Spear},spec,start:100,chain:NORMALS_PER_CHAIN,next_index:0,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:100,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:100};
  assert!(!s.chain_ready(100+u64::from(end)));
  assert!(!s.claim_glaive_slice(hook-1));assert!(s.claim_glaive_slice(hook));assert!(!s.claim_glaive_slice(hook));assert!(!s.claim_glaive_slice(hook+1));
  s.slam_frames=0;s.sig.main="annoying_villagers_nclr:diamond_spear".into();assert!(!s.claim_glaive_slice(hook));
  assert!(!s.finished(100+u64::from(duration)-1));assert!(s.finished(100+u64::from(duration)));
 }
}

#[test]fn sledge_original_ultimates_and_timed_hooks_are_role_scoped(){
 let role="annoying_villagers_nclr:sledgehammer_herobrine";let main="annoying_villagers_nclr:obsidian_sledgehammer";
 for (code,duration,consume) in [(rig_combo::SLEDGE_ULT,45,20),(rig_combo::SLEDGE_EXTRA_ULT,91,30)]{
  let spec=rig_combo::by_code(code).unwrap();assert_eq!(spec.duration,duration);
  assert!(super::rig_legendary::invulnerable(code));assert!(rig_combo::elite_ult_role(code,role,main,Style::Greataxe));
  assert!(!rig_combo::elite_ult_role(code,"annoying_villagers_nclr:glaive_herobrine",main,Style::Greataxe));
  let mut s=State{owner:1,mount:None,target_id:2,target:3,kind:role.into(),sig:Signature{main:main.into(),off:String::new(),style:Style::Greataxe},spec,start:100,chain:NORMALS_PER_CHAIN,next_index:0,attempted:0,visual:0,slam_frames:0,obsidian_frames:0,active:true,last:100,damage:5.,forward:[0.,1.],vertical_origin:None,trail:[None;2],hit_targets:std::array::from_fn(|_|Vec::new()),last_ult:100};
  assert!(!s.claim_sledge_hook(consume-1));assert!(s.claim_sledge_hook(consume));assert!(!s.claim_sledge_hook(consume));
  assert!(!s.chain_ready(100+u64::from(spec.release())));
  if code==rig_combo::SLEDGE_ULT{
   assert_eq!((spec.start(),spec.release(),spec.windows[0].hands),(11,20,rig_combo::RIGHT));
   assert_eq!(rig_combo::damage_multiplier(code),2.5);assert_eq!(rig_combo::critical_chance(code),0.1);
   let h=s.claim_slam(20).unwrap();assert_eq!((h.offset,h.particle_radius,h.count,h.spread,h.fracture_radius),(1.6,0.9,48,0.8,2.5));assert!(s.claim_slam(20).is_none());
  }else{
   assert!(spec.windows.is_empty());assert_eq!(rig_combo::critical_chance(code),0.);
   for (age,inner,radius,count) in [(34,0.,4.,18),(36,4.,8.,24),(38,8.,12.,30),(40,12.,16.,36)]{
    assert_eq!(rig_combo::sledge_wave(code,age),Some((inner,radius,count)));assert!(s.claim_sledge_hook(age));assert!(!s.claim_sledge_hook(age));assert!(rig_combo::sledge_wave(code,age+1).is_none());
   }
  }
  s.obsidian_frames=0;s.sig.main="minecraft:iron_axe".into();assert!(!s.claim_sledge_hook(consume));
 }
}

#[test]fn swordsman_original_ultimates_have_no_native_melee_and_own_snake(){
 let role="annoying_villagers_nclr:swordsman_herobrine";let item="annoying_villagers_nclr:demoniac_voltage_reaver";
 for (code,ticks,guard) in [(rig_combo::SWORDSMAN_ULT,82,false),(rig_combo::SWORDSMAN_EXTRA_ULT,81,true)]{
  let spec=rig_combo::by_code(code).unwrap();assert_eq!(spec.duration,ticks);assert!(spec.windows.is_empty());
  assert_eq!(rig_combo::critical_chance(code),0.);assert_eq!(rig_combo::swordsman_guard(code),Some(guard));
  assert!(super::rig_legendary::invulnerable(code));assert!(rig_combo::elite_ult_role(code,role,item,Style::Sword));
  assert!(!rig_combo::elite_ult_role(code,role,"minecraft:iron_sword",Style::Sword));assert!(!snake_blocks_combo(true,code));
 }
 assert!(snake_blocks_combo(true,69));assert!(!snake_blocks_combo(false,69));assert!(rig_combo::swordsman_range(316,144.));assert!(!rig_combo::swordsman_range(316,144.01));assert!(rig_combo::swordsman_range(317,256.));assert!(!rig_combo::swordsman_range(317,f64::NAN));
}
