//! Java TransporterFragment and paired PortalEntity, with explicit mobile
//! controls and authoritative inventory-backed coordinates. Teleports never
//! force-load or overwrite terrain; destinations must actually fit each body.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const KIND:&str="annoying_villagers_nclr:portal";
pub const ITEM:&str="annoying_villagers_nclr:transporter_fragment";
const GREG:&str="annoying_villagers_nclr:herobrine_greg";
const CASTER:&str="annoying_villagers_nclr:transporter_herobrine_clone";
const MARK:&str="av_portal_v1_";
const LINK:&str="av_portal_link_v1_";
const SAVED:&str="TransporterSavedLocation";
const MAX:usize=48;
const OWNER_MAX:usize=6;
const LIFE:i64=200;
const TRAVEL_CD:i64=30;
const SINK:i64=40;
const RANGE:f64=32.;
const DUR:u32=300;
type V=[f64;3];
fn plus(a:V,b:V)->V{std::array::from_fn(|i|a[i]+b[i])}
fn sub(a:V,b:V)->V{std::array::from_fn(|i|a[i]-b[i])}
fn scale(v:V,f:f64)->V{v.map(|x|x*f)}
fn dot(a:V,b:V)->f64{(0..3).map(|i|a[i]*b[i]).sum()}
fn len(v:V)->f64{dot(v,v).sqrt()}
fn norm(v:V)->Option<V>{let n=len(v);(n>1e-6&&n.is_finite()).then(||scale(v,1./n))}
fn horizontal(v:V)->Option<V>{norm([v[0],0.,v[2]])}
fn yaw(v:V)->f32{(-v[0].atan2(v[2])).to_degrees()as f32}
fn normal(yaw:f32)->V{let (s,c)=f64::from(yaw).to_radians().sin_cos();[-s,0.,c]}
fn right(n:V)->V{[n[2],0.,-n[0]]}
fn motion(v:V,n:V,out:V,side:f64)->V{let f=dot(v,n).abs().max(len(v)*0.35);let s=dot(v,right(n));let next=plus(plus(scale(out,f*side),scale(right(out),s)),[0.,v[1],0.]);if dot(next,next)<0.035{scale(out,0.25*side)}else{next}}
fn dim(h:&dyn Host,l:LevelRef)->Option<String>{l.dimension().id(h)}
fn pos_ok(l:LevelRef,h:&dyn ServerHost,p:V,w:f64,height:f64,ground:bool)->bool{
 if !p.iter().all(|x|x.is_finite())||!w.is_finite()||!height.is_finite(){return false}
 let w=w.max(0.04);let height=height.max(0.04);
 let Some(b)=l.world_border(h)else{return false};if p[0]-w<b[0]||p[2]-w<b[1]||p[0]+w>b[2]||p[2]+w>b[3]{return false}
 let low=[p[0]-w,p[1],p[2]-w];let high=[p[0]+w,p[1]+height,p[2]+w];
 for x in [low[0],high[0]]{for z in [low[2],high[2]]{for y in [low[1]-0.1,high[1]]{if !l.is_loaded(h,[x.floor()as i32,y.floor()as i32,z.floor()as i32]){return false}}}}
 if l.has_collisions(h,[low[0],low[1],low[2],high[0],high[1],high[2]])!=Some(false){return false}
 if ground{
  let block=p.map(|x|x.floor()as i32);let below=[block[0],block[1]-1,block[2]];
  if !l.has_collisions(h,[p[0]-0.25,p[1]-0.4,p[2]-0.25,p[0]+0.25,p[1],p[2]+0.25]).is_some_and(|b|b){return false}
  if !l.block(h,below).is_some_and(|b|!matches!(b.id(h).as_str(),"minecraft:magma_block"|"minecraft:cactus"|"minecraft:campfire"|"minecraft:soul_campfire"|"minecraft:powder_snow")){return false}
  if ![block,[block[0],(p[1]+height-0.01).floor()as i32,block[2]]].into_iter().all(|p|l.fluid_state(h,p).is_some_and(|f|f.is_empty())){return false}
 }
 true
}
fn ground(h:&dyn ServerHost,l:LevelRef,p:V,w:f64,height:f64)->Option<V>{
 let p=[p[0].floor()+0.5,p[1].floor(),p[2].floor()+0.5];
 for dy in [0.,1.,-1.,2.,-2.,3.,-3.,-4.]{let q=[p[0],p[1]+dy,p[2]];if pos_ok(l,h,q,w,height,true){return Some(q)}}None
}
fn portal_spot(h:&dyn ServerHost,l:LevelRef,p:V,solid_ground:bool)->Option<V>{
 if !solid_ground&&pos_ok(l,h,p,1.1,2.2,false){return Some(p)}
 for offset in [[0.,0.,0.],[1.,0.,0.],[-1.,0.,0.],[0.,0.,1.],[0.,0.,-1.]]{if let Some(at)=ground(h,l,plus(p,offset),1.1,2.2){return Some(at)}}None
}
fn look(h:&dyn ServerHost,o:EntityRef)->Option<V>{
 let l=o.level(h)?;let eye=o.eye_position(h)?;let v=o.view_vector(h)?;let hit=l.clip(h,eye,plus(eye,scale(v,RANGE)),ClipBlock::Collider,ClipFluid::None)?;
 if let Some(t)=l.ray_trace_entities(h,eye,hit.location,0.15,Some(o)).and_then(|es|es.into_iter().filter(|t|super::skills::safe_target(h,t.entity)).min_by(|a,b|a.distance.total_cmp(&b.distance))){return t.entity.position(h)}
 Some(if hit.miss{hit.location}else{let b=hit.block;let n=match hit.face{BlockFace::Down=>[0,-1,0],BlockFace::Up=>[0,1,0],BlockFace::North=>[0,0,-1],BlockFace::South=>[0,0,1],BlockFace::West=>[-1,0,0],BlockFace::East=>[1,0,0],_=>[0,0,0]};[f64::from(b[0]+n[0])+0.5,f64::from(b[1]+n[1]),f64::from(b[2]+n[2])+0.5]})
}
#[derive(Clone,Debug,PartialEq)]struct Location{dimension:String,at:V}
fn data(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(d))=>d.clone(),_=>Compound::new()}}
fn decode(d:&Compound)->Option<Location>{let Tag::Compound(t)=d.get(&SAVED.into())?else{return None};let Tag::String(dim)=t.get(&"Dimension".into())?else{return None};let dimension=dim.to_string_lossy();let coord=|key:&str|match t.get(&key.into()){Some(Tag::Double(v))=>Some(f64::from_bits(*v)),_=>None};let at=[coord("X")?,coord("Y")?,coord("Z")?];(Identifier::parse(&dimension).is_ok()&&at.iter().all(|x|x.is_finite())).then_some(Location{dimension,at})}
fn encode(mut d:Compound,loc:Option<&Location>)->Compound{
 if let Some(l)=loc{d.insert(SAVED.into(),Tag::compound([("Dimension",Tag::String(l.dimension.as_str().into())),("X",Tag::Double(l.at[0].to_bits())),("Y",Tag::Double(l.at[1].to_bits())),("Z",Tag::Double(l.at[2].to_bits()))]));}else{d.remove(&SAVED.into());}d
}
fn slot(p:PlayerRef,h:&dyn Host,hand:Hand)->Option<u32>{if hand==Hand::Main{p.selected_slot(h).map(|n|n as u32)}else{Some(40)}}
fn inv(h:&dyn Host,p:PlayerRef,slot:u32)->Option<ItemStack>{p.inventory_slots(h)?.into_iter().find(|(i,_)|*i==slot).map(|(_,s)|s)}
fn has_dur(s:&ItemStack,n:u32)->bool{s.damage()<=DUR.saturating_sub(n)}
fn spend(h:&mut dyn ServerHost,p:PlayerRef,hand:Hand,n:i32){if p.game_mode(h)!=Some(GameMode::Creative){if let Some(l)=h.living(p.entity()){let _=l.hurt_and_break(h,if hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand},n);}}}
fn sound(h:&mut dyn ServerHost,l:LevelRef,p:V,pitch:f32){let _=l.play_sound(h,"minecraft:entity.enderman.teleport",p,SoundSource::Neutral,0.9,pitch);}
fn tell(h:&mut dyn ServerHost,p:PlayerRef,s:&str){let _=p.action_bar(h,Text::literal(s));}
fn usable(h:&dyn ServerHost,p:PlayerRef)->bool{p.entity().is_alive(h)==Some(true)&&matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative))}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]struct Meta{owner:u128,start:i64,yaw:i32,order:u8}
impl Meta{
 fn tag(self)->String{format!("{MARK}{:032x}_{}_{}_{}",self.owner,self.start,self.yaw,self.order)}
 fn parse(s:&str)->Option<Self>{let mut p=s.strip_prefix(MARK)?.split('_');let u=p.next()?;if u.len()!=32{return None}let owner=u128::from_str_radix(u,16).ok()?;let start=p.next()?.parse().ok()?;let yaw=p.next()?.parse().ok()?;let order=p.next()?.parse().ok()?;(owner!=0&&start>=0&&(-36000..=36000).contains(&yaw)&&order<OWNER_MAX as u8&&p.next().is_none()).then_some(Self{owner,start,yaw,order})}
 fn normal(self)->V{normal(self.yaw as f32/100.)}
}
fn meta(h:&dyn Host,e:EntityRef)->Option<Meta>{e.tags(h)?.iter().find_map(|t|Meta::parse(t))}
fn linked(h:&dyn Host,e:EntityRef)->Option<u128>{e.tags(h)?.iter().find_map(|t|{let id=t.strip_prefix(LINK)?;if id.len()!=32{return None}u128::from_str_radix(id,16).ok().filter(|u|*u!=0)})}
fn pair(h:&mut dyn ServerHost,a:EntityRef,b:EntityRef)->bool{
 let (Some(x),Some(y))=(a.known_uuid(h),b.known_uuid(h))else{return false};if x==y||linked(h,a).is_some()||linked(h,b).is_some(){return false}
 let a_tag=format!("{LINK}{y:032x}");let b_tag=format!("{LINK}{x:032x}");
 if !a.add_tag(h,&a_tag){return false}if !b.add_tag(h,&b_tag){let _=a.remove_tag(h,&a_tag);return false}true
}
fn configure(h:&mut dyn ServerHost,e:EntityRef,m:Meta)->bool{
 let Some(mob)=h.mob(e)else{return false};let ok=mob.set_no_ai(h,true)&&e.set_no_gravity(h,true)&&e.set_no_physics(h,true)&&e.set_invulnerable(h,true)&&e.set_rotation(h,m.yaw as f32/100.,0.);
 let _=mob.set_can_pick_up_loot(h,false);let _=e.set_silent(h,true);let _=e.set_velocity(h,[0.;3]);ok
}
#[derive(Clone)]struct Pending{level:LevelRef,origin:V,where_to:V,start:i64,slot:u32,stack:ItemStack,others:Vec<(u128,V)>}
#[derive(Default)]struct State{entries:HashMap<u32,u128>,loaded:VecDeque<u32>,cooldown:HashMap<u128,u64>,pending:HashMap<u128,Pending>,support:HashMap<u128,i64>}
#[derive(Default)]pub struct Transport{state:Mutex<State>,spark:Mutex<Option<ParticleKey>>}
fn npc_caster(k:&str)->bool{matches!(k,GREG|CASTER)}
fn portal_user(k:&str)->bool{super::skills::is_boss(k)||super::null_weapons::is_weapon(k)}
// DragonMeteoriteEntity is a PathfinderMob in the original, not a
// Projectile, HerobrineMob or NullWeapon. The original Herobrine-owned
// gate therefore does not transfer it, even when the dragon aims at its
// center; a native port projectile must not accidentally bypass that rule.
fn npc_gate_transfers(kind:&str,owner_kind:&str)->bool{
 kind!=super::reaper_dragons::METEOR||!portal_user(owner_kind)
}
const METEOR_ENTRANCE:f64=24.;
const METEOR_EXIT:f64=18.;
fn center(at:V,height:f64)->Option<V>{
 if !at.iter().all(|v|v.is_finite())||!height.is_finite()||height<=0.{return None}
 Some(plus(at,[0.,height*0.5,0.]))
}
// Source AABB inflated by 24 intersects the entrance portal's actual AABB.
// Exit-to-target is the original spherical 18-block check. The projectile
// score is entrance distance squared + .35 * exit distance squared.
fn meteor_route_score(source:V,source_size:[f64;2],entrance:V,entrance_size:[f64;2],exit:V,target:V)->Option<f64>{
 if !source.iter().chain(entrance.iter()).chain(exit.iter()).chain(target.iter()).all(|n|n.is_finite())||
 !source_size.iter().chain(entrance_size.iter()).all(|v|v.is_finite()&&*v>0.){return None}
 let horizontal=METEOR_ENTRANCE+(source_size[0]+entrance_size[0])*0.5;
 let vertical=METEOR_ENTRANCE+(source_size[1]+entrance_size[1])*0.5;
 let d=sub(source,entrance);
 if d[0].abs()>=horizontal||d[2].abs()>=horizontal||d[1].abs()>=vertical{return None}
 let out=super::dist2(exit,target);if out>METEOR_EXIT*METEOR_EXIT{return None}
 let score=super::dist2(source,entrance)+out*0.35;
 score.is_finite().then_some(score)
}
fn active_pair(a:Meta,b:Meta,now:i64)->bool{
 a.owner==b.owner&&now>=a.start&&now>=b.start&&now-a.start<LIFE&&now-b.start<LIFE
}
// Reject duplicate or malformed persistent pairing tags instead of using the
// first one from an unordered set. This only narrows the new route selection.
fn unique_tag<'a>(tags:impl Iterator<Item=&'a str>,prefix:&str)->Option<&'a str>{
 let mut matching=tags.filter(|t|t.starts_with(prefix));let tag=matching.next()?;
 matching.next().is_none().then_some(tag)
}
fn route_fields(h:&dyn Host,e:EntityRef)->Option<(Meta,u128)>{
 let tags=e.tags(h)?;
 let m=Meta::parse(unique_tag(tags.iter().map(|s|s.as_str()),MARK)?)?;
 let id=unique_tag(tags.iter().map(|s|s.as_str()),LINK)?.strip_prefix(LINK)?;
 if id.len()!=32{return None}
 Some((m,u128::from_str_radix(id,16).ok().filter(|u|*u!=0)?))
}
fn eligible(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{
 if t.is_alive(h)!=Some(true)||t.vehicle(h).is_some()||!t.passengers(h).unwrap_or_default().is_empty(){return false}
 let Some(k)=super::kind_of(h,t)else{return false};if super::hazards::controlled(&k)||k==KIND||matches!(k.as_str(),super::reaper_dragons::DRAGON|super::reaper_dragons::CRYSTAL|super::golem_arms::KIND|super::black_fire::KIND|super::vacuum_slice::KIND)||super::elite_knocked::controlled(&k){return false}
 if k==super::reaper_dragons::METEOR&&super::kind_of(h,o).is_some_and(|ok|!npc_gate_transfers(&k,&ok)){return false}
 if h.projectile(t).is_some(){return true}
 let Some(ok)=super::kind_of(h,o)else{return false};
 if npc_caster(&ok){return portal_user(&k)&&!npc_caster(&k)}
 if k=="minecraft:player"{return h.players().server_players().into_iter().any(|p|p.entity().id()==t.id()&&usable(h,p))}
 !portal_user(&k)&&!h.entity_type_is_enemy(&k)&&!matches!(k.as_str(),"minecraft:armor_stand"|"minecraft:ender_dragon"|"minecraft:wither")&&h.living(t).is_some()
}
fn intersects(h:&dyn Host,t:EntityRef,at:V)->bool{
 let Some(p)=t.position(h)else{return false};let d=sub(p,at);let Some([w,height])=t.dimensions(h)else{return false};
 if d[0].abs()<=1.2+w*0.5&&d[2].abs()<=1.2+w*0.5&&d[1]<2.3&&d[1]+height>=-0.1{return true}
 // Approximate the source swept AABB for fast native projectiles.
 let Some(v)=t.velocity(h)else{return false};if len(v)>8.{return false}
 for i in 1..=4{let q=sub(d,scale(v,f64::from(i)/4.));if q[0].abs()<1.2+w*0.5&&q[2].abs()<1.2+w*0.5&&q[1]<2.3&&q[1]+height>=-0.1{return true}}false
}
#[derive(Clone,Copy,Debug)]pub struct SnakeRoute{pub entry:u128,pub exit:u128,pub entrance:V,pub destination:V}
impl Transport{
 pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut k)=self.spark.lock(){*k=Some(r.particle_key("minecraft:portal"));}}
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default()}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==KIND{if let Ok(mut s)=self.state.lock(){if s.loaded.len()<MAX*2{s.loaded.push_back(e.entity)}}}}
 fn particles(&self,h:&mut dyn ServerHost,l:LevelRef,at:V,n:i32){if let Some(k)=self.spark.lock().ok().and_then(|k|*k){let _=l.send_particles(h,&ParticleOptions::simple(k),None,[at[0],at[1]+0.4,at[2]],[0.65,0.35,0.65],0.05,n);}}
 fn entries(&self,h:&dyn ServerHost,o:EntityRef)->Vec<(EntityRef,Meta)>{
  let Some(u)=o.known_uuid(h)else{return vec![]};let Some(l)=o.level(h)else{return vec![]};let Some(now)=l.game_time(h)else{return vec![]};
  let entries=self.state.lock().map(|s|s.entries.clone()).unwrap_or_default();entries.into_iter().filter_map(|(id,uuid)|{let e=h.entity(id).filter(|e|e.known_uuid(h)==Some(uuid)&&e.level(h)==Some(l)&&super::kind_of(h,*e).as_deref()==Some(KIND))?;let m=meta(h,e)?;(m.owner==u&&now>=m.start&&now-m.start<LIFE).then_some((e,m))}).collect()
 }
 // A snake segment may explicitly route through one real, reciprocal portal
 // pair belonging to a compatible faction. No imaginary exits or forced loads.
 pub fn snake_route(&self,h:&dyn ServerHost,o:EntityRef,at:V,seen:&std::collections::HashSet<u128>)->Option<SnakeRoute>{
  let l=o.level(h)?;let now=l.game_time(h)?;
  let entries=self.state.lock().ok()?.entries.clone();
  entries.into_iter().filter_map(|(id,u)|{
   if seen.contains(&u){return None}
   let e=h.entity(id).filter(|e|e.known_uuid(h)==Some(u)&&e.level(h)==Some(l)&&super::kind_of(h,*e).as_deref()==Some(KIND))?;
   let m=meta(h,e)?;if now<m.start||now-m.start>=LIFE{return None}
   let owner=h.entity_by_uuid(EntityUuid(m.owner)).filter(|e|e.level(h)==Some(l)&&e.is_alive(h)==Some(true))?;
   if owner.id()!=o.id()&&!super::friends(h,o,owner){return None}
   let exit=linked(h,e)?;if seen.contains(&exit){return None}
   let peer=h.entity_by_uuid(EntityUuid(exit)).filter(|t|t.level(h)==Some(l)&&super::kind_of(h,*t).as_deref()==Some(KIND)&&linked(h,*t)==Some(u))?;
   let other=meta(h,peer)?;if other.owner!=m.owner||now<other.start||now-other.start>=LIFE{return None}
   let p=plus(e.position(h)?,[0.,1.1,0.]);let q=plus(peer.position(h)?,[0.,1.1,0.]);
   if super::dist2(at,p)>64.*64.||!l.clip(h,at,p,ClipBlock::Collider,ClipFluid::None).is_some_and(|v|v.miss){return None}
   Some(SnakeRoute{entry:u,exit,entrance:p,destination:q})
  }).min_by(|a,b|super::dist2(at,a.entrance).total_cmp(&super::dist2(at,b.entrance)))
 }
 // The DragonMeteorite source asks HerobrineUtil.getProjectilePortalAim
 // once, before the actual launch. It does not retarget on portal expiry.
 // Pick only real registered, loaded, reciprocal pairs, with source ownership
 // and the port's existing faction safety. Original ownerless portals have
 // no valid representation in this port and are not fabricated.
 pub(crate) fn meteor_aim(&self,h:&dyn ServerHost,dragon:EntityRef,summoner:EntityRef,target:EntityRef)->Option<V>{
  let l=dragon.level(h)?;let now=l.game_time(h)?;
  if summoner.level(h)!=Some(l)||target.level(h)!=Some(l)||target.is_alive(h)!=Some(true){return None}
  let sz=dragon.dimensions(h)?;let source=center(dragon.position(h)?,sz[1])?;
  let target_center=center(target.position(h)?,target.dimensions(h)?[1])?;
  let entries=self.state.lock().ok()?.entries.clone();
  let mut best:Option<(f64,u128,V)>=None;
  for (&id,&u) in &entries{
   let candidate=(||{
    let e=h.entity(id).filter(|e|e.known_uuid(h)==Some(u)&&e.level(h)==Some(l)&&e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(KIND))?;
    let (m,exit)=route_fields(h,e)?;
    let owner=h.entity_by_uuid(EntityUuid(m.owner)).filter(|o|o.level(h)==Some(l)&&o.is_alive(h)==Some(true))?;
    let owner_kind=super::kind_of(h,owner)?;
    if !portal_user(&owner_kind)||!(owner.id()==summoner.id()||super::friends(h,summoner,owner)){return None}
    if exit==u{return None}
    let peer=h.entity_by_uuid(EntityUuid(exit)).filter(|p|entries.get(&p.id())==Some(&exit)&&p.known_uuid(h)==Some(exit)&&p.level(h)==Some(l)&&p.is_alive(h)==Some(true)&&super::kind_of(h,*p).as_deref()==Some(KIND))?;
    let (other,back)=route_fields(h,peer)?;if back!=u||!active_pair(m,other,now){return None}
    let es=e.dimensions(h)?;let p=center(e.position(h)?,es[1])?;
    let q=center(peer.position(h)?,peer.dimensions(h)?[1])?;
    if !l.is_loaded(h,p.map(|v|v.floor()as i32))||!l.is_loaded(h,q.map(|v|v.floor()as i32)){return None}
    Some((meteor_route_score(source,sz,p,es,q,target_center)?,u,p))
   })();
   if let Some((score,u,p))=candidate{
    if best.as_ref().is_none_or(|(s,id,_)|score.total_cmp(s).then_with(||u.cmp(id)).is_lt()){best=Some((score,u,p))}
   }
  }
  best.map(|(_,_,p)|p)
 }
 pub fn snake_exit(&self,h:&dyn ServerHost,o:EntityRef,r:SnakeRoute)->Option<V>{
  let l=o.level(h)?;let now=l.game_time(h)?;let e=h.entity_by_uuid(EntityUuid(r.entry))?;let t=h.entity_by_uuid(EntityUuid(r.exit))?;
  if e.level(h)!=Some(l)||t.level(h)!=Some(l)||linked(h,e)!=Some(r.exit)||linked(h,t)!=Some(r.entry){return None}
  let a=meta(h,e)?;let b=meta(h,t)?;if a.owner!=b.owner||now<a.start||now<b.start||now-a.start>=LIFE||now-b.start>=LIFE{return None}
  let owner=h.entity_by_uuid(EntityUuid(a.owner))?;if !super::friends(h,o,owner)&&owner.id()!=o.id(){return None}
  let dest=plus(t.position(h)?,[0.,1.1,0.]);(super::dist2(dest,r.destination)<1.).then_some(dest)
 }
 fn create(&self,h:&mut dyn ServerHost,o:EntityRef,at:V,y:f32,order:u8)->Option<EntityRef>{
  let l=o.level(h)?;let m=Meta{owner:o.uuid(h)?,start:l.game_time(h)?,yaw:(y*100.).round()as i32,order};
  if Meta::parse(&m.tag()).is_none()||!self.state.lock().is_ok_and(|s|s.entries.len()<MAX){return None}
  let e=l.spawn_mob(h,KIND,at,SpawnReason::MobSummoned)?;
  if !configure(h,e,m)||!e.add_tag(h,&m.tag()){let _=e.discard(h);return None}let Some(u)=e.uuid(h)else{let _=e.discard(h);return None};
  if !self.state.lock().is_ok_and(|mut s|{if s.entries.len()>=MAX{false}else{s.entries.insert(e.id(),u);true}}){let _=e.discard(h);return None}
  sound(h,l,at,0.8);self.particles(h,l,at,12);Some(e)
 }
 fn discard(&self,h:&mut dyn ServerHost,e:EntityRef){let _=e.discard(h);if let Ok(mut s)=self.state.lock(){s.entries.remove(&e.id());}}
 fn open(&self,h:&mut dyn ServerHost,p:PlayerRef,target:V)->bool{
  let o=p.entity();if !usable(h,p)||p.has_item_cooldown(h,ITEM)==Some(true){return false}
  let (Some(l),Some(at),Some(eye),Some(off))=(o.level(h),o.position(h),o.eye_position(h),inv(h,p,40).filter(|s|s.item().id(h)==ITEM&&has_dur(s,1)))else{return false};
  let _=off;
  let Some(site)=portal_spot(h,l,target,true)else{tell(h,p,"传送门需要已加载的安全空地");return false};
  if super::dist2(at,site)>(RANGE+4.).powi(2){return false}
  let mut own=self.entries(h,o);own.sort_by_key(|(_,m)|(m.start,m.order));if own.len()>=OWNER_MAX||own.iter().any(|(e,_)|e.position(h).is_some_and(|p|super::dist2(p,site)<9.)){tell(h,p,"传送门间距至少3格，最多6个");return false}
  let order=(0..OWNER_MAX as u8).find(|n|own.iter().all(|(_,m)|m.order!=*n)).unwrap_or(0);
  let pend=own.iter().rev().find(|(e,_)|linked(h,*e).is_none()).map(|(e,_)|*e);
  let y=yaw(sub(eye,site));let Some(e)=self.create(h,o,site,y,order)else{return false};
  if let Some(a)=pend{if !pair(h,a,e){self.discard(h,e);return false}}
  spend(h,p,Hand::Off,1);let _=p.set_item_cooldown(h,ITEM,20);tell(h,p,if pend.is_some(){"传送门已连接，可穿行；10秒后消失"}else{"第一个传送门已开启，再生成一个形成连接"});true
 }
 fn save(&self,h:&mut dyn ServerHost,p:PlayerRef,target:Option<V>,clear:bool)->bool{
  if !usable(h,p){return false}let o=p.entity();let Some(i)=slot(p,h,Hand::Main)else{return false};let Some(mut s)=inv(h,p,i).filter(|s|s.item().id(h)==ITEM)else{return false};let Some(l)=o.level(h)else{return false};
  let loc=if clear{None}else{let Some(at)=target.and_then(|q|ground(h,l,q,0.35,1.95))else{tell(h,p,"未找到已加载的安全传送点");return false};let Some(dimension)=dim(h,l)else{return false};Some(Location{dimension,at})};
  if s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(encode(data(&s),loc.as_ref())))] )).is_err()||p.update_inventory_slot(h,i,s).is_err(){return false}
  if let Some(loc)=loc{tell(h,p,&format!("已保存传送点 {:.0} {:.0} {:.0}，对空气潜行右击传送",loc.at[0],loc.at[1],loc.at[2]));}else{tell(h,p,"已清除传送点");}true
 }
 fn prepare(&self,h:&mut dyn ServerHost,p:PlayerRef)->bool{
  let o=p.entity();if !usable(h,p)||p.has_item_cooldown(h,ITEM)==Some(true)||o.vehicle(h).is_some(){return false}
  let (Some(l),Some(origin),Some(i))=(o.level(h),o.position(h),slot(p,h,Hand::Main))else{return false};
  let Some(s)=inv(h,p,i).filter(|s|s.item().id(h)==ITEM&&has_dur(s,10))else{return false};
  let Some(dest)=decode(&data(&s))else{tell(h,p,"碎片未保存位置，请先点击地面");return false};
  if dim(h,l).as_deref()!=Some(dest.dimension.as_str())||!pos_ok(l,h,dest.at,0.35,1.95,true){tell(h,p,"传送点必须在当前维度、已加载并安全");return false}
  let Some(start)=l.game_time(h)else{return false};let mut others=Vec::new();
  if let Some(es)=l.entities_in(h,origin.map(|x|x-5.),origin.map(|x|x+5.)){for a in es.into_iter().take(32){
   let Some(k)=super::kind_of(h,a)else{continue};
   if a.id()==o.id()||k=="minecraft:player"||portal_user(&k)||super::hazards::controlled(&k)||k==KIND||!super::skills::safe_target(h,a)||super::elite_knocked::controlled(&k)||matches!(k.as_str(),super::reaper_dragons::DRAGON|super::reaper_dragons::CRYSTAL)||a.vehicle(h).is_some()||!a.passengers(h).unwrap_or_default().is_empty()||a.is_alive(h)!=Some(true)||h.living(a).is_none(){continue}
   if let (Some(u),Some(at))=(a.known_uuid(h),a.position(h)){if super::dist2(origin,at)<=25.{others.push((u,sub(at,origin)));}}
   if others.len()>=12{break}
  }}
  if !self.state.lock().is_ok_and(|mut st|{if st.pending.len()>=16||st.pending.contains_key(&p.uuid()){false}else{st.pending.insert(p.uuid(),Pending{level:l,origin,where_to:dest.at,start,slot:i,stack:s,others});true}}){return false}
  let _=p.set_item_cooldown(h,ITEM,20);sound(h,l,origin,0.6);tell(h,p,"传送准备中（2秒）：保持碎片与附近位置");true
 }
 pub fn item(&self,side:&mut HostSide,event:&mut RightClickItemEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h=&mut **h;if event.click.stack.item().id(h)!=ITEM{return None}
  *event.cancellation_result=InteractionResult::SuccessServer;
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player)else{return Some(Flow::Cancel)};
  let o=p.entity();if event.click.hand==Hand::Off{if let Some(target)=look(h,o){self.open(h,p,target);}}
  else if o.is_shift_key_down(h)==Some(true){self.prepare(h,p);}
  else if let Some(target)=look(h,o){self.save(h,p,Some(target),false);}
  Some(Flow::Cancel)
 }
 pub fn block(&self,side:&mut HostSide,event:&mut RightClickBlockEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h=&mut **h;if !event.click.stack.is_some_and(|s|s.item().id(h)==ITEM){return None}
  *event.cancellation_result=InteractionResult::SuccessServer;
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player)else{return Some(Flow::Cancel)};
  let o=p.entity();let b=event.click.pos;let n=event.click.hit.face;let target=[f64::from(b[0]+n[0])+0.5,f64::from(b[1]+n[1]),f64::from(b[2]+n[2])+0.5];
  if event.click.hand==Hand::Off{self.open(h,p,target);}else{let clear=o.is_shift_key_down(h)==Some(true);self.save(h,p,Some(target),clear);}
  Some(Flow::Cancel)
 }
 pub fn interact(&self,side:&mut HostSide,event:&EntityInteractEvent<'_>)->Option<InteractionResult>{
  match side{HostSide::Client(h)=>event.stack.is_some_and(|s|s.item().id(*h)==ITEM).then_some(InteractionResult::Consume),HostSide::Server(h)=>{
   if !event.stack.is_some_and(|s|s.item().id(*h)==ITEM){return None}let h=&mut **h;let result=Some(InteractionResult::SuccessServer);let Some(p)=h.players().acting_player()else{return result};
   let Some(t)=h.entity(event.entity as u32).filter(|t|t.level(h)==p.level(h)&&t.is_alive(h)==Some(true))else{return result};let Some(at)=t.position(h)else{return result};
   if event.hand==Hand::Off{self.open(h,p,at);}else{let clear=p.entity().is_shift_key_down(h)==Some(true);self.save(h,p,Some(at),clear);}result
  }}
 }
 fn tick_pending(&self,h:&mut dyn ServerHost){
  let pending=self.state.lock().map(|s|s.pending.clone()).unwrap_or_default();
  for (u,a) in pending{
   let player=h.players().server_players().into_iter().find(|p|p.uuid()==u);
   let keep=player.and_then(|p|{let o=p.entity();let now=a.level.game_time(h)?;let age=now.saturating_sub(a.start);
    if !usable(h,p)||o.level(h)!=Some(a.level)||o.vehicle(h).is_some()||slot(p,h,Hand::Main)!=Some(a.slot)||inv(h,p,a.slot).as_ref()!=Some(&a.stack)||!o.position(h).is_some_and(|q|super::dist2(q,a.origin)<=25.){return None}
    if age<0{return None}if age<SINK{if age%5==0{let at=o.position(h)?;self.particles(h,a.level,at,8);}return Some(())}
    if !pos_ok(a.level,h,a.where_to,0.35,1.95,true){tell(h,p,"目的地不再安全，传送取消");return None}
    if !o.teleport_to(h,a.where_to,None){tell(h,p,"传送失败，未消耗碎片耐久");return None}
    spend(h,p,Hand::Main,10);let _=p.set_item_cooldown(h,ITEM,20);let _=o.reset_fall_distance(h);let _=o.set_velocity(h,[0.;3]);
    for (id,off) in a.others{let Some(t)=h.entity_by_uuid(EntityUuid(id)).filter(|t|t.level(h)==Some(a.level)&&t.is_alive(h)==Some(true)&&t.vehicle(h).is_none()&&t.passengers(h).unwrap_or_default().is_empty()&&t.position(h).is_some_and(|q|super::dist2(q,a.origin)<=25.))else{continue};let Some([w,height])=t.dimensions(h)else{continue};let target=plus(a.where_to,off);
     if let Some(q)=ground(h,a.level,target,w/2.,height){if t.teleport_to(h,q,None){let _=t.reset_fall_distance(h);let _=t.set_velocity(h,[0.;3]);}}
    }
    sound(h,a.level,a.where_to,1.2);self.particles(h,a.level,a.where_to,24);tell(h,p,"已传送至保存地点，消耗10耐久");None
   });
   if keep.is_none(){if let Ok(mut s)=self.state.lock(){s.pending.remove(&u);}}
  }
 }
 fn npc_pair(&self,h:&mut dyn ServerHost,o:EntityRef,a:V,b:V,grounded:bool)->bool{
  let Some(l)=o.level(h)else{return false};let (Some(a),Some(b))=(portal_spot(h,l,a,grounded),portal_spot(h,l,b,grounded))else{return false};if super::dist2(a,b)<9.{return false}
  let entries=self.entries(h,o);if entries.len()+2>OWNER_MAX||entries.iter().any(|(e,_)|e.position(h).is_some_and(|p|super::dist2(p,a)<9.||super::dist2(p,b)<9.)){return false}
  let free:Vec<_>=(0..OWNER_MAX as u8).filter(|n|entries.iter().all(|(_,m)|m.order!=*n)).take(2).collect();if free.len()!=2{return false}
  let Some(first)=self.create(h,o,a,yaw(sub(b,a)),free[0])else{return false};
  let Some(second)=self.create(h,o,b,yaw(sub(a,b)),free[1])else{self.discard(h,first);return false};
  if !pair(h,first,second){self.discard(h,first);self.discard(h,second);return false}true
 }
 pub fn support(&self,h:&mut dyn ServerHost,o:EntityRef,near:&[(EntityRef,V,String)],enemy:Option<EntityRef>){
  let (Some(l),Some(pos),Some(u))=(o.level(h),o.position(h),o.known_uuid(h))else{return};
  if !h.mob(o).is_some_and(|m|m.no_ai(h)!=Some(true))||!npc_caster(&super::kind_of(h,o).unwrap_or_default()){return}
  let Some(now)=l.game_time(h)else{return};let ready=self.state.lock().is_ok_and(|mut s|{if s.support.len()>128{s.support.retain(|_,v|*v>now);}let end=s.support.entry(u).or_insert(now+400);if *end>now{false}else{*end=now+40;true}});if !ready{return}
  if self.entries(h,o).len()+2>OWNER_MAX{return}
  let mut allies:Vec<_>=near.iter().filter(|(e,p,k)|e.id()!=o.id()&&portal_user(k)&&!npc_caster(k)&&e.is_alive(h)==Some(true)&&e.vehicle(h).is_none()&&super::dist2(pos,*p)<=48.*48.).collect();
  allies.sort_by(|a,b|super::dist2(pos,a.1).total_cmp(&super::dist2(pos,b.1)));
  let mut made=false;
  // Protect the actual incoming game arrow with a real paired portal. Never
  // redirect it through walls, and preserve its native owner and item data.
  'arrows:for (arrow,p,_k) in near.iter().filter(|(_,_,k)|matches!(k.as_str(),"minecraft:arrow"|"minecraft:spectral_arrow")).take(12){
   let Some(a)=h.projectile(*arrow).and_then(|v|v.owner(h)).filter(|a|!super::friends(h,o,*a))else{continue};let Some(v)=arrow.velocity(h).and_then(norm)else{continue};
   for (_ally,q,_) in allies.iter().take(8){let center=[q[0],q[1]+1.,q[2]];let d=sub(center,*p);let along=dot(d,v);
    if !(1.0..=24.).contains(&along)||len(sub(d,scale(v,along)))>1.5{continue}
    let Some(attacker)=a.position(h)else{continue};let Some(dir)=horizontal(sub(*q,attacker))else{continue};
    let entrance=plus(*p,scale(v,(along*0.35).clamp(1.,4.)));let entrance=[entrance[0],entrance[1]-1.1,entrance[2]];
    let exit=sub(attacker,scale(dir,2.5));if self.npc_pair(h,o,entrance,exit,false){made=true;break 'arrows}
   }
  }
  if !made{for (a,p,_) in allies.iter().take(8){
    let hp=h.living(*a).and_then(|l|l.health(h).zip(l.max_health(h))).map(|(x,y)|x/y).unwrap_or(1.);
    let threat=h.mob(*a).and_then(|m|m.target(h)).map(|t|t.entity()).or(enemy).filter(|t|super::skills::safe_target(h,*t)&&!super::friends(h,o,*t));
    let Some(t)=threat else{continue};let Some(q)=t.position(h)else{continue};let Some(dir)=horizontal(sub(q,*p))else{continue};
    let (entrance,exit)=if hp<0.25{let away=scale(dir,-1.);(plus(*p,scale(away,1.35)),plus(pos,scale(away,4.)))}else if super::dist2(*p,q)>=144.{(plus(*p,scale(dir,1.75)),plus(q,scale(dir,2.5)))}else{continue};
    if self.npc_pair(h,o,entrance,exit,true){made=true;break}
  }}
  if made{if let Ok(mut st)=self.state.lock(){st.support.insert(u,now+400+(u as i64&399));}if let Some(l)=h.living(o){let _=l.swing(h,Hand::Main,true);}self.particles(h,l,pos,16);}
 }
 pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
  self.tick_pending(h);
  let queue=self.state.lock().map(|mut s|{let n=s.loaded.len().min(8);s.loaded.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();
  for id in queue{let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).as_deref()==Some(KIND))else{continue};let Some(u)=e.uuid(h)else{continue};if self.state.lock().is_ok_and(|s|s.entries.get(&id)==Some(&u)){continue}
   let ok=meta(h,e).is_some_and(|m|e.level(h).and_then(|l|l.game_time(h)).is_some_and(|now|now>=m.start&&now-m.start<LIFE)&&configure(h,e,m));
   if !ok||!self.state.lock().is_ok_and(|mut s|{if s.entries.len()>=MAX{false}else{s.entries.insert(id,u);true}}){let _=e.discard(h);}
  }
  let entries=self.state.lock().map(|s|s.entries.clone()).unwrap_or_default();let mut entries:Vec<_>=entries.into_iter().collect();entries.sort_by_key(|e|e.0);if !entries.is_empty(){let n=entries.len();entries.rotate_left(tick as usize%n)}
  let mut budget=24u8;
  for (id,u) in entries{
   let Some(e)=h.entity(id).filter(|e|e.known_uuid(h)==Some(u)&&super::kind_of(h,*e).as_deref()==Some(KIND))else{if let Ok(mut s)=self.state.lock(){s.entries.remove(&id);}continue};
   let (Some(l),Some(m),Some(p))=(e.level(h),meta(h,e),e.position(h))else{self.discard(h,e);continue};
   let Some(now)=l.game_time(h)else{continue};if now<m.start||now-m.start>=LIFE{sound(h,l,p,0.5);self.discard(h,e);continue}
   if tick%10==0{self.particles(h,l,p,3);}
   let Some(o)=h.entity_by_uuid(EntityUuid(m.owner)).filter(|o|o.level(h)==Some(l)&&o.is_alive(h)==Some(true))else{self.discard(h,e);continue};
   let Some(peer)=linked(h,e).and_then(|v|h.entity_by_uuid(EntityUuid(v))).filter(|t|t.level(h)==Some(l)&&super::kind_of(h,*t).as_deref()==Some(KIND)&&linked(h,*t)==Some(u))else{continue};
   let (Some(q),Some(other))=(peer.position(h),meta(h,peer).filter(|a|a.owner==m.owner&&now>=a.start&&now-a.start<LIFE))else{continue};
   if budget==0{continue}
   if let Some(near)=l.entities_in(h,[p[0]-3.5,p[1]-1.5,p[2]-3.5],[p[0]+3.5,p[1]+3.5,p[2]+3.5]){
    for t in near.into_iter().take(32){if budget==0{break}
     if !eligible(h,o,t)||!intersects(h,t,p){continue}
     let (Some(tu),Some(at),Some([width,height]),Some(v))=(t.known_uuid(h),t.position(h),t.dimensions(h),t.velocity(h))else{continue};
     let ready=self.state.lock().is_ok_and(|mut s|{if s.cooldown.len()>512{s.cooldown.retain(|_,end|*end>tick);}!s.cooldown.get(&tu).is_some_and(|end|*end>tick)&&s.cooldown.len()<1024});
     if !ready{continue}
     let side=if dot(sub(at,p),m.normal())>=0.{1.}else{-1.};let n=other.normal();let relative=(at[1]-p[1]).clamp(0.,(2.2-height).max(0.));
     let ground_entity=h.living(t).is_some();let mut dest=None;
     for off in [1.15_f64,1.5,1.85,2.2,2.55,2.9,3.25]{
      let offset=off.max(width/2.+0.75);let next=plus(plus(q,scale(n,offset*side)),[0.,relative,0.]);
      if pos_ok(l,h,next,width/2.,height,ground_entity){dest=Some(next);break}
     }
     let Some(dest)=dest else{continue};let rot=t.rotation(h).map(|r|[r[0]+(other.yaw-m.yaw)as f32/100.,r[1]]);
     if t.teleport_to(h,dest,rot){let _=t.set_velocity(h,motion(v,m.normal(),n,side));let _=t.reset_fall_distance(h);if let Ok(mut s)=self.state.lock(){s.cooldown.insert(tu,tick+TRAVEL_CD as u64);}sound(h,l,dest,1.3);budget-=1;}
    }
   }
  }
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn original_meteor_portal_source_box_exit_radius_and_weighted_score(){
  let s=[0.;3];let size=[2.75,4.5];let psize=[2.2,2.2];let target=[50.,0.,0.];
  assert_eq!(meteor_route_score(s,size,[10.,0.,0.],psize,[50.,0.,0.],target),Some(100.));
  assert_eq!(meteor_route_score(s,size,[1.,0.,0.],psize,[68.,0.,0.],target),Some(1.+324.*0.35));
  assert!(meteor_route_score(s,size,[1.,0.,0.],psize,[68.001,0.,0.],target).is_none());
  assert!(meteor_route_score(s,size,[27.,0.,0.],psize,target,target).is_none());
  assert!(meteor_route_score(s,size,[25.,25.,25.],psize,target,target).is_some()); // AABB, not spherical entrance
  assert!(meteor_route_score(s,[f64::NAN,4.5],[1.,0.,0.],psize,target,target).is_none());
  assert_eq!(center([2.,10.,4.],2.2),Some([2.,11.1,4.]));
 }
 #[test]fn meteor_gate_owner_and_pair_lifetime_match_source_class(){
  let a=Meta{owner:9,start:12,yaw:0,order:0};
  let b=Meta{owner:9,start:13,yaw:0,order:1};
  assert!(active_pair(a,b,13));assert!(active_pair(a,b,211));
  assert!(!active_pair(a,b,212));assert!(!active_pair(a,b,12));assert!(!active_pair(a,Meta{owner:8,..b},13));
  assert!(!npc_gate_transfers(super::super::reaper_dragons::METEOR,GREG));
  assert!(npc_gate_transfers(super::super::reaper_dragons::METEOR,"minecraft:player"));
  assert!(npc_gate_transfers("minecraft:arrow",GREG));
 }
 #[test]fn route_rejects_ambiguous_or_missing_persistent_tags(){
  let a="av_portal_link_v1_00000000000000000000000000000001";
  let b="av_portal_link_v1_00000000000000000000000000000002";
  assert_eq!(unique_tag([a,"other"].into_iter(),LINK),Some(a));
  assert_eq!(unique_tag([a,b].into_iter(),LINK),None);
  assert_eq!(unique_tag([a,"av_portal_link_v1_bad"].into_iter(),LINK),None);
  assert_eq!(unique_tag(["other"].into_iter(),LINK),None);
 }
 #[test]fn portal_source_bounds_and_movement(){assert_eq!((LIFE,TRAVEL_CD,SINK,OWNER_MAX,DUR),(200,30,40,6,300));let n=normal(0.);let o=normal(90.);let v=motion([0.,0.,2.],n,o,1.);assert!((v[0]+2.).abs()<1e-6);assert!(v[2].abs()<1e-6);assert!((len(motion([0.;3],n,o,-1.))-0.25).abs()<1e-5);let m=Meta{owner:9,start:12,yaw:-9000,order:5};assert_eq!(Meta::parse(&m.tag()),Some(m));assert!(Meta::parse(&Meta{order:6,..m}.tag()).is_none());}
 #[test]fn saved_location_stays_on_item(){let d=Compound::from([("unrelated".into(),Tag::Int(42))]);let loc=Location{dimension:"minecraft:overworld".into(),at:[12.5,64.,-4.5]};let out=encode(d.clone(),Some(&loc));assert_eq!(decode(&out),Some(loc));assert_eq!(encode(out,None),d);}
}
