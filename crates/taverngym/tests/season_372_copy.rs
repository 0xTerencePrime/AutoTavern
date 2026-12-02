//! Temporary copied hooks, captured bodies, and permanent summon attachments.
mod common;
use common::*;
use taverngym::{
    script::{Hook, minion_has},
    state::{DeathrattleEffect, DeathrattleGrant, ShopSlot},
};

fn card(dbf: u32) -> CardId {
    db().find_dbf(dbf).unwrap()
}
fn id(dbf: u32) -> &'static str {
    db().get(card(dbf)).id.as_str()
}
fn form(dbf: u32, golden: bool) -> &'static str {
    db().get(if golden {
        db().golden_of(card(dbf))
    } else {
        card(dbf)
    })
    .id
    .as_str()
}
fn activate(g: &mut Game, board: usize, target: Option<u32>) {
    g.apply(0, Action::Activate(board)).unwrap();
    if let Some(target) = target {
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!()
        };
        let i = options.iter().position(|x| *x == target).unwrap();
        g.apply(0, Action::Choose(i)).unwrap();
    }
}
fn choose_all(g: &mut Game) {
    while g.players[0].pending.last().is_some() {
        g.apply(0, Action::Choose(0)).unwrap();
    }
}
fn corpse(g: &mut Game, board: usize) {
    let eid = g.players[0].board[board].eid;
    g.with_recruit(0, |c| {
        c.destroy(eid);
        c.resolve_deaths();
    });
}
fn grant(source: CardId, expires_on_turn: Option<u32>) -> DeathrattleGrant {
    DeathrattleGrant {
        source,
        effect: DeathrattleEffect::SummonCard {
            card: cid("BG_ICC_026t"),
            copies: 1,
        },
        expires_on_turn,
    }
}

#[test]
fn chameleon_discovers_and_copies_normal_hooks_without_golden_host_multiplication() {
    for gold in [false, true] {
        let mut g = game(372600);
        set_board(&mut g, 0, &[form(136106, gold)]);
        g.players[0].tier = 6;
        g.players[0].gold = 10;
        g.universe = vec![card(136125)];
        g.pool.put(card(136125), 20);
        activate(&mut g, 0, None);
        assert_eq!(g.players[0].gold, 8);
        assert_eq!(g.players[0].pending.len(), if gold { 2 } else { 1 });
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        choose_all(&mut g);
        let n = if gold { 2 } else { 1 };
        assert_eq!(g.players[0].hand.len(), n);
        assert_eq!(g.players[0].board[0].deathrattle_grants.len(), n);
        assert!(minion_has(&g.players[0].board[0], Hook::Deathrattle));
        corpse(&mut g, 0);
        assert_eq!(
            g.players[0]
                .hand
                .iter()
                .filter(|h| h.item.card() == card(105752))
                .count(),
            2 * n
        );
    }
}

#[test]
fn discover_keeps_the_exact_source_and_missing_source_does_not_redirect_to_a_copy() {
    for remove_source in [false, true] {
        let mut g = game(372601);
        set_board(&mut g, 0, &[id(136106), id(136106)]);
        g.players[0].tier = 6;
        g.players[0].gold = 10;
        g.universe = vec![card(136125)];
        g.pool.put(card(136125), 20);
        let source = g.players[0].board[1].eid;
        activate(&mut g, 1, None);
        assert!(
            matches!(g.players[0].pending.last(),Some(Pending::Discover {source_eid:Some(e),..}) if *e==source)
        );
        if remove_source {
            g.players[0].board.pop();
        }
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        choose_all(&mut g);
        assert!(g.players[0].board[0].deathrattle_grants.is_empty());
        assert_eq!(g.players[0].hand.len(), 1);
        if !remove_source {
            assert_eq!(g.players[0].board[1].deathrattle_grants.len(), 1);
        }
    }
}

#[test]
fn chameleon_full_hand_still_copies_the_discovered_hook_and_empty_pool_copies_nothing() {
    for empty in [false, true] {
        let mut g = game(372602);
        set_board(&mut g, 0, &[id(136106)]);
        g.players[0].tier = 6;
        g.players[0].gold = 10;
        g.universe = if empty {
            vec![card(134521)]
        } else {
            vec![card(136125)]
        };
        g.pool.put(card(136125), 20);
        for _ in 0..10 {
            give(&mut g, 0, "BG28_810");
        }
        activate(&mut g, 0, None);
        choose_all(&mut g);
        assert_eq!(g.players[0].hand.len(), 10);
        assert_eq!(
            g.players[0].board[0].deathrattle_grants.len(),
            usize::from(!empty)
        );
    }
}

#[test]
fn copied_hook_obeys_titus_and_first_deathrattle_multiplier() {
    let mut g = game(372603);
    set_board(&mut g, 0, &[id(136106), "BG25_354"]);
    g.players[0].tier = 6;
    g.players[0].gold = 10;
    g.universe = vec![card(136125)];
    g.pool.put(card(136125), 20);
    activate(&mut g, 0, None);
    choose_all(&mut g);
    g.players[0].hand.clear();
    g.players[0].trinkets.push(cid("BG30_MagicItem_700"));
    {
        let mut c = combat_ctx(&mut g);
        let eid = c.boards[0][0].eid;
        c.destroy(eid);
        c.resolve_deaths();
    }
    // 2 Bananas per copied normal hook, Titus + first-deathrattle trinket = 3 runs.
    assert_eq!(
        g.players[0]
            .hand
            .iter()
            .filter(|h| h.item.card() == card(105752))
            .count(),
        6
    );
}

#[test]
fn temporary_grants_expire_on_board_hand_shop_and_protected_queue_but_permanent_grants_remain() {
    let mut g = game(372604);
    set_board(&mut g, 0, &[id(136106)]);
    let end = g.turn + 1;
    g.players[0].board[0].deathrattle_grants =
        vec![grant(card(136106), Some(end)), grant(card(136022), None)];
    let m = g.players[0].board[0].clone();
    g.with_recruit(0, |c| {
        let copy = c.full_copy(&m);
        c.add_to_hand(0, Item::Minion(copy));
    });
    let mut shop = minion(&mut g, 0, id(136106));
    shop.deathrattle_grants = m.deathrattle_grants.clone();
    let mut slot = ShopSlot::new(shop.eid, Item::Minion(shop));
    slot.frozen = true;
    g.players[0].shop = vec![slot];
    for _ in 1..10 {
        give(&mut g, 0, "BG28_810");
    }
    let mut queued = minion(&mut g, 0, id(136106));
    queued.deathrattle_grants = m.deathrattle_grants.clone();
    g.players[0].hand_queue.push(Item::Minion(queued));
    g.start_turn();
    for m in [
        &g.players[0].board[0],
        g.players[0].hand[0].item.as_minion().unwrap(),
        g.players[0].shop[0].item.as_minion().unwrap(),
        g.players[0].hand_queue[0].as_minion().unwrap(),
    ] {
        assert_eq!(m.deathrattle_grants.len(), 1);
        assert_eq!(m.deathrattle_grants[0].expires_on_turn, None);
    }
}

#[test]
fn graverobber_captures_a_full_body_and_resummons_fresh_identities_in_both_forms() {
    for gold in [false, true] {
        let mut g = game(372605);
        set_board(&mut g, 0, &[form(136016, gold), id(134521)]);
        let target = g.players[0].board[1].eid;
        let m = &mut g.players[0].board[1];
        m.set_stats(13, 23);
        m.hp = 19;
        m.give(Kw::TAUNT);
        activate(&mut g, 0, Some(target));
        assert_eq!(g.players[0].board.len(), 1);
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        corpse(&mut g, 0);
        assert_eq!(g.players[0].board.len(), if gold { 2 } else { 1 });
        for m in &g.players[0].board {
            assert_eq!((m.card, m.atk, m.hp), (card(134521), 13, 23));
            assert_ne!(m.eid, target);
            assert!(m.has(Kw::TAUNT));
        }
        if gold {
            assert_ne!(g.players[0].board[0].eid, g.players[0].board[1].eid);
        }
    }
}

#[test]
fn graverobber_destroyed_target_resolves_its_own_deathrattle_before_returning_later() {
    let mut g = game(372606);
    set_board(&mut g, 0, &[id(136016), id(136125)]);
    let target = g.players[0].board[1].eid;
    activate(&mut g, 0, Some(target));
    assert_eq!(g.players[0].hand.len(), 2);
    corpse(&mut g, 0);
    assert_eq!(g.players[0].hand.len(), 2); // Summoning doesn't trigger Deathrattle.
    assert_eq!(g.players[0].board[0].card, card(136125));
    corpse(&mut g, 0);
    assert_eq!(g.players[0].hand.len(), 4);
}

#[test]
fn graverobber_expires_and_does_not_replay_a_snapshot_after_its_deadline() {
    let mut g = game(372607);
    set_board(&mut g, 0, &[id(136016), id(134521)]);
    let target = g.players[0].board[1].eid;
    activate(&mut g, 0, Some(target));
    let stale = g.players[0].board[0].clone();
    g.start_turn();
    assert!(!minion_has(&g.players[0].board[0], Hook::Deathrattle));
    g.with_recruit(0, |c| c.run_deathrattles(0, &stale, 0));
    assert_eq!(g.players[0].board.len(), 1);
}

#[test]
fn nightmare_grants_a_summon_effect_and_preserves_normal_or_golden_identity() {
    for gold in [false, true] {
        let mut g = game(372608);
        set_board(&mut g, 0, &[form(136022, gold), "BG_ICC_026t", id(134521)]);
        let expected = g.players[0].board[0].card;
        corpse(&mut g, 0);
        assert_eq!(g.players[0].board[0].deathrattle_grants.len(), 1);
        assert!(g.players[0].board[1].deathrattle_grants.is_empty());
        corpse(&mut g, 0);
        assert_eq!(
            g.players[0]
                .board
                .iter()
                .filter(|m| m.card == expected)
                .count(),
            1
        );
    }
}

#[test]
fn nightmare_cannot_choose_itself_when_triggered_alive_and_no_undead_means_no_grant() {
    let mut g = game(372609);
    set_board(&mut g, 0, &[id(136022), id(134521)]);
    let host = g.players[0].board[0].clone();
    g.with_recruit(0, |c| c.run_deathrattles(0, &host, 0));
    assert!(
        g.players[0]
            .board
            .iter()
            .all(|m| m.deathrattle_grants.is_empty())
    );
}

#[test]
fn fish_copies_snapshot_payload_and_expiry_rather_than_only_the_source_card() {
    let mut g = game(372610);
    set_board(&mut g, 0, &[id(136016), id(134521), "TB_BaconShop_HP_105t"]);
    let target = g.players[0].board[1].eid;
    activate(&mut g, 0, Some(target));
    let mut c = combat_ctx(&mut g);
    let grave = c.boards[0][0].eid;
    let fish = c.boards[0][1].eid;
    c.destroy(grave);
    c.resolve_deaths();
    assert_eq!(c.minion(fish).unwrap().deathrattle_grants.len(), 1);
    assert!(c.minion(fish).unwrap().gained_dr.is_empty());
    c.destroy(fish);
    c.resolve_deaths();
    assert_eq!(
        c.boards[0]
            .iter()
            .filter(|m| m.card == card(134521))
            .count(),
        2
    );
}

#[test]
fn whirl_o_tron_copies_granted_payloads_with_its_normal_and_golden_multiplicity() {
    for gold in [false, true] {
        let mut g = game(372611);
        let whirl = if gold {
            db().get(db().golden_of(cid("BG21_HERO_030_Buddy")))
                .id
                .as_str()
        } else {
            "BG21_HERO_030_Buddy"
        };
        set_board(&mut g, 0, &[id(136016), id(134521), whirl]);
        let target = g.players[0].board[1].eid;
        activate(&mut g, 0, Some(target));
        let mut c = combat_ctx(&mut g);
        let e = c.boards[0][1].eid;
        c.run_board_hook(0, |s| s.start_of_combat, 1, "test");
        assert_eq!(
            c.minion(e).unwrap().deathrattle_grants.len(),
            if gold { 2 } else { 1 }
        );
        c.destroy(e);
        c.resolve_deaths();
        assert_eq!(
            c.boards[0]
                .iter()
                .filter(|m| m.card == card(134521))
                .count(),
            if gold { 2 } else { 1 }
        );
    }
}

#[test]
fn triple_merges_lifetimes_without_turning_copied_normal_hooks_golden() {
    let mut g = game(372612);
    set_board(&mut g, 0, &[id(136106)]);
    g.players[0].tier = 6;
    g.players[0].gold = 10;
    g.universe = vec![card(136125)];
    g.pool.put(card(136125), 20);
    activate(&mut g, 0, None);
    choose_all(&mut g);
    g.players[0].hand.clear();
    let m = g.players[0].board[0].clone();
    g.cfg.triple_copies = 3;
    g.with_recruit(0, |c| {
        for _ in 0..2 {
            let copy = c.full_copy(&m);
            c.add_to_hand(0, Item::Minion(copy));
        }
    });
    let gold = g.players[0].hand[0].item.as_minion().unwrap();
    assert!(gold.golden);
    assert_eq!(gold.deathrattle_grants.len(), 3);
    assert!(
        gold.deathrattle_grants
            .iter()
            .all(|g| matches!(g.effect,DeathrattleEffect::Copy(c) if c==card(136125)))
    );
    play_last(&mut g, 0);
    g.players[0].hand.clear();
    corpse(&mut g, 0);
    assert_eq!(g.players[0].hand.len(), 6);
}

#[test]
fn magnetic_transfer_keeps_temporary_grants_and_drops_them_next_turn() {
    let mut g = game(372613);
    set_board(&mut g, 0, &["BG_TTN_401"]);
    let target = g.players[0].board[0].eid;
    let mut magnet = minion(&mut g, 0, "BG_BOT_563");
    magnet
        .deathrattle_grants
        .push(grant(card(136106), Some(g.turn + 1)));
    g.with_recruit(0, |c| {
        taverngym::recruit::magnetize_onto(c, 0, target, magnet)
    });
    assert_eq!(g.players[0].board[0].deathrattle_grants.len(), 1);
    g.start_turn();
    assert!(g.players[0].board[0].deathrattle_grants.is_empty());
}

#[test]
fn ordinary_reborn_drops_grants_while_enchantment_preserving_reborn_keeps_them() {
    for keep in [false, true] {
        let mut g = game(372614);
        set_board(&mut g, 0, &[id(134521)]);
        let end = g.turn + 1;
        let m = &mut g.players[0].board[0];
        m.deathrattle_grants.push(grant(card(136106), Some(end)));
        m.give(Kw::REBORN);
        if keep {
            m.attached.push(cid("BG36_MidGameEffect_000t12"));
        }
        let mut c = combat_ctx(&mut g);
        let eid = c.boards[0][0].eid;
        c.destroy(eid);
        c.resolve_deaths();
        let reborn = c.boards[0].iter().find(|m| m.card == card(134521)).unwrap();
        assert_eq!(reborn.deathrattle_grants.len(), usize::from(keep));
    }
}

#[test]
fn repeated_captures_are_flat_and_survive_default_json_depth_limits() {
    let mut g = game(372615);
    set_board(&mut g, 0, &[id(136016)]);
    let mut captured = minion(&mut g, 0, id(134521));
    for _ in 0..150 {
        let key = g.capture_minion(captured);
        captured = minion(&mut g, 0, id(134521));
        captured.deathrattle_grants.push(DeathrattleGrant {
            source: card(136016),
            effect: DeathrattleEffect::SummonSnapshot {
                snapshot: key,
                copies: 1,
            },
            expires_on_turn: None,
        });
    }
    g.players[0].board[0].deathrattle_grants = captured.deathrattle_grants;
    let encoded = serde_json::to_string(&g).unwrap();
    assert!(
        encoded.len() < 800_000,
        "captured bodies should not expand recursively"
    );
    g = serde_json::from_str(&encoded).unwrap();
    g.check_loaded().unwrap();
    corpse(&mut g, 0);
    assert_eq!(g.players[0].board[0].card, card(134521));
    assert_eq!(g.players[0].board[0].deathrattle_grants.len(), 1);
}

#[test]
fn missing_and_cyclic_capture_references_are_rejected_on_load() {
    let mut g = game(372616);
    set_board(&mut g, 0, &[id(136016)]);
    let captured = minion(&mut g, 0, id(134521));
    let key = g.capture_minion(captured);
    let record = DeathrattleGrant {
        source: card(136016),
        effect: DeathrattleEffect::SummonSnapshot {
            snapshot: key,
            copies: 1,
        },
        expires_on_turn: None,
    };
    g.players[0].board[0]
        .deathrattle_grants
        .push(record.clone());
    g.check_loaded().unwrap();
    let old = g.minion_snapshots.remove(&key).unwrap();
    assert!(g.check_loaded().unwrap_err().contains("missing captured"));
    let mut cycle = (*old).clone();
    cycle.deathrattle_grants.push(record);
    g.minion_snapshots.insert(key, std::sync::Arc::new(cycle));
    assert!(g.check_loaded().unwrap_err().contains("older records"));
}

#[test]
fn mapped_ghost_keeps_effects_from_its_last_turn_while_living_owner_expires_them() {
    let mut g = game(372617);
    set_board(&mut g, 0, &[id(134521)]);
    set_board(&mut g, 1, &[id(134521)]);
    let end = g.turn + 1;
    for p in 0..2 {
        g.players[p].board[0]
            .deathrattle_grants
            .push(grant(card(136106), Some(end)));
    }
    g.players[1].alive = false;
    g.players[1].placement = 8;
    let ghost = g.players[1].board.clone();
    g.start_turn();
    assert!(g.players[0].board[0].deathrattle_grants.is_empty());
    let boards = [g.players[0].board.clone(), ghost];
    let mut c = Ctx::new(&mut g, boards, [Some(0), None], true);
    c.ghost_of[1] = Some(1);
    let eid = c.boards[1][0].eid;
    c.destroy(eid);
    c.resolve_deaths();
    assert_eq!(c.boards[1].len(), 1);
    assert_eq!(c.boards[1][0].card, cid("BG_ICC_026t"));
}

#[test]
fn public_view_resolves_visible_captures_without_dumping_other_players_payloads() {
    let mut g = game(372618);
    set_board(&mut g, 0, &[id(136016), id(134521)]);
    let target = g.players[0].board[1].eid;
    activate(&mut g, 0, Some(target));
    let hidden = minion(&mut g, 1, id(136022));
    let secret = g.capture_minion(hidden);
    set_board(&mut g, 1, &[id(136016)]);
    g.players[1].board[0]
        .deathrattle_grants
        .push(DeathrattleGrant {
            source: card(136016),
            effect: DeathrattleEffect::SummonSnapshot {
                snapshot: secret,
                copies: 1,
            },
            expires_on_turn: None,
        });
    let view = taverngym::debug::public_view(&g, 0);
    let entries = view["captured_minions"].as_object().unwrap();
    assert_eq!(entries.len(), 1);
    assert!(!entries.contains_key(&secret.to_string()));
    assert_eq!(entries.values().next().unwrap()["id"], id(134521));
}

#[test]
fn captured_combat_summons_do_not_reserve_pool_copies_but_hand_copies_still_do() {
    for full in [false, true] {
        let mut g = game(372621);
        set_board(&mut g, 0, &[id(136016)]);
        g.pool.put(card(136260), 10);
        let body = minion(&mut g, 0, id(136260));
        let snapshot = g.capture_minion(body.clone());
        let turn = g.turn;
        g.players[0].board[0]
            .deathrattle_grants
            .push(DeathrattleGrant {
                source: card(136016),
                effect: DeathrattleEffect::SummonSnapshot {
                    snapshot,
                    copies: 2,
                },
                expires_on_turn: Some(turn + 1),
            });
        if full {
            for _ in 0..6 {
                let m = minion(&mut g, 0, id(134521));
                g.players[0].board.push(m);
            }
        }
        let boards = [g.players[0].board.clone(), vec![]];
        let before = g.pool.get(card(136260));
        let mut c = Ctx::new(&mut g, boards, [Some(0), None], true);
        let host = c.boards[0][0].clone();
        c.run_deathrattles(0, &host, 1);
        assert_eq!(c.g.pool.get(card(136260)), before);
        for m in c.boards[0].iter().filter(|m| m.card == card(136260)) {
            assert_eq!(m.pool_copies, 0);
            assert!(m.pool_parts.is_empty());
        }
        let copy = c.full_copy(&body);
        c.add_to_hand(0, Item::Minion(copy));
        assert_eq!(c.g.pool.get(card(136260)), before - 1);
    }
}

#[test]
fn fresh_copy_never_duplicates_mixed_pool_provenance_when_pool_is_empty() {
    let mut g = game(372622);
    let mut body = minion(&mut g, 0, id(134521));
    body.pool_copies = 3;
    body.pool_parts = vec![(card(134521), 2), (card(136260), 1)];
    while g.pool.take(card(134521)) {}
    g.with_recruit(0, |c| {
        let copy = c.full_copy(&body);
        assert_eq!(copy.pool_copies, 0);
        assert!(copy.pool_parts.is_empty());
    });
}
