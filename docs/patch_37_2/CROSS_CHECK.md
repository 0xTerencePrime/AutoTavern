# Cross-check against an independent Season 15 implementation (2026-12-02)

Another implementation of the same patch, `Wakatsuki-0119/AutoTavern` branch `sim-37.2` (one commit, built on the
same upstream), was read as untrusted data and compared with this repository. Nothing of it was executed or copied.

## What agrees
- Both card tables have the same 4286 `dbf` entries (ours adds 4 generated tokens). Names, attack, health and armor of
  every common card are identical; races and the golden/normal links are identical after normalising order and ids.
- Effective pools: heroes 118 = 118, Tavern spells 74 = 74, tier 7 12 = 12; regular minions 239 vs 239 (236 shared);
  Timewarp 201 vs 206 (200 shared).
- The same hero lobby changes, trinket offers and Dark Gifts off, Resilient replacing Stealth in the bonus keywords,
  Dark Paradox rotated out.

## What differed, and what was done
| Difference | Evidence | Change |
| --- | --- | --- |
| In our minion pool, not theirs: Murcules, Razorfen Flapper, Conveyor Construct | Their data uses the live client's `IS_BACON_POOL_MINION`; hsbg.cards lists Murcules as removed in 37.2; the official count is 113 removed minions and our list has 108 | Quarantined (`absent_from_live_pool_2026_12_02:cross_check`) and guarded by `removed_cards_not_in_pool.rs` |
| In their pool, quarantined here: Deflect-o-Bot, Ominous Ooze, Sickly Ooze, Timewarped Rot, Timewarped Acolyte | Official early look lists the Ooze cards and Deflect-o-Bot as Season 15 content; the reasons for the quarantine were answered (see TODO T1, T2, T3) | Made available |
| In their pool, not ours: Power of Sylvanas, Timewarped Looter | Disabled by the official hotfix of 2026-12-01 (E48), which their snapshot may predate | Stay quarantined |
| Only theirs: Timewarped Murcules, Timewarped Nest Swarmer | Our change list does not mention them; eligibility unknown | Open (TODO T13) |
| Only ours: Timewarped Master Thief | Needs the previous game's warband; we take it as an input, they omit it | None |
| Text snapshots differ ("Once you have space" vs "When you have space", "cast" vs "play" in Wandering Willbreaker) | Different snapshots of the client text | Open: which one 258741 has (TODO T13) |

## Rules they document as assumptions, compared with ours: all agree
| Rule | Theirs | Ours |
| --- | --- | --- |
| Resilient | halves damage taken when attacked, rounded up; does not reduce Cleave splash (configurable) | same: only the directly attacked defender is halved (`combat.rs`) |
| Cleave and Venomous | splash targets are no longer killed by Venomous | same: Venomous only affects the directly attacked minion |
| Where a Deity awakens | at the board position of the most recent Aberration death | same (`Ctx::deity_position`) |
| Tripling Missions | a completed Mission resets; incomplete ones keep the highest progress | same (`merge_mission`; test `golden_mission_uses_the_existing_unfinished_progress_convention`) |
| Eternus | skips turn 1 for the Major Timewarp, bought cards locked until 45 Gold is spent | same (45 Gold) |

Two derivations that coincide do not prove the server does the same, but nothing contradicts them.

## Second source: Gallo13th/HSBRSIM (37.2.0.258741 data upgrade, read-only, not executed)

It does implement Season 15: its `docs/UPGRADE_37_2_0.md` documents an engine data upgrade to client 37.2.0.258741 (4293 cards), with a training stack on top.

| Item | Result |
| --- | --- |
| Murcules, Razorfen Flapper, Conveyor Construct | Also absent from its minion pool: an independent second confirmation of the quarantine above (Wakatsuki's data agrees too) |
| Pool sizes (ours / Wakatsuki / HSBRSIM) | minion 239 / 239 / 256, spell 74 / 74 / 77, hero 118 / 118 / 120, tier 7 12 / 12 / 12, Timewarp 203 / 206 / 277, trinket 214 / 216 / 234 |
| Its 17 extra minions | 12 are tier-7 minions (Captain Sanders, Stone Age Slab, Sha of Fear, The Last One Standing, ...) that carry the client pool flag but are not in the regular pool, plus 5 Dark Paradox variants (Dark Paradox is on the official removed list) |
| Its 75 extra Timewarp cards | 24 are listed as removed in the official change list, 49 are not mentioned there (client flag only), 2 are new/returning cards we hold out. Looks like the raw client flag, not the effective pool; not adopted |
| Only theirs: Recurring Nightmare (BG26_055), Primalfin Lookout | Not in the official change list; open (TODO T22) |

Conclusion: no change to our pool beyond the three quarantined minions; everything else it differs on is either the raw client flag or already open in TODO.
