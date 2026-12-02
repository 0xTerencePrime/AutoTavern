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
