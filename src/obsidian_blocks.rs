//! Real temporary Herobrine obsidian blocks. The native scheduled block tick
//! survives chunk saves, and only removes its own still-present kind after
//! 25 ticks. Combat placement uses empty blocks exclusively.
use mod_api::*;
use std::{collections::HashMap,sync::{Arc,Mutex}};
pub const IDS:[&str;6]=["annoying_villagers_nclr:obsidian","annoying_villagers_nclr:crying_obsidian","annoying_villagers_nclr:shadow_obsidian","annoying_villagers_nclr:shadow_obsidian_short_pillar","annoying_villagers_nclr:shadow_obsidian_middle_pillar","annoying_villagers_nclr:shadow_obsidian_long_pillar"];
const LIFE:i32=25;
fn actual_overlap(bb:[[f64;3];2],pos:[i32;3])->bool{(0..3).all(|i|bb[0][i].is_finite()&&bb[1][i].is_finite()&&bb[0][i]<bb[1][i]&&bb[0][i]<f64::from(pos[i])+1.&&bb[1][i]>f64::from(pos[i]))}
#[derive(Clone,Copy)]
struct Owner{id:u32,uuid:u128}
#[derive(Clone)]
struct Live{level:LevelRef,pos:[i32;3],kind:usize,owner:Owner,until:i64,rig:bool}
type State=Arc<Mutex<Vec<Live>>>;
const MAX_PENDING:usize=128;
const MAX_SHOTS:usize=32;
const SHOT_LIFE:u64=400;
const RIG_PROJECTILES:[&str;4]=["annoying_villagers_nclr:rig_obsidian_projectile","annoying_villagers_nclr:rig_shadow_obsidian_projectile","annoying_villagers_nclr:rig_obsidian_pillar_projectile","annoying_villagers_nclr:rig_obsidian_middle_pillar_projectile"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Material{Obsidian,Shadow,Pillar,Middle}
impl Material{
 fn of(id:&str)->Option<Self>{match id{"annoying_villagers_nclr:obsidian_weapon"=>Some(Self::Obsidian),"annoying_villagers_nclr:shadow_obsidian_weapon"=>Some(Self::Shadow),"annoying_villagers_nclr:shadow_obsidian_pillar"=>Some(Self::Pillar),_=>None}}
 fn fist(self)->usize{match self{Self::Obsidian=>0,Self::Shadow=>2,Self::Pillar=>3,Self::Middle=>4}}
 fn carried(self)->usize{match self{Self::Obsidian=>0,Self::Shadow=>2,Self::Pillar=>5,Self::Middle=>4}}
 fn shot(self)->&'static str{RIG_PROJECTILES[self as usize]}
 fn from_shot(id:&str)->Option<Self>{match id{v if v==RIG_PROJECTILES[0]=>Some(Self::Obsidian),v if v==RIG_PROJECTILES[1]=>Some(Self::Shadow),v if v==RIG_PROJECTILES[2]=>Some(Self::Pillar),v if v==RIG_PROJECTILES[3]=>Some(Self::Middle),_=>None}}
 fn damage(self)->f32{if matches!(self,Self::Pillar|Self::Middle){2.}else{10.}}
}
fn action_material(main:&str,code:u16)->Option<Material>{
 if main=="annoying_villagers_nclr:shadow_obsidian_sword"{
  if matches!(code,super::rig_combo::OBSIDIAN_EXTRA|super::rig_combo::DUAL_OBSIDIAN_EXTRA){Some(Material::Middle)}
  else if matches!(code,234|235|super::rig_combo::OBSIDIAN_ULT1|super::rig_combo::OBSIDIAN_WALL){Some(Material::Pillar)}
  else{None}
 }else{Material::of(main)}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum FistHook{Hand{left:bool,count:u8},Column,Arc,Projectile,SmallCross,HandProjectile,OffhandProjectile,Wall,PillarAtTarget,Cube,Cross,LongCircle}
pub fn fist_hook(code:u16,age:u64)->Option<FistHook>{match(code,age){
 (64,4)=>Some(FistHook::Hand{left:true,count:2}),(65,4)=>Some(FistHook::Hand{left:false,count:2}),
 (66,5)=>Some(FistHook::Hand{left:true,count:3}),(67,10)=>Some(FistHook::Column),(68,12)=>Some(FistHook::Arc),
 (super::rig_combo::FIST_EXTRA,14)=>Some(FistHook::Projectile),
 (super::rig_combo::OBSIDIAN_DASH,3)=>Some(FistHook::Hand{left:true,count:6}),
 (super::rig_combo::OBSIDIAN_JUMP,10)=>Some(FistHook::SmallCross),
 (super::rig_combo::OBSIDIAN_EXTRA,12)=>Some(FistHook::HandProjectile),
 (super::rig_combo::OBSIDIAN_WALL,4)=>Some(FistHook::Wall),
 (super::rig_combo::OBSIDIAN_ULT1,2)=>Some(FistHook::PillarAtTarget),
 (super::rig_combo::OBSIDIAN_ULT2,13)=>Some(FistHook::Cube),
 (super::rig_combo::OBSIDIAN_EXTRA_ULT,10)=>Some(FistHook::Cross),_=>None}}
pub fn sword_hook(style:super::rig_combo::Style,code:u16,age:u64)->Option<FistHook>{
 use super::rig_combo::Style;
 match (style,code,age){
  (Style::Obsidian,super::rig_combo::OBSIDIAN_EXTRA,12)=>Some(FistHook::HandProjectile),
  (Style::DualObsidian,super::rig_combo::DUAL_OBSIDIAN_EXTRA,16)=>Some(FistHook::OffhandProjectile),
  (Style::Obsidian|Style::DualObsidian,super::rig_combo::OBSIDIAN_ULT1,2)=>Some(FistHook::PillarAtTarget),
  (Style::Obsidian|Style::DualObsidian,super::rig_combo::OBSIDIAN_WALL,4)|(Style::Obsidian,234,10|17|28)=>Some(FistHook::Wall),
  (Style::DualObsidian,235,25)=>Some(FistHook::LongCircle),_=>None
 }
}
pub fn sword_slam_offset(style:super::rig_combo::Style,code:u16,age:u64)->Option<f64>{
 use super::rig_combo::Style;
 match (style,code,age){
  (Style::Obsidian,213,11)|(Style::DualObsidian,157,18)|(Style::DualObsidian,214,9)|(Style::DualObsidian,215,8)|(Style::DualObsidian,235,25)=>Some(1.),
  (Style::Obsidian,234,10|17|28)=>Some(1.4),_=>None
 }
}
pub fn sword_slam_position(at:[f64;3],look:[f64;3],yaw:f32,offset:f64)->Option<[f64;3]>{
 let f=flat(look,yaw)?;let p=[at[0]+f[0]*offset,at[1],at[2]+f[1]*offset];
 p.iter().all(|v|v.is_finite()).then_some(p)
}
#[derive(Clone,Copy,Debug,PartialEq)]
enum PendingPos{Fixed([i32;3]),Arc([i32;2]),EyeOffset([i32;3]),LineStart,Ground([i32;2])}
impl PendingPos{
 fn resolve(self,y:f64)->Option<[i32;3]>{match self{Self::Fixed(p)=>Some(p),Self::Arc([x,z])=>Some([x,cell(y+1.01)?,z]),Self::EyeOffset(_)|Self::LineStart|Self::Ground(_)=>None}}
 fn resolve_eye(self,eye:[f64;3])->Option<[i32;3]>{let Self::EyeOffset(offset)=self else{return None};pos(std::array::from_fn(|i|eye[i]+f64::from(offset[i])))}
}
#[derive(Clone,Copy)]struct Pending{level:LevelRef,owner:Owner,due:u64,kind:usize,pos:PendingPos}
#[derive(Clone,Copy)]struct Shot{uuid:u128,owner:Owner,level:LevelRef,material:Material,until:u64,last_hit:Option<(u32,u64)>}
#[derive(Default)]pub struct ObsidianBlocks{active:State,watch:Mutex<(u64,u64)>,pending:Mutex<Vec<Pending>>,shots:Mutex<HashMap<u32,Shot>>,loaded:Mutex<Vec<u32>>,stuns:Mutex<Vec<(u32,u128,LevelRef)>>,render_keys:Mutex<Option<[BlockKey;4]>>}
fn cell(v:f64)->Option<i32>{(v.is_finite()&&v.floor()>=i32::MIN as f64&&v.floor()<=i32::MAX as f64).then(||v.floor() as i32)}
fn pos(p:[f64;3])->Option<[i32;3]>{Some([cell(p[0])?,cell(p[1])?,cell(p[2])?])}
fn flat(v:[f64;3],yaw:f32)->Option<[f64;2]>{
 let n=v[0].hypot(v[2]);if !n.is_finite(){return None}
 if n*n>=1e-6{Some([v[0]/n,v[2]/n])}else if yaw.is_finite(){
  // Minecraft getDirection snaps the yaw to the nearest cardinal.
  Some(match (f64::from(yaw)/90.+0.5).floor().rem_euclid(4.) as u8{0=>[0.,1.],1=>[-1.,0.],2=>[0.,-1.],_=>[1.,0.]})
 }else{None}
}
fn geometry(hook:FistHook,at:[f64;3],hand:Option<[f64;3]>,f:[f64;2])->Option<Vec<(u64,PendingPos)>>{
 let mut out=Vec::new();
 match hook{
 FistHook::Hand{count,..}=>{let hand=hand?;let y=cell(hand[1])?;for i in 1..=count{let v=f64::from(i);out.push((u64::from(i),PendingPos::Fixed([cell(hand[0]+f[0]*v)?,y,cell(hand[2]+f[1]*v)?])))}},
 FistHook::Column=>{let base=pos([at[0]+f[0]*2.5,at[1]+0.01,at[2]+f[1]*2.5])?;for i in 0..3{out.push((i as u64+1,PendingPos::Fixed([base[0],base[1].checked_add(i)?,base[2]])))}},
 FistHook::Arc=>{for(i,[side,d])in [[-2.,2.],[-1.,3.],[0.,3.5],[1.,3.],[2.,2.]].into_iter().enumerate(){out.push((i as u64+1,PendingPos::Arc([cell(at[0]-f[1]*side+f[0]*d)?,cell(at[2]+f[0]*side+f[1]*d)?])))}},
 FistHook::Projectile|FistHook::SmallCross|FistHook::HandProjectile|FistHook::OffhandProjectile|FistHook::Wall|FistHook::PillarAtTarget|FistHook::Cube|FistHook::Cross|FistHook::LongCircle=>return None
 }Some(out)
}
// Original small cross takes the caster's actual eye position after two ticks.
fn small_cross(kind:Material)->Vec<(u64,PendingPos)>{
 let mut out=Vec::new();
 for (x,z) in [(0,3),(0,-3),(3,0),(-3,0)]{for y in -1..=if kind==Material::Pillar{-1}else{0}{out.push((2,PendingPos::EyeOffset([x,y,z])))}}
 out
}
// Minecraft Mth uses a 65536-entry float sine table. Compute the exact
// table entry directly for these 50 points rather than allocate a table.
fn mth_sin(v:f32,cos:bool)->f32{
 let n=((v*10430.378+if cos{16384.}else{0.})as i32)&65535;
 (f64::from(n)*std::f64::consts::TAU/65536.).sin()as f32
}
fn long_circle(at:[f64;3])->Option<Vec<(u64,PendingPos)>>{
 let center=[cell(at[0])?,cell(at[2])?];let mut out=Vec::with_capacity(50);
 for (delay,points,radius,divisor) in [(0,6,2.5,5.),(2,11,3.5,10.),(4,14,4.5,20.),(6,19,5.5,25.)]{
  let offset=(std::f64::consts::TAU/divisor)as f32;
  for k in 0..points{
   let a=k as f32*(std::f32::consts::PI*2./points as f32)+offset;
   let x=cell(f64::from(center[0])+f64::from(mth_sin(a,true))*radius)?;
   let z=cell(f64::from(center[1])+f64::from(mth_sin(a,false))*radius)?;
   out.push((delay,PendingPos::Ground([x,z])));
  }
 }Some(out)
}
fn ring_ground(h:&dyn ServerHost,l:LevelRef,[x,z]:[i32;2])->Option<[i32;3]>{
 // Native motion-blocking-no-leaves returns the first free Y, with no
 // chunk load. The original takes height-1 and moves up if not replaceable.
 let chunk=l.chunk_ref(h,[x.div_euclid(16),z.div_euclid(16)])?;
 if !chunk.loaded(h){return None}
 let heights=chunk.heightmap(h,Heightmap::MotionBlockingNoLeaves)?;
 if heights.len()!=256{return None}
 let y=i32::from(heights[(x.rem_euclid(16)+16*z.rem_euclid(16))as usize]);
 let mut p=[x,y.checked_sub(1)?,z];
 let state=l.block_state(h,p)?;
 if !h.block_states().replaceable(state)?{p[1]=y;}
 // place_rig still only accepts actual air. Never destroy water/terrain.
 Some(p)
}
fn unit(v:[f64;3])->Option<[f64;3]>{let n=v[0].hypot(v[1]).hypot(v[2]);(n.is_finite()&&n>1e-6).then(||v.map(|x|x/n))}
fn cross3(a:[f64;3],b:[f64;3])->[f64;3]{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
fn basis(look:[f64;3],fallback:[f64;3])->Option<[[f64;3];3]>{
 let f=unit(look)?;let side=cross3(f,[0.,1.,0.]);let left=if side[0].hypot(side[2])<1e-3{fallback}else{unit(side)?};
 Some([f,left,unit(cross3(left,f))?])
}
fn local(eye:[f64;3],b:[[f64;3];3],x:f64,y:f64,z:f64)->Option<[i32;3]>{pos(std::array::from_fn(|i|eye[i]+b[1][i]*x+b[2][i]*y+b[0][i]*z))}
fn wall_cube(at:[f64;3],f:[f64;2],cube:bool)->Option<Vec<(u64,PendingPos)>>{
 let mut out=Vec::new();
 for depth in 0..if cube{3}else{1}{for y in 0..3{for side in -1..=1{
  let d=f64::from(depth)+if cube{2.}else{3.};let side=f64::from(side);
  let p=pos([at[0]+f[0]*d-f[1]*side,at[1]+f64::from(y)+if cube{0.01}else{0.},at[2]+f[1]*d+f[0]*side])?;
  out.push((0,PendingPos::Fixed(p)));
 }}}
 Some(out)
}
fn pillar_wall(eye:[f64;3],look:[f64;3],f:[f64;2])->Option<Vec<(u64,PendingPos)>>{
 let b=basis(look,[f[1],0.,-f[0]])?;let mut out=Vec::new();
 for (d,w) in [(2,2),(3,1)]{for x in -w..=w{out.push((0,PendingPos::Fixed(local(eye,b,f64::from(x),-1.,f64::from(d))?)));}}
 Some(out)
}
fn wide_pillars(eye:[f64;3],f:[f64;2])->Option<Vec<(u64,PendingPos)>>{
 let b=[[f[0],0.,f[1]],[-f[1],0.,f[0]],[0.,1.,0.]];let mut out=Vec::new();
 for depth in 0..5{for x in -(4-depth)..=4-depth{out.push((2+depth as u64,PendingPos::Fixed(local(eye,b,f64::from(x),-1.,f64::from(depth+2))?)));}}
 Some(out)
}
fn target_pillar(base:[f64;3])->Option<Vec<(u64,PendingPos)>>{
 let p=pos([base[0],base[1]+0.01,base[2]])?;
 (0..12).map(|i|Some((i as u64+1,PendingPos::Fixed([p[0],p[1].checked_add(i)?,p[2]])))).collect()
}
fn forward_pillars(eye:[f64;3],look:[f64;3])->Option<Vec<(u64,PendingPos)>>{
 // Capture eye and full pitch at the first actual delayed task, not cast time.
 let b=basis(look,[1.,0.,0.])?;let mut out=Vec::new();
 for (delay,start,end) in [(0,1,1),(1,2,3),(2,4,5),(3,6,7),(4,8,9),(5,10,11),(6,12,13),(7,14,15),(8,16,17),(9,18,25)]{
  for z in start..=end{out.push((delay,PendingPos::Fixed(local(eye,b,0.,-1.,f64::from(z))?)));}
 }
 Some(out)
}
fn full_cross()->Vec<(u64,PendingPos)>{
 let mut out=Vec::new();
 for (d,low,high) in [(3,2,4),(5,6,8),(7,6,8)]{for (x,z) in [(0,d),(0,-d),(d,0),(-d,0)]{
  for y in -1..=1{out.push((low,PendingPos::EyeOffset([x,y,z])));}
  out.push((high,PendingPos::EyeOffset([x,2,z])));
 }}
 out
}
fn air(name:Option<&str>)->bool{matches!(name,Some("minecraft:air"|"minecraft:cave_air"|"minecraft:void_air"))}
fn live_owner(h:&dyn ServerHost,o:Owner,l:LevelRef)->Option<EntityRef>{h.entity(o.id).filter(|e|e.known_uuid(h)==Some(o.uuid)&&e.is_alive(h)==Some(true)&&e.level(h)==Some(l))}

struct Temporary{kind:usize,active:State}
struct RigShotRenderer(BlockKey);
fn rotation_rates(id:u32)->[f32;3]{
 // The original stores three independent random velocities in [-5,5).
 // Derive all three from the native network ID so all viewers agree and
 // do not require a new replicated custom-data field.
 let mut x=id as u64^0x9e3779b97f4a7c15;
 std::array::from_fn(|_|{x=x.wrapping_add(0x9e3779b97f4a7c15);let mut z=x;z=(z^(z>>30)).wrapping_mul(0xbf58476d1ce4e5b9);z=(z^(z>>27)).wrapping_mul(0x94d049bb133111eb);z^=z>>31;((z>>40)as f32/16777216.-0.5)*10.})
}
impl EntityRenderer for RigShotRenderer{
 fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
  if !e.age.is_finite(){return Err("invalid projectile age".into())}
  d.push();d.translate([-0.5;3]);let v=rotation_rates(e.id);
  for (axis,rate) in [[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]].into_iter().zip(v){d.rotate_about(axis,rate*e.age,[0.;3]);}
  let ok=d.block(self.0,&[]);d.pop();
  if ok{Ok(())}else{Err("carried obsidian model unavailable".into())}
 }
}
fn owner(h:&mut dyn ServerHost,e:EntityRef)->Option<Owner>{Some(Owner{id:e.id(),uuid:e.uuid(h)?})}
fn remember(active:&State,h:&mut dyn ServerHost,l:LevelRef,pos:[i32;3],r:usize,e:EntityRef,rig:bool){let (Some(o),Some(now))=(owner(h,e),l.game_time(h))else{return;};if let Ok(mut s)=active.lock(){s.retain(|b|b.level!=l||b.pos!=pos);if s.len()<128{s.push(Live{level:l,pos,kind:r,owner:o,until:now+i64::from(LIFE),rig});}}}
#[mod_api::horizon_part]
impl BlockPart for Temporary{
    fn on_place(&self,level:&mut dyn LevelWriteHost,e:&mut OnPlaceEvent)->Flow{
        let pos=[e.pos.x,e.pos.y,e.pos.z];if !level.schedule_block_tick(pos,e.state.block(),LIFE){let _=level.remove_block(pos,false);}Flow::Cancel
    }
    fn tick_block(&self,level:&mut dyn LevelWriteHost,e:&mut TickBlockEvent)->Flow{
        let pos=[e.pos.x,e.pos.y,e.pos.z];if level.block_state(pos).is_some_and(|s|s.block()==e.state.block()){
            let _=level.remove_block(pos,false);
            level.play_sound("minecraft:entity.item.pickup",[f64::from(pos[0])+0.5,f64::from(pos[1])+0.5,f64::from(pos[2])+0.5],4,0.45,0.8);
        }Flow::Cancel
    }
    fn set_placed_by(&self,h:&mut dyn ServerHost,e:&mut SetPlacedByEvent<'_>){if let Some(o)=e.placer{remember(&self.active,h,e.level,e.pos,self.kind,o,false);}}
}
impl ObsidianBlocks{
    pub fn register(&self,r:&mut dyn Registrar){
        let keys=IDS.map(|id|r.block_key(id));for (kind,key) in keys.iter().copied().enumerate(){r.block_part(key,Temporary{kind,active:self.active.clone()});}
        if let Ok(mut v)=self.render_keys.lock(){*v=Some([keys[0],keys[2],keys[5],keys[4]]);}
    }
    pub fn renderers(&self,event:&mut RegisterEntityRenderersEvent<'_>){
        if let Some(keys)=self.render_keys.lock().ok().and_then(|v|*v){
            for (id,key) in RIG_PROJECTILES.into_iter().zip(keys){event.renderers.register(id.to_owned(),Arc::new(RigShotRenderer(key)));}
        }
    }
    pub fn reset(&self){if let Ok(mut a)=self.active.lock(){a.clear();}if let Ok(mut w)=self.watch.lock(){*w=(0,0);}if let Ok(mut v)=self.pending.lock(){v.clear()}if let Ok(mut v)=self.shots.lock(){v.clear()}if let Ok(mut v)=self.loaded.lock(){v.clear()}if let Ok(mut v)=self.stuns.lock(){v.clear()}}
    fn place_rig(&self,h:&mut dyn ServerHost,l:LevelRef,p:[i32;3],kind:usize,o:EntityRef)->bool{
        // Original canBeReplaced / breakable blocks include terrain and liquid.
        // This port's temporary block has no original persisted liquid state:
        // do not destroy real blocks or sources until that lifecycle is supported.
        if !l.is_loaded(h,p)||!self.active.lock().is_ok_and(|a|a.len()<128){return false}
        let Some(old)=l.block_state(h,p)else{return false};if !air(h.block_states().name(old.block()).ok()){return false}
        let Some(k)=h.block_key(IDS[kind])else{return false};let Ok(state)=BlockState::of(&h.block_states(),k,&[])else{return false};
        if l.set_block(h,p,state,BlockUpdateFlags::NEIGHBORS|BlockUpdateFlags::CLIENTS).ok()!=Some(true){return false}
        remember(&self.active,h,l,p,kind,o,true);true
    }
    pub fn fist(&self,h:&mut dyn ServerHost,o:EntityRef,target:EntityRef,main:&str,code:u16,at:[f64;3],facing:[f64;2],scale:f64,hook:FistHook,tick:u64,fx:&super::rig_legendary::Fx){
        let material=action_material(main,code);
        let (Some(m),Some(owner),Some(level),Some(look))=(material,owner(h,o),o.level(h),o.view_vector(h))else{return};
        if o.is_alive(h)!=Some(true){return}
        use super::rig_pose::Anchor;
        if matches!(hook,FistHook::Projectile|FistHook::HandProjectile|FistHook::OffhandProjectile){
            let (frame,anchor)=match hook{FistHook::Projectile=>(14.,Anchor::RightLowerLeg),FistHook::OffhandProjectile=>(16.,Anchor::LeftHand),_=>(12.,Anchor::RightHand)};
            if let Some(p)=super::rig_hitbox::anchor_position(code,frame,anchor,at,facing,scale).or_else(||o.eye_position(h)){self.launch(h,o,owner,level,m,p,look,tick);}return
        }
        if hook==FistHook::SmallCross{
            if let Some(f)=flat(look,o.rotation(h).map_or(f32::NAN,|r|r[0])){fx.obsidian_small_slam(h,o,[at[0]+f[0],at[1],at[2]+f[1]]);}
            let g=small_cross(m);
            if let Ok(mut v)=self.pending.lock(){if v.len()+g.len()<=MAX_PENDING{v.extend(g.into_iter().map(|(delay,pos)|Pending{level,owner,due:tick.saturating_add(delay),kind:m.carried(),pos}));}}
            return
        }
        if hook==FistHook::LongCircle{
            if let Some(mut g)=long_circle(at){
                // Source dual pillar main hand adds the same forward line;
                // sword main hand has rings only.
                if main=="annoying_villagers_nclr:shadow_obsidian_pillar"{g.push((2,PendingPos::LineStart));}
                self.enqueue_geometry(h,o,owner,level,m.carried(),tick,g);
            }
            return
        }
        if matches!(hook,FistHook::Wall|FistHook::PillarAtTarget|FistHook::Cube|FistHook::Cross){
            let Some(f)=flat(look,o.rotation(h).map_or(f32::NAN,|r|r[0]))else{return};
            let g=match hook{
                FistHook::Wall if m==Material::Pillar=>o.eye_position(h).and_then(|eye|pillar_wall(eye,look,f)),
                FistHook::Wall=>wall_cube(at,f,false),
                FistHook::Cube=>wall_cube(at,f,true),
                FistHook::PillarAtTarget if m==Material::Pillar=>Some(vec![(2,PendingPos::LineStart)]),
                FistHook::PillarAtTarget=>target_pillar(target.position(h).unwrap_or([at[0]+4.*f[0],at[1],at[2]+4.*f[1]])),
                FistHook::Cross if m==Material::Pillar=>o.eye_position(h).and_then(|eye|wide_pillars(eye,f)),
                FistHook::Cross=>Some(full_cross()),
                _=>None
            };
            if let Some(g)=g{self.enqueue_geometry(h,o,owner,level,m.carried(),tick,g);}
            return
        }
        let hand=match hook{FistHook::Hand{left,..}=>super::rig_hitbox::anchor_position(code,2.,if left{Anchor::LeftHand}else{Anchor::RightHand},at,facing,scale),_=>None};
        let Some(f)=flat(look,o.rotation(h).map_or(f32::NAN,|r|r[0]))else{return};
        let Some(g)=geometry(hook,at,hand,f)else{return};
        if let Ok(mut v)=self.pending.lock(){if v.len()+g.len()<=MAX_PENDING{v.extend(g.into_iter().map(|(delay,pos)|Pending{level,owner,due:tick.saturating_add(delay),kind:m.fist(),pos}));}}
    }
    fn enqueue_geometry(&self,h:&mut dyn ServerHost,o:EntityRef,owner:Owner,level:LevelRef,kind:usize,tick:u64,g:Vec<(u64,PendingPos)>){
        // Keep the original immediate placement and delayed rows separately;
        // never hold a queue lock while calling native block placement.
        let mut immediate=Vec::new();
        if let Ok(mut q)=self.pending.lock(){
            if q.len()+g.len()>MAX_PENDING{return}
            for (delay,pos) in g{
                if delay==0{immediate.push(pos);}
                else{q.push(Pending{level,owner,due:tick.saturating_add(delay),kind,pos});}
            }
        }else{return}
        for pending in immediate{
            let cell=match pending{PendingPos::Fixed(p)=>Some(p),PendingPos::Ground(xz)=>ring_ground(h,level,xz),_=>None};
            if let Some(p)=cell{self.place_rig(h,level,p,kind,o);}
        }
    }
    fn launch(&self,h:&mut dyn ServerHost,o:EntityRef,owner:Owner,level:LevelRef,material:Material,at:[f64;3],look:[f64;3],tick:u64)->bool{
        let Some(cell)=pos(at)else{return false};let len=look[0].hypot(look[1]).hypot(look[2]);
        if !len.is_finite()||len<1e-6||!level.is_loaded(h,cell)||!self.shots.lock().is_ok_and(|s|s.len()<MAX_SHOTS){return false}
        let (Some(caster),Ok(kind),Some(ammo))=(h.living(o),Identifier::parse(material.shot()),super::make_stack(h,material.shot()))else{return false};
        let Some(p)=h.spawn_projectile_from_rotation(caster,&kind,&ammo,0.,2.,0.).map(|v|v.entity())else{return false};
        let Some(uuid)=p.uuid(h)else{let _=p.discard(h);return false};
        if !p.teleport_to(h,at,None)||!p.set_velocity(h,look.map(|v|2.*v/len)){let _=p.discard(h);return false}
        if self.shots.lock().is_ok_and(|mut s|{if s.len()>=MAX_SHOTS{return false}s.insert(p.id(),Shot{uuid,owner,level,material,until:tick.saturating_add(SHOT_LIFE),last_hit:None});true}){true}else{let _=p.discard(h);false}
    }
    pub fn finish_stuns(&self,h:&mut dyn ServerHost,stun:&super::rig_stun::Stuns){
        let q=self.stuns.lock().map(|mut q|std::mem::take(&mut *q)).unwrap_or_default();
        for (id,uuid,l) in q{if let Some(e)=h.entity(id).filter(|v|v.known_uuid(h)==Some(uuid)&&v.level(h)==Some(l)){stun.react_if_unstunned(h,e);}}
    }
    fn rig_impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>,kind:Material)->Flow{
        let Some(p)=h.entity(e.projectile)else{return Flow::Cancel};
        let Some(shot)=self.shots.lock().ok().and_then(|s|s.get(&e.projectile).copied()).filter(|s|s.material==kind&&p.known_uuid(h)==Some(s.uuid)&&p.level(h)==Some(s.level))else{let _=p.discard(h);return Flow::Cancel};
        let Some(o)=live_owner(h,shot.owner,shot.level).filter(|o|o.id()==e.owner)else{let _=p.discard(h);return Flow::Cancel};
        if let Some(id)=e.entity{
            let Some(t)=h.entity(id).filter(|t|*t!=o&&t.level(h)==Some(shot.level)&&super::skills::safe_target(h,*t)&&!super::friends(h,o,*t)&&super::kind_of(h,*t).and_then(|k|super::team(&k))!=Some(super::Team::Herobrine))else{return Flow::Cancel};
            let now=self.watch.lock().map(|w|w.0).unwrap_or(0);
            if !self.shots.lock().is_ok_and(|mut s|{let Some(v)=s.get_mut(&e.projectile)else{return false};if v.last_hit==Some((id,now)){return false}v.last_hit=Some((id,now));true}){return Flow::Cancel}
            let _=shot.level.play_sound(h,"annoying_villagers_nclr:obsidian_hit",e.at,SoundSource::Blocks,0.5,1.);
            let _=t.hurt(h,"minecraft:indirect_magic",kind.damage(),Some(p),Some(o));
            if let Some(uuid)=t.known_uuid(h){if let Ok(mut q)=self.stuns.lock(){if q.len()<64&&!q.iter().any(|&(id,u,_)|id==t.id()&&u==uuid){q.push((t.id(),uuid,shot.level));}}}
            if let Some(at)=t.position(h){let dx=at[0]-e.at[0];let dz=at[2]-e.at[2];let n=dx.hypot(dz);if n>1e-6&&n.is_finite(){let resist=h.living(t).and_then(|l|l.attribute_value(h,"minecraft:knockback_resistance")).unwrap_or(0.).clamp(0.,1.);let strength=1.-resist;let _=t.push(h,[dx/n*strength,0.4*strength,dz/n*strength]);}}
            // Source ThrowableProjectile does not discard on entity contact.
            // Native canceled impact continues through without vanilla damage.
            return Flow::Cancel
        }
        let pcell=std::array::from_fn(|i|e.block[i].saturating_add(e.face[i]));
        self.place_rig(h,shot.level,pcell,kind.carried(),o);
        let _=p.discard(h);if let Ok(mut s)=self.shots.lock(){s.remove(&e.projectile);}Flow::Cancel
    }

    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if matches!(e.kind,"annoying_villagers_nclr:obsidian_skill_projectile"|"annoying_villagers_nclr:dark_obsidian_pillar_projectile"){if let Ok(mut w)=self.watch.lock(){w.1=w.0+400;}}if e.loaded_from_disk&&Material::from_shot(e.kind).is_some(){if let Ok(mut q)=self.loaded.lock(){if q.len()<128{q.push(e.entity);}}}}
    pub fn hears(&self)->bool{self.watch.lock().is_ok_and(|w|w.1>w.0)||self.shots.lock().is_ok_and(|s|!s.is_empty())||self.loaded.lock().is_ok_and(|s|!s.is_empty())}
    pub fn impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>,_stun:&super::rig_stun::Stuns)->Flow{
        if let Some(kind)=Material::from_shot(e.kind){return self.rig_impact(h,e,kind)}
        self.legacy_impact(h,e);Flow::Continue
    }
    fn legacy_impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>){
        let r=match e.kind{"annoying_villagers_nclr:obsidian_skill_projectile"=>2,"annoying_villagers_nclr:dark_obsidian_pillar_projectile"=>3,_=>return,};
        if e.entity.is_some(){return;}let Some(o)=h.entity(e.owner).filter(|x|x.is_alive(h)==Some(true))else{return;};let Some(l)=o.level(h)else{return;};
        let p:[i32;3]=std::array::from_fn(|i|e.block[i].saturating_add(e.face[i]));let Some(old)=l.block_state(h,p)else{return;};
        if h.block_states().name(old.block()).ok()!=Some("minecraft:air")||!l.is_loaded(h,p){return;}
        let Some(k)=h.block_key(IDS[r])else{return;};let Ok(state)=BlockState::of(&h.block_states(),k,&[])else{return;};
        if l.set_block(h,p,state,BlockUpdateFlags::NEIGHBORS|BlockUpdateFlags::CLIENTS).ok()==Some(true){remember(&self.active,h,l,p,r,o,false);}
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,stun:&super::rig_stun::Stuns,combos:&super::npc_combo::Combos){
        if let Ok(mut w)=self.watch.lock(){w.0=tick;}
        let q=self.loaded.lock().map(|mut q|std::mem::take(&mut *q)).unwrap_or_default();
        for id in q{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).is_some_and(|k|Material::from_shot(&k).is_some())){let _=e.discard(h);}}
        let shots=self.shots.lock().map(|s|s.clone()).unwrap_or_default();
        for (id,s) in shots{
            let e=h.entity(id).filter(|e|e.known_uuid(h)==Some(s.uuid)&&e.level(h)==Some(s.level));
            if e.is_none()||tick>=s.until||live_owner(h,s.owner,s.level).is_none(){if let Some(e)=e{let _=e.discard(h);}if let Ok(mut m)=self.shots.lock(){m.remove(&id);}}
        }
        let due=self.pending.lock().map(|mut q|{let (mut due,mut hold)=(Vec::new(),Vec::new());for p in std::mem::take(&mut *q){if p.due<=tick{due.push(p)}else{hold.push(p)}}*q=hold;due}).unwrap_or_default();
        for p in due{if let Some(o)=live_owner(h,p.owner,p.level){
            if p.pos==PendingPos::LineStart{if let (Some(eye),Some(look))=(o.eye_position(h),o.view_vector(h)){if let Some(g)=forward_pillars(eye,look){self.enqueue_geometry(h,o,p.owner,p.level,p.kind,tick,g);}}continue;}
            let cell=match p.pos{PendingPos::EyeOffset(_)=>o.eye_position(h).and_then(|eye|p.pos.resolve_eye(eye)),PendingPos::Ground(xz)=>ring_ground(h,p.level,xz),_=>o.position(h).and_then(|at|p.pos.resolve(at[1]))};if let Some(cell)=cell{self.place_rig(h,p.level,cell,p.kind,o);}}}

        if tick%5!=0{return;}
        let active=self.active.lock().map(|v|v.clone()).unwrap_or_default();let mut keep=Vec::new();let mut hurt=std::collections::HashSet::new();
        for b in active{
            let Some(now)=b.level.game_time(h)else{continue;};if now>=b.until{continue;}
            if !b.level.block_state(h,b.pos).is_some_and(|s|h.block_states().name(s.block()).ok()==Some(IDS[b.kind])){continue;}
            let Some(o)=h.entity(b.owner.id).filter(|e|e.known_uuid(h)==Some(b.owner.uuid)&&e.is_alive(h)==Some(true)&&e.level(h)==Some(b.level))else{continue;};
            let p=b.pos.map(f64::from);let owner_player=super::kind_of(h,o).as_deref()==Some("minecraft:player");
            // One hit per victim per sweep, and at most 16 across all placed blocks.
            if let Some(es)=b.level.entities_in(h,p,[p[0]+1.,p[1]+1.,p[2]+1.]){for t in es.into_iter().take(8){
                if hurt.len()>=16||t.id()==o.id()||!super::skills::safe_target(h,t)||super::friends(h,o,t)||owner_player&&super::kind_of(h,t).as_deref()==Some("minecraft:player")||t.level(h)!=Some(b.level)||!t.bounding_box(h).is_some_and(|bb|actual_overlap(bb,b.pos))||!hurt.insert(t.id()){continue;}
                // The source charges escape BEFORE custom hurt, including a blocked contact.
                // Keep the existing hostile, owner and per-sweep budgets; verify physical overlap.
                stun.obsidian_contact(h,t,tick);
                let hit=if b.rig&&!owner_player{combos.obsidian_block_hit(h,o,t)}else{t.hurt(h,if owner_player{"minecraft:player_attack"}else{"minecraft:mob_attack"},1.,Some(o),Some(o))==Some(true)};
                if b.rig&&matches!(b.kind,0|2){if let Some(look)=t.view_vector(h){let _=t.set_velocity(h,[-2.*look[0],0.4,-2.*look[2]]);}}
                if hit{super::story::effect(h,t,"minecraft:slowness",20,2);}
            }}keep.push(b);
        }
        if let Ok(mut a)=self.active.lock(){*a=keep;}
    }
}
#[cfg(test)]mod tests{use super::*;#[test]fn source_lifetime_and_six_roles(){assert_eq!(LIFE,25);assert_eq!(IDS.len(),6);assert_ne!(IDS[0],"minecraft:obsidian");}}

#[cfg(test)]#[test]fn escape_charge_requires_actual_block_overlap(){
 assert!(actual_overlap([[0.5,0.,0.],[1.2,1.8,0.9]],[1,0,0]));
 assert!(!actual_overlap([[0.,0.,0.],[1.,1.,1.]],[1,0,0]));
 assert!(!actual_overlap([[1.01,2.,0.],[1.2,3.,1.]],[1,0,0]));
 assert!(!actual_overlap([[f64::NAN,0.,0.],[2.,1.,1.]],[1,0,0]));
}

#[cfg(test)]mod rig_tests{
 use super::*;
 #[test]fn original_normal_fist_frames_and_materials(){
  for (code,age,hook) in [(64,4,FistHook::Hand{left:true,count:2}),(65,4,FistHook::Hand{left:false,count:2}),(66,5,FistHook::Hand{left:true,count:3}),(67,10,FistHook::Column),(68,12,FistHook::Arc),(287,14,FistHook::Projectile)]{
   for t in 0..40{assert_eq!(fist_hook(code,t),(t==age).then_some(hook));}
  }
  for (id,fist,carried,damage) in [("obsidian_weapon",0,0,10.),("shadow_obsidian_weapon",2,2,10.),("shadow_obsidian_pillar",3,5,2.)]{
   let m=Material::of(&format!("annoying_villagers_nclr:{id}")).unwrap();
   assert_eq!((m.fist(),m.carried(),m.damage()),(fist,carried,damage));assert_eq!(Material::from_shot(m.shot()),Some(m));
  }
  for id in ["","minecraft:obsidian","other:obsidian_weapon","annoying_villagers_nclr:diamond_claw","annoying_villagers_nclr:shadow_obsidian_sword"]{assert_eq!(Material::of(id),None);}
 }
 #[test]fn delayed_geometry_matches_source_locks_and_cell_floor(){
  let g=geometry(FistHook::Hand{left:true,count:3},[0.;3],Some([-0.2,64.9,2.6]),[0.,1.]).unwrap();
  assert_eq!(g,[(1,PendingPos::Fixed([-1,64,3])),(2,PendingPos::Fixed([-1,64,4])),(3,PendingPos::Fixed([-1,64,5]))]);
  let c=geometry(FistHook::Column,[0.1,64.99,0.1],None,[-1.,0.]).unwrap();
  assert_eq!(c,[(1,PendingPos::Fixed([-3,65,0])),(2,PendingPos::Fixed([-3,66,0])),(3,PendingPos::Fixed([-3,67,0]))]);
  let a=geometry(FistHook::Arc,[0.;3],None,[0.,1.]).unwrap();assert_eq!(a,[(1,PendingPos::Arc([2,2])),(2,PendingPos::Arc([1,3])),(3,PendingPos::Arc([0,3])),(4,PendingPos::Arc([-1,3])),(5,PendingPos::Arc([-2,2]))]);
  assert_eq!(a[0].1.resolve(72.1),Some([2,73,2]));
  assert_eq!(a[0].1.resolve(64.5),Some([2,65,2]));
  assert_eq!(c[0].1.resolve(90.),Some([-3,65,0]));
  assert!(geometry(FistHook::Hand{left:true,count:2},[0.;3],None,[0.,1.]).is_none());
  assert!(geometry(FistHook::Column,[f64::NAN,0.,0.],None,[0.,1.]).is_none());
  assert_eq!(flat([0.,1.,0.],90.),Some([-1.,0.]));
  assert_eq!(flat([3.,4.,4.],0.),Some([0.6,0.8]));
  assert!(air(Some("minecraft:cave_air")));assert!(!air(Some("minecraft:water")));assert!(!air(Some("minecraft:stone")));
 }
 #[test]fn actual_joint_origins_follow_source_rig_not_eye(){
  use super::super::rig_pose::Anchor;
  let p=super::super::rig_hitbox::anchor_position(64,2.,Anchor::LeftHand,[1.,64.,2.],[0.,1.],1.).unwrap();
  let q=super::super::rig_hitbox::anchor_position(64,2.,Anchor::LeftHand,[2.,65.,3.],[0.,1.],1.).unwrap();
  for i in 0..3{assert!((q[i]-p[i]-1.).abs()<1e-9);}
  let foot=super::super::rig_hitbox::anchor_position(287,14.,Anchor::RightLowerLeg,[0.;3],[0.,1.],1.).unwrap();
  assert!(foot.iter().all(|v|v.is_finite()));assert_ne!(foot,[0.,1.62,0.]);
 }
}

#[test]fn projectile_rotations_have_source_bounds_and_stable_network_identity(){
 let a=rotation_rates(73);assert_eq!(a,rotation_rates(73));assert_ne!(a,rotation_rates(74));
 for i in 0..1000{assert!(rotation_rates(i).iter().all(|&v|(-5. ..5.).contains(&v)));}
}

#[test]fn original_obsidian_special_geometry_and_timing(){
 use super::rig_combo::*;
 for (code,t,hook) in [(OBSIDIAN_DASH,3,FistHook::Hand{left:true,count:6}),(OBSIDIAN_JUMP,10,FistHook::SmallCross),(OBSIDIAN_EXTRA,12,FistHook::HandProjectile)]{
  for age in 0..30 {assert_eq!(fist_hook(code,age),(age==t).then_some(hook));}
 }
 let dash=geometry(FistHook::Hand{left:true,count:6},[0.;3],Some([0.5,64.9,0.5]),[0.,1.]).unwrap();
 assert_eq!(dash.len(),6);assert_eq!(dash[5],(6,PendingPos::Fixed([0,64,6])));
 for (material,count) in [(Material::Obsidian,8),(Material::Shadow,8),(Material::Pillar,4)] {
  let g=small_cross(material);assert_eq!(g.len(),count);assert!(g.iter().all(|(delay,_)|*delay==2));
  let at=[3.5,66.2,-0.1];assert_eq!(g[0].1.resolve_eye(at),Some([3,65,2]));
  assert_eq!(g[0].1.resolve_eye([4.5,67.2,0.9]),Some([4,66,3]));
  assert!(g[0].1.resolve_eye([f64::NAN,0.,0.]).is_none());
 }
}

#[test]fn original_obsidian_wall_and_all_ult_geometry(){
 use super::rig_combo::*;
 for (code,t,hook) in [(OBSIDIAN_WALL,4,FistHook::Wall),(OBSIDIAN_ULT1,2,FistHook::PillarAtTarget),(OBSIDIAN_ULT2,13,FistHook::Cube),(OBSIDIAN_EXTRA_ULT,10,FistHook::Cross)]{for age in 0..52{assert_eq!(fist_hook(code,age),(age==t).then_some(hook));}}
 let at=[0.5,64.,0.5];let eye=[0.5,65.6,0.5];let f=[0.,1.];let look=[0.,0.,1.];
 let w=wall_cube(at,f,false).unwrap();assert_eq!(w.len(),9);assert!(w.iter().all(|x|x.0==0));assert!(w.contains(&(0,PendingPos::Fixed([1,66,3]))));
 let c=wall_cube(at,f,true).unwrap();assert_eq!(c.len(),27);assert!(c.contains(&(0,PendingPos::Fixed([-1,64,4]))));
 let p=pillar_wall(eye,look,f).unwrap();assert_eq!(p.len(),8);assert!(p.contains(&(0,PendingPos::Fixed([-2,64,2]))));
 let v=pillar_wall(eye,[0.,1.,0.],f).unwrap();assert_eq!(v.len(),8);assert!(v.contains(&(0,PendingPos::Fixed([-2,67,-1]))));
 let w=wide_pillars(eye,f).unwrap();assert_eq!(w.len(),25);assert_eq!((2..=6).map(|d|w.iter().filter(|x|x.0==d).count()).collect::<Vec<_>>(),[9,7,5,3,1]);
 let t=target_pillar(at).unwrap();assert_eq!(t.len(),12);assert_eq!(t[11],(12,PendingPos::Fixed([0,75,0])));
 let l=forward_pillars(eye,look).unwrap();assert_eq!(l.len(),25);assert_eq!(l[0],(0,PendingPos::Fixed([0,64,1])));assert_eq!(l[24],(9,PendingPos::Fixed([0,64,25])));
 let c=full_cross();assert_eq!(c.len(),48);assert_eq!([2,4,6,8].map(|d|c.iter().filter(|x|x.0==d).count()),[12,4,24,8]);
 assert!(c.contains(&(8,PendingPos::EyeOffset([7,2,0]))));
 assert!(forward_pillars([f64::NAN,0.,0.],look).is_none());
}

#[test]fn original_dual_obsidian_sword_ring_samples_native_columns(){
 let g=long_circle([10.9,64.9,-10.2]).unwrap();
 assert_eq!(g,[
 (0,PendingPos::Ground([10,-9])),
 (0,PendingPos::Ground([8,-10])),
 (0,PendingPos::Ground([7,-12])),
 (0,PendingPos::Ground([9,-14])),
 (0,PendingPos::Ground([11,-13])),
 (0,PendingPos::Ground([12,-11])),
 (2,PendingPos::Ground([12,-9])),
 (2,PendingPos::Ground([11,-8])),
 (2,PendingPos::Ground([9,-8])),
 (2,PendingPos::Ground([7,-9])),
 (2,PendingPos::Ground([6,-11])),
 (2,PendingPos::Ground([6,-13])),
 (2,PendingPos::Ground([7,-14])),
 (2,PendingPos::Ground([9,-15])),
 (2,PendingPos::Ground([11,-15])),
 (2,PendingPos::Ground([13,-13])),
 (2,PendingPos::Ground([13,-11])),
 (4,PendingPos::Ground([14,-10])),
 (4,PendingPos::Ground([13,-8])),
 (4,PendingPos::Ground([11,-7])),
 (4,PendingPos::Ground([9,-7])),
 (4,PendingPos::Ground([7,-8])),
 (4,PendingPos::Ground([6,-9])),
 (4,PendingPos::Ground([5,-11])),
 (4,PendingPos::Ground([5,-13])),
 (4,PendingPos::Ground([6,-15])),
 (4,PendingPos::Ground([8,-16])),
 (4,PendingPos::Ground([10,-16])),
 (4,PendingPos::Ground([12,-15])),
 (4,PendingPos::Ground([13,-14])),
 (4,PendingPos::Ground([14,-12])),
 (6,PendingPos::Ground([15,-10])),
 (6,PendingPos::Ground([14,-8])),
 (6,PendingPos::Ground([13,-7])),
 (6,PendingPos::Ground([11,-6])),
 (6,PendingPos::Ground([9,-6])),
 (6,PendingPos::Ground([8,-6])),
 (6,PendingPos::Ground([6,-7])),
 (6,PendingPos::Ground([5,-9])),
 (6,PendingPos::Ground([4,-10])),
 (6,PendingPos::Ground([4,-12])),
 (6,PendingPos::Ground([4,-14])),
 (6,PendingPos::Ground([5,-15])),
 (6,PendingPos::Ground([7,-16])),
 (6,PendingPos::Ground([9,-17])),
 (6,PendingPos::Ground([10,-17])),
 (6,PendingPos::Ground([12,-16])),
 (6,PendingPos::Ground([14,-15])),
 (6,PendingPos::Ground([15,-14])),
 (6,PendingPos::Ground([15,-12]))
 ]);
 assert_eq!([0,2,4,6].map(|d|g.iter().filter(|x|x.0==d).count()),[6,11,14,19]);
 assert!(long_circle([f64::NAN,0.,0.]).is_none());
}
#[test]fn original_sword_wall_and_slam_frames_are_distinct(){
 use super::rig_combo::{Style,OBSIDIAN_ULT1,OBSIDIAN_WALL};
 for age in 0..55{
  assert_eq!(sword_hook(Style::Obsidian,234,age),matches!(age,10|17|28).then_some(FistHook::Wall));
  assert_eq!(sword_slam_offset(Style::Obsidian,234,age),matches!(age,10|17|28).then_some(1.4));
  assert_eq!(sword_hook(Style::DualObsidian,235,age),(age==25).then_some(FistHook::LongCircle));
  assert_eq!(sword_slam_offset(Style::DualObsidian,235,age),(age==25).then_some(1.));
  assert_eq!(sword_slam_offset(Style::Obsidian,213,age),(age==11).then_some(1.));
  assert_eq!(sword_slam_offset(Style::DualObsidian,157,age),(age==18).then_some(1.));
  assert_eq!(sword_slam_offset(Style::DualObsidian,214,age),(age==9).then_some(1.));
  assert_eq!(sword_slam_offset(Style::DualObsidian,215,age),(age==8).then_some(1.));
  assert_eq!(sword_hook(Style::Obsidian,OBSIDIAN_ULT1,age),(age==2).then_some(FistHook::PillarAtTarget));
  assert_eq!(sword_hook(Style::DualObsidian,OBSIDIAN_WALL,age),(age==4).then_some(FistHook::Wall));
  assert!(sword_hook(Style::Fist,234,age).is_none());
  assert!(sword_hook(Style::Obsidian,235,age).is_none());
 }
 assert_eq!(sword_slam_position([10.,64.,11.],[0.,20.,4.],90.,1.4),Some([10.,64.,12.4]));
 assert_eq!(sword_slam_position([10.,64.,11.],[0.,1.,0.],90.,1.),Some([9.,64.,11.]));
 assert!(sword_slam_position([f64::NAN,0.,0.],[0.,0.,1.],0.,1.).is_none());
}

#[test]fn original_sword_projectiles_use_middle_and_long_native_materials(){
 use super::rig_combo::{Style,OBSIDIAN_EXTRA,DUAL_OBSIDIAN_EXTRA};
 let sword="annoying_villagers_nclr:shadow_obsidian_sword";
 let pillar="annoying_villagers_nclr:shadow_obsidian_pillar";
 for age in 0..43{
  assert_eq!(sword_hook(Style::Obsidian,OBSIDIAN_EXTRA,age),(age==12).then_some(FistHook::HandProjectile));
  assert_eq!(sword_hook(Style::DualObsidian,DUAL_OBSIDIAN_EXTRA,age),(age==16).then_some(FistHook::OffhandProjectile));
  assert!(sword_hook(Style::DualObsidian,OBSIDIAN_EXTRA,age).is_none());
 }
 for code in [OBSIDIAN_EXTRA,DUAL_OBSIDIAN_EXTRA]{
  let m=action_material(sword,code).unwrap();assert_eq!(m,Material::Middle);assert_eq!(m.carried(),4);assert_eq!(m.damage(),2.);
  assert_eq!(Material::from_shot(m.shot()),Some(m));
  let m=action_material(pillar,code).unwrap();assert_eq!(m,Material::Pillar);assert_eq!(m.carried(),5);assert_eq!(m.damage(),2.);
 }
 assert_eq!(action_material(sword,234),Some(Material::Pillar));assert!(action_material("other:shadow_obsidian_sword",OBSIDIAN_EXTRA).is_none());
}
