//! Legendary Sword approach hooks from GPL AnnoyingLib d9aadbfe:
//! RigAnimationSpecs, RigAnimationController, RigStunCombatEvent,
//! WhiteAfterimageParticle, and CommonUtil.spawnGroundSlamFracture.
use mod_api::*;
use std::{collections::HashMap,sync::{Arc,Mutex}};
const NS:&str="annoying_villagers_nclr";
const PAYLOAD:&str="annoying_villagers_nclr:legendary_afterimage_v1";
const LIMIT:usize=64;
const LIFE:i64=20;
pub fn invulnerable(code:u16)->bool{matches!(code,62|159|210|211|233|249|super::rig_combo::NULL_JUMP|super::rig_combo::WOOPIE_FLY)||super::rig_combo::obsidian_ultimate(code)||super::rig_combo::elite_ult(code)}
pub fn ghost_frame(code:u16,age:u64)->bool{
 match code{210=>matches!(age,3|5|7|9|11),211=>matches!(age,3|5|7|9|11|13|15|17),super::rig_combo::HACKER_ULT=>matches!(age,0|7|17|27|37),_=>false}
}
pub fn slam_frame(code:u16,age:u64)->bool{code==211&&age==18}
// Authored heavy weapon ground-slam hooks, including the original extra
// greatsword attack. Particle geometry remains the existing SDK adaptation.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct HeavySlam{pub offset:f64,pub particle_radius:f64,pub count:i32,pub spread:f64,pub fracture_radius:f64}
pub fn heavy_slam_frame(code:u16,age:u64)->Option<HeavySlam>{
 match (code,age){
  (super::rig_combo::SLEDGE_ULT,20)=>Some(HeavySlam{offset:1.6,particle_radius:0.9,count:48,spread:0.8,fracture_radius:2.5}),
  (28,11)|(80,16)|(93,7)|(105,9)|(104,18)|(197,12)|(198,18)|(199,18)|(250,23)|(111,10)|(111,17)|(111,28)=>Some(HeavySlam{offset:1.4,particle_radius:0.7,count:35,spread:0.7,fracture_radius:2.0}),
  (26,15)=>Some(HeavySlam{offset:1.4,particle_radius:0.7,count:35,spread:0.7,fracture_radius:1.2}),
  (19,25)=>Some(HeavySlam{offset:1.4,particle_radius:0.8,count:45,spread:0.7,fracture_radius:3.0}),
  (18,13)|(117,10)=>Some(HeavySlam{offset:1.4,particle_radius:0.8,count:45,spread:0.7,fracture_radius:2.5}),
  (75,9)|(217,18)|(227,28)=>Some(HeavySlam{offset:1.4,particle_radius:1.0,count:50,spread:1.0,fracture_radius:3.5}),
  _=>None
 }
}

pub fn ult_ring_frame(code:u16,age:u64)->bool{code==233&&age==10}
pub fn ult_awaken_frame(code:u16,age:u64)->bool{code==249&&age==11}
fn normal_damage(kind:&str)->bool{!matches!(kind,"minecraft:generic_kill"|"minecraft:out_of_world")}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
struct Identity{owner:u128,start:u64,code:u16}
fn encode(v:&Identity)->Result<Compound,AttachmentError>{
 Ok(Compound::from([("owner".into(),Tag::String(format!("{:032x}",v.owner).as_str().into())),("start".into(),Tag::Long(v.start as i64)),("code".into(),if v.code<=255{Tag::Byte(v.code as i8)}else{Tag::Int(i32::from(v.code))})]))
}
fn decode(v:&Compound)->Result<Identity,AttachmentError>{
 let owner=match v.get(&"owner".into()){Some(Tag::String(s))=>u128::from_str_radix(&s.to_string_lossy(),16).ok().filter(|u|*u!=0),_=>None}.ok_or(AttachmentError::Decode)?;
 let start=match v.get(&"start".into()){Some(Tag::Long(n)) if *n>=0=>*n as u64,_=>return Err(AttachmentError::Decode)};
 let code=match v.get(&"code".into()){Some(Tag::Byte(n))=>u16::from(*n as u8),Some(Tag::Int(n))=>u16::try_from(*n).map_err(|_|AttachmentError::Decode)?,_=>return Err(AttachmentError::Decode)};if !invulnerable(code){return Err(AttachmentError::Decode)}
 Ok(Identity{owner,start,code})
}
// A borrowed damage host cannot resolve arbitrary entity handles in WASM,
// but can read the actual victim's level-scoped attachment. The saved marker
// alone can NEVER protect a mob: an in-memory active permit must match it.
static MARK:AttachmentType<Identity>=AttachmentType{namespace:NS,name:"legendary_approach_permit_v1",default:||Identity{owner:0,start:0,code:0},codec:Some(AttachmentCodec{encode,decode}),copy_on_death:false,sync:false};
#[derive(Clone)]struct Permit{identity:Identity,kind:String,end:u64}
impl Permit{
 fn active(&self,now:u64,kind:&str,damage:&str,actual:Option<Identity>)->bool{
  normal_damage(damage)&&kind==self.kind&&now>=self.identity.start&&now<self.end&&actual==Some(self.identity)
 }
}
#[derive(Default)]struct Book{now:u64,active:HashMap<u32,Permit>}
#[derive(Default)]pub struct Protection(Mutex<Book>);
impl Protection{
 pub fn reset(&self){if let Ok(mut b)=self.0.lock(){*b=Book::default();}}
 pub fn clock(&self,now:u64){if let Ok(mut b)=self.0.lock(){b.now=now;b.active.retain(|_,p|now>=p.identity.start&&now<p.end);}}
 pub fn has(&self,id:u32)->bool{self.0.lock().is_ok_and(|b|b.active.contains_key(&id))}
 pub fn forget(&self,id:u32){if let Ok(mut b)=self.0.lock(){b.active.remove(&id);}}
 // A separate summon controller may stop only its own permit. A late
 // cancellation cannot remove another animation's immunity.
 pub fn owns(&self,h:&mut dyn ServerHost,o:EntityRef,owner:u128,start:u64,code:u16)->bool{
  let identity=Identity{owner,start,code};
  if !self.0.lock().is_ok_and(|b|b.active.get(&o.id()).is_some_and(|p|p.identity==identity&&b.now>=start&&b.now<p.end)){return false}
  o.known_uuid(h)==Some(owner)&&MARK.get_existing(h,Holder::Entity(o.id())).ok().flatten()==Some(identity)
 }
 pub fn forget_matching(&self,id:u32,owner:u128,start:u64,code:u16){
  if let Ok(mut b)=self.0.lock(){if b.active.get(&id).is_some_and(|p|p.identity==Identity{owner,start,code}){b.active.remove(&id);}}
 }
 pub fn stop_matching(&self,h:&mut dyn ServerHost,o:EntityRef,owner:u128,start:u64,code:u16){
  self.forget_matching(o.id(),owner,start,code);
  if o.known_uuid(h)!=Some(owner){return}
  let holder=Holder::Entity(o.id());let identity=Identity{owner,start,code};
  if MARK.get_existing(h,holder).ok().flatten()==Some(identity){let _=MARK.remove(h,holder);}
 }
 pub fn blocks_summon_melee(&self,h:&mut dyn LevelRandomHost,e:&LivingIncomingDamageEvent<'_>)->bool{
  if e.source.causing<=0||e.source.causing!=e.source.direct||!matches!(e.source.damage_type,"minecraft:mob_attack"|"minecraft:mob_attack_no_aggro"){return false}
  let id=e.source.causing as u32;
  if !self.0.lock().is_ok_and(|b|b.active.get(&id).is_some_and(|p|p.identity.code==159)){return false}
  self.blocks(h,e.source.causing,super::reaper_dragons::REAPER,e.source.damage_type)
 }
 pub fn stop(&self,h:&mut dyn ServerHost,o:EntityRef){
  self.forget(o.id());
  let Some(owner)=o.known_uuid(h)else{return};
  let holder=Holder::Entity(o.id());
  if MARK.get_existing(h,holder).ok().flatten().is_some_and(|v|v.owner==owner){let _=MARK.remove(h,holder);}
 }
 pub fn begin(&self,h:&mut dyn ServerHost,o:EntityRef,kind:&str,code:u16,now:u64){
  if !invulnerable(code){return}
  let Some(owner)=o.known_uuid(h).filter(|u|*u!=0)else{return};let Some(spec)=super::rig_combo::by_code(code)else{return};
  let identity=Identity{owner,start:now,code};let holder=Holder::Entity(o.id());
  if MARK.set(h,holder,identity).is_err()||MARK.get_existing(h,holder).ok().flatten()!=Some(identity){return}
  if let Ok(mut b)=self.0.lock(){
   if b.active.len()<LIMIT||b.active.contains_key(&o.id()){b.active.insert(o.id(),Permit{identity,kind:kind.into(),end:now.saturating_add(u64::from(spec.duration))});}
  }
 }
 pub fn blocks(&self,h:&mut dyn LevelRandomHost,id:i32,kind:&str,damage:&str)->bool{
  if id<=0||!normal_damage(damage){return false}
  let Some((now,p))=self.0.lock().ok().and_then(|b|b.active.get(&(id as u32)).cloned().map(|p|(b.now,p)))else{return false};
  if kind!=p.kind||now<p.identity.start||now>=p.end{return false}
  // No map lock is held across a host call (nested damage is possible).
  let actual=MARK.get_existing(h,Holder::Entity(id as u32)).ok().flatten();
  p.active(now,kind,damage,actual)
 }
}
type V=[f64;3];
#[derive(Clone,Copy,Debug,PartialEq)]
struct Ghost{code:u16,frame:u8,id:u32,uuid:u128,dim:u64,tick:i64,at:V,yaw:f32,scale:f32,slim:bool}
fn dim_hash(s:&str)->u64{s.bytes().fold(14695981039346656037u64,|h,b|(h^u64::from(b)).wrapping_mul(1099511628211))}
impl Ghost{
 fn encode(self)->Vec<u8>{
  let mut out=vec![self.code as u8,self.frame,u8::from(self.slim)];
  out.extend(self.id.to_le_bytes());out.extend(self.uuid.to_le_bytes());out.extend(self.dim.to_le_bytes());out.extend(self.tick.to_le_bytes());
  for v in self.at{out.extend(v.to_le_bytes());}out.extend(self.yaw.to_le_bytes());out.extend(self.scale.to_le_bytes());if self.code>255{out.push((self.code>>8) as u8);}out
 }
 fn decode(b:&[u8])->Option<Self>{
  let code=match b.len(){71=>u16::from(b[0]),72=>u16::from_le_bytes([b[0],b[71]]),_=>return None};
  if b[2]>1||(b.len()==72&&code!=super::rig_combo::HACKER_ULT)||!ghost_frame(code,u64::from(b[1])){return None}
  let g=Self{code,frame:b[1],slim:b[2]==1,id:u32::from_le_bytes(b[3..7].try_into().ok()?),uuid:u128::from_le_bytes(b[7..23].try_into().ok()?),dim:u64::from_le_bytes(b[23..31].try_into().ok()?),tick:i64::from_le_bytes(b[31..39].try_into().ok()?),at:std::array::from_fn(|i|f64::from_le_bytes(b[39+i*8..47+i*8].try_into().unwrap())),yaw:f32::from_le_bytes(b[63..67].try_into().ok()?),scale:f32::from_le_bytes(b[67..71].try_into().ok()?)};
  if g.id==0||g.uuid==0||g.tick<0||g.at.iter().any(|v|!v.is_finite()||v.abs()>30_000_100.)||g.at[1].abs()>4096.||!g.yaw.is_finite()||!(0.3..=4.).contains(&g.scale){return None}
  Some(g)
 }
 fn received(self,now:i64,dim:u64)->Option<i64>{
  // Same world game clock, but a client snapshot may be a few ticks behind
  // the authoritative server. Start on receipt when the stamp is slightly
  // ahead; do not make newer packets extend an existing ghost's lifetime.
  (self.dim==dim&&now.saturating_sub(self.tick)<LIFE&&self.tick.saturating_sub(now)<=LIFE).then_some(self.tick.min(now))
 }
 fn same(self,o:Self)->bool{self.uuid==o.uuid&&self.dim==o.dim&&self.tick==o.tick&&self.code==o.code&&self.frame==o.frame}
}
#[derive(Clone,Copy)]struct Snapshot{ghost:Ghost,start:i64}
impl Snapshot{fn alive(self,now:i64,dim:u64)->bool{self.ghost.dim==dim&&now>=self.start&&now-self.start<LIFE}}
#[derive(Default)]pub struct Fx{ghosts:Mutex<Vec<Snapshot>>,dust:Mutex<Option<ParticleKey>>,totem:Mutex<Option<ParticleKey>>,smoke:Mutex<Option<ParticleKey>>}
impl IPayloadHandler for Fx{
 fn handle(&self,bytes:PayloadBytes,ctx:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
  let Some(g)=Ghost::decode(&bytes.0)else{return Ok(())};
  let (Ok(p),Ok(h))=(ctx.player(),ctx.client_host())else{return Ok(())};let Some(l)=p.level(h)else{return Ok(())};let Some(now)=l.game_time(h)else{return Ok(())};let dim=dim_hash(l.dimension_id());
  let Some(start)=g.received(now,dim)else{return Ok(())};
  if !p.entity().position(h).is_some_and(|p|super::dist2(p,g.at)<=64.*64.){return Ok(())}
  if let Ok(mut v)=self.ghosts.lock(){
   v.retain(|a|a.alive(now,dim));
   if v.iter().any(|a|a.ghost.same(g)){return Ok(())}
   if v.len()>=LIMIT{v.remove(0);}
   v.push(Snapshot{ghost:g,start});
  }
  Ok(())
 }
}
impl Fx{
 pub fn register(self:&Arc<Self>,r:&mut dyn Registrar){
  r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(PAYLOAD.into()),Some(self.clone()));
  if let Ok(mut d)=self.dust.lock(){*d=Some(r.particle_key("minecraft:cloud"));}
  if let Ok(mut t)=self.totem.lock(){*t=Some(r.particle_key("minecraft:totem_of_undying"));}
  if let Ok(mut s)=self.smoke.lock(){*s=Some(r.particle_key("minecraft:large_smoke"));}
 }
 pub fn null_jump_hook(&self,h:&mut dyn ServerHost,o:EntityRef,age:u64){
  if matches!(age,7|10|11){let _=o.reset_fall_distance(h);}
  if matches!(age,1|9){let _=o.play_sound(h,"minecraft:entity.firework_rocket.blast",1.,1.);let _=o.play_sound(h,"minecraft:entity.player.attack.sweep",0.8,1.);}
  if age==11{let _=o.play_sound(h,"minecraft:entity.wither.shoot",1.,1.);let _=o.play_sound(h,"minecraft:entity.player.attack.strong",1.,1.);}
  let (Some(l),Some(at),Some(key))=(o.level(h),o.position(h),self.smoke.lock().ok().and_then(|s|*s))else{return};
  if age==9{let eye=o.eye_position(h).unwrap_or([at[0],at[1]+2.2,at[2]]);let _=l.send_particles(h,&ParticleOptions::simple(key),None,[eye[0],eye[1]+0.3,eye[2]],[0.35,0.25,0.35],0.12,24);}
  if age==11{for i in 0..16{let a=i as f64*std::f64::consts::TAU/16.;let _=l.send_particles(h,&ParticleOptions::simple(key),None,[at[0]+a.cos()*0.65,at[1]+0.15,at[2]+a.sin()*0.65],[0.18,0.1,0.18],0.12,5);}}
 }
 pub fn clear(&self){if let Ok(mut v)=self.ghosts.lock(){v.clear();}}
 pub fn ghost(&self,h:&mut dyn ServerHost,o:EntityRef,kind:&str,code:u16,age:u64,scale:f64){
  if !ghost_frame(code,age){return}
  let (Some(uuid),Some(l),Some(at),Some(yaw))=(o.known_uuid(h),o.level(h),o.position(h),o.body_yaw(h))else{return};
  let Some(tick)=l.game_time(h)else{return};
  let g=Ghost{code,frame:age as u8,id:o.id(),uuid,dim:dim_hash(l.dimension_id()),tick,at,yaw,scale:scale as f32,slim:matches!(kind,"annoying_villagers_nclr:alex"|"annoying_villagers_nclr:jev")};
  let data=g.encode();if Ghost::decode(&data).is_none(){return}
  let id=PayloadId(PAYLOAD.into());for p in h.players().server_players().into_iter().take(16){
   if p.level(h)==Some(l)&&p.entity().position(h).is_some_and(|p|super::dist2(p,at)<=48.*48.){let _=p.send_payload(h,&id,PayloadBytes(data.clone()));}
  }
 }
 pub fn start_ultimate(&self,h:&mut dyn ServerHost,o:EntityRef){
   let _=o.play_sound(h,"annoying_villagers_nclr:heavy_attack_legendary_sword",1.,1.);
   let (Some(l),Some(at))=(o.level(h),o.position(h))else{return};
   if let Some(key)=self.totem.lock().ok().and_then(|t|*t){
    let _=l.send_particles(h,&ParticleOptions::simple(key),None,at,[0.;3],0.2,15);
    if let Some(eye)=o.eye_position(h){let _=l.send_particles(h,&ParticleOptions::simple(key),None,eye,[0.;3],0.5,100);}
   }
 }
 fn impact(&self,h:&mut dyn ServerHost,o:EntityRef,impact:V,count:i32,speed:f64){
   self.impact_params(h,o,impact,count,speed,0.8,2.5);
 }
 fn impact_params(&self,h:&mut dyn ServerHost,o:EntityRef,impact:V,count:i32,speed:f64,particle_radius:f64,fracture_radius:f64){
   let Some(l)=o.level(h)else{return};let Some(surface)=super::fracture_fx::slam_surface(h,l,impact)else{return};
   let p=[impact[0],f64::from(surface[1])+1.,impact[2]];
   let _=l.play_sound(h,"minecraft:item.mace.smash_ground",p,SoundSource::Blocks,0.8,1.);
   if let Some(key)=self.dust.lock().ok().and_then(|k|*k){let _=l.send_particles(h,&ParticleOptions::simple(key),None,p,[particle_radius,0.18,particle_radius],speed,count);}
   super::fracture_fx::emit(h,o,[impact[0],f64::from(surface[1]),impact[2]],fracture_radius);
 }
 // Source CommonUtil.spawnGroundSlamFracture at the caster, not the blade.
 // No area damage: circleSlamFracture passes hurtEntities=false.
 pub fn obsidian_small_slam(&self,h:&mut dyn ServerHost,o:EntityRef,at:V){
  self.impact_params(h,o,at,25,0.05,0.55,1.5);
 }
 pub fn reaper_slam(&self,h:&mut dyn ServerHost,o:EntityRef,at:V){
  self.impact_params(h,o,at,60,0.1,1.25,5.0);
 }
 pub fn heavy_slam(&self,h:&mut dyn ServerHost,o:EntityRef,code:u16,age:u64,at:V,facing:[f64;2],scale:f64,hook:HeavySlam){
   let Some(impact)=super::rig_pose::weapon_point(code,age as f32,false,at,facing,-hook.offset)else{return};
   let impact=std::array::from_fn(|i|at[i]+(impact[i]-at[i])*scale);
   // Source custom particle interprets spread as a parameter; native cloud
   // speed is scaled down as in previous legendary dust adaptation.
   self.impact_params(h,o,impact,hook.count,hook.spread*0.1,hook.particle_radius,hook.fracture_radius);
 }
 pub fn slam(&self,h:&mut dyn ServerHost,o:EntityRef,at:V,facing:[f64;2],scale:f64){
   // Source samples RIGHT_WEAPON with local -1.5 forward offset at tick18.
   let Some(impact)=super::rig_pose::weapon_point(211,18.,false,at,facing,-1.5)else{return};
   let impact=std::array::from_fn(|i|at[i]+(impact[i]-at[i])*scale);
   self.impact(h,o,impact,45,0.07);
 }
 pub fn ult_slam(&self,h:&mut dyn ServerHost,o:EntityRef,at:V,facing:[f64;2],scale:f64)->Option<[i32;3]>{
   // Source uses distinct right weapon offsets: 2.0 for fracture, 1.5 for rings.
   let fracture=super::rig_pose::weapon_point(233,10.,false,at,facing,-2.)?;
   let ring=super::rig_pose::weapon_point(233,10.,false,at,facing,-1.5)?;
   let fracture=std::array::from_fn(|i|at[i]+(fracture[i]-at[i])*scale);
   let ring:V=std::array::from_fn(|i|at[i]+(ring[i]-at[i])*scale);
   if !ring.iter().all(|v|v.is_finite()&&v.abs()<30_000_000.){return None}
   self.impact(h,o,fracture,50,0.06);
   Some(ring.map(|v|v.floor()as i32))
 }
 pub fn draw(&self,h:&dyn ClientHost,e:&mut RenderLevelStageEvent<'_>){
  if e.stage!=RenderLevelStage::AfterLevel{return}
  let Some(l)=h.local_player().and_then(|p|p.level(h))else{return};
  let dim=dim_hash(l.dimension_id());let now=e.view.game_time;
  let mut q=Vec::new();let usage=e.draw.usage();let capacity=usage.quad_capacity.saturating_sub(usage.quads)as usize;
  if let Ok(mut v)=self.ghosts.lock(){
   v.retain(|g|g.alive(now,dim));
   // A snapshot is immutable: all ten articulated cuboids stay at the original
   // position, orientation and source frame, fading linearly for 20 ticks.
   for snapshot in v.iter().rev().filter(|g|super::dist2(g.ghost.at,e.view.camera)<=48.*48.){
    let g=snapshot.ghost;
    if capacity.saturating_sub(q.len())<60{break}
    let fade=(1.-((now-snapshot.start)as f64+f64::from(e.view.partial_tick))/LIFE as f64).clamp(0.,1.);
    let color=((fade*255.)as u32)<<24|0xffffff;
    if let Some(cubes)=super::rig_pose::ghost_cubes(g.code,f32::from(g.frame),g.at,f64::from(g.yaw),f64::from(g.scale),g.slim){
     for c in cubes{for indices in [[0,1,3,2],[4,6,7,5],[0,4,5,1],[2,3,7,6],[0,2,6,4],[1,5,7,3]]{
      q.push(WorldQuad::new(indices.map(|i|c[i]),color,WorldDepth::Tested));
     }}
    }
   }
  }
  if !q.is_empty(){let _=e.draw.quads(&q);}
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn source_timing_and_permit_identity(){
  assert_eq!((0..54).filter(|t|ghost_frame(210,*t)).collect::<Vec<_>>(),[3,5,7,9,11]);
  assert_eq!((0..54).filter(|t|ghost_frame(211,*t)).collect::<Vec<_>>(),[3,5,7,9,11,13,15,17]);assert!(slam_frame(211,18));assert!(!slam_frame(210,18));
   assert_eq!((0..45).filter(|t|ult_ring_frame(233,*t)).collect::<Vec<_>>(),[10]);
   assert_eq!((0..45).filter(|t|ult_awaken_frame(249,*t)).collect::<Vec<_>>(),[11]);
   assert!(invulnerable(233)&&invulnerable(249));assert!(!invulnerable(178)&&!invulnerable(232));
  let identity=Identity{owner:128,start:100,code:211};
  let p=Permit{identity,kind:"mob".into(),end:153};
  assert_eq!(decode(&encode(&identity).unwrap()),Ok(identity));
  assert!(p.active(100,"mob","minecraft:fall",Some(identity)));
  assert!(p.active(152,"mob","minecraft:player_attack",Some(identity)));
  assert!(!p.active(153,"mob","minecraft:player_attack",Some(identity)));
  assert!(!p.active(99,"mob","minecraft:player_attack",Some(identity)));
  assert!(!p.active(100,"different","minecraft:player_attack",Some(identity)));
  assert!(!p.active(100,"mob","minecraft:generic_kill",Some(identity)));
  assert!(!p.active(100,"mob","minecraft:out_of_world",Some(identity)));
  assert!(!p.active(100,"mob","minecraft:player_attack",None));
  assert!(!p.active(100,"mob","minecraft:player_attack",Some(Identity{owner:129,..identity})));
 }
 #[derive(Default)]struct HitStore{values:HashMap<u32,Attachments>}
 impl AttachmentHost for HitStore{
  fn attachments(&mut self,holder:Holder,_:AttachmentAccess)->Result<&mut Attachments,AttachmentError>{
   match holder{Holder::Entity(id)=>self.values.get_mut(&id).ok_or(AttachmentError::MissingHolder),_=>Err(AttachmentError::MissingHolder)}
  }
 }
 impl LevelHost for HitStore{}
 impl LevelRandomHost for HitStore{fn attachments(&mut self)->&mut dyn AttachmentStore{self}}
 #[test]fn hit_host_reads_scoped_marker_and_lifecycle_revokes(){
  let identity=Identity{owner:128,start:100,code:210};let g=Protection::default();
  let mut h=HitStore::default();h.values.insert(8,Attachments::default());h.values.insert(9,Attachments::default());
  g.clock(100);g.0.lock().unwrap().active.insert(8,Permit{identity,kind:"mob".into(),end:125});
  assert!(!g.blocks(&mut h,8,"mob","minecraft:fall"));
  MARK.set(&mut h,Holder::Entity(8),identity).unwrap();
  assert!(g.blocks(&mut h,8,"mob","minecraft:fall"));
  MARK.set(&mut h,Holder::Entity(9),identity).unwrap();
  assert!(!g.blocks(&mut h,9,"mob","minecraft:fall"));
  g.forget(8);assert!(!g.blocks(&mut h,8,"mob","minecraft:fall"));
  g.0.lock().unwrap().active.insert(8,Permit{identity,kind:"mob".into(),end:125});
  h.values.insert(8,Attachments::default());assert!(!g.blocks(&mut h,8,"mob","minecraft:fall"));
  MARK.set(&mut h,Holder::Entity(8),identity).unwrap();g.clock(125);assert!(!g.blocks(&mut h,8,"mob","minecraft:fall"));
 }
 #[test]fn summon_protection_releases_only_matching_cast(){
  let identity=Identity{owner:128,start:100,code:159};
  assert_eq!(decode(&encode(&identity).unwrap()),Ok(identity));
  let g=Protection::default();let mut h=HitStore::default();h.values.insert(8,Attachments::default());
  MARK.set(&mut h,Holder::Entity(8),identity).unwrap();
  g.clock(100);g.0.lock().unwrap().active.insert(8,Permit{identity,kind:super::super::reaper_dragons::REAPER.into(),end:158});
  let k=super::super::reaper_dragons::REAPER;
  assert!(g.blocks(&mut h,8,k,"minecraft:player_attack"));
  assert!(!g.blocks(&mut h,8,k,"minecraft:generic_kill"));
  g.forget_matching(8,128,99,159);assert!(g.has(8));
  g.forget_matching(8,129,100,159);assert!(g.has(8));
  g.forget_matching(8,128,100,210);assert!(g.has(8));
  g.clock(157);assert!(g.blocks(&mut h,8,k,"minecraft:player_attack"));
  g.forget_matching(8,128,100,159);assert!(!g.blocks(&mut h,8,k,"minecraft:player_attack"));
  g.0.lock().unwrap().active.insert(8,Permit{identity,kind:k.into(),end:158});
  g.clock(158);assert!(!g.blocks(&mut h,8,k,"minecraft:player_attack"));
 }
 #[test]fn ghost_wire_frame_identity_and_expiry(){
  let g=Ghost{code:211,frame:17,id:8,uuid:3,dim:5,tick:100,at:[0.,64.,0.],yaw:90.,scale:1.,slim:false};
  assert_eq!(Ghost::decode(&g.encode()),Some(g));assert_eq!(g.received(119,5),Some(100));assert_eq!(g.received(120,5),None);assert_eq!(g.received(99,5),Some(99));assert_eq!(g.received(79,5),None);assert_eq!(g.received(101,6),None);let s=Snapshot{ghost:g,start:99};assert!(s.alive(118,5));assert!(!s.alive(119,5));
  assert!(g.same(g));assert!(!g.same(Ghost{tick:101,..g}));
  assert!(Ghost::decode(&Ghost{frame:18,..g}.encode()).is_none());assert!(Ghost::decode(&Ghost{uuid:0,..g}.encode()).is_none());assert!(Ghost::decode(&Ghost{scale:f32::NAN,..g}.encode()).is_none());
 }
}

#[test]fn authored_heavy_slam_hooks_exact_frames_radii_and_actual_pose(){
 let expected=[(104,18,2.),(197,12,2.),(198,18,2.),(199,18,2.),(227,28,3.5)];
 for (code,age,radius) in expected{
  let hook=heavy_slam_frame(code,age).unwrap();assert_eq!(hook.offset,1.4);assert_eq!(hook.fracture_radius,radius);
  assert_eq!(hook.count,if code==227{50}else{35});assert!(heavy_slam_frame(code,age-1).is_none()&&heavy_slam_frame(code,age+1).is_none());
  let spec=super::rig_combo::by_code(code).unwrap();assert!(age<u64::from(spec.duration)&&age<=u64::from(spec.release()));
  let point=super::rig_pose::weapon_point(code,age as f32,false,[10.,70.,-8.],[0.,1.],-hook.offset).unwrap();
  assert!(point.iter().all(|p|p.is_finite()));
 }
 assert!(heavy_slam_frame(226,28).is_none());assert!(heavy_slam_frame(211,18).is_none());
}

#[test]fn greatsword_extra_slam_is_one_source_frame(){
 let frames:Vec<_>=(0..50).filter(|age|heavy_slam_frame(250,*age).is_some()).collect();
 assert_eq!(frames,[23]);let hook=heavy_slam_frame(250,23).unwrap();
 assert_eq!((hook.count,hook.fracture_radius),(35,2.0));
 assert!(super::rig_pose::weapon_point(250,23.,false,[0.;3],[0.,1.],-hook.offset).unwrap().iter().all(|p|p.is_finite()));
}

#[test]fn aegis_extra_permit_and_jump_slam_are_source_timed(){
 assert!(invulnerable(62));let identity=Identity{owner:42,start:100,code:62};assert_eq!(decode(&encode(&identity).unwrap()),Ok(identity));
 let p=Permit{identity,kind:"aegis".into(),end:133};assert!(p.active(132,"aegis","minecraft:mob_attack",Some(identity)));assert!(!p.active(133,"aegis","minecraft:mob_attack",Some(identity)));assert!(!p.active(110,"aegis","minecraft:generic_kill",Some(identity)));
 assert_eq!((0..70).filter(|t|heavy_slam_frame(217,*t).is_some()).collect::<Vec<_>>(),[18]);let h=heavy_slam_frame(217,18).unwrap();assert_eq!((h.count,h.fracture_radius),(50,3.5));
}
#[test]fn extended_null_jump_immunity_attachment_preserves_legacy_bytes(){
 let old=Identity{owner:42,start:100,code:62};let extended=Identity{code:261,..old};
 let a=encode(&old).unwrap();let b=encode(&extended).unwrap();
 assert_eq!(a.get(&"code".into()),Some(&Tag::Byte(62)));
 assert_eq!(b.get(&"code".into()),Some(&Tag::Int(261)));
 assert_eq!(decode(&a),Ok(old));assert_eq!(decode(&b),Ok(extended));
 let p=Permit{identity:extended,kind:super::null_weapons::NULL.into(),end:130};
 assert!(p.active(129,super::null_weapons::NULL,"minecraft:mob_attack",Some(extended)));
 assert!(!p.active(130,super::null_weapons::NULL,"minecraft:mob_attack",Some(extended)));
}

#[test]fn hacker_ghost_wire_extended_and_original_unchanged(){
 let code=super::rig_combo::HACKER_ULT;
 assert_eq!((0..48).filter(|t|ghost_frame(code,*t)).collect::<Vec<_>>(),[0,7,17,27,37]);
 let old=Ghost{code:210,frame:3,id:8,uuid:3,dim:5,tick:100,at:[0.,64.,0.],yaw:90.,scale:1.,slim:false};
 assert_eq!(old.encode().len(),71);assert_eq!(Ghost::decode(&old.encode()),Some(old));
 for frame in [0,7,17,27,37]{
  let g=Ghost{code,frame,..old};let wire=g.encode();
  assert_eq!(wire.len(),72);assert_eq!(wire[0],27);assert_eq!(wire[71],1);assert_eq!(Ghost::decode(&wire),Some(g));
  assert!(Ghost::decode(&wire[..71]).is_none());
 }
 assert!(Ghost::decode(&Ghost{code,frame:8,..old}.encode()).is_none());
 let mut bad=old.encode();bad.push(0);assert!(Ghost::decode(&bad).is_none());
}

#[test]fn obsidian_ultimate_permits_are_identity_bound_and_expire_at_source_duration(){
 for (code,duration) in [(292,51),(293,26),(294,30)]{
  let id=Identity{owner:42,start:100,code};
  assert_eq!(decode(&encode(&id).unwrap()),Ok(id));
  let p=Permit{identity:id,kind:"npc".into(),end:100+duration};
  assert!(p.active(100+duration-1,"npc","minecraft:mob_attack",Some(id)));
  assert!(!p.active(100+duration,"npc","minecraft:mob_attack",Some(id)));
  assert!(!p.active(101,"npc","minecraft:mob_attack",Some(Identity{owner:43,..id})));
  assert!(!p.active(101,"npc","minecraft:generic_kill",Some(id)));
 }
}
