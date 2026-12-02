"""User-facing acceptance: real seasonal games, exact continuation, and legal Gym play."""
import json

import numpy as np
import pytest

import taverngym
from taverngym.play import _show, run_game


@pytest.mark.parametrize("seed", [373909, 373950])
def test_season_game_finishes_naturally_and_continues_exactly_after_restore(seed):
    game = taverngym.Game(seed, json.dumps(taverngym.season_372_config()))
    restored = None
    visits = set()
    actions = 0
    rendered = set()
    while not game.is_over() and actions < 20_000:
        progressed = False
        for seat in range(8):
            if not game.needs_action(seat):
                continue
            view = json.loads(game.view(seat))
            pending = view["me"]["pending"]
            kind = pending["kind"] if pending else "shop"
            if kind not in rendered:
                _show(view, lambda _: None)  # render actual legal choices, including target IDs
                rendered.add(kind)
            if pending and kind == "timewarp":
                visits.add(pending["major"])
            if restored is None and game.turn >= 6:
                restored = taverngym.Game.from_json(game.state_json())
                assert restored.state_json() == game.state_json()
            action = game.bot_action(seat)
            assert game.legal_mask(seat)[action]
            if restored is not None:
                assert restored.needs_action(seat)
                assert restored.bot_action(seat) == action
                restored.step(seat, action)
            game.step(seat, action)
            actions += 1
            progressed = True
        assert progressed or game.is_over()
    assert game.is_over() and restored is not None
    assert visits == {False, True}
    assert game.state_json() == restored.state_json()
    state = json.loads(game.state_json())
    assert not game.turn_limit_end and game.truncated_combats == 0
    assert state.get("truncated_recruit_contexts", 0) == 0
    assert state.get("stopped_reason") is None
    assert sorted(game.placements()) == list(range(1, 9))


def test_season_gym_legal_actions_reach_a_normal_terminal_observation():
    env = taverngym.BattlegroundsEnv(seed=373951, config=taverngym.season_372_config(), include_details=True)
    obs, _ = env.reset(seed=373951)
    rng = np.random.default_rng(373951)
    for _ in range(4000):
        legal = np.flatnonzero(obs["action_mask"])
        assert legal.size
        action = 0 if obs["action_mask"][0] and rng.random() < 0.2 else int(rng.choice(legal))
        obs, reward, done, truncated, info = env.step(action)
        assert info["illegal"] is None and not truncated
        assert np.isfinite(obs["features"]).all()
        if done:
            assert 1 <= info["placement"] <= 8 and -1 <= reward <= 1
            break
    else:
        pytest.fail("seasonal Gym episode did not finish")


def test_terminal_player_can_choose_a_hero_then_delegate_the_rest_of_a_game():
    answers = iter(["invalid", "30", "auto"])
    messages = []
    result = run_game(373952, season_372=True, read=lambda _: next(answers), write=messages.append)
    assert result["completed"] and result["pool_profile"] == "Season372Preview"
    assert result["natural_end"]
    assert not result["turn_limit_end"] and result["truncated_combats"] == 0
    assert sorted(result["placements"]) == list(range(1, 9))
    assert any("请输入" in line for line in messages)


def test_eternus_preview_can_complete_a_game_with_first_turn_locks_and_45_gold_release():
    cfg = dict(taverngym.season_372_config(), hero_pool=["PREVIEW_DBF_136236"], hero_choices=1)
    game = taverngym.Game(374019, json.dumps(cfg))
    actions = 0
    saw_lock = saw_unlock = saw_first_major = False
    while not game.is_over() and actions < 20_000:
        moved = False
        for seat in range(game.num_players):
            if not game.needs_action(seat):
                continue
            state = json.loads(game.state_json())
            player = state["players"][seat]
            pending = json.loads(game.view(seat))["me"]["pending"]
            if game.turn == 1 and pending and pending["kind"] == "timewarp":
                assert pending["major"] and player["gold"] == 0
                saw_first_major = True
            for hand in player["hand"]:
                if hand.get("held_gold", 0):
                    assert hand["held"] and hand["locked"] > 0
                    assert player["stats"]["gold_spent_total"] < 45
                    saw_lock = True
            if player["stats"]["gold_spent_total"] >= 45:
                assert all(h.get("held_gold", 0) == 0 for h in player["hand"])
                assert all(h.get("held_gold", 0) == 0 for h in player.get("hand_queue_marks", []))
                saw_unlock = True
            action = game.bot_action(seat)
            assert game.legal_mask(seat)[action]
            game.step(seat, action)
            actions += 1
            moved = True
        assert moved or game.is_over()
    assert saw_first_major and saw_lock and saw_unlock
    assert game.is_over() and not game.turn_limit_end and game.truncated_combats == 0
    state = json.loads(game.state_json())
    assert state.get("truncated_recruit_contexts", 0) == 0 and state.get("stopped_reason") is None
    assert sorted(game.placements()) == list(range(1, 9))
