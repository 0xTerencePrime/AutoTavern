mod common;
use common::*;
use taverngym::{content, script::TargetSpec, state::ShopSlot};
fn card(dbf: u32) -> CardId {
    db().find_dbf(dbf).unwrap()
}
fn id(dbf: u32) -> &'static str {
    db().get(card(dbf)).id.as_str()
}
fn form(dbf: u32, gold: bool) -> &'static str {
    db().get(if gold {
        db().golden_of(card(dbf))
    } else {
        card(dbf)
    })
    .id
    .as_str()
}
fn activate(g: &mut Game, idx: usize, target: Option<u32>) {
    g.players[0].gold = 30;
    g.apply(0, Action::Activate(idx)).unwrap();
    if let Some(t) = target {
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!("target")
        };
        let n = options.iter().position(|e| *e == t).unwrap();
        g.apply(0, Action::Choose(n)).unwrap();
    }
}
fn hook(g: &mut Game, idx: usize, end: bool) {
    let e = g.players[0].board[idx].eid;
    g.with_recruit(0, |c| {
        c.run_minion_hook(
            0,
            e,
            if end {
                |s| s.end_of_turn
            } else {
                |s| s.start_of_turn
            },
            1,
            "fixture",
        )
    });
}
fn gift_pool(g: &mut Game, tier: u8) -> Vec<CardId> {
    let cs: Vec<_> = db()
        .iter()
        .filter(|d| {
            d.is_minion()
                && d.normal.is_none()
                && d.tier == tier
                && d.races.intersects(Races::DRAGON)
                && !d.kw.has(Kw::DIVINE_SHIELD)
                && !d.mech.has(taverngym::types::Mech::DEATHRATTLE)
                && !d.mech.has(taverngym::types::Mech::BATTLECRY)
                && !d.mech.has(taverngym::types::Mech::AVENGE)
                && taverngym::script::script(d.cid).is_some()
        })
        .take(3)
        .map(|d| d.cid)
        .collect();
    assert!(!cs.is_empty());
    g.universe = cs.clone();
    for c in &cs {
        g.pool.put(*c, 20);
    }
    g.turn = 7;
    g.players[0].tier = 6;
    g.gift_universe = vec![cid("BG36_MidGameEffect_000t71")];
    cs
}
fn picks(g: &mut Game, n: usize, tier: u8) {
    assert_eq!(g.players[0].pending.len(), n);
    for _ in 0..n {
        let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
            panic!("discover")
        };
        assert!(!options.is_empty());
        for it in options {
            let m = it.as_minion().unwrap();
            assert_eq!(m.tier, tier);
            assert!(m.is(Races::DRAGON));
            assert_eq!(m.attached.len(), 1);
        }
        g.apply(0, Action::Choose(0)).unwrap();
    }
    assert_eq!(g.players[0].hand.len(), n);
    for h in &g.players[0].hand {
        let m = h.item.as_minion().unwrap();
        assert_eq!(m.atk, db().get(m.card).atk + 15);
    }
}

#[test]
fn slinger_filters_other_nongolden_murlocs_and_golden_second_target_is_distinct() {
    for gold in [false, true] {
        let mut g = game(372700);
        set_board(
            &mut g,
            0,
            &[form(135902, gold), "BG22_202", "BG22_202", id(134521)],
        );
        let t = g.players[0].board[1].eid;
        let e = g.players[0].board[0].eid;
        let spec = TargetSpec::AnyNonGoldenRaceOther(Races::MURLOC);
        assert!(g.has_targets_from(0, spec, e));
        g.with_recruit(0, |c| {
            assert_eq!(c.legal_targets(0, spec, e).len(), 2);
            c.trigger_battlecry(0, e, t, 0);
        });
        assert!(g.players[0].board[1].golden);
        assert_eq!(g.players[0].board[2].golden, gold);
        assert!(!g.players[0].board[3].golden);
        if gold {
            assert!(!g.has_targets_from(0, spec, e));
        }
    }
    let mut g = game(372700);
    set_board(&mut g, 0, &[id(135902)]);
    let m = minion(&mut g, 0, "BG22_202");
    let t = m.eid;
    g.players[0].shop = vec![ShopSlot::new(t, Item::Minion(m))];
    let e = g.players[0].board[0].eid;
    g.with_recruit(0, |c| c.trigger_battlecry(0, e, t, 0));
    assert!(g.players[0].shop[0].item.as_minion().unwrap().golden);
}

#[test]
fn sergeant_improves_once_per_real_attack_gain_and_keeps_combat_progress() {
    for gold in [false, true] {
        let mut g = game(372701);
        set_board(&mut g, 0, &[form(135906, gold), id(134521)]);
        let e = g.players[0].board[0].eid;
        let target = g.players[0].board[1].eid;
        let k = if gold { 2 } else { 1 };
        g.with_recruit(0, |c| {
            c.buff(e, 8, 0);
            c.buff(e, 0, 9);
            c.buff(e, -1, 0);
        });
        assert_eq!(g.players[0].board[0].counter, k);
        let mut c = Ctx::new(&mut g, [vec![], vec![]], [Some(0), None], true);
        c.boards[0] = c.g.players[0].board.clone();
        c.buff_temp(e, 2, 0);
        assert_eq!(c.g.players[0].board[0].counter, 2 * k);
        let hp = c.minion(target).unwrap().max_hp;
        c.destroy(e);
        c.resolve_deaths();
        assert_eq!(c.minion(target).unwrap().max_hp, hp + 9 * k);
    }
}

#[test]
fn saturated_temporary_stats_do_not_fire_growth_hooks_or_buddy_gains() {
    let mut g = game(372702);
    set_board(&mut g, 0, &[id(135906), "TB_BaconShop_HERO_39_Buddy"]);
    g.players[0].board[0].set_stats(i32::MAX, i32::MAX);
    let e = g.players[0].board[0].eid;
    let hp = g.players[0].board[1].max_hp;
    g.with_recruit(0, |c| c.buff_temp(e, 100, 100));
    assert_eq!(g.players[0].board[0].counter, 0);
    assert_eq!(g.players[0].board[1].max_hp, hp);
}

#[test]
fn soldier_copies_actual_permanent_and_temporary_gains_but_not_hand_or_losses() {
    for gold in [false, true] {
        let mut g = game(372703);
        set_board(&mut g, 0, &[form(136266, gold)]);
        let e = g.players[0].board[0].eid;
        let d = g.players[0].deity.as_ref().unwrap();
        let old = (d.atk, d.hp);
        let k = if gold { 2 } else { 1 };
        let hand = give(&mut g, 0, form(136266, gold));
        g.with_recruit(0, |c| {
            c.buff(hand, 10, 10);
            c.buff(e, 3, 4);
            c.buff_temp(e, 2, 1);
            c.buff(e, -1, -1);
        });
        let d = g.players[0].deity.as_ref().unwrap();
        assert_eq!((d.atk, d.hp), (old.0 + 5 * k, old.1 + 5 * k));
        let m = &g.players[0].board[0];
        let (a, h) = (m.atk, m.max_hp);
        g.with_recruit(0, |c| c.set_stats(e, a + 2, h));
        assert_eq!(g.players[0].deity.as_ref().unwrap().atk, old.0 + 7 * k);
    }
}

#[test]
fn gifted_families_use_strict_type_tier_counts_and_apply_gift_on_gain() {
    for (source, tier, act, count) in [
        (135910, 4, true, 1),
        (135959, 3, false, 1),
        (135974, 6, false, 2),
    ] {
        for gold in [false, true] {
            if !act && gold {
                continue;
            }
            let mut g = game(372704);
            g.cfg.pool_profile = taverngym::config::PoolProfile::Season372Preview;
            g.cfg.dark_gift_uses = 0;
            assert!(!g.can_dark_gift(0));
            let cs = gift_pool(&mut g, tier);
            let dragon = db().get(cs[0]).id.clone();
            if act {
                set_board(&mut g, 0, &[form(source, gold), &dragon]);
                activate(&mut g, 0, None);
            } else {
                set_board(&mut g, 0, &[&dragon]);
                g.with_recruit(0, |c| c.cast_spell(0, card(source), 0, 0, 0));
            }
            picks(&mut g, count * if gold { 2 } else { 1 }, tier);
        }
    }
}

#[test]
fn gifted_scout_improves_tier_on_board_caps_at_six_and_golden_discovers_twice() {
    for gold in [false, true] {
        let mut g = game(372705);
        gift_pool(&mut g, 6);
        set_board(&mut g, 0, &[form(135968, gold)]);
        for _ in 0..8 {
            hook(&mut g, 0, false);
        }
        g.apply(0, Action::Sell(0)).unwrap();
        picks(&mut g, if gold { 2 } else { 1 }, 6);
    }
}

#[test]
fn rite_copies_plain_body_and_applies_only_the_chosen_gift() {
    let mut g = game(372706);
    let cs = gift_pool(&mut g, 3);
    set_board(&mut g, 0, &[db().get(cs[0]).id.as_str()]);
    let e = g.players[0].board[0].eid;
    g.with_recruit(0, |c| {
        c.buff(e, 77, 88);
        c.give_kw(e, Kw::STEALTH);
        c.cast_spell(0, card(135975), 0, e, 0);
    });
    let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
        panic!()
    };
    assert_eq!(options.len(), 1);
    let m = options[0].as_minion().unwrap();
    assert_eq!(m.atk, db().get(cs[0]).atk);
    assert!(!m.has(Kw::STEALTH));
    let copies = g.pool.get(cs[0]);
    g.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(g.pool.get(cs[0]), copies - 1);
    let m = g.players[0].hand[0].item.as_minion().unwrap();
    assert_eq!(m.atk, db().get(m.card).atk + 15);
}

#[test]
fn avalanche_uses_sale_effects_max_health_and_bonus_keywords_in_both_forms() {
    for gold in [false, true] {
        let mut g = game(372707);
        set_board(&mut g, 0, &[form(135962, gold), id(134537)]);
        let e = g.players[0].board[1].eid;
        g.players[0].board[1].set_stats(11, 19);
        g.players[0].board[1].hp = 1;
        g.players[0].board[1].give(Kw::STEALTH.union(Kw::RESILIENT));
        let b = stats(&g, 0)[0];
        activate(&mut g, 0, Some(e));
        let k = if gold { 2 } else { 1 };
        assert_eq!(stats(&g, 0)[0], (b.0 + 11 * k, b.1 + 19 * k));
        assert_eq!(g.players[0].gold, 31);
        assert_eq!(g.players[0].stats.minions_sold, 1);
        assert!(g.players[0].board[0].has(Kw::RESILIENT));
        assert!(!g.players[0].board[0].has(Kw::STEALTH));
        assert_eq!(g.players[0].hand.len(), 1);
    }
}

#[test]
fn recyclebot_uses_sold_snapshot_and_produces_independent_normal_satellites() {
    for gold in [false, true] {
        let mut g = game(372708);
        set_board(&mut g, 0, &[form(136276, gold)]);
        let m = &mut g.players[0].board[0];
        m.set_stats(27, 41);
        m.hp = 1;
        m.give(Kw::RESILIENT.union(Kw::STEALTH));
        g.apply(0, Action::Sell(0)).unwrap();
        assert_eq!(g.players[0].hand.len(), if gold { 2 } else { 1 });
        let mut ids = vec![];
        for h in &g.players[0].hand {
            let m = h.item.as_minion().unwrap();
            assert_eq!(m.card, cid("BG31_171t"));
            assert_eq!((m.atk, m.hp, m.max_hp), (27, 41, 41));
            assert!(m.has(Kw::MAGNETIC));
            assert!(m.has(Kw::RESILIENT));
            assert!(!m.has(Kw::STEALTH));
            ids.push(h.hid);
        }
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), g.players[0].hand.len());
    }
}

#[test]
fn piggy_bank_ages_per_instance_including_locks_and_preserves_amount_when_copied() {
    let mut g = game(372709);
    let first = give(&mut g, 0, id(136063));
    g.players[0].hand[0].locked = 2;
    g.with_recruit(0, |c| content::hand_start_of_turn(c, 0));
    give(&mut g, 0, id(136063));
    g.with_recruit(0, |c| {
        content::hand_start_of_turn(c, 0);
        c.give_copy_of_hand(0, first);
    });
    let amounts: Vec<_> = g.players[0]
        .hand
        .iter()
        .map(|h| h.item.spell_record().unwrap().data)
        .collect();
    assert_eq!(amounts, vec![4, 2, 4]);
    g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    g.players[0].hand[0].locked = 0;
    let gold = g.players[0].gold;
    g.apply(0, Action::Play { hand: 0, pos: 0 }).unwrap();
    assert_eq!(g.players[0].gold, gold + 6);
}

#[test]
fn timewarp_discover_filters_cost_stage_kind_and_repeats_for_golden() {
    for (source, major) in [(136064, false), (136067, true)] {
        for gold in [false, true] {
            let mut g = game(372710);
            set_board(&mut g, 0, &[form(source, gold)]);
            activate(&mut g, 0, None);
            assert_eq!(g.players[0].pending.len(), if gold { 2 } else { 1 });
            for p in &g.players[0].pending {
                let Pending::Discover { options, .. } = p else {
                    panic!()
                };
                assert!(!options.is_empty());
                for o in options {
                    let d = db().get(o.card());
                    assert_eq!(d.cost, 2);
                    assert_eq!(d.tier, if major { 5 } else { 3 });
                    assert!(major || d.is_minion());
                }
            }
        }
    }
}

#[test]
fn five_timewarp_power_spells_cast_on_purchase_and_preserve_primary_slot() {
    for (source, power) in [
        (136057, "BG28_HERO_400p"),
        (136058, "BG34_HERO_002p"),
        (136060, "BG32_HERO_002p"),
        (136061, "BG34_HERO_000p"),
        (136062, "BG31_HERO_005p"),
    ] {
        let mut g = game(372711);
        let primary = g.players[0].hero_power();
        let spell = card(source);
        let cost = db().get(spell).cost;
        g.players[0].pending.push(Pending::Timewarp {
            options: vec![(Item::spell(spell), cost)],
            chronum: cost,
            major: false,
        });
        g.apply(0, Action::Choose(0)).unwrap();
        assert_eq!(g.players[0].hero_power(), primary);
        assert_eq!(g.players[0].powers[1].card, cid(power));
        assert!(g.players[0].hand.is_empty());
        if source == 136057 {
            g.players[0].gold = 10;
            g.apply(0, Action::HeroPower(1)).unwrap();
            assert!(g.players[0].powers[1].cooldown > 0);
        }
    }
}

#[test]
fn traverser_gets_chromadrakes_and_triggers_printed_battlecry_even_when_hand_is_full() {
    for gold in [false, true] {
        for full in [false, true] {
            let mut g = game(372712);
            set_board(&mut g, 0, &[form(136447, gold), "BG_LOE_077"]);
            if full {
                for _ in 0..g.cfg.hand_size {
                    give(&mut g, 0, "BG28_810");
                }
            }
            let before = g.players[0].stats.battlecries_triggered;
            hook(&mut g, 0, true);
            assert_eq!(
                g.players[0].stats.battlecries_triggered - before,
                if gold { 4 } else { 2 }
            );
            let n = g.players[0]
                .hand
                .iter()
                .filter(|h| content::CHROMADRAKES.contains(&db().get(h.item.card()).id.as_str()))
                .count();
            assert_eq!(
                n,
                if full {
                    0
                } else if gold {
                    2
                } else {
                    1
                }
            );
        }
    }
}

#[test]
fn wisdomball_only_consumes_player_refreshes_and_expires_at_next_turn() {
    let mut g = game(372713);
    g.players[0].gold = 30;
    g.with_recruit(0, |c| {
        c.cast_spell(0, card(136340), 0, 0, 0);
        c.refresh_shop(0);
        assert_eq!(c.turn_data(0, card(136340)), 1);
    });
    g.apply(0, Action::Refresh).unwrap();
    g.with_recruit(0, |c| assert_eq!(c.turn_data(0, card(136340)), 2));
    g.start_turn();
    g.with_recruit(0, |c| assert_eq!(c.turn_data(0, card(136340)), 0));
}

#[test]
fn global_bonus_resync_counts_real_self_gains_once_and_paused_timewarp_does_not_replay() {
    let mut g = game(372714);
    set_board(&mut g, 0, &[id(135906), id(136266)]);
    g.players[0].board[1].races = Races::ALL;
    let old = g.players[0].deity.as_ref().unwrap().atk;
    g.with_recruit(0, |c| {
        c.bump_player_stat(0, |s| {
            s.undead_atk += 2;
        });
        c.bump_player_stat(0, |_| {});
    });
    assert_eq!(g.players[0].board[0].counter, 1);
    assert_eq!(g.players[0].deity.as_ref().unwrap().atk, old + 2);
    g.players[0].pending.push(Pending::Timewarp {
        options: vec![],
        chronum: 1,
        major: false,
    });
    g.with_recruit(0, |c| {
        c.bump_player_stat(0, |s| {
            s.undead_atk += 2;
        })
    });
    g.players[0].pending.clear();
    g.with_recruit(0, |c| c.bump_player_stat(0, |_| {}));
    assert_eq!(g.players[0].board[0].counter, 1);
    assert_eq!(g.players[0].deity.as_ref().unwrap().atk, old + 2);
}

#[test]
fn looter_replaces_new_offers_once_returns_pool_copies_and_preserves_normal_spell_slot() {
    for gold in [false, true] {
        let mut g = game(372715);
        set_board(&mut g, 0, &[form(136304, gold)]);
        g.players[0].tier = 1;
        g.with_recruit(0, |c| c.clear_shop(0));
        g.universe = vec![cid("BG22_401")];
        pool_set(&mut g, cid("BG22_401"), 20);
        g.spell_universe = vec![cid("BG28_810")];
        g.pool.put(cid("BG28_810"), 20);
        g.with_recruit(0, |c| c.fill_shop(0));
        assert_eq!(g.players[0].shop.len(), 4);
        assert_eq!(g.pool.get(cid("BG22_401")), 20);
        let bounties = g.players[0]
            .shop
            .iter()
            .filter(|s| content::is_bounty(s.item.card()))
            .count();
        assert_eq!(bounties, 3);
        for (idx, s) in g.players[0].shop.iter().enumerate() {
            if content::is_bounty(s.item.card()) {
                assert_eq!(
                    g.slot_price(0, idx).unwrap().0,
                    db().get(s.item.card()).cost
                );
            }
        }
        g.players[0].board.clear();
        g.with_recruit(0, |c| c.refresh_shop(0));
        assert_eq!(
            g.players[0]
                .shop
                .iter()
                .filter(|s| s.item.as_minion().is_some())
                .count(),
            3
        );
    }
}

#[test]
fn looter_keeps_existing_frozen_cards_and_uses_strongest_threshold_for_extra_offers() {
    let mut g = game(372716);
    set_board(&mut g, 0, &[id(136304), form(136304, true)]);
    g.players[0].tier = 3;
    g.with_recruit(0, |c| c.clear_shop(0));
    let m = minion(&mut g, 0, id(134521));
    let eid = m.eid;
    let mut kept = ShopSlot::new(eid, Item::Minion(m));
    kept.kept = true;
    kept.frozen = true;
    g.players[0].shop.push(kept);
    let c3 = db()
        .iter()
        .find(|d| d.normal.is_none() && d.is_minion() && d.tier == 3)
        .unwrap()
        .cid;
    let c4 = db()
        .iter()
        .find(|d| d.normal.is_none() && d.is_minion() && d.tier == 4)
        .unwrap()
        .cid;
    g.universe = vec![c3, c4];
    pool_set(&mut g, c3, 10);
    pool_set(&mut g, c4, 10);
    g.with_recruit(0, |c| {
        c.add_shop_minion(0, 3, 3, Races::NONE);
        c.add_shop_minion(0, 4, 4, Races::NONE);
    });
    assert!(g.players[0].shop[0].item.as_minion().is_some());
    assert_eq!(g.players[0].shop[0].sid, eid);
    assert!(content::is_bounty(g.players[0].shop[1].item.card()));
    assert_eq!(g.players[0].shop[2].item.card(), c4);
    assert_eq!(g.pool.get(c3), 10);
    assert_eq!(g.pool.get(c4), 9);
}

#[test]
fn looter_replaces_fodder_before_its_feed_and_special_refresh_uses_same_path() {
    let mut g = game(372717);
    set_board(&mut g, 0, &[id(136304), id(134521)]);
    g.players[0].gold = 30;
    g.universe = vec![cid("BG22_401")];
    pool_set(&mut g, cid("BG22_401"), 30);
    g.players[0].tier = 1;
    let before = stats(&g, 0)[1];
    g.with_recruit(0, |c| c.add_fodder(0, 1, 1));
    g.apply(0, Action::Refresh).unwrap();
    assert_eq!(stats(&g, 0)[1], before);
    assert!(
        g.players[0]
            .shop
            .iter()
            .all(|s| s.item.as_minion().is_none())
    );
    g.with_recruit(0, |c| c.refresh_shop_with(0, Races::DEMON, false));
    assert!(
        g.players[0]
            .shop
            .iter()
            .all(|s| s.item.as_minion().is_none())
    );
}

fn pool_set(g: &mut Game, card: CardId, n: u16) {
    while g.pool.take(card) {}
    g.pool.put(card, n);
}

#[test]
fn gifted_scout_merge_retains_highest_tier_and_does_not_add_tiers_or_age_in_hand() {
    let mut g = game(372718);
    set_board(&mut g, 0, &[id(135968), id(135968), id(135968)]);
    for (m, n) in g.players[0].board.iter_mut().zip([1, 2, 1]) {
        m.counter = n;
    }
    g.cfg.triple_copies = 3;
    g.with_recruit(0, |c| c.check_triples(0));
    assert_eq!(g.players[0].hand.len(), 1);
    let m = g.players[0].hand[0].item.as_minion().unwrap();
    assert!(m.golden);
    assert_eq!(m.counter, 2);
    g.with_recruit(0, |c| content::hand_start_of_turn(c, 0));
    assert_eq!(g.players[0].hand[0].item.as_minion().unwrap().counter, 2);
}

#[test]
fn replaced_fishbait_stays_a_bounty_when_the_beast_attempts_to_attack_it() {
    let mut g = game(372719);
    set_board(&mut g, 0, &[id(136304), "BG36_201"]);
    let sid = g.players[0].shop[0].sid;
    let count = g.players[0].shop.len();
    let before = stats(&g, 0)[1];
    activate(&mut g, 1, Some(sid));
    assert_eq!(g.players[0].shop.len(), count);
    assert!(content::is_bounty(g.players[0].shop[0].item.card()));
    assert_eq!(stats(&g, 0)[1], before);
}

#[test]
fn tess_new_offers_and_varden_new_copy_are_replaced_but_kept_original_is_not() {
    let mut g = game(372720);
    set_board(&mut g, 0, &[id(136304)]);
    set_board(&mut g, 1, &["BG22_401"]);
    g.players[1].seen_board = g.players[1].board.clone();
    g.players[0].last_opponent = Some(1);
    g.set_hero_power(0, 0, cid("TB_BaconShop_HP_077"));
    g.players[0].gold = 10;
    g.apply(0, Action::HeroPower(0)).unwrap();
    assert_eq!(g.players[0].shop.len(), 1);
    assert!(content::is_bounty(g.players[0].shop[0].item.card()));
    g.set_hero_power(0, 0, cid("BG22_HERO_004p"));
    let m = minion(&mut g, 0, "BG22_401");
    let e = m.eid;
    let mut slot = ShopSlot::new(e, Item::Minion(m));
    slot.kept = true;
    g.players[0].shop = vec![slot];
    g.with_recruit(0, |c| c.finish_refresh(0, false));
    assert_eq!(g.players[0].shop.len(), 2);
    assert_eq!(g.players[0].shop[0].sid, e);
    assert!(g.players[0].shop[0].item.as_minion().is_some());
    assert!(content::is_bounty(g.players[0].shop[1].item.card()));
    assert!(g.players[0].shop.iter().all(|s| s.frozen));
}
