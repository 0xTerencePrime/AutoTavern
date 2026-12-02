<p align="center"><img src="docs/assets/autotavern-banner.png" alt="AutoTavern" width="100%"></p>

# TavernGym — Season 15 public preview

**English** · [简体中文](README.zh-CN.md)

[![Version](https://img.shields.io/badge/version-1.2.0.dev3743-blue)](pyproject.toml)
[![Client](https://img.shields.io/badge/client-37.2.0.258741-blue)](docs/patch_37_2/CLIENT_258741.md)
[![Python](https://img.shields.io/badge/Python-3.10%2B-3572a5)](pyproject.toml)
[![Rust](https://img.shields.io/badge/Rust-1.98%2B-995c3c)](rust-toolchain.toml)
[![License](https://img.shields.io/badge/license-MIT-cb963e)](LICENSE)
[![Paper](https://img.shields.io/badge/arXiv-2610.33845-b31b1b)](https://arxiv.org/abs/2610.33845v1)

A seeded Hearthstone Battlegrounds solo-mode simulator with Python and Rust interfaces.
This branch extends [MCG-NJU/AutoTavern](https://github.com/MCG-NJU/AutoTavern) with an
explicit **37.2-preview** profile. It is an incomplete research preview, not a fully verified
implementation of the live season. English card text takes precedence when localized texts conflict.

| Current preview | Value |
| --- | --- |
| Rust / Python package | `1.2.0-dev.3743` / `1.2.0.dev3743` |
| Client / rule identity | `37.2.0.258741` / `37.2-preview.22` |
| Card definitions | 4,290; 4,291 embedding rows including the empty sentinel |
| Reviewed offer roots | 865: 858 available, 5 evidence quarantines, 2 official bans |
| Learning interface | 245 actions, 3,857 dense features, 124 card-index slots |
| Historical TavernBench | 960 tasks; 368-task evaluation subset |

N'Zoth is not naturally assigned; Ooze growth and several timing/probability questions
remain unresolved. Three Naga spell eligibility conflicts are also retained separately.
See [UNRESOLVED](docs/patch_37_2/UNRESOLVED.md), [generated content coverage](docs/CONTENT.md)
and [the review guide](docs/patch_37_2/REVIEW.md).

## Install and play

Install Python 3.10 or newer and Rust. Rustup reads the pinned toolchain from
`rust-toolchain.toml`. No raw client resource bundle is needed.

```bash
git clone --branch s15-public-release https://github.com/0xTerencePrime/AutoTavern.git
cd AutoTavern
python3.12 -m venv .venv
source .venv/bin/activate
python -m pip install .
python -m taverngym.play --season-372 --seed 1
```

The CLI controls one seat against seven scripted bots. Use `b` for one bot action,
`auto` for the remaining game, or `q` to exit. [Play guide](docs/patch_37_2/PLAY.md).
The default rules remain a separate profile; explicitly select Season 15.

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

`Game`, `BattlegroundsEnv` and `BatchEnv` share the same engine. Use player-visible
observations and legal actions for learning; debug views are not an agent observation API.
[Environment guide](docs/TAVERNGYM.md) · [Architecture](docs/ARCHITECTURE.md).

## Rebuild and verify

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

The card generator uses a frozen baseline, the reviewed overlay, a pinned client delta and
the seasonal eligibility ledger. Rotated definitions retain their indices. The legacy
bundle importer requires an explicit separate output; `/content_pack/` is ignored.
`content_report` regenerates [CONTENT.md](docs/CONTENT.md) from the current seasonal profile.
See [CI details](ci/README.md) for wheel tests, Python versions and full-history scanning.

## TavernBench and attribution

The released labels, prompts, saved states and answers retain the paper's historical
36.6.3 benchmark. Their 960 tasks and 368-task evaluation split are unchanged. Score the
released answers without model credentials:

```bash
cd tavernbench
python -X utf8 -m tavernbench.report --set data/eval --runs results/eval \
    --systems tavernagent,gpt-6-astra,claude-opus-5.5,jev
```

Executing old states with a new engine is a different experiment and requires explicit
compatibility handling. Use the original upstream release for historical reproduction.
[Benchmark guide](docs/TAVERNBENCH.md) · [Citation](CITATION.cff).

Please cite *Build, Don't Play: Self-Improving LLM Research Agents Develop a Hearthstone
Battlegrounds AI That Rivals Top Players*, Changlian Ma and Limin Wang (2026),
[arXiv:2610.33845v1](https://arxiv.org/abs/2610.33845v1).
Upstream authorship and notices are retained.

## License and scope

Code, documentation and released benchmark material use the [MIT License](LICENSE).
Third-party game content retains its original rights; see [NOTICE](NOTICE).
This independent research project is unaffiliated with Blizzard Entertainment and does not
connect to Blizzard services. Raw client packages, official artwork/audio, trained weights,
training code and benchmark item generators are not distributed. The banner is an upstream
generated illustration. Passing tests does not establish server-rule fidelity, policy
strength or maintainer approval for release.
