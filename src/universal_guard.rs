//! Single shared defense for the mod's real living actors and weapon-wielding
//! players. Incoming-damage hook works in WASM without a borrowed native hit
//! host; world-side visual effects and item wear are applied on the next tick.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const MANUAL:&str="annoying_villagers_nclr:combat_stance_manual";
const MAX_HITS:usize=64;
const MAX_PLAYERS:usize=64;
const HOLD:i32=72000;
const VANILLA:&[&str]=&["minecraft:wooden_sword","minecraft:stone_sword","minecraft:iron_sword","minecraft:golden_sword","minecraft:diamond_sword","minecraft:netherite_sword","minecraft:copper_sword","minecraft:wooden_axe","minecraft:stone_axe","minecraft:iron_axe","minecraft:golden_axe","minecraft:diamond_axe","minecraft:netherite_axe","minecraft:copper_axe","minecraft:mace"];
pub fn weapon(k:&str)->bool{
 (super::native_stats::ATTACK.contains(&k)||VANILLA.contains(&k)||matches!(k,"annoying_villagers_nclr:giant_red_axe"|"annoying_villagers_nclr:null_axe"|"annoying_villagers_nclr:null_sword"|"annoying_villagers_nclr:null_shovel"|"annoying_villagers_nclr:null_pickaxe"|"annoying_villagers_nclr:null_hoe"))
 && !super::tactics::is_shield(k)
 && !matches!(k,super::blue_tridents::ITEM|"annoying_villagers_nclr:diamond_bolt"|super::ender_aegis::BOLT)
}
pub fn creature(k:&str)->bool{
 k.starts_with("annoying_villagers_nclr:")&&super::team(k).is_some()
 && !super::null_weapons::is_weapon(k)&&!super::possession::corpse(k)
 && k!=super::elite_knocked::KNOCKED&&k!=super::reaper_dragons::CRYSTAL
 && !matches!(k,super::golem_arms::KIND|super::black_fire::KIND|super::vacuum_slice::KIND)&&!super::hazards::controlled(k)
}
fn attack(ty:&str,causing:i32,direct:i32,id:i32)->bool{
 (causing>0||direct>0)&&causing!=id&&direct!=id&&matches!(ty,"minecraft:player_attack"|"minecraft:player_attack_sweep"|"minecraft:mob_attack"|"minecraft:mob_attack_no_aggro"|"minecraft:arrow"|"minecraft:trident"|"minecraft:thrown"|"minecraft:mob_projectile"|"minecraft:indirect_magic"|"minecraft:magic"|"minecraft:fireball"|"minecraft:unattributed_fireball"|"minecraft:wither_skull")
}
fn frontal(pos:[f64;3],view:[f64;3],source:Option<[f64;3]>)->Option<bool>{
 let p=source?;let dx=p[0]-pos[0];let dz=p[2]-pos[2];let n=dx.hypot(dz);let f=view[0].hypot(view[2]);if !n.is_finite()||!f.is_finite()||n<0.001||f<0.001{return None}
 Some((dx*view[0]+dz*view[2])/(n*f)>=0.0)
}
fn factor(player:bool,front:Option<bool>)->Option<f32>{if player{(front!=Some(false)).then_some(if front==Some(true){0.20}else{0.45})}else{Some(if front==Some(false){0.75}else{0.45})}}
fn slot(hand:Hand)->EquipmentSlot{if hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand}}
/// Main-hand weapons with an implemented active-use handler. Keep these
/// separate from passive/ordinary weapons so shield use cannot swallow skills.
pub fn active_skill(k:&str)->bool{
 matches!(k.strip_prefix("annoying_villagers_nclr:"),Some(
  "legendary_sword"|"earth_axe"|"shadow_obsidian_sword"|"shadow_obsidian_weapon"|
  "ender_glaive"|"obsidian_sledgehammer"|"demoniac_voltage_reaver"|"ender_slayer_scythe"|
  "diamond_attractor_sword"|"diamond_blaster_sword"|"hooked_diamond_sword"|
  "hooked_iron_sword"|"hooked_golden_sword"|"flanker_hooked_sword"|"dnax_hooked_sword"|
  "hacker_sword"|"black_fire_sword"|"thunder_diamond_blade"|"red_steel_axe_spear_long"|"red_steel_axe_spear_middle"|
  "red_steel_axe_spear_short"|"red_steel_axe_forked"|"great_sword_skill"|"great_sword"|
  "heavy_attack_legendary_sword"|"woopie_the_sword"|"blackscratcher_top"|"blackscratcher_bottom"))
}
fn guard_route(k:&str,hand:Hand,manual:bool)->bool{
 weapon(k)&&(!active_skill(k)||hand!=Hand::Main||manual)
}
fn manual_equipped(h:&dyn Host,e:EntityRef)->bool{h.living(e).and_then(|l|l.equipment(h,EquipmentSlot::OffHand)).is_some_and(|s|s.item().id(h)==MANUAL)}
#[derive(Clone,Copy)]struct Guard{uuid:u128,hand:Hand,item:ItemKey}
#[derive(Clone)]struct Impact{id:u32,kind:String,at:[f64;3],source:Option<[f64;3]>}
#[derive(Default)]struct State{active:HashMap<u32,Guard>,hits:VecDeque<Impact>}
#[derive(Default)]pub struct Defenses{state:Mutex<State>,keys:Mutex<Vec<ParticleKey>>}
impl Defenses{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn register(&self,r:&mut dyn Registrar){
  for &id in super::native_stats::ATTACK.iter().chain(VANILLA.iter()).chain(["annoying_villagers_nclr:giant_red_axe","annoying_villagers_nclr:null_axe","annoying_villagers_nclr:null_sword","annoying_villagers_nclr:null_shovel","annoying_villagers_nclr:null_pickaxe","annoying_villagers_nclr:null_hoe"].iter()){
   if weapon(id){let key=r.item_key(id);r.item_part(key,WeaponUse);}
  }
  if let Ok(mut k)=self.keys.lock(){*k=["minecraft:crit","minecraft:electric_spark"].into_iter().map(|v|r.particle_key(v)).collect();}
 }
 pub fn click(&self,side:&mut HostSide,event:&mut RightClickItemEvent<'_>)->Option<Flow>{
  match side{
   HostSide::Client(h)=>{
    let id=event.click.stack.item().id(*h);
    if id==MANUAL{*event.cancellation_result=InteractionResult::Consume;return Some(Flow::Cancel)}
    if !weapon(&id){return None}
    let p=h.player(event.click.player)?;
    if !guard_route(&id,event.click.hand,manual_equipped(*h,p.entity())){
     *event.cancellation_result=InteractionResult::SuccessServer;
     return Some(Flow::Cancel);
    }
    // Skip our old ability chain, but allow the engine's native raise-shield
    // path on BOTH sides. This supplies real use state and client release.
    Some(Flow::Continue)
   }
   HostSide::Server(h)=>{
    let h=&mut **h;let id=event.click.stack.item().id(h);
    let p=h.players().acting_player().filter(|v|v.uuid()==event.click.player).or_else(||h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player))?;
    if id==MANUAL{let _=p.action_bar(h,Text::literal("主动技能武器默认右键/潜行右键施放；副手装备战斗姿态手册后右键格挡。普通近战武器默认右键格挡。"));*event.cancellation_result=InteractionResult::Consume;return Some(Flow::Cancel)}
    if !guard_route(&id,event.click.hand,manual_equipped(h,p.entity())){return None}
    Some(Flow::Continue)
   }
  }
 }
 pub fn started(&self,side:HostSide,e:&LivingEntityUseItemStartEvent<'_>){
  let HostSide::Server(h)=side else{return};if e.cancelled||!weapon(&e.stack.item().id(h)){return}
  let p=if let Some(id)=e.entity{h.players().server_players().into_iter().find(|p|p.entity().id()==id as u32)}else{h.players().acting_player()};
  let Some(p)=p else{return};let a=p.entity();
  if !guard_route(&e.stack.item().id(h),e.hand,manual_equipped(h,a)){return}
  if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative)){return}
  if let Ok(mut s)=self.state.lock(){if s.active.len()<MAX_PLAYERS||s.active.contains_key(&a.id()){s.active.insert(a.id(),Guard{uuid:p.uuid(),hand:e.hand,item:e.stack.item()});}}
 }
 pub fn stopped(&self,side:HostSide,e:&LivingEntityUseItemStopEvent<'_>){
  let HostSide::Server(h)=side else{return};
  if let Some(id)=e.entity.map(|v|v as u32).or_else(||h.players().acting_player().map(|p|p.entity().id())){if let Ok(mut s)=self.state.lock(){s.active.remove(&id);}}
 }
 pub fn incoming(&self,e:&mut LivingIncomingDamageEvent<'_>,already_blocked:bool){
  if e.entity<=0||!e.container.new_damage().is_finite()||e.container.new_damage()<=0.||!attack(e.source.damage_type,e.source.causing,e.source.direct,e.entity){return}
  let player=e.kind=="minecraft:player";
  // Players block via the original shield pipeline below, not twice here.
  if player||!creature(e.kind){return}
  let Some(mut s)=self.state.lock().ok()else{return};
  let (id,at)=(e.entity as u32,e.victim.position);
  let Some(mult)=factor(player,frontal(at,e.victim.view,e.source.position))else{return};
  if !already_blocked&&e.container.scale_original(mult).is_err(){return}
  if s.hits.len()<MAX_HITS&&!s.hits.iter().any(|v|v.id==id){
   s.hits.push_back(Impact{id,kind:e.kind.to_owned(),at,source:e.source.position});
  }
 }
 pub fn shield(&self,e:&mut LivingShieldBlockEvent<'_>){
  if e.entity<=0||(!creature(e.kind)&&e.kind!="minecraft:player"){return}
  if !e.block.blocked||!e.block.blocked_damage.is_finite()||e.block.blocked_damage<=0.{return}
  if e.kind=="minecraft:player"&&!self.state.lock().is_ok_and(|s|s.active.contains_key(&(e.entity as u32))){return}
  if e.kind=="minecraft:player"{
   // Only change actual native successful weapon blocks. The engine owns
   // the damage, durability, shield animation, and blocked-angle rules.
   e.block.blocked_damage=e.block.blocked_damage.min(e.damage*0.8);
   e.block.shield_damage=-1;
  }
  // This hook has no victim position. Use the source if present and a
  // sentinel; server tick resolves actual nearby victim before playing it.
  if let Ok(mut s)=self.state.lock(){if s.hits.len()<MAX_HITS&&!s.hits.iter().any(|x|x.id==e.entity as u32){
   s.hits.push_back(Impact{id:e.entity as u32,kind:e.kind.to_owned(),at:[f64::NAN;3],source:e.source.position});
  }}
 }
 pub fn tick(&self,h:&mut dyn ServerHost){
  let (hits,old)=self.state.lock().map(|mut s|(s.hits.drain(..).take(24).collect::<Vec<_>>(),s.active.clone())).unwrap_or_default();
  let mut current=HashMap::new();
  // Only a real active native item use on the verified player continues to block.
  for p in h.players().server_players().into_iter().take(MAX_PLAYERS){
   let e=p.entity();let Some(l)=h.living(e)else{continue};
   let Some(g)=old.get(&e.id()).filter(|g|g.uuid==p.uuid()).copied()else{continue};
   if e.is_alive(h)!=Some(true)||!guard_route(&g.item.id(h),g.hand,manual_equipped(h,e))||l.used_item_hand(h)!=Some(g.hand)||!l.equipment(h,slot(g.hand)).is_some_and(|s|s.item()==g.item){continue}
   current.insert(e.id(),g);
  }
  if let Ok(mut s)=self.state.lock(){s.active=current;}
  let keys=self.keys.lock().map(|k|k.clone()).unwrap_or_default();
  for v in hits{
   let Some(e)=h.entity(v.id).filter(|e|super::kind_of(h,*e).as_deref()==Some(&v.kind))else{continue};
   let (Some(l),Some(at))=(e.level(h),e.position(h))else{continue};
   if v.at[0].is_finite()&&super::dist2(at,v.at)>64.{continue}
   let vec=v.source.map(|p|[p[0]-at[0],p[2]-at[2]]).unwrap_or([0.,0.]);let d=vec[0].hypot(vec[1]).max(0.01);
   let eye=e.eye_position(h).unwrap_or([at[0],at[1]+1.,at[2]]);let p=[eye[0]+vec[0]/d*0.45,(eye[1]-0.35).max(at[1]+0.2),eye[2]+vec[1]/d*0.45];
   let _=l.play_sound(h,"annoying_villagers_nclr:blade_clash",p,SoundSource::Players,0.85,1.08);
   for (i,n) in [10,8].into_iter().enumerate(){if let Some(k)=keys.get(i){let _=l.send_particles(h,&ParticleOptions::simple(*k),None,p,[0.24,0.2,0.24],0.08,n);}}
   if creature(&v.kind)&&e.is_alive(h)==Some(true){super::poses::send(h,e,super::poses::PARRY);}

  }
 }
}
struct WeaponUse;
#[mod_api::horizon_part]
impl ItemPart for WeaponUse{
 fn can_perform_action(&self,_:&dyn Host,e:&mut CanPerformActionEvent<'_>){if e.ability=="shield_block"{e.can_perform=true;}}
 fn tooltip(&self,h:&dyn ClientHost,e:&mut TooltipEvent<'_>){
  if active_skill(&e.stack.item().id(h)){
   e.lines.push((Text::translate("tooltip.annoying_villagers_nclr.skill_mode",vec![]),0x77d7ffff));
  }
 }
 fn use_duration(&self,_:&dyn Host,e:&mut UseDurationEvent<'_>){e.duration=HOLD;}
 fn use_animation(&self,_:&dyn ClientHost,e:&mut UseAnimationEvent<'_>){*e.animation=UseAnimation::Block;}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn active_skill_weapons_route_to_skill_by_default(){
  for k in ["annoying_villagers_nclr:legendary_sword","annoying_villagers_nclr:earth_axe","annoying_villagers_nclr:ender_glaive","annoying_villagers_nclr:black_fire_sword",crate::woopie::ITEM]{
   assert!(active_skill(k));assert!(!guard_route(k,Hand::Main,false));assert!(guard_route(k,Hand::Main,true));
  }
  assert!(guard_route("minecraft:diamond_axe",Hand::Main,false));
  assert!(guard_route("minecraft:diamond_axe",Hand::Main,true));
  assert!(!guard_route(crate::blue_tridents::ITEM,Hand::Main,false));
 }
 #[test]fn front_rear_and_unblockable(){
  assert_eq!(frontal([0.;3],[0.,0.,1.],Some([0.,0.,2.])),Some(true));
  assert_eq!(frontal([0.;3],[0.,0.,1.],Some([0.,0.,-2.])),Some(false));
  assert_eq!(factor(true,Some(false)),None);assert_eq!(factor(true,Some(true)),Some(0.2));assert_eq!(factor(false,Some(false)),Some(0.75));
  assert!(!attack("minecraft:fall",0,0,1));assert!(!attack("minecraft:generic_kill",2,2,1));assert!(attack("minecraft:mob_attack",2,2,1));
 }
 #[test]fn all_living_main_forms_except_visuals(){
  for k in [crate::SCOUT,crate::IRON,crate::RAIDER,crate::BBQ,crate::animation_cast::JOE,crate::animation_cast::DOUG,crate::elite_knocked::WARDEN,crate::reaper_dragons::DRAGON,crate::null_skeletons::KIND]{assert!(creature(k),"{k}");}
  for k in [crate::black_fire::KIND,crate::elite_knocked::KNOCKED,crate::reaper_dragons::CRYSTAL,"minecraft:villager"]{assert!(!creature(k),"{k}");}
  assert!(weapon("annoying_villagers_nclr:legendary_sword"));assert!(weapon("minecraft:diamond_axe"));assert!(!weapon(crate::blue_tridents::ITEM));assert!(!weapon("minecraft:shield"));
 }
}
