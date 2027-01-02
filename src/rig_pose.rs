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
pub struct Frame{parts:[Pose;12],vertical:bool,mounted:bool}
impl Frame{pub fn get(self,a:Anchor)->Pose{self.parts[a as usize]}}
// Combat and client-only locomotion use independent indexed tables. The
// existing action packet u8 IDs and combat binary remain byte-for-byte stable.
const LOCOMOTION_DATA:&[u8]=include_bytes!("rig_locomotion_data.bin");
struct PoseTable(&'static [u8]);
impl PoseTable{
 fn read32(&self,at:usize)->Option<u32>{Some(u32::from_le_bytes(self.0.get(at..at.checked_add(4)?)?.try_into().ok()?))}
 fn read16(&self,at:usize)->Option<u16>{Some(u16::from_le_bytes(self.0.get(at..at.checked_add(2)?)?.try_into().ok()?))}
 fn f32_at(&self,at:usize)->Option<f32>{let f=f32::from_bits(self.read32(at)?);f.is_finite().then_some(f)}
 fn key(&self,at:usize,i:usize)->Option<(f32,[f32;3])>{let x=at.checked_add(i.checked_mul(16)?)?;Some((self.f32_at(x)?,[self.f32_at(x+4)?,self.f32_at(x+8)?,self.f32_at(x+12)?]))}
 fn track(&self,at:usize,n:usize,t:f32)->Option<[f32;3]>{
  if n==0{return Some([0.;3])}
  let(a0,p0)=self.key(at,0)?;if t<=a0{return Some(p0)}
  let(a1,p1)=self.key(at,n-1)?;if t>=a1{return Some(p1)}
  let(mut lo,mut hi)=(0,n-1);while hi-lo>1{let mid=(lo+hi)/2;if self.key(at,mid)?.0<t{lo=mid}else{hi=mid}}
  let(a,p)=self.key(at,lo)?;let(b,q)=self.key(at,hi)?;let alpha=if b>a{((t-a)/(b-a)).clamp(0.,1.)}else{0.};
  Some(std::array::from_fn(|i|p[i]+(q[i]-p[i])*alpha))
 }
 fn offset(&self,code:u8)->Option<usize>{
  if self.0.get(..8)!=Some(b"AVPOSE1\x00"){return None}
  let off=self.read32(8+usize::from(code)*4)? as usize;(off>=1032&&off+48<=self.0.len()).then_some(off)
 }
 fn sample(&self,code:u8,seconds:f32,vertical:bool)->Option<Frame>{
  if !seconds.is_finite(){return None}let clip=self.offset(code)?;let t=seconds.max(0.);let mut parts=[Pose::default();12];
  for a in ANCHORS{
   let p=self.read32(clip+a as usize*4)? as usize;if p==0{continue}
   let n=self.read16(p)? as usize;let m=self.read16(p+2)? as usize;
   let pos=self.track(p+4,n,t)?;let rot=self.track(p+4+n*16,m,t)?;
   parts[a as usize]=Pose{pos,rot};
  }
  Some(Frame{parts,vertical,mounted:false})
 }
}
const COMBAT:PoseTable=PoseTable(DATA);
const LOCOMOTION:PoseTable=PoseTable(LOCOMOTION_DATA);
const UTILITY_DATA:&[u8]=include_bytes!("rig_utility_data.bin");
const UTILITY:PoseTable=PoseTable(UTILITY_DATA);
const DEATH_DATA:&[u8]=include_bytes!("rig_death_data.bin");
const DEATH:PoseTable=PoseTable(DEATH_DATA);
/// Source ModelRig: ordinary DEATH, three infected actors LAYING_DEATH_DEAD.
/// Special port-only story/Bedrock bodies and Blue Demon's staged death use
/// their existing renderer, not a fabricated original death clip.
pub fn death_style(kind:&str)->u8{
 match kind{
  "infected_player_npc"|"infected_chris"|"infected_the_most_moist_burrit0"=>2,
  "blue_demon"|"elite_herobrine_knocked"=>0,
  k if k.starts_with("animation_")||k.starts_with("bedrock_")=>0,
  _=>1,
 }
}
pub fn sample_death(style:u8,death_ticks:f32)->Option<Frame>{
 if !death_ticks.is_finite()||death_ticks<=0.||!(1..=2).contains(&style){return None}
 // Native death_time already contains the partial tick. The source uses
 // deathTime-1+partialTick and the authored 1.35-second (27t) non-loop clip.
 // Do not prolong the native entity lifetime or accelerate the source clock.
 DEATH.sample(style,(death_ticks-1.).clamp(0.,27.)/20.,false)
}
pub fn death_root(frame:Frame)->[f32;3]{
 let b=frame.get(Anchor::Body);
 // Combat root translation is supplied by actual server movement; death
 // has no such controller. The authored X/Z displacement is visual only.
 [b.pos[0]/16.,0.,-b.pos[2]/16.]
}
#[test]fn source_death_clips_follow_real_native_death_clock(){
 for k in ["infected_player_npc","infected_chris","infected_the_most_moist_burrit0"]{assert_eq!(death_style(k),2);}
 for k in ["animation_mustard","bedrock_copper_scout","elite_herobrine_knocked","blue_demon"]{assert_eq!(death_style(k),0);}
 assert_eq!(death_style("player_high"),1);
 assert!(sample_death(1,0.).is_none());assert!(sample_death(0,10.).is_none());
 assert!(sample_death(1,f32::NAN).is_none());
 let first=sample_death(1,1.).unwrap();let mid=sample_death(1,10.).unwrap();let end=sample_death(1,28.).unwrap();
 assert_ne!(first.get(Anchor::Body).rot,mid.get(Anchor::Body).rot);
 assert_ne!(death_root(first),death_root(mid));
 assert_eq!(end.get(Anchor::Body).rot,sample_death(1,100.).unwrap().get(Anchor::Body).rot);
 let infected=sample_death(2,10.).unwrap();assert!((infected.get(Anchor::Body).rot[0]+88.606).abs()<0.01);
 assert_ne!(mid.get(Anchor::Body).rot,infected.get(Anchor::Body).rot);
}

fn read32(at:usize)->Option<u32>{COMBAT.read32(at)}
fn read16(at:usize)->Option<u16>{COMBAT.read16(at)}
fn key(at:usize,i:usize)->Option<(f32,[f32;3])>{COMBAT.key(at,i)}
fn track(at:usize,n:usize,t:f32)->Option<[f32;3]>{COMBAT.track(at,n,t)}
fn offset(code:u8)->Option<usize>{COMBAT.offset(code)}
// Existing NULL_CHARGE wire 52, source NULL_ATTACK5; independent table.
const NULL_HOLE:PoseTable=PoseTable(include_bytes!("rig_null_hole_data.bin"));
const NULL_SUMMON:PoseTable=PoseTable(include_bytes!("rig_null_summon_data.bin"));
const NULL_RELEASE:PoseTable=PoseTable(include_bytes!("rig_null_release_data.bin"));
// Extended wire IDs map to independent local clip indices 1..6. Every
// previous AVPOSE1 binary and u8 index is unchanged.
const NULL_NORMAL:PoseTable=PoseTable(include_bytes!("rig_null_normal_data.bin"));
const WOOPIE_DUAL:PoseTable=PoseTable(include_bytes!("rig_woopie_dual_data.bin"));
const WOOPIE_ULT:PoseTable=PoseTable(include_bytes!("rig_woopie_ult_data.bin"));
const WOOPIE_SINGLE:PoseTable=PoseTable(include_bytes!("rig_woopie_single_data.bin"));
const HOOKED:PoseTable=PoseTable(include_bytes!("rig_hooked_data.bin"));
const DUAL_AXE:PoseTable=PoseTable(include_bytes!("rig_dual_axe_data.bin"));
const EARTH_AXE:PoseTable=PoseTable(include_bytes!("rig_earth_axe_data.bin"));
const DIAMOND_ULT:PoseTable=PoseTable(include_bytes!("rig_diamond_ult_data.bin"));
const HACKER_ULT:PoseTable=PoseTable(include_bytes!("rig_hacker_ult_data.bin"));
const BLACK_FIRE_ULT:PoseTable=PoseTable(include_bytes!("rig_black_fire_ult_data.bin"));
const OBSIDIAN_ULTIMATE:PoseTable=PoseTable(include_bytes!("rig_obsidian_ultimate_data.bin"));
const OBSIDIAN_SPECIAL:PoseTable=PoseTable(include_bytes!("rig_obsidian_special_data.bin"));
const MOUNT:PoseTable=PoseTable(include_bytes!("rig_mount_data.bin"));
const FIST_EXTRA:PoseTable=PoseTable(include_bytes!("rig_fist_extra_data.bin"));
const STAFF_ULT:PoseTable=PoseTable(include_bytes!("rig_staff_ult_data.bin"));
const SICKLE_ULT:PoseTable=PoseTable(include_bytes!("rig_sickle_ult_data.bin"));
const GLAIVE_ULT:PoseTable=PoseTable(include_bytes!("rig_glaive_ult_data.bin"));
const REAPER_COMMAND:PoseTable=PoseTable(include_bytes!("rig_reaper_command_data.bin"));
const SWORDSMAN_ULT:PoseTable=PoseTable(include_bytes!("rig_swordsman_ult_data.bin"));
const SLEDGE_ULT:PoseTable=PoseTable(include_bytes!("rig_sledge_ult_data.bin"));
fn combat_table(code:u16)->Option<(&'static PoseTable,u8)>{
 if super::rig_combo::swordsman_ult(code){return Some((&SWORDSMAN_ULT,u8::try_from(code-315).ok()?))}
 if super::rig_combo::sledge_ult(code){return Some((&SLEDGE_ULT,u8::try_from(code-313).ok()?))}
 if super::rig_combo::glaive_ult(code){return Some((&GLAIVE_ULT,u8::try_from(code-311).ok()?))}
 if code==super::rig_combo::MOUNT_ATTACK{return Some((&MOUNT,1))}
 if code==super::rig_combo::DUAL_OBSIDIAN_EXTRA{return Some((&OBSIDIAN_SPECIAL,4))}
 if (291..=294).contains(&code){return Some((&OBSIDIAN_ULTIMATE,u8::try_from(code-290).ok()?))}
 if super::rig_combo::obsidian_special(code){return Some((&OBSIDIAN_SPECIAL,u8::try_from(code-287).ok()?))}
 if code==super::rig_combo::FIST_EXTRA{return Some((&FIST_EXTRA,1))}
 if code==super::rig_combo::STAFF_ULT{return Some((&STAFF_ULT,1))}
 if code==super::rig_combo::SICKLE_ULT{return Some((&SICKLE_ULT,1))}
 if code==super::rig_combo::BLACK_FIRE_ULT{return Some((&BLACK_FIRE_ULT,1))}
 if code==super::rig_combo::HACKER_ULT{return Some((&HACKER_ULT,1))}
 if super::rig_combo::diamond_ult_code(code){return Some((&DIAMOND_ULT,u8::try_from(code-280).ok()?))}
 if super::rig_combo::earth_axe_code(code){return Some((&EARTH_AXE,u8::try_from(code-278).ok()?))}
 if super::rig_combo::hook_code(code){return Some((&HOOKED,u8::try_from(code-274).ok()?))}
 if code==super::rig_combo::DUAL_AXE_ULT{return Some((&DUAL_AXE,1))}
 if code==super::rig_combo::WOOPIE_THRUST{return Some((&WOOPIE_SINGLE,1))}
 if super::rig_combo::woopie_ult(code){return Some((&WOOPIE_ULT,u8::try_from(code-270).ok()?))}
 if super::rig_combo::woopie_code(code){return Some((&WOOPIE_DUAL,u8::try_from(code-267).ok()?))}
 if super::rig_combo::null_code(code){return Some((&NULL_NORMAL,u8::try_from(code-255).ok()?))}
 Some((&COMBAT,u8::try_from(code).ok()?))
}
const BLUE_CEREMONY:PoseTable=PoseTable(include_bytes!("rig_blue_ceremony_data.bin"));
fn blue_clip(code:u16)->Option<u8>{
 use super::poses::*;
 Some(match code{BLUE_CEREMONY_FESTIVAL=>1,BLUE_CEREMONY_TRANSFORM=>2,BLUE_TRANSFORM_END=>3,BLUE_CEREMONY_DEATH=>4,BLUE_DEATH_START=>5,BLUE_DEATH_HOLD=>6,_=>return None})
}
const ELITE_HELD:PoseTable=PoseTable(include_bytes!("rig_elite_held_data.bin"));
fn elite_held_clip(code:u16)->Option<u8>{
 use super::poses::*;
 Some(match code{KNOCKED=>1,ELITE_EAT1=>2,ELITE_EAT2=>3,ELITE_EAT3=>4,ELITE_EAT4=>5,_=>return None})
}
pub fn sample(code:u16,tick:f32)->Option<Frame>{
 if super::poses::reaper_command(code){return REAPER_COMMAND.sample(u8::try_from(code-317).ok()?,tick/20.,false)}
 if let Some(id)=elite_held_clip(code){return ELITE_HELD.sample(id,tick/20.,false)}
 if let Some(id)=blue_clip(code){return BLUE_CEREMONY.sample(id,tick/20.,false)}
 if code==super::poses::NULL_CHARGE{return NULL_HOLE.sample(u8::try_from(code).ok()?,tick/20.,false)}
 if code==super::poses::NULL_SUMMON{return NULL_SUMMON.sample(u8::try_from(code).ok()?,tick/20.,false)}
 if code==super::poses::NULL_RELEASE{return NULL_RELEASE.sample(u8::try_from(code).ok()?,tick/20.,false)}
 let (table,local)=combat_table(code)?;let mut frame=table.sample(local,tick/20.,super::rig_combo::vertical(code))?;frame.mounted=code==super::rig_combo::MOUNT_ATTACK;Some(frame)
}
#[test]fn authored_null_release_uses_original_hand_and_free_wire(){
 let code=super::poses::NULL_RELEASE;
 assert!(super::rig_combo::by_code(code).is_none());
 let a=sample(code,0.).unwrap();let b=sample(code,2.).unwrap();
 assert_ne!(a.get(Anchor::LeftHand).rot,b.get(Anchor::LeftHand).rot);
 assert!(sample(code,20.).unwrap().get(Anchor::Body).pos.iter().all(|f|f.is_finite()));
 assert!(sample(code,f32::NAN).is_none());
}
#[test]fn authored_null_summon_uses_free_wire_and_source_keyframes(){
 assert!(super::rig_combo::by_code(super::poses::NULL_SUMMON).is_none());
 let a=sample(super::poses::NULL_SUMMON,1.).unwrap();let b=sample(super::poses::NULL_SUMMON,30.).unwrap();
 assert_ne!(a.get(Anchor::Body).rot,b.get(Anchor::Body).rot);
 assert!(sample(super::poses::NULL_SUMMON,57.).unwrap().get(Anchor::LeftArm).pos.iter().all(|f|f.is_finite()));
 assert!(sample(super::poses::NULL_SUMMON,f32::NAN).is_none());
}
#[test]fn authored_null_attack5_uses_existing_wire(){
 let a=sample(52,1.).unwrap();let b=sample(52,28.).unwrap();
 assert_ne!(a.get(Anchor::RightArm).rot,b.get(Anchor::RightArm).rot);
 assert!(sample(52,36.).unwrap().get(Anchor::RightHand).pos.iter().all(|x|x.is_finite()));
 assert!(sample(52,f32::NAN).is_none());assert!(super::rig_combo::by_code(52).is_none());
}

/// Source AnimationDefinition lengths, rather than rounded server attack
/// durations; the final three definitions are non-looping held poses.
const LOCO_LENGTHS:[u8;28]=[0,48,16,12,12,60,13,13,60,14,9,60,14,13,53,16,10,50,40,20,22,68,10,40,10,53,48,15];
pub fn sample_locomotion(code:u8,ticks:f32,run:bool)->Option<Frame>{
 if !ticks.is_finite(){return None}
 let length=f32::from(*LOCO_LENGTHS.get(code as usize)?);if length<=0.{return None}
 // ModelRig.applyLoopingAnimation uses age * 50ms and 1.15x for runs.
 let elapsed=(ticks.max(0.)*if run{1.15}else{1.}*50.).floor()/50.;
 let t=if code>=25{elapsed.min(length)}else{elapsed.rem_euclid(length)};
 LOCOMOTION.sample(code,t/20.,false)
}
// Client-only utility clip IDs, independent of combat wire IDs. Masks are
// exactly the source ModelRig's LEFT_HAND, MAIN_HAND, UPPER_BODY and DEFAULT.
// Bow aims hold the last authored frame after the original 14-tick draw pose,
// while the real native arrow release gets its own two-tick follow-through.
pub fn utility_choice(kind:&str,main:&str,off:&str,used:Option<mod_api::Hand>,action:u16)->Option<(u8,bool)>{
 use super::poses::*;
 let k=kind.strip_prefix("annoying_villagers_nclr:")?;
 if k.starts_with("animation_")||k.starts_with("bedrock_")||k=="elite_herobrine_knocked"{return None}
 let shield=|id:&str|super::tactics::is_shield(id);
 let which=match used{Some(mod_api::Hand::Main) if shield(main)=>Some(true),Some(mod_api::Hand::Off) if shield(off)=>Some(false),_=>None};
 match action {
  EAT=>Some((if used==Some(mod_api::Hand::Main)&&matches!(main,"minecraft:golden_apple"|"minecraft:enchanted_golden_apple"){2}else{1},false)),
  BLOCK|PARRY if k=="aegis_herobrine"&&main=="annoying_villagers_nclr:ender_aegis"=>Some((7,false)),
  BLOCK=>which.or_else(||if shield(off){Some(false)}else if shield(main){Some(true)}else{None}).map(|right|(if right{4}else{3},false)),
  PARRY=>which.map(|right|(if right{6}else{5},false)),
  BOW_MAIN if main=="minecraft:bow"=>Some((8,true)),
  BOW_OFF if off=="minecraft:bow"=>Some((8,false)),
  BOW_RELEASE_MAIN if main=="minecraft:bow"=>Some((11,true)),
  BOW_RELEASE_OFF if off=="minecraft:bow"=>Some((11,false)),
  _=>None,
 }
}
pub fn bow_utility(code:u8)->bool{matches!(code,8|11)}
fn utility_pitch(code:u8,pitch:f32)->u8{
 if !bow_utility(code){return code}
 code+if pitch>=18.{0}else if pitch<=-18.{2}else{1}
}
fn mirror_frame(mut frame:Frame)->Frame{
 // The source bow clip holds the bow on the left. Main-hand equipment
 // uses the mirrored rig, never a copied or fabricated offhand item.
 for (a,b) in [(2,5),(3,6),(4,7),(8,10),(9,11)]{frame.parts.swap(a,b);}
 for p in &mut frame.parts{p.pos[0] = -p.pos[0];p.rot[1] = -p.rot[1];p.rot[2] = -p.rot[2];}
 frame
}
// Original LEFT_HAND playback: keep rider/locomotion body, legs and right hand.
pub fn layer_reaper_command(base:Option<Frame>,code:u16,tick:f32)->Option<Frame>{
 if !super::poses::reaper_command(code)||!tick.is_finite(){return None}
 let a=sample(code,tick.clamp(0.,10.))?;
 let mut frame=base.unwrap_or(Frame{parts:[Pose::default();12],vertical:false,mounted:false});
 for i in 5..=7{frame.parts[i]=a.parts[i];}
 Some(frame)
}
pub fn layer_utility(base:Option<Frame>,code:u8,tick:f32,pitch:f32,mirror:bool)->Option<Frame>{
 if !tick.is_finite()||!pitch.is_finite(){return None}
 let clip=utility_pitch(code,pitch);
 let length=match clip{1|2=>25.,3|4=>48.,5|6=>1.,7=>50.,8..=10=>14.,11..=13=>2.,_=>return None};
 let tick=tick.max(0.);
 let t=if matches!(clip,5..=7){tick.rem_euclid(length)}else{tick.min(length)};
 let a=UTILITY.sample(clip,t/20.,false)?;
 let a=if mirror&&bow_utility(code){mirror_frame(a)}else{a};
 let mut base=base.unwrap_or(Frame{parts:[Pose::default();12],vertical:false,mounted:false});
 let weight=if matches!(clip,8..=10){(tick/2.).clamp(0.,1.)}else{1.};
 for i in 0..12{
  let mask=match clip{1=>matches!(i,5..=7),2=>matches!(i,2..=4),7=>true,_=>i<=7};
  if !mask{continue}
  let p=base.parts[i];let q=a.parts[i];
  base.parts[i]=Pose{pos:std::array::from_fn(|j|p.pos[j]+(q.pos[j]-p.pos[j])*weight),rot:std::array::from_fn(|j|p.rot[j]+(q.rot[j]-p.rot[j])*weight)};
 }
 Some(base)
}
#[test]fn original_utility_masks_pitch_and_equipment(){
 use super::poses::*;
 for code in 1..=13{assert!(UTILITY.sample(code,0.,false).is_some());}
 assert_eq!(utility_pitch(8,18.),8);assert_eq!(utility_pitch(8,17.9),9);assert_eq!(utility_pitch(8,-18.),10);
 assert_eq!(utility_pitch(11,18.),11);assert_eq!(utility_pitch(11,0.),12);assert_eq!(utility_pitch(11,-18.),13);
 let k="annoying_villagers_nclr:player_high";
 assert_eq!(utility_choice(k,"minecraft:iron_sword","minecraft:shield",None,BLOCK),Some((3,false)));
 assert_eq!(utility_choice(k,"minecraft:shield","",Some(mod_api::Hand::Main),PARRY),Some((6,false)));
 assert_eq!(utility_choice(k,"minecraft:iron_sword","",None,PARRY),None);
 assert_eq!(utility_choice(k,"minecraft:bow","",None,BOW_MAIN),Some((8,true)));
 assert_eq!(utility_choice(k,"minecraft:bow","",None,BOW_RELEASE_MAIN),Some((11,true)));
 assert_eq!(utility_choice(k,"minecraft:iron_sword","",None,BOW_MAIN),None);
 assert_eq!(utility_choice(k,"minecraft:iron_sword","minecraft:bow",None,BOW_OFF),Some((8,false)));
 assert_eq!(utility_choice("annoying_villagers_nclr:aegis_herobrine","annoying_villagers_nclr:ender_aegis","",None,BLOCK),Some((7,false)));
 let base=sample_locomotion(2,5.,false).unwrap();
 let eat=layer_utility(Some(base),1,12.,0.,false).unwrap();
 for a in [Anchor::Body,Anchor::RightArm,Anchor::RightLeg,Anchor::LeftLeg]{assert_eq!(eat.get(a).rot,base.get(a).rot);}
 assert_ne!(eat.get(Anchor::LeftArm).rot,base.get(Anchor::LeftArm).rot);
 let aim=layer_utility(Some(base),8,14.,0.,false).unwrap();
 assert_eq!(aim.get(Anchor::RightLeg).rot,base.get(Anchor::RightLeg).rot);
 let mirrored=layer_utility(Some(base),8,14.,0.,true).unwrap();
 assert_eq!(mirrored.get(Anchor::RightArm).pos[0],-aim.get(Anchor::LeftArm).pos[0]);
 assert_eq!(mirrored.get(Anchor::RightArm).rot[1],-aim.get(Anchor::LeftArm).rot[1]);
 assert!(layer_utility(Some(base),0,0.,0.,false).is_none());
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
 rotated(draw,p,[(p.pos[0]-if frame.mounted{0.}else{body.pos[0]})/16.,(p.pos[1]-if frame.vertical{body.pos[1]}else{0.})/16.,-(p.pos[2]-if frame.mounted{0.}else{body.pos[2]})/16.],pivot)
}
pub fn child(draw:&mut dyn BlockEntityDrawContext,frame:Frame,a:Anchor,pivot:[f32;3]){
 let p=frame.get(a);rotated(draw,p,[p.pos[0]/16.,p.pos[1]/16.,-p.pos[2]/16.],pivot)
}
pub type Edge=[[f64;3];2];
// Original RigColliderPreset longitudinal dimensions and center offsets.
fn blade_shape(style:super::rig_combo::Style)->(f64,f64){
 use super::rig_combo::Style::*;
 match style{Fist=>(0.48,-0.12),Dagger=>(0.72,-0.31),Longsword|DualLongsword=>(1.40,-0.64),
 Greatsword|Greataxe|Legendary=>(1.55,-0.72),Spear|Blue=>(2.05,-0.96),Axe=>(1.10,-0.48),Tachi=>(1.36,-0.62),_=>(1.16,-0.53)}
}
fn rotate_source(mut p:[f64;3],r:[f32;3])->[f64;3]{
 let (x,y,z)=(f64::from(r[0]).to_radians(),f64::from(r[1]).to_radians(),f64::from(r[2]).to_radians());
 let(s,c)=x.sin_cos();p=[p[0],c*p[1]-s*p[2],s*p[1]+c*p[2]];
 let(s,c)=y.sin_cos();p=[c*p[0]+s*p[2],p[1],-s*p[0]+c*p[2]];
 let(s,c)=z.sin_cos();[c*p[0]-s*p[1],s*p[0]+c*p[1],p[2]]
}
/// Original RigPoseSampler hierarchy (arm, hand, tool) and collider endpoints.
/// Camera coordinates are never involved; these are world-space blade edges.
pub fn weapon_point(code:u16,tick:f32,left:bool,at:[f64;3],forward:[f64;2],z:f64)->Option<[f64;3]>{
 weapon_point_frame(sample(code,tick)?,left,at,forward,z)
}
fn weapon_point_frame(frame:Frame,left:bool,at:[f64;3],forward:[f64;2],z:f64)->Option<[f64;3]>{
 let body=frame.get(Anchor::Body);
 let (arm,hand,tool,x)=if left{(Anchor::LeftArm,Anchor::LeftHand,Anchor::LeftTool,5.)}else{(Anchor::RightArm,Anchor::RightHand,Anchor::RightTool,-5.)};
 let n=forward[0].hypot(forward[1]);if !n.is_finite()||n<0.001{return None}
 let f=[forward[0]/n,forward[1]/n];let right=[-f[1],f[0]];
 let mut p=[0.,0.,z*16.];
 for (a,pivot,top) in [(tool,[0.,6.,0.],false),(hand,[0.,4.,0.],false),(arm,[x,2.,0.],true)]{
   let pose=frame.get(a);p=rotate_source(p,pose.rot);
   let delta=[f64::from(pose.pos[0]-if top&&!frame.mounted{body.pos[0]}else{0.}),f64::from(-pose.pos[1]+if top&&frame.vertical{body.pos[1]}else{0.}),f64::from(pose.pos[2]-if top&&!frame.mounted{body.pos[2]}else{0.})];
   p=std::array::from_fn(|i|p[i]+pivot[i]+delta[i]);
 }
 let local=[-p[0]/16.,1.5-p[1]/16.,-p[2]/16.];
 let world=[at[0]+right[0]*local[0]+f[0]*local[2],at[1]+local[1],at[2]+right[1]*local[0]+f[1]*local[2]];
 world.iter().all(|v|v.is_finite()).then_some(world)
}
pub fn blade_edge(code:u16,tick:f32,left:bool,style:super::rig_combo::Style,at:[f64;3],forward:[f64;2])->Option<Edge>{
 let (length,center)=match code{275..=278|251=>(1.16,-0.53),227=>(1.55,-0.72),274=>(1.10,-0.48),268..=271 if left=>(1.16,-0.53),272|273=>(1.16,-0.53),268..=271=>(1.55,-0.72),81|87|135|141|147|152|153|158=>(1.82,-0.82),69|74|75|79|80|93|105|117=>(1.55,-0.72),19|24..=29|111=>(1.45,-0.63),12..=18|129=>(2.05,-0.95),_=>blade_shape(style)};let frame=sample(code,tick)?;
 Some([weapon_point_frame(frame,left,at,forward,center+length*0.5)?,weapon_point_frame(frame,left,at,forward,center-length*0.5)?])
}
/// Fixed world-space model-space snapshot of the very same base cuboids and
/// parent/child retargeted source pose used by render.rs. The original white
/// particle copies the rig body (not equipment); use no live entity render
/// state, texture fallback, or moving item to fake its silhouette.
type Cube=[[f64;3];8];
fn render_point(frame:Frame,a:Anchor,top:bool,pivot:[f64;3],point:[f64;3])->[f64;3]{
 let p=frame.get(a);let body=frame.get(Anchor::Body);
 let delta=if top{[(p.pos[0]-if frame.mounted{0.}else{body.pos[0]})/16.,(p.pos[1]-if frame.vertical{body.pos[1]}else{0.})/16.,-(p.pos[2]-if frame.mounted{0.}else{body.pos[2]})/16.]}else{[p.pos[0]/16.,p.pos[1]/16.,-p.pos[2]/16.]};
 let from=std::array::from_fn(|i|point[i]-pivot[i]);
 let r=rotate_source(from,[p.rot[0],-p.rot[1],-p.rot[2]]);
 std::array::from_fn(|i|r[i]+pivot[i]+f64::from(delta[i].clamp(-6.,6.)))
}
pub fn ghost_cubes(code:u16,tick:f32,at:[f64;3],yaw:f64,scale:f64,slim:bool)->Option<Vec<Cube>>{
 if !(super::rig_legendary::invulnerable(code)||code==super::rig_combo::HACKER_ULT)||!yaw.is_finite()||!scale.is_finite()||!(0.3..=4.).contains(&scale)||at.iter().any(|v|!v.is_finite()){return None}
 let frame=sample(code,tick)?;let mut cubes=Vec::with_capacity(10);
 let mut cuboid=|lo:[f64;3],hi:[f64;3],a,pivot,child:Option<(Anchor,[f64;3])>|{
  cubes.push(std::array::from_fn(|mask|{
   let mut p=std::array::from_fn(|i|if mask&(1<<i)==0{lo[i]/16.}else{hi[i]/16.});
   if let Some((c,cp))=child{p=render_point(frame,c,false,cp,p);}
   p=render_point(frame,a,true,pivot,p).map(|v|v*scale);
   let(s,c)=(-yaw).to_radians().sin_cos();
   [at[0]+c*p[0]+s*p[2],at[1]+p[1],at[2]-s*p[0]+c*p[2]]
  }));
 };
 cuboid([-4.,12.,-2.],[4.,24.,2.],Anchor::Body,[0.,1.5,0.],None);
 cuboid([-4.,24.,-4.],[4.,32.,4.],Anchor::Head,[0.,1.5,0.],None);
 for (x0,x1,leg,lower) in [(-4.,0.,Anchor::RightLeg,Anchor::RightLowerLeg),(0.,4.,Anchor::LeftLeg,Anchor::LeftLowerLeg)]{
  let mid=(x0+x1)/32.;
  cuboid([x0,6.,-2.],[x1,12.,2.],leg,[mid,0.75,0.],None);
  cuboid([x0,0.,-2.],[x1,6.,2.],leg,[mid,0.75,0.],Some((lower,[mid,0.375,0.])));
 }
 let w=if slim{3.}else{4.};
 for (x0,x1,arm,hand) in [(-4.-w,-4.,Anchor::RightArm,Anchor::RightHand),(4.,4.+w,Anchor::LeftArm,Anchor::LeftHand)]{
  let mid=(x0+x1)/32.;
  cuboid([x0,18.,-2.],[x1,24.,2.],arm,[mid,1.375,0.],None);
  cuboid([x0,12.,-2.],[x1,18.,2.],arm,[mid,1.375,0.],Some((hand,[mid,1.125,0.])));
 }
 cubes.iter().flatten().flatten().all(|v|v.is_finite()).then_some(cubes)
}
#[test]fn legendary_ghost_preserves_pose_and_geometry(){
 let a=ghost_cubes(211,3.,[0.;3],0.,1.,false).unwrap();
 let b=ghost_cubes(211,17.,[0.;3],0.,1.,false).unwrap();assert_eq!(a.len(),10);assert_eq!(b.len(),10);assert_ne!(a,b);
 let c=ghost_cubes(211,3.,[10.,5.,-7.],0.,1.,false).unwrap();
 for (a,b) in a.iter().flatten().zip(c.iter().flatten()){for i in 0..3{assert!((b[i]-a[i]-[10.,5.,-7.][i]).abs()<1e-8);}}
 let slim=ghost_cubes(211,3.,[0.;3],0.,1.,true).unwrap();assert!((super::dist2(slim[6][0],slim[6][1]).sqrt()-3./16.).abs()<1e-8);
 assert!((super::dist2(a[6][0],a[6][1]).sqrt()-4./16.).abs()<1e-8);
 assert!(ghost_cubes(70,3.,[0.;3],0.,1.,false).is_none());
}
#[test]fn source_weapon_edge_has_exact_collider_length(){
 use super::rig_combo::Style;
 let a=blade_edge(70,3.,false,Style::Basic,[0.;3],[0.,1.]).unwrap();
 let b=blade_edge(70,6.,false,Style::Basic,[0.;3],[0.,1.]).unwrap();
 assert!((super::dist2(a[0],a[1]).sqrt()-1.16).abs()<1e-6);
 assert!(super::dist2(a[1],b[1])>0.01);
 let spear=blade_edge(124,12.,false,Style::Spear,[0.;3],[0.,1.]).unwrap();
 assert!((super::dist2(spear[0],spear[1]).sqrt()-2.05).abs()<1e-6);
}
// Preserve the source attack's non-reversing forward root movement: the
// recovery frames must not drag an attacker backwards to its starting point.
fn root(code:u16,tick:f32)->Option<[f32;3]>{
 let (table,local)=combat_table(code)?;let clip=table.offset(local)?;let p=table.read32(clip)? as usize;
 if p==0{return Some([0.;3])}
 let n=table.read16(p)? as usize;let at=p+4;if n==0{return Some([0.;3])}
 let time=tick.max(0.)/20.;let (_,start)=table.key(at,0)?;
 let(mut min,mut max)=(start[2],start[2]);
 for i in 0..n{let(_,v)=table.key(at,i)?;min=min.min(v[2]);max=max.max(v[2]);}
 let forward=start[2]-min>=max-start[2];
 let mut z=start[2];
 for i in 0..n{let(t,v)=table.key(at,i)?;if t>time{break}z=if forward{z.min(v[2])}else{z.max(v[2])};}
 let mut v=table.track(at,n,time)?;if !super::rig_combo::dodge(code)&&!super::poses::authored_reaction(code){v[2]=if forward{z.min(v[2])}else{z.max(v[2])};}Some(v)
}
pub fn root_delta(code:u16,previous:f32,current:f32,forward:[f64;2])->Option<[f64;3]>{
 if code==super::rig_combo::MOUNT_ATTACK||!previous.is_finite()||!current.is_finite()||current<previous{return None}
 let a=root(code,previous)?;let b=root(code,current)?;
 let length=forward[0].hypot(forward[1]);if !length.is_finite()||length<0.001{return None}
 let f=[forward[0]/length,forward[1]/length];
 let side=f64::from(a[0]-b[0])/16.;let front=f64::from(a[2]-b[2])/16.;
 let y=if super::rig_combo::vertical(code){f64::from(b[1]-a[1])/16.}else{0.};
 let mut d=[-f[1]*side+f[0]*front,y.clamp(-3.,3.),f[0]*side+f[1]*front];
 let n=d[0].hypot(d[2]);if n>0.55{d[0]*=0.55/n;d[2]*=0.55/n;}
 if d[0].hypot(d[2]).hypot(d[1])<0.0001{return None}Some(d)
}
/// Real vertical source root position relative to the launch frame.
pub fn vertical_offset(code:u16,tick:f32)->Option<f64>{
 if !super::rig_combo::vertical(code)||!tick.is_finite(){return None}
 let a=root(code,0.)?;let b=root(code,tick)?;
 Some((f64::from(b[1]-a[1])/16.).max(0.))
}
// Closing range available before the last authored damage window closes.
// Cap it to prevent huge aggro lurches due to a source clip's extreme points.
pub fn closing_distance(code:u16,end:u8)->f64{
 let (Some(a),Some(b))=(root(code,0.),root(code,f32::from(end)))else{return 0.};
 (f64::from(a[2]-b[2])/16.).clamp(0.,3.)
}
#[test]fn source_root_motion_does_not_reverse_during_recovery(){
 let first=root(70,0.).unwrap();let mut last=first[2];
 for t in 1..=20{let f=root(70,t as f32).unwrap();assert!(f[2]<=last+1e-5);last=f[2];}
 assert!(last<first[2]);let d=root_delta(70,0.,1.,[0.,1.]).unwrap();assert!(d[2]>0.);assert!(d[0].hypot(d[2])<=0.55);
 assert!(root_delta(70,1.,0.,[0.,1.]).is_none());
 assert_eq!(root_delta(187,4.,5.,[0.,1.]).unwrap()[1],0.); // physical jump, not vertical root
}
#[test]fn all_normal_clips_have_actual_upstream_tracks(){
 let mut n=0;for code in 64..=171{if let Some(spec)=super::rig_combo::by_code(code){
  let p=sample(code,0.).unwrap();let q=sample(code,spec.release()as f32).unwrap();
  assert!(p.get(Anchor::Body).pos.iter().all(|v|v.is_finite()));
  assert!(q.get(Anchor::RightArm).rot.iter().all(|v|v.is_finite()));n+=1;
 }}assert_eq!(n,107);
 for code in (12..=19).chain(24..=29){let s=super::rig_combo::by_code(code).unwrap();assert!(sample(code,0.).is_some());assert!(sample(code,s.release()as f32).is_some());}
 for code in 172..=255{assert!(sample(code,0.).is_some());assert!(sample(code,8.).is_some());}
 assert!(sample(0,0.).is_none());assert!(sample(62,8.).is_some());assert!(sample(63,1.).is_some());assert!(sample(70,f32::NAN).is_none());
}
#[test]fn basic_attack_one_matches_source_keyframes(){
 let f=sample(70,0.).unwrap().get(Anchor::Body);
 assert!((f.pos[0]-0.709).abs()<1e-5);assert!((f.pos[1]+2.721).abs()<1e-5);assert!((f.rot[1]-80.843).abs()<1e-5);
 let f=sample(70,1.).unwrap().get(Anchor::Body);assert!((f.pos[2]+5.659).abs()<1e-4);
 let f=sample(70,0.5).unwrap().get(Anchor::Body);assert!((f.pos[2]-(-0.088-5.659)*0.5).abs()<1e-4);
}

#[test]fn source_tony_cast_uses_authored_left_arm_and_hand(){
 let a=sample(super::poses::ROD_CAST,0.).unwrap();let b=sample(super::poses::ROD_CAST,8.).unwrap();
 assert!((a.get(Anchor::LeftArm).rot[0]+144.325).abs()<0.001);
 assert!((b.get(Anchor::LeftArm).rot[0]+89.605).abs()<0.001);
 assert!((a.get(Anchor::LeftHand).rot[0]+92.055).abs()<0.001);
}

#[test]fn original_reaction_clips_have_distinct_source_tracks(){
 use super::poses::*;
 for code in [STUN_BACK,STUN_LEFT,STUN_RIGHT,STUN_DOWN,STUN_DOWN_BACK,STUN_DOWN_LEFT,STUN_DOWN_RIGHT,STUN_SUPER,STUN_LANDING]{
  let frame=sample(code,0.).unwrap();
  assert!(frame.get(Anchor::Body).pos.iter().all(|v|v.is_finite()));
  assert!(sample(code,10.).is_some());
 }
 let first=sample(STUN_BACK,0.).unwrap().get(Anchor::Body);
 assert!((first.rot[0]+20.31).abs()<0.001);
 let left=sample(STUN_DOWN_LEFT,78.).unwrap().get(Anchor::Body);
 let right=sample(STUN_DOWN_RIGHT,78.).unwrap().get(Anchor::Body);
 assert!((left.pos[0]-87.81).abs()<0.001 && (right.pos[0]+87.81).abs()<0.001);
 let back=sample(STUN_DOWN_BACK,47.).unwrap().get(Anchor::Body);
 let forward=sample(STUN_DOWN,78.).unwrap().get(Anchor::Body);
 assert!((back.pos[2]-14.371).abs()<0.001 && (forward.pos[2]+84.438).abs()<0.001);
 assert!((sample(STUN_LANDING,0.).unwrap().get(Anchor::Body).rot[0]-67.921).abs()<0.001);
 assert!((sample(STUN_SUPER,0.).unwrap().get(Anchor::Body).rot[0]-302.349).abs()<0.001);
 // Sideways source displacements are mirrored. Unlike an attack, a hit
 // reaction's authored recovery may reverse its root motion.
 let l=root_delta(STUN_DOWN_LEFT,0.,1.,[0.,1.]).unwrap();
 let r=root_delta(STUN_DOWN_RIGHT,0.,1.,[0.,1.]).unwrap();
 assert!(l[0]>0.&&r[0]<0.&& (l[0]+r[0]).abs()<0.001);
 let mut last=0.;let mut reversed=false;
 for t in 1..=21{let d=root_delta(STUN_BACK,(t-1)as f32,t as f32,[0.,1.]);if let Some(d)=d{if last*d[2]<0.{reversed=true}last=d[2];}}
 assert!(reversed);
}

#[test]fn source_wakeup_clips_are_opposite_and_keep_safe_horizontal_root_motion(){
 use crate::poses::{STUN_WAKE_LEFT,STUN_WAKE_RIGHT};
 let left0=sample(STUN_WAKE_LEFT,0.).unwrap().get(Anchor::Body);
 let right0=sample(STUN_WAKE_RIGHT,0.).unwrap().get(Anchor::Body);
 let left=sample(STUN_WAKE_LEFT,12.).unwrap().get(Anchor::Body);
 let right=sample(STUN_WAKE_RIGHT,12.).unwrap().get(Anchor::Body);
 assert!((left.pos[0]-41.161).abs()<0.001);
 assert!((right.pos[0]+41.993).abs()<0.001);
 assert!(left0.pos[0]>0.&&right0.pos[0]<0.);
 let mut motion=[0.,0.];
 for t in 1..=12{
  for (i,code) in [STUN_WAKE_LEFT,STUN_WAKE_RIGHT].into_iter().enumerate(){
   if let Some(delta)=root_delta(code,(t-1)as f32,t as f32,[0.,1.]){
    assert_eq!(delta[1],0.);assert!(delta[0].hypot(delta[2])<=0.5500001);
    motion[i]+=delta[0];
   }
  }
 }
 assert!(motion[0]>1.&&motion[1]< -1.);
}

#[test]fn all_source_locomotion_clips_sample_and_loop_independently(){
 for code in 1..=27{
  let len=f32::from(LOCO_LENGTHS[code as usize]);
  let a=sample_locomotion(code,0.,false).unwrap();let b=sample_locomotion(code,len/2.,false).unwrap();
  assert!(a.get(Anchor::Body).rot.iter().all(|x|x.is_finite()));
  assert!(b.get(Anchor::RightArm).pos.iter().all(|x|x.is_finite()));
  if code<25{let again=sample_locomotion(code,len,false).unwrap();assert_eq!(a.get(Anchor::Head).rot,again.get(Anchor::Head).rot)}
  else{let end=sample_locomotion(code,len,false).unwrap();let held=sample_locomotion(code,len+100.,false).unwrap();assert_eq!(end.get(Anchor::Body).rot,held.get(Anchor::Body).rot)}
 }
 assert!(sample_locomotion(0,0.,false).is_none());
 assert!(sample_locomotion(28,0.,false).is_none());
 assert!(sample_locomotion(1,f32::NAN,false).is_none());
 assert!(sample(159,22.).is_some()); // original summon wire untouched
 assert_ne!(sample_locomotion(23,5.,false).unwrap().get(Anchor::RightArm).rot,
            sample_locomotion(1,5.,false).unwrap().get(Anchor::RightArm).rot);
}

#[test]fn source_null_clips_use_extended_table_and_vertical_root(){
 for code in 256..=261{
  let spec=super::rig_combo::by_code(code).unwrap();
  let a=sample(code,0.).unwrap();let b=sample(code,spec.release()as f32).unwrap();
  assert!(a.get(Anchor::RightArm).rot!=b.get(Anchor::RightArm).rot||a.get(Anchor::LeftArm).rot!=b.get(Anchor::LeftArm).rot,"{code}");
 }
 assert!(sample(301,1.).is_none());assert!(sample(u16::MAX,1.).is_none());
 assert!(vertical_offset(261,7.).unwrap()>4.0);assert_eq!(vertical_offset(261,10.),Some(0.));
 assert!(vertical_offset(260,7.).is_none());
}

#[test]fn original_blue_ceremony_track_sampling(){
 use super::poses::*;
 for a in [BLUE_CEREMONY_FESTIVAL,BLUE_CEREMONY_TRANSFORM,BLUE_TRANSFORM_END,BLUE_CEREMONY_DEATH,BLUE_DEATH_START,BLUE_DEATH_HOLD]{
  assert!(sample(a,f32::NAN).is_none());
  for t in [0.,5.,10.,20.,70.,180.,580.] { let f=sample(a,t).unwrap();for k in ANCHORS{let p=f.get(k);assert!(p.pos.iter().chain(p.rot.iter()).all(|x|x.is_finite()));}}
 }
 let a=sample(BLUE_CEREMONY_FESTIVAL,0.).unwrap();let b=sample(BLUE_CEREMONY_FESTIVAL,24.).unwrap();
 assert_ne!(a.get(Anchor::Body).pos,b.get(Anchor::Body).pos);
 assert_ne!(a.get(Anchor::RightArm).rot,b.get(Anchor::RightArm).rot);
 assert_eq!(sample(BLUE_CEREMONY_TRANSFORM,0.).unwrap().get(Anchor::Body).rot,sample(BLUE_CEREMONY_TRANSFORM,579.).unwrap().get(Anchor::Body).rot);
 assert_eq!(sample(BLUE_CEREMONY_TRANSFORM,579.).unwrap().get(Anchor::Body).pos,sample(BLUE_TRANSFORM_END,0.).unwrap().get(Anchor::Body).pos);
 assert_ne!(sample(BLUE_CEREMONY_DEATH,5.).unwrap().get(Anchor::Body).rot,sample(BLUE_DEATH_START,5.).unwrap().get(Anchor::Body).rot);
}

#[test]fn woopie_dual_original_frames_have_independent_tool_paths(){
 for code in 268..=270{
  let spec=super::rig_combo::by_code(code).unwrap();
  for w in spec.windows{
   let frame=sample(code,w.start as f32).unwrap();
   assert!(frame.get(Anchor::Body).pos.iter().all(|v|v.is_finite()));
   let left=w.hands==super::rig_combo::LEFT;
   let a=blade_edge(code,w.start as f32,left,spec.style,[0.;3],[0.,1.]).unwrap();
   let b=blade_edge(code,w.end as f32,left,spec.style,[0.;3],[0.,1.]).unwrap();
   let len=super::dist2(a[0],a[1]).sqrt();assert!((len-if left{1.16}else{1.55}).abs()<1e-6);
   assert!(super::dist2(a[1],b[1])>0.0001);
  }
  assert!(sample(code,f32::NAN).is_none());assert!(root(code,0.).is_some());
 }
}

#[test]fn woopie_original_flight_and_rush_paths(){
 use super::rig_combo::{WOOPIE_FLY,WOOPIE_RUSH};
 let a=sample(WOOPIE_FLY,0.).unwrap();let end=sample(WOOPIE_FLY,12.).unwrap();
 assert!((a.get(Anchor::Body).pos[1]+6.215).abs()<0.001);
 assert!(vertical_offset(WOOPIE_FLY,12.).unwrap()>3.7);
 assert!(end.vertical);
 assert_ne!(a.get(Anchor::LeftTool).rot,end.get(Anchor::LeftTool).rot);
 assert!(sample(WOOPIE_RUSH,5.).is_some());assert!(vertical_offset(WOOPIE_RUSH,5.).is_none());
 let a=sample(WOOPIE_RUSH,0.).unwrap();let b=sample(WOOPIE_RUSH,10.).unwrap();
 assert_ne!(a.get(Anchor::RightArm).rot,b.get(Anchor::RightArm).rot);
 assert!(weapon_point(WOOPIE_FLY,0.,true,[0.;3],[0.,1.],0.).unwrap().iter().all(|v|v.is_finite()));
}

#[test]fn source_woopie_single_thrust_pose_and_blast_point(){
 let code=super::rig_combo::WOOPIE_THRUST;
 let a=sample(code,0.).unwrap();let b=sample(code,12.).unwrap();
 assert!((a.get(Anchor::Body).pos[1]+0.988).abs()<0.001);
 assert_ne!(a.get(Anchor::RightArm).rot,b.get(Anchor::RightArm).rot);
 let origin=weapon_point(code,4.,false,[0.;3],[0.,1.],0.).unwrap();
 let wind=weapon_point(code,4.,false,[0.;3],[0.,1.],-4.3).unwrap();
 assert!((origin.iter().zip(wind).map(|(a,b)|(a-b).powi(2)).sum::<f64>().sqrt()-4.3).abs()<1e-5);
 assert!(sample(code,39.).is_some());assert!(!b.vertical);
}

#[test]fn hooked_original_frames_and_anchors_are_present(){
 for code in 275..=278{
  let spec=super::rig_combo::by_code(code).unwrap();
  let frame=sample(code,0.).unwrap();
  let end=sample(code,spec.release()as f32).unwrap();
  assert_ne!(frame.get(Anchor::RightArm).rot,end.get(Anchor::RightArm).rot,"{code}");
  for w in spec.windows{
   for left in [false,true]{if w.hands & if left{super::rig_combo::LEFT}else{super::rig_combo::RIGHT}!=0{
    let edge=blade_edge(code,w.start as f32,left,spec.style,[10.,64.,10.],[0.,1.]).unwrap();
    assert!(edge.iter().flatten().all(|v|v.is_finite()));
    let d=(0..3).map(|i|(edge[0][i]-edge[1][i]).powi(2)).sum::<f64>().sqrt();
    assert!((d-1.16).abs()<0.001);
   }}
  }
 }
}

#[test]fn diamond_source_pose_tracks_sample_all_anchors(){
 use super::rig_combo::{DIAMOND_ATTRACTOR_ULT,DIAMOND_BLASTER_ULT};
 for (code,end) in [(DIAMOND_ATTRACTOR_ULT,33),(DIAMOND_BLASTER_ULT,17)]{
  let first=sample(code,0.).unwrap();
  let mut changed=false;
  for t in 1..=end {let f=sample(code,t as f32).unwrap();for k in ANCHORS{
   let p=f.get(k);assert!(p.pos.iter().chain(p.rot.iter()).all(|x|x.is_finite()));
   changed|=p.pos!=first.get(k).pos||p.rot!=first.get(k).rot;
  }}
  assert!(changed);assert!(sample(code,f32::NAN).is_none());
 }
 assert!(sample(301,0.).is_none());
}

#[test]fn hacker_source_pose_and_afterimage_all_five_frames(){
 let code=super::rig_combo::HACKER_ULT;
 let first=sample(code,0.).unwrap();
 let mut changed=false;
 for t in 0..=48{let f=sample(code,t as f32).unwrap();for k in ANCHORS{
  let p=f.get(k);assert!(p.pos.iter().chain(p.rot.iter()).all(|v|v.is_finite()));
  changed|=p.pos!=first.get(k).pos||p.rot!=first.get(k).rot;
 }}
 assert!(changed);assert!(sample(code,f32::NAN).is_none());
 for t in [0,7,17,27,37]{assert!(ghost_cubes(code,t as f32,[0.;3],0.,1.,false).is_some());}
}

#[test]fn black_fire_authored_thirty_tick_pose_and_weapon_origin(){
 let code=super::rig_combo::BLACK_FIRE_ULT;
 let first=sample(code,0.).unwrap();let mut moved=false;
 for tick in 0..=30{let f=sample(code,tick as f32).unwrap();for k in ANCHORS{
  let a=f.get(k);assert!(a.pos.iter().chain(a.rot.iter()).all(|v|v.is_finite()));
  moved|=a.pos!=first.get(k).pos||a.rot!=first.get(k).rot;
 }}
 assert!(moved);assert!(sample(code,f32::NAN).is_none());
 // CommonUtil samples elapsed + partialTick=1 at the frame-8 hook.
 let pos=weapon_point(code,9.,false,[0.,64.,0.],[0.,1.],0.).unwrap();
 assert!(pos.iter().all(|v|v.is_finite()));assert_ne!(pos,weapon_point(code,0.,false,[0.,64.,0.],[0.,1.],0.).unwrap());
 let tr=weapon_point(code,9.,false,[10.,70.,-5.],[0.,1.],0.).unwrap();
 assert!((0..3).all(|i|(tr[i]-pos[i]-[10.,6.,-5.][i]).abs()<1e-8));
}

#[test]fn sickle_authored_53_tick_pose(){
 let code=super::rig_combo::SICKLE_ULT;
 let first=sample(code,0.).unwrap();let mut moved=false;
 for tick in 0..=53{let f=sample(code,tick as f32).unwrap();for k in ANCHORS{
  let a=f.get(k);assert!(a.pos.iter().chain(a.rot.iter()).all(|v|v.is_finite()));
  moved|=a.pos!=first.get(k).pos||a.rot!=first.get(k).rot;
 }}assert!(moved);assert!(sample(code,f32::NAN).is_none());
}

#[test]fn staff_authored_51_tick_pose(){
 let code=super::rig_combo::STAFF_ULT;
 let first=sample(code,0.).unwrap();let mut moved=false;
 for tick in 0..=51{let f=sample(code,tick as f32).unwrap();for k in ANCHORS{
  let a=f.get(k);assert!(a.pos.iter().chain(a.rot.iter()).all(|v|v.is_finite()));
  moved|=a.pos!=first.get(k).pos||a.rot!=first.get(k).rot;
 }}assert!(moved);assert!(sample(code,f32::NAN).is_none());
}

#[test]fn fist_extra_authored_right_leg_pose(){
 let code=super::rig_combo::FIST_EXTRA;
 let a=sample(code,0.).unwrap();let b=sample(code,14.).unwrap();
 assert_ne!(a.get(Anchor::RightLowerLeg).rot,b.get(Anchor::RightLowerLeg).rot);
 for tick in 0..=32{let f=sample(code,tick as f32).unwrap();for k in ANCHORS{let p=f.get(k);assert!(p.pos.iter().chain(p.rot.iter()).all(|v|v.is_finite()));}}
 assert!(sample(code,f32::NAN).is_none());
}

#[test]fn source_obsidian_special_animation_tracks(){
 use super::rig_combo::*;
 for (code,t,anchor) in [(OBSIDIAN_DASH,3.,Anchor::LeftArm),(OBSIDIAN_JUMP,10.,Anchor::RightLowerLeg),(OBSIDIAN_EXTRA,12.,Anchor::RightHand)]{
  let a=sample(code,0.).unwrap().get(anchor);let b=sample(code,t).unwrap().get(anchor);
  assert_ne!((a.pos,a.rot),(b.pos,b.rot));
  assert!(b.pos.iter().chain(b.rot.iter()).all(|f|f.is_finite()));
  assert!(sample(code,f32::NAN).is_none());
 }
}

#[test]fn obsidian_wall_and_ultimate_original_poses(){
 for (code,t) in [(291,4.),(292,2.),(293,13.),(294,10.)]{
  let a=sample(code,0.).unwrap();let b=sample(code,t).unwrap();
  assert!(a.get(Anchor::RightArm).rot!=b.get(Anchor::RightArm).rot||a.get(Anchor::LeftArm).rot!=b.get(Anchor::LeftArm).rot);
 }
}

#[test]fn dual_obsidian_extra_uses_original_offhand_tracks(){
 let c=super::rig_combo::DUAL_OBSIDIAN_EXTRA;
 let a=sample(c,0.).unwrap();let b=sample(c,16.).unwrap();
 assert_ne!(a.get(Anchor::LeftHand).rot,b.get(Anchor::LeftHand).rot);
 for t in 0..=42{let f=sample(c,t as f32).unwrap();for anchor in ANCHORS{let v=f.get(anchor);assert!(v.pos.iter().chain(v.rot.iter()).all(|x|x.is_finite()));}}
 assert!(sample(c,f32::NAN).is_none());
}

#[test]fn original_mounted_pose_keeps_rider_motion_relative(){
 let code=super::rig_combo::MOUNT_ATTACK;let f=sample(code,6.).unwrap();
 assert!(f.mounted);assert!((f.get(Anchor::Body).rot[0]-70.809).abs()<0.001);
 assert!((f.get(Anchor::Body).pos[2]+10.608).abs()<0.001);
 assert!(root_delta(code,2.,3.,[0.,1.]).is_none());
 for t in 0..=12{assert!(sample(code,t as f32).is_some());}
 assert!(sample(code,f32::NAN).is_none());
}

#[test]fn original_elite_held_and_four_bite_clips_are_distinct(){
 use super::poses::*;
 let held=sample(KNOCKED,0.).unwrap();
 assert_eq!(held.get(Anchor::Body).rot,[28.29,2.709,0.481]);
 assert_eq!(held.get(Anchor::RightLeg).pos,[-0.032,-0.013,3.984]);
 assert_eq!(sample(KNOCKED,100.).unwrap().get(Anchor::Body).rot,held.get(Anchor::Body).rot);
 let mut last=held.get(Anchor::Body).rot;
 for code in [ELITE_EAT1,ELITE_EAT2,ELITE_EAT3,ELITE_EAT4]{
  let rig=sample(code,0.).unwrap();assert_ne!(rig.get(Anchor::Body).rot,last);
  assert_ne!(rig.get(Anchor::RightArm).rot,held.get(Anchor::RightArm).rot);
  assert_eq!(sample(code,26.).unwrap().get(Anchor::Body).rot,rig.get(Anchor::Body).rot);
  last=rig.get(Anchor::Body).rot;
 }
}

#[test]fn glaive_original_ultimate_clips_sample_full_duration(){
 for (code,duration) in [(super::rig_combo::GLAIVE_ULT,49),(super::rig_combo::GLAIVE_EXTRA_ULT,54)]{
  let first=sample(code,0.).unwrap();let mut moved=false;
  for tick in 0..=duration{let frame=sample(code,tick as f32).unwrap();for anchor in ANCHORS{
   let a=frame.get(anchor);assert!(a.pos.iter().chain(a.rot.iter()).all(|v|v.is_finite()));
   moved|=a.pos!=first.get(anchor).pos||a.rot!=first.get(anchor).rot;
  }}assert!(moved);
 }
 assert!(sample(321,0.).is_none());
}

#[test]fn sledge_original_ultimate_full_clips(){
 for (code,duration) in [(super::rig_combo::SLEDGE_ULT,45),(super::rig_combo::SLEDGE_EXTRA_ULT,91)]{
  let first=sample(code,0.).unwrap();let mut moved=false;
  for tick in 0..=duration{let frame=sample(code,tick as f32).unwrap();for anchor in ANCHORS{
   let a=frame.get(anchor);assert!(a.pos.iter().chain(a.rot.iter()).all(|v|v.is_finite()));moved|=a.pos!=first.get(anchor).pos||a.rot!=first.get(anchor).rot;
  }}assert!(moved);
 }
}

#[test]fn swordsman_original_ultimate_full_clips(){
 for (code,duration) in [(super::rig_combo::SWORDSMAN_ULT,82),(super::rig_combo::SWORDSMAN_EXTRA_ULT,81)]{
  let first=sample(code,0.).unwrap();let mut moved=false;
  for tick in 0..=duration{let frame=sample(code,tick as f32).unwrap();for anchor in ANCHORS{let a=frame.get(anchor);assert!(a.pos.iter().chain(a.rot.iter()).all(|v|v.is_finite()));moved|=a.pos!=first.get(anchor).pos||a.rot!=first.get(anchor).rot;}}assert!(moved);
 }
}

#[test]fn original_reaper_command_only_layers_left_arm(){
 let base=sample_locomotion(26,0.,false).unwrap();
 for code in 318..=320{
  let first=sample(code,0.).unwrap();let mut moved=false;
  for tick in 0..=10{let frame=layer_reaper_command(Some(base),code,tick as f32).unwrap();
   for i in 0..12{let p=frame.parts[i];assert!(p.pos.iter().chain(p.rot.iter()).all(|x|x.is_finite()));if (5..=7).contains(&i){moved|=p.pos!=first.parts[i].pos||p.rot!=first.parts[i].rot;}else{assert_eq!(p.pos,base.parts[i].pos);assert_eq!(p.rot,base.parts[i].rot);}}
  }assert!(moved);
 }
}
