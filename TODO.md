# TODO and known issues

Single source of truth for what is **not** finished. `python ci/acceptance.py` checks this file's format.
Status: `OPEN` (can be worked now) · `BLOCKED` (needs evidence or a decision from outside this repo) · `DONE`.

**Season 15 equivalence with the live server is NOT verified.** Everything below is a gap in that claim.

| ID | Status | Area | Issue | Unblock / next step |
| --- | --- | --- | --- | --- |
| T1 | BLOCKED | Rules | Growing Ooze family (135985, 136344, 136272): size of later improvements, which held cards and whether it carries across fights is unknown (O1-O3 in `docs/patch_37_2/UNRESOLVED.md`). | Client observation or Power.log for the O1-O3 scenarios. |
| T2 | BLOCKED | Rules | Deflect-o-Bot 61930: whether its own reborn/resummon triggers it. | Same-board client comparison; record attack and divine shield. |
| T3 | BLOCKED | Rules | Timewarped Warden 127761: default Yogg outcome weights are inherited assumptions. | Traceable probability table or documented sampling with error bars. |
| T4 | BLOCKED | Rules | N'Zoth / deity: simultaneous deaths, reborn, copied deathrattles, attribute inheritance (N1-N5). Only one main entity is tracked. | Client logs for N1-N5. |
| T5 | BLOCKED | Pool | Naga spells 110406 / 120900 / 130713 still carry original pool flags but are not in the audited season list. Scripts exist; kept out of natural pools. | An authoritative season roster or an in-game sighting. |
| T6 | BLOCKED | Pool | Dark Gift / Eternus ordering uses an explicit preview timing, not a client-confirmed one (`docs/patch_37_2/RESOLUTIONS.md`). | First-divergence replay. |
| T7 | BLOCKED | Validation | No first-divergence replay against the live server; no independent review of the Season 15 rules. | Obtain replays; independent reviewer. |
| T8 | OPEN | Content | 10 historical stat spells have no script (`docs/patch_37_2/historical.stat_spells.jsonl`). All are excluded from the season pool, so there is no gameplay effect today. | Implement only if one is added to the season pool. |
| T9 | DONE | Data | The 60 deferred field differences were classified: 32 only a golden link to a client id we do not import, 18 text-only (grammar, placeholder numbers), 7 with atk/hp/tier/cost (e.g. rotated-out Timewarped Hooktail and Radio Star), 3 other minor ones. None is an available season pool root. Guarded by `tests/test_season_data.py::test_deferred_client_differences_never_touch_the_available_season_pool`. | Re-run the guard whenever the pool or client pin changes. 3 undefined game modes remain out of scope. |
| T10 | OPEN | Benchmark | TavernBench (960 tasks) still targets 36.6.3; no Season 15 task set or model results exist. Tool-use scenes saved under 36.6.3 report `state_incompatible` under the Season 15 engine. | Design and generate a Season 15 task set (generators are not part of this repo). |
| T11 | DONE | Process | Remote CI verified: on `main` commit `b42a52c` all four jobs (`rust`, `python` 3.10 and 3.12, `acceptance`) succeeded ([run](https://github.com/0xTerencePrime/AutoTavern/actions/runs/46853637023)); the acceptance report was posted as a commit comment (13/13 stages). | Re-check after workflow changes; read results via `gh api repos/0xTerencePrime/AutoTavern/commits/<sha>/comments`. |
| T12 | OPEN | Data | Policy tags such as `USER-S15-0003` remain in `docs/patch_37_2/*.jsonl` as opaque identifiers; the ledger they point to is not published. | Replace with public issue numbers once an issue tracker is used. |
| T13 | BLOCKED | Data | No official 37.2 patch notes or post-258741 hotfix notes could be found online on 2026-12-02 (only 37.0.2 notes are indexed), so the card data rests on the pinned client build and the reviewed overlay. | When Blizzard publishes the 37.2 notes or a newer build ships: diff against `tools/overlays/37.2.json`, re-run `tools/import_client.py`, then `python ci/acceptance.py`. |
| T14 | OPEN | Process | CI is slow: `cargo test --release` took about 24 minutes on a cold cache and 15-17 minutes on the next run; `rust` and `acceptance` both compile and test the same code. | Drop debuginfo for tests and let `acceptance` skip stages the other jobs already cover. A local Mac mini runner (`.github/workflows/local.yml`) is the fast path but needs rustup, gitleaks and gh installed there. |
| T15 | BLOCKED | Rules | Combat loops that never end (e.g. Kangor's Apprentice re-summoning itself) are cut at `max_combat_attacks` = 400 attacks and scored as a draw (`truncated`). About 1 game in 8000 random games. Fuzz reports it as an abnormal completion. The real game's handling is not documented here. | Confirm the real tie rule for endless loops; then set the cap or the result to match. Not harmful for training. |
| T16 | DONE | Rules | A player could hold 4 Quests when two Quest offers were pending (the interface shows 3). `start_quest_typed` now enforces `N_QUESTS`. | Guarded by `crates/taverngym/tests/quest_cap.rs`. Whether the real game also caps at 3 is unverified. |
| T17 | DONE | Interface | `play` clamped out-of-range positions and accepted any position for spells, so one effect had several action indices that the legal mask called illegal. Now rejected. | Guarded by `crates/taverngym/tests/illegal_actions.rs` (every masked action is rejected and leaves the state unchanged). |

When you close an item, change its status to `DONE` in the same commit that fixes it, and mention the test that guards it.
