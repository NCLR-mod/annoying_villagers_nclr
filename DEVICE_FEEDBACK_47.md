# 实机反馈修复（Preview 47）
用户报告：原生 Minecraft 风格物品、刷怪蛋；HIM 紫黑缺图；村民/僵尸原模板受击声、盾牌格挡声不符合动画；部分生物脸/身体朝向反了；掉落装备只剩极少耐久；NPC会拾取并换上地面装备；村民守卫太弱及头盔过大。

- 保留原始用户 HMOD 中已经存在的授权素材。82 个此前独立绘制/制作的武器、装备、物品及刷怪蛋改为引用原包已有模型或实际 Minecraft 26.3 原生模型；没有原版素材的新武器使用近似类别的原生/已有模型，不冒称精确原作者图标。未更改名称、注册 ID、装备属性、配方及刷怪蛋对应实体。旧生成工具改为引用这些模型，不再生成物品/蛋像素图。精炼铁/铜合金盔甲使用对应原生铁/铜穿戴贴图。
- 截图 HIM 页两块紫黑缺图对应 `shadow_obsidian_weapon` 和 `obsidian_weapon`：采用同页已正常显示的直接方块模型，同时修复其本地模型的纹理声明。进一步核验 274 个物品定义及递归模型父级、纹理；找出 7 处原有缺依赖（末影长柄、红钢斧、门、盾、梯子、活板门），修复错误父级、命名空间和无贴图面；缺原作者 Heater Shield 几何时用用户原包下界合金盾模型作兼容外观。真实 Minecraft 26.3 client.jar (SHA1 e877b6a07acd633fb3bb475002175cec036e7b87) 模型/贴图引用检查 0 错误（见 `tools/audit_item_models.py`）。
- 格挡使用用户原包中的 `blade_clash` (clash.ogg，0.81秒)，不再叠加原版盾牌格挡/铁砧声音；盾牌正常格挡的原版玩家反馈不被全局改写。村民/僵尸/骷髅模板战斗角色的继承受击声改用原包武器击中音效，HIM普通分身使用原包特有 hurt 声；保留原设定的特殊生物音效。同一音效路由只对本模组受击实体改写。没有加入外部音效或音乐。
- 修复芥末铁傀儡、BBQ和乔的正面几何（引擎 yaw=0 对应 +Z）；鼻、喙、眼和尾部不再反着放，Warden胸口正面同向；人型头部相对角度限制 ±70 度，避免追敌时脸朝身后。村民守卫头盔采用贴合头部的较小外扩量，避免头部与额外皮肤壳叠放。未实际在 iOS 渲染复核。
- 模组 NPC 耐久装备掉落时在 10–30% 剩余耐久的整数范围内使用实际世界 RNG 随机（极小最大耐久保留至少1点）。不改真实玩家死亡背包。不允许模组生物用原版拾取系统自动换上地面装备；旧存档也在生成加载与扫描时关闭，保留明确的弓箭补给和角色有限背包逻辑。
- 村民守卫血量、基础护甲、击退抗性及手动近战攻击增强，村侦、队长、四色村骑、附魔蓝村骑按等级递增，村骑追击速度提高、弓手命中及箭基础伤害增强。旧存档角色按原健康比例一次性迁移属性（不刷装备或无条件治疗）。未将不属于村民模板的 attack_damage 写入实体 JSON。
- NCLR 真实 26.3 实体资源合并验证：96/96 全过；1090 JSON与本地引用全过；37原始护甲与68武器规格核验保持。

### Verified compiled package
- Official NCLR V2.2.1 package checker and WebAssembly verifier passed standard-library linking, package linking, API, initialization and registration.
- All 1448 packaged resource files are byte-identical to the validated build stage; 96 native entity rows and 274 item definitions validated without errors.
- HMOD SHA-256: `096fa42446f3f40f4272cab5a9e8144d2e00a08c797029dacca905873288b04c`
- Internal mod ID remains `annoying_villagers_nclr`; 125 native tests passed. Real in-game iOS rendering and audio remain to be tested.
