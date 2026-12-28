//! Source-like inventory viewer using the SDK's real journalled equipment
//! places and AttachedItems (27 persistent slots). It never gives a player
//! a copied display stack: the menu's own slots are backed by the NPC.
use mod_api::*;
use std::{collections::HashMap,sync::{Arc,Mutex}};
const VIEWER:&str="annoying_villagers_nclr:inventory_viewer";
const MENU:&str="annoying_villagers_nclr:inventory_viewer";
const BAG_SIZE:usize=27;
const SLOTS:usize=33;
const TYPES:[&str;14]=[
 "annoying_villagers_nclr:villager_scout","annoying_villagers_nclr:villager_scout_captain","annoying_villagers_nclr:villager_knight",
 "annoying_villagers_nclr:red_villager_knight","annoying_villagers_nclr:blue_villager_knight","annoying_villagers_nclr:green_villager_knight","annoying_villagers_nclr:purple_villager_knight",
 "annoying_villagers_nclr:player_low","annoying_villagers_nclr:player_mid","annoying_villagers_nclr:player_high",
 "annoying_villagers_nclr:steve","annoying_villagers_nclr:alex","annoying_villagers_nclr:chris","annoying_villagers_nclr:jev"];
const EQUIPMENT:[EquipmentSlot;6]=[EquipmentSlot::MainHand,EquipmentSlot::OffHand,EquipmentSlot::Head,EquipmentSlot::Chest,EquipmentSlot::Legs,EquipmentSlot::Feet];
const NAMES:[&str;6]=["mainhand","offhand","head","chest","legs","feet"];
static BAG:AttachmentType<StackList<ItemResource>>=AttachmentType{namespace:"annoying_villagers_nclr",name:"npc_inventory_v1",default:Vec::new,codec:Some(ITEM_STACKS),copy_on_death:false,sync:false};
pub fn supports(k:&str)->bool{TYPES.contains(&k)}
pub fn bag(e:EntityRef)->AttachedItems{AttachedItems::new(&BAG,Holder::Entity(e.id()),BAG_SIZE,64,|_|true).expect("27 inventory slots")}
fn slot_capacity(h:&dyn Host,slot:usize,r:&ItemResource)->u32{
 if slot>=SLOTS{return 0}
 let cap=ComponentId::new("minecraft:max_stack_size").and_then(|id|r.value(h,&id)).and_then(|t|match t{Tag::Int(n)=>u32::try_from(n).ok(),_=>None}).unwrap_or(64).clamp(1,64);
 if slot<2||slot>=EQUIPMENT.len(){return cap}
 let Some(Tag::Compound(c))=ComponentId::new("minecraft:equippable").and_then(|id|r.value(h,&id))else{return 0};
 if matches!(c.get(&"slot".into()),Some(Tag::String(v)) if v.to_string_lossy()==NAMES[slot]){1}else{0}
}
struct Inventory{e:EntityRef,uuid:u128}
impl Inventory{
 fn live(&self,h:&dyn Host)->bool{self.e.known_uuid(h)==Some(self.uuid)&&self.e.is_alive(h)==Some(true)}
 fn equipment(&self,i:usize)->Option<ItemPlace>{Some(ItemPlace::Equipment{entity:self.e.id(),slot:*EQUIPMENT.get(i)?})}
}
impl ResourceHandler<ItemResource> for Inventory{
 fn size(&self,h:&mut dyn ServerHost)->usize{if self.live(h){SLOTS}else{0}}
 fn resource(&self,h:&mut dyn ServerHost,i:usize)->Option<ItemResource>{if !self.live(h){return None}if let Some(p)=self.equipment(i){p.resource(h)}else{bag(self.e).resource(h,i-EQUIPMENT.len())}}
 fn amount(&self,h:&mut dyn ServerHost,i:usize)->u32{if !self.live(h){return 0}if let Some(p)=self.equipment(i){p.amount(h)}else{bag(self.e).amount(h,i-EQUIPMENT.len())}}
 fn capacity(&self,h:&mut dyn ServerHost,i:usize,r:&ItemResource)->u32{if self.live(h){slot_capacity(h,i,r)}else{0}}
 fn insert(&self,h:&mut dyn ServerHost,tx:&Transaction,i:usize,r:&ItemResource,n:u32)->u32{
  let cap=self.capacity(h,i,r);if cap==0{return 0}
  if let Some(p)=self.equipment(i){if p.resource(h).is_some_and(|o|o!=*r){return 0}let wanted=n.min(cap.saturating_sub(p.amount(h)));if wanted==0{return 0}ItemPlace::Strict(Box::new(p)).insert(h,tx,r,wanted)}
  else{bag(self.e).insert(h,tx,i-EQUIPMENT.len(),r,n.min(cap))}
 }
 fn extract(&self,h:&mut dyn ServerHost,tx:&Transaction,i:usize,r:&ItemResource,n:u32)->u32{
  if !self.live(h)||i>=SLOTS{return 0}
  if let Some(p)=self.equipment(i){ItemPlace::Strict(Box::new(p)).extract(h,tx,r,n)}else{bag(self.e).extract(h,tx,i-EQUIPMENT.len(),r,n)}
 }
}
#[derive(Clone,Copy)]struct View{target:EntityRef,uuid:u128,level:LevelRef,last:[f64;3],window:Option<i32>,menu:Option<MenuRef>}
type Views=Arc<Mutex<HashMap<u128,View>>>;
#[derive(Default)]pub struct Viewer{views:Views}
struct Layout(Views);
fn layout()->Screen{
 let equipment=[[80.,17.],[80.,35.],[44.,17.],[44.,35.],[116.,17.],[116.,35.]];
 let mut slots=Vec::with_capacity(SLOTS);for p in equipment{slots.push(Some(ScreenSlot{position:p,no_item_icon:None}));}
 for row in 0..3{for col in 0..9{slots.push(Some(ScreenSlot{position:[8.+col as f32*18.,68.+row as f32*18.],no_item_icon:None}));}}
 Screen{width:176.,height:222.,slots,inventory_y:140.,inventory_x:8.,..Screen::default()}
}
#[mod_api::horizon_part]
impl MenuPart for Layout{
 fn menu_screen(&self,_:&dyn ClientHost,_:&mut MenuScreenEvent<'_>)->Option<Screen>{Some(layout())}
 fn blockless_menu_still_valid(&self,_:&dyn LoopContext,e:&mut BlocklessMenuStillValidEvent<'_>){e.valid&=self.0.lock().is_ok_and(|v|v.get(&e.player).is_some_and(|view|super::dist2(view.last,e.eye)<=64.));}
 fn menu_slot_rules(&self,h:&dyn Host,e:&mut MenuSlotRulesEvent<'_>){if e.container==MenuContainer::Main&&e.slot<6{let c=slot_capacity(h,e.slot,&ItemResource::of(e.stack));e.may_place&=c>0;e.max_stack=e.max_stack.min(c.max(1));}}
}
impl Viewer{
 pub fn register(&self,r:&mut dyn Registrar){r.menu_part(MENU,Layout(Arc::clone(&self.views)));
  for k in TYPES{r.entity_capability_before_game(&ENTITY_ITEMS,k,|h,e,()|{let uuid=e.uuid(h)?;if e.is_alive(h)!=Some(true){return None}Some(Box::new(Inventory{e,uuid}) as Box<dyn ResourceHandler<ItemResource>>)});}
 }
 pub fn reset(&self){if let Ok(mut v)=self.views.lock(){v.clear()}}
 pub fn busy(&self,e:u32)->bool{self.views.lock().is_ok_and(|v|v.values().any(|p|p.target.id()==e))}
 pub fn closed(&self,event:&MenuClosedEvent){if let Ok(mut v)=self.views.lock(){if v.get(&event.uuid).is_some_and(|p|p.window==Some(event.window)){v.remove(&event.uuid);}}}
 pub fn interact(&self,side:HostSide,event:&EntityInteractEvent<'_>,ranged:&super::ranged_npc::RangedNpc)->Option<InteractionResult>{
  if let HostSide::Client(h)=side{return event.stack.is_some_and(|s|s.item().id(h)==VIEWER).then_some(InteractionResult::Consume)}
  let HostSide::Server(h)=side else{return None};if !event.stack.is_some_and(|s|s.item().id(h)==VIEWER){return None}
  let result=Some(InteractionResult::SuccessServer);let Some(p)=h.players().acting_player()else{return result};
  if !supports(event.kind)||event.entity<=0{let _=p.action_bar(h,Text::literal("此实体暂不支持安全的 NPC 背包查看"));return result}
  let Some(target)=h.entity(event.entity as u32).filter(|e|e.is_alive(h)==Some(true))else{return result};
  let (Some(uuid),Some(level),Some(at),Some(pos))=(target.uuid(h),target.level(h),target.position(h),p.entity().position(h))else{return result};
  if p.level(h)!=Some(level)||super::dist2(pos,at)>64.||!self.views.lock().is_ok_and(|v|v.len()<8&&!v.values().any(|v|v.uuid==uuid)){return result}
  if !ranged.pause(h,target){let _=p.action_bar(h,Text::literal("NPC 正在换装，请稍后再试"));return result}
  let ammo_moved=if super::ranged_npc::supports(event.kind){super::ranged_npc::migrate_bag(h,target)}else{true};
  let bow_moved=super::npc_bow::move_reserve_to_bag(h,target);
  let Some(key)=h.menu_keys().into_iter().find(|k|k.id(h)==MENU)else{return result};
  if let Ok(mut v)=self.views.lock(){v.insert(p.uuid(),View{target,uuid,level,last:at,window:None,menu:None});}else{return result}
  // Slots are empty until their actual storage is bound. On refusal close
  // immediately; never expose a copied inventory as a movable menu.
  let title=Text::translate(format!("entity.{}",event.kind.replace(':',".")),vec![]);
  let opened=p.open_mod_menu(h,key,title,Vec::new(),None,MenuReplace::CloseFirst);
  let Ok(Some(window))=opened else{if let Ok(mut v)=self.views.lock(){v.remove(&p.uuid());}return result};
  let places=(0..SLOTS).map(|slot|MenuSlotPlace::EntityItems{entity:target,slot}).collect::<Vec<_>>();
  if p.back_mod_menu_slots(h,window,places).is_err(){if let Some(m)=p.container_menu(h){let _=m.close_container(h);}if let Ok(mut v)=self.views.lock(){v.remove(&p.uuid());}return result}
  let menu=p.container_menu(h);if let Ok(mut v)=self.views.lock(){if let Some(a)=v.get_mut(&p.uuid()){a.window=Some(window);a.menu=menu;}}
  if !ammo_moved||!bow_moved{let _=p.action_bar(h,Text::literal("背包空间不足，暂保留原箭袋/备用弓，未复制或丢弃物品"));}result
 }
 pub fn tick(&self,h:&mut dyn ServerHost){
  let old=self.views.lock().map(|v|v.clone()).unwrap_or_default();
  for (u,v) in old{
   let p=h.players().server_players().into_iter().find(|p|p.uuid()==u);
   let target=h.entity(v.target.id()).filter(|e|e.known_uuid(h)==Some(v.uuid)&&e.is_alive(h)==Some(true)&&e.level(h)==Some(v.level));
   let valid=p.zip(target).and_then(|(p,e)|{
    if p.level(h)!=Some(v.level)||v.menu.is_none()||p.container_menu(h)!=v.menu{return None}
    let at=e.position(h)?;let pos=p.entity().position(h)?;if super::dist2(at,pos)>64.{return None}Some((p,e,at))
   });
   if let Some((_,e,at))=valid{if let Ok(mut state)=self.views.lock(){if let Some(view)=state.get_mut(&u){view.last=at}}
    if let Some(m)=h.mob(e){let _=m.stop(h);let _=m.set_target(h,None);}
   }else{if let Some(p)=p{if v.menu.is_some()&&p.container_menu(h)==v.menu{if let Some(m)=p.container_menu(h){let _=m.close_container(h);}}}if let Ok(mut state)=self.views.lock(){state.remove(&u);}}
  }
 }
}
pub fn drop_bag(h:&mut dyn ServerHost,e:&mut LivingDropsEvent<'_>){
 if !supports(e.kind)&&!super::combat_loot::supplies(e.kind)&&!super::npc_rods::supports(e.kind){return}let Some(target)=h.entity(e.entity)else{return};
 let (Some(level),Some(pos))=(target.level(h),target.position(h))else{return};if !matches!(level.game_rule(h,"minecraft:mob_drops"),Ok(Some(GameRuleValue::Bool(true)))){return}
 let Ok(Some(list))=BAG.get_existing(h,Holder::Entity(target.id()))else{return};let items=list.into_iter().take(BAG_SIZE).flatten().filter_map(|(r,n)|r.to_stack(n)).collect::<Vec<_>>();
 if e.drops.len()+items.len()>128||BAG.remove(h,Holder::Entity(target.id())).is_err(){return}
 for item in items{e.drops.push(ItemDrop::new(item,pos,[0.,0.12,0.],10));}
}
#[test]fn viewer_layout_has_six_equipment_and_twenty_seven_slots(){
 let s=layout();assert_eq!(s.slots.len(),SLOTS);assert!(s.slots.iter().all(Option::is_some));assert_eq!(s.slots[6].as_ref().unwrap().position,[8.,68.]);assert_eq!(s.slots[32].as_ref().unwrap().position,[152.,104.]);assert_eq!(s.inventory_y,140.);
 assert!(supports("annoying_villagers_nclr:steve"));assert!(!supports(super::elite_knocked::WARDEN));
}
