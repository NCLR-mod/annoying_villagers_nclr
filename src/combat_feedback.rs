//! Keep vanilla creatures/shield users unchanged. Override only the mod's
//! converted template sounds, using original authorized discrete hit/clash SFX.
use mod_api::*;
const HIT:&str="annoying_villagers_nclr:blade_hit";
pub fn template_hurt(sound:&str)->bool{
 matches!(sound,"minecraft:entity.villager.hurt"|"minecraft:entity.zombie.hurt"|"minecraft:entity.zombie_villager.hurt")
}
fn mod_creature(h:&dyn Host,e:EntityRef)->bool{
 super::kind_of(h,e).is_some_and(|kind|kind.starts_with("annoying_villagers_nclr:")&&h.living(e).is_some())
}
pub fn relevant(sound:&str)->bool{template_hurt(sound)||sound=="minecraft:item.shield.block"}
pub fn entity(h:&dyn Host,e:EntityRef,sound:&mut Identifier)->Option<Flow>{
 let name=sound.to_string();
 if !relevant(&name)||!mod_creature(h,e){return None}
 if name=="minecraft:item.shield.block"{
  // The actual block hook already schedules exactly one original sword clang.
  return Some(Flow::Cancel)
 }
 if let Ok(id)=Identifier::parse(HIT){*sound=id;}
 Some(Flow::Continue)
}
pub fn position(h:&dyn Host,l:LevelRef,p:[f64;3],sound:&mut Identifier)->Option<Flow>{
 if !relevant(&sound.to_string()){return None}
 // Select the closest exact emitter; never blanket-replace a nearby vanilla
 // villager, zombie or player's actual shield.
 let mut nearest=None;let mut distance=0.0324;
 for e in l.entities_in(h,p.map(|x|x-0.18),p.map(|x|x+0.18)).unwrap_or_default().into_iter().take(16){
  if let Some(at)=e.position(h){let d=super::dist2(p,at);if d<distance{nearest=Some(e);distance=d;}}
 }
 nearest.and_then(|e|entity(h,e,sound))
}
#[test]fn only_template_hurt_and_block(){assert!(relevant("minecraft:entity.villager.hurt"));assert!(relevant("minecraft:item.shield.block"));assert!(!relevant(HIT));assert!(!relevant("minecraft:entity.player.hurt"));}
