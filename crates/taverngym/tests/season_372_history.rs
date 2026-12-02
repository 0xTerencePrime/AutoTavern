//! E35: history isolation and persistent hand transformations, not prior combat reuse.
mod common;
use common::*;
use taverngym::history::{HistoryMode, PreviousMinion, PreviousWarband, PreviousWarbands};
use taverngym::state::{HandTransform, ShopSlot};

fn history(n: usize) -> PreviousWarbands {
    let mut out = vec![None; 8];
    out[0] = Some(PreviousWarband {
        mode: HistoryMode::Solo,
        minions: (0..n)
            .map(|i| PreviousMinion {
                dbf: db()
                    .get(if i == 0 {
                        db().golden_of(cid("BG_CFM_315"))
                    } else {
                        cid("BG_CFM_315")
                    })
                    .dbf,
                attack: 41 + i as i32,
                health: 71 + i as i32,
                bonus_keywords: Kw::RESILIENT.union(Kw::DIVINE_SHIELD),
            })
            .collect(),
    });
    out
}
fn hand_turn(g: &mut Game) {
    g.with_recruit(0, |c| taverngym::content::hand_start_of_turn(c, 0));
}
fn cast(g: &mut Game, id: &str) {
    give(g, 0, id);
    play_last(g, 0);
}
fn roundtrip(g: &Game) -> Game {
    let x: Game = serde_json::from_str(&serde_json::to_string(g).unwrap()).unwrap();
    x.check_loaded().unwrap();
    x
}

#[test]
fn history_input_validates_mode_shape_identity_stats_and_keywords() {
    let cfg = RulesConfig::default();
    let h = history(7);
    let g = Game::new_with_history(373201, cfg.clone(), h.clone()).unwrap();
    assert_eq!(g.previous_warbands, h);
    assert_eq!(roundtrip(&g).previous_warbands, h);
    assert!(Game::new_with_history(1, cfg.clone(), vec![]).is_err());
    assert!(Game::new_with_history(1, cfg.clone(), history(8)).is_err());
    for (dbf, attack, hp, kw) in [
        (0, 1, 1, Kw::NONE),
        (db().get(cid("BG20_GEM")).dbf, 1, 1, Kw::NONE),
        (db().get(cid("BG_CFM_315")).dbf, -1, 1, Kw::NONE),
        (db().get(cid("BG_CFM_315")).dbf, 1, 0, Kw::NONE),
        (db().get(cid("BG_CFM_315")).dbf, 1, 1, Kw::CLEAVE),
    ] {
        let mut bad = history(1);
        bad[0].as_mut().unwrap().minions[0] = PreviousMinion {
            dbf,
            attack,
            health: hp,
            bonus_keywords: kw,
        };
        assert!(Game::new_with_history(1, cfg.clone(), bad).is_err());
    }
    assert!(serde_json::from_str::<PreviousWarbands>(r#"[{"mode":"duos","minions":[]}]"#).is_err());
    assert!(
        serde_json::from_str::<PreviousWarbands>(r#"[{"mode":"solo","minions":[],"guess":true}]"#)
            .is_err()
    );
}

#[test]
fn master_thief_discovers_physical_prior_entries_with_stats_keywords_and_golden_identity() {
    let mut g = game(373202);
    g.previous_warbands = history(3);
    g.universe.clear(); // historical/out-of-lobby/rotated identities remain available
    set_board(&mut g, 0, &["BGS_004"]);
    g.players[0].last_board = g.players[0].board.clone();
    let pool = g.pool.counts.clone();
    cast(&mut g, "BG34_Treasure_902");
    let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
        panic!("discover")
    };
    assert_eq!(options.len(), 3);
    let mut bodies: Vec<_> = options
        .iter()
        .map(|i| {
            let m = i.as_minion().unwrap();
            assert!(m.kw.has(Kw::RESILIENT) && m.kw.has(Kw::DIVINE_SHIELD));
            assert_eq!(m.shield_hits, 1);
            assert!(m.attached.is_empty() && m.deathrattle_grants.is_empty());
            assert_eq!(m.pool_copies, 0);
            (m.atk, m.hp, m.golden)
        })
        .collect();
    bodies.sort();
    assert_eq!(
        bodies,
        vec![(41, 71, true), (42, 72, false), (43, 73, false)]
    );
    assert_eq!(g.pool.counts, pool);
    let mut restored = roundtrip(&g);
    g.apply(0, Action::Choose(0)).unwrap();
    restored.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(
        serde_json::to_value(&g).unwrap(),
        serde_json::to_value(&restored).unwrap()
    );
}

#[test]
fn thief_sets_twenty_and_does_not_copy_previous_keywords_or_current_last_board() {
    let mut g = game(373203);
    g.previous_warbands = history(7);
    cast(&mut g, "BG34_Treasure_966");
    let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
        panic!()
    };
    assert_eq!(options.len(), 3);
    for item in options {
        let m = item.as_minion().unwrap();
        assert_eq!((m.atk, m.hp), (20, 20));
        assert!(!m.kw.has(Kw::RESILIENT) && !m.kw.has(Kw::DIVINE_SHIELD));
    }
    g.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(g.players[0].hand.len(), 1);
    let h = &g.players[0].hand[0];
    assert_eq!(h.item.as_minion().unwrap().atk, 20);
}

#[test]
fn history_is_private_to_its_seat_and_absent_history_never_uses_combat_memory() {
    let mut g = game(373204);
    let before = taverngym::debug::view(&g, 0);
    let obs = taverngym::obs::observe(&g, 0);
    g.previous_warbands[1] = history(7)[0].clone();
    assert_eq!(taverngym::debug::view(&g, 0), before);
    let after = taverngym::obs::observe(&g, 0);
    assert_eq!(after.floats, obs.floats);
    assert_eq!(after.cards, obs.cards);
    assert!(taverngym::debug::view(&g, 1)["me"]["previous_warband"].is_object());
    set_board(&mut g, 0, &["BG_CFM_315"]);
    g.players[0].last_board = g.players[0].board.clone();
    cast(&mut g, "BG34_Treasure_902");
    assert!(g.players[0].pending.is_empty());
    assert!(g.players[0].hand.is_empty());
}

#[test]
fn prior_input_is_reused_by_solo_reset_and_batch_reset_load_and_threads() {
    let h = history(6);
    let cfg = RulesConfig::default();
    let mut solo = taverngym::SoloEnv::new_with_history(4, cfg.clone(), 0, h.clone()).unwrap();
    solo.reset(5);
    assert_eq!(solo.game.previous_warbands, h);
    let histories = vec![h.clone(), vec![None; 8]];
    let mut a =
        taverngym::BatchEnv::new_with_history(2, 4, cfg.clone(), vec![0], 1, histories.clone())
            .unwrap();
    let mut b = taverngym::BatchEnv::new_with_history(2, 4, cfg, vec![0], 2, histories).unwrap();
    for i in 0..2 {
        assert_eq!(a.save(i).unwrap(), b.save(i).unwrap());
    }
    // Force an episode completion without deriving history from this incomplete game.
    for env in [&mut a, &mut b] {
        env.game_mut(0).unwrap().players[0].alive = false;
    }
    let mut out = vec![taverngym::SlotResult::default(); 2];
    a.step(&[0, 0], &mut out).unwrap();
    b.step(&[0, 0], &mut out).unwrap();
    assert_eq!(a.game(0).previous_warbands, h);
    assert_eq!(a.save(0).unwrap(), b.save(0).unwrap());
    b.load(1, &a.save(0).unwrap()).unwrap();
    assert_eq!(b.game(1).previous_warbands, h);
    b.game_mut(1).unwrap().players[0].alive = false;
    b.step(&[0, 0], &mut out).unwrap();
    assert_eq!(b.game(1).previous_warbands, h);
}

#[test]
fn scroll_is_recurring_preserves_physical_hand_identity_and_survives_save_and_copy() {
    let mut g = game(373205);
    let hid = give(&mut g, 0, "BG34_Treasure_610");
    let h = &mut g.players[0].hand[0];
    h.locked = 1;
    h.held = true;
    h.held_gold = 12;
    h.link = 987;
    h.group = 456;
    h.group_left = 1;
    assert_eq!(h.transform, Some(HandTransform::MinorTimewarpTwoCost));
    hand_turn(&mut g);
    let h = &g.players[0].hand[0];
    assert_ne!(h.item.card(), cid("BG34_Treasure_610"));
    assert_eq!(
        (h.hid, h.link, h.group, h.group_left, h.held_gold),
        (hid, 987, 456, 1, 12)
    );
    let mut restored = roundtrip(&g);
    for _ in 0..4 {
        hand_turn(&mut g);
        hand_turn(&mut restored);
    }
    assert_eq!(
        serde_json::to_value(&g).unwrap(),
        serde_json::to_value(&restored).unwrap()
    );
    let new = g.with_recruit(0, |c| c.give_copy_of_hand(0, hid).unwrap());
    let copy = g.players[0].hand.iter().find(|h| h.hid == new).unwrap();
    assert_eq!(copy.transform, Some(HandTransform::MinorTimewarpTwoCost));
    assert_eq!(copy.link, 0); // a copy does not reuse the source's physical paired-card identity
    hand_turn(&mut g);
    assert!(g.players[0].hand.iter().all(|h| h.transform.is_some()));
}

#[test]
fn scroll_queue_delivery_copy_and_timewarp_suspension_keep_attachment() {
    let mut g = game(373206);
    for _ in 0..10 {
        give(&mut g, 0, "BG28_810");
    }
    let hid = g.with_recruit(0, |c| {
        c.src = Some(cid("BG32_MagicItem_803"));
        c.give_card(0, cid("BG34_Treasure_610"));
        c.queued.unwrap()
    });
    assert_eq!(
        g.players[0].hand_queue_marks[0].transform,
        Some(HandTransform::MinorTimewarpTwoCost)
    );
    g.with_recruit(0, |c| {
        c.src = Some(cid("BG32_MagicItem_803"));
        c.give_copy_of_hand(0, hid);
    });
    assert_eq!(g.players[0].hand_queue.len(), 2);
    g.players[0].hand.clear();
    g.flush_hand_queue(0);
    assert!(g.players[0].hand.iter().all(|h| h.transform.is_some()));
    g.players[0].pending.push(Pending::Timewarp {
        options: vec![],
        chronum: 4,
        major: false,
    });
    hand_turn(&mut g);
    assert!(
        g.players[0]
            .hand
            .iter()
            .all(|h| h.item.card() == cid("BG34_Treasure_610"))
    );
    g.players[0].pending.clear();
    hand_turn(&mut g);
    assert!(
        g.players[0]
            .hand
            .iter()
            .all(|h| h.item.card() != cid("BG34_Treasure_610"))
    );
}

#[test]
fn scroll_transformed_minion_returns_old_pool_copy_and_triple_preserves_attachment() {
    let mut g = game(373207);
    let hid = give(&mut g, 0, "BG34_Treasure_610");
    let mut m = minion(&mut g, 0, "BG_CFM_315");
    m.eid = hid;
    g.with_recruit(0, |c| c.take_pool_copy(&mut m));
    let card = m.card;
    let held = m.pool_copies;
    let before = g.pool.get(card);
    g.players[0].hand[0].item = Item::Minion(m);
    hand_turn(&mut g);
    assert_eq!(g.pool.get(card), before + held as u16);
    // Triple inheritance is a documented preview policy for the hand enchantment.
    let mut m = minion(&mut g, 0, "BG_CFM_315");
    m.eid = hid;
    g.players[0].hand[0].item = Item::Minion(m);
    g.cfg.triple_copies = 3;
    give(&mut g, 0, "BG_CFM_315");
    give(&mut g, 0, "BG_CFM_315");
    assert_eq!(g.players[0].hand.len(), 1);
    assert!(g.players[0].hand[0].item.as_minion().unwrap().golden);
    assert_eq!(
        g.players[0].hand[0].transform,
        Some(HandTransform::MinorTimewarpTwoCost)
    );
}

fn tavern(g: &mut Game, id: &str, tier: u8) -> u32 {
    let mut m = minion(g, 0, id);
    m.tier = tier;
    let sid = m.eid;
    let mut slot = ShopSlot::new(sid, Item::Minion(m));
    slot.frozen = true;
    slot.price = Some(1);
    slot.discount = 2;
    g.players[0].shop.push(slot);
    sid
}
#[test]
fn summoner_spellcraft_keeps_tiers_and_spells_and_replaces_price_freeze_and_stats() {
    for gold in [false, true] {
        let mut g = game(373208);
        g.players[0].shop.clear();
        let card = if gold {
            db().golden_of(cid("BG34_Giant_324"))
        } else {
            cid("BG34_Giant_324")
        };
        give(&mut g, 0, &db().get(card).id);
        play_last(&mut g, 0);
        let spell = db().get(card).spellcraft.unwrap();
        assert!(
            g.players[0]
                .hand
                .iter()
                .any(|h| h.item.card() == spell && h.temporary)
        );
        set_board(&mut g, 0, &["BG_CFM_315"]);
        let t1 = cid("BG_CFM_315");
        let t2 = db()
            .iter()
            .find(|d| {
                d.is_minion()
                    && d.normal.is_none()
                    && d.tier == 2
                    && d.races.intersects(Races::BEAST)
            })
            .unwrap()
            .cid;
        g.universe = vec![t1, t2];
        g.pool.put(t1, 5);
        g.pool.put(t2, 5);
        let a = tavern(&mut g, "BGS_004", 1);
        let b = tavern(&mut g, "BGS_004", 2);
        let sid = g.alloc_eid();
        g.players[0]
            .shop
            .push(ShopSlot::new(sid, Item::spell(cid("BG28_810"))));
        g.with_recruit(0, |c| c.buff_tavern_tiers(0, 1, 2, 3, 4));
        let target = g.players[0].board[0].eid;
        g.with_recruit(0, |c| c.cast_spell(0, spell, 0, target, 0));
        assert_eq!(g.players[0].shop.len(), 3);
        assert_eq!(g.players[0].shop[2].sid, sid);
        for (i, card) in [t1, t2].into_iter().enumerate() {
            let s = &g.players[0].shop[i];
            let m = s.item.as_minion().unwrap();
            assert_eq!(m.card, card);
            assert_eq!(m.tier, i as u8 + 1);
            assert_eq!(
                (m.atk, m.hp),
                (db().get(card).atk + 3, db().get(card).hp + 4)
            );
            assert!(!s.frozen);
            assert_eq!((s.price, s.discount), (None, 0));
            assert_ne!(s.sid, if i == 0 { a } else { b });
        }
    }
}

#[test]
fn summoning_accepts_tavern_dual_all_and_typeless_targets_without_inventing_candidates() {
    for race in [Races::NONE, Races::BEAST.union(Races::NAGA), Races::ALL] {
        let mut g = game(373209);
        g.players[0].shop.clear();
        let sid = tavern(&mut g, "BG_CFM_315", 1);
        g.players[0].shop[0].item.as_minion_mut().unwrap().races = race;
        g.universe = vec![cid("BG_CFM_315")];
        let old = g.players[0].shop[0].clone();
        g.with_recruit(0, |c| c.cast_spell(0, cid("BG34_Giant_324t"), 0, sid, 0));
        if race.is_none() {
            assert_eq!(g.players[0].shop[0], old)
        } else {
            assert_ne!(g.players[0].shop[0].sid, sid);
            assert_eq!(g.players[0].shop[0].item.card(), cid("BG_CFM_315"));
        }
    }
}
