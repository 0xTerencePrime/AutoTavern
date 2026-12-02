//! A copied Deathrattle owns its improvement/remembered parameters, not its host's.
mod common;
use common::*;
use taverngym::state::{DeathrattleEffect, DeathrattleGrant};

fn card(dbf: u32) -> CardId {
    db().find_dbf(dbf).unwrap()
}
fn form(card: CardId, golden: bool) -> &'static str {
    db().get(if golden { db().golden_of(card) } else { card })
        .id
        .as_str()
}

#[test]
fn fish_keeps_improved_deathrattle_amount_independent_of_both_golden_forms_and_titus() {
    for source_gold in [false, true] {
        for fish_gold in [false, true] {
            for titus in [false, true] {
                let mut g = game(372800);
                set_board(
                    &mut g,
                    0,
                    &[
                        form(card(135906), source_gold),
                        form(cid("TB_BaconShop_HP_105t"), fish_gold),
                        "BG_ICC_026t",
                    ],
                );
                if titus {
                    let t = minion(&mut g, 0, "BG25_354");
                    g.players[0].board.push(t);
                }
                let sg = if source_gold { 2 } else { 1 };
                g.players[0].board[0].counter = 2 * sg;
                g.players[0].board[1].counter = 37;
                let mut c = combat_ctx(&mut g);
                let (source, fish, target) =
                    (c.boards[0][0].eid, c.boards[0][1].eid, c.boards[0][2].eid);
                c.destroy(source);
                c.resolve_deaths();
                c.boards =
                    serde_json::from_str(&serde_json::to_string(&c.boards).unwrap()).unwrap();
                let before = c.minion(target).unwrap().max_hp;
                c.minion_mut(fish).unwrap().counter = 99;
                let host = c.minion(fish).unwrap().clone();
                c.run_deathrattles(0, &host, 0);
                let n = 9 * sg * if fish_gold { 2 } else { 1 } * if titus { 2 } else { 1 };
                assert_eq!(c.minion(target).unwrap().max_hp - before, n);
            }
        }
    }
}

#[test]
fn whirl_keeps_two_distinct_improvement_counters_after_sources_leave() {
    for gold in [false, true] {
        let mut g = game(372801);
        set_board(
            &mut g,
            0,
            &[
                form(card(135906), false),
                form(card(136137), false),
                form(cid("BG21_HERO_030_Buddy"), gold),
                "BGS_004",
            ],
        );
        g.players[0].board[0].counter = 2;
        g.players[0].board[1].counter = 3;
        g.players[0].board[2].counter = 71;
        let mut c = combat_ctx(&mut g);
        let (whirl, target) = (c.boards[0][2].eid, c.boards[0][3].eid);
        c.run_board_hook(0, |s| s.start_of_combat, 1, "test");
        c.boards[0].retain(|m| m.eid == whirl || m.eid == target);
        let before = (
            c.minion(target).unwrap().atk,
            c.minion(target).unwrap().max_hp,
        );
        c.destroy(whirl);
        c.resolve_deaths();
        let n = if gold { 2 } else { 1 };
        assert_eq!(c.minion(target).unwrap().atk - before.0, 8 * n);
        assert_eq!(c.minion(target).unwrap().max_hp - before.1, 17 * n);
    }
}

#[test]
fn newly_discovered_printed_hook_never_uses_the_hosts_unrelated_counter() {
    let mut g = game(372802);
    set_board(&mut g, 0, &[form(card(136106), false), "BGS_004"]);
    g.players[0].board[0].counter = 99;
    g.players[0].board[0]
        .deathrattle_grants
        .push(DeathrattleGrant {
            source: card(136106),
            effect: DeathrattleEffect::Copy(card(136137)),
            expires_on_turn: Some(g.turn + 1),
        });
    let mut c = combat_ctx(&mut g);
    let (source, target) = (c.boards[0][0].eid, c.boards[0][1].eid);
    let before = c.minion(target).unwrap().atk;
    c.destroy(source);
    c.resolve_deaths();
    assert_eq!(c.minion(target).unwrap().atk - before, 2);
}

#[test]
fn copied_this_minions_stats_reads_the_current_host() {
    let mut g = game(372803);
    set_board(
        &mut g,
        0,
        &["BGS_004", "TB_BaconShop_HP_105t", "BG_ICC_026t"],
    );
    g.players[0].board[0].set_stats(5, 7);
    g.players[0].board[0].gained_dr.push(cid("BG20_HERO_282p"));
    let mut c = combat_ctx(&mut g);
    let (source, fish, target) = (c.boards[0][0].eid, c.boards[0][1].eid, c.boards[0][2].eid);
    c.destroy(source);
    c.resolve_deaths();
    c.minion_mut(fish).unwrap().set_stats(2, 3);
    let before = (
        c.minion(target).unwrap().atk,
        c.minion(target).unwrap().max_hp,
    );
    c.destroy(fish);
    c.resolve_deaths();
    assert_eq!(c.minion(target).unwrap().atk - before.0, 2);
    assert_eq!(c.minion(target).unwrap().max_hp - before.1, 3);
}

#[test]
fn copied_remembered_element_uses_the_original_memory() {
    let mut g = game(372804);
    set_board(
        &mut g,
        0,
        &["BG22_HERO_001_Buddy", "TB_BaconShop_HP_105t", "BGS_004"],
    );
    g.players[0].board[0].counter = 1 << 2; // Water: Shield and Taunt on rightmost.
    let mut c = combat_ctx(&mut g);
    let (source, fish, target) = (c.boards[0][0].eid, c.boards[0][1].eid, c.boards[0][2].eid);
    c.destroy(source);
    c.resolve_deaths();
    c.minion_mut(target).unwrap().kw = Kw::NONE;
    c.destroy(fish);
    c.resolve_deaths();
    assert!(c.minion(target).unwrap().has(Kw::DIVINE_SHIELD));
    assert!(c.minion(target).unwrap().has(Kw::TAUNT));
}

#[test]
fn fish_to_fish_keeps_each_captured_amount_without_rebinding_it() {
    let mut g = game(372805);
    set_board(
        &mut g,
        0,
        &[
            form(card(135906), false),
            "TB_BaconShop_HP_105t",
            "TB_BaconShop_HP_105t",
            "BGS_004",
        ],
    );
    g.players[0].board[0].counter = 2;
    let mut c = combat_ctx(&mut g);
    let (source, first, second, target) = (
        c.boards[0][0].eid,
        c.boards[0][1].eid,
        c.boards[0][2].eid,
        c.boards[0][3].eid,
    );
    c.destroy(source);
    c.resolve_deaths();
    c.destroy(first);
    c.resolve_deaths();
    c.minion_mut(second).unwrap().counter = 70;
    let before = c.minion(target).unwrap().max_hp;
    c.destroy(second);
    c.resolve_deaths();
    assert_eq!(c.minion(target).unwrap().max_hp - before, 18);
}

#[test]
fn copied_ship_keeps_the_selected_pirate_payload() {
    let mut g = game(372806);
    set_board(&mut g, 0, &["BG34_Giant_074t", "TB_BaconShop_HP_105t"]);
    let pirate = card(136260);
    g.players[0].board[0].counter = pirate.0 as i32 + 1;
    let mut c = combat_ctx(&mut g);
    let (source, fish) = (c.boards[0][0].eid, c.boards[0][1].eid);
    c.destroy(source);
    c.resolve_deaths();
    c.boards[0].retain(|m| m.eid == fish);
    c.g.players[0].hand.clear();
    c.destroy(fish);
    c.resolve_deaths();
    assert_eq!(c.boards[0].len(), 1);
    assert_eq!(c.boards[0][0].card, pirate);
    assert_eq!(c.g.players[0].hand.len(), 1);
    assert_eq!(c.g.players[0].hand[0].item.card(), pirate);
}

#[test]
fn native_live_improvements_remain_live_while_copied_wrathguard_is_frozen() {
    let mut g = game(372807);
    set_board(&mut g, 0, &["BG36_362", "TB_BaconShop_HP_105t"]);
    g.players[0].board[0].counter = 2;
    let mut c = combat_ctx(&mut g);
    let source = c.boards[0][0].eid;
    let host = c.minion(source).unwrap().clone();
    c.minion_mut(source).unwrap().counter = 4;
    c.run_deathrattles(0, &host, 0);
    assert_eq!(c.g.players[0].stats.tavern_atk, 10);
    c.destroy(source);
    c.resolve_deaths();
    let fish = c.boards[0][0].eid;
    c.minion_mut(fish).unwrap().counter = 99;
    let before = c.g.players[0].stats.tavern_atk;
    c.destroy(fish);
    c.resolve_deaths();
    assert_eq!(c.g.players[0].stats.tavern_atk - before, 10);
}

#[test]
fn fish_keeps_acquisition_order_across_granted_and_native_effects() {
    let mut g = game(372808);
    set_board(
        &mut g,
        0,
        &[
            form(card(136106), false),
            "BG19_010",
            "TB_BaconShop_HP_105t",
            "BG_ICC_026t",
        ],
    );
    g.players[0].board[0]
        .deathrattle_grants
        .push(DeathrattleGrant {
            source: card(136106),
            effect: DeathrattleEffect::CopyWithCounter {
                card: cid("BG22_HERO_001_Buddy"),
                counter: 1 << 1,
            },
            expires_on_turn: Some(g.turn + 1),
        });
    let mut c = combat_ctx(&mut g);
    let (first, second, fish, target) = (
        c.boards[0][0].eid,
        c.boards[0][1].eid,
        c.boards[0][2].eid,
        c.boards[0][3].eid,
    );
    c.destroy(first);
    c.resolve_deaths();
    c.destroy(second);
    c.resolve_deaths();
    c.boards[0].retain(|m| m.eid == fish || m.eid == target);
    c.minion_mut(target).unwrap().set_stats(3, 20);
    c.destroy(fish);
    c.resolve_deaths();
    assert_eq!(
        c.minion(target).unwrap().atk,
        6,
        "Fire must run before the later native summon"
    );
    assert_eq!(c.boards[0].len(), 2);
}
