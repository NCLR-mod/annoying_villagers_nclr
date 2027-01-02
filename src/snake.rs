//! Source Demoniac Voltage Reaver: persistent 30-second awakened form,
//! 60-second recovery, real five-tick snake segments and a genuine chain
//! through reciprocal portals. Separate mobile input mapping and visual rig.
use mod_api::*;
use std::{collections::{HashMap,HashSet,VecDeque},sync::Mutex};
const ITEM:&str="annoying_villagers_nclr:demoniac_voltage_reaver";
pub const KIND:&str="annoying_villagers_nclr:snake_blade";
const NPC:&str="annoying_villagers_nclr:swordsman_herobrine";
const ACTIVE:&str="AVDemoniacVoltageReaverAwakenExpires";
const RECOVERY:&str="AVDemoniacVoltageReaverRecoveryUntil";
const TOKEN:&str="AVNclrSnakeItemToken";
const FORM:&str="SecondForm";
const LIFE:i64=600;
const REC:i64=1200;
const EXTEND:u8=5;
const POST:u8=3;
const MAX_NORMAL:usize=5;
const MAX_GUARD:usize=5;
const MAX_PORTAL:usize=24;
const MAX_BODIES:usize=96;
const MAX_OWNERS:usize=8;
type V=[f64;3];
fn plus(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn scale(v:V,f:f64)->V{v.map(|v|v*f)}
fn len(v:V)->f64{v.into_iter().map(|x|x*x).sum::<f64>().sqrt()}
fn norm(v:V)->Option<V>{let n=len(v);(n>1e-6&&n.is_finite()).then(||scale(v,1./n))}
fn center(h:&dyn Host,e:EntityRef)->Option<V>{let p=e.position(h)?;Some([p[0],p[1]+e.dimensions(h).map(|d|d[1]/2.).unwrap_or(0.9),p[2]])}
fn hand(h:&dyn Host,e:EntityRef)->Option<V>{let v=e.view_vector(h)?;let p=e.eye_position(h)?;Some([p[0]+v[0]*0.7,p[1]+v[1]*0.7-0.4,p[2]+v[2]*0.7])}
fn clear(h:&dyn ServerHost,l:LevelRef,a:V,b:V)->bool{l.is_loaded(h,b.map(|x|x.floor()as i32))&&l.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|x|x.miss)}
fn valid(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
 t.id()!=o.id()&&t.level(h)==o.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,o,t)&&!super::kind_of(h,t).is_some_and(|k|super::null_weapons::is_weapon(&k)||k==KIND)
}
fn data(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(d))=>d.clone(),_=>Compound::new()}}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]struct Form{until:i64,recover:i64,token:u128}
fn read(d:&Compound)->Option<Form>{
 let get=|k:&str|match d.get(&k.into()){Some(Tag::Long(n))=>Some(*n),_=>None};
 let token=match d.get(&TOKEN.into()){Some(Tag::String(v))=>u128::from_str_radix(&v.to_string_lossy(),16).ok()?,_=>return None};
 let until=get(ACTIVE)?;let recover=get(RECOVERY)?;(until>=0&&recover>=until&&token!=0).then_some(Form{until,recover,token})
}
fn encode(mut d:Compound,f:Form)->Compound{
 d.insert(ACTIVE.into(),Tag::Long(f.until));d.insert(RECOVERY.into(),Tag::Long(f.recover));d.insert(TOKEN.into(),Tag::String(format!("{:032x}",f.token).as_str().into()));if f.until>0{d.insert(FORM.into(),Tag::Byte(1));}else{d.remove(&FORM.into());}d
}
fn write(s:&mut ItemStack,f:Form)->bool{s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(encode(data(s),f)))] )).is_ok()}
fn awake(h:&dyn Host,e:EntityRef)->Option<(ItemStack,Form)>{
 let now=e.level(h)?.game_time(h)?;let s=h.living(e)?.equipment(h,EquipmentSlot::MainHand).filter(|s|s.item().id(h)==ITEM)?;let f=read(&data(&s))?;(f.until>now).then_some((s,f))
}
fn held(h:&dyn Host,e:EntityRef)->Option<ItemStack>{h.living(e)?.equipment(h,EquipmentSlot::MainHand).filter(|s|s.item().id(h)==ITEM)}
fn msg(h:&mut dyn ServerHost,p:PlayerRef,s:&str){let _=p.action_bar(h,Text::literal(s));}
fn harm(h:&mut dyn ServerHost,o:EntityRef,b:EntityRef,t:EntityRef,damage:f32,knock:f64)->bool{
 if !valid(h,o,t)||t.hurt(h,"minecraft:indirect_magic",damage,Some(b),Some(o))!=Some(true){return false}
 let dir=t.position(h).zip(b.position(h)).and_then(|(p,q)|norm([p[0]-q[0],0.,p[2]-q[2]])).or_else(||o.view_vector(h)).unwrap_or([0.,0.,1.]);
 let _=t.push(h,[dir[0]*knock,0.25,dir[2]*knock]);let _=t.play_sound(h,"minecraft:block.ancient_debris.hit",0.6,0.8);true
}
fn guard_at(h:&dyn Host,o:EntityRef,i:usize)->Option<V>{
 let p=o.position(h)?;let f=o.view_vector(h).and_then(|v|norm([v[0],0.,v[2]]))?;let r=[f[2],0.,-f[0]];
 let (forward,y,side)=match i%4{0=>(1.,0.8,-1.),1=>(2.,1.8,1.),2=>(-1.,0.8,2.),_=>(-1.,2.4,-1.)};Some(plus(plus(plus(p,scale(f,forward)),scale(r,side)),[0.,y,0.]))
}
fn nearest(h:&mut dyn ServerHost,o:EntityRef,at:V,r:f64,seen:&HashSet<u128>,preferred:Option<EntityRef>)->Option<(u128,V)>{
 let l=o.level(h)?;let mut candidates=l.entities_in(h,at.map(|x|x-r),at.map(|x|x+r))?;if let Some(p)=preferred{candidates.retain(|e|e.id()!=p.id());candidates.insert(0,p)}
 let mut best=None::<(u128,V,f64)>;
 for t in candidates.into_iter().take(64){if !valid(h,o,t){continue}let (Some(p),Some(u))=(center(h,t),t.uuid(h))else{continue};let d=super::dist2(at,p);if d>r*r||seen.contains(&u)||!clear(h,l,at,p){continue}
  if preferred==Some(t){return Some((u,p))}if best.is_none_or(|(_,_,x)|d<x){best=Some((u,p,d));}
 }
 best.map(|(u,p,_)|(u,p))
}
#[derive(Clone,Copy,Debug)]enum Target{Living(u128),Portal(super::transport::SnakeRoute),Guard}
#[derive(Clone,Copy)]struct Segment{id:u32,uuid:u128,anchor:V,end:V,damage:f32,guard:Option<usize>}
#[derive(Clone)]struct Chain{owner:u128,level:LevelRef,token:Option<u128>,guard:bool,portal:bool,segments:Vec<Segment>,seen:HashSet<u128>,target:Target,age:u8,wait:u8,retract:bool,sharp:f32,start:i64}
#[derive(Default)]struct State{chains:HashMap<u128,Chain>,loaded:VecDeque<u32>}
#[derive(Default)]pub struct Snakes{state:Mutex<State>,spark:Mutex<Option<ParticleKey>>}
fn pose(h:&mut dyn ServerHost,e:EntityRef,a:V,b:V)->bool{
 let d=sub(b,a);let mag=len(d);if !mag.is_finite(){return false}let (yaw,pitch)=if mag>0.001{((-d[0].atan2(d[2])).to_degrees()as f32,(-d[1].atan2(d[0].hypot(d[2]))).to_degrees()as f32)}else{(0.,0.)};
 if !e.teleport_to(h,b,Some([yaw,pitch])){return false}let _=e.set_velocity(h,[0.;3]);
 if let Some(l)=h.living(e){let _=l.set_attribute_base(h,"minecraft:scale",mag.clamp(0.0625,16.));}true
}
fn new_segment(h:&mut dyn ServerHost,o:EntityRef,at:V,guard:Option<usize>,sharp:f32)->Option<Segment>{
 let l=o.level(h)?;if !l.is_loaded(h,at.map(|x|x.floor()as i32)){return None}
 let e=l.spawn_mob(h,KIND,at,SpawnReason::MobSummoned)?;
 let ok=h.mob(e).is_some_and(|m|m.set_no_ai(h,true))&&e.set_no_gravity(h,true)&&e.set_no_physics(h,true)&&e.set_invulnerable(h,true);
 if !ok{let _=e.discard(h);return None}
 let _=e.set_silent(h,true);if let Some(m)=h.mob(e){let _=m.set_can_pick_up_loot(h,false);}
 let Some(uuid)=e.uuid(h)else{let _=e.discard(h);return None};
 let damage=l.with_random(h,|r|10.+r.next_float()*5.).unwrap_or(12.)+sharp;
 Some(Segment{id:e.id(),uuid,anchor:at,end:at,damage,guard})
}
fn resolve(h:&dyn ServerHost,s:Segment)->Option<EntityRef>{h.entity(s.id).filter(|e|e.known_uuid(h)==Some(s.uuid)&&super::kind_of(h,*e).as_deref()==Some(KIND))}
fn end(h:&mut dyn ServerHost,s:Segment){if let Some(e)=resolve(h,s){let _=e.discard(h);}}
fn max_count(guard:bool,portal:bool)->usize{if guard{MAX_GUARD}else if portal{MAX_PORTAL}else{MAX_NORMAL}}
impl Snakes{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut k)=self.spark.lock(){*k=Some(r.particle_key("minecraft:soul_fire_flame"));}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==KIND{if let Ok(mut s)=self.state.lock(){if s.loaded.len()<MAX_BODIES*2{s.loaded.push_back(e.entity)}}}}
 pub fn active(&self,h:&dyn Host,e:EntityRef)->bool{e.known_uuid(h).is_some_and(|u|self.state.lock().is_ok_and(|s|s.chains.contains_key(&u)))}
 fn fx(&self,h:&mut dyn ServerHost,l:LevelRef,p:V){if let Some(k)=self.spark.lock().ok().and_then(|k|*k){let _=l.send_particles(h,&ParticleOptions::simple(k),None,p,[0.2;3],0.015,3);}}
 fn first(&self,h:&mut dyn ServerHost,o:EntityRef,guard:bool,token:Option<u128>,preferred:Option<EntityRef>,portals:&super::transport::Transport)->bool{
  let (Some(l),Some(at),Some(u),Some(stack))=(o.level(h),hand(h,o),o.uuid(h),held(h,o))else{return false};let Some(start)=l.game_time(h)else{return false};
  if !self.state.lock().is_ok_and(|s|s.chains.len()<MAX_OWNERS&&!s.chains.contains_key(&u)&&s.chains.values().map(|s|s.segments.len()).sum::<usize>()<MAX_BODIES){return false}
  let seen=HashSet::new();let target=if guard{Target::Guard}else if let Some(r)=portals.snake_route(h,o,at,&seen){Target::Portal(r)}else if let Some((id,_))=nearest(h,o,at,16.,&seen,preferred){Target::Living(id)}else{return false};
  let level=stack.enchantments().iter().find(|(k,_)|k=="minecraft:sharpness").map(|(_,n)|(*n).clamp(0,10)).unwrap_or(0);
  let sharp=if level>0{0.5+level as f32*0.5}else{0.};
  let Some(s)=new_segment(h,o,at,guard.then_some(0),sharp)else{return false};
  let c=Chain{owner:u,level:l,token,guard,portal:matches!(target,Target::Portal(_)),segments:vec![s],seen,target,age:0,wait:0,retract:false,sharp,start};
  if let Ok(mut st)=self.state.lock(){st.chains.insert(u,c);}else{end(h,s);return false}
  if token.is_some(){if let Some(l)=h.living(o){let _=l.swing(h,Hand::Main,true);}}self.fx(h,l,at);true
 }
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>,portals:&super::transport::Transport)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h=&mut **h;if e.click.stack.item().id(h)!=ITEM||e.click.hand!=Hand::Main{return None}
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Some(Flow::Cancel)};let o=p.entity();if p.game_mode(h)==Some(GameMode::Spectator){return Some(Flow::Cancel)}
  let Some(mut s)=held(h,o).filter(|s|s==e.click.stack)else{return Some(Flow::Cancel)};let Some(l)=o.level(h)else{return Some(Flow::Cancel)};let Some(now)=l.game_time(h)else{return Some(Flow::Cancel)};
  if let Some(f)=read(&data(&s)).filter(|f|f.until>now){
   if self.first(h,o,true,Some(f.token),None,portals){if p.game_mode(h)!=Some(GameMode::Creative){if let Some(l)=h.living(o){let _=l.hurt_and_break(h,EquipmentSlot::MainHand,1);}}}
   *e.cancellation_result=InteractionResult::SuccessServer;return Some(Flow::Cancel)
  }
  if o.is_shift_key_down(h)!=Some(true){msg(h,p,"潜行右击觉醒魔电掠夺者；觉醒后攻击为蛇刃，右击为环卫");return Some(Flow::Cancel)}
  if let Some(f)=read(&data(&s)).filter(|f|f.recover>now){msg(h,p,&format!("魔电掠夺者恢复中：{}秒",(f.recover-now+19)/20));return Some(Flow::Cancel)}
  let Some(i)=p.selected_slot(h)else{return Some(Flow::Cancel)};let token=(p.uuid()^((now as u128)<<32)^l.with_random(h,|r|r.next_int_bound(i32::MAX).unwrap_or(0)as u128).unwrap_or(1)).max(1);
  if write(&mut s,Form{until:now+LIFE,recover:now+LIFE+REC,token})&&p.update_inventory_slot(h,i as u32,s).is_ok(){
   if let Some(l)=h.living(o){let _=l.swing(h,Hand::Main,true);if p.game_mode(h)!=Some(GameMode::Creative){let _=l.hurt_and_break(h,EquipmentSlot::MainHand,1);}}if let Some(at)=o.position(h){self.fx(h,l,at);}
   msg(h,p,"魔电掠夺者已觉醒：30秒；随后恢复60秒");
  }
  *e.cancellation_result=InteractionResult::SuccessServer;Some(Flow::Cancel)
 }
 pub fn attack(&self,h:&mut dyn ServerHost,e:&AttackEntityEvent<'_>,portals:&super::transport::Transport)->Flow{
  let Some(p)=h.players().acting_player()else{return Flow::Continue};let o=p.entity();let Some((_,f))=awake(h,o)else{return Flow::Continue};if p.game_mode(h)==Some(GameMode::Spectator){return Flow::Continue}
  let preferred=h.entity(e.entity as u32).filter(|t|valid(h,o,*t));
  if self.first(h,o,false,Some(f.token),preferred,portals)&&p.game_mode(h)!=Some(GameMode::Creative){if let Some(l)=h.living(o){let _=l.hurt_and_break(h,EquipmentSlot::MainHand,1);}}
  Flow::Cancel
 }
 // Source both upper-body ultimates invoke the real snake controller at
 // frame zero, then consume one form action even when no fragment launches.
 // The rig owns the animation and scoped immunity; a live snake must not
 // cancel its own cast. Player activation remains entirely separate.
 pub fn npc(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,portals:&super::transport::Transport,combos:&super::npc_combo::Combos,tick:u64,damage:f32)->bool{
  if self.active(h,o){return true}
  if super::kind_of(h,o).as_deref()!=Some(NPC)||super::boss_phase::form(h,o)==1||held(h,o).is_none()||!valid(h,o,t){return false}
  let (Some(l),Some(p),Some(q))=(o.level(h),o.position(h),t.position(h))else{return false};
  let Some(code)=l.with_random(h,|r|if r.next_boolean(){super::rig_combo::SWORDSMAN_ULT}else{super::rig_combo::SWORDSMAN_EXTRA_ULT})else{return false};
  if !super::rig_combo::swordsman_range(code,super::dist2(p,q))||!combos.begin_elite_ultimate(h,o,t,tick,damage,code){return false}
  if let Some(guard)=super::rig_combo::swordsman_guard(code){
   let _=self.first(h,o,guard,None,Some(t),portals);
   let _=super::glaive_form::hook(h,o);
  }
  true
 }
 fn next_target(&self,h:&mut dyn ServerHost,o:EntityRef,c:&Chain,at:V,portals:&super::transport::Transport,after_portal:bool)->Option<Target>{
  if c.guard{return Some(Target::Guard)}
  if after_portal{if let Some((u,_))=nearest(h,o,at,14.,&c.seen,None){return Some(Target::Living(u))}}
  if let Some(r)=portals.snake_route(h,o,at,&c.seen){return Some(Target::Portal(r))}
  nearest(h,o,at,12.,&c.seen,None).map(|(u,_)|Target::Living(u))
 }
 fn clean_forms(&self,h:&mut dyn ServerHost,tick:u64){
  if tick%20!=0{return}for p in h.players().server_players().into_iter().take(16){let Some(now)=p.level(h).and_then(|l|l.game_time(h))else{continue};for (i,mut stack) in p.inventory_slots(h).unwrap_or_default(){if stack.item().id(h)!=ITEM{continue}if let Some(mut f)=read(&data(&stack)).filter(|f|f.until>0&&f.until<=now){f.until=0;if write(&mut stack,f){let _=p.update_inventory_slot(h,i,stack);}}
  }}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,portals:&super::transport::Transport){
  self.clean_forms(h,tick);
  let (chains,queue)=match self.state.lock(){Ok(mut s)=>{let n=s.loaded.len().min(16);(std::mem::take(&mut s.chains),s.loaded.drain(..n).collect::<Vec<_>>())},Err(_)=>return};
  let live:HashSet<_>=chains.values().flat_map(|c|c.segments.iter().map(|s|(s.id,s.uuid))).collect();
  for i in queue{if let Some(e)=h.entity(i).filter(|e|super::kind_of(h,*e).as_deref()==Some(KIND)){if !e.known_uuid(h).is_some_and(|u|live.contains(&(i,u))){let _=e.discard(h);}}}
  let mut total=live.len();let mut remaining=HashMap::new();let mut budget=48;
  for (u,mut c)in chains{
   let o=h.entity_by_uuid(EntityUuid(c.owner)).filter(|o|o.level(h)==Some(c.level)&&o.is_alive(h)==Some(true));
   let valid_owner=o.is_some_and(|o|match c.token{Some(token)=>awake(h,o).is_some_and(|(_,f)|f.token==token),None=>held(h,o).is_some()&&super::kind_of(h,o).as_deref()==Some(NPC)&&super::boss_phase::form(h,o)!=1&&h.mob(o).is_some_and(|m|m.no_ai(h)!=Some(true))});
   if !valid_owner||o.is_some_and(|o|!c.guard&&!c.portal&&o.position(h).is_none_or(|p|super::dist2(p,c.segments[0].anchor)>32.*32.))||c.level.game_time(h).is_none_or(|now|now<c.start||now-c.start>400)||c.segments.iter().any(|s|resolve(h,*s).is_none()){for s in c.segments{end(h,s);total=total.saturating_sub(1);}continue}
   let Some(o)=o else{continue};if c.token.is_none(){if let Some(m)=h.mob(o){let _=m.set_target(h,None);let _=m.stop(h);}}
   if c.retract{
    if let Some(s)=c.segments.last_mut(){c.age=c.age.saturating_add(1);let Some(e)=resolve(h,*s)else{continue};let endp=plus(s.end,scale(sub(s.anchor,s.end),1./f64::from((EXTEND+1).saturating_sub(c.age).max(1))));let _=pose(h,e,s.anchor,endp);s.end=endp;
     if c.age>=EXTEND{end(h,*s);c.segments.pop();total=total.saturating_sub(1);c.age=0;}}
    if !c.segments.is_empty(){remaining.insert(u,c);}continue
   }
   if c.guard{
    // All extant guard pieces follow the actual wielder and pulse every five
    // ticks. Deduplicate overlaps in this mobile adapter; native damage still
    // supplies the real hit and knockback.
    let mut struck=HashSet::new();let mut anchor=hand(h,o).unwrap_or([0.;3]);
    let count=c.segments.len();
    for (i,s) in c.segments.iter_mut().enumerate(){
     if let (Some(e),Some(p))=(resolve(h,*s),guard_at(h,o,s.guard.unwrap_or(i))){
      let t=if i+1==count{f64::from(c.age.min(EXTEND))/f64::from(EXTEND)}else{1.};
      let endp=plus(anchor,scale(sub(p,anchor),t));if !clear(h,c.level,anchor,endp){continue}
      s.anchor=anchor;s.end=endp;let _=pose(h,e,anchor,endp);anchor=endp;
      if tick%5==0&&budget>0{if let Some(es)=c.level.entities_in(h,endp.map(|x|x-2.),endp.map(|x|x+2.)){for t in es.into_iter().take(16){if budget==0{break}if valid(h,o,t)&&center(h,t).is_some_and(|p|super::dist2(endp,p)<=4.&&clear(h,c.level,endp,p))&&struck.insert(t.id()){budget-=1;harm(h,o,e,t,s.damage/2.,1.);}}}}
     }
    }
   }
   if c.wait>0{c.wait-=1;if c.wait>0{remaining.insert(u,c);continue}}
   else{c.age=c.age.saturating_add(1);}
   let mut after_portal=false;let mut next_anchor=None;
   if !c.guard&&c.age<=EXTEND{
    let s=c.segments.last_mut().unwrap();let Some(e)=resolve(h,*s)else{continue};
    let dest=match c.target{Target::Living(id)=>h.entity_by_uuid(EntityUuid(id)).filter(|t|valid(h,o,*t)).and_then(|t|center(h,t)),Target::Portal(r)=>Some(r.entrance),_=>None};
    let Some(dest)=dest else{c.retract=true;c.age=0;remaining.insert(u,c);continue};
    let p=plus(s.anchor,scale(sub(dest,s.anchor),f64::from(c.age)/f64::from(EXTEND)));
    if !clear(h,c.level,s.end,p)||!pose(h,e,s.anchor,p){c.retract=true;c.age=0;remaining.insert(u,c);continue}
    s.end=p;self.fx(h,c.level,p);
    if c.age==EXTEND{
     match c.target{
      Target::Living(id)=>{c.seen.insert(id);if budget>0{if let Some(t)=h.entity_by_uuid(EntityUuid(id)).filter(|t|valid(h,o,*t)){budget-=1;harm(h,o,e,t,s.damage,3.);}}c.wait=POST;c.age=EXTEND+1;remaining.insert(u,c);continue},
      Target::Portal(r)=>{if let Some(exit)=portals.snake_exit(h,o,r){c.seen.insert(r.entry);c.seen.insert(r.exit);c.portal=true;after_portal=true;next_anchor=Some(exit);}else{c.retract=true;c.age=0;remaining.insert(u,c);continue}},_=>{}
     }
    }
   }
   if c.age<EXTEND{remaining.insert(u,c);continue}
   let at=next_anchor.unwrap_or_else(||c.segments.last().unwrap().end);
   if c.segments.len()>=max_count(c.guard,c.portal)||total>=MAX_BODIES{c.retract=true;c.age=0;remaining.insert(u,c);continue}
   let Some(target)=self.next_target(h,o,&c,at,portals,after_portal)else{c.retract=true;c.age=0;remaining.insert(u,c);continue};
   let Some(s)=new_segment(h,o,at,if c.guard{Some(c.segments.len())}else{None},c.sharp)else{c.retract=true;c.age=0;remaining.insert(u,c);continue};
   c.portal|=matches!(target,Target::Portal(_));c.target=target;c.segments.push(s);c.age=0;c.wait=0;total+=1;remaining.insert(u,c);
  }
  if let Ok(mut s)=self.state.lock(){s.chains.extend(remaining);}
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn source_chain_limits_and_form(){assert_eq!((LIFE,REC,EXTEND,POST),(600,1200,5,3));assert_eq!(max_count(false,false),5);assert_eq!(max_count(false,true),24);assert_eq!(max_count(true,true),5);let old=Compound::from([("x".into(),Tag::Int(1))]);let f=Form{until:600,recover:1800,token:123};let d=encode(old,f);assert_eq!(read(&d),Some(f));assert_eq!(d.get(&"x".into()),Some(&Tag::Int(1)));}
}
