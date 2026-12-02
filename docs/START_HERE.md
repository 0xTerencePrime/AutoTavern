# Season 15 maintainer entry point

This branch contains the **37.2-preview** simulator: Rust `1.2.0-dev.3743`, Python
`1.2.0.dev3743`, client definitions `37.2.0.258741`, rules `37.2-preview.22`.
Choose the seasonal profile explicitly; the default profile remains separate.
Start with [playing a game](patch_37_2/PLAY.md), [review scope](patch_37_2/REVIEW.md)
and [remaining uncertainties](patch_37_2/UNRESOLVED.md).

The Rust engine is in `crates/taverngym`, PyO3 bindings in `crates/taverngym-py`,
Python interfaces in `python/taverngym`, and save/model compatibility checks in `contract`.
Raw client bundles, trained weights, training code and benchmark item generators are not
included. The committed baseline and reviewed deltas reproduce the current card table.

Use [the CI commands](../ci/README.md) with a fresh wheel. Test expectations must come from
reviewed card text or independent evidence; a passing candidate test is not a server ruling.
Keep seed, configuration, event order and normal/golden values with every mechanism report.

Reject incompatible rules, card tables, action layouts and observation layouts. Explicit
migrations remain labelled `MIGRATED`; matching tensor shapes alone are insufficient.
Performance changes must preserve deterministic replays and mechanism regressions.
