//! Returning-card audit: distinguish event multiplicity and combat-local state.
mod common;
use common::*;

fn form(id: &str, gold: bool) -> &'static str {
    &db()
        .get(if gold {
            db().golden_of(cid(id))
        } else {
            cid(id)
        })
        .id
}
fn start_turn(g: &mut Game) {
    g.with_recruit(0, |c| {
        c.run_board_hook(0, |s| s.start_of_turn, 1, "audit turn")
    });
}
fn rewards(g: &Game) -> usize {
    g.players[0]
        .hand
        .iter()
        .filter(|h| h.item.card() == cid("TB_BaconShop_Triples_01"))
        .count()
}

#[test]
fn golden_chimera_repeats_stat_events_for_held_astrogill() {
    for gold in [false, true] {
        let mut g = game(373301);
        set_board(&mut g, 0, &[form("BG34_Giant_679", gold)]);
        give(&mut g, 0, "BG34_Giant_801");
        let before = g.players[0].hand[0].item.as_minion().unwrap().clone();
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.damage(0, source, 1);
        c.flush_deferred();
        let after = c.g.players[0].hand[0].item.as_minion().unwrap();
        let n = if gold { 2 } else { 1 };
        assert_eq!(
            (after.atk - before.atk, after.hp - before.hp),
            (3 * n, 2 * n)
        );
    }
}

#[test]
fn timewarped_winner_requires_an_actual_completed_combat_and_the_same_entity() {
    for gold in [false, true] {
        let mut g = game(373302);
        set_board(&mut g, 0, &[form("BG34_Giant_039", gold)]);
        start_turn(&mut g);
        assert_eq!(rewards(&g), 0, "a new body did not fight");
        assert!(!fight(&mut g).truncated);
        let save = serde_json::to_string(&g).unwrap();
        let mut restored: Game = serde_json::from_str(&save).unwrap();
        start_turn(&mut g);
        start_turn(&mut restored);
        assert_eq!(
            serde_json::to_value(&g).unwrap(),
            serde_json::to_value(&restored).unwrap()
        );
        let n = if gold { 2 } else { 1 };
        assert_eq!(rewards(&g), n);
        start_turn(&mut g);
        assert_eq!(rewards(&g), n, "one reward per completed battle");
        // A complete copy acquired after the battle did not survive that battle itself.
        fight(&mut g);
        g.with_recruit(0, |c| {
            let old = c.boards[0][0].clone();
            c.boards[0][0] = c.full_copy(&old);
        });
        start_turn(&mut g);
        assert_eq!(rewards(&g), n);
        // A cutoff is not proof of survival.
        set_board(&mut g, 1, &["BGS_004"]);
        for p in 0..2 {
            g.players[p].board[0].set_stats(1, 10000);
        }
        g.cfg.max_combat_attacks = 1;
        assert!(fight(&mut g).truncated);
        start_turn(&mut g);
        assert_eq!(rewards(&g), n);
    }
}

#[test]
fn copied_piper_renews_combat_charges_when_it_fights_again() {
    for gold in [false, true] {
        let mut g = game(373303);
        set_board(&mut g, 0, &[form("BG34_Giant_069", gold)]);
        {
            let mut c = combat_ctx(&mut g);
            let source = c.boards[0][0].eid;
            for _ in 0..3 {
                c.damage(0, source, 1);
            }
            let body = c.minion(source).unwrap().clone();
            assert_eq!(body.counter, 3);
            let copy = c.full_copy(&body);
            c.add_to_hand(0, Item::Minion(copy));
        }
        g.players[0].board.clear();
        play_last(&mut g, 0);
        let before = g.players[0].stats.gem_atk;
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.damage(0, source, 1);
        assert_eq!(
            c.g.players[0].stats.gem_atk - before,
            if gold { 2 } else { 1 }
        );
    }
}

#[test]
fn snapper_gold_summons_two_normal_piranhas_and_they_attack_immediately() {
    for gold in [false, true] {
        let mut g = game(373304);
        set_board(&mut g, 0, &[form("BG32_201", gold)]);
        set_board(&mut g, 1, &["BGS_004"]);
        g.players[1].board[0].set_stats(0, 1000);
        let mut c = combat_ctx(&mut g);
        c.run_board_hook(0, |s| s.start_of_combat, 1, "opening");
        let n = if gold { 2 } else { 1 };
        assert_eq!(c.boards[0].len(), n + 1);
        assert!(
            c.boards[0][1..]
                .iter()
                .all(|m| m.card == cid("BG32_201t") && m.atk == 3 && m.hp == 1)
        );
        assert_eq!(
            c.boards[1][0].hp,
            1000 - 3 * n as i32,
            "every token attacks immediately"
        );
        c.flush_waiting();
        assert_eq!(c.boards[0].len(), n + 1);
    }
}

#[test]
fn snapper_waits_on_a_full_board_cancels_without_source_and_arms_when_summoned() {
    for kill_source in [false, true] {
        let mut g = game(373307);
        set_board(
            &mut g,
            0,
            &[
                "BG32_201", "BGS_004", "BGS_004", "BGS_004", "BGS_004", "BGS_004", "BGS_004",
            ],
        );
        let mut c = combat_ctx(&mut g);
        c.run_board_hook(0, |s| s.start_of_combat, 1, "full opening");
        assert_eq!(c.cs[0].waiting.len(), 1);
        let victim = c.boards[0][if kill_source { 0 } else { 1 }].eid;
        c.destroy(victim);
        c.resolve_deaths();
        assert_eq!(
            c.boards[0]
                .iter()
                .filter(|m| m.card == cid("BG32_201t"))
                .count(),
            usize::from(!kill_source)
        );
    }
    let mut g = game(373308);
    let mut c = combat_ctx(&mut g);
    c.summon_card(0, 0, cid("BG32_201"), 1);
    assert_eq!(c.boards[0].len(), 2);
    assert_eq!(c.boards[0][1].card, cid("BG32_201t"));
}

#[test]
fn combat_only_counters_reset_for_board_and_hand_but_growth_counters_survive() {
    for id in [
        "BG34_Giant_069",
        "BG34_Giant_593",
        "BG34_Giant_208",
        "BG34_Giant_110",
    ] {
        let mut g = game(373309);
        set_board(&mut g, 0, &[id, "BG34_Giant_006"]);
        g.players[0].board[0].counter = 12;
        g.players[0].board[1].counter = 17;
        let hid = give(&mut g, 0, id);
        g.players[0].hand[0].item.as_minion_mut().unwrap().counter = 12;
        let mut c = combat_ctx(&mut g);
        assert_eq!(c.boards[0][0].counter, 0, "{id}");
        assert_eq!(
            c.boards[0][1].counter, 17,
            "persistent Molten Rock improvement"
        );
        let e = c.summon_from_hand(0, hid, 2).unwrap();
        assert_eq!(c.minion(e).unwrap().counter, 0);
        // Full copies inside the same battle retain their current uses.
        c.minion_mut(e).unwrap().counter = 2;
        let old = c.minion(e).unwrap().clone();
        let copy = c.full_copy_for_summon(&old);
        assert_eq!(copy.counter, 2);
    }
}

#[test]
fn returning_second_powers_cast_on_purchase_and_bind_to_the_existing_hero_scripts() {
    for (spell, hp) in [
        ("BG34_HeroPowerSpell_003", "TB_BaconShop_HP_086"),
        ("BG34_HeroPowerSpell_005", "TB_BaconShop_HP_047"),
        ("BG34_HeroPowerSpell_008", "TB_BaconShop_HP_022"),
        ("BG34_HeroPowerSpell_017", "BG23_HERO_306p"),
        ("BG34_HeroPowerSpell_009", "BG25_HERO_103p"),
        ("BG34_HeroPowerSpell_012", "TB_BaconShop_HP_102"),
        ("BG34_HeroPowerSpell_010", "TB_BaconShop_HP_024"),
    ] {
        let mut g = game(373310);
        let primary = g.players[0].powers[0].card;
        let cost = db().get(cid(spell)).cost;
        g.players[0].pending.push(Pending::Timewarp {
            options: vec![
                (Item::spell(cid(spell)), cost),
                (Item::spell(cid("BG34_Treasure_934")), 1),
            ],
            chronum: 5,
            major: false,
        });
        g.apply(0, Action::Choose(0)).unwrap();
        assert_eq!(g.players[0].powers[0].card, primary);
        assert_eq!(g.players[0].powers[1].card, cid(hp), "{spell}");
        assert!(g.players[0].hand.is_empty());
        assert!(
            matches!(g.players[0].pending.last(),Some(Pending::Timewarp {chronum,..}) if *chronum==5-cost)
        );
        assert!(taverngym::script::script(cid(hp)).is_some());
        // Elise is an active reused hero script: a real second-slot activation
        // pays Gold and offers the current tier, independent of the primary.
        if hp == "TB_BaconShop_HP_047" {
            g.players[0].pending.clear();
            g.players[0].gold = 20;
            g.apply(0, Action::HeroPower(1)).unwrap();
            let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
                panic!("Elise discover")
            };
            assert!(
                options
                    .iter()
                    .all(|i| db().get(i.card()).tier == g.players[0].tier)
            );
            assert!(g.players[0].gold < 20);
        }
    }
}

#[test]
fn returning_glowscale_spellcraft_shield_persists_but_unused_spell_expires() {
    for gold in [false, true] {
        let mut g = game(373311);
        set_board(&mut g, 0, &["BGS_004"]);
        give(&mut g, 0, form("BG34_Giant_035", gold));
        play_last(&mut g, 0);
        let spell = db()
            .get(cid(form("BG34_Giant_035", gold)))
            .spellcraft
            .unwrap();
        assert_eq!(g.players[0].hand.last().unwrap().item.card(), spell);
        assert!(g.players[0].hand.last().unwrap().temporary);
        cast_on(&mut g, 0, 0);
        assert!(g.players[0].board[0].has(Kw::DIVINE_SHIELD));
        end_turn_all(&mut g);
        assert!(g.players[0].board[0].has(Kw::DIVINE_SHIELD));
        assert_eq!(
            g.players[0]
                .hand
                .iter()
                .filter(|h| h.item.card() == spell)
                .count(),
            1
        );
        end_turn_all(&mut g);
        assert_eq!(
            g.players[0]
                .hand
                .iter()
                .filter(|h| h.item.card() == spell)
                .count(),
            1
        );
    }
}

#[test]
fn auto_assembler_magnetic_deathrattle_preserves_the_automaton_form() {
    for gold in [false, true] {
        let mut g = game(373312);
        set_board(&mut g, 0, &["BGS_004"]);
        // A Mech host, plus the transferred Deathrattle rather than a second body.
        g.players[0].board[0].races = Races::MECH;
        give(&mut g, 0, form("BG32_172", gold));
        g.apply(0, Action::Magnetize { hand: 0, board: 0 }).unwrap();
        assert_eq!(g.players[0].board.len(), 1);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), 1);
        assert_eq!(c.boards[0][0].card, cid(form("BG_TTN_401", gold)));
        assert_eq!(c.g.players[0].stats.automatons_summoned, 1);
    }
}

#[test]
fn batty_consumes_for_another_demon_only_on_your_tavern_spell() {
    for gold in [false, true] {
        let mut g = game(373313);
        set_board(
            &mut g,
            0,
            &[form("BG31_871", gold), "BG_BRM_006t", "BG23_353t"],
        );
        let before = stats(&g, 0);
        let mut offered = minion(&mut g, 0, "BGS_004");
        offered.set_stats(5, 7);
        g.players[0].shop = vec![taverngym::state::ShopSlot::new(
            offered.eid,
            Item::Minion(offered),
        )];
        // Blood Gems are not Tavern spells.
        let target = g.players[0].board[2].eid;
        g.with_recruit(0, |c| c.you_cast(0, cid("BG20_GEM"), 0, target, 0));
        assert_eq!(g.players[0].shop.len(), 1);
        give(&mut g, 0, "BG28_810");
        play_last(&mut g, 0);
        let n = if gold { 2 } else { 1 };
        assert!(g.players[0].shop.is_empty());
        assert_eq!(stats(&g, 0)[0], before[0]);
        assert_eq!(stats(&g, 0)[1], (before[1].0 + 5 * n, before[1].1 + 7 * n));
    }
}

#[test]
fn returning_rat_and_timewarped_annoyotron_use_shared_death_and_keyword_rules() {
    for gold in [false, true] {
        let mut g = game(373314);
        set_board(&mut g, 0, &[form("BG19_010", gold)]);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), 1);
        let turtle = &c.boards[0][0];
        assert_eq!((turtle.atk, turtle.hp), if gold { (4, 6) } else { (2, 3) });
        assert!(turtle.has(Kw::TAUNT));
        drop(c);
        set_board(&mut g, 0, &[form("BG34_Giant_007", gold)]);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        let hp = c.boards[0][0].hp;
        assert!(c.boards[0][0].has(Kw::TAUNT) && c.boards[0][0].has(Kw::REBORN));
        c.damage(0, source, 1);
        assert_eq!(c.boards[0][0].hp, hp);
        assert!(!c.boards[0][0].has(Kw::DIVINE_SHIELD));
        c.destroy(source);
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), 1);
        assert_eq!(c.boards[0][0].hp, 1);
        assert!(!c.boards[0][0].has(Kw::REBORN));
        assert!(c.boards[0][0].has(Kw::DIVINE_SHIELD));
    }
}

#[test]
fn pointy_arrow_applies_shared_stat_spell_modifiers_to_only_its_target() {
    let mut g = game(373315);
    set_board(&mut g, 0, &["BGS_004", "BGS_004"]);
    g.players[0].stats.spell_atk = 2;
    g.players[0].stats.spell_hp = 3;
    let before = stats(&g, 0);
    give(&mut g, 0, "EBG_Spell_014");
    cast_on(&mut g, 0, 0);
    assert_eq!(stats(&g, 0)[0], (before[0].0 + 6, before[0].1 + 3));
    assert_eq!(stats(&g, 0)[1], before[1]);
}

#[test]
fn acolyte_gold_doubles_one_prize_outcome_instead_of_rolling_twice() {
    // Pin the inherited wheel's Hand of Fate branch. This verifies 2/4 rewards,
    // not the unofficial probability table in content/yogg.rs.
    let seed = (0..1000)
        .find(|s| (19..38).contains(&taverngym::rng::Rng::new(*s).below(100)))
        .unwrap();
    for gold in [false, true] {
        let mut g = game(373316);
        set_board(&mut g, 0, &[form("BG34_Giant_591", gold)]);
        g.rng = taverngym::rng::Rng::new(seed);
        start_turn(&mut g);
        assert_eq!(g.players[0].hand.len(), if gold { 4 } else { 2 });
        assert!(
            g.players[0]
                .hand
                .iter()
                .all(|h| db().get(h.item.card()).prize_tier == 1)
        );
    }
}

#[test]
fn botanist_keeps_the_selected_spell_stat_and_felfire_improves_both_each_turn() {
    for gold in [false, true] {
        for choice in 0..2 {
            let mut g = game(373317);
            give(&mut g, 0, form("BG32_237", gold));
            play_last(&mut g, 0);
            assert!(!g.players[0].pending.is_empty());
            g.apply(0, Action::Choose(choice)).unwrap();
            let n = if gold { 4 } else { 2 };
            assert_eq!(
                (g.players[0].stats.spell_atk, g.players[0].stats.spell_hp),
                if choice == 0 { (n, 0) } else { (0, n) }
            );
        }
        let mut g = game(373318);
        set_board(&mut g, 0, &[form("BG32_821", gold), "BG23_353t"]);
        for turn in 1..=2 {
            g.with_recruit(0, |c| {
                c.run_board_hook(0, |s| s.end_of_turn, 1, "conjurer turn")
            });
            let n = turn * if gold { 2 } else { 1 };
            assert_eq!(
                (g.players[0].stats.spell_atk, g.players[0].stats.spell_hp),
                (n, n)
            );
        }
        let before = stats(&g, 0)[1];
        give(&mut g, 0, "EBG_Spell_014");
        cast_on(&mut g, 0, 1);
        let n = if gold { 4 } else { 2 };
        assert_eq!(stats(&g, 0)[1], (before.0 + 4 + n, before.1 + n));
    }
}

#[test]
fn drifting_sacrifice_keeps_reborn_and_each_death_buffs_the_deity() {
    for gold in [false, true] {
        let mut g = game(373319);
        set_board(&mut g, 0, &[form("BG36_113", gold)]);
        let before = g.players[0].deity.as_ref().unwrap().clone();
        let mut c = combat_ctx(&mut g);
        assert!(c.boards[0][0].has(Kw::TAUNT) && c.boards[0][0].has(Kw::REBORN));
        for death in 1..=2 {
            let source = c.boards[0][0].eid;
            c.destroy(source);
            c.resolve_deaths();
            let deity = c.g.players[0].deity.as_ref().unwrap();
            let n = death * if gold { 2 } else { 1 };
            assert_eq!((deity.atk, deity.hp), (before.atk + 2 * n, before.hp + n));
        }
        assert!(c.boards[0].is_empty());
    }
}

#[test]
fn bubble_gunner_uses_the_new_bonus_set_and_never_duplicates_a_keyword() {
    for gold in [false, true] {
        let mut g = game(373320);
        give(&mut g, 0, form("BG31_149", gold));
        play_last(&mut g, 0);
        assert_eq!(
            g.players[0].board[0].kw.count_bonus(),
            if gold { 2 } else { 1 }
        );
        g.players[0].board[0].kw = Kw::TAUNT
            .union(Kw::DIVINE_SHIELD)
            .union(Kw::WINDFURY)
            .union(Kw::REBORN)
            .union(Kw::VENOMOUS);
        let e = g.players[0].board[0].eid;
        g.with_recruit(0, |c| c.trigger_battlecry_ext(0, e));
        assert!(g.players[0].board[0].has(Kw::RESILIENT));
        assert!(!g.players[0].board[0].has(Kw::STEALTH));
        assert_eq!(g.players[0].board[0].kw.count_bonus(), 6);
    }
}

#[test]
fn sylvar_repeats_for_board_goldens_including_itself_and_only_buffs_neighbors() {
    for gold in [false, true] {
        let mut g = game(373321);
        set_board(
            &mut g,
            0,
            &[
                form("BGS_004", true),
                form("BG32_235", gold),
                "BG23_353t",
                "BGS_004",
            ],
        );
        give(&mut g, 0, form("BGS_004", true));
        let before = stats(&g, 0);
        g.with_recruit(0, |c| {
            c.run_board_hook(0, |s| s.end_of_turn, 1, "sylvar turn")
        });
        let n = if gold { 12 } else { 4 };
        assert_eq!(stats(&g, 0)[0], (before[0].0 + n, before[0].1));
        assert_eq!(stats(&g, 0)[2], (before[2].0 + n, before[2].1));
        assert_eq!(stats(&g, 0)[1], before[1]);
        assert_eq!(stats(&g, 0)[3], before[3]);
    }
}

#[test]
fn tide_razor_gets_every_pirate_even_when_golden_summons_exceed_board_capacity() {
    for gold in [false, true] {
        let mut g = game(373322);
        set_board(&mut g, 0, &[form("BG34_Giant_328", gold)]);
        let pirate = cid("BGS_061");
        g.universe = vec![pirate];
        g.pool.put(pirate, 100);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        let n = if gold { 8 } else { 4 };
        assert_eq!(c.boards[0].len(), n.min(7));
        assert_eq!(c.g.players[0].hand.len(), n);
        assert!(c.g.players[0].hand.iter().all(|h| h.item.card() == pirate));
        assert_eq!(
            c.g.pool.get(pirate),
            100 - n as u16,
            "only permanent hand copies reserve the pool"
        );
    }
}

#[test]
fn bonker_rally_permanently_plays_two_or_four_gems_on_each_other_minion() {
    for gold in [false, true] {
        let mut g = game(373323);
        set_board(&mut g, 0, &[form("BG34_Giant_102", gold), "BGS_004"]);
        set_board(&mut g, 1, &["BG23_353t"]);
        g.players[1].board[0].set_stats(0, 1000);
        let before = stats(&g, 0);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        taverngym::combat::attack_now(&mut c, 0, source);
        drop(c);
        let n = if gold { 4 } else { 2 };
        assert_eq!(stats(&g, 0)[0], before[0]);
        assert_eq!(stats(&g, 0)[1], (before[1].0 + n, before[1].1 + n));
        assert_eq!(g.players[0].board[1].gems, n as u16);
    }
}
