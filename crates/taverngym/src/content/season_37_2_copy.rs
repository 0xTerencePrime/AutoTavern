//! Explicit granted Deathrattles: selected hook, captured minion, or summon card.
use super::season_37_2::entry;
use super::*;
use crate::state::{DeathrattleEffect, DeathrattleGrant};

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        entry(
            136106,
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        let options = c.minion_options(me.side, 3, |d| {
                            d.tier <= tier && d.mech.has(Mech::DEATHRATTLE)
                        });
                        c.offer_discover_from(me.side, me.card, Some(me.eid), options);
                    }
                })),
                discover_chosen: Some(|c, side, eid, item| {
                    let turn = c.g.turn;
                    if c.locate(eid).is_some_and(|(s, _)| s == side)
                        && let Some(m) = c.minion_mut(eid)
                        && db().get(db().normal_of(m.card)).dbf == 136106
                        && script(item.card()).is_some_and(|s| s.deathrattle.is_some())
                    {
                        m.deathrattle_grants.push(DeathrattleGrant {
                            source: m.card,
                            effect: DeathrattleEffect::Copy(item.card()),
                            expires_on_turn: Some(turn.saturating_add(1)),
                        });
                    }
                }),
                ..E
            },
        ),
        entry(
            136016,
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, me, target| {
                    let Some(snapshot) = c.minion(target).filter(|m| m.alive()).cloned() else {
                        return;
                    };
                    let turn = c.g.turn;
                    c.destroy(target);
                    c.resolve_deaths();
                    if c.minion(me.eid).is_none_or(|m| !m.alive()) {
                        return;
                    }
                    let snapshot = c.g.capture_minion(snapshot);
                    if let Some(m) = c.minion_mut(me.eid).filter(|m| m.alive()) {
                        m.deathrattle_grants.push(DeathrattleGrant {
                            source: me.card,
                            effect: DeathrattleEffect::SummonSnapshot {
                                snapshot,
                                copies: me.g() as u8,
                            },
                            expires_on_turn: Some(turn.saturating_add(1)),
                        });
                    }
                })),
                ..E
            },
        ),
        entry(
            136022,
            Script {
                deathrattle: Some(|c, me| {
                    if let Some(target) =
                        c.random_friendly(me.side, |m| m.eid != me.eid && m.is(Races::UNDEAD))
                        && let Some(m) = c.minion_mut(target)
                    {
                        m.deathrattle_grants.push(DeathrattleGrant {
                            source: me.card,
                            effect: DeathrattleEffect::SummonCard {
                                card: me.card,
                                copies: 1,
                            },
                            expires_on_turn: None,
                        });
                    }
                }),
                ..E
            },
        ),
    ]
}
