# Original obsidian approaches and throwing special (preview.117)

Source: GPL-3.0 AnnoyingLib, d9aadbfe012bc4f3387ffe63e817ea42ec28b598.
RigObsidianPoseData1.java Git blob 41fff13256eae37fc9bff25d9490ff7dc5698372.
Reproduce with tools/extract_original_obsidian_special_pose.py and encode_original_rig_pose.py.
732 authored keys in the independent 13032-byte pose table, SHA256 590c05fb35a8c38d92aac35766e26e97b147c47883ce09fab18ba3529deb79cf.

* 288 OBSIDIAN_DASH_ATTACK: 19 ticks, left elbow 2..15; frame 3 samples left-hand position at source frame 2, creates up to six real temporary blocks, one per tick.
* 289 OBSIDIAN_JUMP_ATTACK: 23 ticks, actual jump at start, right foot 6..20. At frame 10, original small ground-slam (1 block forward, 25 dust, 0.55 radius, 1.5 fracture) and two-tick delayed four-axis small cross, at the real current eye position and offsets 3 blocks away. Normal/shadow gets two vertical blocks, long pillar gets one.
* 290 OBSIDIAN_EXTRA_ATTACK: 28 ticks, right elbow 9..18. At frame 12 throws the actual material projectile from the authored right hand, hides main-hand tool for the remaining visual clip without changing inventory.
* Only the three verified single obsidian-weapon providers use these moves. Preserve existing approach prediction, native real hitbox contacts, bounded combo and special budgets, no new user keys, previous wire IDs unchanged (legacy peers clear unknown extended actions).
* Existing port's temporary safe-empty-cell restriction, 25 tick lifecycle, default pillar orientation, bounded pending/projectile counts and dust adaptation are retained. Original filler/replaceable terrain and fluid restoration, dedicated pillar-wall extra and source ultimates, dual obsidian sword spells, exact Java special chance/selection distribution and iOS gameplay are NOT declared finished.
