//! Third-person additive motion on the native, already-posed local player.
//! No input, hit timing, camera, model replacement, or new geometry.
use mod_api::{ClientHost,EntityRef,EntityRenderStateModifier,EntityRenderStateValues,EquipmentSlot,FrameModelPoseEdit,Pose,Tag};
use std::sync::Arc;
const KEY:&str="av_player_motion_131";
const SPRINT:i32=1;const AIR:i32=2;const USE:i32=4;
const CHEST:i32=8;const LEGS:i32=16;
const ENABLED:i32=32;
const VERTICAL:&str="av_player_motion_y_131";

struct Capture;
impl EntityRenderStateModifier for Capture {
    fn modify(&self,h:&dyn ClientHost,e:EntityRef,v:&mut EntityRenderStateValues)->Result<(),String>{
        // Never apply local input to a remote player's model.
        let Some(p)=h.local_player() else{return Ok(())};
        if p.entity().id()!=e.id() || e.is_passenger(h)!=Some(false) {return Ok(())}
        let Some(l)=h.living(e) else{return Ok(())};
        let Some(ground)=e.on_ground(h) else{return Ok(())};
        let Some(sprint)=e.is_sprinting(h) else{return Ok(())};
        let vertical=e.velocity(h).map(|x|x[1]).unwrap_or(0.);
        if !vertical.is_finite(){return Ok(())}
        let mut flags=ENABLED;
        if sprint {flags|=SPRINT}
        if !ground {flags|=AIR}
        if l.used_item_hand(h).is_some(){flags|=USE}
        // Independent armor layers cannot be assumed to share the body pose.
        // Leave covered groups unchanged until the actual matching layer
        // names and transfer ordering are confirmed on the target engine.
        if l.equipment(h,EquipmentSlot::Chest).is_some_and(|x|x.count()>0){flags|=CHEST}
        if [EquipmentSlot::Legs,EquipmentSlot::Feet].into_iter().any(|s|l.equipment(h,s).is_some_and(|x|x.count()>0)){flags|=LEGS}
        v.set(KEY,Tag::Int(flags));
        v.set(VERTICAL,Tag::Float((vertical.clamp(-0.5,0.5) as f32).to_bits()));
        Ok(())
    }
}
pub fn register(e:&mut mod_api::RegisterEntityRenderStateModifiersEvent<'_>){
    e.modifiers.register("minecraft:player".into(),Arc::new(Capture));
}
#[derive(Clone,Copy)]
struct Frame {speed:f32, pos:f32, vertical:f32,flags:i32,crouch:bool}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
struct Delta {body:[f32;3],right_arm:[f32;3],left_arm:[f32;3],right_leg:[f32;3],left_leg:[f32;3]}
fn delta(f:Frame)->Delta{
    if f.flags&ENABLED==0 || ![f.speed,f.pos,f.vertical].into_iter().all(f32::is_finite) {return Delta::default()}
    let pace=f.speed.clamp(0.,1.);
    let sprint=f.flags&SPRINT!=0;
    let air=f.flags&AIR!=0;
    let using=f.flags&USE!=0;
    let stride=if f.crouch {0.32}else if sprint {1.0}else{0.64};
    let wave=(f.pos*0.6662).sin()*pace*stride;
    let double=(f.pos*1.3324).cos()*pace*stride;
    let gait=if air {0.}else{wave};
    // The engine already interpolates speed and gait phase at partial tick.
    // The native jump / fall velocity is signed; only moderate the silhouette.
    let lift=if air {f.vertical.clamp(-0.5,0.5)*0.28}else{0.};
    let lean=if air {lift*0.5}else{pace*stride*0.055};
    let mut d=Delta::default();
    if f.flags&CHEST==0 {
        d.body=[lean, gait*0.045, if air {0.}else{double*0.022}];
        if !using {
            d.right_arm=[-gait*0.09-lift*0.40,0.,gait*0.04+pace*stride*0.025];
            d.left_arm=[gait*0.09-lift*0.40,0.,gait*0.04-pace*stride*0.025];
        }
    }
    if f.flags&LEGS==0 {
        d.right_leg=[gait*0.10+lift,0.,gait*0.016];
        d.left_leg=[-gait*0.10+lift,0.,gait*0.016];
    }
    d
}
fn supported(layer:&str)->bool {matches!(layer,"minecraft:player#main"|"minecraft:player_slim#main")}
fn apply(model:&mut FrameModelPoseEdit,d:Delta){
    // Outer sleeves, pants and jacket are children of these named native
    // parts. Do not rotate a child again, and do not reset the native pose.
    for (name,dr) in [("body",d.body),("right_arm",d.right_arm),("left_arm",d.left_arm),("right_leg",d.right_leg),("left_leg",d.left_leg)]{
        if dr==[0.;3] {continue}
        let Some(mut p)=model.pose_by_name(name) else{continue};
        p.x_rot+=dr[0];p.y_rot+=dr[1];p.z_rot+=dr[2];
        model.set_pose_by_name(name,p);
    }
}
pub fn posed(e:&mut mod_api::LivingModelPosedEvent<'_>){
    if !supported(e.layer){return}
    let Some(l)=e.entity.living else{return};
    if !matches!(l.pose,Pose::Standing|Pose::Crouching)||l.death_time!=0.||l.is_in_water||l.is_upside_down||l.is_baby {return}
    let Some(Tag::Int(flags))=e.entity.values.get(KEY) else{return};
    let Some(Tag::Float(vertical))=e.entity.values.get(VERTICAL) else{return};
    apply(e.model,delta(Frame{speed:l.walk_animation_speed,pos:l.walk_animation_pos,vertical:f32::from_bits(*vertical),flags:*flags,crouch:l.pose==Pose::Crouching}));
}
#[cfg(test)]
mod tests{
    use super::*;
    fn f(flags:i32)->Frame{Frame{speed:0.8,pos:1.4,vertical:0.35,flags:flags|ENABLED,crouch:false}}
    #[test]fn walk_run_and_crouch_have_distinct_bounded_motion(){
        let a=delta(f(0));let b=delta(f(SPRINT));let c=delta(Frame{crouch:true,..f(0)});
        assert!(b.body[0]>a.body[0]&&a.body[0]>c.body[0]);assert!(b.right_leg[0]>a.right_leg[0]);
        assert_eq!(b.right_leg[0],-b.left_leg[0]);
        for p in [a,b,c]{for v in [p.body,p.right_arm,p.left_arm,p.right_leg,p.left_leg]{assert!(v.iter().all(|v|v.is_finite()&&v.abs()<=0.15));}}
    }
    #[test]fn real_airborne_velocity_not_a_second_walk_cycle(){
        let a=delta(f(AIR));let b=delta(Frame{vertical:-0.35,..f(AIR)});
        assert_eq!(a.right_leg[0],a.left_leg[0]);assert!(a.right_leg[0]>0.&&b.right_leg[0]<0.);
        assert_eq!(a,delta(Frame{pos:1200.,..f(AIR)}));
    }
    #[test]fn no_use_override_or_independent_armor_mismatch(){
        let a=delta(f(USE));assert_eq!(a.right_arm,[0.;3]);assert_eq!(a.left_arm,[0.;3]);
        assert_ne!(a.right_leg,[0.;3]);
        let b=delta(f(CHEST|LEGS));assert_eq!(b,Delta::default());
        let c=delta(f(CHEST));assert_eq!(c.body,[0.;3]);assert_ne!(c.right_leg,[0.;3]);
        let d=delta(f(LEGS));assert_eq!(d.right_leg,[0.;3]);assert_ne!(d.body,[0.;3]);
    }
    #[test]fn idle_and_invalid_data_no_motion(){
        assert_eq!(delta(Frame{speed:0.,..f(0)}),Delta::default());
        assert_eq!(delta(Frame{flags:0,..f(0)}),Delta::default());
        assert_eq!(delta(Frame{pos:f32::NAN,..f(0)}),Delta::default());
    }
    #[test]fn native_pose_and_child_layers_not_replaced(){
        let initial=mod_api::PartPose::offset_and_rotation(1.,2.,3.,0.6,0.2,0.1);
        let mut m=FrameModelPoseEdit::new(["body","right_arm","right_sleeve","head","jacket","left_leg","left_pants"].into_iter().map(|n|(n.into(),initial,initial)).collect());
        let d=delta(f(SPRINT));apply(&mut m,d);
        let p=m.pose_by_name("right_arm").unwrap();
        assert_eq!(p.x_rot,initial.x_rot+d.right_arm[0]);assert_eq!(p.x,initial.x);
        for n in ["right_sleeve","head","jacket","left_pants"]{assert_eq!(m.pose_by_name(n),Some(initial))}
        assert_eq!(m.initial_pose_by_name("right_arm"),Some(initial));
    }
    #[test]fn only_documented_native_player_layers(){
        assert!(supported("minecraft:player#main")&&supported("minecraft:player_slim#main"));
        for n in ["minecraft:zombie#main","minecraft:player#chestplate","other:player#main","minecraft:player#cape"]{assert!(!supported(n))}
    }
}

