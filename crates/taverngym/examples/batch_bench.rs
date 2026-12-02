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

/// `threads` OS threads in this process, each stepping its own single-thread `BatchEnv` of
/// `games` games: no shared scheduling at all. Returns total agent steps per second.
fn multi_env(games: usize, threads: usize, secs: f64, barrier: bool) -> f64 {
    let total = std::sync::atomic::AtomicU64::new(0);
    let gate = std::sync::Barrier::new(threads);
    let stop = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| {
        for t in 0..threads {
            let (total, gate, stop) = (&total, &gate, &stop);
            std::thread::Builder::new()
                .stack_size(taverngym::workers::STACK)
                .spawn_scoped(s, move || {
                    taverngym::guard::thread_started(taverngym::workers::STACK);
                    let mut env = BatchEnv::new(
                        games,
                        1 + t as u64 * 7919,
                        RulesConfig::season_372_preview(),
                        vec![0],
                        1,
                    )
                    .unwrap();
                    let n = env.n_slots();
                    let (mut f, mut c) = (vec![0f32; n * OBS_FLOATS], vec![0i32; n * OBS_CARDS]);
                    let (mut m, mut r) = (vec![0u8; n * N_ACTIONS], vec![0u8; n]);
                    let mut out = vec![SlotResult::default(); n];
                    let mut rng = Rng::new(7 + t as u64);
                    let (mut steps, start) = (0u64, Instant::now());
                    loop {
                        // With the barrier every thread waits for the slowest game of each round,
                        // as one `BatchEnv` does; without it the threads never wait for each other.
                        if barrier {
                            if t == 0 && start.elapsed().as_secs_f64() >= secs {
                                stop.store(true, std::sync::atomic::Ordering::SeqCst);
                            }
                            gate.wait();
                            if stop.load(std::sync::atomic::Ordering::SeqCst) {
                                break;
                            }
                        } else if start.elapsed().as_secs_f64() >= secs {
                            break;
                        }
                        env.observe(&mut f, &mut c, &mut m, &mut r).unwrap();
                        let actions: Vec<i64> = (0..n)
                            .map(|s| {
                                let row = &m[s * N_ACTIONS..(s + 1) * N_ACTIONS];
                                let legal: Vec<usize> =
                                    (0..N_ACTIONS).filter(|a| row[*a] != 0).collect();
                                if legal.is_empty() {
                                    0
                                } else {
                                    legal[rng.below(legal.len())] as i64
                                }
                            })
                            .collect();
                        steps += r.iter().filter(|x| **x != 0).count() as u64;
                        env.step(&actions, &mut out).unwrap();
                    }
                    total.fetch_add(steps, std::sync::atomic::Ordering::Relaxed);
                })
                .unwrap();
        }
    });
    total.load(std::sync::atomic::Ordering::Relaxed) as f64 / secs
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("multi") {
        let games: usize = std::env::args()
            .nth(2)
            .and_then(|s| s.parse().ok())
            .unwrap_or(64);
        println!("one process, N threads each with its own single-thread env of {games} games:");
        let base = multi_env(games, 1, 6.0, false);
        println!("threads=1: {base:7.0} steps/s");
        for threads in [2, 4] {
            let free = multi_env(games, threads, 6.0, false);
            let gated = multi_env(games, threads, 6.0, true);
            println!(
                "threads={threads}: independent {free:7.0} steps/s ({:.2}x) | waiting for each other after every step {gated:7.0} steps/s ({:.2}x)",
                free / base,
                gated / base
            );
        }
        return;
    }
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
