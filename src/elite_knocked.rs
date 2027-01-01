//! Source five elite deaths become a 20-health, one-damage-per-hit
//! immobilized vessel. A 1200 loaded-tick countdown summons the bound
//! invulnerable AvWarden; ten source-timed bites consume without reward.
//! No permanent explosions, digging or unrelated player-targeting Warden.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const KNOCKED:&str="annoying_villagers_nclr:elite_herobrine_knocked";
pub const WARDEN:&str="annoying_villagers_nclr:av_warden";
const GUARD:&str="annoying_villagers_nclr:low_shadow_herobrine_clone";
const FROM:&str="av_elite_knocked_from_v1_";
const AGE:&str="av_elite_knocked_age_v1_";
const CALLED:&str="av_elite_knocked_warden_v1_";
const BITE:&str="av_elite_knocked_bites_v1_";
const EATING:&str="av_warden_eating_v1_";
const GUARD_OWNER:&str="av_elite_knocked_guard_v1_";
const GREG:&str="av_elite_knocked_greg_v1_";
const GREG_OWNER:&str="av_greg_invasion_owner_v1_";
const MADE:&str="av_elite_knocked_created_v1";
const PAID:&str="av_elite_knocked_loot_v1";
const HELD:&str="av_elite_knocked_weapon_v1";
const ORIGINAL:&str="av_elite_knocked_original_weapon_v1";
const DELAYED:&str="av_elite_signature_delayed_v1_";
const GUARD_ROLE:&str="av_knocked_guard_role_v1_";
const BURROW:&str="av_warden_burrow_v1_";
const CONSUMED:&str="av_elite_consumed_v1";
const SCULK:&str="av_warden_sculk_v1";
const MAX:usize=8;
const WEAPONS:[&str;5]=["annoying_villagers_nclr:ender_glaive","annoying_villagers_nclr:ender_slayer_scythe","annoying_villagers_nclr:demoniac_voltage_reaver","annoying_villagers_nclr:obsidian_sledgehammer","annoying_villagers_nclr:ender_aegis"];
const ELITES:[&str;5]=["annoying_villagers_nclr:glaive_herobrine","annoying_villagers_nclr:reaper_herobrine","annoying_villagers_nclr:swordsman_herobrine","annoying_villagers_nclr:sledgehammer_herobrine","annoying_villagers_nclr:aegis_herobrine"];
fn role(k:&str)->Option<usize>{ELITES.iter().position(|s|*s==k)}
pub fn controlled(k:&str)->bool{matches!(k,KNOCKED|WARDEN)}
fn has(h:&dyn Host,e:EntityRef,t:&str)->bool{e.tags(h).is_some_and(|s|s.iter().any(|t0|t0==t))}
fn number(h:&dyn Host,e:EntityRef,p:&str)->Option<i64>{e.tags(h)?.iter().filter_map(|t|t.strip_prefix(p)?.parse::<i64>().ok()).max()}
fn update(h:&mut dyn ServerHost,e:EntityRef,p:&str,n:i64)->bool{let Some(tags)=e.tags(h)else{return false};let tag=format!("{p}{n}");if !tags.contains(&tag)&&!e.add_tag(h,&tag){return false}for old in tags.iter().filter(|t|t.starts_with(p)&&**t!=tag){let _=e.remove_tag(h,old);}true}
fn uuid_tag(h:&dyn Host,e:EntityRef,p:&str)->Option<u128>{e.tags(h)?.iter().find_map(|t|{let s=t.strip_prefix(p)?;if s.len()!=32{return None}u128::from_str_radix(s,16).ok().filter(|v|*v!=0)})}
fn bind(h:&mut dyn ServerHost,e:EntityRef,p:&str,u:u128)->bool{e.add_tag(h,&format!("{p}{u:032x}"))}
pub fn protected_by(h:&dyn Host,e:EntityRef,greg:u128)->bool{uuid_tag(h,e,GREG)==Some(greg)}
pub fn guardian(h:&dyn Host,e:EntityRef)->Option<u128>{uuid_tag(h,e,GUARD_OWNER)}
fn site(h:&dyn ServerHost,l:LevelRef,at:[f64;3],large:bool)->Option<[f64;3]>{
 let q=super::reinforcements::safe_column(h,l,at)?;let (w,y)=if large{(0.65,3.1)}else{(0.33,1.95)};
 (l.has_collisions(h,[q[0]-w,q[1],q[2]-w,q[0]+w,q[1]+y,q[2]+w])==Some(false)).then_some(q)
}
fn drop(h:&mut dyn ServerHost,e:EntityRef,id:&str,n:u32){if let Some(mut s)=super::make_stack(h,id){if s.set_count(n).is_ok(){super::combat_loot::wear_stack(h,Some(e),KNOCKED,&mut s);let _=e.spawn_at_location(h,s,0.1);}}}
fn delay_tag(slot:EquipmentSlot)->String{format!("{DELAYED}{}",if slot==EquipmentSlot::MainHand{"main"}else{"off"})}
pub fn delayed_drop(h:&dyn ServerHost,e:&GetEquipmentDropChanceEvent<'_>)->bool{
 let Some(r)=role(e.kind)else{return false};matches!(e.slot,EquipmentSlot::MainHand|EquipmentSlot::OffHand)&&e.stack.item().id(h)==WEAPONS[r]&&h.entity(e.entity).is_some_and(|a|has(h,a,&delay_tag(e.slot)))
}
pub fn seed_guard(h:&mut dyn ServerHost,e:EntityRef){
 if guardian(h,e).is_none(){return}let (Some(l),Some(level))=(h.living(e),e.level(h))else{return};
 for (slot,id,max) in [(EquipmentSlot::Head,"annoying_villagers_nclr:broken_diamond_helmet",363),(EquipmentSlot::Chest,"annoying_villagers_nclr:broken_diamond_chestplate",528),(EquipmentSlot::Legs,"annoying_villagers_nclr:broken_diamond_leggings",495),(EquipmentSlot::Feet,"annoying_villagers_nclr:broken_diamond_boots",429)]{
  let item=if level.with_random(h,|r|r.next_float()<0.3).unwrap_or(false){super::make_stack(h,id).map(|mut s|{let d=max/3+level.with_random(h,|r|r.next_int_bound(max*3/4-max/3).unwrap_or(0)).unwrap_or(0);s.set_damage(d as u32);s})}else{None};let _=l.set_equipment(h,slot,item);
 }
 if number(h,e,GUARD_ROLE)==Some(1){if let Some(s)=super::make_stack(h,"annoying_villagers_nclr:diamond_spear"){let _=l.set_equipment(h,EquipmentSlot::MainHand,Some(s));}if let Some(s)=super::make_stack(h,"annoying_villagers_nclr:obsidian_weapon"){let _=l.set_equipment(h,EquipmentSlot::OffHand,Some(s));}}
}
fn rewards(h:&mut dyn ServerHost,e:EntityRef,r:usize){
 if has(h,e,CONSUMED)||has(h,e,PAID)||!e.add_tag(h,PAID){return}if !e.level(h).is_some_and(|l|matches!(l.game_rule(h,"minecraft:mob_drops"),Ok(Some(GameRuleValue::Bool(true))))){return}
 // Source drops six temporary obsidian variants as loot. The pinned
 // temporary blocks do not yet have corresponding safe inventory items.
 drop(h,e,"minecraft:obsidian",6);drop(h,e,"minecraft:ender_eye",3);drop(h,e,"minecraft:coal",1);
 let pool=["minecraft:sharpness","minecraft:protection","minecraft:power","minecraft:efficiency","minecraft:unbreaking","minecraft:smite","minecraft:looting"];
 for i in 0..2{let Some(mut s)=super::make_stack(h,"minecraft:enchanted_book")else{continue};let (k,v)=e.level(h).and_then(|l|l.with_random(h,|r|(r.next_int_bound(pool.len()as i32).unwrap_or(i)as usize,5+r.next_int_bound(5).unwrap_or(0)))).unwrap_or((0,5));let _=s.apply_components(&Compound::from([("minecraft:stored_enchantments".into(),Tag::compound([(pool[k],Tag::Int(v))]))]));let _=e.spawn_at_location(h,s,0.1);}
 if has(h,e,ORIGINAL){return}
 if r==2{drop(h,e,"annoying_villagers_nclr:demoniac_voltage_reaver_hilt",1);}
 else if has(h,e,HELD){if let Some(l)=h.living(e){if let Some(s)=l.equipment(h,EquipmentSlot::OffHand).filter(|s|s.item().id(h)==WEAPONS[r]){if l.set_equipment(h,EquipmentSlot::OffHand,None).ok()==Some(true){let mut s=s;super::combat_loot::wear_stack(h,Some(e),KNOCKED,&mut s);let _=e.spawn_at_location(h,s,0.1);}}}}else{drop(h,e,WEAPONS[r],1);}
}
#[derive(Clone,Copy)]struct Bite{start:u64,series:usize,offset:usize,clip:Option<u16>}
#[derive(Default)]struct State{bodies:HashMap<u32,u128>,wardens:HashMap<u32,u128>,guards:HashMap<u32,u128>,combos:HashMap<u128,Bite>,queue:VecDeque<u32>}
#[derive(Default)]pub struct EliteKnocked{state:Mutex<State>,spark:Mutex<Option<ParticleKey>>}
// Actual source SpecialAnimationSpecs frame/3 hit windows, flattened
// into action starts/durations. Each window can contribute one bite.
const SERIES:[(&[u16],u16,u32);4]=[(&[10,62],103,20),(&[10,12,63,65,120],156,30),(&[10,56,109],147,50),(&[12,59],100,20)];
fn choose(roll:u32)->usize{match roll%120{0..=19=>0,20..=49=>1,50..=99=>2,_=>3}}
impl EliteKnocked{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut s)=self.spark.lock(){*s=Some(r.particle_key("minecraft:smoke"));}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if controlled(e.kind)||e.kind==GUARD{if let Ok(mut s)=self.state.lock(){if s.queue.len()<128{s.queue.push_back(e.entity);}}}}
 fn observe(&self,h:&mut dyn ServerHost,e:EntityRef){
  let (Some(k),Some(u))=(super::kind_of(h,e),e.uuid(h))else{return};
  if controlled(&k){
   if let Some(m)=h.mob(e){let _=m.set_no_ai(h,true);let _=m.set_target(h,None);let _=m.set_persistence_required(h);let _=m.set_can_pick_up_loot(h,false);}
   if let Ok(mut s)=self.state.lock(){let list=if k==KNOCKED{&mut s.bodies}else{&mut s.wardens};if list.len()<MAX||list.contains_key(&e.id()){list.insert(e.id(),u);}}
  }else if guardian(h,e).is_some(){if let Ok(mut s)=self.state.lock(){if s.guards.len()<MAX*4{s.guards.insert(e.id(),u);}}}
 }
 pub fn protect_guard(&self,h:&mut dyn ServerHost,e:EntityRef)->bool{
  let Some(u)=guardian(h,e)else{return false};if super::null_weapons::retired(h,u){let _=e.discard(h);return true}
  let Some(owner)=h.entity_by_uuid(EntityUuid(u)).filter(|e|e.is_alive(h)==Some(true))else{return false};let (Some(p),Some(q),Some(m))=(e.position(h),owner.position(h),h.mob(e))else{return false};if e.level(h)==owner.level(h)&&super::dist2(p,q)>100.{let _=m.move_to(h,q,1.45);true}else{false}
 }
 pub fn defend(&self,e:&LivingIncomingDamageEvent<'_>)->Flow{
  if matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world"){return Flow::Continue}
  if e.kind==WARDEN||e.kind==KNOCKED&&e.source.damage_type=="minecraft:in_wall"{Flow::Cancel}else{Flow::Continue}
 }
 pub fn pre(&self,e:&mut LivingDamagePreEvent<'_>){if e.kind==KNOCKED&&!matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world")&&e.container.new_damage()>0.{e.container.set_new_damage(1.);}}
 pub fn death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
  let Some(e)=h.entity(event.entity)else{return};
  if event.kind==KNOCKED{if let Some(r)=number(h,e,FROM).filter(|x|(0..5).contains(x)){rewards(h,e,r as usize);}self.retire(h,e);return}
  let Some(r)=role(event.kind)else{return};if event.cancelled||matches!(event.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world")||has(h,e,MADE){return}
  if !self.state.lock().is_ok_and(|s|s.bodies.len()<MAX){return}
  let (Some(l),Some(at),Some(old))=(e.level(h),e.position(h),h.living(e))else{return};if !l.is_loaded(h,at.map(|v|v.floor()as i32))||!e.add_tag(h,MADE){return}
  let Some(body)=l.spawn_mob(h,KNOCKED,at,SpawnReason::Conversion)else{return};
  if !update(h,body,FROM,r as i64)||!update(h,body,AGE,0){let _=body.discard(h);return}let Some(u)=body.uuid(h)else{let _=body.discard(h);return};
  self.observe(h,body);let _=body.set_custom_name(h,Some(Text::literal("鍊掑湴绮捐嫳 HIM")));let _=body.set_custom_name_visible(h,true);
  if let Some(g)=uuid_tag(h,e,GREG_OWNER){let _=bind(h,body,GREG,g);super::invasion::replace_member(h,e,body);}
  // Delay the unique signature weapon instead of granting it immediately.
  // For the voltage reaver, the exact source instead releases three
  // fragments and a blade now, then its hilt when the body is defeated.
  if r==2{
   let mut released=true;for slot in [EquipmentSlot::MainHand,EquipmentSlot::OffHand]{if old.equipment(h,slot).is_some_and(|s|s.item().id(h)==WEAPONS[r]){released=old.set_equipment(h,slot,None).ok()==Some(true);if released{let _=e.add_tag(h,&delay_tag(slot));}break}}
   if released{if l.game_rule(h,"minecraft:mob_drops")==Ok(Some(GameRuleValue::Bool(true))){drop(h,body,"annoying_villagers_nclr:demoniac_voltage_reaver_fragment",3);drop(h,body,"annoying_villagers_nclr:demoniac_voltage_reaver_blade",1);}}
   else{let _=body.add_tag(h,ORIGINAL);}
  }else if let Some(n)=h.living(body){
   for slot in [EquipmentSlot::MainHand,EquipmentSlot::OffHand]{if let Some(s)=old.equipment(h,slot).filter(|s|s.item().id(h)==WEAPONS[r]){
     if n.set_equipment(h,EquipmentSlot::OffHand,Some(s)).ok()==Some(true){
      if old.set_equipment(h,slot,None).ok()==Some(true){if body.add_tag(h,HELD){let _=e.add_tag(h,&delay_tag(slot));}else if let Some(original)=n.equipment(h,EquipmentSlot::OffHand){if n.set_equipment(h,EquipmentSlot::OffHand,None).ok()==Some(true){let _=old.set_equipment(h,slot,Some(original));let _=body.add_tag(h,ORIGINAL);}}}
      else{let _=n.set_equipment(h,EquipmentSlot::OffHand,None);let _=body.add_tag(h,ORIGINAL);}
     }else{let _=body.add_tag(h,ORIGINAL);}break
   }}
  }
  // Three owner-bound low shadow guards at the source's front formation.
  let yaw=e.rotation(h).map(|a|f64::from(a[0]).to_radians()).unwrap_or(0.);let (sn,cs)=yaw.sin_cos();
  for (index,side) in [-1.2,0.,1.2].into_iter().enumerate(){let q=[at[0]-sn*2.+cs*side,at[1],at[2]+cs*2.+sn*side];if let Some(p)=site(h,l,q,false){if let Some(guard)=l.spawn_mob(h,GUARD,p,SpawnReason::MobSummoned){if bind(h,guard,GUARD_OWNER,u){let _=update(h,guard,GUARD_ROLE,index as i64);self.observe(h,guard);}else{let _=guard.discard(h);}}}}
 }
 fn retire(&self,h:&mut dyn ServerHost,e:EntityRef){if let Some(u)=e.known_uuid(h){let _=super::null_weapons::retire(h,u);super::invasion::mark_dead(h,u);}}
 fn infect(&self,h:&mut dyn ServerHost,w:EntityRef){
  if has(h,w,SCULK)||!w.add_tag(h,SCULK){return}let (Some(l),Some(p))=(w.level(h),w.position(h))else{return};
  if !matches!(l.game_rule(h,"minecraft:mob_griefing"),Ok(Some(GameRuleValue::Bool(true)))){return}
  let (Some(s),Some(c))=(h.block_key("minecraft:sculk"),h.block_key("minecraft:sculk_catalyst"))else{return};let Ok(s)=BlockState::of(&h.block_states(),s,&[])else{return};let Ok(c)=BlockState::of(&h.block_states(),c,&[])else{return};
  let at=p.map(|x|x.floor()as i32);let mut count=0;for i in 0..32{let (dx,dz,roll)=l.with_random(h,|r|(r.next_int_bound(11).unwrap_or(0)-5,r.next_int_bound(11).unwrap_or(0)-5,r.next_float())).unwrap_or((i%5-2,i/5-2,0.5));let q=[at[0]+dx,at[1]-1,at[2]+dz];
   if count>=16{break}if !l.is_loaded(h,q)||!l.fluid_state(h,q).is_some_and(|f|f.is_empty())||!l.block(h,q).is_some_and(|b|matches!(b.id(h).as_str(),"minecraft:stone"|"minecraft:deepslate"|"minecraft:dirt"|"minecraft:grass_block"|"minecraft:tuff")){continue}
   if l.set_block(h,q,if roll<0.2{c}else{s},BlockUpdateFlags::NEIGHBORS|BlockUpdateFlags::CLIENTS).ok()==Some(true){count+=1;}
  }
 }
 fn call_warden(&self,h:&mut dyn ServerHost,e:EntityRef,u:u128)->bool{
  if uuid_tag(h,e,CALLED).is_some()||!self.state.lock().is_ok_and(|s|s.wardens.len()<MAX){return false}
  let (Some(l),Some(p))=(e.level(h),e.position(h))else{return false};let yaw=e.rotation(h).map(|a|f64::from(a[0]).to_radians()).unwrap_or(0.);let (sn,cs)=yaw.sin_cos();
  for radius in [1.8,2.5,3.3]{for sign in [1.,-1.]{let q=[p[0]+sn*radius*sign,p[1],p[2]-cs*radius*sign];let Some(at)=site(h,l,q,true)else{continue};let Some(w)=l.spawn_mob(h,WARDEN,at,SpawnReason::MobSummoned)else{continue};let Some(wu)=w.uuid(h)else{let _=w.discard(h);continue};
   if !bind(h,w,EATING,u)||!bind(h,e,CALLED,wu){let _=w.discard(h);continue}self.observe(h,w);self.infect(h,w);let _=w.play_sound(h,"minecraft:entity.warden.emerge",1.,1.);return true
  }}false
 }
 fn chase_pose(h:&mut dyn ServerHost,w:EntityRef,game:i64,moving:bool){
  let current=super::poses::server_pose(h,w);
  if moving{
   // A short authoritative lease is renewed only while the bound target
   // is valid and the actual native chase movement succeeds.
   if !current.is_some_and(|(a,start)|a==super::rig_warden::CHASE_ACTION&&game.saturating_sub(start)<40){
    super::poses::send(h,w,super::rig_warden::CHASE_ACTION);
   }
  }else if current.is_some_and(|(a,_)|a==super::rig_warden::CHASE_ACTION){
   super::poses::send(h,w,super::poses::CLEAR);
  }
 }
 fn burrow(&self,h:&mut dyn ServerHost,w:EntityRef,game:i64){if number(h,w,BURROW).is_none(){if update(h,w,BURROW,game+101){if let Some(m)=h.mob(w){let _=m.stop(h);let _=m.set_no_ai(h,true);}let _=w.set_velocity(h,[0.;3]);super::poses::send(h,w,super::poses::WARDEN_BURROW);let _=w.play_sound(h,"minecraft:entity.warden.dig",1.,1.);}}}
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64){
  let q=self.state.lock().map(|mut s|{let n=s.queue.len().min(12);s.queue.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();for i in q{if let Some(e)=h.entity(i){self.observe(h,e);}}
  if now%2!=0{return}
  let (bodies,wardens,guards)=self.state.lock().map(|s|(s.bodies.clone(),s.wardens.clone(),s.guards.clone())).unwrap_or_default();let (mut bdead,mut wdead,mut gdead)=(Vec::new(),Vec::new(),Vec::new());
  for (id,u) in bodies{let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(u)&&e.is_alive(h)==Some(true))else{bdead.push(id);continue};
   if has(h,e,CONSUMED){self.retire(h,e);let _=e.discard(h);bdead.push(id);continue}// Original held pose is rendered from the actual knocked body kind; do not overwrite a bite pose.
   if now%10==0&&uuid_tag(h,e,CALLED).is_none(){let age=number(h,e,AGE).unwrap_or(0);if age<1200{let _=update(h,e,AGE,(age+10).min(1200));}else{let _=self.call_warden(h,e,u);}}
  }
  for (id,u) in wardens{let Some(w)=h.entity(id).filter(|e|e.known_uuid(h)==Some(u)&&e.is_alive(h)==Some(true))else{wdead.push(id);continue};let (Some(l),Some(p))=(w.level(h),w.position(h))else{continue};let Some(game)=l.game_time(h)else{continue};let _=w.clear_fire(h);
   if let Some(end)=number(h,w,BURROW){if end<=game{let _=w.discard(h);wdead.push(id);}continue}
   let Some(owner)=uuid_tag(h,w,EATING)else{self.burrow(h,w,game);continue};
   if super::null_weapons::retired(h,owner){self.burrow(h,w,game);continue}
   let Some(e)=h.entity_by_uuid(EntityUuid(owner)).filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(KNOCKED))else{Self::chase_pose(h,w,game,false);continue};
   if e.level(h)!=Some(l){Self::chase_pose(h,w,game,false);continue}let Some(q)=e.position(h)else{Self::chase_pose(h,w,game,false);continue};let dx=q[0]-p[0];let dz=q[2]-p[2];let d=dx.hypot(dz);let _=w.set_rotation(h,(-dx.atan2(dz)).to_degrees()as f32,0.);
   if super::dist2(p,q)>12.25{let clear=self.state.lock().ok().and_then(|mut s|s.combos.get_mut(&u).and_then(|a|a.clip.take())).is_some();if clear{super::poses::send(h,w,super::poses::CLEAR);}let moving=d<=24.&&w.set_velocity(h,[dx/d.max(0.1)*0.22,0.,dz/d.max(0.1)*0.22])&&d>0.001;Self::chase_pose(h,w,game,moving);continue}
   Self::chase_pose(h,w,game,false);let _=w.set_velocity(h,[0.;3]);let action=self.state.lock().ok().and_then(|s|s.combos.get(&u).copied()).unwrap_or_else(||Bite{start:now,series:choose(l.with_random(h,|r|r.next_int_bound(120).unwrap_or(0)as u32).unwrap_or(0)),offset:0,clip:None});
   let mut action=action;let (times,duration,_)=SERIES[action.series];let elapsed=now.saturating_sub(action.start);if elapsed>=u64::from(duration)+10{action=Bite{start:now,series:choose(l.with_random(h,|r|r.next_int_bound(120).unwrap_or(0)as u32).unwrap_or(0)),offset:0,clip:None};}
   else if action.offset<times.len()&&elapsed>=u64::from(times[action.offset]){
    let count=number(h,e,BITE).unwrap_or(0).min(10)+1;if update(h,e,BITE,count){action.offset+=1;if let Some(pose)=super::poses::elite_bite_pose(count){super::poses::send(h,e,pose);}let _=w.play_sound(h,"minecraft:entity.generic.eat",1.,1.);if let Some(k)=self.spark.lock().ok().and_then(|k|*k){let _=l.send_particles(h,&ParticleOptions::simple(k),None,[q[0],q[1]+1.,q[2]],[0.4;3],0.07,10);}if count>=10&&(has(h,e,CONSUMED)||e.add_tag(h,CONSUMED)){self.retire(h,e);let _=e.discard(h);self.burrow(h,w,game);}}
   }
   // The original actor clips share the existing bite-series clock.
   // Do not replay bite swing on every contact; use the current source clip.
   if number(h,w,BURROW).is_none(){
    let frame=super::rig_warden::series_frame(action.series,now.saturating_sub(action.start));
    match frame {
     Some((code,elapsed)) if action.clip!=Some(code)=>{super::poses::send_warden_frame(h,w,code,elapsed);action.clip=Some(code);}
     None if action.clip.take().is_some()=>{super::poses::send(h,w,super::poses::CLEAR);}
     _=>{}
    }
   }
   if let Ok(mut s)=self.state.lock(){s.combos.insert(u,action);}
  }
  if now%10==0{for (id,u) in guards{let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(u))else{gdead.push(id);continue};if let Some(owner)=guardian(h,e){if super::null_weapons::retired(h,owner){let _=e.discard(h);gdead.push(id);}}}}
  if let Ok(mut s)=self.state.lock(){for i in bdead{s.bodies.remove(&i);}for i in wdead{if let Some(u)=s.wardens.remove(&i){s.combos.remove(&u);}}for i in gdead{s.guards.remove(&i);}}
 }
}
#[cfg(test)]mod tests{use super::*;#[test]fn source_warden_series_and_reward_roles(){assert_eq!(SERIES[1].0.len(),5);assert_eq!(choose(49),1);assert_eq!(choose(50),2);assert_eq!(choose(119),3);assert_eq!(role("annoying_villagers_nclr:swordsman_herobrine"),Some(2));assert!(controlled(WARDEN));}}
