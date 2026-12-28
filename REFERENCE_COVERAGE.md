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

## 03:18 本轮源码与验证更新（非玩法完成度比例）
现在本地具备 42 个实体注册、177 个物品注册（暗影短柱投射物、心相试炼印记、灾厄令牌为独立适配 ID，与历史直接同名统计分开）。原版仍有多个重要实体和全部 9 个 3.0.7 方块没有对应同名注册；不能把 ID 数量或单元测试当作完整度。
- P0：固定 SDK 优化 WASM、正式 HMOD、ZIP/哈希和 SDK fits 已跑通；修复原基线两个非法模板。已交付 preview.2，preview.3–5 留存、preview.6 正进行官方打包。三阶段已按真实 3.0.7 修复，需设备验证。
- P1 已实装候选：高级 HIM 七个第二形态献祭机制、暗影三槽储备与格挡、蓝魔自然领取、Greg 临危/钓钩/回收、原版黑色信号火箭、有限 NPC 弓箭拾取与姿态。完整 Java 专属动作、真正的 Null 悬浮武器、死神三召唤龙、精英招式、普通 NPC 临时库存换装及箭种仍未完成。
- P1 下一轮优先：核查 3.0.7 Greg 的 summonAtNight 精确精英概率及组队阵型，与旧公开 1–3 高级+1–3 普通的差异；完善真实 Null 悬浮武器序列与死神辅助单位；继续 NPC 附魔箭/拾取与有限库存，利用 SDK `ItemStack::to_saved_nbt/from_saved_nbt` 和带 codec 的持久化 attachments，注意设备装备写入**不参与事务**，不能通过虚假复制制造或丢失旧武器。
- P2：B站 1.2.97 作者公开介绍的灾厄令牌用原版村庄袭击流程独立适配，并保留红信号弹；心相试炼只是公开玩法标题启发的独立三波挑战。进一步研究村侦装备变体、俘虏交易、阵营身份及 NPC 探索，不下载受限制网易资产，不声称已观看播放器无法播放的视频。

### 03:44 增补
Java 3.0.7 `NullSkeletonEntity` 的同名独立实体及二形态两槽已实现；原版 5 HP 阈值采用实际伤后近似。玩家版 NullWeapon 是副手蓄力召唤器而不是自己五件装备的出入库，已确认阈值及冷却，尚待实现。实机和玩家版召唤仍为覆盖差距。
- 03:48：玩家原版 NullWeaponItem 的副手蓄力阈值和 30/60 秒释放恢复、1561耐久、独立实体所有权候选完成；以副手右键代替 Java 特技键、无跨平台 PvP 自动攻击。玩家骷髅召唤/专用箭及 Reaper 三个龙实体仍未完成。
- 03:57：死神原版三龙角色（同一 `herobrine_dragon`）、150血、召唤阶段和死亡冷却、骑乘、雷束/陨石和治疗独立水晶候选完成。碰撞/模型/陨石无地形破坏是明确 NCLR 适配，玩家镰刀龙、原版完整龙模型和 beam 专有实体仍待后续。
- 04:03：对齐 Greg 3.0.7 实际夜袭分支概率、精英不重复阵型、队员全灭的提前撤离、源属性/伤害/80%鱼钩机制及基础支援站位；夜晚低暗影10–19原版数量受移动端本地12总量限制。专属六传送门支援、弹道反制、低影克隆长期五槽、远程搜索和演出仍未完成。
- 04:09：原版附魔箭真实物品、配方、native arrow 弹药 tag/NBT 身份及源类普通箭免疫候选实现；NPC 两种真实弹药与持久袋。固定SDK无自定义 Arrow 体，以真实原生箭适配，仍待实机核验拾取、弩、普通箭免疫和渲染。
- 04:13：指定 NPC 即使副手盾/珍珠也可从真实持久备用弓换主手，并保留原主手组件、耐久、读档及死亡归属；移动端不删除副手物品，箭矢发射扣真实弓耐久。暂未完整通用 NPC 背包与所有物品换装。
- 04:22：六个真实临时黑曜石 block 声明和原生25tick自动消失、短中长碰撞盒、真实投射物空气格放置和限频重叠伤害候选。液体恢复与动态方向/动画、附魔床原版重生效果仍待完善。
- 04:28：原版附魔床候选从错误的手持免费绑点改为真实单锚点两格四朝向方块、物品放置、2级经验门槛/扣1级、无限隐藏实际效果和原生强制重生点、破坏真实掉落。源效果标记已核实，未添加无证据的复活效果，旧存档一次保护兼容保留。
- 04:38：蓝魔 source 300HP、70+600变身和200最终死亡、初始BBQ+二形态四鸡、实际鸡角色与死亡装备分配候选完成；真实electrify内容效果已接入。仍缺真实落地三叉戟20槽/再投/庆典、玩家双戟风暴能源和精确鸡回收模式及原版动作。
- 04:56：preview.18 原生三叉戟（真实飞行和落地、非拾取副本、双持技能、真实雷暴充能、甜洋葱取放）候选已通过80测试，仍需移动端实测，后续重点为蓝魔胸甲伤害充能与吸戟疗伤、原版三叉戟源动画、NPC长时战斗套路。
- 04:59：蓝魔胸甲按原版受伤充能、100激活600tick、20%/40%触电和真实属主落地戟疗伤，保留原生非拾取防复制，不打开 noPhysics；30防御/2韧性/775耐久/9附魔值已配置。实机未验收，吸收动画为兼容粒子轨迹。
- 05:12：从源 RigAnimationSpecs 补蓝魔正常6套、投戟7套、两套三叉戟终结和雷束、传奇剑5套普攻/3套特技/2套终结；源攻击窗口和无敌时段、实际武器投射物/7.5格雷束已做兼容，动作资产仍为本地独立近似。找到 EnchantBedDeathEvent 后补有攻击者致死时附魔床一次性真正复活/传送，非之前空中绑定近似。
- 05:17：原版 TotemUsingEvent 的三位主角50生命、15%伤害上限、20HP真图腾与消费后满血/武器强化已经实装，Steve 10/20tick两件压缩钻石护甲、Alex双雷霆刃、Chris双钻剑。下一步：HIM死后真实被附身NPC/Herobrine效果和战利品归属，后续探索源俘虏/服从及 Warden。
- 05:25：新增真实 infected_player_npc/infected_chris 两种源遗体、Herobrine 状态、确认的6类HIM死亡路线和遗体延迟奖励分配、护甲实际转移防复制。原版专有床岩武器、附魔珍珠及全量附魔池尚待实现，现明确兼容替代。后续优先附魔珍珠/床岩武器、盔甲新机制与 Warden、NPC交互及库存。
- 05:29：附魔末影珍珠与基岩武器真实物品和射击实体候选，分别按100耐久/20冷却/零传送伤害与3000耐久/命中实际护甲额外磨损实现；外观以原版材质替代未获本地源资产，HIM死亡奖励现在自动命中正确物品ID。
- 05:36：源5精英终末倒地、20HP/每击1、3守卫/关联Greg保护、1200tick真实AV Warden及按四套原始连段时间窗10次吞食与101tick钻地撤离；实际签名装备延迟奖励，恶魔电压剑碎片、剑刃、剑柄与原配方已补。Warden未绑定完整战斗、原版骨骼资产及钻石爪/精英曜石库存物品待后续。
- 05:43：原版村民头套穿戴伪装与攻击模式（空主手潜行点击方块、200tick 冷却）、侦察兵及队长20生命、铁/钻剑、50%弓装备、盾牌/珍珠概率、五类原生坐骑与30%一次初始骑乘、村侦8/队长0经验和队长11%死亡发射黑信号弹400tick后增援。阵营判定动态更新、乘骑由实际坐骑寻路、不修改其他模组或原版全局队伍。原始源随机坐骑速度最高8级，为移动端限制至3级；实际 iOS 骑乘/头套模型与掉落仍需验证。
- 05:51：原版 HerobrineEnderEyeItem.java 主手20次站桩弹幕（2.5速、10耐久/60秒冷却）、副手三短柱10tick后射向视线（2速、5耐久/10秒冷却）已补；原本主手5发/tick受移动端全局4发预算改为2发/tick。DestructionEyeItem.java、GolemArms.java、DestructionEyeGuardEvent.java 与 SpecialAnimationSpecs.java 的真实属主机关臂、主手长按防御、三连击/奔跑/空中攻击窗口候选完成。真实 native shield block 处理穿透箭和绕过盾标签、1点防御损耗；单个明确点击目标、实际伤害12、兼容三臂几何而非原版骨骼和全部碰撞盒。尚未补无目标空挥客户端攻击事件。
- 05:57：核对 InventoryViewerItem.java 与 InventoryViewerMenu.java 实际六装备+27背包布局，原版8格距离限制。新增真正 SDK blockless 33格同步容器；14类普通NPC使用原生 ItemPlace::Equipment 事务（实际装备）和 AttachedItems 事务（27格保存），不是假UI快照；同一NPC只允许一个查看器，跨维度/死亡/离开8格关闭。旧普通箭和附魔箭以同一SDK attachment事务迁移至实际背包且迁移标记阻止重复；备用弓由原归属日志原子移入/移出背包，实际取走后不能凭空再生成。源 Boss 的阶段转移装备仍独立，不开放风险较高的Boss背包。完整UI实体预览、实机触屏和并发断线验收待做。
- 06:03：原版 DNAxHookedSwordItem、HookSwordVanillaAbilityUtil、ObedienceMobEffect 与 RigAnimationSpecs：普通命中及15秒冷却右键5格攻击可施加真实服从效果，单持100tick/双持200tick，仅允许源 Zombie、Skeleton、Creeper、Spider、Piglin、Illager、Vex 等种类；持久UUID属主、最近怪物/主人攻击优先、禁止攻击主人和同主人受控怪，不修改原版或其他模组的全局队伍。黑火剑按真实 BlackFireEntity 两模式：普通40tick投射、0.55速度/6伤/5tick，跟剑40tick/2伤/10tick，以潜行右键独立移动端控制。真实角色实体、间接魔法伤害、4秒燃烧和0.65击退，墙体拦截、安全加载和限额适配。设备效果/粒子待验证。
- 06:14：从原版 AnnoyingVillagersModItems.java 与45个源类核对装备ID，补齐45种实际缺失武器/材料（37件攻击武器、杰西卡暗盾、7种原版普通或专属无主动功能物品），31份源配方。钻石匕首与军刀原版使用完全相同的钻石+木棍配方，为避免一件永远合不出，军刀额外加一块燧石，其他确认配方原样映射。所有适配武器有真正的耐久、攻击力/速度、附魔值及修复材料；视觉为独立手绘像素，不是原版模型。源钻石爪互动移除全部实际效果、钻石冲击剑5格攻击/50tick击倒/0.35推力、钻石引力剑7格武器吸引与真实物品弧线、三材质勾剑45秒冷却50%实物缴械已接入。源 disarm 黑名单与目标类型已核对，移动端不从其他真实玩家的背包自动缴械，源物品抛射专属附魔/绑定行为待后续。RigStun 普通关键目标真实NoAI短时击倒、三次受击连锁/第四次倒地、30%确认暴击触发，保存临时标签并在重载清理；SDK暴击事件只有目标类型，因此按攻击者与后续实际伤害关联，且特殊 Boss/主角阶段不被强行冻结。
- 06:19：原版 EnderAegisItem 与 VanillaWeaponCombatEvent 真实格挡损伤累计100自动激活60秒，第二形态再次真实格挡发五个冲击物（1.2速度、15基伤、5击退、5穿透）。新增单独 EnderAegisProjectileItem 100耐久、长按松手发2速/18基伤/7击退。固定SDK以真实snowball+命中归属/速度倍乘/六目标上限适配源AbstractArrow，避免拾取复制；100tick生命周期、源每20tick3.5格近地震荡、真实半径伤害与击退。原版地面裂纹是客户端特效而非永久摧毁地形，当前兼容粒子环，不放危险假裂纹方块。实体同名物品已经补齐，真实客户端矢量和穿盾差异待实测。
- 06:26：EnderSlayerScytheItem 与 HerobrineDragonEntity 源玩家召唤龙（5分钟持续、2分钟恢复、10秒共享命令冷却、真实150HP）候选已接入；主手潜行点击召唤/召回，骑乘使用可用原生 PlayerInput 旗标、单机无该回调时视角导向飞行，低头右键安全降落；普通右键陨石、实际攻击事件雷息100tick。玩家持久UUID+实际镰刀身份，换槽/离线/跨维度/实体死亡/超时触发回收，无新龙重复、与死神三龙独立属主。源从地下上升120tick改为安全已加载空间120tick上升。完整原版龙骑乘输入、升降模型、龙原生飞行网路同步仍需 iOS 设备验证。
- 06:36：原版 GroundStuckMobEffect 与 GroundStuckEvent：真实减速属性、160tick地面锚定、锤击目标/四环波0–5强度、锚定中双倍实际伤害、0.35/(amplifier+1)概率锤击击飞（最低0.03）、60tick实体碰撞伤害、普通末影珍珠/附魔珍珠脱困。NCLR不把角色实际埋入实方块，脚底安全锚定并以受击姿态/粒子表现。
- 源 ObsidianSledgehammerItem 的普通右击5格攻击后地陷、15秒冷却，原特殊技能改潜行右击16格四环、60秒冷却及1耐久。EnderGlaiveItem/VacuumSliceEntity 真实36tick、1.6速度、24°斜下、8.5格宽长的实际形状、一实体一次命中、锋利/燃烧/击退、接地9格横切0.75伤害以及50%真实末影火空格放置；不破坏已有建筑，是明确移动端安全差异。
- 源 EndFireBlock 同名真实块，40–59tick原生计划更新、0–15年龄、雨天清除概率及年龄后1/6熄灭、8秒原生点燃、实际接触火伤。用独立紫焰交叉贴图、安全实心支撑及非碰撞空格实现。3.0.7 最后一个同名缺失块 fracture_block 用途是客户端动态裂纹演出；不部署会替换地形的假原态块，保留已有无破坏地裂粒子表现，待专属客户端渲染实现。
- 06:43：公开基岩版介绍确认铜合金（铜+金）、精炼装备、村侦装备变化、绿村骑弓兵可俘虏交易、战斧铁傀儡。独立候选新增10实物/10份配方（铜合金锭、两剑、四铜甲、三精铁）、4真实实体、实体装备渲染/自然巡逻与有界红信号小队。捕获和交易细节为独立移动端设计，未获取网易专有源代码及资源；短视频平台实际视频播放受限，因此不声称完整观看或精确复刻。
- 06:47：原版 DarknessSwordItem 明确标记 future_update，无主动技能，因此不将黑洞错误装到这把剑上。RigAnimationSpecs 的 NULL_ATTACK5 与 BlackHoleEntity 真正对应60tick/30tick释放、140tick、6格吸力、2点真实伤害及实际物品运动。ElectricPhaseEntity/ThunderDiamondBladeItem 为跟剑20tick、7tick间隔、源代码只施加Electrify（旧damageAmount字段没有调用）；ElectricAreaEntity 为区域12tick等级2，每10tick，不是固定4点直接伤害。按源码更正并保留移动端性能/不毁地形差异。
- 06:54：TransporterFragmentItem / PortalEntity / HerobrinePortalUtil / HerobrineUtil：源300耐久、存储实际物品坐标、40tick沉降、10耐久保存点传送、1耐久副手造门、6门、200tick持续、30tick原生传送防循环。真实同名实体以实际UUID互相连接，旋转和速度转换、已有物体实际迁移，守护已加载目的地及碰撞。源队伍规则为玩家门拒Herobrine及Monster、HIM门仅允许非支援HIM及投射物；实际适配不强制传送其他玩家、Boss、危险临时体。Greg及传送分身新增支援接近/撤退和箭反制的实际门对，不恢复旧通用瞬移假技能。
- 07:00：DemoniacVoltageReaverItem、SnakeBladeEntity、SwordsmanHerobrineEntity 与 RigAnimationSpecs 的真实觉醒30秒/恢复60秒、1耐久/成功应用、源10–15魔法基伤、锋利、5tick伸缩、3tick命中后间隔及5普通/5环卫/24门户链已对照实现；剑士二阶段实际使用蛇刃，真实门户出入端与目标均通过UUID/同级/加载安全验证，不再借用箭矢技能。源门户群组原生顺序、蛇刃3D骨骼、客户端按键仍为明确移植差异。
- 07:09：确核 Java 3.0.7 Direct registers（含registerSpawnEgg）共208件物品，本地全匹配；此前180为不按刷怪蛋注册辅助器统计的窄口径。ArmoredHerobrineEntity 死亡→InfectedTheMostMoistBurrit0Entity 的真实遗体与 HerobrineUtil 的14件原版延迟奖励已补；Captive真实隐藏效果为第6个原版同名效果。DiamondBoltItem extends ThrowableSpearItem，原版1561耐久、10tick蓄力、2.5速/8伤及忠诚/引雷，与固定SDK真三叉戟投射物/拾取的等价机制适配，不将箭材料或可复制的虚拟投枪当作完成。
- 实机路线额外核对：签名分发清单中c666da0对应旧引擎专用Linux服务器包已经404，仅SDK数据仍可下载；12月25日官方0342a42服务器可下载但HMOD fits明确报告8项API变化（UseAnimation、Screen/ScreenSlot、profiling::Guard），不能用它冒充相同SDK实机。尝试本地离线引擎check缺失ab_glyph等依赖；因此固定包目前仍是编译/打包/协议校验，而非成功启动的iOS游戏。
- 07:14：EarthAxeItem、RisingWallBlockEntity、FloatingLookBlockEntity、BlockProjectileEntity 和 ShadowObsidianSwordItem 的公开源码对照：实际5×4泥沙墙错位升起、可攻击漂浮块、1.85速低伤投掷，以及暗影曜石剑正常三次地面柱防御与潜行12tick中柱飞弹。真实原版3个同名实体已注册/运行；安全移动端不抽走源方块，浮体/飞弹不凭空再放原块，墙只在已加载已获建造权限的空气格真正放置。
- 07:21：LegendarySwordItem/RigAnimationSpecs/ShockWaveBlockEntity 原版两种技能、真实物品觉醒与六圈实体震荡已对照完成。68种LegacyTier武器逐项核验；已具备实际attack属性的105件本地武器去除旧额外补偿，已声明实际armor属性的8件防具去重。自动覆盖审计现为源208/208物品、6/6药水效果、8/9方块、54/66实体同名。剩余实体中多为真实原生投射机制/兼容表现（列于最终审计），不以重复注册假实体刷完成度。原版客户端裂纹仍只模拟安全视觉。
- 07:25：原版14个 LegacyArmorMaterial 类、37件直接原版护甲的数值与修理/附魔逐项核对；另保留本地经典金头盔材料扩展。原蓝魔胸甲30护甲、HIM头16胸24、所有真实组件由固定SDK直接注册。5个HelmetFix为NPC视觉物品并在玩家获取时真正转换，源附魔/修复与装备排斥规则已接入；排斥装备安全回玩家背包而非源直接地面丢弃，满包不损失。去掉旧假全套Buff/盾防值/头盔反伤/蓝魔常驻速度，保留源专项功能。
