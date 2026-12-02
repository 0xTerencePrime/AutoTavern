//! Reused primitives exercised through their card-specific targets, counts and timing.
mod common;
use common::*;
use taverngym::{combat, script::Me, state::ShopSlot};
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
fn activate(g: &mut Game, board: usize, target: Option<u32>) {
    g.apply(0, Action::Activate(board)).unwrap();
    if let Some(t) = target {
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!("target")
        };
        let i = options.iter().position(|x| *x == t).expect("legal target");
        g.apply(0, Action::Choose(i)).unwrap();
    }
}
fn rally(c: &mut Ctx, eid: u32) {
    let m = c.minion(eid).unwrap();
    let me = Me {
        deathrattle_counter: None,
        spell_mods: Default::default(),
        side: 0,
        eid,
        card: m.card,
        golden: m.golden,
        opt: 0,
        pos: 0,
        data: 0,
        granted_stats: None,
    };
    taverngym::script::script(me.card).unwrap().rally.unwrap()(c, me, 0);
}
fn magnet(g: &mut Game, dbf: u32, board: usize) {
    let hid = give(g, 0, id(dbf));
    let hand = g.players[0].hand.iter().position(|h| h.hid == hid).unwrap();
    g.apply(0, Action::Magnetize { hand, board }).unwrap();
}

#[test]
fn generation_counts_each_combined_hook_and_golden_reward() {
    for (source, output, hooks, n) in [
        (135896, 135226, vec!["bc", "dr"], 1),
        (136232, 136104, vec!["dr"], 1),
        (136405, 136015, vec!["bc", "dr", "rally"], 1),
        (136230, 105752, vec!["activate"], 3),
    ] {
        for gold in [false, true] {
            for hook in &hooks {
                let mut g = game(372201);
                set_board(&mut g, 0, &[form(source, gold)]);
                let eid = g.players[0].board[0].eid;
                if *hook == "activate" {
                    activate(&mut g, 0, None)
                } else {
                    g.with_recruit(0, |c| match *hook {
                        "bc" => c.trigger_battlecry(0, eid, 0, 0),
                        "dr" => {
                            c.destroy(eid);
                            c.resolve_deaths();
                        }
                        "rally" => rally(c, eid),
                        _ => unreachable!(),
                    });
                }
                assert_eq!(
                    g.players[0].hand.len(),
                    n * if gold { 2 } else { 1 },
                    "{source} {hook}"
                );
                assert!(
                    g.players[0]
                        .hand
                        .iter()
                        .all(|h| db().get(h.item.card()).dbf == output)
                );
            }
        }
    }
}

#[test]
fn muscle_mission_magnetizes_printed_resilient_and_multiplies_only_once() {
    for gold in [false, true] {
        let mut g = game(372202);
        set_board(&mut g, 0, &[form(135007, gold)]);
        for _ in 0..2 {
            magnet(&mut g, 136292, 0);
        }
        let (a, h) = (g.players[0].board[0].atk, g.players[0].board[0].max_hp);
        magnet(&mut g, 136292, 0);
        let m = &g.players[0].board[0];
        let mult = if gold { 3 } else { 2 };
        assert_eq!((m.atk, m.max_hp), ((a + 1) * mult, (h + 20) * mult));
        assert!(m.mission.unwrap().completed);
        assert!(m.has(Kw::RESILIENT));
        let before = m.atk;
        magnet(&mut g, 136292, 0);
        assert_eq!(g.players[0].board[0].atk, before + 1);
    }
}

#[test]
fn mecherel_refreshes_shield_only_from_another_friendly_minion() {
    for gold in [false, true] {
        let mut g = game(372203);
        set_board(&mut g, 0, &[form(135750, gold), "BG_BOT_911"]);
        set_board(&mut g, 1, &["BG_BOT_911"]);
        let mut c = combat_ctx(&mut g);
        let own = c.boards[0][0].eid;
        let other = c.boards[0][1].eid;
        let enemy = c.boards[1][0].eid;
        c.damage(0, own, 100);
        assert!(!c.minion(own).unwrap().has(Kw::DIVINE_SHIELD));
        c.damage(0, enemy, 100);
        assert!(!c.minion(own).unwrap().has(Kw::DIVINE_SHIELD));
        c.damage(0, other, 100);
        assert!(c.minion(own).unwrap().has(Kw::DIVINE_SHIELD));
    }
}

#[test]
fn nether_and_clan_scale_current_stats_and_pay_exact_activation_costs() {
    for gold in [false, true] {
        let mult = if gold { 3 } else { 2 };
        let mut g = game(372204);
        set_board(&mut g, 0, &[form(135898, gold)]);
        g.players[0].gold = 10;
        let mut m = minion(&mut g, 0, id(134521));
        m.set_stats(7, 13);
        g.players[0].shop = vec![ShopSlot::new(m.eid, Item::Minion(m))];
        activate(&mut g, 0, None);
        let m = g.players[0].shop[0].item.as_minion().unwrap();
        assert_eq!((m.atk, m.hp), (7 * mult, 13 * mult));
        assert_eq!(g.players[0].gold, 9);
        set_board(&mut g, 0, &[form(135908, gold), id(134521), id(136108)]);
        g.players[0].board[0].set_stats(20, 20);
        g.players[0].board[1].set_stats(2, 7);
        g.players[0].board[2].set_stats(3, 9);
        activate(&mut g, 0, None);
        assert_eq!(
            stats(&g, 0),
            vec![(20, 20), (2 * mult, 7 * mult), (3 * mult, 9 * mult)]
        );
        assert_eq!(g.players[0].gold, 7);
    }
}

#[test]
fn outpourer_and_prophet_trigger_once_per_play_and_do_not_trigger_on_themselves() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372205);
        set_board(&mut g, 0, &[form(135960, gold)]);
        give(&mut g, 0, id(134537));
        let before = db().get(card(134537)).atk;
        play_last(&mut g, 0);
        assert_eq!(g.players[0].stats.spells_cast, k);
        assert!((before + 3 * k..=before + 6 * k).contains(&g.players[0].board[1].atk));
        let played = g.players[0].board[1].eid;
        assert!(g.players[0].board[1].temp_kw.count_bonus() > 0);
        assert_ne!(played, g.players[0].board[0].eid);
        set_board(&mut g, 0, &[form(135964, gold)]);
        g.players[0].hand.clear();
        let base = g.players[0].board[0].atk;
        give(&mut g, 0, id(134587));
        play_last(&mut g, 0);
        assert_eq!(g.players[0].hand.len(), k as usize);
        assert_eq!(g.players[0].board[0].atk, base + k);
        g.players[0].hand.clear();
        set_board(&mut g, 0, &[]);
        give(&mut g, 0, id(135964));
        play_last(&mut g, 0);
        assert!(g.players[0].hand.is_empty());
    }
}

#[test]
fn cutlassier_counts_successful_hand_additions_and_completes_once_after_save() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372206);
        set_board(&mut g, 0, &[form(135989, gold)]);
        for _ in 0..10 {
            give(&mut g, 0, "BG28_897");
        }
        g.with_recruit(0, |c| {
            assert!(c.give_card(0, cid("BG28_897")).is_none());
        });
        assert_eq!(g.players[0].board[0].mission.unwrap().progress, 10);
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        for _ in 0..8 {
            g.players[0].hand.clear();
            give(&mut g, 0, "BG28_897");
        }
        assert_eq!(
            (g.players[0].stats.spell_atk, g.players[0].stats.spell_hp),
            (5 * k, 5 * k)
        );
        assert!(g.players[0].board[0].mission.unwrap().completed);
    }
}

#[test]
fn mirror_excludes_inactive_timewarps_and_strips_enchantments_and_gold() {
    for gold in [false, true] {
        let mut g = game(372207);
        set_board(
            &mut g,
            0,
            &[form(136018, gold), form(135007, true), form(134521, true)],
        );
        g.players[0].board[2].add_stats(50, 70);
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].hand.len(), if gold { 2 } else { 1 });
        for h in &g.players[0].hand {
            let m = h.item.as_minion().unwrap();
            let d = db().get(card(134521));
            assert_eq!(m.card, d.cid);
            assert_eq!((m.atk, m.hp), (d.atk, d.hp));
        }
        set_board(&mut g, 0, &[id(136018), id(135007)]);
        g.players[0].hand.clear();
        activate(&mut g, 0, None);
        assert!(g.players[0].hand.is_empty());
    }
}

#[test]
fn contortionist_and_sabercat_preserve_spell_growth_from_combat() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372208);
        set_board(
            &mut g,
            0,
            &[form(135912, gold), form(136024, gold), id(134521)],
        );
        {
            let mut c = combat_ctx(&mut g);
            let r = c.boards[0][0].eid;
            rally(&mut c, r);
            let dead = c.boards[0][2].eid;
            c.minion_mut(dead).unwrap().gained_dr.push(card(135260));
            c.destroy(dead);
            c.resolve_deaths();
        }
        assert_eq!(
            (g.players[0].stats.spell_atk, g.players[0].stats.spell_hp),
            (2 * k, k)
        );
    }
}

#[test]
fn endurer_has_golden_turn_limit_and_expires_only_its_temporary_resilient() {
    for gold in [false, true] {
        let n = if gold { 6 } else { 3 };
        let mut g = game(372209);
        set_board(
            &mut g,
            0,
            &[
                form(136133, gold),
                id(136108),
                id(136108),
                id(136108),
                id(136108),
                id(136108),
                id(136108),
            ],
        );
        for target in 1..=6 {
            give(&mut g, 0, "BG20_GEM");
            cast_on(&mut g, 0, target);
        }
        give(&mut g, 0, "BG20_GEM");
        cast_on(&mut g, 0, 0);
        assert_eq!(
            g.players[0]
                .board
                .iter()
                .filter(|m| m.has(Kw::RESILIENT))
                .count(),
            n
        );
        g.start_turn();
        assert!(g.players[0].board.iter().all(|m| !m.has(Kw::RESILIENT)));
        assert_eq!(g.players[0].board[0].counter, 0);
    }
}

#[test]
fn gem_smuggler_battlecry_and_activate_target_all_other_minions() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372210);
        set_board(&mut g, 0, &[form(136135, gold), id(134521), id(136108)]);
        let before = stats(&g, 0);
        let eid = g.players[0].board[0].eid;
        g.with_recruit(0, |c| c.trigger_battlecry(0, eid, 0, 0));
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].board[0].atk, before[0].0);
        for (i, x) in before.iter().enumerate().take(3).skip(1) {
            assert_eq!(g.players[0].board[i].atk, x.0 + 4 * k);
        }
    }
}

#[test]
fn ball_mosher_and_reverber_use_legal_other_targets_and_current_stats() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372211);
        g.players[0].gold = 20;
        set_board(&mut g, 0, &[form(136141, gold), id(134521)]);
        g.players[0].board[0].set_stats(13, 17);
        let target = g.players[0].board[1].eid;
        let before = stats(&g, 0)[1];
        activate(&mut g, 0, Some(target));
        assert_eq!(stats(&g, 0)[1], (before.0 + 13 * k, before.1 + 17 * k));
        assert_eq!(g.players[0].gold, 17);
        set_board(&mut g, 0, &[form(136433, gold), id(134521)]);
        let target = g.players[0].board[1].eid;
        let before = stats(&g, 0)[1];
        activate(&mut g, 0, Some(target));
        assert_eq!(stats(&g, 0)[1], (before.0, before.1 + 15 * k));
        assert!(g.players[0].board[1].has(Kw::RESILIENT));
        assert_eq!(g.players[0].gold, 16);
        set_board(&mut g, 0, &[form(136445, gold), id(136108)]);
        let target = g.players[0].board[1].eid;
        let before = stats(&g, 0);
        activate(&mut g, 0, Some(target));
        g.with_recruit(0, |c| c.run_board_hook(0, |s| s.end_of_turn, 1, "test"));
        for (i, x) in before.iter().enumerate().take(2) {
            assert_eq!(g.players[0].board[i].atk, x.0 + 3 * k);
        }
    }
}

#[test]
fn tour_group_uses_original_magnetic_card_tier_and_handles_spells_once() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372212);
        set_board(&mut g, 0, &[form(136143, gold), id(136108)]);
        g.players[0].board[0].races = Races::ALL;
        let before = g.players[0].board[0].atk;
        let hid = give(&mut g, 0, "BG_BOT_911");
        let hand = g.players[0].hand.iter().position(|h| h.hid == hid).unwrap();
        g.apply(0, Action::Magnetize { hand, board: 0 }).unwrap();
        assert_eq!(
            g.players[0].board[0].atk,
            before + db().get(cid("BG_BOT_911")).atk + 2 * k
        );
        let b = stats(&g, 0);
        give(&mut g, 0, "BG28_897");
        cast_on(&mut g, 0, 1);
        assert_eq!(g.players[0].board[0].atk, b[0].0 + 2 * k);
        assert_eq!(g.players[0].board[1].atk, b[1].0 + 2 + 2 * k);
    }
}

#[test]
fn cage_gnawer_casts_for_other_beast_attack_and_updates_persistent_bonus() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372213);
        set_board(&mut g, 0, &[form(136238, gold), id(136108)]);
        set_board(&mut g, 1, &[id(134521)]);
        {
            let mut c = combat_ctx(&mut g);
            for m in c.boards.iter_mut().flatten() {
                m.set_stats(1, 100);
            }
            let enemy = c.boards[1][0].eid;
            let other = c.boards[0][1].eid;
            let own = c.boards[0][0].eid;
            combat::do_attack(&mut c, 0, own, enemy);
            assert_eq!(c.player_ref(0).unwrap().stats.beast_atk, 0);
            combat::do_attack(&mut c, 0, other, enemy);
            assert_eq!(c.player_ref(0).unwrap().stats.beast_atk, k);
        }
        assert_eq!(g.players[0].stats.beast_atk, k);
    }
}

#[test]
fn necromancer_reborn_is_permanent_and_discards_exactly_one_card() {
    for gold in [false, true] {
        let mut g = game(372214);
        set_board(&mut g, 0, &[id(134609), form(136264, gold), id(134611)]);
        let hid = give(&mut g, 0, "BG28_897");
        activate(&mut g, 1, Some(hid));
        assert!(g.players[0].hand.is_empty());
        assert!(g.players[0].board[0].has(Kw::REBORN));
        assert!(!g.players[0].board[0].temp_kw.has(Kw::REBORN));
        g.start_turn();
        assert!(g.players[0].board[0].has(Kw::REBORN));
        assert!(!g.players[0].board[2].has(Kw::REBORN));
    }
}

#[test]
fn converter_and_spawn_use_discard_totals_and_maximum_stats_for_the_deity() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372215);
        set_board(&mut g, 0, &[form(136284, gold), form(136290, gold)]);
        g.players[0].stats.cards_discarded = 3;
        let before = g.players[0].deity.clone().unwrap();
        {
            let mut c = combat_ctx(&mut g);
            let convert = c.boards[0][0].eid;
            let spawn = c.boards[0][1].eid;
            c.minion_mut(spawn).unwrap().set_stats(21, 31);
            c.buff(spawn, -5, -5);
            c.destroy(convert);
            c.resolve_deaths();
            c.destroy(spawn);
            c.resolve_deaths();
        }
        let after = g.players[0].deity.as_ref().unwrap();
        assert_eq!(
            (after.atk, after.hp),
            (before.atk + (16 + 21) * k, before.hp + (16 + 31) * k)
        );
    }
}

#[test]
fn clunker_and_deliverer_queue_distinct_discover_steps_with_correct_forms() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        for source in [136294, 136302] {
            let mut g = game(372216);
            set_board(&mut g, 0, &[form(source, gold)]);
            g.players[0].gold = 10;
            g.players[0].tier = 6;
            let candidate = if source == 136294 {
                cid("BG_BOT_911")
            } else {
                card(134549)
            };
            g.universe = vec![candidate];
            g.pool.put(candidate, 99);
            activate(&mut g, 0, None);
            let mut chosen = 0;
            while let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() {
                assert!(options.iter().all(|o| o.as_minion().is_some_and(|m| {
                    if source == 136294 {
                        m.has(Kw::MAGNETIC)
                    } else {
                        m.golden && m.tier == 4
                    }
                })));
                g.apply(0, Action::Choose(0)).unwrap();
                chosen += 1;
            }
            assert_eq!(chosen, if source == 136294 { 3 * k } else { k });
            assert_eq!(g.players[0].gold, 8);
        }
    }
}

#[test]
fn sanctifier_repeats_by_shield_count_and_engineer_obeys_eot_multiplier() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372217);
        set_board(&mut g, 0, &[form(136296, gold), "BG_BOT_911", "BG_BOT_911"]);
        let b = stats(&g, 0);
        g.with_recruit(0, |c| c.run_board_hook(0, |s| s.end_of_turn, 1, "test"));
        for (i, x) in b.iter().enumerate().take(3).skip(1) {
            assert_eq!(g.players[0].board[i].atk, x.0 + 12 * k);
        }
        set_board(&mut g, 0, &[form(136407, gold), id(134535), "BG26_ICC_901"]);
        g.players[0].gold = 10;
        g.players[0].hand.clear();
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].hand.len(), 2 * k as usize);
        assert_eq!(g.players[0].gold, 7);
    }
}

#[test]
fn bubblebot_adds_extra_hits_only_to_existing_adjacent_shields() {
    for gold in [false, true] {
        let hits = if gold { 4 } else { 3 };
        let mut g = game(372218);
        set_board(&mut g, 0, &["BG_BOT_911", form(136298, gold), id(136108)]);
        {
            let mut c = combat_ctx(&mut g);
            c.run_board_hook(0, |s| s.start_of_combat, 1, "test");
            let left = c.boards[0][0].eid;
            let right = c.boards[0][2].eid;
            assert_eq!(c.minion(left).unwrap().shield_hits, hits);
            assert_eq!(c.minion(right).unwrap().shield_hits, 1);
            for _ in 1..hits {
                c.damage(0, left, 1);
                assert!(c.minion(left).unwrap().has(Kw::DIVINE_SHIELD));
            }
            c.damage(0, left, 1);
            assert!(!c.minion(left).unwrap().has(Kw::DIVINE_SHIELD));
        }
        assert_eq!(g.players[0].board[0].shield_max, 1);
    }
}

#[test]
fn eye_uses_deity_stats_at_start_of_combat_without_persisting_buff() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372219);
        set_board(&mut g, 0, &[form(136308, gold)]);
        let deity = g.players[0].deity.as_mut().unwrap();
        deity.atk = 37;
        deity.hp = 43;
        let before = stats(&g, 0)[0];
        {
            let mut c = combat_ctx(&mut g);
            c.run_board_hook(0, |s| s.start_of_combat, 1, "test");
            assert_eq!(
                (c.boards[0][0].atk, c.boards[0][0].hp),
                (before.0 + 37 * k, before.1 + 43 * k)
            );
        }
        assert_eq!(stats(&g, 0)[0], before);
    }
}

#[test]
fn hardlight_counts_every_prevented_hit_and_waits_until_damage_exchange_finishes() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372220);
        set_board(&mut g, 0, &[form(135019, gold), "BG_BOT_911"]);
        set_board(&mut g, 1, &[id(136108)]);
        let mut c = combat_ctx(&mut g);
        let hard = c.boards[0][0].eid;
        let shield = c.boards[0][1].eid;
        let enemy = c.boards[1][0].eid;
        c.minion_mut(hard).unwrap().set_stats(4, 100);
        c.minion_mut(shield).unwrap().shield_hits = 3;
        c.minion_mut(enemy).unwrap().set_stats(7, 100);
        c.damage(enemy, shield, 9);
        c.damage(enemy, shield, 0);
        assert_eq!(c.minion(hard).unwrap().atk, 4 + 9 * k);
        assert!(c.minion(shield).unwrap().has(Kw::DIVINE_SHIELD));
        let retaliation = c.minion(hard).unwrap().atk;
        combat::do_attack(&mut c, 1, enemy, hard);
        assert_eq!(c.minion(enemy).unwrap().hp, 100 - retaliation);
        assert_eq!(c.minion(hard).unwrap().atk, retaliation + 7 * k);
        c.give_kw(enemy, Kw::DIVINE_SHIELD);
        c.damage(0, enemy, 50);
        assert_eq!(c.minion(hard).unwrap().atk, retaliation + 7 * k);
    }
}

#[test]
fn rylak_reads_neighbors_when_triggered_alive_and_at_its_death_position() {
    for gold in [false, true] {
        for dead in [false, true] {
            let k = if gold { 2 } else { 1 };
            let mut g = game(372221);
            set_board(&mut g, 0, &[id(136123), form(136228, gold), id(136108)]);
            let eid = g.players[0].board[1].eid;
            g.with_recruit(0, |c| {
                if dead {
                    c.destroy(eid);
                    c.resolve_deaths();
                } else {
                    c.trigger_deathrattles(0, eid);
                }
            });
            assert_eq!(
                g.players[0]
                    .hand
                    .iter()
                    .filter(|h| h.item.card() == cid("BG28_897"))
                    .count(),
                2 * k
            );
            assert_eq!(
                g.players[0]
                    .hand
                    .iter()
                    .filter(|h| h.item.card() == card(136104))
                    .count(),
                k
            );
        }
    }
}

#[test]
fn huhuran_triggers_both_hooks_before_battlecry_but_uses_the_played_source() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372222);
        set_board(&mut g, 0, &[form(136429, gold)]);
        give(&mut g, 0, id(136405));
        play_last(&mut g, 0);
        assert_eq!(
            g.players[0]
                .hand
                .iter()
                .filter(|h| h.item.card() == card(136015))
                .count(),
            2 * k + 1
        );
        g.players[0].board[0].races = Races::ALL;
        g.players[0].board[0].gained_dr.push(card(135260));
        g.players[0].hand.clear();
        let hid = give(&mut g, 0, "BG_BOT_911");
        let hand = g.players[0].hand.iter().position(|h| h.hid == hid).unwrap();
        g.apply(0, Action::Magnetize { hand, board: 0 }).unwrap();
        assert_eq!(
            g.players[0].board.len(),
            2,
            "non-DR magnet must not trigger the host's previously gained DR"
        );
    }
}

#[test]
fn flat_tusk_counts_paid_gold_in_batches_and_buffs_only_quilboar() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372223);
        set_board(&mut g, 0, &[form(135904, gold), id(134587), id(136108)]);
        let before = stats(&g, 0);
        g.players[0].gold = 20;
        g.with_recruit(0, |c| {
            c.spend_gold(0, 4);
        });
        assert_eq!(stats(&g, 0), before);
        g.with_recruit(0, |c| {
            c.spend_gold(0, 11);
        });
        for (i, x) in before.iter().enumerate().take(2) {
            assert_eq!(g.players[0].board[i].atk, x.0 + 3 * k);
        }
        assert_eq!(
            (g.players[0].board[2].atk, g.players[0].board[2].hp),
            before[2]
        );
        assert_eq!(g.players[0].board[0].counter, 0);
        g.players[0].gold = 0;
        assert!(g.apply(0, Action::Upgrade).is_err());
        assert_eq!(g.players[0].board[0].counter, 0);
    }
}

#[test]
fn tickatus_uses_tier_three_prizes_and_independent_golden_choices() {
    for gold in [false, true] {
        let mut g = game(372224);
        set_board(&mut g, 0, &[form(135972, gold)]);
        g.players[0].gold = 10;
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].gold, 7);
        assert_eq!(g.players[0].pending.len(), if gold { 2 } else { 1 });
        while let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() {
            assert_eq!(options.len(), 3);
            assert!(options.iter().all(|x| db().get(x.card()).prize_tier == 3));
            g.apply(0, Action::Choose(0)).unwrap();
        }
        assert_eq!(g.players[0].hand.len(), if gold { 2 } else { 1 });
    }
}

#[test]
fn story_grants_all_six_bonus_keywords_permanently_to_friendly_or_tavern_minions() {
    let mut g = game(372225);
    set_board(&mut g, 0, &[id(134521)]);
    let m = minion(&mut g, 0, id(136108));
    let shop = m.eid;
    g.players[0].shop = vec![ShopSlot::new(shop, Item::Minion(m))];
    let board = g.players[0].board[0].eid;
    g.with_recruit(0, |c| {
        for t in [board, shop] {
            assert!(
                c.legal_targets(0, taverngym::script::TargetSpec::FriendlyOrTavern, 0)
                    .contains(&t)
            );
            c.you_cast(0, card(135976), 0, t, 0);
            let m = c.find_any(t).unwrap();
            assert_eq!(
                m.kw.bonus(),
                Kw::BONUS.into_iter().fold(Kw::NONE, Kw::union)
            );
            assert!(!m.has(Kw::STEALTH));
            assert_eq!(m.temp_kw, Kw::NONE);
        }
    });
}

#[test]
fn replicator_requires_two_actual_discards_and_uses_physical_rightmost_cards() {
    for gold in [false, true] {
        for count in [0usize, 1, 2, 3] {
            let mut g = game(372226);
            set_board(&mut g, 0, &[form(135987, gold)]);
            for _ in 0..count {
                give(&mut g, 0, "BG28_810");
            }
            let original = g.players[0].board[0].eid;
            let left = g.players[0].hand.first().map(|h| h.hid);
            let mut c = combat_ctx(&mut g);
            c.destroy(original);
            c.resolve_deaths();
            assert_eq!(c.boards[0].len(), usize::from(count >= 2));
            if count >= 2 {
                assert_eq!(c.boards[0][0].card, cid(form(135987, gold)));
                assert_ne!(c.boards[0][0].eid, original);
            }
            assert_eq!(c.player_ref(0).unwrap().hand.len(), count.saturating_sub(2));
            if count == 3 {
                assert_eq!(c.player_ref(0).unwrap().hand[0].hid, left.unwrap());
            }
        }
    }
    let mut g = game(372227);
    set_board(&mut g, 0, &[id(135987)]);
    let left = give(&mut g, 0, "BG28_810");
    give(&mut g, 0, "BG28_810");
    let locked = give(&mut g, 0, "BG28_810");
    g.players[0].hand[2].locked = 1;
    let mut c = combat_ctx(&mut g);
    let eid = c.boards[0][0].eid;
    c.destroy(eid);
    c.resolve_deaths();
    assert!(c.boards[0].is_empty());
    assert_eq!(
        c.player_ref(0)
            .unwrap()
            .hand
            .iter()
            .map(|h| h.hid)
            .collect::<Vec<_>>(),
        vec![left, locked]
    );
}

#[test]
fn phalanx_improves_only_from_typeless_plays_and_persists_one_buff_per_matching_minion() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372228);
        set_board(&mut g, 0, &[form(136137, gold), id(136108), id(134587)]);
        let source = g.players[0].board[0].eid;
        give(&mut g, 0, "BG_LOE_077"); // Brann: no type.
        g.apply(0, Action::Play { hand: 0, pos: 3 }).unwrap();
        assert_eq!(g.players[0].board[0].counter, k);
        give(&mut g, 0, id(136108));
        g.apply(0, Action::Play { hand: 0, pos: 4 }).unwrap();
        assert_eq!(g.players[0].board[0].counter, k);
        let before = g.players[0].board.clone();
        {
            let mut c = combat_ctx(&mut g);
            c.destroy(source);
            c.resolve_deaths();
            let changed: Vec<_> = c.boards[0]
                .iter()
                .filter(|m| m.atk > before.iter().find(|x| x.eid == m.eid).unwrap().atk)
                .collect();
            assert_eq!(changed.len(), 2); // Two Beasts share one type; Brann has none.
            for m in changed {
                assert_eq!(
                    m.atk - before.iter().find(|x| x.eid == m.eid).unwrap().atk,
                    4 * k
                );
            }
        }
        assert_eq!(
            g.players[0]
                .board
                .iter()
                .filter(|m| m.atk > before.iter().find(|x| x.eid == m.eid).unwrap().atk)
                .count(),
            2
        );
    }
}

#[test]
fn amalgadon_deathrattle_summons_normal_one_one_plants_in_both_forms() {
    for gold in [false, true] {
        let mut g = game(372229);
        set_board(&mut g, 0, &[form(136139, gold)]);
        let mut c = combat_ctx(&mut g);
        let e = c.boards[0][0].eid;
        c.destroy(e);
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), if gold { 4 } else { 2 });
        assert!(
            c.boards[0]
                .iter()
                .all(|m| m.card == cid("BG_UNG_999t2t1") && (m.atk, m.hp) == (1, 1))
        );
    }
}

#[test]
fn deep_amalgam_discovers_from_the_chosen_type_not_its_own_all_types() {
    for gold in [false, true] {
        let mut g = game(372230);
        g.players[0].gold = 10;
        g.players[0].tier = 6;
        set_board(&mut g, 0, &[form(136151, gold), id(136108)]);
        let target = g.players[0].board[1].eid;
        activate(&mut g, 0, Some(target));
        assert_eq!(g.players[0].gold, 9);
        assert_eq!(g.players[0].pending.len(), if gold { 2 } else { 1 });
        while let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() {
            assert!(
                options
                    .iter()
                    .all(|x| db().get(x.card()).races.intersects(Races::BEAST))
            );
            g.apply(0, Action::Choose(0)).unwrap();
        }
    }
}

#[test]
fn kthir_counts_only_actual_discards_and_keeps_locked_cards_and_lockboxes() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372231);
        set_board(&mut g, 0, &[form(136280, gold), id(136108)]);
        let base = stats(&g, 0);
        give(&mut g, 0, "BG28_810");
        give(&mut g, 0, "BG28_810");
        let locked = give(&mut g, 0, "BG28_810");
        g.players[0].hand[2].locked = 1;
        give(&mut g, 0, "BG36_520t");
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].stats.cards_discarded, 2);
        assert_eq!(g.players[0].hand.len(), 2);
        assert_eq!(g.players[0].hand[0].hid, locked);
        for (i, x) in base.iter().enumerate().take(2) {
            assert_eq!(
                (g.players[0].board[i].atk, g.players[0].board[i].hp),
                (x.0 + 10 * k, x.1 + 10 * k)
            );
        }
    }
}

#[test]
fn breakout_all_three_hooks_get_then_hasten_the_same_lockbox() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372232);
        set_board(&mut g, 0, &[form(136278, gold)]);
        let source = g.players[0].board[0].eid;
        g.with_recruit(0, |c| c.trigger_battlecry(0, source, 0, 0));
        let hid = g.players[0].hand[0].hid;
        g.with_recruit(0, |c| rally(c, source));
        assert_eq!(g.players[0].hand[0].hid, hid);
        assert!(matches!(g.players[0].hand[0].item,Item::Spell{data,..} if data==5-k));
        g.with_recruit(0, |c| {
            c.destroy(source);
            c.resolve_deaths();
        });
        assert!(matches!(g.players[0].hand[0].item,Item::Spell{data,..} if data==5-2*k));
    }
}

#[test]
fn sweet_tooth_generated_coins_are_playable_and_fodder_grants_stack_by_refresh() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372233);
        g.players[0].gold = 0;
        set_board(&mut g, 0, &[form(136310, gold)]);
        let source = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            c.trigger_battlecry(0, source, 0, 0);
            c.destroy(source);
            c.resolve_deaths();
        });
        assert_eq!(g.players[0].hand.len(), 2 * k);
        g.apply(0, Action::Play { hand: 0, pos: 0 }).unwrap();
        assert_eq!(g.players[0].gold, 2);
        g.players[0].hand.clear();
        set_board(&mut g, 0, &[form(136388, gold), form(136435, gold)]);
        let source = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            c.trigger_battlecry(0, source, 0, 0);
            rally(c, source);
            c.you_cast(0, cid("BG28_810"), 0, 0, 0);
        });
        assert_eq!(
            g.players[0].fodder_queue,
            vec![(4 * k) as u8, (2 * k) as u8, (2 * k) as u8]
        );
        g.with_recruit(0, |c| c.you_cast(0, cid("BG20_GEM"), 0, source, 0));
        assert_eq!(
            g.players[0].fodder_queue,
            vec![(4 * k) as u8, (2 * k) as u8, (2 * k) as u8]
        );
    }
}

#[test]
fn willbreaker_discards_after_resolution_and_counts_physical_plays_in_both_forms() {
    // Golden's two-play interpretation follows the English source; E25 keeps
    // the conflicting Chinese one-play text open, so this card remains partial.
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372234);
        g.players[0].gold = 10;
        g.players[0].tier = 4;
        g.spell_universe = vec![cid("BG36_884")]; // Get 3 Pointy Arrows.
        set_board(&mut g, 0, &[form(136268, gold)]);
        let fillers = 10 - 3 * k;
        for _ in 0..fillers {
            give(&mut g, 0, "BG28_810");
        }
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].gold, 9);
        assert_eq!(g.players[0].hand.len(), 10);
        let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        for i in 0..k {
            g.apply(
                0,
                Action::Play {
                    hand: fillers,
                    pos: 0,
                },
            )
            .unwrap();
            if i + 1 < k {
                assert_eq!(g.players[0].hand.len(), 10);
                assert_eq!(g.players[0].stats.cards_discarded, 0);
            }
        }
        // One new arrow fits during each spell resolution. Only then is group space freed.
        assert_eq!(g.players[0].hand.len(), fillers + k);
        assert_eq!(g.players[0].stats.cards_discarded, (2 * k) as i32);
        assert!(g.players[0].hand.iter().all(|h| h.group == 0));
    }
}

#[test]
fn terrorguard_long_spell_chains_do_not_wrap_the_future_fodder_count() {
    let mut g = game(372235);
    set_board(&mut g, 0, &[form(136435, true)]);
    g.with_recruit(0, |c| {
        for _ in 0..70 {
            c.you_cast(0, cid("BG28_810"), 0, 0, 0);
        }
    });
    assert_eq!(g.players[0].fodder_queue, vec![255]);
    // The existing refresh insertion rule only admits as many Fodders as fit.
    g.players[0].gold = 10;
    g.apply(0, Action::Refresh).unwrap();
    assert!(g.players[0].fodder_queue.is_empty());
    assert!(g.players[0].shop.len() <= 7);
}
