//! E34 direct-return gaps: printed rules, positive/negative cases and shared paths.
mod common;
use common::*;
use taverngym::state::{ShopSlot, SpellMods};

fn form(id: &str, gold: bool) -> &'static str {
    db().get(if gold {
        db().golden_of(cid(id))
    } else {
        cid(id)
    })
    .id
    .as_str()
}
fn end(g: &mut Game) {
    g.with_recruit(0, |c| c.run_board_hook(0, |s| s.end_of_turn, 1, "test end"));
}
fn targeted_play(g: &mut Game, id: &str, target: u32) {
    give(g, 0, id);
    play_last(g, 0);
    let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
        panic!("target menu")
    };
    let i = options.iter().position(|e| *e == target).unwrap();
    g.apply(0, Action::Choose(i)).unwrap();
}
fn stock(g: &mut Game, id: &str) {
    let mut m = minion(g, 0, id);
    g.with_recruit(0, |c| c.apply_tavern_buffs(0, &mut m));
    g.players[0]
        .shop
        .push(ShopSlot::new(m.eid, Item::Minion(m)));
}

#[test]
fn alleycat_summons_one_cat_with_matching_golden_form() {
    for gold in [false, true] {
        let mut g = game(373100);
        give(&mut g, 0, form("BG_CFM_315", gold));
        play_last(&mut g, 0);
        assert_eq!(g.players[0].board.len(), 2);
        let cat = &g.players[0].board[1];
        assert_eq!(cat.card, cid(form("BG_CFM_315t", gold)));
        assert_eq!((cat.atk, cat.hp), if gold { (2, 2) } else { (1, 1) });
    }
}

#[test]
fn sefin_gains_stats_and_missing_bonus_keywords_including_resilient() {
    for gold in [false, true] {
        let mut g = game(373101);
        set_board(&mut g, 0, &[form("BG32_332", gold)]);
        let old = stats(&g, 0)[0];
        g.players[0].board[0].kw = Kw::TAUNT
            .union(Kw::DIVINE_SHIELD)
            .union(Kw::REBORN)
            .union(Kw::WINDFURY);
        end(&mut g);
        let m = &g.players[0].board[0];
        let n = if gold { 4 } else { 2 };
        assert_eq!((m.atk, m.hp), (old.0 + n, old.1 + n));
        assert_eq!(m.kw.count_bonus(), if gold { 6 } else { 5 });
        assert!(!m.kw.has(Kw::STEALTH));
        if gold {
            assert!(m.kw.has(Kw::RESILIENT));
        }
    }
}

#[test]
fn keyword_gem_generators_use_distinct_real_spell_cards_and_gold_counts() {
    for gold in [false, true] {
        let mut g = game(373102);
        set_board(&mut g, 0, &[form("BG35_432", gold), form("BG35_433", gold)]);
        end(&mut g);
        assert_eq!(
            g.players[0]
                .hand
                .iter()
                .filter(|h| h.item.card() == cid("BG20_GEM_Reborn"))
                .count(),
            if gold { 2 } else { 1 }
        );
        give(&mut g, 0, form("BG33_888", gold));
        play_last(&mut g, 0);
        assert_eq!(
            g.players[0]
                .hand
                .iter()
                .filter(|h| h.item.card() == cid("BG20_GEM_DivineShield"))
                .count(),
            if gold { 2 } else { 1 }
        );
        let mut c = combat_ctx(&mut g);
        let eid = c.boards[0][0].eid;
        c.destroy(eid);
        c.resolve_deaths();
        assert_eq!(
            c.g.players[0]
                .hand
                .iter()
                .filter(|h| h.item.card() == cid("BG20_GEM_Taunt"))
                .count(),
            if gold { 2 } else { 1 }
        );
    }
}

#[test]
fn keyword_gems_target_board_and_tavern_but_only_quilboars_gain_keyword() {
    for (spell, kw) in [
        ("BG20_GEM_Taunt", Kw::TAUNT),
        ("BG20_GEM_DivineShield", Kw::DIVINE_SHIELD),
        ("BG20_GEM_Reborn", Kw::REBORN),
    ] {
        for in_shop in [false, true] {
            let mut g = game(373103);
            set_board(&mut g, 0, &["BG26_159", "BG36_345"]);
            g.players[0].shop.clear();
            stock(&mut g, "BG26_159");
            g.players[0].stats.gem_atk = 2;
            g.players[0].stats.gem_hp = 4;
            let target = if in_shop {
                g.players[0].shop[0].sid
            } else {
                g.players[0].board[0].eid
            };
            let before = g.with_recruit(0, |c| {
                let m = c.find_any(target).unwrap();
                (m.atk, m.hp)
            });
            targeted_play(&mut g, spell, target);
            g.with_recruit(0, |c| {
                let m = c.find_any(target).unwrap();
                assert_eq!((m.atk, m.hp), (before.0 + 3, before.1 + 5));
                assert!(m.kw.has(kw));
                assert_eq!(m.gems, 1);
            });
            let target = g.players[0].board[1].eid;
            targeted_play(&mut g, spell, target);
            assert!(!g.players[0].board[1].kw.has(kw));
            assert_eq!(g.players[0].board[1].gems, 1);
        }
    }
}

#[test]
fn keyword_gem_live_display_matches_surveyor_hand_bonus_and_not_tavern_spell_bonus() {
    for id in ["BG20_GEM_Taunt", "BG20_GEM_DivineShield", "BG20_GEM_Reborn"] {
        let mut g = game(373121);
        g.players[0].trinkets.push(cid("BG30_MagicItem_943"));
        g.players[0].stats.gem_atk = 2;
        g.players[0].stats.gem_hp = 4;
        g.players[0].stats.spell_atk = 50;
        set_board(&mut g, 0, &["BG26_159"]);
        let before = stats(&g, 0)[0];
        let shown = g.with_recruit(0, |c| {
            let sh = taverngym::script::Shown {
                side: 0,
                card: cid(id),
                golden: false,
                minion: None,
                data: 0,
                spell_mods: Default::default(),
            };
            taverngym::script::script(cid(id)).unwrap().shown.unwrap()(c, &sh)
        });
        assert_eq!(shown, vec![9, 11]);
        let target = g.players[0].board[0].eid;
        targeted_play(&mut g, id, target);
        assert_eq!(stats(&g, 0)[0], (before.0 + 9, before.1 + 11));
    }
}

#[test]
fn clunker_binds_each_choice_to_target_across_save_with_full_hand_and_brann() {
    for gold in [false, true] {
        let mut g = game(373104);
        g.players[0].tier = 6;
        set_board(&mut g, 0, &["BGS_071", "BG_LOE_077", "BG36_344", "BGS_061"]);
        let target = g.players[0].board[0].eid;
        let before = stats(&g, 0);
        g.universe = vec![cid("BG_BOT_911")];
        g.pool.put(cid("BG_BOT_911"), 10);
        let pool = g.pool.get(cid("BG_BOT_911"));
        targeted_play(&mut g, form("BG29_503", gold), target);
        let n = if gold { 4 } else { 2 };
        assert_eq!(g.players[0].pending.len(), n);
        while g.players[0].hand.len() < 10 {
            give(&mut g, 0, "BG28_810");
        }
        // Leaving the source does not retarget or lose already pending Discover choices.
        g.players[0].board.pop();
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        g.check_loaded().unwrap();
        for _ in 0..n {
            g.apply(0, Action::Choose(0)).unwrap();
        }
        let magnet = db().get(cid("BG_BOT_911"));
        let host = &g.players[0].board[0];
        assert_eq!(
            (host.atk, host.hp),
            (
                before[0].0 + magnet.atk * n as i32,
                before[0].1 + magnet.hp * n as i32
            )
        );
        assert!(host.kw.has(Kw::TAUNT) && host.kw.has(Kw::DIVINE_SHIELD));
        assert_eq!(g.players[0].stats.magnetized, n as i32);
        assert_eq!(g.players[0].hand.len(), 10);
        assert_eq!(g.pool.get(cid("BG_BOT_911")), pool);
        // Hooktusk hears every true Discover even though its hand id is zero.
        assert_eq!(
            g.players[0].board[3].atk,
            before[3].0 + 2 * n as i32 * if gold { 2 } else { 1 }
        );
    }
}

#[test]
fn clunker_does_not_deliver_to_hand_or_reserve_pool_when_target_disappears() {
    let mut g = game(373105);
    g.players[0].tier = 6;
    set_board(&mut g, 0, &["BGS_071"]);
    g.universe = vec![cid("BG_BOT_911")];
    g.pool.put(cid("BG_BOT_911"), 10);
    let target = g.players[0].board[0].eid;
    targeted_play(&mut g, "BG29_503", target);
    g.players[0].board.remove(0);
    let pool = g.pool.get(cid("BG_BOT_911"));
    g.apply(0, Action::Choose(0)).unwrap();
    assert!(g.players[0].hand.is_empty());
    assert_eq!(g.players[0].stats.magnetized, 0);
    assert_eq!(g.pool.get(cid("BG_BOT_911")), pool);
}

#[test]
fn clunker_triggered_combat_discover_is_random_and_cannot_leak_pool_copies() {
    let mut g = game(373106);
    g.players[0].tier = 6;
    g.universe = vec![cid("BG_BOT_911")];
    g.pool.put(cid("BG_BOT_911"), 10);
    set_board(&mut g, 0, &["BGS_071", "BG29_503"]);
    let pool = g.pool.get(cid("BG_BOT_911"));
    let mut c = combat_ctx(&mut g);
    let source = c.boards[0][1].eid;
    let before = c.boards[0][0].atk;
    c.trigger_battlecry_ext(0, source);
    assert_eq!(c.boards[0][0].atk, before + db().get(cid("BG_BOT_911")).atk);
    assert!(c.g.players[0].hand.is_empty() && c.g.players[0].pending.is_empty());
    assert_eq!(c.g.pool.get(cid("BG_BOT_911")), pool);
}

#[test]
fn deepwater_chieftain_generates_clan_on_battlecry_and_deathrattle() {
    for gold in [false, true] {
        let mut g = game(373107);
        give(&mut g, 0, form("BG35_143", gold));
        play_last(&mut g, 0);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        assert_eq!(
            c.g.players[0]
                .hand
                .iter()
                .filter(|h| h.item.card() == cid("BG35_149"))
                .count(),
            if gold { 4 } else { 2 }
        );
    }
}

#[test]
fn clan_buffs_target_then_friendly_murlocs_and_each_receives_spell_modifiers() {
    let mut g = game(373108);
    set_board(&mut g, 0, &["BG35_143", "BG35_143", "BG36_345"]);
    let before = stats(&g, 0);
    let target = g.players[0].board[0].eid;
    g.players[0].stats.spell_atk = 1;
    g.players[0].stats.spell_hp = 2;
    g.with_recruit(0, |c| {
        c.you_cast_with_mods(
            0,
            cid("BG35_149"),
            0,
            target,
            0,
            SpellMods { atk: 3, hp: 4 },
        )
    });
    assert_eq!(stats(&g, 0)[0], (before[0].0 + 12, before[0].1 + 16));
    assert_eq!(stats(&g, 0)[1], (before[1].0 + 6, before[1].1 + 8));
    assert_eq!(stats(&g, 0)[2], before[2]);
    assert_eq!(g.players[0].stats.tavern_spells_cast, 1);
}

#[test]
fn deflect_only_gains_attack_and_shield_from_friendly_combat_mechs() {
    for gold in [false, true] {
        let mut g = game(373109);
        set_board(&mut g, 0, &[form("BGS_071", gold)]);
        let before = stats(&g, 0)[0].0;
        g.with_recruit(0, |c| {
            c.summon_card(0, 1, cid("BG_BOT_911"), 1);
        });
        assert_eq!(g.players[0].board[0].atk, before);
        let mut c = combat_ctx(&mut g);
        c.boards[0][0].kw.clear(Kw::DIVINE_SHIELD);
        c.summon_card(1, 0, cid("BG_BOT_911"), 1);
        c.summon_card(0, 2, cid("BG_CFM_315t"), 1);
        assert_eq!(c.boards[0][0].atk, before);
        assert!(!c.boards[0][0].kw.has(Kw::DIVINE_SHIELD));
        c.summon_card(0, 3, cid("BG_BOT_911"), 1);
        assert_eq!(c.boards[0][0].atk, before + if gold { 4 } else { 2 });
        assert!(c.boards[0][0].kw.has(Kw::DIVINE_SHIELD));
        assert_eq!(c.g.players[0].board[0].atk, before);
    }
}

#[test]
fn deflect_o_bot_does_not_trigger_on_its_own_reborn() {
    // Confirmed by the maintainer: its own Reborn summon does not count.
    for gold in [false, true] {
        let mut g = game(373120);
        let mut m = minion(&mut g, 0, form("BGS_071", gold));
        let base_atk = m.atk;
        m.give(Kw::REBORN);
        let old = m.eid;
        let mut c = Ctx::new(&mut g, [vec![m], vec![]], [Some(0), None], true);
        c.boards[0][0].destroyed = true;
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), 1, "it came back");
        assert_ne!(c.boards[0][0].eid, old, "as a new body");
        assert_eq!(
            c.boards[0][0].atk, base_atk,
            "its own Reborn must not trigger it"
        );
    }
}

#[test]
fn earthsong_plays_base_gems_plus_one_repeat_for_every_distinct_bonus_keyword() {
    for gold in [false, true] {
        let mut g = game(373110);
        set_board(&mut g, 0, &[form("BG35_431", gold), "BG36_345"]);
        g.players[0].board[0].give(Kw::RESILIENT.union(Kw::TAUNT).union(Kw::STEALTH));
        let before = stats(&g, 0);
        end(&mut g);
        let n = if gold { 8 } else { 4 }; // Base + Windfury + Taunt + Resilient; not Stealth.
        for (m, old) in g.players[0].board.iter().zip(before) {
            assert_eq!((m.atk, m.hp), (old.0 + n, old.1 + n));
            assert_eq!(m.gems, n as u16);
        }
        assert_eq!(
            g.players[0].stats.tavern_spells_cast, 0,
            "this minion plays gems, not the player casting Tavern spells"
        );
    }
}

#[test]
fn evoker_improves_only_from_own_tavern_casts_and_combat_improvement_persists() {
    for gold in [false, true] {
        let mut g = game(373111);
        set_board(&mut g, 0, &[form("BG32_822", gold), "BG35_814", "BG36_345"]);
        let before = stats(&g, 0);
        let target = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            c.you_cast(0, cid("BG20_GEM"), 0, target, 0);
            c.you_cast(0, cid("BG28_810"), 0, 0, 0);
        });
        g.with_recruit(1, |c| c.you_cast(0, cid("BG28_810"), 0, 0, 0));
        let mul = if gold { 2 } else { 1 };
        assert_eq!(g.players[0].board[0].counter, mul);
        let mut c = combat_ctx(&mut g);
        c.run_board_hook(0, |s| s.start_of_combat, 1, "test");
        assert_eq!(c.boards[0][1].atk, before[1].0 + 4 * mul);
        assert_eq!(c.boards[0][2].atk, before[2].0);
        c.you_cast(0, cid("BG28_810"), 0, 0, 0);
        assert_eq!(c.g.players[0].board[0].counter, 2 * mul);
        assert_eq!(c.g.players[0].board[1].atk, before[1].0);
    }
}

#[test]
fn kangor_summons_first_dead_mechs_plain_and_preserves_golden_identity() {
    for gold in [false, true] {
        let mut g = game(373112);
        set_board(
            &mut g,
            0,
            &[
                "BG_CFM_315t",
                "BG_BOT_911",
                form("BG_BOT_911", true),
                "BG29_503",
                "BG26_148",
                form("BGS_012", gold),
            ],
        );
        g.players[0].board[1].add_stats(100, 100);
        g.players[0].board[1].give(Kw::WINDFURY);
        let mut c = combat_ctx(&mut g);
        let eids: Vec<_> = c.boards[0].iter().map(|m| m.eid).collect();
        for e in &eids[..5] {
            c.destroy(*e);
            c.resolve_deaths();
        }
        c.destroy(eids[5]);
        c.resolve_deaths();
        let n = if gold { 4 } else { 2 };
        let expected = [
            "BG_BOT_911",
            form("BG_BOT_911", true),
            "BG29_503",
            "BG26_148",
        ];
        assert_eq!(c.boards[0].len(), n);
        for (m, id) in c.boards[0].iter().zip(&expected[..n]) {
            let d = db().get(cid(id));
            assert_eq!(m.card, d.cid);
            assert_eq!((m.atk, m.hp), (d.atk, d.hp));
        }
        assert!(!c.boards[0][0].kw.has(Kw::WINDFURY));
        assert_eq!(
            c.g.players[0].board[1].atk,
            db().get(cid("BG_BOT_911")).atk + 100
        );
    }
}

#[test]
fn jazzer_and_piper_improve_opposite_gem_stats_and_three_quilboar_targets_only_its_type() {
    for gold in [false, true] {
        let mut g = game(373113);
        give(&mut g, 0, form("BG26_159", gold));
        play_last(&mut g, 0);
        let mul = if gold { 2 } else { 1 };
        assert_eq!(
            (g.players[0].stats.gem_atk, g.players[0].stats.gem_hp),
            (0, mul)
        );
        set_board(
            &mut g,
            0,
            &[
                form("BG26_160", gold),
                form("BG26_867", gold),
                "BG26_159",
                "BG36_345",
            ],
        );
        let before = stats(&g, 0);
        let mut c = combat_ctx(&mut g);
        let a = c.boards[0][0].eid;
        let b = c.boards[0][1].eid;
        c.destroy(a);
        c.resolve_deaths();
        assert_eq!(c.g.players[0].stats.gem_atk, mul);
        c.destroy(b);
        c.resolve_deaths();
        let n = 3 * mul * (1 + mul);
        assert_eq!(
            (c.boards[0][0].atk, c.boards[0][0].hp),
            (before[2].0 + n, before[2].1 + n)
        );
        assert_eq!((c.boards[0][1].atk, c.boards[0][1].hp), before[3]);
        assert_eq!(
            c.g.players[0].board[2].atk, before[2].0,
            "combat gems are temporary"
        );
    }
}

#[test]
fn reef_excludes_present_types_typeless_and_higher_tiers_with_all_type_blocking() {
    for gold in [false, true] {
        let mut g = game(373114);
        g.players[0].tier = 4;
        g.universe = vec![
            cid("BG_CFM_315"),
            cid("BGS_071"),
            cid("BG36_345"),
            cid("BG32_822"),
        ];
        g.pool.put(cid("BGS_071"), 10);
        set_board(&mut g, 0, &["BG_CFM_315"]);
        give(&mut g, 0, form("BG23_016", gold));
        play_last(&mut g, 0);
        assert_eq!(g.players[0].pending.len(), if gold { 2 } else { 1 });
        while let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() {
            assert_eq!(options.len(), 1);
            assert_eq!(options[0].card(), cid("BGS_071"));
            g.apply(0, Action::Choose(0)).unwrap();
        }
        let n = g.players[0].hand.len();
        g.players[0].board[0].races = Races::ALL;
        let eid = g.players[0].board[1].eid;
        g.with_recruit(0, |c| c.trigger_battlecry_ext(0, eid));
        assert_eq!(g.players[0].hand.len(), n);
        assert!(g.players[0].pending.is_empty());
    }
}

#[test]
fn reverber_drake_casts_roar_with_modifiers_and_separate_growth_enchantments() {
    for gold in [false, true] {
        let mut g = game(373115);
        set_board(&mut g, 0, &["BG35_814"]);
        let before = stats(&g, 0)[0];
        let target = g.players[0].board[0].eid;
        g.players[0].stats.spell_atk = 1;
        g.players[0].stats.spell_hp = 2;
        targeted_play(&mut g, form("BG31_300", gold), target);
        let n = if gold { 2 } else { 1 };
        assert_eq!(g.players[0].stats.tavern_spells_cast, n);
        end(&mut g);
        assert_eq!(stats(&g, 0)[0], (before.0 + 4 * n, before.1 + 5 * n));
    }
}

#[test]
fn scrap_scraper_generates_only_eligible_magnetic_mechs_into_hand() {
    for gold in [false, true] {
        let mut g = game(373116);
        g.players[0].tier = 2;
        g.universe = vec![cid("BG_BOT_911"), cid("BGS_071"), cid("BG26_148")];
        set_board(&mut g, 0, &[form("BG26_148", gold)]);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        assert!(c.boards[0].is_empty());
        assert_eq!(c.g.players[0].hand.len(), if gold { 2 } else { 1 });
        assert!(
            c.g.players[0]
                .hand
                .iter()
                .all(|h| h.item.card() == cid("BG_BOT_911"))
        );
    }
}

#[test]
fn void_pup_tier_bonuses_apply_current_future_frozen_and_stat_reset_without_stacking_twice() {
    for gold in [false, true] {
        let mut g = game(373117);
        g.players[0].shop.clear();
        stock(&mut g, "BGS_071");
        stock(&mut g, "BG29_503");
        let low = g.players[0].shop[0].item.as_minion().unwrap().atk;
        let high = g.players[0].shop[1].item.as_minion().unwrap().atk;
        give(&mut g, 0, form("BG35_152", gold));
        play_last(&mut g, 0);
        let n = if gold { 6 } else { 3 };
        assert_eq!(g.players[0].shop[0].item.as_minion().unwrap().atk, low + n);
        assert_eq!(g.players[0].shop[1].item.as_minion().unwrap().atk, high);
        g.apply(0, Action::Sell(0)).unwrap();
        g.players[0].shop[0].frozen = true;
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        g.check_loaded().unwrap();
        let sid = g.players[0].shop[0].sid;
        g.start_turn();
        let m = g.players[0]
            .shop
            .iter()
            .find(|s| s.sid == sid)
            .unwrap()
            .item
            .as_minion()
            .unwrap();
        assert_eq!(m.atk, low + n);
        g.with_recruit(0, |c| c.set_stats(sid, 10, 11));
        let m = g.players[0]
            .shop
            .iter()
            .find(|s| s.sid == sid)
            .unwrap()
            .item
            .as_minion()
            .unwrap();
        assert_eq!((m.atk, m.hp), (10 + n, 11 + n));
        let mut future = minion(&mut g, 0, "BGS_071");
        g.with_recruit(0, |c| c.apply_tavern_buffs(0, &mut future));
        assert_eq!(future.atk, low + n);
        assert_eq!(g.players[0].stats.tavern_tier_atk, [0, n, n, n, 0, 0, 0, 0]);
        assert_eq!(g.players[1].stats.tavern_tier_atk, [0; 8]);
        g.with_recruit(0, |c| c.clear_shop(0));
        g.players[0].tier = 3;
        g.players[0].gold = 10;
        g.universe = vec![cid("BGS_071")];
        g.pool.put(cid("BGS_071"), 20);
        g.apply(0, Action::Refresh).unwrap();
        let offers: Vec<_> = g.players[0]
            .shop
            .iter()
            .filter_map(|s| s.item.as_minion())
            .collect();
        assert!(!offers.is_empty());
        assert!(offers.iter().all(|m| m.atk == low + n));
    }
}

#[test]
fn wintergrasp_gets_tomb_turning_and_vaelastrasz_rally_gets_dragons() {
    for gold in [false, true] {
        let mut g = game(373118);
        g.players[0].tier = 6;
        g.universe = vec![cid("BG35_814")];
        set_board(
            &mut g,
            0,
            &[form("BG34_694", gold), form("BG34_Giant_585", gold)],
        );
        set_board(&mut g, 1, &["BG36_345"]);
        g.players[1].board[0].set_stats(0, 10000);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        let rally = c.boards[0][1].eid;
        c.destroy(source);
        c.resolve_deaths();
        taverngym::combat::attack_now(&mut c, 0, rally);
        let n = if gold { 2 } else { 1 };
        for id in ["BG34_888", "BG35_814"] {
            assert_eq!(
                c.g.players[0]
                    .hand
                    .iter()
                    .filter(|h| h.item.card() == cid(id))
                    .count(),
                n
            );
        }
    }
}

#[test]
fn macaw_portrait_adds_leftmost_battlecry_with_gold_and_brann_repeats() {
    for gold in [false, true] {
        let mut g = game(373119);
        g.players[0].trinkets.push(cid("BG32_MagicItem_803"));
        set_board(
            &mut g,
            0,
            &["BG26_159", "BG_LOE_077", form("BGS_078", gold), "BG35_143"],
        );
        set_board(&mut g, 1, &["BG36_345"]);
        g.players[1].board[0].set_stats(0, 10000);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][2].eid;
        taverngym::combat::attack_now(&mut c, 0, source);
        assert_eq!(c.g.players[0].stats.gem_hp, if gold { 4 } else { 2 });
        // The other Battlecry (Chieftain) is not triggered; its Deathrattle still is.
        assert_eq!(c.g.players[0].hand.len(), if gold { 2 } else { 1 });
    }
}

#[test]
fn macaw_portrait_purchase_gives_one_macaw_via_the_normal_hand_pipeline() {
    let mut g = game(373120);
    g.players[0].gold = 20;
    g.players[0].pending.push(Pending::Trinket {
        options: vec![cid("BG32_MagicItem_803")],
        free: false,
        replace: None,
    });
    g.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(g.players[0].hand.len(), 1);
    assert_eq!(g.players[0].hand[0].item.card(), cid("BGS_078"));
    assert!(g.players[0].has_trinket_id(cid("BG32_MagicItem_803")));
}
