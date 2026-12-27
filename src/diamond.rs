use super::diamond_rules::{action,Action,DURATION,within};
use mod_api::*;
const KEY:&str="av_pure_diamond_v1";
const ROOT:&str="PlayerPersisted";
const PARTS:[&str;4]=["boots","leggings","chestplate","helmet"];
pub const POTION:&str="annoying_villagers_nclr:pure_diamond_splash";
pub const SHOT:&str="annoying_villagers_nclr:pure_diamond_skill_projectile";
fn tagged(s:&ItemStack)->bool{
 matches!(s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())),Some(Tag::Compound(d)) if d.contains_key(&KEY.into()))
}
fn piece(h:&dyn ServerHost,i:usize)->Option<ItemStack>{
 let mut s=super::make_stack(h,&format!("minecraft:diamond_{}",PARTS[i]))?;
 let mut patch=Compound::new();let mut ench=Compound::new();
 for (id,lvl) in [("minecraft:protection",4),("minecraft:binding_curse",1),("minecraft:vanishing_curse",1)]{ench.insert(id.into(),Tag::Int(lvl));}
 patch.insert("minecraft:enchantments".into(),Tag::Compound(ench));
 patch.insert("minecraft:unbreakable".into(),Tag::Compound(Compound::new()));
 let mut data=Compound::new();data.insert(KEY.into(),Tag::Int(1));
 patch.insert("minecraft:custom_data".into(),Tag::Compound(data));
 patch.insert("minecraft:custom_name".into(),Tag::String(["纯钻靴子","纯钻护腿","纯钻胸甲","纯钻头盔"][i].into()));
 s.apply_components(&patch).ok()?;
 (tagged(&s)&&s.enchantments().iter().any(|(id,n)|id=="minecraft:protection"&&*n==4)).then_some(s)
}
fn update(h:&mut dyn ServerHost,p:PlayerRef,hit:bool)->Option<()>{
 let mut data=p.persistent_data(h)?;
 if !data.contains_key(&ROOT.into())&&hit{data.insert(ROOT.into(),Tag::Compound(Compound::new()));}
 let Tag::Compound(root)=data.get_mut(&ROOT.into())? else{return None};
 let mut backup=match root.get(&KEY.into()){Some(Tag::Compound(d))=>d.clone(),None if hit=>Compound::new(),_=>return None};
 let now=p.level(h)?.game_time(h)?;
 let until=match backup.get(&"until".into()){Some(Tag::Long(v))=>*v,None if hit=>0,_=>return None};
 let inv=p.inventory_slots(h)?;
 let worn=|i:usize|inv.iter().find(|(n,_)|*n==36+i as u32).map(|(_,s)|s);
 let fresh=!root.contains_key(&KEY.into());
 let intact=(0..4).all(|i|worn(i).is_some_and(tagged));
 let next=action(hit,fresh,intact,now,until);if next==Action::Keep{
 if (until-now)%100<10||until-now<=100{let sec=(until-now+19)/20;let _=p.action_bar(h,Text::literal(format!("纯钻护甲  {}:{:02}",sec/60,sec%60)));}
 return Some(())
 }
 let equip=next==Action::Equip;
 let mut writes=Vec::new();
 let mut returns=Vec::new();
 for i in 0..4{
 let slot=36+i as u32;
 if fresh{
 if let Some(s)=worn(i){
 if tagged(s)||s.enchantments().iter().any(|(id,_)|id=="minecraft:binding_curse"){return None}
 let b=s.to_saved_nbt(h)?;
 ItemStack::from_saved_nbt(h,&b)?;
 backup.insert(PARTS[i].into(),Tag::Compound(b));
 }
 }
 if equip{writes.push((slot,Some(piece(h,i)?)));}
 else{
 let old=match backup.get(&PARTS[i].into()){Some(Tag::Compound(b))=>Some(ItemStack::from_saved_nbt(h,b)?),None=>None,_=>return None};
 if worn(i).is_none_or(tagged){writes.push((slot,old));}else if let Some(s)=old{returns.push(s);}
 }
 }
 for (slot,s) in &inv{if !(36..=39).contains(slot)&&tagged(s){writes.push((*slot,None));}}
 if equip{backup.insert("until".into(),Tag::Long(now+DURATION));root.insert(KEY.into(),Tag::Compound(backup));}
 else{root.remove(&KEY.into());}
 h.transaction(|h,_|{
 p.set_persistent_data(h,data)?;
 for (slot,s) in writes{p.set_inventory_slot(h,slot,s)?;}
 for s in returns{p.give_stack(h,s)?;}
 Ok::<(),PlayerDataRefusal>(())
 }).ok()?;
 let _=p.action_bar(h,Text::literal(if equip{"纯钻护甲 · 保护 IV  3:00"}else{"纯钻护甲结束 · 原装备已返还"}));
 Some(())
}
pub fn tick(h:&mut dyn ServerHost,n:u64,spots:Vec<(LevelRef,[f64;3])>,key:Option<ParticleKey>){
 if spots.is_empty()&&n%10!=0{return}
 for (l,q) in &spots{
 let _=l.play_sound(h,"minecraft:entity.splash_potion.break",*q,SoundSource::Players,1.,1.);
 if let Some(k)=key{let _=l.send_particles(h,&ParticleOptions::simple(k),None,*q,[1.3,0.65,1.3],0.08,48);}
 }
 for p in h.players().server_players(){
 let e=p.entity();
 if e.is_alive(h)!=Some(true){continue}
 let hit=!spots.is_empty()&&p.game_mode(h)!=Some(GameMode::Spectator)&&spots.iter().any(|(l,q)|Some(*l)==p.level(h)&&e.position(h).is_some_and(|pos|within(pos,*q)));
 if hit||n%10==0{if update(h,p,hit).is_none()&&hit{let _=p.action_bar(h,Text::literal("无法换装，原装备已保留"));}}
 }
}
