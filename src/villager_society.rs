//! Source villager-head disguise, scout/captain equipment probabilities, and
//! animal riding. Faction changes apply only to this mod's targeting rules;
//! no global scoreboard ownership is overwritten.
use mod_api::*;
const HEAD:&str="annoying_villagers_nclr:villager_head";
const ATTACK:&str="av_villager_head_attack_v1";
const CD:&str="av_villager_head_cd_v1_";
const OWNER:&str="av_villager_mount_owner_v1_";
pub const NO_BOW:&str="av_villager_no_bow_v1";
const MOUNTED:&str="av_villager_mount_rolled_v1";
const MOUNT:[&str;5]=["minecraft:horse","minecraft:donkey","minecraft:camel","minecraft:polar_bear","minecraft:cow"];
fn has(h:&dyn Host,e:EntityRef,t:&str)->bool{e.tags(h).is_some_and(|t0|t0.iter().any(|s|s==t))}
fn wearer(h:&dyn Host,e:EntityRef)->bool{super::skills::stack_is(h,e,EquipmentSlot::Head,HEAD)}
pub fn disguise(h:&dyn Host,e:EntityRef)->bool{wearer(h,e)&&!has(h,e,ATTACK)}
fn parse_owner(s:&str)->Option<u128>{let v=s.strip_prefix(OWNER)?;if v.len()!=32{return None}u128::from_str_radix(v,16).ok().filter(|v|*v!=0)}
fn owner(h:&dyn Host,e:EntityRef)->Option<u128>{e.tags(h)?.iter().find_map(|s|parse_owner(s))}
fn offhand(captain:bool,roll:bool,shield:bool)->Option<&'static str>{
 let base=if captain{if roll{Some("minecraft:ender_pearl")}else{None}}else if roll{Some("minecraft:iron_sword")}else{Some("minecraft:ender_pearl")};
 if shield&&(base.is_none()||base==Some("minecraft:ender_pearl")){Some("minecraft:shield")}else{base}
}
pub fn ally_mount(h:&dyn Host,e:EntityRef)->bool{owner(h,e).is_some()}
pub fn mount(h:&dyn Host,rider:EntityRef)->Option<EntityRef>{let m=rider.vehicle(h)?;(owner(h,m)==rider.known_uuid(h)&&owner(h,m).is_some()).then_some(m)}
pub fn scout(k:&str)->bool{matches!(k,"annoying_villagers_nclr:villager_scout"|"annoying_villagers_nclr:villager_scout_captain")}
pub fn soldier(k:&str)->bool{scout(k)||matches!(k,"annoying_villagers_nclr:blue_villager_knight"|"annoying_villagers_nclr:green_villager_knight"|"annoying_villagers_nclr:red_villager_knight"|"annoying_villagers_nclr:purple_villager_knight")}
pub fn has_bow(h:&dyn Host,e:EntityRef)->bool{!has(h,e,NO_BOW)}
fn clear(h:&mut dyn ServerHost,e:EntityRef){for t in e.tags(h).unwrap_or_default().iter().filter(|s|s.as_str()==ATTACK||s.starts_with(CD)){let _=e.remove_tag(h,t);}}
pub fn equipment(h:&mut dyn ServerHost,event:&LivingEquipmentChangeEvent<'_>){
 if event.slot!="head"{return}let had=event.from.is_some_and(|s|s.item().id(h)==HEAD);let now=event.to.is_some_and(|s|s.item().id(h)==HEAD);if had==now{return}
 let Some(e)=h.entity(event.entity)else{return};clear(h,e);if let Some(p)=h.players().server_players().into_iter().find(|p|p.entity().id()==e.id()){let _=p.action_bar(h,Text::literal(if now{"伪装模式：村民士兵不再主动攻击你"}else{"已摘下村民头套，解除伪装"}));}
}
pub fn toggle(side:&mut HostSide,e:&mut RightClickBlockEvent<'_>)->Option<Flow>{
 let HostSide::Server(h)=side else{return None};let h:&mut dyn ServerHost=&mut **h;if e.click.hand!=Hand::Main||e.click.stack.is_some(){return None}
 let p=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)?;let o=p.entity();if !wearer(h,o)||o.is_shift_key_down(h)!=Some(true){return None}
 let now=o.level(h)?.game_time(h)?;let tags=o.tags(h).unwrap_or_default();if tags.iter().filter_map(|t|t.strip_prefix(CD)?.parse::<i64>().ok()).any(|t|t>now){let _=p.action_bar(h,Text::literal("村民伪装切换冷却中"));return Some(Flow::Cancel)}
 let attack=!has(h,o,ATTACK);let ok=if attack{o.add_tag(h,ATTACK)}else{o.remove_tag(h,ATTACK)};if !ok{return None}
 let tag=format!("{CD}{}",now.saturating_add(200));if !o.add_tag(h,&tag){if attack{let _=o.remove_tag(h,ATTACK);}else{let _=o.add_tag(h,ATTACK);}return None}
 for t in tags.iter().filter(|t|t.starts_with(CD)){let _=o.remove_tag(h,t);}
 let _=p.action_bar(h,Text::literal(if attack{"攻击模式：村民士兵重新识别敌我"}else{"伪装模式：村民士兵不再主动攻击你"}));*e.cancellation_result=InteractionResult::SuccessServer;Some(Flow::Cancel)
}
pub fn seed(h:&mut dyn ServerHost,e:EntityRef,k:&str){
 if !soldier(k){return}let (Some(l),Some(level),Some(p))=(h.living(e),e.level(h),e.position(h))else{return};let Some(u)=e.uuid(h)else{return};
 if scout(k){
  let captain=k.ends_with("_captain");let choices=level.with_random(h,|r|(r.next_boolean(),r.next_float()<0.2,r.next_boolean())).unwrap_or((false,false,false));
  let main=if captain{"minecraft:diamond_sword"}else{"minecraft:iron_sword"};if let Some(s)=super::make_stack(h,main){let _=l.set_equipment(h,EquipmentSlot::MainHand,Some(s));}
  let other=offhand(captain,choices.0,choices.1);
  let item=other.and_then(|id|super::make_stack(h,id));let _=l.set_equipment(h,EquipmentSlot::OffHand,item);
  if choices.2{let _=e.add_tag(h,NO_BOW);}
  if let Some(m)=h.mob(e){let _=m.set_persistence_required(h);}
 }
 // Source scout/captain first tick: one 30% mount roll. The five native
 // species are actual saddle-independent scripted mounts. Owned marker
 // limits dynamic friendly status to this NPC's actual mount.
 if !scout(k)||has(h,e,MOUNTED)||!e.add_tag(h,MOUNTED)||!level.with_random(h,|r|r.next_float()<0.3).unwrap_or(false){return}
 if e.is_passenger(h)==Some(true){return}
 let c=level.with_random(h,|r|r.next_int_bound(5).unwrap_or(0)as usize).unwrap_or(0);let species=MOUNT[c];
 for delta in [[1.5,0.,0.],[-1.5,0.,0.],[0.,0.,1.5],[0.,0.,-1.5]]{let col=std::array::from_fn(|i|p[i]+delta[i]);let Some(at)=super::reinforcements::safe_column(h,level,col)else{continue};
  if level.has_collisions(h,[at[0]-0.75,at[1],at[2]-0.75,at[0]+0.75,at[1]+2.8,at[2]+0.75])!=Some(false){continue}
  let Some(m)=level.spawn_mob(h,species,at,SpawnReason::MobSummoned)else{continue};if !m.add_tag(h,&format!("{OWNER}{u:032x}"))||!e.start_riding(h,m,true){let _=m.discard(h);continue}
  if let Some(mob)=h.mob(m){let _=mob.set_persistence_required(h);}
  let (res,speed)=level.with_random(h,|r|(1+r.next_int_bound(2).unwrap_or(0),1+r.next_int_bound(3).unwrap_or(0))).unwrap_or((1,1));
  for (id,amp) in [("minecraft:resistance",res),("minecraft:regeneration",1),("minecraft:speed",speed)]{if let (Some(l),Some(f))=(h.living(m),h.effect_key(id)){let _=l.add_effect(h,&ActiveEffect::new(f,99999,amp,false,false,false));}}
  break
 }
}
pub fn death(h:&mut dyn ServerHost,e:&LivingDeathEvent<'_>){if !soldier(e.kind){return}let Some(rider)=h.entity(e.entity)else{return};let Some(m)=mount(h,rider)else{return};
 for tag in m.tags(h).unwrap_or_default().iter().filter(|t|t.starts_with(OWNER)){let _=m.remove_tag(h,tag);}
 if let Some(l)=h.living(m){for id in ["minecraft:resistance","minecraft:regeneration","minecraft:speed"]{if let Some(k)=h.effect_key(id){let _=l.remove_effect(h,k);}}}
}

#[cfg(test)]mod tests{use super::*;
 #[test]fn source_scout_equipment_rolls_and_mount_ownership(){
 assert_eq!(offhand(false,true,true),Some("minecraft:iron_sword"));
 assert_eq!(offhand(false,false,false),Some("minecraft:ender_pearl"));
 assert_eq!(offhand(false,false,true),Some("minecraft:shield"));
 assert_eq!(offhand(true,false,false),None);
 assert_eq!(offhand(true,true,true),Some("minecraft:shield"));
 assert_eq!(offhand(true,true,false),Some("minecraft:ender_pearl"));
 assert_eq!(MOUNT.len(),5);assert_eq!(parse_owner(&format!("{OWNER}{:032x}",17)),Some(17));
 assert!(parse_owner(&format!("{OWNER}{:032x}",0)).is_none());assert!(parse_owner(&format!("{OWNER}1")).is_none());
 assert!(!scout("minecraft:villager"));
 }
}
