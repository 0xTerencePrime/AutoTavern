//! Announced pool membership, explicit rollout and shared-source reachability.
mod common;
use common::*;
use taverngym::cards::{CardKind, Pools};
use taverngym::config::{ContentMode, PoolProfile};

fn seasonal(seed: u64, types: &[&str]) -> Game {
    let cfg = RulesConfig {
        hero_pool: vec!["TB_BaconShop_HERO_34".into()],
        hero_choices: 1,
        lobby_types: types.iter().map(|s| s.to_string()).collect(),
        start_gold: 30,
        ..RulesConfig::season_372_preview()
    };
    cfg.validate().unwrap();
    let mut g = Game::new(seed, cfg);
    for p in 0..g.players.len() {
        g.apply(p, Action::Choose(0)).unwrap();
    }
    g
}

fn member(pools: Pools, name: &str) -> bool {
    match name {
        "minion" => pools.minion,
        "tier7" => pools.tier7,
        "spell" => pools.spell,
        "hero" => pools.hero,
        "trinket" => pools.trinket,
        "timewarp" => pools.timewarp,
        _ => panic!("bad pool"),
    }
}

#[test]
fn reviewed_roots_match_exactly_and_quarantine_is_independent_of_content_mode() {
    let rows: Vec<serde_json::Value> = include_str!("../../../docs/patch_37_2/pool.roots.jsonl")
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    let mut active = std::collections::BTreeSet::new();
    for row in rows {
        let id = row["card_id"].as_str().unwrap();
        let name = row["pool"].as_str().unwrap();
        let d = db().get(cid(id));
        let available = row["status"] == "available_preview";
        for mode in [ContentMode::Implemented, ContentMode::AllVanilla] {
            let cfg = RulesConfig {
                content: mode,
                ..RulesConfig::season_372_preview()
            };
            assert_eq!(
                member(cfg.pools(d), name),
                available,
                "{id}/{name}/{mode:?}"
            );
        }
        if available {
            assert!(active.insert((id.to_owned(), name.to_owned())));
            let script = d.hero_power.unwrap_or(d.cid);
            assert!(taverngym::script::implemented(script), "{id}");
            if let Some(gold) = d.golden {
                assert!(taverngym::script::implemented(gold), "{id} gold");
            }
        }
    }
    for d in db().iter() {
        for name in ["minion", "tier7", "spell", "hero", "trinket", "timewarp"] {
            assert_eq!(
                member(d.season_pools, name),
                active.contains(&(d.id.clone(), name.to_owned())),
                "{}/{name}",
                d.id
            );
        }
    }
    assert_eq!(active.len(), 860); // 865 roots: 3 cross-check holds and 2 official bans.
}

#[test]
fn default_pool_is_unchanged_and_new_lobby_filters_include_spell_associations() {
    let plain = RulesConfig::default();
    assert_eq!(plain.pool_profile, PoolProfile::Baseline);
    assert!(!plain.timewarp_enabled);
    assert_eq!(
        (plain.lesser_trinket_turn, plain.greater_trinket_turn),
        (6, 9)
    );
    assert!(plain.pools(db().get(cid("BG36_181"))).minion); // Air Baller, now rotated
    assert!(!plain.pools(db().get(cid("PREVIEW_DBF_134521"))).minion);
    let g = seasonal(373701, &["DRAGON", "BEAST", "MURLOC", "DEMON", "PIRATE"]);
    assert!(g.universe.contains(&cid("PREVIEW_DBF_134521")));
    assert!(g.universe.contains(&cid("BG_CFM_315"))); // returning Alleycat
    assert!(!g.universe.contains(&cid("BG36_181")));
    assert!(
        !g.universe
            .iter()
            .any(|id| db().get(*id).id.starts_with("BG36_360"))
    );
    assert!(g.universe.contains(&cid("PREVIEW_DBF_134533"))); // E44 picture-backed golden
    assert!(g.spell_universe.contains(&cid("PREVIEW_DBF_136015"))); // Dragonstorm
    assert!(!g.spell_universe.contains(&cid("PREVIEW_DBF_135222"))); // no Elementals
    assert!(!g.spell_universe.contains(&cid("PREVIEW_DBF_135260"))); // no Undead
    let restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
    assert_eq!(restored.cfg.pool_profile, PoolProfile::Season372Preview);
    assert_eq!(g.universe, restored.universe);
    let global = taverngym::obs::details::observe(&g, 0).remove(0);
    assert_eq!(
        global.values[global
            .columns
            .iter()
            .position(|c| *c == "pool_profile")
            .unwrap()],
        1
    );
}

#[test]
fn hero_type_bans_and_removals_follow_the_selected_profile() {
    let g = seasonal(
        373702,
        &["ABERRATION", "PIRATE", "DEMON", "DRAGON", "BEAST"],
    );
    let ids: Vec<_> = g.lobby_heroes().map(|c| c.id.as_str()).collect();
    for id in ["TB_BaconShop_HERO_27", "TB_BaconShop_HERO_49"] {
        assert!(!ids.contains(&id));
    }
    for id in ["BG34_HERO_000", "BG34_HERO_004", "BG31_HERO_005"] {
        assert!(ids.contains(&id), "{id}");
    }
    assert!(ids.contains(&"PREVIEW_DBF_136099")); // Vanessa
    assert!(ids.contains(&"PREVIEW_DBF_136236")); // explicit Eternus ambiguity
    let mut legacy = g.cfg.clone();
    legacy.pool_profile = PoolProfile::Baseline;
    let old = Game::new(373702, legacy);
    let ids: Vec<_> = old.lobby_heroes().map(|c| c.id.as_str()).collect();
    assert!(!ids.contains(&"BG34_HERO_000"));
    assert!(!ids.contains(&"BG34_HERO_004"));
    assert!(ids.contains(&"TB_BaconShop_HERO_27"));
}

#[test]
fn gallery_associations_and_mandatory_subsets_have_separate_effects() {
    let g = seasonal(
        373705,
        &["DEMON", "DRAGON", "ELEMENTAL", "MURLOC", "PIRATE"],
    );
    assert!(!g.lobby_heroes().any(|c| c.id == "TB_BaconShop_HERO_38")); // Mukla: Beast association
    assert!(!g.trinket_universe.contains(&cid("BG36_MagicItem_400"))); // Aberration subset
    let mut cfg = g.cfg.clone();
    cfg.hero_type_filter = false;
    let unrestricted = Game::new(373705, cfg);
    assert!(
        unrestricted
            .lobby_heroes()
            .any(|c| c.id == "TB_BaconShop_HERO_38")
    );
    assert!(!unrestricted.lobby_heroes().any(|c| c.id == "BG36_HERO_000")); // mandatory, even with optional filter off
    let ab = seasonal(
        373706,
        &["ABERRATION", "BEAST", "DEMON", "DRAGON", "MURLOC"],
    );
    assert!(ab.lobby_heroes().any(|c| c.id == "TB_BaconShop_HERO_38"));
    assert!(ab.trinket_universe.contains(&cid("BG36_MagicItem_400")));
}

#[test]
fn seasonal_turns_open_timewarps_but_no_ordinary_trinket_offer() {
    let mut g = seasonal(373703, &["DEMON", "DRAGON", "BEAST", "MURLOC", "PIRATE"]);
    for turn in 1..=9 {
        assert_eq!(g.turn, turn);
        for p in 0..g.players.len() {
            assert!(
                !g.players[p].greater_offered,
                "ordinary Greater offer at turn {turn}"
            );
            assert!(
                !g.players[p]
                    .pending
                    .iter()
                    .any(|x| matches!(x, Pending::Trinket { .. }))
            );
            if matches!(turn, 6 | 9) {
                let Some(Pending::Timewarp { major, options, .. }) = g.players[p].pending.last()
                else {
                    panic!("missing Timewarp turn {turn}")
                };
                assert_eq!(*major, turn == 9);
                let leave = options.len();
                g.apply(p, Action::Choose(leave)).unwrap();
            } else {
                assert!(g.players[p].pending.is_empty());
            }
        }
        if turn < 9 {
            for p in 0..g.players.len() {
                if g.needs_action(p) {
                    g.apply(p, Action::EndTurn).unwrap();
                }
            }
        }
    }
}

#[test]
fn special_hero_trinkets_remain_available_without_ordinary_schedule() {
    for (power, turn, kind) in [
        ("BG30_HERO_304p", 5, CardKind::TrinketLesser),
        ("BG32_HERO_002p", 8, CardKind::TrinketGreater),
    ] {
        let mut g = seasonal(373704, &["DEMON", "DRAGON", "BEAST", "MURLOC", "PIRATE"]);
        g.players[0].pending.clear();
        g.players[0].gold = 30;
        g.turn = turn;
        g.players[0].set_hero_power(0, cid(power));
        g.with_recruit(0, |c| {
            c.run_player_hook(0, |s| s.start_of_turn, "hero trinket test")
        });
        let Some(Pending::Trinket { options, .. }) = g.players[0].pending.last() else {
            panic!("missing hero trinkets")
        };
        assert!(!options.is_empty());
        assert!(
            options
                .iter()
                .all(|id| db().get(*id).kind == kind && g.cfg.pools(db().get(*id)).trinket)
        );
        assert!(g.trinket_universe.contains(&cid("BG32_MagicItem_803"))); // returning Macaw Portrait
        assert!(!g.trinket_universe.contains(&cid("BG36_MagicItem_423"))); // removed Volumizer Portrait
    }
}
