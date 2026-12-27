pub const DURATION:i64=20*180;
#[derive(PartialEq,Debug)]
pub enum Action{Equip,Keep,Restore}
pub fn action(hit:bool,fresh:bool,intact:bool,now:i64,until:i64)->Action{
 if hit&&(fresh||intact){Action::Equip}
 else if intact&&now<until{Action::Keep}
 else{Action::Restore}
}
pub fn within(pos:[f64;3],q:[f64;3])->bool{
 let y=q[1].clamp(pos[1],pos[1]+1.8);
 (q[0]-pos[0]).powi(2)+(q[1]-y).powi(2)+(q[2]-pos[2]).powi(2)<=16.
}
#[test]fn duration_and_refresh(){
 use Action::*;
 assert_eq!(action(true,true,false,10,0),Equip);
 let end=10+DURATION;
 assert_eq!(action(false,false,true,end-1,end),Keep);
 assert_eq!(action(false,false,true,end,end),Restore);
 assert_eq!(action(true,false,true,end-1,end),Equip);
 assert_eq!(action(false,false,true,end,end-1+DURATION),Keep);
 assert_eq!(action(false,false,true,end+500,end),Restore);
 assert_eq!(action(true,false,false,30,end),Restore);
}
#[test]fn splash(){assert!(within([0.;3],[4.,1.,0.]));assert!(!within([0.;3],[4.01,0.,0.]));assert!(!within([0.;3],[0.,6.,0.]));}
