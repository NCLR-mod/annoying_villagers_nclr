//! Source Diamond Claw, Blaster, Attractor and hook-sword abilities.
//! Attraction animates actual native item entities (single authoritative
//! stacks) rather than copying weapon-display items into another inventory.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const CLAW:&str="annoying_villagers_nclr:diamond_claw";
const ATTR:&str="annoying_villagers_nclr:diamond_attractor_sword";
const BLAST:&str="annoying_villagers_nclr:diamond_blaster_sword";
const MARK:&str="av_attracted_weapon_v1";
const MAX:usize=16;
fn hook(k:&str)->bool{matches!(k,"annoying_villagers_nclr:hooked_diamond_sword"|"annoying_villagers_nclr:hooked_iron_sword"|"annoying_villagers_nclr:hooked_golden_sword"|"annoying_villagers_nclr:flanker_hooked_sword")}
fn blacklist(k:&str)->bool{
 if k.starts_with("minecraft:wooden_")||k.starts_with("minecraft:stone_"){return true}
 matches!(k.strip_prefix("annoying_villagers_nclr:"),Some("legendary_sword"|"demoniac_voltage_reaver"|"shadow_obsidian_weapon"|"obsidian_weapon"|"bedrock_weapon"|"crafting_table"|"wooden_door"|"ladder"|"trapdoor"|"null_weapon"|"shadow_obsidian_pillar"|"ender_glaive"|"ender_slayer_scythe"|"obsidian_sledgehammer"|"shadow_obsidian_sword"|"warden_axe"|"blue_demon_trident"|"darkness_sword"|"red_steel_axe"|"holy_llama_hammer"|"woopie_the_sword"|"jessica_the_dark_shield"))
}
fn disarmable(k:&str)->bool{matches!(k,"minecraft:zombie"|"minecraft:skeleton"|"annoying_villagers_nclr:low_herobrine_clone"|"annoying_villagers_nclr:low_shadow_herobrine_clone")||super::villager_society::soldier(k)||super::tiers::tier(k).is_some()}
fn pullable(h:&dyn Host,s:&ItemStack)->bool{let k=s.item().id(h);if blacklist(&k){return false}let r=ItemResource::of(s);k=="minecraft:trident"||ComponentId::new("minecraft:tool").is_some_and(|id|r.value(h,&id).is_some())}
fn damage(h:&dyn Host,stack:&ItemStack)->(f32,i32){
 let r=ItemResource::of(stack);let mut n=1.;
 let attrs=ComponentId::new("minecraft:attribute_modifiers").and_then(|id|r.value(h,&id));let list=match attrs{Some(Tag::List(v))=>Some(v),Some(Tag::Compound(c))=>match c.get(&"modifiers".into()){Some(Tag::List(v))=>Some(v.clone()),_=>None},_=>None};if let Some(list)=list{
  for t in list{let Tag::Compound(c)=t else{continue};let same=|key:&str,id:&str|matches!(c.get(&key.into()),Some(Tag::String(s)) if s.to_string_lossy()==id);
   if same("type","minecraft:attack_damage")&&same("operation","add_value"){n+=match c.get(&"amount".into()){Some(Tag::Double(v))=>f64::from_bits(*v),Some(Tag::Float(v))=>f32::from_bits(*v)as f64,Some(Tag::Int(v))=>f64::from(*v),_=>0.};}
  }
 }
 let mut fire=0;for (id,l) in stack.enchantments(){if id=="minecraft:sharpness"&&l>0{n+=0.5+f64::from(l)*0.5}if id=="minecraft:fire_aspect"{fire=l;}}
 (n.clamp(1.,50.)as f32,fire.clamp(0,10)as i32)
}
fn hand_pos(h:&dyn Host,e:EntityRef)->Option<[f64;3]>{let p=e.eye_position(h)?;let v=e.view_vector(h)?;Some([p[0]+0.85*v[0],p[1]+0.85*v[1]-0.55,p[2]+0.85*v[2]])}
fn push(h:&mut dyn ServerHost,t:EntityRef,at:[f64;3],sign:f64,strength:f64,up:f64){let Some(p)=t.position(h)else{return};let d=[p[0]-at[0],p[2]-at[2]];let len=d[0].hypot(d[1]);if len>0.001{let _=t.push(h,[sign*strength*d[0]/len,up,sign*strength*d[1]/len]);}}
fn take_held(h:&mut dyn ServerHost,t:EntityRef,ranged:&super::ranged_npc::RangedNpc,viewer:&super::inventory_viewer::Viewer)->Option<(EntityRef,EquipmentSlot)>{
 let k=super::kind_of(h,t)?;if !disarmable(&k)||viewer.busy(t.id())||!ranged.pause(h,t){return None}
 let l=h.living(t)?;let level=t.level(h)?;let choices=[EquipmentSlot::MainHand,EquipmentSlot::OffHand].into_iter().filter_map(|slot|Some((slot,l.equipment(h,slot).filter(|s|pullable(h,s))?))).collect::<Vec<_>>();
 if choices.is_empty(){return None}let i=level.with_random(h,|r|r.next_int_bound(choices.len()as i32)).and_then(Result::ok).unwrap_or(0)as usize;
 let (slot,stack)=choices.get(i)?.clone();let r=ItemResource::of(&stack);let count=stack.count();let place=ItemPlace::Strict(Box::new(ItemPlace::Equipment{entity:t.id(),slot}));
 if h.transaction(|h,tx|if place.extract(h,tx,&r,count)==count{Ok(())}else{Err(())}).is_err(){return None}
 // A real native dropped item is the sole representation after extraction.
 match t.spawn_at_location(h,stack.clone(),1.1){Ok(Some(drop))=>Some((drop,slot)),_=>{
  if h.transaction(|h,tx|if place.insert(h,tx,&r,count)==count{Ok(())}else{Err(())}).is_err(){let _=t.spawn_at_location(h,stack,0.3);}None
 }}
}
// NPC specials use the same faction eligibility as normal target selection.
// No disarming players, friendly actors, spectators, or noncombatants.
fn npc_enemy(h:&dyn ServerHost,o:EntityRef,t:EntityRef,at:[f64;3])->bool{
 if t.id()==o.id()||o.level(h)!=t.level(h)||!super::skills::safe_target(h,t)||super::friends(h,o,t){return false}
 let (Some(attacker),Some(target),Some(pos))=(super::kind_of(h,o),super::kind_of(h,t),t.position(h))else{return false};
 let Some(side)=super::team_for(h,o,&attacker)else{return false};
 super::target_eligible(h,&attacker,side,super::tiers::tier(&attacker),&target,super::team_for(h,t,&target),false,true,super::dist2(at,pos))
}
// Source forceRotate applies only to actual mob targets in this port;
// never seize a player's camera, even when a hostile NPC pulls them.
fn face_caster(h:&mut dyn ServerHost,t:EntityRef,at:[f64;3]){
 let (Some(m),Some(p))=(h.mob(t),t.position(h))else{return};
 if super::kind_of(h,t).as_deref()==Some("minecraft:player"){return}
 let dx=at[0]-p[0];let dz=at[2]-p[2];if dx.hypot(dz)<0.001{return}
 let yaw=(-dx.atan2(dz)).to_degrees()as f32;
 let _=m.look_at(h,at);let _=t.set_rotation(h,yaw,0.);let _=t.set_head_yaw(h,yaw);
}
pub fn npc_blaster_hit(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,stuns:&super::rig_stun::Stuns){
 if !super::skills::stack_is(h,o,EquipmentSlot::MainHand,BLAST)||o.level(h)!=t.level(h)||!super::skills::safe_target(h,t)||super::friends(h,o,t){return}
 let Some(at)=o.position(h)else{return};
 face_caster(h,t,at);stuns.knockdown(h,t,true);push(h,t,at,1.,0.35,0.08);
}
fn swap_offhand(h:&mut dyn ServerHost,t:EntityRef){let Some(l)=h.living(t)else{return};if l.equipment(h,EquipmentSlot::MainHand).is_some(){return}let Some(s)=l.equipment(h,EquipmentSlot::OffHand).filter(|s|pullable(h,s))else{return};let r=ItemResource::of(&s);let count=s.count();let off=ItemPlace::Strict(Box::new(ItemPlace::Equipment{entity:t.id(),slot:EquipmentSlot::OffHand}));let main=ItemPlace::Strict(Box::new(ItemPlace::Equipment{entity:t.id(),slot:EquipmentSlot::MainHand}));
 let _=h.transaction(|h,tx|if off.extract(h,tx,&r,count)==count&&main.insert(h,tx,&r,count)==count{Ok(())}else{Err(())});
}
#[derive(Clone)]struct Flight{uuid:u128,owner:u128,npc:bool,level:LevelRef,start:[f64;3],side:[f64;3],height:f64,age:u8,duration:u8,hits:HashMap<u32,u8>}
#[derive(Default)]struct State{flights:HashMap<u32,Flight>,cleanup:VecDeque<u32>}
#[derive(Default)]pub struct Arsenal{state:Mutex<State>}
fn arc(start:[f64;3],end:[f64;3],side:[f64;3],height:f64,t:f64)->[f64;3]{let t=t.clamp(0.,1.);let p=t*t*(3.-2.*t);let m=std::array::from_fn::<_,3,_>(|i|(start[i]+end[i])*0.5+side[i]+if i==1{height}else{0.});std::array::from_fn(|i|start[i]*(1.-p)*(1.-p)+2.*m[i]*(1.-p)*p+end[i]*p*p)}
fn segment_distance(p:[f64;3],a:[f64;3],b:[f64;3])->f64{let d=std::array::from_fn::<_,3,_>(|i|b[i]-a[i]);let n=d.iter().map(|v|v*v).sum::<f64>();let t=if n>1e-8{(d.iter().enumerate().map(|(i,v)|(p[i]-a[i])*v).sum::<f64>()/n).clamp(0.,1.)}else{0.};super::dist2(p,std::array::from_fn(|i|a[i]+d[i]*t))}
fn recover(h:&mut dyn ServerHost,e:EntityRef){if e.tags(h).is_some_and(|ts|ts.iter().any(|t|t==MARK)){let _=e.set_no_gravity(h,false);let _=e.set_velocity(h,[0.,-0.05,0.]);if let Some(item)=h.item_entity(e){let _=item.set_pickup_delay(h,20);}let _=e.remove_tag(h,MARK);}}
impl Arsenal{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn stopping(&self,h:&mut dyn ServerHost){let entries=self.state.lock().map(|s|s.flights.clone()).unwrap_or_default();for (id,f) in entries{if let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(f.uuid)){recover(h,e);}}self.reset();}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.loaded_from_disk&&e.kind=="minecraft:item"{if let Ok(mut s)=self.state.lock(){if s.cleanup.len()<256{s.cleanup.push_back(e.entity)}}}}
 fn launch(&self,h:&mut dyn ServerHost,item:EntityRef,o:EntityRef,npc:bool)->bool{
  let (Some(level),Some(start),Some(end),Some(drop),Some(uuid),Some(owner))=(item.level(h),item.position(h),hand_pos(h,o),h.item_entity(item),item.uuid(h),o.uuid(h))else{return false};
  if item.level(h)!=o.level(h)||drop.target(h).is_some()||item.tags(h).is_some_and(|ts|ts.iter().any(|t|t==MARK))||!drop.stack(h).is_some_and(|s|s.count()==1&&pullable(h,&s))||!self.state.lock().is_ok_and(|s|s.flights.len()<MAX){return false}
  let distance=super::dist2(start,end).sqrt();let duration=(distance*4.5).round().clamp(14.,34.)as u8;let height=(0.65+distance*0.22).clamp(0.75,2.25);let dx=end[0]-start[0];let dz=end[2]-start[2];let len=dx.hypot(dz).max(0.001);let sign=if uuid&1==0{1.}else{-1.};let k=(distance*0.12).clamp(0.15,0.55)*sign;
  if !item.add_tag(h,MARK){return false}if !item.set_no_gravity(h,true)||!drop.set_pickup_delay(h,80){recover(h,item);return false}
  let _=item.set_velocity(h,[0.;3]);if let Ok(mut s)=self.state.lock(){s.flights.insert(item.id(),Flight{uuid,owner,npc,level,start,side:[-dz/len*k,0.,dx/len*k],height,age:0,duration,hits:HashMap::new()});true}else{recover(h,item);false}
 }
 // DIAMOND_ATTRACTOR_ULT frame 2: use the source inflated bounding box and
 // existing single-stack native flight. A shared tick budget prevents many
 // simultaneous NPC specials from scanning unbounded entities.
 pub fn npc_attract(&self,h:&mut dyn ServerHost,o:EntityRef,stuns:&super::rig_stun::Stuns,ranged:&super::ranged_npc::RangedNpc,viewer:&super::inventory_viewer::Viewer,budget:&mut usize){
  if !super::skills::stack_is(h,o,EquipmentSlot::MainHand,ATTR)||o.is_alive(h)!=Some(true){return}
  let (Some(level),Some(at),Some(bb))=(o.level(h),o.position(h),o.bounding_box(h))else{return};
  let _=level.play_sound(h,"minecraft:block.beacon.activate",at,SoundSource::Hostile,1.,1.);
  if *budget==0{return}
  let Some(entities)=level.entities_in(h,bb[0].map(|v|v-7.),bb[1].map(|v|v+7.))else{return};
  for t in entities.into_iter().take(*budget){
   *budget=(*budget).saturating_sub(1);
   if t.id()==o.id()||t.level(h)!=Some(level){continue}
   if h.item_entity(t).is_some(){let _=self.launch(h,t,o,true);continue}
   if !npc_enemy(h,o,t,at){continue}
   face_caster(h,t,at);stuns.knockdown_forward(h,t);push(h,t,at,-1.,0.22,0.04);
   if super::kind_of(h,t).as_deref()==Some("minecraft:player")||!self.state.lock().is_ok_and(|s|s.flights.len()<MAX){continue}
   if let Some((drop,_))=take_held(h,t,ranged,viewer){let _=self.launch(h,drop,o,true);}
  }
 }
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>,stuns:&super::rig_stun::Stuns,ranged:&super::ranged_npc::RangedNpc,viewer:&super::inventory_viewer::Viewer)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h:&mut dyn ServerHost=&mut **h;let id=e.click.stack.item().id(h);
  if !hook(&id)&&id!=ATTR&&id!=BLAST{return None}if e.click.hand!=Hand::Main{return None}
  *e.cancellation_result=InteractionResult::SuccessServer;
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Some(Flow::Cancel)};
  let o=p.entity();if p.game_mode(h)==Some(GameMode::Spectator)||p.has_item_cooldown(h,&id)==Some(true)||!super::skills::stack_is(h,o,EquipmentSlot::MainHand,&id){return Some(Flow::Cancel)}
  let (Some(level),Some(at))=(o.level(h),o.position(h))else{return Some(Flow::Cancel)};
  let _=p.set_item_cooldown(h,&id,if hook(&id){900}else{1200});
  if hook(&id)||id==BLAST{
   if let Some(t)=super::blades::strike(h,p,5.){
    if id==BLAST{stuns.knockdown(h,t,true);push(h,t,at,1.,0.35,0.08);}
    else if level.with_random(h,|r|r.next_boolean()).unwrap_or(false){if let Some((drop,slot))=take_held(h,t,ranged,viewer){
     if slot==EquipmentSlot::MainHand{swap_offhand(h,t);}
     let v=o.view_vector(h).unwrap_or([0.,0.,1.]);let sign=if drop.id()&1==0{1.}else{-1.};let _=drop.set_velocity(h,[v[2]*sign*0.45,0.35,-v[0]*sign*0.45]);if let Some(i)=h.item_entity(drop){let _=i.set_pickup_delay(h,20);}
    }}
   }
  }else{
   if let Some(l)=h.living(o){let _=l.swing(h,Hand::Main,true);}
   let _=level.play_sound(h,"minecraft:block.beacon.activate",at,SoundSource::Players,1.,1.);
   if let Some(entities)=level.entities_in(h,at.map(|v|v-7.),at.map(|v|v+7.)){
    for t in entities.into_iter().take(64){
     if t.id()==o.id()||!t.position(h).is_some_and(|p|super::dist2(at,p)<=49.){continue}
     if let Some(item)=h.item_entity(t){if item.stack(h).is_some_and(|s|s.count()==1&&pullable(h,&s)){let _=self.launch(h,t,o,false);}continue}
     if !super::skills::safe_target(h,t)||super::friends(h,o,t)||super::kind_of(h,t).as_deref()==Some("minecraft:player"){continue}
     stuns.knockdown(h,t,false);push(h,t,at,-1.,0.22,0.04);
     if !self.state.lock().is_ok_and(|s|s.flights.len()<MAX){continue}
     if let Some((drop,_))=take_held(h,t,ranged,viewer){let _=self.launch(h,drop,o,false);}
    }
   }
  }
  Some(Flow::Cancel)
 }
 pub fn claw(&self,side:&mut HostSide,e:&EntityInteractEvent<'_>)->Option<InteractionResult>{
  match side{
   HostSide::Client(h)=>{if e.entity>0&&e.stack.is_some_and(|s|s.item().id(*h)==CLAW)&&h.entity(e.entity as u32).and_then(|t|h.living(t)).and_then(|l|l.effects(*h)).is_some_and(|effects|!effects.is_empty()){Some(InteractionResult::Consume)}else{None}}
   HostSide::Server(h)=>{let h:&mut dyn ServerHost=&mut **h;if !e.stack.is_some_and(|s|s.item().id(h)==CLAW){return None}
    let p=h.players().acting_player()?;let o=p.entity();let target=h.entity(e.entity as u32)?;if target.level(h)!=o.level(h)||target.is_alive(h)!=Some(true){return None}
    let l=h.living(target)?;let effects=l.effects(h)?;if effects.is_empty(){return None}
    let slot=if e.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};if !super::skills::stack_is(h,o,slot,CLAW){return None}
    let changed=effects.into_iter().fold(false,|v,f|l.remove_effect(h,f.id)||v);if changed&&p.game_mode(h)!=Some(GameMode::Creative){if let Some(owner)=h.living(o){let _=owner.hurt_and_break(h,slot,1);}}
    Some(InteractionResult::SuccessServer)
   }
  }
 }
 pub fn tick(&self,h:&mut dyn ServerHost){
  let (entries,cleanup)=if let Ok(mut s)=self.state.lock(){let n=s.cleanup.len().min(16);(s.flights.clone(),s.cleanup.drain(..n).collect::<Vec<_>>())}else{return};
  for id in cleanup{if !entries.contains_key(&id){if let Some(e)=h.entity(id).filter(|e|h.item_entity(*e).is_some()){recover(h,e);}}}
  let mut budget=32;
  for (id,mut f) in entries{
   let item=h.entity(id).filter(|e|e.known_uuid(h)==Some(f.uuid)&&e.level(h)==Some(f.level));
   let active=item.and_then(|e|{let o=h.entity_by_uuid(EntityUuid(f.owner)).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==Some(f.level))?;
    let stack=h.item_entity(e)?.stack(h)?;if !pullable(h,&stack){return None}let old=e.position(h)?;let end=hand_pos(h,o)?;f.age=f.age.saturating_add(1);f.hits.retain(|_,until|*until>f.age);
    let next=arc(f.start,end,f.side,f.height,f64::from(f.age)/f64::from(f.duration));if !f.level.is_loaded(h,next.map(|v|v.floor()as i32))||!f.level.clip(h,old,next,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss){return None}
    if !e.teleport_to(h,next,None){return None}let _=e.set_velocity(h,[0.;3]);let (d,fire)=damage(h,&stack);
    if budget>0{let lo=std::array::from_fn(|i|old[i].min(next[i])-0.75);let hi=std::array::from_fn(|i|old[i].max(next[i])+0.75);
     if let Some(es)=f.level.entities_in(h,lo,hi){for t in es.into_iter().take(16){if budget==0||f.hits.len()>=64{break}if t.id()==o.id()||!super::skills::safe_target(h,t)||super::friends(h,o,t)||f.hits.get(&t.id()).is_some_and(|until|*until>f.age){continue}
      if f.npc&&!o.position(h).is_some_and(|at|npc_enemy(h,o,t,at)){continue}
      let Some(mut p)=t.position(h)else{continue};p[1]+=0.8;if segment_distance(p,old,next)>0.8*0.8{continue}
      budget-=1;if t.hurt(h,"minecraft:thrown",d,Some(e),Some(o))==Some(true){f.hits.insert(t.id(),f.age+8);if fire>0{let _=t.set_remaining_fire_ticks(h,fire*80);}}
     }}
    }
    (f.age<f.duration).then_some(())
   });
   if let Ok(mut s)=self.state.lock(){if active.is_some(){s.flights.insert(id,f);}else{s.flights.remove(&id);}}
   if active.is_none(){if let Some(e)=item{recover(h,e);}}
  }
 }
}
#[test]fn arsenal_source_geometry_and_blacklists(){assert_eq!(arc([0.;3],[10.,0.,0.],[0.;3],2.,0.),[0.;3]);assert_eq!(arc([0.;3],[10.,0.,0.],[0.;3],2.,1.),[10.,0.,0.]);assert_eq!(segment_distance([1.,1.,0.],[0.;3],[2.,0.,0.]),1.);assert!(blacklist("annoying_villagers_nclr:legendary_sword"));assert!(!disarmable("minecraft:player"));assert!(disarmable("minecraft:skeleton"));}
