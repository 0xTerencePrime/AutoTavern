//! Public 37.2 shared rules, including boundary cases that separate a hook
//! registration from correct state and event semantics.
mod common;
use common::*;
use taverngym::{combat, state::ShopSlot};

fn id(dbf: u32) -> &'static str {
    db().get(db().find_dbf(dbf).unwrap()).id.as_str()
}

#[test]
fn resilient_halves_only_the_direct_attack_with_rounding_up() {
    let mut g = game(372001);
    set_board(&mut g, 0, &[id(134521)]);
    set_board(&mut g, 1, &[id(134521), id(134521), id(134521)]);
    let mut c = combat_ctx(&mut g);
    for m in c.boards.iter_mut().flatten() {
        m.set_stats(5, 20);
    }
    c.boards[0][0].kw.set(Kw::CLEAVE);
    let a = c.boards[0][0].eid;
    let d = c.boards[1][1].eid;
    combat::do_attack(&mut c, 0, a, d);
    assert_eq!(
        c.boards[1].iter().map(|m| m.hp).collect::<Vec<_>>(),
        vec![15, 17, 15]
    );
    assert_eq!(c.boards[0][0].hp, 15); // retaliating damage is not "being attacked"
    c.damage(a, d, 5);
    assert_eq!(c.minion(d).unwrap().hp, 12); // effect damage remains unhalved
}

#[test]
fn resilient_keeps_shield_and_venom_rules_and_does_not_overflow() {
    let mut g = game(372002);
    set_board(&mut g, 0, &[id(134521)]);
    set_board(&mut g, 1, &[id(134521)]);
    let mut c = combat_ctx(&mut g);
    let (a, d) = (c.boards[0][0].eid, c.boards[1][0].eid);
    c.boards[0][0].set_stats(i32::MAX, i32::MAX);
    c.boards[1][0].set_stats(0, i32::MAX);
    c.give_kw(d, Kw::DIVINE_SHIELD);
    c.give_kw(a, Kw::VENOMOUS);
    combat::do_attack(&mut c, 0, a, d);
    assert_eq!(c.minion(d).unwrap().hp, i32::MAX);
    assert!(c.minion(a).unwrap().has(Kw::VENOMOUS));
    combat::do_attack(&mut c, 0, a, d);
    assert_eq!(c.minion(d).unwrap().hp, i32::MAX - (i32::MAX / 2 + 1));
    assert!(!c.minion(d).unwrap().alive());
}

#[test]
fn keyword_gains_ignore_repeats_count_each_new_keyword_and_latch_the_mission() {
    for (cookfire, rewards) in [(135872, 1), (135873, 2)] {
        let mut g = game(372003);
        set_board(&mut g, 0, &[id(cookfire), id(134521)]);
        let target = g.players[0].board[1].eid;
        g.with_recruit(0, |c| {
            c.give_kw(target, Kw::TAUNT.union(Kw::DIVINE_SHIELD));
            assert_eq!(c.boards[0][0].mission.unwrap().progress, 2);
            c.give_kw(target, Kw::TAUNT);
            assert_eq!(c.boards[0][0].mission.unwrap().progress, 2);
            c.give_kw_temp(target, Kw::REBORN);
            c.give_kw_perm(0, target, Kw::REBORN); // lifetime promotion is not a new keyword
            assert_eq!(c.boards[0][0].mission.unwrap().progress, 3);
            for _ in 0..5 {
                c.minion_mut(target).unwrap().remove(Kw::TAUNT);
                c.give_kw(target, Kw::TAUNT);
            }
        });
        assert!(g.players[0].board[0].mission.unwrap().completed);
        assert_eq!(g.players[0].hand.len(), rewards);
        assert!(
            g.players[0]
                .hand
                .iter()
                .all(|h| h.item.card() == cid("BG26_175"))
        );
        let mut loaded: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        loaded.check_loaded().unwrap();
        loaded.with_recruit(0, |c| c.give_kw(target, Kw::WINDFURY));
        assert_eq!(loaded.players[0].hand.len(), rewards);
    }
}

#[test]
fn combat_mission_progress_is_kept_once_without_mirror_events() {
    let mut g = game(372004);
    set_board(&mut g, 0, &[id(135872), id(134521)]);
    {
        let mut c = combat_ctx(&mut g);
        let target = c.boards[0][1].eid;
        c.give_kw_perm(0, target, Kw::TAUNT);
        assert_eq!(c.boards[0][0].mission.unwrap().progress, 1);
    }
    assert_eq!(g.players[0].board[0].mission.unwrap().progress, 1);
    assert!(g.players[0].board[1].has(Kw::TAUNT));
}

#[test]
fn cannoneer_keeps_seven_attack_threshold_for_gold_and_rewards_only_once() {
    for (card, reward) in [(136262, 1), (136263, 2)] {
        let mut g = game(372005);
        set_board(&mut g, 0, &[id(card), "BG26_ICC_901"]);
        let eid = g.players[0].board[0].eid;
        g.with_recruit(0, |c| c.set_stats(eid, 6, 20));
        g.apply(0, Action::EndTurn).unwrap();
        assert_eq!(g.players[0].max_gold_bonus, 0);
        g.start_turn();
        g.with_recruit(0, |c| c.set_stats(eid, 7, 20));
        g.apply(0, Action::EndTurn).unwrap();
        assert_eq!(g.players[0].max_gold_bonus, reward);
        g.start_turn();
        g.apply(0, Action::EndTurn).unwrap();
        assert_eq!(g.players[0].max_gold_bonus, reward);
    }
}

#[test]
fn banker_discounts_minions_and_spells_and_buy_uses_the_displayed_quote() {
    let mut g = game(372006);
    set_board(&mut g, 0, &[id(135703), id(134577)]);
    g.players[0].shop.clear();
    let m = minion(&mut g, 0, id(136260));
    g.players[0]
        .shop
        .push(ShopSlot::new(m.eid, Item::Minion(m)));
    let spell = db().find_dbf(135226).unwrap();
    let sid = g.alloc_eid();
    g.players[0]
        .shop
        .push(ShopSlot::new(sid, Item::spell(spell)));
    g.players[0].gold = 10;
    assert_eq!(g.slot_price(0, 0).unwrap().0, 2);
    assert_eq!(g.slot_price(0, 1).unwrap().0, 3);
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].gold, 9);
    assert_eq!(g.slot_price(0, 0).unwrap().0, 1);
    assert_eq!(g.slot_price(0, 1).unwrap().0, 2);
    g.apply(0, Action::Buy(1)).unwrap();
    assert_eq!(g.players[0].gold, 7);
    assert_eq!(g.players[0].board[0].atk, 9); // low-price spell also triggers Freedom Fighter
    let saved = serde_json::to_string(&g).unwrap();
    let restored: Game = serde_json::from_str(&saved).unwrap();
    assert_eq!(restored.slot_price(0, 0).unwrap().0, 1);
}

#[test]
fn invocation_stats_persist_but_its_keyword_expires_without_erasing_permanent_grants() {
    let mut g = game(372007);
    set_board(&mut g, 0, &["BG26_175", id(134521)]);
    let elemental = g.players[0].board[0].eid;
    let other = g.players[0].board[1].eid;
    g.with_recruit(0, |c| {
        c.cast_spell(0, db().find_dbf(135223).unwrap(), 0, elemental, 0);
        c.cast_spell(0, db().find_dbf(135223).unwrap(), 0, other, 0);
        assert!(c.minion(elemental).unwrap().has(Kw::TAUNT));
        assert!(!c.minion(other).unwrap().has(Kw::TAUNT));
        assert!(c.minion(elemental).unwrap().temp_kw.has(Kw::TAUNT));
        c.cast_spell(0, db().find_dbf(135225).unwrap(), 0, elemental, 0);
        assert!(c.minion(elemental).unwrap().temp_kw.has(Kw::WINDFURY));
        c.give_kw(elemental, Kw::TAUNT);
        assert!(!c.minion(elemental).unwrap().temp_kw.has(Kw::TAUNT));
    });
    let stats = (g.players[0].board[0].atk, g.players[0].board[1].atk);
    g.start_turn();
    assert_eq!(
        (g.players[0].board[0].atk, g.players[0].board[1].atk),
        stats
    );
    assert!(g.players[0].board[0].has(Kw::TAUNT));
    assert!(!g.players[0].board[0].has(Kw::WINDFURY));
}

#[test]
fn deity_threshold_is_per_player_and_spawn_uses_the_last_aberration_position() {
    for needed in [3, 4] {
        let mut g = game(372009);
        // Reuse a known body to test the shared rule. This is not a fabricated
        // implementation of N'Zoth, whose full public definition is still missing.
        let deity = g.players[0].deity.as_mut().unwrap();
        deity.card = cid("BGFYM_000");
        deity.awaken_after = Some(needed);
        set_board(&mut g, 0, &["BG36_098", id(134521), id(134521)]);
        let mut c = combat_ctx(&mut g);
        c.cs[0].aberration_deaths = needed - 1;
        let victim = c.boards[0][0].eid;
        c.destroy(victim);
        c.resolve_deaths();
        assert_eq!(c.boards[0][0].card, cid("BGFYM_000"));
        assert_eq!(c.cstats[0].deity_wakes, 1);
        c.resolve_deaths();
        assert_eq!(c.cstats[0].deity_wakes, 1);
    }
}

#[test]
fn golden_mission_uses_the_existing_unfinished_progress_convention() {
    let mut g = game(372010);
    let mut m = minion(&mut g, 0, id(135872));
    m.mission.as_mut().unwrap().progress = 3;
    taverngym::content::make_golden(&mut m);
    assert!(m.golden);
    assert_eq!(m.mission.unwrap().progress, 3);
    assert!(!m.mission.unwrap().completed);
}

#[test]
fn rotated_stealth_does_not_count_as_bonus_but_is_still_retained_by_tarecgosa() {
    assert_eq!(Kw::STEALTH.count_bonus(), 0);
    assert_eq!(Kw::RESILIENT.count_bonus(), 1);
    let mut g = game(372011);
    set_board(&mut g, 0, &["BG21_015", id(135872)]);
    let eid = g.players[0].board[0].eid;
    {
        let mut c = combat_ctx(&mut g);
        c.give_kw(eid, Kw::STEALTH);
        assert_eq!(c.boards[0][1].mission.unwrap().progress, 0);
        c.give_kw(eid, Kw::RESILIENT);
        assert_eq!(c.boards[0][1].mission.unwrap().progress, 1);
    }
    assert!(g.players[0].board[0].has(Kw::STEALTH));
    assert!(g.players[0].board[0].has(Kw::RESILIENT));
}

#[test]
fn magnetic_keywords_emit_once_and_initial_printed_keywords_do_not() {
    let mut g = game(372012);
    set_board(&mut g, 0, &[id(135872), "BG36_345"]);
    // Use a plain host with Mech type so an Annoy-o-Module can be magnetized.
    g.players[0].board[1].races = Races::MECH;
    g.players[0].board[1].kw = Kw::NONE;
    give(&mut g, 0, "BG_BOT_911");
    assert_eq!(g.players[0].board[0].mission.unwrap().progress, 0);
    let hand = g.players[0].hand.len() - 1;
    g.apply(0, Action::Magnetize { hand, board: 1 }).unwrap();
    assert_eq!(g.players[0].board[0].mission.unwrap().progress, 2); // Taunt + Divine Shield
}

#[test]
fn mission_observation_and_debug_state_expose_progress_without_other_players_hands() {
    use taverngym::obs::{GLOBAL_F, MISSION_OFFSET, N_QUESTS, PENDING_KINDS, QUEST_F};
    let mut g = game(372013);
    set_board(&mut g, 0, &[id(135872), id(134521)]);
    let target = g.players[0].board[1].eid;
    g.with_recruit(0, |c| c.give_kw(target, Kw::TAUNT));
    give(&mut g, 1, id(135873));
    let obs = taverngym::obs::observe(&g, 0);
    let board = GLOBAL_F + N_QUESTS * QUEST_F + PENDING_KINDS;
    assert_eq!(obs.floats[board + MISSION_OFFSET], 1.0 / 8.0);
    assert_eq!(obs.floats[board + MISSION_OFFSET + 1], 0.0);
    let view = taverngym::debug::minion_json(&g.players[0].board[0]);
    assert_eq!(view["mission"]["progress"], 1);
    assert_eq!(view["mission"]["goal"], 8);
    g.players[1].hand.clear();
    give(&mut g, 1, id(134521));
    assert_eq!(obs.cards, taverngym::obs::observe(&g, 0).cards);
    assert_eq!(obs.floats, taverngym::obs::observe(&g, 0).floats);
}

#[test]
fn entity_discounts_survive_freezing_but_not_refresh_and_zero_cost_is_legal() {
    use taverngym::actions::{N_BOARD, N_HAND};
    use taverngym::obs::{GLOBAL_F, ITEM_F, MINION_F, N_QUESTS, PENDING_KINDS, QUEST_F};
    let mut g = game(372014);
    g.players[0].shop.clear();
    let m = minion(&mut g, 0, id(136260));
    let eid = m.eid;
    g.players[0].shop.push(ShopSlot::new(eid, Item::Minion(m)));
    g.with_recruit(0, |c| c.discount_tavern(0, 10));
    g.apply(0, Action::Freeze).unwrap();
    g.start_turn();
    let i = g.players[0].shop.iter().position(|s| s.sid == eid).unwrap();
    g.players[0].gold = 0;
    assert_eq!(g.slot_price(0, i).unwrap().0, 0);
    assert!(g.legal_mask(0)[Action::Buy(i).encode()]);
    let shop = GLOBAL_F + N_QUESTS * QUEST_F + PENDING_KINDS + N_BOARD * MINION_F + N_HAND * ITEM_F;
    assert_eq!(
        taverngym::obs::observe(&g, 0).floats[shop + i * ITEM_F + 2],
        0.0
    );
    g.apply(0, Action::Buy(i)).unwrap();
    assert_eq!(g.players[0].gold, 0);
    g.players[0].gold = 10;
    g.with_recruit(0, |c| c.discount_tavern(0, 10));
    g.apply(0, Action::Refresh).unwrap();
    assert!(
        g.players[0]
            .shop
            .iter()
            .all(|s| s.discount == 0 && s.sid != eid)
    );
}

#[test]
fn command_gives_all_four_invocations_and_each_uses_spell_bonuses() {
    let mut g = game(372015);
    set_board(&mut g, 0, &["BG26_175"]);
    g.players[0].stats.spell_atk = 2;
    g.players[0].stats.spell_hp = 3;
    g.with_recruit(0, |c| {
        c.cast_spell(0, db().find_dbf(135226).unwrap(), 0, 0, 0)
    });
    let got: Vec<_> = g.players[0]
        .hand
        .iter()
        .map(|h| db().get(h.item.card()).dbf)
        .collect();
    assert_eq!(got, [135223, 135224, 135225, 135222]);
    for (spell, stats, kw) in [
        (135223, 3, Kw::TAUNT),
        (135224, 4, Kw::REBORN),
        (135225, 5, Kw::WINDFURY),
        (135222, 6, Kw::DIVINE_SHIELD),
    ] {
        let before = (g.players[0].board[0].atk, g.players[0].board[0].hp);
        let target = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            c.cast_spell(0, db().find_dbf(spell).unwrap(), 0, target, 0)
        });
        let m = &g.players[0].board[0];
        assert_eq!((m.atk, m.hp), (before.0 + stats + 2, before.1 + stats + 3));
        assert!(m.has(kw));
    }
}

#[test]
fn geopriestess_casts_two_or_four_blood_gems_per_new_keyword_on_every_friendly() {
    for (priest, gems) in [(134579, 2), (134580, 4)] {
        let mut g = game(372016);
        set_board(&mut g, 0, &[id(priest), id(134521)]);
        let before = stats(&g, 0);
        let target = g.players[0].board[1].eid;
        g.with_recruit(0, |c| {
            c.give_kw(target, Kw::TAUNT.union(Kw::DIVINE_SHIELD));
            c.give_kw(target, Kw::TAUNT);
        });
        for (i, (atk, hp)) in stats(&g, 0).into_iter().enumerate() {
            assert_eq!((atk, hp), (before[i].0 + 2 * gems, before[i].1 + 2 * gems));
        }
    }
}
