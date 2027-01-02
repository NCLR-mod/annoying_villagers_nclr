use mod_api::{
    ClientHost, EntityRef, IPayloadContext, IPayloadHandler, LevelRef, PlayerRef, PayloadBytes, PayloadHandleError,
    PayloadId, Registrar, ServerHost,
};
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
};
const ID: &str = "annoying_villagers_nclr:combat_pose";
const ID_V2:&str="annoying_villagers_nclr:combat_pose_v2";
const ID_V3:&str="annoying_villagers_nclr:combat_pose_v3";
pub const CLEAR:u16=0;
pub const BOW_RELEASE_MAIN:u16=6;
pub const BOW_RELEASE_OFF:u16=7;
pub const BOW_MAIN:u16=8;
pub const BOW_OFF:u16=9;
pub const NULL_SPIN:u16=10;
pub const NULL_STRIKE:u16=11;
pub const SAUCE_BBQ:u16=20;
pub const SAUCE_HONEY:u16=21;
pub const SAUCE_SOY:u16=22;
pub const SAUCE_ONION:u16=23;
pub const BLUE_THROW_MAIN:u16=30;
pub const BLUE_THROW_OFF:u16=31;
pub const BLUE_THROW_BOTH:u16=32;
pub const BLUE_BEAM:u16=33;
pub const BLUE_ULT:u16=34;
pub const BLUE_TRANSFORM:u16=35;
pub const BLUE_DEATH:u16=36;
// V3-only distinct source ceremony clips; no existing wire ID changes.
pub const BLUE_CEREMONY_FESTIVAL:u16=262;
pub const BLUE_CEREMONY_TRANSFORM:u16=263;
pub const BLUE_TRANSFORM_END:u16=264;
pub const BLUE_CEREMONY_DEATH:u16=265;
pub const BLUE_DEATH_START:u16=266;
pub const BLUE_DEATH_HOLD:u16=267;
pub fn blue_ceremony(a:u16)->bool{matches!(a,BLUE_CEREMONY_FESTIVAL|BLUE_CEREMONY_TRANSFORM|BLUE_TRANSFORM_END|BLUE_CEREMONY_DEATH|BLUE_DEATH_START|BLUE_DEATH_HOLD)}
pub const KNOCKED:u16=37;
// Original elite-body held pose retains wire 37. Four source "being eaten"
// poses use unused V3-only codes; do not remap an existing animation.
pub const ELITE_EAT1:u16=297;
pub const ELITE_EAT2:u16=298;
pub const ELITE_EAT3:u16=299;
pub const ELITE_EAT4:u16=300;
pub fn elite_body_pose(a:u16)->bool{a==KNOCKED||(ELITE_EAT1..=ELITE_EAT4).contains(&a)}
pub fn elite_bite_pose(count:i64)->Option<u16>{match count{1..=2=>Some(ELITE_EAT1),3..=4=>Some(ELITE_EAT2),5..=6=>Some(ELITE_EAT3),7..=10=>Some(ELITE_EAT4),_=>None}}
pub fn elite_body_visual(action:Option<(u16,i32)>)->(u16,i32){
 // The actual knocked entity always holds the static source pose unless
 // a current, validated timed bite is active. No periodic replay or idle
 // locomotion between bites is needed, even after joining/reloading.
 action.filter(|(a,t)|(ELITE_EAT1..=ELITE_EAT4).contains(a)&&(0..27).contains(t)).unwrap_or((KNOCKED,0))
}
pub const WARDEN_BITE:u16=38;
pub const WARDEN_BURROW:u16=39;
pub const ARMS_ONE:u16=40;
pub const ARMS_TWO:u16=41;
pub const ARMS_THREE:u16=42;
pub const ARMS_RUN:u16=43;
pub const ARMS_AIR:u16=44;
pub const ARMS_GUARD_START:u16=45;
pub const ARMS_GUARD:u16=46;
pub const ARMS_FINISH:u16=47;
pub const STUN_BACK:u16=48;
pub const STUN_LEFT:u16=49;
pub const STUN_RIGHT:u16=50;
pub const STUN_DOWN:u16=51;
pub const NULL_CHARGE:u16=52;
pub const NULL_SUMMON:u16=63; // previously unused action code, source NULL_EXTRA_ULT
pub const NULL_RELEASE:u16=165; // last unused action code, source NULL_EXTRA_ATTACK
pub const STUN_FLINCH:u16=53;
pub const ROD_CAST:u16=54;
pub const REAPER_COMMAND_THUNDER:u16=318;
pub const REAPER_COMMAND_METEOR:u16=319;
pub const REAPER_COMMAND_CRYSTAL:u16=320;
pub fn reaper_command(a:u16)->bool{(REAPER_COMMAND_THUNDER..=REAPER_COMMAND_CRYSTAL).contains(&a)}
// Authored hit/knockdown/landing clips; free wire codes below combo range.
pub const STUN_DOWN_BACK:u16=55;
pub const STUN_DOWN_LEFT:u16=56;
pub const STUN_DOWN_RIGHT:u16=57;
pub const STUN_SUPER:u16=58;
pub const STUN_LANDING:u16=59;
pub const STUN_WAKE_LEFT:u16=60;
pub const STUN_WAKE_RIGHT:u16=61;
pub fn authored_reaction(code:u16)->bool{matches!(code,STUN_BACK|STUN_LEFT|STUN_RIGHT|STUN_DOWN|STUN_DOWN_BACK|STUN_DOWN_LEFT|STUN_DOWN_RIGHT|STUN_SUPER|STUN_LANDING|STUN_WAKE_LEFT|STUN_WAKE_RIGHT)}
pub const EAT: u16 = 3;
pub const PARRY: u16 = 4;
pub const PEARL: u16 = 5;
pub const BLOCK: u16 = 1;
pub const STRIKE: u16 = 2;
// The old five-byte packet remains readable. V2 identifies the actual actor
// and dimension and carries a monotonically ordered action plus its elapsed
// server frame. A correction never restarts the same action at frame zero.
const FRAME_LEN_V2:usize=39;
const FRAME_LEN_V3:usize=40;
const MAX_POSES:usize=128;
const VIEWERS:usize=32;
const SYNC_ACTORS:usize=16;
const SYNC_PACKETS:usize=64;
const SYNC_PER_ACTOR:usize=4;
const CORRECTION_TICKS:i64=10;
const CLIENT_RETENTION:i64=160;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Stamp{uuid:u128,dimension:u64,seq:u64,elapsed:u16}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Packet{id:u32,action:u16,stamp:Option<Stamp>,wire:Wire}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Wire{Legacy,V2,V3}
#[derive(Clone,Copy,Debug)]
struct ClientFrame{stamp:Option<Stamp>,dimension:u64,action:u16,start:i64,received:i64,wire:Wire}
#[derive(Default)]
pub struct Poses(Mutex<HashMap<u32,ClientFrame>>);

fn duration(action:u16)->Option<i64>{
    if let Some(t)=super::rig_warden::duration(action){return Some(i64::from(t))}
    if let Some(spec)=super::rig_combo::by_code(action){return Some(i64::from(spec.duration));}
    Some(match action{
        EAT=>32,BOW_RELEASE_MAIN|BOW_RELEASE_OFF=>2,BOW_MAIN|BOW_OFF=>22,NULL_SPIN=>100,NULL_STRIKE=>14,
        SAUCE_BBQ|SAUCE_HONEY|SAUCE_SOY|SAUCE_ONION=>70,
        BLUE_THROW_MAIN|BLUE_THROW_OFF|BLUE_THROW_BOTH=>16,BLUE_BEAM=>14,BLUE_ULT=>108,
        BLUE_TRANSFORM|BLUE_DEATH=>35,BLUE_CEREMONY_FESTIVAL=>100,BLUE_CEREMONY_TRANSFORM=>1117,BLUE_CEREMONY_DEATH=>660,BLUE_TRANSFORM_END|BLUE_DEATH_START=>20,BLUE_DEATH_HOLD=>200,KNOCKED=>70,ELITE_EAT1|ELITE_EAT2|ELITE_EAT3|ELITE_EAT4=>27,WARDEN_BITE=>24,WARDEN_BURROW=>110,
        ARMS_ONE|ARMS_RUN=>40,ARMS_TWO=>43,ARMS_THREE=>37,ARMS_AIR=>33,
        ARMS_GUARD_START|ARMS_FINISH=>10,ARMS_GUARD=>30,
        STUN_BACK=>21,STUN_LEFT=>19,STUN_RIGHT=>17,STUN_DOWN|STUN_DOWN_LEFT|STUN_DOWN_RIGHT=>78,STUN_DOWN_BACK=>47,STUN_SUPER=>50,STUN_LANDING=>17,STUN_WAKE_LEFT|STUN_WAKE_RIGHT=>12,NULL_CHARGE=>60,NULL_SUMMON=>57,NULL_RELEASE=>20,STUN_FLINCH=>8,
        ROD_CAST|REAPER_COMMAND_THUNDER|REAPER_COMMAND_METEOR|REAPER_COMMAND_CRYSTAL=>10,CLEAR=>0,BLOCK|PARRY=>10,STRIKE|PEARL=>7,_=>return None,
    })
}
fn active(start:i64,now:i64,action:u16)->Option<(u16,i32)>{
    let elapsed=now.checked_sub(start)?;
    (0..duration(action)?).contains(&elapsed).then_some((action,elapsed as i32))
}
fn guard(action:u16)->bool{matches!(action,BLOCK|PARRY)}
fn guard_may_replace(old:u16,old_active:bool,new:u16)->bool{
    !guard(new)||!old_active||guard(old)
}
fn dimension_hash(s:&str)->u64{
    s.bytes().fold(14695981039346656037u64,|h,b|(h^u64::from(b)).wrapping_mul(1099511628211))
}
fn decode(bytes:&[u8])->Option<Packet>{
    let (wire,offset)=match bytes.len(){5=>(Wire::Legacy,5),FRAME_LEN_V2=>(Wire::V2,5),FRAME_LEN_V3=>(Wire::V3,6),_=>return None};
    let id=u32::from_le_bytes(bytes[..4].try_into().ok()?);
    let action=if wire==Wire::V3{u16::from_le_bytes(bytes[4..6].try_into().ok()?)}else{u16::from(bytes[4])};
    let total=duration(action)?;
    if id==0{return None}
    let stamp=if wire!=Wire::Legacy{
        let stamp=Stamp{
            uuid:u128::from_le_bytes(bytes[offset..offset+16].try_into().ok()?),
            dimension:u64::from_le_bytes(bytes[offset+16..offset+24].try_into().ok()?),
            seq:u64::from_le_bytes(bytes[offset+24..offset+32].try_into().ok()?),
            elapsed:u16::from_le_bytes(bytes[offset+32..offset+34].try_into().ok()?),
        };
        if stamp.uuid==0||stamp.seq==0||if action==CLEAR{stamp.elapsed!=0}else{i64::from(stamp.elapsed)>=total}{return None}
        Some(stamp)
    }else{None};
    Some(Packet{id,action,stamp,wire})
}
fn encode(packet:Packet)->Option<Vec<u8>>{
    let len=match packet.wire{Wire::Legacy=>5,Wire::V2=>FRAME_LEN_V2,Wire::V3=>FRAME_LEN_V3};
    if (packet.wire==Wire::Legacy)!=packet.stamp.is_none(){return None}
    let mut b=Vec::with_capacity(len);
    b.extend_from_slice(&packet.id.to_le_bytes());
    if packet.wire==Wire::V3{b.extend_from_slice(&packet.action.to_le_bytes());}
    else{b.push(u8::try_from(packet.action).ok()?);}
    if let Some(s)=packet.stamp{
        b.extend_from_slice(&s.uuid.to_le_bytes());b.extend_from_slice(&s.dimension.to_le_bytes());
        b.extend_from_slice(&s.seq.to_le_bytes());b.extend_from_slice(&s.elapsed.to_le_bytes());
    }
    Some(b)
}
// V1/V2 cannot represent extended actions. Send a clear, never truncate,
// alias, or misrepresent an old action. A later V3 frame may upgrade that
// same-sequence compatibility clear if a transient send error recovers.
fn old_wire(packet:Packet,wire:Wire)->Packet{
    let mut old=Packet{wire,..packet};
    if packet.action>u16::from(u8::MAX){
        old.action=CLEAR;
        old.stamp=old.stamp.map(|s|Stamp{elapsed:0,..s});
    }
    if wire==Wire::Legacy{old.stamp=None;}
    old
}
fn accept_frame(old:Option<ClientFrame>,packet:Packet,now:i64,dim:u64)->Option<ClientFrame>{
    if packet.stamp.is_some_and(|s|s.dimension!=dim){return None}
    let start=now.saturating_sub(i64::from(packet.stamp.map_or(0,|s|s.elapsed)));
    if let Some(previous)=old.filter(|p|p.dimension==dim){
        match (previous.stamp,packet.stamp){
            (Some(a),Some(b))=>{
                if b.seq<a.seq{return None}
                if b.seq==a.seq{
                    if a.uuid!=b.uuid||a.dimension!=b.dimension{return None}
                    if previous.action!=packet.action{
                        let upgrade=previous.wire==Wire::V2&&packet.wire==Wire::V3&&previous.action==CLEAR&&packet.action>u16::from(u8::MAX);
                        if !upgrade{return None}
                    }
                    // A duplicate or a delayed correction cannot rewind the
                    // local animation or resurrect a completed clip.
                    return Some(ClientFrame{stamp:Some(b),dimension:dim,action:packet.action,
                        start:previous.start.min(start),received:now,wire:if previous.wire==Wire::V3{Wire::V3}else{packet.wire}});
                }
            }
            (Some(_),None)=>return None, // no legacy overwrite of a V2 action or clear
            (None,None)=>if !guard_may_replace(previous.action,active(previous.start,now,previous.action).is_some(),packet.action){return None},
            (None,Some(_))=>{}
        }
    }
    Some(ClientFrame{stamp:packet.stamp,dimension:dim,action:packet.action,start,received:now,wire:packet.wire})
}
impl IPayloadHandler for Poses{
    fn handle(&self,bytes:PayloadBytes,ctx:&mut dyn IPayloadContext)->Result<(),PayloadHandleError>{
        let Some(packet)=decode(&bytes.0)else{return Ok(())};
        let Ok(p)=ctx.player()else{return Ok(())};
        let Ok(host)=ctx.client_host()else{return Ok(())};
        let Some(l)=p.level(host)else{return Ok(())};
        let Some(now)=l.game_time(host)else{return Ok(())};
        let dim=dimension_hash(l.dimension_id());
        if let Ok(mut map)=self.0.lock(){
            // Keep short tombstones so a delayed correction cannot revive a
            // cleared action, but never carry them across a world unload.
            map.retain(|_,v|v.dimension==dim&&now.saturating_sub(v.received)<CLIENT_RETENTION);
            if map.len()>=MAX_POSES&&!map.contains_key(&packet.id){
                if let Some(key)=map.iter().filter(|(_,v)|active(v.start,now,v.action).is_none()).min_by_key(|(_,v)|v.received).map(|(&id,_)|id){map.remove(&key);}
            }
            if map.len()<MAX_POSES||map.contains_key(&packet.id){
                if let Some(frame)=accept_frame(map.get(&packet.id).copied(),packet,now,dim){map.insert(packet.id,frame);}
            }
        }
        Ok(())
    }
}
impl Poses{
    pub fn register(self:&Arc<Self>,r:&mut dyn Registrar){
        // Keep the existing five-byte channel for a mixed-version peer.
        // An older peer cannot acknowledge the separately negotiated V2 ID.
        r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(ID.into()),Some(self.clone()));
        r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(ID_V2.into()),Some(self.clone()));
        r.payload_handlers().registrar("1").optional().play_to_client(PayloadId(ID_V3.into()),Some(self.clone()));
    }
    pub fn clear(&self){if let Ok(mut map)=self.0.lock(){map.clear();}}
    pub fn read(&self,host:&dyn ClientHost,e:EntityRef)->Option<(u16,i32)>{
        let frame=*self.0.lock().ok()?.get(&e.id())?;
        let level=e.level(host)?;
        if frame.dimension!=dimension_hash(level.dimension_id())
            ||frame.stamp.is_some_and(|s|e.known_uuid(host)!=Some(s.uuid)){return None}
        active(frame.start,level.game_time(host)?,frame.action)
    }
}
#[derive(Clone)]
struct ServerPose{
    uuid:u128,level:LevelRef,action:u16,start:i64,seq:u64,seen:Vec<u128>,legacy:Vec<u128>,last_sync:i64,view_cursor:usize,
}
#[derive(Default)]
struct ServerPoses{
    frames:HashMap<u32,ServerPose>,seq:u64,cursor:usize,
}
static SERVER:LazyLock<Mutex<ServerPoses>>=LazyLock::new(||Mutex::new(ServerPoses::default()));
// Read the current authoritative pose, including its actual start time.
pub fn server_pose(host:&dyn ServerHost,e:EntityRef)->Option<(u16,i64)>{
 let level=e.level(host)?;let now=level.game_time(host)?;let uuid=e.known_uuid(host)?;
 let state=SERVER.lock().ok()?;let p=state.frames.get(&e.id())?;
 (p.uuid==uuid&&p.level==level&&active(p.start,now,p.action).is_some()).then_some((p.action,p.start))
}
pub fn reset_server(){if let Ok(mut state)=SERVER.lock(){*state=ServerPoses::default();}}
fn packet_for(id:u32,pose:&ServerPose,elapsed:u16)->Packet{
    Packet{id,action:pose.action,stamp:Some(Stamp{uuid:pose.uuid,dimension:dimension_hash(pose.level.dimension_id()),seq:pose.seq,elapsed}),wire:Wire::V3}
}
fn nearby(at:[f64;3],other:[f64;3])->bool{super::dist2(at,other)<=48.*48.}
fn viewers(host:&dyn ServerHost)->Vec<(PlayerRef,u128,LevelRef,[f64;3])>{
    host.players().server_players().into_iter().take(VIEWERS).filter_map(|p|Some((p,p.uuid(),p.level(host)?,p.entity().position(host)?))).collect()
}
fn publish_stamped(host:&mut dyn ServerHost,p:PlayerRef,packet:Packet)->bool{
    if let Some(bytes)=encode(Packet{wire:Wire::V3,..packet}){
        if p.send_payload(host,&PayloadId(ID_V3.into()),PayloadBytes(bytes)).is_ok(){return true}
    }
    let old=old_wire(packet,Wire::V2);
    encode(old).is_some_and(|b|p.send_payload(host,&PayloadId(ID_V2.into()),PayloadBytes(b)).is_ok())
}
fn publish_initial(host:&mut dyn ServerHost,p:PlayerRef,packet:Packet)->Option<bool>{
    if publish_stamped(host,p,packet){return Some(true)}
    // A legacy-only peer receives the initial action or clear; no mid-clip
    // correction can restart its pose clock.
    let old=old_wire(packet,Wire::Legacy);
    encode(old).is_some_and(|b|p.send_payload(host,&PayloadId(ID.into()),PayloadBytes(b)).is_ok()).then_some(false)
}
/// A guard impact still plays the real clash sound and particles. Its
/// cosmetic guard pose is low priority: it must not hide a source attack,
/// rod cast, stun, transformation or other authored move mid-contact.
pub fn send(host:&mut dyn ServerHost,e:EntityRef,action:u16){send_elapsed(host,e,action,0,false);}
pub fn send_warden_frame(host:&mut dyn ServerHost,e:EntityRef,action:u16,elapsed:i64){
 if super::rig_warden::duration(action).is_some(){send_elapsed(host,e,action,elapsed,true);}
}
/// Restore a saved ceremony's current source frame without restarting it every
/// twenty ticks. A tiny two-tick scheduling tolerance avoids periodic packets.
pub fn send_blue_phase(host:&mut dyn ServerHost,e:EntityRef,action:u16,elapsed:i64){
 if blue_ceremony(action){send_elapsed(host,e,action,elapsed,true);}
}
fn send_elapsed(host:&mut dyn ServerHost,e:EntityRef,action:u16,elapsed:i64,phase:bool){
    let Some(total)=duration(action)else{return};
    if elapsed<0||(action!=CLEAR&&elapsed>=total)||(action==CLEAR&&elapsed!=0){return}
    let (Some(level),Some(at))=(e.level(host),e.position(host))else{return};
    let Some(now)=level.game_time(host)else{return};
    let Some(start)=now.checked_sub(elapsed)else{return};
    let Some(uuid)=e.known_uuid(host).or_else(||e.uuid(host))else{return};
    let (pose,old_seen)={
        let Ok(mut state)=SERVER.lock()else{return};
        let old=state.frames.get(&e.id()).filter(|p|p.uuid==uuid&&p.level==level);
        if let Some(previous)=old{
            if phase&&previous.action==action&&active(previous.start,now,action).is_some()&&previous.start.abs_diff(start)<=2{return}
            if !guard_may_replace(previous.action,active(previous.start,now,previous.action).is_some(),action){return;}
        }
        let old_seen=old.map(|p|p.seen.clone()).unwrap_or_default();
        // Game time is shared by all levels. Retire expired state, never
        // cancel unrelated current actions for a new low-priority pose.
        state.frames.retain(|_,p|active(p.start,now,p.action).is_some());
        state.seq=state.seq.wrapping_add(1).max(1);
        let pose=ServerPose{uuid,level,action,start,seq:state.seq,seen:Vec::new(),legacy:Vec::new(),last_sync:now,view_cursor:0};
        if action==CLEAR{state.frames.remove(&e.id());}
        else if state.frames.len()<MAX_POSES||state.frames.contains_key(&e.id()){state.frames.insert(e.id(),pose.clone());}
        (pose,old_seen)
    };
    let packet=packet_for(e.id(),&pose,elapsed as u16);
    let mut seen=Vec::new();let mut legacy=Vec::new();
    for (p,u,lv,pos) in viewers(host){
        if lv==level&&(nearby(at,pos)||action==CLEAR&&old_seen.contains(&u)){
            if let Some(v2)=publish_initial(host,p,packet){seen.push(u);if !v2{legacy.push(u);}}
        }
    }
    if let Ok(mut state)=SERVER.lock(){
        if let Some(p)=state.frames.get_mut(&e.id()).filter(|p|p.seq==pose.seq){p.seen=seen;p.legacy=legacy;}
    }
}
/// Reconcile a bounded rotating slice of current server animations. A
/// player walking into range or joining the world halfway through a move
/// receives its *current* time; occasional corrections heal delayed packets.
/// Never load chunks, never send all actors to all clients.
pub fn sync_server(host:&mut dyn ServerHost,tick:u64){
    if tick%2!=0{return}
    let batch={
        let Ok(mut state)=SERVER.lock()else{return};
        let mut ids:Vec<_>=state.frames.keys().copied().collect();
        if ids.is_empty(){return}
        ids.sort_unstable();
        let n=ids.len().min(SYNC_ACTORS);let first=state.cursor%ids.len();
        let batch=(0..n).map(|i|ids[(i+first)%ids.len()]).filter_map(|id|state.frames.get(&id).cloned().map(|p|(id,p))).collect::<Vec<_>>();
        state.cursor=(first+n)%ids.len();batch
    };
    let views=viewers(host);let mut budget=SYNC_PACKETS;
    for (id,pose) in batch{
        let valid=host.entity(id).filter(|e|e.known_uuid(host)==Some(pose.uuid)&&e.level(host)==Some(pose.level));
        let time=pose.level.game_time(host);
        let current=valid.and_then(|e|e.position(host)).zip(time).and_then(|(pos,now)|active(pose.start,now,pose.action).map(|(_,elapsed)|(pos,now,elapsed as u16)));
        let Some((at,now,elapsed))=current else{
            if let Ok(mut s)=SERVER.lock(){if s.frames.get(&id).is_some_and(|p|p.seq==pose.seq){s.frames.remove(&id);}}
            continue
        };
        let correction=now.saturating_sub(pose.last_sync)>=CORRECTION_TICKS;
        let mut eligible:Vec<_>=views.iter().filter(|(_,u,lv,pos)|*lv==pose.level&&nearby(at,*pos)&&!pose.legacy.contains(u)).collect();
        let next_cursor=if eligible.is_empty(){0}else{
            let first=pose.view_cursor%eligible.len();eligible.rotate_left(first);(first+SYNC_PER_ACTOR)%eligible.len()
        };
        // Preserve viewers still near the actor; prioritize newcomers over
        // optional periodic corrections. Fair per-actor budget ensures a
        // crowded server cannot monopolize the other active actors.
        let mut seen:Vec<_>=eligible.iter().filter(|(_,u,_,_)|pose.seen.contains(u)).map(|(_,u,_,_)|*u).collect();
        let mut attempted_correction=false;
        let mut allowance=SYNC_PER_ACTOR.min(budget);
        let packet=packet_for(id,&pose,elapsed);
        for new_only in [true,false]{
            if !new_only&&!correction{break}
            for &&(p,u,_,_) in &eligible{
                if allowance==0{break}
                let already=pose.seen.contains(&u);
                if new_only==already{continue}
                allowance-=1;budget-=1;
                if !new_only{attempted_correction=true;}
                if publish_stamped(host,p,packet)&&!seen.contains(&u){seen.push(u);}
            }
        }
        // Peers that negotiated only the legacy channel are not sent mid-clip
        // correction frames. Their initial animation remains compatible.
        seen.extend(pose.legacy.iter().copied().filter(|u|views.iter().any(|(_,id,lv,pos)|id==u&&*lv==pose.level&&nearby(at,*pos))));
        if let Ok(mut s)=SERVER.lock(){
            if let Some(p)=s.frames.get_mut(&id).filter(|p|p.seq==pose.seq){
                p.seen=seen;p.view_cursor=next_cursor;
                if attempted_correction{p.last_sync=now;}
            }
        }
    }
}
#[cfg(test)]mod tests{
    use super::*;
    fn packet(action:u16,seq:u64,elapsed:u16)->Packet{Packet{id:12,action,stamp:Some(Stamp{uuid:7,dimension:9,seq,elapsed}),wire:if action>255{Wire::V3}else{Wire::V2}}}
    #[test]fn bounded_legacy_and_v2_packets(){
        let old=decode(&[1,1,0,0,BLOCK as u8]).unwrap();
        assert_eq!((old.id,old.action,old.stamp),(257,BLOCK,None));
        assert_eq!(decode(&encode(packet(70,1,3)).unwrap()),Some(packet(70,1,3)));
        assert_eq!(decode(&encode(packet(CLEAR,2,0)).unwrap()),Some(packet(CLEAR,2,0)));
        assert!(decode(&encode(packet(CLEAR,2,1)).unwrap()).is_none());
        assert!(decode(&encode(packet(70,0,1)).unwrap()).is_none());
        assert!(decode(&encode(packet(70,1,999)).unwrap()).is_none());
        assert!(decode(&[0;4]).is_none());assert!(decode(&[0;5]).is_none());
        assert!(active(10,11,BOW_RELEASE_OFF).is_some());assert!(active(10,12,BOW_RELEASE_OFF).is_none());
        assert!(active(10,31,BOW_OFF).is_some());assert!(active(10,32,BOW_OFF).is_none());
        assert!(active(0,9,ROD_CAST).is_some());assert!(active(0,10,ROD_CAST).is_none());
        assert!(active(0,13,BLUE_BEAM).is_some());assert!(active(0,14,BLUE_BEAM).is_none());
        assert!(active(10,9,BLOCK).is_none());assert!(active(10,20,BLOCK).is_none());assert!(active(10,19,BLOCK).is_some());
    }
    #[test]fn guard_impact_does_not_overwrite_live_attack_or_stun(){
        assert!(!guard_may_replace(70,true,PARRY));
        assert!(!guard_may_replace(STUN_FLINCH,true,BLOCK));
        assert!(!guard_may_replace(BLUE_TRANSFORM,true,PARRY));
        assert!(guard_may_replace(PARRY,true,70));
        assert!(guard_may_replace(70,false,PARRY));
        assert!(guard_may_replace(70,true,CLEAR));
    }
    #[test]fn late_join_and_resync_use_elapsed_without_rewind(){
        let frame=accept_frame(None,packet(70,1,4),100,9).unwrap();
        assert_eq!(active(frame.start,100,frame.action),Some((70,4)));
        let frame=accept_frame(Some(frame),packet(70,1,4),103,9).unwrap();
        assert_eq!(active(frame.start,103,frame.action),Some((70,7)));
        let frame=accept_frame(Some(frame),packet(70,1,10),104,9).unwrap();
        assert_eq!(active(frame.start,104,frame.action),Some((70,10)));
        assert!(accept_frame(Some(frame),packet(70,1,3),110,8).is_none());
        let empty=accept_frame(Some(frame),packet(CLEAR,2,0),108,9).unwrap();
        assert!(active(empty.start,108,empty.action).is_none());
        assert!(accept_frame(Some(empty),packet(70,1,5),109,9).is_none());
        assert!(accept_frame(Some(empty),Packet{id:12,action:PARRY,stamp:None,wire:Wire::Legacy},109,9).is_none());
        assert!(accept_frame(Some(empty),packet(71,3,0),109,9).is_some());
    }
    #[test]fn same_sequence_must_keep_uuid_dimension_and_action(){
        let f=accept_frame(None,packet(70,1,0),100,9).unwrap();
        let mut different=packet(70,1,0);different.stamp.as_mut().unwrap().uuid=8;
        assert!(accept_frame(Some(f),different,101,9).is_none());
        assert!(accept_frame(Some(f),packet(71,1,0),101,9).is_none());
        different.stamp.as_mut().unwrap().seq=2;
        assert!(accept_frame(Some(f),different,101,9).is_some());
        let late=accept_frame(Some(f),packet(70,1,1),200,9).unwrap();
        assert!(active(late.start,200,late.action).is_none());
    }
}

#[test]fn source_reaction_wire_duration_matches_actual_clip(){
 for (code,ticks) in [(STUN_BACK,21),(STUN_LEFT,19),(STUN_RIGHT,17),(STUN_DOWN,78),(STUN_DOWN_BACK,47),(STUN_DOWN_LEFT,78),(STUN_DOWN_RIGHT,78),(STUN_SUPER,50),(STUN_LANDING,17),(STUN_WAKE_LEFT,12),(STUN_WAKE_RIGHT,12)]{
  assert!(authored_reaction(code));assert_eq!(duration(code),Some(ticks));
  let stamp=Stamp{uuid:10,dimension:20,seq:30,elapsed:(ticks-1)as u16};
  let packet=Packet{id:1,action:code,stamp:Some(stamp),wire:Wire::V2};
  assert_eq!(decode(&encode(packet).unwrap()),Some(packet));
  let too_late=Packet{stamp:Some(Stamp{elapsed:ticks as u16,..stamp}),..packet};
  assert!(decode(&encode(too_late).unwrap()).is_none());
 }
}

#[test]fn v3_extended_action_is_not_truncated_and_v1_v2_remain_exact(){
 let stamp=Stamp{uuid:7,dimension:9,seq:5,elapsed:3};
 let p=Packet{id:12,action:super::rig_combo::NULL_ATTACK1,stamp:Some(stamp),wire:Wire::V3};
 let bytes=encode(p).unwrap();assert_eq!(bytes.len(),40);assert_eq!(&bytes[4..6],&[0,1]);
 assert_eq!(decode(&bytes),Some(p));
 assert!(encode(Packet{wire:Wire::V2,..p}).is_none());
 let fallback=old_wire(p,Wire::V2);assert_eq!(fallback.action,CLEAR);assert_eq!(fallback.stamp.unwrap().elapsed,0);
 assert_eq!(encode(fallback).unwrap().len(),39);
 assert_eq!(encode(old_wire(p,Wire::Legacy)).unwrap(),vec![12,0,0,0,0]);
 let old=Packet{action:70,wire:Wire::V2,..p};let data=encode(old).unwrap();
 assert_eq!(data.len(),39);assert_eq!(data[4],70);assert_eq!(&data[5..21],&7u128.to_le_bytes());assert_eq!(decode(&data),Some(old));
 assert_eq!(encode(old_wire(old,Wire::Legacy)).unwrap(),vec![12,0,0,0,70]);
 let empty=accept_frame(None,fallback,100,9).unwrap();
 let frame=accept_frame(Some(empty),p,103,9).unwrap();
 assert_eq!(active(frame.start,103,frame.action),Some((256,3)));
 assert!(accept_frame(Some(frame),fallback,104,9).is_none());
 let stale=Packet{stamp:Some(Stamp{seq:4,..stamp}),..p};
 assert!(accept_frame(Some(frame),stale,104,9).is_none());
 let mount=Packet{action:super::rig_combo::MOUNT_ATTACK,..p};
 assert_eq!(decode(&encode(mount).unwrap()).unwrap(),mount);
 for a in [super::rig_combo::GLAIVE_ULT,super::rig_combo::GLAIVE_EXTRA_ULT,super::rig_combo::SLEDGE_ULT,super::rig_combo::SLEDGE_EXTRA_ULT,super::rig_combo::SWORDSMAN_ULT,super::rig_combo::SWORDSMAN_EXTRA_ULT]{
  let glaive=Packet{action:a,..p};
  assert_eq!(decode(&encode(glaive).unwrap()),Some(glaive));
  assert_eq!(old_wire(glaive,Wire::V2).action,CLEAR);
 }
 let invalid=Packet{action:321,..p};
 assert!(decode(&encode(invalid).unwrap()).is_none());
}

#[test]fn blue_ceremony_extended_wires_and_elapsed_roundtrip(){
 for (a,t) in [(BLUE_CEREMONY_FESTIVAL,69),(BLUE_CEREMONY_TRANSFORM,579),(BLUE_TRANSFORM_END,19),(BLUE_CEREMONY_DEATH,9),(BLUE_DEATH_START,9),(BLUE_DEATH_HOLD,189)]{
  assert!(blue_ceremony(a));let p=Packet{id:7,action:a,wire:Wire::V3,stamp:Some(Stamp{uuid:1,dimension:2,seq:3,elapsed:t})};
  assert_eq!(decode(&encode(p).unwrap()),Some(p));
  if a>255{assert_eq!(old_wire(p,Wire::V2).action,CLEAR);}
 }
 assert!(!blue_ceremony(BLUE_BEAM));assert!(active(10,590,BLUE_CEREMONY_TRANSFORM).is_some());
}

#[test]fn woopie_dual_v3_codes_roundtrip_with_safe_legacy_clear(){
 for action in 268..=286{
  let p=Packet{id:7,action,wire:Wire::V3,stamp:Some(Stamp{uuid:1,dimension:2,seq:3,elapsed:12})};
  assert_eq!(decode(&encode(p).unwrap()),Some(p));assert_eq!(old_wire(p,Wire::V2).action,CLEAR);assert_eq!(old_wire(p,Wire::Legacy).action,CLEAR);
 }
}

#[test]fn original_elite_body_pose_schedule_and_fallback(){
 assert_eq!(elite_body_visual(None),(KNOCKED,0));
 assert_eq!(elite_body_visual(Some((KNOCKED,40))),(KNOCKED,0));
 assert_eq!(elite_body_visual(Some((BOW_MAIN,5))),(KNOCKED,0));
 let codes=[ELITE_EAT1,ELITE_EAT1,ELITE_EAT2,ELITE_EAT2,ELITE_EAT3,ELITE_EAT3,ELITE_EAT4,ELITE_EAT4,ELITE_EAT4,ELITE_EAT4];
 for (i,a) in codes.into_iter().enumerate(){
  assert_eq!(elite_bite_pose(i as i64+1),Some(a));
  assert_eq!(duration(a),Some(27));assert_eq!(elite_body_visual(Some((a,26))),(a,26));assert_eq!(elite_body_visual(Some((a,27))),(KNOCKED,0));
  let p=Packet{id:42,action:a,stamp:Some(Stamp{uuid:3,dimension:4,seq:5,elapsed:6}),wire:Wire::V3};
  assert_eq!(decode(&encode(p).unwrap()),Some(p));assert_eq!(old_wire(p,Wire::V2).action,CLEAR);
 }
 assert_eq!(elite_bite_pose(0),None);assert_eq!(elite_bite_pose(11),None);
}

#[test]fn warden_original_v3_series_packets_keep_legacy_clear(){
 for action in 301..=311{
  let total=duration(action).unwrap();
  let p=Packet{id:19,action,stamp:Some(Stamp{uuid:31,dimension:42,seq:3,elapsed:(total-1) as u16}),wire:Wire::V3};
  assert_eq!(decode(&encode(p).unwrap()),Some(p));assert_eq!(old_wire(p,Wire::V2).action,CLEAR);assert_eq!(old_wire(p,Wire::Legacy).action,CLEAR);
  assert_eq!(active(100,100+total-1,action),Some((action,(total-1) as i32)));assert!(active(100,100+total,action).is_none());
 }
}

#[test]fn reaper_command_duration_and_wire(){
 for action in [REAPER_COMMAND_THUNDER,REAPER_COMMAND_METEOR,REAPER_COMMAND_CRYSTAL]{
  assert_eq!(duration(action),Some(10));assert!(active(0,9,action).is_some());assert!(active(0,10,action).is_none());
 }
}
