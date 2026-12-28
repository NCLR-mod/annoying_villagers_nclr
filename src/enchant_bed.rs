//! The original item places a two-block-long, one-anchor enchant bed. Using
//! its actual block pays one level and changes the player's native forced
//! respawn point. The original EnchantBedDeathEvent consumes the paid
//! effect on an attacker-caused death, reviving once and returning the player.
use mod_api::*;
const ITEM:&str="annoying_villagers_nclr:enchant_bed_item";
const BED:&str="annoying_villagers_nclr:enchant_bed";
const EFFECT:&str="annoying_villagers_nclr:enchant_bed_effect";
fn facing(yaw:f32)->(&'static str,[i32;3]){
    // Native horizontal direction opposite the player's facing; the original
    // NORTH bed's second half extends south, and similarly for the other sides.
    match (yaw/90.).round().rem_euclid(4.)as i32{0=>("north",[0,0,1]),1=>("east",[-1,0,0]),2=>("south",[0,0,-1]),_=>("west",[1,0,0])}
}
fn air(h:&dyn ServerHost,l:LevelRef,p:[i32;3])->bool{l.is_loaded(h,p)&&l.block_state(h,p).is_some_and(|s|h.block_states().name(s.block()).ok()==Some("minecraft:air"))}
fn restore_item(h:&mut dyn ServerHost,p:PlayerRef,slot:u32,original:ItemStack){
    // The inventory write was refused or placement failed. Return the exact
    // original item, never a newly constructed default replacement.
    if p.inventory_slots(h).is_some_and(|v|!v.iter().any(|(n,_)|*n==slot))&&p.set_inventory_slot(h,slot,Some(original.clone())).is_ok(){return;}
    let _=p.give_stack(h,original);
}
pub fn place(side:&mut HostSide,event:&mut RightClickBlockEvent<'_>)->Option<Flow>{
    let HostSide::Server(h)=side else{return None;};let h=&mut **h;let clicked=event.click.stack.filter(|s|s.item().id(h)==ITEM)?;
    let p=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player)?;let e=p.entity();
    let (Some(level),Some([yaw,_]),Some(mode))=(p.level(h),e.rotation(h),p.game_mode(h))else{return Some(Flow::Cancel);};
    if !matches!(mode,GameMode::Survival|GameMode::Creative)||!yaw.is_finite()||p.may_build(h)!=Some(true){return Some(Flow::Cancel);}
    let pos=[event.click.pos[0],event.click.pos[1].saturating_add(1),event.click.pos[2]];let (f,off)=facing(yaw);let end=[pos[0]+off[0],pos[1],pos[2]+off[2]];
    for q in [pos,end]{
        if !air(h,level,q)||p.may_interact(h,q)!=Some(true)||p.may_use_item_at(h,q,BlockFace::Up,clicked)!=Some(true){let _=p.action_bar(h,Text::literal("附魔床需要两格安全空地"));return Some(Flow::Cancel);}
        let p0=q.map(f64::from);if level.has_collisions(h,[p0[0]+0.1,p0[1]-0.25,p0[2]+0.1,p0[0]+0.9,p0[1],p0[2]+0.9])!=Some(true){let _=p.action_bar(h,Text::literal("附魔床需要坚实地面"));return Some(Flow::Cancel);}
        if level.entities_in(h,p0,[p0[0]+1.,p0[1]+0.6,p0[2]+1.]).is_some_and(|v|v.into_iter().any(|a|h.living(a).is_some()&&a.is_alive(h)==Some(true))){return Some(Flow::Cancel);}
    }
    let Some(key)=h.block_key(BED)else{return Some(Flow::Cancel);};let Ok(state)=BlockState::of(&h.block_states(),key,&[]).and_then(|s|s.with(&h.block_states(),"facing",f))else{return Some(Flow::Cancel);};
    let slot=if event.click.hand==Hand::Off{40}else{p.selected_slot(h)? as u32};
    let Some(actual)=p.inventory_slots(h).and_then(|v|v.into_iter().find(|(n,s)|*n==slot&&s==clicked).map(|(_,s)|s))else{return Some(Flow::Cancel);};
    if actual.count()!=1{return Some(Flow::Cancel);}
    let consume=mode!=GameMode::Creative;
    if consume&&p.set_inventory_slot(h,slot,None).is_err(){return Some(Flow::Cancel);}
    if p.place_block(h,level,pos,state,true).is_err(){if consume{restore_item(h,p,slot,actual);}return Some(Flow::Cancel);}
    let at=pos.map(|n|f64::from(n)+0.5);let _=level.play_sound(h,"minecraft:block.wood.place",at,SoundSource::Blocks,0.9,1.);
    *event.cancellation_result=InteractionResult::SuccessServer;Some(Flow::Cancel)
}
struct BedPart;
#[mod_api::horizon_part]
impl BlockPart for BedPart{
    fn use_without_item(&self,h:&mut dyn ServerHost,event:&mut UseWithoutItemEvent<'_>)->Option<InteractionResult>{
        let p=h.players().server_players().into_iter().find(|p|p.uuid()==event.click.player)?;let e=p.entity();let (Some(xp),Some(l),Some(dim),Some([yaw,_]),Some(effect))=(p.experience(h),h.living(e),p.dimension(h),e.rotation(h),h.effect_key(EFFECT))else{return Some(InteractionResult::Consume);};
        if !e.is_alive(h).is_some_and(|b|b)||matches!(p.game_mode(h),None|Some(GameMode::Spectator)){return Some(InteractionResult::Consume);}
        if l.effect(h,effect).is_some(){let _=p.action_bar(h,Text::literal("本次生命已使用附魔床"));return Some(InteractionResult::Consume);}
        if xp.level<2{let _=p.action_bar(h,Text::literal("使用附魔床需要至少2级经验"));return Some(InteractionResult::Consume);}
        let Some(old)=p.respawn_config(h)else{return Some(InteractionResult::Consume);};let Ok(dimension)=Identifier::parse(&dim.to_string())else{return Some(InteractionResult::Consume);};
        let pos=event.click.pos;let new=PlayerRespawnConfig{position:GlobalPos::new(dimension,BlockPos::new(pos[0],pos[1],pos[2])),yaw,forced:true};
        if !p.set_respawn_config(h,Some(new)){return Some(InteractionResult::Consume);}
        if !p.set_experience_levels(h,xp.level-1){let _=p.set_respawn_config(h,old);return Some(InteractionResult::Consume);}
        if !l.add_effect(h,&ActiveEffect::new(effect,-1,0,false,false,false)){let _=p.set_experience_levels(h,xp.level);let _=p.set_respawn_config(h,old);return Some(InteractionResult::Consume);}
        for t in e.tags(h).unwrap_or_default().iter().filter(|t|t.starts_with("av_bed@")){let _=e.remove_tag(h,t);}
        let _=p.action_bar(h,Text::literal("附魔床已重设重生点 · 经验等级 -1"));Some(InteractionResult::SuccessServer)
    }
}
// Source uses the respawn block, one block above it, in the player's
// current dimension. Prefer the center and check loaded collision boxes.
fn death_destination(h:&dyn ServerHost,p:PlayerRef,e:EntityRef)->Option<[f64;3]>{
    let level=e.level(h)?;let dim=p.dimension(h)?.to_string();
    let pos=p.respawn_config(h).flatten().filter(|r|r.position.dimension().to_string()==dim).map(|r|{let q=r.position.pos();[q.x,q.y,q.z]}).or_else(||level.respawn_data(h).map(|r|r.pos))?;
    let at=[f64::from(pos[0])+0.5,f64::from(pos[1])+1.,f64::from(pos[2])+0.5];
    if !level.is_loaded(h,at.map(|v|v.floor()as i32)){return Some(at)} // Native teleport requests the destination chunks.
    for dy in [0.,1.,2.,-1.]{for (dx,dz) in [(0.,0.),(1.,0.),(-1.,0.),(0.,1.),(0.,-1.)]{let q=[at[0]+dx,at[1]+dy,at[2]+dz];
        if level.is_loaded(h,q.map(|v|v.floor()as i32))&&level.has_collisions(h,[q[0]-0.31,q[1],q[2]-0.31,q[0]+0.31,q[1]+1.85,q[2]+0.31])==Some(false)
          &&level.fluid_state(h,q.map(|v|v.floor()as i32)).is_some_and(|f|f.is_empty())&&level.has_collisions(h,[q[0]-0.3,q[1]-0.65,q[2]-0.3,q[0]+0.3,q[1],q[2]+0.3])==Some(true){return Some(q)}
    }}None
}
fn eligible(cancelled:bool,causing:i32,kind:&str)->bool{!cancelled&&causing!=0&&!matches!(kind,"minecraft:generic_kill"|"minecraft:out_of_world")}
pub fn save(h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>)->Option<Flow>{
    if !eligible(event.cancelled,event.source.causing,event.source.damage_type){return None}
    let _attacker=h.entity(event.source.causing as u32)?;
    let e=h.entity(event.entity)?;let l=h.living(e)?;let key=h.effect_key(EFFECT)?;
    if l.effect(h,key).is_none(){return None}
    let player=h.players().server_players().into_iter().find(|p|p.entity().id()==e.id());
    let destination=player.and_then(|p|death_destination(h,p,e));
    if !l.remove_effect(h,key){return None}
    if !l.set_health(h,20.){let _=l.add_effect(h,&ActiveEffect::new(key,-1,0,false,false,false));return None}
    for t in e.tags(h).unwrap_or_default().iter().filter(|t|t.starts_with("av_bed@")){let _=e.remove_tag(h,t);}
    if let Some(p)=player{
        if let Some(menu)=p.container_menu(h){let _=menu.close_container(h);}
        if let Some(at)=destination{let _=e.teleport_to(h,at,None);}
        let _=e.reset_fall_distance(h);
        let _=p.action_bar(h,Text::literal("附魔床救了你一次！再次使用可重新保护。"));
    }
    Some(Flow::Cancel)
}
pub fn register(r:&mut dyn Registrar){let key=r.block_key(BED);r.block_part(key,BedPart);}
#[cfg(test)]mod tests{use super::*;
#[test]fn death_effect_requires_attacker(){assert!(eligible(false,42,"minecraft:mob_attack"));assert!(!eligible(false,0,"minecraft:fall"));assert!(!eligible(false,42,"minecraft:generic_kill"));assert!(!eligible(true,42,"minecraft:mob_attack"));}
#[test]fn bed_direction_and_two_cell_extension(){assert_eq!(facing(0.),("north",[0,0,1]));assert_eq!(facing(90.),("east",[-1,0,0]));assert_eq!(facing(180.),("south",[0,0,-1]));assert_eq!(facing(-90.),("west",[1,0,0]));}}
