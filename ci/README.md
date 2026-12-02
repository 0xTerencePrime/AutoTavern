# Acceptance and checks

**One command for reviewers:** `python ci/acceptance.py` (add `--quick` to skip compilation, `--strict` to
fail on skipped stages, `--list` for stage names). It checks sources, generated data, formatting, strict
Clippy, Rust and Python tests, `docs/CONTENT.md`, repeated-seed determinism, fuzz invariants, repository
hygiene (private addresses, paths, credentials, forbidden files), a pinned hash of the historical TavernBench
files (`ci/benchmark.sha256`), `TODO.md` format and, when installed, `gitleaks` over the full history.
The result is printed and saved to `target/acceptance/report.json`. Passing does not prove agreement with
the live game server; open gaps are listed in [TODO.md](../TODO.md).

The `ci` Cargo profile (see `Cargo.toml`) is `release` without LTO and with parallel code generation: a
full test build takes minutes instead of tens of minutes. It must play exactly the same games as the
production `release` profile, which the `profile-parity` stage of `python ci/acceptance.py` checks
(identical fixed-seed state checksums). Use `--release` for training and benchmarking.

Measured on a Mac mini M4 as the self-hosted runner: the full acceptance takes 7 minutes with a cold build cache
(plus a one-time 3 minute Rust install) and **54 seconds** with a warm one; the GitHub cloud runner takes about 8 minutes.

## Individual commands

`python ci/check.py --source-only` parses the maintained Python sources and regenerates the
Season 15 card table from committed inputs. It does not replace compiled-engine tests.
`python ci/check.py` additionally runs the locked Rust workspace and Python/migration tests;
first install a wheel built from the same checkout into a fresh environment.

The GitHub workflow runs formatting, strict Clippy, release Rust tests and Python 3.10/3.12 tests, plus an
`acceptance` job that runs `python ci/acceptance.py --strict` with `gitleaks` and then posts the report as a commit
comment and job summary (`ci/post_report.py`). A workflow run is not review
approval, and this repository's tooling cannot read remote run results: look at the Actions tab.

```bash
python tools/gen_carddb.py --check
cargo fmt --all -- --check
cargo clippy --profile ci --all-targets -- -D warnings
cargo test --profile ci
python -m pip install ".[test]"
python -m pytest -q
cargo run --profile ci --example fuzz -- 50 151500 --season-372 --details
cargo run --profile ci --example stress -- 50 151500 --season-372
gitleaks git . --log-opts=HEAD --redact=100 --no-banner --ignore-gitleaks-allow
```

Run the Python checks in separate fresh Python 3.10 and 3.12 environments. Regenerate
`docs/CONTENT.md` with `cargo run --profile ci --example content_report` and compare it with
the committed report. The secret scanner must inspect the full reachable branch history.

The stress command includes a checksum of canonical final states. Repeat with the same
seed range and compare results while excluding elapsed time. Fuzz and stress check engine
invariants and determinism, not agreement with the live server or policy strength.

See [UNRESOLVED](../docs/patch_37_2/UNRESOLVED.md).

## Self-hosted runner (optional)

`.github/workflows/local.yml` runs the full strict acceptance on a self-hosted macOS ARM64 runner (default
labels `self-hosted, macOS, ARM64`), only when a collaborator pushes a branch named `local/**`. The runner needs rustup,
python3, gitleaks and the `gh` CLI. **Do not register a runner on a public repository unless
Settings > Actions > General > "Fork pull request workflows from outside collaborators" requires approval
for all outside collaborators**, and run it as a dedicated user or container with no private data or
credentials: any workflow in the repository, including one changed by a pull request, can target it.
