//! E44 picture-backed candidates. These are executable for inspection, but the
//! Ooze roots and N'Zoth assignment remain isolated pending the listed client checks.
use super::season_37_2::{card, entry};
use super::*;

pub(crate) fn initialize(c: &Ctx, side: Side, m: &mut Minion) {
    if m.card == card(132156) {
        // Literal "future Growing Oozes": snapshot the improvement on creation.
        // Copies keep their original level. Existing hand cards do not change.
        m.counter = c.card_data(side, m.card).max(0);
    }
}

pub(super) fn discard_ooze(c: &mut Ctx, side: Side, item: &Item) {
    let Item::Minion(m) = item else { return };
    let level = m.counter.max(0).saturating_add(1);
    let deity = c.cs[side].deity_eid;
    for target in c.friendly(side).into_iter().filter(|e| *e != deity) {
        c.buff(target, level.saturating_mul(2), level);
    }
    buff_deity(c, side, level.saturating_mul(2), level);
    let next = c.card_data(side, m.card).saturating_add(1);
    c.set_card_data(side, m.card, next);
}

fn give_ooze(c: &mut Ctx, me: Me) {
    for _ in 0..me.g() {
        c.give_card(me.side, card(132156));
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        entry(
            132156,
            Script {
                flags: flag::IMPROVES,
                shown: Some(|_, sh| {
                    let n = sh.counter().max(0).saturating_add(1);
                    vec![n.saturating_mul(2), n]
                }),
                ..E
            },
        ),
        entry(
            135985,
            Script {
                battlecry: Some(|c, me, _| give_ooze(c, me)),
                deathrattle: Some(give_ooze),
                ..E
            },
        ),
        entry(
            136344,
            Script {
                rally: Some(|c, me, _| give_ooze(c, me)),
                ..E
            },
        ),
        entry(
            136272,
            Script {
                flags: flag::TURN_USES,
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, event| {
                    if matches!(event, Event::SpellCast { side, target, .. }
                    if *side == me.side && *target == me.eid)
                        && c.minion(me.eid).is_some_and(|m| m.counter < 2)
                    {
                        c.counter_perm(me.side, me.eid, 1);
                        give_ooze(c, me);
                    }
                }),
                ..E
            },
        ),
        entry(
            132510,
            Script {
                deathrattle: Some(|c, me| {
                    if !c.combat || c.cs[me.side].deity_eid != me.eid {
                        return;
                    }
                    // Candidate reset window: after this death batch's recorded deaths.
                    // A repeated Deathrattle must not restart an already sleeping clock.
                    c.cs[me.side].deity_eid = 0;
                    c.cs[me.side].deity_awakened = false;
                    c.cs[me.side].aberration_deaths = 0;
                    // An external Deathrattle trigger also returns the live body to sleep.
                    if let Some((side, pos)) = c.locate(me.eid) {
                        c.boards[side].remove(pos);
                    }
                }),
                ..E
            },
        ),
    ]
}
