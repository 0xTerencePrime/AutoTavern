//! The simulator never offers Naga Tavern spells: not in the Tavern, not in a hand, not as a
//! Discover option, whatever the lobby (confirmed by the maintainer). Checked with random play,
//! also in lobbies where Naga are forced in.
use std::collections::BTreeSet;
use taverngym::actions::Action;
use taverngym::cards::{CardId, cid};
use taverngym::rng::Rng;
use taverngym::state::{Item, Pending};
use taverngym::{Game, RulesConfig};

/// Naga-themed Tavern spells: Spitescale Special, Shifting Tide, Queen's Command and the
/// Timewarped Special (every one of them, in both forms).
const NAGA_TAVERN_SPELLS: [&str; 4] = ["BG28_606", "BG32_815", "BG35_922", "BG34_Treasure_950"];

fn forbidden() -> BTreeSet<CardId> {
    let d = taverngym::cards::db();
    NAGA_TAVERN_SPELLS
        .iter()
        .flat_map(|id| {
            let c = cid(id);
            [c, d.golden_of(c)]
        })
        .collect()
}

fn offenders(g: &Game, bad: &BTreeSet<CardId>) -> Vec<String> {
    let mut found = vec![];
    for p in &g.players {
        let mut check = |where_: &str, item: &Item| {
            if let Item::Spell { card, .. } = item
                && bad.contains(card)
            {
                found.push(format!(
                    "p{} {where_}: {}",
                    p.id,
                    taverngym::cards::db().get(*card).id
                ));
            }
        };
        p.shop.iter().for_each(|s| check("shop", &s.item));
        p.hand.iter().for_each(|h| check("hand", &h.item));
        for pending in &p.pending {
            if let Pending::Discover { options, .. } = pending {
                options.iter().for_each(|o| check("discover", o));
            }
        }
    }
    found
}

/// Returns the offenders found and how many Naga minions were seen in a Tavern (control count).
fn play(seed: u64, cfg: RulesConfig, bad: &BTreeSet<CardId>) -> (Vec<String>, u32) {
    let mut g = Game::new(seed, cfg);
    let mut rng = Rng::new(seed ^ 0xA6A6);
    let mut naga_seen = 0u32;
    for _ in 0..30_000 {
        if g.is_over() {
            break;
        }
        let seats: Vec<usize> = (0..g.players.len())
            .filter(|p| g.needs_action(*p))
            .collect();
        if seats.is_empty() {
            break;
        }
        let p = seats[rng.below(seats.len())];
        let legal = g.legal_actions(p);
        if legal.is_empty() {
            break;
        }
        let end = Action::EndTurn.encode();
        let a = if legal.contains(&end) && rng.chance(1, 10) {
            end
        } else {
            legal[rng.below(legal.len())]
        };
        g.apply_index(p, a).unwrap();
        naga_seen += g
            .players
            .iter()
            .flat_map(|q| q.shop.iter().filter_map(|s| s.item.as_minion()))
            .filter(|m| m.races.intersects(taverngym::types::Races::NAGA))
            .count() as u32;
        let found = offenders(&g, bad);
        if !found.is_empty() {
            let found = found
                .into_iter()
                .map(|f| format!("seed {seed} turn {}: {f}", g.turn));
            return (found.collect(), naga_seen);
        }
    }
    (vec![], naga_seen)
}

#[test]
fn naga_tavern_spells_never_appear_anywhere() {
    let bad = forbidden();
    let mut problems = vec![];
    let mut naga_in_naga_lobbies = 0;
    for seed in 0..60u64 {
        // Default lobbies, and lobbies with Naga always in.
        let plain = RulesConfig::season_372_preview();
        let with_naga = RulesConfig {
            lobby_types: vec!["NAGA".into()],
            ..RulesConfig::season_372_preview()
        };
        problems.extend(play(seed, plain, &bad).0);
        let (found, seen) = play(1000 + seed, with_naga, &bad);
        problems.extend(found);
        naga_in_naga_lobbies += seen;
    }
    assert!(problems.is_empty(), "{problems:#?}");
    assert!(
        naga_in_naga_lobbies > 1000,
        "control: Naga minions barely appeared ({naga_in_naga_lobbies}), the test would prove nothing"
    );
}
