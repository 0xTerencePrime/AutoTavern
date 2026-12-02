//! Batched-environment throughput, without Python: where a call's time goes, and how it scales
//! with the worker threads.
//! `cargo run --release --example batch_bench -- [games] [seconds]`
use std::time::{Duration, Instant};
use taverngym::actions::N_ACTIONS;
use taverngym::obs::{OBS_CARDS, OBS_FLOATS};
use taverngym::rng::Rng;
use taverngym::{BatchEnv, RulesConfig, SlotResult};

fn bench(games: usize, threads: usize, secs: f64) -> (f64, f64, f64) {
    let mut env = BatchEnv::new(
        games,
        1,
        RulesConfig::season_372_preview(),
        vec![0],
        threads,
    )
    .unwrap();
    let n = env.n_slots();
    let (mut floats, mut cards) = (vec![0f32; n * OBS_FLOATS], vec![0i32; n * OBS_CARDS]);
    let (mut masks, mut ready) = (vec![0u8; n * N_ACTIONS], vec![0u8; n]);
    let mut out = vec![SlotResult::default(); n];
    let mut rng = Rng::new(7);
    let (mut t_obs, mut t_pol, mut t_step) = (Duration::ZERO, Duration::ZERO, Duration::ZERO);
    let mut steps = 0u64;
    let wall = Instant::now();
    while wall.elapsed().as_secs_f64() < secs {
        let t = Instant::now();
        env.observe(&mut floats, &mut cards, &mut masks, &mut ready)
            .unwrap();
        t_obs += t.elapsed();
        let t = Instant::now();
        let actions: Vec<i64> = (0..n)
            .map(|s| {
                let m = &masks[s * N_ACTIONS..(s + 1) * N_ACTIONS];
                let legal: Vec<usize> = (0..N_ACTIONS).filter(|a| m[*a] != 0).collect();
                if legal.is_empty() {
                    0
                } else {
                    legal[rng.below(legal.len())] as i64
                }
            })
            .collect();
        t_pol += t.elapsed();
        steps += ready.iter().filter(|r| **r != 0).count() as u64;
        let t = Instant::now();
        env.step(&actions, &mut out).unwrap();
        t_step += t.elapsed();
    }
    let s = steps as f64;
    (
        t_obs.as_secs_f64() / s * 1e6,
        t_pol.as_secs_f64() / s * 1e6,
        t_step.as_secs_f64() / s * 1e6,
    )
}

fn main() {
    let mut args = std::env::args().skip(1);
    let games: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(256);
    let secs: f64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(6.0);
    println!("{games} games, microseconds per agent step (policy = random legal action, in Rust):");
    let mut base = 0.0;
    for threads in [1, 2, 4] {
        let (o, p, s) = bench(games, threads, secs);
        let total = o + s;
        if threads == 1 {
            base = total;
        }
        println!(
            "threads={threads}: observe {o:6.1}  step {s:6.1}  (policy {p:5.1}, not counted)  env total {total:6.1} -> {:6.0} steps/s, scaling {:.2}x",
            1e6 / total,
            base / total
        );
    }
}
