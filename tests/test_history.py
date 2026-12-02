"""Public history arguments: validation, reset semantics and privacy across APIs."""
import json

import pytest
import taverngym


def history():
    # Verified BG Alleycat DBF (the current public catalog predates DBF exposure).
    return [{'mode': 'solo', 'minions': [{'dbf': 96758, 'attack': 72, 'health': 83,
                                         'bonus_keywords': 4096}] * 6}] + [None] * 7


def test_game_history_round_trip_and_opponent_privacy():
    h = history()
    game = taverngym.Game(373220, previous_warbands_json=json.dumps(h))
    assert json.loads(game.state_json())['previous_warbands'] == h
    copy = taverngym.Game.from_json(game.state_json())
    assert copy.state_json() == game.state_json()
    assert json.loads(game.view(0))['me']['previous_warband'] == h[0]
    clean = taverngym.Game(373220)
    assert game.view(1) == clean.view(1)
    assert game.observe(1) == clean.observe(1)


def test_history_rejects_wrong_mode_shape_and_unknown_identity():
    h = history()
    for bad in [[], h[:2], [{'mode': 'duos', 'minions': []}] + h[1:],
                [{'mode': 'solo', 'minions': [{'dbf': 0, 'attack': 1, 'health': 1}]}] + h[1:]]:
        with pytest.raises(ValueError):
            taverngym.Game(0, previous_warbands_json=json.dumps(bad))
    value = json.loads(taverngym.Game(0).state_json())
    del value['previous_warbands']
    with pytest.raises(ValueError, match='previous_warbands'):
        taverngym.Game.from_json(json.dumps(value))


def test_solo_history_is_fixed_on_reset_and_batch_inputs_are_per_game():
    h = history()
    solo = taverngym.BattlegroundsEnv(seed=3, previous_warbands=h)
    solo.reset(seed=4)
    assert json.loads(solo.state_json())['previous_warbands'] == h
    batch = taverngym.BatchEnv(2, seed=3, threads=2, previous_warbands=[h, [None] * 8])
    assert json.loads(batch.game(0).state_json())['previous_warbands'] == h
    assert json.loads(batch.game(1).state_json())['previous_warbands'] == [None] * 8
    with pytest.raises(ValueError):
        taverngym.BatchEnv(2, previous_warbands=[h])
