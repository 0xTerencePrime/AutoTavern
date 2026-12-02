# Season 15 public preview status

The public candidate is Rust **1.2.0-dev.3743** / Python **1.2.0.dev3743**, rules
**37.2-preview.22**, client definitions **37.2.0.258741**. English text has precedence
when localized descriptions conflict. The seasonal profile remains an explicit opt-in.

## Scope

- 4,290 definitions: 4,285 previous indices retained, five appended definitions, 302 canonical aliases.
- 865 reviewed roots: 858 available, five evidence quarantines and two official temporary bans.
- N'Zoth's ordinary/golden identities and threshold are represented, but it is not naturally assigned.
- Three Naga spell eligibility conflicts, ten historical spells without scripts, and 60 out-of-scope
  field differences remain documented. See [CLIENT_258741](CLIENT_258741.md) and [UNRESOLVED](UNRESOLVED.md).

## Public-candidate verification

The source import had existing scenario and whole-game results, but this public candidate
changes packaging, documentation and validation tooling. Its current verification must use
this checkout's fresh wheel and generated source identity. The commands and CI coverage
are documented in [ci/README](../../ci/README.md); workflow results apply only to their
exact commit. This document does not assert that a pending run or independent review passed.

Card table generation is offline from a frozen baseline and reviewed inputs. The raw client
responses are external resources identified by source URLs and SHA-256 values; they are not
distributed. Failure IDs and corrections remain in [FAILURES.jsonl](FAILURES.jsonl).

## Remaining evidence

Prioritize O1, N1 and N2 in [UNRESOLVED](UNRESOLVED.md): old/new Ooze growth, simultaneous
deaths, and Reborn ordering. The currently reported multiple-N'Zoth server bug does not define
intended behavior. Single-entity candidate tests do not establish multi-entity support.

Reverting the public change requires reverting its code, generated data and package metadata
as a unit and rebuilding. Selecting the retained baseline profile alone does not restore old
shared scripts. Passing tests is not a declaration that the preview is ready for release;
maintainer and independent review remain separate decisions.
