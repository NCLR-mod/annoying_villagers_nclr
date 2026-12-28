//! Exact upstream generated rig position/rotation tracks, retargeted to the
//! NCLR humanoid cuboid renderer. GPL-3.0, original PlaIsMe/AnnoyingLib
//! d9aadbfe012bc4f3387ffe63e817ea42ec28b598. Editable numeric channels and
//! reproducible converter are in tools/rig_pose_tracks.json and tools/.
use mod_api::BlockEntityDrawContext;
const DATA:&[u8]=include_bytes!("rig_pose_data.bin");
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(usize)]
pub enum Anchor{Body=0,Head=1,RightArm=2,RightHand=3,RightTool=4,LeftArm=5,LeftHand=6,LeftTool=7,RightLeg=8,RightLowerLeg=9,LeftLeg=10,LeftLowerLeg=11}
const ANCHORS:[Anchor;12]=[Anchor::Body,Anchor::Head,Anchor::RightArm,Anchor::RightHand,Anchor::RightTool,Anchor::LeftArm,Anchor::LeftHand,Anchor::LeftTool,Anchor::RightLeg,Anchor::RightLowerLeg,Anchor::LeftLeg,Anchor::LeftLowerLeg];
#[derive(Clone,Copy,Debug,Default)]
pub struct Pose{pub pos:[f32;3],pub rot:[f32;3]}
#[derive(Clone,Copy)]
pub struct Frame{parts:[Pose;12],vertical:bool}
impl Frame{pub fn get(self,a:Anchor)->Pose{self.parts[a as usize]}}
fn read32(at:usize)->Option<u32>{Some(u32::from_le_bytes(DATA.get(at..at.checked_add(4)?)?.try_into().ok()?))}
fn read16(at:usize)->Option<u16>{Some(u16::from_le_bytes(DATA.get(at..at.checked_add(2)?)?.try_into().ok()?))}
fn f32_at(at:usize)->Option<f32>{let f=f32::from_bits(read32(at)?);f.is_finite().then_some(f)}
fn key(at:usize,i:usize)->Option<(f32,[f32;3])>{let x=at.checked_add(i.checked_mul(16)?)?;Some((f32_at(x)?,[f32_at(x+4)?,f32_at(x+8)?,f32_at(x+12)?]))}
fn track(at:usize,n:usize,t:f32)->Option<[f32;3]>{
 if n==0{return Some([0.;3])}
 let(a0,p0)=key(at,0)?;if t<=a0{return Some(p0)}
 let(a1,p1)=key(at,n-1)?;if t>=a1{return Some(p1)}
 let(mut lo,mut hi)=(0,n-1);while hi-lo>1{let mid=(lo+hi)/2;if key(at,mid)?.0<t{lo=mid}else{hi=mid}}
 let(a,p)=key(at,lo)?;let(b,q)=key(at,hi)?;let alpha=if b>a{((t-a)/(b-a)).clamp(0.,1.)}else{0.};
 Some(std::array::from_fn(|i|p[i]+(q[i]-p[i])*alpha))
}
fn offset(code:u8)->Option<usize>{
 if DATA.get(..8)!=Some(b"AVPOSE1\x00"){return None}
 let off=read32(8+usize::from(code)*4)? as usize;(off>=1032&&off+48<=DATA.len()).then_some(off)
}
pub fn sample(code:u8,tick:f32)->Option<Frame>{
 if !tick.is_finite(){return None}let clip=offset(code)?;let t=tick.max(0.)/20.;let mut parts=[Pose::default();12];
 for a in ANCHORS{
  let p=read32(clip+a as usize*4)? as usize;
  if p==0{continue}
  let n=read16(p)? as usize;let m=read16(p+2)? as usize;
  let pos=track(p+4,n,t)?;let rot=track(p+4+n*16,m,t)?;
  parts[a as usize]=Pose{pos,rot};
 }
 Some(Frame{parts,vertical:super::rig_combo::vertical(code)})
}
/// Source model axes use pixels, Y-down and forward -Z. A 180 degree change
/// of basis about X retargets them into the existing rendered skin geometry
/// (right limb has negative X, Y-up). Z/Y/X order matches RigPoseSampler.
fn rotated(draw:&mut dyn BlockEntityDrawContext,p:Pose,delta:[f32;3],pivot:[f32;3]){
 draw.translate(delta.map(|v|v.clamp(-6.,6.)));
 draw.rotate_about([0.,0.,1.],-p.rot[2],pivot);
 draw.rotate_about([0.,1.,0.],-p.rot[1],pivot);
 draw.rotate_about([1.,0.,0.],p.rot[0],pivot);
}
// Source RigPoseClip flips authored position Y before sampling the Java
// Y-down rig. Converting to world Y-up therefore restores the authored Y.
pub fn top(draw:&mut dyn BlockEntityDrawContext,frame:Frame,a:Anchor,pivot:[f32;3]){
 let p=frame.get(a);let body=frame.get(Anchor::Body);
 rotated(draw,p,[(p.pos[0]-body.pos[0])/16.,(p.pos[1]-if frame.vertical{body.pos[1]}else{0.})/16.,-(p.pos[2]-body.pos[2])/16.],pivot)
}
pub fn child(draw:&mut dyn BlockEntityDrawContext,frame:Frame,a:Anchor,pivot:[f32;3]){
 let p=frame.get(a);rotated(draw,p,[p.pos[0]/16.,p.pos[1]/16.,-p.pos[2]/16.],pivot)
}
// Preserve the source attack's non-reversing forward root movement: the
// recovery frames must not drag an attacker backwards to its starting point.
fn root(code:u8,tick:f32)->Option<[f32;3]>{
 let clip=offset(code)?;let p=read32(clip)? as usize;
 if p==0{return Some([0.;3])}
 let n=read16(p)? as usize;let at=p+4;if n==0{return Some([0.;3])}
 let time=tick.max(0.)/20.;let (_,start)=key(at,0)?;
 let(mut min,mut max)=(start[2],start[2]);
 for i in 0..n{let(_,v)=key(at,i)?;min=min.min(v[2]);max=max.max(v[2]);}
 let forward=start[2]-min>=max-start[2];
 let mut z=start[2];
 for i in 0..n{let(t,v)=key(at,i)?;if t>time{break}z=if forward{z.min(v[2])}else{z.max(v[2])};}
 let mut v=track(at,n,time)?;if !super::rig_combo::dodge(code){v[2]=if forward{z.min(v[2])}else{z.max(v[2])};}Some(v)
}
// Some authored jumping clips have their dominant vertical excursion
// downward from the source's raised animation origin. Grounded NCLR mobs
// need that trajectory retargeted upward; keep the exact sampled curve.
fn vertical_sign(code:u8)->f64{
 let Some(clip)=offset(code)else{return 1.};
 let Some(p)=read32(clip).map(|v|v as usize).filter(|v|*v>0)else{return 1.};
 let n=read16(p).unwrap_or(0)as usize;let at=p+4;
 let Some((_,start))=key(at,0)else{return 1.};
 let(mut lo,mut hi)=(start[1],start[1]);
 for i in 0..n{if let Some((_,v))=key(at,i){lo=lo.min(v[1]);hi=hi.max(v[1]);}}
 if start[1]-lo>hi-start[1]{-1.}else{1.}
}
pub fn root_delta(code:u8,previous:f32,current:f32,forward:[f64;2])->Option<[f64;3]>{
 if !previous.is_finite()||!current.is_finite()||current<previous{return None}
 let a=root(code,previous)?;let b=root(code,current)?;
 let length=forward[0].hypot(forward[1]);if !length.is_finite()||length<0.001{return None}
 let f=[forward[0]/length,forward[1]/length];
 let side=f64::from(a[0]-b[0])/16.;let front=f64::from(a[2]-b[2])/16.;
 let y=if super::rig_combo::vertical(code){f64::from(b[1]-a[1])/16.*vertical_sign(code)}else{0.};
 let mut d=[-f[1]*side+f[0]*front,y.clamp(-0.5,0.5),f[0]*side+f[1]*front];
 let n=d[0].hypot(d[2]);if n>0.55{d[0]*=0.55/n;d[2]*=0.55/n;}
 if d[0].hypot(d[2]).hypot(d[1])<0.0001{return None}Some(d)
}
// Closing range available before the last authored damage window closes.
// Cap it to prevent huge aggro lurches due to a source clip's extreme points.
pub fn closing_distance(code:u8,end:u8)->f64{
 let (Some(a),Some(b))=(root(code,0.),root(code,f32::from(end)))else{return 0.};
 (f64::from(a[2]-b[2])/16.).clamp(0.,3.)
}
#[test]fn source_root_motion_does_not_reverse_during_recovery(){
 let first=root(70,0.).unwrap();let mut last=first[2];
 for t in 1..=20{let f=root(70,t as f32).unwrap();assert!(f[2]<=last+1e-5);last=f[2];}
 assert!(last<first[2]);let d=root_delta(70,0.,1.,[0.,1.]).unwrap();assert!(d[2]>0.);assert!(d[0].hypot(d[2])<=0.55);
 assert!(root_delta(70,1.,0.,[0.,1.]).is_none());
 assert!(root_delta(187,4.,5.,[0.,1.]).unwrap()[1]>0.);
}
#[test]fn all_normal_clips_have_actual_upstream_tracks(){
 let mut n=0;for code in 64..=171{if let Some(spec)=super::rig_combo::by_code(code){
  let p=sample(code,0.).unwrap();let q=sample(code,spec.release()as f32).unwrap();
  assert!(p.get(Anchor::Body).pos.iter().all(|v|v.is_finite()));
  assert!(q.get(Anchor::RightArm).rot.iter().all(|v|v.is_finite()));n+=1;
 }}assert_eq!(n,86);
 for code in 172..=219{assert!(sample(code,0.).is_some());assert!(sample(code,8.).is_some());}
 assert!(sample(0,0.).is_none());assert!(sample(255,1.).is_none());assert!(sample(70,f32::NAN).is_none());
}
#[test]fn basic_attack_one_matches_source_keyframes(){
 let f=sample(70,0.).unwrap().get(Anchor::Body);
 assert!((f.pos[0]-0.709).abs()<1e-5);assert!((f.pos[1]+2.721).abs()<1e-5);assert!((f.rot[1]-80.843).abs()<1e-5);
 let f=sample(70,1.).unwrap().get(Anchor::Body);assert!((f.pos[2]+5.659).abs()<1e-4);
 let f=sample(70,0.5).unwrap().get(Anchor::Body);assert!((f.pos[2]-(-0.088-5.659)*0.5).abs()<1e-4);
}
