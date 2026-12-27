//! Player Null token: offhand charge, five real spawned weapons and saved
//! cadence. Spawned tools are not inventory transfers; they never drop loot.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
const TOKEN:&str="annoying_villagers_nclr:null_weapon";
const DATA:&str="av_null_player_token_v1";
const MEMBER:&str="av_null_player_weapon_v1_";
const CLAIM:&str="av_null_player_slot_v1_";
const RELEASE:i64=600;
const RECOVERY:i64=1200;
const THRESHOLDS:[i32;5]=[100,60,0,80,40];
const MAX_PLAYERS:usize=8;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
struct Token{owner:u128,charge:i32,release:i64,recovery:i64}
fn uuid(s:&str)->Option<u128>{(s.len()==32).then_some(())?;let v=u128::from_str_radix(s,16).ok()?;(v!=0).then_some(v)}
fn data(stack:&ItemStack)->Compound{match stack.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(d))=>d.clone(),_=>Compound::new()}}
fn from_data(d:&Compound)->Token{let Some(Tag::Compound(t))=d.get(&DATA.into())else{return Token::default();};
    let owner=match t.get(&"owner".into()){Some(Tag::String(s))=>uuid(&s.to_string_lossy()).unwrap_or(0),_=>0};
    let charge=match t.get(&"charge".into()){Some(Tag::Int(v))=>(*v).clamp(0,100),_=>0};
    let n=|k:&str|match t.get(&k.into()){Some(Tag::Long(n))=>*n,_=>0};
    Token{owner,charge,release:n("release"),recovery:n("recovery")}
}
fn token(stack:&ItemStack)->Token{from_data(&data(stack))}
fn encode(mut d:Compound,t:Token)->Compound{
    if t==Token::default(){d.remove(&DATA.into());}else{d.insert(DATA.into(),Tag::compound([("owner",Tag::String(format!("{:032x}",t.owner).as_str().into())),("charge",Tag::Int(t.charge)),("release",Tag::Long(t.release)),("recovery",Tag::Long(t.recovery))]));}d
}
fn write_token(s:&mut ItemStack,t:Token)->bool{
    let d=encode(data(s),t);s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(d))])).is_ok()
}
fn normalize(mut t:Token,owner:u128,now:i64)->Token{
    if t.owner!=owner{return Token{owner,..Token::default()};}
    if t.release>0&&t.release<=now{t.charge=0;t.recovery=t.recovery.max(t.release.saturating_add(RECOVERY));t.release=0;}
    if t.recovery<=now{t.recovery=0;}t
}
fn offhand(h:&dyn ServerHost,p:PlayerRef)->Option<ItemStack>{h.living(p.entity())?.equipment(h,EquipmentSlot::OffHand).filter(|s|s.item().id(h)==TOKEN)}
fn store(h:&mut dyn ServerHost,p:PlayerRef,slot:u32,mut stack:ItemStack,t:Token)->bool{
    write_token(&mut stack,t)&&p.update_inventory_slot(h,slot,stack).is_ok()
}
fn member(h:&dyn Host,e:EntityRef)->Option<u128>{e.tags(h)?.iter().find_map(|s|uuid(s.strip_prefix(MEMBER)?))}
pub(crate) fn is_player_weapon(h:&dyn Host,e:EntityRef)->bool{member(h,e).is_some()}
fn claim(s:&str)->Option<(usize,u128)>{let (r,u)=s.strip_prefix(CLAIM)?.split_once('_')?;let r=r.parse::<usize>().ok()?;(r<5).then_some((r,uuid(u)?))}
fn claims(h:&dyn Host,e:EntityRef)->[Option<u128>;5]{let mut out=[None;5];for (r,id) in e.tags(h).unwrap_or_default().iter().filter_map(|s|claim(s)){out[r]=Some(id);}out}
fn save_claim(h:&mut dyn ServerHost,e:EntityRef,r:usize,id:Option<u128>)->bool{
    let Some(tags)=e.tags(h)else{return false;};let new=id.map(|u|format!("{CLAIM}{r}_{u:032x}"));if let Some(t)=new.as_ref(){if !tags.contains(t)&&!e.add_tag(h,t){return false;}}
    let mut ok=true;for s in tags.iter().filter(|s|claim(s).is_some_and(|(i,_)|i==r)&&new.as_ref()!=Some(*s)){ok&=e.remove_tag(h,s);}ok
}
#[derive(Clone,Copy,Default)]
struct Slot{uuid:Option<u128>,missing:i64,next:i64,windup:i64}
#[derive(Clone,Copy)]
struct State{slots:[Slot;5],target:Option<u128>}
#[derive(Default)]
struct Runtime{players:HashMap<u128,State>,queue:VecDeque<u32>,hits:VecDeque<(u32,u32,u32)>}
#[derive(Default)]
pub struct PlayerNull{state:Mutex<Runtime>}
fn target_ok(h:&dyn ServerHost,owner:EntityRef,target:EntityRef)->bool{
    target.id()!=owner.id()&&owner.level(h)==target.level(h)&&super::skills::safe_target(h,target)&&!super::friends(h,owner,target)
      &&!super::kind_of(h,target).is_some_and(|s|s=="minecraft:player"||super::null_weapons::is_weapon(&s))
      &&owner.position(h).zip(target.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=576.)
}
fn choose_target(h:&dyn ServerHost,e:EntityRef)->Option<EntityRef>{
    let (l,from,dir)=(e.level(h)?,e.eye_position(h)?,e.view_vector(h)?);let to=std::array::from_fn(|i|from[i]+dir[i]*24.);
    let hit=l.clip(h,from,to,ClipBlock::Collider,ClipFluid::None)?;
    if let Some(t)=l.ray_trace_entities(h,from,hit.location,0.2,Some(e)).and_then(|hits|hits.into_iter().filter(|t|target_ok(h,e,t.entity)).min_by(|a,b|a.distance.total_cmp(&b.distance)).map(|h|h.entity)){return Some(t);}
    let living=h.living(e)?;
    if let Some(t)=[living.last_hurt_mob(h).map(|x|x.0),living.last_attacker(h)].into_iter().flatten().find(|&t|target_ok(h,e,t)){return Some(t);}
    // Without a command target, only acquire an actual hostile mob (not
    // neutral animals or players). A manually aimed creature is allowed.
    l.entities_in(h,from.map(|v|v-24.),from.map(|v|v+24.))?.into_iter().take(80)
      .filter(|&t|target_ok(h,e,t)&&super::kind_of(h,t).is_some_and(|k|super::skills::is_boss(&k)||h.entity_type_is_enemy(&k)))
      .filter_map(|t|t.position(h).map(|p|(t,super::dist2(from,p))))
      .min_by(|a,b|a.1.total_cmp(&b.1)).map(|(t,_)|t)
}
fn owned(h:&dyn ServerHost,id:u128,owner:u128,r:usize)->Option<EntityRef>{h.entity_by_uuid(EntityUuid(id)).filter(|e|e.is_alive(h)==Some(true)&&member(h,*e)==Some(owner)&&super::kind_of(h,*e).as_deref()==Some(super::null_weapons::KINDS[r]))}
fn spawn(h:&mut dyn ServerHost,e:EntityRef,owner:u128,r:usize,now:i64)->Option<u128>{
    let l=e.level(h)?;let at=e.position(h)?;let q=[super::null_weapons::orbit(at,r,now,owner),[at[0],at[1]+1.5,at[2]]].into_iter().find(|p|super::null_weapons::safe_flight(h,l,*p))?;
    let w=l.spawn_mob(h,super::null_weapons::KINDS[r],q,SpawnReason::MobSummoned)?;
    let Some(u)=w.uuid(h)else{let _=w.discard(h);return None;};
    if !w.add_tag(h,&format!("{MEMBER}{owner:032x}"))||!super::null_weapons::configure(h,w,r,false)||!save_claim(h,e,r,Some(u)){let _=w.discard(h);return None;}
    super::poses::send(h,w,super::poses::NULL_SPIN);Some(u)
}
impl PlayerNull{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=Runtime::default();}}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if super::null_weapons::is_weapon(e.kind){if let Ok(mut s)=self.state.lock(){if s.queue.len()<256{s.queue.push_back(e.entity);}}}}
    pub fn hit(&self,e:&LivingDamagePostEvent<'_>){if e.source.damage_type=="minecraft:player_attack"&&e.source.causing>0&&e.source.direct>0&&e.entity>0&&e.container.health_damage()>0.{if let Ok(mut s)=self.state.lock(){if s.hits.len()<64{s.hits.push_back((e.source.causing as u32,e.source.direct as u32,e.entity as u32));}}}}
    pub fn click(&self,side:&mut HostSide,e:&mut RightClickItemEvent<'_>)->Option<Flow>{
        let HostSide::Server(h)=side else{return None;};let h=&mut **h;
        if e.click.hand!=Hand::Off||e.click.stack.item().id(h)!=TOKEN{return None;}
        let p=h.players().server_players().into_iter().find(|p|p.uuid()==e.click.player)?;let actor=p.entity();
        if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative)){return None;}
        let stack=offhand(h,p)?;let now=actor.level(h)?.game_time(h)?;let mut t=normalize(token(&stack),p.uuid(),now);
        if t.charge<20||t.release>0||t.recovery>now||p.has_item_cooldown(h,TOKEN)==Some(true){return None;}
        if !(0..5).any(|r|claims(h,actor)[r].and_then(|u|owned(h,u,p.uuid(),r)).is_some()){return None;}
        let target=choose_target(h,actor).and_then(|t|t.known_uuid(h));
        t.release=now.saturating_add(RELEASE);t.recovery=0;
        let mut updated=stack.clone();if !write_token(&mut updated,t){return None;}
        if p.update_inventory_slot(h,40,updated).is_err(){return None;}
        // Standard held-item durability path honours unbreaking and creative.
        if let Some(l)=h.living(actor){let _=l.hurt_and_break(h,EquipmentSlot::OffHand,1);let _=l.swing(h,Hand::Off,true);}
        if let Ok(mut s)=self.state.lock(){if let Some(state)=s.players.get_mut(&p.uuid()){state.target=target;}}
        let _=p.set_item_cooldown(h,TOKEN,RELEASE as i32);*e.cancellation_result=InteractionResult::SuccessServer;Some(Flow::Cancel)
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
        let (join,hits)=self.state.lock().map(|mut s|{let n=s.queue.len().min(8);let m=s.hits.len().min(24);(s.queue.drain(..n).collect::<Vec<_>>(),s.hits.drain(..m).collect::<Vec<_>>())}).unwrap_or_default();
        for id in join{let Some(w)=h.entity(id)else{continue;};let Some(owner)=member(h,w)else{continue;};
            let Some(actor)=h.entity_by_uuid(EntityUuid(owner))else{let _=w.set_velocity(h,[0.;3]);continue;};
            if super::kind_of(h,actor).as_deref()!=Some("minecraft:player")||w.known_uuid(h).is_none()||!claims(h,actor).contains(&w.known_uuid(h)){let _=w.discard(h);}else if let Some(r)=super::kind_of(h,w).and_then(|k|super::null_weapons::KINDS.iter().position(|&n|n==k)){let _=super::null_weapons::configure(h,w,r,false);}
        }
        let players=h.players().server_players();
        for (attacker,direct,victim) in hits{
            let Some(p)=players.iter().find(|p|p.entity().id()==attacker).copied()else{continue;};let e=p.entity();let Some(stack)=offhand(h,p)else{continue;};let Some(now)=e.level(h).and_then(|l|l.game_time(h))else{continue;};let mut t=normalize(token(&stack),p.uuid(),now);
            let own_hit=direct!=attacker&&h.entity(direct).is_some_and(|w|member(h,w)==Some(p.uuid()));
            if !own_hit&&direct!=attacker{continue;}
            if own_hit||t.release==0&&t.recovery<=now&&p.has_item_cooldown(h,TOKEN)!=Some(true){t.charge=(t.charge+1).min(100);let _=store(h,p,40,stack,t);}
            if let Some(target)=h.entity(victim).filter(|&v|target_ok(h,e,v)).and_then(|v|v.known_uuid(h)){if let Ok(mut s)=self.state.lock(){if let Some(state)=s.players.get_mut(&p.uuid()){if state.target.is_none(){state.target=Some(target);}}}}
        }
        if tick%2!=0{return;}
        let mut states=self.state.lock().map(|mut s|std::mem::take(&mut s.players)).unwrap_or_default();
        let mut keep=HashMap::new();let mut creates=0;let mut strikes=0;
        for p in players.into_iter().take(32){let e=p.entity();let owner=p.uuid();let Some(level)=e.level(h)else{continue;};let Some(now)=level.game_time(h)else{continue;};let Some(at)=e.position(h)else{continue;};
            let stack=offhand(h,p);let active=e.is_alive(h)==Some(true)&&!matches!(p.game_mode(h),Some(GameMode::Spectator)|None)&&stack.is_some();
            let saved=claims(h,e);
            if tick%20==0{if let Some(inv)=p.inventory_slots(h){for (slot,s) in inv{if slot==40||s.item().id(h)!=TOKEN{continue;}let old=token(&s);if old!=Token::default(){let recovery=old.recovery.max(if old.release>0{old.release.saturating_add(RECOVERY)}else{0});let reset=if recovery>now&&old.owner==owner{Token{owner,charge:0,release:0,recovery}}else{Token::default()};if reset!=old{let _=store(h,p,slot,s,reset);}}}}}
            if !active||keep.len()>=MAX_PLAYERS{for (r,u) in saved.into_iter().enumerate(){if let Some(u)=u{if let Some(w)=owned(h,u,owner,r){let _=w.discard(h);}let _=save_claim(h,e,r,None);}}continue;}
            let stack=stack.unwrap();let old=token(&stack);let t=normalize(old,owner,now);
            if old!=t&&!store(h,p,40,stack,t){continue;}
            let remaining=if t.release>now{t.release-now}else{t.recovery-now};
            if remaining>0&&p.has_item_cooldown(h,TOKEN)!=Some(true){let _=p.set_item_cooldown(h,TOKEN,remaining.min(1800) as i32);}
            let mut state=states.remove(&owner).unwrap_or(State{slots:saved.map(|u|Slot{uuid:u,missing:now+100,..Slot::default()}),target:None});
            let release=t.release>now;
            let target=if release{state.target.and_then(|u|h.entity_by_uuid(EntityUuid(u))).filter(|&target|target_ok(h,e,target)).or_else(||choose_target(h,e))}else{None};state.target=target.and_then(|v|v.known_uuid(h));
            for r in 0..5{let slot=&mut state.slots[r];slot.uuid=saved[r];
                if t.charge<THRESHOLDS[r]{if let Some(u)=slot.uuid{if let Some(w)=owned(h,u,owner,r){let _=w.discard(h);}if save_claim(h,e,r,None){*slot=Slot::default();}}continue;}
                let mut w=slot.uuid.and_then(|u|owned(h,u,owner,r));
                if w.is_none()&&creates<2&&(slot.uuid.is_none()||now>=slot.missing){if let Some(u)=spawn(h,e,owner,r,now){*slot=Slot{uuid:Some(u),missing:now+100,..Slot::default()};w=owned(h,u,owner,r);creates+=1;}}
                let Some(w)=w else{continue;};slot.missing=now+100;
                if w.level(h)!=Some(level){let _=w.discard(h);if save_claim(h,e,r,None){*slot=Slot::default();}continue;}
                let desired=target.and_then(|t|t.eye_position(h).map(|p|[p[0],p[1]-0.6,p[2]])).unwrap_or_else(||super::null_weapons::orbit(at,r,now,owner));
                super::null_weapons::move_tool(h,w,level,desired,target.is_some());
                if w.fire_ticks(h).unwrap_or(0)>0{let _=w.set_remaining_fire_ticks(h,0);}
                if let Some(target)=target{let range=w.eye_position(h).zip(target.eye_position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=12.25);
                    if slot.windup>0&&now>=slot.windup&&strikes<3{if range{let _=super::null_weapons::strike(h,e,w,target,r);}slot.windup=0;slot.next=now+20;strikes+=1;}
                    else if slot.windup==0&&slot.next<=now&&range{slot.windup=now+8;super::poses::send(h,w,super::poses::NULL_STRIKE);}
                }else{slot.windup=0;if slot.next<=now{super::poses::send(h,w,super::poses::NULL_SPIN);slot.next=now+180+(owner as i64&127);}}
            }
            if tick%40==0&&matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){let detail=if remaining>0{format!("Null · {}s",(remaining+19)/20)}else{format!("Null · 蓄力 {}/100",t.charge)};let _=p.action_bar(h,Text::literal(detail));}
            keep.insert(owner,state);
        }
        // Offline players' loaded weapons are removed; saved UUID claims allow
        // a reconciliation grace on later login, then recreate only one each.
        for (owner,state) in states{for (r,slot) in state.slots.into_iter().enumerate(){if let Some(w)=slot.uuid.and_then(|u|owned(h,u,owner,r)){let _=w.discard(h);}}}
        if let Ok(mut s)=self.state.lock(){s.players=keep;}
    }
}
#[cfg(test)]mod tests{use super::*;
#[test]fn thresholds_match_original(){assert_eq!(THRESHOLDS,[100,60,0,80,40]);assert_eq!(THRESHOLDS.iter().filter(|&&n|n<=20).count(),1);assert_eq!(THRESHOLDS.iter().filter(|&&n|n<=100).count(),5);}
#[test]fn release_resets_and_recovery_does_not_extend_on_reload(){let t=Token{owner:1,charge:75,release:600,recovery:0};let n=normalize(t,1,602);assert_eq!((n.charge,n.release,n.recovery),(0,0,1800));assert_eq!(normalize(n,1,900),n);assert_eq!(normalize(n,1,1801).recovery,0);assert_eq!(normalize(t,2,1).charge,0);}
#[test]fn token_payload_preserves_other_custom_fields(){let original=Compound::from([("unrelated".into(),Tag::Int(9))]);let t=Token{owner:17,charge:80,release:17,recovery:900};let d=encode(original.clone(),t);assert_eq!(from_data(&d),t);assert_eq!(encode(d,Token::default()),original);}}
