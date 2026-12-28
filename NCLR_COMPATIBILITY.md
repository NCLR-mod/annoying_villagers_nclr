# NCLR Native26.3 / V2.2.1 兼容构建

**模组 ID 必须保持 `annoying_villagers_nclr`。** 文件名固定为 `烦人的村民.hmod`；内部版本号仅用于构建追踪。不要为了绕过加载器而改变 ID、删除 WASM 导入或伪造哈希。

旧候选使用 upstream Horizon SDK c666da0，WASM 导入了 NCLR Native26.3 未实现的 `StockLayerDraw::draw_stock_layer`，导致所有标准库候选拒绝链接。NCLR 的私有 API 是独立的，不能用 upstream `fits` 证明 NCLR 可用。以下说明优先于 DEVELOPMENT.md 中旧构建记录。

1. 获取 [NCLR V2.2.1 源码](https://github.com/NativeCraftLauncherRust/NCLR/releases/tag/V2.2.1)，按 [私有 API 指南](https://github.com/NativeCraftLauncherRust/NCLR/blob/V2.2.1/docs/nclr-private-api-guide.md) 执行 `scripts/prepare-horizon.sh`。该版本 engine source_commit 为 aadd276b2e9e8137110dc5280e972b2c3569598d、upstream 基线为 2da1c007d805b4090fc10812762944a3d1a59667。
2. 在准备后的 engine 中以 Rust 1.99.1 构建 `cargo build --profile fast -p cargo-horizon-mod --bin cargo-horizon-mod`，以及 `cargo build --profile fast -p horizon-mod-wasm --features release-verifier --bin nclr-wasm-verify`。在本项目创建 `.horizon/sdk/api` 指向 engine 的本地链接。
3. 从相同版本官方 IPA 提取实际游戏使用的三个标准库成员。在 `tools/build_candidate.py` 中核对 SHA256（取自用户加载日志及官方发布清单）；脚本在 engine/target 中按官方 smoke fixture 构建，避免回退为 upstream SDK。
4. `cargo +1.99.1 test --lib` 后运行 `python3 tools/build_candidate.py --engine <engine> --std-dir <std目录> --output <输出目录>`。必须通过官方 HMOD 检查和 NCLR 自带 nclr-wasm-verify 的真实 WASM 链接/初始化验证才能交付。iOS 实际进入存档及战斗实测另行验证。

## 兼容代码修复

- 五个物品使用动画回调遵循 NCLR 的 `ClientHost` 签名；玩家格挡与武器技能仍保留。
- 原版 API 的 `move_self` 不可用。受控飞行生物的短步进改为读取实体边界、逐步检测已加载位置和碰撞，再调用 NCLR 的原生传送；三叉戟激流使用真实速度推力，不再调用不可用的玩家位移。原生 Warden 挖掘姿势改用已有专用动画、停止导航及速度，然后按原计时销毁。
- Electrify 的停顿改为有界延迟队列，服务器可写 tick 中验证实体 UUID、存活和效果后停止导航与速度；Ground Stuck 已有服务器每 tick 的固定锚点逻辑。Null 的击退改读武器实际 Knockback 附魔等级，NCLR 暂不支持任意数据驱动击退附魔值查询。
- 当前源码以 NCLR 私有 API 编译并通过 122/122 Rust 单元测试；1090 资源 JSON、68 原版武器及 37 护甲参数静态核验通过。正式包已完成真实 WASM 链接、初始化与注册检查（如下）。
- 正式 WASM 构建成功（Rust 1.99.1，NCLR checkout 工具，13m43s）。包内 2,090 个 horizon 导入与用户原始 0.6.5 HMOD **完全一致**（集合逐项比对，无新增或缺失）；旧版触发的 StockLayerDraw 已不存在。新增两个 env Rust 符号均由游戏主标准库导出。官方 HMOD check、ZIP CRC、原 ID 与实际 WASM SHA512 均通过。官方 `nclr-wasm-verify`（`release-verifier`、Pulley64、64 MiB guest stack）已通过三个标准库的独立动态链接预验证，新包使用游戏主标准库 c1d04e08… 成功动态链接，API/初始化及注册全部通过。

- 发放包 SHA256: `de4764454d91d517ce46f09ed93f990ca724e265a511845bec4d47da5079fd0b`，WASM SHA512: `8b00fdaa51a8c5db88bae90f01fcc903efa35650538bbb1acd9349e8974dced5a7138f968ef8d0239b360bcdfdfc376695b65bb7cb560f039ad3201834f20d37`。实际在用户 iOS 设备进入存档和游戏玩法仍须实机体验，未宣称通过设备实测。

## 26.3 resource-only hotfix (preview.46-r1)

The iOS log at 10:10:11 confirmed WASM inventory loading and registrations succeeded, then `entity-types.json` overlay failed on `annoying_villagers_nclr:infected_the_most_moist_burrit0`: `minecraft:attack_damage` is not part of the native villager template. The body is already immobilized and has no attack AI in `possession.rs`, so remove only this unsupported property, retaining its type, health, movement and tracking radius.

Validation:
- Regenerated the actual 26.3 vanilla catalog using NCLR V2.2.1's `port/hzr-export/src/entity.rs` (official Mojang client archive SHA1 `e877b6a07acd633fb3bb475002175cec036e7b87`).
- Ran the release's `mod_entity_row` resource-overlay function in an isolated harness against every entity definition from both archives. Previous package: 96 rows, exactly 1 error, identical to user's log. Patched package: 96 rows, 0 errors.
- `tools/check_resources.py` now checks declared attribute names against `tools/nclr_26_3_entity_templates.json`, covering all 83 templates offered by the NCLR private engine patch. 1090 JSON documents and existing local references passed.
- Repack using `tools/repack_resource_hotfix.py` from the previous verified HMOD (input SHA256 `de4764454d91d517ce46f09ed93f990ca724e265a511845bec4d47da5079fd0b`). It compares every member after repacking: exactly one JSON changed, and the manifest and previously verified WASM SHA512 remain byte-identical. No guest rebuild or version/ID change is necessary for this resource-only hotfix.
- Result HMOD SHA256 `9cc254260b46033571e50949f6c5439c6e087239b0b5032d7bb59e83681ed542`; ZIP CRC passes. Delivered filename `烦人的村民.hmod`. The engine loader path implicated by the real device log has been replayed; complete iOS gameplay is not yet device-tested.
