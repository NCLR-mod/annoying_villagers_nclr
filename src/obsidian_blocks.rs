//! Real temporary Herobrine obsidian blocks. The native scheduled block tick
//! survives chunk saves, and only removes its own still-present kind after
//! 25 ticks. Combat placement uses empty blocks exclusively.
use mod_api::*;
use std::sync::{Arc,Mutex};
pub const IDS:[&str;6]=["annoying_villagers_nclr:obsidian","annoying_villagers_nclr:crying_obsidian","annoying_villagers_nclr:shadow_obsidian","annoying_villagers_nclr:shadow_obsidian_short_pillar","annoying_villagers_nclr:shadow_obsidian_middle_pillar","annoying_villagers_nclr:shadow_obsidian_long_pillar"];
const LIFE:i32=25;
fn actual_overlap(bb:[[f64;3];2],pos:[i32;3])->bool{(0..3).all(|i|bb[0][i].is_finite()&&bb[1][i].is_finite()&&bb[0][i]<bb[1][i]&&bb[0][i]<f64::from(pos[i])+1.&&bb[1][i]>f64::from(pos[i]))}
#[derive(Clone,Copy)]
struct Owner{id:u32,uuid:u128}
#[derive(Clone)]
struct Live{level:LevelRef,pos:[i32;3],kind:usize,owner:Owner,until:i64}
type State=Arc<Mutex<Vec<Live>>>;
#[derive(Default)]pub struct ObsidianBlocks{active:State,watch:Mutex<(u64,u64)>}
struct Temporary{kind:usize,active:State}
fn owner(h:&mut dyn ServerHost,e:EntityRef)->Option<Owner>{Some(Owner{id:e.id(),uuid:e.uuid(h)?})}
fn remember(active:&State,h:&mut dyn ServerHost,l:LevelRef,pos:[i32;3],r:usize,e:EntityRef){let (Some(o),Some(now))=(owner(h,e),l.game_time(h))else{return;};if let Ok(mut s)=active.lock(){s.retain(|b|b.level!=l||b.pos!=pos);if s.len()<128{s.push(Live{level:l,pos,kind:r,owner:o,until:now+i64::from(LIFE)});}}}
#[mod_api::horizon_part]
impl BlockPart for Temporary{
    fn on_place(&self,level:&mut dyn LevelWriteHost,e:&mut OnPlaceEvent)->Flow{
        let pos=[e.pos.x,e.pos.y,e.pos.z];if !level.schedule_block_tick(pos,e.state.block(),LIFE){let _=level.remove_block(pos,false);}Flow::Cancel
    }
    fn tick_block(&self,level:&mut dyn LevelWriteHost,e:&mut TickBlockEvent)->Flow{
        let pos=[e.pos.x,e.pos.y,e.pos.z];if level.block_state(pos).is_some_and(|s|s.block()==e.state.block()){
            let _=level.remove_block(pos,false);
            level.play_sound("minecraft:entity.item.pickup",[f64::from(pos[0])+0.5,f64::from(pos[1])+0.5,f64::from(pos[2])+0.5],4,0.45,0.8);
        }Flow::Cancel
    }
    fn set_placed_by(&self,h:&mut dyn ServerHost,e:&mut SetPlacedByEvent<'_>){if let Some(o)=e.placer{remember(&self.active,h,e.level,e.pos,self.kind,o);}}
}
impl ObsidianBlocks{
    pub fn register(&self,r:&mut dyn Registrar){for (kind,id) in IDS.iter().enumerate(){let key=r.block_key(id);r.block_part(key,Temporary{kind,active:self.active.clone()});}}
    pub fn reset(&self){if let Ok(mut a)=self.active.lock(){a.clear();}if let Ok(mut w)=self.watch.lock(){*w=(0,0);}}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if matches!(e.kind,"annoying_villagers_nclr:obsidian_skill_projectile"|"annoying_villagers_nclr:dark_obsidian_pillar_projectile"){if let Ok(mut w)=self.watch.lock(){w.1=w.0+400;}}}
    pub fn hears(&self)->bool{self.watch.lock().is_ok_and(|w|w.1>w.0)}
    pub fn impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>){
        let r=match e.kind{"annoying_villagers_nclr:obsidian_skill_projectile"=>2,"annoying_villagers_nclr:dark_obsidian_pillar_projectile"=>3,_=>return,};
        if e.entity.is_some(){return;}let Some(o)=h.entity(e.owner).filter(|x|x.is_alive(h)==Some(true))else{return;};let Some(l)=o.level(h)else{return;};
        let p:[i32;3]=std::array::from_fn(|i|e.block[i].saturating_add(e.face[i]));let Some(old)=l.block_state(h,p)else{return;};
        if h.block_states().name(old.block()).ok()!=Some("minecraft:air")||!l.is_loaded(h,p){return;}
        let Some(k)=h.block_key(IDS[r])else{return;};let Ok(state)=BlockState::of(&h.block_states(),k,&[])else{return;};
        if l.set_block(h,p,state,BlockUpdateFlags::NEIGHBORS|BlockUpdateFlags::CLIENTS).ok()==Some(true){remember(&self.active,h,l,p,r,o);}
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64,stun:&super::rig_stun::Stuns){
        if let Ok(mut w)=self.watch.lock(){w.0=tick;}
        if tick%5!=0{return;}
        let active=self.active.lock().map(|v|v.clone()).unwrap_or_default();let mut keep=Vec::new();let mut hurt=std::collections::HashSet::new();
        for b in active{
            let Some(now)=b.level.game_time(h)else{continue;};if now>=b.until{continue;}
            if !b.level.block_state(h,b.pos).is_some_and(|s|h.block_states().name(s.block()).ok()==Some(IDS[b.kind])){continue;}
            let Some(o)=h.entity(b.owner.id).filter(|e|e.known_uuid(h)==Some(b.owner.uuid)&&e.is_alive(h)==Some(true)&&e.level(h)==Some(b.level))else{continue;};
            let p=b.pos.map(f64::from);let owner_player=super::kind_of(h,o).as_deref()==Some("minecraft:player");
            // One hit per victim per sweep, and at most 16 across all placed blocks.
            if let Some(es)=b.level.entities_in(h,p,[p[0]+1.,p[1]+1.,p[2]+1.]){for t in es.into_iter().take(8){
                if hurt.len()>=16||t.id()==o.id()||!super::skills::safe_target(h,t)||super::friends(h,o,t)||owner_player&&super::kind_of(h,t).as_deref()==Some("minecraft:player")||t.level(h)!=Some(b.level)||!t.bounding_box(h).is_some_and(|bb|actual_overlap(bb,b.pos))||!hurt.insert(t.id()){continue;}
                // The source charges escape BEFORE custom hurt, including a blocked contact.
                // Keep the existing hostile, owner and per-sweep budgets; verify physical overlap.
                stun.obsidian_contact(h,t,tick);
                if t.hurt(h,if owner_player{"minecraft:player_attack"}else{"minecraft:mob_attack"},1.,Some(o),Some(o))==Some(true){super::story::effect(h,t,"minecraft:slowness",20,2);}
            }}keep.push(b);
        }
        if let Ok(mut a)=self.active.lock(){*a=keep;}
    }
}
#[cfg(test)]mod tests{use super::*;#[test]fn source_lifetime_and_six_roles(){assert_eq!(LIFE,25);assert_eq!(IDS.len(),6);assert_ne!(IDS[0],"minecraft:obsidian");}}

#[cfg(test)]#[test]fn escape_charge_requires_actual_block_overlap(){
 assert!(actual_overlap([[0.5,0.,0.],[1.2,1.8,0.9]],[1,0,0]));
 assert!(!actual_overlap([[0.,0.,0.],[1.,1.,1.]],[1,0,0]));
 assert!(!actual_overlap([[1.01,2.,0.],[1.2,3.,1.]],[1,0,0]));
 assert!(!actual_overlap([[f64::NAN,0.,0.],[2.,1.,1.]],[1,0,0]));
}
