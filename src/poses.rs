use mod_api::{
    ClientHost, EntityRef, IPayloadContext, IPayloadHandler, PayloadBytes, PayloadHandleError,
    PayloadId, Registrar, ServerHost,
};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
const ID: &str = "annoying_villagers_nclr:combat_pose";
pub const CLEAR:u8=0;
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
pub const STUN_FLINCH:u8=53;
pub const ROD_CAST:u8=54;
pub const EAT: u8 = 3;
pub const PARRY: u8 = 4;
pub const PEARL: u8 = 5;
pub const BLOCK: u8 = 1;
pub const STRIKE: u8 = 2;
#[derive(Default)]
pub struct Poses(Mutex<HashMap<u32, (i64, u8)>>);
fn decode(bytes: &[u8]) -> Option<(u32, u8)> {
    if bytes.len() != 5 || (!matches!(bytes[4], CLEAR | BLOCK | STRIKE | EAT | PARRY | PEARL | BOW_MAIN | BOW_OFF | NULL_SPIN | NULL_STRIKE | SAUCE_BBQ | SAUCE_HONEY | SAUCE_SOY | SAUCE_ONION | BLUE_THROW_MAIN | BLUE_THROW_OFF | BLUE_THROW_BOTH | BLUE_BEAM | BLUE_ULT | BLUE_TRANSFORM | BLUE_DEATH | KNOCKED | WARDEN_BITE | WARDEN_BURROW | ARMS_ONE | ARMS_TWO | ARMS_THREE | ARMS_RUN | ARMS_AIR | ARMS_GUARD_START | ARMS_GUARD | ARMS_FINISH | STUN_BACK | STUN_LEFT | STUN_RIGHT | STUN_DOWN | NULL_CHARGE | STUN_FLINCH | ROD_CAST) && super::rig_combo::by_code(bytes[4]).is_none()) {
        return None;
    }
    let id=u32::from_le_bytes(bytes[..4].try_into().ok()?);
    (id!=0).then_some((id,bytes[4]))
}
fn active(start: i64, now: i64, action: u8) -> Option<(u8, i32)> {
    let elapsed = now.checked_sub(start)?;
    if let Some(spec)=super::rig_combo::by_code(action){return (0..i64::from(spec.duration)).contains(&elapsed).then_some((action,elapsed as i32));}
    (0..match action {
        EAT => 32,
        BOW_MAIN | BOW_OFF => 22,
        NULL_SPIN=>100,
        NULL_STRIKE=>14,
        SAUCE_BBQ|SAUCE_HONEY|SAUCE_SOY|SAUCE_ONION=>70,
        BLUE_THROW_MAIN|BLUE_THROW_OFF|BLUE_THROW_BOTH=>16,
        BLUE_BEAM=>14,
        BLUE_ULT=>108,
        BLUE_TRANSFORM|BLUE_DEATH=>35,
        KNOCKED=>70,
        WARDEN_BITE=>24,
        WARDEN_BURROW=>110,
        ARMS_ONE|ARMS_RUN=>40, ARMS_TWO=>43, ARMS_THREE=>37, ARMS_AIR=>33, ARMS_GUARD_START|ARMS_FINISH=>10, ARMS_GUARD=>30,
        STUN_BACK=>21, STUN_LEFT=>19, STUN_RIGHT=>17, STUN_DOWN=>78,NULL_CHARGE=>60,STUN_FLINCH=>8,
        ROD_CAST=>10,
        CLEAR => 0,
        BLOCK | PARRY => 10,
        _ => 7,
    })
        .contains(&elapsed)
        .then_some((action, elapsed as i32))
}
impl IPayloadHandler for Poses {
    fn handle(
        &self,
        bytes: PayloadBytes,
        ctx: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let Some((id, action)) = decode(&bytes.0) else {
            return Ok(());
        };
        let Ok(p) = ctx.player() else { return Ok(()) };
        let Ok(host) = ctx.client_host() else {
            return Ok(());
        };
        let Some(now) = p.level(host).and_then(|l| l.game_time(host)) else {
            return Ok(());
        };
        if let Ok(mut map) = self.0.lock() {
            map.retain(|_, (t, a)| active(*t, now, *a).is_some());
            if action==CLEAR{map.remove(&id);return Ok(());}
            if map.len() < 64 || map.contains_key(&id) {
                map.insert(id, (now, action));
            }
        }
        Ok(())
    }
}
impl Poses {
    pub fn register(self: &Arc<Self>, r: &mut dyn Registrar) {
        r.payload_handlers()
            .registrar("1")
            .optional()
            .play_to_client(PayloadId(ID.into()), Some(self.clone()));
    }
    pub fn read(&self, host: &dyn ClientHost, e: EntityRef) -> Option<(u8, i32)> {
        let (start, action) = *self.0.lock().ok()?.get(&e.id())?;
        active(start, e.level(host)?.game_time(host)?, action)
    }
}
pub fn send(host: &mut dyn ServerHost, e: EntityRef, action: u8) {
    let (Some(level), Some(at)) = (e.level(host), e.position(host)) else {
        return;
    };
    let mut bytes = e.id().to_le_bytes().to_vec();
    bytes.push(action);
    let id = PayloadId(ID.into());
    for p in host.players().server_players().into_iter().take(32) {
        if p.level(host) == Some(level)
            && p.entity()
                .position(host)
                .is_some_and(|q| super::dist2(q, at) <= 48. * 48.)
        {
            let _ = p.send_payload(host, &id, PayloadBytes(bytes.clone()));
        }
    }
}
#[test]
fn bounded_animation_messages() {
    assert_eq!(decode(&[1, 1, 0, 0, BLOCK]), Some((257, BLOCK)));
    assert_eq!(decode(&[1,0,0,0,CLEAR]),Some((1,CLEAR)));
    assert_eq!(decode(&[1,0,0,0,BOW_OFF]),Some((1,BOW_OFF)));
    assert!(active(10,31,BOW_OFF).is_some());assert!(active(10,32,BOW_OFF).is_none());
    assert!(active(0,9,ROD_CAST).is_some());assert!(active(0,10,ROD_CAST).is_none());assert_eq!(decode(&[1,0,0,0,ROD_CAST]),Some((1,ROD_CAST)));
    assert!(active(0,13,BLUE_BEAM).is_some());assert!(active(0,14,BLUE_BEAM).is_none());
    assert!(decode(&[0; 4]).is_none());
    assert!(decode(&[0; 5]).is_none());
    assert!(active(10, 9, BLOCK).is_none());
    assert!(active(10, 20, BLOCK).is_none());
    assert!(active(10, 19, BLOCK).is_some());
    assert!(active(10, 17, STRIKE).is_none());
}
