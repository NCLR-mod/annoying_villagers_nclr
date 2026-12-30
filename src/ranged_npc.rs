//! Finite NPC bow combat adapted from AVNpcRangedBowAttackGoal. The pinned
//! SDK exposes real equipment and journaled attached inventory. Supported
//! viewer NPCs migrate the old saved quiver to actual bag slots; other NPCs
//! keep the bounded legacy quiver, and all fire real arrows.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const BOW:&str="minecraft:bow";
const ARROW:&str="minecraft:arrow";
const TAG:&str="av_npc_quiver_v1_";
const MAX_AMMO:u8=24;
const LIMIT:usize=16;
const DRAW:i64=20;
const REST:i64=20;
const MELEE2:f64=36.;
const RANGE2:f64=196.;
pub fn supports(k:&str)->bool{
    matches!(k,super::bedrock_extras::BLUE_KNIGHT|super::bedrock_extras::ARCHER|super::bedrock_extras::COPPER_SCOUT|super::bedrock_extras::IRON_SCOUT|"annoying_villagers_nclr:player_low"|"annoying_villagers_nclr:player_mid"|"annoying_villagers_nclr:player_high"|
        "annoying_villagers_nclr:villager_scout"|"annoying_villagers_nclr:villager_scout_captain"|
        "annoying_villagers_nclr:villager_knight"|"annoying_villagers_nclr:red_villager_knight"|"annoying_villagers_nclr:blue_villager_knight"|
        "annoying_villagers_nclr:green_villager_knight"|"annoying_villagers_nclr:purple_villager_knight"|
        "annoying_villagers_nclr:steve"|"annoying_villagers_nclr:angry_steve"|"annoying_villagers_nclr:alex"|"annoying_villagers_nclr:chris")
}
#[derive(Clone,Copy,Debug,Default,Eq,PartialEq)]
struct Quiver{rev:u64,ammo:u8,cooldown:i64,enchanted:u8}
impl Quiver{
    fn tag(self)->String{format!("{TAG}{}_{}_{}_{}",self.rev,self.ammo,self.cooldown,self.enchanted)}
    fn parse(s:&str)->Option<Self>{
        let mut p=s.strip_prefix(TAG)?.split('_');let rev=p.next()?.parse().ok()?;let ammo=p.next()?.parse::<u8>().ok()?;let cooldown=p.next()?.parse().ok()?;
        // Old v1 saves stored ordinary arrows only; retain their exact count.
        let enchanted=p.next().map(|n|n.parse::<u8>().ok()).unwrap_or(Some(0))?;
        (p.next().is_none()&&u16::from(ammo)+u16::from(enchanted)<=u16::from(MAX_AMMO)&&cooldown>=0).then_some(Self{rev,ammo,cooldown,enchanted})
    }
    fn edited(self,ammo:u8,cooldown:i64)->Self{Self{rev:self.rev.saturating_add(1),ammo,cooldown,enchanted:self.enchanted}}
    fn total(self)->u8{self.ammo+self.enchanted}
    fn choose(self,prefer_enchanted:bool)->Option<bool>{if prefer_enchanted&&self.enchanted>0{Some(true)}else if self.ammo>0{Some(false)}else{None}}
    fn transfer(self,special:bool,count:i16)->Self{let mut next=self.edited(self.ammo,self.cooldown);if special{next.enchanted=(i16::from(self.enchanted)+count).clamp(0,i16::from(MAX_AMMO))as u8;}else{next.ammo=(i16::from(self.ammo)+count).clamp(0,i16::from(MAX_AMMO))as u8;}next}
    fn rollback(self,old:Self)->Self{Self{rev:self.rev.saturating_add(1),..old}}
}
fn prefer_enchanted(h:&dyn Host,e:EntityRef)->bool{super::kind_of(h,e).is_some_and(|k|super::enchanted_arrows::protected(&k)||matches!(k.as_str(),"annoying_villagers_nclr:transporter_herobrine_clone"))}
// Migrating the existing tag count to SDK-backed inventory is one
// attachment transaction. The persisted marker prevents stale tags from
// being spent or dropped a second time after reload.
fn mencode(v:&u8)->Result<Compound,AttachmentError>{Ok(Compound::from([("version".into(),Tag::Byte(*v as i8))]))}
fn mdecode(v:&Compound)->Result<u8,AttachmentError>{match v.get(&"version".into()){Some(Tag::Byte(1))=>Ok(1),_=>Err(AttachmentError::Decode)}}
static MIGRATED:AttachmentType<u8>=AttachmentType{namespace:"annoying_villagers_nclr",name:"quiver_bag_migrated_v1",default:||0,codec:Some(AttachmentCodec{encode:mencode,decode:mdecode}),copy_on_death:false,sync:false};
fn bag_mode(h:&mut dyn ServerHost,e:EntityRef)->Result<bool,AttachmentError>{
    MIGRATED.get_existing(h,Holder::Entity(e.id())).map(|v|v==Some(1))
}
fn parse_tags(h:&dyn Host,e:EntityRef)->Option<(Vec<String>,Quiver)>{let tags=e.tags(h)?;let q=tags.iter().filter_map(|s|Quiver::parse(s)).max_by_key(|q|q.rev)?;Some((tags,q))}
pub fn migrate_bag(h:&mut dyn ServerHost,e:EntityRef)->bool{
    if !super::kind_of(h,e).is_some_and(|k|super::inventory_viewer::supports(&k)&&supports(&k)){return false}
    match bag_mode(h,e){Ok(true)=>return true,Err(_)=>return false,_=>{}}
    let q=match parse_tags(h,e){Some((_,q))=>q,None=>{if e.tags(h).is_none_or(|tags|tags.iter().any(|t|t.starts_with(TAG))){return false}Quiver::default()}};let b=super::inventory_viewer::bag(e);
    h.transaction(|h,tx|{for (id,n) in [(ARROW,q.ammo),(super::enchanted_arrows::ITEM,q.enchanted)]{
        if n==0{continue}let Some(stack)=super::make_stack(h,id)else{return Err(())};
        if b.insert_any(h,tx,&ItemResource::of(&stack),u32::from(n))!=u32::from(n){return Err(())}
    }if MIGRATED.set(h,Holder::Entity(e.id()),1).is_err(){return Err(())}Ok(())}).is_ok()
}
fn bag_count(h:&mut dyn ServerHost,e:EntityRef)->(u8,u8){
    let b=super::inventory_viewer::bag(e);let(mut ordinary,mut special)=(0u32,0u32);
    for i in 0..b.size(h){if let Some(r)=b.resource(h,i).filter(|r|r.as_stack().components().is_none()){match r.item().id(h).as_str(){ARROW=>ordinary=ordinary.saturating_add(b.amount(h,i)),super::enchanted_arrows::ITEM=>special=special.saturating_add(b.amount(h,i)),_=>{}}}}
    // A bag may hold more than the NPC's mobile combat budget; never truncate
    // the actual stacks. Reserve at least one visible count for each arrow type.
    combat_counts(ordinary,special)
}
fn combat_counts(ordinary:u32,special:u32)->(u8,u8){let special=special.min(u32::from(MAX_AMMO)-u32::from(ordinary>0))as u8;let normal=ordinary.min(u32::from(MAX_AMMO-special))as u8;(normal,special)}
fn take_bag_arrow(h:&mut dyn ServerHost,e:EntityRef,special:bool)->Option<ItemResource>{
    let id=if special{super::enchanted_arrows::ITEM}else{ARROW};let b=super::inventory_viewer::bag(e);
    for i in 0..b.size(h){if let Some(r)=b.resource(h,i).filter(|r|r.item().id(h)==id&&r.as_stack().components().is_none()){
        if h.transaction(|h,tx|if b.extract(h,tx,i,&r,1)==1{Ok(())}else{Err(())}).is_ok(){return Some(r)}
    }}None
}
fn refund_bag(h:&mut dyn ServerHost,e:EntityRef,r:&ItemResource){
    let b=super::inventory_viewer::bag(e);if h.transaction(|h,tx|if b.insert_any(h,tx,r,1)==1{Ok(())}else{Err(())}).is_err(){if let Some(item)=r.to_stack(1){let _=e.spawn_at_location(h,item,0.1);}}
}
fn read(h:&mut dyn ServerHost,e:EntityRef)->Option<(Vec<String>,Quiver)>{
    let parsed=parse_tags(h,e);match bag_mode(h,e){Ok(true)=>{let (tags,mut q)=parsed.or_else(||Some((e.tags(h)?,Quiver::default())))?;let (a,b)=bag_count(h,e);q.ammo=a;q.enchanted=b;Some((tags,q))},Ok(false)=>parsed,Err(_)=>None}
}
fn save(h:&mut dyn ServerHost,e:EntityRef,tags:&[String],mut q:Quiver)->bool{
    match bag_mode(h,e){Ok(true)=>{q.ammo=0;q.enchanted=0},Err(_)=>return false,_=>{}}
    let tag=q.tag();
    if !tags.iter().any(|t|t==&tag)&&!e.add_tag(h,&tag){return false;}
    for t in tags.iter().filter(|s|Quiver::parse(s).is_some()&&**s!=tag){let _=e.remove_tag(h,t);}
    true
}
fn hand_slot(h:Hand)->EquipmentSlot{if h==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand}}
fn bow_hand(h:&dyn Host,e:EntityRef)->Option<Hand>{
    let l=h.living(e)?;
    [Hand::Main,Hand::Off].into_iter().find(|&hand|l.equipment(h,hand_slot(hand)).is_some_and(|s|s.item().id(h)==BOW))
}
fn ranged_weapon(h:&dyn Host,k:&str)->Option<ItemStack>{
    let mut bow=super::make_stack(h,BOW)?;
    let enchantments:&[(&str,i32)]=match k{
        "annoying_villagers_nclr:villager_scout_captain"=>&[("minecraft:power",1),("minecraft:punch",1)],
        "annoying_villagers_nclr:red_villager_knight"=>&[("minecraft:flame",2)],
        "annoying_villagers_nclr:blue_villager_knight"=>&[("minecraft:power",2)],
        super::bedrock_extras::ARCHER=>&[("minecraft:power",2)],
        super::bedrock_extras::BLUE_KNIGHT=>&[("minecraft:power",3),("minecraft:punch",1)],
        "annoying_villagers_nclr:green_villager_knight"=>&[("minecraft:power",1),("minecraft:flame",1)],
        "annoying_villagers_nclr:purple_villager_knight"=>&[("minecraft:punch",2)],
        "annoying_villagers_nclr:angry_steve"=>&[("minecraft:power",2),("minecraft:punch",2),("minecraft:flame",2)],
        _=>&[],
    };
    if !enchantments.is_empty(){
        let ench=Tag::compound(enchantments.iter().map(|&(id,lvl)|(id,Tag::Int(lvl))));
        bow.apply_components(&Compound::from([("minecraft:enchantments".into(),ench)])).ok()?;
    }
    Some(bow)
}
fn initial_ammo(k:&str)->u8{
    if super::bedrock_extras::scout(k){return 12}
    match k{"annoying_villagers_nclr:player_low"=>8,"annoying_villagers_nclr:player_mid"|"annoying_villagers_nclr:villager_scout"=>12,_=>16}
}
pub fn seed(h:&mut dyn ServerHost,e:EntityRef,k:&str){
    if !supports(k)||!super::villager_society::has_bow(h,e){return;}
    let (Some(l),Some(tags))=(h.living(e),e.tags(h))else{return;};
    if tags.iter().any(|s|s.starts_with(TAG)){return;}
    if bow_hand(h,e).is_some(){let _=save(h,e,&tags,Quiver{ammo:initial_ammo(k),..Quiver::default()});return;}
    let Some(bow)=ranged_weapon(h,k)else{return;};
    let q=Quiver{ammo:initial_ammo(k),..Quiver::default()};
    if l.equipment(h,EquipmentSlot::OffHand).is_some()||super::villager_society::scout(k){if super::npc_bow::seed(h,e,bow)&&!save(h,e,&tags,q){super::npc_bow::undo_seed(h,e);}return;}
    if save(h,e,&tags,q)&&l.set_equipment(h,EquipmentSlot::OffHand,Some(bow)).ok()!=Some(true){let _=e.remove_tag(h,&q.tag());}
}
pub fn remaining(h:&mut dyn ServerHost,e:EntityRef)->u8{read(h,e).map(|(_,q)|q.total()).unwrap_or(0)}
pub fn loot_ammo(h:&mut dyn ServerHost,e:EntityRef,k:&str)->Vec<ItemStack>{
    if !supports(k)||bag_mode(h,e)!=Ok(false){return Vec::new();}let Some((_,q))=read(h,e)else{return Vec::new();};
    [(ARROW,q.ammo),(super::enchanted_arrows::ITEM,q.enchanted)].into_iter().filter_map(|(id,n)|{if n==0{return None;}let mut s=super::make_stack(h,id)?;s.set_count(u32::from(n)).ok()?;Some(s)}).collect()
}
pub fn observe(h:&mut dyn ServerHost,e:EntityRef,k:&str,near:&[(EntityRef,[f64;3],String)],tick:u64){
    if tick%20!=0||!supports(k)||!super::villager_society::has_bow(h,e)||h.mob(e).is_none_or(|m|m.no_ai(h)==Some(true)){return;}
    if bow_hand(h,e).is_none()&&!super::npc_bow::has(h,e)&&!(super::inventory_viewer::supports(k)&&super::npc_bow::reserve_from_bag(h,e)){return;}
    let Some(at)=e.position(h)else{return;};
    // A real picked-up bow in an old world starts with an empty quiver, not
    // free ammo. Only fresh designated spawn kits start with ammunition.
    let (tags,q)=match read(h,e){
        Some(v)=>v,
        None=>{let Some(tags)=e.tags(h)else{return;};if tags.iter().any(|s|s.starts_with(TAG)){return;}
            (tags,Quiver::default())}
    };
    if q.total()>=MAX_AMMO{return;}
    for (item,pos,kind) in near{
        if kind!="minecraft:item"||super::dist2(at,*pos)>4.0{continue;}
        let Some(drop)=h.item_entity(*item)else{continue;};
        if drop.target(h).is_some()||!drop.pickup_delay(h).is_some_and(|x|x<=0){continue;}
        let Some(stack)=drop.stack(h).filter(|s|matches!(s.item().id(h).as_str(),ARROW|super::enchanted_arrows::ITEM)&&s.components().is_none())else{continue;};
        let count=stack.count().min(u32::from(MAX_AMMO-q.total()));if count==0{continue;}
        if bag_mode(h,e)==Ok(true){
            let b=super::inventory_viewer::bag(e);let r=ItemResource::of(&stack);let source=ItemPlace::ItemEntity{id:item.id()};
            if h.transaction(|h,tx|{if source.extract(h,tx,&r,count)!=count||b.insert_any(h,tx,&r,count)!=count{Err(())}else{Ok(())}}).is_ok(){if let Some(level)=e.level(h){let _=level.play_sound(h,"minecraft:entity.item.pickup",at,SoundSource::Players,0.3,1.);}}break
        }
        let next=q.transfer(stack.item().id(h)==super::enchanted_arrows::ITEM,count as i16);
        if !save(h,e,&tags,next){return;}
        let accepted=if stack.count()==count{item.discard(h)}else{
            let mut left=stack.clone();left.set_count(stack.count()-count).is_ok()&&drop.set_stack(h,left).ok()==Some(true)
        };
        if !accepted{
            let rollback=next.rollback(q);
            if let Some(tags)=e.tags(h){let _=save(h,e,&tags,rollback);}
        }else if let Some(level)=e.level(h){let _=level.play_sound(h,"minecraft:entity.item.pickup",at,SoundSource::Players,0.3,1.);}
        break;
    }
}
#[derive(Clone,Copy,Eq,PartialEq)]
struct Link{id:u32,uuid:u128}
fn link(h:&dyn Host,e:EntityRef)->Option<Link>{Some(Link{id:e.id(),uuid:e.known_uuid(h)?})}
fn resolve(h:&dyn ServerHost,l:Link)->Option<EntityRef>{h.entity(l.id).filter(|e|e.known_uuid(h)==Some(l.uuid))}
#[derive(Clone,Copy)]
struct Attack{owner:Link,target:Link,hand:Hand,drawn:Option<i64>,lost:Option<i64>,next:i64,shots:u8}
#[derive(Default)]
struct State{attacks:HashMap<u128,Attack>,tick:u64,flight_until:u64,recovery:VecDeque<u32>}
#[derive(Default)]
pub struct RangedNpc{state:Mutex<State>}
fn eligible(h:&dyn ServerHost,e:EntityRef,t:EntityRef)->bool{
    if e.is_alive(h)!=Some(true)||super::bedrock_extras::captive(h,e)||e.level(h)!=t.level(h)||!super::skills::safe_target(h,t)||super::friends(h,e,t)
        ||e.fire_ticks(h).unwrap_or(0)>0||e.is_in_lava(h)==Some(true)||e.is_passenger(h)==Some(true)&&super::villager_society::mount(h,e).is_none(){return false;}
    let Some(l)=h.living(e)else{return false;};
    if l.health(h).zip(l.max_health(h)).is_some_and(|(a,b)|super::combat_rules::hungry(a,b)){return false;}
    h.mob(e).is_some_and(|m|m.no_ai(h)!=Some(true))&&e.position(h).zip(t.position(h)).is_some_and(|(a,b)|{let d=super::dist2(a,b);d>MELEE2&&d<=400.})
}
fn aim(h:&dyn Host,t:EntityRef)->Option<[f64;3]>{
    let p=t.position(h)?;let height=t.dimensions(h).map(|d|d[1]).unwrap_or(1.8);
    Some([p[0],p[1]+height/3.,p[2]])
}
fn segment_dist2(p:[f64;3],a:[f64;3],b:[f64;3])->f64{
    let v=std::array::from_fn::<_,3,_>(|i|b[i]-a[i]);
    let q=std::array::from_fn::<_,3,_>(|i|p[i]-a[i]);
    let n=v.iter().map(|x|x*x).sum::<f64>();
    if n<1e-8{return super::dist2(p,a);}
    let f=(v.iter().zip(q).map(|(x,y)|x*y).sum::<f64>()/n).clamp(0.,1.);
    super::dist2(p,std::array::from_fn(|i|a[i]+f*v[i]))
}
fn clear(h:&dyn ServerHost,e:EntityRef,t:EntityRef,a:[f64;3],b:[f64;3],level:LevelRef)->bool{
    if !level.clip(h,a,b,ClipBlock::Collider,ClipFluid::None).is_some_and(|hit|hit.miss){return false;}
    let min=std::array::from_fn(|i|a[i].min(b[i])-0.7);
    let max=std::array::from_fn(|i|a[i].max(b[i])+0.7);
    let Some(es)=level.entities_in(h,min,max)else{return false;};
    if es.len()>128{return false;}
    for other in es{
        if other.id()==e.id()||other.id()==t.id()||h.living(other).is_none()||other.is_alive(h)!=Some(true){continue;}
        let Some(p)=aim(h,other)else{continue;};
        let width=other.dimensions(h).map(|d|d[0]).unwrap_or(0.6);
        if segment_dist2(p,a,b) <= (width/2.+0.35).powi(2)&&(super::friends(h,e,other)||!super::skills::safe_target(h,other)){return false;}
    }
    true
}
fn trajectory(from:[f64;3],to:[f64;3],noise:[f64;3])->Option<[f64;3]>{
    let x=to[0]-from[0];let z=to[2]-from[2];let y=to[1]-from[1]+x.hypot(z)*0.2;
    let n=x.hypot(z).hypot(y);if !n.is_finite()||n<1e-6{return None;}
    Some(std::array::from_fn(|i|1.6*([x,y,z][i]/n+noise[i])))
}
fn fire(h:&mut dyn ServerHost,e:EntityRef,t:EntityRef,hand:Hand,enchanted:bool)->bool{
    let (Some(level),Some(a),Some(b),Some(l))=(e.level(h),e.eye_position(h),aim(h,t),h.living(e))else{return false;};
    let Some(bow)=l.equipment(h,hand_slot(hand)).filter(|s|s.item().id(h)==BOW)else{return false;};
    if !eligible(h,e,t)||!clear(h,e,t,a,b,level){return false;}
    let kind=super::kind_of(h,e).unwrap_or_default();
    let spread=match level.difficulty(h){Some("hard"|"minecraft:hard")=>2.,Some("normal"|"minecraft:normal")=>6.,_=>10.}*if kind==super::bedrock_extras::ARCHER{0.65}else{1.0};
    let noise=level.with_random(h,|r|std::array::from_fn(|_|f64::from(r.next_float()-r.next_float())*0.0172275*spread)).unwrap_or([0.;3]);
    let Some(velocity)=trajectory(a,b,noise)else{return false;};
    let power=bow.enchantments().iter().find(|(id,_)|id=="minecraft:power").map(|(_,n)|*n).unwrap_or(0);
    let damage=2.+super::guard_balance::ranged_bonus(&kind)+if power>0{0.5*f64::from(power)+0.5}else{0.};
    let mut nbt=Compound::new();
    nbt.insert("Motion".into(),Tag::List(velocity.into_iter().map(|v|Tag::Double(v.to_bits())).collect()));
    nbt.insert("pickup".into(),Tag::Byte(0));nbt.insert("damage".into(),Tag::Double(damage.to_bits()));
    let Some(owner)=e.known_uuid(h)else{return false;};
    let uuid=[(owner>>96) as i32,(owner>>64) as i32,(owner>>32) as i32,owner as i32];
    nbt.insert("Owner".into(),Tag::IntArray(uuid.to_vec()));
    if enchanted{let Some(item)=super::make_stack(h,super::enchanted_arrows::ITEM).and_then(|s|s.to_nbt(h))else{return false;};nbt.insert("item".into(),Tag::Compound(item));}
    let Some(dim)=level.dimension().id(h)else{return false;};
    // The SDK spawn_projectile_from_rotation only accepts thrown items, not
    // arrows. This uses the real vanilla arrow summon/NBT and owner API.
    let Some(id)=h.summon(&dim,ARROW,[a[0],a[1]-0.1,a[2]],nbt)else{return false;};
    // A transaction may defer entity insertion. If the spawn was accepted,
    // its NBT already carries the owner/damage/motion; spend the ammo rather
    // than granting a duplicate.
    let Some(arrow)=h.entity(id)else{return true;};
    let configured=h.projectile(arrow).is_some_and(|p|p.set_owner(h,Some(e))&&p.set_pickup(h,ArrowPickup::Disallowed)&&p.set_base_damage(h,damage));
    if !configured||!arrow.set_velocity(h,velocity){return !arrow.discard(h);}
    if bow.enchantments().iter().any(|(id,n)|id=="minecraft:flame"&&*n>0){let _=arrow.set_remaining_fire_ticks(h,100);}
    let _=level.play_sound(h,"minecraft:entity.arrow.shoot",a,SoundSource::Hostile,1.,1.);
    true
}
impl RangedNpc{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=State::default();}}
    pub fn join(&self,event:&EntityJoinLevelEvent<'_>){
        if event.loaded_from_disk&&supports(event.kind){if let Ok(mut s)=self.state.lock(){if s.recovery.len()<128{s.recovery.push_back(event.entity);}}}
        if event.loaded_from_disk&&event.kind==ARROW{
            if let Ok(mut s)=self.state.lock(){s.flight_until=s.tick.saturating_add(400);}
        }
    }
    pub fn engage(&self,h:&mut dyn ServerHost,e:EntityRef,k:&str,t:EntityRef)->bool{
        if !supports(k)||!super::villager_society::has_bow(h,e)||!eligible(h,e,t){return false;}
        let _=e.uuid(h);let _=t.uuid(h);
        let (Some(owner),Some(target),Some(now),Some((_,q)))=(link(h,e),link(h,t),e.level(h).and_then(|l|l.game_time(h)),read(h,e))else{return false;};
        if q.choose(prefer_enchanted(h,t)).is_none()||now<q.cooldown||!self.state.lock().is_ok_and(|s|s.attacks.contains_key(&owner.uuid)||s.attacks.len()<LIMIT){return false;}
        let hand=if let Some(hand)=bow_hand(h,e){hand}else if (super::npc_bow::has(h,e)||super::inventory_viewer::supports(k)&&super::npc_bow::reserve_from_bag(h,e))&&super::npc_bow::equip(h,e){Hand::Main}else{return false;};
        let previous=self.state.lock().ok().and_then(|s|s.attacks.get(&owner.uuid).copied());
        if previous.is_some_and(|a|a.target!=target||a.hand!=hand){
            if let Some(l)=h.living(e){if l.used_item_hand(h)==Some(previous.unwrap().hand){let _=l.release_using_item(h);}}
            super::poses::send(h,e,super::poses::CLEAR);
        }
        let admitted=self.state.lock().is_ok_and(|mut s|{
            if !s.attacks.contains_key(&owner.uuid)&&s.attacks.len()>=LIMIT{return false;}
            let entry=s.attacks.entry(owner.uuid).or_insert(Attack{owner,target,hand,drawn:None,lost:None,next:now,shots:0});
            if entry.target!=target||entry.hand!=hand{*entry=Attack{owner,target,hand,drawn:None,lost:None,next:now,shots:0};}
            entry.owner=owner;true
        });if !admitted{let _=super::npc_bow::restore(h,e);}admitted
    }
    fn stop(&self,h:&mut dyn ServerHost,e:EntityRef,a:Attack,now:i64){
        if let Some(l)=h.living(e){if l.used_item_hand(h)==Some(a.hand)&&bow_hand(h,e)==Some(a.hand){let _=l.release_using_item(h);}}
        if a.drawn.is_some(){super::poses::send(h,e,super::poses::CLEAR);}
        if let Some((tags,q))=read(h,e){
            let until=now.saturating_add(100+((a.owner.uuid as u64^now as u64)%200) as i64);
            let _=save(h,e,&tags,q.edited(q.ammo,until));
        }
        let restored=super::npc_bow::restore(h,e);
        if let Ok(mut s)=self.state.lock(){s.attacks.remove(&a.owner.uuid);if !restored&&s.recovery.len()<128&&!s.recovery.contains(&e.id()){s.recovery.push_back(e.id());}}
    }
    pub fn pause(&self,h:&mut dyn ServerHost,e:EntityRef)->bool{
        let action=e.known_uuid(h).and_then(|u|self.state.lock().ok().and_then(|s|s.attacks.get(&u).copied()));
        if let Some(a)=action{let now=e.level(h).and_then(|l|l.game_time(h)).unwrap_or(0);self.stop(h,e,a,now);}
        super::npc_bow::restore(h,e)
    }
    pub fn hears(&self)->bool{self.state.lock().is_ok_and(|s|s.flight_until>s.tick)}
    pub fn impact(&self,h:&mut dyn ServerHost,event:&ProjectileImpactEvent<'_>)->Flow{
        if event.kind!=ARROW{return Flow::Continue;}
        let (Some(o),Some(t))=(h.entity(event.owner),event.entity.and_then(|id|h.entity(id)))else{return Flow::Continue;};
        if super::kind_of(h,o).is_some_and(|k|supports(&k))&&(!super::skills::safe_target(h,t)||super::friends(h,o,t)){Flow::Cancel}else{Flow::Continue}
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
        if tick%2!=0{return;}
        let (active,recovery)=self.state.lock().map(|mut s|{s.tick=tick;let n=if tick%20==0{s.recovery.len().min(8)}else{0};(s.attacks.values().copied().collect::<Vec<_>>(),s.recovery.drain(..n).collect::<Vec<_>>())}).unwrap_or_default();
        for id in recovery{if let Some(e)=h.entity(id).filter(|e|super::kind_of(h,*e).is_some_and(|k|supports(&k))){if !super::npc_bow::restore(h,e){if let Ok(mut s)=self.state.lock(){if s.recovery.len()<128&&!s.recovery.contains(&id){s.recovery.push_back(id);}}}}}
        let mut budget=3;
        for mut a in active{
            let Some(e)=resolve(h,a.owner)else{if let Ok(mut s)=self.state.lock(){s.attacks.remove(&a.owner.uuid);}continue;};
            let (Some(level),Some(l))=(e.level(h),h.living(e))else{continue;};
            let Some(now)=level.game_time(h)else{continue;};
            let Some(t)=resolve(h,a.target).filter(|&t|eligible(h,e,t))else{self.stop(h,e,a,now);continue;};
            if bow_hand(h,e)!=Some(a.hand){self.stop(h,e,a,now);continue;}
            let (Some(from),Some(to),Some(p))=(e.eye_position(h),aim(h,t),t.position(h))else{self.stop(h,e,a,now);continue;};
            let d=e.position(h).map(|pos|super::dist2(pos,p)).unwrap_or(f64::INFINITY);
            let visible=d<=RANGE2&&clear(h,e,t,from,to,level);
            let Some(m)=h.mob(e)else{self.stop(h,e,a,now);continue;};
            let _=m.look_at(h,to);
            if !visible{
                if tick%10==0{let _=m.move_to(h,p,1.15);}
                if a.lost.is_none(){a.lost=Some(now);}
                if a.lost.is_some_and(|since|now.saturating_sub(since)>=60){self.stop(h,e,a,now);continue;}
            }else{
                a.lost=None;let _=m.stop(h);let _=m.set_target(h,None);
                if let Some(since)=a.drawn{
                    if l.used_item_hand(h)!=Some(a.hand){self.stop(h,e,a,now);continue;}
                    if now.saturating_sub(since)>=DRAW&&budget>0{
                        let Some((tags,q))=read(h,e)else{self.stop(h,e,a,now);continue;};
                        let Some(special)=q.choose(prefer_enchanted(h,t))else{self.stop(h,e,a,now);continue;};
                        let next=q.transfer(special,-1);
                        let from_bag=bag_mode(h,e)==Ok(true);
                        let consumed=if from_bag{let Some(item)=take_bag_arrow(h,e,special)else{self.stop(h,e,a,now);continue;};Some(item)}else{if !save(h,e,&tags,next){self.stop(h,e,a,now);continue;}None};
                        let _=l.release_using_item(h);super::poses::send(h,e,super::poses::CLEAR);
                        budget-=1;
                        if fire(h,e,t,a.hand,special){
                            super::poses::send(h,e,if a.hand==Hand::Main{super::poses::BOW_RELEASE_MAIN}else{super::poses::BOW_RELEASE_OFF});
                            let _=l.hurt_and_break(h,hand_slot(a.hand),1);
                            if let Ok(mut s)=self.state.lock(){s.flight_until=tick.saturating_add(400);}
                            a.shots=a.shots.saturating_add(1);
                        }else if let Some(item)=consumed.as_ref(){refund_bag(h,e,item);}else if let Some(tags)=e.tags(h){let _=save(h,e,&tags,next.rollback(q));}
                        a.drawn=None;a.next=now.saturating_add(REST);
                        let swap=a.shots>=2&&level.with_random(h,|r|r.next_float()<0.35).unwrap_or(false);
                        if swap||remaining(h,e)==0{self.stop(h,e,a,now);continue;}
                    }
                }else if now>=a.next{
                    // A shield or healing use is not our bow; do not interrupt it.
                    if l.used_item_hand(h).is_some()||!l.start_using_item(h,a.hand){self.stop(h,e,a,now);continue;}
                    a.drawn=Some(now);
                    super::poses::send(h,e,if a.hand==Hand::Main{super::poses::BOW_MAIN}else{super::poses::BOW_OFF});
                }
            }
            // A temporarily obscured shot may remain drawn for sixty ticks.
            // Keep the pose alive with a bounded refresh, not extra arrows.
            if a.drawn.is_some()&&a.lost.is_some()&&tick%20==0{
                super::poses::send(h,e,if a.hand==Hand::Main{super::poses::BOW_MAIN}else{super::poses::BOW_OFF});
            }
            if let Ok(mut s)=self.state.lock(){if s.attacks.get(&a.owner.uuid).is_some_and(|old|old.owner==a.owner&&old.target==a.target){s.attacks.insert(a.owner.uuid,a);}}
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn finite_quiver_roundtrip_and_rejects_corruption(){
        let q=Quiver{rev:1,ammo:12,cooldown:123,enchanted:3};assert_eq!(Quiver::parse(&q.tag()),Some(q));
        assert_eq!(q.edited(11,123).ammo,11);assert_eq!(Quiver::parse("av_npc_quiver_v1_1_12_123").unwrap().enchanted,0);assert_eq!(q.choose(true),Some(true));assert_eq!(q.choose(false),Some(false));assert_eq!(q.transfer(true,-1).enchanted,2);assert_eq!(q.transfer(true,-1).rollback(q).enchanted,3);assert!(Quiver::parse("av_npc_quiver_v1_1_12_123_13").is_none());assert!(Quiver::parse("av_npc_quiver_v1_1_25_0").is_none());assert!(Quiver::parse("av_npc_quiver_v1_1_2_-1").is_none());
    }
    #[test]fn ranged_arc_and_ally_path_geometry(){
        let a=[0.,2.,0.];let b=[10.,2.,0.];let v=trajectory(a,b,[0.;3]).unwrap();
        assert!(v[0]>1.5&&v[1]>0.3&&v[2]==0.);assert!(trajectory(a,a,[0.;3]).is_none());
        assert!(segment_dist2([5.,2.,0.2],a,b)<0.05);assert!(segment_dist2([5.,2.,2.],a,b)>3.9);
    }
}

#[test]fn preserved_bag_inventory_combat_budget(){
 assert_eq!(combat_counts(64,64),(1,23));assert_eq!(combat_counts(0,900),(0,24));assert_eq!(combat_counts(9,4),(9,4));
 assert_eq!(mdecode(&mencode(&1).unwrap()).unwrap(),1);assert!(mdecode(&mencode(&0).unwrap()).is_err());
}
