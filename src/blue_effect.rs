use mod_api::*;
const EFFECT:&str="annoying_villagers_nclr:electrify";
fn mix(mut v:u64)->u64{v^=v>>30;v=v.wrapping_mul(0xbf58476d1ce4e5b9);v^=v>>27;v=v.wrapping_mul(0x94d049bb133111eb);v^(v>>31)}
pub fn should(h:&dyn Host,e:&mut ShouldApplyEffectTickThisTickEvent){if e.effect.id(h)==EFFECT{e.apply=true;}}
pub fn tick(h:&dyn Host,e:&mut ApplyEffectTickEvent<'_>){if e.effect.id(h)!=EFFECT{return;}
    let Some(now)=h.level(e.dimension).and_then(|l|l.game_time(h))else{if e.amplifier>1{e.hurt("minecraft:generic",5.);}return;};let now=now as u64;let id=u64::from(e.holder.entity().id());
    let roll=mix(now^id.wrapping_mul(0x9e3779b97f4a7c15));if e.amplifier>1||roll%10==0{e.hurt("minecraft:generic",if e.amplifier>1{5.}else{0.2});}
    if e.entity.is_some()&&now%20==0&&(roll>>12)%10<3{e.stop_navigation();e.set_delta_movement([0.;3]);}
}
