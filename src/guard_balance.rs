//! Stronger village combat ranks without adding attributes the villager template lacks.
use mod_api::*;
#[derive(Clone,Copy,Debug)]
pub struct Profile{pub hp:f64,pub armor:f64,pub toughness:f64,pub resistance:f64,pub speed:f64,pub damage:f32,pub delay:u64}
pub fn profile(k:&str)->Option<Profile>{
 let k=k.strip_prefix("annoying_villagers_nclr:")?;
 let (hp,armor,toughness,resistance,speed,damage,delay)=match k{
  "villager_scout"=>(32.,3.,0.,0.2,0.36,7.,20),
  "bedrock_copper_scout"=>(36.,3.,0.,0.25,0.36,8.,20),
  "bedrock_iron_scout"=>(42.,4.,0.,0.3,0.36,9.,20),
  "villager_scout_captain"=>(48.,5.,1.,0.35,0.37,11.,20),
  "bedrock_green_archer"=>(44.,4.,0.,0.25,0.34,7.,20),
  "villager_knight"|"red_villager_knight"=>(80.,5.,1.,0.45,0.34,13.,20),
  "blue_villager_knight"=>(86.,5.,1.,0.5,0.34,14.,20),
  "green_villager_knight"=>(92.,6.,1.5,0.55,0.34,15.,20),
  "purple_villager_knight"=>(100.,7.,2.,0.6,0.35,16.,15),
  "bedrock_enchanted_blue_knight"=>(112.,7.,2.,0.65,0.36,17.,15),
  _=>return None,
 };
 Some(Profile{hp,armor,toughness,resistance,speed,damage,delay})
}
pub fn ranged_bonus(k:&str)->f64{if k==super::bedrock_extras::ARCHER{1.75}else if profile(k).is_some(){if k.contains("knight"){1.5}else{1.0}}else{0.0}}
// Old loaded entities may carry their previous attribute bases in NBT. Do not
// replace their equipment or heal them; preserve health fraction once.
const TAG:&str="av_guard_balance_v48";
pub fn migrate(h:&mut dyn ServerHost,e:EntityRef,k:&str){
 let Some(p)=profile(k)else{return};
 if e.tags(h).is_none_or(|tags|tags.iter().any(|v|v==TAG)){return}
 let Some(l)=h.living(e)else{return};
 let old=l.health(h).zip(l.max_health(h));
 let mut ok=true;
 for (name,value) in [("minecraft:max_health",p.hp),("minecraft:armor",p.armor),("minecraft:armor_toughness",p.toughness),("minecraft:knockback_resistance",p.resistance),("minecraft:movement_speed",p.speed),("minecraft:follow_range",40.)]{
  ok&=l.set_attribute_base(h,name,value);
 }
 if let Some((hp,max))=old{if hp>0.&&max>0.{let max2=l.max_health(h).unwrap_or(p.hp as f32);let _=l.set_health(h,(hp/max).clamp(0.,1.)*max2);}}
 if ok{let _=e.add_tag(h,TAG);}
}
#[test]fn ranks_scale_without_unrelated_buffs(){
 let scout=profile("annoying_villagers_nclr:villager_scout").unwrap();
 let cap=profile("annoying_villagers_nclr:villager_scout_captain").unwrap();
 let knight=profile("annoying_villagers_nclr:red_villager_knight").unwrap();
 let elite=profile("annoying_villagers_nclr:purple_villager_knight").unwrap();
 assert!(scout.hp<cap.hp&&cap.hp<knight.hp&&knight.hp<elite.hp);
 assert!(scout.damage<cap.damage&&cap.damage<knight.damage&&knight.damage<elite.damage);
 assert_eq!(ranged_bonus("annoying_villagers_nclr:bedrock_green_archer"),1.75);assert_eq!(ranged_bonus("minecraft:skeleton"),0.0);
 assert!(profile("minecraft:villager").is_none()&&profile("annoying_villagers_nclr:blue_demon").is_none());
}
