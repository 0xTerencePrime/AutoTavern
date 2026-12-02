//! Regression tests for user-reported cases (the original report ledger is not published).
mod common;
use common::*;

fn preview(dbf: u32) -> &'static str {
    db().get(db().find_dbf(dbf).unwrap()).id.as_str()
}

#[test]
fn season_disallows_dark_discovery_even_if_old_uses_are_supplied() {
    let mut g = game(374001);
    g.turn = 9;
    g.players[0].gold = 10;
    assert!(g.can_dark_gift(0), "baseline positive control");
    g.cfg.pool_profile = taverngym::config::PoolProfile::Season372Preview;
    assert!(!g.legal_mask(0)[Action::DarkGift.encode()]);
    let before = serde_json::to_string(&g).unwrap();
    assert!(g.apply(0, Action::DarkGift).is_err());
    assert_eq!(serde_json::to_string(&g).unwrap(), before);
    assert_eq!(RulesConfig::season_372_preview().dark_gift_uses, 0);
}

#[test]
fn cannoneer_actual_end_turn_completes_once_and_refills_the_extra_gold() {
    for (dbf, reward) in [(136262, 1), (136263, 2)] {
        let mut g = game(374002);
        g.cfg.lesser_trinket_turn = 0;
        g.cfg.greater_trinket_turn = 0;
        g.turn = 8;
        set_board(&mut g, 0, &[preview(dbf)]);
        g.players[0].board[0].set_stats(7, 100);
        g.apply(0, Action::EndTurn).unwrap();
        assert!(g.players[0].board[0].mission.unwrap().completed);
        assert_eq!(g.players[0].max_gold_bonus, reward);
        g.start_turn();
        assert_eq!(g.players[0].gold, 10 + reward);
        g.apply(0, Action::EndTurn).unwrap();
        assert_eq!(g.players[0].max_gold_bonus, reward);
    }
}

#[test]
fn cannoneer_checks_the_final_end_turn_attack_in_either_board_order() {
    for (dbf, reward) in [(136262, 1), (136263, 2)] {
        for pirate_first in [false, true] {
            let mut g = game(374003);
            let cards = if pirate_first {
                [preview(dbf), "BGS_009"]
            } else {
                ["BGS_009", preview(dbf)]
            };
            set_board(&mut g, 0, &cards);
            let i = usize::from(!pirate_first);
            g.players[0].board[i].set_stats(3, 100);
            g.apply(0, Action::EndTurn).unwrap();
            assert_eq!(g.players[0].board[i].atk, 7);
            assert_eq!(
                g.players[0].max_gold_bonus, reward,
                "same final 7 Attack, regardless of buffer position"
            );
            assert!(g.players[0].board[i].mission.unwrap().completed);
        }
    }
}

#[test]
fn a_cannoneer_mission_cannot_be_claimed_by_triggering_an_end_turn_effect_early() {
    let mut g = game(374004);
    set_board(&mut g, 0, &[preview(136262)]);
    g.players[0].board[0].set_stats(7, 100);
    // This is the same hook used by Efficient Engineer outside a real turn end.
    g.with_recruit(0, |c| {
        c.run_board_hook(0, |s| s.end_of_turn, 2, "early trigger")
    });
    assert_eq!(g.players[0].max_gold_bonus, 0);
    assert!(!g.players[0].board[0].mission.unwrap().completed);
    g.apply(0, Action::EndTurn).unwrap();
    assert_eq!(g.players[0].max_gold_bonus, 1);
}

#[test]
fn eternus_holds_auto_cast_purchases_until_45_gold_then_casts_even_from_a_full_queue() {
    for full in [false, true] {
        let mut g = game(374005);
        g.players[0].set_hero_power(0, db().find_dbf(136237).unwrap());
        if full {
            for _ in 0..g.cfg.hand_size {
                give(&mut g, 0, "BG28_810");
            }
        }
        let armor = g.players[0].armor;
        g.with_recruit(0, |c| {
            taverngym::content::timewarp::bought(c, 0, Item::spell(cid("BG34_Treasure_934")))
        });
        assert_eq!(g.players[0].armor, armor);
        assert_eq!(g.players[0].stats.gold_spent_total, 0);
        g.players[0].gold = 50;
        g.with_recruit(0, |c| c.spend_gold(0, 44));
        assert_eq!(g.players[0].armor, armor);
        let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        g.players[0].set_hero_power(0, cid("TB_BaconShop_HP_035"));
        g.with_recruit(0, |c| c.spend_gold(0, 1));
        assert_eq!(g.players[0].armor, armor + 10);
        assert!(
            !g.players[0]
                .hand
                .iter()
                .any(|h| h.item.card() == cid("BG34_Treasure_934"))
        );
        assert!(g.players[0].hand_queue.is_empty());
        g.with_recruit(0, |c| c.spend_gold(0, 1));
        assert_eq!(g.players[0].armor, armor + 10);
    }
}

#[test]
fn eternus_is_selectable_in_preview_and_can_naturally_offer_auto_cast_purchases() {
    let mut found = false;
    for seed in 374100..374164 {
        let cfg = RulesConfig {
            num_players: 2,
            hero_choices: 1,
            hero_pool: vec![preview(136236).into()],
            ..RulesConfig::season_372_preview()
        };
        cfg.validate().unwrap();
        let mut g = Game::new(seed, cfg);
        g.apply(0, Action::Choose(0)).unwrap();
        g.apply(1, Action::Choose(0)).unwrap();
        assert_eq!(g.turn, 1);
        assert_eq!(g.players[0].hero, db().find_dbf(136236));
        assert!(g.players[0].skipping);
        assert_eq!(g.players[0].gold, 0);
        let Some(Pending::Timewarp { options, major, .. }) = g.players[0].pending.last() else {
            panic!("first turn Major visit")
        };
        assert!(*major);
        if let Some(i) = options.iter().position(|(x, cost)| {
            *cost <= 2
                && taverngym::script::script(x.card())
                    .is_some_and(|s| s.has_flag(taverngym::script::flag::CAST_ON_BUY))
        }) {
            let card = options[i].0.card();
            g.apply(0, Action::Choose(i)).unwrap();
            assert!(
                g.players[0]
                    .hand
                    .iter()
                    .any(|h| h.item.card() == card && h.held_gold == 45)
            );
            assert_eq!(g.players[0].stats.gold_spent_total, 0);
            found = true;
            break;
        }
    }
    assert!(
        found,
        "auto-cast cards remain naturally reachable for Eternus"
    );
}

#[test]
fn eternus_later_visit_uses_normal_purchase_rules_without_waiting_for_45_gold() {
    let mut g = game(374006);
    g.players[0].set_hero_power(0, db().find_dbf(136237).unwrap());
    g.turn = 6;
    let armor = g.players[0].armor;
    g.with_recruit(0, |c| {
        taverngym::content::timewarp::bought(c, 0, Item::spell(cid("BG34_Treasure_934")))
    });
    assert_eq!(g.players[0].armor, armor + 10);
    assert_eq!(g.players[0].stats.gold_spent_total, 0);
    let m = minion(&mut g, 0, "BGS_004");
    g.with_recruit(0, |c| {
        taverngym::content::timewarp::bought(c, 0, Item::Minion(m))
    });
    assert!(!g.players[0].hand[0].held);
}
