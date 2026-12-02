# 37.2 时序审阅入口

OLD-06 补完公告剩余 11 条空位时序行。证据是 E37 与 [timing.bg.details.jsonl](timing.bg.details.jsonl)，正式来源池仍另审。全套测试和制品状态以 [PROGRESS](PROGRESS.md) 为准。

最短代码入口：`crates/taverngym/src/engine.rs::when_space/flush_waiting`、`combat.rs::run/start_of_combat`。所有等待请求共用开战屏障，死亡批次中仍先执行亡语、复生，最后提供空位。

| 判别点 | 测试入口 |
| --- | --- |
| 四个被动／欠账英雄技能，复制体不能再次加入开战钩子快照 | `combat/season_372_timing_tests.rs::all_four_passive_or_owed_hero_waiters_follow_board_opening_effects` |
| 泰隆复活体不吃之后的开战增益 | 同文件 `teron_exact_copy_misses_later_board_opening_buffs` |
| 甲虫、自动机和手牌召唤不能提前吃奥术师法术 | 同文件 `beetles_*`、`automaton_portrait_*`、`sungill_*` |
| 天灯首只召唤的捕获体与原体分开，复制不循环 | 同文件 `both_lantern_definitions_*`；集成文件 `lantern_uses_reset_*` |
| 砰砰遥控器保留附魔、清死亡标记、每战一次 | 同文件 `boom_controller_*` |
| 复仇就绪也必须等待开战屏障 | 同文件 `stable_amalgamation_*`（6 次预置计数＋真实第 7 次死亡） |
| 亡语和复生优先占空位；新自动机复制重新计数 | `tests/season_372_timing.rs::waiting_summons_*`、`highest_stat_combat_copy_*`、`teron_resummoned_automaton_*` |

上述 unit 路径从 `crates/taverngym/src/` 起；集成路径从 `crates/taverngym/` 起。8 单测＋5 集成测试包括注册缺口守卫；没有正式客户端回放，也没有独立审核批准。

五个原缺脚本定义位于 `content/trinkets.rs`。Boom Controller 使 `engine.rs::resolve_deaths_inner` 按需保留完整死亡快照。Drek'Thar／Vanndar 与 Teron 改用 `full_copy_for_summon`，清新实体不应继承的自动机参与位及卡池份额，同时保留效果附魔。

两版天灯都有基线定义；当前官方接口只返回普通版 114208。第二版 115247、砰砰遥控器 113095 仍沿基线效果实现且保留来源边界，不据此声明正式卡池已纳入它们。触须的动态 2/2 也来自基线，API 空数值不能用作数字依据。

额外发现的开战后导入次数清零问题见 S15-0071，下一批优先复现；本页不宣称所有战斗入口已正确。历史 12 个未实现法术另列 [historical.stat_spells.jsonl](historical.stat_spells.jsonl)，其生成资格与最终池一起复验，不删定义、不算作完成脚本。
