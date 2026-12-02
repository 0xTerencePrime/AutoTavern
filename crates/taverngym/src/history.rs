//! Explicit prior-game input, independent of the current game's last combat.
//! This engine plays Solos. Reset reuses the supplied snapshot; it does not silently
//! turn a truncated training episode into a player's official previous game.
use crate::cards::{CardKind, db};
use crate::types::Kw;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryMode {
    Solo,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviousMinion {
    /// Stable public identity, including the golden form when applicable.
    pub dbf: u32,
    pub attack: i32,
    pub health: i32,
    /// Currently visible Bonus Keywords, not attached scripts or old counters.
    #[serde(default)]
    pub bonus_keywords: Kw,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviousWarband {
    pub mode: HistoryMode,
    pub minions: Vec<PreviousMinion>,
}

/// One entry per seat. None means unavailable history; Some(empty) is a known
/// empty prior warband. Neither satisfies Thief's six-minion offer condition.
pub type PreviousWarbands = Vec<Option<PreviousWarband>>;

pub fn validate(history: &[Option<PreviousWarband>], seats: usize) -> Result<(), String> {
    if history.len() != seats {
        return Err(format!(
            "previous_warbands has {} seats, expected {seats}",
            history.len()
        ));
    }
    let allowed = Kw::BONUS.iter().fold(0, |bits, kw| bits | kw.0);
    for (seat, warband) in history.iter().enumerate() {
        let Some(warband) = warband else { continue };
        if warband.minions.len() > 7 {
            return Err(format!("previous_warbands[{seat}] exceeds seven minions"));
        }
        for m in &warband.minions {
            if !db()
                .find_dbf(m.dbf)
                .is_some_and(|id| db().get(id).kind == CardKind::Minion)
            {
                return Err(format!(
                    "previous_warbands[{seat}]: unsupported minion DBF {}",
                    m.dbf
                ));
            }
            if m.attack < 0 || m.health <= 0 || m.bonus_keywords.0 & !allowed != 0 {
                return Err(format!(
                    "previous_warbands[{seat}]: invalid stats or Bonus Keywords for {}",
                    m.dbf
                ));
            }
        }
    }
    Ok(())
}
