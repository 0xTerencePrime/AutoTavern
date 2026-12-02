//! Kangor's Apprentice has no minion type, so it is not a Mech and must not count as one.
mod common;
use common::*;
use taverngym::types::Races;

#[test]
fn a_typeless_minion_has_no_type() {
    let mut g = game(14001);
    for id in ["BGS_012", "TB_BaconUps_087"] {
        let m = minion(&mut g, 0, id);
        eprintln!("{id}: races = {:?}", m.races);
        assert!(!m.races.intersects(Races::MECH), "{id} counts as a Mech");
        assert!(
            !m.races.intersects(Races::DRAGON),
            "{id} counts as a Dragon"
        );
    }
}

#[test]
fn kangor_apprentice_never_gets_the_all_types_dark_gift() {
    // With Amalgamation ("has all minion types") it is a Mech and summons copies of itself in an
    // endless combat loop (fuzz seed 10001001, via Tras'tath's Dark Gift Discover). Removed.
    let mut g = game(14002);
    let c = combat_ctx(&mut g);
    let gift = cid("BG36_MidGameEffect_000t22");
    for id in ["BGS_012", "TB_BaconUps_087"] {
        assert!(
            !taverngym::content::gift_fits(&c, 0, gift, db().get(cid(id)), 1),
            "{id} can still get Amalgamation"
        );
    }
    // Control: the gift still fits other minions.
    let fits = db()
        .iter()
        .filter(|d| d.kind == taverngym::cards::CardKind::Minion && d.normal.is_none())
        .filter(|d| taverngym::content::gift_fits(&c, 0, gift, d, 1))
        .count();
    assert!(
        fits > 50,
        "Amalgamation fits only {fits} minions: the control is broken"
    );
}
