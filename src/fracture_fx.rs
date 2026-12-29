//! Ground fracture effect ported from the original GPL-3.0
//! GroundFractureClient/FractureBlockRenderer (d9aadbfe). The original block
//! state and terrain collision stay intact: NCLR draws a temporary model
//! instance instead of replacing a client or server world block.
use mod_api::*;
use std::{collections::{HashMap,HashSet},sync::{Arc,Mutex}};
const ID:&str="annoying_villagers_nclr:ground_fracture";
const MAX_PACKET:usize=96;
const MAX_CELLS:usize=160;
type V=[f64;3];
type P=[i32;3];
#[derive(Clone,Debug)]
struct Packet{center:V,radius:f64,cells:Vec<P>}
impl Packet{
 fn encode(&self)->Vec<u8>{
  let mut b=vec![self.cells.len()as u8];
  for v in self.center.into_iter().chain([self.radius]){b.extend(v.to_le_bytes())}
  for p in &self.cells{for v in p{b.extend(v.to_le_bytes())}}
  b
 }
 fn decode(b:&[u8])->Option<Self>{
  let n=usize::from(*b.first()?);if n==0||n>MAX_PACKET||b.len()!=33+n*12{return None}
  let f=|i:usize|f64::from_le_bytes(b[1+i*8..9+i*8].try_into().unwrap());
  let center=[f(0),f(1),f(2)];let radius=f(3);
  if center.iter().any(|v|!v.is_finite()||v.abs()>30_000_100.)||center[1].abs()>4096.||!radius.is_finite()||!(0.5..=8.).contains(&radius){return None}
  let mut cells=Vec::with_capacity(n);let mut seen=HashSet::new();
  for i in 0..n{
   let p=std::array::from_fn(|j|i32::from_le_bytes(b[33+i*12+j*4..37+i*12+j*4].try_into().unwrap()));
   let dx=f64::from(p[0])+0.5-center[0];let dz=f64::from(p[2])+0.5-center[2];
   if dx.hypot(dz)>radius+0.01||(f64::from(p[1])-center[1]).abs()>5.||!seen.insert(p){return None}
   cells.push(p);
  }
  Some(Self{center,radius,cells})
 }
}
fn snap(center:V)->V{
 let edge=[center[0].round(),center[1].floor(),center[2].round()];
 let mid=[center[0].floor()+0.5,center[1].floor(),center[2].floor()+0.5];
 let dist=|p:V|(p[0]-center[0]).powi(2)+(p[2]-center[2]).powi(2);
 if dist(edge)<dist(mid){edge}else{mid}
}
fn surface(h:&dyn ServerHost,l:LevelRef,x:i32,y:i32,z:i32)->Option<P>{
 for dy in (-3..=2).rev(){
  let p=[x,y+dy,z];let above=[x,y+dy+1,z];
  if !l.is_loaded(h,p)||!l.is_loaded(h,above){continue}
  if l.block_face_sturdy(h,p,BlockFace::Down,SupportType::Full)==Some(true)
    &&l.block_face_sturdy(h,above,BlockFace::Down,SupportType::Full)==Some(false){return Some(p)}
 }
 None
}
/// A source slam must hit real loaded terrain; share the exact checked surface
/// with the particles, sound and temporary fracture geometry.
pub fn slam_surface(h:&dyn ServerHost,l:LevelRef,center:V)->Option<P>{
 if center.iter().any(|v|!v.is_finite()||v.abs()>30_000_100.)||center[1].abs()>4096.{return None}
 let p=center.map(|v|v.floor()as i32);surface(h,l,p[0],p[1],p[2])
}
/// Only the server's successful slam calls this. Positions are sampled from
/// real loaded terrain and never edited, mined, dropped or replaced.
pub fn emit(h:&mut dyn ServerHost,o:EntityRef,center:V,radius:f64){
 let Some(l)=o.level(h)else{return};if center.iter().any(|v|!v.is_finite())||!radius.is_finite(){return}
 let radius=radius.clamp(0.5,8.);
 let base=center.map(|v|v.floor() as i32);
 let Some(origin)=surface(h,l,base[0],base[1],base[2])else{return};
 let center=snap([center[0],f64::from(origin[1]),center[2]]);
 let mut candidates=Vec::new();
 for x in (center[0]-radius).floor()as i32..=(center[0]+radius).ceil()as i32{
  for z in (center[2]-radius).floor()as i32..=(center[2]+radius).ceil()as i32{
   let d=(f64::from(x)+0.5-center[0]).hypot(f64::from(z)+0.5-center[2]);
   if d<=radius{if let Some(p)=surface(h,l,x,origin[1],z){candidates.push((d,p));}}
  }
 }
 candidates.sort_by(|a,b|a.0.total_cmp(&b.0));
 let n=candidates.len();if n==0{return}
 let count=n.min(MAX_PACKET);
 let cells=(0..count).map(|i|candidates[i*n/count].1).collect();
 let packet=Packet{center,radius,cells};let bytes=packet.encode();
 if Packet::decode(&bytes).is_none(){return}
 let id=PayloadId(ID.into());
 for p in h.players().server_players().into_iter().take(16){
  if p.level(h)==Some(l)&&p.entity().position(h).is_some_and(|at|super::dist2(at,center)<=48.*48.){
   let _=p.send_payload(h,&id,PayloadBytes(bytes.clone()));
  }
 }
}
#[derive(Clone)]
struct Cell{pos:P,models:Vec<ModelRef>,tint:u32,light:LightCoords,axis:V,angle:f64,jitter:[f64;3],translate:f64,bounce:f64,start:i64,life:f64,dim:String}
fn random(seed:u64)->f64{
 let mut x=seed;x^=x>>30;x=x.wrapping_mul(0xbf58476d1ce4e5b9);x^=x>>27;x=x.wrapping_mul(0x94d049bb133111eb);x^=x>>31;
 (x>>11)as f64/(1u64<<53)as f64
}
fn parameters(p:P,center:V,radius:f64,now:i64)->(V,f64,[f64;3],f64,f64,f64){
 let dx=f64::from(p[0])+0.5-center[0];let dz=f64::from(p[2])+0.5-center[2];let d=dx.hypot(dz);
 let axis=if d>1e-6{[-dz/d,0.,dx/d]}else{[1.,0.,0.]};
 let seed=(p[0]as u64).wrapping_mul(0x9e3779b97f4a7c15)^(p[2]as u64).wrapping_mul(0x94d049bb133111eb)^now as u64;
 let r=|i:u64|random(seed.wrapping_add(i.wrapping_mul(0x9e3779b97f4a7c15)));
 let angle=d/radius*15.+r(1)*10.-5.;
 let jitter=[r(2)*15.-7.5,r(3)*40.-20.,r(4)*15.-7.5];
 let translate=(d/radius-0.5).max(0.)*0.5;
 let bounce=d*d*(1./(radius*radius)).min(0.1);
 let life=30.+(r(5)*(radius*80.).max(1.)).floor().min(90.);
 (axis,angle,jitter,translate,bounce,life)
}
fn bounce_height(bounce:f64,age:f64)->f64{
 let time=(bounce*8.).max(8.);let extender=1./(time*0.5).powi(2);
 let peak=(bounce/extender).sqrt();
 (-extender*(age-peak).powi(2)+bounce).max(0.)
}
type M=[[f64;3];3];
fn rot(axis:V,angle:f64)->M{
 let [x,y,z]=axis;let (s,c)=angle.to_radians().sin_cos();let t=1.-c;
 [[c+x*x*t,x*y*t-z*s,x*z*t+y*s],[y*x*t+z*s,c+y*y*t,y*z*t-x*s],[z*x*t-y*s,z*y*t+x*s,c+z*z*t]]
}
fn mm(a:M,b:M)->M{std::array::from_fn(|i|std::array::from_fn(|j|(0..3).map(|k|a[i][k]*b[k][j]).sum()))}
fn matrix(c:&Cell,age:f64)->Option<[f32;12]>{
 if !age.is_finite()||age<0.||age>=c.life{return None}
 let factor=((c.life-age)/5.).clamp(0.,1.);
 let r=mm(mm(mm(rot(c.axis,c.angle*factor),rot([1.,0.,0.],c.jitter[0]*factor)),rot([0.,1.,0.],c.jitter[1]*factor)),rot([0.,0.,1.],c.jitter[2]*factor));
 let rise=c.translate*factor+bounce_height(c.bounce,age);
 // A restored block is already drawn by the unchanged world. Suppress
 // coincident copies during the final fractions of a tick.
 if factor<0.025&&rise<0.005{return None}
 let origin=[-0.5,-0.5+rise,-0.5];
 let trans=[0,1,2].map(|i|0.5+(0..3).map(|j|r[i][j]*origin[j]).sum::<f64>());
 Some(std::array::from_fn(|i|{let row=i/4;let col=i%4;if col==3{trans[row]as f32}else{r[row][col]as f32}}))
}
#[derive(Default)]
pub struct Fx(Mutex<Vec<Cell>>);
impl IPayloadHandler for Fx{
 fn handle(&self,b:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
  let Some(packet)=Packet::decode(&b.0)else{return Ok(())};
  let(Ok(p),Ok(h))=(c.player(),c.client_host())else{return Ok(())};
  let Some(level)=p.level(h)else{return Ok(())};let Some(now)=level.game_time(h)else{return Ok(())};let Some(dim)=level.dimension().id(h)else{return Ok(())};
  if !p.entity().position(h).is_some_and(|at|super::dist2(at,packet.center)<=64.*64.){return Ok(())}
  let mut new=Vec::new();
  for pos in packet.cells{
   let Some(state)=level.block_state(h,pos)else{continue};
   let states=h.block_states();let kind=states.name(state.block()).unwrap_or("minecraft:air");if matches!(kind,"minecraft:air"|"minecraft:cave_air"|"minecraft:water"|"minecraft:lava"){continue}
   let models=h.block_models(state.clone()).into_iter().take(3).filter_map(|id|h.render_assets().model(&id).ok()).collect::<Vec<_>>();
   if models.is_empty(){continue}
   let tint=0xff000000|(h.block_tint_color(state,0,pos).unwrap_or(0xffffff)&0xffffff);
   let above=[pos[0],pos[1]+1,pos[2]];
   let light=LightCoords::new(level.brightness(h,LightLayer::Block,above).unwrap_or(0).clamp(0,15)as u8,level.brightness(h,LightLayer::Sky,above).unwrap_or(15).clamp(0,15)as u8).unwrap_or(LightCoords::FULL_BRIGHT);
   let (axis,angle,jitter,translate,bounce,life)=parameters(pos,packet.center,packet.radius,now);
   new.push(Cell{pos,models,tint,light,axis,angle,jitter,translate,bounce,start:now,life,dim:dim.clone()});
  }
  if let Ok(mut cells)=self.0.lock(){
   cells.retain(|a|a.dim==dim&&now>=a.start&&((now-a.start)as f64)<a.life&&!new.iter().any(|b|b.pos==a.pos));
   let over=(cells.len()+new.len()).saturating_sub(MAX_CELLS).min(cells.len());cells.drain(..over);cells.extend(new.into_iter().take(MAX_CELLS));
  }
  Ok(())
 }
}
impl Fx{
 pub fn register(self:&Arc<Self>,r:&mut dyn Registrar){
  r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(ID.into()),Some(self.clone()));
 }
 pub fn draw(&self,h:&dyn ClientHost,e:&mut RenderLevelStageEvent<'_>){
  if e.stage!=RenderLevelStage::AfterLevel{return}
  let Some(dim)=h.local_player().and_then(|p|p.level(h)).and_then(|l|l.dimension().id(h))else{return};
  let now=e.view.game_time;let partial=f64::from(e.view.partial_tick);
  let mut batches:HashMap<ModelRef,Vec<ModelInstance>>=HashMap::new();
  let mut count=0;
  if let Ok(mut cells)=self.0.lock(){
   cells.retain(|c|c.dim==dim&&now>=c.start&&((now-c.start)as f64)<c.life);
   for c in cells.iter().rev(){
    let at=c.pos.map(f64::from);if super::dist2(at,e.view.camera)>48.*48.{continue}
    let Some(transform)=matrix(c,(now-c.start)as f64+partial)else{continue};
    for m in &c.models{
     if count>=256{break}
     batches.entry(*m).or_default().push(ModelInstance::new(at,transform,c.tint,c.light,Overlay::NONE));count+=1;
    }
   }
  }
  for (model,instances) in batches{let _=e.draw.draw_model_instances(model,&instances);}
 }
}
#[test]fn fracture_source_bounce_and_payload_bounds(){
 let p=Packet{center:[0.5,2.,0.5],radius:2.,cells:vec![[0,2,0],[1,2,0]]};
 assert!(Packet::decode(&p.encode()).is_some());
 let mut invalid=p.clone();invalid.cells.push([6,2,0]);assert!(Packet::decode(&invalid.encode()).is_none());
 invalid=p.clone();invalid.cells.push([0,2,0]);assert!(Packet::decode(&invalid.encode()).is_none());
 assert!(bounce_height(0.75,0.).abs()<1e-10);assert!(bounce_height(0.75,3.)>0.);assert_eq!(bounce_height(0.75,30.),0.);
 let (a,b,j,t,q,l)=parameters([1,2,0],p.center,p.radius,10);
 assert!(a.iter().all(|v|v.is_finite())&&b.is_finite()&&j.iter().all(|v|v.is_finite())&&t>=0.&&q>=0.&&(30. ..=120.).contains(&l));
}
