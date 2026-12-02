"""The season is an explicit, inspectable candidate configuration."""
import json

import numpy as np
import pytest

import taverngym
from contract import engine_contract as contract


def test_season_preset_keeps_defaults_and_static_pool_features_separate():
    default = json.loads(taverngym.default_config_json())
    cfg = taverngym.season_372_config()
    assert default["pool_profile"] == "Baseline" and not default["timewarp_enabled"]
    assert (default["lesser_trinket_turn"], default["greater_trinket_turn"]) == (6, 9)
    assert cfg["pool_profile"] == "Season372Preview" and cfg["timewarp_enabled"]
    assert cfg["timewarp_turns"] == [6, 9]
    assert (cfg["lesser_trinket_turn"], cfg["greater_trinket_turn"]) == (0, 0)
    width, a = taverngym.card_static()
    width2, b = taverngym.card_static(profile=cfg["pool_profile"])
    assert width == width2 == 68
    a, b = (np.frombuffer(x, dtype="<f4").reshape(-1, width) for x in (a, b))
    rows = {taverngym.card_info(i)[0]: i for i in range(1, taverngym.N_CARDS)}
    pool = taverngym.card_static_layout().index("pool.minion")
    assert (a[rows["BG36_181"], pool], b[rows["BG36_181"], pool]) == (1, 0)
    assert (a[rows["PREVIEW_DBF_134521"], pool], b[rows["PREVIEW_DBF_134521"], pool]) == (0, 1)
    assert b[rows["PREVIEW_DBF_134533"], pool] == 1  # E44 resolves golden picture and relation
    assert b[rows["PREVIEW_DBF_135985"], pool] == 1  # Ominous Ooze released after the 2026-12-02 maintainer answer
    assert b[rows["BG33_809"], pool] == 1  # E45: official golden record and art now available
    assert cfg["dark_gift_uses"] == 0
    with pytest.raises(ValueError):
        taverngym.card_static(profile="not-a-profile")


def test_season_profile_survives_native_single_batch_and_roundtrip():
    cfg = taverngym.season_372_config()
    g = taverngym.Game(373707, json.dumps(cfg))
    state = g.state_json()
    assert taverngym.Game.from_json(state).state_json() == state
    env = taverngym.BattlegroundsEnv(seed=373707, config=cfg, include_details=True)
    single, _ = env.reset(seed=373707)
    batch = taverngym.BatchEnv(2, seed=373707, config=cfg, include_details=True)
    cols = dict(taverngym.observation_schema()["details"]["tables"])["global"]
    assert single["details"]["global"][0, cols.index("pool_profile")] == 1
    for tables in batch.observe()["details"]:
        assert tables["global"][0, cols.index("pool_profile")] == 1
    assert json.loads(env.state_json())["cfg"] == json.loads(state)["cfg"]
    assert json.loads(batch.game(0).state_json())["cfg"] == json.loads(state)["cfg"]


def test_same_binary_model_cannot_silently_switch_pool_or_schedule():
    cfg = taverngym.season_372_config()
    model = contract.model_card(config=cfg)
    assert model["schema"] == "bgops.model/v2"
    assert contract.check_model(model, config=cfg) == "ORIGINAL"
    with pytest.raises(contract.ContractError, match="configuration_sha256"):
        contract.check_model(model)  # baseline target
    with pytest.raises(contract.ContractError, match="configuration_sha256"):
        contract.check_model(contract.model_card(), config=cfg)
    assert contract.check_model(model, migrate=True) == "MIGRATED"
    changed = dict(cfg, timewarp_enabled=False)
    with pytest.raises(contract.ContractError, match="configuration_sha256"):
        contract.check_model(model, config=changed)
    old = dict(model, schema="bgops.model/v1")
    with pytest.raises(contract.ContractError, match="configuration card"):
        contract.check_model(old, config=cfg)
