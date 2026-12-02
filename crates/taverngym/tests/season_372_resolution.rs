//! E44: public values plus explicitly isolated candidates. No client fidelity claim.
mod common;
use common::*;
use taverngym::{combat, content, recruit};

fn id(dbf: u32) -> &'static str {
    &db().get(db().find_dbf(dbf).unwrap()).id
}
fn discard(g: &mut Game, hid: u32) {
    g.with_recruit(0, |c| {
        recruit::discard_card(c, 0, hid);
    });
}

#[test]
fn sovereign_gold_pays_two_casts_twice_and_rearms_on_a_dragon() {
    let mut g = game(374010);
    set_board(&mut g, 0, &[id(134534), id(134521)]);
    assert_eq!(stats(&g, 0)[0], (10, 14));
    g.players[0].gold = 8;
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].gold, 6);
    assert_eq!(g.players[0].stats.spells_cast, 2);
    assert_eq!(g.players[0].board[0].attached.len(), 2);
    assert!(g.players[0].board[1].attached.is_empty());
    assert!(!g.can_activate(0, 0));
    give(&mut g, 0, id(134535));
    play_last(&mut g, 0);
    assert!(g.can_activate(0, 0));
    g.apply(0, Action::Activate(0)).unwrap();
    assert_eq!(g.players[0].stats.spells_cast, 4);
    g.apply(0, Action::EndTurn).unwrap();
    assert_eq!(stats(&g, 0)[0], (18, 22));
}

#[test]
fn ooze_is_not_tripleable_and_snapshots_future_creation_level_not_body_stats() {
    let mut g = game(374011);
    g.cfg.triple_copies = 3;
    set_board(&mut g, 0, &[id(134521)]);
    let first = give(&mut g, 0, id(132156));
    let second = give(&mut g, 0, id(132156));
    give(&mut g, 0, id(132156));
    assert_eq!(g.players[0].hand.len(), 3);
    let before = stats(&g, 0)[0];
    let deity = g.players[0].deity.clone().unwrap();
    g.players[0].hand[0].locked = 1;
    discard(&mut g, first);
    assert_eq!(g.players[0].hand.len(), 3);
    g.players[0].hand[0].locked = 0;
    discard(&mut g, first);
    assert_eq!(stats(&g, 0)[0], (before.0 + 2, before.1 + 1));
    let d = g.players[0].deity.as_ref().unwrap();
    assert_eq!((d.atk, d.hp), (deity.atk + 2, deity.hp + 1));
    let future = give(&mut g, 0, id(132156));
    assert_eq!(
        g.players[0]
            .hand
            .last()
            .unwrap()
            .item
            .as_minion()
            .unwrap()
            .counter,
        1
    );
    let saved = serde_json::to_string(&g).unwrap();
    let mut g: Game = serde_json::from_str(&saved).unwrap();
    discard(&mut g, second); // Existing copies keep their prior text payload.
    discard(&mut g, future);
    assert_eq!(stats(&g, 0)[0], (before.0 + 8, before.1 + 4));
    let new = minion(&mut g, 0, id(132156));
    assert_eq!((new.counter, new.atk, new.hp), (3, 2, 1));
    let other = minion(&mut g, 1, id(132156));
    assert_eq!(other.counter, 0);
}

#[test]
fn ooze_sources_grant_each_form_and_rot_caps_at_two_actual_casts() {
    for gold in [false, true] {
        let k = if gold { 2 } else { 1 };
        let mut g = game(374012);
        let form = |dbf| {
            if gold {
                db().golden_of(db().find_dbf(dbf).unwrap())
            } else {
                db().find_dbf(dbf).unwrap()
            }
        };
        set_board(&mut g, 0, &[&db().get(form(135985)).id]);
        let e = g.players[0].board[0].eid;
        g.with_recruit(0, |c| c.trigger_battlecry(0, e, 0, 0));
        assert_eq!(g.players[0].hand.len(), k);
        g.with_recruit(0, |c| {
            c.destroy(e);
            c.resolve_deaths();
        });
        assert_eq!(g.players[0].hand.len(), 2 * k);
        g.players[0].hand.clear();
        set_board(&mut g, 0, &[&db().get(form(136344)).id]);
        set_board(&mut g, 1, &[id(134521)]);
        {
            let mut c = combat_ctx(&mut g);
            let a = c.boards[0][0].eid;
            let b = c.boards[1][0].eid;
            combat::do_attack(&mut c, 0, a, b);
        }
        assert_eq!(g.players[0].hand.len(), k);
        g.players[0].hand.clear();
        set_board(&mut g, 0, &[&db().get(form(136272)).id, id(134521)]);
        let e = g.players[0].board[0].eid;
        let other = g.players[0].board[1].eid;
        g.with_recruit(0, |c| {
            c.cast_spell(0, cid("BG28_897"), 0, e, 0); // "this casts": does not count.
            c.you_cast(0, cid("BG28_897"), 0, other, 0);
        });
        assert!(g.players[0].hand.is_empty());
        for _ in 0..3 {
            g.with_recruit(0, |c| c.you_cast(0, cid("BG28_897"), 0, e, 0));
        }
        assert_eq!(g.players[0].hand.len(), 2 * k);
        assert_eq!(g.players[0].board[0].counter, 2);
        g.start_turn();
        g.with_recruit(0, |c| c.you_cast(0, cid("BG28_897"), 0, e, 0));
        assert_eq!(g.players[0].hand.len(), 3 * k);
    }
}

fn nzoth(g: &mut Game) {
    let d = g.players[0].deity.as_mut().unwrap();
    d.card = db().find_dbf(132510).unwrap();
    d.awaken_after = Some(3);
    d.atk = 10;
    d.hp = 20;
    d.golden = false;
    d.reborn = false;
}
fn kill_new(c: &mut Ctx, name: &str) {
    let m = c.new_minion(0, cid(name));
    let e = m.eid;
    c.boards[0].push(m);
    c.destroy(e);
    c.resolve_deaths();
}
#[test]
fn nzoth_normal_candidate_sleeps_resets_and_excludes_deities_then_reawakens() {
    let mut g = game(374013);
    nzoth(&mut g);
    let mut c = combat_ctx(&mut g);
    for _ in 0..3 {
        kill_new(&mut c, "BGFYM_000");
    }
    assert_eq!(c.cstats[0].deity_wakes, 0);
    for _ in 0..3 {
        kill_new(&mut c, id(132156));
    }
    assert_eq!(c.cstats[0].deity_wakes, 1);
    let e = c.cs[0].deity_eid;
    assert!(c.minion(e).unwrap().has(Kw::TAUNT));
    assert_eq!(
        (c.minion(e).unwrap().atk, c.minion(e).unwrap().hp),
        (10, 20)
    );
    c.buff(e, 100, 100); // Candidate reawakens from persistent Deity, not combat damage/buffs.
    c.destroy(e);
    c.resolve_deaths();
    assert!(!c.cs[0].deity_awakened);
    assert_eq!(c.cs[0].aberration_deaths, 0);
    content::buff_deity(&mut c, 0, 2, 1);
    for _ in 0..2 {
        kill_new(&mut c, id(132156));
    }
    assert_eq!(c.cstats[0].deity_wakes, 1);
    kill_new(&mut c, id(132156));
    assert_eq!(c.cstats[0].deity_wakes, 2);
    let m = c.minion(c.cs[0].deity_eid).unwrap();
    assert_eq!((m.atk, m.hp), (12, 21));
}

#[test]
fn nzoth_waits_behind_deathrattle_summons_until_space_and_does_not_double_awaken() {
    let mut g = game(374014);
    nzoth(&mut g);
    set_board(
        &mut g,
        0,
        &[
            "BG26_800", "BGS_004", "BGS_004", "BGS_004", "BGS_004", "BGS_004", "BGS_004",
        ],
    );
    let mut c = combat_ctx(&mut g);
    c.boards[0][0].races = Races::ABERRATION;
    c.cs[0].aberration_deaths = 2;
    let first = c.boards[0][0].eid;
    c.destroy(first);
    c.resolve_deaths();
    assert_eq!(c.boards[0].len(), 7);
    assert_eq!(c.cs[0].waiting.len(), 1);
    assert_eq!(c.cstats[0].deity_wakes, 1);
    let next = c.boards[0][1].eid;
    c.destroy(next);
    c.resolve_deaths();
    assert!(c.cs[0].waiting.is_empty());
    assert!(c.on_board(c.cs[0].deity_eid));
    assert_eq!(c.cstats[0].deity_wakes, 1);
}

#[test]
fn yogg_candidate_weights_are_validated_saved_and_force_one_doubled_outcome() {
    let bad = RulesConfig {
        yogg_wheel_weights: Some([0; 6]),
        ..RulesConfig::default()
    };
    assert!(bad.validate().unwrap_err().contains("yogg_wheel_weights"));
    let cfg = RulesConfig::from_json(r#"{"yogg_wheel_weights":[0,1,0,0,0,0]}"#).unwrap();
    for golden in [false, true] {
        let mut g = game(374015);
        g.cfg = cfg.clone();
        let form = if golden {
            db().golden_of(cid("BG34_Giant_591"))
        } else {
            cid("BG34_Giant_591")
        };
        set_board(&mut g, 0, &[&db().get(form).id]);
        let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        g.with_recruit(0, |c| {
            c.run_board_hook(0, |s| s.start_of_turn, 1, "candidate wheel")
        });
        assert_eq!(g.players[0].hand.len(), if golden { 4 } else { 2 });
    }
}

#[test]
fn ooze_combat_discard_buffs_awakened_deity_once_and_keeps_only_player_progress() {
    let mut g = game(374016);
    nzoth(&mut g);
    set_board(&mut g, 0, &[id(134521)]);
    let original = stats(&g, 0)[0];
    let h = give(&mut g, 0, id(132156));
    {
        let mut c = combat_ctx(&mut g);
        for _ in 0..3 {
            kill_new(&mut c, id(132156));
        }
        let e = c.cs[0].deity_eid;
        recruit::discard_card(&mut c, 0, h);
        let m = c.minion(e).unwrap();
        assert_eq!(
            (m.atk, m.hp),
            (12, 21),
            "one grant, even while Deity is also a friendly minion"
        );
        assert_eq!(c.card_data(0, db().find_dbf(132156).unwrap()), 1);
    }
    assert_eq!(stats(&g, 0)[0], original, "ordinary combat buff is local");
    assert_eq!(g.players[0].deity.as_ref().unwrap().atk, 12);
}
