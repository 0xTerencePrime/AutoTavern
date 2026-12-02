//! A player never holds more Quests than the interface can show (`N_QUESTS`), even when several
//! Quest offers were pending at once. Found by the fuzzer: seed 900210, forced Aberrations.
mod common;
use common::*;
use taverngym::invariants;
use taverngym::obs::N_QUESTS;

const QUESTS: [(&str, &str); 4] = [
    ("BG24_Quest_352", "BG24_Reward_719"),
    ("BG24_Quest_112", "BG24_Reward_111"),
    ("BG27_Quest_801", "BG24_Reward_107"),
    ("BG24_Quest_126", "BG24_Reward_111"),
];

#[test]
fn a_full_player_gets_no_further_quest() {
    let mut g = game(900210);
    for (q, r) in QUESTS {
        g.with_recruit(0, |c| c.start_quest(0, cid(q), cid(r)));
    }
    assert_eq!(g.players[0].quests.len(), N_QUESTS);
    let taken: Vec<_> = g.players[0].quests.iter().map(|q| q.card).collect();
    assert_eq!(
        taken,
        QUESTS[..N_QUESTS]
            .iter()
            .map(|(q, _)| cid(q))
            .collect::<Vec<_>>(),
        "the first Quests stay and the extra one is dropped"
    );
    assert!(
        invariants::check(&g).is_empty(),
        "{:?}",
        invariants::check(&g)
    );
}

#[test]
fn offers_stacked_before_the_cap_cannot_overflow_it() {
    let mut g = game(900211);
    for (q, r) in &QUESTS[..N_QUESTS - 1] {
        g.with_recruit(0, |c| c.start_quest(0, cid(q), cid(r)));
    }
    // Two offers, each made while there was still room for one more Quest.
    for (q, r) in &QUESTS[N_QUESTS - 1..] {
        let choice = g.with_recruit(0, |c| c.quest_choice(vec![(cid(q), cid(r))]));
        g.players[0].pending.push(choice);
    }
    while !g.players[0].pending.is_empty() {
        g.apply(0, taverngym::actions::Action::Choose(0)).unwrap();
    }
    assert_eq!(g.players[0].quests.len(), N_QUESTS);
    assert!(invariants::check(&g).is_empty());
}
