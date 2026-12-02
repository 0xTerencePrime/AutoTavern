# POOL-01：可选择的新赛季卡池

本批池设计始于 `37.2-preview.17`，后续 preview.18 修正报价资格／费用边界（E41），preview.19 补回翡翠始祖雏龙（E42）；preview.20 禁用普通黑暗发现、解封鳞甲龙君/姆诺兹多及用户要求的伊特努丝（E44）；preview.21 用官方金色新资料解封神圣火花机器人（E45）；preview.22 接入客户端 258741、英文优先与上线禁用表（E47/E48）；全套验收与制品身份见 [PROGRESS.md](PROGRESS.md)。这是公告与已确认行为的预览子集，尚非完整正式赛季。`Baseline` 只保留基线池资格；同一二进制的卡牌脚本和数值已经更新，不能用它复现旧版本成绩。

## 先看这三份账本

| 文件 | 用途 |
| --- | --- |
| [pool.roots.jsonl](pool.roots.jsonl) | 865 个声明来源条目：每行含 pool、CardID、DBF、公告 ref 或基线承接、可用／隔离及原因；生成器唯一的赛季资格输入 |
| [pool.review.json](pool.review.json) | 各池数量、未知时空成员、英雄护甲冲突、全局未决项；不能只读可用数量 |
| [pool.associations.jsonl](pool.associations.jsonl) | 233 项关联种族／大厅条件差量及双语来源；关联种族不替代真实种族 |

| 来源池 | 声明条目 | 可用预览 | 隔离 |
| --- | ---: | ---: | ---: |
| 普通随从 | 242 | 239 | 3 |
| 7 星随从 | 12 | 12 | 0 |
| 酒馆法术 | 74 | 74 | 0 |
| 英雄 | 118 | 118 | 0 |
| 饰品 | 214 | 214 | 0 |
| 时空酒馆 | 205 | 201 | 4 |
| 合计 | 865 | 858 | 7 |

数量是不同来源条目，不是单局报价数或行为覆盖率。英雄、种族、星级、持有状态及其它报价条件继续在运行时筛选。金色保留关联定义，不作为额外普通报价。原 4,285 身份索引全部保留，E47 追加 5 条至 4,290；7 个禁用来源根中 5 项待规则证据，2 项为明确官方禁用。

普通池以固定基线加公告增减；时空池采用明确的 New／Returning 清单。161 条 Removed 公告对应 166 个定义，已逐项确认在新 profile 无来源池资格；行为历史保留。两张未被新清单提到的旧时空牌 Murcules 127181、Nest Swarmer 129578 单列未知，不推测回归。E47 解封 8 项原隔离，包括克苏恩 12 护甲和被动技能；E48 禁用希尔瓦娜斯之力／时空劫掠者，恢复最后的生物 7 星来源。隔离直接根不代表已经证明所有间接生成和复制路径都避开未知规则。逐项解封条件见 [UNRESOLVED](UNRESOLVED.md)。

E39 当时 841／847 个可用来源根有固定分页 gallery 双语配对；E44 新解封 3 根的证据逐项见 RESOLUTIONS；E45 神圣火花机器人补充查询及金图见 REFRESH_20261129。补充其 148 项关联差量，再加回归详情和新法术共 233 项；大量有种族随从只是补齐重复关联位，不应称为 233 个玩法修复。穆克拉的 BEAST 关联遵循已有可选 `hero_type_filter`；强制 `lobby_req` 不受该开关影响。N'Zoth 普通／金色客户端身份、阈值与核心候选已有场景；复杂时序和多实体边界仍未定，不加入自然分配或编造权重。

## 使用与兼容

```python
import taverngym
from contract import engine_contract

config = taverngym.season_372_config()
env = taverngym.BattlegroundsEnv(seed=1, config=config, include_details=True)
width, static_bytes = taverngym.card_static(profile=config["pool_profile"])
metadata = engine_contract.model_card(config=config)
engine_contract.check_model(metadata, config=config)
```

Rust 对应 `RulesConfig::season_372_preview()`。默认仍为 Baseline、时空总开关关闭、普通饰品 6／9 回合；预览预设开启时空 6／9、关闭普通饰品报价（0／0）。马林第 5 回合与扣子第 8 回合的专属饰品照常走各自技能。普通黑暗发现按钮按用户明确指令禁用；卡牌直接授予的黑暗之赐照常执行。伊特努丝的未证实时序采用明确预览约定，见 RESOLUTIONS。

`RulesConfig::pools` 是统一选择入口，初始池、时空动态候选、7 星发现、饰品替换和 Spellcraft 缓存均按 profile 选择。缓存按 profile 分开；当前两个池均无普通 Spellcraft 来源根，不能把空池测试算作完整生成证明。`hero_pool` 等显式诊断覆盖仍可强制输入，不能把人为构造状态当成自然可达性证据。

新资料结构只有 `season_pools` 与显式 `grants_hero_power`。前者由账本生成并独立于脚本是否存在；`AllVanilla` 也不能自动解封隔离根。后者让旧 12 张和新 5 张第二技能法术共用脚本和资格检查，避免依赖旧 CardID 前缀或解析卡文。既有规则钩子继续复用，不另造卡牌解释器。

静态卡表仍为 schema 2／68 列，但 `pool.*` 随所选 profile 输出；详细表 schema 升为 2，`global.pool_profile` 显式区分 0／1。模型 envelope 升为 `bgops.model/v2` 并核对标准化配置哈希，防止同一二进制在不同卡池／时序间静默切换。旧模型卡默认拒绝；显式 `migrate=True` 只标记 MIGRATED，不转换权重。保存与轨迹 envelope 未改版，原状态已携带完整 cfg。

## 最短审查路径

- 数据生成：`tools/gen_season.py::apply_reviewed_pools/validate`；检查隔离根不能被 overlay 重新打开，以及 ledger 与运行时完全相符。
- 行为：`config.rs::PoolProfile`、`flow.rs::hero_fits_from/start_turn`、`content/timewarp.rs::is_power/eligible`、`content/hero_powers.rs::power_of`。穆克拉复用真实酒馆法术香蕉果盘，2 张给自己、1 张给其它存活玩家。
- 场景：`crates/taverngym/tests/season_372_pools.rs`；Python `tests/test_season_pool.py`；第二技能内部单测在 `timewarp.rs`、`tw_quilboar_neutral.rs`；穆克拉在 `complex_interactions.rs`。
- 失败：S15-0081～0087。特别检查 turn=0 曾错误触发大型饰品，以及旧时序测试随机买到旅行券的夹具问题。原失败未删除。
- 回退：不采用该预设即可保留基线池选择；要复现历史规则，必须回到对应历史引擎制品，不能只切 profile。main 和生产入口未切换。

本批整池 fuzz 使用同一组 50 seeds × 4 配置，并不等于 200 个独立 seeds；两个 ContentMode 可能产生相同轨迹。每隔 64 动作检查详细表宽度和局部引用。实际完成局数、动作量及失败结果以 PROGRESS 和原日志为准，随机对局不替代逐卡规则或客户端首分歧对照。
