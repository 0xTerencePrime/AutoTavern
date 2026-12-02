//! Static embedding features with an exported, named column schema.
use crate::cards::{CardKind, db};
use crate::types::{Kw, Mech, Races};

const KINDS: [&str; 10] = [
    "minion",
    "tavern_spell",
    "spell",
    "hero",
    "hero_power",
    "trinket_lesser",
    "trinket_greater",
    "dark_gift",
    "quest",
    "quest_reward",
];
pub const COLUMNS: usize =
    KINDS.len() + 5 + 2 * Races::COUNT + Kw::NAMES.len() + Mech::NAMES.len() + 6;
pub const SCHEMA_VERSION: u32 = 2;

pub fn layout() -> Vec<String> {
    let mut columns: Vec<_> = KINDS.iter().map(|s| format!("kind.{s}")).collect();
    columns.extend(["tier", "attack", "health", "cost", "armor"].map(str::to_owned));
    for (prefix, names) in [
        ("race", Races::NAMES.as_slice()),
        ("associated_race", Races::NAMES.as_slice()),
        ("keyword", Kw::NAMES.as_slice()),
        ("mechanic", Mech::NAMES.as_slice()),
    ] {
        columns.extend(names.iter().map(|name| format!("{prefix}.{name}")));
    }
    columns.extend(
        [
            "golden",
            "pool.minion",
            "pool.hero",
            "pool.spell",
            "pool.trinket",
            "quest_goal",
        ]
        .map(str::to_owned),
    );
    debug_assert_eq!(columns.len(), COLUMNS);
    columns
}

/// Row zero is empty; other rows use the same definition+1 indices as `obs::observe`.
pub fn encode(profile: crate::config::PoolProfile) -> Vec<f32> {
    let d = db();
    let mut out = vec![0.0; (d.len() + 1) * COLUMNS];
    for c in d.iter() {
        let row = &mut out[(c.cid.idx() + 1) * COLUMNS..(c.cid.idx() + 2) * COLUMNS];
        let kind = match c.kind {
            CardKind::Minion => 0,
            CardKind::TavernSpell => 1,
            CardKind::Spell => 2,
            CardKind::Hero => 3,
            CardKind::HeroPower => 4,
            CardKind::TrinketLesser => 5,
            CardKind::TrinketGreater => 6,
            CardKind::DarkGift => 7,
            CardKind::Quest => 8,
            CardKind::QuestReward => 9,
        };
        row[kind] = 1.0;
        let mut i = KINDS.len();
        for v in [c.tier as i32, c.atk, c.hp, c.cost, c.armor] {
            row[i] = v as f32;
            i += 1;
        }
        for (bits, count) in [
            (c.races.0 as u32, Races::COUNT),
            (c.assoc.0 as u32, Races::COUNT),
            (c.kw.0, Kw::NAMES.len()),
            (c.mech.0, Mech::NAMES.len()),
        ] {
            for k in 0..count {
                row[i] = (bits >> k & 1) as f32;
                i += 1;
            }
        }
        let pools = profile.pools(c);
        for value in [
            c.is_golden(),
            pools.minion,
            pools.hero,
            pools.spell,
            pools.trinket,
        ] {
            row[i] = value as u8 as f32;
            i += 1;
        }
        row[i] = c.quest_goal as f32;
        debug_assert_eq!(i + 1, COLUMNS);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resilient_and_mission_are_distinct_static_features() {
        let columns = layout();
        let data = encode(crate::config::PoolProfile::Baseline);
        let value = |dbf, field: &str| {
            let row = db().find_dbf(dbf).unwrap().idx() + 1;
            data[row * COLUMNS + columns.iter().position(|c| c == field).unwrap()]
        };
        assert_eq!(value(134521, "keyword.RESILIENT"), 1.0); // Hardy Felhound
        assert_eq!(value(134521, "mechanic.MISSION"), 0.0);
        assert_eq!(value(134513, "mechanic.MISSION"), 1.0); // Obsessive Artisan
        assert_eq!(value(134513, "keyword.RESILIENT"), 0.0);
        assert!(data[..COLUMNS].iter().all(|v| *v == 0.0));
        assert_eq!(columns.len(), COLUMNS);
    }
}
