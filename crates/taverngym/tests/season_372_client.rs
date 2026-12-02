//! E47: the 258741 client identities and English implementation policy.
//! N'Zoth timing cases remain candidates, not evidence of server behavior.
mod common;
use common::*;

fn id(dbf: u32) -> &'static str {
    &db().get(db().find_dbf(dbf).unwrap()).id
}

#[test]
fn tentacles_keep_their_identity_and_new_body_through_sell_death_and_triple() {
    for (source, n) in [(131694, 1), (131695, 2)] {
        let mut g = game(374201);
        set_board(&mut g, 0, &[id(source)]);
        g.apply(0, Action::Sell(0)).unwrap();
        assert_eq!(g.players[0].hand.len(), n);
        for h in &g.players[0].hand {
            let m = h.item.as_minion().unwrap();
            assert_eq!(m.card, cid("BGFYM_002t"));
            assert_eq!((m.atk, m.hp), (1, 1));
            assert!(!m.has(Kw::TAUNT));
        }
    }
    for (source, n) in [(133104, 1), (133105, 2)] {
        let mut g = game(374202);
        set_board(&mut g, 0, &[id(source), "BGS_004"]);
        let before = stats(&g, 0)[1];
        let mut c = combat_ctx(&mut g);
        let dead = c.boards[0][0].eid;
        c.destroy(dead);
        c.resolve_deaths();
        let tentacles: Vec<_> = c.boards[0]
            .iter()
            .filter(|m| m.card == cid("BGFYM_002t"))
            .collect();
        assert_eq!(tentacles.len(), n);
        assert!(
            tentacles
                .iter()
                .all(|m| (m.atk, m.hp) == (1 + n as i32, 1) && !m.has(Kw::TAUNT))
        );
        let other = c.boards[0]
            .iter()
            .find(|m| m.card == cid("BGS_004"))
            .unwrap();
        assert_eq!((other.atk, other.hp), (before.0 + n as i32, before.1));
    }
    let mut g = game(374203);
    g.cfg.triple_copies = 3;
    for _ in 0..3 {
        give(&mut g, 0, "BGFYM_002t");
    }
    assert_eq!(g.players[0].hand.len(), 1);
    let m = g.players[0].hand[0].item.as_minion().unwrap();
    assert_eq!(m.card, cid("BGFYM_002t_G"));
    assert_eq!((m.atk, m.hp, m.golden), (2, 2, true));
    assert!(!m.has(Kw::TAUNT));
}

#[test]
fn infestor_gives_attack_to_each_summoned_normal_tentacle_and_respects_space() {
    for (source, count) in [(134613, 2), (134614, 4)] {
        for occupied in [1, 6] {
            let mut g = game(374204);
            let mut board = vec![id(source)];
            board.extend(std::iter::repeat_n("BGS_004", occupied));
            set_board(&mut g, 0, &board);
            g.players[0].board[0].set_stats(9, 4);
            let other = stats(&g, 0)[1];
            let mut c = combat_ctx(&mut g);
            let dead = c.boards[0][0].eid;
            c.destroy(dead);
            c.resolve_deaths();
            let tokens: Vec<_> = c.boards[0]
                .iter()
                .filter(|m| m.card == cid("BGFYM_002t"))
                .collect();
            assert_eq!(tokens.len(), count.min(7 - occupied));
            // "Give them this minion's Attack" adds 9 to the printed 1.
            assert!(
                tokens
                    .iter()
                    .all(|m| (m.atk, m.hp, m.golden) == (10, 1, false) && !m.has(Kw::TAUNT))
            );
            assert!(
                c.boards[0]
                    .iter()
                    .filter(|m| m.card == cid("BGS_004"))
                    .all(|m| (m.atk, m.hp) == other)
            );
        }
    }
}

#[test]
fn holmes_empty_opponent_uses_its_own_descriptor_and_rewards_castable_coin_pouches() {
    for (source, copies) in [(136149, 1), (136150, 2)] {
        for correct in [false, true] {
            let mut g = game(374205);
            set_board(&mut g, 0, &[id(source)]);
            g.players[0].next_opponent = Some(1);
            g.players[1].seen_board.clear();
            set_board(&mut g, 1, &["BGS_004"]); // current hidden board must not leak
            g.apply(0, Action::Activate(0)).unwrap();
            let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
                panic!()
            };
            assert!(options.iter().any(|i| i.card() == cid("BG37_Giant_910t")));
            assert!(!options.iter().any(|i| i.card() == cid("BG23_HERO_303pt")));
            let choice = options
                .iter()
                .position(|i| (i.card() == cid("BG37_Giant_910t")) == correct)
                .unwrap();
            let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
            g.check_loaded().unwrap();
            g.apply(0, Action::Choose(choice)).unwrap();
            assert_eq!(g.players[0].hand.len(), if correct { copies } else { 0 });
            assert!(
                g.players[0]
                    .hand
                    .iter()
                    .all(|h| h.item.card() == cid("BG37_Giant_910t2"))
            );
            g.players[0].gold = 0;
            while !g.players[0].hand.is_empty() {
                play_last(&mut g, 0);
            }
            assert_eq!(
                g.players[0].gold,
                if correct { 3 * copies as i32 } else { 0 }
            );
        }
    }
}

#[test]
fn timewarped_amalgadon_summons_client_plant_ids_in_both_forms() {
    for (source, count) in [(136139, 2), (136140, 4)] {
        let mut g = game(374206);
        set_board(&mut g, 0, &[id(source)]);
        let mut c = combat_ctx(&mut g);
        let dead = c.boards[0][0].eid;
        c.destroy(dead);
        c.resolve_deaths();
        assert_eq!(c.boards[0].len(), count);
        assert!(
            c.boards[0]
                .iter()
                .all(|m| m.card == cid("BG_UNG_999t2t1") && (m.atk, m.hp) == (1, 1))
        );
    }
}

#[test]
fn avalanche_english_friendly_target_includes_itself_and_sale_finishes_cleanly() {
    for source in [135962, 135963] {
        let mut g = game(374207);
        set_board(&mut g, 0, &[id(source)]);
        let gold = g.players[0].gold;
        let eid = g.players[0].board[0].eid;
        g.apply(0, Action::Activate(0)).unwrap();
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!()
        };
        assert_eq!(options, &[eid]);
        g.apply(0, Action::Choose(0)).unwrap();
        assert!(g.players[0].board.is_empty());
        assert!(g.players[0].pending.is_empty());
        assert_eq!(g.players[0].gold, gold + 1);
        g.check_loaded().unwrap();
    }
}

#[test]
fn nzoth_verified_gold_reuses_three_death_sleep_cycle_without_counting_itself() {
    for golden in [false, true] {
        let mut g = game(374208);
        let d = g.players[0].deity.as_mut().unwrap();
        d.card = cid("BGFYM_009");
        d.golden = golden;
        d.atk = 10;
        d.hp = 20;
        d.awaken_after = db().get(d.card).deity_threshold;
        let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        g.check_loaded().unwrap();
        let mut c = combat_ctx(&mut g);
        for wake in 0..2 {
            for died in 1..=3 {
                let m = c.new_minion(0, cid("BGFYM_002t"));
                let eid = m.eid;
                c.boards[0].push(m);
                c.destroy(eid);
                c.resolve_deaths();
                assert_eq!(c.cs[0].deity_awakened, died == 3);
            }
            let eid = c.cs[0].deity_eid;
            let m = c.minion(eid).unwrap();
            assert_eq!(
                m.card,
                cid(if golden { "BGFYM_009_G" } else { "BGFYM_009" })
            );
            assert_eq!(m.golden, golden);
            assert!(m.has(Kw::TAUNT));
            assert_eq!(c.cstats[0].deity_wakes, wake + 1);
            c.destroy(eid);
            c.resolve_deaths();
            assert!(!c.cs[0].deity_awakened);
            assert_eq!(c.cs[0].aberration_deaths, 0);
        }
    }
}

#[test]
fn naga_spell_candidates_repeat_complete_stat_grants_and_keep_pool_gate() {
    for naga in [false, true] {
        let mut g = game(374210);
        set_board(&mut g, 0, &["BGS_004"]);
        if naga {
            g.players[0].board[0].races = Races::NAGA;
        }
        g.players[0].stats.spell_atk = 2;
        g.players[0].stats.spell_hp = 3;
        let before = stats(&g, 0)[0];
        give(&mut g, 0, "BG32_815");
        cast_on(&mut g, 0, 0);
        let n = if naga { 4 } else { 2 };
        assert_eq!(stats(&g, 0)[0], (before.0 + 3 * n, before.1 + 4 * n));
        let before = stats(&g, 0)[0];
        give(&mut g, 0, "BG35_922");
        play_last(&mut g, 0);
        let n = if naga { 2 } else { 1 };
        assert_eq!(stats(&g, 0)[0], (before.0 + 4 * n, before.1 + 5 * n));
        assert_eq!(g.players[0].stats.spells_cast, 2);
        for name in ["BG32_815", "BG35_922"] {
            assert!(!db().get(cid(name)).season_pools.spell);
        }
    }
}

#[test]
fn december_live_bans_and_unban_reach_natural_sources_in_both_content_modes() {
    use taverngym::config::ContentMode;
    for mode in [ContentMode::Implemented, ContentMode::AllVanilla] {
        let cfg = RulesConfig {
            content: mode,
            lobby_types: ["PIRATE", "BEAST", "DRAGON", "ELEMENTAL", "ABERRATION"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
            ..RulesConfig::season_372_preview()
        };
        let mut g = Game::new(374211, cfg);
        for p in 0..8 {
            g.apply(p, Action::Choose(0)).unwrap();
        }
        set_board(&mut g, 0, &[id(134577), id(134577), id(134577)]);
        assert!(g.universe.contains(&cid("BG34_320")));
        assert!(g.pool.get(cid("BG34_320")) > 0);
        for name in ["BG34_HeroPowerSpell_017", "PREVIEW_DBF_136304"] {
            assert!(!g.cfg.pools(db().get(cid(name))).timewarp);
        }
        // The actual filtered Timewarp discover source must also respect bans.
        g.with_recruit(0, |c| {
            for major in [false, true] {
                for cost in [1, 2] {
                    let discovered = taverngym::content::timewarp::discover_cards(
                        c, 0, major, cost, 1000, false,
                    );
                    assert!(!discovered.is_empty());
                    assert!(!discovered.contains(&cid("PREVIEW_DBF_136304")));
                }
                for _ in 0..16 {
                    let offered = taverngym::content::timewarp::offer(c, 0, major);
                    assert!(!offered.is_empty());
                    assert!(offered.iter().all(|(item, _)| {
                        ![cid("BG34_HeroPowerSpell_017"), cid("PREVIEW_DBF_136304")]
                            .contains(&item.card())
                    }));
                }
            }
        });
    }
}

#[test]
fn cthun_selected_from_new_season_has_client_armor_and_passive_power() {
    let cfg = RulesConfig {
        hero_pool: vec!["TB_BaconShop_HERO_29".into()],
        hero_choices: 1,
        ..RulesConfig::season_372_preview()
    };
    let mut g = Game::new(374209, cfg);
    for p in 0..8 {
        g.apply(p, Action::Choose(0)).unwrap();
    }
    assert_eq!(g.players[0].armor, 12);
    assert_eq!(db().get(cid("TB_BaconShop_HP_104")).cost, 0);
    assert!(!g.hero_power_usable(0, 0));
    set_board(&mut g, 0, &["BGS_004"]);
    let before = stats(&g, 0)[0];
    let turn = g.turn as i32;
    g.apply(0, Action::EndTurn).unwrap();
    assert_eq!(stats(&g, 0)[0], (before.0 + turn, before.1 + turn));
}
