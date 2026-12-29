//! Distinct animation-character geometry on the existing humanoid rig.
//! Materials are native pixel textures, not newly painted equipment icons.
use mod_api::{BlockEntityDrawContext,CubeFace,EntityRenderer,EntityRenderState};
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Role{Plain,Mustard,Boop,King,RedZombie,TrainedZombie,Mage,Igniter,IllagerGuard,Entity303,Notch,Fudge,Dinnerbone}
impl Role{
 pub fn from(id:&str)->Self{match id{
  "animation_mustard"=>Self::Mustard,"animation_boop"=>Self::Boop,"animation_villager_king"=>Self::King,
  "animation_red_zombie"=>Self::RedZombie,"animation_trained_zombie"=>Self::TrainedZombie,
  "bedrock_illager_mage"=>Self::Mage,"bedrock_illager_igniter"=>Self::Igniter,"bedrock_illager_guard"=>Self::IllagerGuard,
  "animation_entity_303"=>Self::Entity303,"animation_notch"=>Self::Notch,
  "animation_mrfudgemonkeyz"=>Self::Fudge,"animation_dinnerbone"=>Self::Dinnerbone,_=>Self::Plain}}
 pub fn nose(self)->Option<&'static str>{Some(match self{
  Self::Mustard=>"annoying_villagers_nclr:entity/recolored/animation_mustard",
  Self::Boop=>"annoying_villagers_nclr:entity/recolored/animation_boop",
  Self::King=>"annoying_villagers_nclr:entity/recolored/animation_villager_king",
  Self::Mage=>"annoying_villagers_nclr:entity/recolored/bedrock_illager_mage",
  Self::Igniter=>"annoying_villagers_nclr:entity/recolored/bedrock_illager_igniter",
  Self::IllagerGuard=>"annoying_villagers_nclr:entity/recolored/bedrock_illager_guard",_=>return None})}
 pub fn head_shell(self)->bool{matches!(self,Self::Plain|Self::RedZombie|Self::TrainedZombie|Self::Fudge)}
}
const GOLD:&str="block/gold_block";
const EMERALD:&str="block/emerald_block";
const BLACK:&str="block/black_wool";
const DARK:&str="block/gray_wool";
const RED:&str="block/red_wool";
const WHITE:&str="block/white_wool";
const PURPLE:&str="block/purple_wool";
const CHAIN:&str="block/iron_block";
const BLUE:&str="block/blue_wool";
const ORANGE:&str="block/orange_wool";
fn box_(d:&mut dyn BlockEntityDrawContext,tex:&str,lo:[f32;3],hi:[f32;3],tint:u32){
 let _=d.cube(lo,hi,[Some(CubeFace::new(tex));6],tint);
}
fn tint_with(c:u32,t:u32)->u32{
 ((c>>16&255)*(t>>16&255)/255)<<16|((c>>8&255)*(t>>8&255)/255)<<8|(c&255)*(t&255)/255
}
// The native villager/illager atlases retain the original nose map at 24,0.
// Attach to the posed head (+Z front); face extends two texels beyond the head.
pub fn head(role:Role,d:&mut dyn BlockEntityDrawContext,t:u32){
 if let Some(nose)=role.nose(){
  super::render::part(d,nose,[-1.,24.4,3.7],[1.,28.8,6.],24.,0.,2.,4.,2.,t);
 }
 match role{
  Role::King=>{
   // Four crown walls, four crenellations, a raised emerald in front.
   box_(d,GOLD,[-4.5,31.8,3.6],[4.5,34.,4.5],t);
   box_(d,GOLD,[-4.5,31.8,-4.5],[4.5,34.,-3.6],t);
   box_(d,GOLD,[-4.5,31.8,-3.6],[-3.6,34.,3.6],t);
   box_(d,GOLD,[3.6,31.8,-3.6],[4.5,34.,3.6],t);
   for x in [-4.5,-1.,2.5]{box_(d,GOLD,[x,34.,3.6],[x+2.,35.5,4.5],t);}
   for x in [-4.5,2.5]{box_(d,GOLD,[x,34.,-4.5],[x+2.,35.5,-3.6],t);}
   box_(d,EMERALD,[-1.,32.5,4.5],[1.,34.4,4.85],t);
   for x in [-3.4,2.2]{box_(d,EMERALD,[x,32.5,4.5],[x+1.2,33.7,4.82],t);}
  },
  Role::Entity303=>{
   // White hood is hollow, not another opaque cube over the red eyes.
   box_(d,WHITE,[-4.5,31.3,-4.5],[4.5,32.8,4.5],t);
   box_(d,WHITE,[-4.5,23.7,-4.5],[4.5,32.8,-3.7],t);
   box_(d,WHITE,[-4.5,23.7,-3.7],[-3.2,31.3,4.6],t);
   box_(d,WHITE,[3.2,23.7,-3.7],[4.5,31.3,4.6],t);
   box_(d,WHITE,[-3.2,30.1,3.7],[3.2,31.4,4.6],t);
   // Episode 42: the eyes are narrow orange-red lights inside the black
   // face, not white Herobrine-sized eyes. Keep them within the open hood.
   d.unlit(true);
   for x in [-2.8,0.8]{
    box_(d,"block/redstone_block",[x,27.65,4.02],[x+2.,28.28,4.16],0xff4b29);
   }
   d.unlit(false);
  },
  Role::Dinnerbone=>{
   // Ep42: black flat-brim top hat above the head, independent of the
   // upside-down body pose. The visual pivot includes the brim and crown.
   box_(d,BLACK,[-5.15,31.8,-5.15],[5.15,32.65,5.15],t);
   box_(d,BLACK,[-3.65,32.65,-3.65],[3.65,35.25,3.65],t);
   box_(d,DARK,[-3.71,32.7,-3.71],[3.71,33.2,3.71],tint_with(0x454545,t));
  },
  Role::Notch=>{
   // Black beard modeled into the jaw rather than a Steve hair recolour.
   // The animation's beard is a broad flat black patch, not a pointed protrusion.
   box_(d,BLACK,[-2.85,24.1,3.98],[2.85,27.8,4.10],t);
   box_(d,WHITE,[-1.6,26.0,4.11],[1.6,26.8,4.15],t);
  },
  Role::Mage=>{
   // Angular indigo cowl, open front so eyes and illager nose stay visible.
   box_(d,PURPLE,[-4.5,31.1,-4.5],[4.5,33.,4.2],t);
   box_(d,PURPLE,[-4.5,24.5,-4.5],[4.5,31.1,-3.4],t);
   box_(d,PURPLE,[-4.5,25.,-3.4],[-3.55,31.1,4.2],t);
   box_(d,PURPLE,[3.55,25.,-3.4],[4.5,31.1,4.2],t);
  },
  Role::IllagerGuard=>{
   // Open-faced raised steel brow plate.
   box_(d,CHAIN,[-4.3,31.3,-4.3],[4.3,32.7,4.3],tint_with(0x819abb,t));
   box_(d,CHAIN,[-4.3,28.7,-4.3],[-3.85,31.3,4.15],tint_with(0x819abb,t));
   box_(d,CHAIN,[3.85,28.7,-4.3],[4.3,31.3,4.15],tint_with(0x819abb,t));
  },
  _=>{}
 }
}
pub fn body(role:Role,d:&mut dyn BlockEntityDrawContext,t:u32){
 // Independent back halves: no opaque villager robe around both walking legs.
 let coat=match role{Role::Mustard=>Some((BLACK,0x626f81,7.5)),Role::Boop=>Some((PURPLE,0x776080,8.5)),Role::King=>Some((RED,0xffffff,6.)),Role::Mage=>Some((PURPLE,0x9d81c0,7.)),Role::Entity303=>Some((WHITE,0xffffff,8.)),_=>None};
 if let Some((tex,c,y))=coat{
  let tint=tint_with(c,t);
  box_(d,tex,[-4.2,12.,-3.15],[4.2,24.,-2.03],tint);
  box_(d,tex,[-4.15,y,-3.05],[-0.45,12.,-2.05],tint);
  box_(d,tex,[0.45,y,-3.05],[4.15,12.,-2.05],tint);
 }
 match role{
  Role::King=>{
   // Red royal tabard and gold clasp, as indicated by the throne scene.
   box_(d,RED,[-3.75,12.1,2.04],[3.75,23.7,2.5],t);
   box_(d,RED,[-4.15,9.,2.04],[-0.5,12.1,2.42],t);
   box_(d,RED,[0.5,9.,2.04],[4.15,12.1,2.42],t);
  },
  Role::Entity303=>{
   // Raised black inner collar under its open white hood.
   box_(d,BLACK,[-1.45,19.3,2.04],[1.45,24.,2.27],t);
  },
  Role::Igniter=>{
   box_(d,DARK,[-4.15,13.5,2.04],[4.15,15.,2.34],t);
   box_(d,ORANGE,[-0.8,13.55,2.35],[0.8,15.,2.6],t);
  },
  Role::IllagerGuard=>{
   box_(d,BLUE,[-3.8,15.,2.04],[3.8,22.,2.35],t);
   box_(d,CHAIN,[-3.8,21.1,2.36],[3.8,22.4,2.55],tint_with(0x9daec5,t));
  },
  // Episode 24 soldiers retain native zombie humanoid proportions and no extra sash.
  _=>{}
 }
}
// The cuffs and shoulder plates live inside each arm's independent pose, never
// glued to world coordinates. They do not grant or duplicate real equipment.
pub fn arm(role:Role,d:&mut dyn BlockEntityDrawContext,x0:f32,x1:f32,t:u32){
 match role{
  Role::King|Role::IllagerGuard=>{
   let c=if role==Role::King{0xa1b8de}else{0x8297b4};
   box_(d,CHAIN,[x0-0.18,21.,-2.23],[x1+0.18,24.15,2.23],tint_with(c,t));
   box_(d,BLUE,[x0-0.13,20.05,-2.13],[x1+0.13,21.,2.13],t);
  },
  Role::Mage=>box_(d,PURPLE,[x0-0.15,13.5,-2.15],[x1+0.15,15.,2.15],t),
  Role::Igniter=>box_(d,ORANGE,[x0-0.14,13.3,-2.14],[x1+0.14,15.,2.14],t),
  _=>{}
 }
}
// Ep46's Joe is the recognizable large vanilla pufferfish silhouette with
// rectangular white eyes, small pupils, cream belly and a square mouth.
// Use the existing 32x32 pufferfish atlas (SDK UV units are 16 per sprite),
// not the previous 16-pixel partial map or blocks of gold and sand.
const JOE_TEX:&str="annoying_villagers_nclr:entity/recolored/animation_joe";
fn joe_body_uv()->[[f32;4];6]{
 [[16.,0.,24.,8.],[8.,0.,16.,8.],[24.,8.,32.,16.],[8.,8.,16.,16.],
  [0.,8.,8.,16.],[16.,8.,24.,16.]].map(|r|r.map(|v|v/2.))
}
fn fish_piece(d:&mut dyn BlockEntityDrawContext,lo:[f32;3],hi:[f32;3],uv:[f32;4],t:u32){
 let _=d.cube(lo,hi,[Some(CubeFace::new(JOE_TEX).with_uv(uv));6],t);
}
fn joe_face(d:&mut dyn BlockEntityDrawContext,awake:bool,t:u32){
 // The eye white spans the body face horizontally. The small pupils vanish
 // when inflated, preserving the original glowing eyes rather than gold.
 for (x,pupil) in [(-4.10,-3.35),(1.10,3.07)]{
  if awake{d.unlit(true);}
  box_(d,WHITE,[x,7.7,5.013],[x+3.,9.5,5.13],if awake{0xfff6cb}else{t});
  if awake{d.unlit(false);}else{
   box_(d,BLACK,[pupil,8.25,5.135],[pupil+0.72,9.03,5.19],t);
  }
 }
 // Square open mouth at the middle of the cream lower face, with the
 // darker native fish UV pixel. No thin smiling/sand-block overlay.
 fish_piece(d,[-1.02,5.4,5.014],[1.02,7.12,5.12],[5.5,5.5,6.5,6.],t);
}
pub struct Joe;
impl EntityRenderer for Joe{
 fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
  let Some(l)=e.living else{return Err("missing Joe living state".into())};
  let size=(l.scale*l.age_scale).clamp(0.05,8.);
  let t=if l.has_red_overlay{0xff8c8c}else{0xffffff};
  d.push();d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);d.scale([size;3]);
  d.translate([0.,0.025+(e.age*0.12).sin()*0.025,0.]);
  if l.death_time>0.{d.rotate_about([0.,0.,1.],(l.death_time/20.).clamp(0.,1.).sqrt()*90.,[0.,0.3,0.]);}
  let _=d.cube([-5.,1.,-5.],[5.,11.,5.],joe_body_uv().map(|uv|Some(CubeFace::new(JOE_TEX).with_uv(uv))),t);
  // Individual spikes on dorsal, rear, side and lower edges. All use the
  // real fish atlas's golden/cream stripe, not shiny gold block material.
  let gold=[4.,0.5,5.,1.5];let cream=[8.5,1.,9.5,2.];
  for x in [-3.5,0.,3.5]{
   for z in [-3.25,3.25]{fish_piece(d,[x-0.64,11.,z-0.64],[x+0.64,12.55,z+0.64],gold,t);}
   fish_piece(d,[x-0.58,5.7,-6.25],[x+0.58,7.15,-5.],gold,t);
   fish_piece(d,[x-0.48,0.2,-3.3],[x+0.48,1.,-2.3],cream,t);
   fish_piece(d,[x-0.48,0.2,2.3],[x+0.48,1.,3.3],cream,t);
  }
  for side in [-1.,1.]{
   let (x0,x1)=if side<0.{(-6.15,-5.)}else{(5.,6.15)};
   for z in [-3.,3.]{fish_piece(d,[x0,7.0,z-0.62],[x1,8.2,z+0.62],gold,t);}
   fish_piece(d,[x0,2.0,-3.],[x1,3.05,-1.8],cream,t);
   d.push();d.rotate_about([0.,0.,1.],(e.age*0.65).sin()*30.*side,[side*0.3125,0.35,0.]);
   fish_piece(d,[x0,4.5,-0.9],[x1,7.2,1.1],gold,t);d.pop();
  }
  joe_face(d,l.scale>1.5,t);
  d.pop();Ok(())
 }
}
#[test]fn special_models_do_not_touch_golems(){
 for id in ["animation_mustard","animation_boop","animation_villager_king","animation_red_zombie","animation_trained_zombie","bedrock_illager_mage","bedrock_illager_igniter","bedrock_illager_guard","animation_entity_303","animation_notch","animation_mrfudgemonkeyz","animation_dinnerbone"]{assert_ne!(Role::from(id),Role::Plain,"{}",id);}
 for id in ["animation_mustard_golem","animation_mustard_hotdog","animation_mustard_blueberry","animation_mustard_doug","animation_mustard_netherite","iron_golem_warrior","bedrock_axe_golem"]{assert_eq!(Role::from(id),Role::Plain);}
 assert!(Role::Mustard.nose().is_some()&&Role::King.nose().is_some()&&Role::Notch.nose().is_none());
}
#[cfg(test)]
mod geometry_tests{
 use super::*;
 #[derive(Default)]struct Rec{boxes:Vec<([f32;3],[f32;3],String)>,lit:bool}
 impl BlockEntityDrawContext for Rec{
  fn cube(&mut self,from:[f32;3],to:[f32;3],faces:[Option<CubeFace<'_>>;6],_tint:u32)->bool{
   assert!(from.iter().zip(to).all(|(a,b)|a.is_finite()&&b.is_finite()&&*a<b));
   self.boxes.push((from,to,faces[0].map(|v|v.sprite.to_string()).unwrap_or_default()));true
  }
  fn unlit(&mut self,on:bool){self.lit=on;}
 }
 #[test]fn joe_uses_real_atlas_and_reference_eyes(){
  let uv=joe_body_uv();assert_eq!(uv[0],[8.,0.,12.,4.]);assert_eq!(uv[3],[4.,4.,8.,8.]);
  assert!(uv.iter().all(|r|r[0]>=0.&&r[1]>=0.&&r[2]<=16.&&r[3]<=16.&&r[0]<r[2]&&r[1]<r[3]));
  let mut idle=Rec::default();joe_face(&mut idle,false,0xffffff);
  assert_eq!(idle.boxes.iter().filter(|(_,_,t)|t==BLACK).count(),2);
  assert_eq!(idle.boxes.iter().filter(|(_,_,t)|t==WHITE).count(),2);
  let mut enraged=Rec::default();joe_face(&mut enraged,true,0xffffff);
  assert_eq!(enraged.boxes.iter().filter(|(_,_,t)|t==BLACK).count(),0);assert!(!enraged.lit);
 }
 #[test]fn grave_uses_real_chestplate_not_a_baked_or_hidden_helmet(){
  use mod_api::EquipmentSlot;
  let g=crate::animation_cast::GRAVE;
  assert_eq!(crate::loadout(g),("annoying_villagers_nclr:diamond_longsword",None));
  assert_eq!(crate::other_equipment(g),vec![(EquipmentSlot::Chest,"minecraft:diamond_chestplate")]);
  let mut z=Rec::default();body(Role::TrainedZombie,&mut z,0xffffff);assert!(z.boxes.is_empty());
 }
 #[test]fn independent_model_parts_are_submitted(){
  let mut a=Rec::default();head(Role::Mustard,&mut a,0xffffff);body(Role::Mustard,&mut a,0xffffff);arm(Role::Mustard,&mut a,-8.,-4.,0xffffff);
  assert!(a.boxes.len()>=4);assert!(a.boxes.iter().any(|(p,q,_)|p[2]>3. && q[2]>5.));
  // Ep30 shows an undecorated dark robe. No imaginary gold cuffs/brooch.
  assert!(!a.boxes.iter().any(|(_,_,t)|t==GOLD));
  let mut k=Rec::default();head(Role::King,&mut k,0xffffff);assert!(k.boxes.iter().any(|(_,q,t)|q[1]>34.&&t==EMERALD));
  let mut e=Rec::default();head(Role::Entity303,&mut e,0xffffff);assert!(!e.lit);assert_eq!(e.boxes.iter().filter(|(_,_,t)|t=="block/redstone_block").count(),2);
  let mut d=Rec::default();head(Role::Dinnerbone,&mut d,0xffffff);assert!(d.boxes.iter().any(|(p,q,tex)|p[1]>32.&&q[1]>35.&&tex==BLACK));
  assert!(d.boxes.iter().any(|(p,q,tex)|p[0]< -5.&&q[0]>5.&&tex==BLACK));
  let mut b=Rec::default();head(Role::Boop,&mut b,0xffffff);body(Role::Boop,&mut b,0xffffff);assert_ne!(a.boxes,b.boxes);
 }
}
