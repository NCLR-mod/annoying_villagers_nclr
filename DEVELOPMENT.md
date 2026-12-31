# 烦人的村民 NCLR 持续移植记录

> 兼容性修复：从 preview.46 起，仅使用 [NCLR V2.2.1 私有 API 与真实标准库](NCLR_COMPATIBILITY.md)。下面的 c666da0 构建条目为历史记录，不能作为实际 NCLR 加载的证明。

## 目标与边界
- 仓库：`NCLR-mod/annoying_villagers_nclr`（初始提交作者 youdaow，基线 `6707b6798cf9a13fcf2ed6c086e0d8c1cbbcae0b`，0.6.5）。不得混用另一个 `annoyingvillagers` 仓库。
- 保持模组 ID、已有物品/实体 ID 与用户提供的已授权资源，继续实现玩法；仅参考公开且合法可取得的源代码、视频玩法与文档。新的第三方模型、贴图、音效需单独核实许可，不从网易客户端提取受限制内容。
- 使用项目原有精确 SDK `c666da0ce8ba97d5542e9d321d40f9df10455e29` 与 Rust `1.99.1`；不手写假 API 或伪造 HMOD 哈希。需持续完成编译、静态检查和真实 NCLR 实机验证（目前云电脑无 iOS NCLR）。

## 已完成的本地候选改动（未发布）
- `combat_schedule.rs`：全局战斗预算按玩家区域轮转；同一原始实体窗口停留足够轮次，避免双层调度相位共振；NPC 独立 UUID 攻击冷却与 Steve 每第三次攻击的连击，保留 8/96/16 级扫描边界。
- `lib.rs` / `tactics.rs`：共享选敌规则、重新验证原生 AI 当前目标、和平保护创/旁观玩家（创/旁观不会成为选敌目标）、队友过滤、不对 NoAI 或乘骑中的生物执行普通战斗；修复 `vessel_target_goal` 中真实玩家错误被选为高优先级目标。注意阵营设定本身保留，仍需实机验证。
- `skills.rs`：延迟黑曜石弹幕、Null 召唤、冲击波和其随从追踪绑定实体 UUID，限制跨维度/死亡/换 ID 后的误触发；死神 HIM 技能在正确近距离才消耗冷却。后续根据原作者 `ShadowHerobrineEntity` 的实际代码，将完整版暗影 HIM 的黑曜石机枪从四发散射提升为 20 个连续 tick 的站桩连发，之后 200–299 tick 冷却。原版每 tick 5 发；NCLR 移动端兼容实现每 tick 最多两发、全局四发预算（多 Boss 争抢预算时略延长），保留低级分身短弹幕。速度适配原版 2.5，目标/宿主失效时停止，尚非原版完全等同。
- `reinforcements.rs`：新增独立生存玩法“村民红色信号弹”，烟花火箭 + 红色染料 + 绿宝石合成。右键在安全开阔地最多召集 3 名绿村骑，60 秒冷却，附近绿村骑数量封顶 6；遵守和平难度、未加载区块、液体和落点碰撞限制。保留原有 Guard 阵营，不宣称是友方召唤物。
- `encounters.rs`：检查固定版 Horizon 引擎源表后确认村民模板继承 Misc 类别，而自然生成跳过 Misc。因此不依赖无效的村侦 biome modifier，改为主世界生存/冒险中的可控事件：每 90 秒一次全局最多两名巡逻/旅行 NPC，遵守 spawn_mobs / spawn_monsters、难度、全局及附近实体上限、加载区块、地面与天空条件、距所有玩家至少 12 格。不更改现有实体模板或存档 ID。后来查证原作者独立三阶段世界进度，移除本轮新增的无条件 HIM biome modifier；不改动用户原有 raider/player_npcs 数据。后续新遭遇按进度选择，避免入下界前出现 HIM。实际刷怪仍需实机验证。
- `progression.rs`：按原作者公开机制，模组初始 Easy，生存/冒险玩家首次进入下界后 Medium，进入末地后 Hard，不修改玩家选定的原版难度，不倒退。使用 SDK 当前存档专属文件并镜像到 `PlayerPersisted`，不覆盖其他装备数据；文件不可用时以玩家镜像恢复，未知/损坏记录保留。旧有 Steve 死亡变身判定改用模组 Hard 阶段，仍保持原来的 20% 概率。
- `encounters.rs` 进度化：初期可遇 Steve/Alex/Chris 和低级旅行者，进入下界后村侦/普通分身与中级旅行者，Hard 后可遭遇 Greg、村骑、普通分身与高级旅行者，Hard 的雷暴夜晚稀有蓝魔。和平、关闭刷怪规则和位置/实体上限仍有效。
- `invasion.rs`：依据原作者 50% 夜间 Greg 召集选时、600 tick 预警和 5–15 分钟撤离机制，实现 Hard 阶段存活 Greg 的一次入侵，随机 1–3 高级 + 1–3 普通分身（至少预留两名位置，附近生物上限 8 约束总量），只在安全已加载地面生成。预警/成员到期标签保存，杀死 Greg 可阻止待发事件，过期成员在再次进入检测范围后撤离；尚未实现原版临死召唤/传送撤离演出、队伍全局战斗状态 UI 或完整跨维度召回。长期多 Boss 负载需实机测试。
- `.gitignore`：忽略精确 SDK 本地恢复缓存。

## 验证记录
- SDK 官方发布页的 `api-source.tar.xz` SHA256 通过核对：`725a849b938782003ed4aa41f798774c0f17f75ed858acec49ef8ebf14115b04`。Rust 安装并核验 `1.99.1 (58cf8f9c3 2026-10-13)`。
- 首轮全量单测：32/33，旧有 `tactics::vessel_target_goal` 失败（实际人体被列入高优先级，不符项目测试）；修复后 34/34。加入红色信号弹：36/36；新增可控巡逻事件：38/38；暗影 HIM 弹幕完善：39/39；三阶段进度：43/43；Greg 入侵及召回期限：45/45 单测通过（`cargo +1.99.1 test --locked --lib`）。测试验证算法和 SDK API 编译，非游戏运行验证。
- 原始资源静态 JSON 检查：666 个 JSON 文件可解析。更新后 `python tools/check_resources.py` 验证 669 个 JSON 以及本地物品注册、创造栏、配方、实体及模型引用，无缺失（原版资源路径不在此脚本检查范围）。
- WASM 目标 `cargo +1.99.1 check --locked --target wasm32-unknown-unknown --features horizon-mod-api/wasm-guest` 最新全量源码已通过；固定源码构建官方 cargo-horizon-mod CLI/HMOD 打包仍在进行；在官方打包成功前不更新旧 `horizon-mod.toml` 中 0.6.5 的 WASM SHA512 或宣称新 HMOD 已生成。

## 参考与许可证（2026-12-28）
- [作者在 CurseForge 发布的进度与入侵说明](https://www.curseforge.com/minecraft/mc-mods/annoying-villagers)：新世界初级，访问下界与末地推进中/高级阶段，Greg 夜间入侵，高级阶段雷暴夜晚蓝魔。原作者的 `HerobrineGregEntity`、`HerobrineWorldEvents`、`HerobrineInvasion` 与 `HerobrineVesselsConfig` 对应源码确认计划时间与 600 tick 警告、5–15 分钟召回默认值。原作者 mod 文件 [2.0.9](https://www.curseforge.com/minecraft/mc-mods/annoying-villagers/files/10240656) 说明项目拆分出 Herobrine Vessels。主页旧 Source 链接目前重定向 AnnoyingLib。
- [AnnoyingLib](https://github.com/PlaIsMe/AnnoyingLib)、[HerobrineVessels](https://github.com/PlaIsMe/HerobrineVessels)、[SmartNpc](https://github.com/PlaIsMe/SmartNpc)、[EpicFight_AnnoyingVillagers](https://github.com/PlaIsMe/EpicFight_AnnoyingVillagers)：作者公开仓库及 GPL 声明；已阅读具体 Java 目标类/实体注册的相关内容，包括 AVNpc、ObsidianMachineGunGoal、ShadowHerobrineShootDarkObGoal、ShadowHerobrineSummonDarkObGoal、HerobrineVesselsModEntities。进一步核查 [ShadowHerobrineEntity（1.20.1）](https://github.com/PlaIsMe/HerobrineVessels/blob/1.20.1/src/main/java/com/pla/herobrine_vessels/entity/ShadowHerobrineEntity.java) 的 20 tick 连发、200–299 tick 冷却、三块悬浮黑曜石上/左/右形成的技能储备、40 tick 格挡冷却、200–599 tick 再召集。下一轮应优先研究三黑曜石悬浮与格挡/射击的消耗、UUID 恢复及边界清理，使用现有授权资源，不直接复制源 Java 类。NOTICE 明确部分素材另有第三方许可，不能据 GPL 自动认定所有素材可再使用。
- [基岩版重置版 1.2.97 公开视频介绍](https://www.bilibili.com/video/BV1xm421G7yZ/)：描述红色信号弹召唤绿村骑、不同侦察装备、弓兵、灾厄令牌等。红色信号弹为独立适配的玩法，并非复刻原资产或网易代码。B 站播放页面云浏览器 412 自动验证失败，不宣称观看了完整视频。
- [网易版生存视频页面](https://www.douyin.com/video/7714691563251001003)、[网易版更好的武器包介绍](https://www.bilibili.com/video/BV1CF4m1T7X8/) 和 [心相试炼/战神之刃视频介绍](https://www.douyin.com/video/7401122872334372147)：仅索引/文字简介已查，具体数值、动画、掉落与玩法细节待进一步可访问证据。抖音真实页面标题已验证，但播放器显示 Unable to play media / 00:00，未实际看完视频。
- [官方固定 SDK](https://github.com/horizon-rust/horizon/releases/tag/sdk-c666da0ce8ba97d5542e9d321d40f9df10455e29)，[SDK 项目文档](https://github.com/horizon-rust/horizon/blob/main/docs/modding/src/reference/sdk/03-in-a-project.md)。`BiomeModifiersRegistrar` 的精确 SDK 注释证实 `data/<ns>/neoforge/biome_modifier/` 可增加自然生成数据；仍须引擎设备验证。

## 高完成度后续对照矩阵（按优先级，均未承诺已实现）
| 项目 | 当前 | 后续验收 |
| --- | --- | --- |
| 稳定基础、资源引用、HMOD | Rust 单测通过，当前 WASM/HMOD 未验证 | 固定 SDK 编译/打包及检查成功，保存 SHA512，可安装客户端 |
| 五阵营、生存世界生态 | 已有玩家 NPC 和袭击者数据；新增按三阶段选择的巡逻事件、低级分身和 Greg 入侵 | 在新生存存档观察自然刷怪、队伍协同、难度适配、控制实体数量 |
| 红信号弹与村骑队伍 | 新增基础召集玩法（编译检查通过，待实机） | 配方、创造栏、冷却、数量、未失败吞道具、区块与难度行为实测；继续研究弓兵、分工与俘虏/交易 |
| 玩家 NPC 的真实生存行为 | 当前低/中/高级战斗 AI 已有；无完整探索或打猎/采集生态证明 | 依据原作者代码确认拾取、食物、装备升级、盾牌、弓箭行为，逐步实现安全的有限目标，不破坏玩家世界 |
| HIM 和 Null 的完整阶段 | 现有 15 个 Boss/分身、部分技能 | 已加入暗影机枪、Greg 入侵基础，继续逐角色从公开源码提取技能触发、冷却、动画时序以及阶段条件，优先影黑曜石弹幕/召唤、Null 独特武器、传送者、Greg、精英分身 |
| 蓝恶魔、史蒂夫、Alex/Jev | 阶段、三叉戟、电场、钩枪已有兼容实现 | 完整投掷回收、觉醒/阶段、连击/格挡、协同、退出/重进恢复、错误状态复位 |
| 网易/基岩额外内容 | 已查证部分玩法介绍；新增红信号弹 | 再核实灾厄令牌、心相试炼、更多武器/队伍及独立原创实现，避免未授权的资产或源码 |
| 战斗反馈、特效、角色模型 | 使用已有 3D/平面贴图和姿态适配，非精确骨骼动画 | 与原演示中的技能时序和可读反馈对照，使用现有许可素材与 SDK 的真实渲染 API；实机 FPS、无卡顿 |
| 持久与多人 | 部分装备/阶段已有标签与持久数据 | 保存/重读、死亡、区块卸载、UUID 重用、多人并行、创造/旁观保护 |

后续每轮先检查 `git status` 和现有改动，运行可行测试；按矩阵选择一个高价值缺口真正实现，不仅做研究。当前用户明确只允许 Dot 专属额度，不独立启动 Codex/Work，不擅自合并或发布主分支。

## 下一轮具体验证过的技术路线
1. 原作者 [`ShadowPillarFormation`](https://github.com/PlaIsMe/HerobrineVessels/blob/a16677033388e290badf18bb82b795404ec67f28/src/main/java/com/pla/herobrine_vessels/util/ShadowPillarFormation.java) 定义相对眼睛顶上 2 格、左右各 2 格的三块悬浮黑曜石位置，随视角旋转。源 [`ShadowHerobrineEntity`](https://github.com/PlaIsMe/HerobrineVessels/blob/a16677033388e290badf18bb82b795404ec67f28/src/main/java/com/pla/herobrine_vessels/entity/ShadowHerobrineEntity.java) 的储备块会为分身格挡后消耗、主动射出；格挡冷却 40 tick，储备重新召回冷却 200–599 tick。项目已有 `shadow_obsidian_pillar` 授权模型资源；`story.rs` 已实现带标识的 item_display 临时实体，SDK 也支持 `host.summon`/`display.set_item`/`teleport_to`。可在下一版采用独立的 UUID 绑定有限三槽显示/技能状态，加载与销毁处理必须先通过测试，避免保存显示物残留。不能把视觉显示直接当成完整原版方块实体物理。
2. 原作者 [`AVNpc`](https://github.com/PlaIsMe/AnnoyingLib/blob/b4f3e4481bbd66daf969aabcf3d3aeddf5ffd685/src/main/java/com/pla/annoyinglib/clazz/AVNpc.java) 有动态脱困、格挡、召回武器、吃食物、钓竿、弓箭、跳跃、拾取等 AI。其 [`AVNpcRangedBowAttackGoal`](https://github.com/PlaIsMe/AnnoyingLib/blob/b4f3e4481bbd66daf969aabcf3d3aeddf5ffd685/src/main/java/com/pla/annoyinglib/entity/goal/AVNpcRangedBowAttackGoal.java) 在 6 格以内切回近战，拉弓至少 20 tick，目标持续可见才攻击，并备份/恢复主副手。应优先实现真正的有界拉弓与武器安全恢复、拾取与装备分级，而不是拿剑无动画发箭；不得杜撰 `Mob` API、不得重复掉落或覆盖玩家修改过的装备。世界破坏类 AI 若实现，需遵守 `mob_griefing` 并有保守的边界，而不是无控制破坏建筑。
3. 原 Modrinth/CurseForge 说明提及真实暴击概率眩晕与普通攻击 3 次后的可攻击恢复窗口。固定 SDK `CriticalHitEvent` 仅有目标类型和暴击布尔值，无目标/玩家 ID；`HurtSource` 无暴击字段。不能用相同种类字符串在多人服务器随意关联暴击。先研究可验证的战斗事件关联或上下文，再实现精确暴击；独立的普通命中恢复可用实际损血后的 `LivingDamagePostEvent`、实体 UUID、有界冷却与渲染姿势实现，但须明确兼容差异。
4. [`HerobrineGregEntity`](https://github.com/PlaIsMe/HerobrineVessels/blob/a16677033388e290badf18bb82b795404ec67f28/src/main/java/com/pla/herobrine_vessels/entity/HerobrineGregEntity.java) 原始夜间召集计划和防御性逃生是不同状态：生命低于约 2 时取消排队入侵，进入 20 tick 召集演出，另外有 61 tick 逃生。昼/夜帮助分身与正常入侵分别处理，需增加 UUID 持久状态、锁定位置恢复、有限召回成员集合和真正事件计时界面，不能仅新增无尽召唤。
5. 当前 B站和抖音的播放器分别遇到 412 风控、无法播放媒体；来源标题/文字说明证实红信号弹和试炼概念，但试炼细节未核实。后续继续寻找作者可访问的公开文字/视频档，再独立实现灾厄令牌、绿村骑弓兵、试炼/战神之刃；不迁移网易付费或未经授权的资产。

## 本地构建环境复用（仅云电脑工作区）
- 与 SDK 构建一致的 Rust 1.99.1 已安装（含 wasm32 与 rust-src），`cargo-horizon-mod` 已从 `c666da0` 官方源实际编译安装。工具与官方签名 SDK 缓存位于工作区的 `rust-toolchain/`，不是本模组的 Git 文件。
- 原始工具 TLS 在云电脑返回 UnknownIssuer；没有关闭证书验证，也没有更换签名信任根。通过系统可信 TLS 下载官方签名发行目录，使用同版 `horizon_release_sign::dist_store::refresh` 核验签名与角色链，再通过官方支持的 `HORIZON_SDK_BASE` 本地镜像读取已核验的 SDK 文件。镜像的 api-source、sdk.json、surface.json SHA256 均匹配官方清单；原工具负责签名及固定 SDK 验证。
- 从工作区根设置 `CARGO_HOME=<根>/rust-toolchain/cargo`、`RUSTUP_HOME=<根>/rust-toolchain/rustup`、PATH 追加 `<根>/rust-toolchain/cargo/bin`、`HORIZON_HOME=<根>/rust-toolchain/horizon-home`，`HORIZON_SDK_BASE=<根>/rust-toolchain/sdk-mirror`。普通验证 `cargo +1.99.1 test --locked --lib` 及 `cargo +1.99.1 check --locked --target wasm32-unknown-unknown --features horizon-mod-api/wasm-guest`；正式打包使用 `cargo +1.99.1 horizon-mod build --wasm`，不能手工拼装假 WASM。
- `av-builds/0.7.0-preview.1/` 为从本地源码提交 `207a5d6` 创建、单独调整版本号的正式构建 staging。当前构建日志 `av-builds/0.7.0-preview.1-build.log`。源码保存在本地 `dot/annoying-villagers-development` 分支，未上传远端。首次签名 SDK 通过后不要重复编译工具或下载全量引擎仓库。

## 下一版实际源码对齐（待重新构建）
已找到原版 1.21.1/2.0.9 与 26.1.2/3.0.7 历史源码分支及直接注册 ID 差距（见 `REFERENCE_COVERAGE.md`）。3.0.7 的 `ProgressionEvent`/`ProgressionUtil` 实际按跨维度或历史前往下界/末地成就提高到 Medium，击败末影龙或龙战已完成、历史击败龙成就才提高到 Hard。当前后续开发分支已改为代码证据优先；0.7.0-preview.1 的独立 staging 仍是早期公开描述的“进入末地 Hard”实现。已保存的旧阶段不回退，避免预览存档损坏。下一次重新打包采用最新源码并验证所有历史/多人流程。

## 蓝魔稀有遭遇持久化（后续源码）
- 根据 [原版 BluedemonData.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/spawnhandler/BluedemonData.java) 的 UUID claim 与 12000 tick 冷却，新增自然生成专属世界领取记录。每个存档最多一个受跟踪的自然蓝魔，使用 SDK 持久化 mob；只在记录写入成功后保留新实体，空闲/死亡后的 10 分钟冷却使用存档游戏时间。首次死亡进入原有第二阶段时 Flow::Cancel，不释放领取。缺失实体句柄可能是区块卸载，故不会误认死亡、跨区域复制 Boss。手动召唤与旧版未跟踪实体不变；管理员直接删除已登记实体且死亡事件未触发可能留下领取，待完善明确的恢复机制，不自动清除未知存档数据。
- 精确进度修复后 46/46 单元测试通过；新增蓝魔领取后 48/48 测试通过，WASM cargo check 通过，669 资源 JSON 和本地引用检查通过。此次源码未混入旧的 preview.1 staging。实机未测试。

## 下一轮：Java 原版黑色苦力怕信号火箭的证据
- 已阅读 3.0.7 的 [FireworkUseEvent](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/event/FireworkUseEvent.java) 与 [VillagerUtil](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/util/VillagerUtil.java)：原版要求普通烟花火箭的 FIREWORKS 组件仅一个爆炸，形状 creeper，唯一颜色确切为 0x000000（须额外核查制作方式、非默认任意深色）；右键方块、至少 5 经验级、扣 5 级，生存消耗一个火箭、250 tick 冷却；50 tick 后在点击位置前方按 yaw 布阵，基础 3 名村侦+1 种随机增援，额外可有两名村侦、一名村侦队长及一名随机增援。原版最大 8 名，需适配移动端附近上限/安全落点。
- SDK 已核实存在 `right_click_block`、`ItemStack::components` / NBT component patch、`PlayerRef::experience`、`set_experience_levels`。下一轮核对 `minecraft:fireworks` 在准确 SDK 中 Tag 的 shape/colors 类型以及 `PlayerExperience` 字段、`BlockClick` 字段和玩家 yaw API，必要时写纯组件识别测试；保留红色信号弹独立机制，不误拦普通烟花。先实现有真实组件验证及 50 tick 召集的安全方案，再补可合成/交易获得的 exact black signal，不能伪造 SDK 或将普通黑色染料产生的近似色当作原版 0x000000。

## Java 黑色苦力怕信号火箭（后续源码已实现）
- `signal_firework.rs`：严格识别普通烟花火箭的单一 creeper 爆炸及唯一纯黑色（值 0），不会拦截普通近黑色或多个爆炸的烟花。按原版 5 经验等级、250 tick 冷却及 50 tick 延迟执行，适配 NCLR 的右键方块和真实 vanilla 火箭实体。前方基础 3 村侦与随机村骑/队长，另有随机额外增援至 8；只从安全已加载干燥落点生成，附近模组 NPC 上限 8、全局待发 8、每 tick 最多处理 2 批。保留红色信号弹作为独立玩法。
- 增加可生存制作的精确纯黑信号火箭配方（普通火箭+黑色染料+绿宝石，是适配性获取方式，不是宣称 Java 原配方），已有本地中英文翻译。参考固定 Horizon [item_data.rs](https://github.com/horizon-rust/horizon/blob/c666da0ce8ba97d5542e9d321d40f9df10455e29/crates/horizon-items/src/item_data.rs) 的组件编码、[crafting.rs](https://github.com/horizon-rust/horizon/blob/c666da0ce8ba97d5542e9d321d40f9df10455e29/crates/horizon-client/src/crafting.rs) 的配方模板组件以及 [entity_nbt.rs](https://github.com/horizon-rust/horizon/blob/c666da0ce8ba97d5542e9d321d40f9df10455e29/crates/horizon-client/src/entity_nbt.rs) 的火箭保存字段。引擎接口已编译验证；具体火箭视觉、XP/道具事务及配方产物仍待实机。起始位置无法安全增援时不收费；信号已发后区块卸载/地形变化可能导致部分或全部增援未到，仿原版不退款；待发队列不跨重启。
- 50/50 Rust 单测通过（新增组件匹配/阵型测试），WASM cargo check 通过，670 个 JSON 与本地引用、纯黑配方字段检查通过。

## 首次完整优化编译发现的基线打包错误（02:31）
- 0.7.0-preview.1 的官方命令实际完成 WASM 优化编译（29m51s，17,286,662 字节），却被官方内容包检查拒绝：用户基线 BBQ 使用未受精确 SDK 支持的 `minecraft:chicken` 模板；全量扫描另发现铁傀儡战士使用同样不支持的 `minecraft:iron_golem` 模板。没有生成完整 HMOD，不能把 WASM 单独交付为可安装模组。
- 官方固定版本 `horizon-mod-package/src/content.rs` ENTITY_TEMPLATES 只有 snowball/cat/drowned/parrot/skeleton/villager/wandering_trader/wolf/zombie。按真实支持范围以 parrot 兼容小型飞行 BBQ，以 villager 兼容中立铁傀儡战士，保留原 ID、刷怪蛋、皮肤、自定义渲染、主要属性、BBQ 载人救援和铁傀儡已有手动攻击/击飞；通过官方 `width/height/passenger_attachments/sounds` 字段声明尺寸、骑乘点、原版鸡/铁傀儡声音。去掉村民模板不需要的原生 attack_damage（手动攻击仍 13 点），为两种实体屏蔽无关模板的右键交互并要求持久化。替代模板原生行为不是原版实体等同，尤其需实测载人、寻路、模型尺寸、原有存档。
- 官方 content-only preflight 成功生成仅供检查的包；检测到基线 8 项英文物品名缺失，已补齐两种语言的物品及投射物名称。资源检查加入精确模板白名单。不交付没有 WASM 的预检包。修改后 50/50 单测和 WASM cargo check 均通过。
- 重新打包应复用首次编译的官方目标缓存，不重复下载 SDK。首次失败日志另存，最新完整源码版本用 0.7.0-preview.2，独立 staging 目录名称仍保留 0.7.0-preview.1（历史缓存路径），以 manifest 版本和明确 commit 为准，不混用旧 WASM。

## 0.7.0-preview.2 完整 HMOD（02:37）
源码 commit `71e48ca4fad1ab18bb3fbea0aac9336574d30732`（staging 版本字段单独调整）。官方工具复用 WASM 缓存，33.17 秒完成优化编译；`build --wasm`、`check`、`fits --build c666da0ce8ba97d5542e9d321d40f9df10455e29` 均成功。包大小 13,710,684 字节、1035 ZIP 成员，CRC 全部通过，包含最新 `src/signal_firework.rs`，包内 WASM 17,332,704 字节且真实 SHA512 与 manifest 完全相符。HMOD SHA256 `8d3941dc792357e40109ed7e9d8d724f9165b5ac7bfdf2fb3ef7fd8a53cda790`。已保存不可覆盖的 verified-0.7.0-preview.2 文件夹及源码 commit；用户已收到 HMOD 与更新日志。包未签名、未公开发布，尚无 NCLR 设备运行验证。下次构建复用历史 staging 缓存时需保留此产物并提高版本。

## 完整 HIM 七个高级分身的献祭与第二形态（候选）
- 对照原版 3.0.7 [HerobrineMob.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/clazz/HerobrineMob.java) 的 lethal/小于等于 1 HP 阈值、80 tick 演出、20 tick 四方低级暗影分身、70 tick 开始献祭，以及 [LowShadowHerobrineCloneEntity.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/LowShadowHerobrineCloneEntity.java) 的每秒损失 2 HP、每个分身恢复 Boss 最大生命的 2%，实现 `boss_phase.rs`。适用于 Null、暗影、长柄刃、死神、剑士、影锤、宙斯盾七个完整分身，非普通 clone/Greg/钻甲。
- 初次 lethal 阻止死亡，1 HP，持久化一次性状态，暂停普通 AI 和自身旧延时攻击；若非致死后剩 <=1 HP，由 SDK post damage 队列尽快进入阶段。安全四方位置生成最多 4 个可被击败的低级暗影分身，献祭时可阻止回满、粒子连接到 Boss。全部耗尽或 Boss 满血、或 30 秒安全上限后恢复 AI、记录第二形态，不重复复活；管理员 generic_kill/out_of_world 不被永久拦截。高级六类主要武器按原版 3/3/3 附魔（暗影 5/5/3），Null 的武器实体后续单独实现。Boss 血条显示献祭中和第二形态。
- 采用现有许可内置实体及资源，不新增游戏破坏性方块。每次世界最多追踪 16 个同时仪式、64 个献祭分身；安全落点/服务器上限可减少数量。UUID+存档时间标签防止重复生成，加载后恢复处理，过期或失去宿主的仪式成员清理。重载掉帧/区块卸载的实机边界尚待测试。与原版的完整召唤演员、Rig 动画、Null 悬浮兵器升级、死神三龙、抗击退/眩晕细节仍有差距。
- 53/53 Rust 单元测试通过、WASM cargo check 通过，670 JSON 资源检查通过。尚未打包进已交付的 preview.2，后续版本纳入。

## 暗影 HIM 三槽 DarkOb 悬浮黑曜石（候选）
- 对照 3.0.7 [ShadowHerobrineEntity.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/ShadowHerobrineEntity.java)、[召集目标](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/goal/ShadowHerobrineSummonDarkObGoal.java)、[射击目标](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/goal/ShadowHerobrineShootDarkObGoal.java)、[BlockProjectileEntity.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/BlockProjectileEntity.java)：上方眼高+2，左右随 yaw 转动各 2 格，原版短柱命中 10 点，完全第二形态可约 50% 格挡触发然后消耗单槽、40 tick 冷却，耗尽 200–599 tick 再召集。机枪优先不同时释放。
- `shadow_pillars.rs` 使用 SDK 原生 item_display 映射三槽，以现有授权暗影黑曜石贴图制作独立短柱物品和 10 点真实投射物。预警约 40 tick（移动端适配，不声称原 Rig 时长），按上/左/右发射，全部 Boss 总量最多 12 个、每 tick 最多 3 发；第二形态已追踪的有效攻击者才可触发格挡、消费上/右/左一槽并反击，不叠加无条件免疫。SDK 投射物挂载/移位/速度接口按固定源实现核对，尚未验证设备实际渲染。命中适配 slowness、不命中盟友和创/旁观玩家；原版 indirectMagic/完整眩晕及原专属区分箭种仍待扩展。
- 充能/射击/格挡冷却在 Boss 持久化 tag，装饰 display 与 UUID/槽位绑定；区块重载清除旧 display 后恢复，进入献祭清空，死亡/离场/跨维度清理，不永久改变地形，投射物请求失败不无限重试。尚需实测原版水陆战斗、多人齐射、重载与帧率。
- 新增真实实体及物品 ID 各 1，55/55 Rust 单测、WASM cargo check、674 JSON 及本地资源引用检查通过。preview.2 不包含此次或七高级分身第二阶段候选。

## 0.7.0-preview.3 完整 HMOD（02:55）
源码 commit `12eeaa31466b249f78468c6e8903b91a64f96bf8`，首次加入七高级 HIM 献祭复活与暗影三槽悬浮短柱。官方工具完成优化 WASM 编译（2m11s）、完整打包、`check`、`fits --build c666da0ce8ba97d5542e9d321d40f9df10455e29`。13,750,382 字节，1041 ZIP 成员且 CRC 全部通过，包内包含 `src/boss_phase.rs` 与 `src/shadow_pillars.rs`；WASM 17,402,222 字节，SHA512 `56a682848d621230f974f9532c7e1a3d1b649a5dccda1238302e29e17ef63a1775fc58c28f9341c0f3080f7ed4f04fd791fc06fe595a688c5d4a447c0bf09d67` 匹配 manifest，HMOD SHA256 `1811067e714200b36e50f59ebc79c7f3a7b01380245b6542058e87b8eff29597`。保存在独立 verified-0.7.0-preview.3 文件夹，未公开发布，未实测。后续继续实现 NPC 弓箭、有限补给和装备进阶。

## NPC 弓箭与有限弹药（下一版）
- 原版 [AVNpcRangedBowAttackGoal.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/goal/AVNpcRangedBowAttackGoal.java) 与 [AVNpc.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/clazz/AVNpc.java)：6 格内换近战，14 格射击，20 tick 拉弓+20 tick 攻击间隔，连续两发以后 35% 概率主动换近战，100–299 tick 换弓冷却，遮挡 60 tick 放弃，箭矢速度 1.6 并按距离抬高弹道，消耗真实库存。原代码库存临时换弓保存两手，固定 SDK 没有通用 AVNpc 库存接口。当前兼容实现只给空副手的指定新 NPC 一把实际弓和 8–16 发有限箭袋；已持弓的老 NPC 可拾取真正普通箭，已占副手的盾/珍珠/手持武器不覆盖。箭袋上限 24 持久化，消耗与拾取写失败回退，死亡时纳入正常掉落去重；不无限补箭或可回收复制的箭。
- `ranged_npc.rs`：在合法目标和清晰射线路径时拉弓、实际生成 vanilla 箭并设置 UUID 所有者、base damage/火焰/拾取禁止，难度相关随机误差、弹道抬高，避开盟友及创/旁观玩家，遮挡/受伤低血/着火/6 格近战切换；最多 16 名远程 NPC 同时排程、每 tick 3 发。精确 SDK 的 `spawn_projectile_from_rotation` 仅支持投掷物，故按固定引擎 arrow NBT 及 `ProjectileRef` 使用真正 vanilla 箭，不虚构弓发射 API。加载的箭可恢复实体命中过滤，追加自定义客户端双臂拉弓姿态（副手弓时仅在视觉上隐藏主手武器），保留实际装备。原版完整临时库存交换、横向走位、Punch、专属附魔箭及工具采集尚未移植。
- 根据精确 SDK 的 `known_uuid` 可能缺失语义，新生成的 NPC 在可写 host 中主动分配 UUID；蓝魔、献祭分身、暗影 display 与射击目标使用真实 UUID 分配，避免未分配 UUID 导致无法启用技能。57/57 单元测试、WASM cargo check、674 JSON 检查通过，待实机。

## 0.7.0-preview.4 完整 HMOD（03:07）
源码 commit `3e26f7ddf37b8eb2d0bd21f454bb4d70117bba39`，包含有限弓箭、真实箭矢及 UUID 新生实体修复。官方优化 WASM 编译 1m28s，build/check/fits（同固定 SDK）均通过，13,770,294 字节、1042 个成员 CRC 验证通过，WASM 17,440,194 字节、SHA512 `53b0c1f2381cc88eb22ffe4281874de8367b0e6afff30f64136598f778af15ceea0b4147d084559957bc6679b10c49a5fda9655aecdd6ac31ce1ac559ae38824` 匹配 manifest，HMOD SHA256 `1f3c92dbf07330ba7f4127edf9cfd1a5951fbb1b6686585f1e6008797a5962c8`。独立 verified-0.7.0-preview.4 留存，未公开发布，待实机。

## 心相试炼扩展（独立玩法候选）
- [抖音公开标题](https://www.douyin.com/video/7401122872334372147) 提到完成心相试炼获得战神之刃及重击奖励；[哔哩哔哩公开标题](https://www.bilibili.com/video/BV1Wa4y1C7WS/) 另提战神之刃制作及双刀技能。前者视频不能直接播放、后者属于整合包，不能确认具体网易原版关卡、合成、动画或数值。此次采用独立玩法适配、现有授权资源，不宣称网易版复刻。
- 新增「心相试炼印记」配方：回响碎片、钻石、末影珍珠、紫水晶碎片；高级阶段主世界生存/冒险在开阔地使用一次，依次挑战低级 HIM、普通 HIM、完整暗影 HIM 三轮（2/2/1 名，最终 Boss 包含已实现的献祭与黑曜石）。十分钟存档游戏时间、合法安全已加载落点、附近数量与全局成员上限；作用范围内有行动栏挑战进度。完成奖励使用现有传奇之剑与重击之剑各一把，同存档每玩家仅领奖一次。非照搬网易素材，不新增第三方受限资源。
- `heart_trial.rs` 用正式世界保存文件序列化版本、玩家 UUID/nonce、轮次、期限、成员 UUID 和领奖位；实际未取消死亡才计数。临时准备/扣费失败不免费生成，部分生成严格清理后再尝试，未知或损坏记录不覆写，不把卸载当作击败；断线、超时、管理员移除及重载处理，无永久悬挂或已领奖重复发放。意外崩溃在奖励持久化标记与发放之间可能导致未发奖励（采取防止复制的 fail-closed 设计），具体设备行为需测试。公开标题未说明精确试炼细节，三波与合成是 NCLR 独立设计。
- 59/59 Rust 单测通过、WASM cargo check 通过，677 个 JSON 检查通过。尚未在 NCLR 设备验证，下一候选正式 HMOD。

## 0.7.0-preview.5 完整 HMOD（03:14）
源码 commit `3653c41f22ce851fab4f89c9ed73234fec73fb2b`（包含新版心相试炼、57→59 单测）；官方 build --wasm 优化编译 1m13s，check/fits 固定 SDK 通过，13,789,057 字节、1046 ZIP 成员，CRC 全部通过，包含两套 Boss 机制、NPC 弓与心相试炼源码。WASM 17,476,803 字节，SHA512 `b532d12858fa5eacf11f42da0120f3a20cfc7ab84fa7cb9903d9b09e374e844b6749373172678ecce26ef8d94955e73aff13bf04b7fddb30d97161dcb5c27d6a` 匹配 manifest。包 SHA256 `e0c086029c2297ed8953fb3609ba77234248d6be0682cea9d0e1d40c4e3b18e8`。保存于独立 verified-0.7.0-preview.5；未签名、未公开发布、未设备实测。

## Greg 临危撤离及入侵结束回收（候选）
- 重新核对原版 3.0.7 [HerobrineGregEntity.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/HerobrineGregEntity.java)：血量 <=2 且未召唤时，生命 1、暂停 AI，20 tick 召唤；白天 2 名（70%）或 3 名（30%）低级 HIM，夜间随机普通/七号/钻甲分身，或 10–19 低暗影分身。逃离计时 70 tick；实际钓鱼钩挂住时有 80% 概率打断（一次真实钓钩只判一次），被打断后可击败并掉传送者碎片。战斗模式回收时 61 tick 撤离。
- `greg_escape.rs` 实现 20+70 tick 临危援军/传送撤离、日夜选择、实际 bobber 挂钩检测与 80% 判定、UUID/存档标签恢复、传送粒子与行动栏提示、钓断后解除无 AI 和正常掉落，取消待发普通入侵；夜间大量低级分身改为最多 4，周围 NPC 不超 8，低暗影临时护卫到期清理。入侵释放后补充 Greg 的持久回收计时并进入 61 tick 无额外召唤撤离，钓鱼仍可打断。SDK 无真实传送下沉动画，使用现有声效/粒子及安全移除，不挖改地形。Greg 正常受伤仍沿用当前项目伤害，而非原版每击固定 1（避免未验证的平衡变化）；已发生的入侵结束前 Greg 仍可被真实击败，这是兼容差异。
- 另发现 3.0.7 的 `summonAtNight` 高级入侵按不同比例选择某些精英阵型，`pickWeightedElitePattern` 10% 各为三精英、二精英加伴侣、二精英、一精英加两伴侣、一精英加一伴侣，50% 单精英；现有 1–3+1–3 为原先较早公开版本适配，下一轮应按最新源核对普通/高级、Null/暗影分支及精英组合规则，避免断言全部已完全对齐。
- 61/61 Rust 单测、WASM cargo check、677 JSON 检查通过。preview.5 尚不包含 Greg 最新撤离模块。

## 基岩公开玩法启发：灾厄令牌（后续源码）
- [作者公开 1.2.97 更新介绍](https://www.bilibili.com/video/BV1xm421G7yZ/) 提到在村庄内使用灾厄令牌触发袭击。新增本地独立令牌（不祥之瓶+绿宝石+铁锭的适配配方），空闲真实村庄、非和平、袭击 gamerule 启用才接受，已有袭击/不祥或袭击之兆时不消耗；生存消耗一个并施加真实 minecraft:bad_omen，进而由固定版原版引擎转为 600 tick Raid Omen，原版生成真正袭击。没有虚构 create_raid API，也不声称绕过未知引擎 bug；需实机验证。中英文、创造栏、资源引用、失败返还及 30 秒道具冷却均纳入。61 单测与 WASM 检查/680 个 JSON 检查通过；尚未打包进 preview.6。

## 0.7.0-preview.6 完整 HMOD（03:19）
源码 commit `3ce25e23aa04ce4d19c15ff926c3d92fc1cef64d`（Greg 临危援军及钓钩阻断、夜间入侵回收）。官方 WASM 优化 1m07s，完整 build/check/fits 通过；13,802,264 字节、1047 ZIP 成员、CRC 通过。WASM 17,504,883 字节，SHA512 `8d894370285f6ac5dbd595efe3bd7b5eb4d8467f3687f51d1c8012ece9c3c5c4c81c3b5be08ed971d2e048d0e6807bffbffb4e61073759720b2320338cf6fd56` 与 manifest 一致，HMOD SHA256 `d1124e8911d29f81222624bc1c72f00338dadf7fea9c3967d878a5b94b2eed55`。保存为独立 verified-0.7.0-preview.6。61 单测、677 JSON 检查；未签名未发布未实机。

## 下一轮 Null 的原版证据与首次纠正
- [原版 3.0.7 NullEntity.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/NullEntity.java) 的 `canSummonNullSkeleton` 要求完整状态2、可用骷髅槽以及 600–1200 tick 冷却。现候选已在技能调度和延迟召唤实际执行处加入第二形态条件，不能在第一形态提前召唤。
- 源码 `initialSpawn/ensureNullWeapons` 要求五个实际武器角色（剑、斧、镐、锹、锄），每个独立 UUID 持久化并与 Null 绑定，缺失时恢复；第二形态变身有 5 秒环绕旋转并分别附魔。后续优先研究 [NullWeapon.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/clazz/NullWeapon.java) 的轨迹、单独目标/生命/攻击，使用用户已有模型/物品，区分实际可交互实体与纯视觉 item_display，不用名字相同的占位符充数。

## 0.7.0-preview.7 完整 HMOD（03:21）
源码 commit `e39e197148f90c0276ce7019709c05053a580cca`，加入灾厄令牌及所有此前迭代；官方优化编译 48.70 秒，完整 build/check/fits 均成功；13,805,328 字节、1050 ZIP 成员 CRC 全通过，WASM 17,509,104 字节，SHA512 `b98cb3bd9af9bb24bbde3e6ce3f1636614b3dfd3a85eaf403dc8e174d39f7b55d1b4c91a95faa24249bc57fd0b7b1f53db77966c24120be854f4ad824e0de2bd` 与 manifest 一致；HMOD SHA256 `b2a7b9ed1839e3e06695e1b23d1acf94ac18060760c5fe8e9717d097c8a9fe89`。保存独立 verified-0.7.0-preview.7，61 单测、680 JSON 检查。实机未测试；此版不包含后续 Null 二形态骷髅门控的小改动。
- 后续实现重点：原版 NullWeapon 属于 Monster，不是纯视觉物；它在首次生成时分配五种真实武器，最大生命属性 100，生命取武器耐久，拥有独立释放目标与旋转攻击，随机旋转间隔 180–500 tick、持续 100 tick；主人离场/死亡时清理，并防止重复 UUID 关联、武器掉落复制。SDK 已确认 `EntityRef::set_no_gravity`、声明宽高、真实 mob health 与自定义 EntityRenderer 存在。优先用独立五个可受击、真实带已有武器的支持模板实体，并用自定义渲染隐藏模板外观；显式禁止野生生成，UUID/角色 tag 关联宿主，受控悬浮运动和有限攻击预算。不要用装饰 display 冒充可受击武器。如果确切五武器行为还无法一次做完，先完成实际持久实体、轨迹与近战行为再补独立释放和玩家召唤。

## Null 五种真实悬浮兵器（候选）
- 追加核查原版 3.0.7 [NullWeapon.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/clazz/NullWeapon.java)、[NullEntity.java](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/NullEntity.java)：这里纠正此前“可受击”计划措辞。原版是 0.6×1.8 真实 Monster 武器实体，但 `hurtServer` 返回 false、实体设置无敌，生命取手持工具剩余耐久；并非纯视觉图层。Boss 初始实际五把兵器，初形态仅放出一把（300–600 tick），下一次召回前一把，完整二形态释放逐个累积到五把后全召回。旋转 100 tick、随机间隔 180–500 tick，独立目标攻击距离平方 12.25。Null 本体随机格挡几率初形态 25%、第二形态 50%。
- 新增原版同名五个实体注册 `null_sword/null_axe/null_pickaxe/null_shovel/null_hoe`，固定 SDK 支持 zombie 兼容实体+原尺寸、无 AI、无重力、无敌、禁止普通拾取/野生生成，使用真实已授权物品装备与独立渲染。自定义旋转/斩击姿态、受限飞行轨迹、有效目标释放、命中由 Null 归属且读取实际工具攻击及附魔加成；前形态单兵器、后形态逐个累积并召回，二形态按原版每种兵器分别附魔。移动端释放间隔按 120 tick 自主安排、每 tick 上限2生成3打击、最多8个活动 Null，暂非原版 Rig 完整动画。随机格挡必须确有尚未释放的真实兵器及已识别有效攻击者，避免不可见储备造成无条件无敌；坠落、火、溺水、凋零、龙息等特定免疫按源加入，原版普通箭免疫等到专属附魔箭机制可用后再完整适配。
- 真正实体采用宿主 UUID + 槽位 + 版本领取标签，武器记录释放目标/期限，一次地生成，卸载保留领取，持续缺失 200 tick 后才安全重建，旧重复成员加载后验证归属并移除。跨维度需先实际移除旧成员，死亡/入侵回收写世界退休记录；真实最终死亡时从已加载且归属验证的武器收集实际装备，由正常掉落事件发放并防止兵器自身掉落复制；失载的不伪造物品。玩家专属 Null 武器召唤/耐久消耗、真实附魔箭以及完整 Null 骷髅角色仍待下一轮，当前仅 Boss 宿主五种实体。没有保存第三方新资产。
- 63/63 Rust 单测通过（更新原有装备注册测试：五个直接控制兵器必须独立而非普通 NPC），WASM cargo check 及 685 JSON/资源检查通过。未设备加载验证。

## Null 骷髅持久实体（候选）
- 依据 3.0.7 [`NullSkeletonEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/NullSkeletonEntity.java)；独立 `null_skeleton` 注册（非临时原版凋零骷髅替身）、原生 skeleton 模板、凋零骷髅薄肢纹理与实际装备渲染；30 HP、0.35 移速、24 索敌、基础伤害 0 加实际钻石剑、源附魔剑与头盔、禁止装备掉落、2 XP、专属声音。Null 二形态仅两个持久 UUID 槽，600–1200 tick 冷却，600 平方距离回传、主人离场时停 AI、最终退休后清理。缺失槽 200 tick 观察后才重建，拒绝过期重复实体，低于 5 HP 回收死亡；原版用受伤前的原始伤害阈值，这里以实际受伤后血量近似。原版支持玩家控制骷髅，尚未接入玩家道具。
- 原版 [`NullWeaponItem.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/item/NullWeaponItem.java) 实际为副手蓄力令牌（不是消耗/存储玩家的真实五件装备）：常驻镐，40 锄、60 斧、80 锹、100 剑；玩家/悬浮兵器命中 +1，蓄力至少20可释放30秒，消耗令牌1耐久，随后清零并恢复60秒，卸下清空。下一步按此实现，避免伪造装备归还或从背包取装备。

## 0.7.0-preview.8 和 preview.9 验证（03:46）
- preview.8 `0e7c23d5703d422e44ff88551456c8175ce53ee9`：官方 build/check/fits 成功；63 单测、685 JSON，SHA256 `2009bfa481c2ee778b9b6836222777f6394a9f707b5101898d04a336caeea427`。五武器完整包独立留存。
- preview.9 `ceaaeaeeedd875f04dabc1e6f694127715d18bd3`：官方 build/check/fits、ZIP CRC、WASM SHA512/魔数通过；65 单测、686 JSON，13,857,313 字节、1058 ZIP 成员，SHA256 `21e57aee2d771a91c3e9c48589c202474fa97bad04593ee1895cb019da884015`。双骷髅替换临时凋零骷髅方案。两版均未在真实游戏设备测试。

## 玩家副手 Null 武器（候选）
- 原版副手 `null_weapon`：0起步常驻浮镐，40锄、60斧、80锹、100剑；成功玩家近战/所属浮兵器命中 +1，最低20充能右键释放（NCLR 无原专属键绑定，以副手可用时的右键适配）30秒，实际消耗1耐久，之后清零、60秒恢复；离开副手将清零并回收兵器。令牌持久自定义数据保留其他组件、绑定主人，原版1561耐久、4附魔能力、额外6攻击、-3攻击速度及闪光。
- 玩家武器采用同样真实五实体、原版役类独立生成装备，而非抽取用户物品；专用主人 UUID 标签与五槽领取，保留短暂读档协调期，过期孤兵不得重复生成或掉落。攻击按玩家归因，有效果时命中继续充能，明确禁止对其他玩家的自动攻击；优先准星/最近交战对象，未指定时只自动找敌对生物。每2 tick移动、最多8活动玩家、每次2生成3命中。副手被主手交互挡住时不保证移动端触发；保存退出和跨维度需实机验证，未声称完整 Java 键位联动。

## 0.7.0-preview.10 完整 HMOD（03:50）
唯一交付源码 commit `82b410a6d101cc22947a3587bd379d2f34926ce6`。68 单测和686资源通过，官方 WASM build/check/fits、ZIP CRC、manifest SHA512 核查通过；1059 ZIP 成员，WASM 17,663,821 字节，SHA512 `559b56a0cc7296b8de1440a178c8bb538dd4bfcb7e891c95216378ae8c35d8436739a0e8b882b34e9d12ec970231027ba072e6fb49b111306b8f452a57aa2be4`。HMOD 13,873,297 字节，SHA256 `0b0736db8edca8d0a1ed0769cd5b22771827bfc3693e48dfc41cfe32c7ef0832`。用户已收预览包和中文更新日志，实机未验证。

## 死神 Reaper 的三龙（候选）
- 依据 3.0.7 [`ReaperHerobrineEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/ReaperHerobrineEntity.java)、[`HerobrineDragonEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/HerobrineDragonEntity.java) 与 [`MountOrDismountDragonGoal.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/goal/MountOrDismountDragonGoal.java)：原版三个角色共用一个 `herobrine_dragon` ID，2.75×2.75、150 HP、基础8伤害、速度0.3/0.32。初始雷龙（召唤事件22 tick），第一形态高血仅补雷、半血以下补陨石，第二形态依次补齐雷/陨石/治疗。龙死亡共享冷却第一形态 4800–7199 tick，第二形态 2400–4799 tick；二形态才可骑雷/陨石，1–3分钟的骑乘循环，治疗龙搭载末影水晶供其他龙在32格以内每10 tick恢复1血。
- 新增真实 `herobrine_dragon` 150HP 独立实体，用官方支持的 zombie 兼容体、无AI无重力、碰撞检查飞行控制、主人+角色+UUID 存档槽；三个角色使用自制深色分段几何与摆翼/尾巴姿态。实现安全地面上方起飞（原版地下5格到上方15格，固定SDK不支持该无碰撞地下演出），120 tick 上升过程、22 tick召唤延迟、回血阶段与失去龙后的长冷却、回收孤儿和非重复生成、二形态实际骑乘/召回。移动端最多6个活动死神、分配每5 tick最多一次龙生成。
- 雷龙为100 tick 粒子射线，依据 [`DragonBeamEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/DragonBeamEntity.java) 2 基础魔法伤害、实际镰刀锋利加成，按5 tick有限预算、碰撞截断及友军过滤；源独立动画射线实体/专属光效留后续。陨石为真实可飞行 snowball 兼容投射物 `dragon_meteorite_projectile`，参照 [`DragonMeteoriteEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/DragonMeteoriteEntity.java) 12基础伤害+锋利，碰撞处范围3格并可见，原版会炸方块，本版不破坏玩家建筑。治疗龙带实际可打掉的1HP `reaper_dragon_crystal` 乘客，因SDK不能生成原版 EndCrystal，独立水晶兼容实体有清理跟踪、重召条件和自制旋转视觉；不冒称原版末影水晶爆炸。实际玩家坐骑/镰刀召唤和专属动画/龙束实体注册、原版纹理仍未完成，实机必须验证骑乘、飞行、投射物伤害、贴图与帧率。

## 0.7.0-preview.11 完整 HMOD（03:59）
源码 `8a7a4bd35007864c4e624b6bfdfe0d1fed86a362`，官方优化 build/check/fits、CRC/manifest 哈希通过；70单测、692资源，13,902,828字节，SHA256 `a4378ffd39ff9f22843ebdae58a56ab1bc91d0371cb3232c674a44f6ecc5e4ac`。留存独立预览，未在游戏设备测试。

## Greg 原版召唤权重与支援定位（候选）
- 核查 3.0.7 [`HerobrineGregEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/HerobrineGregEntity.java) 的 `summonAtNight`/`pickWeightedElitePattern`：25%完整版暗影、25% Null、50%精英支援；精英选择剑士/宙斯盾/长柄刃/死神/影锤不放回，分支内50%单精英，其余五种形态（3精英、2精英+1低暗影、2精英、1精英+2低暗影、1精英+1低暗影）各10%。修正旧公开1–3高级+1–3普通适配；正面3格中心、左右1格、第三前4格，安全放置优先真实阵型，地形不能安全容纳则延期而非破坏建筑。原版实际同伴死亡后提前80 tick撤离，时间届满61 tick；新同伴 UUID 死亡标记保存，确认全灭才提前召回，兼容旧存档。
- Greg 逃生真源为白天两只低级克隆、30%第三只，夜晚五选一，其中低暗影原版10–19只、半径20格；本版最多12近邻 NPC 总量，两圈分布、无遮挡地面与服务器上限优先。修正夜晚判定13000–23999，而非旧的23000截止。80%钓鱼钩逃离打断仍保留。
- Greg 原版属性40血、0.5移速、基础0伤害、48跟随与1抗击退；新生成移除错误钻石剑，回归四件破损护甲，普通伤害入口每次1原始伤害、已召集军团/撤离期间免伤，鱼钩打断后恢复1点伤害。原版战斗开始前也可能已免伤，本适配保留600 tick预警中可阻止召唤。Greg 站位不再错误近战抢攻：附近优先跟随其它 HIM、威胁接近12格时退避、无敌人10格、有敌人18格支援半径。源远程96格支援搜索、五个持久低级克隆支援槽、专属传送门和召唤演出留后续。

## 0.7.0-preview.12 完整 HMOD（04:04）
`d608a37defce2a148c1b57a1de6578912691fd28`，70单测、692资源，官方优化 WASM build/check/fits、ZIP CRC及manifest SHA512 一致；1066 ZIP 成员，WASM 17,726,249字节，SHA512 `c6d0a15f3484f6b0b6f5000be353dabb4f6beec50c71dfc4e4cf7de7a89e7ee396ac3a8180e7f2bda967227e3cbf7bcb35a49e984defc533a9e5b36fc8c6f0ab`；HMOD 13,908,699字节，SHA256 `a45885db2d209390b5a571bcdf327c9e0552a6b958339f3612f94cc6431686ec`。包含真实三龙、Greg 原版夜袭阵型、移速与伤害等，已独立留存，未实机。

## 原版附魔箭和普通箭免疫（候选）
- 核对 Java 3.0.7 [`EnchantedArrowItem.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/item/EnchantedArrowItem.java)、[`EnchantedArrowEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/EnchantedArrowEntity.java) 与原版配方；新增真实可合成 `enchanted_arrow`（八个普通箭包围附魔书，产出1），加入官方 `#minecraft:arrows` 弹药标签，正常弓/弩弹药选择、耐久、消耗和拾取由客户端原生引擎负责。因固定 SDK 无自定义 Arrow 模板，沿用真实 `minecraft:arrow` 实体，其原生存档 `item.id` 是实际弹药而非弓的附魔或名字，源附魔箭判定依据该身份，附加彩色轨迹。
- 只对原 Java 中确有 AbstractArrow/EnchantedArrow 判定的 Null、暗影及其普通暗影分身、普通 HIM、钻甲、七号、长柄、死神、剑士、影锤、宙斯盾启用普通箭/光灵箭免疫；附魔箭可穿过该特殊免疫（仍受正常格挡和伤害规则）。低阶、Greg、传送者等不按猜测强加免疫。玩家使用普通附魔弓不自动变附魔箭。
- 对照源码 `InventoryUtils.consumeArrowAmmo`，NPC 持久箭袋增加独立附魔箭数量，24总上限兼容旧存档，从真实掉落物拾取、对适用 HIM 优先真实附魔箭、没有则按原版使用普通箭，发出时把真实弹药写入 native arrow item NBT、NPC 弹药不可二次拾取复制，死亡正常掉落剩余两种真实箭。无凭空补充特殊箭；尚需后续临时备用弓库存，尤其是盾/副手有物品的 NPC。

## 0.7.0-preview.13 完整 HMOD（04:12）
源码 `3bef71f9ce10546f8d5ae651ffac1833cb27ab86`；72单测、697 JSON，官方 build/check/fits、ZIP CRC 和 manifest WASM 哈希一致，1072 ZIP 成员、WASM 17,748,245字节，SHA512 `b5fc2e3430edf109af6128b3f7582c2d6316520741f86edad9bb5bb93c418d63166e0abe979c2b2ae97f6b3c0811e117a8cdd2f95af7e8e08a14f2f9a57db9c1`；HMOD 13,917,775字节，SHA256 `09f79c9d4008de329825652ff06d4e8cfe8b719b6d3bdef4b395189c5fc19ea8`。确认包内 `data/minecraft/tags/item/arrows.json` 是非替换式新增箭标签，原版箭标签不被覆盖。仍未游戏设备验证。

## NPC 备用弓与实际近战武器保管（候选）
- 原版 `AVNpcRangedBowAttackGoal` 支持库存换弓并恢复主副手；之前仅空副手给弓，持盾/珍珠NPC无法远程作战。现在指定新生成 NPC 若副手有真实物品，通过 SDK 带codec的实体持久附件保存一把真实备用弓和有限双箭袋；副手不动，远程战斗用实际备用弓替换主手，将原主手真实 `to_saved_nbt` 组件+来源标识存入journal，完毕恢复原武器。实际箭发射后通过 native `hurt_and_break` 损耗弓耐久，弓破损不凭空恢复。
- `READY/PREPARE/ACTIVE/RESTORE` 四态保存顺序和主人弓标记区分未写装备/已写装备、死亡时只贡献未佩戴的真实备用弓或被暂存的源近战武器。原装备写入不支持事务，所有装备边界数据写失败保留日志；读档通过 join 恢复，若装备遭外部修改导致归属不确定则拒绝覆盖或赠送怀疑重复的弓，不能声称绝对原子。备用弓不以普通掉落物模拟库存，当前仅 designated 新生成携带，现有天然拾取弓可照常使用；普通NPC任意背包、盾牌/食物/珍珠完整换装、原版全装备升降级尚未完成。

## 0.7.0-preview.14 完整 HMOD（04:18）
`6040d9d496b24e5069313ade12b6f33921899aa0`，74 单测、697 JSON，官方 HMOD build/check/fits、ZIP CRC、manifest WASM 哈希通过；1073 ZIP 成员，WASM 17,778,014 字节，SHA512 `29c2412715ad7d0e7b80e24645611397e9cb760b35d5be4bd013a06989fd0efd6f73c68e03a6e481d4124c1b8bd3cbe5368807dc24f3c1edd33513b436d1854f`；13,933,243字节，SHA256 `ae281f0ae613d9c345f0f883b8016e744d70ce803bbfcef1fe3293b9662ff869`。用户已收整包与中文日志。未在真实游戏中验证。

## 真实临时黑曜石方块（04:22 候选）
- 核查 Java 3.0.7 [`HerobrineObsidianBlock.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/clazz/HerobrineObsidianBlock.java) 与六类独立方块（普通、哭泣、暗影、短/中/长柱）：原版基础 `LIFE_TICKS=25`，主人UUID、玩家来源和液体还原、每tick实体重叠伤害1、减速/击退，各类特有碰撞外观。使用用户原有三个黑曜石纹理、新增六同名实际 block 注册/模型/物品和精英创造栏入口，短中长柱按核查所得碰撞盒分段建模，目前统一默认朝向，不冒充原版全部方向和动态实体模型。
- 原生 BlockPart 在放置时安排25 tick scheduled tick，回调只删除当前同名临时块，非破坏式到期不掉物。玩家与有归属的真实黑曜石投射物可生成到确认为空气的格，禁止替换玩家建筑、液体或强制加载；运行态短暂持有真实 owner UUID，保持阵营和玩家安全，有限重叠伤害、减速；源无敌帧等特殊规则和精细击退待实机验证。当前未实现原版液体恢复（不替换液体）、重载后未追踪的到期方块仅清除不伤人、朝向检测、大型地裂/末地火/附魔床。
- 下一步：正式 HMOD 验证新块声明、BlockPart 是否被 WASM 订阅、创造栏自动方块物品。附魔床 3.0.7 原版 `block/EnchantBedBlock.java` 确认实体方块右键消耗1经验等级（需≥2）、设置原生强制重生点、提供持续 enchant_bed_effect；`item/EnchantBedItem.java` 是实际放置该专属方块，不是旧候选的手持远程绑点。继续核查 effect 的死亡逻辑，然后实现独立 block、放置物品与真实重生点，迁移旧标签时保留用户原有保护而不要伪造额外效果。

## 0.7.0-preview.15 完整 HMOD（04:25）
源码 `4323b51059dcec4ba4daa67fec7ff5a7ba0aa02d`，75 单测、719资源，官方初次拒绝原版活塞枚举 `BLOCK`，修正为固定SDK的 `IMMOVEABLE` 后 build/check/fits、CRC 和实际 WASM SHA512 均通过；1096 ZIP 成员、WASM 17,791,055字节，SHA512 `eb066bf4c0e55d3ee42c2bed103599c085efea717801f2dd9304a9e3b0cd85736d498b4d409b99acd161300e943778ef56b44a779105ddb4e01c4eba8be96154`。HMOD 13,950,053字节，SHA256 `542978ba90b80ec472a8a025a80963355a5e1f2c79a6162053034058dd6346df`；确认六个 `data/annoying_villagers_nclr/horizon/block` 真实声明与自动物品模型入包。实机尚未验证。

## 原版实体附魔床（候选）
- 核对原版 3.0.7 [`EnchantBedBlock.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/block/EnchantBedBlock.java)、[`EnchantBedItem.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/item/EnchantBedItem.java)、[`EnchantBedEffectMobEffect.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/potion/EnchantBedEffectMobEffect.java)。真实单锚点两格床的源碰撞盒与四个朝向；原版方块硬度1.25/爆炸抗性10/发光2、使用需要至少2级经验，扣1级、施加无限时长隐藏图标效果、设置原生强制重生点。移除旧候选无代价在空气中远程绑点的行为，保留已经存在于旧预览存档的过渡保护标签。原版效果类仅标记，未自行臆造死亡复活效果。
- 用已有用户附魔床物品资源，生成兼容四朝向两格实体方块模型（紫床面、木腿、金边），右键实际安全且允许建造的上方空地才消耗物品；玩家权限、地面、碰撞、两格空位校验，放置被拒时归还真实原物品。真实自定义 beneficial 效果 `enchant_bed_effect`；右键已放置床通过原生 `PlayerRespawnConfig` 设置真实同维度锚点，失败回退经验/旧点；防止在效果已存在时误重复扣费（源代码提示已使用但仍可能扣费，本适配防重复）。原版破坏掉落 `enchant_bed_item` 的专属 loot table。NCLR固定SDK不提供原版完整床动画，须实机检查跨维度重生、床模型、破坏掉落和经验。

## 0.7.0-preview.16 完整 HMOD（04:28）
源码 `497416cc0d627e625b2f5b6b2572a7a0a785e5c2`，76 单测、724资源；正式 HMOD build/check/fits、CRC和manifest哈希通过。1103成员，WASM 17,799,299字节、SHA512 `7a11f7f5fd18d8f6a83b123cdf44042236be25f6d8bd56a3f3de9a6cc48ac96696a4b04d10bf22deeb8b5bb2f358633cd3550b51a0177f1689e221624ae958ff`；13,967,009字节，SHA256 `27548cebf2eb21299beee68d2cb1549b0c5f5bb2356b3168d3a9a848dd05ec2d`。验证 HMOD 包内真实附魔床 block 和 enchant_bed_effect 声明；未实机。

## 蓝魔原版四状态、调味鸡小队与死亡奖励（候选）
- 复核 3.0.7 [`BlueDemonEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/BlueDemonEntity.java)、[`RigAnimationSpecs.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/rig/RigAnimationSpecs.java)。修正原版300HP、0.45移速、10基础伤害、64跟踪、1抗击退以及初始双真实三叉戟/月胸甲（蓝魔胸甲）。原版普通攻击每次最终伤害5%血量上限即15HP、跌落/仙人掌/溺水/闪电/凋零/三叉戟/凋零骷髅免疫。真实1HP触发 state1 三叉戟庆典70 tick，state2 600 tick 每2tick回血1，最后 state3 传奇之剑+三叉戟锋利/亡灵杀手/横扫V及四种防护V胸甲；再次1HP时200tick最终死亡仪式，不重复变身。新控制保存阶段/已过时间/击杀者UUID，旧phase标签迁移，admin kill/out_of_world 不强行续命。NCLR庆典先采用已有有限攻击区、粒子与声音，原版20根真实三叉戟升起、再投、专属姿态下一步完善。
- 对照 [`BbqEntity.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/BbqEntity.java)：同一 `bbq` 实体，四角色 BBQ、蜂蜜芥末、酱油、甜洋葱；初期只BBQ，第二形态补齐4成员，所有权和领取槽持久，正确舞台不反复刷死掉的随员。75HP、0.27移速；原版10护甲、7基础攻击、24索敌和1击退以真实属性尝试设置，parrot兼容体不保证全部支持，实机待查。实际双电击角色持真实三叉戟，追随/近距攻击7、12tick/35%真实电击；BBQ只救其主人、结束变身后重置一次救助资格；甜洋葱基础支援跟随，真正拾回落地三叉戟下一步。用户原鸡贴图通过角色颜色与真实名称区分，使用现有渲染支持。
- 原版蓝魔最终死时不直接掉其装备，而按队员存活数量分配两把三叉戟及胸甲，蜂蜜/酱油本就携戟，缺项先交甜洋葱再BBQ，4/3成员时胸甲按源分配给甜洋葱/BBQ，否则原地掉落。实际标记逃离成员承载真实装备，逃离状态死亡会掉真实持物；最终未加载的旧成员失效、不会制造额外掉落；普通召唤鸡、原版蓝魔不凭空额外掉同一奖励。自然60–300游戏分钟撤退计时持久化、自然领取按实际撤离释放；原版倒计时仅已加载 tick，本适配使用世界游戏时间，未加载不强制推进区块。
- 真实 `electrify` 内容效果：原版[`ElectrifyMobEffect.java`](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/potion/ElectrifyMobEffect.java) amplifier≤1每tick 10%造成0.2原始伤害，>1每tick5原始伤害；本版使用确定性世界时间/实体ID抽样，并以每20tick有限停止导航近似原版30%冲击动画，正常伤害冷却交原生引擎。电击实体效果图标基于已授权蓝魔戟资源。

### 0.7.0-preview.18：三叉戟祭典的真实投射物
- 原源码 [BlueDemonTridentItem](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/item/BlueDemonTridentItem.java)、[BlueDemonTridentOnPlayerHandEvent](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/event/BlueDemonTridentOnPlayerHandEvent.java)、[BlueDemonThrownTridentEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/BlueDemonThrownTridentEntity.java)、[BbqEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/BbqEntity.java) 已逐项核查。只做独立 Rust 兼容实现。
- 原生 trident 的 Owner UUID、原生 item NBT、Motion/Rotation、pickup=0、inGround，去除副本的 Loyalty/Channeling 以杜绝原物品复制和破坏性原版雷；源三叉戟不移除手中物品，只消耗耐久。玩家与 NPC 真实投掷，80/10/10 普通/雷/爆分支；投掷 2.5 速度，原生命中兼容通过保存 owner UUID 归属 8 伤害及 15% 触电。固定引擎原生三叉戟不命中单人房主，加入真实运动段与玩家碰撞盒扫掠检测。原版 Java 专有投射物的爆炸及动画仍为适配，地形不破坏。
- 实际落地三叉戟 owner 50 半径、20 落地上限、全局128、1200tick兼容清理。原生不支持 projectile merge_nbt，重新投掷通过新实体成功后销毁旧实体的保守替换。源物品留存，无玩家可拾取的复制品。甜洋葱酱真实拾取/暂存模式/近身放置，死亡奖励主动清除临时物品。
- 玩家长按 10 tick 松开投掷（双持潜行副手）；双持点方块电场，潜行点方块雷击，双100则祭典。20 tick 延迟电场或再投，80 tick雷击；祭典 6/10/24/70 tick 分阶段。蓝魔阶段同样按 2 tick 抽样并调用原生祭典。电场中心半径2.5、各戟1.5、100tick/每10tick伤害4，重叠同主人限一次。共享持久冷却1200/6000。
- 雷暴露天每20 tick 5%吸引实际闪电，60–120 tick随机间隔；每次原生 EntityStruckByLightning 事件只给一件持戟2–4能量，100上限，满能量流光；双戟祭典后标记并按世界时间重置实际物品。两种语言提示。
- 80项本地测试、WASM 检查、725 JSON 静态检查；尚无 NCLR 实机验证。原版骨骼动画、胸甲充能/吸收与 Java 按键、实际三叉戟贴图及跨存档投射物还需设备验证。

### 0.7.0-preview.19 蓝恶魔胸甲
- [BlueDemonChestplateItem](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/item/BlueDemonChestplateItem.java)、[AVChestplateEvent](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/event/AVChestplateEvent.java) 和 [ServerboundActivateArmor](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/network/ServerboundActivateArmor.java)：源胸甲30防御、2韧性、775耐久、9附魔能力；按真实受伤伤害向上取整至少1充能、上限100，激活600tick消耗所有充能，受击20%触电II(amp2)、其后40%触电I(amp1)，其余无触电。
- 移除旧三次受击免费抗性/再生近似。真胸甲组件保存充能、激活余时和绑定穿戴者，旧胸甲移出穿戴槽时清理 buff；中文/英文显示充能和余时、满/激活流光。NCLR以满能量后重新潜行代替源装备激活键。
- 激活时每2 tick检查±2.5格盒内实际属于玩家的已落地原生三叉戟；成功销毁后治疗2HP（无复制品）。粒子轨迹代替原版缓慢吸收动画：固定引擎原生 trident_taken 即使 pickup=Disallowed，只要 noPhysics 且 owner 匹配也可进入拾取；不能启用 noPhysics 模仿回收飞行，否则可能复制物品。源码的回收源动画与伤害按帧状态尚未实际运行验证。

### 0.7.0-preview.20 蓝魔战斗套路与附魔床救命
- [RigAnimationSpecs](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/rig/RigAnimationSpecs.java)、[RigCombatProfiles](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/rig/RigCombatProfiles.java)、[BlueDemonThunderBeamEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/BlueDemonThunderBeamEntity.java) 与 CommonGoals 已核查。蓝魔初形态6套近战、多段命中窗口，7套投戟/雷束动作、两套100tick大招；三阶段传奇剑5种普攻、三种特技、两种剑大招及雷电场，600–899 tick战斗换武器。伤害实际基于持有武器属性，原版特殊/终结概率15%作为适配选择基线，远处选择真实投掷而不空挥。移动端仍采用独立有限动作与简化位移/碰撞窗口，不直接搬 Java 骨骼资产。
- 蓝魔源10tick/6伤害/7.5格雷束，真实碰撞截断和目标碰撞盒检测，施加60tick触电。带剑终结技第10tick开始六圈扩展，每2tick一圈、2伤害和击退（粒子替代破碎地形方块，保护存档）。施法/投掷、双手、雷束、变身、死亡视觉通过独立客户端姿态同步；大招相应无敌窗口及负面效果拒绝，掉虚空/管理员 kill 正常。
- 行动锁和 UUID 检查避免同一蓝魔在原生 AI 与脚本动作同时伤害；卸载/读档取消未完成动作而不永久锁 NoAI；大招与阶段转换交接保留阶段 NoAI。变身后400/450/500/550 tick 调用真实三叉戟电场、590tick装备、200tick末次死亡阶段按源概率闪电。真实祭典批量生成在6–10tick分三次，最多8支/次，全局每 tick 16支生成尝试、总128，避免大量瞬时生成；原版实际一次性20支。
- 修复落地戟超出源主人的50格半箱自动清理，以及源命中后的实际弹回速度、持久首次命中/特效标记和正确原生伤害归属，避免区块重载重复伤害。
- 此前源附魔床标记未核对到实际死亡事件。本轮找到 [EnchantBedDeathEvent](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/event/EnchantBedDeathEvent.java)：玩家付经验获得的真实效果，在有攻击者造成死亡时取消死亡、设20生命、返回本维度重生点上方并清除效果，仅一次；未加载目标由原生传送处理、加载阻塞格做安全搜索，命令杀死和虚空不豁免。旧一次性标记迁移清除，避免两次复活，保留原版图腾逻辑而不复制 Java 额外删图腾代码。

### 0.7.0-preview.21 三位主角的不死图腾转阶段
- [SteveEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/SteveEntity.java)、[AlexEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/AlexEntity.java)、[ChrisEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/ChrisEntity.java) 和 [TotemUsingEvent](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/event/TotemUsingEvent.java) 明确三位50血、0.35速度、1击退抗性、单次伤害15%上限（7.5），初阶段低于等于20生命装备真实不死图腾；若尚无图腾且致命，原版将血量留1等图腾装备。命令kill/虚空绕过上限和保护。
- 使用原生 living_use_totem 事件验证消费后才安排真实满血恢复；Steve副手锋利5/亡灵杀手5钻石剑，10/20tick依次附魔压缩钻石头盔及胸甲；Alex双手雷霆钻石刃（锋利5、火焰附加2、击退2、耐久5）；Chris副手击退5锋利5耐久5钻石剑，原初装备补足源钻石剑、头盔、胸甲及靴子。持久转阶段标记防止无限图腾、读档继续未完成换装。
- 原来副手弓进入真实备用弓 custody journal；换下的普通真实物品按原栈归还地面，临时钩枪只恢复原先记录的槽位物品，不发放临时复制品。图腾已装备但后续遭外部改动不反复凭空补给。转阶段前恢复已有弓箭切换记录，异常保护不无限锁住 NPC。

### 0.7.0-preview.22 HIM附身遗体、真实效果与延迟战利品
- [HerobrineMobEffect](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/potion/HerobrineMobEffect.java)、[InfectedPlayerNpcEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/InfectedPlayerNpcEntity.java)、[InfectedChrisEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/InfectedChrisEntity.java)、[HerobrineCloneEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/HerobrineCloneEntity.java)、[HerobrineUtil](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/util/HerobrineUtil.java) 对齐实际六类源死亡释放：Null、暗影本体、普通/暗影分身、低级两种、HIM7。普通分身20%释放被附身Chris，其余真实被附身NPC，10生命、0.26速度、NoAI、阻止村民模板交易，真实负面Herobrine效果每tick5%概率0.5–1.5伤害，玩家额外0.1饥饿消耗；遗体死前可被攻击、自然伤害后掉落源战利品。只使用用户已提供的死亡皮肤与粒子替代原版专有效果，不声称完整原版感染动作。
- 正常克隆/低影/低普等原版转移护甲的类型将实际装备移交遗体：确认新槽成功后清除原槽；失败不允许遗体副本掉落。记录护甲归属、奖励标记防止重复死亡或重载复制战利品。Null/Shadow/HIM7的装备仍按原有实际掉落处理，源附加奖励改由遗体掉落；生成限制时才直接返来源奖励避免消失。世界 mob_drops 规则有效。原版被附身Chris专属床岩武器与附魔珍珠尚未实现，暂时分别用现有黑曜石武器、普通末影珍珠兼容，未注册的影曜石物品用原版黑曜石。源附魔书5–9级使用8种非诅咒可用原版附魔池，尚未扩至完整注册池。

### 0.7.0-preview.23 补齐附魔末影珍珠、基岩武器
- [EnchantedEnderPearlItem](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/item/EnchantedEnderPearlItem.java) 与 [EnchantedEnderPearlEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/EnchantedEnderPearlEntity.java)：源单个物品100耐久、弓形使用姿势、任意蓄力松手2.6速度投射物、只扣1耐久、20tick冷却、自身无伤害真实传送。NCLR使用可注册的0伤害雪团模板投射物，而非会消耗物品/造成摔伤的原版珍珠；UUID绑定、同维度、有效玩家、120格安全半径及目标安全地面检查后传送。找到不到安全落点时取消传送而非穿墙卡方块。源专有模型/贴图本地未获，使用原版珍珠图标+常驻流光，真实物品注册及创造栏、HIM遗体奖励现直接使用该物品。
- [BedrockWeaponItem](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/item/BedrockWeaponItem.java)、[ArmorUtil](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/util/ArmorUtil.java)：源基岩武器3000耐久、基础伤害修饰3、攻速修饰0.5、无附魔台附魔能力，火抗、基岩修理、速度30及主要工具类别正确掉落。成功命中后用原生 LivingRef.hurt_and_break 让目标实际装备的各件护甲承受同一次随机1–2耐久损伤，遵守耐久/破坏/耐久附魔机制。ItemPart原生只覆盖玩家对怪物，补成功的玩家对玩家和NPC攻击伤害快照路径，避免同一击重复扣耐久。基岩仍按原版不可破坏；本地未有源贴图用原版基岩块模型。不加入无来源的生存配方，沿原有被附身Chris和HIM遗体奖励获取。

### 0.7.0-preview.24 精英战败阶段、AV Warden与剑士组件
- 五个原版精英（末影战刃、死神、恶魔电压剑、黑曜石重锤、末影盾）的实际终末死亡，参考各自实体的 die、[EliteHerobrineKnockedEntity](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/EliteHerobrineKnockedEntity.java) 和 [AvWarden](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/entity/AvWarden.java)。实际生成20生命倒地精英，普通伤害每次1、三名前方低影守卫随 owner 死亡/撤离清除、Greg原入侵关系继承追踪并优先保护倒地者。仅保留安全地面召唤、限制八组，原 Java 清除建筑的爆炸不复刻。
- 1200已加载 tick 后实际独立 AV Warden（固定SDK不支持warden模板，兼容zombie模板+独立sculk轮廓体型/姿态；500生命、20护甲、30攻击、0.26移速、24追踪）出现并只定位绑定的倒地者；原版除管理员kill/虚空外免伤。四套源攻击系列按 [SpecialAnimationSpecs](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/java/com/pla/annoyingvillagers/specialanimation/SpecialAnimationSpecs.java) 帧→tick表、20/30/50/20权重，累计10次真实食用状态后消除倒地精英、不发奖励，Warden掘地101tick后撤离。只在mob_griefing启用时把附近最多16个基础天然块改成sculk/催发体，避免破坏容器或不可破坏方块；源原版全范围清场、Warden专用骨骼/开胸动画仍为兼容实现，不做无界建筑破坏。
- 实际签名主武器先从原死者转到被击倒者的非掉落槽位，手动完成倒地阶段才实际掉出整件和源书/普通资源；失败回退明确防重复掉落。源剑士则在倒地时实际掉出3碎片1剑刃，手动终结才掉剑柄；按原作者 [合成配方](https://github.com/PlaIsMe/AnnoyingLib/blob/annoyingvillagers-26.1.2/src/main/resources/data/annoyingvillagers/recipes/demoniac_voltage_reaver.json) 4+1 件拼成完整武器。三个新部件图标临时采用原版材料，不声称原贴图。
- 本轮源动作主要针对被绑定的AV Warden，原版独立未绑定Warden攻击/超音波完整特技尚缺。中间守卫源钻石爪和精英黑曜石仍未注册，暂用钻石矛/现有黑曜石物品；原版影曜石道具暂以普通黑曜石替代，避免临时方块变成可滥用的无限资源。

### 0.7.0-preview.25 村民社会
- 根据 Java VillagerHeadSetEvent、VillagerScoutEntity、VillagerScoutCaptainEntity 的真实逻辑实现动态村民伪装、原生坐骑和装备变体；空主手潜行右键可切换模式，200 tick 冷却。村侦20HP/铁剑、队长20HP/钻石剑，50%弓装备，条件式盾牌/珍珠。五种原生动物30%初始骑乘；脚本寻路由坐骑执行且只关联实际主人。
- 队长死亡真实黑色苦力怕烟花物品并有11%概率发射400 tick 延迟增援；保留安全落点、上限和规则。无实际客户端验证，不宣称完整 Java 模型动作。

### 0.7.0-preview.26 玩家武器
- Herobrine 末影之眼 300耐久、附魔光泽，不再消耗普通末影眼；主手20次固定弹幕、每tick两发和全局预算，10耐久/60秒冷却；副手三个真实悬浮短柱，10tick后发射，5耐久/10秒冷却。与原版5发/tick有明确移动端适配差异，跨维度/离线清理，无效落点不上墙。
- 毁灭之眼 250耐久和真正原生格挡组件、属主唯一 Golem Arms 非AI机关实体，真实主手保持、无重力、无物理碰撞、随主人移动，换手/掉线/死亡清理。攻击事件选择三连击/跑击/空击，按照原版窗口对玩家明确选中的合法目标施加实际12伤害、成功攻击损耗耐久；持盾时使用原生绕过盾/穿透判定。兼容三臂模型为独立本地几何，不是 Java Rig 导入。

### 0.7.0-preview.27 NPC 背包
- 原版 InventoryViewer 6个装备槽 + 27格持久 NPC 背包及实际玩家物品栏，SDK 原生实体装备/AttachedItems 事务存储。14种普通NPC支持，禁止把阶段 Boss、分身武器等临时实体当作可转移仓库。真实落地物品、原有普通/附魔箭以及备用弓都使用真实所有权；旧箭袋用持久迁移标记防重复，迁移失败保留旧数据；源装备写入通过 ItemPlace::Equipment 而非不受事务保护的直接写装备。
- 距离、死亡、卸载、同一NPC并发菜单、空菜单绑定失败均限制；查看期间停止脚本攻击与换弓，不清除原有存档内容。NPC 死亡按游戏规则释放真实背包物品，装备归属仍进入实际死亡掉落协调。

### 0.7.0-preview.28 服从与黑火
- 真实 DNAx 服从效果与源允许种类限制，移除旧版任意 Mob 控制漏洞。源普通/双持攻击和主动技能触发100/200tick，持久属主UUID标签只在真实效果存在时生效，死亡/跨维度/效果结束恢复普通目标决策。不改写外部队伍。
- 黑火真实实体和两种模式：普通右键为源投射物，潜行右键为原版存在的跟剑实体模式的移动端控制映射。真实时间窗、魔法伤害、燃烧与击退，本地烟雾/灵魂火粒子替代原版专有粒子；不穿实墙、不破坏地形。真实实体挂载归属、到期限清理，不掉落或产生额外战利品。
- 修复普通NPC目标判定对受控同伴的友军识别；机关臂及黑火等独立临时实体不再被NPC当作有效战斗目标。

### 0.7.0-preview.29 武器体系
- 根据45个源类补齐实际材质/耐久、攻击属性、附魔值、修复物品与31份原版配方，独立32px像素素材生成器存于 tools/generate_arsenal.py，源统计与配方可核验。源军刀/匕首配方重叠，军刀加燧石作为明确兼容调整。
- 钻石爪交互清除目标效果、冲击剑主动击退和50tick击倒、引力剑真实武器物品吸引与14–34tick弧线、接触真实伤害并保留实际武器组件，三材质勾剑50%条件缴械与45秒冷却。尊重源黑名单、禁止自动夺取其他玩家武器、限额与不穿实墙适配；不从复制的展示实体制造武器。
- RigStun 普通NPC源受击21/19/17tick与第四次78tick倒地、源50tick超级击退与真实短时NoAI、17tick落地、30%已关联玩家真实暴击、重载/关服复原。主角、Boss阶段尚不强行冻结，部分源长期霸体与苏醒逃脱不等同。

### 0.7.0-preview.30 末影神盾
- 修复原盾仅原版盾模板的状态；1561耐久、火抗物品、7攻击修饰/-2.8攻速，原生实际格挡伤害充能，100自动进入1200tick第二形态，依据真实盾的持久身份及实际手部槽处理，不给另一块盾凭空充能。
- 真实五连冲击、单发独立100耐久投射物与源速度、基础伤害、击退、6命中穿透上限、100tick生命周期；近地3.5格真实源震荡公式，源裂纹客户端演出用非破坏性的原生粒子环替代。实际 projectile template 是SDK支持的snowball，穿透通过明确命中记录/位置推进兼容，不宣称完全等同Java箭矢判定。

### 0.7.0-preview.31 玩家末影屠龙镰
- 原版参数：1561耐久/7攻击修饰/-2.3速度/2附魔值/精英曜石修复及耐火。实际唯一玩家属主龙5分钟、2分钟回收、召唤和命令每次1耐久；镰刀及玩家持久绑定、死亡/switch away/卸载保守回收。
- 移动端潜行右键召唤/召回，点击龙进行实际乘骑，源共享10秒命令冷却，右键陨石、攻击触发100tick雷息、低头右键降落。远程客户端真实输入旗标、仅本机视角巡航兼容，避免进实墙与未加载坐标。复用原三龙真实身体和视觉渲染，独立玩家属主、友军及独立状态不干扰 Greg/HIM/死神体系。玩家拥有龙的攻击归属实际生效，不生成虚假物品。

### 0.7.0-preview.32 地陷、真空斩与末影火
- 原版地陷真实 MobEffect 的移动速度属性、持久安全地面锚定、双倍实际伤害、锤击概率击飞与60tick真实撞击伤害，末影珍珠解除。普通重锤右击15秒、潜行右击原16格四环60秒，源强化参数。
- 真空斩 source named entity：36tick、1.6速、24°下倾、8.5×8.5实际方向切面、按UUID单命中、源10基础伤害/锋利/火焰击退、落地9格横切。复用用户提供的真空斩白色透明贴图。实墙碰撞截断且不破坏原方块，50%合规空格真实末影火使用mob_griefing门禁。
- 真末影火同名非固体方块、自行按年龄计划熄灭、雨天概率、8秒燃烧及3伤接触；无可拾取假方块。原版 fracture_block 表现为客户端局部裂纹，当前用不会影响玩家地形的兼容粒子表现。

### 0.7.0-preview.33 基岩/网易公开玩法启发扩展
- 依据公开 [B站作者更新介绍](https://www.bilibili.com/video/BV1xm421G7yZ/) 和 [MineBBS 介绍](https://www.minebbs.com/resources/v.6240/) 独立适配铜合金（铜+金）、铜合金剑与四件套、精炼金剑及精炼铁胸甲/护腿/靴子，共十种实际注册物品与配方、属性及修复材料。数值为独立移动端平衡，不声称是网易原版精确参数。
- 中期真实铜甲/精铁侦察兵，与原金甲Java侦察兵同时出现；战斧铁傀儡145血量/12基础护甲/17手动攻击，后期少量巡逻，实际战斧持有渲染，不覆盖原铁傀儡。各自生成蛋、模型、中文英文。
- 红信号绿村骑小队第二个位置为实际32血弓兵，有限箭袋和原生弓箭射击。弓兵降至1/4血量后，主手拴绳潜行交互可俘虏（消耗一根，暂停射箭和AI，保存属主）。俘虏只向属主开放：1绿宝石换8箭、潜行3绿宝石换4附魔箭，SDK真实事务一次支付和入包，满包时完整回滚。空手潜行释放恢复原阵营；非属主无法操作。不伪造原版商人UI，手机以实际实体交互和动作栏说明代替；具体价格、俘虏阈值是独立适配。

### 0.7.0-preview.34 原版 Null 黑洞与真实雷电领域
- Java 3.0.7 NULL_ATTACK5 的60tick蓄力、30tick实体释放与22–38tick近战窗口（1.5倍率、危险免伤）已接入；用明确蓄力姿态/粒子及限额的概率冷却，原版其他究极技不冒充已完成。实际黑洞同名实体140tick、6格吸引范围、0.075基础吸力、近中心2魔法伤、实体/物品实际速度上限1.15/1.35，物品不复制、不拾取、不破坏方块。因固定 SDK 客户端限制以独立引力光环纹理代替原复杂渲染。
- 雷钻刃已从临时坐标任务迁移真实 electric_phase 实体，使用源20tick跟剑、1格半宽、1/7/14tick脉冲施加20tick真实Electrify，15秒冷却及1耐久，修复材料压缩钻石和附魔光效。
- 蓝魔/玩家双三叉戟雷电领域迁移真实 electric_area 实体，100tick寿命与每10tick（含首次）真实Electrify等级2持续12tick及速度清零，源默认区域半宽1.5，已有中心2.5格区域保留为兼容。多个重叠区同属主去重，临时实体真实属主/世界时钟、卸载与重载清理、穿墙保护/总预算，不再只扣4点魔法伤。

### 0.7.0-preview.35 传送器与真实连接传送门
- 源 TransporterFragmentItem 玩家携带的是300耐久、史诗、耐火、不可叠放的实际碎片（旧版错误原生末影珍珠模板已纠正）。右击地面/实体或32格视线在碎片实际 custom_data 保存同维度位置；潜行点击方块清除；潜行对空气右击为移动端原长按特殊键映射，40tick准备、成功消耗10耐久。实际 SDK 传送验证边界、加载、碰撞、液体和安全支撑，原地/目标粒子演出取代危险地下穿模。周围5格非玩家普通生物保持相对位置尽可能安全搬运，排除其他玩家、Boss、临时体与骑乘；没有强制加载区块。
- 副手右击地面/空气生成同名实际 portal，最多6个、每次1耐久、20tick物品冷却；每两个真实UUID双向连接，单未配对门不传送。200tick寿命、30tick连续传送冷却、2.2×2.2真实检测及原版动量/yaw变换；已有地形绝不被覆盖。禁止把玩家或实体送进不安全出口，维度切换/主人离开及失效链接安全清理。采用独立紫色动态门环平面和原生传送粒子。
- Greg/传送分身从旧的短距瞬移改为实际支援门户。按原版20–40/45秒范围的有界冷却，为远离敌人的分身（12格）生成靠近敌人的门户，低血盟友生成逃生门；检测真实来袭箭矢并生成入口和反向出口，保留原箭矢物品与属主。固定移动端扫描仅在玩家附近28格范围，源48/72格超远支援与复杂危险反应/多门群组仍是兼容近似。

### 0.7.0-preview.36 魔电掠夺者与蛇刃链
- Java DemoniacVoltageReaverItem 实际1561耐久、6攻击修饰、-3攻速、4附魔值、精英曜石修复。潜行主手右击觉醒30秒，实际同一件物品NBT持久记录600tick窗口与随后的1200tick恢复，觉醒/成功主动技能每次损耗1耐久；切换另一件武器或卸载结束链，恢复期不能重新觉醒。手机主动攻击键映射：醒后攻击实际实体为蛇刃连锁，正常右击为五段环卫。未醒仍为普通近战。
- 源 SnakeBladeEntity 同名实际分段实体，5tick伸出与5tick逐段回收，10–15随机魔法基伤+锋利，3tick命中后连锁间隔，初始16格寻找实体、后续12格、最多5段。真实连接的同阵营传送门可成为64格内链入口，实际从对应出口继续并优先14格附近敌人，最多24段；同一实体UUID及门对不反复命中连接。真实目标、视线、加载、玩家世界状态验证及总预算，无假复制武器、无穿墙或地形修改。
- 右击环卫按源四方向加第五段环绕，实际2格范围半伤害与击退、每5tick脉冲、同一重叠目标去重。剑士HIM第二形态实际使用蛇刃/环卫而非旧版箭矢替代。使用原生实体角度和同步Scale的独立连杆像素材质渲染；超过16格的长链显示长度受固定SDK scale上限，原版专属骨骼动画/门户群组序与客户端精细模型仍非一比一。

### 0.7.0-preview.37 钻石投枪、俘虏标识与附身遗体
- 原版 DiamondBoltItem 并非可堆叠箭材料，而是1561耐久、5.4攻击修饰、-2.6攻速、21附魔值、钻石修复的可投掷长枪。固定引擎的真三叉戟 native entity 等价实现10tick蓄力松手、2.5速度、8基伤及引雷/忠诚回收；实际同一件武器的完整NBT、耐久+1随投掷转入真实实体，生存以SDK事务取出1件而不是额外复制，拒绝异常旧版多件堆叠。创造仅创造可拾取；激流仅水/雨中真实推进及20tick/8伤接触窗口，源自旋骨骼表现待iOS验证。该实体使用原生同机制替代，非单独虚假的diamond_bolt_projectile注册。
- 真实隐藏中性 Captive MobEffect 补齐，已有绿村骑俘虏存档加载后自动补效果，释放同时移除。原版自身Captive类仅隐藏标记，俘虏交互仍为先前明确的基岩启发独立设计。
- ArmoredHerobrineEntity 真实死亡时按原版生成10血的 infected_the_most_moist_burrit0 遗体，NoAI、真实HEROBRINE效果和破损钻甲/头盔、14件原版死亡战利品在遗体实际死亡后一次发放（重复剑分开生成）。只使用已有Steve遗体皮肤作为移动端替代，未擅自获取专有角色纹理。

### 0.7.0-preview.38 大地斧、实体地墙与暗影曜石剑
- 大地斧使用源5×4、前方2格墙、10tick升起和每层/横向错位延迟（3/2tick）、60秒冷却及1耐久；每一个真实 rising_wall_block 升起后在玩家有建造权限、安全无液体无实体的空格内转为实际土/沙/砂砾方块。不会覆盖原有方块。移动端潜行右击按源16tick升起、2.25格高度、200tick漂浮/10秒冷却生成可攻击的 floating_look_block；攻击实际体发射1.85速、1.5伤及击退的真实 block_projectile。为避免存档方块丢失/重复，浮起的是不可回收的原块视觉实体，不移除、掉落或另放原地形。大地斧源下界合金锭修复已补。
- 暗影曜石剑原普通右击三次（第10/17/28tick）地面演出及每次8个真实临时长柱防御、30秒冷却、1耐久，潜行右击10秒冷却、12tick后真实中柱飞弹2速/2伤/1耐久，碰到安全空格尝试放实际临时柱。原地裂演出不强行扣伤、不永久毁地。3000耐久、6攻击修饰、-2.5攻速及20tick直形状态随真实物品保留/到期清除；原专属直刃模型、专门禁止附魔/修复的Java规则仍有模板差异。

### 0.7.0-preview.39 传奇之剑真震荡与原版武器数值复核
- LegendarySwordItem 源普通右击实际5格近战+六圈地面震荡，每圈间隔2tick，冷却30秒；潜行右击映射源特殊键，真实物品自定义数据记录30秒觉醒与120秒恢复，有实际原版黄色剑光模型、5种源Buff和50%攻速修饰，物品在背包/副手也依据原版继续生效，丢弃/过期清除自身攻速修饰。旧玩家内存计时与误重置模型已经移除；普通真实攻击按源1–4点防具损耗。
- 源 ShockWaveBlockEntity 同名实际弹起地块，每个10tick寿命、0.04重力、0.98阻力、最多露出地面1/3格、2伤/0.6击退/0.15抬升；对普通生物实际击倒、对玩家40tick反胃/减速；移动端相邻地块同属主去重和48次命中预算。暴怒Steve使用真实40tick原版究极技窗口，第10tick开始六圈。地块仅为非掉落的真实震荡体，不破坏原地。
- 逐一核对68个源码 LegacyTier 武器数值和修复材料。真实黑曜石/暗影黑曜石武器3000耐久、5攻击修饰、+0.5攻速；无附魔及无修复的源武器以SDK明确移除原模板对应组件，不再保留伪附魔/修复。原传奇之剑正确压缩钻石修复与耐火。105件明确声明实际攻击属性的装备不再重复叠加旧移动端补偿1–2伤；8件原生护甲属性同样不重复加旧补偿。新增独立可复现的源数值/注册/重复属性校验器。

### 0.7.0-preview.40 原版37件护甲精确属性与限制
- 按14个 Java 原始护甲类的材料定义核对全部37件原版真实护甲的耐久、护甲值、韧性、击退抗性、附魔、修复列表，完整写入原生组件而非全局临时加防。旧本地额外经典金头盔使用相同已知材料参数，明确不是额外原版注册。原钻甲HIM 16头盔/24胸甲、蓝魔30胸甲、压缩钻石、红宝石、绿宝石、侦察及四村骑的实际数值生效；原无修复/附魔的组件明确移除。
- 原5个 NPC专用 helmet_fix 是不具护甲属性的视觉占位，玩家获得后实际转换为同材质原盔，随机源耐久损坏1/3至3/4；保留已有玩家名称、附魔、Lore、自定义数据等，不复制装备或洗掉内容。蓝魔胸甲及HIM钻甲允许的装备槽限制真实执行：先事务搬入玩家自身背包，背包满整个撤装回滚并提示，不把其他装备随意丢地。绿宝石任一护甲件按源实际跳跃提升II，持续100tick。
- 移除旧版通用全套假Buff、假护甲反伤、无来源盾牌额外1防和蓝魔常驻+8%速度等数值补偿，专属胸甲充能、原传奇觉醒和其他具明确来源的能力保持。45件真实原生护甲属性不再重复加旧全局护甲/韧性。工具独立复核37护甲＋68武器，避免静态文件正确却运行数值重复叠加。

### 0.7.0-preview.41 基岩公开更新中的附魔变体与彩蛋
- 独立追加具体的附魔蓝村骑（68血、强化有限附魔弓、机动及近战）、附魔铁傀儡（132血、电击护卫），与Java原蓝村骑/铁傀儡保持独立注册并在后期少量遇到。
- 对照公开V1.2.97介绍的四个彩蛋角色，实际注册灾厄魔术师、纵火者、护航者、暴风傀儡。魔术师有预警魔法和减速、纵火者有预警实际燃烧而不纵火地形、护航者有原生盾格挡与近战、暴风傀儡有预警风暴范围伤害及击飞。以上具体属性/动作均独立平衡设计，作者公开介绍未给出准确代码或数值；仅通过创造栏生成蛋加入，不擅自改变原版村庄袭击的默认生成。
- 新增独立像素魔术师/纵火者/护航者皮肤、附魔与暴风傀儡变色演出和6个刷怪蛋。实际阵营、移动导航、原生装备、有限施法预算、真实效果与墙体/友军规则。无额外专有资源下载。
- 项目覆盖总结、首轮iOS实机清单及可独立生成版本的 build_candidate.py 已整理。原始版本清单与候选隔离；防止旧HMOD误当本次包。后续先进行实际设备验证，避免脱离运行反馈继续堆内容。

## 0.7.0-preview.42 原动画角色扩展

在 preview.41 完整代码基础上增加9个有独立战斗行为的动画角色及9个生成蛋；参见 [ANIMATION_CAST_ZH.md](ANIMATION_CAST_ZH.md)。实际本地注册总数260物品、89实体，1058 JSON。新增独立阵营、限量带到期标签召唤、河豚实际尺度和范围身体撞击、Notch裁决、Boop安全闪避、Dinnerbone祝福和村王号令。原有Java注册未改变。

## 0.7.0-preview.43 动画主线角色补充

根据官方第36集和第28集，新增实体303（心相导师/防御）、作者MrFudgeMonkeyz（箱子战斗及Boop同伴）、格雷夫（反抗军突袭）。独立行为与原动画角色同框，所有动画角色阻止底层村民无关交易界面。263物品、92实体、1070 JSON；原有Java注册保持不变。

## 0.7.0-preview.44 芥末多种傀儡作战

根据原动画第30集两攻一防编队，新增四种芥末专属傀儡，保留旧改良傀儡。持续UUID槽位、召唤限制、冷却、护卫、火焰、电击和低血重装替补见 [MUSTARD_SQUAD_ZH.md](MUSTARD_SQUAD_ZH.md)。267物品、96实体，1086份JSON。

## 0.7.0-preview.45 战斗格挡、装备与补给

新增统一格挡（原生武器格挡能力+NPC伤害事件减免），新增战斗姿态手册保留原主动技能。战斗补给持久背包一次性初始化，NPC有限苹果/珍珠消耗；实际装备附魔、掉落低耐久，保留独占装备转移。268物品、96实体、1090份JSON。见 [COMBAT_GUARD_LOOT_ZH.md](COMBAT_GUARD_LOOT_ZH.md)。

### Preview.49 checkpoint: normal-attack recovery
The original author documents a recovery opening after three normal attacks (https://modrinth.com/mod/annoying-villagers). Previously our UUID-bound manual melee timer counted three strikes but did not create an opening except Steve's finisher. Manual fighters now pause after every third admitted melee attack, including tactical leaping/normal attacks, for the usual cooldown plus a bounded extra half-delay (8–24 ticks, independent adaptation; original does not specify one universal duration). Boss special/state transitions remain protected; native autonomous melee attack cycles and special animations are not claimed complete. Timer state resets on world start/stop, per-UUID and bounded. Five isolated Rust cadence tests passed. Actual official SDK/HMOD verification pending at this checkpoint.
- Verified preview.49 actual NCLR V2.2.1 production WASM build/check, three stdlibs, linker/API/init/registration; 126/126 full native Rust tests compiled against the same previously built actual SDK `mod_api` rlib (direct rustc test avoids redoing SDK codegen), 96 entity rows, 274 model definitions, 1090 JSON, all 1462 packaged assets/data bytes, CRC, ID and WASM SHA512. HMOD SHA256 `e5d0f4afb2ea5a7292af88b856de1b62131f1a281fa5e5ea5773188762fcc546`. Device combat feel remains untested.

### preview.52 active weapon routing and world-rendered skill effects
The native shield action previously intercepted the mod weapons' right-click active abilities before the source handlers. Active main-hand weapons now cast normally; placing the existing combat stance manual in the offhand selects guard for those weapons. Plain weapons still guard by default. Cooldown/invalid casts no longer fall through into shield animation. Thunder Diamond Blade reaches the preexisting original ElectricPhase handler. Distinct bounded, depth-tested world-ribbon/crescent, ground rings, glowing vortex, zigzag electric beams, dark fire and serpent motion effects are emitted ONLY after a server cast starts its cooldown; NPC legendary rings emit when admitted, real black-fire entities and moving vacuum slices have their own layered visual meshes. Effects are visual-only; server hit logic remains the existing source-based implementation.

### preview.53 source-timed NPC normal attack chains and flinch
RigAnimationSpecs/RigCombatProfiles (Java 3.0.7 d9aadbfe) supply 18 actual normal weapon-profile sequences with source duration and attack-window timing; the source RigAnimatedMeleeAttackGoal allows three normal swings per chain, advancing at previous contact-window end for the first two and finishing the third animation. The NCLR scheduler independently checks each tick for live same-level target, weapon signature, reach and block line-of-sight, and permits one contact attempt per source window. Separate right/left/both arm animation phases, original timing, per-weapon reach, ordinary and elite humanoids including most HIM forms; existing dedicated Null/Blue/Reaper/Warden/go lem controllers remain independent. Native mob attack damage during a controlled rig swing is suppressed except the server's exact authorized target contact. Procedural bone-pose reconstruction is a platform adaptation, not copied original full skeletal keyframes.
Three actual direct melee health-damage contacts by the same attacker within 40 ticks cause an 8-tick ordinary humanoid flinch and 30-tick recovery protection. Flinch interrupts a running combo but does not seize already scripted no-AI transformations or make bosses permanently stunlocked. A player hit repeatedly by mod NPCs briefly slows, releases item use and cannot attack or activate the existing weapon skill; unrelated vanilla PvP is unaffected. No independent skill key.

### preview.60 HookGun source entity-hit item modes

HookUtil (Java 3.0.7 d9aadbfe) supplies the actual entity interactions: snowball extinguishes and Slowness II for 100 ticks; water bucket extinguishes a burning target (excluding end-fire contact) and becomes a bucket; fire charge / flint and steel ignite for 160 ticks; shield hits for 15 thrown damage. Real bound stack is transferred from inventory and consumption/durability updates the actual gun, with the exact launch token checked before effect. Refused native damage/fire updates restore the prior binding. Only supported types are accepted, creative mode is exempt from costs, and hostile modes do not harm allies. No independent key. Non-pickaxe hooks use 80-tick flight and return on collision without anchoring. Block interaction, remote weapons, armor, food, potions, and eggs remain to port. Source shield sound is approximated by the existing blade-hit sound; visuals retain the NCLR rope representation.

### preview.61 HookGun melee weapon binding

Original HookUtil calculates projectile weapon damage starting at 1, applying actual main-hand attack attributes in source order (add_value, add_multiplied_base, add_multiplied_total) and enchantment bonuses. The port reads effective host components, including modded native weapon/tool stacks, and applies sharpness, smite/bane target tags, fire aspect, knockback and bane slowdown only after accepted real thrown damage. Bound stack durability accounts for unbreaking and preserves non-damageable weapons; failed damage rolls back the real binding. Existing pickaxe grapple takes precedence. No new key or new registry ID.

### preview.62 HookGun wearable armor and food

Original HookUtil food gives nutrition health (or magic damage to targets in inverted_healing_and_harm), then applies the actual loaded stack's on-consume effects through the native LivingRef API; no hand-built potion approximation. Armor binds actual wearables (helmet/chestplate/leggings/boots), equips one into an empty slot only, is denied for scripted/blacklisted boss and weapon entities, and transfers the real stack without cloning in survival. Mark the mob's equipped slot for source 100% drop chance where the native equipment-drop hook is invoked, leaving existing special death rules and player inventory behavior intact. Invalid equip restores binding. No new key.

### preview.63 HookGun eggs and native entity spawning

HookUtil's actual egg interaction uses 1/8 chance of hatching, with a conditional 1/32 chance of four chicks rather than one; the port spawns native chickens with baby state. Real egg item is consumed even when nothing hatches. Bound spawn eggs resolve their actual entity_data ID (or matching vanilla spawn-egg ID), require the region to be loaded and player may_build/may_interact/may_use_item_at, use the native collision face or living target block and entity dimensions, and consume only if native spawning succeeds. Arbitrary extended entity_data that cannot be applied is refused, keeping the source stack intact. Existing world content and IDs are untouched.

### preview.64 HookGun actual flying item presentation

The hook projectile's native collision registration remains unchanged. Its item presentation is now a real ItemStack renderer keyed by the native projectile's network ID in the bounded per-hand rope message (decoder also understands the old message without an ID). It uses the engine's interpolated yaw, pitch, age and item model, with sharp-tool alignment, shield facing and ordinary non-block spin. Does not redraw new textures or display every item as the fixed internal pickaxe ammo. Rope and returning/anchored model stay separately depth-tested. Rendering follows native motion but still needs device-level visual validation.

### preview.65 HookGun source bone meal, shears and simple full blocks

Use the native bone-meal operation on the hit block and consume only when growth succeeds. Use the native mob shear operation for eligible mobs, or for leaves the single native block loot/break path with the real shears and owner as breaker. Wear honors unbreaking and rolls the binding back on refusal. Stable vanilla full building blocks can be bound and placed with the source hit face in the hit replaceable block or adjacent position. Respect actual player permissions, loaded world, empty fluids, replaceability, no block entities and no entity obstruction; write using the actual native player placement and original material sound, consume only on success. Complex/multi-block/falling blocks remain excluded rather than unsafe partial placement.

### preview.66 HookGun source potion effects (native test checkpoint)

The original HookUtil applies each effect at full potency rather than a splash radius. The port reads the actual bound potion_contents, the installed NCLR 26.3 registry's 46 vanilla brewing facts, and custom_effects with their flags. Real native timed effects, instant healing and harm with inverted-healing entity tags, and player saturation execute at source potency; unsupported unknown base potion IDs are refused rather than guessed. The real bound item is consumed on a valid target. 160 native tests passed. Formal distribution combined with the next checkpoint.

### preview.67 HookGun source bucket and block ignition

Empty buckets clip real source fluids along the projectile segment, while standard filled buckets and allowed bucketable creatures use the engine's scoped native in-game item action on a temporary actor. Actual launching player must have build, position and item permissions. The survival binding is moved out before native use; resulting actual held/other stacks are returned rather than inventing an empty or filled bucket, preserving captured entity NBT, and refusing/returning when an action is unavailable. This also covers remote vanilla flint and steel/fire charge block interactions, through the real engine action with local permissions and eligible block checks. Return model follows the resulting binding (no old item rendered after consumption). Native 161 tests passed. Formal distribution follows validation; game device tests still needed.

### preview.68 Native fishing rods and original retract plunge

The source AdvancedFishingRod (250 durability) and TonyTheFishingRod (1561) both use FishingRodGrappleUtil. Their old stick templates and immediate automatic pull are replaced by the engine's genuine fishing-rod template, actual cast hook/line and native retract/durability. On second use we look up the owner's real native bobber, calculate source grounded/airborne owner or target impulse (including source 0.42 hop, 0.9 stop distance, distance scaling, five-tick levitation, and 20-tick owner plunge cooldown), and apply once after the native reel has actually resolved, without doubling native target pull. Sneak retract is ordinary, without extra grapple plunge. Existing IDs and original texture retained. No independent key. Native retrieval remains the platform adaptation: the original special animated 1.35-speed return/recast and Tony sticky weapon/item payload modes still remain; Greg's existing native hook escape checks are preserved.

### preview.69 Steve / Angry Steve source combat fishing rod session

GPL-3.0 source: PlaIsMe AV Java d9aadbfe CombatFishingRodGoal, FishingRodUser, SteveEntity, AngrySteveEntity, FishingRodGrappleUtil and RigLivingPoseData POINT_LEFT_HAND_TOWARD. Steve only activates this routine after its source one-time totem transition; Angry Steve always qualifies. The source 15% check per 20 ticks, 32-block maximum, close (5 blocks) escape and low-health escape, source target/self/around probabilities and sticky repeated pulls, 2–3-hook session, 30–50-tick inter-hook delay and 60–120-tick cooldown are represented. The real NCLR NPC bobber gives the visible fishing line, exact 10-tick authored left-arm/hand/tool track and throw/retract sounds; the server follows a separate 1.65-block/tick bounded path, checks obstruction and target identity, and applies the source 1.05/0.20 target or 1.25/0.25 self impulses and Jessica 10 damage/shield sound on a valid hit. Around anchors use bounded radial collision raycasts rather than a costly per-block cube scan. Native bobber retrieval removes the visual at resolution; source continuously steered/returning bobber and separate Jessica payload visual are not yet equivalent. No new key.

Temporary Tony offhand is marked per owner; exact prior offhand saved in a transaction alongside removal and insertion, restored before menu access, death, save/stop or on reload, with fail-closed recovery and real bag fallback if occupied. The temporary rod cannot be awarded as death loot; a genuinely unresolved original journal item can still be recovered on death without duplicating the held item. Combat excludes unsupported actor types, native extra melee during cast is blocked while one authorized Jessica hit is allowed. No ID or template changes. Device testing is still needed for visual and combat feel.

### preview.70 Tony's smooth return and Jessica shield hook model

Restore the source hook cast origin (eye minus 0.1) and 1.85 block/tick return trajectory, bounded to 55 ticks with 0.55 arrival tolerance. The server sends a 54-byte validated visual-only frame; Jessica casts render the original Jessica item model at the moving hook cursor and keep it with the returning line. The normal outbound line is the real native NPC bobber from preview.69. After the host's native reel removes the bobber, a depth-tested world line moves smoothly back to the owner; Jessica model rotates during the return. Only the visuals are sent, never an item stack, never a second attack or an entity that can be collected. Scope to the actor, nearby players and current dimension, clear on return completion/pause, expire stale client frames. NCLR does not expose server handles for native NPC bobbers, so the return line/model is a compatible visual reconstruction rather than modification of the native float. Keep prior custody, pull rules, actual damage, 2–3-hook session and user control scheme unchanged. Device rendering/fps remain untested.

### preview.71 Player rod animated return, Tony sticky combat and item retrieval

Compare [the original FishingRodGrappleUtil at d9aadbfe](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/item/FishingRodGrappleUtil.java). After a **confirmed native retract** only, both rods display a moving depth-tested fishing line with the built-in vanilla fishing-hook sprite (registered standalone two-face model references the installed texture, no new texture). The cursor returns at 1.35 blocks/tick with the source 0.65 tolerance. The original Tony's randomized 30–50% sticky living-target attachment is represented by a real bounded UUID/level-checked session: right click again to pull at range, or push along the player's view within two blocks using 2.0/1.5 power and grounded 0.35 hop; each successful repeat uses the real five-point native equipment wear, with the existing 5-tick levitation only on the actual inward pull. No new skill key. Sneak releases the sticky session; switch item, death, dimension mismatch, blockage, timeout, invalid target or new cast terminates it. The visual never creates any extra bobber/entity or deals extra damage.

Tony can return the actual existing dropped item (normal or sneak reel), following the owner at the source speed, with loaded-space/solid collision checks. The exact same UUID, item key and count must still be present; no stack is copied or fabricated, simultaneous owners cannot take custody of the same tracked item, and a foreign pickup target or permanent pickup delay is respected. Native playerTouch runs once at arrival, so native pickup events, restrictions, actual full components and inventory count remainder apply. A rejected or partial pickup leaves the actual item in the world. The pinned engine's native player bobber API cannot reposition a hook (the actual Target::Hook teleport branch is a no-op) or spawn a custom player-owned hook through the NPC-only method. Thus re-casting during the compatible visual return starts an ordinary real native cast from the player's hand; original freely re-castable projectile payload and detached sticky flight are still not one-to-one. The pinned render catalog only resolves explicitly registered standalone slots; register both actual Jessica 3D shield and the returning hook model, avoiding a silent missing model lookup. No IDs or existing weapon registrations changed. Device testing is still needed.


### preview.72 Native HookGun payload display

The pinned NCLR renderer resolves `render_assets().model` only through explicitly registered standalone models; default generated item models have no elements in its standalone block baker. The former anchor/return lookup could omit the payload entirely. Instead, the actual server-side **bound ItemStack** is read after a confirmed interaction and rendered by a vanilla `minecraft:item_display` (fixed item context, scaled original geometry, rope-aligned pose, two-tick movement interpolation). That covers valid custom and vanilla item models including block items, armor, buckets and component-driven variants, without inventing textures or pre-registering hundreds of assets. A consumed binding shows no replacement item; a transformed binding uses the actual resulting stack. Outbound projectile collision and ordinary native cast are unchanged; its existing client renderer still uses the default stack from the item id, not the full display stack.

There is at most one visual display per active anchored/returning hook (32 global). The anchor's visible model sits just outside the hit face; its offset does not alter gameplay geometry. Every display is born with a reserved exact owner/tick/hand tag and unique UUID, has no gravity, is a nonliving vanilla display (not a loot or pickup entity), and uses only the authorized bound stack as its display data, never an extra gameplay item. Native discard releases it on arrival, invalid owner, held gun change, out-of-range, or server stop; if a saved display re-enters with its exact reserved marker, its join is cancelled. No broad display deletion and no additional entities, item registrations, control bindings or texture resources within the mod registry. If the host refuses a display or the chunk is unloaded, the rope still works and setup retries are bounded; the real item remains in the original gun. The source confirms the native ItemDisplay API and teleport/discard implementation, not an actual iOS rendering test. 171 full native tests passed including marker validation and pose calculations.

### preview.73 Server-authoritative NPC combat pose timeline

The old five-byte pose packet started each received animation at the client's receipt tick and the last packet always replaced the previous move. A guard impact (PARRY) therefore could hide the authored weapon swing, stun or transformation even though its server contact window still ran. Now a guard-only pose is lower visual priority while an actual action is active; the original successful guard's blade-clash sound, sparks and damage reduction stay in place. Idle guards still animate, and a real new action or explicit CLEAR can replace an old pose.

The bounded V2 frame on a separately negotiated optional channel carries actual entity UUID, dimension fingerprint, increasing action sequence and elapsed server animation tick. Client identity checks stop stale network IDs or a different dimension applying another actor's pose. Corrections of the same sequence only advance, never rewind/restart; clear tombstones reject late old packets. The server checks the loaded actual actor and its current level, revisits a rotating slice of at most 16 active actors every two ticks, with at most four correction packets per actor and 64 globally. New nearby observers receive the current frame; existing viewers receive limited periodic corrections. Legacy five-byte peers can still receive initial actions and explicit clears without mid-action restarts; no independent controls, new items, entities or assets. World unload/disconnect and server start/stop clear transient state. This improves playback fidelity of the already retained source animations and collision windows rather than creating a new combat ability. 174 full native Rust tests passed; actual iOS animation timing, network behavior and busy-fight performance remain to be tested.

### preview.74 Critical-hit reactions from the actual NPC rig contact

The source [RigStunCombatEvent](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/event/RigStunCombatEvent.java) distinguishes the scoped NPC rig critical from the vanilla player's 30% critical-stun roll. The previous port already applied authored critical probabilities and 1.5x damage, but did not send the NPC critical into the stun controller. Bind the critical flag and actual target UUID to the exact authorized native hurt call, match the direct mob damage and target in the native post event, and require positive health damage. A true rig critical now enters the existing directional stagger/knockdown reaction for supported ordinary NPCs, including a first critical hit. A mismatched target UUID can never receive that queued rig reaction. The old vanilla-player chance, three-hit flinch for ordinary combat, boss/no-AI protections and existing animation assets remain. There is no new input, item or ID. 175 full native tests passed; actual device combat feel remains untested.

### preview.75 Authored directional stun reactions and root motion

The source [RigStunController](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/RigStunController.java) and [RigAnimationSpecs](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/RigAnimationSpecs.java) select from four knockdown directions after the fourth continuing rig reaction (backward is 47 ticks; the other directions are 78). Previously every knockdown was one approximate whole-body tilt and falling used the backward-hit gesture. Extract the **nine exact numeric source clips** (three ordinary reactions, four knockdown directions, super knockback 50 ticks and landing 17 ticks) from the GPL-3.0 generated RigStunPoseData1, RigStunPoseData2 and RigLivingPoseData at the same pinned commit. The new tracks are retargeted to the existing NCLR humanoid torso/head/limb/held-item renderer; when the actual clip exists, its fallback body tilt is not applied a second time. The original 165 previously imported wire-code clips remain numerically and binary-track identical, with no new texture or model asset.

Inspired by source RigPoseLibrary.worldMotionDelta, the server takes the actual lateral and forward root deltas (including reversal in reaction recovery, unlike attacks), checked against current UUID, dimension, no-AI ownership, loaded bounds, collisions and ground support. At most one current-tick delta (horizontal cap 0.55 block/tick; no movement on missed ticks or through a wall/ledge) is applied; native gravity remains, no teleport to an unverified area. The NCLR collision adaptation is not claimed to reproduce Java mover physics exactly. Recover the same no-AI state on expiry; preserve existing three-hit flinch, immunity during true knockdown, source critical chance, boss/ground-stuck protection and no separate key. New internal pose wire codes 55–59 intentionally do not change mod, item or entity IDs. Mixed older clients cannot decode the newly introduced reaction codes, while same-version peers receive the current server frame through v2. Landing no longer interrupts an already active reaction, matching source applyLanding. Native 180 tests passed, including exact source points, distinct mirrored knockdown tracks, 47/78/50/17 timing, wire boundaries and no catch-up movement. iOS actual animation, collisions and FPS still need gameplay verification.

### preview.76 Legendary Sword dash / jump source hooks

At the pinned GPL source d9aadbfe012bc4f3387ffe63e817ea42ec28b598, RigAnimationSpecs gives LEGENDARY_SWORD_DASH_ATTACK 25 ticks and LEGENDARY_SWORD_JUMP_ATTACK 53 ticks of animation invulnerability, with five white afterimages at 3/5/7/9/11 and eight at 3/5/7/9/11/13/15/17 respectively, plus the jump's ground-fracture hook at tick 18. The previous NCLR NPC approach already used the source collider windows and animation but truncated the recovery into the next normal contact and did not implement those hooks. The existing normal attack windows and damage multipliers are unchanged. The full source recovery now completes before chaining another normal attack, and ordinary incoming damage is cancelled during the live bound approach permit (with fallback zeroing at the damage-pre hook). Administrative kill/void still work. The permit combines real server tick, actor UUID / code / start, actual level-scoped victim attachment read and in-memory active ownership. A saved attachment alone is inert; failed read/write is fail-closed. Expiry, equipment change, target loss, interruption, death, unload/rejoin and world stop remove the live authority. The existing clash/spark path stays in place for combat attacks.

A separately negotiated optional snapshot packet carries the original source frame, actual actor UUID, dimension, world position, yaw, scale and arm width. The visual snapshot retargets the same ten base articulated humanoid cuboids as the current NCLR renderer, immobile in world space and fading linearly over 20 ticks; original Java renderer-copy/equipment or special role overlays are not available through this SDK. The white quads are depth-tested, capped by the real draw capacity and 64 active snapshots, with exact identity/deduplication and world-unload cleanup. On the jump's tick 18, the source right-tool local forward offset 1.5 samples the actual pose at the caster's current location, validates real loaded terrain, emits 45 existing vanilla dust particles with the source radius and a 2.5-radius temporary fracture of the actual block models. The existing terrain is not changed or duplicated; vanilla mace ground impact substitutes for the absent source ground-slam sound, and the native cloud particles are an SDK adaptation, not the Java custom geometry. All pre-existing source assets/IDs are retained, no separate controls, and no new registry item or entity. Real iOS afterimage translucency, combat timing, particles, sound and FPS remain to be tested.

Validation: 185/185 native tests, 97 real NCLR entity rows, 1094 JSON and all 1474 asset/data resources byte-identical to preview.75; original pose bundle SHA256 and full WASM embedding preserved. Exact package file set adds only src/rig_legendary.rs (90 Rust source files, 1571 ZIP entries), ZIP CRC and manifest/WASM SHA512, SDK dependency versions and official three stdlibs, package linking, API, initialization and registration passed. Native mock hit store exercised actual attachment lookup, absent/replaced actor, kind, expiry and lifecycle revocation; actual iOS hit callbacks and rendering are not device-tested. HMOD SHA256 990ae4b1745a80041cf338a05d9ad81dfc9bb969d43979f60da1c6139dc9ad47.

### preview.77 Obsidian contact escape and authored knockdown wakeup

The GPL source [RigStunController](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/RigStunController.java) schedules the first escape check 5–9 ticks into a knockdown, repeats every five ticks, and only starts a left/right 12-tick recovery if the NPC's temporary escape opportunity is positive. [HerobrineObsidianBlock](https://github.com/PlaIsMe/HerobrineVessels/blob/a16677033388e290badf18bb82b795404ec67f28/src/main/java/com/pla/herobrine_vessels/clazz/HerobrineObsidianBlock.java) increments the decaying opportunity by 20 when below 100 before its custom hurt path. NCLR now uses verified loaded block identity, live owner and target UUID, level and actual bounding-box intersection. Contact is limited to the existing five-tick hostile obsidian sweep, at most one per victim per sweep and 16 total; this is a bounded SDK adaptation, not Java's every-block/every-tick implementation. A genuine blocked contact can still provide the escape opportunity. No free roll merely because an NPC falls down. Actual level time expires the charge; leave, rejoin and stop clear it. The existing no-AI ownership marker, ordinary NPC scope, collision and grounded bounds, boss restrictions and ground-stuck effect remain respected. A recovery consumes the opportunity, retains 12 ticks of animation lock, and a new damaging reaction starts a fresh hit chain; no added invulnerability during recovery or new controls.

The original RigDodgePoseData.java at the same pinned commit, blob 0d3a19016986e9973220de1a7cc55151f47fc9a6, supplies the two exact numeric animation clips. New wire codes 60/61 use the existing articulated rig and v2 server clock. All 174 old wire-code tracks remain byte-identical, 176 total; the full new pose binary (912980 bytes) is embedded in the actual WASM. Root motion remains bounded to 0.55 blocks per tick and real loaded supported space. No resources or registry IDs changed.

Validation: first Windows local-build HMOD succeeded in 277.21 seconds (cold cache) with Rust 1.99.1, actual NCLR SDK, 189/189 native tests (116.3 seconds including host compilation), 1094 valid JSON, 97 unchanged entity rows, all 1474 resource files identical to the verified baseline Git tree, 90 exact Rust sources and 1571 ZIP entries, CRC/manifest/WASM SHA512 and full original-pose embedding checked. All three official exact-hash standard libraries, link/API/initialization and registration checks passed on the user's Windows PC. HMOD SHA256 15047bf8cdb8fdbfe23ee6c171d0abd364551f0f0d3f7f709b49b33a788b354f. Actual iOS combat, roll positioning, FPS and network synchronization remain for device testing.


### preview.78 – Angry Steve's original Legendary Sword ultimate / awakening

- Source GPL AnnoyingLib pinned d9aadbfe012bc4f3387ffe63e817ea42ec28b598: [RigAnimationSpecs](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/RigAnimationSpecs.java), RigCombatProfiles and AngrySteveEntity. His profile has two ultimate alternatives and 1.5 × 10% ultimate chance. Preserve the NCLR bounded attempt interval and cooldown, not claiming Java AI scheduling parity.
- Both existing authored poses 233 (40 ticks) and 249 (45 ticks), original 10–20 and 11–15 contact windows use the normal native rig collider engine with full action duration and identity-scoped invulnerability. Ordinary rolls remain vulnerable as source. Sources' frame-0 totem particles and available heavy attack sound, frame-10 weapon-offset fracture (2.0) and six ring center (1.5) use actual articulated poses. The first ring occurs at the hook then every two real ticks; no second independent NPC controller or ID-only immunity. User/player right-click mechanics are unchanged.
- Frame 11 of the actual extra ultimate triggers 600 **loaded** ticks of awaken, exactly Speed III, Jump Boost III, Resistance III, Strength III, Regeneration I refreshed in two-tick native effects; no player-only attack speed modifier. Scripted melee receives the source +9 strength contribution only while the actual III effect and the persisted timer are active. Bounded UUID-checked attachment state persists across chunk reload, migration of the older elapsed-tick tag retains remaining duration. The old non-source one-time half-health trigger is replaced. Existing Legendary Sword item model override is used, not an exact Java renderer. No new IDs, independent key, geometry or texture. Full game visuals/timing and effects await user testing.

Validation: 190 native tests passed, official NCLR package check and WASM link (all three runtime standard libraries), API initialization and registry check passed. ZIP CRC and byte-for-byte source/resource audit: 1474 resources, 1094 JSON, 91 Rust files, embedded 912980-byte authored pose bank unchanged. iOS gameplay remains unverified.

### preview.79 — Authored greatsword and greataxe ground-slam hooks

Pinned original GPL AnnoyingLib d9aadbfe012bc4f3387ffe63e817ea42ec28b598 [RigAnimationSpecs](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/RigAnimationSpecs.java) and CommonUtil.spawnGroundSlamFracture. Five existing pose tracks now emit the actual source-timed ground impact: Greatsword attack 5 (wire 104 frame18), jump (197 frame12), Greataxe dash/jump (198/199 frame18), and ultimate (227 frame28). Each samples the actual authored right weapon pose with source forward offset 1.4, then verifies real loaded terrain. Standard slams use source radius 0.7, 35 particles, spread 0.7 and 2.0 fracture radius; great axe ultimate uses 1.0, 50, 1.0 and 3.5. Existing NCLR cloud count/radius with scaled cloud speed and vanilla mace sound substitute for the source custom particle/sound; temporary actual terrain block model fracture shares existing packet/cap and does not alter or drop blocks. Per-action latch prevents duplicate same-frame hooks; no additional damage, no new pose codes/items/keys, legendary and other skill logic preserved. The original greatsword extra attack lacks an imported pose code and is not claimed. Device effect fidelity and performance still require testing.

Validation: 191 native tests passed, warm WASM 37.02s, official package check and three std libraries plus API/initialization/registration passed. 1572 ZIP entries CRC, 1474 resource files, 1094 JSON, 91 Rust files exact, original 912980-byte pose bank embedded unchanged. HMOD SHA256 70648e14445b54d4c103cfa57b27fcd65fba6e87e69cfce78477588399a2efcd. iOS game test pending.

### 0.7.0-preview.80 - source launch contacts
- Pinned GPL source PlaIsMe/AnnoyingLib d9aadbfe012bc4f3387ffe63e817ea42ec28b598, RigAnimationSpecs.java blob 2a77f0c6fc6a99d95e9a121113a5087b102be3af: LEGENDARY_SWORD_ATTACK4 (code 145, 5-15) launches at least 2.85 vertical velocity; AEGIS_HEROBRINE_ATTACK5 (code 164, 14-28) at least 1.85. These are real source contact windows, not extra damage or keybinds.
- Require scoped positive health damage only, do not launch blocked, missed, dead or stale-UUID targets. Queue a bounded, one-tick server launch after the existing reaction pass, so stun installation cannot erase it; retain the live horizontal and greater upward velocity. Actual NCLR device physics and visuals require testing.

### 0.7.0-preview.81 - Quiet synchronized dialogue and source-reference portraits

- Local Whisper.cpp base.en transcribed 108 existing voice clips (no external audio upload; actual OGG files unchanged). Matched each exact clip to one single-variant sound event and reviewed English/Chinese caption; indistinct words/no speech labeled rather than fabricated. Native server selects exact sound and tells nearby players only after successful playback. Dialogue volume 0.35, per-dimension duration gate plus actor UUID cooldown, no overlap/repeated lines; quieter blade impact and clang. Explicit phase/barrage/Greg cues use same gate.
- Official Mr_Colder repost BV1Ab411s7nj episode 6/7/9/11/21/30 indexed storyboard frames inspected: dark undecorated Mustard robe, Boop purple robe, royal green-gem crown, flat beard Notch, red zombie purple trousers/yellow cuffs, metallic iron golem palette. Nine role portraits derived from actual UV face/material (no screenshot images packaged, no drawn egg sprite); remaining unverified animation/Bedrock roles need further reference work. Native iron golem geometry, existing IDs and gameplay preserved. Device visual/audio testing pending.

### 0.7.0-preview.82 - Episode 42/46 character-reference correction

- Official Mr-Colder repost episode 42 ([BV1pJ41147eD](https://www.bilibili.com/video/BV1pJ41147eD/), frames 130/165/185/325/335/680/730 seconds) shows Dinnerbone's black brimmed hat, pale face, white formal coat, turquoise tie, three-color badge and blue trousers; the existing inverted pose now pivots at 1.125 model units to include the modeled hat without placing it below the floor. Entity303 retains the black face and open white hood, but the eyes are now narrow orange-red lights instead of oversized white highlights.
- Official episode 46 ([BV1it4y1U7gV](https://www.bilibili.com/video/BV1it4y1U7gV/), 95/150/155/180/245 seconds) shows Joe as a golden pufferfish with cream belly, spines, white rectangular eyes with small dark pupils, and a square mouth. Correct the native 32-square large-pufferfish UV order and scale, use actual atlas material for separate dorsal/side/lower spines and fins, and retain the existing enlarged glowing-eye state. No block gold or sand shell.
- Three spawn item icons are extracted/composited from the corrected model UV materials rather than generic vanilla eggs; no screenshots or external skins/audio included. Reproducible asset tool `tools/refine_animation_reference_82.py` pins preview.81 textures. No changes to IDs, stats, skills, other assets or controls. 195 native tests passed including exact body UV, eye geometry states, hat and hood submission; in-game device visuals still need testing.


### 0.7.0-preview.84 — Six authored weapon-specific extra attacks

- Pinned GPL-3.0 AnnoyingLib [RigAnimationSpecs](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/RigAnimationSpecs.java) and [RigCombatProfiles](https://github.com/PlaIsMe/AnnoyingLib/blob/d9aadbfe012bc4f3387ffe63e817ea42ec28b598/src/main/java/com/pla/annoyingvillagers/rig/RigCombatProfiles.java): GREATSWORD_EXTRA_ATTACK (shared with greataxe, 50 ticks, 15–25 contact and ground particle/fracture hook at tick 23); SWORD_EXTRA_ATTACK (33 ticks, 8–13 blade/14–20 elbow); LONGSWORD_EXTRA_ATTACK (28 ticks, 5–9); SPEAR_EXTRA_ATTACK (26 ticks, 6–8/10–13/15–22); DAGGER_EXTRA_ATTACK (26 ticks, 2–12 elbow); TACHI_EXTRA_ATTACK (41 ticks, 13–22). Exact source defaults 1.0 multiplier and 10% crit, existing NCLR shared per-combo budget retained.
- Imported six original generated pose clips from the matching source commit, checked all previous tracks unchanged; 182 mapped wire codes, 179 unique clips, 58,015 keyframes. Wire IDs 250–255 reserved for these moves, all old IDs unchanged. Normal 15% special branch can select the appropriate extra move as an alternative to close-range kick, with existing 10% ultimate branch unchanged. Requires actual predicted collider contact, per-window live collision and friend/LOS/UUID checks, no extra guaranteed hit or dedicated skill key. Source elbow uses RIGHT_ARM and BODY preset (0.90 × 1.25 × 0.62, local center 0/0.38/0); elbow windows emit no fake blade swing. Source-authored slam retains the existing no-world-damage fracture visuals.
- 200 native tests and official WASM verification; new tests validate every extra clip, exact windows, real reach against humanoid bounding boxes, noncontact outside window, style selection and one-frame slam. Official HMOD source archive excludes .bin, but the complete 946028-byte pose array was confirmed embedded verbatim in compiled mod.wasm. Device animations, timing, combat feel still require iOS testing. All existing textures, sounds and item/entity IDs preserved.

### preview.85 Authored Aegis Herobrine special combo
Pinned GPL AnnoyingLib d9aadbfe RigAnimationSpecs/RigCombatProfiles: AEGIS_HEROBRINE_EXTRA_ATTACK 33 ticks, 8 exact sword windows, 1.2x damage, 30% critical, scoped animation invulnerability. The source single special move occupies the existing 15% special slot, not the ultimate slot. Real collider contact required; native permit must verify or normal third combo retained. Original Aegis jump attack adds its tick-18 ground slam (50 particles, fracture radius 3.5) using existing non-destructive effect. New wire code 62, all prior codes unchanged; same source layer tracks imported without changing old numeric clips. No new item/entity ID or gameplay control. Real iOS animation and immunity feel still require testing.

### preview.86 Authored dual-sword and dual-longsword extra moves
Pinned GPL AnnoyingLib d9aadbfe RigAnimationSpecs and RigCombatProfiles (profile blob 64d149f22d56578d46e9a8ea21af47f60e6a437a). Dual sword extra: 38 ticks, one 10–20 window with both sword colliders; dual longsword extra: 36 ticks, two independent 10–20 windows (right and left longsword). Defaults 1.0 damage and 10% critical, existing NPC special probability and shared damage budget retained. Stable unused wire codes 99 and 123; original five-strike sequences and ultimate unchanged. Imported pinned source clips from RigSwordPoseData4.java (97f97f78c4ce65a0072fbef4b7d8f9baeb171152) and RigLongswordPoseData4.java (556661685ec10ea950b42dc97f807c48010858ea) without changing any earlier pose. Existing sparse predictor missed the dual-sword contact at ticks 12–13; for these two 10-tick windows only, probe every live tick without enlarging collider, inflating damage or granting a guaranteed hit. Includes a real close-contact and far-miss regression. No new controls, IDs, resources or sound changes; iOS animation and combat timing still require testing.

### preview.87 Authored glaive and sledgehammer HIM extras
Pinned GPL AnnoyingLib d9aadbfe RigCombatProfiles, RigAnimationSpecs, RigColliderPreset (e09456245ad1392041e6fb95770e723980159b85), RigGlaiveHerobrinePoseData3 (b118bf91ebf5fc55283f388a5092c46caa0935f9), RigSledgehammerHerobrinePoseData2 (997150cf3f4591439d7680535b1994b3cc15f1a0). Glaive HIM with actual ender glaive: original 31-tick extra/window 1–8, glaive collider. Sledgehammer HIM with actual obsidian sledgehammer: 51 ticks, 9–14/16–25/27–36, original 1.5 multiplier and 30% critical chance, sledgehammer collider and visual ground-fracture hooks at 10, 17, 28 (35 particles, radius 2 each). Use exact role/weapon-specific single extra within established 15% special slot, retain generic normal combos and existing ultimate controllers. Per-frame slam mask prevents once-per-animation suppression of the second and third events and repeated emissions on the same frame. No new controls or IDs; previous pose codes retained, new unused codes 111/129. Original danger handling and full role-specific normal attack trees are not claimed complete. Existing non-destructive fracture effect and user-provided resources unchanged; device combat and rendering still need testing.

### preview.88 Swordsman HIM authored normal tree and extra
GPL AnnoyingLib d9aadbfe RigCombatProfiles/RigAnimationSpecs/RigSwordsmanHerobrinePoseData1 (4479af4133d59a701cd451a83441846f0c3bf0b0) / Data2 (4013a595ab0577d1af5f82187392b3479649c3d9): five real attacks (21/33/36/30/54 ticks, exact windows, right greatsword collider, 1.2 damage and 10% critical). Exact-role held Reaver only, normal cycle uses these distinct five clips; existing three-strike chain selection/collider prediction stays. Original extra 52 ticks and 7–18 window in 15% special slot, authored ground-fracture frames on normal #3 (9, 50 particles/radius 3.5), #5 (16, 35/radius 2), extra (7, 35/radius 2). Existing stable codes untouched, spare 69/74/75/79/80/93 used. Preserve existing snake controller, generic approach and ultimate behavior; original dedicated dash/jump/ultimate clips not claimed here. No new controls, IDs or assets. Device combat needs testing.

### preview.89 Swordsman HIM authored approach tree
GPL AnnoyingLib d9aadbfe RigAnimationSpecs / RigCombatProfiles / RigSwordsmanHerobrinePoseData1 (4479af4133d59a701cd451a83441846f0c3bf0b0) and Data2 (4013a595ab0577d1af5f82187392b3479649c3d9) exact pose sources. Actual Swordsman + Demoniac Voltage Reaver now selects 44 tick dash (3–15 original right greatsword window, slam frame 9) and 26 tick physical jump (5–17 window, 1.5 multiplier, 30% critical, slam frame 10, radius 2.5 and 45 particles), not generic sword approach. Selection/max approach distance use actual authored root motion and real collider prediction; no new dedicated key; preserve normal tree and special, existing snake ultimate controller. Spare wire codes 105/117; unchanged prior codes. Existing safe collision-bounded root motion and non-destructive ground fracture adaptation. Original full ultimate animation and real device feel still unverified.

### preview.90 Glaive Herobrine authored normal and approach tree
Original GPL AnnoyingLib d9aadbfe RigGlaiveHerobrinePoseData1 (06d3c8ed54d1e7d6fd29a0bfaa4c8dbfa09c6858), Data2 (ae3a05252cdbca4da0c9da70e51d358e824b1131), Data3 (b118bf91ebf5fc55283f388a5092c46caa0935f9), RigAnimationSpec (ab5427c2de6d49c858e0521f163606e35bfbd2ab). Exact Glaive actor + ender_glaive, original 42/41/50/47/42 tick normal attacks, individual source windows (including multi-contact), actual RIGHT_GLAIVE collider and ribbon dimensions. Dedicated source dash 44 ticks/3 windows, physical jump 40 ticks/3 windows, real airborne Y velocity cap at frame 8 and source 13 frame ground fracture hook. Original final two normal attacks use 1.2/30%, jump 1.5/50%; existing shared damage-budget adaptation, safe collision-bound root motion unchanged. Reuse unused low wire codes 12-18 with explicit by_code and geometry tests; no old duration/action IDs changed. Keep already restored 31 tick special and current vacuum-slice/ultimate behavior; not claim complete original ult. Device melee/animation pending.


## Preview.98 — Null second-form skeleton summon
Pinned GPL AnnoyingLib d9aadbfe NullSummonSkeletonGoal b485a13a74bc5850fc1a1d991e04e71d7b1d5654 actually plays NULL_EXTRA_ULT, not NULL_SKELETON_SPAWN. 57 ticks, real summon at tick 30 at forward 2 blocks, source both-elbow contact 10-22 and 35-46. Source RigNullPoseData2 66927002d5766dc33e637989856ff610fadc50a3 retargeted into independent data table, free wire 63. Real entity/UUID slots and missing-owner safeguards preserved; no extra summon on rewind or later frames, no new key or registered ID. Existing 600-1200t cooldown and cap remain; source goal allows no target; native collision and loaded-chunk guard required. Actual mobile animation and entity behavior pending testing.


## Preview.99 — Null source weapon release special
Pinned GPL AnnoyingLib d9aadbfe NullEntity b6d63febc36f8317dc983ea7dc95350ff7b9d1a6, NullWeapon df16c18f8a42577bd55638a5049a9373eb6f6999, RigAnimationSpecs 2a77f0c6fc6a99d95e9a121113a5087b102be3af and RigNullPoseData2 66927002d5766dc33e637989856ff610fadc50a3. Actual 20-tick NULL_EXTRA_ATTACK and left-fist OBB at 1..4, exact START releases one real registered canonical weapon/recalls all as source form rules. Form zero recalls then avoids previous choice where possible; form two accumulates then recalls; genuine level RNG and 300..600 tick finite duration in first form, indefinite second form, existing attacks/orbits/persistence/ownership. Remove timer-only automatic releases; existing 120t bounded NCLR gate and 7.5% share (20t check) remain adaptations to source special selection. No extra key, no reused action code; independent table wire 165, physical collision and actual damage, no invented source model. Real iOS verification pending.

## Preview.100 — Null authored four-hit combat tree and wider action protocol
Pinned GPL AnnoyingLib d9aadbfe RigAnimationSpecs / RigCombatProfiles, RigNullPoseData1 (9fdbc8cb9218f8e3282744a9388c523f904459ed), RigNullPoseData2 (66927002d5766dc33e637989856ff610fadc50a3). Four original 20/22/34/40 tick normal attacks with 1/2/3/5 real elbow windows, 34 tick dash and 30 tick jump with authentic left/right elbow volumes. Jump moves vertically from the actual source track (collision-bounded), 2.5 damage, 80% critical, scoped immunity and timed firework/smoke/impact equivalents. Attack 4 has 20% critical. Existing damage budget, safe movement, native sound substitutions and three-strike chain are NCLR adaptations. Select only the four source steps as recovery, keep dedicated hole, skeleton summon and weapon release controllers exclusive. Extended 16-bit V3 combat pose packet (40 bytes), old V1/V2 lengths, IDs and pose tables unchanged; older peers receive a clear rather than a truncated new action. New 1–6 local binary table; full source tracks and reproducible extractor in tools. No item/entity ID, resource, or gameplay controls changed. Native regression and actual HMOD load verified separately; iOS timing/visual acceptance pending.

### preview.106
- GPL AnnoyingLib d9aadbfe: DUAL_AXE_ULT (RigAxePoseData2 blob 323bfaf69a703047880de751b0ece094d2ce119e), 60 ticks, 16 independent axe windows, actual source poses, V3 action 274. Uses equip-scoped weighted dual-axe ultimate/kick, existing balanced total damage budget, native root/contact/trails and 30% critical chance. Other combat profiles unchanged.

## 0.7.0-preview.109 — source Diamond Attractor / Blaster NPC finishers
Pinned GPL AnnoyingLib d9aadbfe; RigSwordPoseData5 blob 6c31429ede26e6993c41d77de53007ee2983a8c7; RigAnimationSpecs 2a77f0c6fc6a99d95e9a121113a5087b102be3af and RigCombatProfiles 64d149f22d56578d46e9a8ea21af47f60e6a437a. Two exact 12-anchor pose clips (309 keys): Attractor 33 ticks, non-damaging hook at 2; Blaster 17 ticks, right-sword window 1..15, multiplier 1.5 and critical chance .7. Separate original single-sword profiles even with another weapon equipped: finishing pools [281,176] and [282,176]. The NPC Attractor uses the authoritative native item-entity flight and strict equipment transactions from existing player implementation, with source inflated bounds, .22 inward horizontal / .04 vertical push and forward knockdown; a bounded shared 64-candidate tick budget and 16-flight cap protect low-end clients. The Blaster only triggers super-knockback and .35/.08 push after a confirmed native hit. Preserve faction safety, never disarm a player or force their camera, and avoid splitting stack entities; no extra skill key, entity, or item ID. Native beacon sound is an adaptation: the original Effekseer source effect is not restored by this change. Extended V3 wires leave legacy peers a clear; previous tracks unchanged. Actual iOS acceptance pending.

## 0.7.0-preview.110 — source Hacker Sword NPC finisher

- Source: GPL AnnoyingLib d9aadbfe012bc4f3387ffe63e817ea42ec28b598, RigCombatProfiles (64d149f22d56578d46e9a8ea21af47f60e6a437a), RigAnimationSpecs (2a77f0c6fc6a99d95e9a121113a5087b102be3af), RigSwordPoseData6 (4bea26ffe31aaad144f5201ec58f67e819b9eef9). All 537 keys / 12 source anchors preserved.
- 48-tick original HACKER_SWORD_ULT, single sword profile, five independent RIGHT_SWORD contacts [9,13), [16,24), [27,35), [36,45), [46,47), 1.0x damage, 10% critical chance, original ultimate alternatives. Existing collision, friendly-fire and contact budgets stay in place.
- White afterimage hooks at 0/7/17/27/37, reuse bounded articulated snapshot renderer rather than a duplicate mob. Extended 72-byte ghost message only for the new code; legacy 71-byte messages unchanged. Source particle rendering is approximated by NCLR's white fading articulated cuboids.
- Existing weapon/player controls and IDs unchanged; iOS gameplay acceptance pending.
