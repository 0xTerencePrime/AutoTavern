mod common;
use common::*;
use taverngym::state::ShopSlot;

fn id(dbf: u32) -> &'static str {
    db().get(db().find_dbf(dbf).unwrap()).id.as_str()
}

fn shop_minion(g: &mut Game, name: &str) {
    let m = minion(g, 0, name);
    g.players[0]
        .shop
        .push(ShopSlot::new(m.eid, Item::Minion(m)));
}

#[test]
fn vanessa_improves_only_from_minions_bought_this_turn_and_resets() {
    let mut g = game(372020);
    g.players[0].set_hero_power(0, db().find_dbf(136100).unwrap());
    g.players[0].shop.clear();
    shop_minion(&mut g, id(136260));
    let sid = g.alloc_eid();
    g.players[0]
        .shop
        .push(ShopSlot::new(sid, Item::spell(cid("BG28_810"))));
    g.players[0].gold = 20;
    g.apply(0, Action::Buy(0)).unwrap();
    g.apply(0, Action::Buy(0)).unwrap();
    give(&mut g, 0, id(134521)); // generated cards do not improve the power
    assert_eq!(g.players[0].stats.minions_bought_turn, 1);
    g.apply(0, Action::HeroPower(0)).unwrap();
    let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
        panic!()
    };
    assert!(options.iter().all(|x| db().get(x.card()).tier == 2));
    g.apply(0, Action::Choose(0)).unwrap();
    assert!(!g.hero_power_usable(0, 0));
    g.start_turn();
    assert_eq!(g.players[0].stats.minions_bought_turn, 0);
    g.apply(0, Action::HeroPower(0)).unwrap();
    let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
        panic!()
    };
    assert!(options.iter().all(|x| db().get(x.card()).tier == 1));
}

#[test]
fn future_fighter_gold_discounts_two_purchases_not_one_purchase_twice() {
    let mut g = game(372021);
    set_board(&mut g, 0, &[id(134529), id(134530), id(136409)]);
    g.with_recruit(0, |c| {
        c.run_board_hook(0, |s| s.end_of_turn, 1, "end of turn")
    });
    assert_eq!(g.players[0].stats.battlecry_discounts, [2, 1]);
    g.players[0].shop.clear();
    shop_minion(&mut g, id(136260));
    shop_minion(&mut g, "BGS_043");
    shop_minion(&mut g, "BGS_043");
    g.players[0].gold = 10;
    g.apply(0, Action::Buy(0)).unwrap();
    assert_eq!(g.players[0].stats.battlecry_discounts, [2, 1]);
    assert_eq!(g.slot_price(0, 0).unwrap().0, 0);
    let mut restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    restored.check_loaded().unwrap();
    restored.apply(0, Action::Buy(0)).unwrap();
    assert_eq!(restored.players[0].stats.battlecry_discounts, [1]);
    assert_eq!(restored.slot_price(0, 0).unwrap().0, 1);
    restored.apply(0, Action::Sell(2)).unwrap(); // aura leaves; banked discount stays
    assert_eq!(restored.slot_price(0, 0).unwrap().0, 2);
    restored.apply(0, Action::Buy(0)).unwrap();
    assert!(restored.players[0].stats.battlecry_discounts.is_empty());
}

#[test]
fn haggler_selects_two_distinct_entities_and_gold_doubles_each_reduction() {
    for (haggler, amount) in [(134573, 1), (134574, 2)] {
        let mut g = game(372022);
        set_board(&mut g, 0, &[id(haggler)]);
        g.players[0].shop.clear();
        for _ in 0..3 {
            shop_minion(&mut g, "BGS_043");
        }
        g.with_recruit(0, |c| {
            c.run_board_hook(0, |s| s.start_of_turn, 1, "start of turn")
        });
        let discounts: Vec<_> = g.players[0].shop.iter().map(|s| s.discount).collect();
        assert_eq!(discounts.iter().filter(|&&n| n == amount).count(), 2);
        assert_eq!(discounts.iter().sum::<i32>(), 2 * amount);
    }
}

#[test]
fn mycologist_learns_each_discovered_spell_in_order_without_giving_a_golden_apprentice() {
    for (source, count) in [(136342, 1), (136343, 2)] {
        let mut g = game(372023);
        set_board(&mut g, 0, &[id(source)]);
        // One eligible spell: its chosen target and stat bonus are exercised below.
        g.spell_universe = vec![cid("BG28_897")];
        g.players[0].tier = 6;
        g.players[0].gold = 10;
        g.apply(0, Action::Activate(0)).unwrap();
        assert_eq!(g.players[0].gold, 9);
        for _ in 0..count {
            g.apply(0, Action::Choose(0)).unwrap();
        }
        assert_eq!(g.players[0].hand.len(), 2 * count);
        for pair in g.players[0].hand.as_chunks::<2>().0 {
            assert_eq!(pair[0].item.card(), cid("BG28_897"));
            let a = pair[1].item.as_minion().unwrap();
            assert_eq!(a.card, cid("BG33_890t"));
            assert_eq!((a.atk, a.hp, a.golden), (1, 1, false));
            assert_eq!(a.counter, cid("BG28_897").idx() as i32 + 1);
        }
        let before = g.players[0].board[0].atk;
        g.apply(0, Action::Play { hand: 1, pos: 1 }).unwrap();
        g.apply(0, Action::Choose(0)).unwrap();
        assert_eq!(g.players[0].board[0].atk, before + 2);
    }
}

#[test]
fn picky_eater_consumes_stats_and_only_bonus_keywords_with_verified_golden_cost() {
    let mut g = game(372024);
    set_board(&mut g, 0, &[id(136443), id(135872)]);
    g.players[0].shop.clear();
    let mut food = minion(&mut g, 0, id(134521));
    food.set_stats(7, 11);
    food.give(Kw::TAUNT.union(Kw::MAGNETIC).union(Kw::STEALTH));
    g.players[0]
        .shop
        .push(ShopSlot::new(food.eid, Item::Minion(food)));
    let before = stats(&g, 0)[0];
    g.apply(0, Action::Activate(0)).unwrap();
    g.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(stats(&g, 0)[0], (before.0 + 7, before.1 + 11));
    let eater = &g.players[0].board[0];
    assert!(eater.has(Kw::TAUNT) && eater.has(Kw::RESILIENT));
    assert!(!eater.has(Kw::MAGNETIC) && !eater.has(Kw::STEALTH));
    assert_eq!(g.players[0].board[1].mission.unwrap().progress, 2);
    assert!(g.players[0].shop.is_empty());
    assert!(!g.can_activate(0, 0));
    set_board(&mut g, 0, &[id(136444)]);
    shop_minion(&mut g, id(134521));
    let before = stats(&g, 0)[0];
    let food_stats = (
        g.players[0].shop[0].item.as_minion().unwrap().atk,
        g.players[0].shop[0].item.as_minion().unwrap().hp,
    );
    let gold = g.players[0].gold;
    g.apply(0, Action::Activate(0)).unwrap();
    g.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(g.players[0].gold, gold); // official golden image: Activate (0)
    assert_eq!(
        stats(&g, 0)[0],
        (before.0 + 2 * food_stats.0, before.1 + 2 * food_stats.1)
    );
}

#[test]
fn holmes_uses_completed_opponent_snapshot_and_keeps_saved_answer_out_of_options() {
    for (source, copies) in [(136149, 1), (136150, 2)] {
        for correct in [false, true] {
            let mut g = game(372025);
            set_board(&mut g, 0, &[id(source)]);
            g.players[0].next_opponent = Some(1);
            g.players[1].seen_board = vec![minion(&mut g, 1, "BGS_043")];
            set_board(&mut g, 1, &[id(134521)]); // current hidden edits aren't the snapshot
            g.apply(0, Action::Activate(0)).unwrap();
            let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
                panic!()
            };
            assert_eq!(options.len(), 2);
            assert!(options.iter().all(|x| x.as_minion().unwrap().counter == 0));
            let choice = options
                .iter()
                .position(|x| (x.card() == cid("BGS_043")) == correct)
                .unwrap();
            let before = taverngym::obs::observe(&g, 0);
            let mut restored: Game =
                serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
            restored.check_loaded().unwrap();
            let after = taverngym::obs::observe(&restored, 0);
            assert_eq!(before.cards, after.cards);
            assert_eq!(before.floats, after.floats);
            restored.apply(0, Action::Choose(choice)).unwrap();
            assert_eq!(
                restored.players[0].hand.len(),
                if correct { copies } else { 0 }
            );
            assert!(
                restored.players[0]
                    .hand
                    .iter()
                    .all(|h| h.item.card() == cid("BGS_043"))
            );
            assert!(restored.players[0].minion_guesses.is_empty());
        }
    }
}

#[test]
fn eternus_visits_major_on_first_turn_and_locks_until_actual_gold_spent_after_power_swap() {
    let mut g = game(372026);
    g.turn = 0;
    g.players[0].set_hero_power(0, db().find_dbf(136237).unwrap());
    g.start_turn();
    assert_eq!(g.players[0].gold, 0);
    assert!(g.players[0].skipping);
    let Some(Pending::Timewarp {
        options,
        chronum,
        major,
    }) = g.players[0].pending.last()
    else {
        panic!()
    };
    assert!(*major);
    let pick = options
        .iter()
        .position(|(x, cost)| x.as_minion().is_some() && cost <= chronum)
        .unwrap();
    g.apply(0, Action::Choose(pick)).unwrap();
    if let Some(Pending::Timewarp { options, .. }) = g.players[0].pending.last() {
        let exit = options.len();
        g.apply(0, Action::Choose(exit)).unwrap();
    }
    assert_eq!(g.players[0].hand[0].held_gold, 45);
    assert_eq!(g.players[0].stats.gold_spent_total, 0); // Chronum is not Gold
    g.start_turn();
    assert!(!g.players[0].skipping);
    assert!(g.players[0].pending.is_empty()); // no second first-turn visit
    assert!(!g.legal_mask(0)[Action::Play { hand: 0, pos: 0 }.encode()]);
    g.players[0].set_hero_power(0, cid("TB_BaconShop_HP_035"));
    g.players[0].gold = 50;
    g.with_recruit(0, |c| c.spend_gold(0, 44));
    let mut saved: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    saved.check_loaded().unwrap();
    assert_eq!(saved.players[0].hand[0].held_gold, 1);
    assert!(saved.players[0].hand[0].held);
    saved.with_recruit(0, |c| c.spend_gold(0, 1));
    assert!(!saved.players[0].hand[0].held);
    assert_eq!(saved.players[0].hand[0].locked, 0);
    assert!(saved.legal_mask(0)[Action::Play { hand: 0, pos: 0 }.encode()]);
}

#[test]
fn queued_eternus_purchase_keeps_and_advances_its_own_lock_before_delivery() {
    for paid in [44, 45] {
        let mut g = game(372027);
        g.players[0].set_hero_power(0, db().find_dbf(136237).unwrap());
        for _ in 0..g.cfg.hand_size {
            give(&mut g, 0, "BG28_810");
        }
        let item = Item::Minion(minion(&mut g, 0, "BGS_043"));
        g.with_recruit(0, |c| taverngym::content::timewarp::bought(c, 0, item));
        assert_eq!(g.players[0].hand_queue.len(), 1);
        assert_eq!(g.players[0].hand_queue_marks[0].held_gold, 45);
        g.players[0].gold = 50;
        g.with_recruit(0, |c| c.spend_gold(0, paid));
        g.players[0].hand.remove(0);
        g.flush_hand_queue(0);
        assert!(g.players[0].hand_queue.is_empty());
        let delivered = g.players[0].hand.last().unwrap();
        assert_eq!(delivered.item.card(), cid("BGS_043"));
        assert_eq!(delivered.held_gold, 45 - paid);
        assert_eq!(delivered.held, paid < 45);
        assert_eq!(delivered.locked, u8::from(paid < 45));
    }
}
