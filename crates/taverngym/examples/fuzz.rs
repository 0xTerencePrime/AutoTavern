//! Fuzz run: random legal actions in every seat, state invariants checked after every action, pool
//! conservation whenever no choice is pending, snapshot round trips.
//! `cargo run --release --example fuzz -- [games per configuration] [first seed] [trace] [--preview-372]`
use taverngym::actions::Action;
use taverngym::config::ContentMode;
use taverngym::rng::Rng;
use taverngym::{Game, RulesConfig, invariants};

struct Tally {
    games: u64,
    actions: u64,
    finished: u64,
    problems: Vec<String>,
    preview_actions: u64,
    detailed_observations: u64,
    preview_cards: std::collections::BTreeSet<u32>,
    rework_actions: u64,
    rework_cards: std::collections::BTreeSet<u32>,
    /// `--coverage`: every normal-form card that showed up anywhere in play.
    seen: std::collections::BTreeSet<u32>,
}

// E32–E36 candidate set; official rotation is a separate gate. The directly
// returning identities come from the pinned audit so new batches do not need
// another manually duplicated list. Registration is still checked below.
fn is_rework(card: taverngym::cards::CardId) -> bool {
    static RETURNING: std::sync::LazyLock<std::collections::BTreeSet<String>> =
        std::sync::LazyLock::new(|| {
            include_str!("../../../docs/patch_37_2/reuse.audit.jsonl")
                .lines()
                .map(|line| {
                    let row: serde_json::Value =
                        serde_json::from_str(line).expect("pinned audit row");
                    row["id"].as_str().expect("audit card id").to_owned()
                })
                .collect()
        });
    let d = taverngym::cards::db();
    if RETURNING.contains(d.get(d.normal_of(card)).id.as_str()) {
        return true;
    }
    matches!(
        d.get(d.normal_of(card)).id.as_str(),
        "BG22_402"
            | "BG32_201"
            | "BG24_003"
            | "BG25_016"
            | "BG25_032"
            | "BG26_523"
            | "BG26_800"
            | "BG27_556"
            | "BG30_103"
            | "BG30_124"
            | "BG30_129"
            | "BG31_148"
            | "BG31_149"
            | "BG31_301"
            | "BG32_235"
            | "BG32_237"
            | "BG32_821"
            | "BG32_860"
            | "BG32_891"
            | "BG32_892"
            | "BG33_826"
            | "BG33_884"
            | "BG33_893"
            | "BG34_175"
            | "BG35_602"
            | "BG35_814"
            | "BG36_113"
            | "BG36_344"
            | "BG36_762"
            | "BG36_763"
            | "BG36_854"
            | "BGFYM_005"
            | "BGS_018"
            | "BGS_078"
            | "BGS_121"
            | "BG34_HeroPowerSpell_006"
            | "BG34_HeroPowerSpell_015"
            | "BG34_Giant_001"
            | "BG34_Giant_583"
            | "BG34_Giant_305"
            | "BG34_Giant_581"
            | "BG34_Giant_066"
            | "BG34_Giant_300"
            | "BG34_Giant_202"
            | "BG34_Giant_209"
            | "BG34_Giant_604"
            | "BG34_Giant_064"
            | "BG34_PreMadeChamp_078"
            | "BG34_PreMadeChamp_076"
            | "BG34_Giant_618"
            | "BG34_Giant_680"
            | "BG34_Giant_362"
            | "BG34_PreMadeChamp_013"
            | "BG34_Giant_608"
            | "BG34_Giant_205"
            | "BG34_Giant_032"
            | "BG34_Giant_319"
            | "BG34_PreMadeChamp_022"
            | "BG34_950"
            | "BG28_595"
            | "BG_BOT_911"
            | "BG_CFM_315"
            | "BG32_332"
            | "BG35_432"
            | "BG29_503"
            | "BG35_143"
            | "BGS_071"
            | "BG35_431"
            | "BG32_822"
            | "BG33_888"
            | "BGS_012"
            | "BG26_159"
            | "BG26_160"
            | "BG35_433"
            | "BG23_016"
            | "BG31_300"
            | "BG26_148"
            | "BG26_867"
            | "BG35_152"
            | "BG34_694"
            | "BG35_149"
            | "BG34_Giant_585"
            | "BG32_MagicItem_803"
            | "BG34_Treasure_610"
            | "BG34_Treasure_902"
            | "BG34_Treasure_966"
            | "BG34_Giant_324"
    )
}

/// Synthetic pool only: exercise implemented preview cards without enabling official pools.
fn preview_pool(g: &mut Game) {
    use taverngym::cards::{CardKind, db};
    for d in db().iter().filter(|d| {
        (d.id.starts_with("PREVIEW_DBF_") || is_rework(d.cid))
            && d.normal.is_none()
            && ![134533, 135874, 135876, 135962, 136067, 136268].contains(&d.dbf)
            && taverngym::script::script(d.cid).is_some()
    }) {
        if d.kind == CardKind::Minion && (1..=6).contains(&d.tier) && !g.universe.contains(&d.cid) {
            g.universe.push(d.cid);
            g.pool
                .put(d.cid, g.cfg.pool_copies_by_tier[d.tier as usize - 1] as u16);
        } else if d.kind == CardKind::TavernSpell && !g.spell_universe.contains(&d.cid) {
            g.spell_universe.push(d.cid);
        }
    }
}

/// Remember every card visible in any seat's zones (normal form), for `--coverage`.
fn observe_cards(g: &Game, seen: &mut std::collections::BTreeSet<u32>) {
    let d = taverngym::cards::db();
    let mut add = |c: taverngym::cards::CardId| {
        seen.insert(d.normal_of(c).0);
    };
    for p in &g.players {
        if let Some(h) = p.hero {
            add(h);
        }
        p.board.iter().for_each(|m| add(m.card));
        p.hand.iter().for_each(|h| add(h.item.card()));
        p.shop.iter().for_each(|s| add(s.item.card()));
        p.trinkets.iter().for_each(|c| add(*c));
        p.secrets.iter().for_each(|c| add(*c));
        p.rewards.iter().for_each(|c| add(*c));
        for q in &p.quests {
            add(q.card);
            add(q.reward);
        }
    }
}

fn run(seed: u64, cfg: &RulesConfig, t: &mut Tally, preview: bool, details: bool, coverage: bool) {
    let mut g = Game::new(seed, cfg.clone());
    let seasonal = cfg.pool_profile == taverngym::config::PoolProfile::Season372Preview;
    if preview {
        preview_pool(&mut g);
    }
    if preview || (seasonal && seed.is_multiple_of(2)) {
        // Synthetic same-mode history, explicit input rather than current combat memory.
        use taverngym::history::{HistoryMode, PreviousMinion, PreviousWarband};
        let d = taverngym::cards::db();
        for (p, h) in g.previous_warbands.iter_mut().enumerate() {
            *h = Some(PreviousWarband {
                mode: HistoryMode::Solo,
                minions: g
                    .universe
                    .iter()
                    .skip(p)
                    .take(7)
                    .enumerate()
                    .map(|(i, card)| PreviousMinion {
                        dbf: d.get(*card).dbf,
                        attack: 20 + i as i32,
                        health: 25 + i as i32,
                        bonus_keywords: taverngym::types::Kw::RESILIENT,
                    })
                    .collect(),
            });
        }
    }
    let mut rng = Rng::new(seed ^ 0x5EED_F00D);
    let note = |g: &Game, what: String, t: &mut Tally| {
        if t.problems.len() < 40 {
            t.problems
                .push(format!("seed {seed} turn {}: {what}", g.turn));
        }
    };
    // Log length at the last moment the pool was balanced (the trace starts there).
    let mut balanced_at = 0;
    for step in 0..40_000u64 {
        if g.is_over() {
            t.finished += 1;
            if g.turn_limit_end
                || g.truncated_combats > 0
                || g.truncated_recruit_contexts > 0
                || g.stopped_reason.is_some()
            {
                note(
                    &g,
                    format!(
                        "abnormal completion: turn_limit={}, combats={}, recruit_contexts={}, stopped={:?}",
                        g.turn_limit_end,
                        g.truncated_combats,
                        g.truncated_recruit_contexts,
                        g.stopped_reason
                    ),
                    t,
                );
                if cfg.record_log {
                    for l in g.log.iter().rev().take(4000).rev() {
                        println!("   {l}");
                    }
                }
            }
            break;
        }
        if step == 39_999 {
            note(&g, "not over after 40000 actions".into(), t);
        }
        let seats: Vec<usize> = (0..g.players.len())
            .filter(|p| g.needs_action(*p))
            .collect();
        if seats.is_empty() {
            note(&g, "nobody can act but the game is not over".into(), t);
            break;
        }
        let p = seats[rng.below(seats.len())];
        if details && step.is_multiple_of(64) {
            let tables = taverngym::obs::details::observe(&g, p);
            let nodes = tables.iter().find(|t| t.name == "nodes").unwrap().rows() as i64;
            let problem = tables.iter().find_map(|table| {
                let width = table.columns.len();
                if !table.values.len().is_multiple_of(width) {
                    return Some(format!("{}: malformed detailed observation", table.name));
                }
                for (i, name) in table.columns.iter().enumerate() {
                    if (*name == "node" || name.ends_with("_node"))
                        && table
                            .values
                            .chunks(width)
                            .any(|row| !(0..=nodes).contains(&row[i]))
                    {
                        return Some(format!("{}.{name}: out-of-range local node", table.name));
                    }
                }
                None
            });
            t.detailed_observations += 1;
            if let Some(problem) = problem {
                note(&g, problem, t);
                break;
            }
        }
        let legal = g.legal_actions(p);
        if legal.is_empty() {
            note(&g, format!("p{p} needs an action but none is legal"), t);
            break;
        }
        let end = Action::EndTurn.encode();
        let a = if legal.contains(&end) && rng.chance(1, 10) {
            end
        } else {
            legal[rng.below(legal.len())]
        };
        let acted = match Action::decode(a) {
            Some(Action::Play { hand, .. } | Action::Magnetize { hand, .. }) => {
                g.players[p].hand.get(hand).map(|h| h.item.card())
            }
            Some(Action::Buy(slot)) => g.players[p].shop.get(slot).map(|s| s.item.card()),
            Some(Action::Activate(slot)) => g.players[p].board.get(slot).map(|m| m.card),
            _ => None,
        };
        let pending = format!("{:?}", g.players[p].pending.last());
        if let Err(e) = g.apply_index(p, a) {
            note(
                &g,
                format!("p{p}: legal action {:?} rejected: {e}", Action::decode(a)),
                t,
            );
            break;
        }
        t.actions += 1;
        if (preview || seasonal)
            && let Some(card) = acted
        {
            let d = taverngym::cards::db().get(card);
            if d.id.starts_with("PREVIEW_DBF_") {
                t.preview_actions += 1;
                t.preview_cards.insert(d.dbf);
            }
            if is_rework(card) {
                t.rework_actions += 1;
                t.rework_cards.insert(d.dbf);
            }
        }
        if coverage {
            observe_cards(&g, &mut t.seen);
        }
        let bad = invariants::check(&g);
        if !bad.is_empty() {
            note(
                &g,
                format!("after p{p} {:?}: {}", Action::decode(a), bad.join("; ")),
                t,
            );
            if cfg.record_log {
                println!("pending before: {pending}");
                for l in g.log.iter().rev().take(40).rev() {
                    println!("   {l}");
                }
            }
            break;
        }
        // (At the turn cap the ranked survivors keep their cards: no balance after the end.)
        if !g.is_over() && g.players.iter().all(|pl| pl.pending.is_empty()) {
            let (held, initial) = invariants::pool_balance(&g);
            if held != initial {
                let what = format!(
                    "pool {held} != {initial} after p{p} {:?}",
                    Action::decode(a)
                );
                note(&g, what, t);
                if cfg.record_log {
                    println!(
                        "pool species: {:?}",
                        invariants::pool_species_violations(&g)
                    );
                    println!("pending before: {pending}");
                    for l in g.log.iter().skip(balanced_at) {
                        println!("   {l}");
                    }
                    if let Ok(path) = std::env::var("TAVERNGYM_FUZZ_DUMP") {
                        std::fs::write(path, serde_json::to_vec(&g).unwrap()).unwrap();
                    }
                }
                break;
            }
            balanced_at = g.log.len();
            let species = invariants::pool_species_violations(&g);
            if !species.is_empty() {
                note(&g, species.join("; "), t);
                break;
            }
        }
        if step % 997 == 0 {
            let s = serde_json::to_string(&g).unwrap();
            let back: Game = serde_json::from_str(&s).unwrap();
            if serde_json::to_string(&back).unwrap() != s {
                note(&g, "snapshot round trip differs".into(), t);
                break;
            }
        }
    }
    t.games += 1;
}

/// Season pool roots (docs/patch_37_2/pool.roots.jsonl) that never appeared in any game.
fn report_coverage(seen: &std::collections::BTreeSet<u32>) {
    let d = taverngym::cards::db();
    let mut by_pool: std::collections::BTreeMap<String, (usize, Vec<String>)> = Default::default();
    for line in include_str!("../../../docs/patch_37_2/pool.roots.jsonl").lines() {
        let row: serde_json::Value = serde_json::from_str(line).expect("pool root row");
        if row["status"] != "available_preview" {
            continue;
        }
        let id = row["card_id"].as_str().expect("root card id");
        let entry = by_pool
            .entry(row["pool"].as_str().unwrap().to_owned())
            .or_default();
        entry.0 += 1;
        if !seen.contains(&d.normal_of(taverngym::cards::cid(id)).0) {
            entry.1.push(id.to_owned());
        }
    }
    for (pool, (total, unseen)) in &by_pool {
        println!(
            "coverage {pool}: {}/{total} seen; never seen: {unseen:?}",
            total - unseen.len()
        );
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let n: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(200);
    let first: u64 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    // A third argument turns the event log on (to trace one failing seed).
    let flags: Vec<_> = args.collect();
    let preview = flags.iter().any(|x| x == "--preview-372");
    let seasonal = flags.iter().any(|x| x == "--season-372");
    let details = flags.iter().any(|x| x == "--details");
    let coverage = flags.iter().any(|x| x == "--coverage");
    let trace = flags.iter().any(|x| {
        !matches!(
            x.as_str(),
            "--preview-372" | "--season-372" | "--details" | "--coverage"
        )
    });
    assert!(
        !(preview && seasonal),
        "choose either the synthetic or reviewed seasonal pool"
    );
    if preview {
        println!(
            "SYNTHETIC 37.2 pool: registered new preview and E32/E33/E34/E35/E36 rework and returning minions/spells; not official rotation or full-season coverage"
        );
    }
    if seasonal {
        println!(
            "REVIEWED 37.2 PREVIEW PROFILE: unresolved roots quarantined, not complete official season. Even seeds supply synthetic same-mode previous warband; odd seeds have unknown history."
        );
    }
    let mut failed = false;
    for mode in [ContentMode::Implemented, ContentMode::AllVanilla] {
        // (forced Aberrations, Timewarped Tavern system on)
        let variants: &[(bool, bool)] = if seasonal {
            &[(false, true), (true, true)]
        } else {
            &[(false, false), (true, false), (false, true)]
        };
        for &(forced, timewarp) in variants {
            let cfg = RulesConfig {
                content: mode,
                aberration_forced: forced,
                timewarp_enabled: timewarp,
                record_log: trace,
                ..if seasonal {
                    RulesConfig::season_372_preview()
                } else {
                    RulesConfig::default()
                }
            };
            let mut t = Tally {
                games: 0,
                actions: 0,
                finished: 0,
                problems: vec![],
                preview_actions: 0,
                detailed_observations: 0,
                preview_cards: Default::default(),
                rework_actions: 0,
                rework_cards: Default::default(),
                seen: Default::default(),
            };
            let start = std::time::Instant::now();
            let mut panics = 0;
            for seed in first..first + n {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    run(seed, &cfg, &mut t, preview, details, coverage)
                }));
                if r.is_err() {
                    panics += 1;
                    eprintln!("{mode:?} forced={forced} seed {seed} panicked");
                }
            }
            println!(
                "{mode:?} aberration_forced={forced} timewarp={timewarp}: {} games, {} actions, {} finished, \
                 {panics} panics, {} problems, {:.1}s",
                t.games,
                t.actions,
                t.finished,
                t.problems.len(),
                start.elapsed().as_secs_f64()
            );
            if details {
                println!(
                    "Detailed observations validated: {}",
                    t.detailed_observations
                );
            }
            if preview || seasonal {
                println!(
                    "Preview direct actions: {}; DBFs ({}): {:?}",
                    t.preview_actions,
                    t.preview_cards.len(),
                    t.preview_cards
                );
                println!(
                    "Rework direct actions: {}; DBFs ({}): {:?}",
                    t.rework_actions,
                    t.rework_cards.len(),
                    t.rework_cards
                );
            }
            for p in &t.problems {
                println!("  {p}");
            }
            if coverage {
                report_coverage(&t.seen);
            }
            failed |= panics > 0 || !t.problems.is_empty();
        }
    }
    if failed {
        std::process::exit(1);
    }
}
