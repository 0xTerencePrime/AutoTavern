# Ghost 全局成长与导入边界

实现入口在 `crates/taverngym/src/engine.rs`，专项测试在 `crates/taverngym/tests/season_372_ghost.rs`。当前批次的完整验证／制品以 [PROGRESS.md](PROGRESS.md) 为准；不能把一组专项通过当作全季完成。

## 已复现的问题与共用修复

S15-0074：`bump_player_stat` 原先在 `owner[side] == None` 时直接返回；`new_minion` 也只读取实际玩家统计。四项原始失败覆盖戈德林、自动机、永恒骑士和外部快照已有增益，日志 `ghost-reproduce.log`。

现在 `GhostBonuses` 持有本场独立统计；`combat.rs::simulate_combat_mode` 在绑定 `ghost_of` 后、开战事件前初始化。`player_stats/player_stats_mut` 给卡牌脚本读取／修改计数，`bump_player_stat` 负责身体的全局增益重算；`new_minion/summon/fresh_full_copy` 共用这些值。现有 owner 和玩家钩子资格保持原样，未用复制的完整 Player 冒充活跃玩家。

| 输入 | 当场处理 | 不能声称的范围 |
| --- | --- | --- |
| 映射到淘汰玩家 | 复制已知统计及计算既有身体加成所需的静态数据；成长只重算战斗副本和后续召唤 | 不打开英雄／饰品事件和手牌；本场全局统计不写回淘汰玩家 |
| 只有外部战队 | 保留每个已有身体无法拆解的 `pbonus`；局部增量可传播，完整复制保留该残余 | 未提供的历史不会被还原；新实体只取可知的成长 |
| 未映射的自动机 | `automaton_entered` 明示的在场数量给出已召唤次数下界；其余未知历史只留在旧身体及其完整副本 | 未来自动机可能缺少未提供的更早召唤历史；没有从当前身材反推一个伪精确计数 |

排队期间的全局成长也是共用问题（S15-0075）：2/2 土狼等待空位期间获得 +5/+5 全局野兽增益，旧代码实际召唤仍为 2/2。非自动机在入场时同步当前增益；自动机在成功入场增加召唤计数后同步，以免把自身进入误算为额外成长事件。普通玩家和 ghost 均覆盖，首次失败保留于 `ghost-second.log`。

S15-0071 另修正开战后快照导入：`Ctx::from_started_combat` 保留已给的每战使用次数，新战斗仍清零。它不恢复输入中不存在的开战历史或等待队列。`season_372_timing.rs::post_opening_import_keeps_supplied_combat_uses_but_a_new_battle_resets_them` 用已耗尽三次的风笛手验证两条路径。

## 最短抽查路径

`season_372_ghost.rs` 的八个测试覆盖：有历史的戈德林当场增益／后续召唤／下场重置；无历史输入的既有属性与完整复制；新自动机和复制计数；已知自动机／永恒骑士历史；未知自动机旧身材；污染折磨者普通／金色读取弃牌历史、鲜血宝石成长；连续美味龙虾亡语；普通玩家及 ghost 的排队增益。

还加强了 `season_372_timing.rs::highest_stat_combat_copy_is_a_new_automaton_summon_without_pool_debit`：使用非空 `pool_parts` 检出旧克隆残留。旧 `summon` 本来就无条件增加自动机计数，因此此前只有计数的断言不够证明该克隆缺陷；此审查更正追加在 S15-0070，没有删除历史记录。

## 仍需正式交互证据

这些回归证明代码的局部状态传播，未证明所有 ghost 生命周期。[35.0 官方公告](https://hearthstone.blizzard.com/en-us/news/24267727/35-0-patch-notes) 明确修复 Haunted Carapace 在成为 Ghost 后仍保留；该法术当前仍是 inactive 历史缺口（E38／S15-0073）。不能从这一句推出所有临时效果、全局统计和单体永久增益的跨战斗政策。

本场独立全局统计每次从已知快照重建，是当前候选约定。既有 `owner_turn` 冻结、`warband_minion_mut` 永久单体写回、低生命／饰品静态加成的 ghost 适用范围，以及缺失历史的外部输入，仍需实战首分歧对照。`season_372_copy.rs::mapped_ghost_keeps_effects_from_its_last_turn_while_living_owner_expires_them` 是实现约定回归，不是官方裁决；`mechanics.rs::the_ghost_stays_the_last_opponent_after_its_combat` 只验证对手身份。Claude 可从这些函数按需展开。
