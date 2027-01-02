//! Third-person additive motion on the native, already-posed local player.
//! No input, hit timing, camera, model replacement, or new geometry.
use mod_api::{ClientHost,EquipmentSlot,FrameModelPoseEdit,Pose};
use std::sync::Mutex;
const SPRINT:i32=1;const AIR:i32=2;const USE:i32=4;
const INDEPENDENT_CHEST:i32=8;
const ENABLED:i32=32;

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
// A single owned tick snapshot, used only during the real local world
// player's draw. No NBT render-state plumbing: the current engine constructs
// fresh, empty extension values for living_model_posed.
#[derive(Clone,Copy,Debug,PartialEq)]
struct MotionSample {id:u32,owner:u128,flags:i32,vertical:f32}
#[derive(Clone,Copy,Debug,PartialEq)]
struct DrawSample {motion:MotionSample,partial:f32,age:f32}
impl DrawSample {
    fn matches(self,id:u32,partial:f32,age:f32)->bool{
        id!=0 && self.motion.id==id && self.partial==partial && self.age==age
            && partial.is_finite() && age.is_finite()
    }
}
#[derive(Default)]
struct Samples {tick:Option<MotionSample>,draw:Option<DrawSample>}
impl Samples {
    fn update(&mut self,sample:Option<MotionSample>){self.tick=sample;self.draw=None;}
    fn begin(&mut self,local:bool,id:u32,owner:u128,partial:f32,age:f32,ground:bool){
        self.draw=None;
        if !local || id==0 || !partial.is_finite() || !age.is_finite(){return}
        if let Some(mut motion)=self.tick.filter(|s|s.id==id && s.owner==owner){
            // EntityRef::on_ground resolves a server-only target in the current
            // native implementation. The real MobRender on_ground is available
            // in the world draw, so use it rather than requiring that getter.
            if !ground {motion.flags|=AIR}else{motion.flags&=!AIR}
            self.draw=Some(DrawSample{motion,partial,age});
        }
    }
}
#[derive(Default)]
pub struct PlayerThird {samples:Mutex<Samples>}
impl PlayerThird {
    pub fn clear(&self){if let Ok(mut s)=self.samples.lock(){*s=Samples::default();}}
    pub fn end_draw(&self){if let Ok(mut s)=self.samples.lock(){s.draw=None;}}
    pub fn tick(&self,h:&dyn ClientHost,enabled:bool){
        let sample=if enabled {capture(h)} else {None};
        if let Ok(mut s)=self.samples.lock(){s.update(sample);}
    }
    pub fn begin_draw(&self,h:&dyn ClientHost,e:&mod_api::RenderPlayerPreEvent<'_>,enabled:bool){
        // Remote players cannot arm or borrow the local pose.
        if !e.who.local{return}
        self.end_draw();
        if !enabled || e.cancelled || h.camera_type().is_first_person() ||
            h.current_screen().is_some() {return}
        let Some(p)=h.local_player() else{return};
        if p.entity().id()!=e.player.id{return}
        if let Ok(mut s)=self.samples.lock(){
            s.begin(true,e.player.id,p.uuid(),e.player.partial,e.player.age,e.player.on_ground);
        }
    }
    pub fn posed(&self,e:&mut mod_api::LivingModelPosedEvent<'_>){
        if !supported(e.layer){return}
        let Some(l)=e.entity.living else{return};
        if !matches!(l.pose,Pose::Standing|Pose::Crouching)||l.death_time!=0.||l.is_in_water||l.is_upside_down||l.is_baby {return}
        let Some(draw)=self.samples.lock().ok().and_then(|s|s.draw) else{return};
        if !draw.matches(e.entity.id,e.entity.partial,e.entity.age){return}
        apply(e.model,delta(Frame{speed:l.walk_animation_speed,pos:l.walk_animation_pos,
            vertical:draw.motion.vertical,flags:draw.motion.flags,crouch:l.pose==Pose::Crouching}));
    }
}
fn capture(h:&dyn ClientHost)->Option<MotionSample>{
    let p=h.local_player()?;
    let e=p.entity();
    if e.id()==0 || e.is_passenger(h)!=Some(false){return None}
    let l=h.living(e)?;
    let sprint=e.is_sprinting(h)?;
    let vertical=e.velocity(h)?[1];
    if !vertical.is_finite(){return None}
    let mut flags=ENABLED;
    if sprint {flags|=SPRINT}
    if l.used_item_hand(h).is_some(){flags|=USE}
    let chest=l.equipment(h,EquipmentSlot::Chest).filter(|stack|stack.count()>0);
    let chest_id=chest.as_ref().map(|stack|stack.item().id(h));
    if independent_chest(chest_id.as_deref()){flags|=INDEPENDENT_CHEST}
    Some(MotionSample{id:e.id(),owner:p.uuid(),flags,vertical:vertical.clamp(-0.5,0.5) as f32})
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
#[cfg(test)]
mod tests{
    use super::*;
    fn sample()->MotionSample{MotionSample{id:42,owner:135,flags:ENABLED|SPRINT,vertical:0.2}}
    #[test]fn world_draw_requires_exact_local_identity_and_frame(){
        let mut s=Samples::default();s.update(Some(sample()));
        s.begin(false,42,135,0.3,100.3,true);assert!(s.draw.is_none());
        s.begin(true,43,135,0.3,100.3,true);assert!(s.draw.is_none());
        s.begin(true,42,136,0.3,100.3,true);assert!(s.draw.is_none());
        s.begin(true,42,135,0.3,100.3,true);let d=s.draw.unwrap();
        assert!(d.matches(42,0.3,100.3));assert!(!d.matches(43,0.3,100.3));
        assert_eq!(d.motion.flags&AIR,0);
        s.begin(true,42,135,0.3,100.3,false);assert_ne!(s.draw.unwrap().motion.flags&AIR,0);
        s.begin(true,42,135,0.3,100.3,true);assert_eq!(s.draw.unwrap().motion.flags&AIR,0);
        assert!(!d.matches(42,1.,101.));assert!(!d.matches(42,0.3,101.3));
        assert!(!d.matches(0,0.3,100.3));assert!(!d.matches(42,f32::NAN,100.3));
    }
    #[test]fn draw_state_clears_after_tick_after_draw_and_unload(){
        let p=PlayerThird::default();
        {let mut s=p.samples.lock().unwrap();s.update(Some(sample()));s.begin(true,42,135,0.3,100.3,true);}
        p.end_draw();assert!(p.samples.lock().unwrap().draw.is_none());
        {let mut s=p.samples.lock().unwrap();assert_eq!(s.tick,Some(sample()));s.begin(true,42,135,0.4,100.4,true);s.update(None);assert!(s.draw.is_none()&&s.tick.is_none());}
        {let mut s=p.samples.lock().unwrap();s.update(Some(sample()));s.begin(true,42,135,0.3,100.3,true);}
        p.clear();let s=p.samples.lock().unwrap();assert!(s.draw.is_none()&&s.tick.is_none());
    }
    #[test]fn draw_snapshot_preserves_native_gait_and_same_frame_attachment_poses(){
        let mut s=Samples::default();s.update(Some(sample()));s.begin(true,42,135,0.3,100.3,true);
        let d=s.draw.unwrap();let f=Frame{flags:d.motion.flags,vertical:d.motion.vertical,..f(0)};
        let initial=mod_api::PartPose::offset_and_rotation(1.,2.,3.,0.6,0.2,0.1);
        let model=||FrameModelPoseEdit::new(["body","right_arm","left_arm","right_leg","left_leg"].into_iter().map(|n|(n.into(),initial,initial)).collect());
        let mut first=model();let mut second=model();
        apply(&mut first,delta(f));apply(&mut second,delta(f));
        for n in ["body","right_arm","left_arm","right_leg","left_leg"] {assert_eq!(first.pose_by_name(n),second.pose_by_name(n));}
        assert_ne!(first.pose_by_name("body"),Some(initial));
        assert!(d.matches(42,0.3,100.3));
    }
    #[test]fn posed_entry_accepts_engine_empty_values_and_rejects_unarmed_draws(){
        // Construct the exact state the native engine builds in
        // fire_living_model_posed (no modifier tags); drive the real entry.
        use mod_api::__private::built;
        let third=PlayerThird::default();
        let living=built::LivingRenderState{body_rot:0.,y_rot:0.,x_rot:0.,death_time:0.,
            walk_animation_pos:1.4,walk_animation_speed:0.8,scale:1.,age_scale:1.,
            is_upside_down:false,is_baby:false,is_in_water:false,has_red_overlay:false,
            pose:Pose::Standing,bed_orientation:None}.into();
        let mut entity:mod_api::EntityRenderState=built::EntityRenderState{id:42,partial:0.3,age:100.3,
            yaw:0.,pitch:0.,living:Some(living),item:None,values:Default::default()}.into();
        let rest=mod_api::PartPose::offset_and_rotation(1.,2.,3.,0.6,0.2,0.1);
        let draw=|layer:&str,entity:&mod_api::EntityRenderState|{
            let mut model=FrameModelPoseEdit::new(["body","right_arm","left_arm","right_leg","left_leg"].into_iter().map(|n|(n.into(),rest,rest)).collect());
            third.posed(&mut mod_api::LivingModelPosedEvent{entity,layer,model:&mut model});
            model
        };
        assert!(!draw("minecraft:player#main",&entity).is_modified());
        {let mut s=third.samples.lock().unwrap();s.update(Some(sample()));s.begin(true,42,135,0.3,100.3,true);}
        let a=draw("minecraft:player#main",&entity);let b=draw("minecraft:player_slim#main",&entity);
        assert!(a.is_modified()&&b.is_modified());assert_eq!(a.pose_by_name("right_arm"),b.pose_by_name("right_arm"));
        assert!(!draw("minecraft:player#chestplate",&entity).is_modified());
        entity.id=43;assert!(!draw("minecraft:player#main",&entity).is_modified());entity.id=42;
        entity.partial=1.;assert!(!draw("minecraft:player#main",&entity).is_modified());entity.partial=0.3;
        entity.living.as_mut().unwrap().is_in_water=true;assert!(!draw("minecraft:player#main",&entity).is_modified());
        entity.living.as_mut().unwrap().is_in_water=false;
        third.end_draw();assert!(!draw("minecraft:player#main",&entity).is_modified());
    }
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

