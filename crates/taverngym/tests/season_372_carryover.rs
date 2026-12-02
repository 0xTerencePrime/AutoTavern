//! 37.0.3 server changes carried into the 37.2 candidate; official sources in E31.
mod common;
use common::*;
use taverngym::state::ShopSlot;

#[test]
fn felboar_waits_for_four_you_cast_spells_in_both_forms() {
    for (id, mult) in [("BG28_633", 1), ("BG28_633_G", 2)] {
        let mut g = game(372900);
        set_board(&mut g, 0, &[id]);
        let mut food = minion(&mut g, 0, "BGS_004");
        food.set_stats(11, 13);
        g.players[0].shop = vec![ShopSlot::new(food.eid, Item::Minion(food))];
        let before = stats(&g, 0)[0];
        for _ in 0..3 {
            g.with_recruit(0, |c| c.you_cast(0, cid("BG28_810"), 0, 0, 0));
        }
        assert_eq!(g.players[0].shop.len(), 1);
        assert_eq!(stats(&g, 0)[0], before);
        g.with_recruit(0, |c| c.cast_spell(0, cid("BG28_810"), 0, 0, 0));
        assert_eq!(
            g.players[0].shop.len(),
            1,
            "an effect cast is not a you-cast"
        );
        g.with_recruit(0, |c| c.you_cast(0, cid("BG28_810"), 0, 0, 0));
        assert!(g.players[0].shop.is_empty());
        assert_eq!(
            stats(&g, 0)[0],
            (before.0 + 11 * mult, before.1 + 13 * mult)
        );
    }
}

#[test]
fn champion_battlecry_and_deathrattle_use_the_verified_normal_and_golden_gem_values() {
    for (id, n) in [("BG23_017", 1), ("BG23_017_G", 2)] {
        let mut g = game(372901);
        give(&mut g, 0, id);
        play_last(&mut g, 0);
        assert_eq!(
            (g.players[0].stats.gem_atk, g.players[0].stats.gem_hp),
            (n, n)
        );
        let eid = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            c.destroy(eid);
            c.resolve_deaths();
        });
        assert_eq!(
            (g.players[0].stats.gem_atk, g.players[0].stats.gem_hp),
            (2 * n, 2 * n)
        );
    }
}

#[test]
fn shark_cannot_be_drawn_below_tier_five_and_both_forms_show_five() {
    let mut g = game(372902);
    g.universe = vec![cid("BG36_206")];
    g.pool.put(cid("BG36_206"), 100);
    g.players[0].tier = 4;
    g.players[0].gold = 10;
    g.players[0].shop.clear();
    g.apply(0, Action::Refresh).unwrap();
    assert!(
        g.players[0]
            .shop
            .iter()
            .all(|s| s.item.as_minion().is_none())
    );
    g.players[0].tier = 5;
    g.apply(0, Action::Refresh).unwrap();
    assert!(
        g.players[0]
            .shop
            .iter()
            .any(|s| s.item.card() == cid("BG36_206"))
    );
    assert_eq!(db().get(cid("BG36_206_G")).tier, 5);
}

#[test]
fn orb_filters_the_wand_only_when_quilboar_are_in_the_lobby() {
    for quilboar in [false, true] {
        let mut g = game(372903);
        g.lobby_races = if quilboar {
            Races::QUILBOAR
        } else {
            Races::BEAST
        };
        let wand = cid("BG36_MagicItem_307");
        g.trinket_universe = vec![wand];
        g.with_recruit(0, |c| {
            taverngym::content::grant_trinket(c, 0, cid("BG35_MagicItem_816"))
        });
        assert_eq!(g.players[0].has_trinket_id(wand), !quilboar);
    }
}

#[test]
fn kithix_requires_aberrations_even_when_optional_hero_type_filter_is_disabled() {
    for enabled in [false, true] {
        for aberrations in [false, true] {
            let g = Game::new(
                372904,
                RulesConfig {
                    hero_type_filter: enabled,
                    lobby_types: vec![
                        "BEAST".into(),
                        "MURLOC".into(),
                        "DEMON".into(),
                        "DRAGON".into(),
                        if aberrations {
                            "ABERRATION".into()
                        } else {
                            "MECHANICAL".into()
                        },
                    ],
                    ..RulesConfig::default()
                },
            );
            assert_eq!(
                g.lobby_heroes().any(|d| d.id == "BG36_HERO_002"),
                aberrations
            );
        }
    }
}

#[test]
fn current_bans_unban_and_exclusions_reach_all_generation_pools() {
    let mut g = Game::new(
        372905,
        RulesConfig {
            lobby_types: vec![
                "UNDEAD".into(),
                "MECHANICAL".into(),
                "BEAST".into(),
                "MURLOC".into(),
                "ABERRATION".into(),
            ],
            ..RulesConfig::default()
        },
    );
    for banned in [
        "BG36_MagicItem_812",
        "BG36_MagicItem_412",
        "BG36_MagicItem_412t2",
    ] {
        assert!(!g.trinket_universe.contains(&cid(banned)), "{banned}");
    }
    assert!(g.trinket_universe.contains(&cid("BG32_MagicItem_300")));
    assert!(!g.universe.contains(&cid("BG34_320")));
    g.cfg.excluded_cards.push("BG32_MagicItem_300".into());
    assert!(!g.trinket_eligible(0, cid("BG32_MagicItem_300")));
    let g = Game::new(372906, g.cfg.clone());
    assert!(!g.trinket_universe.contains(&cid("BG32_MagicItem_300")));
}

#[test]
fn late_gift_restriction_starts_at_turn_ten_and_cannot_be_bypassed_by_golden_identity() {
    use taverngym::recruit::late_gift_type_allowed as allowed;
    for id in ["BG36_356", "BG35_342", "BG35_123", "BG36_102"] {
        for card in [cid(id), db().golden_of(cid(id))] {
            assert!(allowed(db().get(card), 9, Races::NONE));
            assert!(!allowed(db().get(card), 10, Races::NONE));
            assert!(!allowed(db().get(card), 10, Races::PIRATE));
        }
    }
    assert!(allowed(db().get(cid("BG35_342")), 10, Races::MECH));
    assert!(allowed(db().get(cid("BG36_102")), 10, Races::ABERRATION));
    assert!(allowed(db().get(cid("BGS_004")), 10, Races::NONE));
}

#[test]
fn dark_gift_button_does_not_fallback_to_a_late_restricted_minion() {
    let mut g = game(372907);
    g.turn = 10;
    g.lobby_races = Races::DEMON.union(Races::MECH);
    set_board(&mut g, 0, &["BGS_004"]);
    let golem = cid("BG35_342");
    g.universe = vec![golem];
    g.pool.put(golem, 100);
    let options = g.with_recruit(0, |c| c.dark_gift_options(0));
    assert!(options.is_empty());
    set_board(&mut g, 0, &["BG_BOT_312"]);
    let options = g.with_recruit(0, |c| c.dark_gift_options(0));
    assert_eq!(options.len(), 1);
    assert_eq!(options[0].card(), golem);
}

#[test]
fn new_timewarp_gift_discovers_obey_the_late_gate_and_trastath_uses_real_turn() {
    for turn in [9, 10] {
        let mut g = game(372908);
        g.turn = turn;
        g.lobby_races = Races::DEMON.union(Races::MECH);
        set_board(&mut g, 0, &["BGS_004"]);
        let golem = cid("BG35_342");
        g.universe = vec![golem];
        g.pool.put(golem, 100);
        let fuel = db().find_dbf(135974).unwrap();
        g.with_recruit(0, |c| c.you_cast(0, fuel, 0, 0, 0));
        assert_eq!(g.players[0].pending.len(), if turn == 9 { 2 } else { 0 });
    }
    let mut g = game(372909);
    g.turn = 1;
    let harbinger = cid("BG35_123");
    g.universe = vec![harbinger];
    g.pool.put(harbinger, 100);
    g.set_hero_power(0, 0, cid("BG36_HERO_101p"));
    assert!(
        matches!(g.players[0].pending.last(), Some(Pending::Discover { options, .. }) if options.iter().any(|x| x.card()==harbinger))
    );
}

#[test]
fn twenty_four_trinket_quotes_and_actual_payments_follow_the_hotfix() {
    let expected = [
        ("BG30_MagicItem_962", 5),
        ("BG32_MagicItem_808", 3),
        ("BG32_MagicItem_892", 4),
        ("BG36_MagicItem_409", 1),
        ("BG35_MagicItem_306", 3),
        ("BG36_MagicItem_800", 1),
        ("BG30_MagicItem_411", 0),
        ("BG36_MagicItem_307", 1),
        ("BG32_MagicItem_278", 0),
        ("BG36_MagicItem_390", 0),
        ("BG35_MagicItem_150", 0),
        ("BG30_MagicItem_821", 0),
        ("BG36_MagicItem_402", 2),
        ("BG30_MagicItem_442", 7),
        ("BG36_MagicItem_450", 5),
        ("BG35_MagicItem_732", 7),
        ("BG36_MagicItem_308", 6),
        ("BG36_MagicItem_414", 5),
        ("BG36_MagicItem_423t", 0),
        ("BG30_MagicItem_801", 1),
        ("BG32_MagicItem_284", 0),
        ("BG35_MagicItem_740", 0),
        ("BG32_MagicItem_361t", 1),
        ("BG30_MagicItem_914t", 0),
    ];
    for (id, cost) in expected {
        let mut g = game(372910);
        g.players[0].gold = 100;
        g.players[0].trinket_pivots.clear();
        let card = cid(id);
        assert_eq!(g.trinket_price(0, card), cost, "{id}");
        g.players[0].pending.push(Pending::Trinket {
            options: vec![card],
            free: false,
            replace: None,
        });
        let spent = g.players[0].stats.gold_spent_total;
        g.apply(0, Action::Choose(0)).unwrap();
        assert_eq!(g.players[0].stats.gold_spent_total - spent, cost, "{id}");
        assert!(g.players[0].has_trinket_id(card), "{id}");
    }
}
