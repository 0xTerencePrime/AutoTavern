# 37.2 公告十项修复的自审

依据固定 `notes_en`／`notes_cn` 原响应和 [官方公告的 Battlegrounds 修复段](https://hearthstone.blizzard.com/en-us/news/24316976)。这些条目原来仅在 PLAN 列为核对任务；本批补为可执行场景。不要把客户端曾有的 bug 自动认定为本仓库也有。

以下函数均在 `crates/taverngym/tests/season_372_patchfixes.rs`，文件共 16 个测试。测试正常通过的历史行为称为“未复现”；不是本轮新修复。完整编译／整局验收另见 PROGRESS。

| 公告项 | 本仓库审查结果 | 测试函数定位 |
| --- | --- | --- |
| 扩音机光环：合金、海妖之歌、首回合设置属性 | 合金和设置属性原本正确；海妖之歌无脚本，已补普通／金色复制，复制后光环只计一次 | `volumizer_triple_*`、`siren_copy_*`、`first_turn_stat_*` |
| 铁杆匪徒的招募阶段触发 | 未复现；只有战斗中的第二次击杀发奖 | `henchman_rewards_*` |
| 无其它伙伴时打出星探 | 未复现；可出场，空目标不阻止出牌 | `talent_scout_is_playable_*` |
| 6 星三连奖励混入 5 星 | 未复现；跨 20 个种子只给 6 星选项 | `tier_six_triple_reward_*` |
| 两张副厨师长贴纸只多用一次技能 | 未复现；实际执行三次技能，第四次拒绝 | `two_sous_chef_stickers_*` |
| 阮大师选鼠王后停止换技能 | 未复现；强制鼠王选项后连续两回合仍生成选择 | `nguyen_keeps_offering_*` |
| 无友方机械时应急锯刃施放到酒馆 | 未复现；店内有机械也不施法 | `gearblade_does_not_cast_*` |
| 炫彩机器人响应敌方条件 | 未复现；敌方施法不触发，自身施法产生卫星 | `glambot_ignores_enemy_*` |
| 乌祖尔贴纸吞噬不触发吞魔之爪 | 未复现；实际出牌／吞噬给予属性与额外关键词 | `urzul_sticker_consumption_*` |
| 顺劈相邻伤害携带烈毒 | **真实复现并修复**；主目标受烈毒，邻居只受数值伤害；主目标圣盾时不消耗烈毒 | `cleave_venom_only_*`；额外测试保留致死数值和旧 Poisonous 的区别 |

顺劈修改共用的伤害入口，移除 `keep_venom`，仅相邻击使用 `Ctx::cleave_damage`。原 `mechanics.rs::n7_cleave_carries_venomous_and_n6_damage_triggers_wait` 的旧预期与公告冲突；已改名并改为两个邻居存活。S15-0095 保留旧提交和首次失败，不能把改断言当作无依据地绕过失败。

海妖之歌复用 `Ctx::full_copy/add_to_hand`，增加 `TargetSpec::TavernExcept`，动作掩码与实际目标使用相同排除条件。已验证普通／金色、禁止复制扎尔吉拉两种形态、活体属性复制、满手只占用实际留下的副本，以及塑造法术来源。扎尔吉拉仍不在季节普通或七星来源池中。

失败记录：S15-0094 雏龙遗漏；0095 顺劈规则；0096 复制来源缺脚本；0097 乌祖尔夹具混入愤怒编织者的自身成长；0098 商店目标使用 slot ID 的夹具误诊及更正；0099 随机大厅未提供机械池副本。所有中间日志保留，详见 FAILURES。
