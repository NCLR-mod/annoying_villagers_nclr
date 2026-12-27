# 烦人的村民 NCLR 0.6.5 后续开发中

当前为基于 0.6.5 源码的本地后续候选版本，尚未发布新 HMOD。新增战斗轮转与 UUID 攻击冷却、选敌和延时技能可靠性修复、暗影 HIM 持续机枪弹幕，以及红色信号弹、可控村民/玩家 NPC 巡逻及低级 HIM 自然生成候选；详细来源、测试与开发清单见 [DEVELOPMENT.md](DEVELOPMENT.md)。请勿把旧 0.6.5 安装包当成本次新构建。

# 烦人的村民 NCLR 0.5.2 测试版

新增六种武器能力和 HIM 选敌优先级，操作和差异见 PHASE_052.md。

# 烦人的村民 NCLR 0.5.1 测试版

新增盾牌防御、低血量走位、阵营援护与战斗动作同步。详见 PHASE_051.md 和 TEST_RESULTS.log。

# 烦人的村民 NCLR 0.5.0 测试版

详见 PHASE_050.md。安装时只保留一份相同模组 ID 的包。使用测试世界检查下列行为。

1. 创造栏取出初、中、高级玩家刷怪蛋，分别在距离袭击者 8 格与 16 格的位置测试，确认初级仅反击、中级近距离主动攻击、高级远距离主动攻击。
2. 在高级玩家附近放置两名袭击者，让较远的一名攻击附近守卫，观察高级玩家的目标优先级。创造模式玩家应被忽略。
3. 开启生物掉落后分别击杀三个档次的 NPC，确认石剑、铁剑、钻石剑和对应装备掉落。关闭生物掉落再试，确认没有额外补发。
4. 记录空手面板数值，主手持传奇之剑，副手持模组盾，再换回空手。每次等待 20 游戏刻，比对攻击与防御是否分别增加 2 和 1 并恢复。双盾不叠加。
5. 蓝恶魔首次变身不应提前掉落。掉落按物品 ID 去重，同 ID 的其他战利品可能占用一份装备掉落。该项及护甲显示需实机核对。

# 烦人的村民 NCLR 0.4.4 测试版

为模组自定义 NPC 接入实际装备的护甲层：43 个模组装备和 20 个原版装备 ID。贴图和 UV 为通用人形兼容绘制，不代表原模组特殊立体模型或动画已还原。编译、单元测试和资源检查通过，仍未进行 NCLR 设备测试。详见 PHASE_044.md。

# 烦人的村民 NCLR 0.4.3 测试版

本版本优化蓝恶魔阶段追踪，并修正部分技能在距离不满足时消耗冷却。独立队列设置上限，区块卸载期间不会推进阶段。完整动画、完整三叉戟脱手与回收、其他技能仍未完成；本版需要 NCLR 真机测试。见 PHASE_043.md。

# 烦人的村民 NCLR 0.4.2 测试版

在 0.4.1 的基础上，增加三叉戟命中后的临时落点模型与飞回视觉；持有者始终保留手中的原物品，因此并非原版的完整投掷回收。已编译并通过安装包静态检查，尚未经过 NCLR 真机验证。详见 PHASE_042.md。

# 烦人的村民 NCLR 兼容移植预览 0.4.0

目标：NCLR 26.3 / Horizon API 0.2，SDK c666da0ce8ba97d5542e9d321d40f9df10455e29。
参考版本为用户提供的 AnnoyingVillagers-1.21.1-2.0.9.jar。用户已明确表示得到作者对模型和贴图使用的授权。

## 第四阶段（当前版本）
- 新增蓝恶魔救命阶段、100 + 600 tick 兼容过渡、胸甲装备与电场；计时标签保存。单持三叉戟/双持潜行投掷，双持普通使用保留先前电场。
- Alex/Jev 双向 UUID 绑定和有限跟随/反击协作；Jev 死亡掉落钩爪枪。钩爪枪原始静态模型及贴图、延迟射出、碰撞后限时牵引、NPC 副手安全恢复。
- 愤怒史蒂夫低血量触发一次 600 tick 觉醒；独立兼容持握姿态。原 Java 骨骼动画、三叉戟完整回收、完整剧情仍未实现。
- 0.4.0 通过官方固定 SDK 的真实 WASM 编译、HMOD 包检查及资源引用/哈希检查。尚未通过 NCLR iOS 运行验证。详见 PHASE_04.md、TEST_PLAN_04.md 和 BUILD_VERIFICATION.json。

## 第三阶段（保留）
- 参照同一模组的 26.1.2-3.0.3 分支，新增十五个 HIM / Null 实体，绑定源角色贴图、基础属性、原武器和装备；精英职业分别用末影战刃、末影镰刀、恶魔电压剑、黑曜石重锤和末影盾。Greg 配源破损钻石套。
- 130 个原始角色对白与离散战斗音效、47 个音效事件，源文件逐字节保留。实际事件钩子覆盖角色的生成、被击中、战斗、死亡及部分技能，语音全局限流、单角色冷却。并非 47 个源事件都已绑定；尚未实现的剧情技能不强行触发其音频。
- 史蒂夫死亡时在困难难度有 20% 概率进入愤怒史蒂夫阶段（以原版世界难度近似 AnnoyingLib 难度系统）；传奇之剑玩家右键觉醒 30 秒、冷却合计 150 秒，原黄剑模型、原增益与攻速修正。
- 蓝恶魔双三叉戟电场，持续 100 tick，每 10 tick 造成 4 点魔法伤害，1200 tick 冷却；角色可自动施放。未实现三叉戟完整投掷、落地电场与回收。
- 黑曜石剑/武器右键投射兼容，暗影 HIM 自动四发黑曜石弹幕；用原模型绑定原生抛射物，伤害/轨迹及动画是有限的适配。
- 末影战刃的真空斩（源贴图、10 点基础命中伤害、600 tick 冷却）；黑曜石重锤四圈冲击波（4、8、12、16 格，1200 tick 冷却），原 GroundStuck 状态暂用原生缓慢对应，粒子及碰撞是兼容实现。
- 传送者/Greg 有安全短距离瞬移（不生成原传送门），Null 能延迟召唤有源基础属性的原生凋灵骷髅（限制数量和存活时间）。
- 原 2.0.9 上传包和 3.0.3 分支均未找到角色 303 和 Notch 的对应注册与素材；不使用虚构占位资源。若取得实际附属模组 JAR 可继续。
- 未达到完整原版的 Java 骨骼动画、特殊武器连击、二阶段、完整格挡、全部技能及原始 AI；所用原生实体/抛射物模板和技能兼容实现并非逐帧复现。

## 第二阶段（保留）
- 用户提供的原始武器模型 JSON 和 PNG 直接接入，保持几何、UV、display 变换及 PNG 字节；转换命名空间及 26.3 item 定义。
- 40 件原始近战武器注册了从 Java 常量声明读取的耐久、基础伤害修正与攻击速度修正；可读的附魔值同步。Java 的特殊连招未完整复现，第三阶段新增的技能见上。
- 37 个原始护甲注册（含专用头盔修正模型），以 26.3 装备资产格式加载原始护甲层。盔甲特殊 Java 模型、动态属性与精确防御数值尚未移植。
- 14 个其他原始模型物品，含材料、道具、盾牌外观等。盾牌格挡逻辑、抛射及专有道具能力尚未移植。
- 12 种原模组 NPC 独立注册；兼容版旧实体仍保留。12 种基础血量、移动速度、追踪范围等原始常量已读取，并将所选模板支持的属性写进注册。
- NPC 以授权原始 PNG 贴图绑定通用 humanoid 蒙皮，并实现头部转向、步态、死亡倾倒、受伤着色与实际主副手物品显示。不是原 Java 角色骨骼及动画的精确转换。
- 45 个原始合成配方转换到新格式；兼容版旧配方保留。

## 安装与验证
使用 NCLR 将 HMOD 导入模组管理器，新建测试存档，开启创造模式。可使用：
```
/give @s annoying_villagers_nclr:blue_demon_trident
/give @s annoying_villagers_nclr:great_sword
/give @s annoying_villagers_nclr:ruby_chestplate
/summon annoying_villagers_nclr:red_villager_knight
/summon annoying_villagers_nclr:blue_demon
/summon annoying_villagers_nclr:shadow_herobrine
/summon annoying_villagers_nclr:null
/give @s annoying_villagers_nclr:legendary_sword
/give @s annoying_villagers_nclr:ender_glaive
/give @s annoying_villagers_nclr:obsidian_sledgehammer
```
若模型不显示、贴图错误、进世界卡死，提供 NCLR 的最新 engine / latest 日志。本预览已通过官方 WASM 构建和 HMOD 包检查，尚未实际在 iOS NCLR 客户端运行验证。首次测试请用新存档，不要直接覆盖重要存档。

## 复现构建
使用官方 cargo-horizon-mod，项目 Cargo.toml 固定 SDK build。代码用 Rust/WASM，不依赖 Java JAR 运行时。源码已经包含转换资源；要从用户 JAR 重新导入，执行：
```
python tools/import_authorized_assets.py /path/to/AnnoyingVillagers-1.21.1-2.0.9.jar
python tools/extract_base_stats.py /path/to/AnnoyingVillagers-1.21.1-2.0.9.jar
python tools/import_boss_assets.py /path/to/AnnoyingVillagers-1.21.1-2.0.9.jar /path/to/AnnoyingVillagers-26.1.2-3.0.3.jar
cargo horizon-mod build --wasm
cargo horizon-mod check target/horizon-mod/annoying_villagers_nclr.hmod
```
第二条通过 JDK 21 的 javap 读取常量声明，不执行原 Java 模组。报告中的源 PNG SHA256 可和用户原始 JAR 核对。

## 权利声明
本独立兼容实现以 GPL-3.0-only 提供代码，Horizon 示例模板 MIT 声明见 LICENSE.template。原始模型和贴图来自用户提供的原模组 JAR，用户已声明获得作者授权；权利归原作者及对应美术创作者所有，模型文件保留原始 credit 字段。第三阶段新增原始角色对白和离散战斗音效（不含音乐），原音频权利仍归对应权利人，公开再分发前请确认音频授权也在许可范围。不附带原 mod JAR、Java 字节码或原始音乐。非官方项目，不意味着可另行分发未获许可的素材。
