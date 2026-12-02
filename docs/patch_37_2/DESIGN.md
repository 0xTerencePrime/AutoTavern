# Season 15 architecture decisions

The public branch contains the implemented preview. [PLAN](PLAN.md) describes its scope;
[IMPLEMENTATION](IMPLEMENTATION.md) records the prototype decisions and regressions.

## 编号与实例

`CardId` is a u32 containing a 16-bit definition index and a four-bit copy marker. Normal
lookup and observations use the definition index; state that distinguishes copies retains
the copy marker. New definitions are appended without sorting previously assigned indices.
The current table contains 4,290 definitions; the observation embedding has an additional
empty sentinel. Incompatible historical saves and models require an explicit migration.

Deleting rotated definitions was rejected because it breaks references and historical
indices. A separate instance-key design was considered; the implemented packed u32 layout
keeps existing dispatch and state maps while removing the former 4,096-definition limit.

## Data and eligibility

`gen_carddb.py` and `gen_season.py` rebuild the same current table from a hashed baseline,
reviewed overlays, pinned client deltas and `pool.roots.jsonl`. The legacy bundle importer
requires an explicit separate output. Raw client resources are not part of this package.
Canonical aliases identify the same definition; raw catalogue flags do not automatically
activate a card. Unresolved rules and official bans remain excluded from natural offers.

## Effects and shared state

Use `Script` hooks and `Ctx` operations for individual card effects. Promote a behavior to
shared engine state when multiple cards need the same lifetime, ordering or ownership rule.
Mission progress, learned spell modifiers, copied deathrattle parameters, queued summons
and prior-warband input each have explicit state and serialization boundaries.

Existing hero primitives supply skipped turns, Timewarped Tavern access, purchase counters,
locked cards and discovery. Ordinary and golden forms share scripts where their rules
permit it; repeat counts and quantities are tested independently.

## Observations and compatibility

The current interface has 245 actions, 3,857 dense features and 124 card-index slots.
Static card features and structured visible mechanics complement the dense observations.
Do not expose hidden opponent hands or future random outcomes. Configuration, card-table,
action and observation identities participate in compatibility checks; equal shapes alone
are insufficient. Existing serialization schema names are retained as wire-format identifiers.

## Verification boundaries

Test normal/golden values, simultaneous events, ownership, expiry, full boards/hands,
saves and configuration mismatches. Repeated fixed-seed fuzz/stress runs test invariants
and reproducibility. Candidate tests cannot establish the remaining server timings in
[UNRESOLVED](UNRESOLVED.md); a client trace should identify the first differing event.
No trained policy, weights or training implementation are included.
