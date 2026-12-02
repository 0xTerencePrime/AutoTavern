//! Stress run: many bot games in both content modes; reports panics, unfinished games and
//! extreme scales. `cargo run --release --example stress -- [games] [first_seed] [--season-372]`
use taverngym::bot::run_bot_game;
use taverngym::config::ContentMode;
use taverngym::{Game, RulesConfig};

fn main() {
    let mut args = std::env::args().skip(1);
    let n: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(2000);
    let first: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let flags: Vec<_> = args.collect();
    assert!(flags.iter().all(|flag| flag == "--season-372"));
    let seasonal = flags.iter().any(|flag| flag == "--season-372");
    let mut failed = false;
    for mode in [ContentMode::Implemented, ContentMode::AllVanilla] {
        let (mut unfinished, mut panics, mut max_stat, mut max_turn) = (0, 0, 0i64, 0);
        let mut abnormal = 0;
        let mut checksum = 0xcbf2_9ce4_8422_2325u64;
        let t = std::time::Instant::now();
        for seed in first..first + n {
            let cfg = RulesConfig {
                content: mode,
                ..if seasonal {
                    RulesConfig::season_372_preview()
                } else {
                    RulesConfig::default()
                }
            };
            let r = std::panic::catch_unwind(|| run_bot_game(seed, cfg));
            match r {
                Ok(g) => {
                    let g: Game = g;
                    if !g.is_over() {
                        unfinished += 1;
                        eprintln!("{mode:?} seed {seed} unfinished at turn {}", g.turn);
                    }
                    if g.turn_limit_end
                        || g.truncated_combats > 0
                        || g.truncated_recruit_contexts > 0
                        || g.stopped_reason.is_some()
                    {
                        abnormal += 1;
                    }
                    // JSON values canonicalize map keys before a deterministic FNV-1a digest.
                    let state = serde_json::to_value(&g).expect("serializable game");
                    for byte in serde_json::to_vec(&state).expect("canonical state bytes") {
                        checksum ^= u64::from(byte);
                        checksum = checksum.wrapping_mul(0x0000_0100_0000_01b3);
                    }
                    max_turn = max_turn.max(g.turn);
                    for p in &g.players {
                        for m in p.board.iter().chain(p.last_board.iter()) {
                            max_stat = max_stat.max(m.atk as i64).max(m.hp as i64);
                        }
                    }
                }
                Err(_) => {
                    panics += 1;
                    eprintln!("{mode:?} seed {seed} panicked");
                }
            }
        }
        println!(
            "{mode:?}: {n} games from seed {first}, seasonal={seasonal}, in {:.1}s, panics {panics}, unfinished {unfinished}, abnormal {abnormal}, max turn {max_turn}, max stat {max_stat}, state checksum {checksum:016x}",
            t.elapsed().as_secs_f64()
        );
        failed |= panics > 0 || unfinished > 0 || abnormal > 0;
    }
    if failed {
        std::process::exit(1);
    }
}
