# Season 15 implementation plan and current scope

This public preview targets client **37.2.0.258741**, rules **37.2-preview.22**.
The current scope is 4,290 definitions and 865 reviewed roots: 858 available, five
awaiting rule evidence, and two temporarily banned. N'Zoth is a separate candidate and is
not naturally assigned. See [CLIENT_258741](CLIENT_258741.md), [POOLS](POOLS.md) and
[UNRESOLVED](UNRESOLVED.md) for precise identities and remaining questions.

## From card data to a Gym environment

The approach follows [Build, Don't Play, section 5 and appendix B](https://arxiv.org/html/2610.33845v1#S5):
generate definitions from client data, apply reviewed patch deltas, express effects through
shared event hooks, and verify minimal mechanisms and complete seeded games. The paper's
36.6.3 results are historical; they do not establish Season 15 fidelity.

| Layer | Responsibility | Code |
| --- | --- | --- |
| Data | Frozen baseline, append-only identities, client aliases, reviewed pool eligibility | `tools/gen_carddb.py`, `tools/gen_season.py`, `tools/import_client.py` |
| Rules | Battlecries, deathrattles, persistent effects, expiration and queued choices | `crates/taverngym/src/script.rs`, `engine.rs`, `content/` |
| State | Definition/copy identity, per-instance progress, public previous-warband input | `cards.rs`, `state.rs`, `history.rs` |
| Gym | Player-visible observations, legal actions, saves and seeded continuation | `obs.rs`, `env.rs`, `batch.rs`, `python/taverngym/` |
| Verification | Numerical scenarios, normal/golden variants, deterministic games and client discrepancies | `crates/taverngym/tests/season_372*`, `tests/`, `FAILURES.jsonl` |

## Definitions and keywords

Retain rotated definitions and their indices for references, generated cards and saved-state
interpretation. Eligibility is a separate reviewed ledger, not inferred from a raw client
pool flag. The latest client import preserves 4,285 previous indices and appends five
entities; 302 canonical aliases are recognized. Retaining a definition is not proof of its
current offer eligibility or implementation.

Stealth remains a historical keyword but is removed from the Season 15 bonus-keyword set;
Resilient is added to that set. Mission state belongs to the individual minion. Invocation
spells use shared spell parameters and expiry rules. English card text takes precedence
when localized texts conflict; undecidable timing stays explicitly unresolved.

## Reuse and architecture

The implemented identity format is `CardId(u32)`: 16 definition bits plus four copy-marker
bits. It preserves previous indices and per-copy counters. New heroes reuse skipped-turn,
Timewarped Tavern, locked-hand and purchase/discovery machinery. Shared state transitions
are implemented once and reused by card scripts. This change does not add a neural-network
architecture or include training code. See [DESIGN](DESIGN.md) and [IMPLEMENTATION](IMPLEMENTATION.md).

## Remaining work

Prioritize the Ooze growth-scope observations and N'Zoth simultaneous-death/Reborn cases
listed as O1/N1/N2 in [UNRESOLVED](UNRESOLVED.md). Also retain Deflect-o-Bot's self-resummon
question, Yogg outcome weights, and three Naga spells with disputed seasonal eligibility.
Keep original failure IDs when adding corrections. Only new evidence and passing targeted
regressions can justify releasing an evidence quarantine.

Public verification commands are in [ci/README](../../ci/README.md). Local tests, server
trace agreement, independent review and policy strength remain separate claims.
