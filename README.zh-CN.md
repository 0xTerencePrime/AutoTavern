<p align="center"><img src="docs/assets/autotavern-banner.png" alt="AutoTavern" width="100%"></p>

# TavernGym — 第 15 赛季公开预览

[English](README.md) · **简体中文**

[![版本](https://img.shields.io/badge/version-1.2.0.dev3743-blue)](pyproject.toml)
[![客户端](https://img.shields.io/badge/client-37.2.0.258741-blue)](docs/patch_37_2/CLIENT_258741.md)
[![Python](https://img.shields.io/badge/Python-3.10%2B-3572a5)](pyproject.toml)
[![Rust](https://img.shields.io/badge/Rust-1.98%2B-995c3c)](rust-toolchain.toml)
[![许可](https://img.shields.io/badge/license-MIT-cb963e)](LICENSE)
[![论文](https://img.shields.io/badge/arXiv-2610.33845-b31b1b)](https://arxiv.org/abs/2610.33845v1)

本分支在 [MCG-NJU/AutoTavern](https://github.com/MCG-NJU/AutoTavern) 上提供显式选择的
**37.2-preview** 单人酒馆战棋环境。它是尚有缺口的研究预览，不代表与正式服务器完整一致。
中英文卡文发生冲突时采用英文；不明确的结算保留为待验证项。

| 当前范围 | 数值 |
| --- | --- |
| Rust／Python 版本 | `1.2.0-dev.3743`／`1.2.0.dev3743` |
| 客户端／规则身份 | `37.2.0.258741`／`37.2-preview.22` |
| 卡牌定义 | 4,290 条；含空位哨兵的 embedding 大小为 4,291 |
| 审核过的来源根 | 865 项：860 可用、3 项交叉核对待定、2 项官方禁用 |
| 学习接口 | 245 个动作、3,857 个数值特征、124 个卡牌索引槽 |
| 历史 TavernBench | 960 题，其中 368 题为评测子集 |

恩佐斯尚不自然分配；软泥成长范围、部分时序与概率仍待确认，另有三张纳迦法术资格冲突。
参见 [未决清单](docs/patch_37_2/UNRESOLVED.md)、[生成的实现清单](docs/CONTENT.md)
和 [审查入口](docs/patch_37_2/REVIEW.md)。

## 安装和试玩

需要 Python 3.10 或更高版本及 Rust；Rustup 按 `rust-toolchain.toml` 获取固定工具链。
不需要原始客户端资源包。

```bash
git clone --branch s15-public-release https://github.com/0xTerencePrime/AutoTavern.git
cd AutoTavern
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install .
python -m taverngym.play --season-372 --seed 1
```

控制一个座位，与七个脚本对手进行对局。`b` 托管一步，`auto` 托管剩余对局，`q` 退出。
新赛季须显式选择，默认规则配置保持独立。详见 [试玩说明](docs/patch_37_2/PLAY.md)。

```python
import json
import taverngym

game = taverngym.Game(1, json.dumps(taverngym.season_372_config()))
while not game.is_over():
    for seat in range(game.num_players):
        if game.needs_action(seat):
            game.step(seat, game.bot_action(seat))
print(list(game.placements()))
```

`Game`、`BattlegroundsEnv`、`BatchEnv` 使用同一引擎。训练接口使用玩家可见观测和合法动作，
调试视图不能直接作为代理观测。[环境说明](docs/TAVERNGYM.md) · [架构](docs/ARCHITECTURE.md)。

## 重建和检查

```bash
python tools/gen_carddb.py --check
python -m pip install ".[test]"
cargo fmt --all -- --check
cargo clippy --profile ci --all-targets -- -D warnings
cargo test --profile ci
python -m pytest -q
cargo run --profile ci --example fuzz -- 50 151500 --season-372 --details
cargo run --profile ci --example stress -- 50 151500 --season-372
```

生成器使用固定基线、审核后的 overlay、客户端差量和赛季资格清单，保留轮出定义及既有索引。
旧资源包导入须显式指定独立输出；`/content_pack/` 已忽略。`content_report` 从当前赛季配置
重新生成 [CONTENT.md](docs/CONTENT.md)。Python 版本矩阵、wheel 与历史扫描见 [CI 说明](ci/README.md)。

## 基准与署名

TavernBench 的 labels、prompts、states 和已有回答保持论文中的 36.6.3 历史数据，
960 题及 368 题评测划分不变。对已有回答评分无需模型凭据：

```bash
cd tavernbench
python -X utf8 -m tavernbench.report --set data/eval --runs results/eval \
    --systems tavernagent,gpt-6-astra,claude-opus-5.5,jev
```

使用新版引擎执行旧状态属于新实验，需要显式处理兼容性；历史复现请使用上游原始版本。
参见 [基准说明](docs/TAVERNBENCH.md) 和 [CITATION.cff](CITATION.cff)。

使用本项目请引用 Changlian Ma、Limin Wang 的论文
*Build, Don't Play: Self-Improving LLM Research Agents Develop a Hearthstone Battlegrounds AI
That Rivals Top Players*（2026），[arXiv:2610.33845v1](https://arxiv.org/abs/2610.33845v1)。
保留上游作者归属和版权声明。

代码、文档及已公开基准材料采用 [MIT](LICENSE)；第三方游戏内容权利见 [NOTICE](NOTICE)。
项目不隶属暴雪、不连接暴雪服务，不分发原始客户端包、官方图像音频、训练权重、训练代码或题目生成器。
横幅沿用上游生成插画。测试通过不等于服务器规则一致、策略强度验证或维护者批准发布。
