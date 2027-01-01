//! Source-shaped oriented hit volumes: rig transform and SAT against the
//! target's actual server bounding box. GPL-3.0 reference d9aadbfe.
use super::rig_pose::{self,Anchor,Frame};
mod data{include!("rig_hitbox_specs.rs");}
use data::Collider;
type V=[f64;3];
pub type Bounds=[V;2];
#[derive(Clone,Copy,Debug)]
pub struct WorldBox{pub center:V,pub axes:[V;3],pub half:V}
fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn mul(a:V,n:f64)->V{a.map(|v|v*n)}
fn dot(a:V,b:V)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn cross(a:V,b:V)->V{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn norm(v:V)->V{let n=dot(v,v).sqrt();if n>1e-8{mul(v,1./n)}else{[0.;3]}}
fn rotate(mut v:V,r:[f32;3])->V{
 let [x,y,z]=r.map(|a|f64::from(a).to_radians());
 let(s,c)=x.sin_cos();v=[v[0],c*v[1]-s*v[2],s*v[1]+c*v[2]];
 let(s,c)=y.sin_cos();v=[c*v[0]+s*v[2],v[1],-s*v[0]+c*v[2]];
 let(s,c)=z.sin_cos();[c*v[0]-s*v[1],s*v[0]+c*v[1],v[2]]
}
fn parent(a:Anchor)->(Option<Anchor>,V){
 use Anchor::*;
 match a{
 Body|Head=>(None,[0.;3]),
 RightArm=>(None,[-5.,2.,0.]),LeftArm=>(None,[5.,2.,0.]),
 RightHand=>(Some(RightArm),[0.,4.,0.]),LeftHand=>(Some(LeftArm),[0.,4.,0.]),
 RightTool=>(Some(RightHand),[0.,6.,0.]),LeftTool=>(Some(LeftHand),[0.,6.,0.]),
 RightLeg=>(None,[-1.9,12.,0.]),LeftLeg=>(None,[1.9,12.,0.]),
 RightLowerLeg=>(Some(RightLeg),[0.,6.,0.]),LeftLowerLeg=>(Some(LeftLeg),[0.,6.,0.])
 }
}
fn point(frame:Frame,code:u16,mut a:Anchor,local:V,at:V,dir:[f64;2],scale:f64)->V{
 let body=frame.get(Anchor::Body);let mut p=mul(local,16.);
 loop{
  let (par,pivot)=parent(a);let pose=frame.get(a);p=rotate(p,pose.rot);
  let top=par.is_none();
  let d=[f64::from(pose.pos[0]-if top&&code!=super::rig_combo::MOUNT_ATTACK{body.pos[0]}else{0.}),f64::from(-pose.pos[1]+if top&&super::rig_combo::vertical(code){body.pos[1]}else{0.}),f64::from(pose.pos[2]-if top&&code!=super::rig_combo::MOUNT_ATTACK{body.pos[2]}else{0.})];
  p=add(p,add(pivot,d));
  if let Some(par)=par{a=par}else{break}
 }
 let v=mul([-p[0]/16.,1.5-p[1]/16.,-p[2]/16.],scale);
 [at[0]-dir[1]*v[0]+dir[0]*v[2],at[1]+v[1],at[2]+dir[0]*v[0]+dir[1]*v[2]]
}
fn world_box(code:u16,frame:Frame,c:&Collider,at:V,dir:[f64;2],scale:f64)->WorldBox{
 let p=|v|point(frame,code,c.anchor,v,at,dir,scale);
 let center=p(c.center);
 let axes=std::array::from_fn(|i|{let mut v=c.center;v[i]+=1.;norm(sub(p(v),center))});
 WorldBox{center,axes,half:mul(c.half,scale)}
}
fn intersects(b:WorldBox,bounds:Bounds)->bool{
 let center=mul(add(bounds[0],bounds[1]),0.5);
 let half=mul(sub(bounds[1],bounds[0]),0.5);
 if half.iter().any(|v|!v.is_finite()||*v<0.){return false}
 let delta=sub(center,b.center);
 let world=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]];
 let separated=|axis:V|{
  if dot(axis,axis)<1e-12{return false}
  let r1=(0..3).map(|i|dot(b.axes[i],axis).abs()*b.half[i]).sum::<f64>();
  let r2=(0..3).map(|i|axis[i].abs()*half[i]).sum::<f64>();
  dot(delta,axis).abs()>r1+r2+1e-7
 };
 if world.into_iter().chain(b.axes).any(separated){return false}
 for a in b.axes{for w in world{if separated(cross(a,w)){return false}}}
 true
}
/// Exact source volumes, sampled at both half-tick edges of the live attack
/// interval. The target box is inflated only a tiny amount for host interpolation.
pub fn contact(code:u16,window:usize,age:f32,at:V,previous:V,forward:[f64;2],scale:f64,bounds:Bounds)->bool{
 let n=forward[0].hypot(forward[1]);if !n.is_finite()||n<0.001||!scale.is_finite(){return false}
 let dir=[forward[0]/n,forward[1]/n];let scale=scale.clamp(0.3,4.);
 let mut bb=bounds;bb[0]=bb[0].map(|x|x-0.12);bb[1]=bb[1].map(|x|x+0.12);
 let hitboxes=data::colliders(code,window);
 let Some(spec)=super::rig_combo::by_code(code)else{return false};
 let Some(w)=spec.windows.get(window)else{return false};
 if age<f32::from(w.start)||age>=f32::from(w.end){return false}
 [0.,1./3.,2./3.,1.].into_iter().any(|lag|{
  let t=(age-lag).max(0.);let q=add(mul(at,1.-f64::from(lag)),mul(previous,f64::from(lag)));
  let Some(frame)=rig_pose::sample(code,t)else{return false};
  hitboxes.iter().any(|c|intersects(world_box(code,frame,c,q,dir,scale),bb))
 })
}
/// Source RigPoseUtil.getPartPosition: actual leaf joint origin, not tool tip.
pub fn anchor_position(code:u16,tick:f32,anchor:Anchor,at:V,forward:[f64;2],scale:f64)->Option<V>{
 let n=forward[0].hypot(forward[1]);if !n.is_finite()||n<0.001||!scale.is_finite()||at.iter().any(|v|!v.is_finite()){return None}
 let p=point(rig_pose::sample(code,tick)?,code,anchor,[0.;3],at,[forward[0]/n,forward[1]/n],scale.clamp(0.3,4.));
 p.iter().all(|v|v.is_finite()).then_some(p)
}
/// Literal source RIGHT_HAND anchor, not an eye offset.
pub fn null_hand(tick:f32,at:V,forward:[f64;2],scale:f64)->Option<V>{
 let n=forward[0].hypot(forward[1]);if !n.is_finite()||n<0.001||!scale.is_finite()||at.iter().any(|x|!x.is_finite()){return None}
 let f=[forward[0]/n,forward[1]/n];
 let p=point(rig_pose::sample(super::poses::NULL_CHARGE,tick)?,super::poses::NULL_CHARGE,Anchor::RightHand,[0.;3],at,f,scale.clamp(0.3,4.));
 p.iter().all(|x|x.is_finite()).then_some(p)
}
/// Source RIGHT_ELBOW/BODY 22..38, dedicated charge rather than generic combo.
pub fn null_elbow(age:f32,at:V,forward:[f64;2],scale:f64,bounds:Bounds)->bool{
 if !(22. ..38.).contains(&age)||!scale.is_finite(){return false}
 let n=forward[0].hypot(forward[1]);if !n.is_finite()||n<0.001{return false}
 let dir=[forward[0]/n,forward[1]/n];
 let bb=[bounds[0].map(|x|x-0.12),bounds[1].map(|x|x+0.12)];
 let hitbox=data::RIGHT_ELBOW;
 [0.,1./3.,2./3.,1.].into_iter().any(|lag|rig_pose::sample(super::poses::NULL_CHARGE,(age-lag).max(22.)).is_some_and(|frame|
    intersects(world_box(super::poses::NULL_CHARGE,frame,&hitbox,at,dir,scale.clamp(0.3,4.)),bb)))
}
/// Source NULL_EXTRA_ATTACK literal left-fist window 1..4.
pub fn null_release_fist(age:f32,at:V,forward:[f64;2],scale:f64,bounds:Bounds)->bool{
 if !(1. ..4.).contains(&age)||!scale.is_finite(){return false}
 let n=forward[0].hypot(forward[1]);if !n.is_finite()||n<0.001{return false}
 let dir=[forward[0]/n,forward[1]/n];let scale=scale.clamp(0.3,4.);
 let bb=[bounds[0].map(|x|x-0.12),bounds[1].map(|x|x+0.12)];
 let code=super::poses::NULL_RELEASE;
 [0.,1./3.,2./3.,1.].into_iter().any(|lag|rig_pose::sample(code,(age-lag).max(1.)).is_some_and(|frame|
  intersects(world_box(code,frame,&data::LEFT_FIST,at,dir,scale),bb)))
}
#[test]fn null_release_hit_only_in_source_frames(){
 let bb=[[-4.,-4.,-4.],[4.,4.,4.]];
 assert!(!null_release_fist(0.,[0.;3],[0.,1.],1.,bb));
 for n in 1..4{assert!(null_release_fist(n as f32,[0.;3],[0.,1.],1.,bb));}
 assert!(!null_release_fist(4.,[0.;3],[0.,1.],1.,bb));
 assert!(!null_release_fist(2.,[0.;3],[0.,1.],1.,[[20.,20.,20.],[21.,21.,21.]]));
}
/// Source NULL_EXTRA_ULT (actual NullSummonSkeletonGoal clip), both
/// upper arms at the two precise attack windows. No broad-radius hit.
pub fn null_summon_window(age:f32)->Option<(usize,f32)>{
 if (10. ..22.).contains(&age){Some((0,10.))}else if (35. ..46.).contains(&age){Some((1,35.))}else{None}
}
pub fn null_summon_contact(age:f32,at:V,forward:[f64;2],scale:f64,bounds:Bounds)->bool{
 let Some((_,start))=null_summon_window(age)else{return false};
 let n=forward[0].hypot(forward[1]);if !n.is_finite()||n<0.001||!scale.is_finite(){return false}
 let dir=[forward[0]/n,forward[1]/n];let scale=scale.clamp(0.3,4.);
 let bb=[bounds[0].map(|x|x-0.12),bounds[1].map(|x|x+0.12)];
 let right=data::RIGHT_ELBOW;let left=Collider{anchor:Anchor::LeftArm,..right};
 [0.,1./3.,2./3.,1.].into_iter().any(|lag|{
  let code=super::poses::NULL_SUMMON;
  rig_pose::sample(code,(age-lag).max(start)).is_some_and(|frame|
   [right,left].iter().any(|c|intersects(world_box(code,frame,c,at,dir,scale),bb)))
 })
}
#[test]fn source_null_summon_windows_have_exact_boundaries(){
 for (t,w) in [(9.,None),(10.,Some((0,10.))),(21.,Some((0,10.))),(22.,None),(30.,None),(35.,Some((1,35.))),(45.,Some((1,35.))),(46.,None)]{assert_eq!(null_summon_window(t),w);}
 let bb=[[-4.,-4.,-4.],[4.,4.,4.]];
 assert!(null_summon_contact(15.,[0.;3],[0.,1.],1.,bb));
 assert!(null_summon_contact(40.,[0.;3],[0.,1.],1.,bb));
 assert!(!null_summon_contact(30.,[0.;3],[0.,1.],1.,bb));
 assert!(!null_summon_contact(15.,[0.;3],[0.,1.],1.,[[20.,20.,20.],[21.,21.,21.]]));
}
#[test]fn null_source_hand_elbow_geometry_is_bounded(){
 let f=[0.,1.];let a=null_hand(1.,[0.;3],f,1.).unwrap();let b=null_hand(36.,[0.;3],f,1.).unwrap();
 assert_ne!(a,b);let c=null_hand(36.,[8.,2.,-5.],f,1.).unwrap();
 for i in 0..3{assert!((c[i]-b[i]-[8.,2.,-5.][i]).abs()<1e-8);}
 assert!(null_hand(36.,[0.;3],[0.;2],1.).is_none());
 let wide=[[-5.,-5.,-5.],[5.,5.,5.]];
 assert!(!null_elbow(21.,[0.;3],f,1.,wide));assert!(!null_elbow(38.,[0.;3],f,1.,wide));
 assert!(null_elbow(30.,[0.;3],f,1.,wide));
 assert!([0.6,0.8,1.0,1.2,1.5,1.8,2.1].into_iter().any(|d|(22..38).any(|t|
   null_elbow(t as f32,[0.;3],f,1.,[[-0.31,0.,d-0.31],[0.31,1.8,d+0.31]]))));

 assert!(!null_elbow(30.,[0.;3],f,1.,[[9.,0.,9.],[10.,2.,10.]]));
}
/// Before an attack is committed, simulate only authored root displacement
/// and its actual contact windows. Some authored special clips have short
/// contacts between the usual start/middle/end probes; sample each tick
/// of these bounded special windows, preserving the existing search elsewhere.
/// An attack that cannot touch this target
/// should be replaced by another source action or normal navigation.
pub fn predicts(spec:super::rig_combo::Spec,at:V,target:V,forward:[f64;2],scale:f64,bounds:Bounds,min_gap:f64)->bool{
 let mut pos=at;let mut prev=at;let mut vy=if super::rig_combo::jump_on_start(spec.code){0.42}else{0.};
 for age in 0..spec.release(){
  if age>0{
   prev=pos;
   if let Some(mut d)=rig_pose::root_delta(spec.code,(age-1)as f32,age as f32,forward){
    let f=[target[0]-pos[0],target[2]-pos[2]];let distance=f[0].hypot(f[1]);
    if distance>0.001{let toward=(d[0]*f[0]+d[2]*f[1])/distance;let allowed=(distance-min_gap).max(0.);
     if toward>allowed{let excess=toward-allowed;d[0]-=f[0]/distance*excess;d[2]-=f[1]/distance*excess;}
    }
    pos=add(pos,d);pos[1]=pos[1].max(at[1]);
   }
   if let Some(y)=rig_pose::vertical_offset(spec.code,age as f32){pos[1]=at[1]+y;}
   if super::rig_combo::jump_on_start(spec.code){pos[1]=(pos[1]+vy).max(at[1]);vy=(vy-0.08)*0.98;if pos[1]==at[1]&&vy<0.{vy=0.;}else if pos[1]>at[1]&&let Some(n)=super::rig_combo::descent_hook(spec.code,u64::from(age)){vy=vy.min(n);}}
  }
  for (i,w) in spec.windows.iter().enumerate(){if (w.start..w.end).contains(&age)&&(super::rig_combo::null_code(spec.code)||super::rig_combo::reaper_code(spec.code)||matches!(spec.code,12..=19|24..=29|69|74|75|79|80|93|99|105|111|117|123|129)||w.end-w.start<=4||age==w.start||age==w.end-1||age==(w.start+w.end)/2)&&contact(spec.code,i,age as f32,pos,prev,forward,scale,bounds){return true}}
 }
 false
}
#[test]fn source_sat_rejects_separated_and_accepts_rotated_intersection(){
 let b=WorldBox{center:[0.,1.,0.],axes:[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]],half:[0.3,0.2,1.]};
 assert!(intersects(b,[[-0.1,0.9,0.8],[0.1,1.1,1.2]]));
 assert!(!intersects(b,[[1.,0.9,0.8],[1.2,1.1,1.2]]));
 let mut b=b;let c=std::f64::consts::FRAC_1_SQRT_2;b.axes=[[c,0.,-c],[0.,1.,0.],[c,0.,c]];
 assert!(intersects(b,[[0.6,0.9,0.6],[0.8,1.1,0.8]]));
 assert!(!intersects(b,[[0.6,0.9,-0.8],[0.8,1.1,-0.6]]));
}
#[test]fn every_authorized_damage_window_has_source_geometry(){
 for code in 1..=261{if let Some(s)=super::rig_combo::by_code(code){for i in 0..s.windows.len(){assert!(!data::colliders(code,i).is_empty(),"{code}/{i}");}}}
 // No colliders for evasive animation.
 assert!(data::colliders(178,0).is_empty());
}
#[test]fn basic_melee_contact_reaches_normal_humanoid(){
 let mut found=false;
 for code in [70,71,72,73,82,88,100,124,172,176,177,186,187]{
  let spec=super::rig_combo::by_code(code).unwrap();
  let mut hit_at=Vec::new();
  for d in [0.9,1.2,1.5,1.8,2.1,2.4,2.7,3.]{
   let bb=[[-0.31,0.,d-0.31],[0.31,1.8,d+0.31]];
   let mut at=[0.;3];let mut before=at;let mut ok=false;
   for age in 0..=spec.duration{
    if age>0{before=at;if let Some(delta)=rig_pose::root_delta(code,(age-1)as f32,age as f32,[0.,1.]){at=add(at,delta);at[2]=at[2].min(d-0.75);at[1]=at[1].max(0.);}}
    for (i,w) in spec.windows.iter().enumerate(){if (w.start..w.end).contains(&age)&&contact(code,i,age as f32,at,before,[0.,1.],1.,bb){ok=true}}
   }
   if ok{hit_at.push(d);if code==70{found=true}}
  }
  if code==70{assert!(hit_at.contains(&1.8));}
 }
 assert!(found);
 let s=super::rig_combo::by_code(70).unwrap();
 assert!(predicts(s,[0.;3],[0.,0.,1.8],[0.,1.],1.,[[-0.31,0.,1.49],[0.31,1.8,2.11]],0.75));
 assert!(!predicts(s,[0.;3],[0.,0.,8.],[0.,1.],1.,[[-0.31,0.,7.69],[0.31,1.8,8.31]],0.75));
 assert!(!contact(70,0,2.,[0.;3],[0.;3],[0.,1.],1.,[[-4.,-4.,-4.],[4.,4.,4.]]));

}

#[test]fn extra_attack_colliders_follow_source_and_can_reach(){
 let elbow=data::colliders(251,1)[0];assert_eq!(elbow.anchor,Anchor::RightArm);assert_eq!(elbow.half,[0.45,0.625,0.31]);assert_eq!(elbow.center,[0.,0.38,0.]);
 assert_eq!(data::colliders(254,0)[0].anchor,Anchor::RightArm);
 for code in [12,13,14,15,16,17,18,19,24,25,26,27,28,29,69,74,75,79,80,93,99,105,111,117,123,129,81,87,135,141,147,152,153,158,250,251,252,253,254,255]{
  let spec=super::rig_combo::by_code(code).unwrap();
  let plausible=[0.8,1.0,1.25,1.5,1.8,2.1,2.4,2.7,3.].into_iter().any(|d|predicts(spec,[0.;3],[0.,0.,d],[0.,1.],1.,[[-0.31,0.,d-0.31],[0.31,1.8,d+0.31]],0.65));
  assert!(plausible,"authored animation {code} cannot contact an ordinary humanoid");
  assert!(!contact(code,0,0.,[0.;3],[0.;3],[0.,1.],1.,[[-4.,-4.,-4.],[4.,4.,4.]]));
  assert!(!contact(code,0,100.,[0.;3],[0.;3],[0.,1.],1.,[[-4.,-4.,-4.],[4.,4.,4.]]));
 }
}

#[test]fn dual_extra_hitboxes_use_both_real_weapon_anchors(){
 assert_eq!(data::colliders(99,0).iter().map(|c|c.anchor).collect::<Vec<_>>(),vec![Anchor::RightTool,Anchor::LeftTool]);
 assert_eq!(data::colliders(123,0)[0].anchor,Anchor::RightTool);
 assert_eq!(data::colliders(123,1)[0].anchor,Anchor::LeftTool);
 assert!(data::colliders(99,1).is_empty());
 // This source swing contacts only at ticks 12–13 at normal close range.
 // The old start/15/end-minus-one probe missed it and never selected it.
 let sword=super::rig_combo::by_code(99).unwrap();
 assert!(predicts(sword,[0.;3],[0.,0.,1.],[0.,1.],1.,[[-0.31,0.,0.69],[0.31,1.8,1.31]],0.65));
 assert!(!predicts(sword,[0.;3],[0.,0.,8.],[0.,1.],1.,[[-0.31,0.,7.69],[0.31,1.8,8.31]],0.65));

}
#[test]fn aegis_extra_has_original_sword_contact_shapes(){
 let s=super::rig_combo::by_code(62).unwrap();for (i,w)in s.windows.iter().enumerate(){assert_eq!(data::colliders(62,i).len(),1);assert_eq!(data::colliders(62,i)[0].anchor,Anchor::RightTool);assert!(!contact(62,i,f32::from(w.end),[0.;3],[0.;3],[0.,1.],1.,[[-10.;3],[10.;3]]));}
}

#[test]fn reaper_uses_original_scythe_collider_all_windows(){
 for code in [81,87,135,141,147,152,153,158]{
  let s=super::rig_combo::by_code(code).unwrap();
  for (i,w) in s.windows.iter().enumerate(){
   let c=data::colliders(code,i);assert_eq!(c.len(),1);
   assert_eq!(c[0].anchor,Anchor::RightTool);assert_eq!(c[0].half,[0.29,0.21,0.91]);assert_eq!(c[0].center,[0.,0.,-0.82]);
   assert!(!contact(code,i,f32::from(w.end),[0.;3],[0.;3],[0.,1.],1.,[[-10.;3],[10.;3]]));
  }
 }
}

#[test]fn source_null_elbows_have_every_contact_window(){
 for code in 256..=261{
  let s=super::rig_combo::by_code(code).unwrap();
  let wide=[[-20.,-20.,-20.],[20.,20.,20.]];
  for (i,w) in s.windows.iter().enumerate(){
   assert!(!contact(code,i,f32::from(w.start)-1.,[0.;3],[0.;3],[0.,1.],1.,wide));
   assert!(contact(code,i,f32::from(w.start),[0.;3],[0.;3],[0.,1.],1.,wide),"{code}/{i}");
   assert!(!contact(code,i,f32::from(w.end),[0.;3],[0.;3],[0.,1.],1.,wide));
   assert!(!contact(code,i,f32::from(w.start),[0.;3],[0.;3],[0.,1.],1.,[[40.;3],[42.;3]]));
  }
 }
}
#[test]fn null_attacks_can_contact_real_humanoid_bounds(){
 for code in 256..=261{
  let s=super::rig_combo::by_code(code).unwrap();
  assert!([0.65,0.8,1.,1.25,1.5,1.8,2.1,2.4,2.7,3.].into_iter().any(|d|predicts(s,[0.;3],[0.,0.,d],[0.,1.],1.,[[-0.31,0.,d-0.31],[0.31,1.8,d+0.31]],0.65)),"{code}");
 }
}

#[test]fn woopie_dual_real_windows_and_normal_humanoid_reach(){
 for code in 268..=270{
  let s=super::rig_combo::by_code(code).unwrap();
  let wide=[[-20.,-20.,-20.],[20.,20.,20.]];
  for (i,w) in s.windows.iter().enumerate(){
   assert!(!contact(code,i,f32::from(w.start)-1.,[0.;3],[0.;3],[0.,1.],1.,wide));
   assert!(contact(code,i,f32::from(w.start),[0.;3],[0.;3],[0.,1.],1.,wide));
   assert!(!contact(code,i,f32::from(w.end),[0.;3],[0.;3],[0.,1.],1.,wide));
   assert!(!contact(code,i,f32::from(w.start),[0.;3],[0.;3],[0.,1.],1.,[[40.;3],[42.;3]]));
  }
  assert!([0.65,0.8,1.,1.25,1.5,1.8,2.1,2.4,2.7,3.].into_iter().any(|d|predicts(s,[0.;3],[0.,0.,d],[0.,1.],1.,[[-0.31,0.,d-0.31],[0.31,1.8,d+0.31]],0.65)), "{code}");
 }
}

#[test]fn woopie_ultimate_contact_is_pose_driven_and_window_scoped(){
 use super::rig_combo::{WOOPIE_FLY,WOOPIE_RUSH};
 for code in [WOOPIE_FLY,WOOPIE_RUSH]{
  let spec=super::rig_combo::by_code(code).unwrap();
  let w=spec.windows[0];
  let age=f32::from(w.start)+1.;
  let c=data::colliders(code,0)[0];
  let at=[0.,rig_pose::vertical_offset(code,age).unwrap_or(0.),0.];
  let b=world_box(code,rig_pose::sample(code,age).unwrap(),&c,at,[0.,1.],1.);
  let bounds=[b.center.map(|p|p-0.08),b.center.map(|p|p+0.08)];
  assert!(contact(code,0,age,at,at,[0.,1.],1.,bounds));
  assert!(!contact(code,0,f32::from(w.end),at,at,[0.,1.],1.,bounds));
  let far=bounds.map(|v|v.map(|p|p+50.));
  assert!(!contact(code,0,age,at,at,[0.,1.],1.,far));
 }
}

#[test]fn single_woopie_thrust_contact_and_recovery_are_separate(){
 let code=super::rig_combo::WOOPIE_THRUST;
 let c=data::colliders(code,0)[0];let at=[0.;3];
 let b=world_box(code,rig_pose::sample(code,12.).unwrap(),&c,at,[0.,1.],1.);
 let bounds=[b.center.map(|p|p-0.08),b.center.map(|p|p+0.08)];
 assert!(contact(code,0,12.,at,at,[0.,1.],1.,bounds));
 assert!(!contact(code,0,8.,at,at,[0.,1.],1.,bounds));
 assert!(!contact(code,0,20.,at,at,[0.,1.],1.,bounds));
}

#[test]fn dual_axe_all_sixteen_windows_sample_real_independent_axe_boxes(){
 use super::rig_combo::{DUAL_AXE_ULT,RIGHT};
 let code=DUAL_AXE_ULT;let spec=super::rig_combo::by_code(code).unwrap();let at=[0.;3];
 for (i,w) in spec.windows.iter().enumerate(){
  let cs=data::colliders(code,i);assert_eq!(cs.len(),1);
  let c=cs[0];assert_eq!(c.anchor,if w.hands==RIGHT{rig_pose::Anchor::RightTool}else{rig_pose::Anchor::LeftTool});
  assert_eq!(c.half,[0.26,0.27,0.55]);
  let age=f32::from(w.start);
  let b=world_box(code,rig_pose::sample(code,age).unwrap(),&c,at,[0.,1.],1.);
  let bounds=[b.center.map(|p|p-0.08),b.center.map(|p|p+0.08)];
  assert!(contact(code,i,age,at,at,[0.,1.],1.,bounds),"window {i}");
  assert!(!contact(code,i,f32::from(w.end),at,at,[0.,1.],1.,bounds));
 }
 assert!(data::colliders(code,16).is_empty());
}

#[test]fn hooked_contacts_use_original_hand_and_exact_windows(){
 for code in 275..=278{
  let spec=super::rig_combo::by_code(code).unwrap();
  for (i,w) in spec.windows.iter().enumerate(){
   let c=data::colliders(code,i);assert_eq!(c.len(),1);assert_eq!(c[0].anchor,if w.hands==super::rig_combo::LEFT{Anchor::LeftTool}else{Anchor::RightTool});
   let at=[0.;3];let dir=[0.,1.];let t=w.start as f32;let center=world_box(code,rig_pose::sample(code,t).unwrap(),&c[0],at,dir,1.).center;
   let bounds=[center.map(|v|v-0.08),center.map(|v|v+0.08)];
   assert!(contact(code,i,t,at,at,dir,1.,bounds));
   assert!(!contact(code,i,w.end as f32,at,at,dir,1.,bounds));
  }
 }
}

#[test]fn earth_axe_contact_uses_source_single_axe_and_no_ult_damage(){
 let extra=super::rig_combo::EARTH_AXE_EXTRA;let ult=super::rig_combo::EARTH_AXE_ULT;
 let c=data::colliders(extra,0);assert_eq!(c.len(),1);assert_eq!(c[0].anchor,Anchor::RightTool);assert_eq!(c[0].half,[0.26,0.27,0.55]);
 let at=[0.;3];let dir=[0.,1.];let center=world_box(extra,rig_pose::sample(extra,6.).unwrap(),&c[0],at,dir,1.).center;
 let bounds=[center.map(|v|v-0.08),center.map(|v|v+0.08)];
 assert!(contact(extra,0,6.,at,at,dir,1.,bounds));assert!(!contact(extra,0,8.,at,at,dir,1.,bounds));
 assert!(data::colliders(ult,0).is_empty());assert!(!contact(ult,0,4.,at,at,dir,1.,bounds));
}
#[test]fn diamond_specials_use_source_right_sword_only_in_live_window(){
 use super::rig_combo::{DIAMOND_ATTRACTOR_ULT,DIAMOND_BLASTER_ULT};
 assert!(data::colliders(DIAMOND_ATTRACTOR_ULT,0).is_empty());
 let c=data::colliders(DIAMOND_BLASTER_ULT,0);assert_eq!(c.len(),1);assert_eq!(c[0].anchor,Anchor::RightTool);
 assert_eq!(c[0].half,[0.15,0.15,0.58]);assert_eq!(c[0].center,[0.,0.,-0.53]);
 assert!(data::colliders(DIAMOND_BLASTER_ULT,1).is_empty());
 let broad=[[-100.;3],[100.;3]];
 for tick in 0..=17{
  assert_eq!(contact(DIAMOND_BLASTER_ULT,0,tick as f32,[0.;3],[0.;3],[0.,1.],1.,broad),(1..15).contains(&tick));
  assert!(!contact(DIAMOND_ATTRACTOR_ULT,0,tick as f32,[0.;3],[0.;3],[0.,1.],1.,broad));
 }
}

#[test]fn hacker_ultimate_five_native_sword_windows(){
 let code=super::rig_combo::HACKER_ULT;
 let spec=super::rig_combo::by_code(code).unwrap();
 let broad=[[-100.;3],[100.;3]];
 for (i,w) in spec.windows.iter().enumerate(){
  let c=data::colliders(code,i);assert_eq!(c.len(),1);assert_eq!(c[0].anchor,Anchor::RightTool);
  for tick in 0..48{assert_eq!(contact(code,i,tick as f32,[0.;3],[0.;3],[0.,1.],1.,broad),(w.start..w.end).contains(&tick));}
 }
 assert!(data::colliders(code,5).is_empty());
}

#[test]fn black_fire_original_empty_window_cannot_hit_even_overlapping_target(){
 let code=super::rig_combo::BLACK_FIRE_ULT;
 assert!(data::colliders(code,0).is_empty());
 let broad=[[-100.;3],[100.;3]];
 for t in 0..=30{assert!(!contact(code,0,t as f32,[0.;3],[0.;3],[0.,1.],1.,broad));}
}

#[test]fn sickle_uses_three_source_spear_colliders(){
 let code=super::rig_combo::SICKLE_ULT;
 for i in 0..3{let c=data::colliders(code,i);assert_eq!(c.len(),1);
  assert_eq!(c[0].anchor,super::rig_pose::Anchor::RightTool);
  assert_eq!(c[0].half,[0.12,0.12,1.025]);assert_eq!(c[0].center,[0.,0.,-0.96]);}
 assert!(data::colliders(code,3).is_empty());
}

#[test]fn staff_uses_two_source_spear_colliders(){
 let code=super::rig_combo::STAFF_ULT;
 for i in 0..2{let c=data::colliders(code,i);assert_eq!(c.len(),1);
  assert_eq!(c[0].anchor,super::rig_pose::Anchor::RightTool);
  assert_eq!(c[0].half,[0.12,0.12,1.025]);assert_eq!(c[0].center,[0.,0.,-0.96]);}
 assert!(data::colliders(code,2).is_empty());
}

#[cfg(test)]
pub(crate) fn has_source_colliders(code:u16,i:usize)->bool{!data::colliders(code,i).is_empty()}

#[test]fn fist_extra_source_foot_volume_and_window(){
 let code=super::rig_combo::FIST_EXTRA;let c=data::colliders(code,0);
 assert_eq!(c.len(),1);assert_eq!(c[0].anchor,Anchor::RightLowerLeg);assert_eq!(c[0].half,[0.22,0.18,0.28]);assert_eq!(c[0].center,[0.,0.,-0.16]);
 let bounds=[[-10.;3],[10.;3]];
 for t in 0..=32{assert_eq!(contact(code,0,t as f32,[0.;3],[0.;3],[0.,1.],1.,bounds),(9..17).contains(&t));}
 assert!(data::colliders(code,1).is_empty());
}

#[test]fn obsidian_original_special_contact_windows_and_joint_shape(){
 use super::rig_combo::*;
 for (code,anchor) in [(OBSIDIAN_DASH,Anchor::LeftArm),(OBSIDIAN_JUMP,Anchor::RightLowerLeg),(OBSIDIAN_EXTRA,Anchor::RightArm)]{
  let s=by_code(code).unwrap();let w=s.windows[0];let c=data::colliders(code,0);assert_eq!(c.len(),1);assert_eq!(c[0].anchor,anchor);
  let p=[2.,64.,-4.];let dir=[0.,1.];let t=f32::from(w.start);
  let center=world_box(code,rig_pose::sample(code,t).unwrap(),&c[0],p,dir,1.).center;
  let bb=[center.map(|v|v-0.08),center.map(|v|v+0.08)];
  assert!(contact(code,0,t,p,p,dir,1.,bb));assert!(!contact(code,0,f32::from(w.end),p,p,dir,1.,bb));
  assert!(data::colliders(code,1).is_empty());
 }
}

#[test]fn obsidian_ultimates_have_real_elbows_not_placeholder_radius(){
 let base=[2.,64.,-4.];let dir=[0.,1.];
 for (code,start,end,count) in [(291,2,12,1),(293,10,22,2),(294,10,18,2)]{
  let c=data::colliders(code,0);assert_eq!(c.len(),count);
  assert_eq!(c[0].anchor,Anchor::RightArm);
  if count==2{assert_eq!(c[1].anchor,Anchor::LeftArm);}
  for shape in c{
   let center=world_box(code,rig_pose::sample(code,start as f32).unwrap(),shape,base,dir,1.).center;
   let bb=[center.map(|v|v-0.08),center.map(|v|v+0.08)];
   assert!(contact(code,0,start as f32,base,base,dir,1.,bb));
   assert!(!contact(code,0,end as f32,base,base,dir,1.,bb));
  }
 }
 assert!(data::colliders(292,0).is_empty());
 for age in 0..51{assert!(!contact(292,0,age as f32,base,base,dir,1.,[[-100.;3],[100.;3]]));}
}

#[test]fn mounted_sword_verifies_actual_pose_contact_only_in_window(){
 let code=super::rig_combo::MOUNT_ATTACK;let pos=[0.,1.5,0.];let facing=[0.,1.];
 let frame=rig_pose::sample(code,4.).unwrap();let c=&data::colliders(code,0)[0];
 let b=world_box(code,frame,c,pos,facing,1.);
 let bb=[b.center.map(|x|x-0.05),b.center.map(|x|x+0.05)];
 assert!(contact(code,0,4.,pos,pos,facing,1.,bb));
 assert!(!contact(code,0,1.,pos,pos,facing,1.,bb));
 assert!(!contact(code,0,6.,pos,pos,facing,1.,bb));
 assert!(!contact(code,0,4.,pos,pos,facing,1.,[[8.,8.,8.],[9.,9.,9.]]));
}

#[test]fn glaive_ultimate_source_colliders_are_active_only_in_authored_window(){
 let pos=[2.,64.,-4.];let dir=[0.,1.];
 for (code,start,end) in [(312,17.,22.),(313,23.,26.)]{
  let c=data::colliders(code,0);assert_eq!(c.len(),1);
  assert_eq!(c[0].anchor,Anchor::RightTool);assert_eq!(c[0].half,[0.17,0.17,1.025]);
  assert_eq!(c[0].center,[0.,0.,-0.95]);
  let b=world_box(code,rig_pose::sample(code,start).unwrap(),&c[0],pos,dir,1.);
  let target=[b.center.map(|v|v-0.05),b.center.map(|v|v+0.05)];
  assert!(contact(code,0,start,pos,pos,dir,1.,target));
  assert!(!contact(code,0,start-1.,pos,pos,dir,1.,target));
  assert!(!contact(code,0,end,pos,pos,dir,1.,target));
  assert!(data::colliders(code,1).is_empty());
 }
}

#[test]fn source_sledgehammer_ult_has_exact_contact_and_no_wave_melee(){
 let code=super::rig_combo::SLEDGE_ULT;let pos=[2.,64.,-4.];let dir=[0.,1.];
 let c=data::colliders(code,0);assert_eq!(c.len(),1);assert_eq!(c[0].anchor,Anchor::RightTool);
 assert_eq!(c[0].half,[0.31,0.31,0.725]);assert_eq!(c[0].center,[0.,0.,-0.63]);
 let b=world_box(code,rig_pose::sample(code,11.).unwrap(),&c[0],pos,dir,1.);
 let target=[b.center.map(|v|v-0.05),b.center.map(|v|v+0.05)];
 assert!(contact(code,0,11.,pos,pos,dir,1.,target));
 assert!(!contact(code,0,10.,pos,pos,dir,1.,target));assert!(!contact(code,0,20.,pos,pos,dir,1.,target));
 assert!(data::colliders(super::rig_combo::SLEDGE_EXTRA_ULT,0).is_empty());
}
