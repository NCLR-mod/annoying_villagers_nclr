//! Independently implemented, bounded story and weapon compatibility.
//! Persistent phase/partner tags survive chunk reload; temporary impacts expire.
use std::{collections::{HashMap, VecDeque}, sync::Mutex};
use mod_api::{ActiveEffect,EntityRef,EquipmentSlot,Flow,GameMode,Hand,Host,HostSide,Identifier,InteractionResult,ItemStack,LevelRef,LivingDeathEvent,ParticleKey,ParticleOptions,ProjectileImpactEvent,RightClickItemEvent,ServerHost,SoundSource,SpawnReason,Compound,ItemDisplayContext};
const BLUE:&str="annoying_villagers_nclr:blue_demon";
const ALEX:&str="annoying_villagers_nclr:alex";
const JEV:&str="annoying_villagers_nclr:jev";
const STEVE:&str="annoying_villagers_nclr:angry_steve";
const TRIDENT:&str="annoying_villagers_nclr:blue_demon_trident";
const HOOK:&str="annoying_villagers_nclr:hook_gun";
const THROW:&str="annoying_villagers_nclr:trident_skill_projectile";
const GRAPPLE:&str="annoying_villagers_nclr:hook_skill_projectile";
const PHASE:&str="av_blue_transition";
const SECOND:&str="av_blue_second";
const PROGRESS:&str="av_blue_progress_";
const PARTNER:&str="av_partner_";
const HOOK_RESTORE:&str="av_hook_restore_";
const MARKER:&str="av_temporary_trident_display";
const AWAKE_TICK:&str="av_steve_awake_";
#[derive(Clone,Copy)]
struct HookAction{owner:u32,uuid:u128,target:u32,target_uuid:u128,fire_at:u64,restore_at:u64,fired:bool}
#[derive(Clone,Copy)]
struct Impact {owner:u32,uuid:u128,target:Option<u32>,at:[f64;3],face:[i32;3],hook:bool}
#[derive(Clone,Copy)]
struct Field {owner:u32,uuid:u128,level:LevelRef,at:[f64;3],until:u64}
#[derive(Clone,Copy)]
struct Pull {owner:u32,uuid:u128,level:LevelRef,target:Option<(u32,u128)>,at:[f64;3],until:u64}
#[derive(Clone,Copy)]
struct Marker {id:u32,uuid:u128,owner:u32,owner_uuid:u128,until:u64}
#[derive(Default)]
struct State {
    markers:Vec<Marker>,stale:VecDeque<u32>, blue_pending:VecDeque<u32>, blue_active:Vec<(u32,u128)>,
    now:u64, watch_until:u64, projectiles:HashMap<u32,(u128,bool,u64)>, hooks:Vec<HookAction>, queue:VecDeque<Impact>,fields:Vec<Field>,pulls:Vec<Pull>,
    throw_cd:HashMap<u128,u64>,hook_cd:HashMap<u128,u64>,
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
    fn sparks(&self,host:&mut dyn ServerHost,l:LevelRef,p:[f64;3],r:f64){
        let k=self.keys.lock().ok().and_then(|k|k.as_ref().map(|(a,_)|*a));
        if let Some(k)=k{let _=l.send_particles(host,&ParticleOptions::simple(k),None,p,[r,0.25,r],0.035,12);}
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
        if e.kind==BLUE && (!has(host,ent,SECOND)||has(host,ent,PHASE)){
            if let Some(l)=host.living(ent){
                if l.set_health(host,1.0){
                    if !has(host,ent,PHASE){
                        if !ent.add_tag(host,PHASE){return Flow::Continue}
                        let _=ent.add_tag(host,SECOND);let _=ent.add_tag(host,&format!("{PROGRESS}0"));
                        sound(host,ent,"blue_demon_say_trident_festival");
                    }
                    if let Some(m)=host.mob(ent){let _=m.set_target(host,None);let _=m.set_no_ai(host,true);}
                    self.queue_blue(ent.id());
                    return Flow::Cancel
                }
            }
        }
        if e.kind==JEV||e.kind==ALEX{self.restore_hook(host,ent);}
        Flow::Continue
    }
    // Called by the existing bounded NPC scan, once every ten ticks while loaded.
    // Returning true skips normal combat for a transition.
    pub fn observe(&self,host:&mut dyn ServerHost,e:EntityRef,k:&str,nearby:&[(EntityRef,[f64;3],String)])->bool{
        if k==BLUE&&has(host,e,PHASE){
            let Some(l)=host.living(e)else{return false};
            let old=e.tags(host).unwrap_or_default().into_iter().find(|t|t.starts_with(PROGRESS));
            let elapsed=old.as_deref().and_then(|t|t.strip_prefix(PROGRESS)).and_then(|t|t.parse::<u32>().ok()).unwrap_or(0).min(700);
            let next=elapsed+10;
            if let Some(m)=host.mob(e){let _=m.set_no_ai(host,true);let _=m.set_target(host,None);}
            effect(host,e,"minecraft:resistance",30,4);
            if let (Some(h),Some(max))=(l.health(host),l.max_health(host)){let _=l.set_health(host,(h+4.).min(max));}
            if let (Some(lv),Some(p))=(e.level(host),e.position(host)){
                self.sparks(host,lv,p,2.5);
                // Add a finite ring of electrostatic zones in loaded space.
                if elapsed==0 {
                    for i in 0..10 {let a=i as f64*std::f64::consts::TAU/10.;let q=[p[0]+4.*a.cos(),p[1]+0.15,p[2]+4.*a.sin()];if lv.is_loaded(host,q.map(|v|v.floor() as i32)){self.field(host,e,lv,q,100);}}
                }
                if elapsed==100{sound(host,e,"blue_demon_say_phase_2_release");}
            }
            if next>=180{
                if let Some(s)=stack(host,"annoying_villagers_nclr:blue_demon_chestplate"){let _=l.set_equipment(host,EquipmentSlot::Chest,Some(s));}
                let _=e.remove_tag(host,PHASE);if let Some(t)=old{let _=e.remove_tag(host,&t);}
                if let Some(m)=host.mob(e){let _=m.set_no_ai(host,false);}
                return false
            }
            let new=format!("{PROGRESS}{next}");
            if e.add_tag(host,&new){if let Some(t)=old{let _=e.remove_tag(host,&t);}}
            return true
        }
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
    fn cooldown(&self,uuid:u128,hook:bool,ticks:u64)->bool{
        if let Ok(mut s)=self.state.lock(){let now=s.now;let m=if hook{&mut s.hook_cd}else{&mut s.throw_cd};m.retain(|_,v|*v>now);if m.len()>=128||m.contains_key(&uuid){return false}m.insert(uuid,now+ticks);true}else{false}
    }
    pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
        let HostSide::Server(host)=side else{return None};
        let host:&mut dyn ServerHost=&mut **host;
        if e.click.hand!=Hand::Main{return None}
        let id=e.click.stack.item().id(host);
        let rod=matches!(id.as_str(),"annoying_villagers_nclr:advanced_fishing_rod"|"annoying_villagers_nclr:tony_the_fishing_rod");if !rod&&id!=HOOK&&id!=TRIDENT{return None}
        let p=host.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)?;
        let ent=p.entity();let dual=super::skills::stack_is(host,ent,EquipmentSlot::OffHand,TRIDENT);
        // Dual normal use remains the electric burst in the previous skill system.
        if id==TRIDENT&&dual&&ent.is_shift_key_down(host)!=Some(true){return None}
        if rod&&ent.is_shift_key_down(host)==Some(true){if let Ok(mut s)=self.state.lock(){s.pulls.retain(|x|x.uuid!=p.uuid());s.projectiles.retain(|_,(u,b,_)|*u!=p.uuid()||!*b);s.queue.retain(|x|x.uuid!=p.uuid()||!x.hook);}return Some(Flow::Cancel)}let hook=id==HOOK||rod;
        if !self.cooldown(p.uuid(),hook,if rod{48}else if hook{100}else{20}){return Some(Flow::Cancel)}
        if let Some(projectile)=fire(host,ent,if hook{GRAPPLE}else{THROW},2.5,if hook{0.0}else{1.0}){
            self.track(projectile,p.uuid(),hook);self.watch();
            if !hook&&p.game_mode(host)!=Some(GameMode::Creative){
                if let Some(l)=host.living(ent){if let Some(mut s)=l.equipment(host,EquipmentSlot::MainHand){
                    if s.item().id(host)==TRIDENT{let d=s.damage().saturating_add(1);if d>=1561{let _=l.set_equipment(host,EquipmentSlot::MainHand,None);}else{s.set_damage(d);let _=l.set_equipment(host,EquipmentSlot::MainHand,Some(s));}}
                }}
            }
            if hook&&!rod{let _=p.set_item_cooldown(host,&id,100);}
            *e.cancellation_result=InteractionResult::SuccessServer;
        }
        Some(Flow::Cancel)
    }
    pub fn combat(&self,host:&mut dyn ServerHost,e:EntityRef,k:&str,target:EntityRef,d:f64){
        if !(k==ALEX||k==JEV||k==BLUE)||d<16.||d>324.{return}
        let Some(uuid)=e.uuid(host)else{return};
        let hook=k!=BLUE;
        if !self.cooldown(uuid,hook,if hook{280}else{160}){return}
        if hook{let _=self.arm_hook(host,e,target,uuid);}
        else if aim(host,e,target){if let Some(id)=fire(host,e,THROW,2.5,1.0){self.track(id,uuid,false);self.watch();}}
    }
    // Do not mutate projectiles in the impact callback; the native list is borrowed.
    pub fn impact(&self,host:&dyn ServerHost,e:&ProjectileImpactEvent<'_>){
        let Some(owner)=host.entity(e.owner)else{return};let Some(uuid)=owner.known_uuid(host)else{return};
        if let Ok(mut s)=self.state.lock(){if let Some((owner_uuid,hook,until))=s.projectiles.remove(&e.projectile){if owner_uuid==uuid&&until>=s.now&&s.queue.len()<32{s.queue.push_back(Impact{owner:e.owner,uuid,target:e.entity,at:e.at,face:e.face,hook});}}}
    }
    fn queue_blue(&self,id:u32){
        if let Ok(mut s)=self.state.lock(){
            if s.blue_pending.len()<128&&!s.blue_pending.contains(&id)&&!s.blue_active.iter().any(|(n,_)|*n==id){s.blue_pending.push_back(id);}
        }
    }
    pub fn phase_tracked(&self,host:&dyn ServerHost,e:EntityRef)->bool{
        if !has(host,e,PHASE){return false}
        let uuid=e.known_uuid(host);
        self.state.lock().is_ok_and(|s|s.blue_active.iter().any(|(id,u)|*id==e.id()&&Some(*u)==uuid))
    }
    pub fn observe_load(&self,kind:&str,id:u32,loaded:bool){
        if kind==BLUE{self.queue_blue(id);}

        if loaded&&kind=="minecraft:item_display"{if let Ok(mut s)=self.state.lock(){if s.stale.len()<256{s.stale.push_back(id);}}}
    }
    fn make_marker(&self,host:&mut dyn ServerHost,owner:EntityRef,level:LevelRef,at:[f64;3]){
        let Some(owner_uuid)=owner.uuid(host)else{return};
        let allowed=self.state.lock().is_ok_and(|s|s.markers.len()<40&&s.markers.iter().filter(|m|m.owner_uuid==owner_uuid).count()<10);
        if !allowed{return}
        let Some(item)=stack(host,TRIDENT)else{return};
        let Some(dimension)=level.dimension().id(host)else{return};
        let Some(id)=host.summon(&dimension,"minecraft:item_display",at,Compound::new())else{return};
        let Some(e)=host.entity(id)else{return};
        if !e.add_tag(host,MARKER){let _=e.discard(host);return}
        let (Some(uuid),Some(display))=(e.uuid(host),host.display(e))else{let _=e.discard(host);return};
        if display.set_item(host,Some(item)).ok()!=Some(true){let _=e.discard(host);return}
        let _=display.set_item_context(host,ItemDisplayContext::Ground);
        let admitted=if let Ok(mut s)=self.state.lock(){if s.markers.len()<40{let until=s.now+100;s.markers.push(Marker{id:e.id(),uuid,owner:owner.id(),owner_uuid,until});true}else{false}}else{false};
        if !admitted{let _=e.discard(host);}
    }
    fn field(&self,host:&mut dyn ServerHost,e:EntityRef,level:LevelRef,at:[f64;3],duration:u64){
        let Some(uuid)=e.uuid(host)else{return};
        if let Ok(mut s)=self.state.lock(){
            if s.fields.len()<40&&s.fields.iter().filter(|a|a.uuid==uuid).count()<10{
                let until=s.now+duration;s.fields.push(Field{owner:e.id(),uuid,level,at,until});
            }
        }
    }
    pub fn tick(&self,host:&mut dyn ServerHost,now:u64){
        if now%10==0{
            let (pending,active)=if let Ok(mut s)=self.state.lock(){
                let n=s.blue_pending.len().min(32);
                (s.blue_pending.drain(..n).collect::<Vec<_>>(),s.blue_active.clone())
            }else{(Vec::new(),Vec::new())};
            for id in pending{
                let Some(e)=host.entity(id)else{continue};
                if kind(host,e).as_deref()!=Some(BLUE)||!has(host,e,PHASE){continue}
                let Some(uuid)=e.known_uuid(host)else{self.queue_blue(id);continue};
                if let Ok(mut s)=self.state.lock(){if s.blue_active.len()<128&&!s.blue_active.iter().any(|(n,u)|*n==id&&*u==uuid){s.blue_active.push((id,uuid));}}
            }
            let mut done=Vec::new();
            for (id,uuid) in active{
                let Some(e)=host.entity(id).filter(|e|e.known_uuid(host)==Some(uuid))else{done.push((id,uuid));continue};
                if kind(host,e).as_deref()!=Some(BLUE)||!has(host,e,PHASE)||e.is_alive(host)!=Some(true){done.push((id,uuid));continue}
                let _=self.observe(host,e,BLUE,&[]);
                if !has(host,e,PHASE){done.push((id,uuid));}
            }
            if !done.is_empty(){if let Ok(mut s)=self.state.lock(){s.blue_active.retain(|x|!done.contains(x));}}
        }
        let (hits,fields,pulls,hook_shots,hook_restores,markers,stale)=if let Ok(mut s)=self.state.lock(){
            s.now=now;s.fields.retain(|f|f.until>now);s.pulls.retain(|p|p.until>now);
            let count=s.queue.len().min(8);let h=s.queue.drain(..count).collect::<Vec<_>>();
            let mut shots=Vec::new();let mut restores=Vec::new();
            for h in &mut s.hooks{if !h.fired&&h.fire_at<=now{h.fired=true;shots.push(*h);}}
            s.hooks.retain(|h|{if h.restore_at<=now{restores.push(*h);false}else{true}});
            let markers=s.markers.clone();
            let count=s.stale.len().min(16);let stale=s.stale.drain(..count).collect::<Vec<_>>();
            (h,if now%10==0{s.fields.clone()}else{Vec::new()},s.pulls.clone(),shots,restores,markers,stale)
        }else{return};
        for id in stale{if let Some(e)=host.entity(id){if kind(host,e).as_deref()==Some("minecraft:item_display")&&has(host,e,MARKER){let _=e.discard(host);}}}
        let mut finished=Vec::new();
        for m in markers{
            let Some(e)=host.entity(m.id).filter(|e|e.known_uuid(host)==Some(m.uuid))else{finished.push(m.uuid);continue};
            if !has(host,e,MARKER){finished.push(m.uuid);continue}
            if m.until<=now{let _=e.discard(host);finished.push(m.uuid);continue}
            // A short visual return; the held item remains owned by the player, so no duplication.
            if m.until.saturating_sub(now)<=15 {
                let owner=host.entity(m.owner).filter(|o|o.known_uuid(host)==Some(m.owner_uuid)&&o.level(host)==e.level(host));
                if let (Some(p),Some(q))=(e.position(host),owner.and_then(|o|o.position(host))){
                    let delta=[q[0]-p[0],q[1]+1.0-p[1],q[2]-p[2]];
                    let distance=delta.iter().map(|x|x*x).sum::<f64>().sqrt();
                    if distance<1.0{if let Some(o)=owner{if super::skills::stack_is(host,o,EquipmentSlot::Chest,"annoying_villagers_nclr:blue_demon_chestplate"){effect(host,o,"minecraft:regeneration",55,0)}}let _=e.discard(host);finished.push(m.uuid);}
                    else if distance<32.0{let step=distance.min(1.5)/distance;let next=std::array::from_fn(|i|p[i]+delta[i]*step);let _=e.teleport_to(host,next,None);}
                }
            }
        }
        if !finished.is_empty(){if let Ok(mut s)=self.state.lock(){s.markers.retain(|m|!finished.contains(&m.uuid));}}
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
            if !h.hook{self.field(host,o,l,h.at,100);let spot=if h.target.is_none(){std::array::from_fn(|i|h.at[i]+f64::from(h.face[i].clamp(-1,1))*0.12)}else{h.at};self.make_marker(host,o,l,spot);sound(host,o,"electrify");continue}
            let target=h.target.and_then(|id|host.entity(id)).filter(|t|t.id()!=o.id()&&!super::friends(host,o,*t)&&(alive(host,*t)||(kind(host,*t).as_deref()==Some("minecraft:item")&&super::skills::stack_is(host,o,EquipmentSlot::MainHand,"annoying_villagers_nclr:tony_the_fishing_rod")))).and_then(|t|Some((t.id(),t.uuid(host)?)));
            if h.target.is_some()&&target.is_none(){continue}
            if let Ok(mut s)=self.state.lock(){if s.pulls.len()<12&&!s.pulls.iter().any(|p|p.uuid==h.uuid){s.pulls.push(Pull{owner:h.owner,uuid:h.uuid,level:l,target,at:h.at,until:now+44});}}
        }
        let mut done=Vec::new();let mut damaged=std::collections::HashSet::new();
        for f in fields{
            let Some(o)=host.entity(f.owner).filter(|o|o.known_uuid(host)==Some(f.uuid)&&alive(host,*o)&&o.level(host)==Some(f.level))else{continue};
            let p=f.at;let r=1.5;
            if !f.level.is_loaded(host,p.map(|v|v.floor() as i32)){continue}
            self.sparks(host,f.level,p,r);
            if let Some(es)=f.level.entities_in(host,p.map(|v|v-r),p.map(|v|v+r)){
                for e in es.into_iter().take(12){
                    if e.id()==o.id()||!super::skills::safe_target(host,e)||super::tactics::allied(super::kind_of(host,e),super::kind_of(host,o))||e.position(host).is_none_or(|q|super::dist2(p,q)>r*r)||!damaged.insert((f.uuid,e.id())){continue}
                    let _=e.hurt(host,"minecraft:magic",4.,Some(o),Some(o));
                }
            }
        }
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
    fn phase_load_is_deduplicated_and_bounded() {
        let story=Story::default();
        story.observe_load(BLUE,42,true);
        story.observe_load(BLUE,42,false);
        assert_eq!(story.state.lock().unwrap().blue_pending.len(),1);
        for id in 100..400 { story.observe_load(BLUE,id,true); }
        assert_eq!(story.state.lock().unwrap().blue_pending.len(),128);
    }

    #[test]
    fn only_loaded_displays_enter_stale_cleanup() {
        let story=Story::default();
        story.observe_load("minecraft:item_display",1,false);
        story.observe_load("minecraft:item_display",2,true);
        story.observe_load("minecraft:zombie",3,true);
        assert_eq!(story.state.lock().unwrap().stale.iter().copied().collect::<Vec<_>>(),vec![2]);
    }
}
