//! Discriminating checks for all ten published 37.2 Battlegrounds bug-fix bullets.
//! E43 distinguishes newly reproduced defects from behavior already correct here.
mod common;
use common::*;
use taverngym::state::ShopSlot;

fn shop(g: &mut Game, id: &str) -> u32 {
    let m = minion(g, 0, id);
    let sid = m.eid;
    g.players[0].shop = vec![ShopSlot::new(sid, Item::Minion(m))];
    g.players[0].shop[0].item.as_minion().unwrap().eid
}

#[test]
fn volumizer_triple_applies_the_global_aura_once_and_keeps_individual_buffs() {
    let mut g = game(373910);
    g.players[0].stats.volumizer_atk = 6;
    g.players[0].stats.volumizer_hp = 4;
    set_board(&mut g, 0, &["BG34_170t"; 3]);
    assert_eq!(stats(&g, 0), vec![(9, 5); 3]);
    let eid = g.players[0].board[0].eid;
    g.with_recruit(0, |c| c.buff(eid, 2, 3));
    g.cfg.triple_copies = 3;
    g.with_recruit(0, |c| c.check_triples(0));
    let m = g.players[0].hand[0].item.as_minion().unwrap();
    assert!(m.golden);
    assert_eq!((m.atk, m.hp), (14, 9)); // 6/2 base + 6/4 global + 2/3 individual
}

#[test]
fn siren_copy_keeps_one_volumizer_aura_and_receives_future_growth() {
    let mut g = game(373911);
    g.players[0].stats.volumizer_atk = 6;
    g.players[0].stats.volumizer_hp = 4;
    let eid = shop(&mut g, "BG34_170t");
    give(&mut g, 0, "BG27_514t");
    play_last(&mut g, 0);
    let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
        panic!("shop target");
    };
    let pick = options.iter().position(|x| *x == eid).unwrap();
    g.apply(0, Action::Choose(pick)).unwrap();
    assert_eq!(
        g.players[0]
            .hand
            .iter()
            .map(|h| db().get(h.item.card()).id.as_str())
            .collect::<Vec<_>>(),
        vec!["BG34_170t"]
    );
    let m = g.players[0].hand[0].item.as_minion().unwrap();
    assert_eq!((m.atk, m.hp), (9, 5));
    g.with_recruit(0, |c| c.bump_player_stat(0, |s| s.volumizer_atk += 3));
    let m = g.players[0].hand[0].item.as_minion().unwrap();
    assert_eq!((m.atk, m.hp), (12, 5));
}

#[test]
fn siren_normal_and_golden_exclude_both_zarjira_forms_and_copy_the_live_shop_body() {
    for golden in [false, true] {
        for excluded in ["BG27_514", "BG27_514_G"] {
            let mut g = game(373942);
            shop(&mut g, excluded);
            let spell = if golden { "BG27_514t_G" } else { "BG27_514t" };
            give(&mut g, 0, spell);
            assert!(g.apply(0, Action::Play { hand: 0, pos: 0 }).is_err());
            assert_eq!(g.players[0].hand.len(), 1);
            let eid = shop(&mut g, "BG34_170t");
            g.players[0].shop[0]
                .item
                .as_minion_mut()
                .unwrap()
                .add_stats(2, 3);
            play_last(&mut g, 0);
            let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
                panic!("copy target");
            };
            assert_eq!(options, &vec![eid]);
            g.apply(0, Action::Choose(0)).unwrap();
            assert_eq!(g.players[0].hand.len(), if golden { 2 } else { 1 });
            for h in &g.players[0].hand {
                let m = h.item.as_minion().unwrap();
                assert_eq!((m.atk, m.hp), (5, 4));
                assert_ne!(m.eid, eid);
            }
            assert_eq!(g.players[0].shop.len(), 1, "copy does not buy the original");
        }
    }
}

#[test]
fn siren_golden_overflow_returns_the_unused_pool_copy() {
    let mut g = game(373943);
    // This historical source is tested explicitly even when Mechs are absent
    // from the random lobby; pool ownership needs two real available copies.
    g.pool.put(cid("BG34_170t"), 2);
    shop(&mut g, "BG34_170t");
    for _ in 0..9 {
        give(&mut g, 0, "BG28_897");
    }
    give(&mut g, 0, "BG27_514t_G");
    let before = g.pool.get(cid("BG34_170t"));
    assert!(before >= 2);
    play_last(&mut g, 0);
    g.apply(0, Action::Choose(0)).unwrap();
    assert_eq!(g.players[0].hand.len(), 10);
    assert_eq!(
        g.players[0]
            .hand
            .iter()
            .filter(|h| h.item.card() == cid("BG34_170t"))
            .count(),
        1
    );
    assert_eq!(g.pool.get(cid("BG34_170t")), before - 1);
}

#[test]
fn zarjira_spellcraft_gives_the_right_spell_without_activating_a_seasonal_root() {
    for (body, spell) in [("BG27_514", "BG27_514t"), ("BG27_514_G", "BG27_514t_G")] {
        let mut g = game(373944);
        give(&mut g, 0, body);
        play_last(&mut g, 0);
        assert!(
            g.players[0]
                .hand
                .iter()
                .any(|h| h.item.card() == cid(spell) && h.temporary)
        );
        let pools = RulesConfig::season_372_preview().pools(db().get(cid(body)));
        assert!(!pools.minion && !pools.tier7);
    }
}

#[test]
fn first_turn_stat_setting_keeps_the_volumizer_aura() {
    let mut g = game(373912);
    assert_eq!(g.turn, 1);
    g.players[0].stats.volumizer_atk = 6;
    g.players[0].stats.volumizer_hp = 4;
    set_board(&mut g, 0, &["BG34_170t"]);
    let eid = g.players[0].board[0].eid;
    g.with_recruit(0, |c| c.set_stats(eid, 10, 11));
    assert_eq!(stats(&g, 0), vec![(16, 15)]);
    g.with_recruit(0, |c| c.bump_player_stat(0, |s| s.volumizer_atk += 1));
    assert_eq!(stats(&g, 0), vec![(17, 15)]);
}

#[test]
fn henchman_rewards_the_second_combat_kill_but_not_recruit_kills() {
    for combat in [false, true] {
        let mut g = game(373913);
        set_board(&mut g, 0, &["TB_BaconShop_HERO_45_Buddy"]);
        set_board(&mut g, 1, &["BGS_004", "BGS_004"]);
        let boards = [g.players[0].board.clone(), g.players[1].board.clone()];
        let mut c = Ctx::new(&mut g, boards, [Some(0), Some(1)], combat);
        let a = c.boards[0][0].eid;
        let victims: Vec<_> = c.boards[1].iter().map(|m| m.eid).collect();
        for v in victims {
            c.damage(a, v, 100);
            c.resolve_deaths();
        }
        assert_eq!(c.g.players[0].hand.len(), usize::from(combat));
        if combat {
            assert_eq!(c.g.players[0].hand[0].item.card(), cid("BGS_004"));
        }
    }
}

#[test]
fn talent_scout_is_playable_without_another_buddy_or_a_target() {
    let mut g = game(373914);
    set_board(&mut g, 0, &[]);
    g.players[0].shop.clear();
    give(&mut g, 0, "BG25_HERO_105_Buddy");
    play_last(&mut g, 0);
    assert_eq!(g.players[0].board.len(), 1);
    assert!(g.players[0].pending.is_empty());
    assert!(!g.players[0].board[0].golden);
}

#[test]
fn tier_six_triple_reward_never_fills_a_choice_with_tier_five() {
    for seed in 373915..373935 {
        let mut g = game(seed);
        g.players[0].tier = 5;
        assert!(g.universe.iter().any(|id| db().get(*id).tier == 5));
        assert!(g.universe.iter().any(|id| db().get(*id).tier == 6));
        g.with_recruit(0, |c| taverngym::content::give_triple_reward(c, 0));
        play_last(&mut g, 0);
        let Some(Pending::Discover { options, .. }) = g.players[0].pending.last() else {
            panic!("tier 6 discover");
        };
        assert!(!options.is_empty());
        assert!(options.iter().all(|item| db().get(item.card()).tier == 6));
    }
}

#[test]
fn two_sous_chef_stickers_allow_two_extra_hero_power_uses() {
    let mut g = game(373935);
    set_board(&mut g, 0, &["BGS_004"]);
    g.set_hero_power(0, 0, cid("TB_BaconShop_HP_001"));
    g.players[0].trinkets = vec![cid("BG35_MagicItem_801"); 2];
    let before = stats(&g, 0)[0];
    for _ in 0..3 {
        g.players[0].gold = 10;
        assert!(g.can_hero_power(0, 0));
        g.apply(0, Action::HeroPower(0)).unwrap();
        let Some(Pending::Target { options, .. }) = g.players[0].pending.last() else {
            panic!("power target");
        };
        let i = options
            .iter()
            .position(|x| *x == g.players[0].board[0].eid)
            .unwrap();
        g.apply(0, Action::Choose(i)).unwrap();
    }
    assert!(!g.can_hero_power(0, 0));
    assert_eq!(stats(&g, 0)[0], (before.0 + 6, before.1 + 6));
}

#[test]
fn nguyen_keeps_offering_powers_after_a_rat_king_turn() {
    let mut g = game(373936);
    g.set_hero_power(0, 0, cid("BG20_HERO_202p"));
    let Some(Pending::HeroPowerChoice { options, .. }) = g.players[0].pending.last_mut() else {
        panic!("Nguyen offer");
    };
    *options = vec![cid("TB_BaconShop_HP_041")];
    g.apply(0, Action::Choose(0)).unwrap();
    for _ in 0..2 {
        end_turn_all(&mut g);
        let Some(Pending::HeroPowerChoice { options, slot }) = g.players[0].pending.last() else {
            panic!("next Nguyen offer");
        };
        assert_eq!((*slot, options.len()), (0, 2));
        g.apply(0, Action::Choose(0)).unwrap();
    }
}

#[test]
fn gearblade_does_not_cast_on_shop_mechs_when_the_warband_has_none() {
    let mut g = game(373937);
    set_board(&mut g, 0, &["BGS_004"]);
    shop(&mut g, "BG26_146");
    g.players[0].trinkets.push(cid("BG36_MagicItem_812"));
    let before = g.players[0].shop[0].item.as_minion().unwrap().clone();
    g.apply(0, Action::EndTurn).unwrap();
    let after = g.players[0].shop[0].item.as_minion().unwrap();
    assert_eq!((after.atk, after.hp), (before.atk, before.hp));
    assert_eq!(g.players[0].stats.tavern_spells_cast, 0);
}

#[test]
fn glambot_ignores_enemy_casts_and_rewards_its_owners_combat_cast() {
    let mut g = game(373938);
    set_board(&mut g, 0, &["BG36_853", "BG26_146"]);
    set_board(&mut g, 1, &["BG26_146"]);
    let mut c = combat_ctx(&mut g);
    let mine = c.boards[0][1].eid;
    let foe = c.boards[1][0].eid;
    let before = c.boards[0][1].atk;
    let enemy_before = c.boards[1][0].atk;
    c.you_cast(1, cid("BG36_624"), 0, foe, 0);
    assert_eq!(c.minion(mine).unwrap().atk, before);
    assert_eq!(c.minion(foe).unwrap().atk, enemy_before + 4);
    c.you_cast(0, cid("BG36_624"), 0, mine, 0);
    assert_eq!(c.minion(mine).unwrap().atk, before + 4 + 5);
}

#[test]
fn urzul_sticker_consumption_also_applies_consuming_claw() {
    let mut g = game(373939);
    set_board(&mut g, 0, &["BG26_524"]); // no Wrath Weaver on-play growth
    shop(&mut g, "BGS_004");
    let food = g.players[0].shop[0].item.as_minion_mut().unwrap();
    food.set_stats(2, 3);
    food.give(Kw::TAUNT.union(Kw::RESILIENT));
    g.players[0].trinkets = vec![cid("BG35_MagicItem_154"), cid("BG36_MagicItem_801")];
    let before = stats(&g, 0)[0];
    give(&mut g, 0, "BGS_004");
    play_last(&mut g, 0);
    assert_eq!(stats(&g, 0)[0], (before.0 + 7, before.1 + 8));
    assert!(g.players[0].board[0].has(Kw::TAUNT));
    assert!(g.players[0].board[0].has(Kw::RESILIENT));
    assert!(g.players[0].shop.is_empty());
}

#[test]
fn cleave_venom_only_kills_the_direct_target_and_preserves_shielded_venom() {
    for shielded in [false, true] {
        let mut g = game(373940);
        set_board(&mut g, 0, &["BG36_345"]);
        set_board(&mut g, 1, &["BG36_345"; 3]);
        g.players[0].board[0].set_stats(1, 100);
        g.players[0].board[0].give(Kw::CLEAVE.union(Kw::VENOMOUS));
        for m in &mut g.players[1].board {
            m.set_stats(0, 100);
        }
        if shielded {
            g.players[1].board[1].give(Kw::DIVINE_SHIELD);
        }
        let mut c = combat_ctx(&mut g);
        let a = c.boards[0][0].eid;
        let ids: Vec<_> = c.boards[1].iter().map(|m| m.eid).collect();
        taverngym::combat::do_attack(&mut c, 0, a, ids[1]);
        c.resolve_deaths();
        assert_eq!(c.boards[1].len(), if shielded { 3 } else { 2 });
        for i in [0, 2] {
            assert_eq!(c.minion(ids[i]).unwrap().hp, 99);
        }
        assert_eq!(c.minion(a).unwrap().has(Kw::VENOMOUS), shielded);
        assert_eq!(c.cstats[0].venom_kills, u16::from(!shielded));
    }
}

#[test]
fn cleave_still_deals_lethal_numeric_damage_and_retains_legacy_poisonous() {
    for poisonous in [false, true] {
        let mut g = game(373941);
        set_board(&mut g, 0, &["BG36_345"]);
        set_board(&mut g, 1, &["BG36_345"; 3]);
        g.players[0].board[0].set_stats(if poisonous { 1 } else { 100 }, 100);
        g.players[0].board[0].give(Kw::CLEAVE.union(if poisonous {
            Kw::POISONOUS
        } else {
            Kw::VENOMOUS
        }));
        for m in &mut g.players[1].board {
            m.set_stats(0, 50);
        }
        let mut c = combat_ctx(&mut g);
        let (a, d) = (c.boards[0][0].eid, c.boards[1][1].eid);
        taverngym::combat::do_attack(&mut c, 0, a, d);
        c.resolve_deaths();
        assert!(c.boards[1].is_empty());
    }
}
