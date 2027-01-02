//! Source-timed normal rig combos: exact duration and damage-window bounds from
//! PlaIsMe/AnnoyingLib d9aadbfe (RigAnimationSpecs and RigCombatProfiles).
//! Original generated keyframes are sampled in rig_pose; curves below are compatibility fallback.
#[repr(u8)]
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Style{Fist,Basic,DualBasic,Axe,Sword,DualSword,Greatsword,Greataxe,Longsword,DualLongsword,Spear,Dagger,Tachi,Legendary,Obsidian,DualObsidian,Aegis,Blue}
#[derive(Clone,Copy,Debug)]pub struct Window{pub start:u8,pub end:u8,pub hands:u8}
#[derive(Clone,Copy,Debug)]pub struct Spec{pub code:u16,pub style:Style,pub index:u8,pub duration:u8,pub windows:&'static[Window]}
impl Spec{
 pub fn start(self)->u8{self.windows.iter().map(|w|w.start).min().unwrap_or(0)}
 pub fn release(self)->u8{self.windows.iter().map(|w|w.end).max().unwrap_or(self.duration)}
}
pub const MOUNT_ATTACK:u16=296;
const MOUNT_SPEC:Spec=spec(MOUNT_ATTACK,Style::Basic,0,12,&[w(2,6,RIGHT)]);
pub const RIGHT:u8=1;pub const LEFT:u8=2;pub const RIGHT_FOOT:u8=4;pub const LEFT_FOOT:u8=8;
const fn w(start:u8,end:u8,hands:u8)->Window{Window{start,end,hands}}
const fn spec(code:u16,style:Style,index:u8,duration:u8,windows:&'static[Window])->Spec{Spec{code,style,index,duration,windows}}
const FIST:&[Spec]=&[
 spec(64,Style::Fist,0,17,&[w(3,8,2)]), // FIST_ATTACK1
 spec(65,Style::Fist,1,17,&[w(3,8,1)]), // FIST_ATTACK2
 spec(66,Style::Fist,2,17,&[w(3,8,2)]), // FIST_ATTACK3
 spec(67,Style::Fist,3,22,&[w(9,17,1)]), // FIST_ATTACK4
 spec(68,Style::Fist,4,37,&[w(12,20,2)]), // FIST_ATTACK5
];
const BASIC:&[Spec]=&[
 spec(70,Style::Basic,0,12,&[w(3,8,1)]), // BASIC_ATTACK1
 spec(71,Style::Basic,1,12,&[w(3,8,1)]), // BASIC_ATTACK2
 spec(72,Style::Basic,2,12,&[w(3,5,1)]), // BASIC_ATTACK3
 spec(73,Style::Basic,3,13,&[w(3,5,1)]), // BASIC_ATTACK4
];
const DUAL_BASIC:&[Spec]=&[
 spec(76,Style::DualBasic,0,12,&[w(3,8,1)]), // DUAL_BASIC_ATTACK1
 spec(77,Style::DualBasic,1,12,&[w(3,8,2)]), // DUAL_BASIC_ATTACK2
 spec(78,Style::DualBasic,2,15,&[w(5,12,3)]), // DUAL_BASIC_ATTACK3
];
const AXE:&[Spec]=&[
 spec(82,Style::Axe,0,25,&[w(5,16,1)]), // AXE_ATTACK1
 spec(83,Style::Axe,1,26,&[w(6,16,1)]), // AXE_ATTACK2
 spec(84,Style::Axe,2,22,&[w(5,12,1)]), // AXE_ATTACK3
 spec(85,Style::Axe,3,20,&[w(5,12,1)]), // AXE_ATTACK4
 spec(86,Style::Axe,4,28,&[w(5,18,1)]), // AXE_ATTACK5
];
const SWORD:&[Spec]=&[
 spec(88,Style::Sword,0,23,&[w(3,12,1)]), // SWORD_ATTACK1
 spec(89,Style::Sword,1,30,&[w(6,15,1)]), // SWORD_ATTACK2
 spec(90,Style::Sword,2,25,&[w(4,14,1)]), // SWORD_ATTACK3
 spec(91,Style::Sword,3,33,&[w(5,16,1)]), // SWORD_ATTACK4
 spec(92,Style::Sword,4,30,&[w(3,15,1)]), // SWORD_ATTACK5
];
const DUAL_SWORD:&[Spec]=&[
 spec(94,Style::DualSword,0,40,&[w(7,15,2),w(11,20,1)]), // DUAL_SWORD_ATTACK1
 spec(95,Style::DualSword,1,40,&[w(13,22,1),w(13,22,2)]), // DUAL_SWORD_ATTACK2
 spec(96,Style::DualSword,2,40,&[w(9,18,1),w(9,18,2)]), // DUAL_SWORD_ATTACK3
 spec(97,Style::DualSword,3,40,&[w(7,9,2),w(11,15,2),w(16,22,1)]), // DUAL_SWORD_ATTACK4
 spec(98,Style::DualSword,4,40,&[w(6,10,1),w(10,16,2)]), // DUAL_SWORD_ATTACK5
];
const GREATSWORD:&[Spec]=&[
 spec(100,Style::Greatsword,0,42,&[w(12,20,1)]), // GREATSWORD_ATTACK1
 spec(101,Style::Greatsword,1,38,&[w(10,17,1)]), // GREATSWORD_ATTACK2
 spec(102,Style::Greatsword,2,39,&[w(9,20,1)]), // GREATSWORD_ATTACK3
 spec(103,Style::Greatsword,3,32,&[w(3,12,1)]), // GREATSWORD_ATTACK4
 spec(104,Style::Greatsword,4,38,&[w(3,6,1),w(8,22,1)]), // GREATSWORD_ATTACK5
];
const GREATAXE:&[Spec]=&[
 spec(106,Style::Greataxe,0,42,&[w(12,20,1)]), // GREATSWORD_ATTACK1
 spec(107,Style::Greataxe,1,38,&[w(10,17,1)]), // GREATSWORD_ATTACK2
 spec(108,Style::Greataxe,2,39,&[w(9,20,1)]), // GREATSWORD_ATTACK3
 spec(109,Style::Greataxe,3,42,&[w(9,20,1)]), // GREATAXE_ATTACK4
 spec(110,Style::Greataxe,4,31,&[w(6,15,1)]), // GREATAXE_ATTACK5
];
const LONGSWORD:&[Spec]=&[
 spec(112,Style::Longsword,0,28,&[w(5,12,1)]), // LONGSWORD_ATTACK1
 spec(113,Style::Longsword,1,31,&[w(3,12,1)]), // LONGSWORD_ATTACK2
 spec(114,Style::Longsword,2,38,&[w(5,12,1)]), // LONGSWORD_ATTACK3
 spec(115,Style::Longsword,3,37,&[w(8,18,1)]), // LONGSWORD_ATTACK4
 spec(116,Style::Longsword,4,33,&[w(6,15,1)]), // LONGSWORD_ATTACK5
];
const DUAL_LONGSWORD:&[Spec]=&[
 spec(118,Style::DualLongsword,0,33,&[w(10,20,3)]), // DUAL_LONGSWORD_ATTACK1
 spec(119,Style::DualLongsword,1,47,&[w(12,20,1),w(16,25,2)]), // DUAL_LONGSWORD_ATTACK2
 spec(120,Style::DualLongsword,2,37,&[w(13,20,1),w(14,20,2)]), // DUAL_LONGSWORD_ATTACK3
 spec(121,Style::DualLongsword,3,31,&[w(14,20,1),w(14,20,2)]), // DUAL_LONGSWORD_ATTACK4
 spec(122,Style::DualLongsword,4,42,&[w(14,20,1),w(14,20,2)]), // DUAL_LONGSWORD_ATTACK5
];
const SPEAR:&[Spec]=&[
 spec(124,Style::Spear,0,40,&[w(11,18,1)]), // SPEAR_ATTACK1
 spec(125,Style::Spear,1,36,&[w(12,19,1)]), // SPEAR_ATTACK2
 spec(126,Style::Spear,2,33,&[w(4,18,1)]), // SPEAR_ATTACK3
 spec(127,Style::Spear,3,38,&[w(5,10,1),w(11,16,1)]), // SPEAR_ATTACK4
 spec(128,Style::Spear,4,80,&[w(15,30,1)]), // SPEAR_ATTACK5
];
const DAGGER:&[Spec]=&[
 spec(130,Style::Dagger,0,23,&[w(1,10,1)]), // DAGGER_ATTACK1
 spec(131,Style::Dagger,1,17,&[w(1,10,1)]), // DAGGER_ATTACK2
 spec(132,Style::Dagger,2,20,&[w(3,12,1)]), // DAGGER_ATTACK3
 spec(133,Style::Dagger,3,20,&[w(2,10,1)]), // DAGGER_ATTACK4
 spec(134,Style::Dagger,4,20,&[w(2,3,1),w(4,10,1)]), // DAGGER_ATTACK5
];
const TACHI:&[Spec]=&[
 spec(136,Style::Tachi,0,31,&[w(6,15,1)]), // TACHI_ATTACK1
 spec(137,Style::Tachi,1,30,&[w(6,15,1)]), // TACHI_ATTACK2
 spec(138,Style::Tachi,2,30,&[w(8,15,1)]), // TACHI_ATTACK3
 spec(139,Style::Tachi,3,40,&[w(6,15,1)]), // TACHI_ATTACK4
 spec(140,Style::Tachi,4,50,&[w(6,15,1)]), // TACHI_ATTACK5
];
const LEGENDARY_SWORD:&[Spec]=&[
 spec(142,Style::Legendary,0,50,&[w(12,20,1)]), // LEGENDARY_SWORD_ATTACK1
 spec(143,Style::Legendary,1,44,&[w(10,18,1)]), // LEGENDARY_SWORD_ATTACK2
 spec(144,Style::Legendary,2,44,&[w(9,19,1)]), // LEGENDARY_SWORD_ATTACK3
 spec(145,Style::Legendary,3,39,&[w(5,15,1)]), // LEGENDARY_SWORD_ATTACK4
 spec(146,Style::Legendary,4,41,&[w(3,15,1)]), // LEGENDARY_SWORD_ATTACK5
];
// Source LegendarySwordItem.getDualRigCombatStyle (main legendary sword,
// offhand Woopie), RigCombatProfiles.LEGENDARY_SWORD_WOOPIE.
// The final two are the original single-hand normal clips, unchanged.
pub const WOOPIE_DUAL1:u16=268;
pub const WOOPIE_DUAL2:u16=269;
pub const WOOPIE_DUAL3:u16=270;
const WOOPIE_DUAL:&[Spec]=&[
 spec(WOOPIE_DUAL1,Style::Legendary,0,49,&[w(10,13,RIGHT),w(14,16,LEFT)]),
 spec(WOOPIE_DUAL2,Style::Legendary,1,42,&[w(7,10,LEFT),w(11,18,RIGHT)]),
 spec(WOOPIE_DUAL3,Style::Legendary,2,40,&[w(9,13,RIGHT),w(14,20,LEFT)]),
 LEGENDARY_SWORD[3],LEGENDARY_SWORD[4],
];
pub fn woopie_dual(main:&str,off:&str)->bool{
 main=="annoying_villagers_nclr:legendary_sword"&&off=="annoying_villagers_nclr:woopie_the_sword"
}
pub fn woopie_code(code:u16)->bool{(WOOPIE_DUAL1..=WOOPIE_DUAL3).contains(&code)}
// Original WOOPIE_THE_SWORD_FLY / WOOPIE_THE_SWORD_EXTRA_ULT.
pub const WOOPIE_FLY:u16=271;
pub const WOOPIE_RUSH:u16=272;
pub const WOOPIE_THRUST:u16=273;
const WOOPIE_THRUST_SPEC:Spec=spec(WOOPIE_THRUST,Style::Sword,0,39,&[w(9,20,RIGHT)]);
// The original single-hand rig uses the five sword normals, then the
// weighted source ultimate list, not the legendary dual flight profile.
pub fn woopie_single(main:&str,style:Style)->bool{main==super::woopie::ITEM&&style==Style::Sword}
pub fn woopie_single_ultimate(roll:u32)->Spec{
 by_code([WOOPIE_RUSH,WOOPIE_THRUST,224,176,224][roll as usize%5]).unwrap()
}
// Source DUAL_AXE profile uses the normal dual-sword chain but distinct
// axe ultimate or kick combo. Do not grant the special to mixed sword/axe.
pub const DUAL_AXE_ULT:u16=274;
const DUAL_AXE_ULT_SPEC:Spec=spec(DUAL_AXE_ULT,Style::DualSword,0,60,&[
 w(3,5,RIGHT),w(5,8,LEFT),w(10,12,LEFT),w(12,15,RIGHT),
 w(15,16,LEFT),w(18,20,LEFT),w(20,22,RIGHT),w(22,24,LEFT),
 w(24,27,RIGHT),w(27,28,LEFT),w(28,30,RIGHT),w(30,32,LEFT),
 w(32,34,RIGHT),w(34,36,LEFT),w(36,38,RIGHT),w(40,44,LEFT)]);
pub fn dual_axe(main:&str,off:&str,style:Style)->bool{
 if style!=Style::DualSword{return false}
 match (source_profile(main),source_profile(off)){
  (Some(a),Some(b))=>a.group==DualGroup::Axe&&b.group==DualGroup::Axe,
  (None,None)=>base(main)==Style::Axe&&base(off)==Style::Axe,
  _=>false
 }
}
pub fn dual_axe_ultimate(roll:u32)->Spec{by_code([DUAL_AXE_ULT,176][roll as usize%2]).unwrap()}
// Source item providers define distinct finisher pools even though they
// share the normal sword/axe sequences. A vanilla sword is NOT a provider.
pub const HOOK_ULT1:u16=275;
pub const HOOK_ULT2:u16=276;
pub const HOOK_DUAL_ULT:u16=277;
pub const FLANKER_HOOK_ULT:u16=278;
const HOOKED_ULTS:[Spec;4]=[
 spec(HOOK_ULT1,Style::Sword,0,33,&[w(8,15,RIGHT)]),
 spec(HOOK_ULT2,Style::Sword,0,40,&[w(8,15,RIGHT)]),
 spec(HOOK_DUAL_ULT,Style::DualSword,0,33,&[w(5,8,RIGHT),w(8,13,LEFT),w(13,18,RIGHT)]),
 spec(FLANKER_HOOK_ULT,Style::Sword,0,33,&[w(8,18,RIGHT)]),
];
fn ordinary_hook(id:&str)->bool{matches!(id,"annoying_villagers_nclr:hooked_diamond_sword"|"annoying_villagers_nclr:hooked_iron_sword"|"annoying_villagers_nclr:hooked_golden_sword")}
fn flanker_hook(id:&str)->bool{id=="annoying_villagers_nclr:flanker_hooked_sword"}
fn dnax(id:&str)->bool{id=="annoying_villagers_nclr:dnax_hooked_sword"}
pub fn red_axe(id:&str)->bool{id=="annoying_villagers_nclr:red_axe"}
pub fn earth_axe(id:&str)->bool{id=="annoying_villagers_nclr:earth_axe"}
pub const EARTH_AXE_EXTRA:u16=279;
pub const EARTH_AXE_ULT:u16=280;
const EARTH_AXE_EXTRA_SPEC:Spec=spec(EARTH_AXE_EXTRA,Style::Axe,0,33,&[w(6,8,RIGHT)]);
const EARTH_AXE_ULT_SPEC:Spec=spec(EARTH_AXE_ULT,Style::Axe,0,33,&[]);
pub fn earth_axe_code(code:u16)->bool{matches!(code,EARTH_AXE_EXTRA|EARTH_AXE_ULT)}
pub fn earth_axe_hook(code:u16,age:u64)->bool{matches!((code,age),(EARTH_AXE_EXTRA,20)|(EARTH_AXE_ULT,4))}

// Diamond providers are independent single-sword source styles, even if
// another sword is in the offhand. Original specs and profiles, d9aadbfe.
// Original Black Fire has an explicitly colliderless 2..4 attack window;
// its only damage is the independent projectile spawned by the frame-8 hook.
// Original SICKLE providers use SPEAR normals/approaches but a distinct
// three-contact ultimate (RigCombatProfiles and RigAnimationSpecs d9aadbfe).
pub const FIST_EXTRA:u16=287;
pub const OBSIDIAN_DASH:u16=288;
pub const OBSIDIAN_JUMP:u16=289;
pub const OBSIDIAN_EXTRA:u16=290;
pub const OBSIDIAN_WALL:u16=291;
pub const OBSIDIAN_ULT1:u16=292;
pub const OBSIDIAN_ULT2:u16=293;
pub const OBSIDIAN_EXTRA_ULT:u16=294;
pub const DUAL_OBSIDIAN_EXTRA:u16=295;
const DUAL_OBSIDIAN_EXTRA_SPEC:Spec=spec(DUAL_OBSIDIAN_EXTRA,Style::DualObsidian,0,42,&[w(6,13,LEFT),w(14,22,LEFT)]);
const OBSIDIAN_WALL_SPEC:Spec=spec(OBSIDIAN_WALL,Style::Fist,0,23,&[w(2,12,RIGHT)]);
// Original ULT1 has an empty attack-window collider list: the actual
// temporary blocks perform damage, not an invented direct melee contact.
const OBSIDIAN_ULT1_SPEC:Spec=spec(OBSIDIAN_ULT1,Style::Fist,0,51,&[]);
const OBSIDIAN_ULT2_SPEC:Spec=spec(OBSIDIAN_ULT2,Style::Fist,0,26,&[w(10,22,RIGHT|LEFT)]);
const OBSIDIAN_EXTRA_ULT_SPEC:Spec=spec(OBSIDIAN_EXTRA_ULT,Style::Fist,0,30,&[w(10,18,RIGHT|LEFT)]);
pub fn obsidian_ultimate(code:u16)->bool{(OBSIDIAN_ULT1..=OBSIDIAN_EXTRA_ULT).contains(&code)||code==235}
const OBSIDIAN_DASH_SPEC:Spec=spec(OBSIDIAN_DASH,Style::Fist,0,19,&[w(2,15,LEFT)]);
const OBSIDIAN_JUMP_SPEC:Spec=spec(OBSIDIAN_JUMP,Style::Fist,1,23,&[w(6,20,RIGHT_FOOT)]);
const OBSIDIAN_EXTRA_SPEC:Spec=spec(OBSIDIAN_EXTRA,Style::Fist,0,28,&[w(9,18,RIGHT)]);
pub fn obsidian_special(code:u16)->bool{matches!(code,OBSIDIAN_DASH|OBSIDIAN_JUMP|OBSIDIAN_EXTRA)}
pub fn obsidian_hide_main(code:u16,age:i32)->bool{code==OBSIDIAN_EXTRA&&(12..28).contains(&age)}
pub fn obsidian_hide_off(code:u16,age:i32)->bool{code==DUAL_OBSIDIAN_EXTRA&&(16..42).contains(&age)}
const FIST_EXTRA_SPEC:Spec=spec(FIST_EXTRA,Style::Fist,0,32,&[w(9,17,RIGHT_FOOT)]);
const OBSIDIAN_FISTS:&[Spec]=&[FIST[0],FIST[1],FIST[2],FIST[3],FIST[4],spec(FIST_EXTRA,Style::Fist,5,32,&[w(9,17,RIGHT_FOOT)])];
pub fn obsidian_weapon(id:&str)->bool{matches!(id,"annoying_villagers_nclr:obsidian_weapon"|"annoying_villagers_nclr:shadow_obsidian_weapon"|"annoying_villagers_nclr:shadow_obsidian_pillar")}
// This is a distinct, verified equipped weapon group, not the obsidian fist.
pub fn obsidian_sword_profile(main:&str,style:Style)->bool{
 (main=="annoying_villagers_nclr:shadow_obsidian_sword"&&matches!(style,Style::Obsidian|Style::DualObsidian))||
 (main=="annoying_villagers_nclr:shadow_obsidian_pillar"&&style==Style::DualObsidian)
}
pub const STAFF_ULT:u16=286;
const STAFF_ULT_SPEC:Spec=spec(STAFF_ULT,Style::Spear,0,51,&[w(10,15,RIGHT),w(33,42,RIGHT)]);
pub const SICKLE_ULT:u16=285;
const SICKLE_ULT_SPEC:Spec=spec(SICKLE_ULT,Style::Spear,0,53,&[w(13,16,RIGHT),w(16,20,RIGHT),w(21,28,RIGHT)]);
pub fn sickle(id:&str)->bool{matches!(id,"annoying_villagers_nclr:iron_sickle"|"annoying_villagers_nclr:diamond_sickle")}
pub const BLACK_FIRE_ULT:u16=284;
const BLACK_FIRE_ULT_SPEC:Spec=spec(BLACK_FIRE_ULT,Style::Sword,0,30,&[w(2,4,0)]);
pub fn black_fire(id:&str)->bool{id=="annoying_villagers_nclr:black_fire_sword"}
pub fn black_fire_hook(code:u16,age:u64)->bool{code==BLACK_FIRE_ULT&&age==8}
pub const HACKER_ULT:u16=283;
const HACKER_ULT_SPEC:Spec=spec(HACKER_ULT,Style::Sword,0,48,&[w(9,13,RIGHT),w(16,24,RIGHT),w(27,35,RIGHT),w(36,45,RIGHT),w(46,47,RIGHT)]);
pub fn hacker(id:&str)->bool{id=="annoying_villagers_nclr:hacker_sword"}
pub const DIAMOND_ATTRACTOR_ULT:u16=281;
pub const DIAMOND_BLASTER_ULT:u16=282;
const DIAMOND_ATTRACTOR_SPEC:Spec=spec(DIAMOND_ATTRACTOR_ULT,Style::Sword,0,33,&[]);
const DIAMOND_BLASTER_SPEC:Spec=spec(DIAMOND_BLASTER_ULT,Style::Sword,0,17,&[w(1,15,RIGHT)]);
pub fn diamond_attractor(id:&str)->bool{id=="annoying_villagers_nclr:diamond_attractor_sword"}
pub fn diamond_blaster(id:&str)->bool{id=="annoying_villagers_nclr:diamond_blaster_sword"}
pub fn diamond_ult_code(code:u16)->bool{matches!(code,DIAMOND_ATTRACTOR_ULT|DIAMOND_BLASTER_ULT)}
pub fn diamond_attractor_hook(code:u16,age:u64)->bool{code==DIAMOND_ATTRACTOR_ULT&&age==2}

// Only the confirmed source SWORD-group item providers; do not infer
// compatibility from an item suffix or the port's broad melee category.
/// Direct original item providers, resolved from the registered item ID
/// and original registration class at d9aadbfe, not name heuristics.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum DualGroup{None,Sword,Axe,Longsword,Obsidian,Legendary}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct SourceProfile{style:Style,group:DualGroup}
fn source_profile(id:&str)->Option<SourceProfile>{
 let n=id.strip_prefix("annoying_villagers_nclr:")?;
 let (style,group)=match n{
  "blackscratcher"|"diamond_claw"|"obsidian_weapon"|"shadow_obsidian_weapon"=> (Style::Fist,DualGroup::None),
  "shadow_obsidian_pillar"=> (Style::Fist,DualGroup::Obsidian),
  "great_sword"=> (Style::Sword,DualGroup::None),
  "blue_flame_sword"|"clow_sword"|"diamond_knight_sword"|"dnax_hooked_sword"|"flanker_hooked_sword"|"hooked_diamond_sword"|"hooked_golden_sword"|"hooked_iron_sword"|"jade_sword"|"paladin_sword"|"red_diamond_sword"|"ruby_knight_sword"|"ruby_sword"|"thunder_diamond_blade"=> (Style::Sword,DualGroup::Sword),
  "centranos_sword"|"diamond_greatsword"|"iron_cleaver"|"ruby_greatsword"=> (Style::Greatsword,DualGroup::None),
  "diamond_armblade"|"diamond_knife"|"diamond_moon_blade"|"golden_moon_blade"|"knife"|"netherite_knife"=> (Style::Dagger,DualGroup::None),
  "diamond_battleaxe"|"diamond_greataxe"|"giant_netherite_axe"|"iron_greataxe"|"netherite_greataxe"|"wooden_door"=> (Style::Greataxe,DualGroup::None),
  "diamond_bolt"|"diamond_spear"|"double_diamond_glaive"|"iron_twin_blade_katana"|"netherite_spear"|"spear_axe"|"twin_diamond_spear"=> (Style::Spear,DualGroup::None),
  "diamond_chipped_longsword"|"diamond_longsword"|"iron_longsword"|"ruby_longsword"=> (Style::Longsword,DualGroup::Longsword),
  "diamond_falchion"|"diamond_great_falchion"|"diamond_laevateinn"|"diamond_sabre"|"diamond_warblade"|"netherite_falchion"|"netherite_sabre"|"trapdoor"=> (Style::Tachi,DualGroup::None),
  "diamond_halberd"|"iron_double_bladed_halberd"|"iron_halberd"|"samantha_the_killer_axe"=> (Style::Axe,DualGroup::None),
  "diamond_mace"|"exterminator_battleaxe"|"exterminator_battleaxe_green"|"golden_mace"=> (Style::Sword,DualGroup::Axe),
  "shadow_obsidian_sword"=> (Style::Obsidian,DualGroup::Obsidian),
  "woopie_the_sword"=> (Style::Sword,DualGroup::Legendary),
  _=>return None
 };Some(SourceProfile{style,group})
}
fn source_special_sword(id:&str)->bool{matches!(id,"annoying_villagers_nclr:blue_flame_sword"|"annoying_villagers_nclr:clow_sword"|"annoying_villagers_nclr:thunder_diamond_blade"|"annoying_villagers_nclr:dnax_hooked_sword")}
pub fn staff(id:&str)->bool{matches!(id,"annoying_villagers_nclr:double_diamond_glaive"|"annoying_villagers_nclr:iron_twin_blade_katana"|"annoying_villagers_nclr:twin_diamond_spear")}
pub fn true_unarmed(id:&str)->bool{id.is_empty()||id=="minecraft:air"||matches!(id,"annoying_villagers_nclr:blackscratcher"|"annoying_villagers_nclr:diamond_claw")}
pub fn source_axe(id:&str)->bool{source_profile(id).is_some_and(|p|p.style==Style::Axe)}
fn matching_group(main:SourceProfile,off:&str)->bool{
 main.group!=DualGroup::None&&source_profile(off).is_some_and(|p|p.group==main.group)
}

// Exact source provider: this is the registered custom item, not the
// vanilla crafting block or the old unregistered "crafting_table_weapon".
pub fn crafting_table(main:&str)->bool{main=="annoying_villagers_nclr:crafting_table"}
pub fn specialized_ultimate_pool(main:&str,style:Style)->Option<&'static [u16]>{
 // GREAT_SWORD_ULT is explicitly nonDamaging (178t); the upstream
 // RigAnimatedMeleeAttackGoal rejects it, so only valid damaging entries here.
 if main=="annoying_villagers_nclr:great_sword"&&style==Style::Sword{return Some(&[224,176])}
 if obsidian_weapon(main)&&style==Style::Fist{return Some(&[OBSIDIAN_ULT1,OBSIDIAN_ULT2,OBSIDIAN_EXTRA_ULT])}
 if obsidian_sword_profile(main,style){return Some(if style==Style::Obsidian{&[OBSIDIAN_ULT1,234]}else{&[OBSIDIAN_ULT1,235]})}
 if true_unarmed(main)&&style==Style::Fist{return Some(&[220,176])}
 if crafting_table(main)&&style==Style::Tachi{return Some(&[232,176])}
 if sickle(main)&&style==Style::Spear{return Some(&[SICKLE_ULT,176])}
 if staff(main)&&style==Style::Spear{return Some(&[STAFF_ULT,176])}
 if black_fire(main)&&style==Style::Sword{return Some(&[BLACK_FIRE_ULT,176])}
 if hacker(main)&&style==Style::Sword{return Some(&[HACKER_ULT,176])}
 if diamond_attractor(main)&&style==Style::Sword{return Some(&[DIAMOND_ATTRACTOR_ULT,176])}
 if diamond_blaster(main)&&style==Style::Sword{return Some(&[DIAMOND_BLASTER_ULT,176])}
 if earth_axe(main)&&style==Style::Axe{return Some(&[EARTH_AXE_ULT,176])}
 if red_axe(main)&&style==Style::Axe{return Some(&[227,176])}
 if ordinary_hook(main)&&style==Style::Sword{return Some(&[HOOK_ULT1,HOOK_ULT2,224,176])}
 if flanker_hook(main)&&style==Style::Sword{return Some(&[FLANKER_HOOK_ULT,224,176])}
 if (ordinary_hook(main)||flanker_hook(main))&&style==Style::DualSword{return Some(&[HOOK_DUAL_ULT,225,176])}
 if dnax(main)&&style==Style::Sword{return Some(&[221,224,176])}
 if dnax(main)&&style==Style::DualSword{return Some(&[222,225,176])}
 if source_special_sword(main)&&style==Style::Sword{return Some(&[221,224,176])}
 if source_special_sword(main)&&style==Style::DualSword{return Some(&[222,225,176])}
 // Generic direct providers share these exact original finisher pools.
 if main=="annoying_villagers_nclr:diamond_bolt"{return None}
 let p=source_profile(main)?;
 Some(match style{
  Style::Fist if p.style==Style::Fist=>&[220,176],
  Style::Axe if p.style==Style::Axe=>&[223,176],
  Style::Sword if p.style==Style::Sword=>&[224,176],
  Style::DualSword if p.group==DualGroup::Axe=>&[DUAL_AXE_ULT,176],
  Style::DualSword if matches!(p.group,DualGroup::Sword|DualGroup::Longsword)=>&[225,176],
  Style::Greatsword if p.style==style=>&[226,176],
  Style::Greataxe if p.style==style=>&[227,176],
  Style::Longsword if p.style==style=>&[228,176],
  Style::Spear if p.style==style=>&[230,176],
  Style::Dagger if p.style==style=>&[231,176],
  Style::Tachi if p.style==style=>&[232,176],
  _=>return None
 })
}
pub fn hook_code(code:u16)->bool{(HOOK_ULT1..=FLANKER_HOOK_ULT).contains(&code)}
pub fn woopie_thrust_wind(code:u16,age:u64)->bool{code==WOOPIE_THRUST&&age==15}

const WOOPIE_FLY_SPEC:Spec=spec(WOOPIE_FLY,Style::Legendary,0,13,&[w(0,10,LEFT)]);
const WOOPIE_RUSH_SPEC:Spec=spec(WOOPIE_RUSH,Style::Legendary,0,24,&[w(5,15,RIGHT)]);
pub fn woopie_ult(code:u16)->bool{matches!(code,WOOPIE_FLY|WOOPIE_RUSH)}
pub fn woopie_followup(code:u16,age:u64)->bool{code==WOOPIE_FLY&&age>=12}
pub fn woopie_rush_motion(code:u16,age:u64)->bool{code==WOOPIE_RUSH&&(1..=3).contains(&age)}

pub fn equipped_sequence(kind:&str,main:&str,off:&str,style:Style)->&'static[Spec]{
 if !null_role(kind)&&style==Style::Legendary&&woopie_dual(main,off){WOOPIE_DUAL}
 else if !null_role(kind)&&style==Style::Fist&&obsidian_weapon(main){OBSIDIAN_FISTS}
 else{role_sequence(kind,main,style)}
}
const OBSIDIAN_SWORD:&[Spec]=&[
 spec(148,Style::Obsidian,0,35,&[w(4,15,1)]), // OBSIDIAN_SWORD_ATTACK1
 spec(149,Style::Obsidian,1,37,&[w(7,17,1)]), // OBSIDIAN_SWORD_ATTACK2
 spec(150,Style::Obsidian,2,42,&[w(4,15,1)]), // OBSIDIAN_SWORD_ATTACK3
 spec(151,Style::Obsidian,3,17,&[w(3,14,1)]), // OBSIDIAN_SWORD_ATTACK4
];
const DUAL_OBSIDIAN_SWORD:&[Spec]=&[
 spec(154,Style::DualObsidian,0,25,&[w(2,12,2)]), // DUAL_OBSIDIAN_SWORD_ATTACK1
 spec(155,Style::DualObsidian,1,43,&[w(10,18,3)]), // DUAL_OBSIDIAN_SWORD_ATTACK2
 spec(156,Style::DualObsidian,2,48,&[w(10,16,3)]), // DUAL_OBSIDIAN_SWORD_ATTACK3
 spec(157,Style::DualObsidian,3,44,&[w(7,20,3)]), // DUAL_OBSIDIAN_SWORD_ATTACK4
];
const AEGIS_HEROBRINE:&[Spec]=&[
 spec(160,Style::Aegis,0,33,&[w(2,10,1)]), // AEGIS_HEROBRINE_ATTACK1
 spec(161,Style::Aegis,1,23,&[w(2,12,1)]), // AEGIS_HEROBRINE_ATTACK2
 spec(162,Style::Aegis,2,23,&[w(4,15,1)]), // AEGIS_HEROBRINE_ATTACK3
 spec(163,Style::Aegis,3,40,&[w(6,13,1),w(14,22,1)]), // AEGIS_HEROBRINE_ATTACK4
 spec(164,Style::Aegis,4,80,&[w(14,28,1)]), // AEGIS_HEROBRINE_ATTACK5
];
const BLUE_DEMON:&[Spec]=&[
 spec(166,Style::Blue,0,23,&[w(5,15,1)]), // BLUE_DEMON_ATTACK1
 spec(167,Style::Blue,1,38,&[w(10,13,1),w(14,25,2)]), // BLUE_DEMON_ATTACK2
 spec(168,Style::Blue,2,32,&[w(10,20,1)]), // BLUE_DEMON_ATTACK3
 spec(169,Style::Blue,3,17,&[w(5,15,3)]), // BLUE_DEMON_ATTACK4
 spec(170,Style::Blue,4,27,&[w(15,25,1)]), // BLUE_DEMON_ATTACK5
 spec(171,Style::Blue,5,44,&[w(6,8,1),w(8,10,2),w(10,12,1),w(12,14,2),w(14,16,1),w(16,18,2),w(25,35,3)]), // BLUE_DEMON_ATTACK6
];
// Exact source kick and non-damaging evasive movement windows. Codes are
// stable wire identifiers; do not append these to the normal weapon sequence.
const KICKS:&[Spec]=&[
 spec(172,Style::Fist,0,25,&[w(5,12,RIGHT_FOOT)]), // KICK_ATTACK1
 spec(173,Style::Fist,1,17,&[w(5,12,LEFT_FOOT)]), // KICK_ATTACK2
 spec(174,Style::Fist,2,20,&[w(5,12,RIGHT_FOOT)]), // KICK_ATTACK3
 spec(175,Style::Fist,3,17,&[w(5,12,LEFT_FOOT)]), // KICK_ATTACK4
 spec(176,Style::Fist,4,28,&[w(8,9,LEFT_FOOT),w(10,11,LEFT_FOOT),w(12,13,LEFT_FOOT),w(14,15,LEFT_FOOT),w(16,17,LEFT_FOOT)]), // KICK_COMBO_ATTACK
 spec(177,Style::Fist,5,19,&[w(2,12,RIGHT_FOOT)]), // KICK_DASH_ATTACK
];
const DODGES:&[Spec]=&[
 spec(178,Style::Fist,0,13,&[]), // ROLL_BACKWARD
 spec(179,Style::Fist,1,13,&[]), // ROLL_FORWARD
 spec(180,Style::Fist,2,8,&[]), // STEP_BACKWARD
 spec(181,Style::Fist,3,8,&[]), // STEP_FORWARD
 spec(182,Style::Fist,4,8,&[]), // STEP_LEFT
 spec(183,Style::Fist,5,8,&[]), // STEP_RIGHT
];
const APPROACH:&[Spec]=&[
 spec(184,Style::Fist,0,27,&[w(6,15,RIGHT)]), // FIST_DASH_ATTACK
 spec(185,Style::Fist,1,17,&[w(6,12,RIGHT)]), // FIST_JUMP_ATTACK
 spec(186,Style::Basic,0,13,&[w(3,8,RIGHT)]), // BASIC_DASH_ATTACK
 spec(187,Style::Basic,1,13,&[w(3,8,RIGHT)]), // BASIC_JUMP_ATTACK
 spec(188,Style::DualBasic,0,15,&[w(3,8,RIGHT|LEFT)]), // DUAL_BASIC_DASH_ATTACK
 spec(189,Style::DualBasic,1,13,&[w(3,8,RIGHT|LEFT)]), // DUAL_BASIC_JUMP_ATTACK
 spec(190,Style::Axe,0,32,&[w(11,24,RIGHT)]), // AXE_DASH_ATTACK
 spec(191,Style::Axe,1,32,&[w(4,24,RIGHT)]), // AXE_JUMP_ATTACK
 spec(192,Style::Sword,0,37,&[w(11,20,RIGHT)]), // SWORD_DASH_ATTACK
 spec(193,Style::Sword,1,27,&[w(7,15,RIGHT)]), // SWORD_JUMP_ATTACK
 spec(194,Style::DualSword,0,33,&[w(5,8,LEFT),w(9,15,RIGHT)]), // DUAL_SWORD_DASH_ATTACK
 spec(195,Style::DualSword,1,30,&[w(5,9,RIGHT),w(11,20,LEFT)]), // DUAL_SWORD_JUMP_ATTACK
 spec(196,Style::Greatsword,0,40,&[w(11,20,RIGHT)]), // GREATSWORD_DASH_ATTACK
 spec(197,Style::Greatsword,1,48,&[w(9,12,RIGHT)]), // GREATSWORD_JUMP_ATTACK
 spec(198,Style::Greataxe,0,48,&[w(9,18,RIGHT)]), // GREATAXE_DASH_ATTACK
 spec(199,Style::Greataxe,1,42,&[w(16,23,RIGHT)]), // GREATAXE_JUMP_ATTACK
 spec(200,Style::Longsword,0,43,&[w(12,25,RIGHT)]), // LONGSWORD_DASH_ATTACK
 spec(201,Style::Longsword,1,23,&[w(2,8,RIGHT)]), // LONGSWORD_JUMP_ATTACK
 spec(202,Style::DualLongsword,0,42,&[w(14,24,RIGHT_FOOT)]), // DUAL_LONGSWORD_DASH_ATTACK
 spec(203,Style::DualLongsword,1,37,&[w(2,4,RIGHT|LEFT),w(9,20,RIGHT|LEFT)]), // DUAL_LONGSWORD_JUMP_ATTACK
 spec(204,Style::Spear,0,40,&[w(10,20,RIGHT)]), // SPEAR_DASH_ATTACK
 spec(205,Style::Spear,1,40,&[w(10,15,RIGHT),w(16,23,RIGHT)]), // SPEAR_JUMP_ATTACK
 spec(206,Style::Dagger,0,30,&[w(5,7,RIGHT),w(8,14,RIGHT)]), // DAGGER_DASH_ATTACK
 spec(207,Style::Dagger,1,17,&[w(3,12,RIGHT)]), // DAGGER_JUMP_ATTACK
 spec(208,Style::Tachi,0,33,&[w(6,15,RIGHT)]), // TACHI_DASH_ATTACK
 spec(209,Style::Tachi,1,38,&[w(6,15,RIGHT)]), // TACHI_JUMP_ATTACK
 spec(210,Style::Legendary,0,25,&[w(3,16,RIGHT)]), // LEGENDARY_SWORD_DASH_ATTACK
 spec(211,Style::Legendary,1,53,&[w(2,6,RIGHT),w(16,18,RIGHT),w(19,25,RIGHT)]), // LEGENDARY_SWORD_JUMP_ATTACK
 spec(212,Style::Obsidian,0,36,&[w(5,15,RIGHT)]), // OBSIDIAN_SWORD_DASH_ATTACK
 spec(213,Style::Obsidian,1,46,&[w(9,15,RIGHT)]), // OBSIDIAN_SWORD_JUMP_ATTACK
 spec(214,Style::DualObsidian,0,38,&[w(4,12,RIGHT),w(13,20,LEFT)]), // DUAL_OBSIDIAN_SWORD_DASH_ATTACK
 spec(215,Style::DualObsidian,1,23,&[w(5,15,RIGHT|LEFT)]), // DUAL_OBSIDIAN_SWORD_JUMP_ATTACK
 spec(216,Style::Aegis,0,45,&[w(3,8,LEFT_FOOT),w(9,20,LEFT_FOOT)]), // AEGIS_HEROBRINE_DASH_ATTACK
 spec(217,Style::Aegis,1,70,&[w(12,20,RIGHT)]), // AEGIS_HEROBRINE_JUMP_ATTACK
 spec(218,Style::Blue,0,29,&[w(7,20,RIGHT|LEFT)]), // BLUE_DEMON_DASH_ATTACK
 spec(219,Style::Blue,1,41,&[w(5,15,RIGHT|LEFT),w(18,25,RIGHT|LEFT),w(28,35,RIGHT|LEFT)]), // BLUE_DEMON_JUMP_ATTACK
];
const SPECIAL:&[Spec]=&[
 spec(220,Style::Fist,0,33,&[w(1,2,LEFT),w(3,4,RIGHT),w(5,6,LEFT),w(7,8,RIGHT),w(9,10,LEFT),w(11,12,RIGHT),w(13,14,LEFT),w(15,16,RIGHT)]), // FIST_ULT
 spec(221,Style::Basic,0,33,&[w(5,15,RIGHT)]), // BASIC_ULT
 spec(222,Style::DualBasic,0,33,&[w(5,8,RIGHT),w(8,13,LEFT),w(13,18,RIGHT)]), // DUAL_BASIC_ULT
 spec(223,Style::Axe,0,30,&[w(8,25,RIGHT)]), // AXE_ULT
 spec(224,Style::Sword,0,27,&[w(1,16,RIGHT)]), // SWORD_ULT
 spec(225,Style::DualSword,0,33,&[w(2,4,RIGHT|LEFT),w(4,6,RIGHT|LEFT),w(6,7,RIGHT|LEFT),w(9,18,RIGHT|LEFT)]), // DUAL_SWORD_ULT
 spec(226,Style::Greatsword,0,47,&[w(2,5,RIGHT),w(5,8,RIGHT),w(10,12,RIGHT),w(12,15,RIGHT),w(15,16,RIGHT),w(18,20,RIGHT),w(20,22,RIGHT),w(22,24,RIGHT),w(24,27,RIGHT),w(27,28,RIGHT),w(28,30,RIGHT),w(30,32,RIGHT),w(32,34,RIGHT),w(34,36,RIGHT),w(37,40,RIGHT)]), // GREATSWORD_ULT
 spec(227,Style::Greataxe,0,67,&[w(20,28,RIGHT)]), // GREATAXE_ULT
 spec(228,Style::Longsword,0,32,&[w(7,15,RIGHT)]), // LONGSWORD_ULT
 spec(229,Style::DualLongsword,0,35,&[w(5,15,RIGHT|LEFT)]), // DUAL_LONGSWORD_ULT
 spec(230,Style::Spear,0,33,&[w(12,20,RIGHT)]), // SPEAR_ULT
 spec(231,Style::Dagger,0,34,&[w(4,6,RIGHT),w(7,15,RIGHT)]), // DAGGER_ULT
 spec(232,Style::Tachi,0,66,&[w(10,18,RIGHT),w(26,38,RIGHT)]), // TACHI_ULT
 spec(233,Style::Legendary,0,40,&[w(10,20,RIGHT)]), // LEGENDARY_SWORD_ULT
 spec(234,Style::Obsidian,0,50,&[w(9,14,RIGHT),w(16,25,RIGHT),w(27,36,RIGHT)]), // OBSIDIAN_SWORD_ULT
 spec(235,Style::DualObsidian,0,42,&[w(22,32,RIGHT|LEFT)]), // DUAL_OBSIDIAN_SWORD_ULT
 spec(236,Style::Aegis,0,13,&[]), // AEGIS_HEROBRINE_ULT
 spec(237,Style::Blue,0,100,&[]), // BLUE_DEMON_ULT
 spec(238,Style::Blue,0,28,&[w(4,6,RIGHT)]), // BLUE_DEMON_THROW_ATTACK1
 spec(239,Style::Blue,0,43,&[w(10,13,RIGHT),w(14,16,LEFT)]), // BLUE_DEMON_THROW_ATTACK2
 spec(240,Style::Blue,0,23,&[w(6,10,RIGHT),w(10,14,RIGHT)]), // BLUE_DEMON_THROW_ATTACK3
 spec(241,Style::Blue,0,43,&[]), // BLUE_DEMON_THROW_ATTACK4
 spec(242,Style::Blue,0,40,&[w(15,25,RIGHT)]), // BLUE_DEMON_THROW_ATTACK5
 spec(243,Style::Blue,0,42,&[]), // BLUE_DEMON_THROW_DASH_ATTACK
 spec(244,Style::Blue,0,30,&[w(7,9,RIGHT|LEFT),w(9,12,RIGHT|LEFT)]), // BLUE_DEMON_THROW_JUMP_ATTACK
 spec(245,Style::Blue,0,100,&[]), // BLUE_DEMON_THROW_ULT
 spec(246,Style::Blue,0,14,&[]), // BLUE_DEMON_EXTRA_ATTACK
 spec(247,Style::Blue,0,47,&[w(10,13,RIGHT),w(14,16,LEFT)]), // BLUE_DEMON_EXTRA_ATTACK_LEGENDARY
 spec(248,Style::Legendary,0,46,&[w(10,20,RIGHT)]), // LEGENDARY_SWORD_EXTRA_ATTACK
 spec(249,Style::Legendary,0,45,&[w(11,15,RIGHT)]), // LEGENDARY_SWORD_EXTRA_ULT
 spec(250,Style::Greatsword,0,50,&[w(15,25,RIGHT)]), // GREATSWORD_EXTRA_ATTACK
 spec(251,Style::Sword,0,33,&[w(8,13,RIGHT),w(14,20,0)]), // SWORD_EXTRA_ATTACK
 spec(252,Style::Longsword,0,28,&[w(5,9,RIGHT)]), // LONGSWORD_EXTRA_ATTACK
 spec(253,Style::Spear,0,26,&[w(6,8,RIGHT),w(10,13,RIGHT),w(15,22,RIGHT)]), // SPEAR_EXTRA_ATTACK
 spec(254,Style::Dagger,0,26,&[w(2,12,0)]), // DAGGER_EXTRA_ATTACK
 spec(255,Style::Tachi,0,41,&[w(13,22,RIGHT)]), // TACHI_EXTRA_ATTACK
];
pub fn supports_kicks(style:Style)->bool{!matches!(style,Style::Legendary|Style::Obsidian|Style::DualObsidian|Style::Aegis|Style::Blue)}
// 62 was previously unassigned; keep all existing wire IDs unchanged.
const AEGIS_EXTRA:Spec=spec(62,Style::Aegis,0,33,&[w(4,5,RIGHT),w(6,7,RIGHT),w(8,9,RIGHT),w(10,11,RIGHT),w(12,13,RIGHT),w(14,15,RIGHT),w(16,17,RIGHT),w(20,22,RIGHT)]); // AEGIS_HEROBRINE_EXTRA_ATTACK
// Previously unused gaps at the end of each normal sequence; preserve the wire IDs
// and do not add them to the five-strike cycling sequence.
const DUAL_SWORD_EXTRA:Spec=spec(99,Style::DualSword,0,38,&[w(10,20,RIGHT|LEFT)]); // DUAL_SWORD_EXTRA_ATTACK
const DUAL_LONGSWORD_EXTRA:Spec=spec(123,Style::DualLongsword,0,36,&[w(10,20,RIGHT),w(10,20,LEFT)]); // DUAL_LONGSWORD_EXTRA_ATTACK
// Role-specific extra moves occupy unused gaps; generic normal style cycles
// and existing numeric pose IDs remain unchanged.
// Original swordsman normal tree, using free existing wire slots, not the generic sword tree.
const SWORDSMAN_HIM:&[Spec]=&[
 spec(69,Style::Sword,0,21,&[w(4,16,RIGHT)]), // SWORDSMAN_HEROBRINE_ATTACK1
 spec(74,Style::Sword,1,33,&[w(4,16,RIGHT)]), // SWORDSMAN_HEROBRINE_ATTACK2
 spec(75,Style::Sword,2,36,&[w(4,15,RIGHT)]), // SWORDSMAN_HEROBRINE_ATTACK3
 spec(79,Style::Sword,3,30,&[w(5,20,RIGHT)]), // SWORDSMAN_HEROBRINE_ATTACK4
 spec(80,Style::Sword,4,54,&[w(13,25,RIGHT)]), // SWORDSMAN_HEROBRINE_ATTACK5
];
const SWORDSMAN_HIM_DASH:Spec=spec(105,Style::Sword,0,44,&[w(3,15,RIGHT)]); // SWORDSMAN_HEROBRINE_DASH_ATTACK
const SWORDSMAN_HIM_JUMP:Spec=spec(117,Style::Sword,1,26,&[w(5,17,RIGHT)]); // SWORDSMAN_HEROBRINE_JUMP_ATTACK
const SWORDSMAN_HIM_EXTRA:Spec=spec(93,Style::Sword,0,52,&[w(7,18,RIGHT)]); // SWORDSMAN_HEROBRINE_EXTRA_ATTACK
pub fn swordsman_role(kind:&str,main:&str,style:Style)->bool{
 kind=="annoying_villagers_nclr:swordsman_herobrine"&&main=="annoying_villagers_nclr:demoniac_voltage_reaver"&&style==Style::Sword
}
// 12..18 are previously unused pose protocol codes, disjoint from
// BOW/NULL (8..11), sauces (20..23), and all existing rig/action clips.
const GLAIVE_HIM:&[Spec]=&[
 spec(12,Style::Spear,0,42,&[w(3,9,RIGHT),w(11,18,RIGHT)]), // GLAIVE_HEROBRINE_ATTACK1
 spec(13,Style::Spear,1,41,&[w(12,20,RIGHT)]), // GLAIVE_HEROBRINE_ATTACK2
 spec(14,Style::Spear,2,50,&[w(13,18,RIGHT),w(19,27,RIGHT)]), // GLAIVE_HEROBRINE_ATTACK3
 spec(15,Style::Spear,3,47,&[w(10,18,RIGHT),w(21,30,RIGHT)]), // GLAIVE_HEROBRINE_ATTACK4
 spec(16,Style::Spear,4,42,&[w(2,4,RIGHT),w(5,10,RIGHT),w(11,20,RIGHT)]), // GLAIVE_HEROBRINE_ATTACK5
];
const GLAIVE_HIM_DASH:Spec=spec(17,Style::Spear,0,44,&[w(10,13,RIGHT),w(14,20,RIGHT),w(22,28,RIGHT)]); // GLAIVE_HEROBRINE_DASH_ATTACK
const GLAIVE_HIM_JUMP:Spec=spec(18,Style::Spear,1,40,&[w(1,5,RIGHT),w(6,9,RIGHT),w(10,18,RIGHT)]); // GLAIVE_HEROBRINE_JUMP_ATTACK
pub fn glaive_role(kind:&str,main:&str,style:Style)->bool{
 kind=="annoying_villagers_nclr:glaive_herobrine"&&main=="annoying_villagers_nclr:ender_glaive"&&style==Style::Spear
}
pub const GLAIVE_ULT:u16=312;
pub const GLAIVE_EXTRA_ULT:u16=313;
const GLAIVE_ULT_SPEC:Spec=spec(GLAIVE_ULT,Style::Spear,0,49,&[w(17,22,RIGHT)]);
const GLAIVE_EXTRA_ULT_SPEC:Spec=spec(GLAIVE_EXTRA_ULT,Style::Spear,0,54,&[w(23,26,RIGHT)]);
pub fn glaive_ult(code:u16)->bool{matches!(code,GLAIVE_ULT|GLAIVE_EXTRA_ULT)}
pub fn glaive_slice_hook(code:u16,age:u64)->bool{matches!((code,age),(GLAIVE_ULT,23)|(GLAIVE_EXTRA_ULT,27))}
pub const SLEDGE_ULT:u16=314;
pub const SLEDGE_EXTRA_ULT:u16=315;
const SLEDGE_ULT_SPEC:Spec=spec(SLEDGE_ULT,Style::Greataxe,0,45,&[w(11,20,RIGHT)]);
const SLEDGE_EXTRA_ULT_SPEC:Spec=spec(SLEDGE_EXTRA_ULT,Style::Greataxe,0,91,&[]);
pub fn sledge_ult(code:u16)->bool{matches!(code,SLEDGE_ULT|SLEDGE_EXTRA_ULT)}
pub const SWORDSMAN_ULT:u16=316;
pub const SWORDSMAN_EXTRA_ULT:u16=317;
const SWORDSMAN_ULT_SPEC:Spec=spec(SWORDSMAN_ULT,Style::Sword,0,82,&[]);
const SWORDSMAN_EXTRA_ULT_SPEC:Spec=spec(SWORDSMAN_EXTRA_ULT,Style::Sword,0,81,&[]);
pub fn swordsman_ult(code:u16)->bool{matches!(code,SWORDSMAN_ULT|SWORDSMAN_EXTRA_ULT)}
pub fn swordsman_guard(code:u16)->Option<bool>{match code{SWORDSMAN_ULT=>Some(false),SWORDSMAN_EXTRA_ULT=>Some(true),_=>None}}
pub fn swordsman_range(code:u16,distance2:f64)->bool{distance2.is_finite()&&distance2>=0.&&match code{SWORDSMAN_ULT=>distance2<=144.,SWORDSMAN_EXTRA_ULT=>distance2<=256.,_=>false}}
pub fn elite_ult(code:u16)->bool{glaive_ult(code)||sledge_ult(code)||swordsman_ult(code)}
pub fn elite_ult_role(code:u16,kind:&str,main:&str,style:Style)->bool{
 (glaive_ult(code)&&glaive_role(kind,main,style))||(sledge_ult(code)&&sledge_role(kind,main,style))||(swordsman_ult(code)&&swordsman_role(kind,main,style))
}
pub fn sledge_consume(code:u16,age:u64)->bool{matches!((code,age),(SLEDGE_ULT,20)|(SLEDGE_EXTRA_ULT,30))}
pub fn sledge_wave(code:u16,age:u64)->Option<(f64,f64,usize)>{
 if code!=SLEDGE_EXTRA_ULT{return None}
 match age{34=>Some((0.,4.,18)),36=>Some((4.,8.,24)),38=>Some((8.,12.,30)),40=>Some((12.,16.,36)),_=>None}
}
// Free wire codes 19 and 24..29; retain the earlier extra clip 111.
const SLEDGE_HIM:&[Spec]=&[
 spec(24,Style::Greataxe,0,42,&[w(3,15,RIGHT)]), // SLEDGEHAMMER_HEROBRINE_ATTACK1
 spec(25,Style::Greataxe,1,33,&[w(3,14,RIGHT)]), // SLEDGEHAMMER_HEROBRINE_ATTACK2
 spec(26,Style::Greataxe,2,46,&[w(14,25,RIGHT)]), // SLEDGEHAMMER_HEROBRINE_ATTACK3
 spec(27,Style::Greataxe,3,35,&[w(3,18,RIGHT)]), // SLEDGEHAMMER_HEROBRINE_ATTACK4
 spec(28,Style::Greataxe,4,32,&[w(3,7,RIGHT),w(8,16,RIGHT)]), // SLEDGEHAMMER_HEROBRINE_ATTACK5
];
const SLEDGE_HIM_DASH:Spec=spec(29,Style::Greataxe,0,38,&[w(11,20,RIGHT)]); // SLEDGEHAMMER_HEROBRINE_DASH_ATTACK
const SLEDGE_HIM_JUMP:Spec=spec(19,Style::Greataxe,1,45,&[w(16,25,RIGHT)]); // SLEDGEHAMMER_HEROBRINE_JUMP_ATTACK
pub fn sledge_role(kind:&str,main:&str,style:Style)->bool{
 kind=="annoying_villagers_nclr:sledgehammer_herobrine"&&main=="annoying_villagers_nclr:obsidian_sledgehammer"&&style==Style::Greataxe
}

 // Eight previously unused protocol gaps. Do not change any existing style
 // sequence, item ID or source clip mapping.
const REAPER_HIM:&[Spec]=&[
 spec(81,Style::Spear,0,42,&[w(12,20,RIGHT)]), // REAPER_HEROBRINE_ATTACK1
 spec(87,Style::Spear,1,33,&[w(3,15,RIGHT)]), // REAPER_HEROBRINE_ATTACK2
 spec(135,Style::Spear,2,29,&[w(4,11,RIGHT),w(12,20,RIGHT)]), // REAPER_HEROBRINE_ATTACK3
 spec(141,Style::Spear,3,64,&[w(12,20,RIGHT)]), // REAPER_HEROBRINE_ATTACK4
 spec(147,Style::Spear,4,40,&[w(10,22,RIGHT)]), // REAPER_HEROBRINE_ATTACK5
];
const REAPER_HIM_DASH:Spec=spec(152,Style::Spear,0,43,&[w(12,20,RIGHT)]); // REAPER_HEROBRINE_DASH_ATTACK
const REAPER_HIM_JUMP:Spec=spec(153,Style::Spear,1,43,&[w(11,18,RIGHT)]); // REAPER_HEROBRINE_JUMP_ATTACK
const REAPER_HIM_EXTRA:Spec=spec(158,Style::Spear,0,32,&[w(3,5,RIGHT),w(6,8,RIGHT),w(9,11,RIGHT),w(12,14,RIGHT),w(15,22,RIGHT)]); // REAPER_HEROBRINE_EXTRA_ATTACK
pub const REAPER_SUMMON:Spec=spec(159,Style::Spear,0,58,&[]); // REAPER_HEROBRINE_ULT
// Source window 20..26 has zero colliders; it cannot deal direct rig damage.
pub fn reaper_role(kind:&str,main:&str,style:Style)->bool{
 kind=="annoying_villagers_nclr:reaper_herobrine"&&main=="annoying_villagers_nclr:ender_slayer_scythe"&&style==Style::Spear
}
pub fn reaper_code(code:u16)->bool{matches!(code,81|87|135|141|147|152|153|158)}
// New wire IDs live above the complete legacy u8 table. The source Null
// combat profile uses four elbow combos, two approaches and only its own
// dedicated hole/release specials, not generic fist finishers.
pub const NULL_ATTACK1:u16=256;
pub const NULL_ATTACK2:u16=257;
pub const NULL_ATTACK3:u16=258;
pub const NULL_ATTACK4:u16=259;
pub const NULL_DASH:u16=260;
pub const NULL_JUMP:u16=261;
const NULL_NORMAL:&[Spec]=&[
 spec(NULL_ATTACK1,Style::Fist,0,20,&[w(6,15,LEFT)]),
 spec(NULL_ATTACK2,Style::Fist,1,22,&[w(6,11,RIGHT),w(12,20,LEFT)]),
 spec(NULL_ATTACK3,Style::Fist,2,34,&[w(4,7,LEFT),w(8,13,RIGHT),w(14,20,RIGHT|LEFT)]),
 spec(NULL_ATTACK4,Style::Fist,3,40,&[w(2,10,RIGHT|LEFT),w(18,20,RIGHT|LEFT),w(20,22,RIGHT|LEFT),w(22,24,RIGHT|LEFT),w(24,32,RIGHT|LEFT)]),
];
const NULL_DASH_SPEC:Spec=spec(NULL_DASH,Style::Fist,0,34,&[w(5,9,RIGHT),w(9,16,LEFT)]);
const NULL_JUMP_SPEC:Spec=spec(NULL_JUMP,Style::Fist,1,30,&[w(10,18,RIGHT|LEFT)]);
pub fn null_role(kind:&str)->bool{kind==super::null_weapons::NULL}
pub fn null_code(code:u16)->bool{(NULL_ATTACK1..=NULL_JUMP).contains(&code)}
pub fn role_sequence(kind:&str,main:&str,style:Style)->&'static[Spec]{
 if null_role(kind){NULL_NORMAL}
 else if swordsman_role(kind,main,style){SWORDSMAN_HIM}
 else if glaive_role(kind,main,style){GLAIVE_HIM}else if sledge_role(kind,main,style){SLEDGE_HIM}else if reaper_role(kind,main,style){REAPER_HIM}else{sequence(style)}
}
/// Original Glaive jump hook at frame 8: accelerate descent, but only airborne.
pub fn descent_hook(code:u16,age:u64)->Option<f64>{(code==18&&age==8).then_some(-0.6)}

const SLEDGEHAMMER_HIM_EXTRA:Spec=spec(111,Style::Greataxe,0,51,&[w(9,14,RIGHT),w(16,25,RIGHT),w(27,36,RIGHT)]); // SLEDGEHAMMER_HEROBRINE_EXTRA_ATTACK
const GLAIVE_HIM_EXTRA:Spec=spec(129,Style::Spear,0,31,&[w(1,8,RIGHT)]); // GLAIVE_HEROBRINE_EXTRA_ATTACK
pub fn special(code:u16)->bool{elite_ult(code)||matches!(code,WOOPIE_THRUST|DUAL_AXE_ULT|HACKER_ULT|BLACK_FIRE_ULT|SICKLE_ULT|STAFF_ULT|FIST_EXTRA|OBSIDIAN_EXTRA|OBSIDIAN_WALL|DUAL_OBSIDIAN_EXTRA)||obsidian_ultimate(code)||earth_axe_code(code)||diamond_ult_code(code)||hook_code(code)||woopie_ult(code)||matches!(code,62|93|99|111|123|129|158)||(220..=255).contains(&code)}
pub fn role_extra(kind:&str,main:&str,style:Style)->Option<Spec>{
 if !null_role(kind)&&style==Style::Fist&&obsidian_weapon(main){return Some(OBSIDIAN_EXTRA_SPEC)}
 match (kind,main,style){
  ("annoying_villagers_nclr:swordsman_herobrine","annoying_villagers_nclr:demoniac_voltage_reaver",Style::Sword)=>Some(SWORDSMAN_HIM_EXTRA),
  ("annoying_villagers_nclr:glaive_herobrine","annoying_villagers_nclr:ender_glaive",Style::Spear)=>Some(GLAIVE_HIM_EXTRA),
  ("annoying_villagers_nclr:sledgehammer_herobrine","annoying_villagers_nclr:obsidian_sledgehammer",Style::Greataxe)=>Some(SLEDGEHAMMER_HIM_EXTRA),
  ("annoying_villagers_nclr:reaper_herobrine","annoying_villagers_nclr:ender_slayer_scythe",Style::Spear)=>Some(REAPER_HIM_EXTRA),
  _=>None
 }
}
/// The source profiles include these weapon-specific extra moves. Greatsword and greataxe
/// both reference GREATSWORD_EXTRA_ATTACK. Only use them in the normal 15%
/// special slot, never in place of a successful ultimate or another style.
pub fn extra_spec(style:Style)->Option<Spec>{
 by_code(match style{Style::Greatsword|Style::Greataxe=>250,Style::Sword=>251,Style::Longsword=>252,Style::Spear=>253,Style::Dagger=>254,Style::Tachi=>255,Style::Aegis=>62,Style::DualSword=>99,Style::DualLongsword=>123,_=>return None})
}
pub fn heavy_spec(style:Style)->Option<Spec>{(style as usize<=12).then(||SPECIAL[style as usize])}
pub fn approach(code:u16)->bool{matches!(code,17|18|19|29|105|117|152|153|NULL_DASH|NULL_JUMP|OBSIDIAN_DASH|OBSIDIAN_JUMP)||(184..=219).contains(&code)}
pub fn approach_spec(style:Style,jump:bool)->Spec{APPROACH[style as usize*2+usize::from(jump)]}
pub fn role_approach(kind:&str,main:&str,style:Style,jump:bool)->Spec{
 if null_role(kind){if jump{NULL_JUMP_SPEC}else{NULL_DASH_SPEC}}
 else if style==Style::Fist&&obsidian_weapon(main){if jump{OBSIDIAN_JUMP_SPEC}else{OBSIDIAN_DASH_SPEC}}
 else if swordsman_role(kind,main,style){if jump{SWORDSMAN_HIM_JUMP}else{SWORDSMAN_HIM_DASH}}
 else if glaive_role(kind,main,style){if jump{GLAIVE_HIM_JUMP}else{GLAIVE_HIM_DASH}}
 else if sledge_role(kind,main,style){if jump{SLEDGE_HIM_JUMP}else{SLEDGE_HIM_DASH}}
 else if reaper_role(kind,main,style){if jump{REAPER_HIM_JUMP}else{REAPER_HIM_DASH}}
 else if crafting_table(main)&&style==Style::Tachi{approach_spec(Style::Greatsword,jump)}
 else if jump&&style==Style::Tachi&&source_profile(main).is_some_and(|p|p.style==Style::Tachi){approach_spec(Style::Sword,true)}
 else{approach_spec(style,jump)}
}
pub fn jump_on_start(code:u16)->bool{matches!(code,OBSIDIAN_JUMP|18|19|117|153|185|187|189|191|193|195|197|199|201|205|207|209|211|213|215|217|219|244)}
pub fn vertical(code:u16)->bool{matches!(code,NULL_JUMP|WOOPIE_FLY)} // NULL_JUMP_ATTACK explicitly enables source moveVertical
pub fn kick(code:u16)->bool{(172..=177).contains(&code)}
pub fn dodge(code:u16)->bool{(178..=183).contains(&code)}
// RigAnimationSpecs LEGENDARY_SWORD_ATTACK4 and AEGIS_HEROBRINE_ATTACK5:
// only these normal animation contacts raise the target's current Y velocity.
pub fn source_launch(code:u16)->Option<f64>{match code{145=>Some(2.85),164=>Some(1.85),_=>None}}
pub fn damage_multiplier(code:u16)->f32{match code{SLEDGE_ULT=>2.5,GLAIVE_ULT|GLAIVE_EXTRA_ULT=>2.,STAFF_ULT|SICKLE_ULT=>2.5,DIAMOND_BLASTER_ULT|DUAL_AXE_ULT=>1.5,WOOPIE_THRUST=>2.1,NULL_JUMP=>2.5,15|16|24|25|62|69|74|75|79|80|141|147=>1.2,18|19|28|111|117=>1.5,220=>1.5,221=>2.,222=>2.,223=>1.5,224=>2.5,225=>2.5,226=>2.5,227=>2.5,228=>1.5,229=>2.5,230=>2.5,231=>2.5,232=>2.5,234=>1.5,92=>1.2,98=>1.2,104=>1.5,116=>1.2,122=>1.2,128=>1.2,140=>1.2,163=>2.,164=>2.,176=>1.5,177=>2.5,184=>1.2,185=>1.5,186=>1.2,187=>1.5,188=>1.2,189=>1.5,190=>1.2,191=>2.5,193=>1.2,195=>1.2,196=>1.2,197=>1.8,198=>1.5,199=>2.5,200=>1.5,202=>1.5,205=>1.5,206=>1.2,207=>1.5,209=>1.5,214=>1.2,_=>1.}}
pub fn critical_chance(code:u16)->f32{match code{SWORDSMAN_ULT|SWORDSMAN_EXTRA_ULT=>0.,SLEDGE_ULT=>0.1,SLEDGE_EXTRA_ULT=>0.,GLAIVE_ULT|GLAIVE_EXTRA_ULT=>0.7,STAFF_ULT|SICKLE_ULT=>0.5,DIAMOND_BLASTER_ULT=>0.7,DUAL_AXE_ULT=>0.3,NULL_ATTACK4=>0.2,NULL_JUMP=>0.8,141=>0.2,15|16|28|62|111|117|147|158=>0.3,19=>0.4,18=>0.5,220=>0.3,221=>0.5,222=>0.5,223=>0.4,224=>0.5,225=>0.5,226=>0.2,227=>1.,228=>0.5,229=>0.5,230=>0.5,231=>0.5,232=>0.5,234=>0.3,104=>0.3,134=>0.5,140=>0.3,163=>0.5,164=>0.5,176=>0.3,177=>0.8,185=>0.2,187=>0.2,189=>0.2,190=>0.2,191=>0.8,192=>0.3,193=>0.3,194=>0.3,195=>0.3,197=>0.3,198=>0.3,199=>0.4,201=>0.3,203=>0.8,204=>0.3,205=>0.3,207=>0.3,208=>0.3,209=>0.3,214=>0.1,_=>if dodge(code){0.}else{0.1}}}
pub fn sequence(style:Style)->&'static[Spec]{match style{Style::Fist=>FIST,Style::Basic=>BASIC,Style::DualBasic=>DUAL_BASIC,Style::Axe=>AXE,Style::Sword=>SWORD,Style::DualSword=>DUAL_SWORD,Style::Greatsword=>GREATSWORD,Style::Greataxe=>GREATAXE,Style::Longsword=>LONGSWORD,Style::DualLongsword=>DUAL_LONGSWORD,Style::Spear=>SPEAR,Style::Dagger=>DAGGER,Style::Tachi=>TACHI,Style::Legendary=>LEGENDARY_SWORD,Style::Obsidian=>OBSIDIAN_SWORD,Style::DualObsidian=>DUAL_OBSIDIAN_SWORD,Style::Aegis=>AEGIS_HEROBRINE,Style::Blue=>BLUE_DEMON}}
pub fn by_code(code:u16)->Option<Spec>{match code{SWORDSMAN_ULT=>return Some(SWORDSMAN_ULT_SPEC),SWORDSMAN_EXTRA_ULT=>return Some(SWORDSMAN_EXTRA_ULT_SPEC),SLEDGE_ULT=>return Some(SLEDGE_ULT_SPEC),SLEDGE_EXTRA_ULT=>return Some(SLEDGE_EXTRA_ULT_SPEC),GLAIVE_ULT=>return Some(GLAIVE_ULT_SPEC),GLAIVE_EXTRA_ULT=>return Some(GLAIVE_EXTRA_ULT_SPEC),MOUNT_ATTACK=>return Some(MOUNT_SPEC),DUAL_OBSIDIAN_EXTRA=>return Some(DUAL_OBSIDIAN_EXTRA_SPEC),OBSIDIAN_WALL=>return Some(OBSIDIAN_WALL_SPEC),OBSIDIAN_ULT1=>return Some(OBSIDIAN_ULT1_SPEC),OBSIDIAN_ULT2=>return Some(OBSIDIAN_ULT2_SPEC),OBSIDIAN_EXTRA_ULT=>return Some(OBSIDIAN_EXTRA_ULT_SPEC),OBSIDIAN_DASH=>return Some(OBSIDIAN_DASH_SPEC),OBSIDIAN_JUMP=>return Some(OBSIDIAN_JUMP_SPEC),OBSIDIAN_EXTRA=>return Some(OBSIDIAN_EXTRA_SPEC),FIST_EXTRA=>return Some(FIST_EXTRA_SPEC),STAFF_ULT=>return Some(STAFF_ULT_SPEC),SICKLE_ULT=>return Some(SICKLE_ULT_SPEC),BLACK_FIRE_ULT=>return Some(BLACK_FIRE_ULT_SPEC),HACKER_ULT=>return Some(HACKER_ULT_SPEC),DIAMOND_ATTRACTOR_ULT=>return Some(DIAMOND_ATTRACTOR_SPEC),DIAMOND_BLASTER_ULT=>return Some(DIAMOND_BLASTER_SPEC),EARTH_AXE_EXTRA=>return Some(EARTH_AXE_EXTRA_SPEC),EARTH_AXE_ULT=>return Some(EARTH_AXE_ULT_SPEC),HOOK_ULT1..=FLANKER_HOOK_ULT=>return HOOKED_ULTS.get((code-HOOK_ULT1)as usize).copied(),DUAL_AXE_ULT=>return Some(DUAL_AXE_ULT_SPEC),WOOPIE_THRUST=>return Some(WOOPIE_THRUST_SPEC),WOOPIE_FLY=>return Some(WOOPIE_FLY_SPEC),WOOPIE_RUSH=>return Some(WOOPIE_RUSH_SPEC),WOOPIE_DUAL1..=WOOPIE_DUAL3=>return WOOPIE_DUAL.get((code-WOOPIE_DUAL1) as usize).copied(),NULL_ATTACK1..=NULL_ATTACK4=>return NULL_NORMAL.get((code-NULL_ATTACK1) as usize).copied(),NULL_DASH=>return Some(NULL_DASH_SPEC),NULL_JUMP=>return Some(NULL_JUMP_SPEC),_ if code>255=>return None,_=>{}}match code{81=>return Some(REAPER_HIM[0]),87=>return Some(REAPER_HIM[1]),135=>return Some(REAPER_HIM[2]),141=>return Some(REAPER_HIM[3]),147=>return Some(REAPER_HIM[4]),152=>return Some(REAPER_HIM_DASH),153=>return Some(REAPER_HIM_JUMP),158=>return Some(REAPER_HIM_EXTRA),159=>return Some(REAPER_SUMMON),12..=16=>return Some(GLAIVE_HIM[(code-12)as usize]),17=>return Some(GLAIVE_HIM_DASH),18=>return Some(GLAIVE_HIM_JUMP),19=>return Some(SLEDGE_HIM_JUMP),24..=28=>return Some(SLEDGE_HIM[(code-24)as usize]),29=>return Some(SLEDGE_HIM_DASH),62=>return Some(AEGIS_EXTRA),69=>return Some(SWORDSMAN_HIM[0]),74=>return Some(SWORDSMAN_HIM[1]),75=>return Some(SWORDSMAN_HIM[2]),79=>return Some(SWORDSMAN_HIM[3]),80=>return Some(SWORDSMAN_HIM[4]),93=>return Some(SWORDSMAN_HIM_EXTRA),99=>return Some(DUAL_SWORD_EXTRA),105=>return Some(SWORDSMAN_HIM_DASH),111=>return Some(SLEDGEHAMMER_HIM_EXTRA),117=>return Some(SWORDSMAN_HIM_JUMP),123=>return Some(DUAL_LONGSWORD_EXTRA),129=>return Some(GLAIVE_HIM_EXTRA),_=>{}}if special(code){return SPECIAL.get((code-220)as usize).copied()}if approach(code){return APPROACH.get((code-184)as usize).copied()}if kick(code){return KICKS.get((code-172)as usize).copied()}if dodge(code){return DODGES.get((code-178)as usize).copied()}let n=code.checked_sub(64)?;let style=match n/6{0=>Style::Fist,1=>Style::Basic,2=>Style::DualBasic,3=>Style::Axe,4=>Style::Sword,5=>Style::DualSword,6=>Style::Greatsword,7=>Style::Greataxe,8=>Style::Longsword,9=>Style::DualLongsword,10=>Style::Spear,11=>Style::Dagger,12=>Style::Tachi,13=>Style::Legendary,14=>Style::Obsidian,15=>Style::DualObsidian,16=>Style::Aegis,17=>Style::Blue,_=>return None};sequence(style).get((n%6)as usize).copied()}
pub fn next(style:Style,index:u8)->Spec{let seq=sequence(style);seq[index as usize%seq.len()]}

fn base(id:&str)->Style{
 if let Some(p)=source_profile(id){return p.style}
 let n=id.rsplit(':').next().unwrap_or("");
 if id.starts_with("minecraft:"){
  if n.ends_with("_sword"){return Style::Basic}if n.ends_with("_axe"){return Style::Axe}
  if n=="trident"{return Style::Spear}if n=="mace"{return Style::Sword}
  return Style::Fist
 }
 match n{
  "legendary_sword"|"heavy_attack_legendary_sword"=>Style::Legendary,
  "shadow_obsidian_sword"=>Style::Obsidian,
  "diamond_armblade"|"diamond_moon_blade"=>Style::Dagger,
 "diamond_sickle"|"iron_sickle"=>Style::Spear,
  "diamond_laevateinn"|"crafting_table"|"crafting_table_weapon"=>Style::Tachi,
  "diamond_spear"|"double_diamond_glaive"|"iron_twin_blade_katana"|"ender_glaive"|"ender_slayer_scythe"|"blue_demon_trident"|"red_steel_axe_spear_long"|"red_steel_axe_spear_middle"|"red_steel_axe_spear_short"=>Style::Spear,
  "centranos_sword"|"giant_netherite_axe"|"obsidian_sledgehammer"|"giant_red_axe" =>if n.contains("axe")||n.contains("hammer"){Style::Greataxe}else{Style::Greatsword},
  "red_axe"|"earth_axe"|"samantha_the_killer_axe"=>Style::Axe,
  _ if n.contains("longsword")||n.contains("long_sword")=>Style::Longsword,
  _ if n.ends_with("axe")=>Style::Axe,
  _ if super::universal_guard::weapon(id)=>Style::Sword,
  _=>Style::Fist
 }
}
pub fn classify(main:&str,off:&str,kind:&str)->Style{
 if null_role(kind){return Style::Fist}
 if kind=="annoying_villagers_nclr:blue_demon"{return if base(main)==Style::Legendary{Style::Legendary}else{Style::Blue}}
 if kind=="annoying_villagers_nclr:aegis_herobrine"{return Style::Aegis}
 if diamond_attractor(main)||diamond_blaster(main)||hacker(main)||black_fire(main){return Style::Sword}
 if red_axe(main)||earth_axe(main){return Style::Axe}
 if sickle(main){return Style::Spear}
 if crafting_table(main){return Style::Tachi}
 if let Some(p)=source_profile(main){
  if matching_group(p,off){
   return match p.group {
    DualGroup::Sword|DualGroup::Axe|DualGroup::Longsword=>Style::DualSword,
    DualGroup::Obsidian=>Style::DualObsidian,
    _=>p.style
   }
  }
  return p.style
 }
 let a=base(main);let b=base(off);
 // A non-provider cannot match a verified provider's group. Preserve
 // normal legacy pairs (including the already restored vanilla dual axes).
 if source_profile(off).is_some(){return a}
 match(a,b){
 (Style::Basic,Style::Basic)=>Style::DualBasic,
 (Style::Obsidian,Style::Obsidian)=>Style::DualObsidian,
 (Style::Longsword,Style::Longsword)=>Style::DualLongsword,
 (Style::Sword|Style::Basic|Style::Axe,Style::Sword|Style::Basic|Style::Axe)=>Style::DualSword,
 _=>a
 }
}
pub fn melee_item(id:&str)->bool{
 id.is_empty()||id=="minecraft:air"||obsidian_weapon(id)||super::universal_guard::weapon(id)||id=="minecraft:trident"||id==super::blue_tridents::ITEM
}
pub fn reach(style:Style)->f64{match style{Style::Fist|Style::Dagger=>2.65,Style::Spear|Style::Blue=>3.45,Style::Greatsword|Style::Greataxe|Style::Legendary=>3.25,_=>3.0}}
#[derive(Clone,Copy,Default,Debug)]pub struct Arm{pub pitch:f32,pub yaw:f32,pub roll:f32}
#[derive(Clone,Copy,Default,Debug)]pub struct Motion{pub arms:[Arm;2],pub body_yaw:f32,pub body_pitch:f32,pub weight:f32}
fn smooth(v:f32)->f32{let x=v.clamp(0.,1.);x*x*(3.-2.*x)}
fn ramp(t:f32,a:f32,b:f32)->f32{smooth((t-a)/(b-a).max(0.01))}
pub fn motion(spec:Spec,t:f32)->Motion{
 if !(0. ..=spec.duration as f32).contains(&t){return Motion::default()}
 let mut out=Motion::default();
 for (i,arm) in out.arms.iter_mut().enumerate(){
  let hand=if i==0{RIGHT}else{LEFT};let sign=if i==0{1.}else{-1.};let mut last_end=0.;
  for (n,w) in spec.windows.iter().enumerate().filter(|(_,w)|w.hands&hand!=0){
   let a=w.start as f32;let b=w.end as f32;let next=spec.windows[n+1..].iter().find(|w|w.hands&hand!=0).map_or(spec.duration as f32,|w|w.start as f32);
   let finish=if next<=b{b+0.1}else{next};
   let load=ramp(t,last_end,a);let cut=ramp(t,a,b);let recover=ramp(t,b,finish);
   // Each active hand has its own windup, strike and recovery. Pose changes
   // by profile + attack index, not by a random world tick.
   let p=load-recover;let swing=load-2.*cut+recover;
   let reverse=if (spec.index as usize+n)%2==0{1.}else{-1.};
   let (lift,follow,yaw,roll)=match spec.style{
    Style::Fist=>(-68.,42.,18.,8.),Style::Dagger=>(-95.,52.,38.,10.),
    Style::Spear|Style::Blue=>(-57.,-61.,9.,11.),
    Style::Axe|Style::Greataxe=>(-154.,68.,21.,8.),
    Style::Greatsword|Style::Legendary=>(-151.,57.,41.,14.),
    Style::Tachi|Style::Longsword|Style::DualLongsword=>(-122.,68.,67.,19.),
    _=>(-105.,48.,58.,18.)
   };
   arm.pitch+=lift*(load-cut)+follow*(cut-recover);
   arm.yaw+=yaw*swing*sign*reverse;
   arm.roll+=roll*p*sign*(if spec.index%3==2{-1.}else{1.});
   out.weight=out.weight.max(p.clamp(0.,1.));
   out.body_yaw+=swing*sign*reverse*12.;
   out.body_pitch+=p*if matches!(spec.style,Style::Spear|Style::Blue){-11.}else{-5.};
   last_end=b;
  }
 }
 for a in &mut out.arms{a.pitch=a.pitch.clamp(-175.,110.);a.yaw=a.yaw.clamp(-85.,85.);a.roll=a.roll.clamp(-45.,45.);}
 out.body_yaw=out.body_yaw.clamp(-35.,35.);out.body_pitch=out.body_pitch.clamp(-18.,18.);out
}
#[test]fn source_windows_and_three_attack_chain_release(){
 let a=sequence(Style::Basic);assert_eq!((a[0].duration,a[0].start(),a[0].release()),(12,3,8));
 assert_eq!((a[2].duration,a[2].release()),(12,5));
 let d=sequence(Style::DualBasic);assert_eq!(d[1].windows[0].hands,LEFT);assert_eq!(d[2].windows[0].hands,RIGHT|LEFT);
 assert_eq!(sequence(Style::Legendary)[0].duration,50);
 let mut codes=std::collections::HashSet::new();
 for style in [Style::Fist,Style::Basic,Style::DualBasic,Style::Axe,Style::Sword,Style::DualSword,Style::Greatsword,Style::Greataxe,Style::Longsword,Style::DualLongsword,Style::Spear,Style::Dagger,Style::Tachi,Style::Legendary,Style::Obsidian,Style::DualObsidian,Style::Aegis,Style::Blue]{
  for s in sequence(style){assert!(codes.insert(s.code));assert_eq!(by_code(s.code).unwrap().duration,s.duration);
   assert!(s.windows.iter().all(|w|w.start<w.end&&w.end<=s.duration&&w.hands>0&&w.hands<=3));
  }
 }
 assert_eq!(next(Style::Basic,4).index,0);assert!(by_code(63).is_none());
}
#[test]fn source_timed_motion_uses_both_hands_and_returns_to_rest(){
 let d=sequence(Style::DualBasic);let left=motion(d[1],4.);
 assert!(left.arms[1].pitch.abs()>20.);assert_eq!(left.arms[0].pitch,0.);
 let both=motion(d[2],6.);assert!(both.arms.iter().all(|a|a.pitch.abs()>15.));
 for s in sequence(Style::Basic){for t in [0.,s.duration as f32]{let m=motion(*s,t);assert!(m.arms.iter().all(|a|a.pitch.abs()<0.01&&a.yaw.abs()<0.01));}}
 assert_ne!(motion(sequence(Style::Axe)[0],5.).arms[0].pitch,motion(sequence(Style::Basic)[0],5.).arms[0].pitch);
}

#[test]fn original_extra_attacks_have_exact_windows(){
 for (style,code,duration,bounds) in [
 (Style::Greatsword,250,50,&[(15,25)][..]),(Style::Greataxe,250,50,&[(15,25)][..]),
 (Style::Sword,251,33,&[(8,13),(14,20)][..]),(Style::Longsword,252,28,&[(5,9)][..]),
 (Style::Spear,253,26,&[(6,8),(10,13),(15,22)][..]),(Style::Dagger,254,26,&[(2,12)][..]),
 (Style::Tachi,255,41,&[(13,22)][..])]{
  let s=extra_spec(style).unwrap();assert_eq!((s.code,s.duration),(code,duration));assert_eq!(s.windows.iter().map(|w|(w.start,w.end)).collect::<Vec<_>>(),bounds);
 }
 assert_eq!(by_code(251).unwrap().windows[1].hands,0);
 assert_eq!(by_code(254).unwrap().windows[0].hands,0);
 for style in [Style::Fist,Style::Basic,Style::Axe,Style::Legendary,Style::Blue]{assert!(extra_spec(style).is_none());}
}

#[test]fn dual_weapon_extras_match_original_contact_groups(){
 let sword=extra_spec(Style::DualSword).unwrap();
 assert_eq!((sword.code,sword.duration),(99,38));
 assert_eq!(sword.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),vec![(10,20,RIGHT|LEFT)]);
 let long=extra_spec(Style::DualLongsword).unwrap();
 assert_eq!((long.code,long.duration),(123,36));
 assert_eq!(long.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),vec![(10,20,RIGHT),(10,20,LEFT)]);
 for (style,s) in [(Style::DualSword,sword),(Style::DualLongsword,long)] {
  assert_eq!(sequence(style).len(),5);assert!(sequence(style).iter().all(|w|w.code!=s.code));
  assert!(special(s.code));assert_eq!(damage_multiplier(s.code),1.);assert_eq!(critical_chance(s.code),0.1);
 }
}
#[test]fn aegis_extra_is_the_original_eight_contacts(){
 let s=extra_spec(Style::Aegis).unwrap();assert_eq!((s.code,s.duration),(62,33));
 assert_eq!(s.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),vec![(4,5,RIGHT),(6,7,RIGHT),(8,9,RIGHT),(10,11,RIGHT),(12,13,RIGHT),(14,15,RIGHT),(16,17,RIGHT),(20,22,RIGHT)]);
 assert_eq!(damage_multiplier(62),1.2);assert_eq!(critical_chance(62),0.3);assert!(special(62));
}

// Client-only original AnimationUtil locomotion style. These are render
// values, not combat packet IDs; a new idle never replaces a combat cue.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum Locomotion{Unarmed=1,Default,Spear,Greatsword,Tachi,Legendary,Aegis,Null,Elite,Reaper,Clone,Carry}
pub fn locomotion_style(kind:&str,main:&str,off:&str)->Option<Locomotion>{
 let k=kind.strip_prefix("annoying_villagers_nclr:")?;
 // Story and Bedrock additions and special knocked bodies keep their
 // established custom rendering. Unknown tools are never fabricated.
 if k.starts_with("animation_")||k.starts_with("bedrock_")||k=="elite_herobrine_knocked"{return None}
 let s=classify(main,off,kind);
 if reaper_role(kind,main,s){return Some(Locomotion::Reaper)}
 if glaive_role(kind,main,s)||sledge_role(kind,main,s)||swordsman_role(kind,main,s){return Some(Locomotion::Elite)}
 if k=="null"&&main=="annoying_villagers_nclr:null_weapon"{return Some(Locomotion::Null)}
 if k=="aegis_herobrine"&&main=="annoying_villagers_nclr:ender_aegis"{return Some(Locomotion::Aegis)}
 if crafting_table(main)||main=="annoying_villagers_nclr:crafting_table_weapon"{return Some(Locomotion::Carry)}
 if obsidian_weapon(main)&&matches!(s,Style::Fist|Style::DualObsidian){return Some(Locomotion::Clone)}
 if super::tactics::is_shield(main)||super::tactics::is_shield(off)||!melee_item(main){
  return None
 }
 Some(match s{
  Style::Fist=>Locomotion::Unarmed,Style::Spear=>Locomotion::Spear,
  Style::Greatsword|Style::Greataxe=>Locomotion::Greatsword,Style::Tachi=>Locomotion::Tachi,
  Style::Legendary=>Locomotion::Legendary,Style::Obsidian|Style::DualObsidian=>Locomotion::Clone,
  _=>Locomotion::Default
 })
}
pub fn locomotion_code(style:u8,limb:f32,speed:Option<f64>,movement_attr:f64,flags:i32,in_water:bool)->Option<(u8,bool)>{
 // Bits: passenger1, no_ai2, shift4, sprint8, airborne16. Preserve the
 // original priority; airborne and swimming retain the existing renderer.
 if !(1..=12).contains(&style)||!limb.is_finite(){return None}
 if flags&1!=0{return Some((26,false))}
 let (idle,walk,run)=match style{
  1=>(1,2,3),2=>(1,2,4),3=>(5,6,7),4=>(8,9,10),
  5=>(11,12,13),6=>(14,15,16),7=>(17,2,3),8=>(18,19,20),
  9=>(21,15,22),10=>(23,6,7),11=>(1,2,24),12=>(25,2,3),_=>return None
 };
 if flags&2!=0{return Some((idle,false))}
 if flags&16!=0{return None}
 if flags&4!=0{return Some((27,false))}
 let moving=limb.abs()>0.03&&speed.is_none_or(|s|s.is_finite()&&s>0.02);
 let fast=flags&8!=0||speed.is_some_and(|s|s.is_finite()&&s>0.09f64.max(movement_attr.max(0.)*0.38));
 Some(if moving&&!in_water&&fast{(run,true)}else if moving{(walk,false)}else{(idle,false)})
}
#[test]fn original_locomotion_profile_and_state_priority(){
 let ns="annoying_villagers_nclr:";
 let style=|k:&str,m:&str|locomotion_style(&format!("{ns}{k}"),&format!("{ns}{m}"),"");
 assert_eq!(style("reaper_herobrine","ender_slayer_scythe"),Some(Locomotion::Reaper));
 assert_eq!(style("glaive_herobrine","ender_glaive"),Some(Locomotion::Elite));
 assert_eq!(style("sledgehammer_herobrine","obsidian_sledgehammer"),Some(Locomotion::Elite));
 assert_eq!(style("null","null_weapon"),Some(Locomotion::Null));
 assert_eq!(style("aegis_herobrine","ender_aegis"),Some(Locomotion::Aegis));
 assert_eq!(style("steve","legendary_sword"),Some(Locomotion::Legendary));
 let r=Locomotion::Reaper as u8;
 assert_eq!(locomotion_code(r,0.,Some(0.),0.3,0,false),Some((23,false)));
 assert_eq!(locomotion_code(r,0.5,Some(0.06),0.3,0,false),Some((6,false)));
 assert_eq!(locomotion_code(r,0.5,Some(0.15),0.3,0,false),Some((7,true)));
 assert_eq!(locomotion_code(r,0.5,Some(0.15),0.3,0,true),Some((6,false)));
 assert_eq!(locomotion_code(r,0.5,Some(0.15),0.3,1,false),Some((26,false)));
 assert_eq!(locomotion_code(r,0.5,Some(0.15),0.3,2,false),Some((23,false)));
 assert_eq!(locomotion_code(r,0.5,Some(0.15),0.3,4,false),Some((27,false)));
 assert_eq!(locomotion_code(r,0.5,Some(0.15),0.3,16,false),None);
}

#[test]fn original_null_combat_profile_uses_extended_ids_and_exact_windows(){
 let n=role_sequence(super::null_weapons::NULL,"",Style::Fist);
 assert_eq!(n.iter().map(|s|(s.code,s.duration,s.windows.len())).collect::<Vec<_>>(),vec![(256,20,1),(257,22,2),(258,34,3),(259,40,5)]);
 assert_eq!(n[0].windows[0].hands,LEFT);assert_eq!((n[3].windows[4].start,n[3].windows[4].end),(24,32));
 assert_eq!(role_approach(super::null_weapons::NULL,"",Style::Fist,false).code,NULL_DASH);
 assert_eq!(role_approach(super::null_weapons::NULL,"",Style::Fist,true).code,NULL_JUMP);
 assert!(vertical(NULL_JUMP));assert!(!jump_on_start(NULL_JUMP));assert!(!special(NULL_ATTACK4));
 assert_eq!(damage_multiplier(NULL_JUMP),2.5);assert_eq!(critical_chance(NULL_JUMP),0.8);assert_eq!(critical_chance(NULL_ATTACK4),0.2);
 assert!(by_code(262).is_none());assert!(by_code(u16::MAX).is_none());
}

#[test]fn original_legendary_woopie_dual_needs_the_actual_ordered_equipment(){
 let main="annoying_villagers_nclr:legendary_sword";let off="annoying_villagers_nclr:woopie_the_sword";
 let seq=equipped_sequence("annoying_villagers_nclr:angry_steve",main,off,Style::Legendary);
 assert_eq!(seq.iter().map(|s|s.code).collect::<Vec<_>>(),[268,269,270,145,146]);
 let expected=[(49,[(10,13,RIGHT),(14,16,LEFT)]),(42,[(7,10,LEFT),(11,18,RIGHT)]),(40,[(9,13,RIGHT),(14,20,LEFT)])];
 for (s,(duration,windows)) in seq.iter().zip(expected){assert_eq!(s.duration,duration);assert_eq!(s.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),windows);assert_eq!(by_code(s.code).unwrap().index,s.index);}
 assert_eq!(equipped_sequence("x",main,"minecraft:diamond_sword",Style::Legendary)[0].code,142);
 assert!(!woopie_dual(off,main));assert!(!woopie_dual("annoying_villagers_nclr:heavy_attack_legendary_sword",off));
 assert_eq!(role_approach("x",main,Style::Legendary,false).code,210);assert_eq!(role_approach("x",main,Style::Legendary,true).code,211);
}

#[test]fn woopie_source_ultimate_timings(){
 let fly=by_code(WOOPIE_FLY).unwrap();let rush=by_code(WOOPIE_RUSH).unwrap();
 assert_eq!((fly.duration,fly.windows[0].start,fly.release(),fly.windows[0].hands),(13,0,10,LEFT));
 assert_eq!((rush.duration,rush.windows[0].start,rush.release(),rush.windows[0].hands),(24,5,15,RIGHT));
 assert!(vertical(WOOPIE_FLY)&&!vertical(WOOPIE_RUSH));
 assert_eq!((0..13).filter(|&t|woopie_followup(WOOPIE_FLY,t)).collect::<Vec<_>>(),[12]);
 assert_eq!((0..24).filter(|&t|woopie_rush_motion(WOOPIE_RUSH,t)).collect::<Vec<_>>(),[1,2,3]);
}

#[test]fn woopie_single_source_weighted_ultimate_and_timing(){
 let item=super::woopie::ITEM;
 assert!(woopie_single(item,Style::Sword));
 assert!(!woopie_single(item,Style::DualSword));assert!(!woopie_single("minecraft:diamond_sword",Style::Sword));
 assert_eq!((0..5).map(|r|woopie_single_ultimate(r).code).collect::<Vec<_>>(),[272,273,224,176,224]);
 let s=by_code(WOOPIE_THRUST).unwrap();
 assert_eq!((s.duration,s.windows[0].start,s.release(),s.windows[0].hands),(39,9,20,RIGHT));
 assert_eq!(damage_multiplier(s.code),2.1);assert!(special(s.code));
 assert_eq!((0..39).filter(|&t|woopie_thrust_wind(s.code,t)).collect::<Vec<_>>(),[15]);
 assert!(!woopie_thrust_wind(WOOPIE_RUSH,15));
}

#[test]fn dual_axe_source_ultimate_is_equipment_scoped_and_sixteen_contacts(){
 let a="minecraft:diamond_axe";let b="minecraft:iron_axe";
 assert!(dual_axe(a,b,classify(a,b,"npc")));
 assert!(!dual_axe(a,"minecraft:iron_sword",Style::DualSword));
 assert!(!dual_axe(a,b,Style::Sword));
 assert_eq!((0..2).map(|i|dual_axe_ultimate(i).code).collect::<Vec<_>>(),[274,176]);
 let s=by_code(DUAL_AXE_ULT).unwrap();
 assert_eq!((s.duration,s.release(),s.windows.len()),(60,44,16));
 assert_eq!(s.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),[
 (3,5,RIGHT),(5,8,LEFT),(10,12,LEFT),(12,15,RIGHT),(15,16,LEFT),(18,20,LEFT),
 (20,22,RIGHT),(22,24,LEFT),(24,27,RIGHT),(27,28,LEFT),(28,30,RIGHT),(30,32,LEFT),
 (32,34,RIGHT),(34,36,LEFT),(36,38,RIGHT),(40,44,LEFT)]);
 assert_eq!(damage_multiplier(s.code),1.5);assert_eq!(critical_chance(s.code),0.3);
}

#[test]fn hooked_and_red_equipment_uses_original_ultimate_lists(){
 let a="annoying_villagers_nclr:hooked_diamond_sword";let b="annoying_villagers_nclr:hooked_iron_sword";let c="annoying_villagers_nclr:hooked_golden_sword";let f="annoying_villagers_nclr:flanker_hooked_sword";let d="annoying_villagers_nclr:dnax_hooked_sword";let red="annoying_villagers_nclr:red_axe";
 for main in [a,b,c,f,d]{
   for off in ["","minecraft:diamond_sword","minecraft:diamond_axe"]{assert_eq!(classify(main,off,"x"),Style::Sword);}
   for off in [a,b,c,f,d]{assert_eq!(classify(main,off,"x"),Style::DualSword);}
 }
 assert_eq!(specialized_ultimate_pool(a,Style::Sword),Some(&[275,276,224,176][..]));
 assert_eq!(specialized_ultimate_pool(f,Style::Sword),Some(&[278,224,176][..]));
 assert_eq!(specialized_ultimate_pool(f,Style::DualSword),Some(&[277,225,176][..]));
 assert_eq!(specialized_ultimate_pool(d,Style::Sword),Some(&[221,224,176][..]));
 assert_eq!(specialized_ultimate_pool(d,Style::DualSword),Some(&[222,225,176][..]));
 assert_eq!(classify(red,"minecraft:diamond_axe","x"),Style::Axe);
 assert_eq!(specialized_ultimate_pool(red,Style::Axe),Some(&[227,176][..]));
 assert_eq!(specialized_ultimate_pool("minecraft:diamond_axe",Style::Axe),None);
 assert_eq!(specialized_ultimate_pool("annoying_villagers_nclr:dnax_hooked_sword_ability",Style::Sword),None);
 assert_eq!(specialized_ultimate_pool("annoying_villagers_nclr:giant_red_axe",Style::Greataxe),None);
 for (code,duration,windows) in [(275,33,vec![(8,15,RIGHT)]),(276,40,vec![(8,15,RIGHT)]),(277,33,vec![(5,8,RIGHT),(8,13,LEFT),(13,18,RIGHT)]),(278,33,vec![(8,18,RIGHT)])]{
  let s=by_code(code).unwrap();assert_eq!(s.duration,duration);assert_eq!(s.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),windows);
  assert!(special(code));assert_eq!((damage_multiplier(code),critical_chance(code)),(1.,0.1));
 }
}

#[test]fn diamond_swords_keep_source_single_hand_profiles(){
 let attract="annoying_villagers_nclr:diamond_attractor_sword";
 let blast="annoying_villagers_nclr:diamond_blaster_sword";
 for main in [attract,blast]{
  for off in ["","minecraft:diamond_sword",attract,blast]{
   assert_eq!(classify(main,off,"x"),Style::Sword);
   assert_eq!(equipped_sequence("x",main,off,Style::Sword).iter().map(|s|s.code).collect::<Vec<_>>(),vec![88,89,90,91,92]);
  }
 }
 assert_eq!(specialized_ultimate_pool(attract,Style::Sword),Some(&[DIAMOND_ATTRACTOR_ULT,176][..]));
 assert_eq!(specialized_ultimate_pool(blast,Style::Sword),Some(&[DIAMOND_BLASTER_ULT,176][..]));
 assert!(specialized_ultimate_pool(attract,Style::DualSword).is_none());
 assert!(specialized_ultimate_pool("annoying_villagers_nclr:diamond_blaster_sword_ability",Style::Sword).is_none());
 let a=by_code(DIAMOND_ATTRACTOR_ULT).unwrap();assert_eq!(a.duration,33);assert!(a.windows.is_empty());
 let b=by_code(DIAMOND_BLASTER_ULT).unwrap();assert_eq!(b.duration,17);assert_eq!(b.windows.len(),1);
 assert_eq!((b.windows[0].start,b.windows[0].end,b.windows[0].hands),(1,15,RIGHT));
 assert_eq!(damage_multiplier(b.code),1.5);assert_eq!(critical_chance(b.code),0.7);
 for tick in 0..=33 {assert_eq!(diamond_attractor_hook(a.code,tick),tick==2);assert!(!diamond_attractor_hook(b.code,tick));}
 assert!(special(a.code)&&special(b.code));assert!(by_code(297).is_none());
}

#[test]fn hacker_ultimate_source_profile_and_exact_windows(){
 let main="annoying_villagers_nclr:hacker_sword";
 for off in ["","minecraft:diamond_sword",main]{assert_eq!(classify(main,off,"x"),Style::Sword);}
 assert_eq!(specialized_ultimate_pool(main,Style::Sword),Some(&[HACKER_ULT,176][..]));
 assert!(specialized_ultimate_pool(main,Style::DualSword).is_none());
 let s=by_code(HACKER_ULT).unwrap();
 assert_eq!(s.duration,48);assert_eq!(s.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),[(9,13,RIGHT),(16,24,RIGHT),(27,35,RIGHT),(36,45,RIGHT),(46,47,RIGHT)]);
 assert!(special(s.code));assert_eq!(damage_multiplier(s.code),1.);assert_eq!(critical_chance(s.code),0.1);
 assert!(!super::rig_legendary::invulnerable(s.code));assert!(!vertical(s.code));assert!(!jump_on_start(s.code));
}

#[test]fn black_fire_source_profile_has_no_melee_collider(){
 let main="annoying_villagers_nclr:black_fire_sword";
 for off in ["","minecraft:diamond_sword",main]{assert_eq!(classify(main,off,"x"),Style::Sword);}
 assert_eq!(specialized_ultimate_pool(main,Style::Sword),Some(&[BLACK_FIRE_ULT,176][..]));
 assert!(specialized_ultimate_pool(main,Style::DualSword).is_none());
 let s=by_code(BLACK_FIRE_ULT).unwrap();assert_eq!(s.duration,30);
 assert_eq!(s.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),[(2,4,0)]);
 assert!(special(s.code));assert_eq!(damage_multiplier(s.code),1.);assert_eq!(critical_chance(s.code),0.1);
 assert!(!super::rig_legendary::invulnerable(s.code));
 assert_eq!((0..30).filter(|&t|black_fire_hook(s.code,t)).collect::<Vec<_>>(),[8]);
}

#[test]fn sickle_source_profiles_and_windows(){
 for main in ["annoying_villagers_nclr:iron_sickle","annoying_villagers_nclr:diamond_sickle"]{
  for off in ["","minecraft:diamond_sword",main]{assert_eq!(classify(main,off,"x"),Style::Spear);}
  assert!(melee_item(main));
  assert_eq!(specialized_ultimate_pool(main,Style::Spear),Some(&[SICKLE_ULT,176][..]));
  assert_eq!(equipped_sequence("x",main,"",Style::Spear).iter().map(|s|s.code).collect::<Vec<_>>(),[124,125,126,127,128]);
  assert_eq!(role_approach("x",main,Style::Spear,false).code,204);
  assert_eq!(role_approach("x",main,Style::Spear,true).code,205);
 }
 assert!(specialized_ultimate_pool("minecraft:trident",Style::Spear).is_none());
 let s=by_code(SICKLE_ULT).unwrap();assert!(special(s.code));assert_eq!(s.duration,53);
 assert_eq!(s.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),[(13,16,RIGHT),(16,20,RIGHT),(21,28,RIGHT)]);
 assert_eq!(damage_multiplier(s.code),2.5);assert_eq!(critical_chance(s.code),0.5);
}

#[test]fn crafting_table_registered_provider_uses_source_profile(){
 let m="annoying_villagers_nclr:crafting_table";
 let kind="annoying_villagers_nclr:steve";
 assert!(melee_item(m));assert!(crafting_table(m));assert!(!crafting_table("minecraft:crafting_table"));
 for off in ["","minecraft:diamond_sword",m]{
  assert_eq!(classify(m,off,kind),Style::Tachi);
  assert_eq!(equipped_sequence(kind,m,off,Style::Tachi).iter().map(|v|v.code).collect::<Vec<_>>(),[136,137,138,139,140]);
  assert_eq!(locomotion_style(kind,m,off),Some(Locomotion::Carry));
 }
 assert_eq!(role_approach(kind,m,Style::Tachi,false).code,196);
 assert_eq!(role_approach(kind,m,Style::Tachi,true).code,197);
 assert_eq!(specialized_ultimate_pool(m,Style::Tachi),Some(&[232,176][..]));
 assert_eq!(specialized_ultimate_pool("annoying_villagers_nclr:diamond_laevateinn",Style::Tachi),Some(&[232,176][..]));
 assert_eq!(classify("minecraft:crafting_table","",kind),Style::Fist);
 assert_eq!(locomotion_code(Locomotion::Carry as u8,0.,Some(0.),0.3,0,false),Some((25,false)));
 assert_eq!(locomotion_code(Locomotion::Carry as u8,0.5,Some(0.06),0.3,0,false),Some((2,false)));
 assert_eq!(locomotion_code(Locomotion::Carry as u8,0.5,Some(0.2),0.3,0,false),Some((3,true)));
 assert!(super::rig_pose::sample_locomotion(25,20.,false).is_some());
 for code in [136,137,138,139,140,196,197,250,232,176]{
  let s=by_code(code).unwrap();
  assert!(super::rig_pose::sample(code,s.release() as f32).is_some(),"{code}");
 }
}

#[test]fn registered_direct_source_profiles_and_groups(){
 let ns="annoying_villagers_nclr:";
 let actual=|id:&str|format!("{ns}{id}");
 let cases=&[
  ("blackscratcher",Style::Fist,DualGroup::None),
  ("diamond_claw",Style::Fist,DualGroup::None),
  ("blue_flame_sword",Style::Sword,DualGroup::Sword),
  ("clow_sword",Style::Sword,DualGroup::Sword),
  ("diamond_knight_sword",Style::Sword,DualGroup::Sword),
  ("dnax_hooked_sword",Style::Sword,DualGroup::Sword),
  ("flanker_hooked_sword",Style::Sword,DualGroup::Sword),
  ("hooked_diamond_sword",Style::Sword,DualGroup::Sword),
  ("hooked_golden_sword",Style::Sword,DualGroup::Sword),
  ("hooked_iron_sword",Style::Sword,DualGroup::Sword),
  ("jade_sword",Style::Sword,DualGroup::Sword),
  ("paladin_sword",Style::Sword,DualGroup::Sword),
  ("red_diamond_sword",Style::Sword,DualGroup::Sword),
  ("ruby_knight_sword",Style::Sword,DualGroup::Sword),
  ("ruby_sword",Style::Sword,DualGroup::Sword),
  ("thunder_diamond_blade",Style::Sword,DualGroup::Sword),
  ("centranos_sword",Style::Greatsword,DualGroup::None),
  ("diamond_greatsword",Style::Greatsword,DualGroup::None),
  ("iron_cleaver",Style::Greatsword,DualGroup::None),
  ("ruby_greatsword",Style::Greatsword,DualGroup::None),
  ("diamond_armblade",Style::Dagger,DualGroup::None),
  ("diamond_knife",Style::Dagger,DualGroup::None),
  ("diamond_moon_blade",Style::Dagger,DualGroup::None),
  ("golden_moon_blade",Style::Dagger,DualGroup::None),
  ("knife",Style::Dagger,DualGroup::None),
  ("netherite_knife",Style::Dagger,DualGroup::None),
  ("diamond_battleaxe",Style::Greataxe,DualGroup::None),
  ("diamond_greataxe",Style::Greataxe,DualGroup::None),
  ("giant_netherite_axe",Style::Greataxe,DualGroup::None),
  ("iron_greataxe",Style::Greataxe,DualGroup::None),
  ("netherite_greataxe",Style::Greataxe,DualGroup::None),
  ("wooden_door",Style::Greataxe,DualGroup::None),
  ("diamond_bolt",Style::Spear,DualGroup::None),
  ("diamond_spear",Style::Spear,DualGroup::None),
  ("double_diamond_glaive",Style::Spear,DualGroup::None),
  ("iron_twin_blade_katana",Style::Spear,DualGroup::None),
  ("netherite_spear",Style::Spear,DualGroup::None),
  ("spear_axe",Style::Spear,DualGroup::None),
  ("twin_diamond_spear",Style::Spear,DualGroup::None),
  ("diamond_chipped_longsword",Style::Longsword,DualGroup::Longsword),
  ("diamond_longsword",Style::Longsword,DualGroup::Longsword),
  ("iron_longsword",Style::Longsword,DualGroup::Longsword),
  ("ruby_longsword",Style::Longsword,DualGroup::Longsword),
  ("diamond_falchion",Style::Tachi,DualGroup::None),
  ("diamond_great_falchion",Style::Tachi,DualGroup::None),
  ("diamond_laevateinn",Style::Tachi,DualGroup::None),
  ("diamond_sabre",Style::Tachi,DualGroup::None),
  ("diamond_warblade",Style::Tachi,DualGroup::None),
  ("netherite_falchion",Style::Tachi,DualGroup::None),
  ("netherite_sabre",Style::Tachi,DualGroup::None),
  ("trapdoor",Style::Tachi,DualGroup::None),
  ("diamond_halberd",Style::Axe,DualGroup::None),
  ("iron_double_bladed_halberd",Style::Axe,DualGroup::None),
  ("iron_halberd",Style::Axe,DualGroup::None),
  ("samantha_the_killer_axe",Style::Axe,DualGroup::None),
  ("diamond_mace",Style::Sword,DualGroup::Axe),
  ("exterminator_battleaxe",Style::Sword,DualGroup::Axe),
  ("exterminator_battleaxe_green",Style::Sword,DualGroup::Axe),
  ("golden_mace",Style::Sword,DualGroup::Axe),
  ("great_sword",Style::Sword,DualGroup::None),
  ("shadow_obsidian_sword",Style::Obsidian,DualGroup::Obsidian),
  ("woopie_the_sword",Style::Sword,DualGroup::Legendary),
 ];
 for &(id,style,group) in cases{
  let id=actual(id);let p=source_profile(&id).unwrap();
  assert_eq!((p.style,p.group),(style,group));
  assert!(super::native_stats::ATTACK.contains(&id.as_str()));
  assert_eq!(classify(&id,"","npc"),style);
  assert_eq!(classify(&id,"minecraft:diamond_sword","npc"),style);
  assert_eq!(classify(&id,"minecraft:diamond_axe","npc"),style);
  assert_eq!(classify(&id,&id,"npc"),match group{DualGroup::Sword|DualGroup::Axe|DualGroup::Longsword=>Style::DualSword,DualGroup::Obsidian=>Style::DualObsidian,_=>style});
  for spec in sequence(style){assert!(super::rig_pose::sample(spec.code,0.).is_some());assert!(spec.windows.iter().enumerate().all(|(i,_)|super::rig_hitbox::has_source_colliders(spec.code,i)));}
 }
 let ga=actual("exterminator_battleaxe");let gb=actual("golden_mace");let s=actual("diamond_knight_sword");
 assert_eq!(classify(&ga,&gb,"npc"),Style::DualSword);assert!(dual_axe(&ga,&gb,Style::DualSword));
 assert_eq!(classify(&ga,&s,"npc"),Style::Sword);assert!(!dual_axe(&ga,&s,Style::DualSword));
 assert_eq!(classify(&s,&ga,"npc"),Style::Sword);
 assert_eq!(specialized_ultimate_pool(&ga,Style::DualSword),Some(&[DUAL_AXE_ULT,176][..]));
 assert_eq!(classify(&actual("iron_longsword"),&actual("diamond_longsword"),"npc"),Style::DualSword);
 assert_eq!(classify(&actual("hooked_iron_sword"),&s,"npc"),Style::DualSword);
 assert_eq!(classify(&actual("blue_flame_sword"),&s,"npc"),Style::DualSword);
 assert_eq!(specialized_ultimate_pool(&actual("blue_flame_sword"),Style::DualSword),Some(&[222,225,176][..]));
 assert_eq!(specialized_ultimate_pool(&actual("clow_sword"),Style::Sword),Some(&[221,224,176][..]));
 assert_eq!(classify(&actual("diamond_claw"),&s,"npc"),Style::Fist);
 assert!(melee_item(&actual("diamond_claw")));
 assert!(!melee_item(&actual("diamond_bolt")));
 assert!(source_profile("other:diamond_claw").is_none());
 assert!(source_profile(&actual("great_sword_skill")).is_none());
}
#[test]fn staff_original_two_contact_ultimate_and_tachi_jump(){
 for item in ["double_diamond_glaive","iron_twin_blade_katana","twin_diamond_spear"]{
  let id=format!("annoying_villagers_nclr:{item}");assert!(staff(&id)&&melee_item(&id));
  assert_eq!(classify(&id,"","npc"),Style::Spear);
  assert_eq!(specialized_ultimate_pool(&id,Style::Spear),Some(&[STAFF_ULT,176][..]));
  assert_eq!(equipped_sequence("npc",&id,"",Style::Spear).iter().map(|s|s.code).collect::<Vec<_>>(),[124,125,126,127,128]);
  assert_eq!(role_approach("npc",&id,Style::Spear,false).code,204);
  assert_eq!(role_approach("npc",&id,Style::Spear,true).code,205);
 }
 assert!(!staff("annoying_villagers_nclr:diamond_bolt"));
 assert_eq!(role_approach("npc","annoying_villagers_nclr:trapdoor",Style::Tachi,true).code,193);
 assert_eq!(role_approach("npc","annoying_villagers_nclr:trapdoor",Style::Tachi,false).code,208);
 assert_eq!(role_approach("npc","annoying_villagers_nclr:crafting_table",Style::Tachi,true).code,197);
 let s=by_code(STAFF_ULT).unwrap();assert!(special(s.code));assert_eq!(s.duration,51);
 assert_eq!(s.windows.iter().map(|w|(w.start,w.end,w.hands)).collect::<Vec<_>>(),[(10,15,RIGHT),(33,42,RIGHT)]);
 assert_eq!(damage_multiplier(s.code),2.5);assert_eq!(critical_chance(s.code),0.5);
}

#[test]fn great_sword_source_melee_profile_rejects_non_damaging_ultimate(){
 let main="annoying_villagers_nclr:great_sword";
 assert_eq!(classify(main,"annoying_villagers_nclr:diamond_knight_sword","npc"),Style::Sword);
 assert_eq!(equipped_sequence("npc",main,main,Style::Sword).iter().map(|s|s.code).collect::<Vec<_>>(),[88,89,90,91,92]);
 assert_eq!(role_approach("npc",main,Style::Sword,false).code,192);
 assert_eq!(role_approach("npc",main,Style::Sword,true).code,193);
 assert_eq!(specialized_ultimate_pool(main,Style::Sword),Some(&[224,176][..]));
 assert!(specialized_ultimate_pool(main,Style::Sword).unwrap().iter().all(|c|!by_code(*c).unwrap().windows.is_empty()));
 assert_eq!(extra_spec(Style::Sword).unwrap().code,251);
 assert!(source_profile("annoying_villagers_nclr:great_sword_skill").is_none());
}
#[test]fn fist_extra_matches_original_source_foot_window(){
 let s=by_code(FIST_EXTRA).unwrap();assert_eq!((s.duration,s.windows.len(),s.windows[0].start,s.windows[0].end,s.windows[0].hands),(32,1,9,17,RIGHT_FOOT));
 assert_eq!(damage_multiplier(s.code),1.);assert_eq!(critical_chance(s.code),0.1);assert!(special(s.code));
 for id in ["","minecraft:air","annoying_villagers_nclr:diamond_claw","annoying_villagers_nclr:blackscratcher"]{assert!(true_unarmed(id));assert_eq!(specialized_ultimate_pool(id,Style::Fist),Some(&[220,176][..]));}
 for id in ["other:diamond_claw","annoying_villagers_nclr:obsidian_weapon","annoying_villagers_nclr:shadow_obsidian_weapon","annoying_villagers_nclr:great_sword"]{assert!(!true_unarmed(id))}
}

#[test]fn source_obsidian_fists_and_group(){
 for id in ["obsidian_weapon","shadow_obsidian_weapon","shadow_obsidian_pillar"]{
 let id=format!("annoying_villagers_nclr:{id}");
 let style=classify(&id,"","annoying_villagers_nclr:herobrine_clone");
 assert_eq!(style,Style::Fist);assert!(melee_item(&id));
 let n=equipped_sequence("npc",&id,"",style);
 assert_eq!(n.iter().map(|s|s.code).collect::<Vec<_>>(),[64,65,66,67,68,FIST_EXTRA]);
 assert_eq!(n.iter().map(|s|s.index).collect::<Vec<_>>(),[0,1,2,3,4,5]);
 assert_eq!(locomotion_style("annoying_villagers_nclr:herobrine_clone",&id,""),Some(Locomotion::Clone));
 }
 assert_eq!(classify("annoying_villagers_nclr:shadow_obsidian_pillar","annoying_villagers_nclr:shadow_obsidian_sword","npc"),Style::DualObsidian);
 assert_eq!(equipped_sequence("npc","other:obsidian_weapon","",Style::Fist).len(),5);
 assert_eq!(equipped_sequence("npc","","",Style::Fist).len(),5);
}

#[test]fn obsidian_specials_use_true_profile_and_source_windows(){
 for suffix in ["obsidian_weapon","shadow_obsidian_weapon","shadow_obsidian_pillar"]{
  let id=format!("annoying_villagers_nclr:{suffix}");
  for (s,c,d,a,z) in [(role_approach("npc",&id,Style::Fist,false),OBSIDIAN_DASH,19,2,15),(role_approach("npc",&id,Style::Fist,true),OBSIDIAN_JUMP,23,6,20),(role_extra("npc",&id,Style::Fist).unwrap(),OBSIDIAN_EXTRA,28,9,18)]{
   assert_eq!((s.code,s.duration,s.windows[0].start,s.windows[0].end),(c,d,a,z));assert_eq!(by_code(c).unwrap().duration,d);
  }
 }
 assert!(jump_on_start(OBSIDIAN_JUMP));assert!(!vertical(OBSIDIAN_JUMP));assert!(!jump_on_start(OBSIDIAN_DASH));
 assert!(approach(OBSIDIAN_DASH)&&approach(OBSIDIAN_JUMP)&&special(OBSIDIAN_EXTRA));
 assert_eq!(role_approach("npc","other:obsidian_weapon",Style::Fist,false).code,184);
 assert!(role_extra("npc","other:obsidian_weapon",Style::Fist).is_none());
 assert_eq!((0..30).filter(|&a|obsidian_hide_main(OBSIDIAN_EXTRA,a)).collect::<Vec<_>>(),(12..28).collect::<Vec<_>>());
 assert!(!obsidian_hide_main(OBSIDIAN_DASH,12));
}

#[test]fn obsidian_ultimate_profile_has_true_timing_and_no_fake_ult1_contact(){
 for name in ["obsidian_weapon","shadow_obsidian_weapon","shadow_obsidian_pillar"]{
  let id=format!("annoying_villagers_nclr:{name}");
  assert_eq!(specialized_ultimate_pool(&id,Style::Fist),Some(&[292,293,294][..]));
 }
 let wall=by_code(291).unwrap();assert_eq!((wall.duration,wall.start(),wall.release()),(23,2,12));
 let a=by_code(292).unwrap();assert_eq!(a.duration,51);assert!(a.windows.is_empty());
 let a=by_code(293).unwrap();assert_eq!((a.duration,a.start(),a.release(),a.windows[0].hands),(26,10,22,RIGHT|LEFT));
 let a=by_code(294).unwrap();assert_eq!((a.duration,a.start(),a.release(),a.windows[0].hands),(30,10,18,RIGHT|LEFT));
 for code in 292..=294{assert!(special(code)&&super::rig_legendary::invulnerable(code));}
 assert!(!super::rig_legendary::invulnerable(291));
}

#[test]fn sword_ultimate_profiles_and_immunity_match_original(){
 let sword="annoying_villagers_nclr:shadow_obsidian_sword";let pillar="annoying_villagers_nclr:shadow_obsidian_pillar";
 assert_eq!(specialized_ultimate_pool(sword,Style::Obsidian),Some(&[292,234][..]));
 assert_eq!(specialized_ultimate_pool(sword,Style::DualObsidian),Some(&[292,235][..]));
 assert_eq!(specialized_ultimate_pool(pillar,Style::DualObsidian),Some(&[292,235][..]));
 assert_eq!(specialized_ultimate_pool(pillar,Style::Fist),Some(&[292,293,294][..]));
 assert!(!obsidian_sword_profile("other:shadow_obsidian_sword",Style::Obsidian));
 assert!(!super::rig_legendary::invulnerable(234));assert!(super::rig_legendary::invulnerable(235));
 assert_eq!(by_code(234).unwrap().duration,50);assert_eq!(by_code(235).unwrap().duration,42);
 assert_eq!((damage_multiplier(234),critical_chance(234)),(1.5,0.3));
 assert_eq!((damage_multiplier(214),critical_chance(214)),(1.2,0.1));
}

#[test]fn dual_obsidian_offhand_extra_exact_windows_and_visibility(){
 let v=by_code(DUAL_OBSIDIAN_EXTRA).unwrap();assert_eq!(v.duration,42);assert_eq!(v.style,Style::DualObsidian);
 assert_eq!(v.windows.len(),2);
 assert_eq!((v.windows[0].start,v.windows[0].end,v.windows[0].hands),(6,13,LEFT));
 assert_eq!((v.windows[1].start,v.windows[1].end,v.windows[1].hands),(14,22,LEFT));
 assert!(special(v.code));assert!(!obsidian_ultimate(v.code));
 assert_eq!((0..45).filter(|&t|obsidian_hide_off(v.code,t)).collect::<Vec<_>>(),(16..42).collect::<Vec<_>>());
 assert!(!obsidian_hide_main(v.code,16));
}
