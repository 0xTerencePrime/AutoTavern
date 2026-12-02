# 试玩已确认的新赛季机制

这是本分支的八人单人模式预览，七个座位由已有脚本对手控制。已公开可确定的内容可玩，伊特努丝也已可选（自动施放/后续访问采用显式预览约定，见 [RESOLUTIONS](RESOLUTIONS.md)）；缺资料和冲突的牌单列于 [UNRESOLVED](UNRESOLVED.md)。不是正式完整赛季，不连接暴雪客户端。

在本分支仓库根目录，用 Python 3.10 或以上（示例用已验证的 3.12）创建独立环境并安装：

```bash
python3.12 -m venv .venv-season-372
.venv-season-372/bin/python -m pip install .
.venv-season-372/bin/python -m taverngym.play --season-372 --seed 1
```

按屏幕上的动作编号选择英雄、购买、出牌、选目标和结束回合。`b` 让电脑走一步，`auto` 托管余下对局，`q` 退出。`--seat 0` 到 `--seat 7` 选择控制哪个座位。只展示该座位的玩家视图；目标用战场／手牌／酒馆位置和卡名区分。现有默认配置不因安装而切到新赛季，使用者需明确给出 `--season-372`。

无人操作的整局检查：

```bash
.venv-season-372/bin/python -m taverngym.play --season-372 --seed 373909 --auto --json
```

输出含 `natural_end`、全部名次、回合、动作数、配置和 native 源码指纹。触发回合／战斗／招募保护或驱动停止时不能当成正常完成；命令以非零状态结束。JSON 模式需配合 `--auto`，普通人工退出不会冒充完成。

Python 调用仍用原有 `Game`／`BattlegroundsEnv`／`BatchEnv`，传入 `season_372_config()` 即可；见 [POOLS](POOLS.md)。试玩客户端在 `python/taverngym/play.py`，没有新造游戏状态或规则解释器，也不改外部 Unity 或生产服务。

验收入口：`tests/test_season_playability.py` 检查实际英雄选择、两段时空报价、正常终局、合法动作、数值观测，以及回合 6 保存后逐动作一致续玩。全套结果、版本和哈希见 [PROGRESS](PROGRESS.md)。

本批禁止普通黑暗发现按钮；卡牌直接授予仍有效。成长软泥和恩佐斯的候选测试并不表示自然池启用；缺少的资料见未决清单。
