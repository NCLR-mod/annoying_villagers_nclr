//! Native, non-pickup thrown trident copies. No item-display substitute and
//! no inventory grant. The pinned engine attributes native trident impacts
//! to its player thrower even for a summoned mob's trident; use the saved
//! owner UUID for special damage instead.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::{Arc,Mutex}};
pub const ITEM:&str="annoying_villagers_nclr:blue_demon_trident";
const KIND:&str="minecraft:trident";
const MARK:&str="av_blue_trident_v1_";
const HIT_TAG:&str="av_blue_trident_hit_v1";
const SPECIAL_TAG:&str="av_blue_trident_special_v1";
const MAX:usize=128;
const ENERGY:&str="BlueDemonStormEnergy";
const RESET:&str="BlueDemonStormResetAt";
const COOLDOWN:&str="av_blue_player_cd_v1_";
const GROUND_MAX:usize=20;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Identity{owner:u128,mode:u8,summoned:bool}
impl Identity{
 fn tag(self)->String{format!("{MARK}{:032x}_{}_{}",self.owner,self.mode,u8::from(self.summoned))}
 fn parse(t:&str)->Option<Self>{let mut v=t.strip_prefix(MARK)?.split('_');let s=v.next()?;if s.len()!=32{return None}let owner=u128::from_str_radix(s,16).ok()?;let mode=v.next()?.parse().ok()?;let summoned=match v.next()?{"0"=>false,"1"=>true,_=>return None};(owner!=0&&mode<=2&&v.next().is_none()).then_some(Self{owner,mode,summoned})}
}
#[derive(Clone,Copy)]struct Spear{uuid:u128,identity:Identity,when:u64,hit:bool,special:bool,ground:bool,last:[f64;3]}
#[derive(Clone,Copy)]struct Hit{projectile:u32,target:Option<(u32,u128)>,owner:u128,mode:u8,at:[f64;3]}
#[derive(Clone,Copy)]struct Zone{owner:u128,level:LevelRef,at:[f64;3],radius:f64,end:u64}
#[derive(Clone,Copy)]struct Action{owner:u128,level:LevelRef,age:u8,kind:u8}
#[derive(Default)]struct State{spawned:u8,released:HashMap<u128,Hand>,zones:Vec<Zone>,actions:Vec<Action>,storm:HashMap<u128,u64>,last_strike:HashMap<(u128,u32),u64>,charge:VecDeque<(u128,u32)>,now:u64,entries:HashMap<u32,Spear>,queue:VecDeque<Hit>,loads:VecDeque<u32>}
#[derive(Clone,Default)]pub struct BlueTridents{state:Arc<Mutex<State>>,spark:Arc<Mutex<Option<ParticleKey>>>}
fn identity(h:&dyn Host,e:EntityRef)->Option<Identity>{e.tags(h)?.iter().find_map(|t|Identity::parse(t))}
fn safe(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{o.id()!=t.id()&&o.level(h)==t.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,o,t)&&!super::kind_of(h,t).is_some_and(|k|super::null_weapons::is_weapon(&k))}
fn d(v:f64)->Tag{Tag::Double(v.to_bits())}
fn f(v:f32)->Tag{Tag::Float(v.to_bits())}
fn native_nbt(id:Identity,ammo:Compound,velocity:[f64;3],rotation:[f32;2],ground:bool)->Compound{
 let u=id.owner;let owner=[(u>>96)as i32,(u>>64)as i32,(u>>32)as i32,u as i32];
 Compound::from([
 ("Owner".into(),Tag::IntArray(owner.to_vec())),("item".into(),Tag::Compound(ammo)),
 ("Motion".into(),Tag::List(velocity.map(d).to_vec())),("Rotation".into(),Tag::List(rotation.map(f).to_vec())),
 ("inGround".into(),Tag::Byte(i8::from(ground))),("pickup".into(),Tag::Byte(0)),
 ("DealtDamage".into(),Tag::Byte(0)),("life".into(),Tag::Short(0)),("HasBeenShot".into(),Tag::Byte(1)),
 ("Tags".into(),Tag::List(vec![Tag::String(id.tag().as_str().into())])),
 ])
}
fn is_ground(n:&Compound)->bool{matches!(n.get(&"inGround".into()),Some(Tag::Byte(1)))}
fn native_ammo(h:&dyn Host,mut stack:ItemStack)->Option<Compound>{
 // The source held item never leaves the hand. Remove only return/lightning
 // enchants on the copy; native Loyalty would otherwise grant a second item.
 let enchantments=Tag::Compound(stack.enchantments().into_iter().filter(|(id,_)|!matches!(id.as_str(),"minecraft:loyalty"|"minecraft:channeling")).map(|(id,n)|(id.as_str().into(),Tag::Int(n as i32))).collect::<Compound>());
 stack.apply_components(&Compound::from([("minecraft:enchantments".into(),enchantments)])).ok()?;
 stack.to_nbt(h)
}
fn velocity(from:[f64;3],to:[f64;3],speed:f64)->[f64;3]{let v:[f64;3]=std::array::from_fn(|i|to[i]-from[i]);let n=v.iter().map(|x|x*x).sum::<f64>().sqrt().max(0.01);v.map(|x|x/n*speed)}
// Segment/AABB slab test for the local host player: the pinned native
// trident flight detects mobs and LAN guests but omits the host player's
// body. Test only actual travelled motion, never an extrapolated ray.
fn segment_box(a:[f64;3],b:[f64;3],bounds:[[f64;3];2])->Option<f64>{
 let (mut near,mut far)=(0.0_f64,1.0_f64);
 for i in 0..3{let v=b[i]-a[i];let lo=bounds[0][i]-0.15;let hi=bounds[1][i]+0.15;if v.abs()<1e-8{if a[i]<lo||a[i]>hi{return None}}else{let x=(lo-a[i])/v;let y=(hi-a[i])/v;near=near.max(x.min(y));far=far.min(x.max(y));if near>far{return None}}}
 Some(near)
}
fn rotation(v:[f64;3])->[f32;2]{[(-v[0].atan2(v[2])).to_degrees()as f32,(-v[1].atan2(v[0].hypot(v[2]))).to_degrees()as f32]}
fn inv(h:&dyn Host,p:PlayerRef,i:u32)->Option<ItemStack>{p.inventory_slots(h)?.into_iter().find(|(slot,_)|*slot==i).map(|(_,s)|s)}
fn energy_data(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(v))=>v.clone(),_=>Compound::new()}}
fn energy(s:&ItemStack)->i32{match energy_data(s).get(&ENERGY.into()){Some(Tag::Int(n))=>(*n).clamp(0,100),_=>0}}
fn reset_at(s:&ItemStack)->i64{match energy_data(s).get(&RESET.into()){Some(Tag::Long(n))=>*n,_=>0}}
fn set_energy(s:&mut ItemStack,n:i32,reset:i64)->bool{let mut data=energy_data(s);data.insert(ENERGY.into(),Tag::Int(n.clamp(0,100)));if reset>0{data.insert(RESET.into(),Tag::Long(reset));}else{data.remove(&RESET.into());}s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(data))])).is_ok()}
fn carried_mode(s:&ItemStack)->Option<u8>{match energy_data(s).get(&"CarriedTridentMode".into()){Some(Tag::String(v))=>match v.to_string_lossy().as_str(){"DEFAULT"=>Some(0),"LIGHTNING"=>Some(1),"EXPLOSION"=>Some(2),_=>None},_=>None}}
pub fn carried(s:&ItemStack)->bool{carried_mode(s).is_some()}
fn temporary(h:&dyn Host,mode:u8)->Option<ItemStack>{let mut s=super::make_stack(h,ITEM)?;let value=match mode{1=>"LIGHTNING",2=>"EXPLOSION",_=>"DEFAULT"};let data=Compound::from([("CarriedTridentMode".into(),Tag::String(value.into()))]);s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(data))])).ok()?;Some(s)}
fn roll(t:u64,u:u128)->u8{((t.wrapping_mul(6364136223846793005).wrapping_add((u as u64)^((u>>64)as u64))>>29)%100)as u8}
fn mode(t:u64,u:u128)->u8{match roll(t,u){0..=9=>1,10..=19=>2,_=>0}}
impl BlueTridents{
 pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
 pub fn register(&self,r:&mut dyn Registrar){let key=r.item_key(ITEM);r.item_part(key,UseTrident(self.clone()));if let Ok(mut k)=self.spark.lock(){*k=Some(r.particle_key("minecraft:electric_spark"));}}
 pub fn hears(&self)->bool{true} // On a reloaded chunk the first impact may precede discovery.
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==KIND{if let Ok(mut s)=self.state.lock(){if s.loads.len()<MAX{s.loads.push_back(e.entity);}}}}
 fn classify(&self,h:&mut dyn ServerHost,e:EntityRef)->Option<Spear>{
  if super::kind_of(h,e).as_deref()!=Some(KIND){return None}let id=identity(h,e)?;let u=e.uuid(h)?;
  let ground=e.nbt(h).is_some_and(|n|is_ground(&n));let last=e.position(h)?;let mut s=self.state.lock().ok()?;
  if let Some(old)=s.entries.get_mut(&e.id()).filter(|x|x.uuid==u){old.ground=ground;return Some(*old)}
  if s.entries.len()>=MAX{return None}let tags=e.tags(h).unwrap_or_default();let v=Spear{uuid:u,identity:id,when:s.now,hit:tags.iter().any(|t|t==HIT_TAG),special:tags.iter().any(|t|t==SPECIAL_TAG),ground,last};s.entries.insert(e.id(),v);Some(v)
 }
 fn spawn(&self,h:&mut dyn ServerHost,o:EntityRef,id:Identity,ammo:ItemStack,at:[f64;3],v:[f64;3],ground:bool,replacing:bool)->Option<EntityRef>{
  let l=o.level(h)?;if !l.is_loaded(h,at.map(|x|x.floor()as i32)){return None}if !self.state.lock().is_ok_and(|mut s|{if s.spawned>=16||!(s.entries.len()<MAX||replacing&&s.entries.len()==MAX){false}else{s.spawned+=1;true}}){return None}
  let dim=l.dimension().id(h)?;let r=if ground{[0.,90.]}else{rotation(v)};let n=native_nbt(id,native_ammo(h,ammo)?,v,r,ground);
  let eid=h.summon(&dim,KIND,at,n)?;let e=h.entity(eid)?;
  let Some(uuid)=e.uuid(h)else{let _=e.discard(h);return None};
  if identity(h,e)!=Some(id)&&!e.add_tag(h,&id.tag()){let _=e.discard(h);return None}
  if let Ok(mut s)=self.state.lock(){let when=s.now;s.entries.insert(e.id(),Spear{uuid,identity:id,when,hit:false,special:false,ground,last:at});Some(e)}else{let _=e.discard(h);None}
 }
 fn owner_entries(&self,h:&mut dyn ServerHost,o:EntityRef)->Vec<(EntityRef,Spear)>{
  let Some(u)=o.uuid(h)else{return Vec::new()};let (Some(l),Some(p))=(o.level(h),o.position(h))else{return Vec::new()};
  // Native projectiles may not emit a join hook when restored. Discover
  // saved owner tags within the source's 50-block half-box.
  if let Some(near)=l.entities_in(h,p.map(|x|x-50.),p.map(|x|x+50.)){for e in near.into_iter().take(512){if super::kind_of(h,e).as_deref()==Some(KIND)&&identity(h,e).is_some_and(|x|x.owner==u){let _=self.classify(h,e);}}}
  let old=self.state.lock().map(|s|s.entries.iter().filter(|(_,x)|x.identity.owner==u).map(|(i,x)|(*i,*x)).collect::<Vec<_>>()).unwrap_or_default();
  let mut out=Vec::new();for (i,x) in old{if let Some(e)=h.entity(i).filter(|e|e.known_uuid(h)==Some(x.uuid)&&e.level(h)==Some(l)&&e.position(h).is_some_and(|q|q.iter().zip(p).all(|(a,b)|(a-b).abs()<=50.))){out.push((e,x));}}out.sort_by_key(|(_,x)|(x.when,x.uuid));out
 }
 fn forget(&self,e:EntityRef){if let Ok(mut s)=self.state.lock(){s.entries.remove(&e.id());}}
 fn discard(&self,h:&mut dyn ServerHost,e:EntityRef)->bool{if e.discard(h){self.forget(e);true}else{false}}
 fn enforce_cap(&self,h:&mut dyn ServerHost,o:EntityRef,add:usize)->bool{
   let ground=self.owner_entries(h,o).into_iter().filter(|(_,s)|s.ground).collect::<Vec<_>>();
   let excess=(ground.len()+add).saturating_sub(GROUND_MAX);for (e,_) in ground.into_iter().take(excess){if !self.discard(h,e){return false}}true
 }
 fn throw(&self,h:&mut dyn ServerHost,o:EntityRef,item:ItemStack,direction:[f64;3])->Option<EntityRef>{
  let u=o.uuid(h)?;if !self.enforce_cap(h,o,0){return None}let p=o.eye_position(h)?;let v=direction.map(|x|x*2.5);let at=std::array::from_fn(|i|p[i]+direction[i]*0.5);
  let tick=self.state.lock().ok()?.now;let selected=o.level(h).and_then(|l|l.with_random(h,|r|match r.next_float(){x if x<0.1=>1,x if x<0.2=>2,_=>0})).unwrap_or_else(||mode(tick,u));self.spawn(h,o,Identity{owner:u,mode:selected,summoned:false},item,at,v,false,false)
 }
 pub fn boss_throw(&self,h:&mut dyn ServerHost,o:EntityRef,t:EntityRef,slot:EquipmentSlot,mode:u8){
  if !safe(h,o,t){return}let (Some(u),Some(l),Some(p),Some(q))=(o.uuid(h),h.living(o),o.eye_position(h),t.eye_position(h))else{return};
  let Some(item)=l.equipment(h,slot).filter(|s|s.item().id(h)==ITEM)else{return};let v=velocity(p,q,2.5);let at=std::array::from_fn(|i|p[i]+v[i]*0.2);
  if self.enforce_cap(h,o,0)&&self.spawn(h,o,Identity{owner:u,mode,summoned:false},item,at,v,false,false).is_some(){let _=o.play_sound(h,"minecraft:item.trident.throw",1.,1.);}
 }
 pub fn boss_fields(&self,h:&mut dyn ServerHost,o:EntityRef){self.add_fields(h,o);}
 pub fn strike_at(&self,h:&mut dyn ServerHost,o:EntityRef,p:[f64;3],radius:f64,damage:f32){self.strike(h,o,p,radius,damage);}
 pub fn impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>)->Flow{
  if e.kind!=KIND{return Flow::Continue}let entry=self.state.lock().ok().and_then(|s|s.entries.get(&e.projectile).copied()).or_else(||h.entity(e.projectile).and_then(|a|self.classify(h,a)));
  let Some(x)=entry else{return Flow::Continue};
  let Some(owner)=h.entity_by_uuid(EntityUuid(x.identity.owner))else{return if e.entity.is_some(){Flow::Cancel}else{Flow::Continue}};
  if let Some(t)=e.entity{
   let Some(target)=h.entity(t).filter(|a|safe(h,owner,*a))else{return Flow::Cancel};let Some(u)=target.known_uuid(h)else{return Flow::Cancel};
   if !x.hit{if let Ok(mut s)=self.state.lock(){if s.queue.len()<MAX{if let Some(a)=s.entries.get_mut(&e.projectile){a.hit=true;}s.queue.push_back(Hit{projectile:e.projectile,target:Some((t,u)),owner:x.identity.owner,mode:if x.special{0}else{x.identity.mode},at:e.at});}}}
   // Source native damage is 8. Use the correct owner instead of the
   // engine's hard-coded player attribution. Native flight may continue
   // until it actually hits a block; each spear damages only once.
   return Flow::Cancel
  }
  if let Ok(mut s)=self.state.lock(){if s.queue.len()<MAX&&!x.ground{if let Some(a)=s.entries.get_mut(&e.projectile){a.ground=true;}s.queue.push_back(Hit{projectile:e.projectile,target:None,owner:x.identity.owner,mode:if x.hit||x.special{0}else{x.identity.mode},at:e.at});}}
  Flow::Continue
 }
 fn strike(&self,h:&mut dyn ServerHost,o:EntityRef,at:[f64;3],radius:f64,damage:f32){
   let Some(l)=o.level(h)else{return};if let Some(list)=l.entities_in(h,at.map(|x|x-radius),at.map(|x|x+radius)){for t in list.into_iter().take(32){if safe(h,o,t)&&t.position(h).is_some_and(|q|super::dist2(at,q)<=radius*radius){let _=t.hurt(h,"minecraft:magic",damage,Some(o),Some(o));}}}
   let _=l.strike_lightning(h,at,true);
 }
 pub fn ensure_festival(&self,h:&mut dyn ServerHost,o:EntityRef){
  let old=self.owner_entries(h,o);let needed=GROUND_MAX.saturating_sub(old.iter().filter(|(_,x)|x.ground).count()).min(8);let mut used=old.iter().filter_map(|(e,x)|x.ground.then(||e.position(h)).flatten()).collect::<Vec<_>>();let (Some(u),Some(l),Some(p),Some(item))=(o.uuid(h),o.level(h),o.position(h),super::make_stack(h,ITEM))else{return};
  let mut made=0;for i in 0..40{if made>=needed{break}let a=i as f64*2.399963;let r=3.+(i%5)as f64*1.4;let col=[p[0]+r*a.cos(),p[1],p[2]+r*a.sin()];if let Some(mut at)=super::reinforcements::safe_column(h,l,col){at[1]-=0.02;if used.iter().any(|q|super::dist2(at,*q)<0.5){continue}if self.spawn(h,o,Identity{owner:u,mode:0,summoned:true},item.clone(),at,[0.;3],true,false).is_some(){used.push(at);made+=1;}}}
 }
 pub fn fields(&self,h:&mut dyn ServerHost,o:EntityRef,_story:&super::story::Story){self.add_fields(h,o);}
 fn add_fields(&self,h:&mut dyn ServerHost,o:EntityRef){
  let (Some(u),Some(l),Some(p))=(o.uuid(h),o.level(h),o.position(h))else{return};
  let mut locations=vec![(p,2.5)];for (e,x) in self.owner_entries(h,o){if x.ground{if let Some(p)=e.position(h){locations.push((p,1.5));}}}
  if let Ok(mut s)=self.state.lock(){let end=s.now+100;s.zones.retain(|z|z.owner!=u);for (at,radius) in locations.into_iter().take(GROUND_MAX+1){if s.zones.len()>=192{break}s.zones.push(Zone{owner:u,level:l,at,radius,end});}}
 }
 pub fn stopped(&self,side:HostSide,e:&LivingEntityUseItemStopEvent<'_>){let HostSide::Server(h)=side else{return};if e.cancelled||e.entity.is_some()||e.stack.item().id(h)!=ITEM{return}if let Some(p)=h.players().acting_player(){if let Ok(mut s)=self.state.lock(){if s.released.len()<32||s.released.contains_key(&p.uuid()){s.released.insert(p.uuid(),e.hand);}}}}
 pub fn struck(&self,h:&mut dyn ServerHost,e:&EntityStruckByLightningEvent){
  if e.cancelled||super::kind_of(h,e.entity).as_deref()!=Some("minecraft:player"){return}let Some(u)=e.entity.known_uuid(h)else{return};
  let bolt=e.bolt.id();if let Ok(mut s)=self.state.lock(){let now=s.now;s.last_strike.retain(|_,at|now.saturating_sub(*at)<200);if s.last_strike.contains_key(&(u,bolt))||s.charge.len()>=64{return}s.last_strike.insert((u,bolt),now);s.charge.push_back((u,bolt));}
 }
 fn charge_player(&self,h:&mut dyn ServerHost,u:u128,bolt:u32,now:u64){
  let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==u)else{return};let Some(main)=p.selected_slot(h)else{return};let mut candidates=Vec::new();
  for slot in [main as u32,40]{if let Some(s)=inv(h,p,slot).filter(|s|s.item().id(h)==ITEM&&energy(s)<100&&reset_at(s)==0){candidates.push((slot,s));}}
  if candidates.is_empty(){return}let idx=(roll(now^u64::from(bolt),u)as usize)%candidates.len();let (slot,mut item)=candidates.swap_remove(idx);let n=energy(&item)+2+i32::from(roll(now.wrapping_add(u64::from(bolt)),u)%3);if set_energy(&mut item,n,0){if n>=100{item.set_glint_override(h,Some(true));}let _=p.update_inventory_slot(h,slot,item);}
 }
 pub fn special(&self,side:&mut HostSide,e:&mut RightClickBlockEvent<'_>)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h:&mut dyn ServerHost=&mut **h;
  if e.click.hand!=Hand::Main||e.click.stack?.item().id(h)!=ITEM{return None}let p=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)?;let o=p.entity();let l=o.level(h)?;let now=l.game_time(h)?;
  let main=p.selected_slot(h)? as u32;let mut a=inv(h,p,main).filter(|s|s.item().id(h)==ITEM)?;let mut b=inv(h,p,40).filter(|s|s.item().id(h)==ITEM)?;
  if p.has_item_cooldown(h,ITEM)==Some(true)||o.tags(h).unwrap_or_default().iter().filter_map(|t|t.strip_prefix(COOLDOWN)?.parse::<i64>().ok()).any(|end|end>now){return None}
  let sneaking=o.is_shift_key_down(h)==Some(true);let action=if sneaking&&energy(&a)>=100&&energy(&b)>=100{2}else if sneaking{1}else{0};let until=if action==2{6000}else{1200};
  if !self.state.lock().is_ok_and(|s|s.actions.len()<16&&!s.actions.iter().any(|a|a.owner==p.uuid())){return None}
  let (old_a,old_b)=(a.clone(),b.clone());if p.game_mode(h)!=Some(GameMode::Creative){if a.damage()>=1560||b.damage()>=1560{return None}a.set_damage(a.damage()+1);b.set_damage(b.damage()+1);}
  if action==2&&(!set_energy(&mut a,100,now+70)||!set_energy(&mut b,100,now+70)){return None}
  if p.update_inventory_slot(h,main,a).is_err(){return None}if p.update_inventory_slot(h,40,b).is_err(){let _=p.update_inventory_slot(h,main,old_a);return None}
  if !o.add_tag(h,&format!("{COOLDOWN}{}",now+until)){let _=p.update_inventory_slot(h,main,old_a);let _=p.update_inventory_slot(h,40,old_b);return None}
  for t in o.tags(h).unwrap_or_default().iter().filter(|t|t.strip_prefix(COOLDOWN).and_then(|v|v.parse::<i64>().ok()).is_some_and(|x|x<=now)){let _=o.remove_tag(h,t);}
  if let Ok(mut s)=self.state.lock(){s.actions.push(Action{owner:p.uuid(),level:l,age:0,kind:action});}
  let _=p.set_item_cooldown(h,ITEM,until as i32);if let Some(l)=h.living(o){let _=l.swing(h,Hand::Main,true);}
  *e.cancellation_result=InteractionResult::SuccessServer;Some(Flow::Cancel)
 }
 fn player_tick(&self,h:&mut dyn ServerHost,now:u64){
  let mut active=Vec::new();if let Ok(mut s)=self.state.lock(){for a in &mut s.actions{a.age=a.age.saturating_add(1);active.push(*a);}s.actions.retain(|a|a.age<match a.kind{0=>20,1=>80,_=>70});}
  for a in active{let Some(o)=h.entity_by_uuid(EntityUuid(a.owner)).filter(|e|e.level(h)==Some(a.level)&&e.is_alive(h)==Some(true))else{continue};match (a.kind,a.age){(0,20)=>self.add_fields(h,o),(1,20)=>self.relaunch(h,o,None),(1,80)=>self.lightning(h,o,false),(2,6|8)=>self.ensure_festival(h,o),(2,10)=>{self.ensure_festival(h,o);self.add_fields(h,o);self.relaunch(h,o,None);},(2,24)=>self.relaunch(h,o,None),(2,70)=>self.lightning(h,o,true),_=>{}}}
  if now%10!=0{return}
  let players=h.players().server_players();
  for p in players.into_iter().take(16){let o=p.entity();let (Some(l),Some(at))=(o.level(h),o.position(h))else{continue};let Some(game)=l.game_time(h)else{continue};
   // The source resets marked items even if they were moved in inventory.
   for (slot,mut s) in p.inventory_slots(h).unwrap_or_default(){if s.item().id(h)==ITEM&&reset_at(&s)>0&&reset_at(&s)<=game&&set_energy(&mut s,0,0){s.set_glint_override(h,None);let _=p.update_inventory_slot(h,slot,s);}}
   if now%20!=0||!super::skills::safe_target(h,o)||l.is_thundering(h)!=Some(true)||o.eye_position(h).is_none_or(|q|l.can_see_sky(h,q.map(|x|x.floor() as i32))!=Some(true)){continue}
   if !super::skills::stack_is(h,o,EquipmentSlot::MainHand,ITEM)&&!super::skills::stack_is(h,o,EquipmentSlot::OffHand,ITEM){continue}
   if !self.state.lock().is_ok_and(|mut s|{s.storm.retain(|_,t|*t>now);!s.storm.contains_key(&p.uuid())}){continue}
   if l.with_random(h,|r|r.next_float()<0.05).unwrap_or(false){if let Ok(mut s)=self.state.lock(){s.storm.insert(p.uuid(),now+60+u64::from(roll(now,p.uuid())%61));}let _=l.strike_lightning(h,at,false);}
  }
 }
 fn tick_zones(&self,h:&mut dyn ServerHost,now:u64){
  if now%10!=0{return}let zones=self.state.lock().map(|mut s|{s.zones.retain(|z|z.end>now);s.zones.clone()}).unwrap_or_default();let mut damaged=std::collections::HashSet::new();
  for z in zones{let Some(o)=h.entity_by_uuid(EntityUuid(z.owner)).filter(|e|e.level(h)==Some(z.level)&&e.is_alive(h)==Some(true))else{continue};let r=z.radius;let p=z.at;if !z.level.is_loaded(h,p.map(|x|x.floor()as i32)){continue}
   if let Some(k)=self.spark.lock().ok().and_then(|k|*k){let _=z.level.send_particles(h,&ParticleOptions::simple(k),None,p,[r,0.25,r],0.035,12);}
   if let Some(es)=z.level.entities_in(h,p.map(|x|x-r),p.map(|x|x+r)){for e in es.into_iter().take(32){if safe(h,o,e)&&e.position(h).is_some_and(|q|super::dist2(p,q)<=r*r)&&damaged.insert((z.owner,e.id())){let _=e.hurt(h,"minecraft:magic",4.,Some(o),Some(o));}}}
  }
 }
 pub fn relaunch(&self,h:&mut dyn ServerHost,o:EntityRef,target:Option<EntityRef>){
  let Some(l)=o.level(h)else{return};let Some(p)=o.position(h)else{return};let target=target.filter(|t|safe(h,o,*t)).or_else(||l.entities_in(h,p.map(|x|x-24.),p.map(|x|x+24.)).and_then(|v|v.into_iter().filter(|e|safe(h,o,*e)).min_by(|a,b|super::dist2(p,a.position(h).unwrap_or(p)).total_cmp(&super::dist2(p,b.position(h).unwrap_or(p))))));let Some(q)=target.and_then(|e|e.eye_position(h))else{return};
  for (old,x) in self.owner_entries(h,o).into_iter().filter(|(_,x)|x.ground&&!x.identity.summoned).take(GROUND_MAX){
   let saved=old.nbt(h).and_then(|n|match n.get(&"item".into()){Some(Tag::Compound(c))=>ItemStack::from_nbt(h,c),_=>None});let (Some(mut p),Some(item))=(old.position(h),saved.or_else(||super::make_stack(h,ITEM)))else{continue};p[1]+=0.9;let v=velocity(p,q,2.5);
   if let Some(new)=self.spawn(h,o,x.identity,item,p,v,false,true){if !self.discard(h,old){let _=self.discard(h,new);}}
  }
 }
 pub fn sweet_support(&self,h:&mut dyn ServerHost,leader:EntityRef,chicken:EntityRef)->bool{
  let (Some(u),Some(l),Some(at),Some(p),Some(m),Some(living))=(leader.uuid(h),leader.level(h),leader.position(h),chicken.position(h),h.mob(chicken),h.living(chicken))else{return false};
  if let Some(s)=living.equipment(h,EquipmentSlot::MainHand){
   let Some(mode)=carried_mode(&s)else{return false};if super::dist2(at,p)>6.25{let _=m.move_to(h,at,1.35);return true}
   for i in 0..8{let a=i as f64*std::f64::consts::TAU/8.;let col=[at[0]+1.5*a.cos(),at[1],at[2]+1.5*a.sin()];let Some(mut q)=super::reinforcements::safe_column(h,l,col)else{continue};q[1]-=0.02;if !self.enforce_cap(h,leader,1){break}
     let Some(item)=super::make_stack(h,ITEM)else{break};if let Some(new)=self.spawn(h,leader,Identity{owner:u,mode,summoned:false},item,q,[0.;3],true,false){if living.set_equipment(h,EquipmentSlot::MainHand,None).ok()!=Some(true){let _=self.discard(h,new);return true}let _=m.stop(h);return true}
   }return true
  }
  let candidate=self.owner_entries(h,leader).into_iter().filter_map(|(e,x)|{let q=e.position(h)?;(x.ground&&super::dist2(at,q)<=144.).then_some((e,x,q))}).min_by(|a,b|super::dist2(at,a.2).total_cmp(&super::dist2(at,b.2)));
  let Some((trident,x,q))=candidate else{return false};if super::dist2(p,q)>2.25{let _=m.move_to(h,[q[0],q[1]+0.1,q[2]],1.35);return true}
  if let Some(item)=temporary(h,x.identity.mode){if living.set_equipment(h,EquipmentSlot::MainHand,Some(item)).ok()==Some(true){if !self.discard(h,trident){let _=living.set_equipment(h,EquipmentSlot::MainHand,None);}else{let _=m.stop(h);}}}
  true
 }
 // The source chestplate absorbs nearby grounded, owner-bound tridents.
 // Native projectile inGround cannot be cleared through merge_nbt, so the
 // actual native entity is discarded only at successful 2HP absorption.
 // A short spark path replaces the Java trident homing animation. Never
 // set noPhysics: this engine permits owner pickup of a returning trident
 // even with pickup=DISALLOWED, which would duplicate the retained item.
 pub fn absorb_nearby(&self,h:&mut dyn ServerHost,o:EntityRef){
  let (Some(l),Some(p),Some(body),Some(u))=(o.level(h),o.position(h),h.living(o),o.uuid(h))else{return};
  let Some(at)=o.eye_position(h)else{return};let Some(es)=l.entities_in(h,p.map(|x|x-2.5),p.map(|x|x+2.5))else{return};
  for e in es.into_iter().take(96){if super::kind_of(h,e).as_deref()!=Some(KIND)||identity(h,e).is_none_or(|id|id.owner!=u){continue}let Some(x)=self.classify(h,e)else{continue};if !x.ground{continue}let Some(q)=e.position(h)else{continue};
   if !self.discard(h,e){continue}let _=body.heal(h,2.);if let Some(k)=self.spark.lock().ok().and_then(|k|*k){let points=(0..8).map(|i|std::array::from_fn(|j|q[j]+(at[j]-q[j])*i as f64/7.)).collect::<Vec<_>>();let _=l.send_particles_at(h,&ParticleOptions::simple(k),None,&points,[0.05;3],0.01,2);}
  }
 }
 pub fn lightning(&self,h:&mut dyn ServerHost,o:EntityRef,supercharged:bool){
  for (e,x) in self.owner_entries(h,o){if x.ground{if let Some(p)=e.position(h){self.strike(h,o,p,if supercharged{2.5}else{1.5},if supercharged{15.}else{5.});}if supercharged&&x.identity.summoned{let _=self.discard(h,e);}}}
 }
 fn sweep_players(&self,h:&mut dyn ServerHost){
  let entries=self.state.lock().map(|s|s.entries.clone()).unwrap_or_default();let players=h.players().server_players();
  for (id,x) in entries{if x.hit{continue}let Some(projectile)=h.entity(id).filter(|e|e.known_uuid(h)==Some(x.uuid))else{continue};let Some(now)=projectile.position(h)else{continue};let delta=super::dist2(x.last,now);if let Ok(mut s)=self.state.lock(){if let Some(v)=s.entries.get_mut(&id){v.last=now;}}
   if delta<0.0001||delta>25.{continue}let Some(o)=h.entity_by_uuid(EntityUuid(x.identity.owner)).filter(|o|super::kind_of(h,*o).as_deref()!=Some("minecraft:player"))else{continue};
   let selected=players.iter().map(|p|p.entity()).filter(|t|safe(h,o,*t)).filter_map(|t|{let bounds=t.bounding_box(h)?;Some((t,segment_box(x.last,now,bounds)?))}).min_by(|a,b|a.1.total_cmp(&b.1));
   if let Some((t,d))=selected{let Some(u)=t.known_uuid(h)else{continue};let at=std::array::from_fn(|i|x.last[i]+(now[i]-x.last[i])*d);if let Ok(mut s)=self.state.lock(){if s.queue.len()<MAX{if let Some(entry)=s.entries.get_mut(&id){entry.hit=true;}for impact in s.queue.iter_mut().filter(|a|a.projectile==id&&a.target.is_none()){impact.mode=0;}s.queue.push_back(Hit{projectile:id,target:Some((t.id(),u)),owner:x.identity.owner,mode:if x.special{0}else{x.identity.mode},at});}}}
  }
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now:u64){
  self.sweep_players(h);
  let (hits,loads,charge)=self.state.lock().map(|mut s|{s.now=now;s.spawned=0;let n=s.queue.len().min(24);let m=s.loads.len().min(16);let k=s.charge.len().min(16);(s.queue.drain(..n).collect::<Vec<_>>(),s.loads.drain(..m).collect::<Vec<_>>(),s.charge.drain(..k).collect::<Vec<_>>())}).unwrap_or_default();
  for (u,bolt) in charge{self.charge_player(h,u,bolt,now);}self.player_tick(h,now);self.tick_zones(h,now);
  for i in loads{if let Some(e)=h.entity(i){let _=self.classify(h,e);}}
  for hit in hits{let Some(o)=h.entity_by_uuid(EntityUuid(hit.owner)).filter(|e|e.is_alive(h)==Some(true))else{continue};
   let projectile=h.entity(hit.projectile).filter(|e|identity(h,*e).is_some_and(|x|x.owner==hit.owner));
   let mut trigger=hit.target.is_none();
   if let Some((i,u))=hit.target{
     if let Some(pr)=projectile{let _=pr.add_tag(h,HIT_TAG);if pr.nbt(h).is_some_and(|n|!is_ground(&n)){if let Some(v)=pr.velocity(h){let _=pr.set_velocity(h,[-v[0]*0.01,-v[1]*0.1,-v[2]*0.01]);}}let _=pr.play_sound(h,"minecraft:item.trident.hit",1.,1.);}
     if let Some(t)=h.entity(i).filter(|e|e.known_uuid(h)==Some(u)&&safe(h,o,*e)){trigger=t.hurt(h,"minecraft:trident",8.,projectile.or(Some(o)),Some(o))==Some(true);if trigger&&roll(now,u)<15{super::story::effect(h,t,"annoying_villagers_nclr:electrify",20,1);}}
   }
   if hit.mode!=0&&trigger{if let Some(pr)=projectile{let _=pr.add_tag(h,SPECIAL_TAG);}if let Ok(mut s)=self.state.lock(){if let Some(entry)=s.entries.get_mut(&hit.projectile){entry.special=true;}}self.strike(h,o,hit.at,if hit.mode==1{1.5}else{2.5},5.);}
   if hit.target.is_none(){let _=self.enforce_cap(h,o,0);}
   let _=hit.projectile;
  }
  if now%10!=0{return}
  let entries=self.state.lock().map(|s|s.entries.clone()).unwrap_or_default();
  for (i,x) in entries{let Some(e)=h.entity(i).filter(|e|e.known_uuid(h)==Some(x.uuid))else{if let Ok(mut s)=self.state.lock(){s.entries.remove(&i);}continue};let outside=x.ground&&h.entity_by_uuid(EntityUuid(x.identity.owner)).is_some_and(|owner|owner.level(h)!=e.level(h)||owner.position(h).zip(e.position(h)).is_some_and(|(a,b)|a.iter().zip(b).any(|(x,y)|(x-y).abs()>50.)));if outside||now.saturating_sub(x.when)>1200{let _=self.discard(h,e);}else{let _=self.classify(h,e);}}
 }
}
struct UseTrident(BlueTridents);
#[mod_api::horizon_part]
impl ItemPart for UseTrident{
 fn tooltip(&self,_:&dyn ClientHost,e:&mut TooltipEvent<'_>){e.lines.push((Text::translate("tooltip.annoying_villagers_nclr.blue_storm",vec![Text::literal(energy(e.stack).to_string())]),0x55f7ffff));e.lines.push((Text::translate("tooltip.annoying_villagers_nclr.blue_controls",vec![]),0xaaaaaaff));}
 fn use_duration(&self,_:&dyn Host,e:&mut UseDurationEvent<'_>){e.duration=72000;}
 fn use_animation(&self,_:&dyn Host,e:&mut UseAnimationEvent<'_>){*e.animation=UseAnimation::Trident;}
 fn release_using(&self,side:HostSide,e:&mut ReleaseUsingEvent<'_>){
  let HostSide::Server(h)=side else{return};if e.used||e.time_left>71990{return}
  let Some(p)=(if let Some(id)=e.entity{h.players().server_players().into_iter().find(|p|p.entity().id()==id as u32)}else{h.players().acting_player()})else{return};let o=p.entity();
  let Some(l)=h.living(o)else{return};let dual=super::skills::stack_is(h,o,EquipmentSlot::MainHand,ITEM)&&super::skills::stack_is(h,o,EquipmentSlot::OffHand,ITEM);
  let released=self.0.state.lock().ok().and_then(|mut s|s.released.remove(&p.uuid()));let hand=if dual&&o.is_shift_key_down(h)==Some(true){Hand::Off}else{released.or_else(||l.used_item_hand(h)).unwrap_or(Hand::Main)};
  let slot=if hand==Hand::Off{40}else{let Some(n)=p.selected_slot(h)else{return};n as u32};
  let equip=if hand==Hand::Off{EquipmentSlot::OffHand}else{EquipmentSlot::MainHand};
  let Some(mut item)=l.equipment(h,equip).filter(|s|s.item().id(h)==ITEM)else{return};let Some(dir)=o.view_vector(h)else{return};
    if let Some(projectile)=self.0.throw(h,o,item.clone(),dir){
   if p.game_mode(h)!=Some(GameMode::Creative){item.set_damage(item.damage()+1);let ok=if item.damage()>=1561{l.set_equipment(h,equip,None).ok()==Some(true)}else{p.update_inventory_slot(h,slot,item).is_ok()};if !ok{let _=self.0.discard(h,projectile);return}}
   let _=o.play_sound(h,"minecraft:item.trident.throw",1.,1.);e.used=true;
  }
 }
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn native_copy_no_pickup(){let id=Identity{owner:0x12345678123456781234567812345678,mode:2,summoned:true};assert_eq!(Identity::parse(&id.tag()),Some(id));assert!(Identity::parse("av_blue_trident_v1_00000000000000000000000000000001_3_0").is_none());let n=native_nbt(id,Compound::new(),[0.;3],[0.;2],true);assert!(is_ground(&n));assert!(matches!(n.get(&"pickup".into()),Some(Tag::Byte(0))));assert!(matches!(n.get(&"Owner".into()),Some(Tag::IntArray(v))if v==&vec![0x12345678;4]));}
 #[test]fn local_player_segment_collision(){let b=[[1.,0.,-0.5],[2.,2.,0.5]];assert!(segment_box([0.,1.,0.],[3.,1.,0.],b).is_some());assert!(segment_box([0.,3.,0.],[3.,3.,0.],b).is_none());assert!(segment_box([0.,1.,0.],[0.5,1.,0.],b).is_none());}
 #[test]fn launch_geometry(){let v=velocity([0.;3],[3.,4.,0.],2.5);assert_eq!(v,[1.5,2.,0.]);assert_eq!(GROUND_MAX,20);}
}
