# OBS-02：具名数值观测与训练兼容性

首次实现为 Rust `1.2.0-dev.3736`／Python `1.2.0.dev3736`、规则 `37.2-preview.16`；POOL-01 的 dev3737／preview.17 补充实际卡池 profile。完整制品和验收状态以 [PROGRESS.md](PROGRESS.md) 为准。这里补充新机制的公开状态，不声称已经提供完整 Markov 状态，也不是可恢复战斗的存档。

## 修正与取舍

S15-0076：旧 `card_static` 硬编码 12 个关键词／11 个机制位，漏掉第 13 位坚韧和第 12 位使命。现在由 `Kw::NAMES`、`Mech::NAMES` 和 `Races::COUNT` 派生列数并导出具名列。静态矩阵 schema **2**，宽度由 **66 → 68**；行数为 `N_CARDS`（包含空行），第 0 行全零，其余为定义索引 + 1。原有字段含义保留，但若干列位置移动，旧静态特征模型必须拒绝直接加载。初次日志说明误写为 76 → 78，实际旧二进制输出为 66；S15-0076／0079 保留了更正和原始输出。

原固定浮点向量保留为摘要：相同身材但学会不同法术、附魔顺序不同，仍可能具有相同摘要。新补充表使用精确 **little-endian int64**，dev3737 的 schema **2**（在初版 1 增加 `global.pool_profile`），可变长度不静默截断。它能表达本批支持的实例和队列差异；调用方自行按 batch 最大长度填充、生成 mask，并按字段选择归一化。不要把节点号当连续数量，也不要排序破坏队列／附魔顺序。

## API 与最短入口

```python
import taverngym

schema = taverngym.observation_schema()
columns = taverngym.card_static_layout()
env = taverngym.BattlegroundsEnv(seed=1, include_details=True)
obs, info = env.reset(seed=1)
statistics = obs["details"]["statistics"]  # int64[1, named_columns]

batch = taverngym.BatchEnv(4, controlled=(1, 0), include_details=True)
tables_per_slot = batch.observe()["details"]
# 顺序与 batch.slot(i) 一致：游戏优先，内部按 controlled 的原顺序。
```

默认 `include_details=False`，既有训练脚本和机器人不自动改用新输入。两种 Python 包装都可主动调用 `observe_details()`。底层 `Game.observe_details(seat)`、`SoloEnv.observe_details()` 返回 `(表名, 列数, bytes)` 列表；底层 Batch 多一层 slot 列表。`python/taverngym/observations.py::decode_numeric_tables` 解码为二维 NumPy 数组，即使无行也保留列数。所有输出为只读采集后的独立数据；观察不修正或修改玩家队列。

`observation_schema()` 返回静态卡牌列、固定向量布局、详细表列名、版本、字节序、枚举和位字段名称。`contract/engine_contract.py::identity` 将这些纳入 `obs_encoding_sha256`；即使固定向量 shape 相同，列顺序或详细 schema 变化也拒绝旧模型。它只提供识别与拒绝，不自动迁移权重。

| 内容 | 表名／表达 |
| --- | --- |
| 全局计数与已知性 | `global`、`statistics`；62 个玩家统计标量；上一局与上一战召唤分别保留 known 位，未知不冒充零 |
| 身体、物品、选项 | `nodes`（53 列）、`roots`；身材、种族、关键词、使命原始进度、counter、永久／临时加成、已学法术与独立参数；真实商店报价 |
| 有序附魔／亡语 | `attachments`、`deathrattle_grants`；来源、参数、次数、到期；完整捕获身体通过局部节点引用 |
| 手牌与商店状态 | `hand_state`、`shop_state`、`queued_gifts`；锁牌、消费解锁量、持久变形、链接、冻结、单体折扣 |
| 延后效果与成长 | `next_minion_buy`、`battlecry_discounts`、`tavern_races`、`tavern_tiers`、`effects`、`scheduled`、`owed`、`survival_rewards` |
| 历史与选择 | `previous_warband`、`last_spell`、`pending`、`targets`、`discover_targets` |
| 其它已支持机制 | `revert_golden`、`deity`、`fodder_queue`、`card_counters`、`hero_powers` |

共 27 张表；精确列顺序以运行时 schema 为准，避免在文档复制第二套列号。卡牌身份使用定义索引 + 1，实例标志单列；实体和快照编号映射为本次观测内的节点行号 + 1，0 表示不存在或不可见。全局 ID 的平移不会改变输出。

## 信息边界与局限

只展开可见卡牌引用到的捕获身体闭包；迭代遍历防止深层捕获递归消耗调用栈。未引用捕获、猜牌正确答案、英雄技能 `memory/values`、对手手牌和未见战队不进入表。对手战队沿用 `Game::board_shown` 的可见性规则；显式侦察后才出现。猜牌答案不能因为保存在本人 Player 中就泄露。

详细表补充固定观测，不替代全部旧接口字段。技能 memory/values 中混有公开记忆和隐藏答案，本批统一省略，未来应逐技能分类；任务选项的奖励配对、底层 RNG、事件执行栈、未公开历史也没有承诺编码。不能将这些表称为完整状态或用它单独恢复引擎。

## 自审与验收定位

- Rust：`src/obs/{details,static_cards}.rs`；`tests/season_372_observation.rs`。验证法术身份、40 项附魔顺序、已知空历史、160 层捕获闭包、ID 平移、隐藏信息不变、排队法术参数和只读存档往返；过期队列元数据按默认值观察且不修改原状态。
- Python：`tests/test_observation.py`。验证坚韧／使命独立位、超过 float32 精度的整数、无效座位、single／batch／Game 一致、线程数不改结果、默认接口不变、静态或详细 schema 漂移拒绝旧模型。
- 初次编译接口误配和侦察夹具错误均保留在 S15-0077／0078；没有删除失败记录。最终全套结果、实际构建耗时与制品哈希在 PROGRESS／WORKLOG。

POOL-01 已显式暴露卡池选择：`card_static(profile="Season372Preview")` 返回该 profile 的来源位，默认参数仍为 Baseline。详细 `global.pool_profile` 使用 schema 声明的枚举 0／1。两者均只是来源资格，单局的种族／星级／持有条件还需运行时过滤；不能把静态 `pool.*` 当成当前所有可购买集合。模型契约同时核对实际配置哈希，见 [POOLS.md](POOLS.md)。
