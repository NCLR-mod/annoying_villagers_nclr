//! Third-person additive motion on the native, already-posed local player.
//! No input, hit timing, camera, model replacement, or new geometry.
use mod_api::{ClientHost,EntityRef,EntityRenderStateModifier,EntityRenderStateValues,EquipmentSlot,FrameModelPoseEdit,Pose,Tag};
use std::sync::Arc;
const KEY:&str="av_player_motion_132";
const SPRINT:i32=1;const AIR:i32=2;const USE:i32=4;
const INDEPENDENT_CHEST:i32=8;
const ENABLED:i32=32;
const VERTICAL:&str="av_player_motion_y_132";

// Player armor is rendered from the accepted body pose by the audited
// NCLR avatar extra-layer path (not humanoid_armor's mob layer).
// Wings/custom chest geometry may use their own pose, so preserve it.
fn independent_chest(id:Option<&str>)->bool{
    id.is_some_and(|id|!matches!(id,
        "minecraft:leather_chestplate"|"minecraft:chainmail_chestplate"|
        "minecraft:copper_chestplate"|"minecraft:iron_chestplate"|
        "minecraft:golden_chestplate"|"minecraft:diamond_chestplate"|
        "minecraft:netherite_chestplate"))
}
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
        let chest=l.equipment(h,EquipmentSlot::Chest).filter(|stack|stack.count()>0);
        let chest_id=chest.as_ref().map(|stack|stack.item().id(h));
        if independent_chest(chest_id.as_deref()){flags|=INDEPENDENT_CHEST}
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
    if f.flags&INDEPENDENT_CHEST==0 {
        d.body=[lean, gait*0.045, if air {0.}else{double*0.022}];
        if !using {
            d.right_arm=[-gait*0.09-lift*0.40,0.,gait*0.04+pace*stride*0.025];
            d.left_arm=[gait*0.09-lift*0.40,0.,gait*0.04-pace*stride*0.025];
        }
    }
    // Even armored legs/boots receive exactly the same accepted body
    // part poses. Do not dispatch a second additive edit to armor.
    d.right_leg=[gait*0.10+lift,0.,gait*0.016];
    d.left_leg=[-gait*0.10+lift,0.,gait*0.016];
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
    #[test]fn use_pose_and_separate_wings_remain_native(){
        let a=delta(f(USE));assert_eq!(a.right_arm,[0.;3]);assert_eq!(a.left_arm,[0.;3]);
        assert_ne!(a.right_leg,[0.;3]);
        let b=delta(f(INDEPENDENT_CHEST));assert_eq!(b.body,[0.;3]);
        assert_eq!(b.right_arm,[0.;3]);assert_ne!(b.right_leg,[0.;3]);
    }
    #[test]fn actual_vanilla_armor_shared_pose_gate(){
        for id in [None,Some("minecraft:iron_chestplate"),Some("minecraft:netherite_chestplate"),Some("minecraft:diamond_chestplate"),
            Some("minecraft:copper_chestplate"),Some("minecraft:chainmail_chestplate"),Some("minecraft:leather_chestplate"),Some("minecraft:golden_chestplate")]{
            assert!(!independent_chest(id));
            let flags=if independent_chest(id){INDEPENDENT_CHEST}else{0};
            assert_eq!(delta(f(flags|SPRINT)),delta(f(SPRINT)));
        }
        for id in ["minecraft:elytra","example:wings","example:diamond_chestplate","minecraft:unknown_chestplate"]{
            assert!(independent_chest(Some(id)));
        }
    }
    #[test]fn shared_armor_uses_accepted_parent_pose_once(){
        let rest=mod_api::PartPose::offset_and_rotation(0.,0.,0.,0.5,0.1,-0.1);
        let mut body=FrameModelPoseEdit::new(["body","right_arm","left_arm","right_leg","left_leg","right_pants","left_pants"].into_iter().map(|n|(n.into(),rest,rest)).collect());
        let d=delta(f(SPRINT));apply(&mut body,d);
        // The actual NCLR extra armor draw resolves these names from the
        // accepted body poses. The independent armor hook stays unsupported.
        for (n,rot) in [("body",d.body),("right_arm",d.right_arm),("left_arm",d.left_arm),("right_leg",d.right_leg),("left_leg",d.left_leg)]{
            let p=body.pose_by_name(n).unwrap();assert_eq!(p.x_rot,rest.x_rot+rot[0]);assert_eq!(p.y_rot,rest.y_rot+rot[1]);assert_eq!(p.z_rot,rest.z_rot+rot[2]);
        }
        for n in ["right_pants","left_pants"]{assert_eq!(body.pose_by_name(n),Some(rest));}
        for n in ["minecraft:player#helmet","minecraft:player#chestplate","minecraft:player#leggings","minecraft:player#boots"]{assert!(!supported(n));}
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

