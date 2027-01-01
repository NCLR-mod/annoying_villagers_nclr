/// Original GPL-3.0-only AvWarden geometry & linear pose tracks. Source pin
/// d9aadbfe012bc4f3387ffe63e817ea42ec28b598. The server still owns the
/// existing bite schedule; model root displacement is visual only.
use mod_api::{BlockEntityDrawContext,CubeFace,EntityRenderState,Tag};
#[derive(Clone,Copy,Default)]
struct Pose{pos:[f32;3],rot:[f32;3]}
struct Cuboid{lo:[f32;3],hi:[f32;3],uv:[f32;2],size:[f32;3]}
struct Bone{offset:[f32;3],rot:[f32;3],children:&'static [usize],cubes:&'static [Cuboid]}
#[path="rig_warden_geometry.rs"]mod geometry;
use geometry::BONES;
const DATA:&[u8]=include_bytes!("rig_warden_data.bin");
pub const FIRST:u16=301;
pub const LAST:u16=310;
pub const CHASE_ACTION:u16=311;
pub const CHASE_LEASE:u16=60;
pub const LENGTHS:[u16;10]=[50,53,53,50,53,47,47,53,50,50];
const SERIES:[&[usize];4]=[&[0,1],&[2,3,4],&[5,6,7],&[8,9]];
const ROOT:usize=0;
const HEAD:usize=3;
const IDLE:usize=10;
const WALK:usize=11;
const DIG:usize=12;
const DEATH:usize=13;
const CHASE:usize=14;
pub fn visual_action(kind:&str,code:u16)->bool{kind==super::elite_knocked::WARDEN&&((FIRST..=LAST).contains(&code)||code==CHASE_ACTION)}
pub fn duration(code:u16)->Option<u16>{if code==CHASE_ACTION{return Some(CHASE_LEASE)}LENGTHS.get(usize::from(code.checked_sub(FIRST)?)).copied()}
/// Select the original consecutive clip and its elapsed time from the same
/// series clock as the real existing bite windows, not from a new timer.
pub fn series_frame(series:usize,elapsed:u64)->Option<(u16,i64)>{
 let mut t=elapsed;
 for &i in SERIES.get(series)?.iter(){
  let d=u64::from(LENGTHS[i]);if t<d{return Some((FIRST+i as u16,t as i64))}t-=d;
 }
 None
}
fn u32_at(at:usize)->Option<u32>{Some(u32::from_le_bytes(DATA.get(at..at.checked_add(4)?)?.try_into().ok()?))}
fn u16_at(at:usize)->Option<u16>{Some(u16::from_le_bytes(DATA.get(at..at.checked_add(2)?)?.try_into().ok()?))}
fn f32_at(at:usize)->Option<f32>{let x=f32::from_bits(u32_at(at)?);x.is_finite().then_some(x)}
fn key(at:usize,i:usize)->Option<(f32,[f32;3])>{let p=at.checked_add(i.checked_mul(16)?)?;Some((f32_at(p)?,[f32_at(p+4)?,f32_at(p+8)?,f32_at(p+12)?]))}
fn track(at:usize,n:usize,t:f32)->Option<[f32;3]>{
 if n==0{return Some([0.;3])}
 let (a,p)=key(at,0)?;if t<=a{return Some(p)}
 let (b,q)=key(at,n-1)?;if t>=b{return Some(q)}
 let(mut lo,mut hi)=(0,n-1);
 while hi-lo>1{let m=(lo+hi)/2;if key(at,m)?.0<t{lo=m}else{hi=m}}
 let(a,p)=key(at,lo)?;let(b,q)=key(at,hi)?;
 let w=if b>a{((t-a)/(b-a)).clamp(0.,1.)}else{1.};
 Some(std::array::from_fn(|i|p[i]+(q[i]-p[i])*w))
}
fn sample(clip:usize,ticks:f32)->Option<[Pose;24]>{
 if !ticks.is_finite()||clip>CHASE||DATA.get(..8)!=Some(b"AVWARD1\0"){return None}
 let at=u32_at(8+clip*4)? as usize;let t=(ticks.max(0.)*50.).floor()/1000.;
 let mut poses=[Pose::default();24];
 for (i,p) in poses.iter_mut().enumerate(){
  let off=u32_at(at+i*4)? as usize;if off==0{continue}
  let n=u16_at(off)? as usize;let m=u16_at(off+2)? as usize;
  p.pos=track(off+4,n,t)?;p.rot=track(off+4+n*16,m,t)?;
 }
 Some(poses)
}
const BASE:&str="minecraft:entity/warden/warden";
const BIOLUM:&str="minecraft:entity/warden/warden_bioluminescent_layer";
const FALLBACK:&str="minecraft:block/sculk";
fn uv(c:&Cuboid)->[Option<[f32;4]>;6]{
 let [u,v]=c.uv;let [w,h,d]=c.size;
 let r=|x:f32,y:f32,w:f32,h:f32|[x/8.,y/8.,(x+w)/8.,(y+h)/8.];
 if d==0.{return [None,None,Some(r(u+w,v,w,h)),Some(r(u,v,w,h)),None,None]}
 [Some(r(u+d+w,v,w,d)),Some(r(u+d,v,w,d)),Some(r(u+2.*d+w,v+d,w,h)),Some(r(u+d,v+d,w,h)),Some(r(u,v+d,d,h)),Some(r(u+d+w,v+d,d,h))]
}
fn draw_part(d:&mut dyn BlockEntityDrawContext,i:usize,poses:&[Pose;24],tint:u32,emissive:bool){
 let b=&BONES[i];let p=poses[i];
 d.push();
 d.translate([(b.offset[0]+p.pos[0])/16.,(b.offset[1]+p.pos[1])/16.,(b.offset[2]-p.pos[2])/16.]);
 d.rotate_about([0.,0.,1.],b.rot[2]-p.rot[2],[0.;3]);d.rotate_about([0.,1.,0.],b.rot[1]-p.rot[1],[0.;3]);d.rotate_about([1.,0.,0.],b.rot[0]+p.rot[0],[0.;3]);
 // The original renderer emits only these eleven actual body/limb parts.
 // Base and overlay reuse the same source UVs; absent vanilla sprites
 // use the previous known sculk palette only for the base mesh.
 let overlay=matches!(i,1|2|3|7|8|11|12|18|19|21|22);
 for c in b.cubes{
  let faces=uv(c);
  if !emissive{
   if !d.cube(c.lo,c.hi,faces.map(|v|v.map(|x|CubeFace::new(BASE).with_uv(x))),tint){
    let _=d.cube(c.lo,c.hi,faces.map(|v|v.map(|_|CubeFace::new(FALLBACK))),tint);
   }
  }else if overlay{
   let _=d.cube(c.lo,c.hi,faces.map(|v|v.map(|x|CubeFace::new(BIOLUM).with_uv(x))),tint);
  }
 }
 for &child in b.children{draw_part(d,child,poses,tint,emissive)}
 d.pop();
}
fn render_frame(action:u16,t:f32,age:f32,speed:f32,walk:f32,death:f32)->Option<[Pose;24]>{
 if death>0.{return sample(DEATH,(death-1.).clamp(0.,40.))}
 if action==CHASE_ACTION{
  // Original chase uses 1.8x locomotion; use the same continuous native
  // walk clock even if the short server lease is refreshed.
  let clock=if speed.abs()>0.001{walk}else{age};
  return sample(CHASE,(clock*1.8).rem_euclid(20.))
 }
 if let Some(len)=duration(action){return sample(usize::from(action-FIRST),t.clamp(0.,f32::from(len)))}
 if action==super::poses::WARDEN_BURROW{
  // Source DIGGING is a 40-tick nonlooping clip; retain the source final
  // frame for the existing 101-tick removal schedule, no extra sinking.
  return sample(DIG,t.clamp(0.,40.))
 }
 if speed.abs()>0.001{return sample(WALK,(walk*2.).rem_euclid(20.))}
 sample(IDLE,age.rem_euclid(60.))
}
pub fn render(e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
 let Some(l)=e.living else{return Ok(())};
 let action=match e.values.get("av_blue_pose"){Some(Tag::Int(v))=>u16::try_from(*v).unwrap_or(0),_=>0};
 let t=match e.values.get("av_blue_pose_tick"){Some(Tag::Int(v))=>*v as f32+e.age.fract(),_=>0.};
 let Some(mut poses)=render_frame(action,t,e.age,l.walk_animation_speed,l.walk_animation_pos,l.death_time)else{return Err("invalid original Warden pose".into())};
 // Exact source model adds bounded head yaw/pitch after its animation.
 poses[HEAD].rot[1]+=l.y_rot.clamp(-60.,60.);poses[HEAD].rot[0]+=l.x_rot.clamp(-30.,30.);
 let tint=if l.has_red_overlay{0xff7777}else{0xffffff};let size=(l.scale*l.age_scale).clamp(0.1,5.);
 d.push();d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);d.scale([size;3]);
 draw_part(d,ROOT,&poses,tint,false);
 d.unlit(true);draw_part(d,ROOT,&poses,tint,true);d.unlit(false);
 d.pop();Ok(())
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn original_series_clock_and_stable_duration(){
  assert_eq!(series_frame(0,0),Some((301,0)));assert_eq!(series_frame(0,49),Some((301,49)));
  assert_eq!(series_frame(0,50),Some((302,0)));assert_eq!(series_frame(0,102),Some((302,52)));assert_eq!(series_frame(0,103),None);
  assert_eq!(series_frame(1,53),Some((304,0)));assert_eq!(series_frame(1,103),Some((305,0)));assert_eq!(series_frame(1,156),None);
  assert_eq!(series_frame(2,94),Some((308,0)));assert_eq!(series_frame(2,147),None);
  assert_eq!(series_frame(3,50),Some((310,0)));assert_eq!(series_frame(3,100),None);
  for a in FIRST..=LAST{assert!(duration(a).unwrap()>0);assert!(visual_action(super::super::elite_knocked::WARDEN,a));assert!(!visual_action(super::super::elite_knocked::KNOCKED,a));}
 }
 #[test]fn original_chase_switch_and_continuity(){
  assert_eq!(duration(CHASE_ACTION),Some(60));
  assert!(visual_action(super::super::elite_knocked::WARDEN,CHASE_ACTION));
  assert!(!visual_action(super::super::elite_knocked::KNOCKED,CHASE_ACTION));
  let a=render_frame(CHASE_ACTION,2.,40.,1.,5.,0.).unwrap();
  let b=render_frame(CHASE_ACTION,42.,40.,1.,5.,0.).unwrap();
  let c=sample(CHASE,9.).unwrap();
  for i in 0..24{assert_eq!(a[i].pos,b[i].pos);assert_eq!(a[i].rot,c[i].rot);}
  let w=render_frame(0,0.,40.,1.,5.,0.).unwrap();
  assert!(a.iter().zip(w).any(|(a,w)|a.rot!=w.rot));
  assert_eq!(render_frame(CHASE_ACTION,0.,0.,0.,0.,1.).unwrap()[0].pos,sample(DEATH,0.).unwrap()[0].pos);
 }
 #[test]fn source_joint_channels_and_geometry(){
  assert_eq!(BONES.len(),24);assert_eq!(BONES.iter().map(|b|b.cubes.len()).sum::<usize>(),21);
  assert_eq!(BONES[ROOT].offset,[0.;3]);
  let a=sample(0,0.).unwrap();let b=sample(0,14.).unwrap();assert!((a[0].pos[1]+0.7459).abs()<0.0001);assert_ne!(a[0].pos,b[0].pos);
  for i in 0..=CHASE{for t in [0.,5.,20.,40.,60.]{assert!(sample(i,t).unwrap().iter().all(|p|p.pos.iter().chain(p.rot.iter()).all(|x|x.is_finite())));}}
  assert!(sample(15,0.).is_none());assert!(sample(0,f32::NAN).is_none());
  assert_eq!(sample(DIG,40.).unwrap()[0].pos,render_frame(super::super::poses::WARDEN_BURROW,100.,0.,0.,0.,0.).unwrap()[0].pos);
  assert_eq!(uv(&BONES[3].cubes[0]).iter().flatten().count(),6);
  assert_eq!(uv(&BONES[4].cubes[0]).iter().flatten().count(),2);
 }
}
