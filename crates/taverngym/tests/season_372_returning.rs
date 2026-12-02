//! Official returning/reworked ordinary cards, normal and golden, E32.
mod common;
use common::*;
use taverngym::state::SpellMods;

fn form(id: &str, gold: bool) -> &'static str {
    db().get(if gold {
        db().golden_of(cid(id))
    } else {
        cid(id)
    })
    .id
    .as_str()
}
fn end(g: &mut Game) {
    g.with_recruit(0, |c| c.run_board_hook(0, |s| s.end_of_turn, 1, "test end"));
}

#[test]
fn macaw_skips_itself_and_triggers_the_leftmost_deathrattle_in_both_forms() {
    for gold in [false, true] {
        let mut g = game(372920);
        set_board(&mut g, 0, &[form("BGS_078", gold), "BGS_018", "BG19_010"]);
        set_board(&mut g, 1, &["BGS_004"]);
        g.players[1].board[0].set_stats(0, 1000);
        let mut c = combat_ctx(&mut g);
        let a = c.boards[0][0].eid;
        taverngym::combat::attack_now(&mut c, 0, a);
        assert_eq!(c.g.players[0].stats.beast_atk, if gold { 10 } else { 5 });
        assert_eq!(c.boards[0].len(), 3, "the later Sewer Rat is not triggered");
    }
}

#[test]
fn goldrinn_updates_board_hand_and_future_beasts_permanently() {
    for gold in [false, true] {
        let mut g = game(372921);
        set_board(&mut g, 0, &[form("BGS_018", gold), "BG26_800t", "BGS_004"]);
        give(&mut g, 0, "BG26_800t");
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        let n = if gold { 10 } else { 5 };
        assert_eq!((c.boards[0][0].atk, c.boards[0][0].max_hp), (n, n + 1));
        assert_eq!(c.g.players[0].board[1].atk, n);
        assert_eq!(c.g.players[0].hand[0].item.as_minion().unwrap().atk, n);
        assert_eq!(c.g.players[0].stats.beast_hp, n);
        let next = c.new_minion(0, cid("BG26_800t"));
        assert_eq!((next.atk, next.hp), (n, n + 1));
        assert_eq!(c.g.players[1].stats.beast_atk, 0);
    }
}

#[test]
fn djinni_gets_elementals_without_summoning_them() {
    for gold in [false, true] {
        let mut g = game(372922);
        g.players[0].tier = 4;
        g.universe = vec![cid("BG36_181")];
        set_board(&mut g, 0, &[form("BGS_121", gold)]);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        assert!(c.boards[0].is_empty());
        assert_eq!(c.g.players[0].hand.len(), if gold { 2 } else { 1 });
        assert!(
            c.g.players[0]
                .hand
                .iter()
                .all(|h| h.item.card() == cid("BG36_181"))
        );
    }
}

#[test]
fn mantid_gains_stats_and_a_new_bonus_keyword_for_each_type() {
    for gold in [false, true] {
        let mut g = game(372923);
        set_board(
            &mut g,
            0,
            &[form("BG22_402", gold), "BG26_800t", "BG35_814"],
        );
        let before = stats(&g, 0)[0];
        let mut c = combat_ctx(&mut g);
        c.run_board_hook(0, |s| s.start_of_combat, 1, "test");
        let n = if gold { 4 } else { 2 };
        assert_eq!(c.boards[0][0].atk, before.0 + 5 * n);
        assert_eq!(c.boards[0][0].kw.count_bonus(), (1 + n) as usize);
        assert_eq!(c.g.players[0].board[0].atk, before.0);
    }
}

#[test]
fn nether_drake_grows_all_dragons_including_itself_and_improves() {
    for gold in [false, true] {
        let mut g = game(372924);
        set_board(&mut g, 0, &[form("BG24_003", gold), "BG35_814", "BGS_004"]);
        let before = stats(&g, 0);
        end(&mut g);
        end(&mut g);
        let n = if gold { 12 } else { 6 };
        assert_eq!(g.players[0].board[0].atk, before[0].0 + n);
        assert_eq!(g.players[0].board[1].max_hp, before[1].1 + n);
        assert_eq!(stats(&g, 0)[2], before[2]);
    }
}

#[test]
fn peggy_buffs_another_pirate_on_hand_additions_and_gold_repeats() {
    for gold in [false, true] {
        let mut g = game(372925);
        set_board(&mut g, 0, &[form("BG25_032", gold), "BGS_061", "BGS_004"]);
        let before = stats(&g, 0);
        give(&mut g, 0, "BG28_810");
        let n = if gold { 4 } else { 2 };
        assert_eq!(g.players[0].board[1].atk, before[1].0 + n);
        assert_eq!(stats(&g, 0)[0], before[0]);
        assert_eq!(stats(&g, 0)[2], before[2]);
    }
}

#[test]
fn manasaber_gold_summons_four_normal_cublings_not_two_gold_ones() {
    for gold in [false, true] {
        let mut g = game(372926);
        set_board(&mut g, 0, &[form("BG26_800", gold)]);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), if gold { 4 } else { 2 });
        assert!(
            c.boards[0]
                .iter()
                .all(|m| m.atk == 0 && m.hp == 1 && !m.golden && m.has(Kw::TAUNT))
        );
    }
}

#[test]
fn winner_mission_requires_survival_keeps_its_body_and_only_rewards_once() {
    for gold in [false, true] {
        let mut g = game(372927);
        set_board(&mut g, 0, &[form("BG30_103", gold)]);
        set_board(&mut g, 1, &[]);
        assert!(g.players[0].hand.is_empty());
        assert!(!fight(&mut g).truncated);
        assert_eq!(g.players[0].board.len(), 1);
        assert!(g.players[0].board[0].mission.unwrap().completed);
        assert_eq!(g.players[0].hand.len(), if gold { 2 } else { 1 });
        fight(&mut g);
        assert_eq!(g.players[0].hand.len(), if gold { 2 } else { 1 });
        set_board(&mut g, 0, &[form("BG30_103", gold)]);
        set_board(&mut g, 1, &["BGS_004"]);
        g.players[1].board[0].set_stats(100, 100);
        g.players[0].hand.clear();
        fight(&mut g);
        assert!(g.players[0].hand.is_empty());
        assert!(!g.players[0].board[0].mission.unwrap().completed);
    }
}

#[test]
fn excess_summons_feed_crasher_and_only_undead_feed_abomination_permanently() {
    for gold in [false, true] {
        let mut g = game(372928);
        set_board(
            &mut g,
            0,
            &[
                form("BG30_124", gold),
                form("BG30_129", gold),
                "BGS_004",
                "BGS_004",
                "BGS_004",
                "BGS_004",
            ],
        );
        let before = stats(&g, 0);
        let mut c = combat_ctx(&mut g);
        c.summon_card(0, 6, cid("BG_ICC_026t"), 1);
        c.summon_card(0, 7, cid("BG_ICC_026t"), 1);
        c.summon_card(0, 7, cid("BG26_800t"), 1);
        let n = if gold { 2 } else { 1 };
        assert_eq!(
            c.g.players[0].board[0].atk,
            before[0].0 + (2 + 6 + 2 + 2) * n
        );
        assert_eq!(c.g.players[0].board[2].atk, before[2].0 + 4 * n);
        assert_eq!(c.boards[0].len(), 7);
    }
}

#[test]
fn engineer_activation_keeps_each_attached_end_of_turn_parameter_and_multiplier() {
    for gold in [false, true] {
        let mut g = game(372929);
        set_board(
            &mut g,
            0,
            &[form("BG31_301", gold), "BGS_004", "BG26_ICC_901"],
        );
        let target = g.players[0].board[1].eid;
        g.with_recruit(0, |c| {
            c.you_cast_with_mods(
                0,
                cid("BG28_814"),
                0,
                target,
                0,
                SpellMods { atk: 2, hp: 4 },
            );
            c.you_cast_with_mods(
                0,
                cid("BG28_814"),
                0,
                target,
                0,
                SpellMods { atk: 1, hp: 2 },
            );
        });
        let before = stats(&g, 0)[1];
        g.players[0].gold = 10;
        g.apply(0, Action::Activate(0)).unwrap();
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!("activation target")
        };
        assert!(!options.contains(&g.players[0].board[0].eid));
        let idx = options.iter().position(|e| *e == target).unwrap();
        g.apply(0, Action::Choose(idx)).unwrap();
        let n = if gold { 4 } else { 2 };
        assert_eq!(stats(&g, 0)[1], (before.0 + 9 * n, before.1 + 12 * n));
        assert_eq!(g.players[0].gold, 9);
    }
}

#[test]
fn shadowdancer_generates_real_staff_spells_in_both_forms() {
    for gold in [false, true] {
        let mut g = game(372930);
        set_board(&mut g, 0, &[form("BG32_891", gold)]);
        let mut c = combat_ctx(&mut g);
        let source = c.boards[0][0].eid;
        c.destroy(source);
        c.resolve_deaths();
        assert_eq!(c.g.players[0].hand.len(), if gold { 2 } else { 1 });
        assert!(
            c.g.players[0]
                .hand
                .iter()
                .all(|h| h.item.card() == cid("BG28_886"))
        );
    }
}

#[test]
fn dream_inquisitor_repeats_damage_and_buff_and_tichondrius_improves_at_end() {
    for gold in [false, true] {
        let mut g = game(372931);
        set_board(&mut g, 0, &[form("BG32_892", gold), "BG26_523"]);
        end(&mut g);
        let before = stats(&g, 0);
        let health = g.players[0].health + g.players[0].armor;
        g.with_recruit(0, |c| c.you_cast(0, cid("BG28_810"), 0, 0, 0));
        let n = if gold { 2 } else { 1 };
        assert_eq!(g.players[0].health + g.players[0].armor, health - n);
        assert_eq!(g.players[0].board[0].atk, before[0].0 + 5 * n);
        assert_eq!(g.players[0].board[1].atk, before[1].0 + 5 * n);
    }
}

#[test]
fn painter_counts_low_tier_cards_and_captain_repeats_only_tavern_spell_buffs() {
    for gold in [false, true] {
        let mut g = game(372932);
        set_board(
            &mut g,
            0,
            &[form("BG33_893", gold), form("BG33_826", gold), "BGS_061"],
        );
        let before = stats(&g, 0);
        give(&mut g, 0, "BG28_810");
        play_last(&mut g, 0);
        let n = if gold { 2 } else { 1 };
        assert_eq!(g.players[0].board[0].atk, before[0].0 + 4 * n);
        assert_eq!(g.players[0].board[1].atk, before[1].0 + 3 * n);
        assert_eq!(g.players[0].board[2].hp, before[2].1 + 2 * n);
        let after = stats(&g, 0);
        g.with_recruit(0, |c| c.cast_spell(0, cid("BG28_810"), 0, 0, 0));
        assert_eq!(stats(&g, 0), after, "effect-cast isn't player-cast/played");
        give(&mut g, 0, "BG20_GEM");
        cast_on(&mut g, 0, 0);
        assert_eq!(
            g.players[0].board[0].atk,
            after[0].0 + 1,
            "tierless Gem is not a Tier 1-3 card"
        );
        assert_eq!(stats(&g, 0)[1], after[1], "Gem is not a Tavern spell");
    }
}

#[test]
fn warlord_uses_actual_gem_events_on_friendly_rally_attacks() {
    for gold in [false, true] {
        let mut g = game(372933);
        set_board(&mut g, 0, &[form("BG33_884", gold), "BG33_318", "BGS_004"]);
        set_board(&mut g, 1, &["BGS_004"]);
        g.players[1].board[0].set_stats(0, 1000);
        g.players[0].stats.gem_atk = 2;
        let mut c = combat_ctx(&mut g);
        let before = c.boards[0][0].atk;
        let a = c.boards[0][1].eid;
        taverngym::combat::attack_now(&mut c, 0, a);
        let n = if gold { 6 } else { 3 };
        assert_eq!(c.boards[0][0].atk, before + 3 * n);
        assert_eq!(c.boards[0][2].gem_atk, 3 * n);
    }
}

#[test]
fn junk_jouster_buffs_the_magnetic_host_and_the_whole_board() {
    for gold in [false, true] {
        let mut g = game(372934);
        set_board(&mut g, 0, &[form("BG34_175", gold), "BGS_004"]);
        let before = stats(&g, 0);
        give(&mut g, 0, "BG_BOT_312");
        let hand = g.players[0].hand.len() - 1;
        g.apply(0, Action::Magnetize { hand, board: 0 }).unwrap();
        let n = if gold { 10 } else { 5 };
        assert_eq!(g.players[0].board.len(), 2);
        assert_eq!(g.players[0].board[0].atk, before[0].0 + 3 + n);
        assert_eq!(g.players[0].board[1].atk, before[1].0 + n);
    }
}

#[test]
fn scarlet_combat_mission_persists_shield_without_persisting_the_attack_buff() {
    let mut g = game(372935);
    set_board(&mut g, 0, &["BG35_814"]);
    let mut c = combat_ctx(&mut g);
    let eid = c.boards[0][0].eid;
    c.buff(eid, 3, 0);
    assert!(c.g.players[0].board[0].has(Kw::DIVINE_SHIELD));
    assert_eq!(c.g.players[0].board[0].atk, 3);
    assert!(c.g.players[0].board[0].mission.unwrap().completed);
    c.minion_mut(eid).unwrap().remove(Kw::DIVINE_SHIELD);
    c.buff(eid, 1, 0);
    assert!(
        !c.minion(eid).unwrap().has(Kw::DIVINE_SHIELD),
        "Mission is latched"
    );
}

#[test]
fn sindorei_removes_all_six_bonus_keywords_but_preserves_legacy_stealth_and_cleave() {
    let mut g = game(372936);
    set_board(&mut g, 0, &["BG25_016"]);
    set_board(&mut g, 1, &["BGS_004"]);
    let mut c = combat_ctx(&mut g);
    let (a, b) = (c.boards[0][0].eid, c.boards[1][0].eid);
    for k in Kw::BONUS {
        c.give_kw(b, k);
    }
    c.give_kw(b, Kw::STEALTH.union(Kw::CLEAVE));
    taverngym::combat::run_rally(&mut c, 0, a, b);
    assert_eq!(c.minion(b).unwrap().kw.count_bonus(), 0);
    assert!(c.minion(b).unwrap().has(Kw::STEALTH));
    assert!(c.minion(b).unwrap().has(Kw::CLEAVE));
}

#[test]
fn winner_does_not_complete_from_a_truncated_combat() {
    let mut g = game(372937);
    set_board(&mut g, 0, &["BG30_103"]);
    set_board(&mut g, 1, &["BGS_004"]);
    for p in 0..2 {
        g.players[p].board[0].set_stats(1, 10_000);
    }
    g.cfg.max_combat_attacks = 1;
    assert!(fight(&mut g).truncated);
    assert!(!g.players[0].board[0].mission.unwrap().completed);
    assert!(g.players[0].hand.is_empty());
}

#[test]
fn hackerfin_repetition_reaches_stat_gain_listeners_as_distinct_events() {
    for gold in [false, true] {
        let mut g = game(372938);
        let sergeant = db().get(db().find_dbf(135906).unwrap()).id.as_str();
        set_board(&mut g, 0, &[form("BG31_148", gold), sergeant, "BGS_004"]);
        g.players[0].board[2].give(Kw::TAUNT.union(Kw::DIVINE_SHIELD));
        let source = g.players[0].board[0].eid;
        let before = g.players[0].board[1].atk;
        g.with_recruit(0, |c| c.trigger_battlecry(0, source, 0, 0));
        assert_eq!(
            g.players[0].board[1].atk,
            before + if gold { 18 } else { 9 }
        );
        assert_eq!(
            g.players[0].board[1].counter, 3,
            "one initial buff and two keyword repetitions"
        );
    }
}
