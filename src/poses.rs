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
pub const CLEAR:u8=0;
pub const BOW_RELEASE_MAIN:u8=6;
pub const BOW_RELEASE_OFF:u8=7;
pub const BOW_MAIN:u8=8;
pub const BOW_OFF:u8=9;
pub const NULL_SPIN:u8=10;
pub const NULL_STRIKE:u8=11;
pub const SAUCE_BBQ:u8=20;
pub const SAUCE_HONEY:u8=21;
pub const SAUCE_SOY:u8=22;
pub const SAUCE_ONION:u8=23;
pub const BLUE_THROW_MAIN:u8=30;
pub const BLUE_THROW_OFF:u8=31;
pub const BLUE_THROW_BOTH:u8=32;
pub const BLUE_BEAM:u8=33;
pub const BLUE_ULT:u8=34;
pub const BLUE_TRANSFORM:u8=35;
pub const BLUE_DEATH:u8=36;
pub const KNOCKED:u8=37;
pub const WARDEN_BITE:u8=38;
pub const WARDEN_BURROW:u8=39;
pub const ARMS_ONE:u8=40;
pub const ARMS_TWO:u8=41;
pub const ARMS_THREE:u8=42;
pub const ARMS_RUN:u8=43;
pub const ARMS_AIR:u8=44;
pub const ARMS_GUARD_START:u8=45;
pub const ARMS_GUARD:u8=46;
pub const ARMS_FINISH:u8=47;
pub const STUN_BACK:u8=48;
pub const STUN_LEFT:u8=49;
pub const STUN_RIGHT:u8=50;
pub const STUN_DOWN:u8=51;
pub const NULL_CHARGE:u8=52;
pub const NULL_SUMMON:u8=63; // previously unused action code, source NULL_EXTRA_ULT
pub const NULL_RELEASE:u8=165; // last unused action code, source NULL_EXTRA_ATTACK
pub const STUN_FLINCH:u8=53;
pub const ROD_CAST:u8=54;
// Authored hit/knockdown/landing clips; free wire codes below combo range.
pub const STUN_DOWN_BACK:u8=55;
pub const STUN_DOWN_LEFT:u8=56;
pub const STUN_DOWN_RIGHT:u8=57;
pub const STUN_SUPER:u8=58;
pub const STUN_LANDING:u8=59;
pub const STUN_WAKE_LEFT:u8=60;
pub const STUN_WAKE_RIGHT:u8=61;
pub fn authored_reaction(code:u8)->bool{matches!(code,STUN_BACK|STUN_LEFT|STUN_RIGHT|STUN_DOWN|STUN_DOWN_BACK|STUN_DOWN_LEFT|STUN_DOWN_RIGHT|STUN_SUPER|STUN_LANDING|STUN_WAKE_LEFT|STUN_WAKE_RIGHT)}
pub const EAT: u8 = 3;
pub const PARRY: u8 = 4;
pub const PEARL: u8 = 5;
pub const BLOCK: u8 = 1;
pub const STRIKE: u8 = 2;
// The old five-byte packet remains readable. V2 identifies the actual actor
// and dimension and carries a monotonically ordered action plus its elapsed
// server frame. A correction never restarts the same action at frame zero.
const FRAME_LEN:usize=39;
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
struct Packet{id:u32,action:u8,stamp:Option<Stamp>}
#[derive(Clone,Copy,Debug)]
struct ClientFrame{stamp:Option<Stamp>,dimension:u64,action:u8,start:i64,received:i64}
#[derive(Default)]
pub struct Poses(Mutex<HashMap<u32,ClientFrame>>);

fn duration(action:u8)->Option<i64>{
    if let Some(spec)=super::rig_combo::by_code(action){return Some(i64::from(spec.duration));}
    Some(match action{
        EAT=>32,BOW_RELEASE_MAIN|BOW_RELEASE_OFF=>2,BOW_MAIN|BOW_OFF=>22,NULL_SPIN=>100,NULL_STRIKE=>14,
        SAUCE_BBQ|SAUCE_HONEY|SAUCE_SOY|SAUCE_ONION=>70,
        BLUE_THROW_MAIN|BLUE_THROW_OFF|BLUE_THROW_BOTH=>16,BLUE_BEAM=>14,BLUE_ULT=>108,
        BLUE_TRANSFORM|BLUE_DEATH=>35,KNOCKED=>70,WARDEN_BITE=>24,WARDEN_BURROW=>110,
        ARMS_ONE|ARMS_RUN=>40,ARMS_TWO=>43,ARMS_THREE=>37,ARMS_AIR=>33,
        ARMS_GUARD_START|ARMS_FINISH=>10,ARMS_GUARD=>30,
        STUN_BACK=>21,STUN_LEFT=>19,STUN_RIGHT=>17,STUN_DOWN|STUN_DOWN_LEFT|STUN_DOWN_RIGHT=>78,STUN_DOWN_BACK=>47,STUN_SUPER=>50,STUN_LANDING=>17,STUN_WAKE_LEFT|STUN_WAKE_RIGHT=>12,NULL_CHARGE=>60,NULL_SUMMON=>57,NULL_RELEASE=>20,STUN_FLINCH=>8,
        ROD_CAST=>10,CLEAR=>0,BLOCK|PARRY=>10,STRIKE|PEARL=>7,_=>return None,
    })
}
fn active(start:i64,now:i64,action:u8)->Option<(u8,i32)>{
    let elapsed=now.checked_sub(start)?;
    (0..duration(action)?).contains(&elapsed).then_some((action,elapsed as i32))
}
fn guard(action:u8)->bool{matches!(action,BLOCK|PARRY)}
fn guard_may_replace(old:u8,old_active:bool,new:u8)->bool{
    !guard(new)||!old_active||guard(old)
}
fn dimension_hash(s:&str)->u64{
    s.bytes().fold(14695981039346656037u64,|h,b|(h^u64::from(b)).wrapping_mul(1099511628211))
}
fn decode(bytes:&[u8])->Option<Packet>{
    if bytes.len()!=5&&bytes.len()!=FRAME_LEN{return None}
    let id=u32::from_le_bytes(bytes[..4].try_into().ok()?);let action=bytes[4];
    let total=duration(action)?;
    if id==0{return None}
    let stamp=if bytes.len()==FRAME_LEN{
        let stamp=Stamp{
            uuid:u128::from_le_bytes(bytes[5..21].try_into().ok()?),
            dimension:u64::from_le_bytes(bytes[21..29].try_into().ok()?),
            seq:u64::from_le_bytes(bytes[29..37].try_into().ok()?),
            elapsed:u16::from_le_bytes(bytes[37..39].try_into().ok()?),
        };
        if stamp.uuid==0||stamp.seq==0||if action==CLEAR{stamp.elapsed!=0}else{i64::from(stamp.elapsed)>=total}{return None}
        Some(stamp)
    }else{None};
    Some(Packet{id,action,stamp})
}
fn encode(packet:Packet)->Vec<u8>{
    let mut b=Vec::with_capacity(if packet.stamp.is_some(){FRAME_LEN}else{5});
    b.extend_from_slice(&packet.id.to_le_bytes());b.push(packet.action);
    if let Some(s)=packet.stamp{
        b.extend_from_slice(&s.uuid.to_le_bytes());b.extend_from_slice(&s.dimension.to_le_bytes());
        b.extend_from_slice(&s.seq.to_le_bytes());b.extend_from_slice(&s.elapsed.to_le_bytes());
    }
    b
}
fn accept_frame(old:Option<ClientFrame>,packet:Packet,now:i64,dim:u64)->Option<ClientFrame>{
    if packet.stamp.is_some_and(|s|s.dimension!=dim){return None}
    let start=now.saturating_sub(i64::from(packet.stamp.map_or(0,|s|s.elapsed)));
    if let Some(previous)=old.filter(|p|p.dimension==dim){
        match (previous.stamp,packet.stamp){
            (Some(a),Some(b))=>{
                if b.seq<a.seq{return None}
                if b.seq==a.seq{
                    if a.uuid!=b.uuid||a.dimension!=b.dimension||previous.action!=packet.action{return None}
                    // A duplicate or a delayed correction cannot rewind the
                    // local animation or resurrect a completed clip.
                    return Some(ClientFrame{stamp:Some(b),dimension:dim,action:packet.action,
                        start:previous.start.min(start),received:now});
                }
            }
            (Some(_),None)=>return None, // no legacy overwrite of a V2 action or clear
            (None,None)=>if !guard_may_replace(previous.action,active(previous.start,now,previous.action).is_some(),packet.action){return None},
            (None,Some(_))=>{}
        }
    }
    Some(ClientFrame{stamp:packet.stamp,dimension:dim,action:packet.action,start,received:now})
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
    }
    pub fn clear(&self){if let Ok(mut map)=self.0.lock(){map.clear();}}
    pub fn read(&self,host:&dyn ClientHost,e:EntityRef)->Option<(u8,i32)>{
        let frame=*self.0.lock().ok()?.get(&e.id())?;
        let level=e.level(host)?;
        if frame.dimension!=dimension_hash(level.dimension_id())
            ||frame.stamp.is_some_and(|s|e.known_uuid(host)!=Some(s.uuid)){return None}
        active(frame.start,level.game_time(host)?,frame.action)
    }
}
#[derive(Clone)]
struct ServerPose{
    uuid:u128,level:LevelRef,action:u8,start:i64,seq:u64,seen:Vec<u128>,legacy:Vec<u128>,last_sync:i64,view_cursor:usize,
}
#[derive(Default)]
struct ServerPoses{
    frames:HashMap<u32,ServerPose>,seq:u64,cursor:usize,
}
static SERVER:LazyLock<Mutex<ServerPoses>>=LazyLock::new(||Mutex::new(ServerPoses::default()));
// Read the current authoritative pose, including its actual start time.
pub fn server_pose(host:&dyn ServerHost,e:EntityRef)->Option<(u8,i64)>{
 let level=e.level(host)?;let now=level.game_time(host)?;let uuid=e.known_uuid(host)?;
 let state=SERVER.lock().ok()?;let p=state.frames.get(&e.id())?;
 (p.uuid==uuid&&p.level==level&&active(p.start,now,p.action).is_some()).then_some((p.action,p.start))
}
pub fn reset_server(){if let Ok(mut state)=SERVER.lock(){*state=ServerPoses::default();}}
fn packet_for(id:u32,pose:&ServerPose,elapsed:u16)->Packet{
    Packet{id,action:pose.action,stamp:Some(Stamp{uuid:pose.uuid,dimension:dimension_hash(pose.level.dimension_id()),seq:pose.seq,elapsed})}
}
fn nearby(at:[f64;3],other:[f64;3])->bool{super::dist2(at,other)<=48.*48.}
fn viewers(host:&dyn ServerHost)->Vec<(PlayerRef,u128,LevelRef,[f64;3])>{
    host.players().server_players().into_iter().take(VIEWERS).filter_map(|p|Some((p,p.uuid(),p.level(host)?,p.entity().position(host)?))).collect()
}
fn publish_v2(host:&mut dyn ServerHost,p:PlayerRef,packet:Packet)->bool{
    p.send_payload(host,&PayloadId(ID_V2.into()),PayloadBytes(encode(packet))).is_ok()
}
fn publish_initial(host:&mut dyn ServerHost,p:PlayerRef,packet:Packet)->Option<bool>{
    if publish_v2(host,p,packet){return Some(true)}
    // Compatibility fallback only at the initial action/clear. Sending a
    // five-byte resync halfway through would restart an old client's clip.
    let legacy=Packet{stamp:None,..packet};
    p.send_payload(host,&PayloadId(ID.into()),PayloadBytes(encode(legacy))).is_ok().then_some(false)
}
/// A guard impact still plays the real clash sound and particles. Its
/// cosmetic guard pose is low priority: it must not hide a source attack,
/// rod cast, stun, transformation or other authored move mid-contact.
pub fn send(host:&mut dyn ServerHost,e:EntityRef,action:u8){
    if duration(action).is_none(){return}
    let (Some(level),Some(at))=(e.level(host),e.position(host))else{return};
    let Some(now)=level.game_time(host)else{return};
    let Some(uuid)=e.known_uuid(host).or_else(||e.uuid(host))else{return};
    let (pose,old_seen)={
        let Ok(mut state)=SERVER.lock()else{return};
        let old=state.frames.get(&e.id()).filter(|p|p.uuid==uuid&&p.level==level);
        if let Some(previous)=old{
            if !guard_may_replace(previous.action,active(previous.start,now,previous.action).is_some(),action){return;}
        }
        let old_seen=old.map(|p|p.seen.clone()).unwrap_or_default();
        // Game time is shared by all levels. Retire expired state, never
        // cancel unrelated current actions for a new low-priority pose.
        state.frames.retain(|_,p|active(p.start,now,p.action).is_some());
        state.seq=state.seq.wrapping_add(1).max(1);
        let pose=ServerPose{uuid,level,action,start:now,seq:state.seq,seen:Vec::new(),legacy:Vec::new(),last_sync:now,view_cursor:0};
        if action==CLEAR{state.frames.remove(&e.id());}
        else if state.frames.len()<MAX_POSES||state.frames.contains_key(&e.id()){state.frames.insert(e.id(),pose.clone());}
        (pose,old_seen)
    };
    let packet=packet_for(e.id(),&pose,0);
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
                if publish_v2(host,p,packet)&&!seen.contains(&u){seen.push(u);}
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
    fn packet(action:u8,seq:u64,elapsed:u16)->Packet{Packet{id:12,action,stamp:Some(Stamp{uuid:7,dimension:9,seq,elapsed})}}
    #[test]fn bounded_legacy_and_v2_packets(){
        let old=decode(&[1,1,0,0,BLOCK]).unwrap();
        assert_eq!((old.id,old.action,old.stamp),(257,BLOCK,None));
        assert_eq!(decode(&encode(packet(70,1,3))),Some(packet(70,1,3)));
        assert_eq!(decode(&encode(packet(CLEAR,2,0))),Some(packet(CLEAR,2,0)));
        assert!(decode(&encode(packet(CLEAR,2,1))).is_none());
        assert!(decode(&encode(packet(70,0,1))).is_none());
        assert!(decode(&encode(packet(70,1,999))).is_none());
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
        assert!(accept_frame(Some(empty),Packet{id:12,action:PARRY,stamp:None},109,9).is_none());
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
  let packet=Packet{id:1,action:code,stamp:Some(stamp)};
  assert_eq!(decode(&encode(packet)),Some(packet));
  let too_late=Packet{stamp:Some(Stamp{elapsed:ticks as u16,..stamp}),..packet};
  assert!(decode(&encode(too_late)).is_none());
 }
}
