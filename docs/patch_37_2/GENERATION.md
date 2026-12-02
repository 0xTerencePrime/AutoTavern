# 生成来源自审：轮出不等于删除

本页是 POOL-01 后的源码路径核对，按函数名定位；不必通读 4,282 定义。当前测试与制品身份以 [PROGRESS](PROGRESS.md) 为准。本轮修复的两处时空报价边界见 E41／S15-0091～0093。

## 一个必须保留的旧定义

意外元素 `BG26_175` 已从季节普通池移出，但新主条目整蛊灶火 135872／135873 的使命仍明确生成它；保留的意外肖像 `BG30_MagicItem_555` 也直接给予它。因此不能将所有 Removed 卡设为“任何地方都禁止”，更不能删除定义或重排索引。根资格、显式授予、历史输入分开建模。

最短证据：`content/season_37_2.rs` 的 `entry(135872, ...)`、`content/trinkets_p1.rs` 的 Surprise Portrait；`tests/season_372_shared.rs::keyword_gains_ignore_repeats_count_each_new_keyword_and_latch_the_mission` 直接检查普通／金色奖励为 `BG26_175`。旧池成员在 `old.coverage.jsonl` 的 Removed 行，新来源分别在 `pool.roots.jsonl`。上述都是预览引擎的已测行为，不能外推为所有未发布衍生物已解决。

## 已核对的共用入口

以下源码均在 `crates/taverngym/src/`；“来源”说明实际筛选位置，不表示客户端精确概率已证明。

| 入口 | 实际来源与边界 | 应继续留意 |
| --- | --- | --- |
| `engine.rs::random_minion` | 只遍历由 profile 构造的 `g.universe`，排除生成随从自身；权重按剩余池副本，耗尽时均匀回退 | 副本耗尽和随机生成权重仍是继承约定 |
| `engine.rs::random_spell/spell_cands` | 只遍历 `g.spell_universe`，扣已持有／店内副本；普通新法术大厅条件已在构池应用 | 7 星法术数量借用 6 星；不是新增官方定数 |
| `content/timewarp.rs::eligible/offer` | profile、段位、类型门槛、英雄、战队及前战条件；明确第二技能目标和费用形状 | 分布与 hand 计数惯例见 TIMEWARP；不能把最多类型当免门槛 |
| `content/timewarp.rs::discover_cards/random_minor_two_cost` | 同一 visit 资格；排除全部第二技能；发现有多选偏好，单张变形无全店名额约束 | 发现／卷轴是否应使用同一资格仍是候选政策 |
| `content/tw_quilboar_neutral.rs::minor_timewarp` | profile＋大厅＋脚本；排除第二技能，不套玩家持有类型和战队人数条件 | 旅者／泽鲁斯与卷轴的区别未获客户端裁决 |
| `content/tw_spells.rs::discover_made` | 只从 `g.universe` 取有副本候选；7 星资格改用所选 profile | 具体发现的 tier／金色转换按卡脚本 |
| `flow.rs::lobby_heroes` → `content/mod.rs::hero_power_pool` | 来源池＋大厅禁配＋英雄条件；技能发现与新旧第二技能共享 | 显式诊断 hero_pool 可绕过自然选择，不能当可达证明 |
| `content/quests.rs::buddy_pool` | 从大厅英雄的 buddy 关联选已实现且非禁用／非绑定技能伙伴 | `buddies_c.rs::power_buddy` 是当前技能的明确伙伴关联，不是随机全池 |
| `flow.rs` 饰品构池／`trinkets_p6.rs::upgrade_to_greater` | 初始、动态和升级回退均读 profile；保留排除列表及类型条件 | 马林／扣子仍能访问；不能因普通饰品关闭而删除饰品脚本 |
| `content/mod.rs::give_random_spellcraft` | 按 profile 分开缓存来源根的 spellcraft 关联 | 两个当前普通池都没有此类根，空结果不证明未来非空池正确 |
| `content/darkmoon.rs`、`quests.rs`、`starcraft.rs` | 奖品／任务／升级按自己的类型和专属条件选择；不是普通商店池 | 保留旧定义有实际需求，不能自动套季节 minion/spell 标志 |
| `content/naga.rs::sirens_song` | 明确复制自己酒馆中的活体，排除扎尔吉拉普通／金色；复用 `full_copy/add_to_hand` | 普通复制 1 份，金色 2 份；保持光环与溢出归还。来源随从仍不入季节池，见 PATCHFIXES |
| `history.rs` → `content/season_37_2_history.rs` | 用户明确提供的同模式历史，以 DBF 校验；允许已轮出牌 | 未实现历史脚本仍不能凭当季根隔离被认证；资料缺口单列 |

源码查找覆盖了直接 `.pools` 使用、全表枚举、共享随机函数和被轮出 ID 的明确生成调用。读取全表的 `acts_whenever`、`hp_limits` 是行为／界面缓存，不是额外来源池。保留的 `hero_power_named` 查询不再用于第二技能法术发放。

## 验证能说明什么

POOL-01 的 50 seeds × 4 配置中，记录到的新／旧改动直接动作与 18 个隔离根及其金色集合交集为空。它只覆盖实际记录到的直接动作；不能证明自动触发、全部输入或全部历史牌从未涉及未知规则。后续报价修复的整池结果另记新制品，不能沿用旧计数冒充重跑。

READY-01 又对官方点名的海妖之歌补齐复制来源与目标过滤，并按双语 BG 证据解封雏龙。最新 17 根隔离和整局结果见 [UNRESOLVED](UNRESOLVED.md) 与 [ready.fuzz.json](ready.fuzz.json)；保留上述 POOL-01 历史统计，不把 18 改写为新结果。

剩余问题应继续按已有日志 ID 追加：缺失新 token／金色、地区效果范围、克苏恩护甲、ghost 生命周期、偏折自身召唤、尤格概率、上述发现／随机生成政策。正式客户端首分歧回放和 Claude 独立审核尚未完成。隔离名单缩小可用范围，但不缩小全季完成目标的分母。
