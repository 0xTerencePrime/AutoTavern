import json
from pathlib import Path
import pytest
import taverngym
from contract import engine_contract as C

HERE=Path(__file__).parent/'fixtures'
def test_save_restore_and_unstamped_rejection():
    g=taverngym.Game(31)
    restored=C.load(C.save(g))
    assert restored.mode=='ORIGINAL'
    assert restored.game.state_json()==g.state_json()
    with pytest.raises(C.ContractError,match='unstamped'):C.load(g.state_json())

def test_actual_old_rules_identity_rejected():
    old=json.loads((HERE/'OLD_IDENTITY.json').read_text())
    raw=(HERE/'old_rules_turn1.json').read_text()
    assert old['rules_hash']!=C.identity()['rules_hash']
    stamped=json.dumps(dict(schema=C.SAVE_SCHEMA,engine=old,state=raw,provenance={'mode':'ORIGINAL'}))
    with pytest.raises(C.ContractError):C.load(stamped)
    # The old fixture also uses the pre-37.2 packed CardId encoding. Rule-drift
    # permission cannot reinterpret its instance bits as new definition indices.
    with pytest.raises(C.ContractError,match='explicit migration required'):
        C.load(stamped,migrate=True)

def test_rule_drift_with_current_encoding_is_labelled_migrated():
    doc=json.loads(C.save(taverngym.Game(31)))
    doc['engine']['rules_hash']='other-rules'
    doc['engine']['rules']='test-previous'
    migrated=C.load(json.dumps(doc),migrate=True)
    assert migrated.mode=='MIGRATED'
    assert C.load(C.save(migrated.game,{'mode':'MIGRATED'})).mode=='MIGRATED'

def test_build_mismatch_and_model_rules_rejected():
    doc=json.loads(C.save(taverngym.Game(32)))
    doc['engine']['source_hash']='different-build'
    with pytest.raises(C.ContractError,match='build'):C.load(json.dumps(doc))
    with pytest.raises(C.ContractError):C.check_model(None)
    old=json.loads((HERE/'OLD_IDENTITY.json').read_text())
    with pytest.raises(C.ContractError):C.check_model(C.model_card(trained_on=old,name='old'))
    assert C.check_model(C.model_card(name='current'))=='ORIGINAL'

def test_actual_actions_replay_exactly():
    g=taverngym.Game(55);actions=[]
    for _ in range(300):
        if g.is_over():break
        for seat in range(g.num_players):
            if g.needs_action(seat):
                action=g.bot_action(seat)
                assert g.legal_mask(seat)[action]
                g.step(seat,action);actions.append((seat,action));break
    assert len(actions)>100
    restored,mode,_=C.replay(C.trajectory(55,None,actions))
    assert mode=='ORIGINAL'
    assert restored.state_json()==g.state_json()
