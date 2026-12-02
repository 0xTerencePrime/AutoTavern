//! Published returning family omitted by the initial implementation, E42.
mod common;
use common::*;

fn whelp(golden: bool) -> &'static str {
    db().get(db().find_dbf(if golden { 105529 } else { 105523 }).unwrap())
        .id
        .as_str()
}

#[test]
fn emerald_has_verified_golden_identity_and_a_seasonal_source() {
    let normal = db().get(cid(whelp(false)));
    let gold = db().get(cid(whelp(true)));
    assert_eq!((normal.tier, normal.atk, normal.hp), (1, 0, 3));
    assert_eq!((gold.tier, gold.atk, gold.hp), (1, 0, 6));
    assert_eq!(normal.golden, Some(gold.cid));
    assert_eq!(gold.normal, Some(normal.cid));
    let cfg = RulesConfig::season_372_preview();
    assert!(cfg.pools(normal).minion);
    assert!(!cfg.pools(gold).minion);
    let g = Game::new(
        373901,
        RulesConfig {
            lobby_types: ["DRAGON", "BEAST", "DEMON", "MURLOC", "MECHANICAL"]
                .map(String::from)
                .into(),
            ..cfg
        },
    );
    assert!(g.universe.contains(&normal.cid));
    assert!(!g.universe.contains(&gold.cid));
}

#[test]
fn emerald_end_of_turn_grows_only_its_board_body_with_the_shared_multiplier() {
    for golden in [false, true] {
        for doubled in [false, true] {
            let mut g = game(373902);
            let other = if doubled { "BG26_ICC_901" } else { "BGS_004" };
            set_board(&mut g, 0, &[whelp(golden), other]);
            set_board(&mut g, 1, &[whelp(golden)]);
            give(&mut g, 0, whelp(golden));
            let neighbor = stats(&g, 0)[1];
            g.apply(0, Action::EndTurn).unwrap();
            let base_hp = if golden { 6 } else { 3 };
            let gain = if golden { 2 } else { 1 } * if doubled { 2 } else { 1 };
            assert_eq!(stats(&g, 0)[0], (gain, base_hp + gain));
            assert_eq!(stats(&g, 0)[1], neighbor);
            assert_eq!(stats(&g, 1)[0], (0, base_hp));
            let hand = g.players[0].hand[0].item.as_minion().unwrap();
            assert_eq!((hand.atk, hand.hp), (0, base_hp));
        }
    }
}

#[test]
fn emerald_triple_preserves_earned_growth_and_continues_after_restore() {
    let mut g = game(373903);
    set_board(&mut g, 0, &[whelp(false), whelp(false), whelp(false)]);
    g.with_recruit(0, |c| {
        c.run_board_hook(0, |s| s.end_of_turn, 2, "test growth")
    });
    assert_eq!(stats(&g, 0), vec![(2, 5); 3]);
    g.cfg.triple_copies = 3;
    g.with_recruit(0, |c| c.check_triples(0));
    assert!(g.players[0].board.is_empty());
    let golden = g.players[0]
        .hand
        .remove(0)
        .item
        .as_minion()
        .unwrap()
        .clone();
    assert_eq!(golden.card, cid(whelp(true)));
    assert_eq!((golden.atk, golden.hp), (6, 12));
    g.players[0].board.push(golden);
    let mut loaded: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    loaded.apply(0, Action::EndTurn).unwrap();
    assert_eq!(stats(&loaded, 0), vec![(8, 14)]);
}
