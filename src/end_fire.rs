//! End Fire's source 8-second ignition, non-spreading scheduled age cycle
//! and weather expiration. A replaceable, non-solid custom block prevents
//! accidentally inheriting ordinary vanilla fire propagation.
use mod_api::*;
pub const BLOCK:&str="annoying_villagers_nclr:end_fire";
const CONTACT:&str="annoying_villagers_nclr:end_fire_contact";
fn support(h:&dyn LevelHost,p:[i32;3])->bool{h.face_sturdy([p[0],p[1].saturating_sub(1),p[2]],BlockFace::Up,SupportType::Full)==Some(true)}
fn roll(h:&mut dyn LevelRandomHost)->f32{let Some(mut r)=h.random()else{return 0.5};let x=r.next_float();let _=h.set_random(r);x}
fn delay(r:f32)->i32{40+(r*20.).floor().clamp(0.,19.)as i32}
fn age(old:u8,r:f32)->u8{old.saturating_add(1+u8::from(r>=0.5)).min(15)}
struct Fire(EffectKey);
#[mod_api::horizon_part]
impl BlockPart for Fire{
 fn on_place(&self,h:&mut dyn LevelWriteHost,e:&mut OnPlaceEvent)->Flow{let p=[e.pos.x,e.pos.y,e.pos.z];if !support(h,p){let _=h.remove_block(p,false);return Flow::Cancel}let t=delay(roll(h));if !h.schedule_block_tick(p,e.state.block(),t){let _=h.remove_block(p,false);}Flow::Cancel}
 fn tick_block(&self,h:&mut dyn LevelWriteHost,e:&mut TickBlockEvent)->Flow{
  let p=[e.pos.x,e.pos.y,e.pos.z];if !support(h,p){let _=h.remove_block(p,false);return Flow::Cancel}
  let old=h.state_property(e.state,"age").and_then(|v|v.parse::<u8>().ok()).unwrap_or(0);let new=age(old,roll(h));if new!=old{let _=h.set_block_property(p,"age",&new.to_string(),4);}
  if h.is_raining_at(p)&&roll(h)<0.05+f32::from(new)*0.01||new>=15&&roll(h)<1./6.{let _=h.remove_block(p,false);return Flow::Cancel}
  let t=delay(roll(h));if !h.schedule_block_tick(p,e.state.block(),t){let _=h.remove_block(p,false);}Flow::Cancel
 }
 fn can_survive(&self,h:&dyn LevelHost,e:&mut CanSurviveEvent)->Option<bool>{Some(support(h,[e.pos.x,e.pos.y,e.pos.z]))}
 fn entity_inside(&self,h:&mut dyn LevelRandomHost,e:&mut EntityInsideEvent<'_>){e.apply(InsideEffect::FireIgnite);if h.swept_entity().is_some_and(|v|v.living){e.run_after(InsideEffect::FireIgnite,EntityWrite::AddEffect{effect:self.0,duration:2,amplifier:0});}}
}
pub fn register(r:&mut dyn Registrar){let b=r.block_key(BLOCK);let e=r.effect_key(CONTACT);r.block_part(b,Fire(e));}
pub fn should(h:&dyn Host,e:&mut ShouldApplyEffectTickThisTickEvent){if e.effect.id(h)==CONTACT{e.apply=true}}
pub fn tick(h:&dyn Host,e:&mut ApplyEffectTickEvent<'_>){if e.effect.id(h)!=CONTACT{return}let now=h.level(e.dimension).and_then(|l|l.game_time(h)).unwrap_or(0);if now%10==0{e.hurt("minecraft:in_fire",3.);}}
pub fn place(h:&mut dyn ServerHost,level:LevelRef,p:[i32;3])->bool{
 // Source fire is placed on cut surfaces. The port never replaces
 // player structures or plants: only air on a full support with no fluid.
 if !level.is_loaded(h,p)||!level.fluid_state(h,p).is_some_and(|f|f.is_empty())||level.block_face_sturdy(h,[p[0],p[1].saturating_sub(1),p[2]],BlockFace::Up,SupportType::Full)!=Some(true)||!matches!(level.game_rule(h,"minecraft:mob_griefing"),Ok(Some(GameRuleValue::Bool(true)))){return false}
 if !level.block_state(h,p).is_some_and(|s|h.block_states().name(s.block()).ok()==Some("minecraft:air")){return false}
 let Some(k)=h.block_key(BLOCK)else{return false};let Ok(s)=BlockState::of(&h.block_states(),k,&[])else{return false};
 level.set_block(h,p,s,BlockUpdateFlags::NEIGHBORS|BlockUpdateFlags::CLIENTS).ok()==Some(true)
}
#[test]fn original_fire_age_and_delay(){assert_eq!(delay(0.),40);assert_eq!(delay(0.999),59);assert_eq!(age(14,0.99),15);assert_eq!(age(0,0.4),1);assert_eq!(age(0,0.6),2);}
