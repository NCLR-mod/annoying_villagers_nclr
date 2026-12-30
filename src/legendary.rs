//! Legendary Sword's two source abilities use the actual item and true six
//! rings of shockwave block bodies. Persistent item awakening data replaces
//! the old player-ID-only buff timer.
use mod_api::*;
use std::{collections::HashMap,sync::Mutex};
const ITEM:&str="annoying_villagers_nclr:legendary_sword";
const ON:&str="LegendarySwordAwakened";
const UNTIL:&str="LegendarySwordAwakenUntil";
const RECOVERY:&str="AVLegendaryRecoveryUntil";
const ACTIVE:i64=600;
const REST:i64=2400;
const NPC:&str="annoying_villagers_nclr:angry_steve";
#[derive(Clone,Copy)]struct Ring{owner:u128,id:u32,level:LevelRef,start:i64,center:[i32;3],mask:u8,npc:bool}
#[derive(Default)]struct State{rings:Vec<Ring>,npc_ready:HashMap<u128,(LevelRef,i64)>}
#[derive(Default)]pub struct Legendary{state:Mutex<State>,awake:super::legendary_awaken::AwakeState}
fn data(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(a))=>a.clone(),_=>Compound::new()}}
fn time(d:&Compound,k:&str)->i64{match d.get(&k.into()){Some(Tag::Long(n))=>*n,_=>0}}
fn awakened(d:&Compound,now:i64)->bool{matches!(d.get(&ON.into()),Some(Tag::Byte(1)))&&time(d,UNTIL)>now}
fn encode(mut d:Compound,until:Option<i64>,recovery:i64)->Compound{if let Some(t)=until{d.insert(ON.into(),Tag::Byte(1));d.insert(UNTIL.into(),Tag::Long(t));}else{d.remove(&ON.into());d.remove(&UNTIL.into());}if recovery>0{d.insert(RECOVERY.into(),Tag::Long(recovery));}else{d.remove(&RECOVERY.into());}d}
fn update(s:&mut ItemStack,until:Option<i64>,recovery:i64)->bool{
 let d=encode(data(s),until,recovery);let m=Tag::compound([("floats",Tag::List(vec![Tag::Float((if until.is_some(){1.0_f32}else{0.0_f32}).to_bits())]))]);
 s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(d)),("minecraft:custom_model_data".into(),m)])).is_ok()
}
fn ultimate_choice(dual:bool,angry:bool,awake:bool,roll:u32)->u16{
 if dual{
  let choices=if angry&&!awake{&[super::rig_combo::WOOPIE_FLY,super::rig_combo::WOOPIE_RUSH,249][..]}else{&[super::rig_combo::WOOPIE_FLY,super::rig_combo::WOOPIE_RUSH][..]};
  choices[roll as usize%choices.len()]
 }else if !awake&&roll%2==0{249}else{233}
}
fn announce(h:&mut dyn ServerHost,p:PlayerRef,s:&str){let _=p.action_bar(h,Text::literal(s));}
impl Legendary{
 pub fn reset(&self){self.awake.reset();if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn register(&self,r:&mut dyn Registrar){let k=r.item_key(ITEM);r.item_part(k,ArmorDamage);}
 fn ring(&self,h:&mut dyn ServerHost,o:EntityRef,npc:bool)->bool{
  let (Some(level),Some(owner),Some(center))=(o.level(h),o.uuid(h),o.block_position(h))else{return false};let Some(start)=level.game_time(h)else{return false};
  self.state.lock().is_ok_and(|mut s|{if s.rings.len()>=8||s.rings.iter().any(|r|r.owner==owner){false}else{s.rings.push(Ring{owner,id:o.id(),level,start,center,mask:0,npc});true}})
 }
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h=&mut **h;if e.click.hand!=Hand::Main||e.click.stack.item().id(h)!=ITEM{return None}
  *e.cancellation_result=InteractionResult::SuccessServer;
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Some(Flow::Cancel)};let o=p.entity();
  if p.game_mode(h)==Some(GameMode::Spectator)||p.has_item_cooldown(h,ITEM)==Some(true){return Some(Flow::Cancel)}
  let (Some(l),Some(i))=(o.level(h),p.selected_slot(h))else{return Some(Flow::Cancel)};let Some(now)=l.game_time(h)else{return Some(Flow::Cancel)};
  let Some(mut s)=h.living(o).and_then(|l|l.equipment(h,EquipmentSlot::MainHand)).filter(|s|s==e.click.stack)else{return Some(Flow::Cancel)};
  let d=data(&s);if awakened(&d,now)||time(&d,RECOVERY)>now{return Some(Flow::Cancel)}
  if o.is_shift_key_down(h)==Some(true){
   if update(&mut s,Some(now+ACTIVE),now+ACTIVE+REST)&&p.update_inventory_slot(h,i as u32,s).is_ok(){
    super::skills::buff(h,o);let _=p.set_item_cooldown(h,ITEM,ACTIVE as i32);if let Some(l)=h.living(o){let _=l.swing(h,Hand::Main,true);}announce(h,p,"传奇之剑觉醒30秒，结束后恢复120秒");
   }
  }else if self.ring(h,o,false){
   // Source first real 5-block melee, then ground-block rings 1…6.
   let _=super::blades::strike(h,p,5.);let _=p.set_item_cooldown(h,ITEM,ACTIVE as i32);let _=o.play_sound(h,"annoying_villagers_nclr:heavy_attack_legendary_sword",0.8,1.);
  }
  Some(Flow::Cancel)
 }
 pub fn join(&self,h:&mut dyn ServerHost,o:EntityRef){self.awake.join(h,o);}
 pub fn leave(&self,id:u32){self.awake.leave(id);if let Ok(mut s)=self.state.lock(){s.rings.retain(|r|r.id!=id);}}
 pub fn npc_strength_bonus(&self,h:&mut dyn ServerHost,o:EntityRef)->f32{if super::kind_of(h,o).as_deref()!=Some(NPC){return 0.}self.awake.strength_bonus(h,o)}
 pub fn awaken_at_hook(&self,h:&mut dyn ServerHost,o:EntityRef){let _=self.awake.start(h,o);}
 pub fn npc(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,combos:&super::npc_combo::Combos,fx:&super::rig_legendary::Fx,tick:u64,damage:f32)->bool{
  let Some(kind)=super::kind_of(h,o)else{return false};
  if !super::npc_combo::supports_actor(&kind)||!super::skills::stack_is(h,o,EquipmentSlot::MainHand,ITEM)||!o.position(h).zip(t.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=64.){return false}
  let dual=super::skills::stack_is(h,o,EquipmentSlot::OffHand,"annoying_villagers_nclr:woopie_the_sword");
  if kind!=NPC&&!dual{return false}
  if combos.busy(h,o){return true}
  let (Some(u),Some(l))=(o.known_uuid(h),o.level(h))else{return false};let Some(now)=l.game_time(h)else{return false};
  let ready=self.state.lock().is_ok_and(|mut s|{
   let v=s.npc_ready.entry(u).or_insert((l,now+80));
   if v.0!=l{*v=(l,now+80);return false}if v.1>now{false}else{v.1=now+20;true}
  });
  // Source Angry Steve profile uses 1.5 * 10% and two ultimate alternatives.
  // Retain the existing bounded twenty-tick opportunity / 200-tick cooldown.
  if !ready||!l.with_random(h,|r|r.next_float()<0.15).unwrap_or(false){return false}
  let awake=self.awake.active(h,o);
  let code=l.with_random(h,|r|{
   let bound=if dual&&kind==NPC&&!awake{3}else{2};
   ultimate_choice(dual,kind==NPC,awake,r.next_int_bound(bound).unwrap_or(0)as u32)
  }).unwrap_or_else(||ultimate_choice(dual,kind==NPC,awake,0));
  if combos.begin_legendary_ultimate(h,o,t,tick,damage,code,fx){
   if let Ok(mut s)=self.state.lock(){s.npc_ready.insert(u,(l,now+200));}
   true
  }else{false}
 }
 // Actual frame-10 right-weapon position. The first ring occurs now and
 // subsequent rings are delayed two ticks, independent of the remaining pose.
 pub fn npc_ring_at_hook(&self,h:&mut dyn ServerHost,o:EntityRef,center:[i32;3],earth:&super::earth::Earth){
  let (Some(level),Some(owner))=(o.level(h),o.known_uuid(h))else{return};let Some(start)=level.game_time(h)else{return};
  if !level.is_loaded(h,center){return}
  let admitted=self.state.lock().is_ok_and(|mut s|{
   if s.rings.len()>=8||s.rings.iter().any(|r|r.owner==owner){false}else{
    s.rings.push(Ring{owner,id:o.id(),level,start,center,mask:1,npc:true});true
   }
  });
  if admitted{earth.shock_ring(h,o,center,1);}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,earth:&super::earth::Earth){
  let old=self.state.lock().map(|mut s|std::mem::take(&mut s.rings)).unwrap_or_default();let mut keep=Vec::new();
  for mut r in old{let Some(o)=h.entity_by_uuid(EntityUuid(r.owner)).filter(|o|o.level(h)==Some(r.level)&&o.is_alive(h)==Some(true))else{continue};let Some(now)=r.level.game_time(h)else{continue};let age=now-r.start;
   if age<0{continue}
   if !r.npc&&r.mask==0{super::fracture_fx::emit(h,o,r.center.map(|v|f64::from(v)+0.5),2.5);}
   for i in 0..6{if age<i64::from(i*2)||r.mask&(1<<i)!=0{continue}r.mask|=1<<i;earth.shock_ring(h,o,r.center,i+1);}
   if age<10{keep.push(r);}

  }if let Ok(mut s)=self.state.lock(){s.rings.extend(keep);if s.npc_ready.len()>128{s.npc_ready.retain(|u,_|h.entity_by_uuid(EntityUuid(*u)).is_some());}}
  self.awake.tick(h);
  if tick%10!=0{return}
  for p in h.players().server_players().into_iter().take(32){
   let o=p.entity();let Some(now)=p.level(h).and_then(|l|l.game_time(h))else{continue};let mut active=false;let mut recovery=0;
   for (i,mut s) in p.inventory_slots(h).unwrap_or_default(){if s.item().id(h)!=ITEM{continue}let d=data(&s);
    if awakened(&d,now){active=true;continue}
    if matches!(d.get(&ON.into()),Some(Tag::Byte(1)))||s.custom_model_data_floats().first()==Some(&1.0){let rec=if time(&d,UNTIL)>0{time(&d,RECOVERY).max(time(&d,UNTIL)+REST)}else{time(&d,RECOVERY)};if update(&mut s,None,rec){let _=p.update_inventory_slot(h,i,s);recovery=recovery.max(rec);}}
    recovery=recovery.max(time(&d,RECOVERY));
   }
   if active{super::skills::buff(h,o);}else{
    super::skills::clear_buff(h,o);
    if recovery>now&&!p.has_item_cooldown(h,ITEM).unwrap_or(false){let _=p.set_item_cooldown(h,ITEM,(recovery-now).min(REST) as i32);}
   }
  }
 }
}
struct ArmorDamage;
#[mod_api::horizon_part]
impl ItemPart for ArmorDamage{
 fn hurt_enemy(&self,h:&mut dyn ServerHost,e:&mut HurtEnemyEvent<'_>){let Some(t)=h.entity(e.entity)else{return};let Some(l)=h.living(t)else{return};let n=t.level(h).and_then(|l|l.with_random(h,|r|1+r.next_int_bound(4).unwrap_or(0))).unwrap_or(1);for s in [EquipmentSlot::Head,EquipmentSlot::Chest,EquipmentSlot::Legs,EquipmentSlot::Feet]{let _=l.hurt_and_break(h,s,n);}}
}
#[test]fn original_awakening_timers(){let d=encode(Compound::new(),Some(600),3000);assert!(awakened(&d,599));assert!(!awakened(&d,600));assert_eq!((ACTIVE,REST),(600,2400));assert_eq!(time(&d,RECOVERY),3000);}

#[test]fn woopie_dual_ultimate_choices_cover_the_source_profile(){
 use super::rig_combo::{WOOPIE_FLY,WOOPIE_RUSH};
 assert_eq!((0..3).map(|r|ultimate_choice(true,true,false,r)).collect::<Vec<_>>(),[WOOPIE_FLY,WOOPIE_RUSH,249]);
 for awake in [false,true]{assert_eq!((0..2).map(|r|ultimate_choice(true,false,awake,r)).collect::<Vec<_>>(),[WOOPIE_FLY,WOOPIE_RUSH]);}
 assert_eq!((0..2).map(|r|ultimate_choice(false,true,false,r)).collect::<Vec<_>>(),[249,233]);
 assert_eq!(ultimate_choice(false,true,true,0),233);
}
