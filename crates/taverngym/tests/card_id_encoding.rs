//! A saved instance marker must never become a new high definition index.
use taverngym::cards::{CardId, db};
use taverngym::{Game, RulesConfig};

#[test]
fn old_identifier_layout_requires_explicit_migration() {
    let game = Game::new(37, RulesConfig::default());
    let mut old = serde_json::to_value(&game).unwrap();
    old.as_object_mut().unwrap().remove("card_id_encoding");
    let decoded: Game = serde_json::from_value(old).unwrap();
    assert!(
        decoded
            .check_loaded()
            .unwrap_err()
            .contains("explicit migration required")
    );
}

#[test]
fn owned_effect_counters_stay_independent_after_save_restore() {
    let mut game = Game::new(37, RulesConfig::default());
    let card = db().id("BG32_MagicItem_860");
    let copy = card.instance(1);
    game.players[0].trinkets = vec![card, copy];
    game.players[0].counters = vec![(card, 3), (copy, 7)];
    let saved = serde_json::to_string(&game).unwrap();
    let restored: Game = serde_json::from_str(&saved).unwrap();
    restored.check_loaded().unwrap();
    assert_eq!(restored.card_id_encoding, CardId::ENCODING_VERSION);
    assert_eq!(restored.players[0].trinkets, vec![card, copy]);
    assert_eq!(restored.players[0].counters, vec![(card, 3), (copy, 7)]);
}

#[test]
fn public_preview_definitions_above_4095_survive_game_round_trip() {
    let mut game = Game::new(372, RulesConfig::default());
    let high = db()
        .find_dbf(136262)
        .expect("published Cannoneer definition");
    assert!(high.idx() >= 4096);
    let minion = game.with_recruit(0, |c| c.new_minion(0, high));
    game.players[0].board.push(minion);
    let restored: Game = serde_json::from_str(&serde_json::to_string(&game).unwrap()).unwrap();
    restored.check_loaded().unwrap();
    let m = &restored.players[0].board[0];
    assert_eq!(db().get(m.card).dbf, 136262);
    assert_eq!((m.atk, m.hp), (1, 7));
    assert_eq!(db().get(db().golden_of(m.card)).dbf, 136263);
    assert_ne!(m.card, CardId((high.idx() as u32) & 0xfff));
}
