# 回归复用审阅索引

本页对应 OLD-05；最终是否通过以 [PROGRESS](PROGRESS.md) 的制品及测试记录为准。不是独立审核，也不是正式客户端对拍。

101 条剩余直接回归公告已建立逐项入口：[reuse.behavior.jsonl](reuse.behavior.jsonl)。每行只保留 ref、字符串卡号、DBF、源码文件、代表测试及限制；双语卡文与身材沿用 [reuse.bg.details.jsonl](reuse.bg.details.jsonl)，不再复制整表。测试名称来自实际断言审阅；最初自动检索只提供候选位置，不能把偶然当作测试材料出现的卡牌计为直接验证。

```bash
# 一张牌的最短行为入口
jq -c 'select(.id=="BG34_Giant_679")' docs/patch_37_2/reuse.behavior.jsonl
# 当时发现哪些定义没有脚本：保留旧提交与 native hash，不覆盖历史
jq -c 'select(.implemented==false)' docs/patch_37_2/reuse.audit.jsonl
# 正式轮换独立于脚本复用
jq -c 'select(.pool_status=="rotation_pending")' docs/patch_37_2/old.coverage.jsonl
```

## 必须抽查的修复

| 项目 | 修正／最短入口 |
| --- | --- |
| 金色奇美拉两次增益 | `content/tw_demons.rs` 两次独立选取／buff；`season_372_reuse_audit::golden_chimera_repeats_stat_events_for_held_astrogill` 区分 +3/+2 与 +6/+4；S15-0060 |
| 时空赢家实际存活 | 复用 `Script.combat_survived`，在 `Player.survival_rewards` 记原实体 ID；下一次开战清理，回合开始消费。复制、未参战、死亡、截断不能领奖；S15-0061 |
| 战斗次数被永久复制 | `flag::COMBAT_USES` 只清战斗次数；`Ctx::new` 与从手牌进入战斗时重置。风笛手、跟班、帕格、海玻璃、原型机与鲷鱼共用；成长型 counter 保留；S15-0062 |
| 召唤前提 | `CombatStats.summons` 经 `apply_combat_result` 保存到 `last_combat_summons`；未知／截断为 None。丛林之王、塔穆佐、卡拉瑟雷斯的报价条件读取它；不能用死亡数、当前场面或招募召唤替代；S15-0064 |
| 利牙鲷鱼缺脚本 | `season_37_2_minions.rs::queue_snapper` 复用统一空位队列，金色两只普通 3/1，立即攻击；开战排队等待全部开战效果；S15-0063 |

以上路径从 `crates/taverngym/src/` 起；专项测试在 `crates/taverngym/tests/season_372_reuse_audit.rs`，开战顺序单测在 `combat.rs::timing_tests`，报价前提在 `content/timewarp.rs::prior_game_tests`。完整源头与候选约定见 E36。

## 可以沿用及不能据此声称的内容

- 七张回归的第二英雄技能卡沿用现有英雄技能注册，新增真实时空购买／费用／手牌／第二槽位测试，并激活伊莉斯的第二技能。英雄技能自身的原场景保留，不重写一套重复实现。
- 自动组装器复用磁力附加亡语及自动机历史；时空鳞甲复用 Spellcraft 生成／过期及永久关键词入口；恐惧卫士复用吞食；其余行给出已有场景。
- 八条数据改动行中的植物学家、邪火咒龙、祭品、气泡枪手、希尔梵补明确行为场景；吵吵模组与觅食者复用已有跨机制场景。觅食者在两节公告出现，行数不能当成不同卡牌数。
- 尤格转盘沿用的 19/19/19/19/19/5 概率没有官方来源；新测试仅证明指定奖励结果的金色翻倍。随机旅者／泽鲁斯保留既有 uniform／lobby-only 生成，卷轴当前采用报价资格／权重，两者边界仍需专门裁决；未用统一重构掩盖依据缺口。
- 同场战斗完整复制保留已使用次数，下一场才清除；鲷鱼来源在等待中离场会取消待召唤。两项为有明示测试的候选约定，仍需客户端交互回放确认。
- 内莉船员使用两个 15-bit 槽；目前 4,282 个定义没有越界，未来扩到该槽的上限前必须迁移，不能仅凭 CardId 的 65,536 容量承诺所有旧内部存储都同容量。

复用审核不会改变正式池资格，也不会删除轮出定义。回退仍使用 main／旧版本包，不修改任何生产目录。
