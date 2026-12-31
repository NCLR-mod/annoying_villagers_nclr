//! Genuine rising wall, floating block and block-projectile entities.
//! Only the Earth Axe wall creates native blocks in permitted empty cells;
//! lifted terrain is a non-harvestable visual/control body, preserving the
//! original block on crash/unload and never duplicating it on impact.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const ITEM:&str="annoying_villagers_nclr:earth_axe";
const SHADOW:&str="annoying_villagers_nclr:shadow_obsidian_sword";
pub const WALL:&str="annoying_villagers_nclr:rising_wall_block";
pub const FLOAT:&str="annoying_villagers_nclr:floating_look_block";
pub const SHOT:&str="annoying_villagers_nclr:block_projectile";
pub const SHOCK:&str="annoying_villagers_nclr:shockwave_block";
const MAX:usize=96;
const RISE:i64=10;
const FLOAT_RISE:i64=16;
const LIFT:i64=200;
const HARD:i64=600;
const STRAIGHT:&str="StraightForm";
const STRAIGHT_END:&str="StraightFormUntil";
type V=[f64;3];
pub const TEXTURES:[&str;9]=["minecraft:block/dirt","minecraft:block/sand","minecraft:block/gravel","minecraft:block/stone","minecraft:block/cobblestone","minecraft:block/deepslate","minecraft:block/netherrack","minecraft:block/red_sand","annoying_villagers_nclr:block/crying_obsidian"];
const BLOCKS:[&str;8]=["minecraft:dirt","minecraft:sand","minecraft:gravel","minecraft:stone","minecraft:cobblestone","minecraft:deepslate","minecraft:netherrack","minecraft:red_sand"];
fn material(k:&str)->Option<usize>{
 if let Some(i)=BLOCKS.iter().position(|v|*v==k){return Some(i)}
 if k.contains("sandstone"){return Some(1)}
 if matches!(k,"minecraft:grass_block"|"minecraft:coarse_dirt"|"minecraft:rooted_dirt"|"minecraft:podzol"|"minecraft:mycelium"|"minecraft:mud")||k.ends_with("_log")||k.ends_with("_planks"){return Some(0)}
 if matches!(k,"minecraft:stone_bricks"|"minecraft:mossy_cobblestone"|"minecraft:andesite"|"minecraft:diorite"|"minecraft:granite"|"minecraft:blackstone"|"minecraft:basalt"|"minecraft:end_stone"){return Some(3)}None
}
fn wall_material(i:usize)->usize{match i{0=>0,1|7=>1,_=>2}}
fn ease(x:f64)->f64{1.-(1.-x.clamp(0.,1.)).powi(3)}
fn add(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn scale(v:V,f:f64)->V{v.map(|x|x*f)}
fn direction(o:EntityRef,h:&dyn Host)->Option<V>{let d=o.view_vector(h)?;let n=d[0].hypot(d[2]);(n>0.001).then_some([d[0]/n,0.,d[2]/n])}
fn face(yaw:f32)->[i32;3]{match (yaw/90.).round().rem_euclid(4.)as i32{0=>[0,0,1],1=>[-1,0,0],2=>[0,0,-1],_=>[1,0,0]}}
fn wall_cells(p:[i32;3],f:[i32;3])->Vec<([i32;3],i64)>{let r=[f[2],0,-f[0]];let mut v=Vec::new();for y in 0..4{for x in -2i32..=2{v.push(([p[0]+f[0]*2+r[0]*x,p[1]+1+y,p[2]+f[2]*2+r[2]*x],i64::from(y*3+x.abs()*2)));}}v}
fn centre(p:[i32;3])->V{[f64::from(p[0])+0.5,f64::from(p[1]),f64::from(p[2])+0.5]}
fn find_ground(h:&dyn ServerHost,l:LevelRef,p:V,down:i32,r:i32)->Option<([i32;3],usize)>{
 let q=p.map(|x|x.floor()as i32);for y in 0..=down{let mut best=None::<([i32;3],usize,f64)>;for x in -r..=r{for z in -r..=r{
  let b=[q[0]+x,q[1]-y,q[2]+z];if !l.is_loaded(h,b)||!l.fluid_state(h,b).is_some_and(|f|f.is_empty()){continue}
  let Some(k)=l.block(h,b).and_then(|k|material(&k.id(h)))else{continue};let d=super::dist2(centre(b),p);if best.is_none_or(|(_,_,old)|d<old){best=Some((b,k,d));}
 }}if let Some((b,k,_))=best{return Some((b,k))}}None
}
fn air(h:&dyn ServerHost,l:LevelRef,p:[i32;3])->bool{
 l.is_loaded(h,p)&&l.block_state(h,p).is_some_and(|s|h.block_states().name(s.block()).ok()==Some("minecraft:air"))&&l.fluid_state(h,p).is_some_and(|f|f.is_empty())
}
fn safe_place(h:&dyn ServerHost,p:PlayerRef,l:LevelRef,q:[i32;3],stack:&ItemStack,pillar:bool)->bool{
 if p.level(h)!=Some(l)||p.may_build(h)!=Some(true)||p.may_interact(h,q)!=Some(true)||p.may_use_item_at(h,q,BlockFace::Up,stack)!=Some(true)||!air(h,l,q){return false}
 let a=q.map(f64::from);let lo=[a[0],a[1]-if pillar{1.}else{0.},a[2]];let hi=[a[0]+1.,a[1]+if pillar{2.}else{1.},a[2]+1.];
 l.entities_in(h,lo,hi).is_some_and(|es|es.into_iter().all(|e|h.living(e).is_none()||e.is_alive(h)!=Some(true)||super::kind_of(h,e).is_some_and(|k|super::hazards::controlled(&k))))
}
/// NPC-wall cells use the same loaded/air/occupied constraints as player
/// walls but honor the world's mobGriefing rule instead of impersonating a player.
fn border_contains_block(border:[f64;4],q:[i32;3])->bool{let x=f64::from(q[0]);let z=f64::from(q[2]);border.iter().all(|v|v.is_finite())&&x>=border[0]&&z>=border[1]&&x+1.<=border[2]&&z+1.<=border[3]}
fn npc_wall_cell(h:&dyn ServerHost,l:LevelRef,q:[i32;3])->bool{
 if !matches!(l.game_rule(h,"minecraft:mob_griefing"),Ok(Some(GameRuleValue::Bool(true))))||!l.world_border(h).is_some_and(|b|border_contains_block(b,q))||!air(h,l,q){return false}
 let a=q.map(f64::from);let hi=a.map(|v|v+1.);
 l.entities_in(h,a,hi).is_some_and(|es|es.into_iter().all(|e|h.living(e).is_none()||e.is_alive(h)!=Some(true)||super::kind_of(h,e).is_some_and(|k|super::hazards::controlled(&k))))
}
fn npc_wall_place(h:&mut dyn ServerHost,l:LevelRef,q:[i32;3],material:usize)->bool{
 if !npc_wall_cell(h,l,q){return false}let Some(name)=BLOCKS.get(material)else{return false};let Some(key)=h.block_key(name)else{return false};
 let Ok(state)=BlockState::of(&h.block_states(),key,&[])else{return false};
 l.set_block(h,q,state,BlockUpdateFlags::NEIGHBORS|BlockUpdateFlags::CLIENTS).ok()==Some(true)
}
fn place(h:&mut dyn ServerHost,p:PlayerRef,l:LevelRef,q:[i32;3],stack:&ItemStack,kind:&str,pillar:bool)->bool{
 if !safe_place(h,p,l,q,stack,pillar){return false}let Some(key)=h.block_key(kind)else{return false};let Ok(state)=BlockState::of(&h.block_states(),key,&[])else{return false};
 p.place_block(h,l,q,state,true).is_ok()
}
#[derive(Clone)]enum Mode{Wall{pos:[i32;3],delay:i64,stack:ItemStack},NpcWall{pos:[i32;3],delay:i64},Float{pos:[i32;3]},Shot{v:V,shadow:bool,stack:Option<ItemStack>},Shock{pos:[i32;3],y:f64,vy:f64,seen:std::collections::HashSet<u128>}}
#[derive(Clone)]struct Body{uuid:u128,owner:u128,level:LevelRef,start:i64,material:usize,mode:Mode}
#[derive(Clone)]struct Ult{owner:u128,level:LevelRef,start:i64,shot:bool,mask:u8,stack:ItemStack}
#[derive(Default)]struct State{bodies:HashMap<u32,Body>,queue:VecDeque<u32>,ults:Vec<Ult>}
#[derive(Default)]pub struct Earth{state:Mutex<State>,dust:Mutex<Option<ParticleKey>>}
fn material_scale(i:usize)->f64{1.+i as f64/10.}
fn data(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(a))=>a.clone(),_=>Compound::new()}}
fn straight(stack:&mut ItemStack,end:Option<i64>)->bool{let mut a=data(stack);if let Some(n)=end{a.insert(STRAIGHT.into(),Tag::Byte(1));a.insert(STRAIGHT_END.into(),Tag::Long(n));}else{a.remove(&STRAIGHT.into());a.remove(&STRAIGHT_END.into());}stack.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(a))])).is_ok()}
impl Earth{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut k)=self.dust.lock(){*k=Some(r.particle_key("minecraft:cloud"));}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if matches!(e.kind,WALL|FLOAT|SHOT|SHOCK){if let Ok(mut s)=self.state.lock(){if s.queue.len()<MAX*2{s.queue.push_back(e.entity)}}}}
 fn spawn(&self,h:&mut dyn ServerHost,o:EntityRef,k:&str,at:V,material:usize,mode:Mode)->bool{
  if !self.state.lock().is_ok_and(|s|s.bodies.len()<MAX)||material>=TEXTURES.len(){return false}
  let (Some(l),Some(owner))=(o.level(h),o.uuid(h))else{return false};let Some(start)=l.game_time(h)else{return false};
  if !l.is_loaded(h,at.map(|x|x.floor()as i32)){return false}let Some(e)=l.spawn_mob(h,k,at,SpawnReason::MobSummoned)else{return false};
  if !h.mob(e).is_some_and(|m|m.set_no_ai(h,true))||!e.set_no_gravity(h,true)||!e.set_no_physics(h,true)||!e.set_invulnerable(h,true){let _=e.discard(h);return false}
  let _=e.set_silent(h,true);if let Some(m)=h.mob(e){let _=m.set_can_pick_up_loot(h,false);}if let Some(l)=h.living(e){let _=l.set_attribute_base(h,"minecraft:scale",material_scale(material));}
  let Some(uuid)=e.uuid(h)else{let _=e.discard(h);return false};
  if !self.state.lock().is_ok_and(|mut s|{if s.bodies.len()>=MAX{false}else{s.bodies.insert(e.id(),Body{uuid,owner,level:l,start,material,mode});true}}){let _=e.discard(h);return false}true
 }
 fn wall(&self,h:&mut dyn ServerHost,p:PlayerRef,stack:&ItemStack)->bool{
  let o=p.entity();if o.is_in_water(h)==Some(true)||p.may_build(h)!=Some(true){return false}
  let (Some(l),Some(at),Some([yaw,_]))=(o.level(h),o.position(h),o.rotation(h))else{return false};let Some((b,m))=find_ground(h,l,add(at,[0.,0.1,0.]),3,0)else{return false};
  let mat=wall_material(m);let mut ok=false;for (pos,delay) in wall_cells(b,face(yaw)){
   if !safe_place(h,p,l,pos,stack,false){continue}
   let at=add(centre(pos),[0.,-1.15,0.]);if self.spawn(h,o,WALL,at,mat,Mode::Wall{pos,delay,stack:stack.clone()}){ok=true}
  }ok
 }
 /// Source Earth Axe's 4th-frame wall. Resolve the same 5x4 set from
 /// loaded terrain, preserve the staggered rise, and never overwrite blocks.
 fn npc_wall_plan(&self,h:&dyn ServerHost,o:EntityRef)->Option<(LevelRef,usize,Vec<([i32;3],i64)>)>{
  if o.is_in_water(h)==Some(true)||h.mob(o).is_none()||!super::skills::stack_is(h,o,EquipmentSlot::MainHand,ITEM){return None}
  let (l,at,[yaw,_])=(o.level(h)?,o.position(h)?,o.rotation(h)?);
  let (ground,material)=find_ground(h,l,add(at,[0.,0.1,0.]),3,0)?;
  let cells=wall_cells(ground,face(yaw)).into_iter().filter(|(q,_)|npc_wall_cell(h,l,*q)).collect::<Vec<_>>();
  (!cells.is_empty()).then_some((l,wall_material(material),cells))
 }
 pub fn npc_wall_ready(&self,h:&dyn ServerHost,o:EntityRef)->bool{
  self.state.lock().is_ok_and(|s|s.bodies.len()<MAX)&&self.npc_wall_plan(h,o).is_some()
 }
 pub fn npc_wall(&self,h:&mut dyn ServerHost,o:EntityRef){
  let Some((_,mat,cells))=self.npc_wall_plan(h,o)else{return};for (pos,delay) in cells{
   let at=add(centre(pos),[0.,-1.15,0.]);let _=self.spawn(h,o,WALL,at,mat,Mode::NpcWall{pos,delay});
  }
 }
 /// Frame-20 source blade anchor uses radius 1 and down-search 6.
 /// Like the player port, use a non-harvestable floating body rather than
 /// removing the source block without a crash-safe restoration transaction.
 pub fn npc_lift(&self,h:&mut dyn ServerHost,o:EntityRef,anchor:V){
  if h.mob(o).is_none()||!super::skills::stack_is(h,o,EquipmentSlot::MainHand,ITEM)||!anchor.iter().all(|v|v.is_finite()){return}
  let (Some(l),Some(uuid))=(o.level(h),o.uuid(h))else{return};
  if !matches!(l.game_rule(h,"minecraft:mob_griefing"),Ok(Some(GameRuleValue::Bool(true))))||self.state.lock().is_ok_and(|s|s.bodies.values().any(|b|b.owner==uuid&&matches!(b.mode,Mode::Float{..}))){return}
  let Some((pos,mat))=find_ground(h,l,anchor,6,1)else{return};if !l.world_border(h).is_some_and(|b|border_contains_block(b,pos)){return}
  let _=self.spawn(h,o,FLOAT,add(centre(pos),[0.,0.1,0.]),mat,Mode::Float{pos});
 }
 fn lift(&self,h:&mut dyn ServerHost,p:PlayerRef)->bool{
  let o=p.entity();let (Some(l),Some(at),Some(dir))=(o.level(h),o.eye_position(h),o.view_vector(h))else{return false};
  let target=add(at,scale(dir,1.35));let Some((pos,mat))=find_ground(h,l,target,6,1)else{return false};if p.may_interact(h,pos)!=Some(true){return false}
  if self.state.lock().is_ok_and(|s|s.bodies.values().any(|b|b.owner==p.uuid()&&matches!(b.mode,Mode::Float{..}))){return false}
  self.spawn(h,o,FLOAT,add(centre(pos),[0.,0.1,0.]),mat,Mode::Float{pos})
 }
 fn start_ult(&self,h:&mut dyn ServerHost,p:PlayerRef,mut stack:ItemStack,shot:bool)->bool{
  let Some(l)=p.level(h)else{return false};let Some(start)=l.game_time(h)else{return false};
  if !self.state.lock().is_ok_and(|mut s|{if s.ults.len()>=16||s.ults.iter().any(|a|a.owner==p.uuid()){false}else{s.ults.push(Ult{owner:p.uuid(),level:l,start,shot,mask:0,stack:stack.clone()});true}}){return false}
  if !shot&&straight(&mut stack,Some(start+20)){if let Some(i)=p.selected_slot(h){let _=p.update_inventory_slot(h,i as u32,stack);}}true
 }
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h=&mut **h;let id=e.click.stack.item().id(h);if !matches!(id.as_str(),ITEM|SHADOW)||e.click.hand!=Hand::Main{return None}
  *e.cancellation_result=InteractionResult::SuccessServer;
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Some(Flow::Cancel)};let o=p.entity();
  if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Creative))||p.has_item_cooldown(h,&id)==Some(true)||!super::skills::stack_is(h,o,EquipmentSlot::MainHand,&id){return Some(Flow::Cancel)}
  let sneak=o.is_shift_key_down(h)==Some(true);
  let ok=if id==ITEM{if sneak{self.lift(h,p)}else{self.wall(h,p,e.click.stack)}}else{self.start_ult(h,p,e.click.stack.clone(),sneak)};
  if ok{let cd=match (id.as_str(),sneak){(ITEM,false)=>1200,(ITEM,true)=>200,(SHADOW,false)=>600,_=>200};
    let _=p.set_item_cooldown(h,&id,cd);if let Some(l)=h.living(o){let _=l.swing(h,Hand::Main,true);if p.game_mode(h)!=Some(GameMode::Creative){let _=l.hurt_and_break(h,EquipmentSlot::MainHand,1);}}
  }else{let _=p.action_bar(h,Text::literal("没有足够安全的可用方块或技能仍在执行"));}
  Some(Flow::Cancel)
 }
 pub fn critical(&self,h:&mut dyn ServerHost,e:&CriticalHitEvent<'_>){
  if !e.vanilla_critical{return}let Some(p)=h.players().acting_player()else{return};let Some(i)=p.selected_slot(h)else{return};
  let (Some(now),Some(mut stack))=(p.level(h).and_then(|l|l.game_time(h)),h.living(p.entity()).and_then(|l|l.equipment(h,EquipmentSlot::MainHand)).filter(|s|s.item().id(h)==SHADOW))else{return};if straight(&mut stack,Some(now+20)){let _=p.update_inventory_slot(h,i as u32,stack);}
 }
 pub fn shock_ring(&self,h:&mut dyn ServerHost,o:EntityRef,center:[i32;3],radius:i32){
  let Some(l)=o.level(h)else{return};let inner=(f64::from(radius)-0.5).powi(2);let outer=(f64::from(radius)+0.5).powi(2);
  for dx in -radius..=radius{for dz in -radius..=radius{
   let n=f64::from(dx*dx+dz*dz);if n<inner||n>outer{continue}
   let ray=[f64::from(center[0]+dx)+0.5,f64::from(center[1])+1.,f64::from(center[2]+dz)+0.5];
   let Some(hit)=l.clip(h,ray,add(ray,[0.,-9.,0.]),ClipBlock::Collider,ClipFluid::None).filter(|x|!x.miss)else{continue};
   let pos=hit.block;let mat=l.block(h,pos).and_then(|b|material(&b.id(h))).unwrap_or(3);
   let at=add(centre(pos),[0.,-0.02,0.]);let _=self.spawn(h,o,SHOCK,at,mat,Mode::Shock{pos,y:-0.02,vy:(2.*0.04*(1./3.+0.02_f64)).sqrt(),seen:std::collections::HashSet::new()});
  }}
 }
 pub fn attack(&self,h:&mut dyn ServerHost,event:&AttackEntityEvent<'_>)->Flow{
  if event.kind!=FLOAT{return Flow::Continue}
  let Some(p)=h.players().acting_player().filter(|p|matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative)))else{return Flow::Cancel};let o=p.entity();
  let Some(e)=h.entity(event.entity as u32).filter(|e|e.level(h)==o.level(h)&&e.position(h).zip(o.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=36.))else{return Flow::Cancel};
  let Some(body)=self.state.lock().ok().and_then(|s|s.bodies.get(&e.id()).filter(|b|e.known_uuid(h)==Some(b.uuid)&&matches!(b.mode,Mode::Float{..})).cloned())else{return Flow::Cancel};
  let (Some(at),Some(v))=(e.position(h),o.view_vector(h))else{return Flow::Cancel};
  if !e.discard(h){return Flow::Cancel}if let Ok(mut s)=self.state.lock(){s.bodies.remove(&e.id());}
  let _=self.spawn(h,o,SHOT,at,body.material,Mode::Shot{v:scale(v,1.85),shadow:false,stack:None});
  Flow::Cancel
 }
 fn emit(&self,h:&mut dyn ServerHost,l:LevelRef,at:V,count:i32){if let Some(k)=self.dust.lock().ok().and_then(|k|*k){let _=l.send_particles(h,&ParticleOptions::simple(k),None,at,[0.6,0.15,0.6],0.04,count);}}
 fn tick_ults(&self,h:&mut dyn ServerHost){
  let old=self.state.lock().map(|mut s|std::mem::take(&mut s.ults)).unwrap_or_default();let mut keep=Vec::new();
  for mut a in old{
   let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==a.owner&&p.level(h)==Some(a.level)&&p.entity().is_alive(h)==Some(true)&&p.game_mode(h)!=Some(GameMode::Spectator))else{continue};
   let o=p.entity();if !super::skills::stack_is(h,o,EquipmentSlot::MainHand,SHADOW){continue}let Some(now)=a.level.game_time(h)else{continue};let age=now-a.start;
   if a.shot{if age<12{keep.push(a);continue}let (Some(mut at),Some(v))=(o.eye_position(h),o.view_vector(h))else{continue};at=add(at,scale(v,0.85));at[1]-=0.55;let _=self.spawn(h,o,SHOT,at,8,Mode::Shot{v:scale(v,2.),shadow:true,stack:Some(a.stack)});continue}
   for (i,delay) in [10,17,28].into_iter().enumerate(){let bit=1<<i;if age<delay||a.mask&bit!=0{continue}a.mask|=bit;
    let (Some(at),Some(f))=(o.position(h),direction(o,h))else{continue};self.emit(h,a.level,add(at,scale(f,1.4)),25);super::fracture_fx::emit(h,o,add(at,scale(f,1.4)),1.5);
    let right=[f[2],0.,-f[0]];let eye=o.eye_position(h).unwrap_or(at);
    for (x,z) in [(0.,2.),(-1.,2.),(1.,2.),(-2.,2.),(2.,2.),(0.,3.),(-1.,3.),(1.,3.)]{
     let q=add(add(add(eye,scale(right,x)),scale(f,z)),[0.,-1.,0.]).map(|v|v.floor()as i32);let _=place(h,p,a.level,q,&a.stack,"annoying_villagers_nclr:shadow_obsidian_long_pillar",true);
    }
   }if age<28{keep.push(a)}
  }if let Ok(mut s)=self.state.lock(){s.ults.extend(keep);}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,stun:&super::rig_stun::Stuns){
  self.tick_ults(h);
  if tick%20==0{for p in h.players().server_players().into_iter().take(16){let Some(now)=p.level(h).and_then(|l|l.game_time(h))else{continue};for (i,mut s) in p.inventory_slots(h).unwrap_or_default(){if s.item().id(h)==SHADOW&&matches!(data(&s).get(&STRAIGHT_END.into()),Some(Tag::Long(n))if *n<=now)&&straight(&mut s,None){let _=p.update_inventory_slot(h,i,s);}}}}
  let (bodies,queue)=match self.state.lock(){Ok(mut s)=>{let n=s.queue.len().min(16);(s.bodies.clone(),s.queue.drain(..n).collect::<Vec<_>>())},Err(_)=>return};
  for id in queue{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).is_some_and(|k|matches!(k.as_str(),WALL|FLOAT|SHOT|SHOCK))){if !bodies.get(&id).is_some_and(|b|e.known_uuid(h)==Some(b.uuid)){let _=e.discard(h);}}}
  let mut shock_hits=std::collections::HashSet::new();let mut budget=48;
  for (id,mut b) in bodies{
   let entity=h.entity(id).filter(|e|e.known_uuid(h)==Some(b.uuid)&&e.level(h)==Some(b.level));
   let keep=entity.and_then(|e|{let now=b.level.game_time(h)?;let age=now-b.start;if age<0||age>HARD{return None}
    let o=h.entity_by_uuid(EntityUuid(b.owner)).filter(|o|o.level(h)==Some(b.level)&&o.is_alive(h)==Some(true))?;
    match &mut b.mode{
     Mode::Wall{pos,delay,stack}=>{let at=add(centre(*pos),[0.,-1.15*(1.-ease((age-*delay)as f64/RISE as f64)),0.]);if !e.teleport_to(h,at,None){return None}
      if age>=*delay+RISE{if let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==b.owner){if place(h,p,b.level,*pos,stack,BLOCKS[b.material],false){self.emit(h,b.level,centre(*pos),8);}}return None}
     },
     Mode::NpcWall{pos,delay}=>{
      let at=add(centre(*pos),[0.,-1.15*(1.-ease((age-*delay)as f64/RISE as f64)),0.]);if !b.level.is_loaded(h,at.map(|v|v.floor()as i32))||!e.teleport_to(h,at,None){return None}
      if age>=*delay+RISE{if npc_wall_place(h,b.level,*pos,b.material){self.emit(h,b.level,centre(*pos),8);}return None}
     },
     Mode::Float{pos}=>{let y=if age<=FLOAT_RISE{2.25*ease(age as f64/FLOAT_RISE as f64)}else if age<FLOAT_RISE+LIFT{2.25+(age as f64*0.18).sin()*0.08}else{(2.25-(age-FLOAT_RISE-LIFT)as f64*0.09).max(0.)};
      if age>=FLOAT_RISE+LIFT&&y<=0.01{return None}let at=add(centre(*pos),[0.,y,0.]);if !b.level.is_loaded(h,at.map(|x|x.floor()as i32))||!e.teleport_to(h,at,None){return None}
     },
     Mode::Shock{pos,y,vy,seen}=>{
      if age>=10{return None}*vy=(*vy-0.04)*0.98;*y=(*y+*vy).clamp(-0.02,1./3.);if *y>=1./3.&&*vy>0.{*vy=0.}
      let at=add(centre(*pos),[0.,*y,0.]);if !e.teleport_to(h,at,None){return None}
      if budget>0{if let Some(es)=b.level.entities_in(h,[at[0]-0.55,at[1],at[2]-0.55],[at[0]+0.55,at[1]+0.98,at[2]+0.55]){
       for t in es.into_iter().take(8){if budget==0{break}if t.id()==o.id()||!super::skills::safe_target(h,t)||super::friends(h,o,t){continue}let Some(u)=t.uuid(h)else{continue};
        if !seen.insert(u)||!shock_hits.insert((b.owner,u)){continue}budget-=1;
        let damage_type=if super::kind_of(h,o).as_deref()==Some("minecraft:player"){"minecraft:player_attack"}else{"minecraft:mob_attack"};
        if t.hurt(h,damage_type,2.,Some(e),Some(o))==Some(true){
         if super::kind_of(h,t).as_deref()==Some("minecraft:player"){super::story::effect(h,t,"minecraft:nausea",40,0);super::story::effect(h,t,"minecraft:slowness",40,0);}else{stun.knockdown(h,t,false);}
         if let Some(q)=t.position(h){let dx=q[0]-at[0];let dz=q[2]-at[2];let d=dx.hypot(dz).max(0.001);let _=t.push(h,[0.6*dx/d,0.15,0.6*dz/d]);}
        }
       }
      }}},
     Mode::Shot{v,shadow,stack}=>{if age>=60{return None}let at=e.position(h)?;let centre=add(at,[0.,0.5,0.]);let end=add(centre,*v);if !b.level.is_loaded(h,end.map(|x|x.floor()as i32)){return None}
      let hit=b.level.clip(h,centre,end,ClipBlock::Collider,ClipFluid::None)?;
      let target=b.level.ray_trace_entities(h,centre,hit.location,0.35,Some(e)).and_then(|v|v.into_iter().filter(|t|t.entity.id()!=o.id()&&super::skills::safe_target(h,t.entity)&&!super::friends(h,o,t.entity)).min_by(|a,b|a.distance.total_cmp(&b.distance)));
      if let Some(t)=target{if t.entity.hurt(h,"minecraft:indirect_magic",if *shadow{2.}else{1.5},Some(e),Some(o))==Some(true){let _=t.entity.push(h,[v[0]*0.45,0.2,v[2]*0.45]);stun.react(h,t.entity);}let impact=t.entity.position(h).unwrap_or(at);self.emit(h,b.level,impact,10);return None}
      if !hit.miss{if *shadow{if let (Some(stack),Some(p))=(stack.as_ref(),h.players().server_players().into_iter().find(|p|p.uuid()==b.owner)){let f=match hit.face{BlockFace::Down=>[0,-1,0],BlockFace::Up=>[0,1,0],BlockFace::North=>[0,0,-1],BlockFace::South=>[0,0,1],BlockFace::West=>[-1,0,0],BlockFace::East=>[1,0,0],_=>[0,0,0]};let q=std::array::from_fn(|i|hit.block[i]+f[i]);let _=place(h,p,b.level,q,stack,"annoying_villagers_nclr:shadow_obsidian_middle_pillar",true);}}self.emit(h,b.level,hit.location,10);return None}
      if !e.teleport_to(h,add(end,[0.,-0.5,0.]),None){return None}*v=scale(*v,0.99);v[1]-=0.03;
     }
    }Some(())
   });
   if keep.is_some(){if let Ok(mut s)=self.state.lock(){s.bodies.insert(id,b);}}else{if let Some(e)=entity{let _=e.discard(h);}if let Ok(mut s)=self.state.lock(){s.bodies.remove(&id);}}
  }
 }
}
#[test]fn source_lift_and_wall_geometry(){assert_eq!((RISE,FLOAT_RISE,LIFT,HARD),(10,16,200,600));let cells=wall_cells([0,63,0],[0,0,1]);assert_eq!(cells.len(),20);assert!(cells.contains(&([0,64,2],0)));assert!(cells.contains(&([2,67,2],13)));assert_eq!(wall_material(material("minecraft:stone").unwrap()),2);assert!(material("minecraft:chest").is_none());assert_eq!(ease(0.),0.);assert_eq!(ease(1.),1.);}

#[test]fn npc_earth_cells_stay_inside_border(){let b=[-10.,-10.,10.,10.];assert!(border_contains_block(b,[9,65,-10]));assert!(!border_contains_block(b,[10,65,0]));assert!(!border_contains_block(b,[-11,65,0]));assert!(!border_contains_block([f64::NAN,0.,10.,10.],[0,65,0]));}
