//! Bounded gameplay compatibility for original voice cues and selected boss/weapon abilities.
//! The original Java classes and animation runtime are not executed.
use mod_api::{ActiveEffect,AttributeModifier,AttributeOperation,Compound,Tag,EntityRef,EquipmentSlot,Flow,GameMode,
    Hand,Host,HostSide,Identifier,InteractionResult,ItemStack,LevelRef,LivingDamagePostEvent,
    LivingDeathEvent,ModifierLifetime,ParticleOptions,ParticleKey,RandomSource,RightClickItemEvent,ServerHost,
    SoundSource,SpawnReason};
use std::collections::{HashMap,VecDeque};
use std::sync::Mutex;
const NS:&str="annoying_villagers_nclr:";
const SWORD:&str="annoying_villagers_nclr:legendary_sword";
const TRIDENT:&str="annoying_villagers_nclr:blue_demon_trident";
const OBSIDIAN:&str="annoying_villagers_nclr:shadow_obsidian_sword";
const OBSIDIAN_WEAPON:&str="annoying_villagers_nclr:shadow_obsidian_weapon";
const GLAIVE:&str="annoying_villagers_nclr:ender_glaive";
const HAMMER:&str="annoying_villagers_nclr:obsidian_sledgehammer";
const SPEED_ID:&str="annoying_villagers_nclr:legendary_awakening_speed";
const MAX_QUEUE:usize=128;
pub fn is_boss(kind:&str)->bool{kind.starts_with(NS) && matches!(kind.strip_prefix(NS),
    Some("herobrine_clone"|"shadow_herobrine_clone"|"transporter_herobrine_clone"|"herobrine_greg"|"low_herobrine_clone"|"low_shadow_herobrine_clone"|"herobrine_7"|"null"|"armored_herobrine"|"shadow_herobrine"|"glaive_herobrine"|"reaper_herobrine"|"swordsman_herobrine"|"sledgehammer_herobrine"|"aegis_herobrine"))}
fn event(kind:&str,mode:Voice)->Option<&'static str>{
    let name=kind.strip_prefix(NS)?;
    Some(match(mode,name){
        (Voice::Spawn,"steve")=>"steve_say_on_spawn",
        (Voice::Spawn,"angry_steve")=>"angry_steve_say_on_spawn",
        (Voice::Spawn,"chris")=>"chris_say_on_spawn",
        (Voice::Spawn,"jev")=>"jev_say_on_spawn",
        (Voice::Spawn,"shadow_herobrine")=>"shadow_herobrine_say_on_spawn",
        (Voice::Spawn,"herobrine_clone"|"shadow_herobrine_clone"|"low_herobrine_clone"|"low_shadow_herobrine_clone"|"herobrine_7")=>"herobrine_clone_say_on_spawn",
        (Voice::Death,"steve")=>"steve_say_on_death",
        (Voice::Death,"armored_herobrine")=>"armored_herobrine_say_on_death",
        (Voice::Death,k) if k.contains("herobrine")=>"herobrine_clone_say_on_death",
        (Voice::Hit,k) if k.contains("herobrine")=>"herobrine_clone_say_on_hurt",
        (Voice::Hit,"steve")=>"steve_say_what",
        (Voice::Fight,"steve")=>"steve_say_on_attack",
        (_, "angry_steve")=>"angry_steve_say",
        (_, "alex")=>"alex_say",
        (_, "jev")=>"jev_say_when_support_alex",
        (_, "blue_demon")=>"blue_demon_say",
        (_, "villager_scout"|"villager_scout_captain")=>"villager_scouts_say",
        (_, k) if k.contains("villager_knight")=>"villager_knights_say",
        (_, "null")=>"null_say",
        (_, "armored_herobrine")=>"armored_herobrine_say",
        (_, "glaive_herobrine"|"reaper_herobrine"|"swordsman_herobrine"|"sledgehammer_herobrine"|"aegis_herobrine")=>"elite_herobrine_say",
        (_, k) if k.contains("herobrine")=>"herobrine_clone_say",
        _=>return None
    })
}
#[derive(Clone,Copy)]
pub enum Voice{Spawn,Hit,Fight,Death}
#[derive(Clone,Copy)]
struct Zone{owner:u32,uuid:u128,level:LevelRef,expires:u64}
#[derive(Clone,Copy)]
struct Transform{level:LevelRef,pos:[f64;3],attacker:i32}
#[derive(Clone,Copy)]
struct Barrage{owner:u32,owner_uuid:u128,target:u32,target_uuid:u128,next:u64,left:u8,interval:u64,volleys:u8}
#[derive(Clone,Copy)]
struct Summon{owner:u32,owner_uuid:u128,target:u32,target_uuid:u128,due:u64}
#[derive(Clone,Copy)]
struct Minion{owner:u32,owner_uuid:u128,id:u32,uuid:u128,expires:u64}
#[derive(Clone,Copy)]
struct Wave{owner:u32,owner_uuid:u128,level:LevelRef,pos:[f64;3],step:u8,next:u64}
#[derive(Default)]
struct Runtime{
    tick:u64,voices:HashMap<u32,u64>,window:u64,voice_count:u8,
    hurt:VecDeque<(u32,Voice)>,transforms:VecDeque<Transform>,
    zones:Vec<Zone>,awakens:HashMap<u128,u64>,boss_cd:HashMap<u128,u64>,barrages:Vec<Barrage>,summons:Vec<Summon>,minions:Vec<Minion>,waves:Vec<Wave>,
}
#[derive(Default)]
pub struct Skills{state:Mutex<Runtime>,particle_keys:Mutex<Option<(ParticleKey,ParticleKey,ParticleKey)>>}
fn kind(host:&dyn Host,entity:EntityRef)->Option<String>{entity.kind(host).map(|k|k.id(host))}
// Check range before taking a long ability cooldown; movement may make the
// same target eligible on the next combat scan.
// Upstream full Shadow Herobrine maintains a 20-tick stationary machine-gun
// window and takes 200–299 ticks to recharge afterwards. It fires five blocks
// per tick in Java. Horizon on mobile uses a two-projectile volley under one
// global four-projectile budget; lower clones keep their existing short attack.
fn barrage_spec(kind:&str)->Option<(u8,u64,u8)>{
    match kind {
        "annoying_villagers_nclr:shadow_herobrine"=>Some((20,1,2)),
        "annoying_villagers_nclr:shadow_herobrine_clone"|"annoying_villagers_nclr:low_shadow_herobrine_clone"=>Some((4,5,1)),
        _=>None,
    }
}
fn barrage_cooldown(kind:&str,now:u64,id:u32)->u64{
    if kind=="annoying_villagers_nclr:shadow_herobrine"{220+(now+u64::from(id))%100}else{100}
}
fn skill_range_ready(kind:&str,distance2:f64)->bool {
    match kind {
        "annoying_villagers_nclr:blue_demon" => distance2<=25.0,
        "annoying_villagers_nclr:shadow_herobrine"|"annoying_villagers_nclr:shadow_herobrine_clone"|"annoying_villagers_nclr:low_shadow_herobrine_clone"|"annoying_villagers_nclr:glaive_herobrine" => (16.0..=256.0).contains(&distance2),
        "annoying_villagers_nclr:sledgehammer_herobrine"=>distance2<=256.0,
        "annoying_villagers_nclr:reaper_herobrine"=>distance2<=16.0,
        "annoying_villagers_nclr:transporter_herobrine_clone"|"annoying_villagers_nclr:herobrine_greg"=>distance2>64.0,
        _=>true,
    }
}
fn sound(host:&mut dyn ServerHost,entity:EntityRef,id:&str,volume:f32){
    let name=format!("{NS}{id}");
    if let (Some(level),Some(pos))=(entity.level(host),entity.position(host)){
        let _=level.play_sound(host,&name,pos,SoundSource::Hostile,volume,1.0);
    }
}
pub(crate) fn stack_is(host:&dyn Host,entity:EntityRef,slot:EquipmentSlot,id:&str)->bool{
    host.living(entity).and_then(|l|l.equipment(host,slot)).is_some_and(|s|s.item().id(host)==id)
}
pub(crate) fn safe_target(host:&dyn ServerHost,other:EntityRef)->bool{
    if other.is_alive(host)!=Some(true)||host.living(other).is_none(){return false}
    if kind(host,other).as_deref()==Some("minecraft:player"){
        return host.players().server_players().into_iter().any(|p|p.entity().id()==other.id()&&matches!(p.game_mode(host),Some(GameMode::Survival|GameMode::Adventure)))
    }
    true
}
fn buff(host:&mut dyn ServerHost,ent:EntityRef){
    let Some(living)=host.living(ent)else{return};
    for (name,amp) in [("minecraft:speed",2),("minecraft:jump_boost",2),("minecraft:regeneration",1),("minecraft:resistance",2),("minecraft:strength",2)]{
        if let Some(key)=host.effect_key(name){let _=living.add_effect(host,&ActiveEffect::new(key,25,amp,false,false,true));}
    }
    if let Ok(id)=Identifier::parse(SPEED_ID){
        let _=living.replace_attribute_modifier(host,"minecraft:attack_speed",AttributeModifier::new(id,0.5,AttributeOperation::AddMultipliedTotal),ModifierLifetime::Transient);
    }
}
pub(crate) fn awakening_model(host:&mut dyn ServerHost,ent:EntityRef,on:bool){
    let Some(l)=host.living(ent)else{return};
    let Some(mut stack)=l.equipment(host,EquipmentSlot::MainHand)else{return};
    if stack.item().id(host)!=SWORD{return}
    let current=stack.custom_model_data_floats();
    if on&&current.first()==Some(&1.0){return}
    if !on&&current.first()!=Some(&1.0){return}
    let mut data=Compound::new();
    data.insert("floats".into(),Tag::List(vec![Tag::Float((if on{1.0_f32}else{0.0_f32}).to_bits())]));
    let mut patch=Compound::new();patch.insert("minecraft:custom_model_data".into(),Tag::Compound(data));
    if stack.apply_components(&patch).is_ok(){let _=l.set_equipment(host,EquipmentSlot::MainHand,Some(stack));}
}
fn clear_buff(host:&mut dyn ServerHost,ent:EntityRef){
    if let (Some(l),Ok(id))=(host.living(ent),Identifier::parse(SPEED_ID)){
        let _=l.remove_attribute_modifier(host,"minecraft:attack_speed",&id);
    }
}
fn fire_projectile(host:&mut dyn ServerHost,owner:EntityRef,id:&str,offset:f32,speed:f32,spread:f32)->bool{
    let ammo=Identifier::parse(id).ok().and_then(|id|host.item_key(&id)).map(ItemStack::of);
    let (Some(living),Ok(ty))=(host.living(owner),Identifier::parse(id))else{return false};
    ammo.is_some_and(|stack|host.spawn_projectile_from_rotation(living,&ty,&stack,offset,speed,spread).is_some())
}
fn fire_obsidian(host:&mut dyn ServerHost,owner:EntityRef)->bool{
    fire_projectile(host,owner,"annoying_villagers_nclr:obsidian_skill_projectile",0.0,1.65,0.35)
}
fn fire_glaive(host:&mut dyn ServerHost,owner:EntityRef)->bool{
    fire_projectile(host,owner,"annoying_villagers_nclr:glaive_slice_projectile",0.0,1.6,0.0)
}
fn aim_and_fire(host:&mut dyn ServerHost,entity:EntityRef,target:EntityRef,glaive:bool)->bool{
    aim_and_fire_variant(host,entity,target,glaive,false)
}
fn aim_and_fire_variant(host:&mut dyn ServerHost,entity:EntityRef,target:EntityRef,glaive:bool,full_barrage:bool)->bool{
    if entity.is_alive(host)!=Some(true)||entity.level(host)!=target.level(host)||!safe_target(host,target)||super::friends(host,entity,target){return false}
    if let (Some(from),Some(to))=(entity.position(host),target.position(host)){
        let dx=to[0]-from[0];let dz=to[2]-from[2];let dy=to[1]-from[1];
        let yaw=(-dx.atan2(dz)).to_degrees() as f32;
        let pitch=(-dy.atan2((dx*dx+dz*dz).sqrt())).to_degrees() as f32;
        let _=entity.set_rotation(host,yaw,pitch);if glaive{fire_glaive(host,entity)}else if full_barrage{fire_projectile(host,entity,"annoying_villagers_nclr:obsidian_skill_projectile",0.0,2.5,0.35)}else{fire_obsidian(host,entity)}
    }else{false}
}
impl Skills{
    pub fn register(&self,r:&mut dyn mod_api::Registrar){
        let sparks=r.particle_key("minecraft:electric_spark");
        let portal=r.particle_key("minecraft:portal");
        if let Ok(mut keys)=self.particle_keys.lock(){*keys=Some((sparks,portal,r.particle_key("minecraft:cloud")));}
    }
    fn particles(&self,host:&mut dyn ServerHost,level:LevelRef,at:[f64;3],id:&str,count:i32,spread:[f64;3]){
        let key=self.particle_keys.lock().ok().and_then(|keys|keys.as_ref().map(|(a,b,_)|if id=="minecraft:portal"{*b}else{*a}));
        if let Some(key)=key{let _=level.send_particles(host,&ParticleOptions::simple(key),None,at,spread,0.05,count);}
    }

    pub fn voice(&self,host:&mut dyn ServerHost,entity:EntityRef,kind:&str,mode:Voice){
        let Some(id)=event(kind,mode)else{return};
        let admitted=if let Ok(mut s)=self.state.lock(){
            let now=s.tick;
            // Two spoken lines per second across the mod, at least ten seconds per NPC.
            if now/20!=s.window{s.window=now/20;s.voice_count=0;}
            if s.voice_count>=2 || (!matches!(mode,Voice::Death)&&s.voices.get(&entity.id()).is_some_and(|v|*v>now)){false}
            else {
                if s.voices.len()>512{s.voices.retain(|_,v|*v>now);}
                s.voices.insert(entity.id(),now+240+u64::from(entity.id()%100));
                s.voice_count+=1;true
            }
        }else{false};
        if admitted{sound(host,entity,id,0.85);}
    }
    pub fn damage_post(&self,e:&LivingDamagePostEvent<'_>){
        if !e.kind.starts_with(NS)||e.entity<=0||e.container.health_damage()<=0.0{return}
        if let Ok(mut s)=self.state.lock(){
            if s.hurt.len()<MAX_QUEUE{s.hurt.push_back((e.entity as u32,Voice::Hit));}
        }
    }
    pub fn death(&self,host:&mut dyn ServerHost,e:&LivingDeathEvent<'_>,stage:super::progression::Stage)->Flow{
        let Some(ent)=host.entity(e.entity)else{return Flow::Continue};
        self.voice(host,ent,e.kind,Voice::Death);
        if e.kind=="annoying_villagers_nclr:steve" {
            if let (Some(level),Some(pos))=(ent.level(host),ent.position(host)){
                if stage==super::progression::Stage::Hard{
                    // Original configuration default: 20% on the independent
                    // Annoying Villagers Hard progression stage.
                    let rolled=level.with_random(host,|r|r.next_int_bound(5).unwrap_or(1)).unwrap_or(1)==0;
                    if rolled{if let Ok(mut s)=self.state.lock(){if s.transforms.len()<16{s.transforms.push_back(Transform{level,pos,attacker:e.source.causing});}}}
                }
            }
        }
        Flow::Continue
    }
    fn start_zone(&self,host:&mut dyn ServerHost,owner:EntityRef)->bool{
        let (Some(level),Some(pos),Some(uuid))=(owner.level(host),owner.position(host),owner.uuid(host))else{return false};
        let admitted=if let Ok(mut s)=self.state.lock(){
            if s.zones.len()>=12 || s.zones.iter().any(|z|z.owner==owner.id()){false}
            else{let expires=s.tick+100;s.zones.push(Zone{owner:owner.id(),uuid,level,expires});true}
        }else{false};
        if admitted{sound(host,owner,"electrify",0.9);self.particles(host,level,pos,"minecraft:electric_spark",28,[2.5,0.5,2.5]);}
        admitted
    }
    fn start_wave(&self,host:&mut dyn ServerHost,owner:EntityRef)->bool{
        let (Some(level),Some(pos),Some(owner_uuid))=(owner.level(host),owner.position(host),owner.known_uuid(host))else{return false};
        let admitted=if let Ok(mut s)=self.state.lock(){
            if s.waves.len()>=6||s.waves.iter().any(|w|w.owner==owner.id()){false}
            else{let next=s.tick+1;s.waves.push(Wave{owner:owner.id(),owner_uuid,level,pos,step:0,next});true}
        }else{false};
        if admitted{sound(host,owner,"obsidian_hit",0.85);}
        admitted
    }
    pub fn click(&self,side:HostSide,e:&mut RightClickItemEvent<'_>)->Flow{
        let HostSide::Server(host)=side else{return Flow::Continue};
        if e.click.hand!=Hand::Main{return Flow::Continue}
        let id=e.click.stack.item().id(host);
        if !matches!(id.as_str(),SWORD|TRIDENT|OBSIDIAN|OBSIDIAN_WEAPON|GLAIVE|HAMMER){return Flow::Continue}
        let Some(player)=host.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)else{return Flow::Continue};
        let ent=player.entity();
        if player.has_item_cooldown(host,&id)==Some(true){return Flow::Continue}
        let success=match id.as_str(){
            SWORD=>{
                if let Ok(mut s)=self.state.lock(){let end=s.tick+600;s.awakens.insert(player.uuid(),end);}else{return Flow::Continue}
                let _=player.set_item_cooldown(host,SWORD,3000);
                buff(host,ent);awakening_model(host,ent,true);sound(host,ent,"heavy_attack_legendary_sword",0.8);true
            },
            TRIDENT=>{
                // Original electric-field special requires two tridents.
                if !stack_is(host,ent,EquipmentSlot::OffHand,TRIDENT){return Flow::Continue}
                if self.start_zone(host,ent){let _=player.set_item_cooldown(host,TRIDENT,1200);true}else{false}
            },
            GLAIVE=>{if fire_glaive(host,ent){let _=player.set_item_cooldown(host,GLAIVE,600);sound(host,ent,"blade_clash",0.7);true}else{false}},
            HAMMER=>{if self.start_wave(host,ent){let _=player.set_item_cooldown(host,HAMMER,1200);true}else{false}},
            _=>{
                if fire_obsidian(host,ent){let _=player.set_item_cooldown(host,&id,if id==OBSIDIAN{200}else{600});sound(host,ent,"obsidian_hit",0.7);true}else{false}
            }
        };
        if success{*e.cancellation_result=InteractionResult::SuccessServer;Flow::Cancel}else{Flow::Continue}
    }
    pub fn barrage_active(&self,host:&dyn ServerHost,entity:EntityRef)->bool{
        let Some(uuid)=entity.known_uuid(host)else{return false};
        self.state.lock().is_ok_and(|s|s.barrages.iter().any(|b|b.owner_uuid==uuid&&b.volleys>1&&b.left>0))
    }
    pub fn combat(&self,host:&mut dyn ServerHost,entity:EntityRef,kind:&str,target:EntityRef,distance2:f64){
        self.voice(host,entity,kind,Voice::Fight);
        if !is_boss(kind)&&kind!="annoying_villagers_nclr:blue_demon"{return}
        // Zombie templates can burn in sunlight; these story NPCs do not inherit that trait.
        if entity.fire_ticks(host).unwrap_or(0)>0{let _=entity.set_remaining_fire_ticks(host,0);}
        // The archived 3.0.7 Null only gets skeleton summons in full form 2.
        if kind=="annoying_villagers_nclr:null"&&super::boss_phase::form(host,entity)!=2{return;}
        // Distant targets must not consume the nearby electric-field cooldown.
        if !skill_range_ready(kind,distance2)||!safe_target(host,target)||super::friends(host,entity,target){return}
        let (Some(owner_uuid),Some(target_uuid))=(entity.known_uuid(host),target.known_uuid(host))else{return};
        let admitted=if let Ok(mut s)=self.state.lock(){
            let now=s.tick;
            if s.boss_cd.get(&owner_uuid).is_some_and(|t|*t>now){false}
            else{
                if s.boss_cd.len()>512{s.boss_cd.retain(|_,v|*v>now);}
                s.boss_cd.insert(owner_uuid,now+if kind=="annoying_villagers_nclr:blue_demon"{1200}else if kind=="annoying_villagers_nclr:null"{600+(now+entity.id() as u64)%601}else if kind=="annoying_villagers_nclr:glaive_herobrine"{600}else if kind=="annoying_villagers_nclr:sledgehammer_herobrine"{1200}else{barrage_cooldown(kind,now,entity.id())});true
            }
        }else{false};
        if !admitted{return}
        if kind=="annoying_villagers_nclr:blue_demon" {
            if distance2<=25.0 && !self.start_zone(host,entity){if let Ok(mut s)=self.state.lock(){s.boss_cd.remove(&owner_uuid);}}
        }else if let Some((duration,interval,volleys))=barrage_spec(kind) {
            let admitted=if let Ok(mut s)=self.state.lock(){
                if s.barrages.len()>=8||s.barrages.iter().any(|b|b.owner==entity.id()){false}
                else{let next=s.tick+1;s.barrages.push(Barrage{owner:entity.id(),owner_uuid,target:target.id(),target_uuid,next,left:duration,interval,volleys});true}
            }else{false};
            if admitted{sound(host,entity,"shadow_herobrine_say_obsidian_machine_gun",0.85);}else if let Ok(mut s)=self.state.lock(){let next=s.tick+20;s.boss_cd.insert(owner_uuid,next);}
        }else if kind=="annoying_villagers_nclr:glaive_herobrine"&&distance2>=16.0&&distance2<=256.0{
            if aim_and_fire(host,entity,target,true){sound(host,entity,"blade_clash",0.7);}
        }else if kind=="annoying_villagers_nclr:sledgehammer_herobrine"&&distance2<=256.0{
            let _=self.start_wave(host,entity);
        }else if kind=="annoying_villagers_nclr:aegis_herobrine"{super::story::effect(host,entity,"minecraft:resistance",35,0);
        }else if kind=="annoying_villagers_nclr:swordsman_herobrine"{super::story::effect(host,entity,"minecraft:speed",45,0);if distance2<=36.{let _=aim_and_fire(host,entity,target,true);}
        }else if kind=="annoying_villagers_nclr:reaper_herobrine"&&distance2<=16.{super::story::effect(host,target,"minecraft:wither",45,0);if let (Some(l),Some(p))=(entity.level(host),target.position(host)){self.particles(host,l,p,"minecraft:portal",12,[0.5,0.8,0.5]);}
        }else if kind=="annoying_villagers_nclr:null" {
            let admitted=if let Ok(mut s)=self.state.lock(){
                if s.summons.len()+s.minions.len()>=12||s.summons.iter().any(|a|a.owner==entity.id())||s.minions.iter().filter(|a|a.owner==entity.id()).count()>=2{false}
                else{let due=s.tick+30;s.summons.push(Summon{owner:entity.id(),owner_uuid,target:target.id(),target_uuid,due});true}
            }else{false};
            if admitted{sound(host,entity,"null_say",0.75);if let (Some(l),Some(p))=(entity.level(host),entity.position(host)){self.particles(host,l,p,"minecraft:portal",18,[0.6,0.7,0.6]);}}
        }else if matches!(kind,"annoying_villagers_nclr:transporter_herobrine_clone"|"annoying_villagers_nclr:herobrine_greg")&&distance2>64. {
            // Collision-checked short blink; no destructive block edits or chunk requests.
            if let (Some(level),Some(p))=(entity.level(host),target.position(host)){
                for off in [[2.0,0.0],[-2.0,0.0],[0.0,2.0],[0.0,-2.0]]{
                    let q=[p[0]+off[0],p[1],p[2]+off[1]];
                    if !level.is_loaded(host,q.map(|v|v.floor() as i32)){continue}
                    if level.has_collisions(host,[q[0]-0.31,q[1],q[2]-0.31,q[0]+0.31,q[1]+1.95,q[2]+0.31])==Some(false)
                        &&level.has_collisions(host,[q[0]-0.3,q[1]-0.3,q[2]-0.3,q[0]+0.3,q[1],q[2]+0.3])==Some(true){
                        let _=entity.teleport_to(host,q,None);sound(host,entity,"herobrine_understood",0.7);self.particles(host,level,q,"minecraft:portal",24,[0.4,0.7,0.4]);break
                    }
                }
            }
        }
    }
    pub fn tick(&self,host:&mut dyn ServerHost,now:u64){
        let (hurt,transforms,zones,awakened,shots,summons,minions,waves)=if let Ok(mut s)=self.state.lock(){
            s.tick=now;let n=s.hurt.len().min(12);let h=s.hurt.drain(..n).collect::<Vec<_>>();
            let n=s.transforms.len().min(2);let t=s.transforms.drain(..n).collect::<Vec<_>>();
            s.zones.retain(|z|z.expires>now);
            s.awakens.retain(|_,until|*until>now);
            let mut shots=Vec::new();
            let mut budget=4u8;
            // Rotate scheduling priority so simultaneous boss casts do not
            // permanently starve the tail of the bounded barrage queue.
            let n=s.barrages.len();if n>1{s.barrages.rotate_left((now as usize)%n);}
            for b in &mut s.barrages{if b.next<=now&&b.left>0&&budget>0{let mut shot=*b;shot.volleys=shot.volleys.min(budget);budget-=shot.volleys;shots.push(shot);b.left-=1;b.next=now+b.interval;}}
            s.barrages.retain(|b|b.left>0);
            let mut calls=Vec::new();
            s.summons.retain(|a|{if a.due<=now&&calls.len()<2{calls.push(*a);false}else{true}});
            let mut waves=Vec::new();
            for w in &mut s.waves{if w.next<=now&&w.step<4{waves.push(*w);w.step+=1;w.next=now+2;}}
            s.waves.retain(|w|w.step<4);
            (h,t,if now%10==0{s.zones.clone()}else{Vec::new()},s.awakens.clone(),shots,calls,if now%20==0{s.minions.clone()}else{Vec::new()},waves)
        }else{return};
        for(id,mode)in hurt{if let Some(ent)=host.entity(id){if let Some(k)=kind(host,ent){self.voice(host,ent,&k,mode);}}}
        for t in transforms{
            if !t.level.is_loaded(host,t.pos.map(|v|v.floor() as i32)){continue}
            if let Some(spawn)=t.level.spawn_mob(host,"annoying_villagers_nclr:angry_steve",t.pos,SpawnReason::Conversion){
                if t.attacker>0{if let (Some(mob),Some(attacker))=(host.mob(spawn),host.entity(t.attacker as u32)){
                    if let Some(l)=host.living(attacker){let _=mob.set_target(host,Some(l));}
                }}
            }
        }
        let mut cancelled=Vec::new();
        for b in shots{
            let (Some(owner),Some(target))=(host.entity(b.owner).filter(|e|e.known_uuid(host)==Some(b.owner_uuid)),host.entity(b.target).filter(|e|e.known_uuid(host)==Some(b.target_uuid)))else{cancelled.push(b.owner_uuid);continue};
            let full=b.interval==1;
            let eligible=owner.is_alive(host)==Some(true)&&owner.level(host)==target.level(host)&&safe_target(host,target)&&!super::friends(host,owner,target)
                &&owner.is_passenger(host)!=Some(true)&&host.mob(owner).is_some_and(|m|m.no_ai(host)!=Some(true));
            if !eligible{cancelled.push(b.owner_uuid);continue;}
            if full{if let Some(m)=host.mob(owner){let _=m.stop(host);let _=m.set_target(host,None);}let _=owner.set_velocity(host,[0.;3]);}
            for _ in 0..b.volleys{let _=aim_and_fire_variant(host,owner,target,false,full);}
        }
        if !cancelled.is_empty(){if let Ok(mut s)=self.state.lock(){s.barrages.retain(|b|!cancelled.contains(&b.owner_uuid));}}
        for w in waves{
            let Some(owner)=host.entity(w.owner).filter(|e|e.known_uuid(host)==Some(w.owner_uuid))else{continue};
            if owner.level(host)!=Some(w.level)||owner.is_alive(host)!=Some(true)||host.mob(owner).is_some_and(|m|m.no_ai(host)==Some(true)){continue}
            let r=4.0*(f64::from(w.step)+1.0);
            let p=w.pos;
            let key=self.particle_keys.lock().ok().and_then(|k|k.as_ref().map(|(_,_,c)|*c));
            if let Some(k)=key{
                let count=18+6*w.step as usize;
                let points:Vec<_>=(0..count).map(|i|{
                    let a=i as f64*std::f64::consts::TAU/count as f64;
                    [p[0]+r*a.cos(),p[1]+0.15,p[2]+r*a.sin()]
                }).collect();
                let _=w.level.send_particles_at(host,&ParticleOptions::simple(k),None,&points,[0.1,0.12,0.1],0.03,1);
            }
            if let Some(ents)=w.level.entities_in(host,[p[0]-r,p[1]-4.0,p[2]-r],[p[0]+r,p[1]+4.0,p[2]+r]){
                let source_kind=kind(host,owner);
                for e in ents.into_iter().take(32){
                    if e.id()==w.owner||!safe_target(host,e)||super::tactics::allied(source_kind.clone(),kind(host,e)){continue}
                    let Some(q)=e.position(host)else{continue};
                    let d=((q[0]-p[0]).powi(2)+(q[2]-p[2]).powi(2)).sqrt();
                    if d>r||d<(r-4.0).max(0.0){continue}
                    // Original GroundStuck effect has no SDK custom-effect adapter here.
                    // Use native slowness for the same duration and distance falloff.
                    let amp=(5.0*(1.0-d/16.0)).round().clamp(0.0,5.0) as i32;
                    if let (Some(l),Some(key))=(host.living(e),host.effect_key("minecraft:slowness")){
                        let _=l.add_effect(host,&ActiveEffect::new(key,160,amp,false,true,true));
                    }
                }
            }
        }
        for task in summons{
            let Some(owner)=host.entity(task.owner).filter(|e|e.known_uuid(host)==Some(task.owner_uuid))else{continue};
            if owner.is_alive(host)!=Some(true)||kind(host,owner).as_deref()!=Some("annoying_villagers_nclr:null")||super::boss_phase::form(host,owner)!=2||host.mob(owner).is_some_and(|m|m.no_ai(host)==Some(true)){continue}
            let Some(target)=host.entity(task.target).filter(|e|e.known_uuid(host)==Some(task.target_uuid))else{continue};
            if !safe_target(host,target)||super::friends(host,owner,target)||target.level(host)!=owner.level(host){continue}
            let (Some(level),Some(p))=(owner.level(host),owner.position(host))else{continue};
            for dx in [2.0,-2.0,3.0]{
                let q=[p[0]+dx,p[1],p[2]];
                if !level.is_loaded(host,q.map(|v|v.floor() as i32))||level.has_collisions(host,[q[0]-0.4,q[1],q[2]-0.4,q[0]+0.4,q[1]+2.5,q[2]+0.4])!=Some(false){continue}
                // Source NullSkeleton renderer uses vanilla wither-skeleton skin.
                // Use the engine's real wither skeleton and source base stats as adapter.
                if let Some(minion)=level.spawn_mob(host,"minecraft:wither_skeleton",q,SpawnReason::MobSummoned){
                    if let Some(l)=host.living(minion){
                        for (id,v) in [("minecraft:max_health",30.),("minecraft:movement_speed",0.35),("minecraft:armor",10.),("minecraft:follow_range",24.)]{let _=l.set_attribute_base(host,id,v);}
                        let _=l.set_health(host,30.0);
                    }
                    if let Some(mob)=host.mob(minion){if let Some(l)=host.living(target){let _=mob.set_target(host,Some(l));}}
                    let tracked=if let Some(uuid)=minion.known_uuid(host){if let Ok(mut s)=self.state.lock(){if s.minions.len()<12{s.minions.push(Minion{owner:task.owner,owner_uuid:task.owner_uuid,id:minion.id(),uuid,expires:now+600});true}else{false}}else{false}}else{false};
                    if !tracked{let _=minion.discard(host);continue}
                    self.particles(host,level,q,"minecraft:portal",20,[0.3,0.6,0.3]);break
                }
            }
        }
        // Clean up summoned compatibility mobs when their owner disappears or their bounded
        // service lifetime expires; don't scan unbounded entity lists.
        if !minions.is_empty(){
            let mut remove=Vec::new();
            for m in minions{
                let owner=host.entity(m.owner).is_some_and(|e|e.known_uuid(host)==Some(m.owner_uuid)&&e.is_alive(host)==Some(true));
                let ent=host.entity(m.id).filter(|e|e.known_uuid(host)==Some(m.uuid));
                if ent.is_none()||!owner||m.expires<=now{
                    if let Some(e)=ent{if kind(host,e).as_deref()==Some("minecraft:wither_skeleton"){let _=e.discard(host);}}
                    remove.push(m.id);
                }
            }
            if let Ok(mut s)=self.state.lock(){s.minions.retain(|m|!remove.contains(&m.id));}
        }
        if now%10!=0{return}
        // Refresh only while awakened and holding the sword; expire the transient modifier
        // when switching away, reconnecting or ending the state.
        for p in host.players().server_players().into_iter().take(16){
            let ent=p.entity();
            if awakened.contains_key(&p.uuid())&&stack_is(host,ent,EquipmentSlot::MainHand,SWORD){buff(host,ent);awakening_model(host,ent,true)}
            else {awakening_model(host,ent,false);if host.living(ent).and_then(|l|l.attribute_modifiers(host,"minecraft:attack_speed")).is_some_and(|m|m.iter().any(|v|v.id.to_string()==SPEED_ID)){clear_buff(host,ent)}}
        }
        for z in zones{
            let Some(owner)=host.entity(z.owner).filter(|o|o.known_uuid(host)==Some(z.uuid))else{continue};
            if owner.level(host)!=Some(z.level)||owner.is_alive(host)!=Some(true)||host.mob(owner).is_some_and(|m|m.no_ai(host)==Some(true)){continue}
            let Some(p)=owner.position(host) else{continue};let r=2.5;
            let Some(entities)=z.level.entities_in(host,[p[0]-r,p[1]-r,p[2]-r],[p[0]+r,p[1]+r,p[2]+r])else{continue};
            for e in entities.into_iter().take(16){
                if e.id()==z.owner||!safe_target(host,e){continue}
                if super::tactics::allied(kind(host,owner),kind(host,e)){continue}
                let _=e.hurt(host,"minecraft:magic",4.0,Some(owner),Some(owner));
            }
            self.particles(host,z.level,[p[0],p[1]+0.2,p[2]],"minecraft:electric_spark",16,[r,0.4,r]);
        }
    }
}

#[cfg(test)]
mod cooldown_range_tests {
    use super::{skill_range_ready,barrage_spec,barrage_cooldown};
    #[test]
    fn shadow_barrage_preserves_duration_and_recharge_with_mobile_budget(){
        assert_eq!(barrage_spec("annoying_villagers_nclr:shadow_herobrine"),Some((20,1,2)));
        assert_eq!(barrage_spec("annoying_villagers_nclr:shadow_herobrine_clone"),Some((4,5,1)));
        assert_eq!(barrage_spec("annoying_villagers_nclr:null"),None);
        for n in 0..100 {assert!((220..=319).contains(&barrage_cooldown("annoying_villagers_nclr:shadow_herobrine",n,5)));}
    }
    #[test]
    fn cooldown_only_starts_when_skill_range_matches() {
        assert!(!skill_range_ready("annoying_villagers_nclr:blue_demon",25.01));
        assert!(skill_range_ready("annoying_villagers_nclr:blue_demon",25.0));
        assert!(!skill_range_ready("annoying_villagers_nclr:glaive_herobrine",15.99));
        assert!(skill_range_ready("annoying_villagers_nclr:glaive_herobrine",16.0));
        assert!(skill_range_ready("annoying_villagers_nclr:glaive_herobrine",256.0));
        assert!(!skill_range_ready("annoying_villagers_nclr:glaive_herobrine",256.01));
        assert!(!skill_range_ready("annoying_villagers_nclr:sledgehammer_herobrine",257.0));
        assert!(skill_range_ready("annoying_villagers_nclr:reaper_herobrine",16.0));
        assert!(!skill_range_ready("annoying_villagers_nclr:reaper_herobrine",16.01));
        assert!(!skill_range_ready("annoying_villagers_nclr:herobrine_greg",64.0));
        assert!(skill_range_ready("annoying_villagers_nclr:herobrine_greg",64.01));
    }
}
