//! Generic humanoid adapter for authorized source skin PNGs. This code is not the
//! source's Java custom geometry/animation engine. The original port skins are retained;
//! newer story-character skins remap the vanilla UV material in their own generator.
use mod_api::{
    BlockEntityDrawContext, ClientHost, CubeFace, EntityRef, EntityRenderState,
    EntityRenderStateModifier, EntityRenderStateValues, EntityRenderer, EquipmentSlot,
    ItemDisplayContext, ItemStack, RegisterEntityRenderStateModifiersEvent,
    RegisterEntityRenderersEvent, Tag,
};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

const NS: &str = "annoying_villagers_nclr:";
const TYPES: &[(&str, &str, Option<&str>, bool)] = &[
    ("animation_mustard","animation_mustard",None,false),
    ("animation_boop","animation_boop",None,false),
    ("animation_villager_king","animation_villager_king",None,false),
    ("animation_red_zombie","animation_red_zombie",None,false),
    ("animation_trained_zombie","animation_trained_zombie",None,false),
    ("bedrock_illager_mage","bedrock_illager_mage",None,false),
    ("bedrock_illager_igniter","bedrock_illager_igniter",None,false),
    ("bedrock_illager_guard","bedrock_illager_guard",None,false),

    ("animation_entity_303","animation_entity_303",None,false),
    ("animation_mrfudgemonkeyz","animation_mrfudgemonkeyz",None,false),
    ("animation_grave","animation_grave",None,false),
    ("animation_notch","animation_notch",None,false),
    ("animation_dinnerbone","animation_dinnerbone",None,false),

    ("bedrock_enchanted_blue_knight","blue_villager_knight",Some("blue_villager_knight_dead"),false),
    ("bedrock_copper_scout","villager_scout",Some("villager_scout_dead"),false),
    ("bedrock_iron_scout","villager_scout",Some("villager_scout_dead"),false),
    ("bedrock_green_archer","green_villager_knight",Some("green_villager_knight_dead"),false),
    (
        "villager_scout",
        "villager_scout",
        Some("villager_scout_dead"),
        false,
    ),
    (
        "villager_scout_captain",
        "villager_scout",
        Some("villager_scout_dead"),
        false,
    ),
    (
        "villager_knight",
        "red_villager_knight",
        Some("red_villager_knight_dead"),
        false,
    ),
    (
        "red_villager_knight",
        "red_villager_knight",
        Some("red_villager_knight_dead"),
        false,
    ),
    (
        "blue_villager_knight",
        "blue_villager_knight",
        Some("blue_villager_knight_dead"),
        false,
    ),
    (
        "green_villager_knight",
        "green_villager_knight",
        Some("green_villager_knight_dead"),
        false,
    ),
    (
        "purple_villager_knight",
        "purple_villager_knight",
        Some("purple_villager_knight_dead"),
        false,
    ),
    ("blue_demon", "blue_demon", None, false),
    ("elite_herobrine_knocked", "boss_skin/elite_herobrine", None, false),
    ("steve", "steve", Some("steve_dead"), false),
    ("player_low", "steve", Some("steve_dead"), false),
    ("player_mid", "steve", Some("steve_dead"), false),
    ("player_high", "steve", Some("steve_dead"), false),
    ("angry_steve", "angry_steve", None, false),
    ("alex", "alex", Some("alex_dead"), true),
    ("chris", "chris", Some("chris_dead"), false),
    ("infected_player_npc", "steve_dead", Some("steve_dead"), false),
    ("infected_chris", "chris_dead", Some("chris_dead"), false),
    ("infected_the_most_moist_burrit0","steve_dead",Some("steve_dead"),false),
    ("jev", "jev", Some("jev_dead"), true),
    ("herobrine_clone", "boss_skin/herobrine", None, false),
    (
        "shadow_herobrine_clone",
        "boss_skin/shadow_herobrine",
        None,
        false,
    ),
    (
        "transporter_herobrine_clone",
        "boss_skin/transporter_herobrine",
        None,
        false,
    ),
    ("herobrine_greg", "boss_skin/greg", None, false),
    ("low_herobrine_clone", "boss_skin/herobrine", None, false),
    (
        "low_shadow_herobrine_clone",
        "boss_skin/shadow_herobrine",
        None,
        false,
    ),
    ("herobrine_7", "boss_skin/elite_herobrine", None, false),
    ("null", "boss_skin/null", None, false),
    (
        "armored_herobrine",
        "boss_skin/shadow_herobrine",
        None,
        false,
    ),
    (
        "shadow_herobrine",
        "boss_skin/shadow_herobrine",
        None,
        false,
    ),
    ("glaive_herobrine", "boss_skin/elite_herobrine", None, false),
    ("reaper_herobrine", "boss_skin/elite_herobrine", None, false),
    (
        "swordsman_herobrine",
        "boss_skin/elite_herobrine",
        None,
        false,
    ),
    (
        "sledgehammer_herobrine",
        "boss_skin/elite_herobrine",
        None,
        false,
    ),
    ("aegis_herobrine", "boss_skin/elite_herobrine", None, false),
];

type Held = Arc<Mutex<HashMap<u32, [Option<ItemStack>; 3]>>>;
#[derive(Default)]
pub struct SkinRenderers {
    pub poses: Arc<super::poses::Poses>,
    held: Held,
}
impl SkinRenderers {
    pub fn register(&self, event: &mut RegisterEntityRenderersEvent<'_>) {
        // The nine golems keep their native meshes as requested. New story
        // characters use independent posed geometry and real vanilla-derived skins.
        event.renderers.register(super::animation_cast::JOE.to_owned(),Arc::new(super::character_visuals::Joe));
        event.renderers.register(format!("{NS}bbq"), Arc::new(Companion{g:false,axe:false,variant:0,held:Arc::clone(&self.held)}));
        event.renderers.register(super::reaper_dragons::DRAGON.to_string(),Arc::new(DragonRenderer(false)));
        event.renderers.register(super::reaper_dragons::CRYSTAL.to_string(),Arc::new(DragonRenderer(true)));
        event.renderers.register(super::elite_knocked::WARDEN.to_string(),Arc::new(AvWardenRenderer));
        event.renderers.register(super::golem_arms::KIND.to_string(),Arc::new(GolemArmsRenderer));
        event.renderers.register(super::black_fire::KIND.to_string(),Arc::new(BlackFireRenderer));
        event.renderers.register(super::vacuum_slice::KIND.to_string(),Arc::new(VacuumRenderer));
        for key in [super::hazards::PHASE,super::hazards::AREA]{event.renderers.register(key.to_string(),Arc::new(InvisibleHazardRenderer));}
        event.renderers.register(super::hazards::HOLE.to_string(),Arc::new(BlackHoleRenderer));
        event.renderers.register(super::transport::KIND.to_string(),Arc::new(PortalRenderer));
        event.renderers.register(super::snake::KIND.to_string(),Arc::new(SnakeRenderer));
        event.renderers.register(super::earth::WALL.to_string(),Arc::new(EarthRenderer(false)));
        event.renderers.register(super::earth::FLOAT.to_string(),Arc::new(EarthRenderer(false)));
        event.renderers.register(super::earth::SHOT.to_string(),Arc::new(EarthRenderer(true)));
        event.renderers.register(super::earth::SHOCK.to_string(),Arc::new(EarthRenderer(false)));
        event.renderers.register(super::null_skeletons::KIND.to_string(),Arc::new(NullSkeletonRenderer{held:Arc::clone(&self.held)}));
        for id in super::null_weapons::KINDS{
            event.renderers.register(id.to_string(),Arc::new(FloatingNullTool{held:Arc::clone(&self.held)}));
        }
        for &(id, skin, dead, slim) in TYPES {
            event.renderers.register(
                format!("{NS}{id}"),
                Arc::new(SkinRenderer {
                    texture: if skin.starts_with("boss_skin/") {
                        format!("{NS}item/{skin}")
                    } else {
                        format!("{NS}item/npc_skin/{skin}")
                    },
                    dead: dead.map(|s| format!("{NS}item/npc_skin/{s}")),
                    death_style: super::rig_pose::death_style(id),
                    slim,
                    role: super::character_visuals::Role::from(id),
                    held: Arc::clone(&self.held),
                }),
            );
        }
    }
    pub fn modifiers(&self, event: &mut RegisterEntityRenderStateModifiersEvent<'_>) {
        let capture = Arc::new(EquipmentCapture(Arc::clone(&self.held), self.poses.clone()));
        event
            .modifiers
            .register(format!("{NS}iron_golem_warrior"), capture.clone());
        for k in [super::bedrock_extras::AXE_GOLEM,super::bedrock_extras::ENCHANT_GOLEM,super::bedrock_extras::SQUALL,super::animation_cast::CONSTRUCT,super::animation_cast::HOTDOG,super::animation_cast::BERRY,super::animation_cast::DOUG,super::animation_cast::NETHERITE,super::animation_cast::JOE,super::reaper_dragons::DRAGON]{event.modifiers.register(k.to_string(),capture.clone());}
        event.modifiers.register(super::null_skeletons::KIND.to_string(),capture.clone());
        event.modifiers.register(super::elite_knocked::WARDEN.to_string(),capture.clone());
        event.modifiers.register(super::golem_arms::KIND.to_string(),capture.clone());
        event.modifiers.register(super::blue_sauces::BBQ.to_string(),capture.clone());
        for id in super::null_weapons::KINDS{event.modifiers.register(id.to_string(),capture.clone());}
        for &(id, ..) in TYPES {
            event
                .modifiers
                .register(format!("{NS}{id}"), capture.clone());
        }
    }
}
#[derive(Clone)]
struct LocomotionObservation{uuid:u128,dim:String,tick:i64,pos:[f64;3],speed:Option<f64>}
static LOCOMOTION_MOTION:LazyLock<Mutex<HashMap<u32,LocomotionObservation>>>=LazyLock::new(||Mutex::new(HashMap::new()));
fn observed_motion(h:&dyn ClientHost,e:EntityRef)->Option<f64>{
 let velocity=e.velocity(h).map(|v|v[0].hypot(v[2])).filter(|v|v.is_finite());
 let Some((uuid,level,pos))=e.known_uuid(h).zip(e.level(h)).zip(e.position(h)).map(|((u,l),p)|(u,l,p))else{return velocity};
 let Some(tick)=level.game_time(h)else{return velocity};
 if !pos.iter().all(|v|v.is_finite()){return velocity}
 let dim=level.dimension_id().to_string();
 let mut map=LOCOMOTION_MOTION.lock().ok()?;
 let old=map.get(&e.id()).filter(|o|o.uuid==uuid&&o.dim==dim);
 let delta=old.and_then(|o|{
  if tick==o.tick{return o.speed}
  let dt=tick.checked_sub(o.tick)?;if !(1..=20).contains(&dt){return None}
  let d=(pos[0]-o.pos[0]).hypot(pos[2]-o.pos[2])/(dt as f64);(d.is_finite()&&d<=2.).then_some(d)
 });
 if map.len()>=512&&!map.contains_key(&e.id()){map.clear();}
 map.insert(e.id(),LocomotionObservation{uuid,dim,tick,pos,speed:delta});
 match (velocity,delta){(Some(v),Some(d))=>Some(v.max(d)),(a,b)=>a.or(b)}
}
struct EquipmentCapture(Held, Arc<super::poses::Poses>);
impl EntityRenderStateModifier for EquipmentCapture {
    fn modify(
        &self,
        host: &dyn ClientHost,
        entity: EntityRef,
        values: &mut EntityRenderStateValues,
    ) -> Result<(), String> {
        // Capture actual synchronized equipment, not the renderer's assumed defaults.
        let mut hands = host
            .living(entity)
            .map(|l| {
                [
                    l.equipment(host, EquipmentSlot::MainHand),
                    l.equipment(host, EquipmentSlot::OffHand),
                    l.equipment(host, EquipmentSlot::Head),
                ]
            })
            .unwrap_or_default();
        // The custom renderer replaces vanilla equipment layers; capture only actual
        // synchronized equipped items, never infer armour from the character type.
        if let Some(living) = host.living(entity) {
            for (i, slot) in [
                EquipmentSlot::Head,
                EquipmentSlot::Chest,
                EquipmentSlot::Legs,
                EquipmentSlot::Feet,
            ]
            .into_iter()
            .enumerate()
            {
                if let Some(stack)=living.equipment(host,slot){
                    if let Some((texture,height))=super::armor::armor_asset(&stack.item().id(host),i){
                        let entry=format!("{texture}|{height}");
                        values.set(format!("av_armor_{i}"),Tag::String(entry.as_str().into()));
                        if !stack.enchantments().is_empty(){values.set(format!("av_armor_glint_{i}"),Tag::Int(1));}
                    }
                }
            }
        }
        // The synchronized equipment gives distinct ready poses without a Java animation engine.
        let kind=entity.kind(host).map(|k|k.id(host)).unwrap_or_default();
        let action=self.1.read(host,entity);
        let action=if kind==super::elite_knocked::KNOCKED{Some(super::poses::elite_body_visual(action))}
            else{action.filter(|(a,_)|!super::poses::elite_body_pose(*a))};
        let main=hands[0].as_ref().map(|s|s.item().id(host)).unwrap_or_default();
        let off=hands[1].as_ref().map(|s|s.item().id(host)).unwrap_or_default();
        let used=host.living(entity).and_then(|l|l.used_item_hand(host));
        let utility=action.and_then(|(id,t)|super::rig_pose::utility_choice(&kind,&main,&off,used,id).map(|(clip,mirror)|(clip,mirror,t)));
        if let Some((clip,mirror,t))=utility{
            values.set("av_utility",Tag::Int(i32::from(clip)));
            values.set("av_utility_tick",Tag::Int(t));
            values.set("av_utility_mirror",Tag::Int(i32::from(mirror)));
        }
        if action.is_none()||utility.is_some(){
            if let Some(style)=super::rig_combo::locomotion_style(&kind,&main,&off).or_else(||utility.map(|_|super::rig_combo::Locomotion::Unarmed)){
                let flags=i32::from(entity.is_passenger(host)==Some(true))|
                  (i32::from(host.mob(entity).is_some_and(|m|m.no_ai(host)==Some(true)))<<1)|
                  (i32::from(entity.is_shift_key_down(host)==Some(true))<<2)|
                  (i32::from(entity.is_sprinting(host)==Some(true))<<3)|
                  (i32::from(entity.on_ground(host)==Some(false))<<4);
                let speed=observed_motion(host,entity).map(|v|(v*10000.).clamp(0.,20000.) as i32).unwrap_or(-1);
                let attribute=host.living(entity).and_then(|l|l.attribute_value(host,"minecraft:movement_speed")).filter(|v|v.is_finite()).unwrap_or(0.);
                values.set("av_loco_style",Tag::Int(style as i32));values.set("av_loco_flags",Tag::Int(flags));
                values.set("av_loco_speed",Tag::Int(speed));values.set("av_loco_attr",Tag::Int((attribute*10000.).clamp(0.,20000.)as i32));
            }
        }
        if matches!(action,Some((super::poses::BLOCK|super::poses::PARRY,_))){values.set("av_guard".to_string(),Tag::Int(1));}
        if let Some((a,_))=action{if (super::poses::SAUCE_BBQ..=super::poses::SAUCE_ONION).contains(&a){values.set("av_sauce_role".to_owned(),Tag::Int(i32::from(a-super::poses::SAUCE_BBQ)));}}
        if let Some((super::poses::NULL_SPIN,t))=action{values.set("av_null_spin".to_owned(),Tag::Int(t));}
        if let Some((super::poses::NULL_STRIKE,t))=action{values.set("av_null_strike".to_owned(),Tag::Int(t));}
        if let Some((a,t))=action.filter(|(a,_)|(super::poses::BLUE_THROW_MAIN..=super::poses::STUN_FLINCH).contains(a)){
            values.set("av_blue_pose".to_owned(),Tag::Int(i32::from(a)));
            values.set("av_blue_pose_tick".to_owned(),Tag::Int(t));
            // Original weapon remains in inventory; only hide the released
            // trident in this client's short compatible follow-through.
            if t<9{
                if matches!(a,super::poses::BLUE_THROW_MAIN|super::poses::BLUE_THROW_BOTH)&&hands[0].as_ref().is_some_and(|s|s.item().id(host)==super::blue_tridents::ITEM){hands[0]=None;}
                if matches!(a,super::poses::BLUE_THROW_OFF|super::poses::BLUE_THROW_BOTH)&&hands[1].as_ref().is_some_and(|s|s.item().id(host)==super::blue_tridents::ITEM){hands[1]=None;}
            }
        }


        if let Some((a,t))=action{
            if super::rig_combo::obsidian_hide_main(a,t)&&(super::rig_combo::obsidian_weapon(&main)||main=="annoying_villagers_nclr:shadow_obsidian_sword"){hands[0]=None;}
            if super::rig_combo::obsidian_hide_off(a,t)&&matches!(off.as_str(),"annoying_villagers_nclr:shadow_obsidian_sword"|"annoying_villagers_nclr:shadow_obsidian_pillar"){hands[1]=None;}
        }
        if let Some((a, _)) = action {
            if (a == super::poses::EAT && !utility.is_some_and(|(clip,_,_)|clip==2)) || a == super::poses::PEARL {
                let id = if a == super::poses::EAT {
                    "minecraft:golden_apple"
                } else {
                    "minecraft:ender_pearl"
                };
                hands[1] = mod_api::Identifier::parse(id)
                    .ok()
                    .and_then(|i| host.item_key(&i))
                    .map(ItemStack::of);
            }
        }
        let bow_pose=match action{
            Some((super::poses::BOW_MAIN|super::poses::BOW_RELEASE_MAIN,_)) if hands[0].as_ref().is_some_and(|s|s.item().id(host)=="minecraft:bow")=>Some(0usize),
            Some((super::poses::BOW_OFF|super::poses::BOW_RELEASE_OFF,_)) if hands[1].as_ref().is_some_and(|s|s.item().id(host)=="minecraft:bow")=>Some(1usize),
            _=>None,
        };
        // Hide the other held item for this visual draw pose only.
        if let Some(i)=bow_pose{hands[1-i]=None;}
        if let Some((id,t))=action.filter(|(id,_)|*id==super::poses::ROD_CAST||*id==super::poses::NULL_CHARGE||*id==super::poses::NULL_SUMMON||*id==super::poses::NULL_RELEASE||super::poses::blue_ceremony(*id)||super::poses::elite_body_pose(*id)||super::poses::authored_reaction(*id)||super::rig_combo::by_code(*id).is_some()){
            values.set("av_rig_combo".to_string(),Tag::Int(id as i32));
            values.set("av_rig_combo_tick".to_string(),Tag::Int(t));
        }
        if let Some((super::poses::STRIKE, t)) = action {
            values.set("av_strike".to_string(), Tag::Int(t));
            let heavy = hands[0].as_ref().is_some_and(|v| {
                let id = v.item().id(host);
                id.contains("hammer") || id.ends_with("axe")
            });
            let now = entity
                .level(host)
                .and_then(|l| l.game_time(host))
                .unwrap_or(0);
            values.set(
                "av_style".to_string(),
                Tag::Int(if heavy {
                    2
                } else {
                    ((now - i64::from(t)).div_euclid(3) + i64::from(entity.id())).rem_euclid(2)
                        as i32
                }),
            );
        }
        for (i, hand) in hands[..2].iter().enumerate() {
            let pose = hand.as_ref().map(|s| s.item().id(host)).map_or(0, |id| {
                if id == "annoying_villagers_nclr:hook_gun" {
                    2
                } else if id == "annoying_villagers_nclr:blue_demon_trident" {
                    1
                } else if super::tactics::is_shield(&id) {
                    if i == 1 && matches!(action, Some((super::poses::BLOCK, _))) {
                        4
                    } else {
                        3
                    }
                } else {
                    0
                }
            });
            let pose = match (i, action) {
                (0, Some((super::poses::PARRY, _))) => 6,
                (1, Some((super::poses::PARRY, _))) => 4,
                (1, Some((super::poses::EAT, _))) => 5,
                (1, Some((super::poses::PEARL, _))) => 7,
                _ => pose,
            };
            let pose=if let Some(bow)=bow_pose{if i==bow{8}else{9}}else{pose};
            values.set(format!("av_hand_{i}"), Tag::Int(pose));
        }
        if let Ok(mut cache) = self.0.lock() {
            if cache.len() >= 512 && !cache.contains_key(&entity.id()) {
                cache.clear();
            }
            cache.insert(entity.id(), hands);
        }
        Ok(())
    }
}

struct SkinRenderer {
    texture: String,
    dead: Option<String>,
    death_style: u8,
    slim: bool,
    role: super::character_visuals::Role,
    held: Held,
}
// In the SDK entity frame yaw zero faces +Z (south), unlike the vanilla
// Java model-space convention (front -Z). A custom actor can report a stale
// relative head angle after a target switch; avoid its head turning behind
// the torso. Textures remain in their authored UV layout.
fn head_yaw(delta:f32)->f32{if delta.is_finite(){-((delta+180.).rem_euclid(360.)-180.).clamp(-70.,70.)}else{0.}}
fn guard_helmet(a:Option<&(String,u8,u32)>)->bool{
 a.is_some_and(|(tex,_,_)|tex.ends_with("/villager_scout")||tex.ends_with("_villager_knight"))
}
// Source scout/knight hats are 3D items, not humanoid armour head sheets.
// Their 8-texel interior is offset from the authored item's 8,8,8 origin.
// Align the cavity to the actual 8x8x8 head, turn its -Z face toward +Z,
// and bypass the source oversized 1.6x vanilla Head display transform.
fn helmet_fit(scout:bool)->([f32;3],f32){
 let scale=1.045;
 let center=if scout{9.}else{7.};
 let horizontal=(center-8.)*scale/16.;
 ([horizontal,(28.+scale)/16.,horizontal],scale)
}
fn draw_guard_helmet(draw:&mut dyn BlockEntityDrawContext,stack:&ItemStack,scout:bool,id:u32,tint:u32)->bool{
 let (at,scale)=helmet_fit(scout);
 draw.push();
 draw.translate(at);
 draw.rotate_about([0.,1.,0.],180.,[0.;3]);
 draw.scale([scale;3]);
 let ok=draw.item_tinted(stack,ItemDisplayContext::None,None,id as i32,0xff000000|tint);
 draw.pop();ok
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
    [x / 4., y / 4., (x + w) / 4., (y + h) / 4.]
}
// Standard 64x64 skin UV layout. The SDK takes UVs in units of 16 per complete sprite;
// high-resolution versions of the same layout therefore need no resampling.
pub(crate) fn part(
    draw: &mut dyn BlockEntityDrawContext,
    tex: &str,
    lo: [f32; 3],
    hi: [f32; 3],
    u: f32,
    v: f32,
    w: f32,
    h: f32,
    depth: f32,
    tint: u32,
) -> bool {
    let uv = [
        rect(u + depth + w, v, w, depth),          // down
        rect(u + depth, v, w, depth),              // up
        rect(u + 2. * depth + w, v + depth, w, h), // north: back
        rect(u + depth, v + depth, w, h),          // south: front
        rect(u, v + depth, depth, h),              // west
        rect(u + depth + w, v + depth, depth, h),  // east
    ];
    draw.cube(
        lo,
        hi,
        uv.map(|p| Some(CubeFace::new(tex).with_uv(p))),
        tint,
    )
}
fn expanded(
    draw: &mut dyn BlockEntityDrawContext,
    tex: &str,
    lo: [f32; 3],
    hi: [f32; 3],
    u: f32,
    v: f32,
    w: f32,
    h: f32,
    d: f32,
    tint: u32,
) {
    let lo = lo.map(|v| v - 0.22);
    let hi = hi.map(|v| v + 0.22);
    let _ = part(draw, tex, lo, hi, u, v, w, h, d, tint);
}
// Minecraft humanoid armor uses a 64-wide UV layout; most source sheets are
// 64x32, whereas a small number are 64x64. UVs below are sprite-relative.
fn armor_uv(u: f32, v: f32, w: f32, h: f32, d: f32, height: u8) -> [[f32; 4]; 6] {
    let y = if height == 32 { 2.0 } else { 4.0 };
    let r = |x: f32, y0: f32, w0: f32, h0: f32| [x / 4., y0 / y, (x + w0) / 4., (y0 + h0) / y];
    [
        r(u + d + w, v, w, d),
        r(u + d, v, w, d),
        r(u + 2. * d + w, v + d, w, h),
        r(u + d, v + d, w, h),
        r(u, v + d, d, h),
        r(u + d + w, v + d, d, h),
    ]
}
fn armor_part(
    draw: &mut dyn BlockEntityDrawContext,
    armor: Option<&(String, u8, u32)>,
    lo: [f32; 3],
    hi: [f32; 3],
    u: f32,
    v: f32,
    w: f32,
    h: f32,
    d: f32,
    inflate: f32,
    tint: u32,
) {
    let Some((tex, height, glint)) = armor else { return };
    let tint=if tint==0xffffff{*glint}else{tint};
    let uv = armor_uv(u, v, w, h, d, *height);
    let _ = draw.cube(
        lo.map(|x| x - inflate),
        hi.map(|x| x + inflate),
        uv.map(|p| Some(CubeFace::new(tex).with_uv(p))),
        tint,
    );
}
// Split a conventional 12-pixel limb into two 6-pixel rig segments;
 // preserve the authored skin/armor side UVs instead of stretching the atlas.
fn segment_uv(u:f32,v:f32,w:f32,depth:f32,offset:f32,height:u8)->[[f32;4];6]{
    let mut uv=armor_uv(u,v,w,12.,depth,height);
    let y=if height==32{2.}else{4.};
    for r in &mut uv[2..]{r[1]+=offset/y;r[3]=r[1]+6./y;}
    uv
}
fn segment_skin(draw:&mut dyn BlockEntityDrawContext,tex:&str,lo:[f32;3],hi:[f32;3],u:f32,v:f32,w:f32,offset:f32,inflate:f32,tint:u32)->bool{
    draw.cube(lo.map(|x|x-inflate),hi.map(|x|x+inflate),segment_uv(u,v,w,4.,offset,64).map(|p|Some(CubeFace::new(tex).with_uv(p))),tint)
}
fn segment_armor(draw:&mut dyn BlockEntityDrawContext,armor:Option<&(String,u8,u32)>,lo:[f32;3],hi:[f32;3],u:f32,v:f32,offset:f32,inflate:f32,tint:u32){
    let Some((tex,height,glint))=armor else{return};
    let _=draw.cube(lo.map(|x|x-inflate),hi.map(|x|x+inflate),segment_uv(u,v,4.,4.,offset,*height).map(|p|Some(CubeFace::new(tex).with_uv(p))),if tint==0xffffff{*glint}else{tint});
}
fn armor_from_state(e: &EntityRenderState, i: usize) -> Option<(String, u8, u32)> {
    let Tag::String(value) = e.values.get(&format!("av_armor_{i}"))? else {
        return None;
    };
    let raw = value.to_string().ok()?;
    let (texture, height) = raw.rsplit_once('|')?;
    let height = height.parse::<u8>().ok()?;
    if height != 32 && height != 64 {
        return None;
    }
    let color=if matches!(e.values.get(&format!("av_armor_glint_{i}")),Some(Tag::Int(1))){let g=(217.+(e.age*0.21).sin()*18.)as u32;0xef0000|(g<<8)|0xff}else{0xffffff};
    Some((texture.to_owned(), height,color))
}
impl EntityRenderer for SkinRenderer {
    fn submit(
        &self,
        e: &EntityRenderState,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(l) = e.living else {
            return Err("missing living state".into());
        };
        let tex = if l.death_time > 0.0 {
            self.dead.as_deref().unwrap_or(&self.texture)
        } else {
            &self.texture
        };
        let tint = if l.has_red_overlay {
            0xff8c8c
        } else {
            0xffffff
        };
        let size = (l.scale * l.age_scale).clamp(0.05, 8.);
        let step =
            (l.walk_animation_pos * 0.6662).cos() * l.walk_animation_speed.clamp(0., 1.) * 64.;
        draw.push();
        let style = match e.values.get("av_style") {
            Some(Tag::Int(v)) => *v,
            _ => 0,
        };
        let (weight, twist, sweep, pitch) = match e.values.get("av_strike") {
            Some(Tag::Int(t)) if l.death_time <= 0. => {
                super::choreo::motion((*t as f32 + e.age.fract()) / 7., style)
            }
            _ => (0., 0., 0., 0.),
        };
        use super::rig_pose::{self,Anchor};
        let attack_rig=match(e.values.get("av_rig_combo"),e.values.get("av_rig_combo_tick")){
            (Some(Tag::Int(id)),Some(Tag::Int(t))) if l.death_time<=0. =>rig_pose::sample(u16::try_from(*id).unwrap_or(0),*t as f32+e.age.fract()),
            _=>None
        };
        let val=|k:&str|match e.values.get(k){Some(Tag::Int(v))=>Some(*v),_=>None};
        let utility_code=val("av_utility").and_then(|v|u8::try_from(v).ok());
        let locomotion=if attack_rig.is_none()&&l.death_time<=0.&&matches!(l.pose,mod_api::Pose::Standing|mod_api::Pose::Crouching){
            let flags=val("av_loco_flags").unwrap_or(0)|if l.pose==mod_api::Pose::Crouching{4}else{0};
            val("av_loco_style").and_then(|v|u8::try_from(v).ok())
              .and_then(|s|{
                  // Source ModelRig forces the authored walk base for bow layers,
                  // but passenger and no-AI remain higher priority.
                  if utility_code.is_some_and(rig_pose::bow_utility)&&flags&3==0{
                      Some((match s{3|10=>6,4=>9,5=>12,6|9=>15,8=>19,_=>2},false))
                  }else{super::rig_combo::locomotion_code(s,l.walk_animation_speed,
                    val("av_loco_speed").filter(|v|*v>=0).map(|v|f64::from(v)/10000.),
                    f64::from(val("av_loco_attr").unwrap_or(0))/10000.,flags,l.is_in_water)}
              })
              .and_then(|(id,run)|rig_pose::sample_locomotion(id,e.age,run))
        }else{None};
        let utility=if attack_rig.is_none()&&l.death_time<=0.{
            utility_code.zip(val("av_utility_tick")).and_then(|(id,t)|rig_pose::layer_utility(
                locomotion,id,t as f32+e.age.fract(),l.x_rot,val("av_utility_mirror")==Some(1)))
        }else{None};
        let death_rig=rig_pose::sample_death(self.death_style,l.death_time);
        let rig=death_rig.or(attack_rig).or(utility).or(locomotion);
        let combo=match(e.values.get("av_rig_combo"),e.values.get("av_rig_combo_tick")){
            (Some(Tag::Int(id)),Some(Tag::Int(t))) if l.death_time<=0. && rig.is_none() =>super::rig_combo::by_code(u16::try_from(*id).unwrap_or(0)).map(|spec|super::rig_combo::motion(spec,*t as f32+e.age.fract())),
            _=>None
        };
        let blue=if death_rig.is_some(){0}else{match e.values.get("av_blue_pose"){Some(Tag::Int(v))=>u16::try_from(*v).unwrap_or(0),_=>0}};
        let bt=match e.values.get("av_blue_pose_tick"){Some(Tag::Int(v))=>*v as f32,_=>0.};
        draw.rotate_about([0., 1., 0.], -l.body_rot, [0.; 3]);
        if blue==super::poses::STUN_FLINCH{draw.rotate_about([1.,0.,0.],-18.*(1.-bt/8.).max(0.),[0.,0.8,0.]);}
        if rig.is_none()&&(blue==super::poses::STUN_BACK){draw.rotate_about([1.,0.,0.],-16.*(1.-bt/21.).max(0.),[0.,0.8,0.]);}
        if rig.is_none()&&(blue==super::poses::STUN_LEFT||blue==super::poses::STUN_RIGHT){draw.rotate_about([0.,0.,1.],if blue==super::poses::STUN_LEFT{-18.}else{18.},[0.,0.9,0.]);}
        if rig.is_none()&&(blue==super::poses::STUN_DOWN){draw.rotate_about([1.,0.,0.],(bt/5.).clamp(0.,1.)*77.,[0.,0.2,0.]);}
        if rig.is_none()&&blue==super::poses::KNOCKED{draw.rotate_about([1.,0.,0.],57.,[0.,0.35,0.]);}
        if rig.is_none()&&blue==super::poses::BLUE_DEATH{draw.rotate_about([1.,0.,0.],35.,[0.,0.6,0.]);}
        if rig.is_none()&&blue==super::poses::BLUE_TRANSFORM{draw.rotate_about([1.,0.,0.],8.+(bt*0.17).sin()*4.,[0.,0.7,0.]);}
        draw.rotate_about([0., 1., 0.], twist * 0.48+combo.map_or(0.,|m|m.body_yaw), [0., 0.8, 0.]);
        draw.rotate_about([1., 0., 0.], -weight * 6.+combo.map_or(0.,|m|m.body_pitch), [0., 0.8, 0.]);
        draw.scale([size; 3]);
        // Inverted model includes the 35.25-pixel hat. A half-height pivot
        // keeps the brim/crown clear of the floor, including at scaled size.
        if self.role==super::character_visuals::Role::Dinnerbone{draw.rotate_about([0.,0.,1.],180.,[0.,1.125,0.]);}
        // Ceremonial root translations are visual-only; the actor stays locked
        // at its real server position, so apply the authored horizontal offset once.
        if let (Some(frame),Some(Tag::Int(id)))=(attack_rig,e.values.get("av_rig_combo")){
            let code=u16::try_from(*id).unwrap_or(0);
            if super::poses::blue_ceremony(code)||super::poses::elite_body_pose(code){draw.translate(rig_pose::death_root(frame));}
        }
        if let Some(frame)=death_rig{
            draw.translate(rig_pose::death_root(frame));
        }else if l.death_time > 0.0 {
            draw.rotate_about(
                [0., 0., 1.],
                (l.death_time / 20.).clamp(0., 1.).sqrt() * 90.,
                [0., 0.15, 0.],
            );
        }
        let armor: [Option<(String, u8, u32)>; 4] = std::array::from_fn(|i| armor_from_state(e, i));
        // torso, feet at zero, and independently posed head.
        draw.push();
        if let Some(frame)=rig{rig_pose::top(draw,frame,Anchor::Body,[0.,1.5,0.]);}
        let mut ok = part(
            draw,
            tex,
            [-4., 12., -2.],
            [4., 24., 2.],
            16.,
            16.,
            8.,
            12.,
            4.,
            tint,
        );
        expanded(
            draw,
            tex,
            [-4., 12., -2.],
            [4., 24., 2.],
            16.,
            32.,
            8.,
            12.,
            4.,
            tint,
        );
        armor_part(
            draw,
            armor[1].as_ref(),
            [-4., 12., -2.],
            [4., 24., 2.],
            16.,
            16.,
            8.,
            12.,
            4.,
            0.48,
            tint,
        );
        armor_part(
            draw,
            armor[2].as_ref(),
            [-4., 12., -2.],
            [4., 24., 2.],
            16.,
            16.,
            8.,
            12.,
            4.,
            0.30,
            tint,
        );
        super::character_visuals::body(self.role,draw,tint);
        draw.pop();
        let hands = self.held.lock().ok().and_then(|m|m.get(&e.id).cloned()).unwrap_or_default();
        draw.push();
        if let Some(frame)=rig{rig_pose::top(draw,frame,Anchor::Head,[0.,1.5,0.]);}
        if rig.is_none()||locomotion.is_some(){
            draw.rotate_about([0., 1., 0.], head_yaw(l.y_rot), [0., 1.5, 0.]);
            draw.rotate_about([1., 0., 0.], l.x_rot, [0., 1.5, 0.]);
        }
        ok &= part(
            draw,
            tex,
            [-4., 24., -4.],
            [4., 32., 4.],
            0.,
            0.,
            8.,
            8.,
            8.,
            tint,
        );
        let fitted=guard_helmet(armor[0].as_ref());
        if !fitted && self.role.head_shell() {expanded(
            draw,
            tex,
            [-4., 24., -4.],
            [4., 32., 4.],
            32.,
            0.,
            8.,
            8.,
            8.,
            tint,
        );}
        super::character_visuals::head(self.role,draw,tint);
        let drawn=fitted && hands[2].as_ref().is_some_and(|stack|{
            draw_guard_helmet(draw,stack,armor[0].as_ref().is_some_and(|(t,_,_)|t.ends_with("/villager_scout")),e.id,tint)
        });
        if !drawn {
            armor_part(
                draw,armor[0].as_ref(),[-4.,24.,-4.],[4.,32.,4.],
                0.,0.,8.,8.,8.,if fitted{0.18}else{0.48},tint,
            );
        }
        draw.pop();
        for (i, sign) in [(-1.0_f32), (1.0_f32)].into_iter().enumerate() {
            let (x0, x1, u, v, ou, ov) = if i == 0 {
                (-4., 0., 0., 16., 0., 32.)
            } else {
                (0., 4., 16., 48., 0., 48.)
            };
            draw.push();
            if let Some(frame)=rig{
                let mid=(x0+x1)/32.;
                let (leg,lower)=if i==0{(Anchor::RightLeg,Anchor::RightLowerLeg)}else{(Anchor::LeftLeg,Anchor::LeftLowerLeg)};
                rig_pose::top(draw,frame,leg,[mid,0.75,0.]);
                for seg in 0..2{
                    draw.push();
                    let (y0,y1,offset)=if seg==0{(6.,12.,0.)}else{rig_pose::child(draw,frame,lower,[mid,0.375,0.]);(0.,6.,6.)};
                    let lo=[x0,y0,-2.];let hi=[x1,y1,2.];
                    ok &= segment_skin(draw,tex,lo,hi,u,v,4.,offset,0.,tint);
                    let _=segment_skin(draw,tex,lo,hi,ou,ov,4.,offset,0.22,tint);
                    segment_armor(draw,armor[2].as_ref(),lo,hi,0.,16.,offset,0.30,tint);
                    segment_armor(draw,armor[3].as_ref(),lo,hi,0.,16.,offset,0.48,tint);
                    draw.pop();
                }
            }else{
            draw.rotate_about([1., 0., 0.], step * sign, [(x0 + x1) / 32., 0.75, 0.]);
            ok &= part(
                draw,
                tex,
                [x0, 0., -2.],
                [x1, 12., 2.],
                u,
                v,
                4.,
                12.,
                4.,
                tint,
            );
            expanded(
                draw,
                tex,
                [x0, 0., -2.],
                [x1, 12., 2.],
                ou,
                ov,
                4.,
                12.,
                4.,
                tint,
            );
            armor_part(
                draw,
                armor[2].as_ref(),
                [x0, 0., -2.],
                [x1, 12., 2.],
                0.,
                16.,
                4.,
                12.,
                4.,
                0.30,
                tint,
            );
            armor_part(
                draw,
                armor[3].as_ref(),
                [x0, 0., -2.],
                [x1, 12., 2.],
                0.,
                16.,
                4.,
                12.,
                4.,
                0.48,
                tint,
            );
            }
            draw.pop();
            let width = if self.slim { 3.0 } else { 4.0 };
            let (ax0, ax1, au, av, ou, ov) = if i == 0 {
                (-4. - width, -4., 40., 16., 40., 32.)
            } else {
                (4., 4. + width, 32., 48., 48., 48.)
            };
            let mid = (ax0 + ax1) / 32.;
            draw.push();
            if let Some(frame)=rig{
                let (arm,hand,tool)=if i==0{(Anchor::RightArm,Anchor::RightHand,Anchor::RightTool)}else{(Anchor::LeftArm,Anchor::LeftHand,Anchor::LeftTool)};
                rig_pose::top(draw,frame,arm,[mid,1.375,0.]);
                for seg in 0..2{
                    draw.push();
                    let (y0,y1,offset)=if seg==0{(18.,24.,0.)}else{rig_pose::child(draw,frame,hand,[mid,1.125,0.]);(12.,18.,6.)};
                    let lo=[ax0,y0,-2.];let hi=[ax1,y1,2.];
                    ok &= segment_skin(draw,tex,lo,hi,au,av,width,offset,0.,tint);
                    let _=segment_skin(draw,tex,lo,hi,ou,ov,width,offset,0.22,tint);
                    segment_armor(draw,armor[1].as_ref(),lo,hi,40.,16.,offset,0.48,tint);
                    let upper=matches!(self.role,super::character_visuals::Role::King|super::character_visuals::Role::IllagerGuard);
                    if (seg==0)==upper{super::character_visuals::arm(self.role,draw,ax0,ax1,tint);}
                    if seg==1{if let Some(stack)=&hands[i]{
                        draw.push();
                        rig_pose::child(draw,frame,tool,[mid,0.75,0.]);
                        draw.translate([mid,0.81,0.06]);
                        draw.rotate_about([1.,0.,0.],-90.,[0.;3]);
                        draw.rotate_about([0.,1.,0.],180.,[0.;3]);
                        let display=if i==0{ItemDisplayContext::ThirdPersonRightHand}else{ItemDisplayContext::ThirdPersonLeftHand};
                        let _=draw.item(stack,display,Some(l.body_rot),e.id as i32);
                        draw.pop();
                    }}
                    draw.pop();
                }
                draw.pop();
                continue;
            }
            let pose = match e.values.get(&format!("av_hand_{i}")) {
                Some(Tag::Int(v)) => *v,
                _ => 0,
            };
            if pose == 4 {
                draw.rotate_about(
                    [0., 1., 0.],
                    if i == 0 { 24. } else { -24. },
                    [mid, 1.375, 0.],
                );
            }
            if matches!(pose, 5 | 6) {
                draw.rotate_about(
                    [0., 1., 0.],
                    if pose == 5 { -32. } else { 40. },
                    [mid, 1.375, 0.],
                );
            }
            if matches!(pose,8|9){
                draw.rotate_about([0.,1.,0.],if pose==8{if i==0{12.}else{-12.}}else if i==0{38.}else{-38.},[mid,1.375,0.]);
            }
            let angle = match pose {
                8 => -90. + l.x_rot * 0.5,
                9 => -82. + l.x_rot * 0.5,
                5 => -102. + (e.age * 0.9).sin() * 6.,
                6 => -69.,
                7 => -95.,
                4 => -83. + l.x_rot * 0.25,
                1 => -28. - step * sign * 0.28,
                2 => -76. + l.x_rot * 0.5,
                3 => -41. - step * sign * 0.22,
                _ => -step * sign + (e.age * 0.075).sin() * 1.6,
            };
            let angle = if let Some(m)=combo {
                let arm=m.arms[i];draw.rotate_about([0.,1.,0.],arm.yaw,[mid,1.375,0.]);
                draw.rotate_about([0.,0.,1.],arm.roll,[mid,1.375,0.]);
                angle*(1.-m.weight)+arm.pitch
            }else if i == 0 && weight > 0. {
                draw.rotate_about([0., 1., 0.], sweep, [mid, 1.375, 0.]);
                draw.rotate_about([0., 0., 1.], twist * 0.65, [mid, 1.375, 0.]);
                angle * (1. - weight) + pitch
            } else if i == 1 && weight > 0. {
                angle - weight * 26.
            } else {
                angle
            };
            let angle=match blue{
                super::poses::NULL_CHARGE=>{draw.rotate_about([0.,1.,0.],sign*20.,[mid,1.375,0.]);if i==0{-85.-(bt/30.).min(1.)*35.+((bt-30.).max(0.)/30.)*100.}else{-35.}},
                super::poses::BLUE_THROW_MAIN if i==0=>-118.+(bt/16.).clamp(0.,1.)*80.,
                super::poses::BLUE_THROW_OFF if i==1=>-118.+(bt/16.).clamp(0.,1.)*80.,
                super::poses::BLUE_THROW_BOTH=>-118.+(bt/16.).clamp(0.,1.)*80.,
                super::poses::BLUE_BEAM=>{draw.rotate_about([0.,1.,0.],if i==0{30.}else{-30.},[mid,1.375,0.]);-88.+l.x_rot*0.4},
                super::poses::BLUE_ULT=>{draw.rotate_about([0.,0.,1.],sign*35.,[mid,1.375,0.]);-58.+(bt*0.18).sin()*6.},
                super::poses::BLUE_TRANSFORM=>{draw.rotate_about([0.,0.,1.],sign*20.,[mid,1.375,0.]);-34.+(bt*0.2).sin()*5.},
                super::poses::BLUE_DEATH|super::poses::KNOCKED=>-10.,
                _=>angle,
            };
            draw.rotate_about([1., 0., 0.], angle, [mid, 1.375, 0.]);
            ok &= part(
                draw,
                tex,
                [ax0, 12., -2.],
                [ax1, 24., 2.],
                au,
                av,
                width,
                12.,
                4.,
                tint,
            );
            expanded(
                draw,
                tex,
                [ax0, 12., -2.],
                [ax1, 24., 2.],
                ou,
                ov,
                width,
                12.,
                4.,
                tint,
            );
            armor_part(
                draw,
                armor[1].as_ref(),
                [ax0, 12., -2.],
                [ax1, 24., 2.],
                40.,
                16.,
                4.,
                12.,
                4.,
                0.48,
                tint,
            );
            super::character_visuals::arm(self.role,draw,ax0,ax1,tint);
            if let Some(stack) = &hands[i] {
                draw.push();
                draw.translate([mid, 0.81, 0.06]);
                draw.rotate_about([1., 0., 0.], -90., [0.; 3]);
                draw.rotate_about([0., 1., 0.], 180., [0.; 3]);
                let display = if i == 0 {
                    ItemDisplayContext::ThirdPersonRightHand
                } else {
                    ItemDisplayContext::ThirdPersonLeftHand
                };
                let _ = draw.item(stack, display, Some(l.body_rot), e.id as i32);
                draw.pop();
            }
            draw.pop();
        }
        draw.pop();
        if ok {
            Ok(())
        } else {
            Err("authorized skin sprite was not resolved".into())
        }
    }
}

#[cfg(test)]
mod armor_uv_tests {
    use super::{armor_uv,head_yaw,guard_helmet,helmet_fit,segment_uv};
    #[test]fn articulated_limb_uv_preserves_both_halves(){
        for h in [32,64]{
            let original=armor_uv(40.,16.,4.,12.,4.,h);
            let top=segment_uv(40.,16.,4.,4.,0.,h);
            let bottom=segment_uv(40.,16.,4.,4.,6.,h);
            for face in 2..6{assert_eq!(top[face][1],original[face][1]);assert_eq!(top[face][3],bottom[face][1]);assert_eq!(bottom[face][3],original[face][3]);}
        }
    }
    #[test]fn original_helmet_inner_cavity_is_centered(){for scout in [false,true]{let (at,s)=helmet_fit(scout); let c=if scout{9.}else{7.}; assert!((at[0]-(c-8.)*s/16.).abs()<1e-6);assert!((at[1]+(7.-8.)*s/16.-28./16.).abs()<1e-6);assert!(s>1.&&s<1.1); assert!((8.*s-8.)<0.5);}}
    #[test]fn head_turn_is_bounded_and_guard_helmet_fitted(){assert_eq!(head_yaw(0.),0.);assert_eq!(head_yaw(160.),-70.);assert_eq!(head_yaw(-160.),70.);assert_eq!(head_yaw(380.),-20.);assert!(guard_helmet(Some(&(String::from("annoying_villagers_nclr:entity/equipment/humanoid/red_villager_knight"),32,0xffffff))));assert!(!guard_helmet(None));}
    #[test]
    fn normalized_armor_uv_accounts_for_sheet_aspect() {
        let sheet32 = armor_uv(0., 16., 4., 12., 4., 32);
        let sheet64 = armor_uv(0., 16., 4., 12., 4., 64);
        assert_eq!(sheet32[3], [1., 10., 2., 16.]);
        assert_eq!(sheet64[3], [1., 5., 2., 8.]);
        assert!(sheet32.iter().flatten().all(|v| (0.0..=16.0).contains(v)));
    }
}

// Fixed SDK does not admit a Warden entity template. Render the actual
// custom NoAI entity with a separate articulated sculk-block silhouette,
// using only built-in texture sprites and independent geometrical choices.
struct AvWardenRenderer;
impl EntityRenderer for AvWardenRenderer{
 fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
  let Some(l)=e.living else{return Ok(())};let blue=match e.values.get("av_blue_pose"){Some(Tag::Int(v))=>u16::try_from(*v).unwrap_or(0),_=>0};let t=match e.values.get("av_blue_pose_tick"){Some(Tag::Int(v))=>*v as f32,_=>0.};let size=(l.scale*l.age_scale).clamp(0.1,5.);
  let tint=if l.has_red_overlay{0xff7777}else{0xffffff};
  let cube=|d:&mut dyn BlockEntityDrawContext,a:[f32;3],b:[f32;3],tex:&str,color:u32|d.cube(a,b,std::array::from_fn(|_|Some(CubeFace::new(tex))),color);
  let dark="minecraft:block/sculk";let rib="minecraft:block/sculk_catalyst_side";let pale="minecraft:block/sculk_sensor_top";
  d.push();d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);d.scale([size;3]);if blue==super::poses::WARDEN_BURROW{d.translate([0.,-2.9*(t/101.).clamp(0.,1.).powf(1.5),0.]);}
  let bite=if blue==super::poses::WARDEN_BITE{(t/24.*std::f32::consts::PI).sin().max(0.)}else{0.};
  cube(d,[-10.,14.,-6.],[10.,35.,6.],dark,tint);
  // Open ribs and visible cyan heart, distinct from a humanoid zombie.
  for y in [18.,23.,28.] {cube(d,[-9.,y,4.],[9.,y+2.,7.],rib,tint);}
  d.unlit(true);cube(d,[-3.,22.,6.],[3.,27.,7.2], "minecraft:block/sea_lantern",0x53d9d8);d.unlit(false);
  d.push();d.rotate_about([0.,1.,0.],head_yaw(l.y_rot),[0.,2.14,0.]);d.rotate_about([1.,0.,0.],l.x_rot-bite*12.,[0.,2.14,0.]);cube(d,[-8.,34.,-7.],[8.,43.,7.],dark,tint);
  for s in [-1.,1.]{let x=s*9.;d.push();d.rotate_about([0.,0.,1.],s*(15.+(e.age*0.15).sin()*6.),[x/16.,2.45,0.]);cube(d,[x-2.,38.,-2.],[x+2.,47.,2.],pale,tint);d.pop();}
  d.pop();
  let step=(l.walk_animation_pos*0.6662).cos()*l.walk_animation_speed.clamp(0.,1.)*28.;
  for s in [-1.,1.]{d.push();d.rotate_about([1.,0.,0.],step*s,[s*0.29,0.95,0.]);let x=s*4.6;cube(d,[x-3.6,0.,-3.8],[x+3.6,15.,3.8],dark,tint);d.pop();
   d.push();d.rotate_about([1.,0.,0.],if matches!(e.values.get("av_guard"),Some(Tag::Int(1))){-70.}else{-step*s*0.5-bite*95.},[s*0.74,2.04,0.]);let x=s*13.;cube(d,[x-4.,12.,-4.],[x+4.,34.,4.],dark,tint);cube(d,[x-4.3,10.,-4.3],[x+4.3,14.,4.3],rib,tint);d.pop();}
  d.pop();Ok(())
 }
}

// SDK-native segmented dragon silhouette, with vanilla dark-block palette.
// No unlicensed upstream mesh or texture is copied; source Rig poses remain a gap.
struct DragonRenderer(bool);
impl EntityRenderer for DragonRenderer{
    fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
        let Some(l)=e.living else{return Ok(());};let tint=if l.has_red_overlay{0xff8888}else{0xffffff};
        let block=|d:&mut dyn BlockEntityDrawContext,lo:[f32;3],hi:[f32;3],tex:&str|d.cube(lo,hi,std::array::from_fn(|_|Some(CubeFace::new(tex))),tint);
        d.push();d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);d.scale([(l.scale*l.age_scale).clamp(0.05,8.);3]);
        if self.0{
            d.translate([0.,0.35,0.]);d.rotate_about([0.,1.,0.],e.age*3.4,[0.;3]);
            let _=block(d,[-4.,-4.,-4.],[4.,4.,4.],"minecraft:block/amethyst_block");
            d.rotate_about([1.,0.,1.],45.,[0.;3]);let _=block(d,[-6.,-6.,-6.],[6.,6.,6.],"minecraft:block/purple_stained_glass");d.pop();return Ok(());
        }
        if l.death_time>0.{d.rotate_about([0.,0.,1.],(l.death_time/20.).clamp(0.,1.).sqrt()*90.,[0.,0.85,0.]);}
        let dark="minecraft:block/obsidian";let membrane="minecraft:block/black_concrete";let joint="minecraft:block/polished_blackstone";
        let _=block(d,[-14.,8.,-21.],[14.,31.,22.],dark);
        let _=block(d,[-10.,14.,17.],[10.,30.,33.],joint);
        d.push();d.rotate_about([1.,0.,0.],l.x_rot.clamp(-40.,40.),[0.,1.5,1.8]);
        let _=block(d,[-13.,13.,28.],[13.,34.,52.],dark);
        let _=block(d,[-12.,12.,49.],[12.,24.,64.],joint);
        for s in [-1.0_f32,1.]{let x=s*8.;let _=block(d,[x-2.,26.,51.],[x+2.,29.,53.],"minecraft:block/purple_concrete");let _=block(d,[s*8.-2.,33.,29.],[s*8.+2.,44.,37.],joint);}
        d.pop();
        // Articulated segmented tail instead of a flat entity billboard.
        for i in 0..4{let z=-22.-i as f32*15.;let w=8.-i as f32*1.4;let sway=(e.age*0.1+i as f32*0.8).sin()*4.;let _=block(d,[-w+sway,15.-i as f32,z-17.],[w+sway,26.-i as f32,z],dark);}
        for sign in [-1.0_f32,1.]{
            let x=sign*12.;d.push();let flap=if matches!(e.values.get("av_guard"),Some(Tag::Int(1))){-56.}else{(e.age*0.38).sin()*26.};d.rotate_about([0.,0.,1.],sign*(flap+10.),[x/16.,1.65,0.]);
            let pair=|a:f32,b:f32|{let a=a*sign;let b=b*sign;(a.min(b),a.max(b))};
            for (a,b,z0,z1) in [(12.,35.,-10.,20.),(33.,55.,-24.,14.),(53.,68.,-36.,4.)]{let (x0,x1)=pair(a,b);let _=block(d,[x0,25.,z0],[x1,28.,z1],membrane);let _=block(d,[x0,27.,z1-3.],[x1,31.,z1],joint);}
            d.pop();
            for z in [-14.,15.]{let _=block(d,[x-4.,2.,z-5.],[x+4.,15.,z+5.],joint);let _=block(d,[x-5.,0.,z-4.],[x+5.,5.,z+9.],dark);}
        }
        d.pop();Ok(())
    }
}
struct NullSkeletonRenderer{held:Held}
impl EntityRenderer for NullSkeletonRenderer{
    fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
        let Some(l)=e.living else{return Ok(());};
        let tex="minecraft:entity/skeleton/wither_skeleton";
        let tint=if l.has_red_overlay{0xff8888}else{0xffffff};
        let step=(l.walk_animation_pos*0.6662).cos()*l.walk_animation_speed.clamp(0.,1.)*60.;
        let part=|d:&mut dyn BlockEntityDrawContext,lo,hi,u,v,w,h,dep|d.cube(lo,hi,armor_uv(u,v,w,h,dep,32).map(|uv|Some(CubeFace::new(tex).with_uv(uv))),tint);
        d.push();d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);d.scale([(l.scale*l.age_scale).clamp(0.05,8.);3]);
        if l.death_time>0.{d.rotate_about([0.,0.,1.],(l.death_time/20.).clamp(0.,1.).sqrt()*90.,[0.,0.15,0.]);}
        let _=part(d,[-4.,12.,-2.],[4.,24.,2.],16.,16.,8.,12.,4.);
        d.push();d.rotate_about([0.,1.,0.],head_yaw(l.y_rot),[0.,1.5,0.]);d.rotate_about([1.,0.,0.],l.x_rot,[0.,1.5,0.]);
        let _=part(d,[-4.,24.,-4.],[4.,32.,4.],0.,0.,8.,8.,8.);
        armor_part(d,armor_from_state(e,0).as_ref(),[-4.,24.,-4.],[4.,32.,4.],0.,0.,8.,8.,8.,0.48,tint);d.pop();
        let hands=self.held.lock().ok().and_then(|m|m.get(&e.id).cloned()).unwrap_or_default();
        for (i,sign) in [-1.0_f32,1.].into_iter().enumerate(){
            let leg=sign*2.;d.push();d.rotate_about([1.,0.,0.],step*sign,[leg/16.,0.75,0.]);let _=part(d,[leg-1.,0.,-1.],[leg+1.,12.,1.],0.,16.,2.,12.,2.);d.pop();
            let arm=sign*5.;d.push();d.rotate_about([1.,0.,0.],if matches!(e.values.get("av_guard"),Some(Tag::Int(1))){-75.}else if hands[i].is_some(){-35.-step*sign*0.25}else{-step*sign},[arm/16.,1.375,0.]);
            let _=part(d,[arm-1.,12.,-1.],[arm+1.,24.,1.],40.,16.,2.,12.,2.);
            if let Some(s)=&hands[i]{d.push();d.translate([arm/16.,0.81,0.06]);d.rotate_about([1.,0.,0.],-90.,[0.;3]);d.rotate_about([0.,1.,0.],180.,[0.;3]);let _=d.item(s,if i==0{ItemDisplayContext::ThirdPersonRightHand}else{ItemDisplayContext::ThirdPersonLeftHand},Some(l.body_rot),e.id as i32);d.pop();}
            d.pop();
        }
        d.pop();Ok(())
    }
}
struct FloatingNullTool{held:Held}
impl EntityRenderer for FloatingNullTool{
    fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
        let stack=self.held.lock().ok().and_then(|m|m.get(&e.id).and_then(|v|v[0].clone()));
        let Some(stack)=stack else{return Ok(());};
        let yaw=e.living.map(|l|l.body_rot).unwrap_or(0.);
        let spin=match e.values.get("av_null_spin"){Some(Tag::Int(t))=>*t as f32*14.,_=>0.};
        let swing=match e.values.get("av_null_strike"){Some(Tag::Int(t))=>(std::f32::consts::PI*(*t as f32/14.).clamp(0.,1.)).sin()*110.,_=>0.};
        d.push();d.translate([0.,0.9,0.]);d.rotate_about([0.,1.,0.],-yaw+spin,[0.;3]);
        d.rotate_about([0.,0.,1.],swing,[0.;3]);d.scale([1.25;3]);
        let _=d.item(&stack,ItemDisplayContext::Fixed,None,e.id as i32);d.pop();Ok(())
    }
}
struct Companion{g:bool,axe:bool,variant:u8,held:Held}
impl EntityRenderer for Companion {
    fn submit(
        &self,
        e: &EntityRenderState,
        d: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        let Some(l) = e.living else { return Ok(()) };
        let g = self.g;
        let tex = format!(
            "{NS}item/{}",
            if g { "iron_golem_warrior" } else { "chicken" }
        );
        let tint = if l.has_red_overlay {0xff8888}else if !g{match e.values.get("av_sauce_role"){Some(Tag::Int(1))=>0xffd67c,Some(Tag::Int(2))=>0xb69c87,Some(Tag::Int(3))=>0xe5ffe3,_=>0xffffff}}else{match self.variant{1=>0xc9d8ed,2=>0x9ddfff,3=>0xabb2eb,4=>0xff8855,5=>0x6abfff,6=>0x8e6ab9,7=>0x97919f,_=>0xffffff}};
        let step =
            (l.walk_animation_pos * 0.666).cos() * l.walk_animation_speed.clamp(0., 1.) * 38.;
        let guarding=matches!(e.values.get("av_guard"),Some(Tag::Int(1)));
        let hit = match e.values.get("av_strike") {
            Some(Tag::Int(t)) => ((*t as f32 + e.age.fract()) * 0.449).sin().max(0.),
            _ => 0.,
        };
        let part = |d: &mut dyn BlockEntityDrawContext,
                    p: [f32; 3],
                    s: [f32; 3],
                    u: f32,
                    v: f32,
                    overlay: bool| {
            let uv = armor_uv(u, v, s[0], s[1], s[2], if g { 64 } else { 32 });
            let t = if overlay {
                format!("{NS}item/golem_arms_emissive")
            } else {
                tex.clone()
            };
            let a = if overlay { 0.05 } else { 0. };
            let _ = d.cube(
                p.map(|x| x - a),
                std::array::from_fn(|i| p[i] + s[i] + a),
                uv.map(|f| Some(CubeFace::new(&t).with_uv(f.map(|x| if g { x / 2. } else { x })))),
                tint,
            );
        };
        d.push();
        d.rotate_about([0., 1., 0.], -l.body_rot, [0.; 3]);
        d.scale([l.scale * l.age_scale; 3]);
        if g {
            part(d, [-4., 34., 1.], [8., 10., 8.], 0., 0., false);
            part(d, [-1., 35., 9.], [2., 4., 2.], 24., 0., false);
            part(d, [-9., 22., -5.5], [18., 12., 11.], 0., 40., false);
            if self.variant==6||self.variant==7{part(d,[-10.,24.,-6.3],[20.,8.,12.6],0.,40.,false);}
            part(d, [-4.5, 17., -3.], [9., 5., 6.], 0., 70., false);
        } else {
            part(d, [-2., 9., 3.], [4., 6., 3.], 0., 0., false);
            part(d, [-2., 10., 6.], [4., 2., 2.], 14., 0., false);
            part(d, [-1., 8., 5.], [2., 2., 2.], 14., 4., false);
            part(d, [-3., 4., -5.], [6., 6., 8.], 0., 9., false);
        }
        for x in [-1., 1.] {
            d.push();
            d.rotate_about(
                [1., 0., 0.],
                step * x,
                [0., if g { 1.06 } else { 0.25 }, 0.],
            );
            if g {
                part(d, [4. * x - 3., 0., -2.5], [6., 17., 5.], 37., 0., false)
            } else {
                part(d, [2. * x - 1.5, 0., -2.], [3., 5., 3.], 26., 0., false)
            }
            d.pop();
            d.push();
            if g {
                d.rotate_about([1., 0., 0.], if guarding{-85.}else{hit * 125. - step * x}, [0., 2., 0.]);
                for overlay in [false, true] {
                    part(
                        d,
                        [11. * x - 2., 4., -3.],
                        [4., 30., 6.],
                        60.,
                        if x > 0. { 21. } else { 58. },
                        overlay,
                    )
                }
                if self.axe&&x<0.{
                    let stack=self.held.lock().ok().and_then(|h|h.get(&e.id).and_then(|v|v[0].clone()));
                    if let Some(stack)=stack{
                        d.push();d.translate([-0.66,0.34,-0.14]);d.rotate_about([1.,0.,0.],-90.,[0.;3]);d.scale([1.8;3]);
                        let _=d.item(&stack,ItemDisplayContext::ThirdPersonRightHand,Some(l.body_rot),e.id as i32);d.pop();
                    }
                }
            } else {
                d.rotate_about(
                    [0., 0., 1.],
                    x * (e.age * 0.6).sin().abs() * 15.,
                    [x * 0.19, 0.6, 0.],
                );
                part(d, [3.5 * x - 0.5, 6., -3.], [1., 4., 6.], 24., 13., false)
            }
            d.pop();
        }
        d.pop();
        Ok(())
    }
}

// Independent block-geometry approximation of the source's upper-center,
// lower-left and lower-right articulated mechanical arms.
struct GolemArmsRenderer;
impl EntityRenderer for GolemArmsRenderer{
 fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
  let Some(l)=e.living else{return Ok(())};let pose=match e.values.get("av_blue_pose"){Some(Tag::Int(v))=>u16::try_from(*v).unwrap_or(0),_=>0};let time=match e.values.get("av_blue_pose_tick"){Some(Tag::Int(v))=>*v as f32,_=>0.};
  let cube=|d:&mut dyn BlockEntityDrawContext,a:[f32;3],b:[f32;3],tex:&str,tint:u32|d.cube(a,b,std::array::from_fn(|_|Some(CubeFace::new(tex))),tint);
  let open=if pose==super::poses::ARMS_GUARD_START{(time/10.).clamp(0.,1.)}else if pose==super::poses::ARMS_GUARD{1.}else if pose==super::poses::ARMS_FINISH{1.-(time/10.).clamp(0.,1.)}else{0.};
  d.push();d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);let rock="minecraft:block/iron_block";let joint="minecraft:block/polished_andesite";let vein="minecraft:block/moss_block";
  for (i,x,y,z) in [(0,0.,32.,10.),(1,-15.,24.,9.),(2,15.,24.,9.)]{
   let pulse=|lo:f32,hi:f32|if time>=lo&&time<=hi{((time-lo)/(hi-lo)*std::f32::consts::PI).sin()}else{0.};
   let thrust=match pose{super::poses::ARMS_ONE=>if i==2{pulse(7.,17.)}else if i==0{pulse(15.,25.)}else{0.},super::poses::ARMS_TWO=>if i==0{pulse(7.,17.)}else if i==1{pulse(12.,22.)}else{0.},super::poses::ARMS_THREE=>pulse(7.,17.),super::poses::ARMS_RUN=>if i!=0{pulse(5.,15.)}else{0.},super::poses::ARMS_AIR=>pulse(4.,14.),_=>0.};
   d.push();let side=x/15.;d.translate([side*(0.25+open*0.12),0.,0.]);d.rotate_about([1.,0.,0.],-thrust*72.+open*55.,[x/16.,y/16.,z/16.]);
   cube(d,[x-3.,y-3.,z-4.],[x+3.,y+3.,z+4.],joint,0xffffff);
   cube(d,[x-4.,y-10.,z-3.],[x+4.,y-2.,z+3.],rock,0xffffff);
   cube(d,[x-3.,y-15.,z-4.],[x+3.,y-10.,z+4.],joint,0xffffff);
   cube(d,[x-5.,y-23.,z-5.],[x+5.,y-15.,z+5.],rock,0xffffff);
   cube(d,[x-5.2,y-19.,z-3.],[x-4.7,y-15.,z+3.],vein,0xffffff);
   cube(d,[x-6.,y-27.,z-5.],[x+6.,y-22.,z+5.],rock,0xffffff);
   d.unlit(true);cube(d,[x-1.,y-25.,z-5.1],[x+1.,y-23.,z-4.9],"minecraft:block/redstone_block",0xf44b30);d.unlit(false);d.pop();
  }
  d.pop();Ok(())
 }
}

// The source fire is a particle entity, not a humanoid model.
struct InvisibleHazardRenderer;
impl EntityRenderer for InvisibleHazardRenderer{fn submit(&self,_:&EntityRenderState,_:&mut dyn BlockEntityDrawContext)->Result<(),String>{Ok(())}}
struct BlackFireRenderer;
impl EntityRenderer for BlackFireRenderer{fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
    // Render the real moving/following black-fire entity, not just particles.
    d.push();d.unlit(true);
    for i in 0..3{d.push();d.rotate_about([0.,1.,0.],i as f32*60.+e.age*9.,[0.;3]);let height=22.+(e.age*0.65+i as f32).sin()*4.;
      d.cube([-15.,-4.,-0.08],[15.,height,0.08],std::array::from_fn(|_|Some(CubeFace::new("annoying_villagers_nclr:block/end_fire"))),0xe09aff);
      d.pop();}
    d.unlit(false);d.pop();Ok(())
}}

// The user-supplied white-alpha vacuum-slice sprite, on a broad thin plane.
struct VacuumRenderer;
impl EntityRenderer for VacuumRenderer{fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{if let Some(l)=e.living{d.push();d.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);d.rotate_about([1.,0.,0.],24.,[0.;3]);d.unlit(true);for (i,scale,tint) in [(0,1.0,0xb6d9ff),(1,0.94,0xffffff),(2,1.025,0x65baff)]{
        d.push();d.translate([0.,(i as f32-1.)*0.08,0.]);d.scale([scale,1.,scale]);
        d.rotate_about([0.,1.,0.],(i as f32-1.)*2.5+(e.age*0.6).sin()*2.,[0.;3]);
        d.cube([-68.,-0.08,-68.],[68.,0.08,68.],std::array::from_fn(|_|Some(CubeFace::new("annoying_villagers_nclr:item/boss_skill/vacuum_slice"))),tint);d.pop();}
        d.unlit(false);d.pop();}Ok(())}}

// Animated crossed planes with an original stylised gravitational lens.
struct BlackHoleRenderer;
impl EntityRenderer for BlackHoleRenderer{fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
    d.push();d.unlit(true);for i in 0..3{d.push();d.rotate_about([0.,1.,0.],i as f32*60.+e.age*2.,[0.;3]);d.cube([-21.,-21.,-0.15],[21.,21.,0.15],std::array::from_fn(|_|Some(CubeFace::new("annoying_villagers_nclr:item/boss_skill/black_hole"))),0xffffff);d.pop();}d.unlit(false);d.pop();Ok(())
}}

struct PortalRenderer;
impl EntityRenderer for PortalRenderer{fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{d.push();d.rotate_about([0.,1.,0.],-e.yaw,[0.;3]);d.unlit(true);d.cube([-17.6,0.,-0.15],[17.6,35.2,0.15],std::array::from_fn(|_|Some(CubeFace::new("annoying_villagers_nclr:item/boss_skill/portal"))),0xffffff);d.unlit(false);d.pop();Ok(())}}

// Native scale carries the actual segment length; render it only along the
// directed chain axis instead of enlarging the cross section.
struct SnakeRenderer;
impl EntityRenderer for SnakeRenderer{fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{
 let length=e.living.map(|l|l.scale).unwrap_or(1.).clamp(0.0625,16.)*16.;d.push();d.rotate_about([0.,1.,0.],-e.yaw,[0.;3]);d.rotate_about([1.,0.,0.],e.pitch,[0.;3]);let tex="annoying_villagers_nclr:item/boss_skill/snake_segment";let chain=[-1.4,-1.4,-length];let tip=[1.4,1.4,0.2];d.cube(chain,tip,std::array::from_fn(|_|Some(CubeFace::new(tex))),0xffffff);d.unlit(true);d.cube([-0.55,-0.55,-length],[0.55,0.55,1.],std::array::from_fn(|_|Some(CubeFace::new(tex))),0xaa66ff);d.unlit(false);d.pop();Ok(())
}}

struct EarthRenderer(bool);
impl EntityRenderer for EarthRenderer{fn submit(&self,e:&EntityRenderState,d:&mut dyn BlockEntityDrawContext)->Result<(),String>{let mat=e.living.map(|l|((l.scale-1.)*10.).round().max(0.)as usize).unwrap_or(0).min(super::earth::TEXTURES.len()-1);let tex=super::earth::TEXTURES[mat];d.push();if self.0{d.rotate_about([1.,1.,0.],e.age*12.,[0.,0.5,0.]);}let size=if mat==8{[-3.,0.,-3.]}else{[-8.,0.,-8.]};let max=if mat==8{[3.,24.,3.]}else{[8.,16.,8.]};d.cube(size,max,std::array::from_fn(|_|Some(CubeFace::new(tex))),0xffffff);d.pop();Ok(())}}

