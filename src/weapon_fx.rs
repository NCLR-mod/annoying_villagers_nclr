//! World-space, depth-tested weapon cast visuals. The server alone admits an
//! actual successful cast; the client draws bounded geometry, never damage.
use mod_api::*;
use std::{sync::{Arc,Mutex},f64::consts::{PI,TAU}};
const ID:&str="annoying_villagers_nclr:weapon_cast_fx";
type V=[f64;3];
const MAX_ACTIVE:usize=16;
const MAX_TRAILS:usize=96;
const TRAIL_LIFE:f64=7.;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum Kind{Slash=1,Ring=2,Awaken=3,Earth=4,Shadow=5,Lightning=6,BlackFire=7,Vortex=8,Hammer=9,Attract=10,Serpent=11}
impl Kind{
 fn parse(n:u8)->Option<Self>{Some(match n{1=>Self::Slash,2=>Self::Ring,3=>Self::Awaken,4=>Self::Earth,5=>Self::Shadow,6=>Self::Lightning,7=>Self::BlackFire,8=>Self::Vortex,9=>Self::Hammer,10=>Self::Attract,11=>Self::Serpent,_=>return None})}
 fn lifetime(self)->f64{match self{Self::Awaken=>36.,Self::Ring|Self::Earth|Self::Hammer=>26.,Self::Vortex|Self::Attract=>24.,Self::Lightning|Self::Serpent|Self::BlackFire=>20.,_=>12.}}
 fn palette(self)->(u32,u32){match self{
 Self::Slash=>(0x3bd8ee,0xcfffff),Self::Ring|Self::Awaken=>(0x77d9fc,0xf3fcff),Self::Earth=>(0x85724c,0xe7cf93),
 Self::Shadow=>(0x3a0e5c,0xd59bf4),Self::Lightning=>(0x33aaff,0xf0ffff),Self::BlackFire=>(0x2a073e,0xce63ff),
 Self::Vortex=>(0x16b8c3,0xa2ffff),Self::Hammer=>(0xc281ff,0xffe9dd),Self::Attract=>(0x167eea,0xd6eeff),Self::Serpent=>(0xb384fc,0x52ffff)}}
}
pub fn profile(item:&str,sneak:bool)->Kind{match item.rsplit(':').next().unwrap_or(""){
 "legendary_sword"=>if sneak{Kind::Awaken}else{Kind::Ring},"heavy_attack_legendary_sword"=>Kind::Ring,
 "earth_axe"=>Kind::Earth,"shadow_obsidian_sword"|"shadow_obsidian_weapon"=>Kind::Shadow,
 "thunder_diamond_blade"=>Kind::Lightning,"black_fire_sword"=>Kind::BlackFire,"ender_glaive"|"ender_slayer_scythe"=>Kind::Vortex,
 "obsidian_sledgehammer"|"great_sword_skill"|"great_sword"=>Kind::Hammer,
 "diamond_attractor_sword"|"diamond_blaster_sword"=>Kind::Attract,"demoniac_voltage_reaver"=>Kind::Serpent,
 _=>Kind::Slash}}
#[derive(Clone,Copy,Debug)]struct Cast{kind:Kind,at:V,dir:[f64;2]}
impl Cast{
 fn decode(b:&[u8])->Option<Self>{
  if b.len()!=41{return None}
  let kind=Kind::parse(b[0])?;
  let f=|i:usize|f64::from_le_bytes(b[1+8*i..9+8*i].try_into().unwrap());
  let at=[f(0),f(1),f(2)];let dir=[f(3),f(4)];let n=dir[0].hypot(dir[1]);
  if at.iter().any(|v|!v.is_finite()||v.abs()>30_000_100.)||at[1].abs()>4096.||!n.is_finite()||!(0.01..=2.).contains(&n){return None}
  Some(Self{kind,at,dir:[dir[0]/n,dir[1]/n]})
 }
 fn encode(self)->Vec<u8>{let mut v=vec![self.kind as u8];for f in self.at.into_iter().chain(self.dir){v.extend(f.to_le_bytes())}v}
 fn point(self,x:f64,y:f64,z:f64)->V{[self.at[0]+x*self.dir[1]+z*self.dir[0],self.at[1]+y,self.at[2]-x*self.dir[0]+z*self.dir[1]]}
}
#[derive(Clone)]struct Active{cast:Cast,start:i64,dimension:String}
#[derive(Clone,Copy,Debug)]struct Trail{kind:Kind,points:[V;4]}
impl Trail{
 fn encode(self)->Vec<u8>{
  let mut v=vec![128,self.kind as u8];for p in self.points{for f in p{v.extend(f.to_le_bytes())}}v
 }
 fn decode(b:&[u8])->Option<Self>{
  if b.len()!=98||b[0]!=128{return None}
  let kind=Kind::parse(b[1])?;
  let points: [V;4]=std::array::from_fn(|j|std::array::from_fn(|i|{let at=2+(j*3+i)*8;f64::from_le_bytes(b[at..at+8].try_into().unwrap())}));
  if points.iter().any(|p|p.iter().any(|v|!v.is_finite()||v.abs()>30_000_100.)||p[1].abs()>4096.){return None}
  if super::dist2(points[0],points[1])>12.25||super::dist2(points[2],points[3])>12.25||super::dist2(points[0],points[3])>16.||super::dist2(points[1],points[2])>16.{return None}
  Some(Self{kind,points})
 }
}
#[derive(Clone)]struct ActiveTrail{trail:Trail,start:i64,dimension:String}
#[derive(Default)]pub struct Fx(Mutex<Vec<Active>>,Mutex<Vec<ActiveTrail>>);
impl IPayloadHandler for Fx{
 fn handle(&self,b:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
  if let Some(trail)=Trail::decode(&b.0){
   let (Ok(p),Ok(h))=(c.player(),c.client_host())else{return Ok(())};
   let Some(l)=p.level(h)else{return Ok(())};let Some(now)=l.game_time(h)else{return Ok(())};let Some(dimension)=l.dimension().id(h)else{return Ok(())};
   if !p.entity().position(h).is_some_and(|at|super::dist2(at,trail.points[0])<=64.*64.){return Ok(())}
   if let Ok(mut q)=self.1.lock(){
    q.retain(|v|v.dimension==dimension&&now>=v.start&&((now-v.start)as f64)<TRAIL_LIFE);
    if q.len()>=MAX_TRAILS{q.remove(0);}
    q.push(ActiveTrail{trail,start:now,dimension});
   }
   return Ok(())
  }
  let Some(cast)=Cast::decode(&b.0)else{return Ok(())};
  let (Ok(p),Ok(h))=(c.player(),c.client_host())else{return Ok(())};
  let Some(l)=p.level(h)else{return Ok(())};let Some(now)=l.game_time(h)else{return Ok(())};let Some(dimension)=l.dimension().id(h)else{return Ok(())};
  if !p.entity().position(h).is_some_and(|at|super::dist2(at,cast.at)<=64.*64.){return Ok(())}
  if let Ok(mut q)=self.0.lock(){
   q.retain(|v|v.dimension==dimension&&now>=v.start&&((now-v.start) as f64)<v.cast.kind.lifetime());
   if q.len()>=MAX_ACTIVE{q.remove(0);}
   q.push(Active{cast,start:now,dimension});
  }Ok(())
 }
}
impl Fx{
 pub fn register(self:&Arc<Self>,r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(ID.into()),Some(self.clone()));}
 pub fn draw(&self,h:&dyn ClientHost,e:&mut RenderLevelStageEvent<'_>){
  if e.stage!=RenderLevelStage::AfterLevel{return}
  let Some(dim)=h.local_player().and_then(|p|p.level(h)).and_then(|l|l.dimension().id(h))else{return};
  let mut quads=Vec::new();let mut lines=Vec::new();let now=e.view.game_time;
  if let Ok(mut q)=self.0.lock(){
   q.retain(|v|v.dimension==dim&&now>=v.start&&((now-v.start) as f64)<v.cast.kind.lifetime());
   for v in q.iter().rev().filter(|v|super::dist2(v.cast.at,e.view.camera)<=48.*48.).take(8){
    let t=((now-v.start) as f64+e.view.partial_tick as f64)/v.cast.kind.lifetime();
    geom(v.cast,t.clamp(0.,1.),&mut quads,&mut lines);
   }
  }
  if let Ok(mut q)=self.1.lock(){
   q.retain(|v|v.dimension==dim&&now>=v.start&&((now-v.start)as f64)<TRAIL_LIFE);
   for v in q.iter().rev().filter(|v|super::dist2(v.trail.points[0],e.view.camera)<=48.*48.).take(64){
    let fade=(1.-((now-v.start)as f64+e.view.partial_tick as f64)/TRAIL_LIFE).clamp(0.,1.);
    let (core,glow)=v.trail.kind.palette();let [a,b,c,d]=v.trail.points;
    quad(&mut quads,a,b,c,d,alpha(core,0.52*fade));
    lines.push(WorldLine::new(b,c,alpha(glow,0.95*fade),2.2,WorldDepth::Tested));
   }
  }
  let usage=e.draw.usage();quads.truncate(usage.quad_capacity.saturating_sub(usage.quads) as usize);lines.truncate(usage.line_capacity.saturating_sub(usage.lines) as usize);
  if !quads.is_empty(){let _=e.draw.quads(&quads);}if !lines.is_empty(){let _=e.draw.lines(&lines);}
 }
}
pub fn emit(h:&mut dyn ServerHost,o:EntityRef,kind:Kind){
 let (Some(l),Some(at),Some(v))=(o.level(h),o.position(h),o.view_vector(h))else{return};
 let n=v[0].hypot(v[2]);let dir=if n>0.01{[v[0]/n,v[2]/n]}else{[0.,1.]};let c=Cast{kind,at,dir};let bytes=c.encode();if Cast::decode(&bytes).is_none(){return}
 let id=PayloadId(ID.into());for p in h.players().server_players().into_iter().take(32){
  if p.level(h)==Some(l)&&p.entity().position(h).is_some_and(|q|super::dist2(q,at)<=48.*48.){let _=p.send_payload(h,&id,PayloadBytes(bytes.clone()));}
 }
}
/// The strip follows the two sampled weapon edges across server ticks.
pub fn emit_trail(h:&mut dyn ServerHost,o:EntityRef,kind:Kind,previous:super::rig_pose::Edge,next:super::rig_pose::Edge){
 let (Some(l),Some(at))=(o.level(h),o.position(h))else{return};
 let trail=Trail{kind,points:[previous[0],previous[1],next[1],next[0]]};let bytes=trail.encode();
 if Trail::decode(&bytes).is_none(){return}
 let id=PayloadId(ID.into());for p in h.players().server_players().into_iter().take(16){
  if p.level(h)==Some(l)&&p.entity().position(h).is_some_and(|q|super::dist2(q,at)<=40.*40.){let _=p.send_payload(h,&id,PayloadBytes(bytes.clone()));}
 }
}
#[test]fn blade_trail_wire_is_finite_and_bounded(){
 let t=Trail{kind:Kind::Slash,points:[[0.,1.,0.],[0.,1.,1.],[1.,1.,1.],[1.,1.,0.]]};
 assert!(Trail::decode(&t.encode()).is_some());let mut invalid=t;invalid.points[2][0]=100.;assert!(Trail::decode(&invalid.encode()).is_none());invalid.points[2][0]=f64::NAN;assert!(Trail::decode(&invalid.encode()).is_none());
}
fn alpha(rgb:u32,a:f64)->u32{rgb|((a.clamp(0.,1.)*255.) as u32)<<24}
fn quad(q:&mut Vec<WorldQuad>,a:V,b:V,c:V,d:V,color:u32){q.push(WorldQuad::new([a,b,c,d],color,WorldDepth::Tested))}
fn ring(c:Cast,q:&mut Vec<WorldQuad>,rad:f64,w:f64,y:f64,col:u32,segments:usize){
 for i in 0..segments{let a=i as f64*TAU/segments as f64;let b=(i+1)as f64*TAU/segments as f64;let p=|v:f64,r:f64|c.point(v.cos()*r,y,v.sin()*r);
  quad(q,p(a,rad-w),p(a,rad),p(b,rad),p(b,rad-w),col);}
}
fn geom(c:Cast,t:f64,q:&mut Vec<WorldQuad>,lines:&mut Vec<WorldLine>){
 let fading=(1.-t).sqrt();let (core,glow)=c.kind.palette();
 match c.kind{
 Kind::Ring|Kind::Hammer|Kind::Earth=>{
  let r=0.7+t*if c.kind==Kind::Ring{5.6}else{3.6};
  ring(c,q,r,0.30,0.12,alpha(core,0.60*fading),24);ring(c,q,r+0.06,0.07,0.14,alpha(glow,0.9*fading),24);
  for i in 0..12{let a=i as f64*TAU/12.;let p=c.point(r*a.cos(),0.08,r*a.sin());let z=c.point((r+0.30)*a.cos(),0.3+0.9*fading,(r+0.30)*a.sin());
   lines.push(WorldLine::new(p,z,alpha(glow,0.85*fading),2.0,WorldDepth::Tested));}
 }
 Kind::Awaken|Kind::Attract|Kind::Vortex=>{
  let r=if c.kind==Kind::Attract{3.7*(1.-t)+0.35}else{0.8+2.3*t};
  for j in 0..3{let y=0.2+j as f64*0.63;let start=t*TAU+j as f64*0.8;
   for i in 0..16{let a=start+i as f64*TAU/16.;let b=a+TAU/16.;let point=|v:f64,w:f64|c.point(v.cos()*w,y+0.2*(v*2.).sin(),v.sin()*w);
    quad(q,point(a,r-0.18),point(a,r+0.18),point(b,r+0.18),point(b,r-0.18),alpha(if j==1{glow}else{core},0.5*fading));}}
 }
 Kind::Lightning|Kind::Serpent=>{
  for j in 0..3{let mut old=c.point(0.,1.1,0.5+t*2.);
   for i in 1..=9{let s=i as f64/9.;let a=(i as f64*3.9+j as f64*2.+t*14.).sin();let p=c.point(a*(0.4+s*0.42),1.1+(a*2.+t*5.).cos()*0.65,0.5+t*2.+s*3.2);
    lines.push(WorldLine::new(old,p,alpha(core,0.85*fading),5.,WorldDepth::Tested));lines.push(WorldLine::new(old,p,alpha(glow,0.95*fading),1.8,WorldDepth::Tested));old=p;}
  }
 }
 Kind::BlackFire|Kind::Shadow=>{
  for i in 0..12{let a=i as f64*TAU/12.+t*4.;let r=0.45+t*2.6;let x=r*a.cos();let z=1.2+r*a.sin();let y=0.18+(a*3.).sin().abs()*0.5;
   let p=c.point(x,y,z);let tip=c.point(x*0.9,y+fading*(1.2+0.6*a.cos().abs()),z+0.3);
   quad(q,c.point(x-0.13,y,z),c.point(x+0.13,y,z),tip,p,alpha(core,0.72*fading));
   quad(q,c.point(x,y,z-0.12),c.point(x,y,z+0.12),tip,p,alpha(glow,0.40*fading));}
 }
 _=>{
  // Tilted crescent, growing through the sword's sweep, layered edge/core.
  let r=1.2+t*1.45;let theta=-PI*0.8+t*2.;
  for i in 0..24{let a=theta+i as f64*PI*1.35/24.;let b=a+PI*1.35/24.;let edge=|v:f64,r:f64|c.point(v.sin()*r,1.0+v.sin()*0.38,v.cos()*r);
   let width=0.16+0.38*(i as f64/24.*PI).sin();
   quad(q,edge(a,r-width),edge(a,r),edge(b,r),edge(b,r-width),alpha(core,0.58*fading));
   quad(q,edge(a,r),edge(a,r+0.055),edge(b,r+0.055),edge(b,r),alpha(glow,0.96*fading));}
 }
 }
}
#[test]fn casts_are_bounded_and_different(){
 let mut sizes=Vec::new();for n in 1..=11{let k=Kind::parse(n).unwrap();let c=Cast{kind:k,at:[3.,4.,5.],dir:[0.6,0.8]};
  let b=c.encode();assert!(Cast::decode(&b).is_some());let(mut q,mut l)=(Vec::new(),Vec::new());geom(c,0.4,&mut q,&mut l);assert!(q.len()<=50&&l.len()<=60&&q.len()+l.len()>0);sizes.push((q.len(),l.len()));}
 assert!(sizes.windows(2).any(|v|v[0]!=v[1]));assert!(Cast::decode(&[0;41]).is_none());assert!(Cast::decode(&[1;40]).is_none());
}
