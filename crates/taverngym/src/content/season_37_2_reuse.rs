//! Directly returning families with no behavior in the old runtime (E34).
//! Reuse the engine's actual casts, gems, summons, Discover and Magnetic paths.
use super::*;

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        (
            "BG_CFM_315",
            Script {
                battlecry: Some(|c, me, _| summon_n(c, me, "BG_CFM_315t", 1, me.golden)),
                ..E
            },
        ),
        (
            "BG32_332",
            Script {
                end_of_turn: Some(|c, me| {
                    c.buff(me.eid, 2 * me.g(), 2 * me.g());
                    for _ in 0..me.g() {
                        give_random_bonus_keyword(c, me.eid);
                    }
                }),
                ..E
            },
        ),
        (
            "BG35_432",
            Script {
                deathrattle: Some(|c, me| give_n(c, me.side, "BG20_GEM_Taunt", me.g() as usize)),
                ..E
            },
        ),
        (
            "BG29_503",
            Script {
                battlecry: Some(|c, me, target| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        let options = c.minion_options(me.side, 3, |d| {
                            d.tier <= tier && d.races.intersects(Races::MECH)
                        });
                        c.offer_discover_from(me.side, me.card, Some(target), options);
                    }
                }),
                battlecry_target: TargetSpec::FriendlyRaceOther(Races::MECH),
                discover_pick: Some(|c, side, _, bound, item| {
                    let Item::Minion(mut m) = item else {
                        return None;
                    };
                    let card = m.card;
                    if let Some(host) = bound.filter(|host| {
                        c.boards[side]
                            .iter()
                            .any(|m| m.eid == *host && m.alive() && m.is(Races::MECH))
                    }) {
                        // Recruit magnetization immediately returns the discovered copy. In combat
                        // the attachment is temporary and must never reserve a pool copy.
                        if !c.combat {
                            c.take_pool_copy(&mut m);
                        }
                        crate::recruit::magnetize_onto(c, side, host, m);
                    }
                    // This is an actual Discover, but no card was added to the hand.
                    c.emit(Event::Discovered { side, card, hid: 0 });
                    None
                }),
                ..E
            },
        ),
        (
            "BG35_143",
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, "BG35_149", me.g() as usize)),
                deathrattle: Some(|c, me| give_n(c, me.side, "BG35_149", me.g() as usize)),
                ..E
            },
        ),
        (
            "BGS_071",
            Script {
                listens: ev::SUMMONED,
                on_event: Some(|c, me, e| {
                    if c.combat
                        && matches!(e, Event::Summoned { side, eid } if *side == me.side && *eid != me.eid && c.minion(*eid).is_some_and(|m| m.is(Races::MECH)))
                    {
                        c.buff(me.eid, 2 * me.g(), 0);
                        c.give_kw(me.eid, Kw::DIVINE_SHIELD);
                    }
                }),
                ..E
            },
        ),
        (
            "BG35_431",
            Script {
                end_of_turn: Some(|c, me| {
                    let times = 1 + c.minion(me.eid).map_or(0, |m| m.kw.count_bonus());
                    for _ in 0..times {
                        for target in c.friendly(me.side) {
                            gems_on(c, me.side, target, me.g());
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG32_822",
            Script {
                start_of_combat: Some(|c, me| {
                    let n = 2_i32.saturating_mul(
                        me.g()
                            .saturating_add(c.minion(me.eid).map_or(0, |m| m.counter)),
                    );
                    for target in c.friendly_where(me.side, |m| m.is(Races::DRAGON)) {
                        c.buff(target, n, n);
                    }
                }),
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellCast { side, tavern: true, .. } if *side == me.side)
                    {
                        c.counter_perm(me.side, me.eid, me.g());
                    }
                }),
                flags: flag::IMPROVES,
                shown: Some(|_, sh| {
                    let n = 2_i32.saturating_mul(sh.g().saturating_add(sh.counter()));
                    vec![n, n]
                }),
                ..E
            },
        ),
        (
            "BG33_888",
            Script {
                battlecry: Some(|c, me, _| {
                    give_n(c, me.side, "BG20_GEM_DivineShield", me.g() as usize)
                }),
                ..E
            },
        ),
        (
            "BGS_012",
            Script {
                deathrattle: Some(|c, me| {
                    if !c.combat {
                        return;
                    }
                    let cards: Vec<_> = c.cs[me.side]
                        .dead
                        .iter()
                        .filter(|d| d.races.intersects(Races::MECH))
                        .take(2 * me.g() as usize)
                        .map(|d| d.card)
                        .collect();
                    for (i, card) in cards.into_iter().enumerate() {
                        c.summon_card(me.side, me.pos + i, card, 1);
                    }
                }),
                ..E
            },
        ),
        (
            "BG26_159",
            Script {
                battlecry: Some(|c, me, _| gem_bonus(c, me.side, 0, me.g())),
                ..E
            },
        ),
        (
            "BG26_160",
            Script {
                deathrattle: Some(|c, me| gem_bonus(c, me.side, me.g(), 0)),
                ..E
            },
        ),
        (
            "BG35_433",
            Script {
                end_of_turn: Some(|c, me| give_n(c, me.side, "BG20_GEM_Reborn", me.g() as usize)),
                ..E
            },
        ),
        (
            "BG23_016",
            Script {
                battlecry: Some(|c, me, _| {
                    let present = c.boards[me.side].iter().fold(0, |mask, m| mask | m.races.0);
                    let missing = Races(Races::ALL.0 & !present);
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        c.discover_minion(me.side, me.card, 3, |d| {
                            d.tier <= tier && d.races.intersects(missing)
                        });
                    }
                }),
                ..E
            },
        ),
        (
            "BG31_300",
            Script {
                battlecry: Some(|c, me, target| {
                    for _ in 0..me.g() {
                        c.you_cast(me.side, cid("BG28_814"), 0, target, 0);
                    }
                }),
                battlecry_target: TargetSpec::FriendlyRaceOther(Races::DRAGON),
                ..E
            },
        ),
        (
            "BG26_148",
            Script {
                deathrattle: Some(|c, me| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        if let Some(card) = c.random_minion(|d| {
                            d.tier <= tier
                                && d.races.intersects(Races::MECH)
                                && d.kw.has(Kw::MAGNETIC)
                        }) {
                            c.give_card(me.side, card);
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG26_867",
            Script {
                deathrattle: Some(|c, me| {
                    for target in c.friendly_where(me.side, |m| m.is(Races::QUILBOAR)) {
                        gems_on(c, me.side, target, 3 * me.g());
                    }
                }),
                ..E
            },
        ),
        (
            "BG35_152",
            Script {
                battlecry: Some(|c, me, _| {
                    c.buff_tavern_tiers(me.side, 1, 3, 3 * me.g(), 3 * me.g())
                }),
                ..E
            },
        ),
        (
            "BG34_694",
            Script {
                deathrattle: Some(|c, me| give_n(c, me.side, "BG34_888", me.g() as usize)),
                ..E
            },
        ),
        (
            "BG35_149",
            Script {
                spell: Some(|c, me, target| {
                    spell_buff(c, me, target, 2, 2);
                    for target in c.friendly_where(me.side, |m| m.is(Races::MURLOC)) {
                        spell_buff(c, me, target, 2, 2);
                    }
                }),
                spell_target: TargetSpec::FriendlyOrTavern,
                shown: Some(|c, sh| {
                    let pair = shown_spell_stats(c, sh, 2, 2);
                    [pair.clone(), pair].concat()
                }),
                ..E
            },
        ),
        (
            "BG34_Giant_585",
            Script {
                rally: Some(|c, me, _| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        if let Some(card) =
                            c.random_minion(|d| d.tier <= tier && d.races.intersects(Races::DRAGON))
                        {
                            c.give_card(me.side, card);
                        }
                    }
                }),
                ..E
            },
        ),
        (
            "BG32_MagicItem_803",
            Script {
                on_attach: Some(|c, me| give_n(c, me.side, "BGS_078", 1)),
                ..E
            },
        ),
    ]
}
