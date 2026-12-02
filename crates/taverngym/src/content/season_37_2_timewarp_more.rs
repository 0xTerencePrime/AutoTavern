//! Additional 37.2 Timewarp effects built on existing primitives.
//! E25 records discard payment and the unresolved golden Willbreaker text conflict.
use super::season_37_2::entry;
use super::*;
fn lockbox(c: &mut Ctx, me: Me) {
    lockbox_or_hasten(c, me.side, me.g());
}
fn corrupted(c: &mut Ctx, me: Me) {
    give_n(c, me.side, "BG36_303", me.g() as usize);
}
pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        entry(
            135904,
            Script {
                listens: ev::GOLD_SPENT,
                on_event: Some(|c, me, e| {
                    gold_counter(c, me, e, 5, |c, me| {
                        for t in c.friendly_where(me.side, |m| m.is(Races::QUILBOAR)) {
                            gems_on(c, me.side, t, me.g());
                        }
                    })
                }),
                ..E
            },
        ),
        entry(
            135972,
            Script {
                activate: Some((3, TargetSpec::None, |c, me, _| {
                    for _ in 0..me.g() {
                        super::darkmoon::discover_prize(c, me.side, me.card, 3);
                    }
                })),
                ..E
            },
        ),
        entry(
            135976,
            Script {
                spell_target: TargetSpec::FriendlyOrTavern,
                spell: Some(|c, _, t| {
                    c.give_kw(t, Kw::BONUS.into_iter().fold(Kw::NONE, Kw::union))
                }),
                ..E
            },
        ),
        entry(
            135987,
            Script {
                deathrattle: Some(|c, me| {
                    let cards: Vec<_> = c.player_ref(me.side).map_or_else(Vec::new, |p| {
                        p.hand.iter().rev().take(2).map(|h| h.hid).collect()
                    });
                    // Snapshot the two physical rightmost cards. Locked cards cannot pay;
                    // fewer than two successful discards do not satisfy the summon condition (E25).
                    let n = cards
                        .into_iter()
                        .filter(|h| crate::recruit::discard_card(c, me.side, *h).is_some())
                        .count();
                    if n == 2 {
                        let m = c.new_minion(me.side, me.card);
                        let pos = if c.on_board(me.eid) {
                            c.pos_right_of(me.eid)
                        } else {
                            me.pos
                        };
                        c.summon(me.side, pos, m);
                    }
                }),
                ..E
            },
        ),
        entry(
            136137,
            Script {
                flags: flag::IMPROVES,
                listens: ev::PLAYED,
                on_event: Some(|c, me, e| {
                    if matches!(e,Event::Played{side,played,..} if *side==me.side && played.source!=me.eid && played.races.is_none())
                    {
                        c.counter_perm(me.side, me.eid, me.g());
                    }
                }),
                deathrattle: Some(|c, me| {
                    let count = c.deathrattle_counter(me);
                    let n = 2i32.saturating_mul(me.g().saturating_add(count));
                    for (e, _) in one_minion_per_type(c, me.side, |_| true) {
                        c.buff_perm(me.side, e, n, n);
                    }
                }),
                shown: Some(|_, sh| {
                    let n = 2i32.saturating_mul(sh.g().saturating_add(sh.counter()));
                    vec![n, n]
                }),
                ..E
            },
        ),
        entry(
            136139,
            Script {
                deathrattle: Some(|c, me| {
                    summon_n(c, me, "BG_UNG_999t2t1", 2 * me.g() as usize, false)
                }),
                ..E
            },
        ),
        entry(
            136151,
            Script {
                activate: Some((1, TargetSpec::FriendlyOther, |c, me, t| {
                    let Some(r) = c.minion(t).map(|m| m.races) else {
                        return;
                    };
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        c.discover_minion(me.side, me.card, 3, |d| {
                            d.tier <= tier && !r.is_none() && d.races.intersects(r)
                        });
                    }
                })),
                ..E
            },
        ),
        entry(
            136268,
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    let tier = c.tier(me.side);
                    let cards: Vec<_> = (0..3 * me.g())
                        .filter_map(|_| c.random_spell(|d| d.tier <= tier))
                        .collect();
                    crate::recruit::give_linked_group(c, me.side, &cards, me.g() as u8);
                })),
                ..E
            },
        ),
        entry(
            136278,
            Script {
                battlecry: Some(|c, me, _| lockbox(c, me)),
                deathrattle: Some(lockbox),
                rally: Some(|c, me, _| lockbox(c, me)),
                ..E
            },
        ),
        entry(
            136280,
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    let hand: Vec<_> = c
                        .player_ref(me.side)
                        .map_or_else(Vec::new, |p| p.hand.iter().map(|h| h.hid).collect());
                    let mut n = 0i32;
                    for hid in hand {
                        if crate::recruit::discard_card(c, me.side, hid).is_some() {
                            n = n.saturating_add(1);
                        }
                    }
                    let v = n.saturating_mul(5 * me.g());
                    for eid in c.friendly(me.side) {
                        c.buff(eid, v, v);
                    }
                })),
                ..E
            },
        ),
        entry(
            136310,
            Script {
                battlecry: Some(|c, me, _| corrupted(c, me)),
                deathrattle: Some(corrupted),
                ..E
            },
        ),
        entry(
            136388,
            Script {
                battlecry: Some(|c, me, _| c.add_fodder(me.side, me.g() as u8, 3)),
                rally: Some(|c, me, _| c.add_fodder(me.side, me.g() as u8, 3)),
                ..E
            },
        ),
        entry(
            136435,
            Script {
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, e| {
                    if matches!(e,Event::SpellCast{side,tavern:true,..} if *side==me.side) {
                        c.add_fodder(me.side, 2 * me.g() as u8, 1);
                    }
                }),
                ..E
            },
        ),
    ]
}
