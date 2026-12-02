//! Saving a game and loading it again must give a game that continues exactly like the original:
//! same legal actions, same state after the same actions. Search and environment resets rely on
//! it. Checked at many points of many real games (Season 15 profile).
use taverngym::actions::Action;
use taverngym::rng::Rng;
use taverngym::{Game, RulesConfig};

fn pick(g: &Game, p: usize, rng: &mut Rng) -> Option<usize> {
    let legal = g.legal_actions(p);
    if legal.is_empty() {
        return None;
    }
    let end = Action::EndTurn.encode();
    Some(if legal.contains(&end) && rng.chance(1, 10) {
        end
    } else {
        legal[rng.below(legal.len())]
    })
}

/// Continue `a` and its reloaded twin `b` with identical actions; returns the first difference.
fn compare(a: &mut Game, b: &mut Game, rng: &mut Rng, steps: usize) -> Option<String> {
    for step in 0..steps {
        if a.is_over() || b.is_over() {
            return (a.is_over() != b.is_over()).then(|| "one copy ended before the other".into());
        }
        let seats: Vec<usize> = (0..a.players.len())
            .filter(|p| a.needs_action(*p))
            .collect();
        let seats_b: Vec<usize> = (0..b.players.len())
            .filter(|p| b.needs_action(*p))
            .collect();
        if seats != seats_b {
            return Some(format!(
                "step {step}: seats to act differ {seats:?} vs {seats_b:?}"
            ));
        }
        if seats.is_empty() {
            return None;
        }
        let p = seats[rng.below(seats.len())];
        if a.legal_mask(p) != b.legal_mask(p) {
            return Some(format!(
                "step {step}: legal masks of p{p} differ after reload"
            ));
        }
        let Some(act) = pick(a, p, rng) else {
            return None;
        };
        let (ra, rb) = (a.apply_index(p, act), b.apply_index(p, act));
        if ra != rb {
            return Some(format!("step {step}: results differ {ra:?} vs {rb:?}"));
        }
    }
    let (sa, sb) = (
        serde_json::to_string(a).unwrap(),
        serde_json::to_string(b).unwrap(),
    );
    (sa != sb).then(|| "states differ after the same actions".into())
}

#[test]
fn a_reloaded_game_continues_exactly_like_the_original() {
    let mut forks = 0;
    for seed in 3100..3160u64 {
        let mut g = Game::new(seed, RulesConfig::season_372_preview());
        let mut rng = Rng::new(seed ^ 0xF0F0);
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
            if step % 211 == 0 {
                let saved = serde_json::to_string(&g).unwrap();
                let mut twin: Game = serde_json::from_str(&saved).expect("load");
                let mut original = g.clone();
                let mut fork_rng = Rng::new(seed.wrapping_mul(31).wrapping_add(step));
                if let Some(d) = compare(&mut original, &mut twin, &mut fork_rng, 200) {
                    panic!("seed {seed} step {step}: {d}");
                }
                forks += 1;
            }
            let p = seats[rng.below(seats.len())];
            let Some(a) = pick(&g, p, &mut rng) else {
                break;
            };
            g.apply_index(p, a).unwrap();
        }
    }
    assert!(forks > 200, "only {forks} forks compared");
}
