# Original Woopie dual NPC flight and rush

GPL-3.0-only source: https://github.com/PlaIsMe/AnnoyingLib/tree/d9aadbfe012bc4f3387ffe63e817ea42ec28b598
Verified blobs RigSwordPoseData6 4bea26ffe31aaad144f5201ec58f67e819b9eef9,
RigAnimationSpecs 2a77f0c6fc6a99d95e9a121113a5087b102be3af,
RigCombatProfiles 64d149f22d56578d46e9a8ea21af47f60e6a437a,
RigAnimationController 780f514e7269f4413f94dcc20eab8aa6803d52a4,
RigAnimatedMeleeAttackGoal bb522442bfc868740aa060ce21bd0c21657c2fec.

Distinct V3 animations 271 and 272 contain 306 original keyframes, preserve all old IDs and tables.
Dual profile requires actual Legendary Sword main hand and Woopie offhand.
Flight: real scoped invulnerability, stop velocity and source left-weapon X/Z at ground+0.05, native radius-2 wind explosion with no terrain damage; source 13-tick clip, 0..10 left sword collision, collision-safe authored vertical movement; frame 12 transfers to actual existing Legendary Sword ultimate (with existing frame 10 ground fracture and six rings).
Rush: source 24-tick clip, actual offhand wind blast at start, real horizontal 2.2 velocity at ticks 1..3 preserving vertical motion, original 5..15 RIGHT_SWORD collision. The source's right sword collider is preserved despite dual equipment. Native gust and existing wind sound substitute for unavailable Effekseer and mute-packet integration.
Retain source 15% ultimate chance and existing 20-tick opportunity/200-tick cooldown. Angry Steve has the original third awakening alternative when not already awake; non-Angry dual actors do not use Angry Steve-specific awakening.
Existing scheduler validates owner/target UUID, equipment, life, visibility at entry, no AI/mount, loaded collision bounds; scoped permit transition and no duplicate scripted attacks. Native gravity and current source root-motion caps are adaptations. Single Woopie-specific NPC ultimate, source client effect runtime, exact mobile visuals and actual iOS combat verification remain outstanding. Player special and standard dual normal chain unchanged.
