//! Limited real spare-bow inventory for NPCs with occupied offhands. A saved
//! two-phase custody journal protects the actual main-hand item while the
//! native equipment write is not transactional. No synthetic copy is awarded
//! on death, and a failed/ambiguous external equipment change is fail-closed.
use mod_api::*;
const MARK:&str="av_npc_reserve_bow_owner_v1";
const READY:i32=0;
const PREPARE:i32=1;
const ACTIVE:i32=2;
const RESTORE:i32=3;
#[derive(Clone,Debug,PartialEq)]
struct Journal{phase:i32,bow:Option<Compound>,main:Option<Compound>,pickup:bool}
fn encode(j:&Journal)->Result<Compound,AttachmentError>{
    let mut d=Compound::from([("phase".into(),Tag::Int(j.phase)),("pickup".into(),Tag::Byte(i8::from(j.pickup)))]);
    if let Some(b)=&j.bow{d.insert("bow".into(),Tag::Compound(b.clone()));}if let Some(m)=&j.main{d.insert("main".into(),Tag::Compound(m.clone()));}Ok(d)
}
fn decode(d:&Compound)->Result<Journal,AttachmentError>{
    let phase=match d.get(&"phase".into()){Some(Tag::Int(v)) if (READY..=RESTORE).contains(v)=>*v,_=>return Err(AttachmentError::Decode)};
    let opt=|k:&str|match d.get(&k.into()){Some(Tag::Compound(v))=>Ok(Some(v.clone())),None=>Ok(None),_=>Err(AttachmentError::Decode)};
    let (bow,main)=(opt("bow")?,opt("main")?);let pickup=matches!(d.get(&"pickup".into()),Some(Tag::Byte(1)));
    if phase==READY&&(bow.is_none()||main.is_some())||phase==PREPARE&&bow.is_none(){return Err(AttachmentError::Decode);}
    Ok(Journal{phase,bow,main,pickup})
}
static SLOT:AttachmentType<Journal>=AttachmentType{namespace:"annoying_villagers_nclr",name:"npc_spare_bow_v1",default:||Journal{phase:READY,bow:None,main:None,pickup:false},codec:Some(AttachmentCodec{encode,decode}),copy_on_death:false,sync:false};
fn read(h:&mut dyn ServerHost,e:EntityRef)->Option<Journal>{SLOT.get_existing(h,Holder::Entity(e.id())).ok().flatten()}
fn save(h:&mut dyn ServerHost,e:EntityRef,j:Journal)->bool{SLOT.set(h,Holder::Entity(e.id()),j).is_ok()}
fn clear(h:&mut dyn ServerHost,e:EntityRef)->bool{SLOT.remove(h,Holder::Entity(e.id())).is_ok()}
fn custom(s:&ItemStack)->Compound{match s.components().and_then(|c|c.as_nbt().get(&"minecraft:custom_data".into())){Some(Tag::Compound(d))=>d.clone(),_=>Compound::new()}}
fn marked(h:&dyn Host,s:&ItemStack,u:u128)->bool{s.item().id(h)=="minecraft:bow"&&matches!(custom(s).get(&MARK.into()),Some(Tag::String(v)) if v.to_string_lossy()==format!("{u:032x}"))}
fn mark(s:&mut ItemStack,u:u128)->bool{let mut d=custom(s);d.insert(MARK.into(),Tag::String(format!("{u:032x}").as_str().into()));s.apply_components(&Compound::from([("minecraft:custom_data".into(),Tag::Compound(d))])).is_ok()}
fn same(h:&dyn Host,actual:Option<&ItemStack>,expected:Option<&Compound>)->bool{match(actual,expected){(None,None)=>true,(Some(a),Some(n))=>a.to_saved_nbt(h).as_ref()==Some(n),_=>false}}
fn stack(h:&dyn Host,n:Option<&Compound>)->Option<ItemStack>{n.and_then(|n|ItemStack::from_saved_nbt(h,n))}
fn main(h:&dyn Host,e:EntityRef)->Option<ItemStack>{h.living(e)?.equipment(h,EquipmentSlot::MainHand)}
fn set_pickup(h:&mut dyn ServerHost,e:EntityRef,wanted:bool)->bool{h.mob(e).is_some_and(|m|m.can_pick_up_loot(h)==Some(wanted)||m.set_can_pick_up_loot(h,wanted))}
pub fn seed(h:&mut dyn ServerHost,e:EntityRef,mut bow:ItemStack)->bool{
    if read(h,e).is_some(){return true;}let Some(u)=e.uuid(h)else{return false;};if !mark(&mut bow,u){return false;}let Some(bow)=bow.to_saved_nbt(h)else{return false;};
    save(h,e,Journal{phase:READY,bow:Some(bow),main:None,pickup:false})
}
pub fn undo_seed(h:&mut dyn ServerHost,e:EntityRef){if read(h,e).is_some_and(|j|j.phase==READY){let _=clear(h,e);}}
pub fn has(h:&mut dyn ServerHost,e:EntityRef)->bool{read(h,e).is_some()}
/// Move the spare bow into the main hand only after the complete original
/// main-hand item was journaled. The offhand is never touched.
pub fn equip(h:&mut dyn ServerHost,e:EntityRef)->bool{
    let Some(mut j)=read(h,e)else{return false;};let Some(u)=e.known_uuid(h)else{return false;};let current=main(h,e);
    if j.phase==ACTIVE||j.phase==PREPARE&&current.as_ref().is_some_and(|s|marked(h,s,u)){
        if current.as_ref().is_some_and(|s|marked(h,s,u)){j.phase=ACTIVE;let _=save(h,e,j);set_pickup(h,e,false);return true;}return false;
    }
    if j.phase==RESTORE{return false;}
    if j.phase==PREPARE{
        if !same(h,current.as_ref(),j.main.as_ref()){return false;}
        // Equipment never changed; safely return the reserve to ready.
        let old=j.pickup;j.phase=READY;j.main=None;if !save(h,e,j.clone()){return false;}set_pickup(h,e,old);
    }
    if j.phase!=READY{return false;}
    if current.as_ref().is_some_and(|s|marked(h,s,u)){return false;}
    let Some(bow)=stack(h,j.bow.as_ref()).filter(|s|marked(h,s,u))else{return false;};
    let original=match current.as_ref(){Some(s)=>{let Some(v)=s.to_saved_nbt(h)else{return false;};Some(v)},None=>None};
    let Some(l)=h.living(e)else{return false;};let pickup=h.mob(e).and_then(|m|m.can_pick_up_loot(h)).unwrap_or(false);
    j.phase=PREPARE;j.main=original;j.pickup=pickup;
    if !save(h,e,j.clone()){return false;}if !set_pickup(h,e,false){j.phase=READY;j.main=None;let _=save(h,e,j);return false;}
    let accepted=l.set_equipment(h,EquipmentSlot::MainHand,Some(bow)).ok()==Some(true);
    if !accepted{if same(h,main(h,e).as_ref(),j.main.as_ref()){j.phase=READY;j.main=None;let _=save(h,e,j);set_pickup(h,e,pickup);}return false;}
    // If the write below is interrupted, the PREPARE entry and real marked
    // held bow let reload recovery resolve the swap unambiguously.
    j.phase=ACTIVE;let _=save(h,e,j);true
}
pub fn restore(h:&mut dyn ServerHost,e:EntityRef)->bool{
    let Some(mut j)=read(h,e)else{return true;};let Some(u)=e.known_uuid(h)else{return false;};let current=main(h,e);
    if j.phase==READY{return true;}
    if j.phase==PREPARE&&same(h,current.as_ref(),j.main.as_ref()){
        let p=j.pickup;j.phase=READY;j.main=None;if save(h,e,j){set_pickup(h,e,p);return true;}return false;
    }
    if j.phase==RESTORE&&same(h,current.as_ref(),j.main.as_ref()){
        let p=j.pickup;let done=if j.bow.is_some(){j.phase=READY;j.main=None;save(h,e,j)}else{clear(h,e)};if done{set_pickup(h,e,p);}return done;
    }
    // If the actual bow broke, the main slot is empty. The old bow snapshot
    // is not new inventory and must be dropped from the custody journal.
    let held=current.as_ref().filter(|s|marked(h,s,u));
    if current.is_some()&&held.is_none(){return false;}
    let actual_bow=match held{Some(s)=>{let Some(n)=s.to_saved_nbt(h)else{return false;};Some(n)},None=>None};
    if j.phase!=RESTORE||current.is_none()&&j.main.is_some(){j.bow=actual_bow;j.phase=RESTORE;if !save(h,e,j.clone()){return false;}}
    let original=stack(h,j.main.as_ref());if j.main.is_some()&&original.is_none(){return false;}
    let Some(l)=h.living(e)else{return false;};
    if l.set_equipment(h,EquipmentSlot::MainHand,original).ok()!=Some(true){return false;}
    let p=j.pickup;let done=if j.bow.is_some(){j.phase=READY;j.main=None;save(h,e,j)}else{clear(h,e)};if done{set_pickup(h,e,p);}done
}
// The SDK journals both attached inventory slots and the spare-bow
// attachment, so this transfer is atomic even if a menu click is refused.
pub fn move_reserve_to_bag(h:&mut dyn ServerHost,e:EntityRef)->bool{
    if !restore(h,e){return false}let Some(j)=read(h,e)else{return true};if j.phase!=READY{return false}
    let Some(bow)=stack(h,j.bow.as_ref())else{return false};let resource=ItemResource::of(&bow);
    h.transaction(|h,tx|{if super::inventory_viewer::bag(e).insert_any(h,tx,&resource,1)!=1||!clear(h,e){Err(())}else{Ok(())}}).is_ok()
}
pub fn reserve_from_bag(h:&mut dyn ServerHost,e:EntityRef)->bool{
    if has(h,e){return true}let bag=super::inventory_viewer::bag(e);
    for i in 0..bag.size(h){if let Some(r)=bag.resource(h,i).filter(|r|r.item().id(h)=="minecraft:bow"){
        let Some(bow)=r.to_stack(1)else{return false};
        return h.transaction(|h,tx|{if bag.extract(h,tx,i,&r,1)!=1||!seed(h,e,bow){Err(())}else{Ok(())}}).is_ok()
    }}false
}
fn reserve_on_death(phase:i32,main_restored:bool,marked_held:bool)->bool{
    !marked_held&&(phase==READY||matches!(phase,PREPARE|RESTORE)&&main_restored)
}
fn same_custody(h:&dyn Host,actual:Option<&ItemStack>,expected:&Compound)->bool{
    let Some(a)=actual.and_then(|s|s.to_saved_nbt(h))else{return false;};
    if &a==expected{return true;}
    // Stable real stack IDs, where available, survive damage/component changes.
    match (a.get(&"horizon:provenance".into()),expected.get(&"horizon:provenance".into())){
        (Some(Tag::LongArray(a)),Some(Tag::LongArray(b)))=>a.first().is_some_and(|id|*id!=0&&Some(id)==b.first()),_=>false,
    }
}
/// Exact held equipment is captured by equipment.rs. This function contributes
/// only journaled gear demonstrably not still in the hands.
pub fn loot(h:&mut dyn ServerHost,e:EntityRef)->Vec<ItemStack>{
    let Some(j)=read(h,e)else{return Vec::new();};let Some(u)=e.known_uuid(h)else{return Vec::new();};let Some(l)=h.living(e)else{return Vec::new();};
    let hands=[l.equipment(h,EquipmentSlot::MainHand),l.equipment(h,EquipmentSlot::OffHand)];
    let mut out=Vec::new();
    if j.phase!=READY{if let Some(backup)=j.main.as_ref(){if !hands.iter().any(|s|same_custody(h,s.as_ref(),backup)){if let Some(s)=stack(h,Some(backup)){out.push(s);}}}}
    // ACTIVE means the actual bow has been equipped or has broken, so its
    // stale pre-shot state is never added a second time.
    if reserve_on_death(j.phase,same(h,hands[0].as_ref(),j.main.as_ref()),hands.iter().flatten().any(|s|marked(h,s,u))){
        if let Some(s)=stack(h,j.bow.as_ref()){out.push(s);}
    }
    out
}
#[cfg(test)]mod tests{use super::*;
#[test]fn journal_codec_refuses_impossible_ready(){let bow=Compound::from([("id".into(),Tag::String("minecraft:bow".into()))]);let j=Journal{phase:READY,bow:Some(bow.clone()),main:None,pickup:true};assert_eq!(decode(&encode(&j).unwrap()).unwrap(),j);let bad=Journal{main:Some(bow),..j};assert!(decode(&encode(&bad).unwrap()).is_err());}
#[test]fn custody_death_never_awards_active_or_already_held_bow(){assert!(reserve_on_death(READY,false,false));assert!(reserve_on_death(PREPARE,true,false));assert!(reserve_on_death(RESTORE,true,false));assert!(!reserve_on_death(ACTIVE,true,false));assert!(!reserve_on_death(PREPARE,false,false));assert!(!reserve_on_death(RESTORE,false,false));for phase in READY..=RESTORE{assert!(!reserve_on_death(phase,true,true));}}
}
