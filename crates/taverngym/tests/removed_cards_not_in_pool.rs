//! Cards the Season 15 notes removed must not be in any pool of the Season 15 profile. The raw
//! client data still flags many of them (`pools` in cards.json), the profile decides what is
//! really offered. Uses the removed list kept in docs/patch_37_2/changes.preview.jsonl.
use taverngym::RulesConfig;
use taverngym::cards::db;

#[test]
fn removed_cards_are_in_no_season_15_pool() {
    let cfg = RulesConfig::season_372_preview();
    let mut checked = 0;
    let mut offenders = vec![];
    for line in include_str!("../../../docs/patch_37_2/changes.preview.jsonl").lines() {
        let row: serde_json::Value = serde_json::from_str(line).expect("change row");
        if row["change"] != "removed" {
            continue;
        }
        for b in row["baseline"].as_array().into_iter().flatten() {
            let Some(id) = b["card_id"].as_str() else {
                continue;
            };
            let Some(card) = db().find(id) else { continue };
            checked += 1;
            let p = cfg.pools(db().get(card));
            if p.minion || p.tier7 || p.spell || p.timewarp || p.hero {
                offenders.push(format!(
                    "{id} ({}) is removed but in a pool: {p:?}",
                    row["name_en"].as_str().unwrap_or("?")
                ));
            }
        }
    }
    assert!(
        checked > 150,
        "only {checked} removed cards checked: the input changed"
    );
    assert!(offenders.is_empty(), "{offenders:#?}");
}
