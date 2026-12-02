//! Historical stat spells that were gaps (they are outside the Season 15 pool): the five with an
//! unambiguous text (and Murky's Fish, per the maintainer) now work, and so do the three that need lasting effects
//! (Guzzle the Goop, Gruul Rules, Back to Back). Their timing details follow the card text and are
//! not confirmed against the client.
mod common;
use common::*;

fn tier_of(g: &Game) -> i32 {
    i32::from(g.players[0].tier)
}

#[test]
fn lantern_light_gives_stats_equal_to_the_tier() {
    let mut g = game(380001);
    set_board(&mut g, 0, &["BG36_345"]);
    g.players[0].tier = 3;
    let before = stats(&g, 0)[0];
    give(&mut g, 0, "BG28_885");
    cast_on(&mut g, 0, 0);
    let k = tier_of(&g);
    assert_eq!(stats(&g, 0)[0], (before.0 + k, before.1 + k));
}

#[test]
fn the_bouncer_gives_six_six_and_taunt() {
    let mut g = game(380002);
    set_board(&mut g, 0, &["BG36_345"]);
    let before = stats(&g, 0)[0];
    give(&mut g, 0, "BG34_Treasure_906");
    cast_on(&mut g, 0, 0);
    assert_eq!(stats(&g, 0)[0], (before.0 + 6, before.1 + 6));
    assert!(g.players[0].board[0].has(Kw::TAUNT));
}

#[test]
fn nimble_wingbeat_gives_a_dragon_eight_health_and_windfury() {
    let mut g = game(380003);
    set_board(&mut g, 0, &["BG26_963"]); // Electric Synthesizer, a Dragon
    let before = stats(&g, 0)[0];
    give(&mut g, 0, "BG33_248");
    cast_on(&mut g, 0, 0);
    assert_eq!(stats(&g, 0)[0], (before.0, before.1 + 8));
    assert!(g.players[0].board[0].has(Kw::WINDFURY));
}

#[test]
fn align_the_elements_buffs_only_elementals_in_the_tavern() {
    let mut g = game(380004);
    g.players[0].shop.clear();
    let elemental = minion(&mut g, 0, "BG34_950"); // Stone Age Slab, an Elemental
    let other = minion(&mut g, 0, "BG36_345");
    let (e0, o0) = ((elemental.atk, elemental.hp), (other.atk, other.hp));
    for m in [elemental, other] {
        g.players[0]
            .shop
            .push(taverngym::state::ShopSlot::new(m.eid, Item::Minion(m)));
    }
    give(&mut g, 0, "BG32_814");
    play_last(&mut g, 0);
    let now: Vec<_> = g.players[0]
        .shop
        .iter()
        .filter_map(|s| s.item.as_minion())
        .map(|m| (m.atk, m.hp))
        .collect();
    assert_eq!(now, vec![(e0.0 + 3, e0.1 + 3), o0]);
}

#[test]
fn mounting_avalanche_sells_a_minion_and_gives_its_stats_to_the_left_most_elemental() {
    let mut g = game(380005);
    set_board(&mut g, 0, &["BG34_950", "BG36_345"]); // an Elemental, then another minion
    g.players[0].board[1].set_stats(4, 6);
    let elemental_before = stats(&g, 0)[0];
    let gold = g.players[0].gold;
    give(&mut g, 0, "BG33_899");
    cast_on(&mut g, 0, 1);
    assert_eq!(g.players[0].board.len(), 1, "the target was sold");
    assert_eq!(
        stats(&g, 0)[0],
        (elemental_before.0 + 4, elemental_before.1 + 6)
    );
    assert_eq!(g.players[0].gold, gold + 1, "selling gives gold");
}

#[test]
fn haunted_carapace_gives_every_minion_three_one_until_next_turn() {
    let mut g = game(380006);
    set_board(&mut g, 0, &["BG36_345", "BG34_950"]);
    let before = stats(&g, 0);
    give(&mut g, 0, "BG33_112");
    play_last(&mut g, 0);
    let now = stats(&g, 0);
    for (n, b) in now.iter().zip(&before) {
        assert_eq!(*n, (b.0 + 3, b.1 + 1));
    }
    end_turn_all(&mut g);
    assert_eq!(stats(&g, 0), before, "gone with the next turn");
}

#[test]
fn murkys_fish_gives_a_murloc_plus_one_once_per_murloc_you_control() {
    let mut g = game(380007);
    // Three Murlocs on the board, plus another minion.
    set_board(&mut g, 0, &["BG31_149", "BG31_149", "BG31_149", "BG36_345"]);
    let murlocs = g.players[0]
        .board
        .iter()
        .filter(|m| m.races.intersects(taverngym::types::Races::MURLOC))
        .count() as i32;
    assert!(murlocs >= 1, "the fixture has Murlocs");
    let before = stats(&g, 0)[0];
    give(&mut g, 0, "BG33_898");
    cast_on(&mut g, 0, 0);
    assert_eq!(stats(&g, 0)[0], (before.0 + murlocs, before.1 + murlocs));
}

#[test]
fn guzzle_the_goop_gives_dragons_four_attack_at_the_end_of_three_turns() {
    let mut g = game(380008);
    set_board(&mut g, 0, &["BG26_963", "BG36_345"]); // a Dragon and another minion
    let (dragon, other) = (stats(&g, 0)[0], stats(&g, 0)[1]);
    give(&mut g, 0, "BG28_602");
    play_last(&mut g, 0);
    for turn in 1..=3 {
        end_turn_all(&mut g);
        assert_eq!(
            stats(&g, 0)[0].0,
            dragon.0 + 4 * turn,
            "after end of turn {turn}"
        );
    }
    end_turn_all(&mut g);
    assert_eq!(stats(&g, 0)[0].0, dragon.0 + 12, "it lasts 3 turns");
    assert_eq!(stats(&g, 0)[1], other, "only Dragons");
}

#[test]
fn gruul_rules_makes_a_minion_gain_two_two_every_end_of_turn_and_stacks() {
    let mut g = game(380009);
    set_board(&mut g, 0, &["BG36_345", "BG34_950"]);
    let before = stats(&g, 0);
    give(&mut g, 0, "BG34_Treasure_901");
    cast_on(&mut g, 0, 0);
    end_turn_all(&mut g);
    assert_eq!(stats(&g, 0)[0], (before[0].0 + 2, before[0].1 + 2));
    assert_eq!(stats(&g, 0)[1], before[1], "only the chosen minion");
    give(&mut g, 0, "BG34_Treasure_901");
    cast_on(&mut g, 0, 0);
    end_turn_all(&mut g);
    assert_eq!(
        stats(&g, 0)[0],
        (before[0].0 + 2 + 4, before[0].1 + 2 + 4),
        "two casts, +4/+4"
    );
}

#[test]
fn back_to_back_gives_four_four_more_with_every_cast() {
    let mut g = game(380010);
    set_board(&mut g, 0, &["BG36_345"]);
    let mut expected = stats(&g, 0)[0];
    for cast in 0..3 {
        give(&mut g, 0, "BG35_952");
        cast_on(&mut g, 0, 0);
        let k = 4 + 4 * cast;
        expected = (expected.0 + k, expected.1 + k);
        assert_eq!(stats(&g, 0)[0], expected, "cast {}", cast + 1);
    }
}
