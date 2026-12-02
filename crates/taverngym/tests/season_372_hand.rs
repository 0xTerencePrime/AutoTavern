//! Per-instance spell parameters, explicit copies and discard snapshots.
mod common;
use common::*;
use taverngym::{
    content,
    event::Event,
    state::{ShopSlot, SpellMods},
};

const BANANA: &str = "BG28_897";
fn id(dbf: u32) -> &'static str {
    db().get(db().find_dbf(dbf).unwrap()).id.as_str()
}
fn form(dbf: u32, golden: bool) -> &'static str {
    let c = db().find_dbf(dbf).unwrap();
    db().get(if golden { db().golden_of(c) } else { c })
        .id
        .as_str()
}
fn spell(g: &mut Game, id: &str, data: i32, atk: i32, hp: i32) -> u32 {
    g.with_recruit(0, |c| {
        c.add_to_hand(
            0,
            Item::Spell {
                card: cid(id),
                data,
                mods: SpellMods { atk, hp },
            },
        )
        .unwrap()
    })
}
fn activate(g: &mut Game, source: usize, target: u32) {
    g.apply(0, Action::Activate(source)).unwrap();
    let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
        panic!("target")
    };
    let i = options.iter().position(|x| *x == target).unwrap();
    g.apply(0, Action::Choose(i)).unwrap();
}
fn discard(g: &mut Game, hid: u32) -> Option<CardId> {
    g.with_recruit(0, |c| taverngym::recruit::discard_card(c, 0, hid))
}

#[test]
fn squirky_targets_only_stat_tavern_spells_and_keeps_instances_independent() {
    for gold in [false, true] {
        let mut g = game(372500);
        set_board(&mut g, 0, &[form(135479, gold), id(134521)]);
        give(&mut g, 0, "BG28_810");
        give(&mut g, 0, "BG20_GEM");
        give(&mut g, 0, id(134521));
        assert!(!g.legal_mask(0)[Action::Activate(0).encode()]);
        let plain = give(&mut g, 0, BANANA);
        let boosted = give(&mut g, 0, BANANA);
        g.players[0].hand.last_mut().unwrap().locked = 2;
        g.apply(0, Action::Activate(0)).unwrap();
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!()
        };
        assert_eq!(options, &vec![plain, boosted]);
        g.apply(0, Action::Choose(1)).unwrap();
        let k = if gold { 6 } else { 3 };
        assert_eq!(
            g.players[0].hand[3].item.spell_record().unwrap().mods,
            SpellMods::NONE
        );
        assert_eq!(
            g.players[0].hand[4].item.spell_record().unwrap().mods,
            SpellMods { atk: k, hp: k }
        );
        g.players[0].hand[4].locked = 0;
        let b = stats(&g, 0)[1];
        cast_on(&mut g, 0, 1);
        assert_eq!(stats(&g, 0)[1], (b.0 + 2 + k, b.1 + 2 + k));
        assert!(!g.legal_mask(0)[Action::Activate(0).encode()]);
    }
}

#[test]
fn enrichment_survives_full_copy_save_and_extra_casts_without_mutating_base_card() {
    let mut g = game(372501);
    set_board(&mut g, 0, &[id(135479), id(134521)]);
    let hid = give(&mut g, 0, BANANA);
    activate(&mut g, 0, hid);
    g.with_recruit(0, |c| {
        c.give_copy_of_hand(0, hid);
    });
    g.players[0].rewards.push(cid("BG28_Reward_501"));
    g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    let b = stats(&g, 0)[1];
    cast_on(&mut g, 0, 1);
    assert_eq!(stats(&g, 0)[1], (b.0 + 10, b.1 + 10));
    assert_eq!(
        g.players[0].hand[0].item.spell_record().unwrap().mods.atk,
        3
    );
    give(&mut g, 0, BANANA);
    cast_on(&mut g, 0, 1);
    assert_eq!(stats(&g, 0)[1], (b.0 + 14, b.1 + 14));
}

#[test]
fn tavern_gems_use_instance_and_global_bonus_while_ordinary_gems_do_not() {
    let mut g = game(372502);
    set_board(&mut g, 0, &[id(135479), id(134521)]);
    g.players[0].stats.spell_atk = 2;
    g.players[0].stats.spell_hp = 4;
    g.players[0].stats.gem_atk = 1;
    let hid = spell(&mut g, "BG20_GEM", 4, 0, 0);
    activate(&mut g, 0, hid);
    let b = stats(&g, 0)[1];
    cast_on(&mut g, 0, 1);
    assert_eq!(stats(&g, 0)[1], (b.0 + 7, b.1 + 8));
    assert_eq!(g.players[0].board[1].gems, 1);
    give(&mut g, 0, "BG20_GEM");
    cast_on(&mut g, 0, 1);
    assert_eq!(stats(&g, 0)[1], (b.0 + 9, b.1 + 9));
    assert_eq!(g.players[0].stats.tavern_spells_cast, 1);
}

#[test]
fn delayed_and_attached_growth_preserve_each_spell_parameter_record() {
    let mut g = game(372503);
    set_board(&mut g, 0, &[id(134521)]);
    let target = g.players[0].board[0].eid;
    let b = stats(&g, 0)[0];
    g.with_recruit(0, |c| {
        c.you_cast_with_mods(
            0,
            cid("BG28_814"),
            0,
            target,
            0,
            SpellMods { atk: 3, hp: 5 },
        );
        c.you_cast_with_mods(
            0,
            cid("BG28_814"),
            0,
            target,
            0,
            SpellMods { atk: 7, hp: 9 },
        );
        c.you_cast_with_mods(
            0,
            cid("BG36_883"),
            0,
            target,
            0,
            SpellMods { atk: 2, hp: 4 },
        );
    });
    g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    g.players[0].stats.won_last = true;
    g.with_recruit(0, |c| {
        c.run_board_hook(0, |s| s.end_of_turn, 1, "test");
        content::run_scheduled(c, 0);
    });
    assert_eq!(
        stats(&g, 0)[0],
        (b.0 + 4 + 6 + 10 + 6, b.1 + 7 + 8 + 12 + 10)
    );
    assert!(g.players[0].scheduled.is_empty());
}

#[test]
fn enriched_time_management_keeps_parameters_across_a_choose_one_delay() {
    let mut g = game(372504);
    set_board(&mut g, 0, &[id(134521)]);
    let b = stats(&g, 0)[0];
    g.with_recruit(0, |c| {
        c.you_cast_with_mods(0, cid("BG31_881"), 0, 0, 1, SpellMods { atk: 3, hp: 4 })
    });
    assert_eq!(stats(&g, 0)[0], b);
    g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    g.with_recruit(0, |c| content::run_scheduled(c, 0));
    assert_eq!(stats(&g, 0)[0], (b.0 + 10, b.1 + 12));
}

#[test]
fn persistent_spell_stacks_with_different_parameters_do_not_merge_or_double_fire() {
    let mut g = game(372505);
    let shop = minion(&mut g, 0, id(134521));
    let b = (shop.atk, shop.hp);
    g.players[0].shop = vec![ShopSlot::new(shop.eid, Item::Minion(shop))];
    g.with_recruit(0, |c| {
        for atk in [3, 3, 7] {
            c.you_cast_with_mods(0, cid("BG34_444"), 0, 0, 0, SpellMods { atk, hp: atk });
        }
    });
    assert_eq!(g.players[0].effects.len(), 2);
    g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    g.with_recruit(0, |c| {
        c.emit(Event::Refreshed {
            side: 0,
            auto: false,
        })
    });
    let m = g.players[0].shop[0].item.as_minion().unwrap();
    assert_eq!((m.atk, m.hp), (b.0 + 40, b.1 + 40));
}

#[test]
fn last_cast_and_old_copy_listeners_preserve_the_cast_instance() {
    for listener in ["BG34_PreMadeChamp_200", "BG28_HERO_800_Buddy"] {
        let mut g = game(372506);
        set_board(&mut g, 0, &[listener]);
        spell(&mut g, BANANA, 0, 3, 8);
        cast_on(&mut g, 0, 0);
        assert_eq!(g.players[0].hand.len(), 1);
        g.with_recruit(0, |c| content::give_last_tavern_spell(c, 0, 1));
        for h in &g.players[0].hand {
            assert_eq!(
                h.item.spell_record().unwrap().mods,
                SpellMods { atk: 3, hp: 8 }
            );
        }
        assert_eq!(
            g.players[0].stats.last_spell_cast_mods,
            SpellMods { atk: 3, hp: 8 }
        );
    }
}

#[test]
fn apprentice_learns_the_bought_instance_and_legacy_saves_keep_plain_spell_fallback() {
    for enriched in [false, true] {
        let mut g = game(372507);
        set_board(&mut g, 0, &["BG33_891"]);
        let mods = if enriched {
            SpellMods { atk: 3, hp: 4 }
        } else {
            SpellMods::NONE
        };
        g.players[0].shop = vec![ShopSlot::new(
            60000,
            Item::Spell {
                card: cid(BANANA),
                data: 0,
                mods,
            },
        )];
        g.players[0].gold = 20;
        g.apply(0, Action::Buy(0)).unwrap();
        let a = g.players[0].hand[1].item.as_minion_mut().unwrap();
        assert_eq!(a.learned_spell.unwrap().mods, mods);
        if !enriched {
            a.learned_spell = None;
        }
        let b = stats(&g, 0)[0];
        play_last(&mut g, 0);
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!()
        };
        let i = options
            .iter()
            .position(|x| *x == g.players[0].board[0].eid)
            .unwrap();
        g.apply(0, Action::Choose(i)).unwrap();
        assert_eq!(stats(&g, 0)[0], (b.0 + 2 + mods.atk, b.1 + 2 + mods.hp));
    }
}

#[test]
fn reflector_recasts_on_left_of_original_target_and_preserves_parameters() {
    for golden in [false, true] {
        for count_effects in [false, true] {
            let mut g = game(372508);
            g.cfg.effect_casts_count = count_effects;
            set_board(&mut g, 0, &[form(135970, golden), id(134521), id(134521)]);
            let b = stats(&g, 0);
            spell(&mut g, BANANA, 0, 3, 4);
            cast_on(&mut g, 0, 2);
            let k = if golden { 2 } else { 1 };
            assert_eq!(
                stats(&g, 0),
                vec![
                    b[0],
                    (b[1].0 + 5 * k, b[1].1 + 6 * k),
                    (b[2].0 + 5, b[2].1 + 6)
                ]
            );
            assert_eq!(
                g.players[0].stats.spells_cast,
                if count_effects { 1 + k } else { 1 }
            );
            spell(&mut g, BANANA, 0, 1, 1);
            cast_on(&mut g, 0, 0); // No minion left of the original target.
            assert_eq!(stats(&g, 0)[1], (b[1].0 + 5 * k, b[1].1 + 6 * k));
        }
    }
}

#[test]
fn reflector_ignores_non_tavern_spells_and_illegal_left_targets() {
    let mut g = game(372509);
    set_board(&mut g, 0, &[id(135970), id(134521), "BG33_891"]);
    let b = stats(&g, 0);
    give(&mut g, 0, "BG20_GEM");
    cast_on(&mut g, 0, 2);
    assert_eq!(stats(&g, 0)[1], b[1]);
    // Timewarped Conch can target Murlocs only; the left minion is not one.
    give(&mut g, 0, "BG34_Treasure_951");
    cast_on(&mut g, 0, 2);
    assert_eq!(g.players[0].board.len(), 4);
    assert_eq!(
        g.players[0]
            .board
            .iter()
            .filter(|m| m.card == cid("BG33_891"))
            .count(),
        2
    );
    assert_eq!(stats(&g, 0)[1], b[1]);
}

#[test]
fn voidpriest_copies_full_discarded_items_once_per_allowance_and_resets_next_turn() {
    for gold in [false, true] {
        let mut g = game(372510);
        set_board(&mut g, 0, &[form(136286, gold)]);
        let mut hid = spell(&mut g, BANANA, 4, 5, 7);
        let limit = if gold { 6 } else { 3 };
        for i in 0..=limit {
            assert_eq!(discard(&mut g, hid), Some(cid(BANANA)));
            if i < limit {
                let h = &g.players[0].hand[0];
                assert_ne!(h.hid, hid);
                assert_eq!(
                    h.item.spell_record().unwrap().mods,
                    SpellMods { atk: 5, hp: 7 }
                );
                hid = h.hid;
            } else {
                assert!(g.players[0].hand.is_empty());
            }
        }
        g.with_recruit(0, |c| c.run_board_hook(0, |s| s.start_of_turn, 1, "test"));
        let m = give(&mut g, 0, id(134521));
        let old = g.players[0].hand[0].item.as_minion_mut().unwrap();
        old.set_stats(19, 27);
        old.kw = Kw::TAUNT.union(Kw::RESILIENT);
        discard(&mut g, m);
        let copy = g.players[0].hand[0].item.as_minion().unwrap();
        assert_eq!(
            (copy.atk, copy.hp, copy.kw),
            (19, 27, Kw::TAUNT.union(Kw::RESILIENT))
        );
    }
}

#[test]
fn tumor_uses_discarded_body_and_bonus_keywords_without_stealth_or_spell_stats() {
    for gold in [false, true] {
        let mut g = game(372511);
        set_board(&mut g, 0, &[form(136274, gold)]);
        let b = stats(&g, 0)[0];
        let hid = give(&mut g, 0, id(134521));
        let m = g.players[0].hand[0].item.as_minion_mut().unwrap();
        m.set_stats(13, 29);
        m.hp = 20;
        m.kw = Kw::TAUNT.union(Kw::RESILIENT).union(Kw::STEALTH);
        discard(&mut g, hid);
        let k = if gold { 2 } else { 1 };
        assert_eq!(stats(&g, 0)[0], (b.0 + 13 * k, b.1 + 29 * k));
        let m = &g.players[0].board[0];
        assert!(m.kw.has(Kw::TAUNT) && m.kw.has(Kw::RESILIENT));
        assert!(!m.kw.has(Kw::STEALTH));
        let hid = spell(&mut g, BANANA, 0, 90, 90);
        discard(&mut g, hid);
        assert_eq!(stats(&g, 0)[0], (b.0 + 13 * k, b.1 + 29 * k));
    }
}

#[test]
fn duke_scales_in_all_zones_only_after_actual_discards_and_future_copies_resync() {
    for gold in [false, true] {
        let mut g = game(372512);
        let name = form(136270, gold);
        set_board(&mut g, 0, &[name]);
        give(&mut g, 0, name);
        let m = minion(&mut g, 0, name);
        g.players[0].shop = vec![ShopSlot::new(m.eid, Item::Minion(m))];
        let b = stats(&g, 0)[0];
        let coin = give(&mut g, 0, "BG28_810");
        g.players[0].hand[1].locked = 1;
        assert_eq!(discard(&mut g, coin), None);
        assert_eq!(stats(&g, 0)[0], b);
        g.players[0].hand[1].locked = 0;
        discard(&mut g, coin);
        let k = if gold { 8 } else { 4 };
        let future = minion(&mut g, 0, name);
        for m in [
            &g.players[0].board[0],
            g.players[0].hand[0].item.as_minion().unwrap(),
            g.players[0].shop[0].item.as_minion().unwrap(),
            &future,
        ] {
            assert_eq!((m.atk, m.hp), (b.0 + k, b.1 + k));
        }
        g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        g.with_recruit(0, |c| c.bump_player_stat(0, |_| {}));
        assert_eq!(stats(&g, 0)[0], (b.0 + k, b.1 + k));
    }
}

#[test]
fn discarded_enriched_sludge_casts_twice_and_voidpriest_retains_its_parameters() {
    let mut g = game(372513);
    set_board(&mut g, 0, &[id(136286)]);
    let b = stats(&g, 0)[0];
    let h = spell(&mut g, "BG36_301t", 0, 3, 4);
    discard(&mut g, h);
    assert_eq!(stats(&g, 0)[0], (b.0 + 8, b.1 + 10));
    assert_eq!(g.players[0].stats.tavern_spells_cast, 2);
    assert_eq!(
        g.players[0].hand[0].item.spell_record().unwrap().mods,
        SpellMods { atk: 3, hp: 4 }
    );
}

#[test]
fn concierge_price_mask_and_payment_share_the_same_eligibility_and_aura() {
    let mut g = game(372514);
    set_board(&mut g, 0, &[id(136300), form(136300, true)]);
    g.players[0].shop = vec![
        ShopSlot::new(60000, Item::spell(cid("BG28_886"))),
        ShopSlot::new(60001, Item::spell(cid("BG28_830"))),
    ];
    let base = db().get(cid("BG28_886")).cost;
    assert_eq!(g.slot_price(0, 0).unwrap().0, (base - 3).max(0));
    assert_eq!(
        g.slot_price(0, 1).unwrap().0,
        db().get(cid("BG28_830")).cost
    );
    g.players[0].shop[0].price = Some(5);
    g.players[0].shop[0].discount = 1;
    assert_eq!(g.slot_price(0, 0).unwrap().0, 1);
    g.players[0].gold = 0;
    assert!(!g.legal_mask(0)[Action::Buy(0).encode()]);
    g.players[0].gold = 1;
    assert!(g.legal_mask(0)[Action::Buy(0).encode()]);
    g.apply(0, Action::Buy(0)).unwrap();
    assert_eq!(g.players[0].gold, 0);
    g.apply(0, Action::Sell(1)).unwrap();
    assert_eq!(g.spell_price(0, cid("BG28_886")), (base - 1).max(0));
}

#[test]
fn scrapsmith_battlecry_and_deathrattle_generate_independent_keyword_gems() {
    for gold in [false, true] {
        let mut g = game(372515);
        set_board(&mut g, 0, &[form(135966, gold), "BG20_100", id(134521)]);
        let eid = g.players[0].board[0].eid;
        g.with_recruit(0, |c| {
            c.trigger_battlecry(0, eid, 0, 0);
            c.destroy(eid);
            c.resolve_deaths();
        });
        assert_eq!(g.players[0].hand.len(), if gold { 4 } else { 2 });
        for h in &g.players[0].hand {
            let r = h.item.spell_record().unwrap();
            assert_eq!(r.card, cid("BG20_GEM"));
            assert!((1..=3).contains(&r.data));
        }
        let data = g.players[0]
            .hand
            .last()
            .unwrap()
            .item
            .spell_record()
            .unwrap()
            .data;
        cast_on(&mut g, 0, 0);
        let kw = match data {
            1 => Kw::TAUNT,
            2 => Kw::DIVINE_SHIELD,
            _ => Kw::REBORN,
        };
        assert!(g.players[0].board[0].kw.has(kw));
        let before = g.players[0].board[1].kw;
        cast_on(&mut g, 0, 1);
        assert_eq!(g.players[0].board[1].kw, before);
    }
}

#[test]
fn observations_and_debug_distinguish_spell_instances_without_revealing_other_hands() {
    use taverngym::obs::*;
    let mut g = game(372516);
    spell(&mut g, BANANA, 0, 3, 7);
    let first = observe(&g, 0);
    let offset = GLOBAL_F
        + N_QUESTS * QUEST_F
        + PENDING_KINDS
        + taverngym::actions::N_BOARD * MINION_F
        + SPELL_MODS_OFFSET;
    assert_eq!(&first.floats[offset..offset + 2], &[0.3, 0.7]);
    if let Item::Spell { mods, .. } = &mut g.players[0].hand[0].item {
        mods.atk = 5;
    }
    let second = observe(&g, 0);
    assert_ne!(first.floats, second.floats);
    give(&mut g, 1, BANANA);
    if let Item::Spell { mods, .. } = &mut g.players[1].hand[0].item {
        mods.atk = 900;
        mods.hp = 900;
    }
    assert_eq!(second.floats, observe(&g, 0).floats);
    let view = taverngym::debug::view(&g, 0);
    assert!(view.to_string().contains("spell_mods"));
}

#[test]
fn next_combat_spell_instances_keep_separate_bonuses() {
    let mut g = game(372517);
    set_board(&mut g, 0, &[id(134521)]);
    let b = stats(&g, 0)[0];
    g.with_recruit(0, |c| {
        for atk in [3, 7] {
            c.you_cast_with_mods(0, cid("BG28_519"), 0, 0, 0, SpellMods { atk, hp: atk });
        }
    });
    g = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    g.cfg.record_log = true;
    set_board(&mut g, 1, &[id(134521)]);
    g.simulate_combat(0, Some(1), None);
    let start = &g.last_frames[1].boards[0][0];
    assert_eq!((start.atk, start.hp), (b.0 + 14, b.1 + 12));
    assert!(g.players[0].effects.is_empty());
    assert_eq!(stats(&g, 0)[0], b);
}

#[test]
fn stat_spell_script_gaps_are_limited_to_the_documented_inactive_legacy_cards() {
    // Definitions retained for old saves, not counted as season coverage. E26 lists
    // these historical gaps; newly reachable ones require implementation before enabling.
    let historical = [
        "BG28_602",
        "BG28_885",
        "BG32_814",
        "BG33_112",
        "BG33_248",
        "BG33_898",
        "BG33_899",
        "BG34_Treasure_901",
        "BG34_Treasure_906",
        "BG35_149",
        "BG35_952",
    ];
    let missing: Vec<_> = db()
        .iter()
        .filter(|d| d.stat_spell)
        .filter(|d| taverngym::script::script(d.cid).is_none_or(|s| s.spell.is_none()))
        .filter(|d| {
            d.reachable || d.pools.spell || d.pools.timewarp || !historical.contains(&d.id.as_str())
        })
        .map(|d| d.id.as_str())
        .collect();
    assert!(
        missing.is_empty(),
        "stat spell target without an effect: {missing:?}"
    );
}
