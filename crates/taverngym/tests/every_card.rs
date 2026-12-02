//! Every card of the Season 15 pool (docs/patch_37_2/pool.roots.jsonl, status `available_preview`)
//! is handed to a seat in a real game, which then plays on with random legal actions and combats.
//! A card must not panic, stall the game or break an invariant. Random play alone never reaches
//! many cards (typed trinkets need a matching board, for instance), so this forces each one.
//! Failures are reported together, one line per card.
use serde_json::json;
use std::panic::{AssertUnwindSafe, catch_unwind};
use taverngym::actions::Action;
use taverngym::cards::{CardKind, db};
use taverngym::debug::{DebugCmd, run_debug};
use taverngym::rng::Rng;
use taverngym::{Game, RulesConfig, invariants};

fn roots() -> Vec<(String, String)> {
    include_str!("../../../docs/patch_37_2/pool.roots.jsonl")
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).expect("pool root row"))
        .filter(|r| r["status"] == "available_preview")
        .map(|r| {
            (
                r["pool"].as_str().unwrap().to_owned(),
                r["card_id"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn cmd(v: serde_json::Value) -> DebugCmd {
    serde_json::from_value(v).expect("debug command")
}

/// Random legal actions in every seat until `until_turn`; returns the first problem found.
fn drive(g: &mut Game, rng: &mut Rng, until_turn: u32) -> Option<String> {
    for _ in 0..30_000 {
        if g.is_over() || g.turn >= until_turn {
            return None;
        }
        let seats: Vec<usize> = (0..g.players.len())
            .filter(|p| g.needs_action(*p))
            .collect();
        if seats.is_empty() {
            return None;
        }
        let p = seats[rng.below(seats.len())];
        let legal = g.legal_actions(p);
        if legal.is_empty() {
            return Some(format!(
                "turn {}: p{p} needs an action but none is legal",
                g.turn
            ));
        }
        let end = Action::EndTurn.encode();
        let a = if legal.contains(&end) && rng.chance(1, 10) {
            end
        } else {
            legal[rng.below(legal.len())]
        };
        if let Err(e) = g.apply_index(p, a) {
            return Some(format!(
                "turn {}: legal action {:?} rejected: {e}",
                g.turn,
                Action::decode(a)
            ));
        }
        let bad = invariants::check(g);
        if !bad.is_empty() {
            return Some(format!("turn {}: {}", g.turn, bad.join("; ")));
        }
    }
    Some("not finished within the step cap".into())
}

/// Give `id` (golden form too for minions) to seat 0 and play on; returns the problems found.
fn exercise(seed: u64, id: &str) -> Vec<String> {
    let kind = db()
        .get(db().find(id).expect("pool root is a known card"))
        .kind;
    let variants: &[bool] = if kind == CardKind::Minion {
        &[false, true]
    } else {
        &[false]
    };
    let mut problems = vec![];
    for (i, golden) in variants.iter().enumerate() {
        let mut g = Game::new(seed + i as u64, RulesConfig::season_372_preview());
        let mut rng = Rng::new((seed + i as u64) ^ 0xC0DE_CAFE);
        let early = if kind == CardKind::Hero { 2 } else { 4 };
        if let Some(p) = drive(&mut g, &mut rng, early) {
            problems.push(format!("before giving {id}: {p}"));
            continue;
        }
        if g.is_over() {
            continue;
        }
        let give = |g: &mut Game, v: serde_json::Value| run_debug(g, cmd(v));
        let given = match kind {
            CardKind::Minion => give(
                &mut g,
                json!({"cmd":"add_minion","p":0,"zone":"board","card":id,"golden":golden}),
            )
            .and_then(|_| {
                give(
                    &mut g,
                    json!({"cmd":"add_minion","p":0,"zone":"hand","card":id,"golden":golden}),
                )
            })
            .and_then(|_| {
                give(
                    &mut g,
                    json!({"cmd":"add_minion","p":0,"zone":"shop","card":id,"golden":golden}),
                )
            }),
            CardKind::TavernSpell | CardKind::Spell => give(
                &mut g,
                json!({"cmd":"add_spell","p":0,"zone":"hand","card":id}),
            )
            .and_then(|_| {
                give(
                    &mut g,
                    json!({"cmd":"add_spell","p":0,"zone":"shop","card":id}),
                )
            }),
            CardKind::TrinketLesser | CardKind::TrinketGreater => {
                give(&mut g, json!({"cmd":"give_trinket","p":0,"card":id}))
            }
            CardKind::Hero => give(&mut g, json!({"cmd":"set_hero","p":0,"hero":id})),
            other => Err(format!("no way to hand out {other:?}")),
        };
        // A card the debug interface cannot hand out is reported, not skipped silently.
        if let Err(e) = given {
            // A full hand or board is a limit of this harness, not of the card.
            if !e.ends_with("is full") {
                problems.push(format!("could not give {id}: {e}"));
            }
            continue;
        }
        // The harness itself: the card really is where it was put.
        let (id_c, pl) = (db().find(id).unwrap(), &g.players[0]);
        let present = match kind {
            CardKind::Minion => {
                let expected = if *golden { db().golden_of(id_c) } else { id_c };
                // A third copy merges into the golden form (a triple), which goes to the hand:
                // that is the rules, not a miss.
                let golden_form = db().golden_of(expected);
                pl.board
                    .iter()
                    .any(|m| m.card == expected || m.card == golden_form)
                    || pl.hand.iter().any(|h| h.item.card() == golden_form)
            }
            CardKind::TrinketLesser | CardKind::TrinketGreater => pl.trinkets.contains(&id_c),
            CardKind::Hero => pl.hero == Some(id_c),
            _ => pl.hand.iter().any(|h| h.item.card() == id_c),
        };
        if !present {
            problems.push(format!(
                "{id}{}: not present after being given; board={:?} hand={:?}",
                if *golden { " (golden)" } else { "" },
                pl.board
                    .iter()
                    .map(|m| db().get(m.card).id.as_str())
                    .collect::<Vec<_>>(),
                pl.hand
                    .iter()
                    .map(|h| db().get(h.item.card()).id.as_str())
                    .collect::<Vec<_>>()
            ));
            continue;
        }
        let target = g.turn + 6;
        if let Some(p) = drive(&mut g, &mut rng, target) {
            problems.push(format!(
                "{id}{}: {p}",
                if *golden { " (golden)" } else { "" }
            ));
        }
    }
    problems
}

#[test]
fn every_season_card_survives_a_few_turns_of_play() {
    let cards = roots();
    assert!(cards.len() > 800, "pool roots not loaded: {}", cards.len());
    let mut failures: Vec<String> = vec![];
    for (i, (pool, id)) in cards.iter().enumerate() {
        let seed = 880_000 + (i as u64) * 7;
        match catch_unwind(AssertUnwindSafe(|| {
            (0..3u64)
                .flat_map(|rep| exercise(seed + rep * 1_000_003, id))
                .collect::<Vec<_>>()
        })) {
            Ok(problems) => failures.extend(problems.into_iter().map(|p| format!("[{pool}] {p}"))),
            Err(e) => {
                let msg = e
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                failures.push(format!("[{pool}] {id}: PANIC {msg}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} problems:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
