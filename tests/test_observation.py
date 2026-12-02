"""Public mechanism distinctions, exact quantities and schema compatibility."""
import json

import numpy as np
import pytest

import taverngym
from taverngym.observations import decode_numeric_tables
from contract import engine_contract as contract


def same_tables(a, b):
    assert a.keys() == b.keys()
    for name in a:
        np.testing.assert_array_equal(a[name], b[name], err_msg=name)


def test_static_keywords_have_named_columns_and_distinct_bits():
    columns = taverngym.card_static_layout()
    width, blob = taverngym.card_static()
    assert width == len(columns) == 68
    data = np.frombuffer(blob, dtype="<f4").reshape(-1, width)
    assert data.shape[0] == taverngym.N_CARDS
    np.testing.assert_array_equal(data[0], np.zeros(width))
    rows = {taverngym.card_info(i)[0]: i for i in range(1, data.shape[0])}
    felhound = rows["PREVIEW_DBF_134521"]
    artisan = rows["PREVIEW_DBF_134513"]
    assert data[felhound, columns.index("keyword.RESILIENT")] == 1
    assert data[felhound, columns.index("mechanic.MISSION")] == 0
    assert data[artisan, columns.index("keyword.RESILIENT")] == 0
    assert data[artisan, columns.index("mechanic.MISSION")] == 1
    assert taverngym.observation_schema()["static_cards"]["columns"] == columns


def test_native_tables_preserve_large_integers_and_snapshot_without_mutation():
    g = taverngym.Game(373608)
    state = json.loads(g.state_json())
    state["players"][0]["stats"]["beast_atk"] = 2**24 + 1
    g = taverngym.Game.from_json(json.dumps(state))
    before = g.state_json()
    tables = decode_numeric_tables(g.observe_details(0))
    schema = taverngym.observation_schema()["details"]
    assert schema["version"] == 2 and schema["byte_order"] == "little"
    columns = dict(schema["tables"])
    assert set(tables) == set(columns)
    for name, values in tables.items():
        assert values.dtype == np.dtype("<i8")
        assert values.shape[1] == len(columns[name])
    assert tables["statistics"][0, columns["statistics"].index("beast_atk")] == 2**24 + 1
    assert g.state_json() == before
    same_tables(tables, decode_numeric_tables(taverngym.Game.from_json(before).observe_details(0)))
    with pytest.raises(ValueError):
        g.observe_details(g.num_players)


def test_single_env_details_are_opt_in_and_do_not_change_dense_observations():
    plain = taverngym.BattlegroundsEnv(seed=373609)
    detailed = taverngym.BattlegroundsEnv(seed=373609, include_details=True)
    a, _ = plain.reset(seed=373609)
    b, _ = detailed.reset(seed=373609)
    assert set(a) == {"features", "cards", "action_mask"}
    assert set(b) == set(a) | {"details"}
    for _ in range(12):
        for key in a:
            np.testing.assert_array_equal(a[key], b[key])
        game = taverngym.Game.from_json(detailed.state_json())
        same_tables(b["details"], decode_numeric_tables(game.observe_details(0)))
        action = int(np.flatnonzero(a["action_mask"])[0])
        a, ra, da, _, _ = plain.step(action)
        b, rb, db, _, _ = detailed.step(action)
        assert (ra, da) == (rb, db)
        assert plain.state_json() == detailed.state_json()
        if da:
            break


def test_batch_slot_order_threads_and_game_views_agree():
    a = taverngym.BatchEnv(2, seed=373610, controlled=(1, 0), threads=1, include_details=True)
    b = taverngym.BatchEnv(2, seed=373610, controlled=(1, 0), threads=2, include_details=True)
    for _ in range(12):
        ao, bo = a.observe(), b.observe()
        for key in ("features", "cards", "action_mask", "ready"):
            np.testing.assert_array_equal(ao[key], bo[key])
        assert len(ao["details"]) == a.n_slots == 4
        for i, tables in enumerate(ao["details"]):
            game, seat = a.slot(i)
            same_tables(tables, bo["details"][i])
            same_tables(tables, decode_numeric_tables(a.game(game).observe_details(seat)))
        actions = a.teacher_actions()
        a.step(actions)
        b.step(actions)
    assert "details" not in taverngym.BatchEnv(1).observe()


@pytest.mark.parametrize("part", ["static", "details"])
def test_model_contract_rejects_schema_drift_even_with_unchanged_dense_shape(monkeypatch, part):
    monkeypatch.setattr(contract, "_IDENTITY", None)
    original = contract.identity()
    model = contract.model_card(trained_on=original)
    if part == "static":
        layout = taverngym.card_static_layout()
        layout[0], layout[1] = layout[1], layout[0]
        monkeypatch.setattr(taverngym, "card_static_layout", lambda: layout)
    else:
        schema = taverngym.observation_schema()
        schema["details"]["version"] += 1
        monkeypatch.setattr(taverngym, "observation_schema", lambda: schema)
    monkeypatch.setattr(contract, "_IDENTITY", None)
    changed = contract.identity()
    assert original["source_hash"] == changed["source_hash"]
    assert original["obs_encoding_sha256"] != changed["obs_encoding_sha256"]
    with pytest.raises(contract.ContractError, match="obs_encoding_sha256"):
        contract.check_model(model)
