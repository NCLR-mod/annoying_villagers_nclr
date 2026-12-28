//! Source CombatFishingRodGoal / FishingRodUser: Steve (post-totem) and
//! Angry Steve use Tony in short combat sessions. Native NPC bobber gives
//! clients a real fishing line; server owns a separately bounded hit path.
//! The temporary rod and exact offhand backup are one transactional custody.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::{Arc,Mutex}};
const STEVE:&str="annoying_villagers_nclr:steve";
const ANGRY:&str="annoying_villagers_nclr:angry_steve";
const TONY:&str="annoying_villagers_nclr:tony_the_fishing_rod";
const DONE:&str="av_hero_totem_done_v1";
const MARK:&str="av_npc_tony_session_v1";
const MAX:usize=48;
const MAX_WAIT:u64=55;
const VISUAL_CHANNEL:&str="annoying_villagers_nclr:npc_tony_visual";
const JESSICA_MODEL:&str="annoying_villagers_nclr:item/jessica_the_dark_shield";
const RETURN_FLOAT:&str="annoying_villagers_nclr:item/rod_return_float";
/// The pinned engine resolves only registered standalone model slots.
pub(crate) fn standalone_models(e:&mut StandaloneModelsEvent<'_>){e.models.extend([JESSICA_MODEL.into(),RETURN_FLOAT.into()]);}
const RANGE:f64=32.;
pub fn supports(k:&str)->bool{matches!(k,STEVE|ANGRY)}
fn phase_allowed(k:&str,done:bool)->bool{k==ANGRY||k==STEVE&&done}
fn eligible(h:&dyn Host,e:EntityRef,k:&str)->bool{phase_allowed(k,e.tags(h).is_some_and(|ts|ts.iter().any(|t|t==DONE)))}
#[derive(Clone,Debug,PartialEq)]
struct Custody{original:Option<Compound>}
fn encode(v:&Custody)->Result<Compound,AttachmentError>{
 let mut c=Compound::from([("version".into(),Tag::Int(1))]);if let Some(v)=&v.original{c.insert("original".into(),Tag::Compound(v.clone()));}Ok(c)
}
fn decode(c:&Compound)->Result<Custody,AttachmentError>{
 if !matches!(c.get(&"version".into()),Some(Tag::Int(1))){return Err(AttachmentError::Decode)}
 let original=match c.get(&"original".into()){Some(Tag::Compound(v))=>Some(v.clone()),None=>None,_=>return Err(AttachmentError::Decode)};
 Ok(Custody{original})
}
static SLOT:AttachmentType<Custody>=AttachmentType{namespace:"annoying_villagers_nclr",name:"npc_tony_offhand_v1",default:||Custody{original:None},codec:Some(AttachmentCodec{encode,decode}),copy_on_death:false,sync:false};
fn read(h:&mut dyn ServerHost,e:EntityRef)->Result<Option<Custody>,AttachmentError>{SLOT.get_existing(h,Holder::Entity(e.id()))}
fn held(h:&dyn Host,e:EntityRef)->Option<ItemStack>{h.living(e)?.equipment(h,EquipmentSlot::OffHand)}
fn custom(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(v))=>v.clone(),_=>Compound::new()}}
pub fn temporary(h:&dyn Host,s:&ItemStack)->bool{s.item().id(h)==TONY&&matches!(custom(s).get(&MARK.into()),Some(Tag::String(v)) if !v.to_string_lossy().is_empty())}
fn owned(h:&dyn Host,s:&ItemStack,u:u128)->bool{temporary(h,s)&&matches!(custom(s).get(&MARK.into()),Some(Tag::String(v)) if v.to_string_lossy()==format!("{u:032x}"))}
fn mark(s:&mut ItemStack,u:u128)->bool{let mut c=custom(s);c.insert(MARK.into(),Tag::String(format!("{u:032x}").as_str().into()));s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(c))])).is_ok()}
fn off(e:EntityRef)->ItemPlace{ItemPlace::Strict(Box::new(ItemPlace::Equipment{entity:e.id(),slot:EquipmentSlot::OffHand}))}
fn take_temp(h:&mut dyn ServerHost,e:EntityRef)->bool{
 let Some(u)=e.known_uuid(h)else{return false};
 match read(h,e){Ok(Some(_))=>return held(h,e).as_ref().is_some_and(|s|owned(h,s,u)),Err(_)=>return false,Ok(None)=>{}}
 let prior=held(h,e);if prior.as_ref().is_some_and(|s|temporary(h,s)){return false}
 let original=match prior.as_ref(){Some(s)=>match s.to_saved_nbt(h){Some(v)=>Some(v),None=>return false},None=>None};
 let Some(mut rod)=super::make_stack(h,TONY)else{return false};if !mark(&mut rod,u){return false}
 let place=off(e);let res=ItemResource::of(&rod);
 h.transaction(|h,tx|{
  if let Some(s)=&prior{let r=ItemResource::of(s);if place.extract(h,tx,&r,s.count())!=s.count(){return Err(())}}
  if place.insert(h,tx,&res,1)!=1||SLOT.set(h,Holder::Entity(e.id()),Custody{original}).is_err(){return Err(())}
  Ok(())
 }).is_ok()
}
/// Restore the exact stashed item and remove only our marked rod. If something
/// else filled the offhand, restore the real old stack to the real NPC bag.
pub fn restore(h:&mut dyn ServerHost,e:EntityRef)->bool{
 let Some(u)=e.known_uuid(h)else{return false};let current=held(h,e);
 let data=match read(h,e){Ok(v)=>v,Err(_)=>return false};
 let marked=current.as_ref().is_some_and(|s|owned(h,s,u));
 if data.is_none()&&!marked{return true}
 let original=match data.as_ref().and_then(|v|v.original.as_ref()){Some(n)=>match ItemStack::from_saved_nbt(h,n){Some(s)=>Some(s),None=>return false},None=>None};
 let place=off(e);let bag=super::inventory_viewer::bag(e);
 h.transaction(|h,tx|{
  if marked{let s=current.as_ref().ok_or(())?;let r=ItemResource::of(s);if place.extract(h,tx,&r,s.count())!=s.count(){return Err(())}}
  if let Some(s)=&original{let r=ItemResource::of(s);let n=s.count();
   let placed=if current.is_none()||marked{place.insert(h,tx,&r,n)}else{bag.insert_any(h,tx,&r,n)};
   if placed!=n{return Err(())}
  }
  if data.is_some()&&SLOT.remove(h,Holder::Entity(e.id())).is_err(){return Err(())}
  Ok(())
 }).is_ok()
}
/// On death, only the exact real item in unresolved custody contributes loot.
/// The synthetic marked Tony never qualifies as a drop.
pub fn loot(h:&mut dyn ServerHost,e:EntityRef)->Option<ItemStack>{
 let j=read(h,e).ok()??;let n=j.original?;
 let Some(l)=h.living(e)else{return None};
 if [EquipmentSlot::MainHand,EquipmentSlot::OffHand].iter().any(|slot|l.equipment(h,*slot).and_then(|v|v.to_saved_nbt(h)).as_ref()==Some(&n)){return None}
 ItemStack::from_saved_nbt(h,&n)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]enum Action{Pull,Jessica,SelfPull,Around}
impl Action{fn victim(self)->bool{matches!(self,Self::Pull|Self::Jessica)}}
fn choose_action(k:&str,rol:f64,dist:f64,escape:bool,sticky:bool)->Action{
 if escape{return Action::Around}
 if sticky{return Action::Pull}
 if k==STEVE{if rol<0.5{Action::Jessica}else if rol<0.7{Action::Pull}else if rol<0.9{Action::SelfPull}else{Action::Around}}
 else if rol<0.3{Action::Pull}else if rol<0.7||dist>8.{Action::SelfPull}else{Action::Around}
}
fn escape(dist:f64,health:f32,max:f32,roll:f64)->bool{dist<=5.||(max>0.&&health<=max*0.45&&roll<0.40)}
fn should_restore(uses:u8,sticky:bool,roll:f64)->bool{uses>=3||uses>=2&&!sticky&&roll<=0.5}
fn chance(seed:u128,now:u64,salt:u64)->f64{
 let mut n=seed as u64^(seed>>64)as u64^now.wrapping_mul(0x9e3779b97f4a7c15)^salt.wrapping_mul(0xbf58476d1ce4e5b9);
 n=(n^(n>>30)).wrapping_mul(0xbf58476d1ce4e5b9);n=(n^(n>>27)).wrapping_mul(0x94d049bb133111eb);n^=n>>31;
 (n>>11)as f64/(1u64<<53)as f64
}
fn interval(u:u128,t:u64,s:u64,base:u64,extra:u64)->u64{base+(chance(u,t,s)*(extra+1)as f64).floor()as u64}
fn unit(delta:[f64;3])->Option<([f64;3],f64)>{let n=delta.iter().map(|v|v*v).sum::<f64>().sqrt();(n.is_finite()&&n>1e-5).then(||(delta.map(|v|v/n),n))}
fn delta(a:[f64;3],b:[f64;3])->[f64;3]{std::array::from_fn(|i|a[i]-b[i])}
fn mid(h:&dyn Host,e:EntityRef,ratio:f64)->Option<[f64;3]>{let p=e.position(h)?;Some([p[0],p[1]+e.dimensions(h)?.get(1)?*ratio,p[2]])}
fn impulse(from:[f64;3],to:[f64;3],power:f64,boost:f64)->Option<[f64;3]>{let (dir,_)=unit(delta(to,from))?;Some([dir[0]*power,(dir[1]*power+boost).max(boost),dir[2]*power])}
fn pull(h:&mut dyn ServerHost,e:EntityRef,to:[f64;3],power:f64,boost:f64)->bool{
 let Some(v)=mid(h,e,0.5).and_then(|p|impulse(p,to,power,boost))else{return false};
 if let Some(m)=h.mob(e){let _=m.stop(h);}
 let _=e.reset_fall_distance(h);
 e.push(h,v)
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct Target{id:u32,uuid:u128}
fn target(h:&mut dyn ServerHost,t:EntityRef)->Option<Target>{Some(Target{id:t.id(),uuid:t.uuid(h)?})}
fn valid(h:&dyn ServerHost,o:EntityRef,t:Target)->Option<EntityRef>{
 let e=h.entity(t.id).filter(|e|e.known_uuid(h)==Some(t.uuid)&&e.is_alive(h)==Some(true)&&e.id()!=o.id()&&e.level(h)==o.level(h)&&super::skills::safe_target(h,*e)&&!super::friends(h,o,*e)&&h.living(*e).is_some())?;
 (super::dist2(o.position(h)?,e.position(h)?)<=RANGE*RANGE).then_some(e)
}
fn anchor_score(dist:f64,dy:f64,leaf:bool,dot:f64,escape:bool)->f64{
 dist+if leaf{1000.}else{0.}+dy.max(0.)*4.+if escape{-dot*90.}else if dot>0.75{-60.}else{(0.35-dot.min(0.35))*35.}
}
fn select_anchor(h:&dyn ServerHost,o:EntityRef,t:EntityRef,action:Action,escape:bool)->Option<[f64;3]>{
 if action.victim(){return None}
 let level=o.level(h)?;let start=o.eye_position(h)?;let p=o.position(h)?;let q=t.position(h)?;
 if action==Action::SelfPull{
  let hit=level.clip(h,start,t.eye_position(h)?,ClipBlock::Collider,ClipFluid::None)?;
  if !hit.miss&&!hit.world_border{return Some(hit.location)}
  return None
 }
 let toward=unit([q[0]-p[0],0.,q[2]-p[2]]).map(|v|v.0).unwrap_or([0.,0.,1.]);
 let mut best:Option<(f64,[f64;3])>=None;
 // Source scores surrounding exposed solids/leaves in a radius of twelve.
 // Instead of scanning every voxel, raycasts find the actual first anchors.
 for i in 0..16{
  let a=i as f64*std::f64::consts::TAU/16.;
  for dy in [2.0f64,6.,10.]{
   let flat=(144.-dy*dy).sqrt();
   let endpoint=[p[0]+a.cos()*flat,p[1]+dy,p[2]+a.sin()*flat];
   let Some(hit)=level.clip(h,start,endpoint,ClipBlock::Collider,ClipFluid::None)else{continue};
   if hit.miss||hit.world_border||!level.is_loaded(h,hit.block){continue}
   let v=delta(hit.location,p);let Some((n,d))=unit([v[0],0.,v[2]])else{continue};
   let full=super::dist2(p,hit.location).sqrt();if !(3.0..=12.5).contains(&full){continue}
   let leaf=level.block(h,hit.block).is_some_and(|b|b.id(h).ends_with("_leaves"));
   let dot=toward[0]*n[0]+toward[2]*n[2];let score=anchor_score(full,v[1],leaf,dot,escape);
   let _=d;
   if best.as_ref().is_none_or(|b|score>b.0){best=Some((score,hit.location));}
  }
 }
 best.map(|v|v.1).or_else(||if escape{Some([p[0]-toward[0]*6.,p[1]+2.,p[2]-toward[2]*6.])}else{None})
}
fn face(h:&mut dyn ServerHost,e:EntityRef,at:[f64;3]){if let Some(m)=h.mob(e){let _=m.stop(h);let _=m.set_target(h,None);let _=m.look_at(h,at);}}
// Visual-only payload and return rope. Neither the client model nor its
// wire state can create, move, damage or drop a real item.
#[derive(Clone,Copy,Debug,PartialEq)]
struct RodFrame{owner:u32,phase:u8,shield:bool,start:[f64;3],end:[f64;3]}
impl RodFrame{
 fn encode(self)->Vec<u8>{
  let mut b=Vec::with_capacity(54);b.extend(self.owner.to_le_bytes());b.push(self.phase);b.push(u8::from(self.shield));
  for v in self.start.into_iter().chain(self.end){b.extend(v.to_le_bytes());}b
 }
 fn decode(b:&[u8])->Option<Self>{
  if b.len()!=54||b[4]>2||b[5]>1{return None}
  let owner=u32::from_le_bytes(b[..4].try_into().ok()?);if owner==0{return None}
  let mut coords=[0.;6];for (i,v) in coords.iter_mut().enumerate(){*v=f64::from_le_bytes(b[6+i*8..14+i*8].try_into().ok()?);if !v.is_finite(){return None}}
  let start=[coords[0],coords[1],coords[2]];let end=[coords[3],coords[4],coords[5]];
  if super::dist2(start,end)>48.*48.{return None}
  Some(Self{owner,phase:b[4],shield:b[5]!=0,start,end})
 }
}
#[derive(Clone)]struct Visual{frame:RodFrame,dim:String,tick:i64,model:Option<ModelRef>}
#[derive(Clone,Copy)]struct ReturnFx{uuid:u128,cursor:[f64;3],shield:bool,start:u64}
fn cast_origin(h:&dyn Host,o:EntityRef)->Option<[f64;3]>{let p=o.position(h)?;let eye=o.eye_position(h)?;Some([p[0],eye[1]-0.1,p[2]])}
fn return_step(cursor:[f64;3],destination:[f64;3])->([f64;3],bool){
 let Some((dir,dist))=unit(delta(destination,cursor))else{return(destination,true)};
 if dist<=0.55+1.85{return(destination,true)}
 (std::array::from_fn(|i|cursor[i]+dir[i]*1.85),false)
}
pub(crate) fn send_visual(h:&mut dyn ServerHost,o:EntityRef,phase:u8,shield:bool,end:[f64;3]){
 let(Some(level),Some(start))=(o.level(h),cast_origin(h,o))else{return};
 let f=RodFrame{owner:o.id(),phase,shield,start,end};let b=f.encode();
 if RodFrame::decode(&b).is_none(){return}
 let id=PayloadId(VISUAL_CHANNEL.into());
 for p in h.players().server_players().into_iter().take(16){
  if p.level(h)==Some(level)&&p.entity().position(h).is_some_and(|at|super::dist2(at,start)<=48.*48.){let _=p.send_payload(h,&id,PayloadBytes(b.clone()));}
 }
}
#[derive(Clone,Debug)]struct Flight{action:Action,anchor:Option<[f64;3]>,cursor:[f64;3],start:u64}
#[derive(Clone,Debug)]struct Session{uuid:u128,kind:String,target:Target,sticky:Option<Target>,uses:u8,next:u64,flight:Option<Flight>}
#[derive(Default)]struct State{sessions:HashMap<u32,Session>,gate:HashMap<u128,u64>,recovery:VecDeque<u32>,returns:HashMap<u32,ReturnFx>}
#[derive(Default)]pub struct NpcRods{state:Mutex<State>,authorized:Mutex<Option<(u32,u32)>>,visuals:Mutex<HashMap<u32,Visual>>}
impl NpcRods{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}if let Ok(mut a)=self.authorized.lock(){*a=None;}if let Ok(mut v)=self.visuals.lock(){v.clear();}}
 pub fn duplicate_damage(&self,e:&LivingIncomingDamageEvent<'_>)->bool{
  if e.source.causing<=0||e.source.causing!=e.source.direct||e.entity<=0||!matches!(e.source.damage_type,"minecraft:mob_attack"|"minecraft:mob_attack_no_aggro"){return false}
  let a=e.source.causing as u32;let t=e.entity as u32;
  let active=self.state.lock().is_ok_and(|s|s.sessions.get(&a).is_some_and(|v|v.flight.is_some()));
  let allowed=self.authorized.lock().ok().and_then(|v|*v);
  active&&allowed!=Some((a,t))
 }
 pub fn register(self:&Arc<Self>,r:&mut dyn Registrar){r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(VISUAL_CHANNEL.into()),Some(self.clone()));}
 pub fn draw(&self,h:&dyn ClientHost,e:&mut RenderLevelStageEvent<'_>){
  if e.stage!=RenderLevelStage::AfterLevel{return}
  let Some(dim)=h.local_player().and_then(|p|p.level(h)).and_then(|l|l.dimension().id(h))else{return};
  let now=e.view.game_time;let mut lines=Vec::new();
  if let Ok(mut visuals)=self.visuals.lock(){
   visuals.retain(|_,v|v.dim==dim&&now>=v.tick&&now-v.tick<7);
   for v in visuals.values().take(MAX){
    let f=v.frame;if super::dist2(f.start,e.view.camera)>48.*48.{continue}
    // Outbound line is the actual native NPC bobber; only the original
    // client-side return needs a custom line after native reel removes it.
    if f.phase==1{lines.push(WorldLine::new(f.start,f.end,0xff30251e,1.5,WorldDepth::Tested));}
    if let Some(model)=v.model{
     if f.shield{
      let yaw=(f.end[0]-f.start[0]).atan2(f.end[2]-f.start[2])+(now.rem_euclid(18) as f64*std::f64::consts::TAU/18.);
      let(c,s)=(yaw.cos()as f32*0.8,yaw.sin()as f32*0.8);
      let tr=[c,0.,s,-(c+s)*0.5,0.,0.8,0.,-0.4,-s,0.,c,-(c-s)*0.5];
      let _=e.draw.draw_model_instances(model,&[ModelInstance::new(f.end,tr,0xffffffff,LightCoords::FULL_BRIGHT,Overlay::NONE)]);
     }else if f.phase==1{
      // Reuse the actual built-in vanilla eight-pixel hook sprite through
      // a thin standalone model rather than painting a new float or spawning one.
      let yaw=(e.view.camera[0]-f.end[0]).atan2(e.view.camera[2]-f.end[2]);
      let(c,s)=(yaw.cos()as f32*0.25,yaw.sin()as f32*0.25);
      let tr=[c,0.,s,-(c+s)*0.5,0.,0.25,0.,-0.125,-s,0.,c,-(c-s)*0.5];
      let _=e.draw.draw_model_instances(model,&[ModelInstance::new(f.end,tr,0xffffffff,LightCoords::FULL_BRIGHT,Overlay::NONE)]);
     }
    }
   }
  }
  let usage=e.draw.usage();lines.truncate(usage.line_capacity.saturating_sub(usage.lines)as usize);if !lines.is_empty(){let _=e.draw.lines(&lines);}
 }
 fn tick_returns(&self,h:&mut dyn ServerHost,now:u64){
  let entries=self.state.lock().map(|s|s.returns.clone()).unwrap_or_default();
  for (id,mut v) in entries{
   let owner=h.entity(id).filter(|e|e.known_uuid(h)==Some(v.uuid)&&e.is_alive(h)==Some(true));
   let Some(o)=owner else{if let Ok(mut s)=self.state.lock(){s.returns.remove(&id);}continue};
   let Some(at)=cast_origin(h,o)else{if let Ok(mut s)=self.state.lock(){s.returns.remove(&id);}continue};
   let (next,finished)=return_step(v.cursor,at);
   if finished||now.saturating_sub(v.start)>=55||super::dist2(at,v.cursor)>48.*48.{
    send_visual(h,o,2,false,at);if let Ok(mut s)=self.state.lock(){s.returns.remove(&id);}continue
   }
   v.cursor=next;send_visual(h,o,1,v.shield,next);if let Ok(mut s)=self.state.lock(){if s.returns.get(&id).is_some_and(|r|r.uuid==v.uuid){s.returns.insert(id,v);}}
  }
 }
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if supports(e.kind){if let Ok(mut s)=self.state.lock(){if s.recovery.len()<128&&!s.recovery.contains(&e.entity){s.recovery.push_back(e.entity);}}}}
 pub fn busy(&self,h:&dyn Host,e:EntityRef)->bool{self.state.lock().is_ok_and(|s|s.recovery.contains(&e.id())||s.sessions.get(&e.id()).is_some_and(|x|e.known_uuid(h)==Some(x.uuid)&&x.flight.is_some()))}
 pub fn stopping(&self,h:&mut dyn ServerHost){let ids=self.state.lock().map(|s|s.sessions.keys().copied().chain(s.recovery.iter().copied()).collect::<Vec<_>>()).unwrap_or_default();for id in ids{if let Some(e)=h.entity(id){self.pause(h,e,0);}}self.reset();}
 pub fn pause(&self,h:&mut dyn ServerHost,e:EntityRef,now:u64)->bool{
  let session=self.state.lock().ok().and_then(|mut s|{s.returns.remove(&e.id());s.sessions.remove(&e.id())});
  if let Some(at)=cast_origin(h,e){send_visual(h,e,2,false,at);}
  if let Some(s)=session{if e.known_uuid(h)==Some(s.uuid){let _=e.reel_in_fishing_hook(h);if s.flight.is_some(){super::poses::send(h,e,super::poses::CLEAR);}if let Ok(mut map)=self.state.lock(){map.gate.insert(s.uuid,now+interval(s.uuid,now,17,60,60));}}}
  let restored=restore(h,e);
  if let Ok(mut s)=self.state.lock(){s.recovery.retain(|id|*id!=e.id());if !restored&&s.recovery.len()<128{s.recovery.push_back(e.id());}}
  restored
 }
 pub fn engage(&self,h:&mut dyn ServerHost,o:EntityRef,k:&str,t:EntityRef,now:u64,ranged:&super::ranged_npc::RangedNpc)->bool{
  if !supports(k)||!eligible(h,o,k){return false}
  let (Some(u),Some(l),Some(m),Some(pos))=(o.uuid(h),h.living(o),h.mob(o),o.position(h))else{return false};
  if m.no_ai(h)!=Some(false)||o.is_passenger(h)==Some(true)||l.used_item_hand(h).is_some(){return false}
  let existing=self.state.lock().ok().and_then(|s|s.sessions.get(&o.id()).cloned().filter(|s|s.uuid==u));
  if existing.as_ref().is_some_and(|s|s.flight.is_some()){return true}
  if existing.as_ref().is_some_and(|s|now<s.next){return false}
  if existing.is_none(){
   let admitted=self.state.lock().is_ok_and(|mut s|{s.gate.retain(|_,v|*v>now);if s.sessions.len()>=MAX||s.gate.len()>=256||s.recovery.contains(&o.id())||s.gate.contains_key(&u){false}else{s.gate.insert(u,now+20);true}});
   if !admitted||chance(u,now,1)>0.15{return false}
  }
  let Some(mut target_id)=target(h,t)else{return false};let mut s=existing.unwrap_or(Session{uuid:u,kind:k.to_owned(),target:target_id,sticky:None,uses:0,next:now,flight:None});
  s.sticky=s.sticky.filter(|t|valid(h,o,*t).is_some());
  if should_restore(s.uses,s.sticky.is_some(),chance(u,now,2)){self.pause(h,o,now);return false}
  if let Some(sticky)=s.sticky{target_id=sticky;}
  let Some(t)=valid(h,o,target_id)else{self.pause(h,o,now);return false};
  let d=super::dist2(pos,t.position(h).unwrap_or(pos)).sqrt();
  let escaping=escape(d,l.health(h).unwrap_or(100.),l.max_health(h).unwrap_or(100.),chance(u,now,3));
  let action=choose_action(k,chance(u,now,4),d,escaping,s.sticky.is_some());
  let anchor=select_anchor(h,o,t,action,escaping);
  let Some(destination)=anchor.or_else(||mid(h,t,if action.victim(){0.55}else{0.45}))else{return false};
  let Some(origin)=cast_origin(h,o)else{return false};let Some((dir,_))=unit(delta(destination,origin))else{return false};
  if !ranged.pause(h,o)||!take_temp(h,o){return false}
  face(h,o,destination);
  if l.used_item_hand(h).is_some(){let _=l.release_using_item(h);}
  if o.launch_fishing_hook(h,dir.map(|v|v*1.65)).is_none(){self.pause(h,o,now);return false}
  let _=l.swing(h,Hand::Off,true);let _=o.play_sound(h,"minecraft:entity.fishing_bobber.throw",1.,1.);
  super::poses::send(h,o,super::poses::ROD_CAST);
  if action==Action::Jessica{send_visual(h,o,0,true,origin);}
  s.uses=s.uses.saturating_add(1);s.target=target_id;s.flight=Some(Flight{action,anchor,cursor:origin,start:now});
  if let Ok(mut st)=self.state.lock(){st.sessions.insert(o.id(),s);}true
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64,blocked:impl Fn(&dyn ServerHost,EntityRef)->bool){
  self.tick_returns(h,now);
  let recovery=self.state.lock().map(|mut s|{let n=s.recovery.len().min(8);s.recovery.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();
  for id in recovery{if let Some(o)=h.entity(id).filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).is_some_and(|k|supports(&k))){
   let _=o.uuid(h);if !restore(h,o){if let Ok(mut s)=self.state.lock(){if s.recovery.len()<128{s.recovery.push_back(id);}}}
  }}
  let sessions=self.state.lock().map(|s|s.sessions.clone()).unwrap_or_default();
  for (id,mut s) in sessions{
   let Some(o)=h.entity(id).filter(|e|e.known_uuid(h)==Some(s.uuid)&&e.is_alive(h)==Some(true))else{if let Ok(mut st)=self.state.lock(){st.sessions.remove(&id);}continue};
   let invalid=blocked(h,o)||!eligible(h,o,&s.kind)||h.mob(o).is_none_or(|m|m.no_ai(h)!=Some(false))||o.is_passenger(h)==Some(true)||!held(h,o).as_ref().is_some_and(|v|owned(h,v,s.uuid));
   let t=valid(h,o,s.target);
   if invalid||t.is_none(){self.pause(h,o,now);continue}
   let t=t.unwrap();
   let Some(mut f)=s.flight.take()else{if now>s.next+80{self.pause(h,o,now);}continue};
   let Some(level)=o.level(h)else{self.pause(h,o,now);continue};
   let Some(to)=f.anchor.or_else(||mid(h,t,if f.action.victim(){0.55}else{0.45}))else{self.pause(h,o,now);continue};
   face(h,o,to);
   let mut success=false;let mut finish=now.saturating_sub(f.start)>=MAX_WAIT;let mut dest=to;
   if !finish{
    if let Some((dir,dist))=unit(delta(to,f.cursor)){
     let next=std::array::from_fn(|i|f.cursor[i]+dir[i]*dist.min(1.65));
     let hit=level.clip(h,f.cursor,next,ClipBlock::Collider,ClipFluid::None);
     if !level.is_loaded(h,next.map(|v|v.floor()as i32)){finish=true}
     else if let Some(hit)=hit{
      if !hit.miss||hit.world_border{
       finish=true;if !hit.world_border{f.cursor=hit.location;}
       // A true block anchor may end the cast at its surface, not on
       // the far side of an intervening wall.
       if !f.action.victim()&&!hit.world_border&&f.anchor.is_some()&&super::dist2(hit.location,to)<=1.5*1.5{success=true;dest=hit.location;}
      }else{f.cursor=next;if dist<=1.65+0.55{finish=true;success=true;}}
     }else{finish=true}
    }else{finish=true;success=true}
   }
   if finish{
    let _=o.reel_in_fishing_hook(h);let _=o.play_sound(h,"minecraft:entity.fishing_bobber.retrieve",1.,1.);
    if success {
     if f.action.victim(){
      // Check the current complete sight line. Native visual bobbers
      // cannot grant a pull or a Jessica strike through a newly built wall.
      if o.eye_position(h).zip(mid(h,t,0.55)).and_then(|(a,b)|level.clip(h,a,b,ClipBlock::Collider,ClipFluid::None)).is_some_and(|h|h.miss&&!h.world_border){
       if let Some(at)=mid(h,o,0.45){let _=pull(h,t,at,1.05,0.20);}
       if f.action==Action::Pull{
        let roll=chance(s.uuid,now,9);let stick=0.30+chance(s.uuid,now,10)*0.20;
        if s.sticky==Some(s.target){if roll<0.35{s.sticky=None}}
        else if roll<stick{s.sticky=Some(s.target)}
       }
       if f.action==Action::Jessica{
        if let Ok(mut a)=self.authorized.lock(){*a=Some((id,t.id()));}
        let hit=t.hurt(h,"minecraft:mob_attack",10.,Some(o),Some(o))==Some(true);
        if let Ok(mut a)=self.authorized.lock(){*a=None;}
        if hit{let _=t.play_sound(h,"minecraft:item.shield.block",1.,0.8);}
       }
      }
     }else{let _=pull(h,o,dest,1.25,0.25);}
    }
    let at=if success{dest}else{f.cursor};let shield=f.action==Action::Jessica;
    if let Some(origin)=cast_origin(h,o){
     if super::dist2(origin,at)<=48.*48.{send_visual(h,o,1,shield,at);if let Ok(mut st)=self.state.lock(){if st.sessions.get(&id).is_some_and(|q|q.uuid==s.uuid){st.returns.insert(id,ReturnFx{uuid:s.uuid,cursor:at,shield,start:now});}}}
    }
    s.next=now+interval(s.uuid,now,11,30,20);
   }else{if f.action==Action::Jessica{send_visual(h,o,0,true,f.cursor);}s.flight=Some(f);}
   if let Ok(mut st)=self.state.lock(){if st.sessions.get(&id).is_some_and(|v|v.uuid==s.uuid){st.sessions.insert(id,s);}}
  }
 }
}
impl IPayloadHandler for NpcRods{
 fn handle(&self,b:PayloadBytes,c:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
  let Some(f)=RodFrame::decode(&b.0)else{return Ok(())};
  let(Ok(p),Ok(h))=(c.player(),c.client_host())else{return Ok(())};
  let Some(l)=p.level(h)else{return Ok(())};let Some(tick)=l.game_time(h)else{return Ok(())};let Some(dim)=l.dimension().id(h)else{return Ok(())};
  if f.phase==2{if let Ok(mut map)=self.visuals.lock(){map.remove(&f.owner);}return Ok(())}
  if !p.entity().position(h).is_some_and(|at|super::dist2(at,f.start)<=64.*64.){return Ok(())}
  let model=if f.shield{Identifier::parse_namespaced(JESSICA_MODEL).and_then(|id|h.render_assets().model(&id).ok())}else if f.phase==1{Identifier::parse_namespaced(RETURN_FLOAT).and_then(|id|h.render_assets().model(&id).ok())}else{None};
  if let Ok(mut map)=self.visuals.lock(){
   map.retain(|_,v|v.dim==dim&&tick>=v.tick&&tick-v.tick<7);
   if map.len()<MAX||map.contains_key(&f.owner){map.insert(f.owner,Visual{frame:f,dim,tick,model});}
  }
  Ok(())
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn source_return_line_and_real_shield_payload(){
  let f=RodFrame{owner:3,phase:1,shield:true,start:[0.;3],end:[9.,2.,-1.]};assert_eq!(RodFrame::decode(&f.encode()),Some(f));
  let mut b=f.encode();b[5]=2;assert!(RodFrame::decode(&b).is_none());
  let(next,done)=return_step([10.,0.,0.],[0.;3]);assert!(!done);assert!((next[0]-8.15).abs()<1e-9);
  assert_eq!(return_step([1.,0.,0.],[0.;3]),([0.;3],true));
 }
 #[test]fn source_users_and_totem_gate(){assert!(!phase_allowed(STEVE,false));assert!(phase_allowed(STEVE,true));assert!(phase_allowed(ANGRY,false));assert!(!phase_allowed("annoying_villagers_nclr:alex",true));}
 #[test]fn source_combat_weights_session_and_escape(){assert_eq!(choose_action(STEVE,0.49,8.,false,false),Action::Jessica);assert_eq!(choose_action(STEVE,0.69,8.,false,false),Action::Pull);assert_eq!(choose_action(STEVE,0.89,8.,false,false),Action::SelfPull);assert_eq!(choose_action(ANGRY,0.7,9.,false,false),Action::SelfPull);assert_eq!(choose_action(ANGRY,0.99,4.,true,true),Action::Around);assert!(escape(5.,50.,50.,1.));assert!(escape(10.,22.5,50.,0.39));assert!(!escape(10.,22.6,50.,0.0));assert!(!should_restore(1,false,0.));assert!(should_restore(2,false,0.49));assert!(!should_restore(2,true,0.49));assert!(should_restore(3,true,0.99));for k in 1..100{assert!((60..=120).contains(&interval(k,40,2,60,60)));assert!((30..=50).contains(&interval(k,40,5,30,20)));}}
 #[test]fn real_offhand_journal_codec_is_exact(){let n=Compound::from([("id".into(),Tag::String("minecraft:diamond_sword".into())),("count".into(),Tag::Int(1)),("components".into(),Tag::Compound(Compound::from([("minecraft:damage".into(),Tag::Int(9))])))]);let j=Custody{original:Some(n)};assert_eq!(decode(&encode(&j).unwrap()).unwrap(),j);assert!(decode(&Compound::new()).is_err());assert!(decode(&encode(&Custody{original:None}).unwrap()).unwrap().original.is_none());}
 #[test]fn source_pull_y_boost_and_anchor_priority(){assert_eq!(impulse([0.;3],[3.,0.,0.],1.05,0.2),Some([1.05,0.2,0.]));assert_eq!(impulse([0.;3],[0.,-3.,0.],1.25,0.25),Some([0.,0.25,0.]));assert!(impulse([0.;3],[0.;3],1.25,0.25).is_none());assert!(anchor_score(10.,5.,true,0.,false)>anchor_score(12.,10.,false,0.,false));assert!(anchor_score(10.,2.,false,-1.,true)>anchor_score(10.,2.,false,1.,true));}
}
