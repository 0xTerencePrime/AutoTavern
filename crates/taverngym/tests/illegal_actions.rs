//! An agent may send any action index. An action the legal mask forbids must be rejected and
//! leave the game state exactly as it was, with one deliberate exception: `Play` with a position
//! other than the mask's (the engine clamps it, TavernBench relies on that, and `Env::step`
//! rejects masked actions before they reach the engine). Anything else the mask forbids but
//! `apply` accepts is a real mismatch.
use taverngym::actions::{Action, N_ACTIONS};
use taverngym::rng::Rng;
use taverngym::{Game, RulesConfig};

fn snapshot(g: &Game) -> String {
    serde_json::to_string(g).unwrap()
}

/// Try every action the mask forbids for `p`; returns descriptions of the mismatches.
fn try_illegal(g: &mut Game, p: usize) -> Vec<String> {
    let mask = g.legal_mask(p);
    let before = snapshot(g);
    let describe = |g: &Game| {
        let pl = &g.players[p];
        format!(
            "hand={:?} board={} gold={} pending={} skipping={} actions_this_turn={} tier={}",
            pl.hand
                .iter()
                .map(|h| (
                    taverngym::cards::db().get(h.item.card()).id.clone(),
                    h.locked
                ))
                .collect::<Vec<_>>(),
            pl.board.len(),
            pl.gold,
            pl.pending.len(),
            pl.skipping,
            pl.actions_this_turn,
            pl.tier
        )
    };
    let ctx = describe(g);
    let mut bad = vec![];
    for a in (0..N_ACTIONS).filter(|a| !mask[*a]) {
        if g.apply_index(p, a).is_ok() {
            if matches!(Action::decode(a), Some(Action::Play { .. })) {
                // Known clamping alias: put the state back and go on.
                *g = serde_json::from_str(&before).unwrap();
                continue;
            }
            bad.push(format!(
                "p{p}: action {a} {:?} is masked illegal but was accepted; before: {ctx}",
                Action::decode(a)
            ));
            return bad; // the state may have changed: stop trying on this state
        }
        if snapshot(g) != before {
            bad.push(format!(
                "p{p}: rejected action {a} {:?} still changed the state",
                Action::decode(a)
            ));
            return bad;
        }
    }
    // Out-of-range indices are rejected too.
    for a in [N_ACTIONS, N_ACTIONS + 1, usize::MAX] {
        if g.apply_index(p, a).is_ok() || snapshot(g) != before {
            bad.push(format!(
                "p{p}: out-of-range action {a} was not rejected cleanly"
            ));
        }
    }
    bad
}

#[test]
fn illegal_actions_are_rejected_without_side_effects() {
    let mut problems = vec![];
    let mut checked = 0u32;
    for seed in 7000..7010u64 {
        let mut g = Game::new(seed, RulesConfig::season_372_preview());
        let mut rng = Rng::new(seed ^ 0xABAD_1DEA);
        for step in 0..6000u64 {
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
            if step % 150 == 0 {
                checked += 1;
                // The acting seat, and a seat that does not need to act (all actions illegal).
                problems.extend(try_illegal(&mut g, p));
                if let Some(idle) = (0..g.players.len()).find(|q| !g.needs_action(*q)) {
                    problems.extend(try_illegal(&mut g, idle));
                }
                if !problems.is_empty() {
                    problems.push(format!("seed {seed} step {step}"));
                    break;
                }
            }
            let legal = g.legal_actions(p);
            if legal.is_empty() {
                break;
            }
            let a = legal[rng.below(legal.len())];
            g.apply_index(p, a).unwrap();
        }
        if !problems.is_empty() {
            break;
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
    assert!(checked > 30, "only {checked} states checked");
}
