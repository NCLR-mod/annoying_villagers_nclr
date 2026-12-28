//! Independently implemented, bounded story and weapon compatibility.
//! Persistent phase/partner tags survive chunk reload; temporary impacts expire.
use std::{collections::{HashMap, VecDeque}, sync::Mutex};
use mod_api::{ActiveEffect,EntityRef,EquipmentSlot,FishingHookRef,Flow,GameMode,Hand,Host,HostSide,ClipBlock,ClipFluid,PlayerRef,Identifier,InteractionResult,ItemStack,ItemEntityRef,ItemKey,LevelRef,LivingDeathEvent,ParticleKey,ParticleOptions,ProjectileImpactEvent,RightClickItemEvent,RandomSource,ServerHost,SoundSource,SpawnReason};
const ALEX:&str="annoying_villagers_nclr:alex";
const JEV:&str="annoying_villagers_nclr:jev";
const STEVE:&str="annoying_villagers_nclr:angry_steve";
const HOOK:&str="annoying_villagers_nclr:hook_gun";
const ADVANCED_ROD:&str="annoying_villagers_nclr:advanced_fishing_rod";
const TONY_ROD:&str="annoying_villagers_nclr:tony_the_fishing_rod";
const GRAPPLE:&str="annoying_villagers_nclr:hook_skill_projectile";
const PARTNER:&str="av_partner_";
const HOOK_RESTORE:&str="av_hook_restore_";
const MARKER:&str="av_temporary_trident_display";
const AWAKE_TICK:&str="av_steve_awake_";
#[derive(Clone,Copy)]
struct HookAction{owner:u32,uuid:u128,target:u32,target_uuid:u128,fire_at:u64,restore_at:u64,fired:bool}
#[derive(Clone,Copy)]
struct Impact {owner:u32,uuid:u128,target:Option<u32>,at:[f64;3],hook:bool}
#[derive(Clone,Copy)]
struct Pull {owner:u32,uuid:u128,level:LevelRef,target:Option<(u32,u128)>,at:[f64;3],until:u64}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Rod{Advanced,Tony}
impl Rod{
 fn id(self)->&'static str{match self{Self::Advanced=>ADVANCED_ROD,Self::Tony=>TONY_ROD}}
 fn from(id:&str)->Option<Self>{match id{ADVANCED_ROD=>Some(Self::Advanced),TONY_ROD=>Some(Self::Tony),_=>None}}
 fn player_power(self,ground:bool)->f64{match (self,ground){(Self::Advanced,true)=>2.7,(Self::Advanced,false)=>2.0,(Self::Tony,true)=>4.1,(Self::Tony,false)=>3.1}}
 fn target_power(self,ground:bool,distance:f64)->f64{
  let (max,scale):(f64,f64)=match (self,ground){(Self::Advanced,true)=>(1.2,0.22),(Self::Advanced,false)=>(0.9,0.22),(Self::Tony,true)=>(2.0,0.35),(Self::Tony,false)=>(1.5,0.35)};
  max.min((distance-0.9).max(0.)*scale)
 }
}
pub(crate) fn is_grapple_rod(id:&str)->bool{Rod::from(id).is_some()}
#[derive(Clone,Copy)]struct RodImpulse{owner:u128,mover:u32,mover_uuid:u128,hook:u32,level:LevelRef,velocity:[f64;3],rod:Rod,self_plunge:bool}
const MAX_PLAYER_RODS:usize=24;
const STICKY_RANGE:f64=32.0;
const STICKY_LIFE:u64=140;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct StickyTarget{id:u32,uuid:u128}
#[derive(Clone,Copy)]
struct ItemTarget{entity:StickyTarget,key:ItemKey,count:u32}
#[derive(Clone,Copy)]
struct PendingReel{owner:u128,owner_id:u32,level:LevelRef,hook:u32,rod:Rod,at:[f64;3],sticky:Option<StickyTarget>,item:Option<ItemTarget>,queued:u64}
#[derive(Clone,Copy)]
enum RodMode{Returning([f64;3]),Sticky(StickyTarget),Item(ItemTarget)}
#[derive(Clone,Copy)]
struct PlayerRod{owner_id:u32,level:LevelRef,rod:Rod,mode:RodMode,started:u64,last_action:u64}
fn player_return_step(at:[f64;3],eye:[f64;3])->([f64;3],bool){
 let d=super::dist2(at,eye).sqrt();
 if !d.is_finite()||d<=0.65+1.35{return(eye,true)}
 (std::array::from_fn(|i|at[i]+(eye[i]-at[i])*1.35/d),false)
}
fn sticky_roll(probability_roll:f32,attach_roll:f32)->bool{
 probability_roll.is_finite()&&attach_roll.is_finite()&&attach_roll<0.30+0.20*probability_roll.clamp(0.,1.)
}
fn sticky_chance(h:&mut dyn ServerHost,level:LevelRef)->bool{
 level.with_random(h,|rng|sticky_roll(rng.next_float(),rng.next_float())).unwrap_or(false)
}
fn push_velocity(rotation:[f32;2],mut velocity:[f64;3],ground:bool)->Option<[f64;3]>{
 if !rotation.iter().all(|v|v.is_finite())||!velocity.iter().all(|v|v.is_finite()){return None}
 let(yaw,pitch)=((rotation[0] as f64).to_radians(),(rotation[1] as f64).to_radians());
 let dir=[-yaw.sin()*pitch.cos(),-pitch.sin(),yaw.cos()*pitch.cos()];
 let power=if ground{2.0}else{1.5};
 if ground{velocity[1]+=0.35;}
 Some(std::array::from_fn(|i|velocity[i]+dir[i]*power))
}
fn held_rod(h:&dyn Host,o:EntityRef,rod:Rod)->bool{
 [EquipmentSlot::MainHand,EquipmentSlot::OffHand].into_iter().any(|slot|super::skills::stack_is(h,o,slot,rod.id()))
}
fn sticky_valid(h:&dyn ServerHost,o:EntityRef,t:StickyTarget)->Option<EntityRef>{
 let e=h.entity(t.id).filter(|v|v.known_uuid(h)==Some(t.uuid)&&h.living(*v).is_some()&&pullable(h,o,*v))?;
 let (p,at)=(o.position(h)?,e.position(h)?);if super::dist2(p,at)>STICKY_RANGE*STICKY_RANGE{return None}
 let eye=o.eye_position(h)?;let center=[at[0],at[1]+e.dimensions(h)?.get(1)?*0.65,at[2]];
 let hit=o.level(h)?.clip(h,eye,center,ClipBlock::Collider,ClipFluid::None)?;
 (hit.miss||super::dist2(hit.location,center)<0.35).then_some(e)
}
fn collectible_for(owner:u128,target:Option<u128>,delay:i32)->bool{
 delay!=32767&&target.is_none_or(|u|u==owner)
}
fn valid_return_item(h:&dyn ServerHost,p:PlayerRef,t:ItemTarget)->Option<(EntityRef,ItemEntityRef)>{
 let e=h.entity(t.entity.id).filter(|e|e.known_uuid(h)==Some(t.entity.uuid)&&e.level(h)==p.level(h))?;
 let item=h.item_entity(e)?;
 let stack=item.stack(h)?;
 if !collectible_for(p.uuid(),item.target(h),item.pickup_delay(h)?)||stack.count()==0||stack.item()!=t.key||stack.count()!=t.count{return None}
 let (a,b)=(e.position(h)?,p.entity().position(h)?);
 (super::dist2(a,b)<=48.*48.).then_some((e,item))
}
fn rod_move(h:&mut dyn ServerHost,e:EntityRef,v:[f64;3],levitate:bool)->bool{
 let ok=if let Some(p)=h.players().server_players().into_iter().find(|p|p.entity()==e){p.set_velocity(h,v)}else{e.set_velocity(h,v)};
 if ok{
  if levitate{if let (Some(l),Some(k))=(h.living(e),h.effect_key("minecraft:levitation")){let _=l.add_effect(h,&ActiveEffect::new(k,5,1,false,false,false));}}
  let _=e.reset_fall_distance(h);
 }
 ok
}
fn source_impulse(rod:Rod,delta:[f64;3],mut velocity:[f64;3],ground:bool,self_plunge:bool)->Option<[f64;3]>{
 let distance=delta.iter().map(|x|x*x).sum::<f64>().sqrt();
 if !distance.is_finite()||distance<0.001{return None}
 let mut dir=delta.map(|x|x/distance);let max_y=if ground{1.0}else{0.7};dir[1]=dir[1].clamp(-max_y,max_y);
 let power=if self_plunge{rod.player_power(ground)}else{velocity=[0.;3];rod.target_power(ground,distance)};
 if power<=0.{return None}
 if ground{velocity[1]+=0.42;}
 Some(std::array::from_fn(|i|velocity[i]+dir[i]*power))
}
fn own_bobber(h:&dyn ServerHost,p:PlayerRef)->Option<FishingHookRef>{
 let owner=p.entity();let at=owner.position(h)?;let l=owner.level(h)?;
 l.entities_in(h,at.map(|v|v-34.),at.map(|v|v+34.))?.into_iter().filter_map(|e|h.fishing_hook(e)).find(|f|f.player_owner(h)==Some(owner))
}
fn pullable(h:&dyn ServerHost,owner:EntityRef,t:EntityRef)->bool{
 owner!=t&&owner.level(h)==t.level(h)&&!super::friends(h,owner,t)&&(super::skills::safe_target(h,t)||kind(h,t).as_deref()==Some("minecraft:item")&&h.item_entity(t).is_some())
}
#[derive(Default)]
struct State {
    stale:VecDeque<u32>,
    now:u64, watch_until:u64, projectiles:HashMap<u32,(u128,bool,u64)>, hooks:Vec<HookAction>, queue:VecDeque<Impact>,pulls:Vec<Pull>,
    hook_cd:HashMap<u128,u64>,rod_impulses:Vec<RodImpulse>,
    pending_reels:Vec<PendingReel>,player_rods:HashMap<u128,PlayerRod>,
}
#[derive(Default)]
pub struct Story{state:Mutex<State>,keys:Mutex<Option<(ParticleKey,ParticleKey)>>}
fn kind(host:&dyn Host,e:EntityRef)->Option<String>{e.kind(host).map(|k|k.id(host))}
fn stack(host:&dyn Host,id:&str)->Option<ItemStack>{host.item_key(&Identifier::parse(id).ok()?).map(ItemStack::of)}
fn has(host:&dyn Host,e:EntityRef,tag:&str)->bool{e.tags(host).is_some_and(|t|t.iter().any(|x|x==tag))}
fn alive(host:&dyn ServerHost,e:EntityRef)->bool{e.is_alive(host)==Some(true)&&host.living(e).is_some()&&(!kind(host,e).is_some_and(|k|k=="minecraft:player")||host.players().server_players().iter().any(|p|p.entity().id()==e.id()&&matches!(p.game_mode(host),Some(GameMode::Survival|GameMode::Adventure))))}
fn sound(host:&mut dyn ServerHost,e:EntityRef,name:&str){
    if let (Some(l),Some(p))=(e.level(host),e.position(host)){let _=l.play_sound(host,&format!("annoying_villagers_nclr:{name}"),p,SoundSource::Hostile,0.85,1.);}
}
fn fire(host:&mut dyn ServerHost,e:EntityRef,id:&str,speed:f32,spread:f32)->Option<u32>{
    let (Some(l),Some(ammo),Ok(ty))=(host.living(e),stack(host,id),Identifier::parse(id))else{return None};
    host.spawn_projectile_from_rotation(l,&ty,&ammo,0.,speed,spread).map(|p|p.entity().id())
}
fn aim(host:&mut dyn ServerHost,e:EntityRef,target:EntityRef)->bool{
    if e.level(host)!=target.level(host)||!alive(host,target){return false}
    let (Some(p),Some(q))=(e.position(host),target.position(host))else{return false};
    let dx=q[0]-p[0];let dz=q[2]-p[2];let dy=q[1]-p[1];
    let _=e.set_rotation(host,(-dx.atan2(dz)).to_degrees() as f32,(-dy.atan2((dx*dx+dz*dz).sqrt())).to_degrees() as f32);
    true
}
pub(crate) fn safe_spot(host:&dyn ServerHost,l:LevelRef,p:[f64;3])->bool{
    l.is_loaded(host,p.map(|v|v.floor() as i32))
    && l.has_collisions(host,[p[0]-0.35,p[1],p[2]-0.35,p[0]+0.35,p[1]+1.95,p[2]+0.35])==Some(false)
    && l.has_collisions(host,[p[0]-0.3,p[1]-0.5,p[2]-0.3,p[0]+0.3,p[1],p[2]+0.3])==Some(true)
}
pub(crate) fn effect(host:&mut dyn ServerHost,e:EntityRef,name:&str,d:i32,a:i32){
    if let (Some(l),Some(k))=(host.living(e),host.effect_key(name)){let _=l.add_effect(host,&ActiveEffect::new(k,d,a,false,false,true));}
}
impl Story{
    pub fn register(&self,r:&mut dyn mod_api::Registrar){
        if let Ok(mut key)=self.keys.lock(){*key=Some((r.particle_key("minecraft:electric_spark"),r.particle_key("minecraft:smoke")));}
    }
    fn track(&self,id:u32,uuid:u128,hook:bool){if let Ok(mut s)=self.state.lock(){let expiry=s.now+200;s.projectiles.retain(|_,v|v.2>expiry-200);if s.projectiles.len()<128{s.projectiles.insert(id,(uuid,hook,expiry));}}}
    fn watch(&self){if let Ok(mut s)=self.state.lock(){s.watch_until=s.now+200;}}
    pub fn hears(&self)->bool{self.state.lock().is_ok_and(|s|s.watch_until>s.now)}
    fn restore_hook(&self,host:&mut dyn ServerHost,e:EntityRef){
        let Some(tag)=e.tags(host).unwrap_or_default().into_iter().find(|t|t.starts_with(HOOK_RESTORE))else{return};
        let Some(l)=host.living(e)else{return};
        if super::skills::stack_is(host,e,EquipmentSlot::OffHand,HOOK){
            let replacement=match tag.strip_prefix(HOOK_RESTORE){
                Some("pearl")=>stack(host,"minecraft:ender_pearl"),
                Some("book")=>stack(host,"annoying_villagers_nclr:jev_book"),
                Some("empty")=>None,
                _=>return
            };
            if replacement.is_none()&&tag!=format!("{HOOK_RESTORE}empty"){return}
            if l.set_equipment(host,EquipmentSlot::OffHand,replacement).ok()!=Some(true){return}
        }
        // If the user changed the slot, preserve it.
        let _=e.remove_tag(host,&tag);
    }
    fn arm_hook(&self,host:&mut dyn ServerHost,e:EntityRef,target:EntityRef,uuid:u128)->bool{
        let Some(l)=host.living(e)else{return false};
        let (Some(tuuid),Some(gun))=(target.uuid(host),stack(host,HOOK))else{return false};
        let saved=l.equipment(host,EquipmentSlot::OffHand);
        let label=match saved.as_ref(){
            None=>"empty",
            Some(s) if s.count()==1&&stack(host,"minecraft:ender_pearl").is_some_and(|t|s.same_components(&t)&&s.item()==t.item())=>"pearl",
            Some(s) if s.count()==1&&stack(host,"annoying_villagers_nclr:jev_book").is_some_and(|t|s.same_components(&t)&&s.item()==t.item())=>"book",
            _=>return false
        };
        let tag=format!("{HOOK_RESTORE}{label}");
        if !e.add_tag(host,&tag){return false}
        if l.set_equipment(host,EquipmentSlot::OffHand,Some(gun)).ok()!=Some(true){let _=e.remove_tag(host,&tag);return false}
        let admitted=if let Ok(mut s)=self.state.lock(){
            if s.hooks.len()>=8||s.hooks.iter().any(|h|h.uuid==uuid){false}else{
                let now=s.now;s.hooks.push(HookAction{owner:e.id(),uuid,target:target.id(),target_uuid:tuuid,fire_at:now+7,restore_at:now+58,fired:false});true
            }
        }else{false};
        if !admitted{self.restore_hook(host,e);}
        admitted
    }
    pub fn death(&self,host:&mut dyn ServerHost,e:&LivingDeathEvent<'_>)->Flow{
        let Some(ent)=host.entity(e.entity)else{return Flow::Continue};
        if e.kind==JEV||e.kind==ALEX{self.restore_hook(host,ent);}
        Flow::Continue
    }
    // Called by the existing bounded NPC scan, once every ten ticks while loaded.
    // Returning true skips normal combat for a transition.
    pub fn observe(&self,host:&mut dyn ServerHost,e:EntityRef,k:&str,nearby:&[(EntityRef,[f64;3],String)])->bool{
        if k==STEVE{
            let Some(l)=host.living(e)else{return false};
            if let Some(tag)=e.tags(host).unwrap_or_default().into_iter().find(|t|t.starts_with(AWAKE_TICK)){
                let ticks=tag.strip_prefix(AWAKE_TICK).and_then(|t|t.parse::<u32>().ok()).unwrap_or(600);
                if ticks>=600{super::skills::awakening_model(host,e,false);let _=e.remove_tag(host,&tag);}
                else if e.add_tag(host,&format!("{AWAKE_TICK}{}",ticks+10)){let _=e.remove_tag(host,&tag);}
            }
            if !has(host,e,"av_steve_awakened")&&l.health(host).zip(l.max_health(host)).is_some_and(|(h,m)|h<m*0.5){
                if e.add_tag(host,"av_steve_awakened"){
                    let _=e.add_tag(host,&format!("{AWAKE_TICK}0"));
                    for (name,a) in [("minecraft:speed",2),("minecraft:jump_boost",2),("minecraft:resistance",0),("minecraft:strength",1),("minecraft:regeneration",0)]{effect(host,e,name,600,a);}
                    super::skills::awakening_model(host,e,true);sound(host,e,"angry_steve_say");
                }
            }
        }
        if k==ALEX&&!has(host,e,"av_jev_created"){
            if let (Some(l),Some(p),Some(uuid))=(e.level(host),e.position(host),e.uuid(host)){
                for offset in [[2.,0.],[-2.,0.],[0.,2.],[0.,-2.]]{
                    let q=[p[0]+offset[0],p[1],p[2]+offset[1]];
                    if !safe_spot(host,l,q){continue}
                    if let Some(j)=l.spawn_mob(host,JEV,q,SpawnReason::MobSummoned){
                        if let Some(jid)=j.uuid(host){
                            let _=j.add_tag(host,&format!("{PARTNER}{uuid:032x}"));let _=e.add_tag(host,&format!("{PARTNER}{jid:032x}"));
                            let _=e.add_tag(host,"av_jev_created");
                        } else {let _=j.discard(host);}
                        break
                    }
                }
            }
        }
        if k==JEV||k==ALEX{
            // Reconcile a temporarily equipped gun after chunk reload / restart.
            if let Some(uuid)=e.known_uuid(host){
                let active=self.state.lock().is_ok_and(|s|s.hooks.iter().any(|h|h.uuid==uuid&&h.owner==e.id()));
                if !active{self.restore_hook(host,e);}
            }
            if let Some(partner)=Self::partner(host,e,nearby){
                if let (Some(p),Some(q),Some(m))=(e.position(host),partner.position(host),host.mob(e)){
                    let distance=super::dist2(p,q);
                    if distance>36.&&distance<400.&&host.living(e).and_then(|l|l.last_attacker(host)).is_none(){let _=m.move_to(host,q,1.1);}
                }
            }
        }
        false
    }
    pub fn partner(host:&dyn ServerHost,e:EntityRef,nearby:&[(EntityRef,[f64;3],String)])->Option<EntityRef>{
        let t=e.tags(host)?.into_iter().find(|s|s.starts_with(PARTNER))?;
        let uuid=u128::from_str_radix(t.strip_prefix(PARTNER)?,16).ok()?;
        nearby.iter().map(|(e,_,_)|*e).find(|p|p.known_uuid(host)==Some(uuid))
    }
    fn cooldown(&self,uuid:u128,ticks:u64)->bool{
        if let Ok(mut s)=self.state.lock(){let now=s.now;let m=&mut s.hook_cd;m.retain(|_,v|*v>now);if m.len()>=128||m.contains_key(&uuid){return false}m.insert(uuid,now+ticks);true}else{false}
    }
    /// The native player hook cannot be moved or custom-cast by the pinned
    /// host (teleport is a no-op for Target::Hook). Its real retract remains
    /// authoritative. The subsequent line is visual-only; a sticky target is
    /// an ephemeral UUID-bound combat session, not a duplicated bobber.
    fn clear_player_rod(&self,h:&mut dyn ServerHost,p:PlayerRef){
      let removed=self.state.lock().ok().and_then(|mut s|s.player_rods.remove(&p.uuid())).is_some();
      if removed{if let Some(at)=p.entity().eye_position(h){super::npc_rods::send_visual(h,p.entity(),2,false,at);}}
    }
    pub fn stop_player_rods(&self){if let Ok(mut s)=self.state.lock(){s.player_rods.clear();s.pending_reels.clear();s.rod_impulses.clear();}}
    fn repeat_sticky(&self,h:&mut dyn ServerHost,p:PlayerRef,rod:Rod,hand:Hand)->Option<Flow>{
      let mut session=self.state.lock().ok()?.player_rods.get(&p.uuid()).copied()?;
      let Some(now)=self.state.lock().ok().map(|s|s.now)else{return None};
      let o=p.entity();
      let RodMode::Sticky(target)=session.mode else{self.clear_player_rod(h,p);return None};
      let slot=if hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};
      if rod!=Rod::Tony||session.owner_id!=o.id()||o.level(h)!=Some(session.level)||o.is_alive(h)!=Some(true)||now.saturating_sub(session.started)>STICKY_LIFE||o.is_shift_key_down(h)==Some(true)||!super::skills::stack_is(h,o,slot,rod.id()){
        self.clear_player_rod(h,p);return None
      }
      let Some(t)=sticky_valid(h,o,target)else{self.clear_player_rod(h,p);return None};
      if now.saturating_sub(session.last_action)<3{return Some(Flow::Cancel)}
      let (Some(op),Some(tp),Some(eye),Some(l))=(o.position(h),t.position(h),o.eye_position(h),h.living(o))else{self.clear_player_rod(h,p);return None};
      let center=[tp[0],tp[1]+t.dimensions(h).map(|v|v[1]*0.5).unwrap_or(0.5),tp[2]];
      let ground=t.on_ground(h)==Some(true);
      let close=super::dist2(op,tp)<=4.;
      let v=if close{o.rotation(h).and_then(|r|push_velocity(r,t.velocity(h).unwrap_or([0.;3]),ground))}
            else{source_impulse(rod,std::array::from_fn(|i|eye[i]-center[i]),[0.;3],ground,false)};
      let Some(v)=v else{self.clear_player_rod(h,p);return None};
      // One successful click, one physical impulse and one real five-point
      // native durability event; no fake items, projectiles or extra damage.
      if !rod_move(h,t,v,!close){self.clear_player_rod(h,p);return None}
      if p.has_infinite_materials(h)!=Some(true){let _=l.hurt_and_break(h,slot,5);}
      let _=l.swing(h,hand,true);
      let _=session.level.play_sound(h,"minecraft:entity.fishing_bobber.retrieve",op,SoundSource::Neutral,1.,0.5);
      session.last_action=now;session.started=now;
      if !held_rod(h,o,rod){self.clear_player_rod(h,p);return Some(Flow::Cancel)}
      if !sticky_chance(h,session.level){session.mode=RodMode::Returning(center);}
      if let Ok(mut s)=self.state.lock(){if s.player_rods.contains_key(&p.uuid()){s.player_rods.insert(p.uuid(),session);}}
      Some(Flow::Cancel)
    }
    fn tick_player_rods(&self,h:&mut dyn ServerHost,now:u64,pending:Vec<PendingReel>,impulses:&[(u128,u32,u32)]){
      for a in pending{
        if now.saturating_sub(a.queued)>3||h.entity(a.hook).and_then(|e|h.fishing_hook(e)).is_some(){continue}
        let Some(p)=h.player(a.owner).filter(|p|p.entity().id()==a.owner_id&&p.level(h)==Some(a.level)&&p.game_mode(h)!=Some(GameMode::Spectator))else{continue};
        let o=p.entity();if !held_rod(h,o,a.rod)||o.is_alive(h)!=Some(true)||own_bobber(h,p).is_some(){continue}
        let mode=if let Some(t)=a.item.filter(|t|valid_return_item(h,p,*t).is_some()&&self.state.lock().is_ok_and(|s|!s.player_rods.iter().any(|(u,v)|*u!=a.owner&&matches!(v.mode,RodMode::Item(i) if i.entity.uuid==t.entity.uuid)))){
          RodMode::Item(t)
        }else if let Some(t)=a.sticky.filter(|t|impulses.contains(&(a.owner,a.hook,t.id))&&sticky_valid(h,o,*t).is_some()){
          if sticky_chance(h,a.level){RodMode::Sticky(t)}else{RodMode::Returning(a.at)}
        }else{RodMode::Returning(a.at)};
        if let Ok(mut s)=self.state.lock(){if s.player_rods.len()<MAX_PLAYER_RODS||s.player_rods.contains_key(&a.owner){s.player_rods.insert(a.owner,PlayerRod{owner_id:a.owner_id,level:a.level,rod:a.rod,mode,started:now,last_action:now});}}
      }
      let sessions=self.state.lock().map(|s|s.player_rods.clone()).unwrap_or_default();
      for (owner,mut a) in sessions{
        let Some(p)=h.player(owner).filter(|p|p.entity().id()==a.owner_id&&p.level(h)==Some(a.level)&&p.game_mode(h)!=Some(GameMode::Spectator))else{if let Ok(mut s)=self.state.lock(){s.player_rods.remove(&owner);}continue};
        let o=p.entity();let Some(eye)=o.eye_position(h)else{self.clear_player_rod(h,p);continue};
        let eye=[eye[0],eye[1]-0.1,eye[2]];
        if !held_rod(h,o,a.rod)||o.is_alive(h)!=Some(true)||now.saturating_sub(a.started)>STICKY_LIFE{self.clear_player_rod(h,p);continue}
        let end=match a.mode{
          RodMode::Returning(at)=>{
            if super::dist2(at,eye)>48.*48.{self.clear_player_rod(h,p);continue}
            let(next,done)=player_return_step(at,eye);
            if done{self.clear_player_rod(h,p);continue}
            a.mode=RodMode::Returning(next);next
          }
          RodMode::Sticky(target)=>{
            let Some(t)=sticky_valid(h,o,target)else{self.clear_player_rod(h,p);continue};
            let Some(tp)=t.position(h)else{self.clear_player_rod(h,p);continue};
            [tp[0],tp[1]+t.dimensions(h).map(|v|v[1]*0.65).unwrap_or(0.5),tp[2]]
          }
          RodMode::Item(target)=>{
            // Move the actual existing item entity. Never copy or replace its
            // stack; a full bag, event veto, owner restriction, unload, or a
            // blocked path leaves the original item untouched on the ground.
            let Some((e,item))=valid_return_item(h,p,target)else{self.clear_player_rod(h,p);continue};
            let Some(at)=e.position(h)else{self.clear_player_rod(h,p);continue};
            let (next,done)=player_return_step(at,eye);
            let from=[at[0],at[1]+0.1,at[2]];
            let dest=[next[0],next[1]+0.1,next[2]];
            if !a.level.is_loaded(h,next.map(|v|v.floor()as i32))||
               !a.level.clip(h,from,dest,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss){
                self.clear_player_rod(h,p);continue
            }
            if !e.teleport_to(h,next,None)||!e.position(h).is_some_and(|p|super::dist2(p,next)<0.01){self.clear_player_rod(h,p);continue}
            if done{
              // The engine performs the one real pickup, including metadata,
              // count remainder, target/delay and other mods' cancellation.
              let _=p.touch_item(h,item);
              self.clear_player_rod(h,p);continue
            }
            next
          }
        };
        super::npc_rods::send_visual(h,o,1,false,end);
        if let Ok(mut s)=self.state.lock(){if s.player_rods.contains_key(&owner){s.player_rods.insert(owner,a);}}
      }
    }
    pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
        let HostSide::Server(host)=side else{return None};
        let host:&mut dyn ServerHost=&mut **host;
        let id=e.click.stack.item().id(host);
        if let Some(rod)=Rod::from(&id){
            let p=host.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)?;
            let o=p.entity();if p.game_mode(host)==Some(GameMode::Spectator){return Some(Flow::Continue)}
            // A real native FishingRod template casts normally and preserves fishing,
            // line rendering, hook collisions and durability. Queue one source
            // plunge only on a subsequent retract, after vanilla reel resolves.
            let Some(hook)=own_bobber(host,p)else{
              if let Some(flow)=self.repeat_sticky(host,p,rod,e.click.hand){*e.cancellation_result=InteractionResult::SuccessServer;return Some(flow)}
              return Some(Flow::Continue)
            };
            self.clear_player_rod(host,p);
            let Some(level)=o.level(host)else{return Some(Flow::Continue)};
            let(Some(at),Some(eye))=(hook.entity().position(host),o.eye_position(host))else{return Some(Flow::Continue)};
            // Queue the visual for every real native reel, including sneak
            // and ordinary fishing. Confirmation is deferred until the hook
            // has actually disappeared; never show a canceled reel.
            if let Ok(mut s)=self.state.lock(){
              let now=s.now;
              if s.pending_reels.len()<MAX_PLAYER_RODS&&!s.pending_reels.iter().any(|a|a.owner==p.uuid()&&a.hook==hook.entity().id()){
                s.pending_reels.push(PendingReel{owner:p.uuid(),owner_id:o.id(),level,hook:hook.entity().id(),rod,at,sticky:None,item:None,queued:now});
              }
            }
            let target=if let Some(t)=hook.hooked_in(host){
              if !pullable(host,o,t){return Some(Flow::Continue)}Some(t)
            }else{
              level.entities_in(host,at.map(|v|v-0.65),at.map(|v|v+0.65)).unwrap_or_default().into_iter().filter(|t|pullable(host,o,*t))
               .filter_map(|t|t.position(host).map(|p|(t,super::dist2(p,at)))).min_by(|a,b|a.1.total_cmp(&b.1)).map(|(t,_)|t)
            };
            // Tony collects the actual hooked dropped stack even on a
            // sneaking reel. Keep other owners' restricted pickup intact.
            if rod==Rod::Tony {
              let candidate=target.and_then(|t|{let stack=host.item_entity(t)?.stack(host)?;Some(ItemTarget{entity:StickyTarget{id:t.id(),uuid:t.known_uuid(host)?},key:stack.item(),count:stack.count()})}).filter(|t|valid_return_item(host,p,*t).is_some());
              if let Some(t)=candidate{if let Ok(mut s)=self.state.lock(){if let Some(a)=s.pending_reels.iter_mut().find(|a|a.owner==p.uuid()&&a.hook==hook.entity().id()){a.item=Some(t);}}}
            }
            if o.is_shift_key_down(host)==Some(true){return Some(Flow::Continue)}
            let(mover,velocity,self_plunge)=if let Some(t)=target{
              let Some(pos)=t.position(host)else{return Some(Flow::Continue)};
              let center=[pos[0],pos[1]+t.dimensions(host).map(|v|v[1]*0.5).unwrap_or(0.5),pos[2]];
              let Some(v)=source_impulse(rod,std::array::from_fn(|i|eye[i]-center[i]),[0.;3],t.on_ground(host)==Some(true),false)else{return Some(Flow::Continue)};(t,v,false)
            }else{
              if p.has_item_cooldown(host,&id)==Some(true){return Some(Flow::Continue)}
              let block=at.map(|v|v.floor()as i32);
              if !level.is_loaded(host,block)||level.fluid_state(host,block).is_some_and(|f|host.fluid_key("minecraft:water")==Some(f.fluid)){return Some(Flow::Continue)}
              if hook.entity().on_ground(host)!=Some(true)&&!hook.entity().velocity(host).is_some_and(|v|v.iter().map(|n|n*n).sum::<f64>()<0.001){return Some(Flow::Continue)}
              let sight=level.clip(host,eye,at,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss||super::dist2(hit.location,at)<=0.5);
              if !sight{return Some(Flow::Continue)}
              let Some(v)=source_impulse(rod,std::array::from_fn(|i|at[i]-eye[i]),o.velocity(host).unwrap_or([0.;3]),o.on_ground(host)==Some(true),true)else{return Some(Flow::Continue)};(o,v,true)
            };
            let living_target=host.living(mover).is_some();
            if let Some(uuid)=mover.known_uuid(host){if let Ok(mut s)=self.state.lock(){if s.rod_impulses.len()<24&&!s.rod_impulses.iter().any(|a|a.owner==p.uuid()&&a.hook==hook.entity().id()){
              s.rod_impulses.push(RodImpulse{owner:p.uuid(),mover:mover.id(),mover_uuid:uuid,hook:hook.entity().id(),level,velocity,rod,self_plunge});
              if rod==Rod::Tony&&!self_plunge&&living_target{
                if let Some(a)=s.pending_reels.iter_mut().find(|a|a.owner==p.uuid()&&a.hook==hook.entity().id()){a.sticky=Some(StickyTarget{id:mover.id(),uuid});}
              }
            }}}
            return Some(Flow::Continue);
        }
        if id!=HOOK||e.click.hand!=Hand::Main{return None}
        let p=host.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)?;
        let ent=p.entity();
        if !self.cooldown(p.uuid(),100){return Some(Flow::Cancel)}
        if let Some(projectile)=fire(host,ent,GRAPPLE,2.5,0.0){
            self.track(projectile,p.uuid(),true);self.watch();
            let _=p.set_item_cooldown(host,&id,100);
            *e.cancellation_result=InteractionResult::SuccessServer;
        }
        Some(Flow::Cancel)
    }
    pub fn combat(&self,host:&mut dyn ServerHost,e:EntityRef,k:&str,target:EntityRef,d:f64){
        if !(k==ALEX||k==JEV)||d<16.||d>324.{return}
        let Some(uuid)=e.uuid(host)else{return};
        if !self.cooldown(uuid,280){return}
        let _=self.arm_hook(host,e,target,uuid);
    }
    // Do not mutate projectiles in the impact callback; the native list is borrowed.
    pub fn impact(&self,host:&dyn ServerHost,e:&ProjectileImpactEvent<'_>){
        let Some(owner)=host.entity(e.owner)else{return};let Some(uuid)=owner.known_uuid(host)else{return};
        if let Ok(mut s)=self.state.lock(){if let Some((owner_uuid,hook,until))=s.projectiles.remove(&e.projectile){if owner_uuid==uuid&&until>=s.now&&s.queue.len()<32{s.queue.push_back(Impact{owner:e.owner,uuid,target:e.entity,at:e.at,hook});}}}
    }
    pub fn observe_load(&self,kind:&str,id:u32,loaded:bool){

        if loaded&&kind=="minecraft:item_display"{if let Ok(mut s)=self.state.lock(){if s.stale.len()<256{s.stale.push_back(id);}}}
    }
    pub fn tick(&self,host:&mut dyn ServerHost,now:u64){
        let (hits,pulls,hook_shots,hook_restores,stale,rod_impulses,pending_reels)=if let Ok(mut s)=self.state.lock(){
            s.now=now;s.pulls.retain(|p|p.until>now);
            let count=s.queue.len().min(8);let h=s.queue.drain(..count).collect::<Vec<_>>();
            let mut shots=Vec::new();let mut restores=Vec::new();
            for h in &mut s.hooks{if !h.fired&&h.fire_at<=now{h.fired=true;shots.push(*h);}}
            s.hooks.retain(|h|{if h.restore_at<=now{restores.push(*h);false}else{true}});
            let count=s.stale.len().min(16);let stale=s.stale.drain(..count).collect::<Vec<_>>();
            (h,s.pulls.clone(),shots,restores,stale,std::mem::take(&mut s.rod_impulses),std::mem::take(&mut s.pending_reels))
        }else{return};
        let mut moved=Vec::new();
        for a in rod_impulses{
          let Some(p)=host.player(a.owner).filter(|p|p.level(host)==Some(a.level)&&p.game_mode(host)!=Some(GameMode::Spectator))else{continue};
          // Never apply a plunge if another listener canceled the actual retraction.
          if host.entity(a.hook).and_then(|e|host.fishing_hook(e)).is_some(){continue}
          let Some(t)=host.entity(a.mover).filter(|t|t.known_uuid(host)==Some(a.mover_uuid)&&t.level(host)==Some(a.level))else{continue};
          if a.self_plunge{if t!=p.entity()||t.is_alive(host)!=Some(true){continue}}else if !pullable(host,p.entity(),t){continue}
          if rod_move(host,t,a.velocity,true){
            moved.push((a.owner,a.hook,a.mover));
            if a.self_plunge{let _=p.set_item_cooldown(host,a.rod.id(),20);}
          }
        }
        self.tick_player_rods(host,now,pending_reels,&moved);
        for id in stale{if let Some(e)=host.entity(id){if kind(host,e).as_deref()==Some("minecraft:item_display")&&has(host,e,MARKER){let _=e.discard(host);}}}
        for h in hook_shots{
            if let (Some(o),Some(t))=(host.entity(h.owner),host.entity(h.target)){
                if o.known_uuid(host)==Some(h.uuid)&&t.known_uuid(host)==Some(h.target_uuid)&&alive(host,o)
                &&super::skills::stack_is(host,o,EquipmentSlot::OffHand,HOOK)&&aim(host,o,t){
                  if let Some(id)=fire(host,o,GRAPPLE,2.5,0.){self.track(id,h.uuid,true);self.watch();
                    if let Some(l)=host.living(o){let _=l.swing(host,Hand::Off,true);}
                  }
                }
            }
        }
        for h in hook_restores{if let Some(o)=host.entity(h.owner).filter(|o|o.known_uuid(host)==Some(h.uuid)){self.restore_hook(host,o);}}
        for h in hits{
            let Some(o)=host.entity(h.owner).filter(|o|o.known_uuid(host)==Some(h.uuid)&&alive(host,*o))else{continue};
            let Some(l)=o.level(host)else{continue};if !l.is_loaded(host,h.at.map(|v|v.floor() as i32)){continue}
            if !h.hook{continue}
            let target=h.target.and_then(|id|host.entity(id)).filter(|t|t.id()!=o.id()&&!super::friends(host,o,*t)&&(alive(host,*t)||(kind(host,*t).as_deref()==Some("minecraft:item")&&super::skills::stack_is(host,o,EquipmentSlot::MainHand,"annoying_villagers_nclr:tony_the_fishing_rod")))).and_then(|t|Some((t.id(),t.uuid(host)?)));
            if h.target.is_some()&&target.is_none(){continue}
            if let Ok(mut s)=self.state.lock(){if s.pulls.len()<12&&!s.pulls.iter().any(|p|p.uuid==h.uuid){s.pulls.push(Pull{owner:h.owner,uuid:h.uuid,level:l,target,at:h.at,until:now+44});}}
        }
        let mut done=Vec::new();
        for p in pulls{
            let Some(o)=host.entity(p.owner).filter(|o|o.known_uuid(host)==Some(p.uuid)&&alive(host,*o)&&o.level(host)==Some(p.level))else{done.push(p.uuid);continue};
            let Some(op)=o.position(host)else{done.push(p.uuid);continue};
            let (mover,dest)=if let Some((id,uuid))=p.target{
                let Some(t)=host.entity(id).filter(|t|t.known_uuid(host)==Some(uuid)&&(alive(host,*t)||kind(host,*t).as_deref()==Some("minecraft:item"))&&t.level(host)==Some(p.level))else{done.push(p.uuid);continue};(t,op)
            }else{(o,p.at)};
            let Some(mp)=mover.position(host)else{done.push(p.uuid);continue};
            let d=super::dist2(mp,dest).sqrt();
            if !(1.7..=22.).contains(&d){done.push(p.uuid);continue}
            let speed=if super::skills::stack_is(host,o,EquipmentSlot::MainHand,"annoying_villagers_nclr:tony_the_fishing_rod"){0.86}else{0.55};let v=std::array::from_fn(|i|(dest[i]-mp[i])/d*speed);
            if let Some(player)=host.players().server_players().into_iter().find(|a|a.entity().id()==mover.id()){let _=player.set_velocity(host,v);}else{let _=mover.set_velocity(host,v);}
            if now%4==0{
                let k=self.keys.lock().ok().and_then(|k|k.as_ref().map(|(_,b)|*b));
                if let Some(k)=k{let points:Vec<_>=(1..8).map(|i|std::array::from_fn(|j|mp[j]+(dest[j]-mp[j])*i as f64/8.)).collect();let _=p.level.send_particles_at(host,&ParticleOptions::simple(k),None,&points,[0.;3],0.,1);}
            }
        }
        if !done.is_empty(){if let Ok(mut s)=self.state.lock(){s.pulls.retain(|p|!done.contains(&p.uuid));}}
    }
}

#[cfg(test)]
mod phase_queue_tests {
    use super::*;

    #[test]
    fn only_loaded_displays_enter_stale_cleanup() {
        let story=Story::default();
        story.observe_load("minecraft:item_display",1,false);
        story.observe_load("minecraft:item_display",2,true);
        story.observe_load("minecraft:zombie",3,true);
        assert_eq!(story.state.lock().unwrap().stale.iter().copied().collect::<Vec<_>>(),vec![2]);
    }
}

#[test]fn original_rod_plunge_powers(){
 let a=source_impulse(Rod::Advanced,[10.,0.,0.],[0.;3],true,true).unwrap();assert_eq!(a,[2.7,0.42,0.]);
 let t=source_impulse(Rod::Tony,[10.,0.,0.],[0.;3],false,true).unwrap();assert_eq!(t,[3.1,0.,0.]);
 assert_eq!(source_impulse(Rod::Advanced,[10.,0.,0.],[4.;3],true,false).unwrap(),[1.2,0.42,0.]);
 assert_eq!(source_impulse(Rod::Tony,[10.,0.,0.],[4.;3],false,false).unwrap(),[1.5,0.,0.]);
 assert!(source_impulse(Rod::Tony,[0.1,0.,0.],[0.;3],true,false).is_none());
}


#[test]
fn player_rod_source_return_and_sticky(){
 let (p,end)=player_return_step([10.,0.,0.],[0.;3]);assert!(!end);assert!((p[0]-8.65).abs()<1e-9);
 assert_eq!(player_return_step([0.5,0.,0.],[0.;3]),([0.;3],true));
 assert!(sticky_roll(0.,0.29));assert!(!sticky_roll(0.,0.31));assert!(sticky_roll(1.,0.49));assert!(!sticky_roll(1.,0.51));
 let p=push_velocity([0.,0.],[0.;3],true).unwrap();assert!((p[1]-0.35).abs()<1e-9&&(p[2]-2.).abs()<1e-9);
 let p=push_velocity([90.,0.],[0.;3],false).unwrap();assert!((p[0]+1.5).abs()<1e-9&&p[2].abs()<1e-9);
 assert!(push_velocity([f32::NAN,0.],[0.;3],false).is_none());
 assert!(collectible_for(1,None,0));assert!(collectible_for(1,Some(1),10));assert!(!collectible_for(1,Some(2),0));assert!(!collectible_for(1,None,32767));
}
