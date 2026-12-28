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
 pub fn head_shell(self)->bool{matches!(self,Self::Plain|Self::RedZombie|Self::TrainedZombie|Self::Fudge|Self::Dinnerbone)}
}
const GOLD:&str="block/gold_block";
const EMERALD:&str="block/emerald_block";
const BLACK:&str="block/black_wool";
const DARK:&str="block/gray_wool";
const BROWN:&str="block/brown_wool";
const RED:&str="block/red_wool";
const WHITE:&str="block/white_wool";
const PURPLE:&str="block/purple_wool";
const CHAIN:&str="block/iron_block";
const BLUE:&str="block/blue_wool";
const ORANGE:&str="block/orange_wool";
const RUBY:&str="annoying_villagers_nclr:item/ruby";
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
  },
  Role::Entity303=>{
   // White hood is hollow, not another opaque cube over the red eyes.
   box_(d,WHITE,[-4.5,31.3,-4.5],[4.5,32.8,4.5],t);
   box_(d,WHITE,[-4.5,23.7,-4.5],[4.5,32.8,-3.7],t);
   box_(d,WHITE,[-4.5,23.7,-3.7],[-3.2,31.3,4.6],t);
   box_(d,WHITE,[3.2,23.7,-3.7],[4.5,31.3,4.6],t);
   box_(d,WHITE,[-3.2,30.1,3.7],[3.2,31.4,4.6],t);
   for x in [-2.75,0.75]{
    d.unlit(true);
    box_(d,"block/redstone_block",[x,27.2,4.02],[x+2.,28.8,4.32],0xff2d29);
    box_(d,WHITE,[x+0.55,27.6,4.33],[x+1.45,28.5,4.42],0xffc7bb);
    d.unlit(false);
   }
  },
  Role::Notch=>{
   // Black beard modeled into the jaw rather than a Steve hair recolour.
   box_(d,BLACK,[-2.75,24.1,3.92],[2.75,27.4,4.42],t);
   box_(d,BLACK,[-1.7,23.5,3.25],[1.7,24.5,4.31],t);
   box_(d,WHITE,[-1.6,26.1,4.43],[1.6,26.85,4.48],t);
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
 let coat=match role{Role::Mustard=>Some((BLACK,0x608489,7.5)),Role::Boop=>Some((BROWN,0xb28b60,9.5)),Role::King=>Some((RED,0xffffff,6.)),Role::Mage=>Some((PURPLE,0x9d81c0,7.)),Role::Entity303=>Some((WHITE,0xffffff,8.)),_=>None};
 if let Some((tex,c,y))=coat{
  let tint=tint_with(c,t);
  box_(d,tex,[-4.2,12.,-3.15],[4.2,24.,-2.03],tint);
  box_(d,tex,[-4.15,y,-3.05],[-0.45,12.,-2.05],tint);
  box_(d,tex,[0.45,y,-3.05],[4.15,12.,-2.05],tint);
 }
 match role{
  Role::Mustard=>{
   // Black high collar and raised pink-red research brooch.
   box_(d,BLACK,[-4.15,22.6,-2.5],[-1.4,24.3,2.5],tint_with(0x769092,t));
   box_(d,BLACK,[1.4,22.6,-2.5],[4.15,24.3,2.5],tint_with(0x769092,t));
   box_(d,GOLD,[-1.05,19.4,2.02],[1.05,21.5,2.42],t);
   box_(d,RUBY,[-0.74,19.75,2.43],[0.74,21.15,2.72],t);
  },
  Role::King=>{
   // Red royal tabard and gold clasp, as indicated by the throne scene.
   box_(d,RED,[-3.75,12.1,2.04],[3.75,23.7,2.5],t);
   box_(d,GOLD,[-1.,21.6,2.51],[1.,23.4,2.75],t);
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
  Role::TrainedZombie=>{
   // Light waist sash rather than merely reskinning the stock arms-forward pose.
   box_(d,DARK,[-4.1,12.7,-2.1],[4.1,14.2,2.1],tint_with(0x859181,t));
  },
  _=>{}
 }
}
// The cuffs and shoulder plates live inside each arm's independent pose, never
// glued to world coordinates. They do not grant or duplicate real equipment.
pub fn arm(role:Role,d:&mut dyn BlockEntityDrawContext,x0:f32,x1:f32,t:u32){
 match role{
  Role::Mustard=>box_(d,GOLD,[x0-0.12,13.0,-2.12],[x1+0.12,14.4,2.12],t),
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
// Joe retains the cubic pufferfish silhouette, but uses independently posed
// solid fins, dorsal spikes, enlarged bright eyes and a custom mouth rather
// than a stock mesh or a mere palette swap. Scale follows its existing skill.
pub struct Joe;
impl EntityRenderer for Joe{
 fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
  let Some(l)=e.living else{return Err("missing Joe living state".into())};
  let size=(l.scale*l.age_scale).clamp(0.05,8.);
  let t=if l.has_red_overlay{0xff8c8c}else{0xffffff};
  d.push();d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);d.scale([size;3]);
  d.translate([0.,0.025+(e.age*0.12).sin()*0.025,0.]);
  if l.death_time>0.{d.rotate_about([0.,0.,1.],(l.death_time/20.).clamp(0.,1.).sqrt()*90.,[0.,0.3,0.]);}
  // Body dimensions 10x10 texels fit the original 0.8x0.8 collision box.
  let tex="annoying_villagers_nclr:entity/recolored/animation_joe";
  let faces=[[0.,4.,4.,8.],[4.,0.,8.,4.],[8.,4.,12.,8.],[4.,4.,8.,8.],[0.,4.,4.,8.],[12.,4.,16.,8.]].map(|uv|Some(CubeFace::new(tex).with_uv(uv)));
  let _=d.cube([-5.,1.,-5.],[5.,11.,5.],faces,t);
  // Solid pale underside and tawny dorsal ridges, direct native block texels.
  box_(d,"block/sand",[-5.02,1.,-5.02],[5.02,4.7,5.02],tint_with(0xffd997,t));
  for x in [-3.,0.,3.]{
   box_(d,GOLD,[x-0.65,11.,-3.2],[x+0.65,12.4,-1.5],t);
   box_(d,GOLD,[x-0.65,11.,1.5],[x+0.65,12.4,3.2],t);
   box_(d,GOLD,[x-0.62,5.5,-6.0],[x+0.62,7.,-5.],t);
  }
  let flap=(e.age*0.65).sin()*30.;
  for sign in [-1.,1.]{
   d.push();d.rotate_about([0.,0.,1.],flap*sign,[sign*0.3125,0.35,0.]);
   let (x0,x1)=if sign<0.{(-6.2,-5.)}else{(5.,6.2)};
   box_(d,GOLD,[x0,4.5,-0.9],[x1,7.2,1.1],t);
   d.pop();
  }
  for x in [-3.4,0.8]{
   box_(d,BLACK,[x,7.0,5.02],[x+2.6,9.4,5.32],t);
   if l.scale>1.5{
    d.unlit(true);box_(d,WHITE,[x+0.34,7.36,5.33],[x+2.26,9.05,5.43],0xfff8d4);d.unlit(false);
   }else{
    box_(d,WHITE,[x+0.29,7.36,5.33],[x+2.31,9.05,5.43],t);
    let pupil=if x<0.{x+0.38}else{x+1.30};
    box_(d,BLACK,[pupil,7.55,5.44],[pupil+0.85,8.85,5.49],t);
   }
  }
  box_(d,DARK,[-1.1,4.85,5.03],[1.1,5.85,5.35],t);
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
 #[test]fn independent_model_parts_are_submitted(){
  let mut a=Rec::default();head(Role::Mustard,&mut a,0xffffff);body(Role::Mustard,&mut a,0xffffff);arm(Role::Mustard,&mut a,-8.,-4.,0xffffff);
  assert!(a.boxes.len()>=9);assert!(a.boxes.iter().any(|(p,q,_)|p[2]>3. && q[2]>5.));
  assert!(a.boxes.iter().any(|(_,_,t)|t==RUBY));assert!(a.boxes.iter().any(|(_,_,t)|t==GOLD));
  let mut k=Rec::default();head(Role::King,&mut k,0xffffff);assert!(k.boxes.iter().any(|(_,q,t)|q[1]>34.&&t==EMERALD));
  let mut e=Rec::default();head(Role::Entity303,&mut e,0xffffff);assert!(!e.lit);assert_eq!(e.boxes.iter().filter(|(_,_,t)|t=="block/redstone_block").count(),2);
  let mut b=Rec::default();head(Role::Boop,&mut b,0xffffff);body(Role::Boop,&mut b,0xffffff);assert_ne!(a.boxes,b.boxes);
 }
}
