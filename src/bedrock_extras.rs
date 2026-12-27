//! Independently balanced additions inspired by the public Bedrock gameplay
//! descriptions. Never change the original Java scout/golem registrations.
use mod_api::*;
pub const COPPER_SCOUT:&str="annoying_villagers_nclr:bedrock_copper_scout";
pub const IRON_SCOUT:&str="annoying_villagers_nclr:bedrock_iron_scout";
pub const ARCHER:&str="annoying_villagers_nclr:bedrock_green_archer";
pub const AXE_GOLEM:&str="annoying_villagers_nclr:bedrock_axe_golem";
pub const BLUE_KNIGHT:&str="annoying_villagers_nclr:bedrock_enchanted_blue_knight";
pub const ENCHANT_GOLEM:&str="annoying_villagers_nclr:bedrock_enchanted_golem";
pub const MAGE:&str="annoying_villagers_nclr:bedrock_illager_mage";
pub const IGNITER:&str="annoying_villagers_nclr:bedrock_illager_igniter";
pub const GUARD:&str="annoying_villagers_nclr:bedrock_illager_guard";
pub const SQUALL:&str="annoying_villagers_nclr:bedrock_squall_golem";
pub fn raider(k:&str)->bool{matches!(k,MAGE|IGNITER|GUARD|SQUALL)}
pub fn golem(k:&str)->bool{matches!(k,AXE_GOLEM|ENCHANT_GOLEM|SQUALL)}
pub fn extra_enemy(k:&str,t:&str)->bool{raider(k)&&matches!(t,"minecraft:villager"|"minecraft:iron_golem"|"minecraft:wandering_trader")}
const CAPTIVE:&str="annoying_villagers_nclr:captive";
const OWNER:&str="av_bedrock_archer_captive_v1_";
pub fn guard(k:&str)->bool{matches!(k,COPPER_SCOUT|IRON_SCOUT|ARCHER|AXE_GOLEM|BLUE_KNIGHT|ENCHANT_GOLEM)}
pub fn scout(k:&str)->bool{matches!(k,COPPER_SCOUT|IRON_SCOUT)}
fn owner_tag(uuid:u128)->String{format!("{OWNER}{uuid:032x}")}
fn parse_owner(tag:&str)->Option<u128>{let s=tag.strip_prefix(OWNER)?;if s.len()!=32{return None}u128::from_str_radix(s,16).ok().filter(|u|*u!=0)}
fn owner(h:&dyn Host,e:EntityRef)->Option<u128>{let tags=e.tags(h)?;let mut owners=tags.iter().filter_map(|t|parse_owner(t));let u=owners.next()?;owners.next().is_none().then_some(u)}
pub fn captive(h:&dyn Host,e:EntityRef)->bool{owner(h,e).is_some()}
pub fn ensure_effect(h:&mut dyn ServerHost,e:EntityRef){if let (Some(l),Some(k))=(h.living(e),h.effect_key(CAPTIVE)){if l.effect(h,k).is_none(){let _=l.add_effect(h,&ActiveEffect::new(k,-1,0,false,false,false));}}}
fn can_capture(hp:f32,max:f32)->bool{hp.is_finite()&&max.is_finite()&&max>0.&&hp>0.&&hp<=max*0.25}
fn offer(sneak:bool)->(u32,&'static str,u32){if sneak{(3,super::enchanted_arrows::ITEM,4)}else{(1,"minecraft:arrow",8)}}
pub fn squad_member(index:usize)->&'static str{if index==1{ARCHER}else{"annoying_villagers_nclr:green_villager_knight"}}
pub fn loadout(k:&str)->Option<(&'static str,Option<&'static str>)>{
    Some(match k{
        COPPER_SCOUT=>("annoying_villagers_nclr:copper_alloy_sword",Some("annoying_villagers_nclr:copper_alloy_helmet")),
        IRON_SCOUT=>("annoying_villagers_nclr:refined_gold_sword",Some("annoying_villagers_nclr:villager_scout_helmet_fix")),
        ARCHER=>("minecraft:stone_sword",Some("annoying_villagers_nclr:green_villager_knight_helmet_fix")),
        AXE_GOLEM=>("annoying_villagers_nclr:iron_greataxe",None),
        BLUE_KNIGHT=>("annoying_villagers_nclr:diamond_spear",Some("annoying_villagers_nclr:blue_villager_knight_helmet_fix")),
        ENCHANT_GOLEM|SQUALL=>("minecraft:air",None),
        MAGE=>("minecraft:blaze_rod",None),IGNITER=>("minecraft:flint_and_steel",None),GUARD=>("minecraft:iron_axe",Some("minecraft:iron_helmet")),
        _=>return None,
    })
}
pub fn gear(k:&str)->Option<Vec<(EquipmentSlot,&'static str)>>{
    use EquipmentSlot::{Chest,Legs,Feet,OffHand};
    Some(match k{
        COPPER_SCOUT=>vec![(Chest,"annoying_villagers_nclr:copper_alloy_chestplate"),(Legs,"annoying_villagers_nclr:copper_alloy_leggings"),(Feet,"annoying_villagers_nclr:copper_alloy_boots")],
        IRON_SCOUT=>vec![(Chest,"annoying_villagers_nclr:refined_iron_chestplate"),(Legs,"annoying_villagers_nclr:refined_iron_leggings"),(Feet,"annoying_villagers_nclr:refined_iron_boots")],
        ARCHER=>vec![(Chest,"annoying_villagers_nclr:green_villager_knight_chestplate"),(Legs,"annoying_villagers_nclr:villager_knight_leggings"),(Feet,"annoying_villagers_nclr:villager_knight_boots")],
        BLUE_KNIGHT=>vec![(Chest,"annoying_villagers_nclr:blue_villager_knight_chestplate"),(Legs,"annoying_villagers_nclr:villager_knight_leggings"),(Feet,"annoying_villagers_nclr:villager_knight_boots")],
        GUARD=>vec![(OffHand,"minecraft:shield"),(Chest,"minecraft:iron_chestplate")],
        AXE_GOLEM|ENCHANT_GOLEM|SQUALL|MAGE|IGNITER=>vec![],_=>return None,
    })
}
pub fn announce(h:&mut dyn ServerHost,p:PlayerRef,s:&str){let _=p.action_bar(h,Text::literal(s));}
// The native merchant handle is limited to vanilla villager/wandering trader.
// Use explicit offers on the actual captured archer, and journal both the
// emerald payment and inventory reward in one transaction. Refusing capacity
// or an invalid hand does not consume payment or drop duplicate items.
fn trade(h:&mut dyn ServerHost,p:PlayerRef,event:&EntityInteractEvent<'_>,sneak:bool)->bool{
    let (cost,item,count)=offer(sneak);
    let Some(payment)=event.stack.filter(|s|s.item().id(h)=="minecraft:emerald"&&s.count()>=cost)else{return false};
    let Some(reward)=super::make_stack(h,item)else{return false};
    let source=ItemPlace::PlayerHand{player:p.uuid(),hand:event.hand};
    let payment=ItemResource::of(payment);let reward=ItemResource::of(&reward);
    h.transaction(|h,tx|{
        if source.extract(h,tx,&payment,cost)!=cost{return Err(())}
        let mut left=count;
        for slot in 0..36{let dest=ItemPlace::PlayerSlot{player:p.uuid(),slot};left-=dest.insert(h,tx,&reward,left);if left==0{return Ok(())}}
        Err(())
    }).is_ok()
}
pub fn interact(side:&mut HostSide,event:&EntityInteractEvent<'_>,ranged:&super::ranged_npc::RangedNpc)->Option<InteractionResult>{
    if event.kind!=ARCHER{return (guard(event.kind)||raider(event.kind)).then_some(InteractionResult::Consume)}
    let HostSide::Server(host)=side else{return Some(InteractionResult::Consume)};
    let h=&mut **host;
    let result=Some(InteractionResult::SuccessServer);
    let Some(p)=h.players().acting_player()else{return result};
    let player=p.entity();
    if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative))||event.hand!=Hand::Main||event.entity<=0{return result}
    let Some(e)=h.entity(event.entity as u32).filter(|e|e.is_alive(h)==Some(true)&&super::kind_of(h,*e).as_deref()==Some(ARCHER))else{return result};
    if e.level(h)!=player.level(h)||!e.position(h).zip(player.position(h)).is_some_and(|(a,b)|super::dist2(a,b)<=25.){return result}
    let (Some(l),Some(m))=(h.living(e),h.mob(e))else{return result};
    let sneaking=player.is_shift_key_down(h)==Some(true);
    let id=event.stack.map(|s|s.item().id(h));
    if let Some(u)=owner(h,e){
        if p.uuid()!=u{announce(h,p,"此俘虏已与另一位玩家绑定");return result}
        if sneaking&&id.is_none(){
            if !m.set_no_ai(h,false){announce(h,p,"解除俘虏失败");return result}
            if !e.remove_tag(h,&owner_tag(u)){let _=m.set_no_ai(h,true);return result}
            if let Some(k)=h.effect_key(CAPTIVE){let _=l.remove_effect(h,k);}
            announce(h,p,"已释放绿村骑弓兵；其原阵营敌对关系已恢复");return result
        }
        if id.as_deref()==Some("minecraft:emerald"){
            if trade(h,p,event,sneaking){
                let _=l.swing(h,Hand::Main,true);
                announce(h,p,if sneaking{"交易成功：3 绿宝石 → 4 附魔箭"}else{"交易成功：1 绿宝石 → 8 箭"});
            }else{announce(h,p,"交易未完成：检查绿宝石数量及背包空位");}
        }else{announce(h,p,"普通：1 绿宝石换 8 箭；潜行：3 绿宝石换 4 附魔箭；空手潜行释放");}
        return result
    }
    if !sneaking||id.as_deref()!=Some("minecraft:lead"){announce(h,p,"将弓兵血量降至四分之一后，手持拴绳潜行交互可俘虏");return result}
    if !l.health(h).zip(l.max_health(h)).is_some_and(|(hp,max)|can_capture(hp,max))||m.no_ai(h)!=Some(false)||e.vehicle(h).is_some()||!ranged.pause(h,e){announce(h,p,"弓兵尚未虚弱或正在执行其他动作");return result}
    let marker=owner_tag(p.uuid());
    if !e.add_tag(h,&marker){return result}
    if !m.set_no_ai(h,true){let _=e.remove_tag(h,&marker);return result}
    let Some(s)=event.stack else{return result};
    let res=ItemResource::of(s);
    let source=ItemPlace::PlayerHand{player:p.uuid(),hand:event.hand};
    if h.transaction(|h,tx|if source.extract(h,tx,&res,1)==1{Ok(())}else{Err(())}).is_err(){
        let _=e.remove_tag(h,&marker);let _=m.set_no_ai(h,false);return result
    }
    ensure_effect(h,e);let _=m.set_target(h,None);let _=m.stop(h);let _=m.set_persistence_required(h);
    let _=e.set_velocity(h,[0.;3]);
    announce(h,p,"已俘虏绿村骑弓兵。手持绿宝石交互可交易；空手潜行释放");
    result
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn captive_threshold_and_owner(){assert!(can_capture(8.,32.));assert!(!can_capture(8.01,32.));assert!(!can_capture(0.,32.));assert!(!can_capture(1.,f32::NAN));assert_eq!(parse_owner(&owner_tag(12)),Some(12));assert!(parse_owner(&owner_tag(0)).is_none());assert!(parse_owner("av_bedrock_archer_captive_v1_12").is_none());}
 #[test]fn varied_patrol_and_gear(){assert_eq!(squad_member(1),ARCHER);assert_ne!(squad_member(0),ARCHER);for k in [COPPER_SCOUT,IRON_SCOUT,ARCHER,AXE_GOLEM]{assert!(guard(k));assert!(loadout(k).is_some()&&gear(k).is_some());}assert!(!guard("minecraft:villager"));assert_eq!(offer(false),(1,"minecraft:arrow",8));assert_eq!(offer(true).0,3);}
}
