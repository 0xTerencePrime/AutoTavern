//! Announcement-listed waiting effects: registration and shared copy lifetime.
mod common;
use common::*;

#[test]
fn every_affected_trinket_definition_has_its_behavior_registered() {
    let missing: Vec<_> = [
        "BG30_MagicItem_822",
        "BG30_MagicItem_822t2",
        "BG32_MagicItem_960",
        "BG30_MagicItem_303",
        "BG30_MagicItem_440",
    ]
    .into_iter()
    .filter(|id| taverngym::script::script(cid(id)).is_none())
    .collect();
    assert!(missing.is_empty(), "missing affected scripts: {missing:?}");
}

#[test]
fn highest_stat_combat_copy_is_a_new_automaton_summon_without_pool_debit() {
    let mut g = game(373401);
    set_board(&mut g, 0, &["BG_TTN_401"]);
    g.with_recruit(0, |c| {
        let old = c.boards[0].remove(0);
        c.summon(0, 0, old);
    });
    assert_eq!(g.players[0].stats.automatons_summoned, 1);
    // The original clone path cleared pool_copies but left mixed provenance.
    // A non-empty fixture makes this assertion detect that old behavior.
    g.players[0].board[0].pool_parts = vec![(cid("BG_TTN_401"), 1)];
    let mut c = combat_ctx(&mut g);
    c.when_space(
        0,
        taverngym::engine::SpaceReq::CopyHighest { by_health: false },
    );
    assert_eq!(c.g.players[0].stats.automatons_summoned, 2);
    assert_eq!(c.boards[0][1].pool_copies, 0);
    assert!(c.boards[0][1].pool_parts.is_empty());
}

#[test]
fn lantern_uses_reset_each_combat_ignore_enemy_and_recruit_summons_and_wait_for_space() {
    let mut g = game(373403);
    let lantern = cid("BG30_MagicItem_822");
    g.players[0].trinkets.push(lantern);
    g.with_recruit(0, |c| {
        c.summon_card(0, 0, cid("BG23_353t"), 1);
    });
    assert_eq!(g.players[0].board.len(), 1, "no recruit duplication");
    set_board(&mut g, 0, &["BG23_353t"; 6]);
    for _ in 0..2 {
        let mut c = combat_ctx(&mut g);
        c.summon_card(1, 0, cid("BG23_353t"), 1);
        assert_eq!(c.combat_data(0, lantern), 0);
        c.summon_card(0, 6, cid("BG_GVG_085"), 1);
        assert_eq!(c.boards[0].len(), 7);
        assert_eq!(c.cs[0].waiting.len(), 1);
        let eid = c.boards[0][0].eid;
        c.destroy(eid);
        c.resolve_deaths();
        assert_eq!(
            c.boards[0]
                .iter()
                .filter(|m| m.card == cid("BG_GVG_085"))
                .count(),
            2
        );
        assert_eq!(c.combat_data(0, lantern), 1);
        assert!(c.cs[0].waiting.is_empty());
    }
}

#[test]
fn waiting_summons_cannot_steal_slots_from_deathrattles_or_reborn() {
    let mut g = game(373404);
    set_board(
        &mut g,
        0,
        &[
            "BG23_353t",
            "BG23_353t",
            "BG23_353t",
            "BG23_353t",
            "BG23_353t",
            "BG23_353t",
            "BG19_010",
        ],
    );
    g.players[0].board[6].give(Kw::REBORN);
    let mut c = combat_ctx(&mut g);
    let queued = c.new_minion(0, cid("BG_TTN_401"));
    c.when_space(0, taverngym::engine::SpaceReq::Minion(queued));
    // Free two slots: Rat's Deathrattle and Reborn consume them before the queue.
    for i in [0, 6] {
        let eid = c.boards[0][i].eid;
        c.destroy(eid);
    }
    c.resolve_deaths();
    assert_eq!(c.boards[0].len(), 7);
    assert_eq!(c.cs[0].waiting.len(), 1);
    assert!(c.boards[0].iter().any(|m| m.card == cid("BG19_010t")));
    assert!(
        c.boards[0]
            .iter()
            .any(|m| m.card == cid("BG19_010") && m.hp == 1)
    );
    let eid = c.boards[0]
        .iter()
        .find(|m| m.card == cid("BG23_353t"))
        .unwrap()
        .eid;
    c.destroy(eid);
    c.resolve_deaths();
    assert_eq!(
        c.boards[0]
            .iter()
            .filter(|m| m.card == cid("BG_TTN_401"))
            .count(),
        1
    );
    assert!(c.cs[0].waiting.is_empty());
}

#[test]
fn teron_resummoned_automaton_counts_as_a_fresh_successful_summon() {
    let mut g = game(373405);
    g.with_recruit(0, |c| {
        c.summon_card(0, 0, cid("BG_TTN_401"), 1);
    });
    g.players[0].set_hero_power(0, cid("BG25_HERO_103p"));
    g.players[0].powers[0].counter = g.players[0].board[0].eid as i32;
    let before = g.players[0].stats.automatons_summoned;
    fight(&mut g);
    assert_eq!(g.players[0].stats.automatons_summoned, before + 1);
}

#[test]
fn post_opening_import_keeps_supplied_combat_uses_but_a_new_battle_resets_them() {
    for after_opening in [true, false] {
        let mut g = game(373501);
        set_board(&mut g, 0, &["BG34_Giant_069"]);
        set_board(&mut g, 1, &["BG23_353t"]);
        for p in 0..2 {
            g.players[p].board[0].set_stats(1, 100);
        }
        g.players[0].board[0].counter = 3;
        g.cfg.max_combat_attacks = 1;
        let before = g.players[0].stats.gem_atk;
        if after_opening {
            g.simulate_combat_after_start(0, Some(1), None, 0);
        } else {
            g.simulate_combat(0, Some(1), None);
        }
        assert_eq!(
            g.players[0].stats.gem_atk - before,
            if after_opening { 0 } else { 1 },
            "the post-opening import must retain the supplied three used Piper charges"
        );
    }
}
