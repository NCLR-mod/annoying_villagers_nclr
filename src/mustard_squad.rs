//! Episode 30 establishes a three-member team with two offensive golems
//! and one defensive golem. The exact combat balance and materials are our
//! independent mobile-friendly gameplay design, not an official moveset.
use mod_api::*;
use super::animation_cast as ac;
const SLOT:&str="av_mustard_slot_v1_";
const LIFE:i64=1200;
const LOCAL_CAP:usize=9;
const TEAM_CAP:usize=3;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Member{slot:u8,uuid:u128,until:i64}
impl Member{
 fn encode(self)->String{format!("{SLOT}{}_{}_{:032x}",self.slot,self.until,self.uuid)}
 fn parse(s:&str)->Option<Self>{
  let mut v=s.strip_prefix(SLOT)?.split('_');let slot=v.next()?.parse().ok()?;let until=v.next()?.parse().ok()?;let u=v.next()?;
  if u.len()!=32||v.next().is_some(){return None}
  let uuid=u128::from_str_radix(u,16).ok()?;
  (slot<3&&uuid!=0&&until>=0).then_some(Self{slot,uuid,until})
 }
}
fn choice(slot:u8,low:bool)->Option<&'static str>{Some(match slot{0=>if low{ac::NETHERITE}else{ac::HOTDOG},1=>ac::BERRY,2=>ac::DOUG,_=>return None})}
fn capacity(reserved:usize,legacy:usize,near:usize)->usize{
 TEAM_CAP.saturating_sub(reserved.saturating_add(legacy)).min(LOCAL_CAP.saturating_sub(near))
}
fn is_actor(h:&dyn Host,e:EntityRef)->bool{super::kind_of(h,e).is_some_and(|k|ac::golem(&k))}
fn live_owner(h:&dyn ServerHost,e:EntityRef)->Option<EntityRef>{
 let u=ac::summon_owner(h,e)?;
 h.entity_by_uuid(EntityUuid(u)).filter(|o|o.is_alive(h)==Some(true)&&o.level(h)==e.level(h)&&super::kind_of(h,*o).as_deref()==Some(ac::MUSTARD))
}
pub fn owner_attacker(h:&dyn ServerHost,e:EntityRef)->Option<EntityRef>{
 if !super::kind_of(h,e).is_some_and(|k|ac::golem(&k)){return None}
 let o=live_owner(h,e)?;
 h.living(o)?.last_attacker(h).filter(|t|t.is_alive(h)==Some(true)&&t.level(h)==o.level(h))
}
pub fn owner(h:&dyn ServerHost,e:EntityRef)->Option<EntityRef>{live_owner(h,e)}
pub fn summon(h:&mut dyn ServerHost,o:EntityRef,l:LevelRef,a:[f64;3])->usize{
 let (Some(owner),Some(now),Some(near),Some(tags))=(o.known_uuid(h),l.game_time(h),l.entities_in(h,a.map(|x|x-28.),a.map(|x|x+28.)),o.tags(h))else{return 0};
 if near.len()>192||super::kind_of(h,o).as_deref()!=Some(ac::MUSTARD){return 0}
 let mut slots=[None;3];
 for tag in tags.iter().filter(|t|t.starts_with(SLOT)){
  let Some(m)=Member::parse(tag)else{return 0}; // refuse ambiguous corrupted capacity
  if now>=m.until {
   if let Some(e)=h.entity_by_uuid(EntityUuid(m.uuid)).filter(|e|is_actor(h,*e)&&ac::summon_owner(h,*e)==Some(owner)){let _=e.discard(h);}
   if !o.remove_tag(h,tag){return 0}
   continue
  }
  if slots[m.slot as usize].replace(m).is_some(){return 0}
 }
 // Until an owner slot expires or its own actor dies, an unloaded actor
 // reserves the slot too. An old save's legacy construct counts separately.
 let legacy=near.iter().filter(|e|is_actor(h,**e)&&ac::summon_owner(h,**e)==Some(owner)&&e.known_uuid(h).is_none_or(|u|!slots.iter().flatten().any(|m|m.uuid==u))&&ac::summon_until(h,**e).is_some_and(|t|t>now)).count();
 let near_count=near.iter().filter(|e|e.is_alive(h)==Some(true)&&is_actor(h,**e)).count();
 let mut free=capacity(slots.iter().flatten().count(),legacy,near_count);
 if free==0{return 0}
 let low=h.living(o).and_then(|v|v.health(h).zip(v.max_health(h))).is_some_and(|(hp,max)|hp>0.&&max>0.&&hp<=max*0.45);
 let mut count=0;
 // Defensive slot first, then both offense slots; if construction space is
 // tight the first actual actor protects Mustard instead of leaving him open.
 for i in [2u8,0,1]{
  if free==0{break}
  if slots[i as usize].is_some(){continue}
  let Some(kind)=choice(i,low)else{continue};
  for (x,z) in [(3.5,0.),(-3.5,0.),(0.,3.5),(0.,-3.5),(4.,4.),(-4.,-4.),(-4.,4.),(4.,-4.)]{
   let Some(p)=super::reinforcements::safe_column(h,l,[a[0].floor()+0.5+x,a[1].floor(),a[2].floor()+0.5+z])else{continue};
   if l.has_collisions(h,[p[0]-0.75,p[1],p[2]-0.75,p[0]+0.75,p[1]+2.9,p[2]+0.75])!=Some(false){continue}
   let Some(e)=l.spawn_mob(h,kind,p,SpawnReason::MobSummoned)else{continue};
   let Some(uuid)=e.uuid(h)else{let _=e.discard(h);continue};
   let m=Member{slot:i,uuid,until:now.saturating_add(LIFE)};
   if !ac::mark_summon(h,e,owner,m.until)||!o.add_tag(h,&m.encode()){let _=e.discard(h);continue}
   slots[i as usize]=Some(m);free-=1;count+=1;break
  }
 }
 count
}
pub fn died(h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
 if !ac::golem(event.kind){return}
 let Some(e)=h.entity(event.entity)else{return};
 let (Some(u),Some(owner_id))=(e.known_uuid(h),ac::summon_owner(h,e))else{return};
 let Some(o)=h.entity_by_uuid(EntityUuid(owner_id)).filter(|o|super::kind_of(h,*o).as_deref()==Some(ac::MUSTARD))else{return};
 if let Some(tags)=o.tags(h){for t in tags{if Member::parse(&t).is_some_and(|m|m.uuid==u){let _=o.remove_tag(h,&t);}}}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn fixed_slots_and_saved_expiry(){
  let m=Member{slot:2,uuid:0xabc,until:1200};assert_eq!(Member::parse(&m.encode()),Some(m));
  assert!(Member::parse("av_mustard_slot_v1_3_1200_00000000000000000000000000000abc").is_none());
  assert!(Member::parse("av_mustard_slot_v1_1_1200_00000000000000000000000000000000").is_none());
  assert_eq!(choice(0,false),Some(ac::HOTDOG));assert_eq!(choice(0,true),Some(ac::NETHERITE));
  assert_eq!(choice(1,false),Some(ac::BERRY));assert_eq!(choice(2,false),Some(ac::DOUG));assert_eq!(choice(3,false),None);
 }
 #[test]fn never_exceed_three_even_if_unloaded_or_legacy(){
  assert_eq!(capacity(0,0,0),3);assert_eq!(capacity(2,0,0),1);
  assert_eq!(capacity(3,0,0),0);assert_eq!(capacity(1,1,0),1);
  assert_eq!(capacity(0,1,8),1);assert_eq!(capacity(0,0,9),0);
  assert_eq!(capacity(4,2,99),0);
 }
}
