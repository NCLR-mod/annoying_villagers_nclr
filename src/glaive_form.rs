//! Source second-form action accounting for Glaive, Sledgehammer and Swordsman HIM, separate from
//! the permanent-form healing ritual. Persist absolute level deadlines
//! rather than process ticks, so restarting cannot reset the ability.
use mod_api::{EntityRef,ServerHost,RandomSource};
const PREFIX:&str="av_glaive_window_v1_";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct Window{owner:u128,rev:u64,left:u8,next:i64,cooldown:i64,permanent:bool}
impl Window{
 fn tag(self)->String{format!("{PREFIX}{:032x}_{}_{}_{}_{}_{}",self.owner,self.rev,self.left,self.next,self.cooldown,u8::from(self.permanent))}
 fn parse(s:&str)->Option<Self>{
  let mut p=s.strip_prefix(PREFIX)?.split('_');
  let id=p.next()?;if id.len()!=32{return None}
  let v=Self{owner:u128::from_str_radix(id,16).ok()?,rev:p.next()?.parse().ok()?,left:p.next()?.parse().ok()?,next:p.next()?.parse().ok()?,cooldown:p.next()?.parse().ok()?,permanent:match p.next()?{"0"=>false,"1"=>true,_=>return None}};
  (p.next().is_none()&&v.owner!=0&&v.rev>0&&v.left<=3&&v.next>=0&&v.cooldown>=0&&(!v.permanent||v.left==0&&v.cooldown==0)).then_some(v)
 }
 fn initial(owner:u128,now:i64,permanent:bool,a:i64,b:i64)->Self{
  Self{owner,rev:1,left:0,next:now.saturating_add(40+a),cooldown:if permanent{0}else{now.saturating_add(600+b)},permanent}
 }
 fn ready(self,now:i64)->bool{now>=self.next&&(self.permanent||self.left>0||now>=self.cooldown)}
 fn chance(self)->f32{if self.permanent{1.}else if self.left>0{0.45}else{0.60}}
 fn reserve(mut self,now:i64,duration:u8,count:u8,delay:i64)->Self{
  if !self.permanent&&self.left==0{self.left=count;}
  self.next=now.saturating_add(i64::from(duration)).saturating_add(delay);self.rev=self.rev.saturating_add(1);self
 }
 fn consume(mut self,now:i64,delay:i64)->Self{
  if !self.permanent&&self.left>0{self.left-=1;if self.left==0{self.cooldown=now.saturating_add(delay);}self.rev=self.rev.saturating_add(1);}
  self
 }
 fn stop(mut self,now:i64,delay:i64)->Self{self.next=now.saturating_add(delay);self.rev=self.rev.saturating_add(1);self}
}
fn latest(tags:&[String],owner:u128)->Option<Window>{tags.iter().filter_map(|s|Window::parse(s)).filter(|s|s.owner==owner).max_by_key(|s|(s.rev,s.next,s.cooldown,s.left))}
fn save(h:&mut dyn ServerHost,e:EntityRef,tags:&[String],v:Window)->bool{
 let tag=v.tag();if !tags.iter().any(|s|s==&tag)&&!e.add_tag(h,&tag){return false}
 if e.tags(h).is_none_or(|t|latest(&t,v.owner)!=Some(v)){return false}
 for s in tags.iter().filter(|s|s.starts_with(PREFIX)&&**s!=tag){let _=e.remove_tag(h,s);}
 true
}
fn clock(h:&dyn ServerHost,e:EntityRef)->Option<i64>{e.level(h)?.game_time(h).filter(|v|*v>=0)}
fn rand(h:&mut dyn ServerHost,e:EntityRef,n:i32)->Option<i64>{e.level(h)?.with_random(h,|r|r.next_int_bound(n))?.ok().map(i64::from)}
fn delay(h:&mut dyn ServerHost,e:EntityRef,permanent:bool)->Option<i64>{if permanent{Some(20+rand(h,e,21)?)}else{Some(60+rand(h,e,61)?)}}
fn context(h:&dyn ServerHost,e:EntityRef)->Option<(u128,i64,Vec<String>,bool)>{
 if !matches!(super::kind_of(h,e).as_deref(),Some("annoying_villagers_nclr:glaive_herobrine"|"annoying_villagers_nclr:sledgehammer_herobrine"|"annoying_villagers_nclr:swordsman_herobrine")){return None}
 let phase=super::boss_phase::form(h,e);if phase==1{return None}
 Some((e.known_uuid(h)?,clock(h,e)?,e.tags(h)?,phase==2))
}
pub fn observe(h:&mut dyn ServerHost,e:EntityRef){
 let Some((owner,now,tags,permanent))=context(h,e)else{return};
 if latest(&tags,owner).is_some_and(|v|v.permanent==permanent){return}
 let (Some(a),Some(b))=(rand(h,e,41),rand(h,e,601))else{return};
 let mut v=Window::initial(owner,now,permanent,a,b);
 if let Some(old)=latest(&tags,owner){v.rev=old.rev.saturating_add(1);}
 let _=save(h,e,&tags,v);
}
pub fn prepare(h:&mut dyn ServerHost,e:EntityRef,duration:u8)->bool{
 let Some((owner,now,tags,permanent))=context(h,e)else{return false};
 let Some(v)=latest(&tags,owner).filter(|v|v.permanent==permanent&&v.ready(now))else{return false};
 let chance=v.chance();if !e.level(h).and_then(|l|l.with_random(h,|r|r.next_float()<chance)).unwrap_or(false){return false}
 let (Some(count),Some(d))=(rand(h,e,2),delay(h,e,permanent))else{return false};
 save(h,e,&tags,v.reserve(now,duration,2+count as u8,d))
}
pub fn hook(h:&mut dyn ServerHost,e:EntityRef)->bool{
 let Some((owner,now,tags,permanent))=context(h,e)else{return false};
 let Some(v)=latest(&tags,owner).filter(|v|v.permanent==permanent)else{return false};
 if permanent{return true}
 if v.left==0{return false}
 let Some(d)=rand(h,e,601)else{return false};save(h,e,&tags,v.consume(now,600+d))
}
pub fn stop(h:&mut dyn ServerHost,e:EntityRef){
 let Some((owner,now,tags,permanent))=context(h,e)else{return};
 let Some(v)=latest(&tags,owner).filter(|v|v.permanent==permanent)else{return};
 let Some(d)=delay(h,e,permanent)else{return};
 let _=save(h,e,&tags,v.stop(now,d));
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn initial_wait_and_chance(){let a=Window::initial(1,100,false,40,600);assert!(!a.ready(1299));assert!(a.ready(1300));assert_eq!(a.chance(),0.60);assert_eq!(a.next,180);}
 #[test]fn temporary_windows_consume_only_on_hook(){let a=Window::initial(1,0,false,0,0).reserve(600,49,3,60);assert_eq!(a.left,3);assert_eq!(a.chance(),0.45);assert!(!a.ready(708));let b=a.consume(623,600).stop(649,60);assert_eq!(b.left,2);assert!(b.ready(709));let c=b.reserve(709,54,2,120).consume(736,600);assert_eq!(c.left,1);let d=c.reserve(883,49,2,60).consume(906,1200).stop(932,60);assert_eq!(d.left,0);assert!(!d.ready(2105));assert!(d.ready(2106));}
 #[test]fn canceled_cast_keeps_actions(){let a=Window::initial(1,0,false,0,0).reserve(600,49,2,120).stop(601,60);assert_eq!(a.left,2);assert!(!a.ready(660));assert!(a.ready(661));}
 #[test]fn permanent_has_no_window_limit(){let a=Window::initial(1,100,true,0,0).reserve(140,54,3,20);assert_eq!(a.left,0);assert_eq!(a.chance(),1.);assert_eq!(a,a.consume(167,600));let b=a.stop(194,40);assert!(!b.ready(233));assert!(b.ready(234));}
 #[test]fn durable_roundtrip_and_revision(){let a=Window::initial(1,100,false,40,0);let b=a.reserve(700,49,2,60);assert_eq!(Window::parse(&b.tag()),Some(b));assert_eq!(latest(&[a.tag(),b.tag()],1),Some(b));assert_eq!(latest(&[b.tag()],2),None);assert!(Window::parse(&(b.tag()+"_extra")).is_none());}
}
