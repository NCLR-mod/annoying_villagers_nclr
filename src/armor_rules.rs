//! Native source armor stats live in the item registry. Special worn-armor
//! behavior is explicit and journaled: no blanket defense/toughness inflation.
use mod_api::*;
const BLUE:&str="annoying_villagers_nclr:blue_demon_chestplate";
const HHEAD:&str="annoying_villagers_nclr:herobrine_obsidian_diamond_helmet";
const HCHEST:&str="annoying_villagers_nclr:herobrine_obsidian_diamond_chestplate";
const FIX:[(&str,&str);5]=[
 ("annoying_villagers_nclr:villager_scout_helmet_fix","annoying_villagers_nclr:villager_scout_helmet"),
 ("annoying_villagers_nclr:red_villager_knight_helmet_fix","annoying_villagers_nclr:red_villager_knight_helmet"),
 ("annoying_villagers_nclr:blue_villager_knight_helmet_fix","annoying_villagers_nclr:blue_villager_knight_helmet"),
 ("annoying_villagers_nclr:green_villager_knight_helmet_fix","annoying_villagers_nclr:green_villager_knight_helmet"),
 ("annoying_villagers_nclr:purple_villager_knight_helmet_fix","annoying_villagers_nclr:purple_villager_knight_helmet"),
];
fn fix(k:&str)->Option<&'static str>{FIX.iter().find(|(id,_)|*id==k).map(|(_,id)|*id)}
pub fn is_fix(k:&str)->bool{fix(k).is_some()}
fn preserved(s:&ItemStack)->Compound{
 s.components().map(|c|c.as_nbt().iter().filter(|(k,_)|matches!(k.to_string_lossy().as_str(),"minecraft:custom_name"|"minecraft:item_name"|"minecraft:lore"|"minecraft:enchantments"|"minecraft:custom_data"|"minecraft:repair_cost"|"minecraft:enchantment_glint_override")).map(|(k,v)|(k.clone(),v.clone())).collect()).unwrap_or_default()
}
fn damage_range(max:u32)->(u32,u32){(max/3,(max*3/4).max(max/3+1))}
fn blocked(head:&str,chest:&str)->&'static [EquipmentSlot]{
 if chest==BLUE{&[EquipmentSlot::Head,EquipmentSlot::Legs,EquipmentSlot::Feet]}
 else if head==HHEAD||chest==HCHEST{&[EquipmentSlot::Legs,EquipmentSlot::Feet]}
 else{&[]}
}
pub fn tick(h:&mut dyn ServerHost,p:PlayerRef,now:u64){
 let o=p.entity();let Some(l)=h.living(o)else{return};let Some(level)=p.level(h)else{return};
 // Original five NPC-only visual helmets turn into their real player armor
 // with source random damage on first inventory tick. Preserve user custom
 // metadata but never copy inherited fix-item properties over the actual armor.
 for (slot,old) in p.inventory_slots(h).unwrap_or_default(){
  let Some(id)=fix(&old.item().id(h))else{continue};if old.count()!=1{continue}
  let Some(mut new)=super::make_stack(h,id)else{continue};let (a,b)=damage_range(275);let n=level.with_random(h,|r|a+r.next_int_bound((b-a)as i32).unwrap_or(0)as u32).unwrap_or(a);
  new.set_damage(n);if new.apply_components(&preserved(&old)).is_ok(){let _=p.update_inventory_slot(h,slot,new);}
 }
 let head=l.equipment(h,EquipmentSlot::Head).map(|s|s.item().id(h)).unwrap_or_default();let chest=l.equipment(h,EquipmentSlot::Chest).map(|s|s.item().id(h)).unwrap_or_default();
 let slots=blocked(&head,&chest);let mut moving=Vec::new();for &slot in slots{if let Some(s)=l.equipment(h,slot){moving.push((slot,s));}}
 if !moving.is_empty(){
  // Source ejects incompatible armor. Here we do the same actual unequip
  // into the player's own backpack instead of spawning risky loose drops.
  // It is one transaction for the whole group; a full bag leaves it intact.
  let success=h.transaction(|h,tx|{
   for (slot,s) in &moving{
    let resource=ItemResource::of(s);let mut left=s.count();let source=ItemPlace::Equipment{entity:o.id(),slot:*slot};
    if source.extract(h,tx,&resource,left)!=left{return Err(())}
    for i in 0..36{left-=ItemPlace::PlayerSlot{player:p.uuid(),slot:i}.insert(h,tx,&resource,left);if left==0{break}}
    if left!=0{return Err(())}
   }Ok(())
  }).is_ok();
  if !success&&now%100==0{let _=p.action_bar(h,Text::literal("专属护甲需卸下冲突装备；背包已满，未丢弃任何物品"));}
 }
 if [EquipmentSlot::Head,EquipmentSlot::Chest,EquipmentSlot::Legs,EquipmentSlot::Feet].into_iter().any(|s|l.equipment(h,s).is_some_and(|s|s.item().id(h).starts_with("annoying_villagers_nclr:emerald_"))){super::story::effect(h,o,"minecraft:jump_boost",100,1);}
}
#[test]fn source_armor_exclusivity_and_fix(){assert_eq!(damage_range(275),(91,206));assert_eq!(fix("annoying_villagers_nclr:blue_villager_knight_helmet_fix"),Some("annoying_villagers_nclr:blue_villager_knight_helmet"));assert_eq!(blocked("",BLUE).len(),3);assert_eq!(blocked(HHEAD,"").len(),2);assert!(blocked("","").is_empty());}
