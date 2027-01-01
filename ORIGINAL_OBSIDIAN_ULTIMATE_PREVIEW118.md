# Original obsidian defense and ultimates (preview.118)

Source: GPL-3.0 AnnoyingLib d9aadbfe012bc4f3387ffe63e817ea42ec28b598, RigObsidianPoseData1 blob 41fff13256eae37fc9bff25d9490ff7dc5698372, RigAnimationSpecs, RigCombatProfiles and HerobrineUtil. The independent pose archive has 854 authored keys across four clips; previous tables are unchanged.

| Wire | Clip | Duration | Effect frame | Real melee collider |
| --- | --- | --- | --- | --- |
| 291 | OBSIDIAN_PILLAR_EXTRA_ATTACK | 23 | 4 | right elbow 2..12 |
| 292 | OBSIDIAN_ULT1 | 51 | 2 | none (native temporary-block contact only) |
| 293 | OBSIDIAN_ULT2 | 26 | 13 | both elbows 10..22 |
| 294 | OBSIDIAN_EXTRA_ULT | 30 | 10 | both elbows 10..18 |

- Actual single obsidian providers only. Extra wall shares the existing 15% special budget; the three original ultimate alternatives share the existing 10%/120-tick bounded finisher budget. Source full special probabilities are not yet identical. Ultimate effects do not depend on an invented melee collider and select only an actual valid nearby target.
- Normal/shadow wall is 3x3 immediate; long pillar is the original eight full-pitch eye-relative placements. Ult1 normal/shadow locks the target base at its cast, then a 12-block column (one per tick); long pillar locks eye and basis at delay two, then follows the original 25-cell delayed forward schedule. Ult2 is the original 3x3x3 cube. Extra ult is 48 cardinal cross placements evaluated at the caster's actual eye each delay, or the 25-cell narrowing five-row long pillar defense. Every hook claims once per animation, uses real temporary native blocks, loaded empty cells, owner UUID and dimension checks; bounded queues and active block budget remain. The scoped existing damage immunity permit is established before starting the three ultimate clips, ends at the authored duration and excludes kill/void.
- Deliberate limitations: original long-pillar directional block state is not registered in the existing NCLR assets; retain existing model orientation. No replacing/liquid restoration; retain only loaded air placements and existing native 25-tick owner-bound lifecycle. Original dangerous flag / other actors' reaction and dual obsidian sword profile still need exact restoration; no fake radius damage or new key.
- 307 native tests (including original frame/geometry, SAT elbow windows, empty collider and scoped identity permit expiration); real iOS gameplay not yet tested.
