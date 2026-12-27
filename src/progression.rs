//! World-level Annoying Villagers progression, independent of vanilla difficulty.
//! The exact archived 3.0.7 source advances on dimensional travel and the
//! dragon victory, including achievements from a world played before installation.
use mod_api::*;
use std::sync::Mutex;
const FILE: &str = "progression-v1.dat";
const KEY: &str = "av_progression_v1";
const PLAYER_ROOT: &str = "PlayerPersisted";

#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub enum Stage { #[default] Easy, Medium, Hard }
impl Stage {
    pub fn for_dimension(id: &str) -> Self {
        if id.is_empty()||id=="minecraft:overworld"{Self::Easy}else{Self::Medium}
    }
    fn historical(dimension:&str,visited:bool,killed_dragon:bool)->Self{
        if killed_dragon {Self::Hard} else if visited {Self::Medium} else {Self::for_dimension(dimension)}
    }
    fn num(self) -> i32 { match self { Self::Easy=>0,Self::Medium=>1,Self::Hard=>2 } }
    fn from_num(n: i32) -> Option<Self> { match n {0=>Some(Self::Easy),1=>Some(Self::Medium),2=>Some(Self::Hard),_=>None} }
    fn encode(self) -> [u8;2] { [1,self.num() as u8] }
    fn decode(v: &[u8]) -> Option<Self> { if let [1,n]=v {Self::from_num(i32::from(*n))} else {None} }
    fn label(self) -> &'static str { match self {Self::Easy=>"初级",Self::Medium=>"中级 · HIM 分身与村侦现身",Self::Hard=>"高级 · Herobrine 入侵阶段"} }
}
#[derive(Clone, Copy, Default)]
struct State { loaded: bool, world: Option<u128>, stage: Stage, persisted: Stage, writable: bool }
#[derive(Default)]
pub struct Progression(Mutex<State>);
fn has_advancement(h:&mut dyn ServerHost,p:PlayerRef,name:&str)->bool{
    Identifier::parse(name).ok().and_then(|id|p.advancement_progress(h,&id)).is_some_and(|a|a.done)
}
fn player_stage(data: &Compound) -> Stage {
    match data.get(&PLAYER_ROOT.into()) {
        Some(Tag::Compound(root))=>match root.get(&KEY.into()) {Some(Tag::Int(v))=>Stage::from_num(*v).unwrap_or_default(),_=>Stage::Easy},
        _=>Stage::Easy,
    }
}
fn player_write(mut data: Compound,stage: Stage) -> Option<Compound>{
    if player_stage(&data)>=stage{return None;}
    if !data.contains_key(&PLAYER_ROOT.into()){data.insert(PLAYER_ROOT.into(),Tag::Compound(Compound::new()));}
    let Some(Tag::Compound(root))=data.get_mut(&PLAYER_ROOT.into())else{return None};
    if let Some(existing)=root.get(&KEY.into()){if !matches!(existing,Tag::Int(n) if Stage::from_num(*n).is_some()){return None;}}
    root.insert(KEY.into(),Tag::Int(stage.num()));
    Some(data)
}
impl Progression {
    pub fn reset(&self){if let Ok(mut s)=self.0.lock(){*s=State::default();}}
    pub fn current(&self)->Stage{self.0.lock().map(|s|s.stage).unwrap_or_default()}
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){if tick%100==0{self.refresh(h,Stage::Easy);}}
    pub fn dimension(&self,h:&mut dyn ServerHost,event:&PlayerChangedDimensionEvent<'_>){
        if event.from==event.to||event.to.is_empty(){return;}
        if h.players().server_players().into_iter().any(|p|p.uuid()==event.player&&matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))){
            self.refresh(h,Stage::Medium);
        }
    }
    fn refresh(&self,h:&mut dyn ServerHost,hint:Stage){
        // World file service scopes to the current save, not the whole game.
        // Cache per save and reset on the lifecycle hooks. Player persisted
        // NBT is an additional recovery mirror if the filesystem is unavailable.
        let world=h.level("minecraft:overworld").and_then(|level|level.world_uid(h));
        let Ok(path)=ConfigPath::new(FILE)else{return};
        let Some(mut state)=self.0.lock().ok().map(|s|*s)else{return};
        if !state.loaded||state.world!=world{
            let (stored,writable)=match h.world_data_files().read(&path){
                Ok(data)=>match Stage::decode(&data){Some(s)=>(s,true),None=>(Stage::Easy,false)},
                Err(ConfigFileError::NotFound)=>(Stage::Easy,true),
                Err(_)=>(Stage::Easy,false),
            };
            state=State{loaded:true,world,stage:stored,persisted:stored,writable};
        }
        let prior=state.stage;
        let players=h.players().server_players();
        let mut observed=hint;
        // The actual 3.0.7 implementation reconciles already completed dragon
        // fights; do not force Hard merely for visiting the End (older prose).
        if state.stage<Stage::Hard&&h.level("minecraft:the_end").and_then(|end|end.dragon_fight(h)).is_some_and(|fight|fight.previously_killed||fight.dragon_killed){observed=Stage::Hard;}
        let mut mirrors=Vec::new();
        for p in players.into_iter().take(32){
            if state.stage.max(observed)<Stage::Hard{
                // Historical advancements remain valid after reconnect, even if the
                // player returned from the Nether/End before installing the mod.
                let dragon=has_advancement(h,p,"minecraft:end/kill_dragon");
                let visited=!dragon&&state.stage.max(observed)<Stage::Medium&&(has_advancement(h,p,"minecraft:story/enter_the_nether")||has_advancement(h,p,"minecraft:end/root"));
                let id=if matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){p.dimension(h).map(|id|id.to_string()).unwrap_or_default()}else{String::new()};
                observed=observed.max(Stage::historical(&id,visited,dragon));
            }
            if let Some(data)=p.persistent_data(h){observed=observed.max(player_stage(&data));mirrors.push((p,data));}
        }
        state.stage=state.stage.max(observed);
        if state.writable&&state.stage>state.persisted{
            if h.world_data_files().write(&path,&state.stage.encode()).is_ok(){state.persisted=state.stage;}else{state.writable=false;}
        }
        for (p,data) in mirrors {
            // Do not replace other PlayerPersisted entries or rewrite unchanged data.
            if let Some(updated)=player_write(data,state.stage){let _=p.set_persistent_data(h,updated);}
        }
        if let Ok(mut s)=self.0.lock(){*s=state;}
        if state.stage>prior{
            for p in h.players().server_players().into_iter().take(32){let _=p.action_bar(h,Text::literal(format!("烦人的村民阶段：{}",state.stage.label())));}
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn dimension_progress_never_regresses(){let mut stage=Stage::Easy;for dim in ["minecraft:overworld","minecraft:the_nether","minecraft:overworld","minecraft:the_end","minecraft:overworld"]{let next=stage.max(Stage::for_dimension(dim));assert!(next>=stage);stage=next;}assert_eq!(stage,Stage::Medium);let next=stage.max(Stage::historical("minecraft:overworld",true,true));assert_eq!(next,Stage::Hard);assert_eq!(next.max(Stage::Easy),Stage::Hard);}
    #[test]fn historical_progress_matches_archived_source(){assert_eq!(Stage::historical("minecraft:overworld",false,false),Stage::Easy);assert_eq!(Stage::historical("minecraft:overworld",true,false),Stage::Medium);assert_eq!(Stage::historical("minecraft:the_end",false,false),Stage::Medium);assert_eq!(Stage::historical("minecraft:overworld",false,true),Stage::Hard);}
    #[test]fn encoding_rejects_invalid_versions(){for stage in [Stage::Easy,Stage::Medium,Stage::Hard]{assert_eq!(Stage::decode(&stage.encode()),Some(stage));}assert_eq!(Stage::decode(&[2,2]),None);assert_eq!(Stage::decode(&[1,4]),None);assert_eq!(Stage::decode(&[]),None);}
    #[test]fn preserves_unknown_future_stage(){let mut data=Compound::new();let mut root=Compound::new();root.insert(KEY.into(),Tag::Int(99));data.insert(PLAYER_ROOT.into(),Tag::Compound(root));assert!(player_write(data,Stage::Hard).is_none());}
    #[test]fn mirrors_preserve_other_player_data(){let mut data=Compound::new();let mut root=Compound::new();root.insert("existing".into(),Tag::Int(17));data.insert(PLAYER_ROOT.into(),Tag::Compound(root));let result=player_write(data,Stage::Medium).unwrap();assert_eq!(player_stage(&result),Stage::Medium);let Some(Tag::Compound(root))=result.get(&PLAYER_ROOT.into())else{panic!("missing root")};assert!(matches!(root.get(&"existing".into()),Some(Tag::Int(17))));assert!(player_write(result,Stage::Easy).is_none());}
}
