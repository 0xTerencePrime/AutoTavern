//! Returning cards whose baseline definitions had no registered behavior.
//! Normal/golden values: corrected official BG API and card images, E32.
use super::season_37_2::{entry, merge_mission, mission};
use super::*;

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        // Both forms and the Tier 1/golden relationship are published in BG
        // mode (E42); the first import had omitted that mode's metadata.
        entry(
            105523,
            Script {
                end_of_turn: Some(|c, me| c.buff(me.eid, me.g(), me.g())),
                ..E
            },
        ),
        // E45: refreshed bilingual official JSON and golden art confirm both
        // bodies (Tier 4, 4/1 and 8/2) and one/two Sanctifies.
        (
            "BG33_809",
            Script {
                deathrattle: Some(|c, me| give_n(c, me.side, "BG33_817", me.g() as usize)),
                ..E
            },
        ),
        (
            "BG28_595",
            Script {
                end_of_turn: Some(|c, me| {
                    let tier = c.tier(me.side);
                    for _ in 0..2 * me.g() {
                        if let Some(spell) = c.random_spell(|d| d.tier <= tier) {
                            c.give_card(me.side, spell);
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BGS_078",
            Script {
                rally: Some(|c, me, _| {
                    // The chosen leftmost body stays the target for the golden repeat.
                    let target = c.boards[me.side]
                        .iter()
                        .find(|m| {
                            m.alive()
                                && m.eid != me.eid
                                && crate::script::minion_has(m, crate::script::Hook::Deathrattle)
                        })
                        .map(|m| m.eid);
                    if let Some(t) = target {
                        for _ in 0..me.g() {
                            c.trigger_deathrattles(me.side, t);
                        }
                    }
                    let portraits = c
                        .player_ref(me.side)
                        .map_or(0, |p| p.trinket_count(cid("BG32_MagicItem_803")));
                    if portraits > 0 {
                        let target = c.boards[me.side]
                            .iter()
                            .find(|m| {
                                m.alive()
                                    && crate::script::minion_has(m, crate::script::Hook::Battlecry)
                            })
                            .map(|m| m.eid);
                        if let Some(t) = target {
                            for _ in 0..me.g() * portraits as i32 {
                                c.trigger_battlecry_ext(me.side, t);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BGS_121",
            Script {
                deathrattle: Some(|c, me| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        if let Some(card) = c.random_minion(|d| {
                            d.races.intersects(Races::ELEMENTAL) && d.tier <= tier
                        }) {
                            c.give_card(me.side, card);
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG22_402",
            Script {
                start_of_combat: Some(|c, me| {
                    let n = distinct_types_of(
                        &c.boards[me.side]
                            .iter()
                            .map(|m| m.races)
                            .collect::<Vec<_>>(),
                    );
                    for _ in 0..n * me.g() {
                        c.buff(me.eid, 5, 5);
                        give_random_bonus_keyword(c, me.eid);
                    }
                }),
                ..E
            },
        ),
        (
            "BG24_003",
            Script {
                end_of_turn: Some(|c, me| {
                    let n = 2 * (me.g() + c.minion(me.eid).map_or(0, |m| m.counter));
                    for t in c.friendly_where(me.side, |m| m.is(Races::DRAGON)) {
                        c.buff(t, n, n);
                    }
                    c.counter_perm(me.side, me.eid, me.g());
                }),
                flags: flag::IMPROVES,
                shown: Some(|_, sh| {
                    let n = 2 * (sh.g() + sh.counter());
                    vec![n, n]
                }),
                ..E
            },
        ),
        (
            "BG25_032",
            Script {
                listens: ev::CARD_ADDED,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::CardAdded { side, .. } if *side == me.side) {
                        for _ in 0..me.g() {
                            let candidates = c.friendly_where(me.side, |m| {
                                m.eid != me.eid && m.is(Races::PIRATE)
                            });
                            if let Some(&t) = c.g.rng.pick(&candidates) {
                                c.buff(t, 2, 2);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG26_800",
            Script {
                deathrattle: Some(|c, me| summon_n(c, me, "BG26_800t", 2 * me.g() as usize, false)),
                ..E
            },
        ),
        (
            "BG30_103",
            Script {
                on_create: Some(|m| m.mission = Some(mission(1))),
                on_merge: Some(merge_mission),
                combat_survived: Some(|c, me| {
                    if c.advance_mission(me.side, me.eid, 1) {
                        for _ in 0..me.g() {
                            give_triple_reward(c, me.side);
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG30_124",
            Script {
                listens: ev::SUMMONED | ev::EXCESS_SUMMON,
                on_event: Some(|c, me, e| {
                    let n = match e {
                        Event::Summoned { side, eid }
                            if *side == me.side
                                && *eid != me.eid
                                && c.minion(*eid).is_some_and(|m| m.is(Races::UNDEAD)) =>
                        {
                            2
                        }
                        Event::ExcessSummon { side, card }
                            if *side == me.side
                                && db().get(*card).races.intersects(Races::UNDEAD) =>
                        {
                            6
                        }
                        _ => return,
                    };
                    c.buff_perm(me.side, me.eid, n * me.g(), n * me.g());
                }),
                ..E
            },
        ),
        (
            "BG30_129",
            Script {
                listens: ev::EXCESS_SUMMON,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::ExcessSummon { side, .. } if *side == me.side) {
                        for t in c.friendly(me.side) {
                            c.buff_perm(me.side, t, 2 * me.g(), 2 * me.g());
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG31_301",
            Script {
                activate: Some((1, TargetSpec::FriendlyOther, |c, me, t| {
                    let n = c.end_of_turn_mult(me.side) * me.g() as u32;
                    c.run_minion_hook(me.side, t, |s| s.end_of_turn, n, "trigger end of turn");
                })),
                ..E
            },
        ),
        (
            "BG32_891",
            Script {
                deathrattle: Some(|c, me| give_n(c, me.side, "BG28_886", me.g() as usize)),
                ..E
            },
        ),
        (
            "BG32_892",
            Script {
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { side, tavern: true, .. } if *side == me.side)
                    {
                        for _ in 0..me.g() {
                            c.hero_damage(me.side, 1);
                            for t in c.friendly_where(me.side, |m| m.is(Races::DEMON)) {
                                c.buff(t, 1, 1);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG33_893",
            Script {
                listens: ev::CARD_PLAYED,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::CardPlayed { side, card, .. } if *side == me.side && (1..=3).contains(&db().get(*card).tier))
                    {
                        for t in c.friendly_where(me.side, |m| m.is(Races::MURLOC)) {
                            c.buff(t, 4 * me.g(), 4 * me.g());
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG33_884",
            Script {
                listens: ev::ATTACKS,
                on_event: Some(|c, me, e| {
                    if let Event::Attacks { side, attacker, .. } = e
                        && *side == me.side
                        && c.minion(*attacker).is_some_and(|m| {
                            crate::script::minion_has(m, crate::script::Hook::Rally)
                        })
                    {
                        for t in c.friendly(me.side) {
                            for _ in 0..3 * me.g() {
                                c.play_gem(me.side, t);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG33_826",
            Script {
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { side, tavern: true, .. } if *side == me.side)
                    {
                        for _ in 0..me.g() {
                            for t in c.friendly_where(me.side, |m| m.is(Races::PIRATE)) {
                                c.buff(t, 3, 2);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG34_175",
            Script {
                listens: ev::MAGNETIZED,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Magnetized { side, .. } if *side == me.side) {
                        for t in c.friendly(me.side) {
                            c.buff(t, 5 * me.g(), 5 * me.g());
                        }
                    }
                }),
                ..E
            },
        ),
    ]
}
