# Season 15 public review guide

Start with [CLIENT_258741](CLIENT_258741.md) for pinned client sources and DBF-to-code/test
locations, [UNRESOLVED](UNRESOLVED.md) for the remaining evidence gaps, and
[CONTENT](../CONTENT.md) for a generated report of the reviewed seasonal profile.

| Review question | Current state | Entry point |
| --- | --- | --- |
| Data identity | 4,290 definitions; 4,285 prior indices preserved; five appended definitions; 302 aliases | `tools/import_client.py`, `client_258741.audit.json` |
| Natural eligibility | 865 reviewed roots, 858 available, five evidence quarantines and two official bans | `pool.roots.jsonl`, [POOLS](POOLS.md) |
| New-card scenarios | 158 primary entries: 154 with listed scenarios and four partial | `coverage.jsonl` |
| Returning/changed cards | 369 rows: 206 with scenarios, 161 rotation rows and two partial | `old.coverage.jsonl` |
| Architecture | u32 definition/copy identities; shared effects and explicit configuration | [DESIGN](DESIGN.md), [IMPLEMENTATION](IMPLEMENTATION.md) |
| English text | Locale conflicts follow English; unclear sequencing stays a candidate | [CARD_TEXT](CARD_TEXT.md), [EVIDENCE](EVIDENCE.md) |
| Remaining limits | Ooze growth scope, N'Zoth timing, self-resummon and probability/eligibility questions | [UNRESOLVED](UNRESOLVED.md) |

## Code and regression entry points

- Latest client import: `tools/import_client.py`, `crates/taverngym/tests/season_372_client.rs`.
- Reviewed pools: `config.rs::PoolProfile`, `tools/gen_season.py::apply_reviewed_pools`,
  `crates/taverngym/tests/season_372_pools.rs`, `tests/test_season_pool.py`.
- Copies and triggers: `engine.rs::copyable_deathrattles`, `deathrattle_counter`,
  `check_minion_snapshots`; `season_372_copy.rs` and `season_372_copy_params.rs` tests.
- Observations: `obs/details.rs`, `obs/static_cards.rs`, `contract/engine_contract.py`,
  `tests/test_observation.py` and `season_372_observation.rs`.
- Previous-warband input: `history.rs`, `content/season_37_2_history.rs`, `tests/test_history.py`.
- Playable CLI: `python/taverngym/play.py`, `tests/test_season_playability.py`, [PLAY](PLAY.md).

Paths without a directory prefix above are relative to `crates/taverngym/src` for code
or `crates/taverngym/tests` for Rust tests. Failure IDs and their corrections remain in
[FAILURES.jsonl](FAILURES.jsonl). Private operational records and raw conversations are
not included in this public adaptation; the source evidence and reproducible test cases are retained.

## Publication checkpoint and handoff

The publisher prepared this branch for independent review. The card generator and frozen
benchmark integrity were checked. Full formatting/lint acceptance, release Rust tests,
fresh-wheel Python 3.10/3.12 tests and repeated-seed fuzz/stress acceptance were deferred
to the next reviewer; prior source results do not certify this exported commit. The publishing
gate requires sanitization and a complete branch-history secret scan before upload.
The existing public CI workflow is unchanged; extending its coverage is also deferred.

Historical validation JSON records describe earlier source runs. The public `verify.py`
checks the frozen baseline bytes and data contracts but cannot revalidate source-line anchors
from omitted private history; it reports `historical_source_lines_verified: false`.

## Reproduce the checks

See [ci/README](../../ci/README.md) for build, lint, test and deterministic-game commands.
`python tools/gen_carddb.py --check` requires only committed inputs. `verify.py` can also
check downloaded public source responses against their pinned hashes; obtain those responses
from the URLs in the corresponding source manifests. Changed remote content requires a new
record and must not silently overwrite an old snapshot.

Review mechanism fidelity, data provenance, compatibility and known limitations separately.
No test count is an estimate of live-server accuracy or a claim of independent approval.
