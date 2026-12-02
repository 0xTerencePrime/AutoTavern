# 上一局战队输入契约

用于大小劫案；仅本分支 37.2-preview 开发候选。本局 `last_board`／`seen_board` 不能替代它。

```python
import json
import taverngym

# 每个座位一项；None 表示未知。DBF 必须是卡表中该普通／金色实体的编号。
history = [None] * 8
history[0] = {
    "mode": "solo",
    "minions": [
        {"dbf": 96758, "attack": 30, "health": 40, "bonus_keywords": 4096}
    ],
}
# 96758 为 Alleycat；4096 是坚韧位。上例仅一张，不能被提供小劫案。
game = taverngym.Game(42, previous_warbands_json=json.dumps(history))
solo = taverngym.BattlegroundsEnv(seed=42, previous_warbands=history)
batch = taverngym.BatchEnv(2, seed=42, previous_warbands=[history, [None] * 8])
```

模式只能为 `solo`，七张上限，DBF 必须是已定义随从；攻击 ≥0、生命 >0。额外关键词采用 `Kw::BONUS` 的位掩码：嘲讽 1、圣盾 2、风怒 4、复生 8、剧毒 16、坚韧 4096。此字段描述上一局结束时该卡的可见额外关键词；不接收旧附加脚本或 counters。未知 DBF／duos／多余字段／错误长度明确报错，不能静默丢牌。`Some([])` 对应 `{mode:"solo",minions:[]}`，与未知区分。

Game 的第三可选参数、底层 SoloEnv 的第四参数及底层 BatchEnv 的第六参数是 JSON 字符串；Python 高层两个环境接受上例普通 list/dict。Batch 最外层按 game index，第二层按 seat；不是按 controlled slots。旧无参数用法继续有效，默认所有座位未知。

Solo reset 与 Batch 自动重置**复用提供的历史快照**；不自动串接当前 episode，因为训练可能提前终止，且自动串接会让同一种子依赖之前未声明的运行。要使用下一份真实历史，创建新环境；Game 的完整存档包含历史，Batch load 后重置沿用载入的历史。这样 seed＋config＋history 可复现。`state_json` 是完整调试状态；`view(p)`／数值观察不得暴露其它座位历史。OBS-02 完成前，历史仅在本人的 JSON 视图中，尚未宣称固定数值观测完整。

加载先校验旧编号／卡表身份，再要求当前格式有匹配座位数的历史字段；缺字段不会伪造全部未知历史，而会拒绝加载。规则／来源／观测版本仍由 contract 包装校验。当前没有经审查的旧候选历史迁移器。
