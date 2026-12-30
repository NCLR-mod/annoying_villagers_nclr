# 烦人的村民：原动画角色扩展（Preview.43）

本次是在 preview.41 之上做的独立扩展，不是其他同人模组源码的复制。动画角色数值、技能冷却和移动端操作属于 NCLR 游戏化设计，不把它们称为原动画官方数值。

## 参考资料

- 芥末：B站[34集芥末铁傀儡故事线解说](https://www.bilibili.com/video/BV1UJ411i7c3/)及[傀儡之王芥末的一生](https://www.bilibili.com/video/BV1Ug4y1d7qj/)，原动画第46集作者字幕提及改良傀儡随时间增强、僵尸部队与河豚乔。
- 河豚乔：原作者[第46集](https://www.youtube.com/watch?v=ufBNbQi61IA)的[中文字幕](https://filmot.com/sidebyside/ufBNbQi61IA/en/zh-Hans/English/Chinese%2B%28Simplified%29/Annoying%2BVillagers%2B46%2B-%2BMinecraft%2BAnimation)、[第52集](https://www.youtube.com/watch?v=3jpAdjxwp60)和[第64集](https://www.youtube.com/watch?v=rjxuTJdKs4Q)简介；52集字幕说明河豚的普通出身与创世者的介入。
- Notch：B站[Notch与HIM之战](https://www.bilibili.com/video/BV19J411X7pw/)；第52集作者字幕讨论多位创世者的不同理念。
- 红衣僵尸：第46集字幕明确描述有组织的僵尸部队，红衣指挥角色由[同人角色资料](https://www.ihuaben.com/book/5657179/36658828.html)交叉确认，具体技能由本项目独立设计。
- Boop、村民国王与Dinnerbone：附加剧情角色依据[公开动画合集](https://www.bilibili.com/video/BV1Zt411X7jt/)、原作者第52集字幕及[社区角色条目](https://www.namu.moe/w/Annoying%20Villagers/%EB%93%B1%EC%9E%A5%EC%9D%B8%EB%AC%BC)互相参照。

- 实体303与作者见原作者[第36集](https://www.youtube.com/watch?v=7A9jWLnjoRo)，303与Steve的心理试炼参考[B站第42集解说](https://www.bilibili.com/video/BV1fJ411p7Jr/)及[抖音剧情解说](https://www.douyin.com/video/6962078051366702343)。格雷夫与Steve的阵营冲突见原作者[第28集](https://www.youtube.com/watch?v=3lUyB6bfWI8)。本版技能为玩法改编。

以上是检索到的公开视频简介、字幕文本和角色条目，非声称逐帧观看完全部视频；无复制台词、原动画录音、付费贴图或其他同人模组专有代码。

## 十二个新实体

| ID（前缀 annoying_villagers_nclr:） | 角色 | HP | 独立能力 |
|---|---|---:|---|
| animation_mustard | 芥末 | 120 | 有预警的傀儡召唤；附近已有自己的傀儡时改用直接攻击，给自己短时抗性 |
| animation_mustard_golem | 芥末改良铁傀儡 | 200 | 重型铁傀儡模型，范围砸击、击飞，和芥末同阵营 |
| animation_joe | 河豚乔 | 220 | 安全空旷处实体及模型膨胀、身体撞击、范围击飞；结束后缩小 |
| animation_notch | Notch | 320 | 预告裁决、魔法伤害、减速和击飞，主动针对HIM及敌对僵尸，而非无故攻击玩家 |
| animation_red_zombie | 红衣僵尸 | 90 | 指挥两名训练僵尸、限量增援、援军存在时改为攻击 |
| animation_trained_zombie | 训练僵尸 | 32 | 冲锋、短时速度，和指挥官同阵营 |
| animation_boop | Boop | 64 | 舞步干扰、减速、安全短距离闪避 |
| animation_dinnerbone | Dinnerbone | 160 | 创世者祝福、近友军恢复及抗性，受到攻击才反击 |
| animation_villager_king | 村民国王 | 140 | 王国号令，对附近盟友施加力量与恢复 |
| animation_entity_303 | 实体303 | 250 | 中立导师，右击提示心相试炼，遭攻击时黑暗与迟缓控制（非创建真实维度） |
| animation_mrfudgemonkeyz | 作者 MrFudgeMonkeyz | 80 | 魔法箱道具击退、短时加速，保护Boop与玩家阵营 |
| animation_grave | 格雷夫 | 100 | 与村民王国及Steve/Chris对立，安全侧翼突袭 |

所有角色有独立本地生成蛋和名称。芥末、河豚乔不会互相主动攻击；芥末与村民王国冲突；红衣僵尸与训练僵尸友好；国王与原版村骑友好。不会命中创造/旁观模式玩家。援军每个召唤者分别限制一名改良傀儡、两名训练僵尸，附近同类再限4名，召唤物60秒到期（加载且进入本模组的有界观察范围时清理）；Preview.45起按用户新要求，召唤援军实际预装武器可低耐久回收；不修改原版地形，不强制加载区块。为避免未经实机验证的大型Boss破坏旧存档，首轮均仅创造刷怪蛋召唤（包括召唤物直接测试用蛋），不自动世界生成。

## 实机边界

测试候选：固定 SDK、Rust、资源引用、HMOD 静态校验不能代替 iOS NCLR 游戏运行；需验证河豚模型膨胀、碰撞尺寸、傀儡模板、NPC路径与阵营、召唤限额与储存/重进。当前采用已支持村民模板承载手工 AI，河豚并非真实原生河豚游泳类；动画角色贴图是独立像素素材。玩家请用新创造世界和生存测试，遇到问题保留日志。

Preview.44 芥末召唤能力更新：旧版单体召唤已被三席两攻一防编队取代，四种专属新傀儡；完整机制见 [MUSTARD_SQUAD_ZH.md](MUSTARD_SQUAD_ZH.md)。

## preview.101 Blue Demon source ceremonies
GPL-3.0-only upstream AnnoyingLib d9aadbfe012bc4f3387ffe63e817ea42ec28b598:
RigBlueDemonPoseData1.java blob 4210e2d3d7d0b9aba2c45cc4f9495157b73de6b4; BlueDemonEntity.java blob ab77cdf2e54ff8a5e36957266ce2d7c914621913; RigAnimationSpecs.java blob 2a77f0c6fc6a99d95e9a121113a5087b102be3af.
Six original clips, 696 position/rotation keyframes, editable source numeric tracks under tools and independently indexed binary. Festival source hook 70; 600t existing transformation holds original pose then 20t stand-up; existing 200t final death begins with original main-hand weapon-dependent clip, at 10t chooses the original held transformation/death-tick pose. Visual-only root displacement, same original phase gameplay/loot/HP/collision state. Persistent loaded phase elapsed is authoritative on reload, and no 20t restart. New V3 IDs 262-267, old actions unchanged. NCLR retargeting and actual device visual acceptance remain pending.
