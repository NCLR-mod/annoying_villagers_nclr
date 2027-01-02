//! Player Ender Slayer summon, recall, riding and commanded attacks.
//! Reuses the exact same health-bearing compatible dragon body as Reaper,
//! but with its own persistent player claim and explicit owner tag.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const ITEM:&str="annoying_villagers_nclr:ender_slayer_scythe";
const MARK:&str="av_player_dragon_owner_v1_";
const TOKEN:&str="av_player_dragon_active_scythe_v1";
const RECOVERY:&str="AVEnderSlayerRecoveryExpires";
const DATA:&str="av_player_dragon_v1";
const LIFE:i64=6000;
const REC:i64=2400;
const CMD:i64=200;
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]struct Claim{dragon:Option<u128>,until:i64,recovery:i64,command:i64}
fn parse_uuid(s:&str)->Option<u128>{if s.len()!=32{return None}u128::from_str_radix(s,16).ok().filter(|u|*u!=0)}
pub fn owner(h:&dyn Host,e:EntityRef)->Option<u128>{e.tags(h)?.iter().find_map(|s|parse_uuid(s.strip_prefix(MARK)?))}
fn decode(d:&Compound)->Claim{let number=|k:&str|match d.get(&k.into()){Some(Tag::Long(v))=>(*v).max(0),_=>0};let dragon=match d.get(&"dragon".into()){Some(Tag::String(s))=>parse_uuid(&s.to_string_lossy()),_=>None};Claim{dragon,until:number("until"),recovery:number("recovery"),command:number("command")}}
fn encode(c:Claim)->Compound{let mut d=Compound::from([("until".into(),Tag::Long(c.until)),("recovery".into(),Tag::Long(c.recovery)),("command".into(),Tag::Long(c.command))]);if let Some(u)=c.dragon{d.insert("dragon".into(),Tag::String(format!("{u:032x}").as_str().into()));}d}
fn read(h:&dyn Host,p:PlayerRef)->Claim{p.persistent_data(h).and_then(|d|match d.get(&"PlayerPersisted".into()){Some(Tag::Compound(root))=>match root.get(&DATA.into()){Some(Tag::Compound(v))=>Some(decode(v)),_=>None},_=>None}).unwrap_or_default()}
fn save(h:&mut dyn ServerHost,p:PlayerRef,c:Claim)->bool{let Some(mut d)=p.persistent_data(h)else{return false};if !d.contains_key(&"PlayerPersisted".into()){d.insert("PlayerPersisted".into(),Tag::Compound(Compound::new()));}let Some(Tag::Compound(root))=d.get_mut(&"PlayerPersisted".into())else{return false};root.insert(DATA.into(),Tag::Compound(encode(c)));p.set_persistent_data(h,d).is_ok()}
fn data(stack:&ItemStack)->Compound{match stack.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(d))=>d.clone(),_=>Compound::new()}}
fn token(stack:&ItemStack)->Option<u128>{match data(stack).get(&TOKEN.into()){Some(Tag::String(v))=>parse_uuid(&v.to_string_lossy()),_=>None}}
fn item_cd(stack:&ItemStack)->i64{match data(stack).get(&RECOVERY.into()){Some(Tag::Long(v))=>(*v).max(0),_=>0}}
fn write(stack:&mut ItemStack,u:Option<u128>,cd:i64)->bool{let mut d=data(stack);if let Some(u)=u{d.insert(TOKEN.into(),Tag::String(format!("{u:032x}").as_str().into()));}else{d.remove(&TOKEN.into());}if cd>0{d.insert(RECOVERY.into(),Tag::Long(cd));}else{d.remove(&RECOVERY.into());}stack.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(d))])).is_ok()}
fn held(h:&dyn Host,o:EntityRef)->Option<ItemStack>{h.living(o)?.equipment(h,EquipmentSlot::MainHand).filter(|s|s.item().id(h)==ITEM)}
fn resolve(h:&dyn ServerHost,p:PlayerRef,c:Claim)->Option<EntityRef>{let u=c.dragon?;h.entity_by_uuid(EntityUuid(u)).filter(|d|super::kind_of(h,*d).as_deref()==Some(super::reaper_dragons::DRAGON)&&owner(h,*d)==Some(p.uuid())&&d.is_alive(h)==Some(true))}
fn target_ok(h:&dyn ServerHost,o:EntityRef,t:EntityRef)->bool{o.level(h)==t.level(h)&&super::skills::safe_target(h,t)&&!super::friends(h,o,t)&&super::kind_of(h,t).as_deref()!=Some(super::reaper_dragons::DRAGON)&&o.position(h).zip(t.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=2304.)}
fn choose(h:&mut dyn ServerHost,o:EntityRef)->Option<EntityRef>{
 let (level,eye,dir)=(o.level(h)?,o.eye_position(h)?,o.view_vector(h)?);let end=std::array::from_fn(|i|eye[i]+48.*dir[i]);let clip=level.clip(h,eye,end,ClipBlock::Collider,ClipFluid::None)?;
 if let Some(hit)=level.ray_trace_entities(h,eye,clip.location,0.2,Some(o)).and_then(|es|es.into_iter().filter(|v|target_ok(h,o,v.entity)).min_by(|a,b|a.distance.total_cmp(&b.distance))){return Some(hit.entity)}
 let l=h.living(o)?;for t in [l.last_hurt_mob(h).map(|v|v.0),l.last_attacker(h)].into_iter().flatten(){if target_ok(h,o,t){return Some(t)}}
 let pos=o.position(h)?;level.entities_in(h,pos.map(|x|x-48.),pos.map(|x|x+48.))?.into_iter().take(96).filter(|t|target_ok(h,o,*t)&&super::kind_of(h,*t).is_some_and(|k|h.entity_type_is_enemy(&k)||super::team(&k).is_some())).filter_map(|t|Some((super::dist2(pos,t.position(h)?),t))).min_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,t)|t)
}
#[derive(Clone,Copy)]struct Motion{uuid:u128,rise:i64,recall:i64,landing:bool,beam:i64,thunder:bool,owner_id:u32,dragon_id:u32,hover:Option<super::reaper_dragons::AttackHover>}
#[derive(Default)]struct State{actors:HashMap<u128,Motion>,inputs:HashMap<u128,i32>,cleanup:VecDeque<u32>,meteors:VecDeque<(LevelRef,[f64;3],u128,u128)>}
#[derive(Default)]pub struct PlayerDragons(Mutex<State>);
impl PlayerDragons{
 pub fn register(&self,r:&mut dyn Registrar){let k=r.item_key(ITEM);r.item_part(k,ScytheTooltip);}
 pub fn reset(&self){if let Ok(mut s)=self.0.lock(){*s=State::default()}}
 pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if e.kind==super::reaper_dragons::DRAGON&&e.loaded_from_disk{if let Ok(mut s)=self.0.lock(){if s.cleanup.len()<64{s.cleanup.push_back(e.entity)}}}}
 pub fn input(&self,e:&PlayerInputEvent<'_>){if let Ok(mut s)=self.0.lock(){if s.inputs.len()<32||s.inputs.contains_key(&e.player){s.inputs.insert(e.player,e.flags&127);}}}
 pub fn defend(&self,e:&LivingIncomingDamageEvent<'_>)->bool{e.kind==super::reaper_dragons::DRAGON&&e.source.causing>0&&!matches!(e.source.damage_type,"minecraft:generic_kill"|"minecraft:out_of_world")&&self.0.lock().is_ok_and(|s|s.actors.values().any(|a|a.owner_id==e.source.causing as u32&&a.dragon_id==e.entity as u32))}
 pub fn hears(&self)->bool{self.0.lock().is_ok_and(|s|!s.actors.is_empty()||!s.meteors.is_empty())}
 fn retire(&self,h:&mut dyn ServerHost,p:PlayerRef,c:Claim,now:i64){
  if let Some(d)=resolve(h,p,c){super::reaper_dragons::retire_actor(h,d);}
  let cd=now+REC;let _=save(h,p,Claim{recovery:cd,..Claim::default()});let _=p.set_item_cooldown(h,ITEM,REC as i32);
  for (n,mut stack)in p.inventory_slots(h).unwrap_or_default(){if stack.item().id(h)==ITEM&&token(&stack)==c.dragon&&c.dragon.is_some()&&write(&mut stack,None,cd){let _=p.update_inventory_slot(h,n,stack);}}
  if let Ok(mut s)=self.0.lock(){s.actors.remove(&p.uuid());}
 }
 fn summon(&self,h:&mut dyn ServerHost,p:PlayerRef,now:i64,c:Claim)->bool{
  let o=p.entity();let (Some(level),Some(at),Some(mut stack),Some(slot))=(p.level(h),super::reaper_dragons::spawn_pos(h,o),held(h,o),p.selected_slot(h))else{return false};
  if c.recovery.max(item_cd(&stack))>now||!self.0.lock().is_ok_and(|s|s.actors.len()<8&&!s.actors.contains_key(&p.uuid()))||p.game_mode(h)!=Some(GameMode::Creative)&&stack.damage()>=1560{return false}
  let Some(d)=level.spawn_mob(h,super::reaper_dragons::DRAGON,at,SpawnReason::MobSummoned)else{return false};let Some(uuid)=d.uuid(h)else{let _=d.discard(h);return false};
  if !d.add_tag(h,&format!("{MARK}{:032x}",p.uuid()))||!write(&mut stack,Some(uuid),0){let _=d.discard(h);return false}
  super::reaper_dragons::body(h,d);if let Some(l)=h.living(d){let _=l.set_health(h,150.);}
  let _=d.set_custom_name(h,Some(Text::literal("末影屠龙镰 · 龙")));let _=d.set_custom_name_visible(h,true);
  if p.game_mode(h)!=Some(GameMode::Creative){stack.set_damage(stack.damage()+1);}
  if h.transaction(|h,_|{if !save(h,p,Claim{dragon:Some(uuid),until:now+LIFE,recovery:0,command:0})||p.update_inventory_slot(h,slot as u32,stack).is_err(){Err(())}else{Ok(())}}).is_err(){super::reaper_dragons::retire_actor(h,d);return false}
  // Active lifetime is enforced in the persistent claim, not a vanilla cooldown
  // that would swallow the mobile right-click meteor/recall controls.
  let _=d.play_sound(h,"minecraft:entity.ender_dragon.growl",1.5,0.8);
  if let Ok(mut s)=self.0.lock(){s.actors.insert(p.uuid(),Motion{uuid,rise:now+120,recall:0,landing:false,beam:0,thunder:false,owner_id:o.id(),dragon_id:d.id(),hover:None});}true
 }
 fn command(&self,h:&mut dyn ServerHost,p:PlayerRef,mut c:Claim,d:EntityRef,t:EntityRef,beam:bool,now:i64,dragons:&super::reaper_dragons::ReaperDragons){
  if now<c.command||!target_ok(h,p.entity(),t){return}let Some(hover)=super::reaper_dragons::AttackHover::begin(h,d,t,now,beam)else{return};if !beam&&!dragons.meteor(h,d,t){return}
  if let Ok(mut s)=self.0.lock(){let a=s.actors.entry(p.uuid()).or_insert(Motion{uuid:c.dragon.unwrap_or(0),rise:0,recall:0,landing:false,beam:0,thunder:false,owner_id:p.entity().id(),dragon_id:d.id(),hover:None});a.rise=0;a.recall=0;a.landing=false;a.beam=if beam{now+100}else{now+20};a.thunder=beam;a.hover=Some(hover);}
  if let Some(l)=h.living(p.entity()){let _=l.swing(h,Hand::Off,true);let _=l.hurt_and_break(h,EquipmentSlot::MainHand,1);}
  c.command=now+CMD;let _=save(h,p,c);let _=d.play_sound(h,"minecraft:entity.ender_dragon.shoot",1.5,0.9);
 }
 pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>,dragons:&super::reaper_dragons::ReaperDragons)->Option<Flow>{
  let HostSide::Server(h)=side else{return None};let h:&mut dyn ServerHost=&mut **h;if e.click.hand!=Hand::Main||e.click.stack.item().id(h)!=ITEM{return None}
  *e.cancellation_result=InteractionResult::SuccessServer;let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Some(Flow::Cancel)};
  let o=p.entity();if p.game_mode(h)==Some(GameMode::Spectator){return Some(Flow::Cancel)}let Some(now)=p.level(h).and_then(|l|l.game_time(h))else{return Some(Flow::Cancel)};let c=read(h,p);let sneak=o.is_shift_key_down(h)==Some(true);
  if let Some(d)=resolve(h,p,c){
   if held(h,o).is_none_or(|s|token(&s)!=c.dragon){self.retire(h,p,c,now);return Some(Flow::Cancel)}
   if sneak||o.vehicle(h)==Some(d)&&o.rotation(h).is_some_and(|rot|rot[1]>65.){if let Ok(mut s)=self.0.lock(){let a=s.actors.entry(p.uuid()).or_insert(Motion{uuid:c.dragon.unwrap_or(0),rise:0,recall:0,landing:false,beam:0,thunder:false,owner_id:p.entity().id(),dragon_id:d.id(),hover:None});a.rise=0;a.recall=now+120;a.landing=o.vehicle(h)==Some(d);a.beam=0;a.thunder=false;a.hover=None;}}
   else if let Some(t)=choose(h,o){self.command(h,p,c,d,t,false,now,dragons);}
  }else if c.dragon.is_some(){self.retire(h,p,c,now);}
  else if let Some(mut stack)=held(h,o).filter(|s|token(s).is_some()){
    let cd=now+REC;let mut c=c;c.recovery=c.recovery.max(cd);let _=save(h,p,c);if let Some(n)=p.selected_slot(h){if write(&mut stack,None,cd){let _=p.update_inventory_slot(h,n as u32,stack);}}let _=p.set_item_cooldown(h,ITEM,REC as i32);
  }
  else if sneak{if self.summon(h,p,now,c){let _=p.action_bar(h,Text::literal("召唤末影龙 · 潜行右键召回，右键陨石，攻击雷息"));}}
  else{let _=p.action_bar(h,Text::literal("潜行右键召唤末影龙"));}
  Some(Flow::Cancel)
 }
 pub fn attack(&self,h:&mut dyn ServerHost,e:&AttackEntityEvent<'_>,dragons:&super::reaper_dragons::ReaperDragons)->Flow{
  let Some(p)=h.players().acting_player()else{return Flow::Continue};let o=p.entity();if held(h,o).is_none(){return Flow::Continue}
  let c=read(h,p);let Some(d)=resolve(h,p,c)else{return Flow::Continue};if held(h,o).is_none_or(|s|token(&s)!=c.dragon){return Flow::Continue}
  let Some(now)=p.level(h).and_then(|l|l.game_time(h))else{return Flow::Cancel};if let Some(t)=h.entity(e.entity.max(0)as u32).filter(|t|target_ok(h,o,*t)).or_else(||choose(h,o)){self.command(h,p,c,d,t,true,now,dragons);}Flow::Cancel
 }
 pub fn interact(&self,side:&mut HostSide,e:&EntityInteractEvent<'_>)->Option<InteractionResult>{
  let HostSide::Server(h)=side else{return None};let h:&mut dyn ServerHost=&mut **h;if e.kind!=super::reaper_dragons::DRAGON{return None}
  let d=h.entity(e.entity.max(0)as u32)?;let u=owner(h,d)?;let p=h.players().acting_player()?;if p.uuid()==u&&resolve(h,p,read(h,p))==Some(d)&&held(h,p.entity()).is_some()&&p.entity().position(h).zip(d.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=25.){let _=p.entity().start_riding(h,d,true);}Some(InteractionResult::Consume)
 }
 pub fn impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>)->Flow{
  if e.kind!="annoying_villagers_nclr:dragon_meteorite_projectile"{return Flow::Continue}let Some(d)=h.entity(e.owner)else{return Flow::Continue};let Some(u)=owner(h,d)else{return Flow::Continue};let Some(level)=d.level(h)else{return Flow::Continue};let Some(uuid)=d.known_uuid(h)else{return Flow::Continue};
  if let Some(o)=h.entity_by_uuid(EntityUuid(u)){if e.entity.and_then(|id|h.entity(id)).is_some_and(|t|super::friends(h,o,t)){return Flow::Cancel}}
  if let Ok(mut s)=self.0.lock(){if s.meteors.len()<16{s.meteors.push_back((level,e.at,u,uuid));}}Flow::Continue
 }
 pub fn tick(&self,h:&mut dyn ServerHost,now_tick:u64,dragons:&super::reaper_dragons::ReaperDragons){
  let (mut motions,inputs,cleanup,meteors)=if let Ok(mut s)=self.0.lock(){let n=s.cleanup.len().min(8);let m=s.meteors.len().min(2);(s.actors.clone(),s.inputs.clone(),s.cleanup.drain(..n).collect::<Vec<_>>(),s.meteors.drain(..m).collect::<Vec<_>>())}else{return};
  for id in cleanup{if let Some(d)=h.entity(id).filter(|d|super::kind_of(h,*d).as_deref()==Some(super::reaper_dragons::DRAGON)){if let Some(u)=owner(h,d){let ok=h.players().server_players().into_iter().find(|p|p.uuid()==u).is_some_and(|p|resolve(h,p,read(h,p))==Some(d));if !ok{super::reaper_dragons::retire_actor(h,d);}}}}
  for (level,at,u,uid)in meteors{let (Some(o),Some(d))=(h.entity_by_uuid(EntityUuid(u)),h.entity_by_uuid(EntityUuid(uid)))else{continue};if owner(h,d)!=Some(u)||o.level(h)!=Some(level){continue}
   let _=level.play_sound(h,"minecraft:entity.generic.explode",at,SoundSource::Players,1.2,0.8);
   if let Some(es)=level.entities_in(h,at.map(|x|x-3.),at.map(|x|x+3.)){for t in es.into_iter().take(16){if target_ok(h,o,t)&&t.position(h).is_some_and(|p|super::dist2(p,at)<=9.){let _=t.hurt(h,"minecraft:indirect_magic",12.,Some(d),Some(o));}}}
  }
  let mut keep=HashMap::new();
  for p in h.players().server_players().into_iter().take(24){
   let o=p.entity();let c=read(h,p);let Some(uuid)=c.dragon else{continue};let (Some(level),Some(at),Some(now))=(p.level(h),o.position(h),p.level(h).and_then(|l|l.game_time(h)))else{continue};
   let Some(d)=resolve(h,p,c)else{self.retire(h,p,c,now);continue};
   if o.is_alive(h)!=Some(true)||now>=c.until||d.level(h)!=Some(level)||held(h,o).is_none_or(|s|token(&s)!=Some(uuid)){self.retire(h,p,c,now);continue}
   let mut a=motions.remove(&p.uuid()).filter(|v|v.uuid==uuid).unwrap_or(Motion{uuid,rise:0,recall:0,landing:false,beam:0,thunder:false,owner_id:o.id(),dragon_id:d.id(),hover:None});super::reaper_dragons::body(h,d);
   a.owner_id=o.id();a.dragon_id=d.id();let mounted=o.vehicle(h)==Some(d);let dp=d.position(h).unwrap_or(at);
   let hover=a.hover.and_then(|v|v.target(h,d,now).filter(|&t|target_ok(h,o,t)).map(|t|(v,t)));
   if hover.is_none(){a.hover=None;a.beam=0;a.thunder=false;}
   if a.recall>now{
    let near=if a.landing{dp}else{[at[0]+3.,at[1],at[2]]};let land=level.clip(h,[near[0],near[1]+2.,near[2]],[near[0],near[1]-40.,near[2]],ClipBlock::Collider,ClipFluid::None).filter(|v|!v.miss).map(|v|[near[0],v.location[1]+0.05,near[2]]);
    if let Some(q)=land.filter(|q|super::reaper_dragons::clear(h,level,*q)){super::reaper_dragons::fly(h,d,level,q,0.8);if super::dist2(dp,q)<1.5{if a.landing&&mounted{let _=o.stop_riding(h);}else if !mounted&&super::dist2(dp,at)<25.{let _=o.start_riding(h,d,true);}a.recall=0;}}
   }else if a.rise>now{super::reaper_dragons::fly(h,d,level,[at[0]+3.,at[1]+15.,at[2]],0.55);}
   else if let Some((v,t))=hover{v.step(h,d,t,now,1);if a.thunder&&a.beam>now&&now_tick%5==0{dragons.ray_beam(h,o,d,t);}}
   else if mounted{
    let v=o.view_vector(h).unwrap_or([0.,0.,1.]);let flags=inputs.get(&p.uuid()).copied();let (forward,strafe,up,boost)=if let Some(f)=flags{(f64::from(f&1!=0)-f64::from(f&2!=0),f64::from(f&8!=0)-f64::from(f&4!=0),if f&16!=0{0.6}else{0.},f&64!=0)}else{(1.,0.,0.,o.is_sprinting(h)==Some(true))};
    let n=v[0].hypot(v[2]).max(0.01);let speed=if boost{1.5}else{0.9};let dir=[v[0]*forward-v[2]/n*strafe,v[1]*forward+up,v[2]*forward+v[0]/n*strafe];let q=std::array::from_fn(|i|dp[i]+dir[i]*speed);
    if level.has_collisions(h,[q[0]-1.375,q[1],q[2]-1.375,q[0]+1.375,q[1]+4.5,q[2]+1.375])==Some(false){super::reaper_dragons::fly(h,d,level,q,speed);}
   }else{let target=super::reaper_dragons::orbit(at,0,now,p.uuid());super::reaper_dragons::fly(h,d,level,target,0.9);}
   keep.insert(p.uuid(),a);
  }
  for (u,a) in motions{if !keep.contains_key(&u){if let Some(d)=h.entity_by_uuid(EntityUuid(a.uuid)).filter(|d|owner(h,*d)==Some(u)){super::reaper_dragons::retire_actor(h,d);}}}
  if let Ok(mut s)=self.0.lock(){s.actors=keep;let keys=s.actors.keys().copied().collect::<Vec<_>>();s.inputs.retain(|u,_|keys.contains(u));}
 }
}
#[test]fn source_dragon_lifetime_and_claim(){let c=Claim{dragon:Some(123),until:6000,recovery:2400,command:200};assert_eq!(decode(&encode(c)),c);assert_eq!((LIFE,REC,CMD),(6000,2400,200));}

struct ScytheTooltip;
#[mod_api::horizon_part]
impl ItemPart for ScytheTooltip{fn tooltip(&self,_:&dyn ClientHost,e:&mut TooltipEvent<'_>){
 e.lines.push((Text::literal("潜行右键：召唤/召回末影龙（5分钟）"),0xbbaaffff));
 e.lines.push((Text::literal("右键陨石，攻击雷息；骑乘时低头右键安全降落"),0xaaaaaaff));
 if token(e.stack).is_some(){e.lines.push((Text::literal("末影龙已绑定此镰刀"),0x80f7ffff));}
}}
