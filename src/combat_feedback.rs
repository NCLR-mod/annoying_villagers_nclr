//! Hide the identity of vanilla templates only for mod emitters. Never hide
//! unrelated original-world creatures, genuine player hurt or shield sounds.
use mod_api::*;
const HIT:&str="annoying_villagers_nclr:blade_hit";
const TEMPLATE_SPECIES:&[&str]=&["villager","wandering_trader","zombie","zombie_villager","iron_golem","parrot","chicken","skeleton","wither_skeleton","evoker","vindicator","illusioner","pillager","puffer_fish","pufferfish","warden","ender_dragon"];
fn template_sound(sound:&str)->Option<&str>{
 let (species,action)=sound.strip_prefix("minecraft:entity.")?.split_once('.')?;
 TEMPLATE_SPECIES.contains(&species).then_some(action)
}
pub fn template_hurt(sound:&str)->bool{template_sound(sound).is_some_and(|action|action=="hurt"||action.starts_with("hurt_"))}
fn mod_creature(h:&dyn Host,e:EntityRef)->bool{
 super::kind_of(h,e).is_some_and(|kind|kind.starts_with("annoying_villagers_nclr:")&&h.living(e).is_some())
}
pub fn relevant(sound:&str)->bool{template_sound(sound).is_some()||sound=="minecraft:item.shield.block"}
pub fn entity(h:&dyn Host,e:EntityRef,sound:&mut Identifier)->Option<Flow>{
 let name=sound.to_string();
 if !relevant(&name)||!mod_creature(h,e){return None}
 if template_hurt(&name){if let Ok(id)=Identifier::parse(HIT){*sound=id;}return Some(Flow::Continue)}
 // The block hook emits the original sword clang; suppress vanilla ambient,
 // steps, death and species-specific actions/subtitles, including shield.
 Some(Flow::Cancel)
}
pub fn position(h:&dyn Host,l:LevelRef,p:[f64;3],sound:&mut Identifier)->Option<Flow>{
 if !relevant(&sound.to_string()){return None}
 // The engine can submit positional sounds at the feet or partway up the
 // body. Attribute to the nearest actual living emitter, including vanilla
 // entities in this choice; never mute the whole neighborhood.
 let mut nearest=None;let mut distance=0.36;
 for e in l.entities_in(h,[p[0]-0.6,p[1]-3.,p[2]-0.6],[p[0]+0.6,p[1]+0.6,p[2]+0.6]).unwrap_or_default().into_iter().take(32){
  if h.living(e).is_none(){continue}
  if let Some(at)=e.position(h){
   let d=(p[0]-at[0]).powi(2)+(p[2]-at[2]).powi(2)+(p[1]-p[1].clamp(at[1],at[1]+2.7)).powi(2);
   if d<distance{nearest=Some(e);distance=d;}
  }
 }
 nearest.and_then(|e|entity(h,e,sound))
}
#[test]fn template_identity_only(){
 assert!(relevant("minecraft:entity.villager.hurt"));assert!(relevant("minecraft:entity.zombie.ambient"));assert!(relevant("minecraft:entity.iron_golem.step"));assert!(relevant("minecraft:entity.evoker.death"));assert!(relevant("minecraft:item.shield.block"));
 assert!(!relevant(HIT));assert!(!relevant("minecraft:entity.player.hurt"));assert!(!relevant("minecraft:entity.generic.explode"));assert!(template_hurt("minecraft:entity.zombie.hurt"));
}
