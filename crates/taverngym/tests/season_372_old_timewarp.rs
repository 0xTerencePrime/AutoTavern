//! 37.2 old Timewarp reworks. Evidence E33; official pool rotation remains separate.
mod common;
use common::*;
use taverngym::state::{NextMinionBuyBuff, ShopSlot};

fn form(id: &str, gold: bool) -> &'static str {
    db().get(if gold {
        db().golden_of(cid(id))
    } else {
        cid(id)
    })
    .id
    .as_str()
}
fn activate(g: &mut Game, slot: usize, target: Option<u32>) {
    g.apply(0, Action::Activate(slot)).unwrap();
    if let Some(target) = target {
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!("target menu");
        };
        let pick = options.iter().position(|x| *x == target).unwrap();
        g.apply(0, Action::Choose(pick)).unwrap();
    }
}
fn end(g: &mut Game) {
    g.with_recruit(0, |c| c.run_board_hook(0, |s| s.end_of_turn, 1, "test end"));
}
fn stock(g: &mut Game, id: &str, a: i32, h: i32) {
    let mut m = minion(g, 0, id);
    m.set_stats(a, h);
    g.players[0]
        .shop
        .push(ShopSlot::new(m.eid, Item::Minion(m)));
}
fn hand_stats(g: &Game) -> Vec<(i32, i32)> {
    g.players[0]
        .hand
        .iter()
        .filter_map(|h| h.item.as_minion().map(|m| (m.atk, m.max_hp)))
        .collect()
}

#[test]
fn slab_is_explicit_survives_sale_and_save_ignores_spell_buys_and_is_consumed_once() {
    for gold in [false, true] {
        let mut g = game(373000);
        g.players[0].gold = 30;
        set_board(&mut g, 0, &[form("BG34_950", gold)]);
        g.players[0].shop.clear();
        stock(&mut g, "BGS_004", 2, 3);
        g.apply(0, Action::Buy(0)).unwrap();
        assert_eq!(hand_stats(&g), vec![(2, 3)], "must first activate");
        g.players[0].hand.clear();
        activate(&mut g, 0, None);
        assert!(g.apply(0, Action::Activate(0)).is_err(), "once per turn");
        let id = g.alloc_eid();
        g.players[0]
            .shop
            .push(ShopSlot::new(id, Item::spell(cid("BG28_810"))));
        g.apply(0, Action::Buy(0)).unwrap();
        assert_eq!(g.players[0].next_minion_buy.len(), 1);
        g.apply(0, Action::Sell(0)).unwrap();
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        g.check_loaded().unwrap();
        assert_eq!(
            taverngym::debug::public_view(&g, 0)["me"]["next_minion_buy"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        stock(&mut g, "BGS_004", 2, 3);
        stock(&mut g, "BGS_004", 2, 3);
        g.apply(0, Action::Buy(0)).unwrap();
        g.apply(0, Action::Buy(0)).unwrap();
        let k = if gold { 3 } else { 2 };
        assert_eq!(hand_stats(&g), vec![(22 * k, 23 * k), (2, 3)]);
        assert!(g.players[0].next_minion_buy.is_empty());
        assert!(g.players[1].next_minion_buy.is_empty());
    }
}

#[test]
fn slab_multiple_activations_keep_order_and_failed_buys_do_not_consume() {
    for reverse in [false, true] {
        let mut g = game(373001);
        g.players[0].gold = 30;
        set_board(&mut g, 0, &["BG34_950", "BG34_950_G"]);
        for i in if reverse { [1, 0] } else { [0, 1] } {
            activate(&mut g, i, None);
        }
        g.players[0].shop.clear();
        stock(&mut g, "BGS_004", 2, 3);
        for _ in 0..10 {
            give(&mut g, 0, "BG28_810");
        }
        assert!(g.apply(0, Action::Buy(0)).is_err());
        assert_eq!(g.players[0].next_minion_buy.len(), 2);
        assert_eq!(g.players[0].gold, 30);
        g.players[0].hand.clear();
        g.apply(0, Action::Buy(0)).unwrap();
        assert_eq!(
            hand_stats(&g),
            vec![if reverse { (172, 178) } else { (192, 198) }]
        );
    }
}

#[test]
fn slab_expires_at_both_end_turn_paths_and_buffs_before_triples() {
    for silent in [false, true] {
        let mut g = game(373002);
        set_board(&mut g, 0, &["BG34_950"]);
        activate(&mut g, 0, None);
        if silent {
            g.end_turn_silent(0);
        } else {
            g.apply(0, Action::EndTurn).unwrap();
        }
        assert!(g.players[0].next_minion_buy.is_empty());
        g.start_turn();
        assert!(g.can_activate(0, 0));
    }
    let mut g = game(373003);
    g.players[0].gold = 10;
    g.cfg.triple_copies = 3;
    set_board(&mut g, 0, &["BG34_950"]);
    give(&mut g, 0, "BGS_004");
    give(&mut g, 0, "BGS_004");
    let base = (db().get(cid("BGS_004")).atk, db().get(cid("BGS_004")).hp);
    g.players[0].shop.clear();
    stock(&mut g, "BGS_004", base.0, base.1);
    activate(&mut g, 0, None);
    g.apply(0, Action::Buy(0)).unwrap();
    let m = g.players[0].hand[0].item.as_minion().unwrap();
    let gold = db().get(db().golden_of(cid("BGS_004")));
    assert!(m.golden);
    assert_eq!(
        (m.atk, m.max_hp),
        (gold.atk + base.0 + 40, gold.hp + base.1 + 40)
    );
    assert!(g.players[0].next_minion_buy.is_empty());
}

#[test]
fn slab_queue_is_visible_only_to_its_owner() {
    let mut g = game(373004);
    g.players[1].next_minion_buy.push(NextMinionBuyBuff {
        atk: 777,
        hp: 888,
        multiplier: 3,
    });
    let own = taverngym::debug::public_view(&g, 1);
    assert_eq!(own["me"]["next_minion_buy"][0]["atk"], 777);
    let other = taverngym::debug::public_view(&g, 0);
    assert!(
        other["me"]["next_minion_buy"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(!other["opponents"].to_string().contains("next_minion_buy"));
}

#[test]
fn devourer_activates_on_any_other_friendly_type_without_deathrattle_or_start_trigger() {
    for gold in [false, true] {
        let mut g = game(373005);
        set_board(&mut g, 0, &[form("BG34_Giant_583", gold), "BGS_018"]);
        g.players[0].board[1].set_stats(11, 13);
        let food = g.players[0].board[1].eid;
        let me = g.players[0].board[0].eid;
        let before = stats(&g, 0)[0];
        let gold_before = g.players[0].gold;
        g.with_recruit(0, |c| c.run_board_hook(0, |s| s.start_of_turn, 1, "test"));
        assert_eq!(g.players[0].board.len(), 2);
        g.apply(0, Action::Activate(0)).unwrap();
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!()
        };
        assert_eq!(options, &vec![food]);
        assert!(!options.contains(&me));
        g.apply(0, Action::Choose(0)).unwrap();
        let k = if gold { 2 } else { 1 };
        assert_eq!(stats(&g, 0), vec![(before.0 + 11 * k, before.1 + 13 * k)]);
        assert_eq!(g.players[0].gold, gold_before + 3 * k);
        assert_eq!(
            g.players[0].stats.beast_atk, 0,
            "consume does not kill/trigger DR"
        );
    }
}

#[test]
fn tipper_pays_one_gold_and_no_longer_requires_unspent_gold_at_end() {
    for gold in [false, true] {
        let mut g = game(373006);
        set_board(&mut g, 0, &[form("BG34_Giant_604", gold)]);
        g.players[0].gold = 0;
        assert!(g.apply(0, Action::Activate(0)).is_err());
        assert_eq!(g.players[0].max_gold_bonus, 0);
        g.players[0].gold = 1;
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].gold, 0);
        assert_eq!(g.players[0].max_gold_bonus, if gold { 2 } else { 1 });
        g.players[0].gold = 1;
        assert!(g.apply(0, Action::Activate(0)).is_err());
        end(&mut g);
        assert_eq!(g.players[0].max_gold_bonus, if gold { 2 } else { 1 });
    }
}

#[test]
fn bandit_discards_chosen_minions_or_spells_and_plays_real_gems_on_every_minion() {
    for gold in [false, true] {
        for discard_minion in [false, true] {
            let mut g = game(373007);
            set_board(&mut g, 0, &[form("BG34_PreMadeChamp_078", gold), "BGS_004"]);
            let hid = give(
                &mut g,
                0,
                if discard_minion {
                    "BG26_800t"
                } else {
                    "BG28_810"
                },
            );
            let locked = give(&mut g, 0, "BG28_810");
            g.players[0].hand.last_mut().unwrap().locked = 1;
            let before = stats(&g, 0);
            g.apply(0, Action::Activate(0)).unwrap();
            let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
                panic!()
            };
            assert!(!options.contains(&locked));
            let i = options.iter().position(|x| *x == hid).unwrap();
            g.apply(0, Action::Choose(i)).unwrap();
            let n = if gold { 8 } else { 4 };
            for (m, old) in g.players[0].board.iter().zip(before) {
                assert_eq!((m.atk, m.max_hp), (old.0 + n, old.1 + n));
                assert_eq!(m.gems, n as u16);
            }
            assert_eq!(g.players[0].hand.len(), 1);
            assert_eq!(g.players[0].stats.tavern_spells_cast_turn, 0);
        }
    }
}

#[test]
fn bloodbinder_activates_zero_and_its_gems_count_as_tavern_spells() {
    for gold in [false, true] {
        let mut g = game(373008);
        set_board(&mut g, 0, &[form("BG34_PreMadeChamp_076", gold)]);
        g.players[0].gold = 0;
        g.with_recruit(0, |c| c.run_board_hook(0, |s| s.start_of_turn, 1, "test"));
        assert!(g.players[0].hand.is_empty());
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].hand.len(), if gold { 10 } else { 5 });
        assert!(
            g.players[0]
                .hand
                .iter()
                .all(|h| matches!(h.item, Item::Spell { data: 4, .. }))
        );
        cast_on(&mut g, 0, 0);
        assert_eq!(g.players[0].stats.tavern_spells_cast_turn, 1);
        assert!(g.apply(0, Action::Activate(0)).is_err());
    }
}

#[test]
fn nalaa_counts_only_this_turn_tavern_casts_including_before_arrival_and_buffs_at_end() {
    for gold in [false, true] {
        let mut g = game(373009);
        g.with_recruit(0, |c| {
            for _ in 0..2 {
                c.you_cast(0, cid("BG28_810"), 0, 0, 0);
            }
            c.cast_spell(0, cid("BG28_810"), 0, 0, 0);
        });
        set_board(&mut g, 0, &[form("BG34_Giant_205", gold), "BG36_345"]);
        let before = stats(&g, 0);
        give(&mut g, 0, "BG20_GEM");
        cast_on(&mut g, 0, 1);
        assert_eq!(stats(&g, 0)[0], before[0], "no immediate cast trigger");
        end(&mut g);
        let n = if gold { 18 } else { 9 };
        assert_eq!(stats(&g, 0)[0], (before[0].0 + n, before[0].1 + n));
        assert_eq!(
            stats(&g, 0)[1],
            (before[1].0 + 1, before[1].1 + 1),
            "neutral has no type"
        );
        assert!(g.players[0].board[0].is(Races::DRAGON));
        g.start_turn();
        let before = stats(&g, 0)[0];
        end(&mut g);
        let n = if gold { 6 } else { 3 };
        assert_eq!(stats(&g, 0)[0], (before.0 + n, before.1 + n));
    }
}

#[test]
fn sensei_casts_repair_job_on_adjacent_mechs_with_spell_modifiers_and_drakkari() {
    for gold in [false, true] {
        let mut g = game(373010);
        set_board(
            &mut g,
            0,
            &[
                "BG_BOT_911",
                form("BG34_Giant_209", gold),
                "BG_BOT_911",
                "BG_BOT_911",
                "BG26_ICC_901",
            ],
        );
        g.players[0].stats.spell_atk = 1;
        g.players[0].stats.spell_hp = 2;
        let before = stats(&g, 0);
        g.apply(0, Action::EndTurn).unwrap();
        let k = if gold { 4 } else { 2 };
        for i in [0, 2] {
            assert_eq!(stats(&g, 0)[i], (before[i].0 + 5 * k, before[i].1 + 10 * k));
        }
        assert_eq!(stats(&g, 0)[1], before[1]);
        assert_eq!(stats(&g, 0)[3], before[3]);
        assert_eq!(g.players[0].stats.tavern_spells_cast_turn, 2 * k);
    }
}

#[test]
fn prismscale_casts_instead_of_generating_and_honors_tavern_spell_stats() {
    for gold in [false, true] {
        let mut g = game(373011);
        set_board(&mut g, 0, &[form("BG34_PreMadeChamp_022", gold), "BGS_004"]);
        g.players[0].stats.spell_atk = 1;
        g.players[0].stats.spell_hp = 2;
        let before = stats(&g, 0);
        end(&mut g);
        let k = if gold { 2 } else { 1 };
        for (m, old) in g.players[0].board.iter().zip(before) {
            assert_eq!((m.atk, m.max_hp), (old.0 + 12 * k, old.1 + 16 * k));
        }
        assert_eq!(g.players[0].stats.tavern_spells_cast_turn, 2 * k);
        assert!(g.players[0].hand.is_empty());
        assert!(
            taverngym::script::script(cid("BG34_PreMadeChamp_022"))
                .unwrap()
                .avenge
                .is_none()
        );
    }
}

#[test]
fn timewarp_goldrinn_casts_blessing_with_modifiers_and_permanent_all_zone_growth() {
    for gold in [false, true] {
        let mut g = game(373012);
        set_board(
            &mut g,
            0,
            &[form("BG34_Giant_362", gold), "BG26_800t", "BGS_004"],
        );
        give(&mut g, 0, "BG26_800t");
        g.players[0].stats.spell_atk = 1;
        g.players[0].stats.spell_hp = 2;
        let mut c = combat_ctx(&mut g);
        let eid = c.boards[0][0].eid;
        c.destroy(eid);
        c.resolve_deaths();
        let k = if gold { 2 } else { 1 };
        assert_eq!(
            (
                c.g.players[0].stats.beast_atk,
                c.g.players[0].stats.beast_hp
            ),
            (4 * k, 6 * k)
        );
        assert_eq!(c.g.players[0].stats.tavern_spells_cast_turn, 2 * k);
        assert_eq!(c.g.players[0].hand[0].item.as_minion().unwrap().atk, 4 * k);
        let m = c.new_minion(0, cid("BG26_800t"));
        assert_eq!((m.atk, m.hp), (4 * k, 1 + 6 * k));
    }
}

#[test]
fn impfiltrator_uses_seven_gold_threshold_and_image_verified_equal_stat_bonuses() {
    for gold in [false, true] {
        let mut g = game(373013);
        g.players[0].gold = 50;
        set_board(&mut g, 0, &[form("BG34_PreMadeChamp_013", gold)]);
        g.with_recruit(0, |c| c.spend_gold(0, 6));
        assert_eq!(g.players[0].stats.tavern_atk, 0);
        g.with_recruit(0, |c| c.spend_gold(0, 1));
        let n = if gold { 6 } else { 3 };
        assert_eq!(
            (g.players[0].stats.tavern_atk, g.players[0].stats.tavern_hp),
            (n, n)
        );
        g.with_recruit(0, |c| c.spend_gold(0, 14));
        assert_eq!(
            (g.players[0].stats.tavern_atk, g.players[0].stats.tavern_hp),
            (3 * n, 3 * n)
        );
        assert_eq!(g.players[0].board[0].counter, 0);
    }
}

#[test]
fn hyena_and_saurolisk_use_distinct_death_and_triggered_deathrattle_permanent_bonuses() {
    for gold in [false, true] {
        let mut g = game(373014);
        set_board(
            &mut g,
            0,
            &[
                form("BG34_Giant_581", gold),
                form("BG34_Giant_202", gold),
                "BG26_800",
            ],
        );
        let before = stats(&g, 0);
        let mut c = combat_ctx(&mut g);
        let eid = c.boards[0][2].eid;
        c.destroy(eid);
        c.resolve_deaths();
        let k = if gold { 2 } else { 1 };
        assert_eq!(
            (c.g.players[0].board[0].atk, c.g.players[0].board[0].max_hp),
            (before[0].0 + 2 * k, before[0].1 + 3 * k)
        );
        assert_eq!(
            (c.g.players[0].board[1].atk, c.g.players[0].board[1].max_hp),
            (before[1].0 + 4 * k, before[1].1 + 3 * k)
        );
    }
}

#[test]
fn rewinder_rewinds_damage_and_gives_two_or_four_health_to_all_demons() {
    for gold in [false, true] {
        let mut g = game(373015);
        set_board(
            &mut g,
            0,
            &[form("BG34_Giant_300", gold), "BG_BRM_006t", "BG36_345"],
        );
        let before = stats(&g, 0);
        let life = (g.players[0].health, g.players[0].armor);
        g.with_recruit(0, |c| c.hero_damage(0, 2));
        let n = if gold { 4 } else { 2 };
        assert_eq!((g.players[0].health, g.players[0].armor), life);
        for i in [0, 1] {
            assert_eq!(stats(&g, 0)[i], (before[i].0, before[i].1 + n));
        }
        assert_eq!(stats(&g, 0)[2], before[2]);
    }
}

#[test]
fn lubber_bonus_is_a_live_aura_and_extra_spell_offers_scale_in_both_forms() {
    for gold in [false, true] {
        let mut g = game(373016);
        set_board(&mut g, 0, &[form("BG34_Giant_066", gold), "BGS_004"]);
        g.players[0].gold = 20;
        g.players[0].tier = 3;
        g.spell_universe = vec![cid("BG36_624")];
        g.apply(0, Action::Refresh).unwrap();
        let k = if gold { 2 } else { 1 };
        assert_eq!(
            g.players[0]
                .shop
                .iter()
                .filter(|s| s.item.as_minion().is_none())
                .count(),
            (1 + k) as usize
        );
        let eid = g.players[0].board[1].eid;
        let before = stats(&g, 0)[1];
        g.with_recruit(0, |c| c.you_cast(0, cid("BG36_624"), 0, eid, 0));
        assert_eq!(
            stats(&g, 0)[1],
            (before.0 + 4 + 2 * k, before.1 + 8 + 2 * k)
        );
        g.apply(0, Action::Sell(0)).unwrap();
        let before = stats(&g, 0)[0];
        g.with_recruit(0, |c| c.you_cast(0, cid("BG36_624"), 0, eid, 0));
        assert_eq!(stats(&g, 0)[0], (before.0 + 4, before.1 + 8));
    }
}

#[test]
fn nomi_is_elemental_and_gives_five_or_ten_without_triggering_on_itself() {
    for gold in [false, true] {
        let mut g = game(373017);
        give(&mut g, 0, form("BG34_Giant_032", gold));
        play_last(&mut g, 0);
        assert!(g.players[0].board[0].is(Races::ELEMENTAL));
        assert_eq!(g.players[0].stats.tavern_atk, 0);
        give(&mut g, 0, "BG36_181");
        play_last(&mut g, 0);
        let n = if gold { 10 } else { 5 };
        assert_eq!(
            (g.players[0].stats.tavern_atk, g.players[0].stats.tavern_hp),
            (n, n)
        );
        give(&mut g, 0, "BGS_004");
        play_last(&mut g, 0);
        assert_eq!(g.players[0].stats.tavern_atk, n);
    }
}

#[test]
fn painter_improves_on_tier_one_to_three_cards_and_buffs_all_minions() {
    for gold in [false, true] {
        let mut g = game(373018);
        set_board(
            &mut g,
            0,
            &[form("BG34_Giant_319", gold), "BGS_004", "BGS_004"],
        );
        give(&mut g, 0, "BG28_810");
        play_last(&mut g, 0);
        give(&mut g, 0, "BG_BOT_911");
        play_last(&mut g, 0);
        give(&mut g, 0, "BG20_GEM");
        cast_on(&mut g, 0, 1);
        let k = if gold { 2 } else { 1 };
        assert_eq!(g.players[0].board[0].counter, 2 * k);
        let before = stats(&g, 0);
        end(&mut g);
        for (m, old) in g.players[0].board.iter().zip(before) {
            assert_eq!((m.atk, m.max_hp), (old.0 + 3 * k, old.1 + 3 * k));
        }
    }
}

#[test]
fn geomancer_golden_avenge_gets_two_gems_and_improves_both_stats() {
    for gold in [false, true] {
        let mut g = game(373019);
        set_board(
            &mut g,
            0,
            &[
                form("BG34_Giant_305", gold),
                "BGS_004",
                "BGS_004",
                "BGS_004",
                "BGS_004",
                "BGS_004",
            ],
        );
        let mut c = combat_ctx(&mut g);
        let eids: Vec<_> = c.boards[0].iter().skip(1).map(|m| m.eid).collect();
        for e in eids {
            c.destroy(e);
            c.resolve_deaths();
        }
        let k = if gold { 2 } else { 1 };
        assert_eq!(c.g.players[0].hand.len(), k as usize);
        assert_eq!(
            (c.g.players[0].stats.gem_atk, c.g.players[0].stats.gem_hp),
            (k, k)
        );
    }
}

#[test]
fn whelp_smuggler_is_a_dragon_and_its_existing_stat_gain_watcher_is_reused() {
    for gold in [false, true] {
        let mut g = game(373020);
        set_board(&mut g, 0, &[form("BG34_Giant_064", gold), "BGS_004"]);
        assert!(g.players[0].board[0].is(Races::DRAGON));
        let before = stats(&g, 0)[1];
        let e = g.players[0].board[1].eid;
        g.with_recruit(0, |c| c.buff(e, 1, 0));
        assert_eq!(
            stats(&g, 0)[1],
            (before.0 + 1, before.1 + if gold { 6 } else { 3 })
        );
    }
}

#[test]
fn collector_needs_another_golden_minion_even_when_itself_golden() {
    for gold in [false, true] {
        let mut g = game(373021);
        set_board(&mut g, 0, &[form("BG34_Giant_680", gold)]);
        set_board(&mut g, 1, &["BGS_004"]);
        g.players[1].board[0].set_stats(0, 10000);
        let mut c = combat_ctx(&mut g);
        let e = c.boards[0][0].eid;
        taverngym::combat::attack_now(&mut c, 0, e);
        assert!(!c.boards[0][0].has(Kw::DIVINE_SHIELD));
        let m = c.new_minion(0, db().golden_of(cid("BGS_004")));
        c.boards[0].push(m);
        taverngym::combat::attack_now(&mut c, 0, e);
        assert!(c.boards[0][0].has(Kw::DIVINE_SHIELD));
        assert!(c.boards[0][0].has(Kw::CLEAVE));
    }
}

#[test]
fn busker_new_body_keeps_battlecry_and_deathrattle_next_turn_gold() {
    for gold in [false, true] {
        let mut g = game(373022);
        give(&mut g, 0, form("BG34_Giant_001", gold));
        play_last(&mut g, 0);
        let k = if gold { 2 } else { 1 };
        assert_eq!(stats(&g, 0), vec![(6 * k, 4 * k)]);
        assert_eq!(g.players[0].gold_next_turn, k);
        let e = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            c.destroy(e);
            c.resolve_deaths();
        });
        assert_eq!(g.players[0].gold_next_turn, 2 * k);
    }
}

#[test]
fn ignition_specialist_is_tier_five_and_gets_two_or_four_tavern_spells() {
    for gold in [false, true] {
        let mut g = game(373023);
        set_board(&mut g, 0, &[form("BG28_595", gold)]);
        g.players[0].tier = 5;
        g.spell_universe = vec![cid("BG36_624")];
        end(&mut g);
        assert_eq!(g.players[0].hand.len(), if gold { 4 } else { 2 });
        assert!(
            g.players[0]
                .hand
                .iter()
                .all(|h| h.item.card() == cid("BG36_624"))
        );
        assert_eq!(db().get(g.players[0].board[0].card).tier, 5);
    }
}

#[test]
fn returned_costs_tiers_and_races_match_paired_official_records() {
    for id in ["BG34_Giant_618", "BG34_Giant_608", "BG34_Giant_362"] {
        for card in [cid(id), db().golden_of(cid(id))] {
            assert_eq!(db().get(card).cost, 1, "{id}");
        }
    }
    for card in [cid("BG34_Giant_209"), db().golden_of(cid("BG34_Giant_209"))] {
        assert_eq!(db().get(card).cost, 2);
    }
    for card in [cid("BG_BOT_911"), db().golden_of(cid("BG_BOT_911"))] {
        assert_eq!(db().get(card).tier, 2);
    }
    for id in ["BG34_HeroPowerSpell_006", "BG34_HeroPowerSpell_015"] {
        assert_eq!(db().get(cid(id)).cost, 1);
    }
    assert_eq!(
        (
            db().get(cid("BG33_809")).tier,
            db().get(cid("BG33_809")).atk,
            db().get(cid("BG33_809")).hp
        ),
        (4, 4, 1)
    );
}

#[test]
fn sparkbot_known_deathrattle_gets_sanctify_in_both_forms_without_inventing_golden_body() {
    for gold in [false, true] {
        let mut g = game(373024);
        set_board(&mut g, 0, &[form("BG33_809", gold)]);
        let mut c = combat_ctx(&mut g);
        let e = c.boards[0][0].eid;
        c.destroy(e);
        c.resolve_deaths();
        assert_eq!(c.g.players[0].hand.len(), if gold { 2 } else { 1 });
        assert!(
            c.g.players[0]
                .hand
                .iter()
                .all(|h| h.item.card() == cid("BG33_817"))
        );
    }
}

#[test]
fn changed_second_power_spells_really_cost_one_chronum_and_cast_when_bought() {
    for id in ["BG34_HeroPowerSpell_006", "BG34_HeroPowerSpell_015"] {
        let mut g = game(373025);
        let original = g.players[0].powers[0].card;
        let gold = g.players[0].gold;
        g.players[0].pending.push(Pending::Timewarp {
            options: vec![
                (Item::spell(cid(id)), db().get(cid(id)).cost),
                (Item::spell(cid("BG34_Treasure_300")), 1),
            ],
            chronum: 2,
            major: false,
        });
        g.apply(0, Action::Choose(0)).unwrap();
        let Some(Pending::Timewarp { chronum, .. }) = g.players[0].pending.last() else {
            panic!("one Chronum remains");
        };
        assert_eq!(*chronum, 1);
        assert_eq!(g.players[0].powers.len(), 2);
        assert_eq!(g.players[0].powers[0].card, original);
        assert_ne!(g.players[0].powers[1].card, original);
        assert_eq!(g.players[0].gold, gold);
        assert!(g.players[0].hand.is_empty());
    }
}
