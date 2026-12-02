# Season 15 roadmap

1. Keep the public preview independently buildable from its frozen baseline, reviewed
   overlay and pinned client delta. Maintain stable definition indices and explicit profiles.
2. Resolve the five evidence quarantines and separate N'Zoth timing questions using
   reproducible server observations. See [UNRESOLVED](patch_37_2/UNRESOLVED.md).
3. Keep source generation, formatting, strict lint, release tests, fresh-wheel Python
   3.10/3.12 tests, deterministic games and secret scanning in the verification workflow.
4. Compare the first differing event against real client traces, then add a minimal
   regression. Preserve the existing failure record when adding a correction.
5. Validate additional platforms and external consumers explicitly. Engine regressions,
   server-rule equivalence and policy strength are separate results.

Architecture and implementation choices are in [PLAN](patch_37_2/PLAN.md),
[DESIGN](patch_37_2/DESIGN.md) and [IMPLEMENTATION](patch_37_2/IMPLEMENTATION.md).
This roadmap does not claim that all Season 15 mechanisms are verified.
