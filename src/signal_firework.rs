//! Java 3.0.7 black-creeper signal rocket: exact component match, experience
//! cost, short telegraph and bounded forward formation. Distinct from the
//! separately implemented Bedrock-inspired red signal flare.
use mod_api::*;
use std::sync::Mutex;
const ROCKET:&str="minecraft:firework_rocket";
const SCOUT:&str="annoying_villagers_nclr:villager_scout";
const CAPTAIN:&str="annoying_villagers_nclr:villager_scout_captain";
const REINFORCEMENTS:[&str;5]=[
    "annoying_villagers_nclr:purple_villager_knight",
    "annoying_villagers_nclr:red_villager_knight",
    "annoying_villagers_nclr:green_villager_knight",
    "annoying_villagers_nclr:blue_villager_knight", CAPTAIN,
];
const MAX_PENDING:usize=8;
const MAX_NEARBY:usize=8;
const MAX_QUERY:usize=256;
const XP_COST:i32=5;
const DELAY:i64=50;
const COOLDOWN:i32=250;
fn black_creeper(value:&Tag)->bool{
    let Some(Tag::List(explosions))=value.get("explosions")else{return false;};
    let [explosion]=explosions.as_slice() else{return false;};
    if !matches!(explosion.get("shape"),Some(Tag::String(shape)) if shape.to_string_lossy()=="creeper"){return false;}
    // The pinned Horizon codec writes an NBT integer list. Accept the native
    // int-array representation too, not an arbitrary dark-colored firework.
    match explosion.get("colors"){
        Some(Tag::List(colors))=>matches!(colors.as_slice(),[Tag::Int(0)]),
        Some(Tag::IntArray(colors))=>colors.as_slice()==[0],
        _=>false,
    }
}
fn signal(h:&dyn Host,stack:&ItemStack)->bool{
    stack.item().id(h)==ROCKET&&stack.components().and_then(|c|c.as_nbt().get(&"minecraft:fireworks".into())).is_some_and(black_creeper)
}
fn signal_component()->Tag{
    Tag::compound([("flight_duration",Tag::Int(1)),("explosions",Tag::List(vec![Tag::compound([
        ("shape",Tag::String("creeper".into())),("colors",Tag::List(vec![Tag::Int(0)])),("has_twinkle",Tag::Byte(1)),
    ])]))])
}
fn formation(roll:u64)->Vec<(&'static str,f64,f64)>{
    let mut result=vec![(SCOUT,0.,10.),(SCOUT,-5.,12.),(SCOUT,5.,12.),
        (REINFORCEMENTS[((roll>>3)%5) as usize],0.,22.)];
    if roll&1!=0{result.extend([(SCOUT,-10.,18.),(SCOUT,10.,18.)]);}
    if roll&2!=0{result.push((CAPTAIN,10.,24.));}
    if roll&4!=0{result.push((REINFORCEMENTS[((roll>>12)%5) as usize],-10.,24.));}
    result
}
fn rotated(origin:[f64;3],yaw:f32,x:f64,z:f64)->[f64;3]{
    let (sin,cos)=(yaw as f64).to_radians().sin_cos();
    [origin[0]+x*cos-z*sin,origin[1],origin[2]+x*sin+z*cos]
}
#[derive(Clone,Copy)]
struct Wave{player:u128,level:LevelRef,origin:[f64;3],yaw:f32,roll:u64,due:i64}
#[derive(Default)]
pub struct SignalFirework{pending:Mutex<Vec<Wave>>}
fn room(h:&dyn ServerHost,level:LevelRef,at:[f64;3])->usize{
    if !super::encounters::enabled(h,level)||!matches!(level.difficulty(h),Some("easy"|"minecraft:easy"|"normal"|"minecraft:normal"|"hard"|"minecraft:hard")){return 0;}
    let Some(near)=level.entities_in(h,[at[0]-32.,at[1]-16.,at[2]-32.],[at[0]+32.,at[1]+16.,at[2]+32.])else{return 0;};
    if near.len()>MAX_QUERY{return 0;}
    let count=near.iter().filter(|&&e|e.is_alive(h)==Some(true)&&super::kind_of(h,e).is_some_and(|k|super::npc(&k))).count();
    MAX_NEARBY.saturating_sub(count)
}
fn sites(h:&dyn ServerHost,w:Wave,limit:usize)->Vec<(&'static str,[f64;3])>{
    let mut out=Vec::new();
    if limit==0{return out;}
    let players:Vec<_>=h.players().server_players().into_iter().filter(|p|p.level(h)==Some(w.level)).filter_map(|p|p.entity().position(h)).collect();
    for (kind,x,z) in formation(w.roll){
        let point=rotated(w.origin,w.yaw,x,z);
        for (dx,dz) in [(0.,0.),(1.,0.),(-1.,0.),(0.,1.),(0.,-1.),(1.,1.),(-1.,1.),(1.,-1.),(-1.,-1.)]{
            let column=[point[0].floor()+0.5+dx,point[1].floor(),point[2].floor()+0.5+dz];
            if !w.level.is_loaded(h,column.map(|v|v.floor() as i32)){continue;}
            let Some(site)=super::reinforcements::safe_column(h,w.level,column)else{continue};
            if players.iter().any(|p|super::dist2(*p,site)<9.)||out.iter().any(|(_,p)|super::dist2(*p,site)<4.){continue;}
            out.push((kind,site));break;
        }
        if out.len()>=limit{break;}
    }
    out
}
fn tell(h:&mut dyn ServerHost,uuid:u128,message:&str){
    if let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==uuid){let _=p.action_bar(h,Text::literal(message));}
}
fn launch(h:&mut dyn ServerHost,level:LevelRef,at:[f64;3]){
    // Verified data format in the pinned engine entity_nbt.rs and item_data.rs.
    // This is a real vanilla rocket, not a fake entity kind or custom sound.
    let item=Tag::compound([("id",Tag::String(ROCKET.into())),("count",Tag::Int(1)),
        ("components",Tag::compound([("minecraft:fireworks",signal_component())]))]);
    let mut nbt=Compound::new();
    nbt.insert("Life".into(),Tag::Int(0));nbt.insert("LifeTime".into(),Tag::Int(30));
    nbt.insert("FireworksItem".into(),item);
    nbt.insert("Motion".into(),Tag::List([0.,0.25,0.].into_iter().map(|n:f64|Tag::Double(n.to_bits())).collect()));
    if let Some(dim)=level.dimension().id(h){let _=h.summon(&dim,ROCKET,at,nbt);}
    let _=level.play_sound(h,"minecraft:entity.firework_rocket.launch",at,SoundSource::Neutral,1.,2.);
}
impl SignalFirework{
    pub fn reset(&self){if let Ok(mut q)=self.pending.lock(){q.clear();}}
    pub fn captain_death(&self,h:&mut dyn ServerHost,event:&LivingDeathEvent<'_>){
        if event.kind!=CAPTAIN||event.cancelled{return}
        let Some(e)=h.entity(event.entity)else{return};let (Some(level),Some(at),Some([yaw,_]))=(e.level(h),e.position(h),e.rotation(h))else{return};
        if e.tags(h).is_some_and(|t|t.iter().any(|x|x=="av_captain_signal_death_v1"))||!e.add_tag(h,"av_captain_signal_death_v1"){return}
        if matches!(level.game_rule(h,"minecraft:mob_drops"),Ok(Some(GameRuleValue::Bool(true)))){
            if let Some(mut s)=super::make_stack(h,ROCKET){if s.apply_components(&Compound::from([("minecraft:fireworks".into(),signal_component())])).is_ok(){let _=e.spawn_at_location(h,s,0.1);}}
        }
        if !level.with_random(h,|r|r.next_float()<=0.11).unwrap_or(false){return}
        let (Some(now),Some(roll))=(level.game_time(h),level.with_random(h,|r|r.next_int_bound(i32::MAX).unwrap_or(0)as u64))else{return};
        if self.pending.lock().is_ok_and(|mut q|{if q.len()>=MAX_PENDING{false}else{q.push(Wave{player:0,level,origin:at,yaw,roll,due:now+400});true}}){launch(h,level,[at[0],at[1]+10.,at[2]]);}
    }
    pub fn click(&self,side:HostSide,event:&mut RightClickBlockEvent<'_>)->Flow{
        let HostSide::Server(h)=side else{return Flow::Continue};
        let Some(clicked)=event.click.stack.filter(|stack|signal(h,stack))else{return Flow::Continue};
        let uuid=event.click.player;
        let Some(p)=h.players().server_players().into_iter().find(|p|p.uuid()==uuid)else{return Flow::Cancel};
        let (Some(mode),Some(level),Some(experience),Some([yaw,_]))=(p.game_mode(h),p.level(h),p.experience(h),p.entity().rotation(h))else{return Flow::Cancel};
        if mode==GameMode::Spectator||experience.level<XP_COST{
            tell(h,uuid,"黑色苦力怕信号火箭需要 5 级经验");return Flow::Cancel;
        }
        if p.has_item_cooldown(h,ROCKET)!=Some(false)||!yaw.is_finite(){return Flow::Cancel;}
        let (Some(living),Some(now))=(h.living(p.entity()),level.game_time(h))else{return Flow::Cancel};
        let at=event.click.pos;
        let origin=[at[0] as f64+0.5,at[1] as f64+1.,at[2] as f64+0.5];
        if !level.is_loaded(h,[at[0],at[1]+1,at[2]])||p.entity().is_alive(h)!=Some(true){return Flow::Cancel;}
        let roll=level.with_random(h,|r|r.next_int_bound(i32::MAX).unwrap_or(0) as u64).unwrap_or(uuid as u64^now as u64);
        let wave=Wave{player:uuid,level,origin,yaw,roll,due:now.saturating_add(DELAY)};
        if sites(h,wave,room(h,level,origin)).is_empty(){tell(h,uuid,"周围没有安全的增援位置");return Flow::Cancel;}
        let slot=if event.click.hand==Hand::Main{EquipmentSlot::MainHand}else{EquipmentSlot::OffHand};
        let Some(held)=living.equipment(h,slot).filter(|stack|signal(h,stack)&&stack==clicked)else{return Flow::Cancel};
        // Reserve the queue slot before touching the player's XP or hand.
        if !self.pending.lock().is_ok_and(|mut q|{
            if q.len()>=MAX_PENDING||q.iter().any(|w|w.player==uuid){false}else{q.push(wave);true}
        }){tell(h,uuid,"已有待召集的增援");return Flow::Cancel;}
        let remove=mode!=GameMode::Creative;
        let charged=p.set_experience_levels(h,experience.level-XP_COST);
        let mut consumed=false;
        if charged&&remove{
            let remainder=if held.count()==1{Some(None)}else{
                let mut stack=held.clone();stack.set_count(held.count()-1).ok().map(|_|Some(stack))
            };
            if let Some(stack)=remainder{consumed=living.set_equipment(h,slot,stack).ok()==Some(true);}
        }
        if !charged||(remove&&!consumed){
            if let Ok(mut q)=self.pending.lock(){q.retain(|w|w.player!=uuid);}
            if charged{let _=p.set_experience_levels(h,experience.level);}
            tell(h,uuid,"未能支付信号火箭的费用，已取消");return Flow::Cancel;
        }
        let _=p.set_item_cooldown(h,ROCKET,COOLDOWN);
        launch(h,level,origin);living.swing(h,event.click.hand,true);
        tell(h,uuid,"村民增援正在赶来……");
        *event.cancellation_result=InteractionResult::SuccessServer;
        Flow::Cancel
    }
    pub fn tick(&self,h:&mut dyn ServerHost){
        // Keep unready waves in the queue while examining host state. This
        // preserves the admission cap even if a host call reenters the mod.
        let queued=self.pending.lock().map(|q|q.clone()).unwrap_or_default();
        let mut processed=0;
        for wave in queued{
            let now=wave.level.game_time(h);
            if now.is_some_and(|n|n<wave.due)||processed>=2{continue;}
            let removed=self.pending.lock().is_ok_and(|mut q|{
                let n=q.len();
                q.retain(|w|!(w.player==wave.player&&w.level==wave.level&&w.due==wave.due&&w.origin==wave.origin));
                q.len()!=n
            });
            if !removed||now.is_none(){continue;}
            processed+=1;
            if !wave.level.is_loaded(h,wave.origin.map(|v|v.floor() as i32)){continue;}
            let mut spawned=0;
            for (kind,site) in sites(h,wave,room(h,wave.level,wave.origin)){
                if let Some(e)=wave.level.spawn_mob(h,kind,site,SpawnReason::Reinforcement){
                    let _=e.set_rotation(h,wave.yaw,0.);spawned+=1;
                }
            }
            if spawned>0{let _=wave.level.play_sound(h,"minecraft:entity.experience_orb.pickup",wave.origin,SoundSource::Neutral,1.,2.);}
            tell(h,wave.player,&format!("村民增援：{spawned} 名到达"));
        }
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn exact_black_creeper_component(){
        assert!(black_creeper(&signal_component()));
        let make=|shape:&str,colors:Tag|Tag::compound([("explosions",Tag::List(vec![Tag::compound([("shape",Tag::String(shape.into())),("colors",colors)])]))]);
        assert!(black_creeper(&make("creeper",Tag::IntArray(vec![0]))));
        assert!(!black_creeper(&make("creeper",Tag::IntArray(vec![0x1D1D21]))));
        assert!(!black_creeper(&make("creeper",Tag::IntArray(vec![0,0]))));
        assert!(!black_creeper(&make("small_ball",Tag::IntArray(vec![0]))));
        assert!(!black_creeper(&Tag::compound([("explosions",Tag::List(vec![]))])));
    }
    #[test]fn formation_limits_and_rotates(){
        for roll in 0..4096{let f=formation(roll);assert!((4..=8).contains(&f.len()));assert_eq!(&f[..3],&[(SCOUT,0.,10.),(SCOUT,-5.,12.),(SCOUT,5.,12.)]);assert!(REINFORCEMENTS.contains(&f[3].0));}
        let south=rotated([0.,64.,0.],0.,0.,10.);assert!(south[2]>9.9&&south[0].abs()<0.1);
        let west=rotated([0.,64.,0.],90.,0.,10.);assert!(west[0]< -9.9&&west[2].abs()<0.1);
    }
}
