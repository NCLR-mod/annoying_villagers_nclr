//! Independent survival encounter inspired by the public red-signal demonstration.
//! Summoned villagers keep the Guard faction, so this is a challenge, not a tame army.
use mod_api::*;
use std::sync::Mutex;
const SIGNAL: &str = "annoying_villagers_nclr:villager_signal_flare";
const DISASTER:&str="annoying_villagers_nclr:disaster_token";
const GREEN: &str = "annoying_villagers_nclr:green_villager_knight";
const MAX_NEARBY: usize = 6;
const MAX_SQUAD: usize = 3;
const MAX_QUERY: usize = 256;
const COOLDOWN_TICKS: i32 = 20 * 60;

fn squad_limit(existing: usize) -> usize { MAX_NEARBY.saturating_sub(existing).min(MAX_SQUAD) }
fn candidate_columns(at: [f64; 3]) -> [[f64; 3]; 8] {
    let x = at[0].floor() + 0.5;
    let y = at[1].floor();
    let z = at[2].floor() + 0.5;
    [(4.,0.),(-4.,0.),(0.,4.),(0.,-4.),(4.,4.),(-4.,4.),(4.,-4.),(-4.,-4.)]
        .map(|(dx,dz)| [x+dx,y,z+dz])
}
pub(super) fn safe_column(h: &dyn ServerHost, level: LevelRef, column: [f64; 3]) -> Option<[f64; 3]> {
    for dy in [0., 1., -1., 2., -2.] {
        let at = [column[0], column[1] + dy, column[2]];
        if !super::story::safe_spot(h, level, at) { continue; }
        let feet=at.map(|v|v.floor() as i32);
        let head=[feet[0],feet[1]+1,feet[2]];
        if ![feet,head].into_iter().all(|p| level.fluid_state(h,p).is_some_and(|f|f.is_empty())) { continue; }
        let floor=[feet[0],feet[1]-1,feet[2]];
        if !level.block(h,floor).is_some_and(|b|!matches!(b.id(h).as_str(),"minecraft:magma_block"|"minecraft:cactus"|"minecraft:campfire"|"minecraft:soul_campfire")) {continue;}
        if !level.entities_in(h,[at[0]-0.5,at[1],at[2]-0.5],[at[0]+0.5,at[1]+1.9,at[2]+0.5])
            .is_some_and(|near|near.into_iter().all(|e|h.living(e).is_none())) { continue; }
        return Some(at);
    }
    None
}

// Independent adaptation of the public Bedrock disaster-token description.
// The pinned engine genuinely converts Bad Omen into a 600-tick Raid Omen
// inside an occupied village. Let the native raid manager own the raid.
fn disaster(h:&mut dyn ServerHost,event:&mut RightClickItemEvent<'_>)->Flow{
    let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player)else{return Flow::Cancel;};
    let (Some(mode),Some(level),Some(pos),Some(l))=(p.game_mode(h),p.level(h),p.entity().block_position(h),h.living(p.entity()))else{return Flow::Cancel;};
    if mode==GameMode::Spectator||p.entity().is_alive(h)!=Some(true)||p.has_item_cooldown(h,DISASTER)==Some(true){return Flow::Cancel;}
    if !matches!(level.game_rule(h,"minecraft:raids"),Ok(Some(GameRuleValue::Bool(true))))
        ||matches!(level.difficulty(h),None|Some("peaceful"|"minecraft:peaceful"))
        ||level.is_village(h,pos)!=Ok(true){
        let _=p.action_bar(h,Text::literal("灾厄令牌只能在允许袭击的村庄内使用"));return Flow::Cancel;
    }
    if level.raid_at(h,pos).is_some_and(|r|r.is_active(h)){
        let _=p.action_bar(h,Text::literal("此村庄已有袭击"));return Flow::Cancel;
    }
    let (Some(bad),Some(raid))=(h.effect_key("minecraft:bad_omen"),h.effect_key("minecraft:raid_omen"))else{return Flow::Cancel;};
    if l.effect(h,bad).is_some()||l.effect(h,raid).is_some(){let _=p.action_bar(h,Text::literal("你已处于不祥之兆或袭击之兆"));return Flow::Cancel;}
    let slot=if event.click.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};
    let Some(held)=l.equipment(h,slot).filter(|s|s.item().id(h)==DISASTER&&s==event.click.stack)else{return Flow::Cancel;};
    let consume=mode!=GameMode::Creative;
    if consume{
        let left=if held.count()==1{Some(None)}else{let mut stack=held.clone();stack.set_count(held.count()-1).ok().map(|_|Some(stack))};
        let Some(left)=left else{return Flow::Cancel;};
        if l.set_equipment(h,slot,left).ok()!=Some(true){return Flow::Cancel;}
    }
    if !l.add_effect(h,&ActiveEffect::new(bad,12000,0,false,true,true)){
        let returned=if consume{let mut refund=held;refund.set_count(1).is_ok()&&p.give_stack(h,refund).is_ok()}else{true};
        let _=p.action_bar(h,Text::literal(if returned{"触发袭击失败，令牌未损失"}else{"触发袭击失败，未能返还令牌"}));return Flow::Cancel;
    }
    let _=p.set_item_cooldown(h,DISASTER,600);l.swing(h,event.click.hand,true);
    let _=p.action_bar(h,Text::literal("灾厄令牌已触发不祥之兆，约 30 秒后由原版开始袭击"));
    *event.cancellation_result=InteractionResult::SuccessServer;
    Flow::Cancel
}

#[derive(Default)]
pub struct Reinforcements { smoke: Mutex<Option<ParticleKey>> }
impl Reinforcements {
    pub fn register(&self,r: &mut dyn Registrar) {
        if let Ok(mut key)=self.smoke.lock() {*key=Some(r.particle_key("minecraft:smoke"));}
    }
    pub fn click(&self,side: &mut HostSide,event: &mut RightClickItemEvent<'_>) -> Option<Flow> {
        let HostSide::Server(h)=side else{return None};
        let h=&mut **h;
        if event.click.stack.item().id(h)==DISASTER{return Some(disaster(h,event));}
        if event.click.stack.item().id(h)!=SIGNAL{return None;}
        let p=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player)?;
        let mode=p.game_mode(h)?;
        if mode==GameMode::Spectator || p.has_item_cooldown(h,SIGNAL)==Some(true){return Some(Flow::Cancel);}
        let e=p.entity();
        let (Some(l),Some(level),Some(at))=(h.living(e),e.level(h),e.position(h)) else{return Some(Flow::Cancel)};
        if e.is_alive(h)!=Some(true){return Some(Flow::Cancel);}
        // Respect Peaceful and avoid flooding crowded battlefields. Do not load chunks.
        if matches!(level.difficulty(h),Some("peaceful"|"minecraft:peaceful")){
            let _=p.action_bar(h,Text::literal("和平难度下无法召集战斗小队"));return Some(Flow::Cancel);
        }
        let Some(entities)=level.entities_in(h,[at[0]-20.,at[1]-10.,at[2]-20.],[at[0]+20.,at[1]+10.,at[2]+20.]) else{return Some(Flow::Cancel)};
        if entities.len()>MAX_QUERY {let _=p.action_bar(h,Text::literal("附近生物过多，无法安全召集"));return Some(Flow::Cancel);}
        let nearby=entities.into_iter().filter(|v|v.is_alive(h)==Some(true)&&matches!(super::kind_of(h,*v).as_deref(),Some(GREEN|super::bedrock_extras::ARCHER))).count();
        let limit=squad_limit(nearby);
        if limit==0 {let _=p.action_bar(h,Text::literal("附近绿村骑已达上限"));return Some(Flow::Cancel);}
        let sites:Vec<_>=candidate_columns(at).into_iter().filter_map(|column|safe_column(h,level,column)).take(limit).collect();
        if sites.is_empty(){let _=p.action_bar(h,Text::literal("请在开阔、干燥的地面使用信号弹"));return Some(Flow::Cancel);}
        let slot=if event.click.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};
        let Some(stack)=l.equipment(h,slot)else{return Some(Flow::Cancel)};
        if stack.item().id(h)!=SIGNAL||stack.count()==0{return Some(Flow::Cancel);}
        if mode!=GameMode::Creative{
            let remaining=if stack.count()==1{None}else{let mut left=stack.clone();if left.set_count(stack.count()-1).is_err(){return Some(Flow::Cancel)}Some(left)};
            if l.set_equipment(h,slot,remaining).ok()!=Some(true){return Some(Flow::Cancel);}
        }
        let mut spawned=0;
        for (i,site) in sites.into_iter().enumerate(){
            if level.spawn_mob(h,super::bedrock_extras::squad_member(i),site,SpawnReason::Reinforcement).is_some(){spawned+=1;}
        }
        if spawned==0{
            // Refund exactly the consumed item, never overwrite a hand that an
            // intervening spawn callback may have changed. /give handles overflow.
            let mut refunded=mode==GameMode::Creative;
            if mode!=GameMode::Creative{
                let mut refund=stack;
                if refund.set_count(1).is_ok(){
                    refunded=p.give_stack(h,refund.clone()).is_ok() || level.spawn_item(h,at[0],at[1],at[2],refund,10).ok().flatten().is_some();
                }
            }
            let _=p.action_bar(h,Text::literal(if refunded{"召集失败，信号弹已返还"}else{"召集失败，未能返还信号弹"}));return Some(Flow::Cancel);
        }
        let _=p.set_item_cooldown(h,SIGNAL,COOLDOWN_TICKS);
        let _=level.play_sound(h,"minecraft:entity.firework_rocket.launch",at,SoundSource::Players,1.,1.);
        let key=self.smoke.lock().ok().and_then(|k|*k);
        if let Some(key)=key{let _=level.send_particles(h,&ParticleOptions::simple(key),None,[at[0],at[1]+2.,at[2]],[0.3,1.4,0.3],0.06,32);}
        l.swing(h,event.click.hand,true);
        let _=p.action_bar(h,Text::literal(format!("绿村骑小队：{spawned} 名！注意阵营敌对关系")));
        *event.cancellation_result=InteractionResult::SuccessServer;
        Some(Flow::Cancel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn squad_is_bounded(){assert_eq!(squad_limit(0),3);assert_eq!(squad_limit(4),2);assert_eq!(squad_limit(5),1);assert_eq!(squad_limit(6),0);assert_eq!(squad_limit(999),0);}
    #[test] fn squad_spreads_away_from_player(){let at=[12.8,64.2,-4.8];let points=candidate_columns(at);for (i,p) in points.iter().enumerate(){assert!(super::super::dist2(at,*p)>=9.); for q in points.iter().skip(i+1){assert!(super::super::dist2(*p,*q)>=16.);}}}
}
