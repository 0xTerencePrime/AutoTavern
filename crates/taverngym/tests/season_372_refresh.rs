//! E45: refreshed official Sparkbot data and shared Deity summon bookkeeping.
//! N'Zoth edge policies remain isolated; these tests do not settle Reborn or death batches.
mod common;
use common::*;
use taverngym::{content, engine::SpaceReq};

fn deity(g: &mut Game, side: usize, name: &str) {
    let d = g.players[side].deity.as_mut().unwrap();
    d.card = cid(name);
    d.atk = 10;
    d.hp = 20;
    d.golden = false;
    d.reborn = false;
    d.awaken_after = Some(if name == "PREVIEW_DBF_132510" { 3 } else { 4 });
}

const DEITIES: [&str; 3] = ["BGFYM_000", "BGFYM_011", "PREVIEW_DBF_132510"];

#[test]
fn deity_receives_eyestalk_gain_during_its_own_summon_on_either_side() {
    for name in DEITIES {
        for side in 0..2 {
            let mut g = game(374100);
            deity(&mut g, side, name);
            set_board(&mut g, side, &["PREVIEW_DBF_134611", "PREVIEW_DBF_132156"]);
            let threshold = g.players[side]
                .deity
                .as_ref()
                .unwrap()
                .awaken_after
                .unwrap();
            let mut c = combat_ctx(&mut g);
            c.cs[side].aberration_deaths = threshold - 1;
            let dead = c.boards[side][1].eid;
            c.destroy(dead);
            c.resolve_deaths();
            let m = c.minion(c.cs[side].deity_eid).unwrap();
            assert_eq!((m.atk, m.hp), (12, 21), "{name}, side {side}");
            let d = c.player_ref(side).unwrap().deity.as_ref().unwrap();
            assert_eq!((d.atk, d.hp), (12, 21));
            assert_eq!(c.cstats[side].deity_wakes, 1);
        }
    }
}

#[test]
fn waiting_deity_keeps_new_buffs_and_receives_its_event_gain_once() {
    for name in DEITIES {
        let mut g = game(374101);
        deity(&mut g, 0, name);
        set_board(
            &mut g,
            0,
            &[
                "BG26_800",
                "PREVIEW_DBF_134611",
                "BGS_004",
                "BGS_004",
                "BGS_004",
                "BGS_004",
                "BGS_004",
            ],
        );
        let threshold = g.players[0].deity.as_ref().unwrap().awaken_after.unwrap();
        let mut c = combat_ctx(&mut g);
        c.boards[0][0].races = Races::ABERRATION;
        c.cs[0].aberration_deaths = threshold - 1;
        let dead = c.boards[0][0].eid;
        c.destroy(dead);
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), 7);
        assert_eq!(c.cs[0].waiting.len(), 1);
        assert_eq!(c.cs[0].deity_eid, 0);
        content::buff_deity(&mut c, 0, 5, 7);
        let SpaceReq::Deity(waiting) = &c.cs[0].waiting[0] else {
            panic!("expected Deity")
        };
        assert_eq!((waiting.atk, waiting.hp), (15, 27), "{name}");
        let dead = c.boards[0].last().unwrap().eid;
        c.destroy(dead);
        c.resolve_deaths();
        assert!(c.cs[0].waiting.is_empty());
        let m = c.minion(c.cs[0].deity_eid).unwrap();
        assert_eq!((m.atk, m.hp), (17, 28), "{name}");
        assert_eq!(c.cstats[0].deity_wakes, 1);
    }
}

#[test]
fn nzoth_reawakening_gets_current_deity_buffs_and_new_combat_resets_sleep_progress() {
    let mut g = game(374102);
    deity(&mut g, 0, "PREVIEW_DBF_132510");
    set_board(&mut g, 0, &["PREVIEW_DBF_134611"]);
    {
        let mut c = combat_ctx(&mut g);
        for wake in 0..2 {
            for _ in 0..3 {
                let m = c.new_minion(0, cid("PREVIEW_DBF_132156"));
                let eid = m.eid;
                c.boards[0].push(m); // Death input; no extra Summoned event.
                c.destroy(eid);
                c.resolve_deaths();
            }
            let e = c.cs[0].deity_eid;
            let m = c.minion(e).unwrap();
            assert_eq!((m.atk, m.hp), (12 + 2 * wake, 21 + wake));
            c.buff(e, 100, 100); // Local combat gain must not become the next Deity base.
            c.destroy(e);
            c.resolve_deaths();
            assert_eq!(c.cs[0].aberration_deaths, 0);
        }
        assert_eq!(c.cstats[0].deity_wakes, 2);
        c.cs[0].aberration_deaths = 2;
    }
    let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    let c = combat_ctx(&mut g);
    assert_eq!(c.cs[0].aberration_deaths, 0);
    assert!(!c.cs[0].deity_awakened);
    let d = c.player_ref(0).unwrap().deity.as_ref().unwrap();
    assert_eq!((d.atk, d.hp), (14, 22));
}

#[test]
fn sparkbot_official_forms_grant_the_new_four_attack_sanctify() {
    for (name, count, body) in [("BG33_809", 1, (4, 1)), ("BG33_809_G", 2, (8, 2))] {
        let mut g = game(374103);
        set_board(&mut g, 0, &[name]);
        let m = &g.players[0].board[0];
        assert_eq!(db().get(m.card).tier, 4);
        assert_eq!((m.atk, m.hp), body);
        assert!(m.has(Kw::TAUNT) && m.has(Kw::DIVINE_SHIELD));
        {
            let mut c = combat_ctx(&mut g);
            let dead = c.boards[0][0].eid;
            c.destroy(dead);
            c.resolve_deaths();
        }
        assert_eq!(g.players[0].hand.len(), count);
        assert!(
            g.players[0]
                .hand
                .iter()
                .all(|h| h.item.card() == cid("BG33_817"))
        );
        set_board(&mut g, 0, &["BG_BOT_911", "BGS_004"]);
        let before = stats(&g, 0)[0];
        let unshielded = stats(&g, 0)[1];
        for _ in 0..count {
            play_last(&mut g, 0);
        }
        assert_eq!(stats(&g, 0)[0], (before.0 + 4 * count as i32, before.1));
        assert_eq!(stats(&g, 0)[1], unshielded);
        assert!(g.players[0].board[0].has(Kw::DIVINE_SHIELD));
    }
}

#[test]
fn sparkbot_is_in_reviewed_pool_and_triples_to_the_published_golden_body() {
    let mut cfg = RulesConfig::season_372_preview();
    cfg.hero_pool = vec!["TB_BaconShop_HERO_34".into()];
    cfg.hero_choices = 1;
    cfg.lobby_types = ["MECHANICAL", "ABERRATION", "BEAST", "DRAGON", "MURLOC"]
        .map(str::to_string)
        .to_vec();
    let mut g = Game::new(374104, cfg);
    for p in 0..8 {
        g.apply(p, Action::Choose(0)).unwrap();
    }
    assert!(g.universe.contains(&cid("BG33_809")));
    for _ in 0..3 {
        give(&mut g, 0, "BG33_809");
    }
    assert_eq!(g.players[0].hand.len(), 1);
    let m = g.players[0].hand[0].item.as_minion().unwrap();
    assert_eq!(m.card, cid("BG33_809_G"));
    assert_eq!((m.atk, m.hp), (8, 2));
}
