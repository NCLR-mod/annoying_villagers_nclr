//! The pinned Horizon engine saves the actual ammunition in native arrow NBT
//! `item` (AbstractArrow pickup stack). Use its verified identity, not bow
//! enchantments or a shooter whitelist, to distinguish the original special
//! arrows. Native ammo selection, consumption, crossbows and pickup stay intact.
use mod_api::*;
use std::{collections::{HashMap,VecDeque},sync::Mutex};
pub const ITEM:&str="annoying_villagers_nclr:enchanted_arrow";
const MAX:usize=128;
const COLORS:[[f32;4];6]=[[0.74,0.28,1.,1.],[0.19,0.78,1.,1.],[1.,0.34,0.3,1.],[0.36,1.,0.5,1.],[1.,0.86,0.22,1.],[0.94,0.52,1.,1.]];
fn arrow(k:&str)->bool{matches!(k,"minecraft:arrow"|"minecraft:spectral_arrow")}
pub fn protected(k:&str)->bool{matches!(k,
    "annoying_villagers_nclr:null"|"annoying_villagers_nclr:shadow_herobrine"|"annoying_villagers_nclr:glaive_herobrine"|"annoying_villagers_nclr:reaper_herobrine"|"annoying_villagers_nclr:swordsman_herobrine"|"annoying_villagers_nclr:sledgehammer_herobrine"|"annoying_villagers_nclr:aegis_herobrine"|"annoying_villagers_nclr:armored_herobrine"|"annoying_villagers_nclr:herobrine_7"|"annoying_villagers_nclr:herobrine_clone"|"annoying_villagers_nclr:shadow_herobrine_clone")}
fn enchanted(nbt:&Compound)->bool{
    match nbt.get(&"item".into()){
        Some(Tag::Compound(item))=>matches!(item.get(&"id".into()),Some(Tag::String(s)) if s.to_string_lossy()==ITEM),_=>false
    }
}
#[derive(Clone,Copy)]
struct Entry{uuid:u128,expires:u64,color:usize}
#[derive(Default)]
struct Runtime{arrows:HashMap<u32,Entry>,queue:VecDeque<u32>,tick:u64}
#[derive(Default)]
pub struct EnchantedArrows{state:Mutex<Runtime>,particle:Mutex<Option<ParticleKey>>}
impl EnchantedArrows{
    pub fn reset(&self){if let Ok(mut s)=self.state.lock(){*s=Runtime::default();}}
    pub fn register(&self,r:&mut dyn Registrar){if let Ok(mut p)=self.particle.lock(){*p=Some(r.particle_key("minecraft:entity_effect"));}}
    fn queue(&self,id:u32){if let Ok(mut s)=self.state.lock(){if s.queue.len()<MAX&&!s.queue.contains(&id){s.queue.push_back(id);}}}
    pub fn join(&self,e:&EntityJoinLevelEvent<'_>){if arrow(e.kind){self.queue(e.entity);}}
    pub fn shoot(&self,h:&mut dyn ServerHost,e:&EntityShootBowEvent<'_>){if let Some(a)=h.entity(e.projectile){self.classify(h,a);}else{self.queue(e.projectile);}}
    fn classify(&self,h:&mut dyn ServerHost,a:EntityRef)->bool{
        let id=a.id();if !super::kind_of(h,a).is_some_and(|k|arrow(&k)){return false;}
        // NBT is the engine's native AbstractArrow pickup item. Ignore
        // unrelated custom names or ordinary arrows from enchanted bows.
        let special=a.nbt(h).is_some_and(|n|enchanted(&n));let uuid=a.uuid(h);
        if let Ok(mut s)=self.state.lock(){
            if special{if let Some(uuid)=uuid{let now=s.tick;let entry=Entry{uuid,expires:now+1200,color:(uuid as usize)%COLORS.len()};if s.arrows.len()>=MAX&&!s.arrows.contains_key(&id){if let Some(old)=s.arrows.iter().min_by_key(|(_,a)|a.expires).map(|(id,_)|*id){s.arrows.remove(&old);}}s.arrows.insert(id,entry);}}
            else{s.arrows.remove(&id);}
        }special
    }
    pub fn hears(&self)->bool{self.state.lock().is_ok_and(|s|!s.queue.is_empty()||!s.arrows.is_empty())}
    pub fn impact(&self,h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>)->Flow{
        if arrow(e.kind){if let Some(a)=h.entity(e.projectile){let _=self.classify(h,a);}}
        Flow::Continue
    }
    pub fn defend(&self,e:&LivingIncomingDamageEvent<'_>)->Flow{
        if !protected(e.kind)||e.source.damage_type!="minecraft:arrow"{return Flow::Continue;}
        // ProjectileImpact verifies the pickup data immediately before native
        // damage. Ordinary/unknown projectiles cannot bypass source immunity.
        let allowed=e.source.direct>0&&self.state.lock().is_ok_and(|s|s.arrows.get(&(e.source.direct as u32)).is_some_and(|a|a.expires>s.tick));
        if allowed{Flow::Continue}else{Flow::Cancel}
    }
    pub fn tick(&self,h:&mut dyn ServerHost,tick:u64){
        let queue=self.state.lock().map(|mut s|{s.tick=tick;let n=s.queue.len().min(16);s.queue.drain(..n).collect::<Vec<_>>()}).unwrap_or_default();
        for id in queue{if let Some(a)=h.entity(id){let _=self.classify(h,a);}}
        if tick%5!=0{return;}
        let mut entries=self.state.lock().map(|s|s.arrows.iter().map(|(id,a)|(*id,*a)).collect::<Vec<_>>()).unwrap_or_default();entries.sort_by_key(|(id,_)|*id);if !entries.is_empty(){let n=entries.len();entries.rotate_left((tick as usize/5)%n);}
        let mut remove=Vec::new();
        for (i,(id,entry)) in entries.into_iter().enumerate(){
            let Some(a)=h.entity(id).filter(|a|a.known_uuid(h)==Some(entry.uuid)&&super::kind_of(h,*a).is_some_and(|k|arrow(&k)))else{remove.push(id);continue;};
            if entry.expires<=tick{remove.push(id);continue;}
            if i>=24{continue;}
            if let (Some(l),Some(p),Some(key))=(a.level(h),a.position(h),self.particle.lock().ok().and_then(|p|*p)){
                let _=l.send_particles(h,&ParticleOptions::colored(key,COLORS[entry.color]),None,p,[0.09;3],0.01,2);
            }
        }
        if let Ok(mut s)=self.state.lock(){for id in remove{s.arrows.remove(&id);}}
    }
}
#[cfg(test)]mod tests{use super::*;
#[test]fn real_ammunition_only(){let n=Compound::from([("item".into(),Tag::compound([("id",Tag::String(ITEM.into())),("count",Tag::Int(1))]))]);assert!(enchanted(&n));let vanilla=Compound::from([("item".into(),Tag::compound([("id",Tag::String("minecraft:arrow".into()))])),("CustomName".into(),Tag::String(ITEM.into()))]);assert!(!enchanted(&vanilla));assert!(!enchanted(&Compound::new()));}
#[test]fn immunity_uses_source_classes(){assert!(protected("annoying_villagers_nclr:null"));assert!(protected("annoying_villagers_nclr:herobrine_clone"));assert!(!protected("annoying_villagers_nclr:low_herobrine_clone"));assert!(!protected("annoying_villagers_nclr:herobrine_greg"));}}
