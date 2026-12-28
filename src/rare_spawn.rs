//! World-scoped natural Blue Demon claim. An unloaded UUID is not proof of
//! death: do not create another natural boss in a different player's region.
use mod_api::*;
pub const BLUE:&str="annoying_villagers_nclr:blue_demon";
const FILE:&str="blue-demon-claim-v1.dat";
const COOLDOWN:i64=20*60*10;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
struct Claim{active:Option<u128>,released:i64}
impl Claim{
    fn available(self,now:i64)->bool{
        self.active.is_none()&&(self.released<0||now.saturating_sub(self.released)>=COOLDOWN)
    }
    fn empty()->Self{Self{active:None,released:-1}}
    fn encode(self)->[u8;26]{
        let mut data=[0;26];data[0]=1;data[1]=u8::from(self.active.is_some());
        data[2..18].copy_from_slice(&self.active.unwrap_or(0).to_le_bytes());
        data[18..26].copy_from_slice(&self.released.to_le_bytes());data
    }
    fn decode(data:&[u8])->Option<Self>{
        if data.len()!=26||data[0]!=1||data[1]>1{return None;}
        let uuid=u128::from_le_bytes(data[2..18].try_into().ok()?);
        let released=i64::from_le_bytes(data[18..26].try_into().ok()?);
        if released< -1||data[1]==0&&uuid!=0||data[1]==1&&uuid==0{return None;}
        Some(Self{active:if data[1]==1{Some(uuid)}else{None},released})
    }
}
fn read(h:&dyn ServerHost)->Option<Claim>{
    let path=ConfigPath::new(FILE).ok()?;
    match h.world_data_files().read(&path){
        Ok(data)=>Claim::decode(&data),Err(ConfigFileError::NotFound)=>Some(Claim::empty()),Err(_)=>None,
    }
}
fn save(h:&dyn ServerHost,state:Claim)->bool{
    ConfigPath::new(FILE).is_ok_and(|p|h.world_data_files().write(&p,&state.encode()).is_ok())
}
pub fn available(h:&mut dyn ServerHost,now:i64)->bool{
    let Some(state)=read(h)else{return false};
    if let Some(id)=state.active{
        // A resident entity that is actually dead can release the claim.
        // A missing handle may merely be stored in an unloaded chunk.
        if h.entity_by_uuid(EntityUuid(id)).is_some_and(|e|e.is_alive(h)==Some(false)){
            let _=save(h,Claim{active:None,released:now});
        }
        return false;
    }
    state.available(now)
}
pub fn spawn(h:&mut dyn ServerHost,level:LevelRef,site:[f64;3],now:i64)->bool{
    if !available(h,now){return false;}
    let Some(e)=level.spawn_mob(h,BLUE,site,SpawnReason::Event)else{return false};
    let persistent=h.mob(e).is_some_and(|m|m.set_persistence_required(h));
    if persistent&&e.uuid(h).is_some_and(|id|id!=0&&save(h,Claim{active:Some(id),released:now})){return true;}
    // Never leave an untracked natural singleton if the save service refused.
    let _=e.discard(h);false
}
pub(crate) fn release(h:&mut dyn ServerHost,id:u128){if let (Some(now),Some(state))=(h.level("minecraft:overworld").and_then(|l|l.game_time(h)),read(h)){if state.active==Some(id){let _=save(h,Claim{active:None,released:now});}}}
pub fn death(h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
    if event.kind!=BLUE||event.cancelled{return;}
    let Some(entity)=h.entity(event.entity)else{return;};
    let (Some(id),Some(now),Some(state))=(entity.known_uuid(h),h.level("minecraft:overworld").and_then(|l|l.game_time(h)),read(h))else{return};
    if state.active==Some(id){let _=save(h,Claim{active:None,released:now});}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn active_claim_and_cooldown(){
        assert!(Claim::empty().available(0));
        assert!(!Claim{active:Some(123),released:1}.available(100_000));
        let state=Claim{active:None,released:200};
        assert!(!state.available(12199));assert!(state.available(12200));
        assert!(!state.available(100)); // clock moved backwards
    }
    #[test]fn persisted_claim_roundtrip_and_corruption(){
        for state in [Claim::empty(),Claim{active:Some(u128::MAX),released:100},Claim{active:None,released:99}]{assert_eq!(Claim::decode(&state.encode()),Some(state));}
        let mut data=Claim::empty().encode();data[0]=2;assert!(Claim::decode(&data).is_none());
        data[0]=1;data[1]=1;assert!(Claim::decode(&data).is_none());
        assert!(Claim::decode(&[]).is_none());
    }
}
