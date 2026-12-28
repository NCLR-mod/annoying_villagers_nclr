//! Ender Aegis native blocked-damage charge and real disposable projectiles.
//! Custom arrows are not an admitted entity template; use registered zero
//! damage snowballs and attributed impacts with explicit pierce bookkeeping.
use mod_api::*;
use std::{collections::{HashMap,HashSet,VecDeque},sync::{Arc,Mutex}};
const SHIELD:&str="annoying_villagers_nclr:ender_aegis";
pub const BOLT:&str="annoying_villagers_nclr:ender_aegis_projectile";
const TOKEN:&str="av_ender_aegis_identity_v1";
const CHARGE:&str="EnderAegisCharge";
const UNTIL:&str="SecondFormUntil";
const MAX:usize=48;
#[derive(Clone,Copy,Default,Debug,PartialEq)]struct Charge{token:u128,value:f32,until:i64}
fn data(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(v))=>v.clone(),_=>Compound::new()}}
fn read(d:&Compound)->Charge{
 let token=match d.get(&TOKEN.into()){Some(Tag::String(s))=>u128::from_str_radix(&s.to_string_lossy(),16).unwrap_or(0),_=>0};
 let value=match d.get(&CHARGE.into()){Some(Tag::Float(v))=>f32::from_bits(*v),Some(Tag::Int(v))=>*v as f32,_=>0.};
 Charge{token,value:if value.is_finite(){value.clamp(0.,100.)}else{0.},until:match d.get(&UNTIL.into()){Some(Tag::Long(v))=>(*v).max(0),_=>0}}
}
fn write(s:&mut ItemStack,c:Charge)->bool{let mut d=data(s);d.insert(TOKEN.into(),Tag::String(format!("{:032x}",c.token).as_str().into()));d.insert(CHARGE.into(),Tag::Float(c.value.to_bits()));if c.until>0{d.insert(UNTIL.into(),Tag::Long(c.until));}else{d.remove(&UNTIL.into());}s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(d))])).is_ok()}
fn add(mut c:Charge,damage:f32,now:i64)->Charge{if c.until>0&&c.until<=now{c.value=0.;c.until=0}if c.until==0&&damage.is_finite()&&damage>0.{c.value=(c.value+damage).min(100.);if c.value>=100.{c.until=now+1200;}}c}
fn equip(hand:Hand)->EquipmentSlot{if hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand}}
fn slot(h:&dyn Host,p:PlayerRef,hand:Hand)->Option<u32>{if hand==Hand::Off{Some(40)}else{p.selected_slot(h).map(|v|v as u32)}}
#[derive(Clone,Copy)]struct Guard{player:u128,slot:u32,token:u128}
#[derive(Clone,Copy)]struct Hit{guard:Guard,damage:f32}
#[derive(Clone)]struct Flight{uuid:u128,owner:u128,level:LevelRef,start:u64,base:f32,knock:f64,left:u8,hits:HashSet<u32>}
#[derive(Default)]struct State{now:u64,guards:HashMap<u32,Guard>,hits:Vec<Hit>,shots:HashMap<u32,Flight>,hands:HashMap<u128,Hand>,cleanup:VecDeque<u32>}
#[derive(Clone,Default)]pub struct EnderAegis{state:Arc<Mutex<State>>,particle:Arc<Mutex<Option<ParticleKey>>>}
fn floor_slam(h:&mut dyn ServerHost,l:LevelRef,at:[f64;3],o:EntityRef,key:Option<ParticleKey>){
 let Some(hit)=l.clip(h,[at[0],at[1]+1.,at[2]],[at[0],at[1]-4.,at[2]],ClipBlock::Collider,ClipFluid::None).filter(|x|!x.miss)else{return};
 let center=[at[0],hit.location[1],at[2]];let r=3.5;
 if let Some(k)=key{let pts=(0..18).map(|i|{let a=(i as f64)*std::f64::consts::TAU/18.;[center[0]+r*a.cos(),center[1]+0.05,center[2]+r*a.sin()]}).collect::<Vec<_>>();let _=l.send_particles_at(h,&ParticleOptions::simple(k),None,&pts,[0.1;3],0.04,1);}
 if let Some(es)=l.entities_in(h,center.map(|x|x-r),[center[0]+r,center[1]+r+1.5,center[2]+r]){for t in es.into_iter().take(16){if t.id()==o.id()||!super::skills::safe_target(h,t)||super::friends(h,o,t){continue}let Some(p)=t.position(h)else{continue};let dist=super::dist2(p,center).sqrt();if dist>r+0.3{continue}let damage=(r*2.*(1.-(dist-r*0.5)/r).clamp(0.,1.))as f32;if t.hurt(h,"minecraft:indirect_magic",damage,Some(o),Some(o))==Some(true){let dx=p[0]-center[0];let dz=p[2]-center[2];let n=dx.hypot(dz).max(0.001);let _=t.push(h,[dx*0.65/n,0.32,dz*0.65/n]);}}}
}
impl EnderAegis{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn register(&self,r:&mut dyn Registrar){let shield=r.item_key(SHIELD);r.item_part(shield,ShieldTooltip);let bolt=r.item_key(BOLT);r.item_part(bolt,BoltUse(self.clone()));if let Ok(mut k)=self.particle.lock(){*k=Some(r.particle_key("minecraft:portal"));}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.loaded_from_disk&&e.kind==BOLT{if let Ok(mut s)=self.state.lock(){if s.cleanup.len()<64{s.cleanup.push_back(e.entity)}}}}
 pub fn start(&self,side:HostSide,e:&LivingEntityUseItemStartEvent<'_>){
  let HostSide::Server(h)=side else{return};if e.entity.is_some()||e.cancelled{return}let id=e.stack.item().id(h);if !matches!(id.as_str(),SHIELD|BOLT){return}let Some(p)=h.players().acting_player()else{return};
  if let Ok(mut s)=self.state.lock(){if id==BOLT{s.hands.insert(p.uuid(),e.hand);}else if let Some(n)=slot(h,p,e.hand){let c=read(&data(e.stack));if c.token!=0{s.guards.insert(p.entity().id(),Guard{player:p.uuid(),slot:n,token:c.token});}}}
 }
 pub fn stop(&self,side:HostSide,e:&LivingEntityUseItemStopEvent<'_>){let HostSide::Server(h)=side else{return};if e.entity.is_some(){return}let Some(p)=h.players().acting_player()else{return};let id=e.stack.item().id(h);if let Ok(mut s)=self.state.lock(){if id==BOLT{s.hands.insert(p.uuid(),e.hand);}else if id==SHIELD{s.guards.remove(&p.entity().id());}}}
 pub fn blocked(&self,e:&LivingShieldBlockEvent<'_>){if e.kind!="minecraft:player"||!e.block.blocked||!e.block.blocked_damage.is_finite()||e.block.blocked_damage<=0.{return}if let Ok(mut s)=self.state.lock(){if s.hits.len()<64{if let Some(g)=s.guards.get(&(e.entity as u32)).copied(){s.hits.push(Hit{guard:g,damage:e.block.blocked_damage});}}}}
 pub fn hears(&self)->bool{self.state.lock().is_ok_and(|s|!s.shots.is_empty()||!s.cleanup.is_empty())}
 fn launch(&self,h:&mut dyn ServerHost,o:EntityRef,cross:bool)->bool{
  let (Some(l),Some(level),Some(owner),Some(eye),Some(mut dir),Some(stack),Ok(ty))=(h.living(o),o.level(h),o.uuid(h),o.eye_position(h),o.view_vector(h),super::make_stack(h,BOLT),Identifier::parse(BOLT))else{return false};
  let speed=if cross{1.2}else{2.};if cross{dir[1]=0.;let n=dir[0].hypot(dir[2]);if n<0.001{let yaw=o.rotation(h).unwrap_or([0.,0.])[0];dir=[-(f64::from(yaw).to_radians()).sin(),0.,f64::from(yaw).to_radians().cos()];}else{dir=dir.map(|v|v/n);}}
  let right=[-dir[2],0.,dir[0]];let offsets=[[0.;3],[0.,1.,0.],[0.,-1.,0.],right,right.map(|v|-v)];let count=if cross{5}else{1};if !self.state.lock().is_ok_and(|s|s.shots.len()+count<=MAX){return false}
  let mut made=0;
  for off in offsets.into_iter().take(count){let at=std::array::from_fn(|i|eye[i]+off[i]*0.15);let d=std::array::from_fn::<_,3,_>(|i|dir[i]+off[i]*0.05);let n=d.iter().map(|v|v*v).sum::<f64>().sqrt();if n<0.01||!level.is_loaded(h,at.map(|v|v.floor()as i32)){continue}
   let Some(p)=h.spawn_projectile_from_rotation(l,&ty,&stack,0.,speed as f32,0.).map(|p|p.entity())else{continue};let Some(uuid)=p.uuid(h)else{let _=p.discard(h);continue};
   if !p.teleport_to(h,at,None)||!p.set_velocity(h,d.map(|v|v*speed/n)){let _=p.discard(h);continue}let _=p.set_silent(h,true);
   if let Ok(mut s)=self.state.lock(){let start=s.now;s.shots.insert(p.id(),Flight{uuid,owner,level,start,base:if cross{15.}else{18.},knock:if cross{5.}else{7.},left:if cross{6}else{1},hits:HashSet::new()});made+=1;}else{let _=p.discard(h);}
  }
  if made>0{let _=o.play_sound(h,"minecraft:entity.arrow.shoot",1.,0.9);}made>0
 }
 pub fn impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>,stuns:&super::rig_stun::Stuns)->Flow{
  if e.kind!=BOLT{return Flow::Continue}let mut f=match self.state.lock().ok().and_then(|mut s|s.shots.remove(&e.projectile)){Some(x)=>x,None=>{if let Some(p)=h.entity(e.projectile){let _=p.discard(h);}return Flow::Cancel}};
  let Some(p)=h.entity(e.projectile).filter(|v|v.known_uuid(h)==Some(f.uuid))else{return Flow::Cancel};
  let Some(o)=h.entity_by_uuid(EntityUuid(f.owner)).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==Some(f.level))else{let _=p.discard(h);return Flow::Cancel};
  let Some(t)=e.entity.and_then(|id|h.entity(id))else{let _=p.discard(h);return Flow::Cancel};
  let v=p.velocity(h).unwrap_or([0.;3]);let len=v.iter().map(|x|x*x).sum::<f64>().sqrt().max(0.001);
  if t.id()!=o.id()&&!super::friends(h,o,t)&&super::skills::safe_target(h,t)&&f.hits.insert(t.id()){
   let damage=(len as f32*f.base).ceil().clamp(1.,40.);
   if t.hurt(h,"minecraft:arrow",damage,Some(p),Some(o))==Some(true){
    if super::kind_of(h,t).as_deref()==Some("minecraft:player"){for (name,amp) in [("minecraft:nausea",0),("minecraft:slowness",2),("minecraft:weakness",0)]{super::story::effect(h,t,name,40,amp)}}else{stuns.knockdown(h,t,true);}
    let resist=h.living(t).and_then(|l|l.attribute_value(h,"minecraft:knockback_resistance")).unwrap_or(0.).clamp(0.,1.);let flat=v[0].hypot(v[2]).max(0.001);let s=f.knock*0.6*(1.-resist);let _=t.push(h,[v[0]/flat*s,0.1,v[2]/flat*s]);
   }f.left=f.left.saturating_sub(1);
  }
  if f.left==0||len<0.02{let _=p.discard(h);return Flow::Cancel}
  let at=std::array::from_fn(|i|e.at[i]+v[i]/len*0.65);if !f.level.is_loaded(h,at.map(|x|x.floor()as i32))||!p.teleport_to(h,at,None){let _=p.discard(h);return Flow::Cancel}
  if let Ok(mut s)=self.state.lock(){s.shots.insert(e.projectile,f);}Flow::Cancel
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  let (hits,shots,cleanup)=if let Ok(mut s)=self.state.lock(){s.now=tick;let n=s.cleanup.len().min(16);(std::mem::take(&mut s.hits),s.shots.clone(),s.cleanup.drain(..n).collect::<Vec<_>>())}else{return};
  for id in cleanup{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(BOLT)){let _=e.discard(h);}}
  let mut guards=HashMap::new();
  for p in h.players().server_players().into_iter().take(24){
   let o=p.entity();let Some(l)=h.living(o)else{continue};let Some(level)=p.level(h)else{continue};let now=level.game_time(h).unwrap_or(0);
   let inventory=if tick%10==0||hits.iter().any(|v|v.guard.player==p.uuid()){
      p.inventory_slots(h).unwrap_or_default()
    }else{[Hand::Main,Hand::Off].into_iter().filter_map(|hand|Some((slot(h,p,hand)?,l.equipment(h,equip(hand))?))).collect()};
   for (n,mut stack) in inventory{if stack.item().id(h)!=SHIELD{continue}
    let mut c=read(&data(&stack));let old=c;
    let held=[Hand::Main,Hand::Off].into_iter().find(|hand|slot(h,p,*hand)==Some(n)&&super::skills::stack_is(h,o,equip(*hand),SHIELD));
    if c.token==0&&held.is_some(){let seed=level.with_random(h,|r|r.next_int_bound(i32::MAX).unwrap_or(1)as u128).unwrap_or(1);c.token=(p.uuid()^(u128::from(tick)<<32)^seed^u128::from(n)).max(1);}
    c=add(c,0.,now);let token=c.token;let mut shoot=0;for hit in hits.iter().filter(|v|v.guard.player==p.uuid()&&v.guard.slot==n&&v.guard.token==token&&token!=0){if c.until>now{shoot+=1}else{let before=c.until;c=add(c,hit.damage,now);if before==0&&c.until>0{let _=p.set_item_cooldown(h,SHIELD,1200);let _=o.play_sound(h,"minecraft:block.beacon.activate",0.9,1.);}}}
    if c!=old&&(!write(&mut stack,c)||p.update_inventory_slot(h,n,stack).is_err()){continue}
    if held.is_some_and(|hand|l.used_item_hand(h)==Some(hand))&&c.token!=0{guards.insert(o.id(),Guard{player:p.uuid(),slot:n,token:c.token});}
    if shoot>0&&held.is_some(){for _ in 0..shoot.min(2){let _=self.launch(h,o,true);}}
   }
  }
  if let Ok(mut s)=self.state.lock(){s.guards=guards;}
  let key=self.particle.lock().ok().and_then(|k|*k);let mut pulses=4;
  for (id,f) in shots{
   let p=h.entity(id).filter(|p|p.known_uuid(h)==Some(f.uuid)&&p.level(h)==Some(f.level));
   let o=h.entity_by_uuid(EntityUuid(f.owner)).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==Some(f.level));
   let age=tick.saturating_sub(f.start);if p.is_none()||o.is_none()||age>=100{if let Some(p)=p{let _=p.discard(h);}if let Ok(mut s)=self.state.lock(){s.shots.remove(&id);}continue}
   if let (Some(p),Some(o))=(p,o){if let Some(at)=p.position(h){if age%4==0{if let Some(k)=key{let _=f.level.send_particles(h,&ParticleOptions::simple(k),None,at,[0.15;3],0.05,4);}}
    if pulses>0&&(age==1||(age+u64::from(id))%20==0){pulses-=1;floor_slam(h,f.level,at,o,key);}
   }}
  }
 }
}
struct BoltUse(EnderAegis);
#[mod_api::horizon_part]
impl ItemPart for BoltUse{
 fn use_duration(&self,_:&dyn Host,e:&mut UseDurationEvent<'_>){e.duration=72000;}
 fn use_animation(&self,_:&dyn ClientHost,e:&mut UseAnimationEvent<'_>){*e.animation=UseAnimation::Trident;}
 fn release_using(&self,side:HostSide,e:&mut ReleaseUsingEvent<'_>){
  let HostSide::Server(h)=side else{return};if e.used||e.entity.is_some(){return}let Some(p)=h.players().acting_player()else{return};let o=p.entity();if p.game_mode(h)==Some(GameMode::Spectator)||o.is_alive(h)!=Some(true){return}
  let Some(l)=h.living(o)else{return};let hand=self.0.state.lock().ok().and_then(|mut s|s.hands.remove(&p.uuid())).or_else(||l.used_item_hand(h)).unwrap_or(Hand::Main);let Some(n)=slot(h,p,hand)else{return};let Some(mut stack)=l.equipment(h,equip(hand)).filter(|s|s.item().id(h)==BOLT)else{return};
  // Charge the real held item before spawning; no free projectiles on refusal.
  if !self.0.state.lock().is_ok_and(|s|s.shots.len()<MAX){return}
  let previous=stack.clone();if p.game_mode(h)!=Some(GameMode::Creative){let d=stack.damage()+1;let ok=if d>=100{p.set_inventory_slot(h,n,None).is_ok()}else{stack.set_damage(d);p.update_inventory_slot(h,n,stack).is_ok()};if !ok{return}}
  if self.0.launch(h,o,false){e.used=true}else if p.game_mode(h)!=Some(GameMode::Creative){let _=p.set_inventory_slot(h,n,Some(previous));}
 }
}
struct ShieldTooltip;
#[mod_api::horizon_part]
impl ItemPart for ShieldTooltip{
 fn tooltip(&self,_:&dyn ClientHost,e:&mut TooltipEvent<'_>){let c=read(&data(e.stack));e.lines.push((Text::literal(format!("末影盾充能 {:.0}/100",c.value)),0x9bc4ffff));if c.until>0{e.lines.push((Text::literal("第二形态：格挡时释放五道冲击波"),0xbbaaffff));}}
}
#[test]fn source_aegis_charge(){let c=Charge{token:3,value:95.5,until:0};let v=add(c,5.,50);assert_eq!(v.value,100.);assert_eq!(v.until,1250);assert_eq!(add(v,10.,100).until,1250);assert_eq!(add(v,0.,1250).value,0.);}
