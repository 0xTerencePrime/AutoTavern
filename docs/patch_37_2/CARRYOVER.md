# 进入 37.2 前的规则差量

> 当前状态已叠加 12 月 1 日上线热修（E48）：最后的生物解除禁用，127401／136304 新禁用；见 [CLIENT_258741](CLIENT_258741.md)。下文为原承接审计的历史事实。

本页记录较早热修如何承接至 37.2；当前资格与后续覆盖以卡池账本和较新的官方证据为准。

## 官方复核

[37.0.3 官方热修帖](https://www.reddit.com/r/hearthstone/comments/1xyp7gr/3703_hotfix_patch_rolling_out_on_november_17/)（HearthstoneTeam，11 月 17 日）确认：Snarky Shark 改为 5 星、Felboar 每 4 次法术吞食、Sanguine Champion 的血宝石增益为 +1/+1；另有 24 个饰品费用、Emergency Gearblade 轮出、未知宝珠／预言魔杖大厅条件、Kith'ix 的畸变怪大厅条件，以及第 9 回合之后四张黑暗之赐候选的类型限制。实现时逐项叠加至基线，再应用较新的 37.2 规则。

[官方禁用表](https://us.forums.blizzard.com/en/hearthstone/t/bans-what-and-where/151289) 此次读取显示：11 月 18 日 Putricide Sticker 已解除禁用；The Last One Standing 自 11 月 16 日禁用。当前表仍列两款 Kiri's Double Eclipse 及 Gentle Djinni。37.2 公告明确重做并回归 Gentle Djinni，因此不能不分生效时间地复制当前服禁用表到未来赛季；该项须与 37.2 生效公告／卡池再次对照。

这些条目加入差量工作范围，**尚未宣称实现或验证**。旧版饰品系统虽然退出常规轮次，Marin／Buttons 等来源仍可能使用饰品，不能因此忽略保留饰品的费用修正。金色数值仍按各自卡文取证，不机械乘二。

## 审阅位置

- 数值输入见本页官方链接与 [来源账本](sources.json)。
- 来源资格与排除见 [卡池说明](POOLS.md)。
- [实施进度](PROGRESS.md)、[追加式问题日志](FAILURES.jsonl)

37.0.2 原 overlay 和 legacy 不修改；旧包／原提交仍可选择。当前根目录是新候选的开发分支，消费者不会自动切换。


2026-11-25 00:19 补证（尚未实施）：[官方英文 API](https://hearthstone.blizzard.com/en-us/api/cards?locale=en_US&gameMode=battlegrounds&ids=80755,80773,110664,110665,132804,132805) 与中文 API 均确认金色 Felboar 110665 也是每 4 次法术触发，收益双倍；金色 Sanguine Champion 80773 的额外宝石数值为 +2/+2；Snarky Shark 两种形态均 5 星。原响应 `carry_hotfix_en_US.raw` / `carry_hotfix_zh_CN.raw` 已进入 sources.json，解除 PR #7 留下的这两处金色资料缺口。本轮只补来源，随后实施不能沿用本轮 COPY-02 的测试结果。


2026-11-25 后续实施（取代上方“尚未实施”的历史状态）：上述热修、24 项报价、禁用／解禁与来源限制已写入开发候选，10 个专项场景见 `tests/season_372_carryover.rs`。完整验证以 PROGRESS 最新制品为准。加重护手现在 5 费，超过 Kiri 的 4 费上限；历史三实例兼容性保留为底层替换／存档测试，当前菜单明确不提供它。两款 Kiri 仍在禁用池外。本记录不改变默认规则档。
