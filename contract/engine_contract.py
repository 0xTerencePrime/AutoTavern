"""Engine version contract for saves, trajectories and models (paper gate G2, project layer E).

Why this exists: the original native check compared only the card-id-order fingerprint,
which 1.1.0 kept identical to 1.0.0. A 36.6.3 save could therefore load silently into 37.0.2
and continue under new rules (FAILURES F009). The native check now also rejects incompatible
identifier encodings. This module wraps every save / trajectory / model in an envelope naming the
exact engine identity and refuses mismatches. `migrate=True` permits rule/build drift only
when the native engine can still decode the state. It does not translate card identifiers;
incompatible identifier encodings require a separately reviewed converter. A permitted
drift is always labelled MIGRATED and must never be reported as original evidence.

Nothing here changes game rules.
"""
from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass

import taverngym

SAVE_SCHEMA = "bgops.save/v1"
TRAJ_SCHEMA = "bgops.trajectory/v1"
MODEL_SCHEMA = "bgops.model/v2"


class ContractError(ValueError):
    pass


def _sha(obj) -> str:
    if not isinstance(obj, (bytes, str)):
        obj = json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    if isinstance(obj, str):
        obj = obj.encode()
    return hashlib.sha256(obj).hexdigest()


_IDENTITY = None


def identity() -> dict:
    """Everything that defines the loaded engine. `rules_hash` names the rule set (client, server
    rules, card table content, default rules configuration); `source_hash` names the build."""
    global _IDENTITY
    if _IDENTITY is None:
        bi = taverngym.build_info()
        catalog = json.loads(taverngym.catalog_json())
        cfg = json.loads(taverngym.default_config_json())
        g = taverngym.Game(0)
        card_ids_fp = json.loads(g.state_json())["card_table"]
        layout = taverngym.layout()
        obs = dict(OBS_FLOATS=taverngym.OBS_FLOATS, OBS_CARDS=taverngym.OBS_CARDS,
                   N_ACTIONS=taverngym.N_ACTIONS, N_CARDS=taverngym.N_CARDS,
                   layout=json.loads(layout) if isinstance(layout, str) else layout,
                   static_card_columns=taverngym.card_static_layout(),
                   numeric_schema=taverngym.observation_schema())
        actions = [taverngym.action_name(a) for a in range(taverngym.N_ACTIONS)]
        ident = dict(
            package=taverngym.version(),
            client=taverngym.game_version(),
            rules=taverngym.server_rules_version(),
            source_hash=bi["source_hash"],
            profile=bi["profile"],
            card_ids_fingerprint=f"{card_ids_fp:016x}",
            card_catalog_sha256=_sha(catalog),
            default_config_sha256=_sha(cfg),
            obs_encoding_sha256=_sha(obs),
            action_space_sha256=_sha(actions),
        )
        ident["rules_hash"] = _sha({k: ident[k] for k in ("client", "rules", "card_catalog_sha256", "default_config_sha256")})
        _IDENTITY = ident
    return dict(_IDENTITY)


# ------------------------------------------------------------------ saves
def save(game, provenance: dict | None = None) -> str:
    return json.dumps(dict(schema=SAVE_SCHEMA, engine=identity(), provenance=provenance or {"mode": "ORIGINAL"},
                           state=game.state_json()))


@dataclass
class Loaded:
    game: object
    mode: str          # ORIGINAL or MIGRATED
    note: str


def _decode_state(blob: str):
    try:
        return taverngym.Game.from_json(blob)
    except ValueError as e:
        raise ContractError(f"native state is incompatible; migrate=True cannot translate its encoding: {e}") from None


def load(blob: str, *, migrate: bool = False, allow_build_drift: bool = False) -> Loaded:
    """Load an enveloped save. Refuses: raw (unstamped) states, another rule set, another card
    layout, and (unless allow_build_drift) another build. `migrate=True` permits drift only
    for a natively decodable state and labels the result MIGRATED."""
    try:
        doc = json.loads(blob)
    except json.JSONDecodeError as e:
        raise ContractError(f"not JSON: {e}") from None
    me = identity()
    if not (isinstance(doc, dict) and doc.get("schema") == SAVE_SCHEMA):
        # a bare Game.state_json(): its rules are unknown
        if not migrate:
            raise ContractError("unstamped save (bare state_json): rule set unknown; pass migrate=True to load it "
                                "as a MIGRATED scene, never as original evidence")
        g = _decode_state(blob)
        return Loaded(g, "MIGRATED", f"unstamped save executed under {me['rules']} ({me['package']})")
    eng = doc["engine"]
    problems = []
    if eng.get("card_ids_fingerprint") != me["card_ids_fingerprint"]:
        problems.append(f"card layout {eng.get('card_ids_fingerprint')} != {me['card_ids_fingerprint']}")
    if eng.get("rules_hash") != me["rules_hash"]:
        problems.append(f"rules {eng.get('rules')} ({eng.get('rules_hash', '')[:12]}) != {me['rules']} ({me['rules_hash'][:12]})")
    if eng.get("source_hash") != me["source_hash"] and not allow_build_drift:
        problems.append(f"build {eng.get('source_hash')} != {me['source_hash']}")
    prior = (doc.get("provenance") or {}).get("mode", "ORIGINAL")
    if problems and not migrate:
        raise ContractError("save does not match this engine: " + "; ".join(problems))
    g = _decode_state(doc["state"])
    if problems or prior == "MIGRATED":
        return Loaded(g, "MIGRATED", "; ".join(problems) or "already migrated")
    return Loaded(g, "ORIGINAL", "exact engine match" if eng.get("source_hash") == me["source_hash"] else "same rules, other build")


# ------------------------------------------------------------------ trajectories
def trajectory(seed: int, config: dict | None, actions, provenance=None) -> str:
    """Seed + config + [(seat, action)] under this engine: replayable bit for bit (same build)."""
    return json.dumps(dict(schema=TRAJ_SCHEMA, engine=identity(), seed=seed, config=config or {},
                           actions=[list(a) for a in actions], provenance=provenance or {"mode": "ORIGINAL"}))


def replay(blob: str, *, migrate: bool = False):
    """Replay a stamped trajectory. Returns (game, mode, per-step state sha256 list)."""
    doc = json.loads(blob)
    if doc.get("schema") != TRAJ_SCHEMA:
        if not migrate:
            raise ContractError("unstamped trajectory: rule set unknown")
        mode = "MIGRATED"
    else:
        me = identity()
        bad = [k for k in ("rules_hash", "source_hash", "action_space_sha256") if doc["engine"].get(k) != me[k]]
        if bad and not migrate:
            raise ContractError(f"trajectory recorded under another engine ({', '.join(bad)} differ)")
        mode = "MIGRATED" if bad else "ORIGINAL"
    g = taverngym.Game(doc["seed"], json.dumps(doc["config"]) if doc.get("config") else None)
    digests = []
    for p, a in doc["actions"]:
        g.step(p, a)
        digests.append(hashlib.sha256(g.state_json().encode()).hexdigest())
    return g, mode, digests


# ------------------------------------------------------------------ models
def configuration_hash(config: dict | None = None) -> str:
    """Hash the validated, normalized per-game configuration, including its pool profile."""
    if config is None:
        return identity()["default_config_sha256"]
    game = taverngym.Game(0, json.dumps(config))
    return _sha(json.loads(game.state_json())["cfg"])


def model_card(trained_on: dict | None = None, *, config: dict | None = None, **extra) -> dict:
    """Metadata to store next to a model (`<model>.engine.json`): the engine it was trained on."""
    engine = trained_on or identity()
    cfg_hash = engine.get("default_config_sha256") if config is None else configuration_hash(config)
    return dict(schema=MODEL_SCHEMA, engine=engine, configuration_sha256=cfg_hash, **extra)


def check_model(card: dict | None, *, config: dict | None = None, migrate: bool = False) -> str:
    """G2: a controller accepts a model only for the build it was trained on. Returns the mode
    ("ORIGINAL"/"MIGRATED") or raises. A model without a card is refused (its engine is unknown)."""
    if not card or card.get("schema") != MODEL_SCHEMA:
        if migrate:
            return "MIGRATED"
        raise ContractError("model has no supported engine/configuration card: trained-on build or config unknown (G2)")
    me, eng = identity(), card["engine"]
    bad = [k for k in ("source_hash", "rules_hash", "obs_encoding_sha256", "action_space_sha256") if eng.get(k) != me[k]]
    if card.get("configuration_sha256") != configuration_hash(config):
        bad.append("configuration_sha256")
    if bad:
        if migrate:
            return "MIGRATED"
        raise ContractError(f"model trained on another engine: {', '.join(bad)} differ "
                            f"({eng.get('package')}/{eng.get('rules')} vs {me['package']}/{me['rules']})")
    return "ORIGINAL"
