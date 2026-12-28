//! Original HookGunItem/HookGunHookEntity gameplay (GPL-3.0,
//! d9aadbfe). No new key: sneak-use a single gun to bind/unbind the opposite
//! hand's supported item; use to launch or retrieve. Real registered projectiles,
//! native collisions, rope visuals and source motor constants.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::{Arc,Mutex}};
const GUN:&str="annoying_villagers_nclr:hook_gun";
pub(crate) const KIND:&str="annoying_villagers_nclr:hook_gun_hook";
const FX:&str="annoying_villagers_nclr:hook_gun_rope";
const BOUND:&str="av_hook_bound_item";
const TOKEN:&str="av_hook_launch_token";
// A native item_display has no inventory, pickup or collision damage. Its stack
// is purely visual and remains distinct from the real bound item in the gun.
const DISPLAY_KIND:&str="minecraft:item_display";
const DISPLAY_TAG:&str="av_hook_payload_v1_";
const MAX_HOOKS:usize=32;
const ROPE:f64=30.;
const DESPAWN:f64=42.;
const SPEED:f64=2.;
const RETURN:f64=2.4;
const MOTOR:f64=0.20;
const MAX_MOTOR:f64=4.;
const CLOSE:f64=2.35;
type V=[f64;3];
fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn mul(a:V,n:f64)->V{a.map(|v|v*n)}
fn dot(a:V,b:V)->f64{a.iter().zip(b).map(|(x,y)|x*y).sum()}
fn len(v:V)->f64{dot(v,v).sqrt()}
fn unit(v:V)->V{let n=len(v);if n>1e-6{mul(v,1./n)}else{[0.;3]}}
fn yaw(v:V,a:f64)->V{let (s,c)=a.to_radians().sin_cos();[v[0]*c-v[2]*s,v[1],v[0]*s+v[2]*c]}
fn pickaxe(id:&str)->bool{id.ends_with("_pickaxe")&&Identifier::parse_namespaced(id).is_some()}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Mode{Grapple,Snowball,Water,FireCharge,Flint,Shield,Weapon,Food,Armor,Egg,SpawnEgg,BoneMeal,Shears,Block,Potion,Bucket,FilledBucket}
fn mode(id:&str)->Option<Mode>{
 if pickaxe(id){return Some(Mode::Grapple)}
 Some(match id{"minecraft:snowball"=>Mode::Snowball,"minecraft:water_bucket"=>Mode::Water,"minecraft:bucket"=>Mode::Bucket,"minecraft:lava_bucket"|"minecraft:powder_snow_bucket"|"minecraft:cod_bucket"|"minecraft:salmon_bucket"|"minecraft:pufferfish_bucket"|"minecraft:tropical_fish_bucket"|"minecraft:axolotl_bucket"|"minecraft:tadpole_bucket"=>Mode::FilledBucket,"minecraft:fire_charge"=>Mode::FireCharge,"minecraft:flint_and_steel"=>Mode::Flint,"minecraft:shield"=>Mode::Shield,"minecraft:egg"|"minecraft:blue_egg"|"minecraft:brown_egg"=>Mode::Egg,"minecraft:bone_meal"=>Mode::BoneMeal,"minecraft:shears"=>Mode::Shears,_=>return None})
}
fn mode_for(h:&dyn Host,s:&ItemStack)->Option<Mode>{
 let id=s.item().id(h);
 if let Some(m)=mode(&id){return Some(m)}
 if spawn_egg_kind(h,s).is_some(){return Some(Mode::SpawnEgg)}
 let r=ItemResource::of(s);
 // Native weapon/tool component plus main-hand attack modifier supports
 // vanilla swords/axes/hoes/shovels and AV custom melee items, not bows.
 let melee=["_sword","_axe","_hoe","_shovel"].iter().any(|suffix|id.ends_with(suffix))
  ||["minecraft:weapon","minecraft:tool"].iter().any(|c|ComponentId::new(c).is_some_and(|k|r.value(h,&k).is_some()));
 if melee&&attack_modifiers(h,s).is_some(){return Some(Mode::Weapon)}
 if armor_slot(h,s).is_some(){return Some(Mode::Armor)}
 if potion_effects(h,s).is_some(){return Some(Mode::Potion)}
 if nutrition(h,s).is_some(){return Some(Mode::Food)}
 if block_to_place(h,s).is_some(){return Some(Mode::Block)}
 None
}
fn number(t:Option<&Tag>)->Option<f64>{match t?{Tag::Double(v)=>Some(f64::from_bits(*v)),Tag::Float(v)=>Some(f32::from_bits(*v)as f64),Tag::Byte(v)=>Some(*v as f64),Tag::Short(v)=>Some(*v as f64),Tag::Int(v)=>Some(*v as f64),Tag::Long(v)=>Some(*v as f64),_=>None}.filter(|x|x.is_finite())}
fn attack_modifiers(h:&dyn Host,s:&ItemStack)->Option<Vec<(String,f64)>>{
 let r=ItemResource::of(s);
 let tag=r.value(h,&ComponentId::new("minecraft:attribute_modifiers")?)?;
 let list=match tag{Tag::List(v)=>v,Tag::Compound(c)=>{let Tag::List(v)=c.get(&"modifiers".into())?else{return None};v.clone()},_=>return None};
 let mut result=Vec::new();
 for t in list{
  let Tag::Compound(c)=t else{continue};
  let name=|k:&str|match c.get(&k.into()){Some(Tag::String(v))=>Some(v.to_string_lossy()),_=>None};
  if name("type").as_deref()!=Some("minecraft:attack_damage"){continue}
  if name("slot").is_some_and(|v|!matches!(v.as_str(),"mainhand"|"main_hand"|"hand"|"any")){continue}
  let (Some(op),Some(n))=(name("operation"),number(c.get(&"amount".into())))else{continue};
  if matches!(op.as_str(),"add_value"|"add_multiplied_base"|"add_multiplied_total"){result.push((op,n));}
 }
 (!result.is_empty()).then_some(result)
}
fn source_damage(attrs:&[(String,f64)])->f64{
 let mut d=1.;for (operation,n) in attrs{match operation.as_str(){"add_value"=>d+=n,"add_multiplied_base"=>d+=d*n,"add_multiplied_total"=>d*=1.+n,_=>{}}}d
}
fn enchantment(s:&ItemStack,id:&str)->u32{s.enchantments().iter().find(|(k,_)|k==id).map(|(_,v)|(*v).min(255)).unwrap_or(0)}
fn weapon_damage(h:&dyn Host,s:&ItemStack,t:EntityRef)->Option<(f32,u32,u32,u32)>{
 let attrs=attack_modifiers(h,s)?;
 let mut d=source_damage(&attrs);
 let kind=super::kind_of(h,t)?;
 let sharp=enchantment(s,"minecraft:sharpness");if sharp>0{d+=0.5+0.5*sharp as f64;}
 if h.entity_type_in_tag(&kind,"minecraft:sensitive_to_smite"){d+=2.5*enchantment(s,"minecraft:smite")as f64;}
 let bane=if h.entity_type_in_tag(&kind,"minecraft:sensitive_to_bane_of_arthropods"){enchantment(s,"minecraft:bane_of_arthropods")}else{0};
 d+=2.5*bane as f64;
 Some((d.clamp(1.,2048.)as f32,enchantment(s,"minecraft:fire_aspect"),enchantment(s,"minecraft:knockback"),bane))
}
fn nutrition(h:&dyn Host,s:&ItemStack)->Option<f32>{
 let Tag::Compound(data)=ItemResource::of(s).value(h,&ComponentId::new("minecraft:food")?)?else{return None};
 number(data.get(&"nutrition".into())).filter(|n|*n>=0.).map(|n|n.clamp(1.,2048.)as f32)
}
fn food_effects(h:&dyn Host,s:&ItemStack)->usize{
 let Some(Tag::Compound(data))=ComponentId::new("minecraft:consumable").and_then(|c|ItemResource::of(s).value(h,&c))else{return 0};
 match data.get(&"on_consume_effects".into()){Some(Tag::List(v))=>v.len().min(32),_=>0}
}
fn armor_slot(h:&dyn Host,s:&ItemStack)->Option<EquipmentSlot>{
 let id=s.item().id(h);
 let (_,path)=id.split_once(':')?;
 // Actual wearable armor, not decorative heads, pumpkins or elytra.
 let suffix=["_helmet","_chestplate","_leggings","_boots"];
 if !suffix.iter().any(|v|path.ends_with(v)){return None}
 Some(match ItemResource::of(s).equippable_slot(h)?.as_str(){"head"=>EquipmentSlot::Head,"chest"=>EquipmentSlot::Chest,"legs"=>EquipmentSlot::Legs,"feet"=>EquipmentSlot::Feet,_=>return None})
}
fn armor_tag(slot:EquipmentSlot)->Option<&'static str>{
 Some(match slot{EquipmentSlot::Head=>"av_hook_equipped_head",EquipmentSlot::Chest=>"av_hook_equipped_chest",EquipmentSlot::Legs=>"av_hook_equipped_legs",EquipmentSlot::Feet=>"av_hook_equipped_feet",_=>return None})
}
fn armor_target(h:&dyn ServerHost,t:EntityRef,slot:EquipmentSlot)->bool{
 let Some(kind)=super::kind_of(h,t)else{return false};
 !matches!(kind.as_str(),"annoying_villagers_nclr:armored_herobrine"|super::blue_phase::BLUE|super::blue_sauces::BBQ)
 &&!super::null_weapons::is_weapon(&kind)&&!super::possession::corpse(&kind)&&!super::elite_knocked::controlled(&kind)
 &&h.living(t).is_some_and(|l|l.equipment(h,slot).is_none())
}
pub fn equipped_drop(h:&dyn ServerHost,e:&GetEquipmentDropChanceEvent<'_>)->bool{
 armor_tag(e.slot).is_some_and(|tag|h.entity(e.entity).is_some_and(|t|t.tags(h).is_some_and(|s|s.iter().any(|v|v==tag))))
}
fn spawn_egg_kind(h:&dyn Host,s:&ItemStack)->Option<String>{
 let id=s.item().id(h);let (ns,path)=id.split_once(':')?;let kind=path.strip_suffix("_spawn_egg")?;
 let r=ItemResource::of(s);
 // Source uses the egg's resolved entity type. Do not silently discard
 // arbitrary extra entity_data that this API cannot apply during spawn.
 let kind=match r.value(h,&ComponentId::new("minecraft:entity_data")?){
  Some(Tag::Compound(c))=>{if c.len()!=1{return None}match c.get(&"id".into()){Some(Tag::String(v))=>v.to_string_lossy(),_=>return None}},
  None=>format!("{ns}:{kind}"),_=>return None
 };
 if kind=="minecraft:player"||Identifier::parse_namespaced(&kind).is_none(){return None}
 h.entity_type_dimensions(&kind).map(|_|kind)
}
fn egg_count(a:u32,b:u32)->usize{if a%8!=0{0}else if b%32==0{4}else{1}}
fn face_valid(f:[i32;3])->bool{f.iter().all(|v|(-1..=1).contains(v))&&f.iter().map(|v|v.abs()).sum::<i32>()==1}
fn block_site(block:[i32;3],face:[i32;3])->Option<[i32;3]>{
 if !face_valid(face){return None}
 Some(std::array::from_fn(|i|block[i].saturating_add(face[i])))
}
fn summon_egg(h:&mut dyn ServerHost,p:PlayerRef,k:&Hook,hit:Hit,t:Option<EntityRef>){
 let Some(gun)=matching_gun(h,p,k)else{return};
 let Some(item)=bound(h,&gun).filter(|s|s.item().id(h)==k.tool)else{return};
 let Some(i)=slot(h,p,k.hand)else{return};
 let target=t.and_then(|t|t.position(h)).map(|v|v.map(|n|n.floor()as i32));
 let site=if let Some(site)=target{site}else{
  let b=hit.block;let solid=k.level.has_collisions(h,[b[0]as f64+0.01,b[1]as f64+0.01,b[2]as f64+0.01,b[0]as f64+0.99,b[1]as f64+0.99,b[2]as f64+0.99])!=Some(false);
  if solid{let Some(pos)=block_site(b,hit.face)else{return};pos}else{b}
 };
 if !k.level.is_loaded(h,site)||p.may_build(h)!=Some(true)||p.may_interact(h,site)!=Some(true)||p.may_use_item_at(h,site,BlockFace::Up,&item)!=Some(true){return}
 let at=[site[0]as f64+0.5,site[1]as f64,site[2]as f64+0.5];
 let creative=p.has_infinite_materials(h)==Some(true);
 if k.mode==Mode::SpawnEgg{
  let Some(kind)=spawn_egg_kind(h,&item)else{return};let Some(d)=h.entity_type_dimensions(&kind)else{return};let w=f64::from(d.width)*0.5;let y=f64::from(d.height);
  if !w.is_finite()||!y.is_finite()||w<=0.||y<=0.||k.level.has_collisions(h,[at[0]-w,at[1],at[2]-w,at[0]+w,at[1]+y,at[2]+w])!=Some(false){return}
  if !creative{let Some(next)=with_bound(h,&gun,None)else{return};if p.update_inventory_slot(h,i,next).is_err(){return}}
  if k.level.spawn_mob(h,&kind,at,SpawnReason::SpawnItemUse).is_none()&&!creative&&matching_gun(h,p,k).is_some(){let _=p.update_inventory_slot(h,i,gun);}
 }else{
  if !creative{let Some(next)=with_bound(h,&gun,None)else{return};if p.update_inventory_slot(h,i,next).is_err(){return}}
  let count=k.level.with_random(h,|r|{let a=r.next_int_bound(8).unwrap_or(1)as u32;if a==0{egg_count(0,r.next_int_bound(32).unwrap_or(1)as u32)}else{0}}).unwrap_or(0);
  let _=k.level.play_sound(h,"minecraft:entity.egg.throw",at,SoundSource::Players,0.5,0.5);
  for _ in 0..count{
   if let Some(baby)=k.level.spawn_mob(h,"minecraft:chicken",at,SpawnReason::Triggered){if !h.mob(baby).is_some_and(|m|m.set_baby(h,true)){let _=baby.discard(h);}}
  }
 }
}
fn simple_block(id:&str)->bool{
 let Some(n)=id.strip_prefix("minecraft:")else{return false};
 matches!(n,"stone"|"cobblestone"|"deepslate"|"cobbled_deepslate"|"dirt"|"coarse_dirt"|"grass_block"|"sandstone"|"red_sandstone"|"netherrack"|"end_stone"|"obsidian"|"crying_obsidian"|"glass"|"tinted_glass"|"bricks"|"stone_bricks"|"mossy_stone_bricks"|"cracked_stone_bricks"|"chiseled_stone_bricks"|"blackstone"|"polished_blackstone"|"polished_blackstone_bricks"|"basalt"|"polished_basalt"|"smooth_basalt"|"granite"|"diorite"|"andesite"|"polished_granite"|"polished_diorite"|"polished_andesite"|"calcite"|"tuff"|"dripstone_block"|"quartz_block"|"smooth_quartz"|"nether_bricks"|"red_nether_bricks"|"terracotta"|"clay"|"mud"|"packed_mud"|"mud_bricks"|"prismarine"|"dark_prismarine"|"prismarine_bricks"|"purpur_block"|"iron_block"|"gold_block"|"diamond_block"|"emerald_block"|"lapis_block"|"redstone_block"|"coal_block"|"netherite_block")||
 ["_planks","_wool","_concrete","_terracotta","_stained_glass","_log","_wood","_ore"].iter().any(|s|n.ends_with(s))
}
fn block_to_place(h:&dyn Host,s:&ItemStack)->Option<BlockState>{
 let b=h.item_block(s.item())?;
 let states=h.block_states();let id=states.name(b).ok()?;
 if !simple_block(id){return None}
 let state=BlockState::of(&h.block_states(),b,&[]).ok()?;
 (h.block_states().has_block_entity(state)==Some(false)).then_some(state)
}
fn face_from(f:[i32;3])->Option<BlockFace>{
 Some(match f{[0,-1,0]=>BlockFace::Down,[0,1,0]=>BlockFace::Up,[0,0,-1]=>BlockFace::North,[0,0,1]=>BlockFace::South,[-1,0,0]=>BlockFace::West,[1,0,0]=>BlockFace::East,_=>return None})
}
fn wear_tool(h:&mut dyn ServerHost,l:LevelRef,s:&ItemStack)->Option<Option<ItemStack>>{
 let max=number(ItemResource::of(s).value(h,&ComponentId::new("minecraft:max_damage")?).as_ref()).filter(|n|*n>0.&&*n<=u32::MAX as f64)?as u32;
 let unbreaking=enchantment(s,"minecraft:unbreaking");
 let wears=unbreaking==0||l.with_random(h,|r|r.next_int_bound((unbreaking+1)as i32).unwrap_or(0)==0).unwrap_or(true);
 let n=s.damage().saturating_add(u32::from(wears));if n>=max{return Some(None)}
 let mut s=s.clone();s.set_damage(n);Some(Some(s))
}
fn block_action(h:&mut dyn ServerHost,p:PlayerRef,k:&Hook,hit:Hit){
 let Some(g)=matching_gun(h,p,k)else{return};
 let Some(item)=bound(h,&g).filter(|s|s.item().id(h)==k.tool)else{return};
 let Some(i)=slot(h,p,k.hand)else{return};
 let l=k.level;let Some(face)=face_from(hit.face)else{return};
 if !l.is_loaded(h,hit.block)||p.may_build(h)!=Some(true)||p.may_interact(h,hit.block)!=Some(true)||p.may_use_item_at(h,hit.block,face,&item)!=Some(true){return}
 if matches!(k.mode,Mode::Water|Mode::Bucket|Mode::FilledBucket|Mode::FireCharge|Mode::Flint){native_block_use(h,p,k,hit,item);return}
 let creative=p.has_infinite_materials(h)==Some(true);let mut replacement=None;
 let mut placement=None;
 match k.mode{
  Mode::Block=>{
   let Some(state)=block_to_place(h,&item)else{return};
   let mut pos=hit.block;
   if !l.block_state(h,pos).is_some_and(|s|h.block_states().replaceable(s)==Some(true)){let Some(adj)=block_site(pos,hit.face)else{return};pos=adj}
   if !l.is_loaded(h,pos)||p.may_interact(h,pos)!=Some(true)||p.may_use_item_at(h,pos,face,&item)!=Some(true)||!l.fluid_state(h,pos).is_some_and(|f|f.is_empty())||!l.block_state(h,pos).is_some_and(|s|h.block_states().replaceable(s)==Some(true)&&h.block_states().has_block_entity(s)==Some(false)){return}
   let a=pos.map(f64::from);let b=a.map(|v|v+1.);
   if !l.entities_in(h,a,b).is_some_and(|es|es.into_iter().all(|e|e.id()==hit.projectile||super::kind_of(h,e).as_deref()==Some("minecraft:item"))){return}
   placement=Some((pos,state));
  }
  Mode::BoneMeal=>{},
  Mode::Shears=>{
   let Some(b)=l.block(h,hit.block)else{return};
   if h.block_in_tag(b,"minecraft:leaves")!=Some(true){return}
   let Some(next)=wear_tool(h,l,&item)else{return};replacement=next;
  }
  _=>return
 }
 if !creative{let Some(out)=with_bound(h,&g,replacement.as_ref())else{return};if p.update_inventory_slot(h,i,out).is_err(){return}}
 let ok=match k.mode{
  Mode::Block=>{
   let Some((pos,state))=placement else{return};
   let sound=h.block_states().sound(state);
   let ok=p.place_block(h,l,pos,state,true).is_ok();
   if ok{if let Some(s)=sound{let _=l.play_sound(h,&s.place,pos.map(|v|v as f64+0.5),SoundSource::Blocks,s.volume,s.pitch);}}
   ok
  }
  Mode::BoneMeal=>l.bone_meal(h,hit.block),
  Mode::Shears=>l.destroy_block_with_entity(h,hit.block,true,Some(p.entity()),Some(&item),false).ok().flatten().is_some(),
  _=>false
 };
 if !ok&&!creative&&matching_gun(h,p,k).is_some(){let _=p.update_inventory_slot(h,i,g);}
}
// Vanilla brewing facts from the installed NCLR 26.3 potion registry table.
// Base names, durations and amplifiers are kept consistent with the game.
fn vanilla_potion(id:&str)->Option<&'static [(&'static str,i32,i32)]>{
 Some(match id.strip_prefix("minecraft:").unwrap_or(id){
  "water"=>&[],
  "mundane"=>&[],
  "thick"=>&[],
  "awkward"=>&[],
  "night_vision"=>&[("minecraft:night_vision",3600,0)],
  "long_night_vision"=>&[("minecraft:night_vision",9600,0)],
  "invisibility"=>&[("minecraft:invisibility",3600,0)],
  "long_invisibility"=>&[("minecraft:invisibility",9600,0)],
  "leaping"=>&[("minecraft:jump_boost",3600,0)],
  "long_leaping"=>&[("minecraft:jump_boost",9600,0)],
  "strong_leaping"=>&[("minecraft:jump_boost",1800,1)],
  "fire_resistance"=>&[("minecraft:fire_resistance",3600,0)],
  "long_fire_resistance"=>&[("minecraft:fire_resistance",9600,0)],
  "swiftness"=>&[("minecraft:speed",3600,0)],
  "long_swiftness"=>&[("minecraft:speed",9600,0)],
  "strong_swiftness"=>&[("minecraft:speed",1800,1)],
  "slowness"=>&[("minecraft:slowness",1800,0)],
  "long_slowness"=>&[("minecraft:slowness",4800,0)],
  "strong_slowness"=>&[("minecraft:slowness",400,3)],
  "turtle_master"=>&[("minecraft:slowness",400,3),("minecraft:resistance",400,2)],
  "long_turtle_master"=>&[("minecraft:slowness",800,3),("minecraft:resistance",800,2)],
  "strong_turtle_master"=>&[("minecraft:slowness",400,5),("minecraft:resistance",400,3)],
  "water_breathing"=>&[("minecraft:water_breathing",3600,0)],
  "long_water_breathing"=>&[("minecraft:water_breathing",9600,0)],
  "healing"=>&[("minecraft:instant_health",1,0)],
  "strong_healing"=>&[("minecraft:instant_health",1,1)],
  "harming"=>&[("minecraft:instant_damage",1,0)],
  "strong_harming"=>&[("minecraft:instant_damage",1,1)],
  "poison"=>&[("minecraft:poison",900,0)],
  "long_poison"=>&[("minecraft:poison",1800,0)],
  "strong_poison"=>&[("minecraft:poison",432,1)],
  "regeneration"=>&[("minecraft:regeneration",900,0)],
  "long_regeneration"=>&[("minecraft:regeneration",1800,0)],
  "strong_regeneration"=>&[("minecraft:regeneration",450,1)],
  "strength"=>&[("minecraft:strength",3600,0)],
  "long_strength"=>&[("minecraft:strength",9600,0)],
  "strong_strength"=>&[("minecraft:strength",1800,1)],
  "weakness"=>&[("minecraft:weakness",1800,0)],
  "long_weakness"=>&[("minecraft:weakness",4800,0)],
  "luck"=>&[("minecraft:luck",6000,0)],
  "slow_falling"=>&[("minecraft:slow_falling",1800,0)],
  "long_slow_falling"=>&[("minecraft:slow_falling",4800,0)],
  "wind_charged"=>&[("minecraft:wind_charged",3600,0)],
  "weaving"=>&[("minecraft:weaving",3600,0)],
  "oozing"=>&[("minecraft:oozing",3600,0)],
  "infested"=>&[("minecraft:infested",3600,0)],
 _=>return None,
 })
}
#[derive(Clone,Debug,PartialEq)]
struct PotionEffect{id:String,ticks:i32,amp:i32,ambient:bool,particles:bool,icon:bool}
fn potion_effects(h:&dyn Host,s:&ItemStack)->Option<Vec<PotionEffect>>{
 let r=ItemResource::of(s);let item=s.item().id(h);
 let data=r.value(h,&ComponentId::new("minecraft:potion_contents")?);
 let (potion,custom)=match data{
  Some(Tag::String(id))=>(Some(id.to_string_lossy()),None),
  Some(Tag::Compound(c))=>{
   let potion=match c.get(&"potion".into()){Some(Tag::String(id))=>Some(id.to_string_lossy()),None=>None,_=>return None};
   let custom=match c.get(&"custom_effects".into()){Some(Tag::List(v))=>Some(v.clone()),None=>None,_=>return None};
   (potion,custom)
  }
  None if matches!(item.as_str(),"minecraft:splash_potion"|"minecraft:lingering_potion")=>(None,None),
  _=>return None,
 };
 let mut effects=Vec::new();
 if let Some(base)=potion{
  for (id,ticks,amp) in vanilla_potion(&base)?{
   if h.effect_key(id).is_none(){return None}
   effects.push(PotionEffect{id:(*id).to_owned(),ticks:*ticks,amp:*amp,ambient:false,particles:true,icon:true});
  }
 }
 if let Some(list)=custom{
  if list.len()>32{return None}
  for tag in list{
   let Tag::Compound(c)=tag else{return None};let Tag::String(id)=c.get(&"id".into())?else{return None};
   let id=Identifier::parse(&id.to_string_lossy()).ok()?.to_string();if h.effect_key(&id).is_none(){return None}
   let ticks=number(c.get(&"duration".into())).unwrap_or(0.) as i32;let amp=number(c.get(&"amplifier".into())).unwrap_or(0.)as i32;
   if ticks < -1||amp<0||amp>255{return None}
   let flag=|k:&str,default:bool|match c.get(&k.into()){Some(Tag::Byte(v))=>*v!=0,_=>default};
   let particles=flag("show_particles",true);effects.push(PotionEffect{id,ticks,amp,ambient:flag("ambient",false),particles,icon:flag("show_icon",particles)});
  }
 }
 if effects.is_empty()&&!matches!(item.as_str(),"minecraft:splash_potion"|"minecraft:lingering_potion"){return None}
 Some(effects)
}
fn instant_amount(damage:bool,amp:i32)->f32{(if damage{6u32}else{4u32}).saturating_mul(1u32<<amp.clamp(0,10))as f32}
fn apply_bound_potion(h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,projectile:Option<EntityRef>,effects:&[PotionEffect]){
 let Some(l)=h.living(t)else{return};let inverted=super::kind_of(h,t).is_some_and(|v|h.entity_type_in_tag(&v,"minecraft:inverted_healing_and_harm"));
 for e in effects{
  match e.id.as_str(){
   "minecraft:instant_damage"|"minecraft:instant_health"=>{let damage=(e.id=="minecraft:instant_damage")!=inverted;let n=instant_amount(damage,e.amp);if damage{let _=t.hurt(h,"minecraft:indirect_magic",n,projectile.or(Some(o)),Some(o));}else{let _=l.heal(h,n);}}
   "minecraft:saturation"=>{if let Some(p)=h.players().server_players().into_iter().find(|p|p.entity()==t){let _=p.feed(h,e.amp.saturating_add(1),1.);}}
   _=>{if let Some(key)=h.effect_key(&e.id){let _=l.add_effect(h,&ActiveEffect::new(key,e.ticks,e.amp,e.ambient,e.particles,e.icon));}}
  }
 }
 let _=t.play_sound(h,"minecraft:entity.splash_potion.break",0.8,1.);
}

fn face_vec(f:BlockFace)->[i32;3]{
 match f{BlockFace::Down=>[0,-1,0],BlockFace::Up=>[0,1,0],BlockFace::North=>[0,0,-1],BlockFace::South=>[0,0,1],BlockFace::West=>[-1,0,0],BlockFace::East=>[1,0,0],_=>[0,0,0]}
}
fn source_fluid(h:&dyn ServerHost,l:LevelRef,b:[i32;3])->bool{
 l.fluid_state(h,b).is_some_and(|f|f.is_source()&&(h.fluid_key("minecraft:water")==Some(f.fluid)||h.fluid_key("minecraft:lava")==Some(f.fluid)))
}
fn liquid_hit(h:&dyn ServerHost,k:&Hook,projectile:u32,a:V,b:V)->Option<Hit>{
 if k.mode!=Mode::Bucket||len(sub(a,b))>16.{return None}
 let v=k.level.clip(h,a,b,ClipBlock::Collider,ClipFluid::SourceOnly)?;
 if v.miss||v.world_border||!face_valid(face_vec(v.face))||!source_fluid(h,k.level,v.block){return None}
 Some(Hit{projectile,owner:k.id,entity:None,block:v.block,face:face_vec(v.face),at:v.location})
}
fn return_stack(h:&mut dyn ServerHost,p:PlayerRef,stack:ItemStack){
 if let Some(slot)=p.inventory_slots(h).and_then(|v|(0..36u32).find(|i|!v.iter().any(|(j,_)|i==j))){
  if p.set_inventory_slot(h,slot,Some(stack.clone())).is_ok(){return}
 }
 let _=p.entity().spawn_at_location(h,stack,0.1);
}
fn action_setup(item:ItemStack,point:V,normal:[i32;3],sneak:bool)->PlayerActionSetup{
 let n=normal.map(f64::from);let eye=add(point,mul(n,1.5));
 let yaw=if normal[1]!=0{0.}else{n[0].atan2(-n[2]).to_degrees()as f32};
 let pitch=match normal[1]{1=>90.,-1=>-90.,_=>0.};
 PlayerActionSetup::new(Some(item),eye,yaw,pitch,sneak)
}
/// Run the engine's native bucket or fire item interaction on a temporary,
/// connectionless in-game actor. Only the resulting real stack is returned,
/// preserving a bucketed mob's native NBT and exact durability. The real
/// player never teleports, changes hand, or borrows a copied survival item.
fn remote_use(h:&mut dyn ServerHost,p:PlayerRef,k:&Hook,action:PlayerAction,setup:PlayerActionSetup){
 let Some(g)=matching_gun(h,p,k)else{return};let Some(old)=bound(h,&g).filter(|s|s.item().id(h)==k.tool)else{return};
 let Some(i)=slot(h,p,k.hand)else{return};let creative=p.has_infinite_materials(h)==Some(true);
 let actor_id=0x61765f686f6f6b5f6163746f725f3031u128;
 if h.players().server_players().into_iter().any(|x|x.uuid()==actor_id){return}
 let Some(actor)=h.fake_player(k.level,actor_id,"AVHookUse")else{return};
 if !creative{
  let Some(out)=with_bound(h,&g,None)else{let _=actor.remove_fake(h);return};
  if p.update_inventory_slot(h,i,out).is_err(){let _=actor.remove_fake(h);return}
 }
 let result=actor.perform_action_scoped(h,action,setup);
 let _=actor.remove_fake(h);
 let Ok(mut result)=result else{
  if !creative{if matching_gun(h,p,k).is_none()||p.update_inventory_slot(h,i,g).is_err(){return_stack(h,p,old);}}
  return
 };
 // The scoped API returns what really remains even if a subsequent effect
 // was blocked; do not manufacture replacements from assumed outcomes.
 let mut held=result.held.take();
 if held.is_none()&&!result.other.is_empty(){held=Some(result.other.remove(0));}
 if creative{
  // Creative retains unconsumed tools, but a bucket may change its contents.
  if matches!(k.mode,Mode::Bucket|Mode::Water|Mode::FilledBucket){
   if let Some(s)=held.as_ref(){if s.count()==1{if let Some(next)=with_bound(h,&g,Some(s)){let _=p.update_inventory_slot(h,i,next);}}}
  }
  return
 }
 if let Some(s)=held.as_mut(){if s.count()>1{let mut extra=s.clone();if extra.set_count(s.count()-1).is_ok()&&s.set_count(1).is_ok(){result.other.push(extra);}}}
 let mut stored=false;
 if let Some(current)=matching_gun(h,p,k){if let Some(next)=with_bound(h,&current,held.as_ref()){stored=p.update_inventory_slot(h,i,next).is_ok();}}
 if !stored{if let Some(s)=held{return_stack(h,p,s);}}
 for stack in result.other{return_stack(h,p,stack);}
}
fn bucket_target(h:&dyn ServerHost,t:EntityRef)->bool{
 matches!(super::kind_of(h,t).as_deref(),Some("minecraft:cod"|"minecraft:salmon"|"minecraft:pufferfish"|"minecraft:tropical_fish"|"minecraft:axolotl"|"minecraft:tadpole"))
}
fn bucket_entity(h:&mut dyn ServerHost,p:PlayerRef,k:&Hook,t:EntityRef){
 if !bucket_target(h,t)||!super::skills::safe_target(h,t)||super::friends(h,p.entity(),t){return}
 let Some(g)=matching_gun(h,p,k)else{return};let Some(item)=bound(h,&g).filter(|s|s.item().id(h)=="minecraft:bucket")else{return};
 let Some(at)=t.position(h)else{return};let pos=at.map(|v|v.floor()as i32);
 if !k.level.is_loaded(h,pos)||p.may_build(h)!=Some(true)||p.may_interact(h,pos)!=Some(true)||p.may_use_item_at(h,pos,BlockFace::Up,&item)!=Some(true){return}
 let half=t.dimensions(h).map(|d|d[1]*0.5).unwrap_or(0.3);
 let point=add(at,[0.,half,0.]);let from=p.entity().position(h).unwrap_or(point);let d=sub(from,point);
 let face=if d[0].abs()>d[2].abs(){[if d[0]>=0.{1}else{-1},0,0]}else{[0,0,if d[2]>=0.{1}else{-1}]};
 let action=PlayerAction::InteractOn{hand:Hand::Main,target:t,location:[0.,half,0.]};
 remote_use(h,p,k,action,action_setup(item,point,face,false));
}
fn native_block_use(h:&mut dyn ServerHost,p:PlayerRef,k:&Hook,hit:Hit,item:ItemStack){
 let Some(face)=face_from(hit.face)else{return};let l=k.level;
 if k.mode==Mode::Bucket{
  if !source_fluid(h,l,hit.block){return}
 }else{
  let Some(old)=l.block_state(h,hit.block)else{return};
  let id=l.block(h,hit.block).map(|b|b.id(h)).unwrap_or_default();
  let igniter=matches!(k.mode,Mode::FireCharge|Mode::Flint);
  if igniter&&id=="minecraft:tnt"{
   // Native item action handles the game's TNT ignition and tool cost.
  }else{
   let Some(dest)=block_site(hit.block,hit.face)else{return};
   if !l.is_loaded(h,dest)||p.may_interact(h,dest)!=Some(true)||p.may_use_item_at(h,dest,face,&item)!=Some(true){return}
   let valid_block=simple_block(&id)||h.block_states().replaceable(old)==Some(true)||(!igniter&&l.block(h,hit.block).is_some_and(|b|h.block_in_tag(b,"minecraft:slabs")==Some(true)||h.block_in_tag(b,"minecraft:stairs")==Some(true)));
   if !valid_block||h.block_states().has_block_entity(old)!=Some(false){return}
   if !l.block_state(h,dest).is_some_and(|s|h.block_states().replaceable(s)==Some(true))||!l.fluid_state(h,dest).is_some_and(|f|f.is_empty()){return}
  }
 }
 let pt=hit.block.map(|x|f64::from(x)+0.5);let point=add(pt,mul(hit.face.map(f64::from),0.5));
 let igniter=matches!(k.mode,Mode::FireCharge|Mode::Flint);
 let action=if igniter{PlayerAction::UseOn{hand:Hand::Main,pos:hit.block,hit:BlockHit::new(point,hit.face,false)}}else{PlayerAction::UseItem{hand:Hand::Main}};
 remote_use(h,p,k,action,action_setup(item,point,hit.face,igniter));
}
fn gun(s:&ItemStack,h:&dyn Host)->bool{s.item().id(h)==GUN}
fn custom(h:&dyn Host,s:&ItemStack)->Compound{
 match ItemResource::of(s).value(h,&ComponentId::new("minecraft:custom_data").unwrap()){
  Some(Tag::Compound(d))=>d,_=>Compound::new()
 }
}
fn bound(h:&dyn Host,s:&ItemStack)->Option<ItemStack>{
 let data=custom(h,s);let Tag::Compound(v)=data.get(&BOUND.into())?else{return None};ItemStack::from_nbt(h,v)
}
fn with_bound(h:&dyn Host,s:&ItemStack,item:Option<&ItemStack>)->Option<ItemStack>{
 let mut out=s.clone();let mut d=custom(h,s);
 if let Some(item)=item{d.insert(BOUND.into(),Tag::Compound(item.to_nbt(h)?));}else{d.remove(&BOUND.into());}
 let mut patch=s.components().map(|v|v.as_nbt().clone()).unwrap_or_default();
 patch.insert("minecraft:custom_data".into(),Tag::Compound(d));out.set_components(patch).ok()?;Some(out)
}
fn held(h:&dyn ServerHost,p:PlayerRef,slot:u32)->Option<ItemStack>{p.inventory_slots(h)?.into_iter().find(|(i,_)|*i==slot).map(|(_,s)|s)}
fn slot(h:&dyn ServerHost,p:PlayerRef,hand:usize)->Option<u32>{if hand==0{p.selected_slot(h).filter(|i|*i<9).map(|i|i as u32)}else{Some(40)}}
fn hand_origin(h:&dyn ServerHost,o:EntityRef,hand:usize)->Option<V>{
 let eye=o.eye_position(h)?;let look=unit(o.view_vector(h)?);let side=unit([-look[2],0.,look[0]]);
 Some(add(add(add(eye,mul(look,0.45)),mul(side,if hand==0{0.35}else{-0.35})),[0.,-0.18,0.]))
}
fn msg(h:&mut dyn ServerHost,p:PlayerRef,text:impl AsRef<str>){let _=p.action_bar(h,Text::literal(text.as_ref()));}
/// Bind/remove the real tool stack atomically. No copy of a survival item
/// is created; if the previous item cannot be returned, the bind is refused.
fn bind(h:&mut dyn ServerHost,p:PlayerRef,hand:usize)->bool{
 let(Some(gs),Some(os))=(slot(h,p,hand),slot(h,p,1-hand))else{return false};
 let Some(g)=held(h,p,gs).filter(|s|gun(s,h))else{return false};
 let other=held(h,p,os);let previous=bound(h,&g);
 let mut new=other.clone();
 if let Some(s)=new.as_mut(){
  if mode_for(h,s).is_none(){msg(h,p,"当前支持镐、近战武器、盾牌、护甲、食物、蛋、雪球、骨粉、剪刀及普通方块");return true}
  if s.set_count(1).is_err(){return false}
 }else if previous.is_none(){msg(h,p,"另一只手持支持的道具，潜行右键绑定；普通右键发射");return true}
 let Some(updated)=with_bound(h,&g,new.as_ref())else{return false};
 let creative=p.has_infinite_materials(h)==Some(true);
 let mut rest=other.clone();
 if !creative{if let Some(s)=rest.as_mut(){if s.count()==1{rest=None}else{let _=s.set_count(s.count()-1);}}}
 let mut return_slot=None;
 if let Some(old)=previous{
  if rest.is_none(){rest=Some(old)}else{
   let items=p.inventory_slots(h).unwrap_or_default();
   let dest=(0..36u32).find(|i|*i!=gs&&*i!=os&&!items.iter().any(|(j,_)|i==j));
   let Some(dest)=dest else{msg(h,p,"背包空间不足，已保留原先绑定的道具");return true};
   return_slot=Some((dest,old));
  }
 }
 let ok=h.transaction(|h,_|{
  p.set_inventory_slot(h,gs,Some(updated)).map_err(|_|())?;
  p.set_inventory_slot(h,os,rest).map_err(|_|())?;
  if let Some((i,s))=return_slot{p.set_inventory_slot(h,i,Some(s)).map_err(|_|())?;}
  Ok::<(),()>(())
 }).is_ok();
 msg(h,p,if ok{if new.is_some(){"已绑定道具：普通右键发射/收回"}else{"已取回绑定道具"}}else{"绑定失败，原物品未改变"});
 if ok{let _=p.entity().play_sound(h,"minecraft:item.armor.equip_leather",0.7,1.2);}true
}
#[derive(Clone,Copy)]
enum Phase{Flight{id:u32,uuid:Option<u128>,until:u64},Anchor{block:[i32;3],until:u64},Returning}
#[derive(Clone)]
struct DisplayLink {id:u32,uuid:u128,stack:ItemStack,at:V,rotation:[f32;2]}
#[derive(Clone)]
struct Hook{owner:u128,id:u32,level:LevelRef,hand:usize,tool:String,mode:Mode,token:String,phase:Phase,pos:V,display:Option<DisplayLink>,display_retry_at:u64}
#[derive(Clone,Copy)]struct Hit{projectile:u32,owner:u32,entity:Option<u32>,block:[i32;3],face:[i32;3],at:V}
#[derive(Default)]struct State{hooks:Vec<Hook>,hits:VecDeque<Hit>,stale:VecDeque<u32>,now:u64}
#[derive(Clone,Debug)]struct RopeFrame{owner:u32,hand:u8,phase:u8,start:V,end:V,tool:String,projectile:u32}
impl RopeFrame{
 fn encode(&self)->Vec<u8>{
  let mut v=vec![self.hand,self.phase];v.extend(self.owner.to_le_bytes());
  for f in self.start.into_iter().chain(self.end){v.extend(f.to_le_bytes());}
  v.push(self.tool.len()as u8);v.extend(self.tool.as_bytes());v.extend(self.projectile.to_le_bytes());v
 }
 fn decode(b:&[u8])->Option<Self>{
  if b.len()<55||b[0]>1||b[1]>2{return None}
  let owner=u32::from_le_bytes(b[2..6].try_into().ok()?);if owner==0{return None}
  let f=|i:usize|f64::from_le_bytes(b[6+i*8..14+i*8].try_into().unwrap());
  let start=[f(0),f(1),f(2)];let end=[f(3),f(4),f(5)];
  let n=usize::from(b[54]);if n==0||n>100||!(b.len()==55+n||b.len()==59+n){return None}
  let tool=std::str::from_utf8(&b[55..55+n]).ok()?.to_owned();
  let projectile=if b.len()==59+n{u32::from_le_bytes(b[55+n..59+n].try_into().ok()?)}else{0};
  if Identifier::parse_namespaced(&tool).is_none()||start.into_iter().chain(end).any(|v|!v.is_finite()||v.abs()>30_000_100.)||len(sub(end,start))>DESPAWN+4.{return None}
  Some(Self{owner,hand:b[0],phase:b[1],start,end,tool,projectile})
 }
}
#[derive(Clone)]struct Visual{frame:RopeFrame,dim:String,tick:i64,stack:Option<ItemStack>,blockish:bool,sharp:bool}
#[derive(Default)]pub struct HookGun{state:Mutex<State>,visuals:Mutex<HashMap<(u32,u8),Visual>>}
fn current_gun(h:&dyn ServerHost,p:PlayerRef,hand:usize)->Option<ItemStack>{held(h,p,slot(h,p,hand)?).filter(|s|gun(s,h))}
fn token(h:&dyn Host,s:&ItemStack)->Option<String>{
 match custom(h,s).get(&TOKEN.into()){Some(Tag::String(s))=>Some(s.to_string_lossy()),_=>None}
}
fn stamp(h:&mut dyn ServerHost,p:PlayerRef,hand:usize,g:&ItemStack,t:&str)->bool{
 let mut s=g.clone();let mut data=custom(h,g);data.insert(TOKEN.into(),Tag::String(t.into()));
 s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(data))])).is_ok()
 &&slot(h,p,hand).is_some_and(|i|p.update_inventory_slot(h,i,s).is_ok())
}
fn matching_gun(h:&dyn ServerHost,p:PlayerRef,k:&Hook)->Option<ItemStack>{
 current_gun(h,p,k.hand).filter(|g|token(h,g).as_deref()==Some(k.token.as_str()))
}
fn actual_return_item(h:&dyn ServerHost,p:PlayerRef,k:&mut Hook){
 k.tool=matching_gun(h,p,k).and_then(|g|bound(h,&g)).map(|s|s.item().id(h)).unwrap_or_else(||"minecraft:air".to_owned());
}
fn projectile(h:&dyn ServerHost,id:u32,uuid:Option<u128>)->Option<EntityRef>{
 h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(KIND)&&uuid.is_none_or(|u|e.known_uuid(h)==Some(u)))
}
fn return_hook(h:&mut dyn ServerHost,hook:&mut Hook){
 if let Phase::Flight{id,uuid,..}=hook.phase{if let Some(e)=projectile(h,id,uuid){hook.pos=e.position(h).unwrap_or(hook.pos);let _=e.discard(h);}}
 hook.phase=Phase::Returning;
}
fn marker_tag(k:&Hook)->String{format!("{DISPLAY_TAG}{}",k.token)}
fn valid_display_tag(tag:&str)->bool{
 let Some(s)=tag.strip_prefix(DISPLAY_TAG)else{return false};
 let mut p=s.split(':');
 let Some(owner)=p.next()else{return false};let Some(tick)=p.next()else{return false};let Some(hand)=p.next()else{return false};
 owner.len()==32&&u128::from_str_radix(owner,16).is_ok_and(|v|v!=0)&&tick.parse::<u64>().is_ok()&&matches!(hand,"0"|"1")&&p.next().is_none()
}
fn is_payload_marker(h:&dyn Host,e:EntityRef,tag:&str)->bool{
 super::kind_of(h,e).as_deref()==Some(DISPLAY_KIND)&&e.tags(h).is_some_and(|tags|tags.iter().any(|t|t==tag&&valid_display_tag(t)))
}
fn resolve_display(h:&dyn ServerHost,k:&Hook,l:&DisplayLink)->Option<EntityRef>{
 let tag=marker_tag(k);
 h.entity(l.id).filter(|e|e.known_uuid(h)==Some(l.uuid)&&e.level(h)==Some(k.level)&&is_payload_marker(h,*e,&tag))
}
fn discard_display(h:&mut dyn ServerHost,k:&mut Hook){
 if let Some(l)=k.display.take(){if let Some(e)=resolve_display(h,k,&l){let _=e.discard(h);}}
}
fn cancel_hook(h:&mut dyn ServerHost,k:&mut Hook){return_hook(h,k);discard_display(h,k);}
/// Orient the visible payload along the rope; keep an anchored item slightly
/// outside the solid face rather than concealing it inside the block.
fn display_pose(start:V,end:V,anchored:bool)->(V,[f32;2]){
 let d=sub(end,start);let dir=if len(d)>1e-6{unit(d)}else{[0.,0.,1.]};
 let at=if anchored{sub(end,mul(dir,0.17))}else{end};
 let yaw=(-dir[0].atan2(dir[2])).to_degrees()as f32;
 let pitch=(-dir[1].atan2(dir[0].hypot(dir[2]))).to_degrees()as f32;
 (at,[yaw,pitch])
}
fn item_transform(mode:Option<Mode>)->Transformation{
 let rotation=match mode{
  Some(Mode::Shield)=>[0.,1.,0.,0.],
  Some(Mode::Grapple|Mode::Weapon)=>{let (s,c)=(22.5f32.to_radians()).sin_cos();[0.,0.,s,c]},
  _=>[0.,0.,0.,1.],
 };
 Transformation{scale:[0.75;3],right_rotation:rotation,..Transformation::IDENTITY}
}
fn make_display(h:&mut dyn ServerHost,k:&Hook,stack:&ItemStack,at:V,rotation:[f32;2])->Option<DisplayLink>{
 if !k.level.is_loaded(h,at.map(|v|v.floor()as i32)){return None}
 let dim=k.level.dimension().id(h)?;let tag=marker_tag(k);
 if !valid_display_tag(&tag){return None}
 // Tag at creation, before publishing the visual stack, so even a crash
 // between summon and configuration cannot leave a collectible item or an
 // unidentifiable display in a world save. The join hook removes stale tags.
 let nbt=Compound::from([
  ("Tags".into(),Tag::List(vec![Tag::String(tag.as_str().into())])),
  ("NoGravity".into(),Tag::Byte(1)),("Invulnerable".into(),Tag::Byte(1)),
 ]);
 let id=h.summon(&dim,DISPLAY_KIND,at,nbt)?;
 let e=h.entity(id)?;
 let Some(uuid)=e.uuid(h)else{let _=e.discard(h);return None};
 if !is_payload_marker(h,e,&tag){let _=e.discard(h);return None}
 let Some(d)=h.display(e)else{let _=e.discard(h);return None};
 let transform=item_transform(mode_for(h,stack));
 if !d.set_item_context(h,ItemDisplayContext::Fixed) ||
    !d.set_transformation(h,transform) ||
    d.set_item(h,Some(stack.clone())).ok()!=Some(true) ||
    !e.teleport_to(h,at,Some(rotation)){
  let _=e.discard(h);return None
 }
 let _=d.set_teleport_duration(h,2);
 let _=d.set_width(h,1.5);let _=d.set_height(h,1.5);
 Some(DisplayLink{id,uuid,stack:stack.clone(),at,rotation})
}
fn update_display(h:&mut dyn ServerHost,p:PlayerRef,k:&mut Hook,now:u64){
 if matches!(k.phase,Phase::Flight{..}){discard_display(h,k);return}
 let Some(stack)=matching_gun(h,p,k).and_then(|g|bound(h,&g)).filter(|s|s.item().id(h)==k.tool)else{discard_display(h,k);return};
 if stack.item().id(h)=="minecraft:air"{discard_display(h,k);return}
 let Some(start)=hand_origin(h,p.entity(),k.hand)else{discard_display(h,k);return};
 let (at,rotation)=display_pose(start,k.pos,matches!(k.phase,Phase::Anchor{..}));
 if !k.level.is_loaded(h,at.map(|v|v.floor()as i32)){discard_display(h,k);return}
 if let Some(mut l)=k.display.take(){
  if let Some(e)=resolve_display(h,k,&l){
   let mut ok=true;
   if stack!=l.stack{
    let transform=item_transform(mode_for(h,&stack));
    ok=h.display(e).is_some_and(|d|d.set_item(h,Some(stack.clone())).ok()==Some(true)&&d.set_transformation(h,transform));
    if ok{l.stack=stack.clone();}
   }
   if ok&&(super::dist2(l.at,at)>0.000001||l.rotation!=rotation){
    ok=e.teleport_to(h,at,Some(rotation));if ok{l.at=at;l.rotation=rotation;}
   }
   if ok{k.display=Some(l);return}
   let _=e.discard(h);
  }
 }
 if now<k.display_retry_at{return}
 k.display_retry_at=now.saturating_add(8);
 k.display=make_display(h,k,&stack,at,rotation);
}
fn launch(h:&mut dyn ServerHost,p:PlayerRef,hand:usize,tool:&ItemStack,angle:f64,now:u64)->Option<Hook>{
 let o=p.entity();let level=o.level(h)?;let l=h.living(o)?;
 let gun_stack=current_gun(h,p,hand)?;let mode=mode_for(h,tool)?;
 if p.has_infinite_materials(h)!=Some(true){
  let max=ItemResource::of(&gun_stack).value(h,&ComponentId::new("minecraft:max_damage")?);
  if let Some(Tag::Int(n))=max{if n>0&&gun_stack.damage_component().unwrap_or(0).saturating_add(1)>=n as u32{msg(h,p,"钩爪枪耐久不足，请先取回绑定道具再修理");return None}}
 }
 let token=format!("{:032x}:{now}:{hand}",p.uuid());
 if !stamp(h,p,hand,&gun_stack,&token){return None}
 let id=Identifier::parse_namespaced(KIND)?;
 let ammo=super::make_stack(h,"annoying_villagers_nclr:hook_gun_hook_ammo")?;
 let origin=hand_origin(h,o,hand)?;let dir=unit(yaw(o.view_vector(h)?,angle));
 let extra=o.velocity(h).map(|v|dot(v,dir).max(0.).min(4.)).unwrap_or(0.);
 let proj=h.spawn_projectile_from_rotation(l,&id,&ammo,0.,SPEED as f32,0.)?.entity();
 let _=proj.teleport_to(h,origin,None);let _=proj.set_velocity(h,mul(dir,SPEED+extra));
 if let Some(l)=h.living(o){let _=l.swing(h,if hand==0{Hand::Main}else{Hand::Off},true);if p.has_infinite_materials(h)!=Some(true){let _=l.hurt_and_break(h,if hand==0{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand},1);}}
 Some(Hook{owner:p.uuid(),id:o.id(),level,hand,tool:tool.item().id(h),mode,token,phase:Phase::Flight{id:proj.id(),uuid:proj.known_uuid(h),until:now+if mode==Mode::Grapple{60}else{80}},pos:origin,display:None,display_retry_at:0})
}
/// Resolve source entity interactions only after verifying the exact launching
/// gun is still held. Consume/replace the binding before the effect, restoring
/// it on a refused native shield hit. Block actions are intentionally deferred.
fn item_hit(h:&mut dyn ServerHost,p:PlayerRef,k:&Hook,t:EntityRef,projectile:Option<EntityRef>){
 let o=p.entity();
 if t==o||t.level(h)!=Some(k.level)||!super::skills::safe_target(h,t)||h.living(t).is_none(){return}
 if super::friends(h,o,t)&&!matches!(k.mode,Mode::Snowball|Mode::Water|Mode::Armor|Mode::Food|Mode::Potion){return}
 let Some(g)=matching_gun(h,p,k)else{return};
 let Some(mut item)=bound(h,&g).filter(|s|s.item().id(h)==k.tool)else{return};
 let Some(i)=slot(h,p,k.hand)else{return};
 let food=if k.mode==Mode::Food{
   let Some(n)=nutrition(h,&item)else{return};
   let Some(kind)=super::kind_of(h,t)else{return};
   Some((n,h.entity_type_in_tag(&kind,"minecraft:inverted_healing_and_harm"),food_effects(h,&item)))
 }else{None};
 let armor=if k.mode==Mode::Armor{let Some(s)=armor_slot(h,&item).filter(|s|armor_target(h,t,*s))else{return};Some(s)}else{None};
 let potion=if k.mode==Mode::Potion{let Some(v)=potion_effects(h,&item)else{return};Some(v)}else{None};
 let source_item=item.clone();
 let weapon=if k.mode==Mode::Weapon{let Some(v)=weapon_damage(h,&item,t)else{return};Some(v)}else{None};
 let mut replacement=None;
 match k.mode{
  Mode::Grapple|Mode::Egg|Mode::SpawnEgg|Mode::BoneMeal|Mode::Block|Mode::Bucket|Mode::FilledBucket=>return,
  Mode::Snowball|Mode::FireCharge|Mode::Food|Mode::Armor|Mode::Potion=>{},
  Mode::Water=>{
   let end=h.effect_key("annoying_villagers_nclr:end_fire_contact").zip(h.living(t)).is_some_and(|(e,l)|l.effect(h,e).is_some_and(|v|v.duration!=0));
   if end||t.fire_ticks(h).unwrap_or(0)<=0{return}
   replacement=super::make_stack(h,"minecraft:bucket");if replacement.is_none(){return}
  }
  Mode::Shield|Mode::Flint|Mode::Weapon|Mode::Shears=>{
   let max=number(ItemResource::of(&item).value(h,&ComponentId::new("minecraft:max_damage").unwrap()).as_ref()).filter(|n|*n>0.&&*n<=u32::MAX as f64).map(|v|v as u32);
   if let Some(max)=max{let unbreaking=enchantment(&item,"minecraft:unbreaking");
    let wears=unbreaking==0||k.level.with_random(h,|r|r.next_int_bound((unbreaking+1)as i32).unwrap_or(0)==0).unwrap_or(true);
    let n=item.damage().saturating_add(u32::from(wears));if n<max{item.set_damage(n);replacement=Some(item);}
   }else if k.mode==Mode::Weapon{replacement=Some(item)}else{return}
  }
 }
 let creative=p.has_infinite_materials(h)==Some(true);
 if !creative{let Some(next)=with_bound(h,&g,replacement.as_ref())else{return};if p.update_inventory_slot(h,i,next).is_err(){return}}
 let ok=match k.mode{
  Mode::Snowball=>{let _=t.set_remaining_fire_ticks(h,0);super::story::effect(h,t,"minecraft:slowness",100,1);let _=t.play_sound(h,"minecraft:entity.snowball.throw",0.8,0.75);true}
  Mode::Water=>{let ok=t.set_remaining_fire_ticks(h,0);let _=t.play_sound(h,"minecraft:item.bucket.empty",0.8,1.);ok}
  Mode::FireCharge|Mode::Flint=>{let ok=t.set_remaining_fire_ticks(h,160);let _=t.play_sound(h,if k.mode==Mode::Flint{"minecraft:item.flintandsteel.use"}else{"minecraft:item.firecharge.use"},1.,1.);ok}
  Mode::Shield=>{let ok=t.hurt(h,"minecraft:thrown",15.,projectile.or(Some(o)),Some(o))==Some(true);if ok{let _=t.play_sound(h,"annoying_villagers_nclr:blade_hit",0.8,0.95);}ok}
  Mode::Weapon=>{
   let Some((damage,fire,knock,bane))=weapon else{return};
   let ok=t.hurt(h,"minecraft:thrown",damage,projectile.or(Some(o)),Some(o))==Some(true);
   if ok{
    if fire>0{let _=t.set_remaining_fire_ticks(h,(fire*80)as i32);}
    if knock>0{if let (Some(a),Some(b))=(o.position(h),t.position(h)){let dir=unit([b[0]-a[0],0.,b[2]-a[2]]);let _=t.push(h,add(mul(dir,0.5*knock.min(10)as f64),[0.,0.15,0.]));}}
    if bane>0{let ticks=k.level.with_random(h,|r|20+r.next_int_bound((bane*10)as i32).unwrap_or(0)).unwrap_or(20);super::story::effect(h,t,"minecraft:slowness",ticks,3);}
    let _=t.play_sound(h,"annoying_villagers_nclr:blade_clash",0.8,1.);
   }ok
  }
  Mode::Food=>{
   let Some((n,inverted,effects))=food else{return};let Some(l)=h.living(t)else{return};
   if inverted{let _=t.hurt(h,"minecraft:magic",n,None,None);}else{let _=l.heal(h,n);for idx in 0..effects{let _=l.apply_consume_effect(h,&source_item,idx);}}
   let _=t.play_sound(h,"minecraft:entity.generic.eat",0.8,1.);true
  }
  Mode::Armor=>{
   let Some(slot)=armor else{return};let Some(l)=h.living(t)else{return};
   let ok=armor_target(h,t,slot)&&l.set_equipment(h,slot,Some(source_item)).ok()==Some(true);
   if ok&&h.mob(t).is_some(){if let Some(tag)=armor_tag(slot){let _=t.add_tag(h,tag);}}ok
  }
  Mode::Shears=>h.mob(t).is_some_and(|m|m.shear(h)),
  Mode::Potion=>{let Some(effects)=potion else{return};apply_bound_potion(h,o,t,projectile,&effects);true},
  Mode::Grapple|Mode::Egg|Mode::SpawnEgg|Mode::BoneMeal|Mode::Block|Mode::Bucket|Mode::FilledBucket=>false,
 };
 if !ok&&!creative&&matching_gun(h,p,k).is_some(){let _=p.update_inventory_slot(h,i,g);}
}
fn motor(mut motion:V,eye:V,anchors:&[V],collision:bool)->V{
 let mut pull=[0.;3];let count=anchors.len().max(1)as f64;let mut close=false;
 for a in anchors{
  let delta=sub(*a,eye);let d=len(delta);if d<1e-6{continue}
  let dir=mul(delta,1./d);
  if d<=CLOSE{close=true}else{pull=add(pull,mul(dir,MOTOR/count));}
  if d>ROPE{let outward=dot(motion,mul(dir,-1.));if outward>0.{motion=add(motion,mul(dir,outward));}
   pull=add(pull,mul(dir,((d-ROPE)*0.1).min(0.45)));
  }
 }
 if close&&collision{let mut v=mul(motion,0.25);if v[1].abs()<0.18{v[1]=0.}return v}
 let n=len(pull);if n>1e-6{let dir=mul(pull,1./n);let max=(MAX_MOTOR-dot(motion,dir)).max(0.);motion=add(motion,mul(dir,n.min(max)));}motion
}
impl HookGun{
 pub fn register(self:&Arc<Self>,r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(FX.into()),Some(self.clone()));}
 pub fn hears(&self)->bool{self.state.lock().is_ok_and(|s|!s.hooks.is_empty()||!s.stale.is_empty())}
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}self.clear_visuals();}
 pub fn clear_visuals(&self){if let Ok(mut v)=self.visuals.lock(){v.clear();}}
 pub fn stopping(&self,h:&mut dyn ServerHost){
  let hooks=self.state.lock().map(|mut s|std::mem::take(&mut s.hooks)).unwrap_or_default();
  for mut k in hooks{cancel_hook(h,&mut k);}
  self.reset();
 }
 pub fn join(&self,h:&dyn ServerHost,e:&EntityJoinLevelEvent<'_>)->bool{
  if !e.loaded_from_disk{return false}
  if e.kind==DISPLAY_KIND{
   // A display can be saved if the chunk unloaded before cleanup. Cancel
   // only the markers this feature names, never any other user's displays.
   return h.entity(e.entity).is_some_and(|v|v.tags(h).is_some_and(|tags|tags.iter().any(|t|valid_display_tag(t))));
  }
  if e.kind==KIND{if let Ok(mut s)=self.state.lock(){if s.stale.len()<128{s.stale.push_back(e.entity);}}}
  false
 }
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>,stun:&super::rig_stun::Stuns)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h=&mut **h;
  let p=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)?;
  let main=current_gun(h,p,0);let off=current_gun(h,p,1);
  let hand=if e.click.stack.item().id(h)==GUN{if e.click.hand==Hand::Main{0}else{1}}else if off.is_some()&&e.click.hand==Hand::Main{1}else{return None};
  if main.is_none()&&off.is_none(){return None}
  *e.cancellation_result=InteractionResult::SuccessServer;
  let o=p.entity();if p.game_mode(h)==Some(GameMode::Spectator){return Some(Flow::Cancel)}
  let (now,mut prior)=if let Ok(mut s)=self.state.lock(){let now=s.now;let mut out=Vec::new();let old=std::mem::take(&mut s.hooks);for v in old{if v.owner==p.uuid(){out.push(v)}else{s.hooks.push(v)}}(now,out)}else{return Some(Flow::Cancel)};
  if !prior.is_empty(){
   for v in &mut prior{return_hook(h,v);}
   if let Ok(mut s)=self.state.lock(){s.hooks.extend(prior);}
   let _=o.play_sound(h,"minecraft:item.crossbow.loading_end",0.8,1.2);return Some(Flow::Cancel)
  }
  if stun.player_locked(h,o)||p.has_item_cooldown(h,GUN)==Some(true){return Some(Flow::Cancel)}
  let sneak=o.is_shift_key_down(h)==Some(true);
  let double=main.is_some()&&off.is_some();
  if sneak&&!double{let _=bind(h,p,hand);return Some(Flow::Cancel)}
  let items=[main,off];
  let mut tools:Vec<(usize,ItemStack)>=Vec::new();
  for (i,s) in items.iter().enumerate(){
   if !double&&i!=hand{continue}
   if let Some(tool)=s.as_ref().and_then(|s|bound(h,s)).filter(|s|mode_for(h,s).is_some()){tools.push((i,tool));}
  }
  if tools.is_empty(){msg(h,p,"钩爪枪：另一只手持支持道具，潜行右键绑定");return Some(Flow::Cancel)}
  if !self.state.lock().is_ok_and(|s|s.hooks.len()+tools.len()<=MAX_HOOKS){msg(h,p,"当前钩爪数量已达上限");return Some(Flow::Cancel)}
  let dual=tools.len()==2;
  let mut hooks=Vec::new();
  for (i,tool) in tools{let a=if dual{(if sneak{10.}else{20.})*if i==0{1.}else{-1.}}else{0.};
   if let Some(hook)=launch(h,p,i,&tool,a,now){hooks.push(hook);}
  }
  if !hooks.is_empty(){if let Ok(mut s)=self.state.lock(){s.hooks.extend(hooks);}let _=p.set_item_cooldown(h,GUN,8);let _=o.play_sound(h,"minecraft:entity.arrow.shoot",0.9,1.35);}
  Some(Flow::Cancel)
 }
 pub fn impact(&self,_h:&mut dyn ServerHost,e:&mut ProjectileImpactEvent<'_>)->Flow{
  if e.kind!=KIND{return Flow::Continue}
  if let Ok(mut s)=self.state.lock(){if s.hits.len()<MAX_HOOKS&&!s.hits.iter().any(|v|v.projectile==e.projectile){s.hits.push_back(Hit{projectile:e.projectile,owner:e.owner,entity:e.entity,block:e.block,face:e.face,at:e.at});}}
  Flow::Cancel // Hooking yanks/attaches, never does the snowball's damage.
 }
 fn visualize(h:&mut dyn ServerHost,o:EntityRef,hook:&Hook){
  let Some(start)=hand_origin(h,o,hook.hand)else{return};
  let f=RopeFrame{owner:o.id(),hand:hook.hand as u8,phase:match hook.phase{Phase::Flight{..}=>0,Phase::Anchor{..}=>1,Phase::Returning=>2},start,end:hook.pos,tool:hook.tool.clone(),projectile:match hook.phase{Phase::Flight{id,..}=>id,_=>0}};
  let b=f.encode();if RopeFrame::decode(&b).is_none(){return}
  let id=PayloadId(FX.into());for p in h.players().server_players().into_iter().take(16){
   if p.level(h)==Some(hook.level)&&p.entity().position(h).is_some_and(|at|super::dist2(at,start)<=48.*48.){let _=p.send_payload(h,&id,PayloadBytes(b.clone()));}
  }
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64){
  let (mut hooks,hits,stale)=if let Ok(mut s)=self.state.lock(){s.now=now;(std::mem::take(&mut s.hooks),s.hits.drain(..).collect::<Vec<_>>(),s.stale.drain(..).collect::<Vec<_>>())}else{return};
  for id in stale{if !hooks.iter().any(|v|matches!(v.phase,Phase::Flight{id:i,..} if i==id)){if let Some(e)=projectile(h,id,None){let _=e.discard(h);}}}
  for hit in hits{
   let Some(hook)=hooks.iter_mut().find(|v|matches!(v.phase,Phase::Flight{id,..} if id==hit.projectile)&&v.id==hit.owner)else{if let Some(e)=projectile(h,hit.projectile,None){let _=e.discard(h);}continue};
   let proj=if let Phase::Flight{id,uuid,..}=hook.phase{projectile(h,id,uuid)}else{None};
   let hit=if hit.entity.is_none(){liquid_hit(h,hook,hit.projectile,hook.pos,hit.at).unwrap_or(hit)}else{hit};
   hook.pos=hit.at;
   let valid=h.player(hook.owner).filter(|p|p.entity().id()==hook.id&&p.level(h)==Some(hook.level)&&p.game_mode(h)!=Some(GameMode::Spectator)&&p.entity().is_alive(h)==Some(true)&&matching_gun(h,*p,hook).is_some());
   if valid.is_none(){if let Some(e)=proj{let _=e.discard(h);}hook.phase=Phase::Returning;continue}
   if hook.mode!=Mode::Grapple{
    let p=valid.unwrap();let t=hit.entity.and_then(|id|h.entity(id));
    if matches!(hook.mode,Mode::SpawnEgg|Mode::Egg){
     if t.is_none_or(|t|t!=p.entity()&&super::skills::safe_target(h,t)&&!super::friends(h,p.entity(),t)){summon_egg(h,p,hook,hit,t);}
    }else if let Some(t)=t{if hook.mode==Mode::Bucket{bucket_entity(h,p,hook,t);}else{item_hit(h,p,hook,t,proj);}}else if hit.entity.is_none(){block_action(h,p,hook,hit);}
    if let Some(e)=proj{let _=e.discard(h);}
    actual_return_item(h,p,hook);hook.phase=Phase::Returning;continue
   }
   if let Some(e)=proj{let _=e.discard(h);}
   let Some(o)=h.entity(hook.id).filter(|e|e.known_uuid(h)==Some(hook.owner)&&e.level(h)==Some(hook.level))else{hook.phase=Phase::Returning;continue};
   if let Some(t)=hit.entity.and_then(|id|h.entity(id)).filter(|t|*t!=o&&!super::friends(h,o,*t)&&super::skills::safe_target(h,*t)){
    if let(Some(at),Some(pos))=(o.eye_position(h),t.position(h)){
     let half=t.dimensions(h).map(|v|v[1]*0.5).unwrap_or(0.9);
     let mut pull=mul(sub(at,add(pos,[0.,half,0.])),0.40);pull[1]=pull[1].min(1.2);let n=pull[0].hypot(pull[2]);if n>4.{pull[0]*=4./n;pull[2]*=4./n;}
     let v=add(t.velocity(h).unwrap_or([0.;3]),pull);
     if let Some(p)=h.players().server_players().into_iter().find(|p|p.entity()==t){let _=p.set_velocity(h,v);}else{let _=t.set_velocity(h,v);}
     let _=t.reset_fall_distance(h);
    }
    hook.phase=Phase::Returning;
   }else if hit.entity.is_none()&&hook.level.is_loaded(h,hit.block){
    let delay=hook.level.with_random(h,|r|r.next_int_bound(21).unwrap_or(0)as u64).unwrap_or(0);
    hook.phase=Phase::Anchor{block:hit.block,until:now+30+delay};
   }else{hook.phase=Phase::Returning;}
  }
  let mut active:HashMap<u128,(PlayerRef,Vec<V>)>=HashMap::new();
  hooks.retain_mut(|hook|{
   let Some(p)=h.player(hook.owner).filter(|p|p.entity().id()==hook.id&&p.level(h)==Some(hook.level)&&p.game_mode(h)!=Some(GameMode::Spectator))else{cancel_hook(h,hook);return false};
   let o=p.entity();
   if o.is_alive(h)!=Some(true)||matching_gun(h,p,hook).is_none()||(!matches!(hook.phase,Phase::Returning)&&current_gun(h,p,hook.hand).and_then(|s|bound(h,&s)).is_none_or(|s|s.item().id(h)!=hook.tool)){cancel_hook(h,hook);return false}
   let Some(eye)=o.eye_position(h)else{cancel_hook(h,hook);return false};
   match hook.phase{
    Phase::Flight{id,uuid,until}=>{
     if let Some(e)=projectile(h,id,uuid){
      let prior=hook.pos;hook.pos=e.position(h).unwrap_or(hook.pos);
      if let Some(hit)=liquid_hit(h,hook,id,prior,hook.pos){
       block_action(h,p,hook,hit);return_hook(h,hook);hook.pos=hit.at;actual_return_item(h,p,hook);
      }
      if let Some(v)=e.velocity(h){let _=e.set_velocity(h,[v[0],v[1]+0.01,v[2]]);}
      if now>=until||len(sub(hook.pos,eye))>DESPAWN{return_hook(h,hook);}
     }else{hook.phase=Phase::Returning;}
    }
    Phase::Anchor{block,until}=>{
     let valid=hook.level.is_loaded(h,block)&&hook.level.block(h,block).is_some_and(|b|!matches!(b.id(h).as_str(),"minecraft:air"|"minecraft:cave_air"|"minecraft:void_air"|"minecraft:water"|"minecraft:lava"));
     let line=hook.level.clip(h,eye,hook.pos,ClipBlock::Collider,ClipFluid::None).is_some_and(|v|v.miss||v.block==block);
     if !valid||!line||now>=until||len(sub(eye,hook.pos))>DESPAWN{hook.phase=Phase::Returning;}
     else{active.entry(hook.owner).or_insert_with(||(p,Vec::new())).1.push(hook.pos);}
    }
    Phase::Returning=>{
     let Some(dest)=hand_origin(h,o,hook.hand)else{cancel_hook(h,hook);return false};let dir=sub(dest,hook.pos);let d=len(dir);
     if d<=0.55{discard_display(h,hook);return false}
     hook.pos=add(hook.pos,mul(unit(dir),RETURN.min(d)));
    }
   }
   if len(sub(hook.pos,eye))>DESPAWN+4.{cancel_hook(h,hook);return false}
   update_display(h,p,hook,now);
   if now%2==0{Self::visualize(h,o,hook);}true
  });
  for (_, (p,anchors)) in active{
   let o=p.entity();let Some(eye)=o.eye_position(h)else{continue};
   let velocity=o.velocity(h).unwrap_or([0.;3]);
   let v=motor(velocity,eye,&anchors,o.on_ground(h)==Some(true));
   let _=p.set_velocity(h,v);let _=o.reset_fall_distance(h);
  }
  if let Ok(mut s)=self.state.lock(){s.hooks.extend(hooks);}
 }
 pub fn draw(&self,h:&dyn ClientHost,e:&mut RenderLevelStageEvent<'_>){
  if e.stage!=RenderLevelStage::AfterLevel{return}
  let Some(dim)=h.local_player().and_then(|p|p.level(h)).and_then(|l|l.dimension().id(h))else{return};
  let now=e.view.game_time;let mut lines=Vec::new();
  if let Ok(mut map)=self.visuals.lock(){
   map.retain(|_,v|v.dim==dim&&now>=v.tick&&now-v.tick<7);
   for v in map.values().take(MAX_HOOKS){
    let f=&v.frame;if super::dist2(f.start,e.view.camera)>48.*48.{continue}
    lines.push(WorldLine::new(f.start,f.end,0xff453b34,1.8,WorldDepth::Tested));
   }
  }
  let use_now=e.draw.usage();lines.truncate(use_now.line_capacity.saturating_sub(use_now.lines)as usize);if !lines.is_empty(){let _=e.draw.lines(&lines);}
 }
}
impl IPayloadHandler for HookGun{
 fn handle(&self,b:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
  let Some(f)=RopeFrame::decode(&b.0)else{return Ok(())};
  let(Ok(p),Ok(h))=(c.player(),c.client_host())else{return Ok(())};
  let Some(l)=p.level(h)else{return Ok(())};let Some(tick)=l.game_time(h)else{return Ok(())};let Some(dim)=l.dimension().id(h)else{return Ok(())};
  if !p.entity().position(h).is_some_and(|at|super::dist2(at,f.start)<=64.*64.){return Ok(())}
  let stack=super::make_stack(h,&f.tool);let blockish=stack.as_ref().is_some_and(|s|h.item_block(s.item()).is_some());let sharp=stack.as_ref().and_then(|s|mode_for(h,s)).is_some_and(|m|matches!(m,Mode::Grapple|Mode::Weapon));
  if let Ok(mut map)=self.visuals.lock(){map.retain(|_,v|v.dim==dim&&tick>=v.tick&&tick-v.tick<7);let key=(f.owner,f.hand);if map.len()<MAX_HOOKS||map.contains_key(&key){map.insert(key,Visual{frame:f,dim,tick,stack,blockish,sharp});}}
  Ok(())
 }
}
#[test]fn source_double_hook_motor_and_packet(){
 let v=motor([0.;3],[0.;3],&[[10.,0.,0.]],false);assert!((v[0]-0.2).abs()<1e-9);
 let v=motor([0.;3],[0.;3],&[[10.,0.,0.],[0.,0.,10.]],false);assert_eq!(v,[0.1,0.,0.1]);
 assert!(motor([4.,0.,0.],[0.;3],&[[10.,0.,0.]],false)[0]<=4.);
 assert!(motor([-1.,0.,0.],[0.;3],&[[35.,0.,0.]],false)[0]>0.);
 assert!((yaw([0.,0.,1.],20.)[0].abs()-20f64.to_radians().sin()).abs()<1e-9);
 let f=RopeFrame{owner:1,hand:0,phase:1,start:[0.;3],end:[30.,0.,0.],tool:"minecraft:iron_pickaxe".into(),projectile:5};
 assert!(RopeFrame::decode(&f.encode()).is_some());let mut bad=f.clone();bad.end[0]=100.;assert!(RopeFrame::decode(&bad.encode()).is_none());
}

#[test]fn original_item_binding_modes(){
 assert_eq!(mode("minecraft:diamond_pickaxe"),Some(Mode::Grapple));
 assert_eq!(mode("minecraft:water_bucket"),Some(Mode::Water));
 assert_eq!(mode("minecraft:snowball"),Some(Mode::Snowball));
 assert_eq!(mode("minecraft:fire_charge"),Some(Mode::FireCharge));
 assert_eq!(mode("minecraft:flint_and_steel"),Some(Mode::Flint));
 assert_eq!(mode("minecraft:shield"),Some(Mode::Shield));
 assert_eq!(mode("minecraft:bucket"),Some(Mode::Bucket));
 assert_eq!(mode("minecraft:chest"),None);
 for tool in ["minecraft:snowball","minecraft:water_bucket","minecraft:shield"]{
  let f=RopeFrame{owner:1,hand:1,phase:2,start:[0.;3],end:[4.,0.,0.],tool:tool.into(),projectile:0};
  assert_eq!(RopeFrame::decode(&f.encode()).unwrap().tool,tool);
 }
}

#[test]fn source_hook_weapon_components(){
 assert_eq!(source_damage(&[("add_value".to_owned(),6.)]),7.);
 assert_eq!(source_damage(&[("add_value".to_owned(),5.),("add_multiplied_base".to_owned(),0.5),("add_multiplied_total".to_owned(),0.25)]),11.25);
 assert_eq!(number(Some(&Tag::Double(3.5f64.to_bits()))),Some(3.5));
 assert_eq!(number(Some(&Tag::Double(f64::NAN.to_bits()))),None);
}

#[test]fn source_hook_armor_marks(){
 for s in [EquipmentSlot::Head,EquipmentSlot::Chest,EquipmentSlot::Legs,EquipmentSlot::Feet]{assert!(armor_tag(s).is_some());}
 assert!(armor_tag(EquipmentSlot::MainHand).is_none());
}

#[test]fn source_egg_probability_and_faces(){
 assert_eq!((0..8).map(|a|egg_count(a,1)).sum::<usize>(),1);
 assert_eq!((0..32).map(|b|egg_count(0,b)).sum::<usize>(),35);
 assert_eq!(block_site([1,2,3],[0,1,0]),Some([1,3,3]));
 assert!(block_site([1,2,3],[1,1,0]).is_none());
}

/// Draw the actual registered item stack at the native projectile entity,
/// rather than exposing the internal ammo's fixed diamond-pickaxe model.
/// Native interpolated yaw/pitch and age are passed by the entity renderer.
impl EntityRenderer for HookGun{
 fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
  let v=self.visuals.lock().ok().and_then(|m|m.values().find(|v|v.frame.phase==0&&v.frame.projectile==e.id).cloned());
  let Some(v)=v else{return Ok(())};let Some(stack)=v.stack else{return Ok(())};
  d.push();d.scale([0.8;3]);
  d.rotate_about([0.,1.,0.],-e.yaw,[0.;3]);d.rotate_about([1.,0.,0.],e.pitch,[0.;3]);
  if v.frame.tool=="minecraft:shield"{d.rotate_about([0.,1.,0.],180.,[0.;3]);}
  else if v.sharp{d.rotate_about([0.,0.,1.],45.,[0.;3]);}
  else if !v.blockish{d.rotate_about([0.,0.,1.],e.age*32.,[0.;3]);}
  let _=d.item(&stack,ItemDisplayContext::Fixed,None,e.id as i32);d.pop();Ok(())
 }
}
#[test]fn projectile_payload_compatible(){
 let f=RopeFrame{owner:1,hand:0,phase:0,start:[0.;3],end:[3.,0.,0.],tool:"minecraft:iron_sword".into(),projectile:42};
 let mut b=f.encode();assert_eq!(RopeFrame::decode(&b).unwrap().projectile,42);b.truncate(b.len()-4);assert_eq!(RopeFrame::decode(&b).unwrap().projectile,0);
}

#[test]fn source_safe_remote_place(){
 for id in ["minecraft:stone","minecraft:oak_planks","minecraft:diamond_block","minecraft:red_concrete","minecraft:oak_log"]{assert!(simple_block(id));}
 for id in ["minecraft:chest","minecraft:oak_door","minecraft:water","minecraft:tnt","minecraft:sand","minecraft:torch","othermod:red_wool"]{assert!(!simple_block(id));}
 assert_eq!(face_from([0,0,-1]),Some(BlockFace::North));assert_eq!(face_from([0,0,0]),None);
}

#[test]fn original_potion_facts(){
 assert_eq!(vanilla_potion("minecraft:strong_healing"),Some(&[("minecraft:instant_health",1,1)][..]));
 assert_eq!(vanilla_potion("long_turtle_master").unwrap().len(),2);
 assert_eq!(vanilla_potion("long_swiftness").unwrap()[0].1,9600);
 assert_eq!(instant_amount(false,1),8.);assert_eq!(instant_amount(true,1),12.);
 assert!(vanilla_potion("unknown:thing").is_none());
}

#[test]fn bucket_modes_and_native_face(){
 assert_eq!(mode("minecraft:bucket"),Some(Mode::Bucket));
 assert_eq!(mode("minecraft:water_bucket"),Some(Mode::Water));
 assert_eq!(mode("minecraft:axolotl_bucket"),Some(Mode::FilledBucket));
 assert_eq!(face_vec(BlockFace::Up),[0,1,0]);
 assert_eq!(face_vec(BlockFace::West),[-1,0,0]);
}

#[test]fn payload_marker_only_matches_our_explicit_owner_tick_hand(){
 let tag=format!("{DISPLAY_TAG}{:032x}:17:0",123u128);
 assert!(valid_display_tag(&tag));
 for bad in ["av_eye_pillar_v1_abc","av_hook_payload_v1_abc:17:0",
             "av_hook_payload_v1_00000000000000000000000000000000:17:1",
             "av_hook_payload_v1_00000000000000000000000000000001:17:3",
             "av_hook_payload_v1_00000000000000000000000000000001:-1:0",
             "av_hook_payload_v1_00000000000000000000000000000001:17:0:extra"]{
  assert!(!valid_display_tag(bad),"{bad}");
 }
}
#[test]fn payload_rotation_is_finite_and_anchor_is_outside_surface(){
 let (a,r)=display_pose([0.,5.,0.],[10.,5.,0.],true);
 assert!((a[0]-9.83).abs()<1e-8);assert_eq!(a[1],5.);assert!(r.iter().all(|x|x.is_finite()));
 let (b,_)=display_pose([0.,5.,0.],[10.,5.,0.],false);assert_eq!(b,[10.,5.,0.]);
 let (c,r)=display_pose([1.,2.,3.],[1.,2.,3.],false);assert_eq!(c,[1.,2.,3.]);assert!(r.iter().all(|x|x.is_finite()));
 assert_eq!(item_transform(Some(Mode::Shield)).scale,[0.75;3]);
 assert_ne!(item_transform(Some(Mode::Weapon)).right_rotation,Transformation::IDENTITY.right_rotation);
}
