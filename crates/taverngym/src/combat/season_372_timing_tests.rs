//! E37: effects listed by the official 37.2 opening-order change.
use super::*;
use crate::cards::cid;
use crate::state::{DeathrattleEffect, DeathrattleGrant};

fn game() -> Game {
    let mut g = Game::new(373402, crate::RulesConfig::default());
    g.cfg.triple_copies = 99;
    g.turn = 7;
    g
}
fn board(g: &mut Game, ids: &[&str]) {
    g.players[0].board = ids
        .iter()
        .map(|id| Minion::new(g.alloc_eid(), cid(id)))
        .collect();
}
fn arena(g: &mut Game) -> Ctx<'_> {
    let boards = [g.players[0].board.clone(), g.players[1].board.clone()];
    Ctx::new(g, boards, [Some(0), Some(1)], true)
}
fn body(c: &Ctx, id: &str) -> Vec<(i32, i32)> {
    c.boards[0]
        .iter()
        .filter(|m| m.card == cid(id))
        .map(|m| (m.atk, m.hp))
        .collect()
}

#[test]
fn all_four_passive_or_owed_hero_waiters_follow_board_opening_effects() {
    for power in [
        "BG22_HERO_000p_Alt",
        "BG22_HERO_002p",
        "BG23_HERO_201p",
        "BG22_HERO_003p",
    ] {
        let mut g = game();
        board(&mut g, &["BG36_245"]);
        g.players[0].set_hero_power(0, cid(power));
        if power == "BG22_HERO_000p_Alt" {
            let mut m = Minion::new(g.alloc_eid(), cid("BG23_353t"));
            m.set_stats(7, 9);
            g.players[0].owed.push((cid(power), m, true));
        }
        if power == "BG23_HERO_201p" {
            g.players[0].powers[0].counter = 3;
        }
        let mut c = arena(&mut g);
        run(&mut c, true);
        match power {
            "BG22_HERO_000p_Alt" => {
                assert_eq!(body(&c, "BG23_353t"), vec![(7, 9)]);
                assert!(c.g.players[0].owed.is_empty());
            }
            "BG23_HERO_201p" => assert_eq!(body(&c, "BG23_HERO_201pt"), vec![(5, 5)]),
            // A prematurely copied Arcanist would also run its opening spells.
            _ => assert_eq!(body(&c, "BG36_245"), vec![(4, 6), (4, 6)]),
        }
        assert!(c.cs[0].waiting.is_empty());
    }
}

#[test]
fn teron_exact_copy_misses_later_board_opening_buffs() {
    let mut g = game();
    board(&mut g, &["BG23_353t", "BG36_245"]);
    g.players[0].board[0].set_stats(7, 9);
    let eid = g.players[0].board[0].eid;
    g.players[0].set_hero_power(0, cid("BG25_HERO_103p"));
    g.players[0].powers[0].counter = eid as i32;
    let mut c = arena(&mut g);
    run(&mut c, true);
    assert_eq!(body(&c, "BG23_353t"), vec![(7, 9)]);
    assert_eq!(body(&c, "BG36_245"), vec![(4, 6)]);
    assert!(c.boards[0].iter().all(|m| m.eid != eid));
}

#[test]
fn automaton_portrait_summons_once_after_opening_and_counts_the_new_entity() {
    let mut g = game();
    board(&mut g, &["BG36_245"]);
    g.players[0].trinkets.push(cid("BG30_MagicItem_303"));
    let mut c = arena(&mut g);
    run(&mut c, true);
    assert_eq!(body(&c, "BG_TTN_401"), vec![(3, 4)]);
    assert_eq!(c.g.players[0].stats.automatons_summoned, 1);
    c.flush_waiting();
    assert_eq!(body(&c, "BG_TTN_401").len(), 1);
}

#[test]
fn sungill_selects_health_excludes_locked_and_keeps_hand_buff_while_waiting() {
    for full in [false, true] {
        let mut g = game();
        board(
            &mut g,
            if full {
                &[
                    "BG36_245",
                    "BG23_353t",
                    "BG23_353t",
                    "BG23_353t",
                    "BG23_353t",
                    "BG23_353t",
                    "BG23_353t",
                ]
            } else {
                &["BG36_245"]
            },
        );
        g.players[0].trinkets.push(cid("BG32_MagicItem_960"));
        g.with_recruit(0, |c| {
            for _ in 0..3 {
                c.give_card(0, cid("BG23_353t"));
            }
        });
        for (h, (a, b)) in g.players[0]
            .hand
            .iter_mut()
            .zip([(100, 2), (1, 10), (100, 50)])
        {
            h.item.as_minion_mut().unwrap().set_stats(a, b);
        }
        g.players[0].hand[2].locked = 1;
        let hid = g.players[0].hand[1].hid;
        let mut c = arena(&mut g);
        run(&mut c, true);
        let m = c.g.players[0].hand[1].item.as_minion().unwrap();
        assert_eq!((m.atk, m.hp), (5, 14));
        assert_eq!(c.g.players[0].hand.len(), 3);
        if full {
            assert!(c.cs[0].from_hand.is_empty());
            let kill = c.boards[0][1].eid;
            c.destroy(kill);
            c.resolve_deaths();
        }
        assert_eq!(c.cs[0].from_hand, vec![hid]);
        assert_eq!(
            c.boards[0]
                .iter()
                .filter(|m| (m.atk, m.hp) == (5, 14))
                .count(),
            1
        );
        assert!(c.cs[0].waiting.is_empty());
    }
}

#[test]
fn beetles_do_not_receive_arcanist_opening_spells_and_spend_only_summoned_stacks() {
    let mut g = game();
    board(&mut g, &["BG36_245"]);
    g.with_recruit(0, |c| c.add_player_effect(0, cid("BG28_603"), 2));
    let mut c = arena(&mut g);
    run(&mut c, true);
    assert_eq!(body(&c, "BG28_603t"), vec![(2, 2), (2, 2)]);
    assert!(
        c.boards[0]
            .iter()
            .filter(|m| m.card == cid("BG28_603t"))
            .all(|m| m.has(Kw::TAUNT))
    );
    assert!(c.g.players[0].effects.is_empty());
}

#[test]
fn both_lantern_definitions_copy_first_opening_summon_after_remaining_opening_buffs() {
    for (id, n) in [("BG30_MagicItem_822", 1), ("BG30_MagicItem_822t2", 2)] {
        let mut g = game();
        board(&mut g, &["BG19_010", "BG36_245"]);
        // Herald Sticker triggers Rat's Deathrattle without destroying the Rat.
        g.players[0].trinkets = vec![cid(id), cid("BG32_MagicItem_306")];
        let mut c = arena(&mut g);
        run(&mut c, true);
        let stats = body(&c, "BG19_010t");
        assert_eq!(stats.iter().filter(|s| **s == (4, 5)).count(), 1);
        assert_eq!(stats.iter().filter(|s| **s == (2, 3)).count(), n);
        assert_eq!(c.combat_data(0, cid(id)), 1);
        // A later summon must not repeat this combat's first-summon effect.
        c.summon_card(0, c.boards[0].len(), cid("BG23_353t"), 1);
        assert_eq!(body(&c, "BG19_010t").len(), n + 1);
    }
}

#[test]
fn boom_controller_keeps_enchantments_but_waits_until_teron_and_board_opening_settle() {
    let mut g = game();
    board(&mut g, &["BG_GVG_085", "BG36_245"]);
    g.players[0].trinkets.push(cid("BG30_MagicItem_440"));
    let m = &mut g.players[0].board[0];
    m.set_stats(7, 9);
    m.give(Kw::RESILIENT);
    m.deathrattle_grants.push(DeathrattleGrant {
        source: cid("BG_GVG_085"),
        effect: DeathrattleEffect::SummonCard {
            card: cid("BG23_353t"),
            copies: 1,
        },
        expires_on_turn: None,
    });
    let eid = m.eid;
    g.players[0].set_hero_power(0, cid("BG25_HERO_103p"));
    g.players[0].powers[0].counter = eid as i32;
    let mut c = arena(&mut g);
    run(&mut c, true);
    assert_eq!(body(&c, "BG_GVG_085"), vec![(7, 9), (7, 9)]);
    assert_eq!(body(&c, "BG23_353t"), vec![(8, 8)]);
    for m in c.boards[0].iter().filter(|m| m.card == cid("BG_GVG_085")) {
        assert!(m.has(Kw::RESILIENT));
        assert_eq!(m.deathrattle_grants.len(), 1);
        assert_eq!(m.pool_copies, 0);
        assert!(m.pool_parts.is_empty());
    }
    let eid = c.boards[0]
        .iter()
        .find(|m| m.card == cid("BG_GVG_085"))
        .unwrap()
        .eid;
    c.destroy(eid);
    c.resolve_deaths();
    assert_eq!(body(&c, "BG_GVG_085").len(), 1, "first Mech only");
    assert_eq!(c.combat_data(0, cid("BG30_MagicItem_440")), 1);
}

#[test]
fn stable_amalgamation_waits_for_opening_boundary_even_when_avenge_is_ready() {
    let mut g = game();
    board(&mut g, &["BG36_245", "BG23_353t"]);
    g.players[0].rewards.push(cid("BG28_Reward_518"));
    let mut c = arena(&mut g);
    c.start_of_combat_pending = true;
    // Six prior deaths plus a real seventh death inside the opening stage.
    c.set_card_data(0, cid("BG28_Reward_518"), 6);
    let eid = c.boards[0][1].eid;
    c.destroy(eid);
    c.resolve_deaths();
    assert!(body(&c, "BG28_Reward_518t").is_empty());
    c.run_board_hook(0, |s| s.start_of_combat, 1, "remaining opening minions");
    c.start_of_combat_pending = false;
    c.flush_waiting();
    assert_eq!(body(&c, "BG28_Reward_518t"), vec![(50, 50)]);
}
