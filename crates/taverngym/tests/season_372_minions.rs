//! Family-level behavioral checks: generation is exercised through its actual
//! hook, then cross-zone, targeting, persistence and repeated-trigger boundaries.
mod common;
use common::*;
use taverngym::{combat, event::Event, script::Me, state::ShopSlot};

fn card(dbf: u32) -> CardId {
    db().find_dbf(dbf).unwrap()
}
fn id(dbf: u32) -> &'static str {
    db().get(card(dbf)).id.as_str()
}
fn form(dbf: u32, golden: bool) -> &'static str {
    let c = if golden {
        db().golden_of(card(dbf))
    } else {
        card(dbf)
    };
    db().get(c).id.as_str()
}
fn activate(g: &mut Game, board: usize, target: Option<u32>) {
    g.apply(0, Action::Activate(board)).unwrap();
    if let Some(target) = target {
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!("target expected")
        };
        let choice = options
            .iter()
            .position(|t| *t == target)
            .expect("legal target");
        g.apply(0, Action::Choose(choice)).unwrap();
    }
}

#[test]
fn conflicting_elementals_english_candidate_counts_each_new_keyword_and_separate_golden_gains() {
    for golden in [false, true] {
        let mut g = game(372810);
        set_board(
            &mut g,
            0,
            &[form(135874, golden), form(135876, golden), id(135906)],
        );
        let before = stats(&g, 0);
        let target = g.players[0].board[2].eid; // Murloc distinguishes EN from CN scope.
        g.with_recruit(0, |c| c.give_kw(target, Kw::TAUNT.union(Kw::WINDFURY)));
        let n = if golden { 4 } else { 2 };
        assert_eq!(stats(&g, 0)[0], (before[0].0 + 9 * n, before[0].1 + 10 * n));
        assert_eq!(stats(&g, 0)[1], (before[1].0 + 6 * n, before[1].1 + 6 * n));
        assert_eq!(g.players[0].board[2].counter, n);
        let after = stats(&g, 0);
        g.with_recruit(0, |c| {
            c.give_kw(target, Kw::TAUNT);
            c.give_kw(target, Kw::STEALTH);
        });
        assert_eq!(
            stats(&g, 0),
            after,
            "duplicates and retired Bonus Keywords do not trigger"
        );
    }
}

#[test]
fn conflicting_elementals_ignore_tavern_enemy_and_initial_keywords() {
    let mut g = game(372811);
    set_board(&mut g, 0, &[id(135874), id(135876), id(134521)]);
    set_board(&mut g, 1, &[id(134521)]);
    let mut shop = minion(&mut g, 0, id(134521));
    shop.kw = Kw::NONE;
    let sid = shop.eid;
    g.players[0].shop = vec![ShopSlot::new(sid, Item::Minion(shop))];
    let before = stats(&g, 0);
    g.with_recruit(0, |c| c.give_kw(sid, Kw::TAUNT));
    assert_eq!(stats(&g, 0), before);
    let mut c = combat_ctx(&mut g);
    let enemy = c.boards[1][0].eid;
    c.give_kw(enemy, Kw::TAUNT);
    assert_eq!(c.boards[0][0].atk, before[0].0);
    let ally = c.boards[0][2].eid;
    c.give_kw(ally, Kw::TAUNT);
    assert_eq!(c.boards[0][0].atk, before[0].0 + 9);
    drop(c);
    assert_eq!(stats(&g, 0), before, "ordinary combat buffs do not persist");
}

#[test]
fn beast_bonus_applies_once_in_every_zone_to_current_and_future_copies() {
    let mut g = game(372100);
    set_board(&mut g, 0, &[id(136108), id(134521)]);
    give(&mut g, 0, id(136108));
    let shop = minion(&mut g, 0, id(136108));
    g.players[0].shop = vec![ShopSlot::new(shop.eid, Item::Minion(shop))];
    let base = (g.players[0].board[0].atk, g.players[0].board[0].hp);
    let nonbeast = g.players[0].board[1].clone();
    g.players[0].stats.spell_atk = 2;
    g.players[0].stats.spell_hp = 3;
    g.with_recruit(0, |c| c.you_cast(0, card(136104), 0, 0, 0));
    for m in [
        &g.players[0].board[0],
        g.players[0].hand[0].item.as_minion().unwrap(),
        g.players[0].shop[0].item.as_minion().unwrap(),
    ] {
        assert_eq!((m.atk, m.hp), (base.0 + 3, base.1 + 4));
    }
    assert_eq!(g.players[0].board[1].atk, nonbeast.atk);
    let future = minion(&mut g, 0, id(136108));
    assert_eq!((future.atk, future.hp), (base.0 + 3, base.1 + 4));
    let mut saved: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    saved.with_recruit(0, |c| c.bump_player_stat(0, |_| {}));
    assert_eq!(saved.players[0].board[0].atk, future.atk);
    {
        let mut c = combat_ctx(&mut saved);
        c.you_cast(0, card(136104), 0, 0, 0);
        assert_eq!(c.boards[0][0].atk, base.0 + 6);
    }
    assert_eq!(saved.players[0].board[0].atk, base.0 + 6);
}

#[test]
fn pain_promoter_counts_armor_and_combat_hits_but_not_prevented_hits() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372101);
        set_board(&mut g, 0, &[form(134525, golden)]);
        give(&mut g, 0, form(134525, golden));
        let b = (g.players[0].board[0].atk, g.players[0].board[0].hp);
        g.players[0].health = 40;
        g.players[0].armor = 5;
        g.with_recruit(0, |c| {
            c.hero_damage(0, 3);
            c.hero_damage_ex(0, 4, true);
        });
        assert_eq!(g.players[0].stats.damage_taken_total, 7);
        assert_eq!(g.players[0].stats.damage_taken_outside_combat, 3);
        for m in [
            &g.players[0].board[0],
            g.players[0].hand[0].item.as_minion().unwrap(),
        ] {
            assert_eq!((m.atk, m.hp), (b.0 + 7 * k, b.1 + 14 * k));
        }
        g.players[0].secrets.push(cid("TB_Bacon_Secrets_12"));
        g.with_recruit(0, |c| c.hero_damage_ex(0, 100, true));
        assert_eq!(g.players[0].stats.damage_taken_total, 7);
        let fresh = minion(&mut g, 0, form(134525, golden));
        assert_eq!(fresh.atk, b.0 + 7 * k);
    }
}

#[test]
fn generation_families_produce_the_normal_and_golden_text_counts() {
    // (source, hook, expected output, base count)
    for (source, hook, output, n) in [
        (134537, "sell", 135226, 1),
        (134593, "battlecry", 135260, 1),
        (136108, "battlecry", 136104, 1),
        (136123, "battlecry", 105752, 2),
        (136125, "deathrattle", 105752, 2),
        (136127, "rally", 136104, 1),
    ] {
        for golden in [false, true] {
            let mut g = game(372102);
            set_board(&mut g, 0, &[form(source, golden)]);
            let eid = g.players[0].board[0].eid;
            if hook == "sell" {
                g.apply(0, Action::Sell(0)).unwrap();
            } else {
                g.with_recruit(0, |c| {
                    if hook == "battlecry" {
                        c.trigger_battlecry(0, eid, 0, 0);
                    } else if hook == "deathrattle" {
                        c.destroy(eid);
                        c.resolve_deaths();
                    } else {
                        let m = c.minion(eid).unwrap();
                        let me = Me {
                            deathrattle_counter: None,
                            spell_mods: Default::default(),
                            granted_stats: None,
                            side: 0,
                            eid,
                            card: m.card,
                            golden,
                            opt: 0,
                            pos: 0,
                            data: 0,
                        };
                        taverngym::script::script(me.card).unwrap().rally.unwrap()(c, me, 0);
                    }
                });
            }
            assert_eq!(
                g.players[0].hand.len(),
                n * if golden { 2 } else { 1 },
                "{source} {golden}"
            );
            assert!(
                g.players[0]
                    .hand
                    .iter()
                    .all(|h| db().get(h.item.card()).dbf == output)
            );
        }
    }
    for source in [134535, 134541, 134543] {
        for golden in [false, true] {
            let mut g = game(372103);
            set_board(&mut g, 0, &[form(source, golden)]);
            let eid = g.players[0].board[0].eid;
            g.with_recruit(0, |c| {
                if source == 134543 {
                    c.trigger_battlecry(0, eid, 0, 0);
                    c.destroy(eid);
                    c.resolve_deaths();
                } else {
                    c.run_board_hook(0, |s| s.end_of_turn, 1, "end of turn");
                }
            });
            assert_eq!(
                g.players[0].hand.len(),
                if golden { 2 } else { 1 } * if source == 134543 { 2 } else { 1 }
            );
            for h in &g.players[0].hand {
                if source == 134535 {
                    assert!(
                        taverngym::content::CHROMADRAKES
                            .contains(&db().get(h.item.card()).id.as_str())
                    );
                } else {
                    assert!(
                        [135223, 135224, 135225, 135222].contains(&db().get(h.item.card()).dbf)
                    );
                }
            }
        }
    }
}

#[test]
fn unholy_ritual_stacks_and_does_not_double_with_a_golden_host() {
    let mut g = game(372104);
    set_board(&mut g, 0, &[form(134593, true)]);
    let eid = g.players[0].board[0].eid;
    g.with_recruit(0, |c| {
        for _ in 0..2 {
            c.you_cast(0, card(135260), 0, eid, 0);
        }
        c.destroy(eid);
        c.resolve_deaths();
    });
    assert_eq!(g.players[0].board.len(), 4);
    assert!(
        g.players[0]
            .board
            .iter()
            .all(|m| m.card == cid("BG_ICC_026t") && m.atk == 1 && m.hp == 1)
    );
}

#[test]
fn scaretaker_targets_tavern_undead_and_skulker_pays_only_after_destruction() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372105);
        set_board(&mut g, 0, &[form(135238, golden), form(135242, golden)]);
        let shop = minion(&mut g, 0, id(134593));
        let sid = shop.eid;
        g.players[0].shop = vec![ShopSlot::new(sid, Item::Minion(shop))];
        g.players[0].gold = 10;
        activate(&mut g, 0, Some(sid));
        assert_eq!(g.players[0].gold, 9);
        assert_eq!(
            g.players[0].shop[0]
                .item
                .as_minion()
                .unwrap()
                .gained_dr
                .len(),
            k
        );
        let target = g.players[0].board[0].eid;
        activate(&mut g, 1, Some(target));
        assert_eq!(g.players[0].gold, 9 + 2 * k as i32);
        assert_eq!(g.players[0].board.len(), 1);
    }
}

#[test]
fn artisan_counts_minions_and_spells_and_queues_each_reward_once() {
    for golden in [false, true] {
        let mut g = game(372106);
        set_board(&mut g, 0, &[form(134513, golden)]);
        g.universe = vec![cid("BG36_210")]; // a known Tier 4, independent of lobby draw
        assert_eq!(db().get(g.universe[0]).tier, 4);
        g.pool.put(g.universe[0], 10);
        for i in 0..5 {
            g.players[0].shop.clear();
            let item = if i % 2 == 0 {
                Item::spell(cid("BG28_810"))
            } else {
                Item::Minion(minion(&mut g, 0, id(134521)))
            };
            let sid = g.alloc_eid();
            g.players[0].shop.push(ShopSlot::new(sid, item));
            g.players[0].gold = 10;
            g.apply(0, Action::Buy(0)).unwrap();
            if i < 4 {
                assert!(g.players[0].pending.is_empty());
            }
        }
        assert!(g.players[0].board[0].mission.unwrap().completed);
        assert_eq!(g.players[0].pending.len(), if golden { 2 } else { 1 });
    }
}

#[test]
fn combat_damage_and_attack_missions_keep_progress_and_latch_rewards() {
    for golden in [false, true] {
        for (dbf, threshold, reward) in [(134527, 5, 134521), (135473, 20, 0), (136112, 60, 0)] {
            let mut g = game(372107);
            set_board(&mut g, 0, &[form(dbf, golden)]);
            set_board(&mut g, 1, &[id(134521)]);
            if dbf == 134527 {
                g.universe = vec![card(reward)];
                g.players[0].tier = 6;
            }
            if dbf == 136112 {
                g.universe = vec![cid("BG27_016")];
                assert_eq!(db().get(g.universe[0]).tier, 7);
            }
            {
                let mut c = combat_ctx(&mut g);
                let own = c.boards[0][0].eid;
                let enemy = c.boards[1][0].eid;
                c.boards[0][0].set_stats(1, 1000);
                c.boards[1][0].set_stats(1, 1000);
                if dbf == 134527 {
                    for _ in 0..threshold {
                        combat::do_attack(&mut c, 1, enemy, own);
                    }
                } else {
                    let (from, to) = if dbf == 135473 {
                        (enemy, own)
                    } else {
                        (own, enemy)
                    };
                    c.damage(from, to, threshold - 1);
                    assert!(c.player_ref(0).unwrap().hand.is_empty());
                    c.damage(from, to, 1);
                    c.damage(from, to, threshold);
                }
                assert_eq!(
                    c.player_ref(0).unwrap().hand.len(),
                    if golden { 2 } else { 1 }
                );
            }
            assert!(g.players[0].board[0].mission.unwrap().completed);
            if dbf == 134527 {
                assert!(
                    g.players[0]
                        .hand
                        .iter()
                        .all(|h| h.item.as_minion().unwrap().golden)
                );
            }
            if dbf == 135473 {
                assert!(
                    g.players[0]
                        .hand
                        .iter()
                        .all(|h| h.item.card() == cid("BGS_Treasures_030"))
                );
            }
            if dbf == 136112 {
                assert!(
                    g.players[0]
                        .hand
                        .iter()
                        .all(|h| db().get(h.item.card()).tier == 7)
                );
            }
        }
    }
}

#[test]
fn thornwitch_counts_effect_casts_without_incrementing_player_spell_counters() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372108);
        g.cfg.effect_casts_count = false;
        set_board(&mut g, 0, &[form(134585, golden)]);
        let eid = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            for _ in 0..7 {
                c.cast_spell(0, cid("BG20_GEM"), 0, eid, 0);
            }
            assert_eq!(c.player_ref(0).unwrap().stats.gem_atk, 0);
            c.cast_spell(0, cid("BG20_GEM"), 0, eid, 0);
            c.cast_spell(0, cid("BG20_GEM"), 0, eid, 0);
        });
        assert_eq!(g.players[0].stats.spells_cast, 0);
        assert_eq!(
            (g.players[0].stats.gem_atk, g.players[0].stats.gem_hp),
            (2 * k, 3 * k)
        );
        assert!(g.players[0].board[0].mission.unwrap().completed);
    }
}

#[test]
fn shield_events_feed_bot_mission_spell_bonus_and_improved_hammer() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372109);
        set_board(
            &mut g,
            0,
            &[
                form(135699, golden),
                form(135023, golden),
                form(134549, golden),
            ],
        );
        g.players[0].tier = 6;
        g.universe = vec![cid("BG_BOT_911")];
        let before = g.players[0].board[2].atk;
        let target = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            c.emit(Event::Magnetized {
                side: 0,
                host: target,
                card: cid("BG_BOT_911"),
            });
            for _ in 0..5 {
                c.give_kw(target, Kw::DIVINE_SHIELD);
                c.damage(0, target, 1);
            }
        });
        assert_eq!(g.players[0].hand.len(), 2 * k as usize);
        assert!(g.players[0].board[0].mission.unwrap().completed);
        assert_eq!(g.players[0].stats.spell_atk, 5 * k);
        assert_eq!(g.players[0].board[2].atk, before + 10 * k);
    }
}

#[test]
fn death_mission_and_shade_use_actual_deaths_and_granted_deathrattles() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372110);
        set_board(&mut g, 0, &[form(134595, golden), form(135914, golden)]);
        {
            let mut c = combat_ctx(&mut g);
            for _ in 0..18 {
                let mut m = c.new_minion(0, cid("BG_ICC_026t"));
                // Carries a real gained Deathrattle; not present in the printed card.
                m.gained_dr.push(card(135260));
                let e = c.summon(0, 2, m).unwrap();
                c.destroy(e);
                c.resolve_deaths();
                // Remove the generated bodies without inventing extra death events.
                c.boards[0].retain(|m| m.card != cid("BG_ICC_026t"));
            }
            assert_eq!(c.player_ref(0).unwrap().stats.undead_atk, 46 * k);
        }
        assert!(g.players[0].board[0].mission.unwrap().completed);
        assert_eq!(g.players[0].stats.undead_atk, 46 * k);
    }
}

#[test]
fn napper_and_defense_trigger_on_being_attacked_with_distinct_shields() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372111);
        set_board(
            &mut g,
            0,
            &[form(134523, golden), form(135916, golden), id(134521)],
        );
        set_board(&mut g, 1, &[id(134521)]);
        g.spell_universe = vec![cid("BG28_810")];
        let mut c = combat_ctx(&mut g);
        for m in c.boards.iter_mut().flatten() {
            m.set_stats(1, 100);
        }
        let enemy = c.boards[1][0].eid;
        let napper = c.boards[0][0].eid;
        let defense = c.boards[0][1].eid;
        combat::do_attack(&mut c, 1, enemy, napper);
        assert_eq!(c.player_ref(0).unwrap().hand.len(), k);
        combat::do_attack(&mut c, 1, enemy, defense);
        assert_eq!(
            c.boards[0]
                .iter()
                .filter(|m| m.has(Kw::DIVINE_SHIELD))
                .count(),
            k
        );
        assert!(!c.minion(defense).unwrap().has(Kw::DIVINE_SHIELD));
    }
}

#[test]
fn scholar_keeps_the_hand_card_and_prefers_itself_even_for_golden_recasts() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372112);
        set_board(&mut g, 0, &[form(134557, golden), id(134521)]);
        give(&mut g, 0, "BG28_897");
        let before = stats(&g, 0);
        g.with_recruit(0, |c| {
            c.run_board_hook(0, |s| s.end_of_turn, 1, "end of turn")
        });
        assert_eq!(g.players[0].hand.len(), 1);
        assert_eq!(g.players[0].board[0].atk, before[0].0 + 2 * k);
        assert_eq!(g.players[0].board[1].atk, before[1].0);
        assert_eq!(g.players[0].stats.tavern_spells_cast, k);
    }
    let mut g = game(372113);
    set_board(&mut g, 0, &[id(134521), id(134521)]);
    g.spell_universe = vec![cid("BG28_897")];
    let before = stats(&g, 0);
    let target = g.players[0].board[1].eid;
    g.with_recruit(0, |c| c.you_cast(0, card(136070), 0, target, 0));
    assert_eq!(g.players[0].board[0].atk, before[0].0);
    assert_eq!(g.players[0].board[1].atk, before[1].0 + 4);
    assert_eq!(g.players[0].stats.tavern_spells_cast, 3);
}

#[test]
fn sanctifier_casts_functional_sanctify_without_recursive_self_targeting() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372114);
        set_board(&mut g, 0, &[form(135013, golden), id(134521), id(134521)]);
        let shield = g.players[0].board[1].eid;
        g.with_recruit(0, |c| c.give_kw(shield, Kw::DIVINE_SHIELD));
        let before = stats(&g, 0);
        give(&mut g, 0, "BG28_897");
        cast_on(&mut g, 0, 0);
        assert_eq!(g.players[0].board[0].atk, before[0].0 + 2);
        assert_eq!(g.players[0].board[1].atk, before[1].0 + 4 * k);
        assert_eq!(g.players[0].board[2].atk, before[2].0);
        assert_eq!(g.players[0].stats.tavern_spells_cast, 1 + k);
    }
}

#[test]
fn discard_neighbors_are_snapshotted_and_necromancer_grants_expiring_reborn() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372115);
        set_board(
            &mut g,
            0,
            &[form(134615, golden), form(135981, golden), id(134609)],
        );
        for _ in 0..5 {
            give(&mut g, 0, "BG28_810");
        }
        let target = g.players[0].hand[2].hid;
        let survivors = vec![g.players[0].hand[0].hid, g.players[0].hand[4].hid];
        g.players[0].gold = 0;
        activate(&mut g, 0, Some(target));
        assert_eq!(
            g.players[0].hand.iter().map(|h| h.hid).collect::<Vec<_>>(),
            survivors
        );
        assert_eq!(g.players[0].gold, 3 * k);
        let discard = g.players[0].hand[0].hid;
        activate(&mut g, 1, Some(discard));
        assert!(g.players[0].board[0].temp_kw.has(Kw::REBORN));
        // The second grant hits a printed-Reborn Necromancer; does not erase it on expiry.
        g.start_turn();
        assert!(!g.players[0].board[0].has(Kw::REBORN));
        assert!(g.players[0].board[1].has(Kw::REBORN));
    }
}

#[test]
fn temple_and_bristlethorn_only_grant_distinct_bonus_keywords_until_next_turn() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372116);
        set_board(
            &mut g,
            0,
            &[form(136053, golden), form(134587, golden), id(134521)],
        );
        let target = g.players[0].board[2].eid;
        activate(&mut g, 0, Some(target));
        assert_eq!(g.players[0].board[2].temp_kw.count_bonus(), 2 * k);
        g.with_recruit(0, |c| {
            c.emit(Event::GoldSpent {
                side: 0,
                amount: 10,
            })
        });
        assert_eq!(g.players[0].board[1].temp_kw.count_bonus(), 2 * k);
        g.start_turn();
        assert_eq!(g.players[0].board[1].temp_kw.count_bonus(), 0);
        assert_eq!(g.players[0].board[2].temp_kw.count_bonus(), 0);
        assert!(g.players[0].board[2].has(Kw::RESILIENT));
    }
}

#[test]
fn patron_rewards_a_full_warband_once_and_keeps_combat_gains() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372117);
        set_board(
            &mut g,
            0,
            &[
                form(136159, golden),
                id(134521),
                id(134521),
                id(134521),
                id(134521),
                id(134521),
            ],
        );
        let before = stats(&g, 0);
        {
            let mut c = combat_ctx(&mut g);
            let last = c.new_minion(0, card(134521));
            c.summon(0, 6, last);
            assert!(c.boards[0][0].mission.unwrap().completed);
            let e = c.boards[0][6].eid;
            c.destroy(e);
            c.resolve_deaths();
            let again = c.new_minion(0, card(134521));
            c.summon(0, 6, again);
        }
        for (i, m) in g.players[0].board.iter().enumerate() {
            assert_eq!((m.atk, m.hp), (before[i].0 + 2 * k, before[i].1 + k));
        }
    }
}

#[test]
fn ossifier_allowance_resets_and_moonbeast_buff_is_permanent() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372118);
        set_board(&mut g, 0, &[form(136591, golden), form(136129, golden)]);
        for _ in 0..4 {
            give(&mut g, 0, "BG28_897");
            cast_on(&mut g, 0, 0);
            // Make room without adding another effect or cast.
            g.players[0].board.retain(|m| m.card != cid("BG_ICC_026t"));
        }
        assert_eq!(g.players[0].board[0].counter, 3);
        g.start_turn();
        give(&mut g, 0, "BG28_897");
        cast_on(&mut g, 0, 0);
        assert_eq!(g.players[0].board.len(), 2 + k as usize);
        give(&mut g, 0, "BG28_897");
        let moon = g.players[0]
            .board
            .iter()
            .position(|m| db().normal_of(m.card) == card(136129))
            .unwrap();
        cast_on(&mut g, 0, moon);
        assert_eq!(
            (g.players[0].stats.beast_atk, g.players[0].stats.beast_hp),
            (2 * k, 2 * k)
        );
    }
}

#[test]
fn granted_growth_keeps_each_cast_payload_through_triples_and_save_restore() {
    let mut g = game(372119);
    set_board(&mut g, 0, &[id(134521), id(134521), id(134521)]);
    let a = g.players[0].board[0].eid;
    let b = g.players[0].board[1].eid;
    g.players[0].stats.spell_atk = 1;
    g.players[0].stats.spell_hp = 2;
    g.with_recruit(0, |c| c.you_cast(0, cid("BG28_814"), 0, a, 0));
    g.players[0].stats.spell_atk = 0;
    g.players[0].stats.spell_hp = 0;
    g.with_recruit(0, |c| c.you_cast(0, cid("BG28_814"), 0, b, 0));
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
    assert_eq!(golden.attachment_stats, vec![Some((4, 5)), Some((3, 3))]);
    g.players[0].board.push(golden);
    let mut loaded: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    let before = stats(&loaded, 0)[0];
    // Later spell power does not rewrite already-granted enchantments.
    loaded.players[0].stats.spell_atk = 20;
    loaded.with_recruit(0, |c| {
        c.run_board_hook(0, |s| s.end_of_turn, 2, "end of turn")
    });
    assert_eq!(stats(&loaded, 0)[0], (before.0 + 14, before.1 + 16));
    let view = taverngym::debug::minion_json(&loaded.players[0].board[0]);
    assert_eq!(view["attachment_stats"][0], serde_json::json!([4, 5]));
}

#[test]
fn dragonstorm_only_enchants_current_dragons_and_sovereign_rearms_after_a_dragon_play() {
    let mut g = game(372120);
    set_board(&mut g, 0, &[id(134533), id(134521)]);
    g.players[0].gold = 10;
    activate(&mut g, 0, None);
    assert_eq!(g.players[0].gold, 8);
    assert_eq!(g.players[0].board[0].attached, vec![card(136015)]);
    assert!(g.players[0].board[1].attached.is_empty());
    assert!(!g.legal_mask(0)[Action::Activate(0).encode()]);
    give(&mut g, 0, id(134535));
    play_last(&mut g, 0);
    assert!(g.legal_mask(0)[Action::Activate(0).encode()]);
    assert!(g.players[0].board[2].attached.is_empty());
    activate(&mut g, 0, None);
    let before = stats(&g, 0);
    g.with_recruit(0, |c| {
        c.run_board_hook(0, |s| s.end_of_turn, 1, "end of turn")
    });
    assert_eq!(g.players[0].board[0].atk, before[0].0 + 4);
    assert_eq!(g.players[0].board[1].atk, before[1].0);
    assert_eq!(g.players[0].board[2].atk, before[2].0 + 2);
}

#[test]
fn timeless_mount_produces_usable_echoing_roars_from_rally_and_death() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372121);
        set_board(&mut g, 0, &[form(135611, golden)]);
        set_board(&mut g, 1, &[id(134521)]);
        let mut c = combat_ctx(&mut g);
        c.boards[1][0].set_stats(1, 100);
        let a = c.boards[0][0].eid;
        let b = c.boards[1][0].eid;
        combat::do_attack(&mut c, 0, a, b);
        c.destroy(a);
        c.resolve_deaths();
        assert_eq!(c.player_ref(0).unwrap().hand.len(), 2 * k);
        assert!(
            c.player_ref(0)
                .unwrap()
                .hand
                .iter()
                .all(|h| h.item.card() == cid("BG28_814"))
        );
    }
}

#[test]
fn gardener_repeats_after_each_three_other_minion_plays() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372122);
        g.spell_universe = vec![card(135260)];
        assert_eq!(db().get(card(135260)).tier, 3);
        give(&mut g, 0, form(134555, golden));
        play_last(&mut g, 0);
        assert_eq!(g.players[0].board[0].counter, 0);
        g.players[0].hand.clear(); // Playing the golden source can also grant a Triple Reward.
        for i in 0..6 {
            give(&mut g, 0, id(134521));
            play_last(&mut g, 0);
            assert_eq!(g.players[0].hand.len(), ((i + 1) / 3) * k);
        }
    }
}

#[test]
fn improving_effects_follow_existing_base_increment_and_gold_repetition_rules() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372123);
        set_board(&mut g, 0, &[form(134539, golden), id(135215)]);
        g.players[0].stats.elementals_played = 2;
        let before = g.players[0].board[1].atk;
        g.with_recruit(0, |c| {
            let e = c.boards[0][0].eid;
            c.destroy(e);
            c.resolve_deaths();
        });
        assert_eq!(g.players[0].board[0].atk, before + 6 * k);

        set_board(&mut g, 0, &[form(134581, golden), id(134587), id(134521)]);
        let target = g.players[0].board[1].eid;
        let source = g.players[0].board[0].eid;
        // Only Resilient occurs initially: duplicates are not additional keyword kinds.
        g.players[0].board[0].kw = Kw::NONE;
        g.players[0].board[1].kw = Kw::NONE;
        let before = g.players[0].board[1].atk;
        g.with_recruit(0, |c| c.trigger_battlecry(0, source, target, 0));
        assert_eq!(g.players[0].board[1].atk, before + 4 * k);

        set_board(&mut g, 0, &[form(135215, golden), id(134521)]);
        g.players[0].board[0].kw = Kw::TAUNT;
        let before = g.players[0].board[0].atk;
        g.with_recruit(0, |c| {
            c.run_board_hook(0, |s| s.end_of_turn, 1, "end of turn")
        });
        assert_eq!(g.players[0].board[0].atk, before + 9 * k); // base + 2 different bonus kinds

        set_board(&mut g, 0, &[form(136346, golden), id(134521), id(136108)]);
        let before = stats(&g, 0);
        g.with_recruit(0, |c| {
            c.run_board_hook(0, |s| s.end_of_turn, 2, "end of turn")
        });
        assert_eq!(g.players[0].board[1].atk, before[1].0 + 9 * k);
        assert_eq!(g.players[0].board[2].atk, before[2].0 + 9 * k);
    }
}

#[test]
fn aberration_summons_buff_the_new_body_and_update_the_deity() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372124);
        set_board(&mut g, 0, &[form(134609, golden), form(134611, golden)]);
        g.players[0].stats.cards_discarded = 2;
        let deity = g.players[0].deity.clone().unwrap();
        let eye = stats(&g, 0)[1];
        g.with_recruit(0, |c| {
            let m = c.new_minion(0, card(134615));
            let base = m.atk;
            let e = c.summon(0, 2, m).unwrap();
            assert_eq!(c.minion(e).unwrap().atk, base + 9 * k);
        });
        assert_eq!(stats(&g, 0)[1], (eye.0 + 2 * k, eye.1 + k));
        let d = g.players[0].deity.as_ref().unwrap();
        assert_eq!((d.atk, d.hp), (deity.atk + 2 * k, deity.hp + k));
    }
}

#[test]
fn avenge_families_count_combat_deaths_and_warden_retargets_its_second_hit() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372125);
        set_board(
            &mut g,
            0,
            &[
                form(134619, golden),
                form(136110, golden),
                form(135977, golden),
            ],
        );
        set_board(&mut g, 1, &[id(134521), id(134521)]);
        let deity = g.players[0].deity.clone().unwrap();
        let mut c = combat_ctx(&mut g);
        c.boards[0][2].set_stats(100, 100);
        c.boards[1][0].set_stats(1, 99);
        c.boards[1][1].set_stats(1, 98);
        for _ in 0..4 {
            let m = c.new_minion(0, cid("BG_ICC_026t"));
            let e = c.summon(0, 3, m).unwrap();
            c.destroy(e);
            c.resolve_deaths();
        }
        let p = c.player_ref(0).unwrap();
        assert_eq!((p.stats.spell_atk, p.stats.spell_hp), (k, 2 * k));
        let d = p.deity.as_ref().unwrap();
        assert_eq!((d.atk, d.hp), (deity.atk + 7 * k, deity.hp + 7 * k));
        assert_eq!(c.boards[1].len(), 2 - k as usize);
    }
}

#[test]
fn ucha_summons_scaled_monkeys_with_the_shared_beast_bonus_once() {
    for golden in [false, true] {
        let k = if golden { 2 } else { 1 };
        let mut g = game(372126);
        set_board(&mut g, 0, &[form(136214, golden)]);
        g.players[0].stats.tavern_spells_cast = 3;
        g.players[0].stats.beast_atk = 4;
        g.players[0].stats.beast_hp = 5;
        g.with_recruit(0, |c| {
            let e = c.boards[0][0].eid;
            c.destroy(e);
            c.resolve_deaths();
        });
        let m = &g.players[0].board[0];
        assert_eq!(m.card, card(if golden { 136217 } else { 136216 }));
        assert_eq!((m.atk, m.hp), (8 * k + 4, 8 * k + 5));
    }
}

#[test]
fn mission_live_text_and_time_turning_use_the_structured_effect_state() {
    use taverngym::script::Shown;
    let mut g = game(372127);
    set_board(&mut g, 0, &[id(134513)]);
    let eid = g.players[0].board[0].eid;
    g.with_recruit(0, |c| {
        assert!(!c.advance_mission(0, eid, 2));
        let m = c.minion(eid).unwrap();
        let text = taverngym::debug::live_text(
            c,
            &Shown {
                spell_mods: Default::default(),
                side: 0,
                card: m.card,
                golden: false,
                minion: Some(m),
                data: 0,
            },
        )
        .unwrap();
        assert!(text.0.contains("Buy 5") && text.0.contains("3 left!"));
        c.minion_mut(eid)
            .unwrap()
            .attach(cid("BG36_MidGameEffect_000t21"), 0);
        c.minion_mut(eid)
            .unwrap()
            .attach_stats(cid("BG28_814"), 7, 11);
        let before = c.minion(eid).unwrap().atk;
        c.run_board_hook(0, |s| s.start_of_turn, 1, "start of turn");
        assert_eq!(c.minion(eid).unwrap().atk, before + 7);
    });
}

#[test]
fn gardener_counts_magnetizing_onto_itself_as_playing_another_minion() {
    let mut g = game(372128);
    set_board(&mut g, 0, &[id(134555)]);
    g.players[0].board[0].races = Races::ALL;
    g.spell_universe = vec![card(135260)];
    for _ in 0..3 {
        let hid = give(&mut g, 0, "BG_BOT_911");
        let hand = g.players[0].hand.iter().position(|h| h.hid == hid).unwrap();
        g.apply(0, Action::Magnetize { hand, board: 0 }).unwrap();
    }
    assert_eq!(g.players[0].hand.len(), 1);
    assert_eq!(g.players[0].hand[0].item.card(), card(135260));
}

#[test]
fn observations_distinguish_captured_growth_without_leaking_hidden_opponent_values() {
    use taverngym::obs::{GLOBAL_F, GRANTED_STATS_OFFSET, N_QUESTS, PENDING_KINDS, QUEST_F};
    let mut g = game(372129);
    set_board(&mut g, 0, &[id(134521)]);
    g.players[0].board[0].attach_stats(cid("BG28_814"), 3, 7);
    let first = taverngym::obs::observe(&g, 0);
    let offset = GLOBAL_F + N_QUESTS * QUEST_F + PENDING_KINDS + GRANTED_STATS_OFFSET;
    assert_eq!(&first.floats[offset..offset + 2], &[0.3, 0.7]);
    g.players[0].board[0].attachment_stats[0] = Some((5, 11));
    let second = taverngym::obs::observe(&g, 0);
    assert_ne!(first.floats, second.floats);
    set_board(&mut g, 1, &[id(134521)]);
    g.players[1].board[0].attach_stats(cid("BG28_814"), 900, 900);
    assert_eq!(second.floats, taverngym::obs::observe(&g, 0).floats);
}

#[test]
fn prototype_waits_for_space_reads_live_keywords_and_does_not_count_as_excess() {
    for gold in [false, true] {
        let mut g = game(372130);
        set_board(
            &mut g,
            0,
            &[
                form(134547, gold),
                id(134589),
                id(136108),
                id(136108),
                id(136108),
                id(136108),
                id(136108),
            ],
        );
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        let colossus = c.boards[0][1].eid;
        let victim = c.boards[0][2].eid;
        c.minion_mut(colossus).unwrap().set_stats(20, 100);
        c.run_board_hook(0, |s| s.start_of_combat, 1, "test");
        assert_eq!(c.cs[0].waiting.len(), 1);
        assert_eq!(c.minion(colossus).unwrap().hp, 100);
        c.give_kw(source, Kw::RESILIENT.union(Kw::STEALTH));
        c.destroy(victim);
        c.resolve_deaths();
        let auto = c.boards[0]
            .iter()
            .find(|m| db().normal_of(m.card) == cid("BG_TTN_401"))
            .unwrap();
        assert_eq!(auto.golden, gold);
        assert!(auto.has(Kw::RESILIENT));
        assert!(!auto.has(Kw::STEALTH));
        assert!(c.cs[0].waiting.is_empty());
        c.destroy(auto.eid);
        c.resolve_deaths();
        c.flush_waiting();
        assert!(
            c.boards[0]
                .iter()
                .all(|m| db().normal_of(m.card) != cid("BG_TTN_401"))
        );
    }
}

#[test]
fn prototype_request_cancels_when_its_source_dies_before_space_is_served() {
    let mut g = game(372131);
    set_board(
        &mut g,
        0,
        &[
            id(134547),
            id(136108),
            id(136108),
            id(136108),
            id(136108),
            id(136108),
            id(136108),
        ],
    );
    let mut c = combat_ctx(&mut g);
    let source = c.boards[0][0].eid;
    c.run_board_hook(0, |s| s.start_of_combat, 1, "test");
    c.destroy(source);
    c.resolve_deaths();
    assert!(c.cs[0].waiting.is_empty());
    assert_eq!(c.boards[0].len(), 6);
}

#[test]
fn automaton_history_updates_all_zones_without_counting_failed_summons_or_starting_boards() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372135);
        let name = form(108432, gold);
        give(&mut g, 0, name);
        g.apply(0, Action::Play { hand: 0, pos: 0 }).unwrap();
        let base = (3 * k, 4 * k);
        assert_eq!(stats(&g, 0), vec![base]);
        assert_eq!(g.players[0].stats.automatons_summoned, 1);
        g.players[0].hand.clear(); // A played Golden grants a Triple Reward.
        give(&mut g, 0, name);
        let shop = minion(&mut g, 0, name);
        g.players[0].shop = vec![ShopSlot::new(shop.eid, Item::Minion(shop))];
        assert_eq!(g.players[0].hand[0].item.as_minion().unwrap().atk, 6 * k);
        {
            let mut c = combat_ctx(&mut g);
            // Existing combat boards are the same entities, not new summons.
            assert_eq!(c.player_ref(0).unwrap().stats.automatons_summoned, 1);
            let m = c.new_minion(0, cid(name));
            c.summon(0, 1, m).unwrap();
            for m in &c.boards[0] {
                assert_eq!((m.atk, m.max_hp), (6 * k, 6 * k));
            }
            while c.boards[0].len() < 7 {
                let m = c.new_minion(0, cid("BG_ICC_026t"));
                c.summon(0, 7, m).unwrap();
            }
            let m = c.new_minion(0, cid(name));
            assert!(c.summon(0, 7, m).is_none());
            assert_eq!(c.player_ref(0).unwrap().stats.automatons_summoned, 2);
        }
        assert_eq!(stats(&g, 0), vec![(6 * k, 6 * k)]);
        for m in [
            g.players[0].hand[0].item.as_minion().unwrap(),
            g.players[0].shop[0].item.as_minion().unwrap(),
        ] {
            assert_eq!((m.atk, m.max_hp), (9 * k, 8 * k));
        }
        let mut saved: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        saved.with_recruit(0, |c| c.bump_player_stat(0, |_| {}));
        assert_eq!(stats(&saved, 0), stats(&g, 0));
        assert_eq!(saved.players[0].stats.automatons_summoned, 2);
    }
}

#[test]
fn automaton_copies_and_triples_recompute_the_aura_but_keep_real_enchantments() {
    let mut g = game(372136);
    give(&mut g, 0, "BG_TTN_401");
    g.apply(0, Action::Play { hand: 0, pos: 0 }).unwrap();
    g.with_recruit(0, |c| {
        let eid = c.boards[0][0].eid;
        c.buff(eid, 7, 11);
        let original = c.minion(eid).unwrap().clone();
        let copy = c.full_copy(&original);
        assert!(!copy.automaton_entered);
        c.add_to_hand(0, Item::Minion(copy));
    });
    let copy = g.players[0].hand[0].item.as_minion().unwrap();
    assert_eq!((copy.atk, copy.max_hp), (13, 17));
    g.apply(0, Action::Play { hand: 0, pos: 1 }).unwrap();
    assert_eq!(stats(&g, 0), vec![(13, 17), (13, 17)]);
    g.cfg.triple_copies = 3;
    give(&mut g, 0, "BG_TTN_401");
    assert!(g.players[0].board.is_empty());
    let golden = g.players[0].hand[0].item.as_minion().unwrap();
    assert!(golden.golden && !golden.automaton_entered);
    assert_eq!((golden.atk, golden.max_hp), (32, 38));
    g.apply(0, Action::Play { hand: 0, pos: 0 }).unwrap();
    assert_eq!(stats(&g, 0), vec![(32, 38)]);
    assert_eq!(g.players[0].stats.automatons_summoned, 3);
}

#[test]
fn auto_assembler_deathrattle_summons_the_correct_automaton_form_and_records_it() {
    for gold in [false, true] {
        let mut g = game(372137);
        set_board(&mut g, 0, &[form(120025, gold)]);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), 1);
        assert_eq!(c.boards[0][0].card, cid(form(108432, gold)));
        assert_eq!(c.player_ref(0).unwrap().stats.automatons_summoned, 1);
    }
}

#[test]
fn colossus_counts_each_failed_summon_and_preserves_unspent_hand_summons() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372132);
        set_board(
            &mut g,
            0,
            &[
                form(134589, gold),
                id(136108),
                id(136108),
                id(136108),
                id(136108),
                id(136108),
                id(136108),
            ],
        );
        let hand = give(&mut g, 0, id(136108));
        let mut c = combat_ctx(&mut g);
        let target = c.boards[0][0].eid;
        c.minion_mut(target).unwrap().set_stats(10, 100);
        assert!(c.summon_card(0, 0, cid("BG_ICC_026t"), 3).is_empty());
        assert_eq!(c.minion(target).unwrap().atk, 10 + 30 * k);
        assert!(c.summon_from_hand(0, hand, 0).is_none());
        assert_eq!(c.minion(target).unwrap().atk, 10 + 40 * k);
        assert!(!c.cs[0].from_hand.contains(&hand));
        let e = c.boards[0][1].eid;
        c.destroy(e);
        c.resolve_deaths();
        assert!(c.summon_from_hand(0, hand, 0).is_some());
        assert_eq!(c.minion(target).unwrap().atk, 10 + 40 * k);
    }
}

#[test]
fn pursuer_adds_cost_one_bounties_before_refresh_observers_and_freeze_preserves_price() {
    for gold in [false, true] {
        let n = if gold { 4 } else { 2 };
        let mut g = game(372133);
        set_board(&mut g, 0, &[form(135705, gold)]);
        g.players[0].tier = 6;
        g.players[0].gold = 10;
        g.apply(0, Action::Sell(0)).unwrap();
        let n_bounty = g.players[0]
            .shop
            .iter()
            .filter(|s| taverngym::content::is_bounty(s.item.card()))
            .count();
        assert_eq!(n_bounty, n);
        assert!(g.players[0].shop.len() <= 7);
        assert_eq!(g.players[0].stats.refreshes, 0);
        let index = g.players[0]
            .shop
            .iter()
            .position(|s| taverngym::content::is_bounty(s.item.card()))
            .unwrap();
        let sid = g.players[0].shop[index].sid;
        g.players[0].shop[index].frozen = true;
        g.start_turn();
        let index = g.players[0].shop.iter().position(|s| s.sid == sid).unwrap();
        let price = g.slot_price(0, index).unwrap().0;
        assert_eq!(price, 1);
        let before = g.players[0].gold;
        g.apply(0, Action::Buy(index)).unwrap();
        assert_eq!(g.players[0].gold, before - 1);
    }
}

#[test]
fn ambitious_recruit_targets_only_hand_minions_and_counts_this_turn_tavern_spells() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(372134);
        set_board(&mut g, 0, &[id(136108)]);
        g.with_recruit(0, |c| {
            for _ in 0..2 {
                c.you_cast(0, card(136104), 0, 0, 0);
            }
            c.you_cast(0, cid("BG20_GEM"), 0, c.boards[0][0].eid, 0);
        });
        let target = give(&mut g, 0, id(134521));
        give(&mut g, 0, "BG28_897");
        give(&mut g, 0, form(135940, gold));
        let before = g.players[0].hand[0].item.as_minion().unwrap().atk;
        play_last(&mut g, 0);
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!("hand target")
        };
        assert_eq!(options, &vec![target]);
        g.apply(0, Action::Choose(0)).unwrap();
        assert_eq!(
            g.players[0]
                .hand
                .iter()
                .find(|h| h.hid == target)
                .unwrap()
                .item
                .as_minion()
                .unwrap()
                .atk,
            before + 18 * k
        );
        g.start_turn();
        let source = g.players[0].board[1].eid;
        let before = g.players[0]
            .hand
            .iter()
            .find(|h| h.hid == target)
            .unwrap()
            .item
            .as_minion()
            .unwrap()
            .atk;
        g.with_recruit(0, |c| c.trigger_battlecry(0, source, target, 0));
        assert_eq!(
            g.players[0]
                .hand
                .iter()
                .find(|h| h.hid == target)
                .unwrap()
                .item
                .as_minion()
                .unwrap()
                .atk,
            before + 6 * k
        );
    }
}
