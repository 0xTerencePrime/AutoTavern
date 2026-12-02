//! Remaining public Timewarp families. E28 records inherited offering assumptions,
//! golden multi-target behavior and the unresolved Avalanche/Murozond source conflicts.
use super::season_37_2::entry;
use super::*;

fn discover_gifted(c: &mut Ctx, me: Me, min: u8, max: u8, most: bool) {
    let race = if most {
        c.most_common_race(me.side)
    } else {
        Some(Races::NONE)
    };
    let Some(race) = race else { return };
    let turn = c.g.turn;
    let common = if most {
        race
    } else if turn > 9 {
        c.most_common_race(me.side).unwrap_or(Races::NONE)
    } else {
        Races::NONE
    };
    let cands: Vec<_> =
        c.g.universe
            .iter()
            .copied()
            .filter(|x| {
                let d = db().get(*x);
                (min..=max).contains(&d.tier)
                    && (race.is_none() || d.races.intersects(race))
                    && c.g.pool.get(*x) > 0
                    && crate::recruit::gift_discoverable(d, turn)
                    && crate::recruit::late_gift_type_allowed(d, turn, common)
            })
            .collect();
    let gifts = window_gifts(c);
    let options = gifted_options(c, me.side, &cands, 3, &gifts, Races::NONE, false);
    c.offer_discover(me.side, me.card, options);
}

fn timewarp_discover(c: &mut Ctx, me: Me, major: bool, minions_only: bool) {
    for _ in 0..me.g() {
        let cands = super::timewarp::discover_cards(c, me.side, major, 2, 3, minions_only);
        let options = cands
            .into_iter()
            .map(|x| {
                if db().get(x).is_minion() {
                    Item::Minion(c.new_minion(me.side, x))
                } else {
                    Item::spell(x)
                }
            })
            .collect();
        c.offer_discover(me.side, me.card, options);
    }
}

fn rite(c: &mut Ctx, me: Me, target: EntityId) {
    let Some(card) = c.find_any(target).map(|m| m.card) else {
        return;
    };
    let def = db().get(card);
    let fit: Vec<_> = window_gifts(c)
        .into_iter()
        .filter(|g| gift_fits(c, me.side, *g, def, def.tier))
        .map(|g| (g, 1))
        .collect();
    let options = c
        .weighted_distinct(fit, 3)
        .into_iter()
        .map(|gift| {
            let mut m = c.new_minion(me.side, card);
            m.attached.push(gift);
            gift_init(&mut m, gift, c.g.turn);
            Item::Minion(m)
        })
        .collect();
    c.offer_discover(me.side, me.card, options);
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    let mut out = vec![
        entry(136304, E), // Every newly created shop offer passes prepare_shop_offer.
        entry(
            135902,
            Script {
                battlecry_target: TargetSpec::AnyNonGoldenRaceOther(Races::MURLOC),
                battlecry: Some(|c, me, t| {
                    let spec = TargetSpec::AnyNonGoldenRaceOther(Races::MURLOC);
                    let mut picks = vec![];
                    if c.legal_targets(me.side, spec, me.eid).contains(&t) {
                        picks.push(t);
                    }
                    let mut rest = c.friendly_where(me.side, |m| {
                        m.eid != me.eid
                            && m.eid != t
                            && m.is(Races::MURLOC)
                            && !m.golden
                            && db().get(m.card).golden.is_some()
                    });
                    c.g.rng.shuffle(&mut rest);
                    picks.extend(
                        rest.into_iter()
                            .take((me.g() as usize).saturating_sub(picks.len())),
                    );
                    for eid in picks {
                        if let Some(m) = c.find_any_mut(eid) {
                            make_golden(m);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135906,
            Script {
                flags: flag::IMPROVES,
                on_stat_gain: Some(|c, me, atk, _, _| {
                    if atk > 0 {
                        c.counter_perm(me.side, me.eid, me.g());
                    }
                }),
                deathrattle: Some(|c, me| {
                    let n = c.deathrattle_counter(me);
                    let hp = 3i32.saturating_mul(me.g().saturating_add(n));
                    for t in c.friendly_where(me.side, |m| m.eid != me.eid) {
                        c.buff(t, 0, hp);
                    }
                }),
                shown: Some(|_, sh| vec![3i32.saturating_mul(sh.g().saturating_add(sh.counter()))]),
                ..E
            },
        ),
        entry(
            136266,
            Script {
                on_stat_gain: Some(|c, me, atk, hp, _| {
                    buff_deity(
                        c,
                        me.side,
                        atk.saturating_mul(me.g()),
                        hp.saturating_mul(me.g()),
                    );
                }),
                ..E
            },
        ),
        entry(
            135910,
            Script {
                activate: Some((3, TargetSpec::None, |c, me, _| {
                    for _ in 0..me.g() {
                        discover_gifted(c, me, 4, 6, true);
                    }
                })),
                ..E
            },
        ),
        entry(
            135959,
            Script {
                spell: Some(|c, me, _| discover_gifted(c, me, 1, c.tier(me.side), true)),
                ..E
            },
        ),
        entry(
            135968,
            Script {
                on_merge: Some(|g, parts| {
                    g.counter = parts.iter().map(|m| m.counter).max().unwrap_or(0);
                }),
                start_of_turn: Some(|c, me| {
                    c.counter_perm(me.side, me.eid, 1);
                }),
                on_sell: Some(|c, me| {
                    let tier = 2i32.saturating_add(me.data.max(0)).min(6) as u8;
                    for _ in 0..me.g() {
                        discover_gifted(c, me, tier, tier, false);
                    }
                }),
                shown: Some(|_, sh| {
                    let tier = 2i32.saturating_add(sh.counter().max(0)).min(6);
                    vec![tier]
                }),
                ..E
            },
        ),
        entry(
            135974,
            Script {
                spell: Some(|c, me, _| {
                    for _ in 0..2 {
                        discover_gifted(c, me, 6, 6, false);
                    }
                }),
                ..E
            },
        ),
        entry(
            135975,
            Script {
                spell_target: TargetSpec::FriendlyOrTavern,
                spell: Some(rite),
                // Choosing a Gift is not Discovering the copied minion. Apply on-gain
                // before any triple and do not emit a spurious Discovered event.
                discover_pick: Some(|c, side, _, _bound, mut item| {
                    let gifts: Vec<_> = item
                        .as_minion()
                        .map_or_else(Vec::new, |m| m.attached.clone());
                    c.with_deferred_triples(|c| {
                        if let Item::Minion(m) = &mut item {
                            c.take_pool_copy(m);
                        }
                        if let Some(hid) = c.add_to_hand(side, item) {
                            c.attach_gifts(side, hid, &gifts);
                        }
                    });
                    None
                }),
                ..E
            },
        ),
        entry(
            135962,
            Script {
                // E47 / user English policy: "a friendly minion", without
                // a race or "another" restriction. Self-sale leaves no recipient.
                activate: Some((0, TargetSpec::Friendly, |c, me, t| {
                    let Some((side, pos)) = c.locate(t) else {
                        return;
                    };
                    if side != me.side {
                        return;
                    }
                    let m = c.boards[side][pos].clone();
                    let kw = Kw::BONUS
                        .into_iter()
                        .filter(|k| m.has(*k))
                        .fold(Kw::NONE, Kw::union);
                    c.sell_minion(side, pos);
                    c.buff(
                        me.eid,
                        m.atk.saturating_mul(me.g()),
                        m.max_hp.saturating_mul(me.g()),
                    );
                    c.give_kw(me.eid, kw);
                })),
                ..E
            },
        ),
        entry(
            136063,
            Script {
                hand_start_of_turn: Some(|c, me| {
                    if let Some(p) = c.player(me.side)
                        && let Some(h) = p.hand.iter_mut().find(|h| h.hid == me.eid)
                        && let Item::Spell { data, .. } = &mut h.item
                    {
                        *data = data.saturating_add(2);
                    }
                }),
                spell: Some(|c, me, _| c.gain_gold(me.side, 2i32.saturating_add(me.data.max(0)))),
                shown: Some(|_, sh| vec![2i32.saturating_add(sh.data.max(0))]),
                ..E
            },
        ),
        entry(
            136064,
            Script {
                activate: Some((4, TargetSpec::None, |c, me, _| {
                    timewarp_discover(c, me, false, true)
                })),
                ..E
            },
        ),
        entry(
            136067,
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    timewarp_discover(c, me, true, false)
                })),
                ..E
            },
        ),
        entry(
            136276,
            Script {
                on_sell_snapshot: Some(|c, me, sold| {
                    for _ in 0..me.g() {
                        let mut m = c.new_minion(me.side, cid("BG31_171t"));
                        m.set_stats(sold.atk, sold.max_hp);
                        for k in Kw::BONUS {
                            if sold.has(k) {
                                m.give(k);
                            }
                        }
                        c.add_to_hand(me.side, Item::Minion(m));
                    }
                }),
                ..E
            },
        ),
        entry(
            136340,
            Script {
                spell: Some(|c, me, _| {
                    if c.turn_data(me.side, me.card) == 0 {
                        c.add_turn_data(me.side, me.card, 1);
                    }
                }),
                ..E
            },
        ),
        entry(
            136447,
            Script {
                end_of_turn: Some(|c, me| {
                    for _ in 0..me.g() {
                        let card = cid(CHROMADRAKES[c.g.rng.below(CHROMADRAKES.len())]);
                        // Even a full hand loses the card but still triggers its printed Battlecry.
                        let eid = c.give_card(me.side, card).unwrap_or(0);
                        let mult = c.battlecry_mult(me.side);
                        c.trigger_battlecry_part(me.side, eid, card, 0, 0, mult);
                    }
                }),
                ..E
            },
        ),
    ];
    for id in [136057, 136058, 136060, 136061, 136062] {
        out.push(entry(id, super::hero_powers::power_of()));
    }
    out
}

/// Low-tier minions offered while Looter is present become Bounties. Stacked
/// Looters use the strongest threshold; the same offer is replaced only once.
pub fn prepare_shop_offer(
    c: &mut Ctx,
    side: Side,
    mut slot: crate::state::ShopSlot,
) -> crate::state::ShopSlot {
    if c.timewarp_suspended(side) {
        return slot;
    }
    let Some(m) = slot.item.as_minion() else {
        return slot;
    };
    let threshold = c.boards[side]
        .iter()
        .filter(|m| m.alive() && db().get(db().normal_of(m.card)).dbf == 136304)
        .map(|m| if m.golden { 3 } else { 2 })
        .max()
        .unwrap_or(0);
    if threshold == 0 || m.tier > threshold {
        return slot;
    }
    let bounty = cid(BOUNTIES[c.g.rng.below(BOUNTIES.len())]);
    c.g.pool.return_minion(m);
    slot.item = Item::spell(bounty);
    slot.price = None;
    slot.discount = 0;
    slot
}
