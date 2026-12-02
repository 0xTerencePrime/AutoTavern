# Public preview checks

`python ci/check.py --source-only` parses the maintained Python sources and regenerates the
Season 15 card table from committed inputs. It does not replace compiled-engine tests.
`python ci/check.py` additionally runs the locked Rust workspace and Python/migration tests;
first install a wheel built from the same checkout into a fresh environment.

The existing GitHub workflow is retained unchanged from the public base. It runs formatting,
strict Clippy, release Rust tests and Python 3.10/3.12 tests using an editable installation.
Fresh-wheel acceptance, generated-content checks, repeated-seed fuzz/stress and full-history
secret scanning remain separate reviewer commands; they are not covered by that workflow.
Extending the workflow is deferred to the next reviewer. A workflow run is not review approval.

```bash
python tools/gen_carddb.py --check
cargo fmt --all -- --check
cargo clippy --release --all-targets -- -D warnings
cargo test --release
python -m pip install ".[test]"
python -m pytest -q
cargo run --release --example fuzz -- 50 151500 --season-372 --details
cargo run --release --example stress -- 50 151500 --season-372
gitleaks git . --log-opts=HEAD --redact=100 --no-banner --ignore-gitleaks-allow
```

Run the Python checks in separate fresh Python 3.10 and 3.12 environments. Regenerate
`docs/CONTENT.md` with `cargo run --release --example content_report` and compare it with
the committed report. The secret scanner must inspect the full reachable branch history.

The stress command includes a checksum of canonical final states. Repeat with the same
seed range and compare results while excluding elapsed time. Fuzz and stress check engine
invariants and determinism, not agreement with the live server or policy strength.

See [UNRESOLVED](../docs/patch_37_2/UNRESOLVED.md).
