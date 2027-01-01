# Original obsidian sword ultimates (preview.119)

Reference: GPL-3.0 AnnoyingLib pin d9aadbfe012bc4f3387ffe63e817ea42ec28b598; RigAnimationSpecs (2a77f0c6fc6a99d95e9a121113a5087b102be3af), HerobrineUtil (d020f17a93004e7618d6b14117d873b775c02449), RigCombatProfiles (64d149f22d56578d46e9a8ea21af47f60e6a437a). RigObsidianPoseData1..4 were matched directly, and all 14 existing sword clips / 4,998 authored keys match the indexed runtime binary exactly. No duplicate animation archive or substituted weapon is used.

| Wire | Existing clip | Actual effect frame |
| --- | --- | --- |
| 213 | OBSIDIAN_SWORD_JUMP_ATTACK | 11 small slam |
| 157 | DUAL_OBSIDIAN_SWORD_ATTACK4 | 18 small slam |
| 214 | DUAL_OBSIDIAN_SWORD_DASH_ATTACK | 9 small slam |
| 215 | DUAL_OBSIDIAN_SWORD_JUMP_ATTACK | 8 small slam |
| 234 | OBSIDIAN_SWORD_ULT (50t) | 10/17/28 independent small slam + long-pillar wall |
| 235 | DUAL_OBSIDIAN_SWORD_ULT (42t) | 25 small slam + four rings, forward line only for real pillar main hand |
| 291/292 | Shared source wall / ULT1 | 4/2, correct long-pillar routes |

The single sword and dual matched group now select their two original ultimate alternatives, each still within the existing bounded 10%/120-tick finisher policy. Only the dual ultimate and shared ULT1 inherit the existing scoped immunity; the single sword ultimate is dangerous but not invulnerable in the source. Small ground impacts use the original caster-ground forward offset (1.0 or 1.4), count 25, radius 0.55/1.5; no duplicate damage. The effect mask prevents duplicate hooks without suppressing another authored event on the same frame.

Four source rings: delays 0/2/4/6 ticks, 6/11/14/19 angular samples at radii 2.5/3.5/4.5/5.5, using the original float lookup convention. Lock center X/Z at cast, resolve actual loaded MotionBlockingNoLeaves height at placement. Existing native temporary block expiration, owner identity, terrain-protection and global active/pending budgets continue to apply. Never replace a non-air block or liquid; the original directional block state is still unsupported by the registered asset, so existing orientation remains. Single/dual distinct projectile specials (middle pillar and offhand animation) and full upstream probability/danger reactions remain unfinished. Only the original wall choice is enabled as the additional special, leaving the other half of the existing budget unused instead of substituting an incorrect projectile. Actual iOS gameplay still requires testing.

- Native regression: 311 passed, zero failed; all 50 ring columns and the original same-frame wall/slam, equipment selection and immunity assertions verified.
