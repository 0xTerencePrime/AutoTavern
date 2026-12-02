# 引擎对外契约

引擎是状态转移、合法动作、公开观测、保存恢复的唯一所有者。AI 和平台消费同一版本，不自行复制规则。

contract/engine_contract.py 实现带身份的 save/trajectory/model envelope；规则哈希、卡表、观察和动作标识及构建身份必须记录。原有裸 Game.from_json 不能被误当跨版本验证器。消费者必须明确采用契约层，迁移前旧入口尚未全量接入。

变更兼容性说明必须同时回答：旧存档能否继续、旧模型的特征/动作是否仍成立、规则是否变化、是否需要升级 envelope。未知组合默认拒绝，显式迁移保留 MIGRATED 标签。

源码和编译结果分开版本记录；卡池/补丁号不是推理包版本。正式发行由平台锁定已经分别验收的组合，引擎 main 更新不改变线上游戏。

37.2 实施分支将 CardId 编码升级为 2（16 位定义 + 4 位副本）。旧裸状态及旧 TavernBench 状态明确拒绝；`migrate=True` 不能完成编号转换。旧评测使用原引擎复现，不能用新规则续跑后仍引用旧成绩。TavernBench 工具返回 `state_incompatible`，当前状态仍支持正常模拟。原始发布夹具与标签没有改动。

37.2-preview.17 的模型卡升级为 `bgops.model/v2`，新增标准化 `configuration_sha256`：训练和验收都应传入实际 `config`，例如 `model_card(config=taverngym.season_372_config())` 和 `check_model(card, config=...)`。省略时指当前引擎默认配置。卡池 profile、时空／饰品时序即使在同一二进制内也必须一致；旧 v1 模型卡默认拒绝。显式迁移只返回 MIGRATED，不转换模型权重。带 `trained_on` 的历史身份在省略 config 时使用其记录的默认配置哈希；不要用当前引擎替未知历史配置补真值。

静态卡表 schema 2／68 列，须用 `card_static(profile=config["pool_profile"])` 取得对应来源位；详细表 schema 2 的 `global.pool_profile` 显示实际选择。保存／轨迹 envelope 保持 v1，状态与轨迹本来就携带配置；这不是旧裸状态跨规则可直接继续的承诺。完整边界见 [季节卡池](patch_37_2/POOLS.md)与[观测契约](patch_37_2/OBSERVATION.md)。
