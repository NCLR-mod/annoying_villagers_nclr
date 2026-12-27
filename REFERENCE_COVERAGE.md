# 原版代码覆盖盘点（2026-12-28）
  
已定位原作者仓库中保留的两套历史分支，而非第三方镜像：
- [Java 1.21.1 / 2.0.9](https://github.com/PlaIsMe/AnnoyingLib/tree/annoyingvillagers-1.21.1)，`gradle.properties` 固定 2.0.9；此版已拆分 Herobrine 相关内容。
- [Java 26.1.2 / 3.0.7](https://github.com/PlaIsMe/AnnoyingLib/tree/annoyingvillagers-26.1.2)，`gradle.properties` 固定 3.0.7，是保留完整 Herobrine 内容的近代原版分支。此前项目依据的 3.0.3 可能和它有差异。

以下只从公开 Java 注册文件中抽取直接字符串 ID 并与本地 Horizon 注册文件名比较；不是完整代码语义分析，也不能用 ID 比例虚称玩法完成度。部分原版实体已经用不同 ID 的 NCLR 投射物、展示实体、原版生物适配；相同 ID 也不证明 AI、动画、属性或技能完全移植。原始 Java 代码不加入本 Rust 仓库，模型音效等仍遵从各自授权。

| 分支 | 类别 | Java 直接注册 ID 数 | 本地对应文件数量 | 同名 ID | 未同名 |
| --- | --- | ---: | ---: | ---: | ---: |
| 1.21.1 / 2.0.9 | 实体 | 25 | 41 | 14 | 11 |
| 1.21.1 / 2.0.9 | 物品 | 104 | 174 | 104 | 0 |
| 1.21.1 / 2.0.9 | 方块 | 1 | 0 | 0 | 1 |
| 26.1.2 / 3.0.7 | 实体 | 66 | 41 | 29 | 37 |
| 26.1.2 / 3.0.7 | 物品 | 180 | 174 | 127 | 53 |
| 26.1.2 / 3.0.7 | 方块 | 9 | 0 | 0 | 9 |

## 优先复核的未同名 ID

### 1.21.1 / 2.0.9 · 实体

`black_fire`、`blue_demon_thrown_trident`、`blue_demon_thunder_beam`、`diamond_bolt_projectile`、`electric_area`、`electric_phase`、`flying_shockwave`、`golem_arms`、`hook_gun_hook`、`thrown_poison_egg`、`trident_lightning_bolt`

### 1.21.1 / 2.0.9 · 物品

无未同名 ID

### 1.21.1 / 2.0.9 · 方块

`enchant_bed`

### 26.1.2 / 3.0.7 · 实体

`av_warden`、`black_fire`、`black_hole`、`block_projectile`、`blue_demon_thrown_trident`、`blue_demon_thunder_beam`、`diamond_bolt_projectile`、`dragon_beam`、`dragon_meteorite`、`electric_area`、`electric_phase`、`elite_herobrine_knocked`、`enchanted_arrow`、`ender_aegis_projectile`、`floating_look_block`、`flying_shockwave`、`golem_arms`、`herobrine_dragon`、`hook_gun_hook`、`infected_chris`、`infected_player_npc`、`infected_the_most_moist_burrit0`、`item_projectile`、`null_axe`、`null_hoe`、`null_pickaxe`、`null_shovel`、`null_skeleton`、`null_sword`、`portal`、`projectile_enchanted_ender_pearl`、`rising_wall_block`、`shockwave_block`、`snake_blade`、`thrown_poison_egg`、`trident_lightning_bolt`、`vacuum_slice`

### 26.1.2 / 3.0.7 · 物品

`bedrock_weapon`、`demoniac_voltage_reaver_blade`、`demoniac_voltage_reaver_fragment`、`demoniac_voltage_reaver_hilt`、`diamond_armblade`、`diamond_attractor_sword`、`diamond_battleaxe`、`diamond_blaster_sword`、`diamond_blaster_sword_ability`、`diamond_chipped_longsword`、`diamond_claw`、`diamond_falchion`、`diamond_great_falchion`、`diamond_greataxe`、`diamond_greatsword`、`diamond_halberd`、`diamond_knife`、`diamond_knight_sword`、`diamond_laevateinn`、`diamond_longsword`、`diamond_mace`、`diamond_moon_blade`、`diamond_sabre`、`diamond_sickle`、`diamond_warblade`、`double_diamond_glaive`、`elite_obsidian`、`elite_obsidian_big`、`elite_obsidian_body`、`elite_obsidian_long`、`enchanted_arrow`、`enchanted_ender_pearl`、`ender_aegis_projectile`、`golden_longsword`、`golden_mace`、`golden_moon_blade`、`hooked_diamond_sword`、`hooked_golden_sword`、`hooked_iron_sword`、`inventory_viewer`、`iron_cleaver`、`iron_longsword`、`iron_sickle`、`jade_sword`、`jessica_the_dark_shield`、`knife`、`red_diamond_sword`、`ruby_greatsword`、`ruby_longsword`、`shadow_obsidian_burst`、`shadow_obsidian_straight`、`twin_diamond_spear`、`warden_axe`

### 26.1.2 / 3.0.7 · 方块

`crying_obsidian`、`enchant_bed`、`end_fire`、`fracture_block`、`obsidian`、`shadow_obsidian`、`shadow_obsidian_long_pillar`、`shadow_obsidian_middle_pillar`、`shadow_obsidian_short_pillar`

## 已确认的行为差距与优先级

- **P0 世界进度差异**：公开项目描述称进入末地即 Hard，但 26.1.2 / 3.0.7 实际 `event/ProgressionEvent.java` 与 `util/ProgressionUtil.java` 在任意跨维度/历史下界或末地成就时达到 Medium，击败末影龙或历史龙战已完成才 Hard。0.7.0-preview.1 的 staging 已按公开描述作阶段，因此后续源码版应优先对齐实际 3.0.7 行为，并照顾已经保存的进度（不回退）；SDK 固定版提供 `PlayerRef::advancement_progress`、`LevelRef::dragon_fight`。
- **P0 战斗恢复**：原版 `event/RigStunCombatEvent.java` 记录实际造成伤害、持续眩晕、玩家暴击约 30% 触发以及倒地攻击限制。SDK 暴击钩子缺身份，需验证可靠事件关联，不造假。
- **P1 蓝魔与稀有角色**：原版 `spawnhandler/BluedemonData.java` 使用世界共享的 10 分钟生成领取冷却；同类稀有人物也有 SavedData。现候选仅附近数量和低频天气限制，下一版应避免跨区域重复稀有 Boss。完整脱手三叉戟、雷电束、第二阶段、召回需要按 `BlueDemonEntity.java` 等逐项核对。
- **P1 暗影 HIM 三黑曜石、Greg 事件完善**：现有基础持续弹幕、入侵预警/队伍/到期处理，尚缺悬浮三槽实体储备、原版防御消耗、Greg 临死召唤和逃离、入侵计时与跨保存的队伍界面。参考已记录的官方源类。
- **P1 原版信号火箭**：原版 `event/FireworkUseEvent.java` 识别特定图案的黑色苦力怕火箭，冷却 250 tick，并调用 VillagerUtil 对应召集；现有红色信号弹是从公开基岩版说明启发的额外物品，不能冒充 Java 原版信号功能。下一版保留两者区分，并研究具体烟火图案与村侦响应。
- **P2 新的专有实体与可消耗道具**：优先与主线强关联的 Null 悬浮武器、传送门、蓝魔雷束、黑曜石方块与高阶装备；依赖本地已授权资源、真实 SDK 能力、对每种实体的光效/碰撞/状态回归。不要为了名义数量增加无功能占位或复制其他用户仓库。
- **P2 创造栏及生存取得链路**：先完善真实配方、掉落、召集和难度成长，再独立实现有证据的网易/基岩额外道具。网易版付费或未获授权内容仅参考公开玩法，不提取原资产。
