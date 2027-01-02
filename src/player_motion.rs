 //! Bounded, presentation-only first-person motion layered on NCLR's existing
 //! native swing/equip/use pose. No input, attack, camera or world mutation.
use mod_api::{ArmSide, ClientHost, Flow, Hand, MainHand, PartTransform, RenderHandEvent};
use std::sync::{Mutex,atomic::{AtomicBool,Ordering}};

#[derive(Clone,Copy,Debug,Default)]
struct Motion { shift:[f32;3], angle:[f32;3] }
impl Motion {
    fn toward(self, other:Self, weight:f32)->Self {
        Self { shift:std::array::from_fn(|i|self.shift[i]+(other.shift[i]-self.shift[i])*weight),
            angle:std::array::from_fn(|i|self.angle[i]+(other.angle[i]-self.angle[i])*weight) }
    }
    fn transform(self)->PartTransform {
        let mut t=PartTransform::IDENTITY;
        t.translation=self.shift;t.rotation=self.angle;t
    }
}
#[derive(Clone,Copy)]
struct Frame { speed:f32, vertical:f32, strafe:f32, swing:f32, equip:f32,
    ground:bool, sprint:bool, sneak:bool, guard:bool, mining:f32 }
impl Frame {
    fn finite(self)->bool {
        [self.speed,self.vertical,self.strafe,self.swing,self.equip,self.mining].into_iter().all(f32::is_finite)
    }
}
#[derive(Clone,Copy)]
struct Track { owner:u128, entity:i32, item:u32, side:ArmSide, last:u64, phase:f32,
    pace:f32, pose:Motion }
impl Track {
    fn new(owner:u128,entity:i32,item:u32,side:ArmSide,now:u64)->Self {
        Self{owner,entity,item,side,last:now,phase:0.,pace:0.,pose:Motion::default()}
    }
    fn same(&self,owner:u128,entity:i32,item:u32,side:ArmSide,now:u64)->bool {
        self.owner==owner && self.entity==entity && self.item==item && self.side==side &&
        now>=self.last && now-self.last<=250
    }
    fn update(&mut self,f:Frame,now:u64)->Motion {
        if !f.finite(){return Motion::default()}
        let dt=now.saturating_sub(self.last).min(50) as f32/1000.;
        self.last=now;
        let pace=if f.ground {(f.speed/0.23).clamp(0.,1.)}else{0.};
        self.pace+=(pace-self.pace)*(1.-(-dt*12.).exp());
        self.phase=(self.phase+dt*(5.+self.pace*7.)).rem_euclid(std::f32::consts::TAU);
        let target=target(f,self.phase,self.pace,self.side);
        self.pose=self.pose.toward(target,1.-(-dt*21.).exp());
        self.pose
    }
}
fn visual_kind(id:&str)->bool {
    super::universal_guard::weapon(id) || id=="minecraft:shield" ||
    (id.starts_with("minecraft:") &&
    ["_pickaxe","_shovel","_hoe"].iter().any(|suffix|id.ends_with(suffix)))
}
fn side(hand:Hand,main:MainHand)->ArmSide {
    if (hand==Hand::Main)==(main==MainHand::Right){ArmSide::Right}else{ArmSide::Left}
}
fn target(f:Frame,phase:f32,pace:f32,side:ArmSide)->Motion {
    let sign=if side==ArmSide::Left {-1.} else {1.};
    // Keep the vanilla swing timing. The added recoil eases in/out and is
    // deliberately small, never a second full swing or camera rotation.
    let swing=(std::f32::consts::PI*f.swing.clamp(0.,1.)).sin().max(0.);
    let stride=if f.sneak {0.30}else if f.sprint {1.0}else{0.58};
    let walk=pace*stride*(1.-0.85*swing)*(if f.guard {0.1}else{1.});
    let gait=phase.sin()*walk;
    let bob=(phase*2.).cos()*walk;
    let air=if f.ground {0.}else{f.vertical.clamp(-0.40,0.40)};
    let guard=if f.guard {1.}else{0.};
    let mine=f.mining.clamp(0.,1.)*swing;
    let fade=1.-f.equip.clamp(0.,1.);
    let strafe=f.strafe.clamp(-1.,1.)*walk;
    Motion {
        shift:[(sign*(0.026*gait+0.044*guard)+0.018*strafe)*fade,
            (-0.016*bob-0.035*walk-0.038*swing-0.04*guard-0.05*air-0.012*mine)*fade,
            (-0.026*walk-0.024*swing-0.035*guard)*fade],
        angle:[(3.7*walk+2.9*bob+4.0*swing-4.0*guard-6.*air)*fade,
            (sign*(3.5*gait+3.*swing+2.*guard))*fade,
            (sign*(3.5*gait+1.8*strafe+6.*swing+3.*guard))*fade]
    }
}
#[derive(Default)]
pub struct PlayerMotion {
    tracks:Mutex<[Option<Track>;2]>,
    // YSM supplies its own arms and item pose; avoid changing either.
    ysm_loaded:AtomicBool,
}
impl PlayerMotion {
    pub fn register(&self,context:&mod_api::RegistrationContext){
        self.ysm_loaded.store(context.mods().get("ysm").is_some(),Ordering::Relaxed);
    }
    pub fn enabled(&self)->bool{!self.ysm_loaded.load(Ordering::Relaxed)}
    pub fn clear(&self){if let Ok(mut s)=self.tracks.lock(){*s=[None,None];}}
    pub fn render(&self,host:&dyn ClientHost,event:&mut RenderHandEvent<'_,'_>)->Flow {
        let r=&mut event.render;
        let index=if r.hand==Hand::Main {0}else{1};
        let Some(player)=host.local_player() else {self.clear();return Flow::Continue};
        if self.ysm_loaded.load(Ordering::Relaxed) || player.uuid()!=r.player ||
           r.translation!=[0.;3] || r.rotation!=[0.;3] || r.scale!=1. ||
           !r.arm.is_identity() || !r.item.is_identity() {
            self.clear();return Flow::Continue
        }
        let Some(main)=player.entity().main_arm(host) else {self.clear();return Flow::Continue};
        let physical=side(r.hand,main);
        let held=r.stack.filter(|s|s.count()>0);
        let id=held.map(|s|s.item().id(host));
        let supported=id.as_deref().is_some_and(visual_kind) || (held.is_none() && r.hand==Hand::Main);
        if !supported || (r.using_item && !id.as_deref().is_some_and(|id|id=="minecraft:shield"||super::universal_guard::weapon(id))) {
            if let Ok(mut s)=self.tracks.lock(){s[index]=None}
            return Flow::Continue
        }
        // The native map renderer is a special two-handed pose. Do not add arms
        // to it (or to bows, food, crossbows, or other unsupported held items).
        let Some(living)=host.living(player.entity()) else {self.clear();return Flow::Continue};
        if [mod_api::EquipmentSlot::MainHand,mod_api::EquipmentSlot::OffHand].into_iter().any(|slot|
            living.equipment(host,slot).is_some_and(|s|s.item().id(host)=="minecraft:filled_map")) {
            self.clear();return Flow::Continue
        }
        let f=Frame{speed:r.velocity[0].hypot(r.velocity[2]) as f32,vertical:r.velocity[1] as f32,
            strafe:r.move_input[1],swing:r.swing,equip:r.equip,ground:r.on_ground,
            sprint:r.sprinting,sneak:r.sneaking,guard:r.using_item,mining:r.mining_progress};
        if !f.finite(){self.clear();return Flow::Continue}
        let now=host.millis();
        // Store just a stable hash of the registry id, two fixed slots, no
        // geometry or animation allocation and no history growing per frame.
        let key=id.as_deref().map_or(0,|id|id.bytes().fold(2166136261u32,|a,b|(a^b as u32).wrapping_mul(16777619)));
        let motion={
            let Ok(mut tracks)=self.tracks.lock() else{return Flow::Continue};
            if !tracks[index].is_some_and(|t|t.same(r.player,r.player_entity_id,key,physical,now)) {
                tracks[index]=Some(Track::new(r.player,r.player_entity_id,key,physical,now));
            }
            tracks[index].as_mut().unwrap().update(f,now)
        };
        let transform=motion.transform();
        if held.is_none(){r.arm=transform;}
        else {
            r.item=transform;
            // Native skin and width. The API refuses duplicate sides, maps,
            // invisible players and hidden hands. Never manually draw a second
            // model or change camera transforms; the native arm retains swing.
            let _=event.draw.draw_local_player_arm(physical,transform);
        }
        Flow::Continue
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn frame()->Frame{Frame{speed:0.23,vertical:0.,strafe:0.,swing:0.,equip:0.,ground:true,sprint:false,sneak:false,guard:false,mining:0.}}
    #[test]fn handedness(){assert_eq!(side(Hand::Main,MainHand::Left),ArmSide::Left);assert_eq!(side(Hand::Off,MainHand::Left),ArmSide::Right);assert_eq!(side(Hand::Main,MainHand::Right),ArmSide::Right);}
    #[test]fn bounded_mirrored_motion(){
        for sprint in [false,true]{for sneak in [false,true]{for guard in [false,true]{for ground in [false,true]{
            for i in 0..=100{let mut f=frame();f.sprint=sprint;f.sneak=sneak;f.guard=guard;f.ground=ground;f.swing=i as f32/100.;f.vertical=-0.7;f.strafe=0.;
                let l=target(f,i as f32/10.,1.,ArmSide::Left);let r=target(f,i as f32/10.,1.,ArmSide::Right);
                assert!(r.shift.iter().all(|v|v.is_finite()&&v.abs()<0.2));assert!(r.angle.iter().all(|v|v.is_finite()&&v.abs()<20.));
                assert_eq!(l.shift[0],-r.shift[0]);assert_eq!(l.shift[1],r.shift[1]);assert_eq!(l.angle[2],-r.angle[2]);
            }
        }}}}
    }
    #[test]fn smooth_transition_and_frame_rate(){
        let mut a=Track::new(1,2,3,ArmSide::Right,0);let mut b=a;
        for t in (5..=500).step_by(5){a.update(frame(),t);}
        for t in (20..=500).step_by(20){b.update(frame(),t);}
        assert!((a.pose.shift[1]-b.pose.shift[1]).abs()<0.012);
        let previous=a.pose.shift;let mut f=frame();f.speed=0.;
        let current=a.update(f,505);assert!((current.shift[1]-previous[1]).abs()<0.015);
        for t in (510..=1500).step_by(5){a.update(f,t);}
        assert!(a.pose.shift.iter().all(|v|v.abs()<0.0005));
    }
    #[test]fn stale_or_different_track_reset(){let a=Track::new(1,2,3,ArmSide::Right,100);assert!(a.same(1,2,3,ArmSide::Right,120));assert!(!a.same(2,2,3,ArmSide::Right,120));assert!(!a.same(1,3,3,ArmSide::Right,120));assert!(!a.same(1,2,4,ArmSide::Right,120));assert!(!a.same(1,2,3,ArmSide::Left,120));assert!(!a.same(1,2,3,ArmSide::Right,351));assert!(!a.same(1,2,3,ArmSide::Right,99));}
    #[test]fn unsupported_items_keep_vanilla(){for id in ["minecraft:bow","minecraft:filled_map","minecraft:apple","minecraft:crossbow","minecraft:trident","minecraft:torch"]{assert!(!visual_kind(id));}assert!(visual_kind("minecraft:diamond_sword"));assert!(visual_kind("minecraft:iron_pickaxe"));assert!(visual_kind("minecraft:shield"));}
    #[test]fn equip_and_nonfinite(){let mut f=frame();f.equip=1.;assert!(target(f,1.,1.,ArmSide::Right).transform().is_identity());f.speed=f32::NAN;let mut t=Track::new(1,2,3,ArmSide::Right,0);assert!(t.update(f,10).transform().is_identity());}
}
