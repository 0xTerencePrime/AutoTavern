"""Evidence records for the paper's gates G3-G5, so later work can be checked mechanically.

Only formats and validators: this round runs no model comparison, delivery or live games, and
no record of those kinds exists yet (REPORT.md marks G3-G5 as not executed).

  G3 comparison  models compared within ONE build over several seeds
  G4 delivery    the delivered candidate re-checked on seeds it was not selected on
  G5 reality     live games of the delivered model, replayed in the simulator
"""
from __future__ import annotations

from . import engine_contract as C

G3_SCHEMA = "bgops.g3.comparison/v1"
G4_SCHEMA = "bgops.g4.delivery/v1"
G5_SCHEMA = "bgops.g5.reality/v1"


class EvidenceError(ValueError):
    pass


def _need(doc, keys):
    miss = [k for k in keys if k not in doc]
    if miss:
        raise EvidenceError(f"missing fields: {miss}")


def check_g3(doc: dict) -> None:
    """{schema, engine (identity), models: [{name, model_card}], seeds: [int,...] (>=3),
    results: [{model, seed, games, metric, value}]}"""
    _need(doc, ["schema", "engine", "models", "seeds", "results"])
    if doc["schema"] != G3_SCHEMA:
        raise EvidenceError("schema")
    if len(set(doc["seeds"])) < 3:
        raise EvidenceError("G3 needs several seeds (>=3, as in the paper's experiments)")
    builds = {m["model_card"]["engine"]["source_hash"] for m in doc["models"]} | {doc["engine"]["source_hash"]}
    if len(builds) != 1:
        raise EvidenceError(f"models compared across builds: {sorted(builds)}")
    for m in doc["models"]:
        C.check_model(m["model_card"])  # every model for THIS build
    have = {(r["model"], r["seed"]) for r in doc["results"]}
    need = {(m["name"], s) for m in doc["models"] for s in doc["seeds"]}
    if need - have:
        raise EvidenceError(f"missing results: {sorted(need - have)[:5]}")


def check_g4(doc: dict) -> None:
    """{schema, engine, candidate, selection_seeds, holdout_seeds, selection_result, holdout_result}"""
    _need(doc, ["schema", "engine", "candidate", "selection_seeds", "holdout_seeds", "holdout_result"])
    if doc["schema"] != G4_SCHEMA:
        raise EvidenceError("schema")
    overlap = set(doc["selection_seeds"]) & set(doc["holdout_seeds"])
    if overlap:
        raise EvidenceError(f"holdout seeds were used for selection: {sorted(overlap)}")
    if not doc["holdout_seeds"]:
        raise EvidenceError("no holdout seeds")
    C.check_model(doc["candidate"]["model_card"])


def check_g5(doc: dict) -> None:
    """{schema, engine, model, games: [{game_id, client_build, server_rules, power_log_sha256,
    replay: {steps_compared, divergences: [...]}}]}. A game from another client build cannot be
    G5 evidence for this engine."""
    _need(doc, ["schema", "engine", "model", "games"])
    if doc["schema"] != G5_SCHEMA:
        raise EvidenceError("schema")
    me = C.identity()
    if not doc["games"]:
        raise EvidenceError("no live games")
    for gm in doc["games"]:
        _need(gm, ["game_id", "client_build", "server_rules", "power_log_sha256", "replay"])
        if gm["client_build"] != me["client"] or gm["server_rules"] != me["rules"]:
            raise EvidenceError(f"game {gm['game_id']} is from {gm['client_build']}/{gm['server_rules']}, "
                                f"engine is {me['client']}/{me['rules']}")
        _need(gm["replay"], ["steps_compared", "divergences"])
