//! 37.2 Timewarp effects using shared state and event primitives.
//! E23 records inherited rules that still require client interaction checks.
use super::season_37_2::{card, entry, merge_mission, mission};
use super::*;

fn give(c: &mut Ctx, me: Me, dbf: u32) {
    for _ in 0..me.g() {
        c.give_card(me.side, card(dbf));
    }
}
fn spell_bonus(c: &mut Ctx, me: Me, a: i32, h: i32) {
    if let Some(p) = c.player_stats_mut(me.side) {
        p.spell_atk = p.spell_atk.saturating_add(a);
        p.spell_hp = p.spell_hp.saturating_add(h);
    }
}
fn smuggle(c: &mut Ctx, me: Me) {
    for target in c.friendly_where(me.side, |m| m.eid != me.eid) {
        gems_on(c, me.side, target, 2 * me.g());
    }
}
fn end_turns(c: &mut Ctx, me: Me) {
    let times = c.end_of_turn_mult(me.side) * (me.g() as u32);
    c.run_board_hook(me.side, |s| s.end_of_turn, times, "trigger end of turn");
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        entry(
            135019,
            Script {
                listens: ev::SHIELD_PREVENTED,
                on_event: Some(|c, me, e| {
                    if let Event::ShieldPrevented { side, amount, .. } = e
                        && *side == me.side
                    {
                        c.buff(me.eid, amount.saturating_mul(me.g()), 0);
                    }
                }),
                ..E
            },
        ),
        entry(
            136228,
            Script {
                deathrattle: Some(|c, me| {
                    let adjacent = if c.on_board(me.eid) {
                        c.neighbors(me.eid)
                    } else {
                        [me.pos.checked_sub(1), Some(me.pos)]
                            .into_iter()
                            .flatten()
                            .filter_map(|i| c.boards[me.side].get(i).map(|m| m.eid))
                            .collect()
                    };
                    for eid in adjacent {
                        for _ in 0..me.g() {
                            c.trigger_battlecry_ext(me.side, eid);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            136429,
            Script {
                listens: ev::PLAYED,
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, eid, played } = e
                        && *side == me.side
                        && played.source != me.eid
                        && (played.deathrattle || played.rally)
                    {
                        for _ in 0..me.g() {
                            c.trigger_deathrattles(me.side, *eid);
                            c.trigger_rally(me.side, *eid, 0);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135007,
            Script {
                on_create: Some(|m| m.mission = Some(mission(3))),
                on_merge: Some(merge_mission),
                listens: ev::MAGNETIZED,
                on_event: Some(|c, me, e| {
                    if matches!(e,Event::Magnetized{side,host,..} if *side==me.side && *host==me.eid)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        let (a, h) = c.minion(me.eid).map_or((0, 0), |m| (m.atk, m.max_hp));
                        c.buff(me.eid, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                    }
                }),
                ..E
            },
        ),
        entry(
            135750,
            Script {
                listens: ev::SHIELD_LOST,
                on_event: Some(|c, me, e| {
                    if matches!(e,Event::ShieldLost{side,eid} if *side==me.side && *eid!=me.eid) {
                        c.give_kw(me.eid, Kw::DIVINE_SHIELD);
                    }
                }),
                ..E
            },
        ),
        entry(
            135896,
            Script {
                battlecry: Some(|c, me, _| give(c, me, 135226)),
                deathrattle: Some(|c, me| give(c, me, 135226)),
                ..E
            },
        ),
        entry(
            135898,
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    for t in c.tavern_minions(me.side) {
                        let (a, h) = c.find_any(t).map_or((0, 0), |m| (m.atk, m.max_hp));
                        c.buff(t, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                    }
                })),
                ..E
            },
        ),
        entry(
            135908,
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let mut targets: Vec<_> = c.boards[me.side]
                        .iter()
                        .filter(|m| m.alive())
                        .map(|m| (m.eid, m.atk, m.max_hp))
                        .collect();
                    c.g.rng.shuffle(&mut targets);
                    targets.sort_by_key(|m| m.1);
                    for (e, a, h) in targets.into_iter().take(2) {
                        c.buff(e, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                    }
                })),
                ..E
            },
        ),
        entry(
            135912,
            Script {
                rally: Some(|c, me, _| spell_bonus(c, me, me.g(), me.g())),
                ..E
            },
        ),
        entry(
            135960,
            Script {
                listens: ev::PLAYED,
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, eid, played } = e
                        && *side == me.side
                        && played.source != me.eid
                        && played.races.intersects(Races::ELEMENTAL)
                    {
                        for _ in 0..me.g() {
                            let id = [135223, 135224, 135225, 135222][c.g.rng.below(4)];
                            c.you_cast(me.side, card(id), 0, *eid, 0);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135964,
            Script {
                listens: ev::PLAYED,
                on_event: Some(|c, me, e| {
                    if let Event::Played { side, played, .. } = e
                        && *side == me.side
                        && played.source != me.eid
                        && played.races.intersects(Races::QUILBOAR)
                    {
                        give_n(c, me.side, BLOOD_GEM, me.g() as usize);
                        gems_on(c, me.side, me.eid, me.g());
                    }
                }),
                ..E
            },
        ),
        entry(
            135989,
            Script {
                on_create: Some(|m| m.mission = Some(mission(15))),
                on_merge: Some(merge_mission),
                listens: ev::CARD_ADDED,
                on_event: Some(|c, me, e| {
                    if matches!(e,Event::CardAdded{side,..} if *side==me.side)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        spell_bonus(c, me, 5 * me.g(), 5 * me.g());
                    }
                }),
                ..E
            },
        ),
        entry(
            136018,
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    let candidates: Vec<_> = c.boards[me.side]
                        .iter()
                        .filter(|m| m.alive())
                        .map(|m| m.card)
                        .filter(|id| {
                            let d = db().get(db().normal_of(*id));
                            !d.timewarp_card
                        })
                        .collect();
                    if let Some(&id) = c.g.rng.pick(&candidates) {
                        for _ in 0..me.g() {
                            c.give_card(me.side, db().normal_of(id));
                        }
                    }
                })),
                ..E
            },
        ),
        entry(
            136024,
            Script {
                listens: ev::DIED,
                on_event: Some(|c, me, e| {
                    if let Event::Died { side, eid, .. } = e
                        && *side == me.side
                        && c.dead_record(*side, *eid)
                            .is_some_and(|d| d.had_deathrattle)
                    {
                        spell_bonus(c, me, me.g(), 0);
                    }
                }),
                ..E
            },
        ),
        entry(
            136133,
            Script {
                flags: flag::TURN_USES,
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                listens: ev::GEM_PLAYED,
                on_event: Some(|c, me, e| {
                    if let Event::GemPlayed { side, target } = e
                        && *side == me.side
                    {
                        let allowed = c.minion_mut(me.eid).is_some_and(|m| {
                            if m.counter >= 3 * me.g() {
                                false
                            } else {
                                m.counter += 1;
                                true
                            }
                        });
                        if allowed {
                            c.give_kw_temp(*target, Kw::RESILIENT);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            136135,
            Script {
                battlecry: Some(|c, me, _| smuggle(c, me)),
                activate: Some((0, TargetSpec::None, |c, me, _| smuggle(c, me))),
                ..E
            },
        ),
        entry(
            136141,
            Script {
                activate: Some((3, TargetSpec::FriendlyOther, |c, me, t| {
                    let (a, h) = c.minion(me.eid).map_or((0, 0), |m| (m.atk, m.max_hp));
                    c.buff(t, a.saturating_mul(me.g()), h.saturating_mul(me.g()));
                })),
                ..E
            },
        ),
        entry(
            136143,
            Script {
                listens: ev::PLAYED | ev::CARD_PLAYED,
                on_event: Some(|c, me, e| {
                    // Played identifies the source before magnetic attachment changes the host.
                    let card = match e {
                        Event::Played { side, played, .. }
                            if *side == me.side && played.source != me.eid =>
                        {
                            Some(played.card)
                        }
                        Event::CardPlayed { side, card, .. }
                            if *side == me.side && db().get(*card).kind.is_spell() =>
                        {
                            Some(*card)
                        }
                        _ => None,
                    };
                    if let Some(card) = card {
                        let tier = db().get(card).tier;
                        if tier > 0 {
                            for t in c.friendly_where(me.side, |m| m.tier >= tier) {
                                c.buff(t, 2 * me.g(), 2 * me.g());
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            136230,
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    give_n(c, me.side, "BG28_897", 3 * me.g() as usize)
                })),
                ..E
            },
        ),
        entry(
            136232,
            Script {
                deathrattle: Some(|c, me| give(c, me, 136104)),
                ..E
            },
        ),
        entry(
            136238,
            Script {
                listens: ev::ATTACKS,
                on_event: Some(|c, me, e| {
                    if let Event::Attacks { side, attacker, .. } = e
                        && *side == me.side
                        && *attacker != me.eid
                        && c.minion(*attacker).is_some_and(|m| m.is(Races::BEAST))
                    {
                        for _ in 0..me.g() {
                            c.you_cast(me.side, card(136104), 0, 0, 0);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            136264,
            Script {
                activate: Some((0, TargetSpec::Hand, |c, me, t| {
                    if crate::recruit::discard_card(c, me.side, t).is_some() {
                        for e in c
                            .friendly_where(me.side, |m| m.is(Races::ABERRATION))
                            .into_iter()
                            .take(me.g() as usize)
                        {
                            c.give_kw(e, Kw::REBORN);
                        }
                    }
                })),
                ..E
            },
        ),
        entry(
            136284,
            Script {
                deathrattle: Some(|c, me| {
                    let n = c.player_stats(me.side).map_or(0, |p| p.cards_discarded);
                    let x = (4 * me.g()).saturating_mul(n.saturating_add(1));
                    buff_deity(c, me.side, x, x);
                }),
                ..E
            },
        ),
        entry(
            136290,
            Script {
                deathrattle: Some(|c, me| {
                    let (a, h) = c
                        .minion(me.eid)
                        .map(|m| (m.peak_atk, m.peak_hp))
                        .or_else(|| {
                            c.dead_record(me.side, me.eid)
                                .map(|d| (d.peak_atk, d.peak_hp))
                        })
                        .unwrap_or((0, 0));
                    buff_deity(
                        c,
                        me.side,
                        a.saturating_mul(me.g()),
                        h.saturating_mul(me.g()),
                    );
                }),
                ..E
            },
        ),
        entry(136292, E),
        entry(
            136294,
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    let tier = c.tier(me.side);
                    for _ in 0..3 * me.g() {
                        c.discover_minion(me.side, me.card, 3, |d| {
                            d.tier <= tier
                                && d.races.intersects(Races::MECH)
                                && d.kw.has(Kw::MAGNETIC)
                        });
                    }
                })),
                ..E
            },
        ),
        entry(
            136296,
            Script {
                end_of_turn: Some(|c, me| {
                    let n = c
                        .friendly_where(me.side, |m| m.has(Kw::DIVINE_SHIELD))
                        .len();
                    for _ in 0..me.g() as usize * (1 + n) {
                        c.you_cast(me.side, cid("BG33_817"), 0, 0, 0);
                    }
                }),
                ..E
            },
        ),
        entry(
            136298,
            Script {
                start_of_combat: Some(|c, me| {
                    for e in c.neighbors(me.eid) {
                        if c.minion(e).is_some_and(|m| m.has(Kw::DIVINE_SHIELD)) {
                            if let Some(m) = c.minion_mut(e) {
                                let n = if me.golden { 3 } else { 2 };
                                m.shield_hits = m.shield_hits.saturating_add(n);
                                m.shield_max = m.shield_max.saturating_add(n);
                            }
                        } else {
                            c.give_kw(e, Kw::DIVINE_SHIELD);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            136302,
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    for _ in 0..me.g() {
                        let mut options = c.minion_options(me.side, 3, |d| d.tier == 4);
                        for item in &mut options {
                            if let Item::Minion(m) = item {
                                make_golden(m);
                            }
                        }
                        c.offer_discover(me.side, me.card, options);
                    }
                })),
                ..E
            },
        ),
        entry(
            136308,
            Script {
                start_of_combat: Some(|c, me| {
                    if let Some(d) = c.player_ref(me.side).and_then(|p| p.deity.as_ref()) {
                        let (a, h) = (d.atk.saturating_mul(me.g()), d.hp.saturating_mul(me.g()));
                        c.buff(me.eid, a, h);
                    }
                }),
                ..E
            },
        ),
        entry(
            136405,
            Script {
                battlecry: Some(|c, me, _| give(c, me, 136015)),
                deathrattle: Some(|c, me| give(c, me, 136015)),
                rally: Some(|c, me, _| give(c, me, 136015)),
                ..E
            },
        ),
        entry(
            136407,
            Script {
                activate: Some((3, TargetSpec::None, |c, me, _| end_turns(c, me))),
                ..E
            },
        ),
        entry(
            136433,
            Script {
                activate: Some((1, TargetSpec::AnyRaceOther(Races::DEMON), |c, me, t| {
                    c.buff(t, 0, 15 * me.g());
                    c.give_kw(t, Kw::RESILIENT);
                })),
                ..E
            },
        ),
        entry(
            136445,
            Script {
                activate: Some((0, TargetSpec::FriendlyOther, |c, me, t| {
                    for _ in 0..me.g() {
                        c.you_cast(me.side, cid("BG28_814"), 0, me.eid, 0);
                        c.you_cast(me.side, cid("BG28_814"), 0, t, 0);
                    }
                })),
                ..E
            },
        ),
    ]
}
