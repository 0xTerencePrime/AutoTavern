//! Ghosts have combat-local global growth without becoming active players.
mod common;
use common::*;

fn ghost_ctx(g: &mut Game, mapped: bool) -> Ctx<'_> {
    let board = g.players[1].board.clone();
    let mut c = Ctx::new(g, [vec![], board], [Some(0), None], true);
    if mapped {
        c.ghost_of[1] = Some(1);
    }
    c
}

#[test]
fn goldrinn_growth_reaches_ghost_bodies_and_later_summons_only_in_this_fight() {
    let mut g = game(373510);
    g.players[1].stats.beast_atk = 7;
    g.players[1].stats.beast_hp = 9;
    set_board(&mut g, 1, &["BGS_018", "BG_EX1_534t"]);
    let saved = serde_json::to_value(&g.players[1]).unwrap();
    for _ in 0..2 {
        let mut c = ghost_ctx(&mut g, true);
        let wolf = c.boards[1][0].eid;
        c.destroy(wolf);
        c.resolve_deaths();
        assert_eq!((c.boards[1][0].atk, c.boards[1][0].max_hp), (14, 16));
        c.summon_card(1, 1, cid("BG_EX1_534t"), 1);
        assert_eq!((c.boards[1][1].atk, c.boards[1][1].max_hp), (14, 16));
        assert!(c.player_ref(1).is_none(), "no active player hooks");
        assert_eq!(serde_json::to_value(&c.g.players[1]).unwrap(), saved);
    }
}

#[test]
fn bare_ghost_preserves_opaque_prior_bonus_and_full_copy_while_new_tokens_use_known_growth() {
    let mut g = game(373511);
    set_board(&mut g, 1, &["BG_EX1_534t"]);
    let m = &mut g.players[1].board[0];
    m.add_stats(9, 11);
    m.pbonus_atk = 9;
    m.pbonus_hp = 11;
    let mut c = ghost_ctx(&mut g, false);
    c.bump_player_stat(1, |st| {
        st.beast_atk += 5;
        st.beast_hp += 5;
    });
    assert_eq!((c.boards[1][0].atk, c.boards[1][0].max_hp), (16, 18));
    let source = c.boards[1][0].clone();
    let copy = c.full_copy_for_summon(&source);
    c.summon(1, 1, copy);
    c.summon_card(1, 2, cid("BG_EX1_534t"), 1);
    c.bump_player_stat(1, |st| {
        st.beast_atk += 2;
        st.beast_hp += 2;
    });
    let bodies: Vec<_> = c.boards[1].iter().map(|m| (m.atk, m.max_hp)).collect();
    assert_eq!(bodies, [(18, 20), (18, 20), (9, 9)]);
    assert_eq!(c.g.players[1].stats.beast_atk, 0);
}

#[test]
fn automaton_new_summons_and_full_copies_update_ghost_global_history() {
    let mut g = game(373512);
    let mut c = ghost_ctx(&mut g, false);
    c.summon_card(1, 0, cid("BG_TTN_401"), 2);
    assert!(c.boards[1].iter().all(|m| (m.atk, m.max_hp) == (6, 6)));
    let source = c.boards[1][0].clone();
    let copy = c.full_copy_for_summon(&source);
    c.summon(1, 2, copy);
    assert!(c.boards[1].iter().all(|m| (m.atk, m.max_hp) == (9, 8)));
    assert_eq!(c.g.players[1].stats.automatons_summoned, 0);
}

#[test]
fn known_ghost_history_buffs_new_automata_and_knight_deaths_without_player_writes() {
    let mut g = game(373513);
    g.players[1].stats.automatons_summoned = 5;
    g.players[1].stats.eternal_knight_deaths = 3;
    set_board(&mut g, 1, &["BG25_008", "BG25_008"]);
    let mut c = ghost_ctx(&mut g, true);
    c.summon_card(1, 2, cid("BG_TTN_401"), 1);
    assert_eq!((c.boards[1][2].atk, c.boards[1][2].max_hp), (18, 14));
    let knight = c.boards[1][0].eid;
    c.destroy(knight);
    c.resolve_deaths();
    assert_eq!((c.boards[1][0].atk, c.boards[1][0].max_hp), (20, 10));
    c.summon_card(1, 2, cid("BG25_008"), 1);
    assert_eq!((c.boards[1][2].atk, c.boards[1][2].max_hp), (20, 10));
    assert_eq!(c.g.players[1].stats.automatons_summoned, 5);
    assert_eq!(c.g.players[1].stats.eternal_knight_deaths, 3);
}

#[test]
fn bare_existing_automata_keep_unknown_history_on_exact_copies() {
    let mut g = game(373514);
    set_board(&mut g, 1, &["BG_TTN_401"]);
    let m = &mut g.players[1].board[0];
    m.automaton_entered = true;
    m.add_stats(12, 8);
    m.pbonus_atk = 12;
    m.pbonus_hp = 8;
    let mut c = ghost_ctx(&mut g, false);
    c.summon_card(1, 1, cid("BG_TTN_401"), 1);
    assert_eq!((c.boards[1][0].atk, c.boards[1][0].max_hp), (18, 14));
    let source = c.boards[1][0].clone();
    let copy = c.full_copy_for_summon(&source);
    c.summon(1, 2, copy);
    let bodies: Vec<_> = c.boards[1].iter().map(|m| (m.atk, m.max_hp)).collect();
    assert_eq!(bodies, [(21, 16), (9, 8), (21, 16)]);
}

#[test]
fn ghost_minion_effects_read_discard_history_and_gem_growth_from_local_counters() {
    for golden in [false, true] {
        let mut g = game(373515);
        g.players[1].stats.cards_discarded = 3;
        g.players[1].stats.gem_atk = 4;
        g.players[1].stats.gem_hp = 6;
        let card = db().find_dbf(134609).unwrap();
        let card = if golden { db().golden_of(card) } else { card };
        let source = minion(&mut g, 1, &db().get(card).id);
        g.players[1].board.push(source);
        let mut c = ghost_ctx(&mut g, true);
        let target = c.new_minion(1, cid("BG36_112"));
        let atk = target.atk;
        let eid = target.eid;
        c.summon(1, 1, target);
        assert_eq!(
            c.minion(eid).unwrap().atk - atk,
            if golden { 24 } else { 12 }
        );
        c.summon_card(1, 2, cid("BG23_017"), 1);
        let champion = c.boards[1][2].eid;
        c.destroy(champion);
        c.resolve_deaths();
        assert_eq!(c.gem_stats(1), (6, 8));
        let before = (c.minion(eid).unwrap().atk, c.minion(eid).unwrap().max_hp);
        c.play_gem(1, eid);
        assert_eq!(
            (c.minion(eid).unwrap().atk, c.minion(eid).unwrap().max_hp),
            (before.0 + 6, before.1 + 8)
        );
        assert_eq!(
            (c.g.players[1].stats.gem_atk, c.g.players[1].stats.gem_hp),
            (4, 6)
        );
    }
}

#[test]
fn repeated_lobster_deathrattles_improve_ghost_effects_locally() {
    let mut g = game(373516);
    g.players[1].stats.lobster_bonus = 2;
    set_board(&mut g, 1, &["BG36_202", "BG_EX1_534t"]);
    let mut c = ghost_ctx(&mut g, true);
    let lobster = c.boards[1][0].eid;
    c.destroy(lobster);
    c.resolve_deaths();
    c.summon_card(1, 1, cid("BG36_202"), 1);
    let lobster = c.boards[1][1].eid;
    c.destroy(lobster);
    c.resolve_deaths();
    // The only friendly Beast receives +6/+3, then +8/+4.
    assert_eq!((c.boards[1][0].atk, c.boards[1][0].max_hp), (16, 9));
    assert_eq!(c.player_stats(1).unwrap().lobster_bonus, 4);
    assert_eq!(c.g.players[1].stats.lobster_bonus, 2);
}

#[test]
fn queued_body_uses_global_growth_gained_while_it_waited_for_room() {
    for ghost in [false, true] {
        let mut g = game(373517);
        set_board(&mut g, 1, &["BG23_353t"; 7]);
        let mut c = if ghost {
            ghost_ctx(&mut g, true)
        } else {
            combat_ctx(&mut g)
        };
        let queued = c.new_minion(1, cid("BG_EX1_534t"));
        c.when_space(1, taverngym::engine::SpaceReq::Minion(queued));
        c.bump_player_stat(1, |st| {
            st.beast_atk += 5;
            st.beast_hp += 5;
        });
        let victim = c.boards[1][0].eid;
        c.destroy(victim);
        c.resolve_deaths();
        let token = c.boards[1]
            .iter()
            .find(|m| m.card == cid("BG_EX1_534t"))
            .unwrap();
        assert_eq!((token.atk, token.max_hp), (7, 7), "ghost={ghost}");
        assert!(c.cs[1].waiting.is_empty());
    }
}
