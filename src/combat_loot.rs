//! Finite, persistent combat supplies and actual enchanted equipment.
//! Vanilla real-player deaths are deliberately outside this module.
use mod_api::*;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Grade{Low,Mid,High}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct Profile{grade:Grade,villager:bool}
fn profile(k:&str)->Option<Profile>{
 let k=k.strip_prefix("annoying_villagers_nclr:")?;
 let (grade,villager)=match k{
 "villager_scout"|"bedrock_copper_scout"|"jev"|"animation_boop"=>(Grade::Low,true),
 "villager_scout_captain"|"villager_knight"|"red_villager_knight"|"green_villager_knight"|"blue_villager_knight"|"bedrock_iron_scout"|"bedrock_green_archer"|"animation_mustard"=>(Grade::Mid,true),
 "purple_villager_knight"|"bedrock_enchanted_blue_knight"|"animation_villager_king"=>(Grade::High,true),
 "player_low"=>(Grade::Low,false),
 "player_mid"|"animation_mrfudgemonkeyz"|"animation_grave"=>(Grade::Mid,false),
 "player_high"|"steve"|"angry_steve"|"alex"|"chris"=>(Grade::High,false),
 _=>return None};Some(Profile{grade,villager})
}
pub fn supplies(k:&str)->bool{profile(k).is_some()}
fn mix(v:u128)->u64{let mut r=(v as u64)^(v>>64)as u64;r=(r^(r>>30)).wrapping_mul(0xbf58476d1ce4e5b9);r=(r^(r>>27)).wrapping_mul(0x94d049bb133111eb);r^(r>>31)}
fn roll(seed:u64,i:u64,n:u32)->u32{let v=seed.wrapping_add(i.wrapping_mul(0x9e3779b97f4a7c15));(mix(v as u128)%u64::from(n.max(1)))as u32}
fn plan(p:Profile,seed:u64,has_bow:bool,has_ammo:bool)->Vec<(&'static str,u32)>{
 let (base,arrows,pearls,obsidian,emeralds,enchance,crystalchance,bowchance)=match p.grade{
  Grade::Low=>(1,6,1,1,2,2,8,25),Grade::Mid=>(2,10,2,3,4,12,35,65),Grade::High=>(3,16,3,6,7,45,75,100)};
 let mut v=vec![("minecraft:golden_apple",base+roll(seed,1,2)),("minecraft:ender_pearl",pearls+roll(seed,2,2)),("minecraft:obsidian",obsidian+roll(seed,3,3))];
 if p.villager||roll(seed,4,100)<50{v.push(("minecraft:emerald",emeralds+roll(seed,5,3)))}
 if !has_ammo{v.push(("minecraft:arrow",arrows+roll(seed,6,5)))}
 if !has_bow&&roll(seed,7,100)<bowchance{v.push(("minecraft:bow",1))}
 if roll(seed,8,100)<enchance{v.push(("minecraft:enchanted_golden_apple",1))}
 if roll(seed,9,100)<crystalchance{v.push(("minecraft:end_crystal",if p.grade==Grade::High{1+roll(seed,10,2)}else{1}))}
 v
}
fn enc(v:&u8)->Result<Compound,AttachmentError>{Ok(Compound::from([("version".into(),Tag::Byte(*v as i8))]))}
fn dec(v:&Compound)->Result<u8,AttachmentError>{match v.get(&"version".into()){Some(Tag::Byte(1))=>Ok(1),_=>Err(AttachmentError::Decode)}}
static SEEDED:AttachmentType<u8>=AttachmentType{namespace:"annoying_villagers_nclr",name:"combat_supplies_v1",default:||0,codec:Some(AttachmentCodec{encode:enc,decode:dec}),copy_on_death:false,sync:false};
fn amount(h:&mut dyn ServerHost,e:EntityRef,id:&str)->u32{
 let bag=super::inventory_viewer::bag(e);
 (0..bag.size(h)).filter_map(|i|bag.resource(h,i).filter(|r|r.item().id(h)==id).map(|_|bag.amount(h,i))).fold(0,u32::saturating_add)
}
pub fn has(h:&mut dyn ServerHost,e:EntityRef,id:&str)->bool{amount(h,e,id)>0}
pub fn ensure(h:&mut dyn ServerHost,e:EntityRef,k:&str){
 let Some(p)=profile(k)else{return};
 if super::animation_cast::summon_owner(h,e).is_some(){return}
 let holder=Holder::Entity(e.id());
 match SEEDED.get_existing(h,holder){Ok(Some(1))|Err(_)=>return,_=>{}}
 let Some(uuid)=e.uuid(h)else{return};
 let bow=super::npc_bow::has(h,e)||has(h,e,"minecraft:bow")||h.living(e).is_some_and(|l|[EquipmentSlot::MainHand,EquipmentSlot::OffHand].into_iter().any(|slot|l.equipment(h,slot).is_some_and(|s|s.item().id(h)=="minecraft:bow")));
 let ammo=has(h,e,"minecraft:arrow")||super::ranged_npc::remaining(h,e)>0;
 let entries=plan(p,mix(uuid),bow,ammo);
 let bag=super::inventory_viewer::bag(e);
 // An old full bag remains untouched. Partial insertion represents only the
 // actual free inventory space, and the marker prevents re-rolling it.
 let _=h.transaction(|h,tx|{
  for (id,n) in entries{let Some(mut stack)=super::make_stack(h,id)else{continue};
   if id=="minecraft:bow"{enchant_stack(h,&mut stack,grade(k),false)}
   let _=bag.insert_any(h,tx,&ItemResource::of(&stack),n);
  }
  if SEEDED.set(h,holder,1).is_err(){return Err(())}Ok(())
 });
}
pub fn take(h:&mut dyn ServerHost,e:EntityRef,id:&str)->Option<ItemStack>{
 let bag=super::inventory_viewer::bag(e);
 for i in 0..bag.size(h){
  let Some(r)=bag.resource(h,i).filter(|r|r.item().id(h)==id)else{continue};
  let stack=r.to_stack(1)?;
  if h.transaction(|h,tx|if bag.extract(h,tx,i,&r,1)==1{Ok(())}else{Err(())}).is_ok(){return Some(stack)}
 }
 None
}
pub fn refund(h:&mut dyn ServerHost,e:EntityRef,s:ItemStack){
 let bag=super::inventory_viewer::bag(e);let resource=ItemResource::of(&s);
 if h.transaction(|h,tx|if bag.insert_any(h,tx,&resource,1)==1{Ok(())}else{Err(())}).is_err(){let _=e.spawn_at_location(h,s,0.1);}
}
pub fn enchant_new(h:&dyn Host,k:&str,s:&mut ItemStack,armor:bool){enchant_stack(h,s,grade(k),armor);}
fn grade(k:&str)->i32{match profile(k).map(|p|p.grade){Some(Grade::Low)=>1,Some(Grade::Mid)=>2,_=>3}}
fn max_damage(h:&dyn Host,s:&ItemStack)->Option<u32>{
 let c=ComponentId::new("minecraft:max_damage")?;
 match ItemResource::of(s).value(h,&c)?{Tag::Int(n) if n>0=>Some(n as u32),Tag::Long(n) if n>0&&n<=u32::MAX as i64=>Some(n as u32),_=>None}
}
fn enchant_stack(h:&dyn Host,s:&mut ItemStack,level:i32,armor:bool){
 let id=s.item().id(h);
 if max_damage(h,s).is_none(){
  // Role-specific cosmetic helmets and held rare items still have a glint,
  // not a deliberately incompatible enchantment on an ordinary consumable.
  if armor||super::universal_guard::weapon(&id){let _=s.apply_components(&Compound::from([("minecraft:enchantment_glint_override".into(),Tag::Byte(1))]));}
  return
 }
 let existing=s.enchantments();
 let mut enc:Compound=existing.iter().map(|(id,n)|(id.as_str().into(),Tag::Int(*n as i32))).collect();
 let mut add=|id:&str,n:i32|{
  let key=id.into();
  let old=match enc.get(&key){Some(Tag::Int(v))=>*v,_=>0};
  if old<n{enc.insert(key,Tag::Int(n));}
 };
 add("minecraft:unbreaking",level);
 if armor{if !existing.iter().any(|(id,_)|matches!(id.as_str(),"minecraft:fire_protection"|"minecraft:blast_protection"|"minecraft:projectile_protection")){add("minecraft:protection",level);}}
 else if id=="minecraft:bow"{add("minecraft:power",level);}
 else if id=="minecraft:crossbow"{add("minecraft:quick_charge",level.min(3));}
 else if id.contains("trident")||id=="annoying_villagers_nclr:diamond_bolt"{add("minecraft:impaling",level);}
 else if super::universal_guard::weapon(&id)&&!id.ends_with("_pickaxe")&&!id.ends_with("_shovel")&&!id.ends_with("_hoe"){
  // Do not add incompatible Sharpness if the source already uses Smite or Bane.
  if !existing.iter().any(|(n,_)|n=="minecraft:smite"||n=="minecraft:bane_of_arthropods"){add("minecraft:sharpness",level);}
 }else if id.ends_with("_pickaxe")||id.ends_with("_shovel")||id.ends_with("_hoe"){add("minecraft:efficiency",level);}
 let _=s.apply_components(&Compound::from([("minecraft:enchantments".into(),Tag::Compound(enc))]));
}
const INIT:&str="av_npc_gear_enchanted_v1";
pub fn enchant_gear(h:&mut dyn ServerHost,e:EntityRef,k:&str){
 if !super::universal_guard::creature(k)||e.tags(h).is_none_or(|ts|ts.iter().any(|t|t==INIT)){return}
 let Some(l)=h.living(e)else{return};let mut any=false;
 for s in [EquipmentSlot::MainHand,EquipmentSlot::OffHand,EquipmentSlot::Head,EquipmentSlot::Chest,EquipmentSlot::Legs,EquipmentSlot::Feet]{
  let Some(mut stack)=l.equipment(h,s)else{continue};let old=stack.clone();
  enchant_stack(h,&mut stack,grade(k),!matches!(s,EquipmentSlot::MainHand|EquipmentSlot::OffHand));
  if stack!=old{if l.set_equipment(h,s,Some(stack)).ok()!=Some(true){continue}}
  any=true;
 }
 // Empty natural creatures must not acquire artificial gear.
 if any{let _=e.add_tag(h,INIT);}
}
// Durability rolls use the dying mob's level RNG; no player inventory is edited.
// A minimum of one remaining durability is necessary for unusually tiny items.
fn durability_bounds(max:u32)->(u32,u32){
 let lower=((u64::from(max)*10+99)/100).max(1).min(u64::from(max)) as u32;
 let upper=((u64::from(max)*30)/100).max(u64::from(lower)).min(u64::from(max)) as u32;
 (lower,upper)
}
fn remaining_damage(max:u32,roll:u32)->u32{
 let (lo,hi)=durability_bounds(max);
 max.saturating_sub(lo+roll%(hi.saturating_sub(lo)+1))
}
pub fn wear_stack(h:&mut dyn ServerHost,entity:Option<EntityRef>,k:&str,s:&mut ItemStack){
 if !k.starts_with("annoying_villagers_nclr:"){return}
 let Some(max)=max_damage(h,s)else{return};
 let id=s.item().id(h);let armor=matches!(id.rsplit('_').next(),Some("helmet"|"chestplate"|"leggings"|"boots"));
 let (lo,hi)=durability_bounds(max);let span=hi-lo+1;
 let roll=entity.and_then(|e|e.level(h)).and_then(|l|l.with_random(h,|r|r.next_int_bound(span.min(i32::MAX as u32) as i32).unwrap_or(0)as u32))
  .unwrap_or_else(||{let mut seed=entity.map_or(0,|e|u64::from(e.id()));for b in id.bytes(){seed=seed.wrapping_mul(131).wrapping_add(u64::from(b));}mix(seed as u128)as u32});
 enchant_stack(h,s,grade(k),armor);s.set_damage(remaining_damage(max,roll));
}
pub fn wear_drops(h:&mut dyn ServerHost,event:&mut LivingDropsEvent<'_>){
 if !event.kind.starts_with("annoying_villagers_nclr:"){return}
 let entity=h.entity(event.entity);
 for item in event.drops.iter_mut(){wear_stack(h,entity,event.kind,&mut item.stack);}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn loot_finite_and_grade_sensitive(){
  let high=profile("annoying_villagers_nclr:player_high").unwrap();let low=profile("annoying_villagers_nclr:villager_scout").unwrap();
  let mut has_ench=false;let mut has_crystal=false;
  for seed in 0..1000{
   let a=plan(high,seed,false,false);let b=plan(low,seed,false,false);
   assert!(a.iter().any(|(k,n)|*k=="minecraft:golden_apple"&&*n>=3));
   assert!(b.iter().any(|(k,n)|*k=="minecraft:emerald"&&*n>=2));
   assert!(a.iter().any(|(k,n)|*k=="minecraft:bow"&&*n==1));
   assert!(a.iter().all(|(_,n)|*n>0&&*n<=24));
   has_ench|=a.iter().any(|(k,_)|*k=="minecraft:enchanted_golden_apple");
   has_crystal|=a.iter().any(|(k,_)|*k=="minecraft:end_crystal");
   assert!(!plan(high,seed,true,true).iter().any(|(k,_)|matches!(*k,"minecraft:arrow"|"minecraft:bow")));
  }
  assert!(has_ench&&has_crystal);assert!(profile("minecraft:player").is_none());assert!(profile("minecraft:villager").is_none());
 }
 #[test]fn durability_ten_to_thirty_percent(){
  for max in [1,2,3,10,32,60,100,250,1561,3000]{let (lo,hi)=durability_bounds(max);for roll in 0..1000{let left=max-remaining_damage(max,roll);assert!(left>=lo&&left<=hi&&left>=1);}
   assert_eq!(max-remaining_damage(max,0),lo);assert_eq!(max-remaining_damage(max,hi-lo),hi);
   if max>=4{assert!(u64::from(lo)*100>=u64::from(max)*10&&u64::from(hi)*100<=u64::from(max)*30);}
  }
 }
}
