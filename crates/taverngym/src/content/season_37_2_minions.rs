//! Ordinary 37.2 families. Public normal/golden texts are the input; inherited
//! "improve" arithmetic and generated-card pool rules remain preview assumptions.
use super::season_37_2::{card, entry, merge_mission, mission};
use super::*;

fn give(c: &mut Ctx, me: Me, dbf: u32, count: i32) {
    for _ in 0..count {
        c.give_card(me.side, card(dbf));
    }
}

fn invocation(c: &mut Ctx, me: Me) {
    for _ in 0..me.g() {
        let dbf = [135223, 135224, 135225, 135222][c.g.rng.below(4)];
        c.give_card(me.side, card(dbf));
    }
}

fn beast_bonus(c: &mut Ctx, side: Side, a: i32, h: i32) {
    c.bump_player_stat(side, |st| {
        st.beast_atk = st.beast_atk.saturating_add(a);
        st.beast_hp = st.beast_hp.saturating_add(h);
    });
}

fn spell_bonus(c: &mut Ctx, side: Side, a: i32, h: i32) {
    if let Some(p) = c.player_stats_mut(side) {
        p.spell_atk = p.spell_atk.saturating_add(a);
        p.spell_hp = p.spell_hp.saturating_add(h);
    }
}

fn random_keyword_until_next_turn(c: &mut Ctx, target: EntityId) {
    let have = c.find_any(target).map_or(Kw::NONE, |m| m.kw);
    let missing: Vec<_> = Kw::BONUS.into_iter().filter(|k| !have.has(*k)).collect();
    if let Some(&kw) = c.g.rng.pick(&missing) {
        c.give_kw_temp(target, kw);
    }
}

fn grant_growth(c: &mut Ctx, me: Me, target: EntityId) {
    let (a, h) = c.spell_extra_with_mods(me.side, me.spell_mods);
    if let Some(m) = c.find_any_mut(target) {
        let base: i32 = if me.card == cid("BG28_814") { 3 } else { 2 };
        m.attach_stats(me.card, base.saturating_add(a), base.saturating_add(h));
    }
}

fn grow(c: &mut Ctx, me: Me) {
    if let Some((a, h)) = me.granted_stats {
        c.buff(me.eid, a, h);
    }
}

/// Prefer the named minion when legal; otherwise independently select a legal
/// target for this cast. No legal target means the cast does not occur.
fn cast_preferring(c: &mut Ctx, side: Side, spell: CardId, data: i32, target: EntityId) {
    cast_preferring_with_mods(c, side, spell, data, target, crate::state::SpellMods::NONE);
}

fn cast_preferring_with_mods(
    c: &mut Ctx,
    side: Side,
    spell: CardId,
    data: i32,
    target: EntityId,
    mods: crate::state::SpellMods,
) {
    let Some(spec) = effect_target_spec(spell) else {
        return;
    };
    let target = if spec == TargetSpec::None {
        Some(0)
    } else {
        let candidates = c.legal_targets(side, spec, 0);
        if candidates.contains(&target) {
            Some(target)
        } else {
            c.g.rng.pick(&candidates).copied()
        }
    };
    if let Some(target) = target {
        c.you_cast_with_mods(side, spell, data, target, 0, mods);
    }
}

fn arm_combat_queue(c: &mut Ctx, me: Me) -> bool {
    c.combat
        && c.minion_mut(me.eid).is_some_and(|m| {
            if m.counter != 0 {
                false
            } else {
                m.counter = 1;
                true
            }
        })
}

fn queue_snapper(c: &mut Ctx, me: Me) {
    if !arm_combat_queue(c, me) {
        return;
    }
    for _ in 0..me.g() {
        c.when_space(
            me.side,
            crate::engine::SpaceReq::AttackFromSource {
                source: me.eid,
                card: cid("BG32_201t"),
            },
        );
    }
}

fn queue_prototype(c: &mut Ctx, me: Me) {
    let ready = arm_combat_queue(c, me);
    if ready {
        c.when_space(
            me.side,
            crate::engine::SpaceReq::FromSource {
                source: me.eid,
                card: if me.golden {
                    db().golden_of(cid("BG_TTN_401"))
                } else {
                    cid("BG_TTN_401")
                },
            },
        );
    }
}

fn bounty_offers(c: &mut Ctx, side: Side, n: usize) {
    for _ in 0..n {
        if !c.shop_make_room(side) {
            break;
        }
        let card = cid(BOUNTIES[c.g.rng.below(BOUNTIES.len())]);
        let sid = c.g.alloc_eid();
        let mut offer = crate::state::ShopSlot::new(sid, Item::spell(card));
        offer.price = Some(1);
        if let Some(p) = c.player(side) {
            p.shop.push(offer);
        }
        c.shop_priority.push(sid);
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        ("BG_TTN_401", E), // Summon history / per-instance participation in engine::bonus_of.
        (
            "BG32_172",
            Script {
                deathrattle: Some(|c, me| summon_n(c, me, "BG_TTN_401", 1, me.golden)),
                ..E
            },
        ),
        (
            "BG32_201",
            Script {
                start_of_combat: Some(queue_snapper),
                listens: ev::SUMMONED,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Summoned { side, eid } if *side == me.side && *eid == me.eid)
                    {
                        queue_snapper(c, me);
                    }
                }),
                flags: flag::COMBAT_USES,
                ..E
            },
        ),
        entry(
            134547,
            Script {
                start_of_combat: Some(queue_prototype),
                listens: ev::SUMMONED,
                on_event: Some(|c, me, e| {
                    if matches!(e,Event::Summoned{side,eid} if *side==me.side && *eid==me.eid) {
                        queue_prototype(c, me);
                    }
                }),
                flags: flag::COMBAT_USES,
                ..E
            },
        ),
        entry(
            134589,
            Script {
                listens: ev::EXCESS_SUMMON,
                on_event: Some(|c, me, e| {
                    if matches!(e,Event::ExcessSummon{side,..} if *side==me.side) {
                        let highest = c.boards[me.side]
                            .iter()
                            .filter(|m| m.alive())
                            .map(|m| m.hp)
                            .max();
                        let targets = c.friendly_where(me.side, |m| Some(m.hp) == highest);
                        if let Some(&target) = c.g.rng.pick(&targets) {
                            c.buff(target, 10 * me.g(), 10 * me.g());
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135705,
            Script {
                on_sell: Some(|c, me| {
                    let prev = c.shop_fixup.take();
                    c.shop_fixup = Some(if me.golden {
                        |c, s| bounty_offers(c, s, 4)
                    } else {
                        |c, s| bounty_offers(c, s, 2)
                    });
                    c.refresh_shop(me.side);
                    c.shop_fixup = prev;
                }),
                ..E
            },
        ),
        entry(
            135940,
            Script {
                battlecry_target: TargetSpec::HandMinion,
                battlecry: Some(|c, me, t| {
                    let n = c
                        .player_stats(me.side)
                        .map_or(0, |p| p.tavern_spells_cast_turn);
                    let v = (6 * me.g()).saturating_mul(n.saturating_add(1));
                    c.buff(t, v, v);
                }),
                shown: Some(|c, sh| {
                    let n = c
                        .player_stats(sh.side)
                        .map_or(0, |p| p.tavern_spells_cast_turn);
                    let v = (6 * sh.g()).saturating_mul(n.saturating_add(1));
                    vec![v, v]
                }),
                ..E
            },
        ),
        (
            "BG28_814",
            Script {
                // Echoing Roar; two different casts retain separate payloads.
                spell: Some(grant_growth),
                spell_target: TargetSpec::Friendly,
                end_of_turn: Some(grow),
                shown: Some(|c, sh| shown_spell_stats(c, sh, 3, 3)),
                ..E
            },
        ),
        entry(
            136015,
            Script {
                spell: Some(|c, me, _| {
                    for target in c.friendly_where(me.side, |m| m.is(Races::DRAGON)) {
                        grant_growth(c, me, target);
                    }
                }),
                end_of_turn: Some(grow),
                shown: Some(|c, sh| shown_spell_stats(c, sh, 2, 2)),
                ..E
            },
        ),
        entry(
            134533,
            Script {
                activate: Some((2, TargetSpec::None, |c, me, _| {
                    // E44 golden picture: two independent casts, still costs 2.
                    for _ in 0..me.g() {
                        c.you_cast(me.side, card(136015), 0, 0, 0);
                    }
                })),
                listens: ev::PLAYED,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Played { side, played, .. } if *side == me.side && played.races.intersects(Races::DRAGON))
                        && let Some(m) = c.minion_mut(me.eid)
                    {
                        m.activations = 0;
                    }
                }),
                ..E
            },
        ),
        entry(
            135611,
            Script {
                rally: Some(|c, me, _| give_n(c, me.side, "BG28_814", me.g() as usize)),
                deathrattle: Some(|c, me| give_n(c, me.side, "BG28_814", me.g() as usize)),
                ..E
            },
        ),
        entry(134525, E), // Pain Promoter: all-zone bonus in engine::bonus_of.
        entry(136216, E), // Printed 1/1 Monkey; U'cha sets the summoned body's base stats.
        entry(
            136104,
            Script {
                // Goldrinn's Blessing
                spell: Some(|c, me, _| {
                    let (a, h) = c.spell_extra_with_mods(me.side, me.spell_mods);
                    beast_bonus(c, me.side, 1i32.saturating_add(a), 1i32.saturating_add(h));
                }),
                shown: Some(|c, sh| shown_spell_stats(c, sh, 1, 1)),
                ..E
            },
        ),
        entry(
            135260,
            Script {
                // Unholy Ritual: gained DR is not the host's golden effect.
                spell_target: TargetSpec::AnyRace(Races::UNDEAD),
                spell: Some(|c, me, target| {
                    if let Some(m) = c.find_any_mut(target) {
                        m.gained_dr.push(me.card);
                    }
                }),
                deathrattle: Some(|c, me| summon_n(c, me, SKELETON, 2, false)),
                ..E
            },
        ),
        entry(
            136070,
            Script {
                // Tumultuous Growth
                spell_target: TargetSpec::FriendlyOrTavern,
                spell: Some(|c, me, target| {
                    let tier = c.tier(me.side);
                    for _ in 0..2 {
                        // Like other random generators, do not generate this same source.
                        if let Some(spell) = c.random_spell(|d| d.tier <= tier && d.cid != me.card)
                        {
                            cast_preferring(c, me.side, spell, 0, target);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134513,
            Script {
                // Obsessive Artisan
                on_create: Some(|m| m.mission = Some(mission(5))),
                on_merge: Some(merge_mission),
                listens: ev::BOUGHT,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Bought { side, .. } if *side == me.side)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        for _ in 0..me.g() {
                            c.discover_minion(me.side, me.card, 3, |d| d.tier == 4);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134523,
            Script {
                // Nonchalant Napper
                listens: ev::ATTACKS,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Attacks { defender, .. } if *defender == me.eid) {
                        let tier = c.tier(me.side);
                        for _ in 0..me.g() {
                            if let Some(spell) = c.random_spell(|d| d.tier <= tier) {
                                c.give_card(me.side, spell);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134527,
            Script {
                // Imp-erial
                on_create: Some(|m| m.mission = Some(mission(5))),
                on_merge: Some(merge_mission),
                listens: ev::ATTACKS,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Attacks { defender, .. } if *defender == me.eid)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        let tier = c.tier(me.side);
                        for _ in 0..me.g() {
                            if let Some(demon) = c.random_minion(|d| {
                                d.tier <= tier
                                    && d.races.intersects(Races::DEMON)
                                    && d.golden.is_some()
                            }) {
                                c.give_card(me.side, db().golden_of(demon));
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134535,
            Script {
                // Twilight Traverser
                end_of_turn: Some(|c, me| give_random_of(c, me.side, &CHROMADRAKES, me.g())),
                ..E
            },
        ),
        entry(
            134537,
            Script {
                on_sell: Some(|c, me| give(c, me, 135226, me.g())),
                ..E
            },
        ),
        entry(
            134539,
            Script {
                // Land Upheaver: gold repeats the complete normal effect.
                deathrattle: Some(|c, me| {
                    let n = c.player_stats(me.side).map_or(0, |p| p.elementals_played);
                    let k = 2i32.saturating_mul(n.saturating_add(1));
                    for _ in 0..me.g() {
                        for target in c.friendly_where(me.side, |m| m.is(Races::ELEMENTAL)) {
                            c.buff(target, k, k);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134541,
            Script {
                end_of_turn: Some(invocation),
                ..E
            },
        ),
        entry(
            134543,
            Script {
                battlecry: Some(|c, me, _| invocation(c, me)),
                deathrattle: Some(invocation),
                ..E
            },
        ),
        entry(
            134549,
            Script {
                // Hammer Hero: only magnetizations witnessed while present.
                flags: flag::IMPROVES,
                listens: ev::SHIELD_LOST | ev::MAGNETIZED,
                on_event: Some(|c, me, e| match e {
                    Event::Magnetized { side, .. } if *side == me.side => {
                        c.counter_perm(me.side, me.eid, me.g());
                    }
                    Event::ShieldLost { side, .. } if *side == me.side => {
                        let k = c
                            .minion(me.eid)
                            .map_or(me.g(), |m| me.g().saturating_add(m.counter));
                        for target in c.friendly(me.side) {
                            c.buff(target, k, k);
                        }
                    }
                    _ => {}
                }),
                ..E
            },
        ),
        entry(
            134555,
            Script {
                // Gorloc Gardener: recurrent, not a once-only Mission.
                listens: ev::PLAYED,
                on_event: Some(|c, me, e| {
                    if !matches!(e, Event::Played { side, played, .. } if *side == me.side && played.source != me.eid)
                    {
                        return;
                    }
                    let ready = c.minion_mut(me.eid).is_some_and(|m| {
                        m.counter = (m.counter + 1) % 3;
                        m.counter == 0
                    });
                    if ready {
                        for _ in 0..me.g() {
                            if let Some(spell) = c.random_spell(|d| d.tier == 3) {
                                c.give_card(me.side, spell);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134557,
            Script {
                // Bloodfin Scholar: snapshot before either cast changes the hand.
                end_of_turn: Some(|c, me| {
                    let spell = c.player_ref(me.side).and_then(|p| {
                        p.hand.iter().find_map(|h| match h.item {
                            Item::Spell { card, data, mods }
                                if h.locked == 0 && is_tavern_spell_instance(card, data) =>
                            {
                                Some((card, data, mods))
                            }
                            _ => None,
                        })
                    });
                    if let Some((spell, data, mods)) = spell {
                        for _ in 0..me.g() {
                            cast_preferring_with_mods(c, me.side, spell, data, me.eid, mods);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134581,
            Script {
                // Dauntless Adventurer
                battlecry_target: TargetSpec::FriendlyRace(Races::QUILBOAR),
                battlecry: Some(|c, me, target| {
                    let gems = 2 * me.g() * (1 + distinct_bonus_keywords(c, me.side));
                    gems_on(c, me.side, target, gems);
                }),
                ..E
            },
        ),
        entry(
            134585,
            Script {
                // Includes spells cast by effects, without making them YOUR casts.
                on_create: Some(|m| m.mission = Some(mission(8))),
                on_merge: Some(merge_mission),
                listens: ev::SPELL_RESOLVED,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::SpellResolved { target, .. } if *target == me.eid)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        gem_bonus(c, me.side, 2 * me.g(), 3 * me.g());
                    }
                }),
                ..E
            },
        ),
        entry(
            134587,
            Script {
                listens: ev::GOLD_SPENT,
                on_event: Some(|c, me, e| {
                    gold_counter(c, me, e, 5, |c, me| {
                        for _ in 0..me.g() {
                            random_keyword_until_next_turn(c, me.eid);
                        }
                    })
                }),
                ..E
            },
        ),
        entry(
            134593,
            Script {
                battlecry: Some(|c, me, _| give(c, me, 135260, me.g())),
                ..E
            },
        ),
        entry(
            134595,
            Script {
                on_create: Some(|m| m.mission = Some(mission(18))),
                on_merge: Some(merge_mission),
                listens: ev::DIED,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Died { side, .. } if *side == me.side)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        c.bump_player_stat(me.side, |st| {
                            st.undead_atk = st.undead_atk.saturating_add(10 * me.g())
                        });
                    }
                }),
                ..E
            },
        ),
        entry(
            134609,
            Script {
                // Tainted Tormentor
                listens: ev::SUMMONED,
                on_event: Some(|c, me, e| {
                    if let Event::Summoned { side, eid } = e
                        && *side == me.side
                        && *eid != me.eid
                        && c.minion(*eid).is_some_and(|m| m.is(Races::ABERRATION))
                    {
                        let n = c.player_stats(me.side).map_or(0, |p| p.cards_discarded);
                        c.buff(*eid, (3 * me.g()).saturating_mul(n.saturating_add(1)), 0);
                    }
                }),
                ..E
            },
        ),
        entry(
            134611,
            Script {
                listens: ev::SUMMONED,
                on_event: Some(|c, me, e| {
                    if let Event::Summoned { side, eid } = e
                        && *side == me.side
                        && *eid != me.eid
                        && c.minion(*eid).is_some_and(|m| m.is(Races::ABERRATION))
                    {
                        c.buff(me.eid, 2 * me.g(), me.g());
                        buff_deity(c, me.side, 2 * me.g(), me.g());
                    }
                }),
                ..E
            },
        ),
        entry(
            134615,
            Script {
                // Snapshot physical neighbors before discard-triggered hand edits.
                activate: Some((0, TargetSpec::Hand, |c, me, target| {
                    let Some(p) = c.player_ref(me.side) else {
                        return;
                    };
                    let Some(i) = p
                        .hand
                        .iter()
                        .position(|h| h.hid == target && crate::recruit::discardable(h))
                    else {
                        return;
                    };
                    let victims: Vec<_> = p.hand[i.saturating_sub(1)..(i + 2).min(p.hand.len())]
                        .iter()
                        .map(|h| h.hid)
                        .collect();
                    let mut n = 0;
                    for hid in victims {
                        n += i32::from(crate::recruit::discard_card(c, me.side, hid).is_some());
                    }
                    c.gain_gold(me.side, n * me.g());
                })),
                ..E
            },
        ),
        entry(
            134619,
            Script {
                avenge: Some((3, 3, |c, me| buff_deity(c, me.side, 7 * me.g(), 7 * me.g()))),
                ..E
            },
        ),
        (
            "BG33_817",
            Script {
                // Sanctify, an old definition newly required by this family.
                spell: Some(|c, me, _| {
                    for target in c.friendly_where(me.side, |m| m.has(Kw::DIVINE_SHIELD)) {
                        spell_buff(c, me, target, 4, 0);
                    }
                }),
                shown: Some(|c, sh| {
                    vec![4i32.saturating_add(c.spell_extra_with_mods(sh.side, sh.spell_mods).0)]
                }),
                ..E
            },
        ),
        entry(
            135013,
            Script {
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, e| {
                    if aimed_at_me(c, me, e) {
                        for _ in 0..me.g() {
                            c.you_cast(me.side, cid("BG33_817"), 0, 0, 0);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135023,
            Script {
                listens: ev::SHIELD_LOST,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::ShieldLost { side, .. } if *side == me.side) {
                        spell_bonus(c, me.side, me.g(), 0);
                    }
                }),
                ..E
            },
        ),
        entry(
            135215,
            Script {
                end_of_turn: Some(|c, me| {
                    let repeats = me.g() * (1 + distinct_bonus_keywords(c, me.side));
                    for _ in 0..repeats {
                        for target in c.friendly_where(me.side, |m| m.is(Races::ELEMENTAL)) {
                            c.buff(target, 3, 3);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135238,
            Script {
                activate: Some((
                    1,
                    TargetSpec::AnyRaceOther(Races::UNDEAD),
                    |c, me, target| {
                        for _ in 0..me.g() {
                            c.you_cast(me.side, card(135260), 0, target, 0);
                        }
                    },
                )),
                ..E
            },
        ),
        entry(
            135242,
            Script {
                activate: Some((
                    0,
                    TargetSpec::FriendlyRaceOther(Races::UNDEAD),
                    |c, me, target| {
                        if c.minion(target)
                            .is_some_and(|m| m.alive() && m.is(Races::UNDEAD))
                        {
                            c.destroy(target);
                            c.resolve_deaths();
                            c.gain_gold(me.side, 2 * me.g());
                        }
                    },
                )),
                ..E
            },
        ),
        entry(
            135473,
            Script {
                on_create: Some(|m| m.mission = Some(mission(20))),
                on_merge: Some(merge_mission),
                listens: ev::DAMAGED,
                on_event: Some(|c, me, e| {
                    if let Event::Damaged { eid, amount, .. } = e
                        && *eid == me.eid
                        && *amount > 0
                        && c.advance_mission(me.side, me.eid, *amount as u32)
                    {
                        give_n(c, me.side, "BGS_Treasures_030", me.g() as usize);
                    }
                }),
                ..E
            },
        ),
        entry(
            135699,
            Script {
                on_create: Some(|m| m.mission = Some(mission(5))),
                on_merge: Some(merge_mission),
                listens: ev::SHIELD_LOST,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::ShieldLost { side, .. } if *side == me.side)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        let tier = c.tier(me.side);
                        for _ in 0..2 * me.g() {
                            if let Some(m) = c.random_minion(|d| {
                                d.tier <= tier
                                    && d.races.intersects(Races::MECH)
                                    && d.kw.has(Kw::MAGNETIC)
                            }) {
                                c.give_card(me.side, m);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135914,
            Script {
                // Actual dead entity, including granted Deathrattles.
                listens: ev::DIED,
                on_event: Some(|c, me, e| {
                    if let Event::Died { side, eid, .. } = e
                        && *side == me.side
                        && c.dead_record(*side, *eid)
                            .is_some_and(|d| d.had_deathrattle)
                    {
                        c.bump_player_stat(me.side, |st| {
                            st.undead_atk = st.undead_atk.saturating_add(2 * me.g())
                        });
                    }
                }),
                ..E
            },
        ),
        entry(
            135916,
            Script {
                listens: ev::ATTACKS,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Attacks { defender, .. } if *defender == me.eid) {
                        let mut candidates = c.friendly_where(me.side, |m| {
                            m.eid != me.eid && !m.has(Kw::DIVINE_SHIELD)
                        });
                        c.g.rng.shuffle(&mut candidates);
                        for target in candidates.into_iter().take(me.g() as usize) {
                            c.give_kw(target, Kw::DIVINE_SHIELD);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135977,
            Script {
                avenge: Some((4, 4, |c, me| {
                    for _ in 0..me.g() {
                        let targets: Vec<_> = c.boards[1 - me.side]
                            .iter()
                            .filter(|m| m.alive())
                            .map(|m| (m.eid, m.hp as i64))
                            .collect();
                        let Some(target) = c.pick_max(targets) else {
                            return;
                        };
                        let attack = c.minion(me.eid).map_or(0, |m| m.atk);
                        c.damage(me.eid, target, attack);
                        c.resolve_deaths();
                    }
                })),
                ..E
            },
        ),
        entry(
            135981,
            Script {
                activate: Some((0, TargetSpec::Hand, |c, me, target| {
                    if crate::recruit::discard_card(c, me.side, target).is_none() {
                        return;
                    };
                    let targets = c.friendly_where(me.side, |m| m.is(Races::ABERRATION));
                    for target in targets.into_iter().take(me.g() as usize) {
                        c.give_kw_temp(target, Kw::REBORN);
                    }
                })),
                ..E
            },
        ),
        entry(
            136053,
            Script {
                activate: Some((0, TargetSpec::AnyOther, |c, me, target| {
                    for _ in 0..2 * me.g() {
                        random_keyword_until_next_turn(c, target);
                    }
                })),
                ..E
            },
        ),
        entry(
            136108,
            Script {
                battlecry: Some(|c, me, _| give(c, me, 136104, me.g())),
                ..E
            },
        ),
        entry(
            136110,
            Script {
                avenge: Some((4, 4, |c, me| spell_bonus(c, me.side, me.g(), 2 * me.g()))),
                ..E
            },
        ),
        entry(
            136112,
            Script {
                on_create: Some(|m| m.mission = Some(mission(60))),
                on_merge: Some(merge_mission),
                listens: ev::DAMAGED,
                on_event: Some(|c, me, e| {
                    if let Event::Damaged { source, amount, .. } = e
                        && *source == me.eid
                        && *amount > 0
                        && c.advance_mission(me.side, me.eid, *amount as u32)
                    {
                        // Tier 7 is explicit and not limited by the owner's Tavern tier.
                        for _ in 0..me.g() {
                            if let Some(minion) = c.random_minion(|d| d.tier == 7) {
                                c.give_card(me.side, minion);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            136123,
            Script {
                battlecry: Some(|c, me, _| give_n(c, me.side, "BG28_897", 2 * me.g() as usize)),
                ..E
            },
        ),
        entry(
            136125,
            Script {
                deathrattle: Some(|c, me| give_n(c, me.side, "BG28_897", 2 * me.g() as usize)),
                ..E
            },
        ),
        entry(
            136127,
            Script {
                rally: Some(|c, me, _| give(c, me, 136104, me.g())),
                ..E
            },
        ),
        entry(
            136129,
            Script {
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, e| {
                    if aimed_at_me(c, me, e) {
                        beast_bonus(c, me.side, 2 * me.g(), 2 * me.g());
                    }
                }),
                ..E
            },
        ),
        entry(
            136159,
            Script {
                on_create: Some(|m| m.mission = Some(mission(1))),
                on_merge: Some(merge_mission),
                listens: ev::SUMMONED,
                on_event: Some(|c, me, e| {
                    if matches!(e, Event::Summoned { side, .. } if *side == me.side)
                        && c.board_full(me.side)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        for target in c.friendly(me.side) {
                            c.buff_perm(me.side, target, 2 * me.g(), me.g());
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            136214,
            Script {
                deathrattle: Some(|c, me| {
                    let n = c.player_stats(me.side).map_or(0, |p| p.tavern_spells_cast);
                    let mut monkey =
                        c.new_minion(me.side, card(if me.golden { 136217 } else { 136216 }));
                    let stats = (2 * me.g()).saturating_mul(n.saturating_add(1));
                    monkey.set_base_stats(stats, stats);
                    c.summon(me.side, me.pos, monkey);
                }),
                ..E
            },
        ),
        entry(
            136346,
            Script {
                flags: flag::IMPROVES,
                end_of_turn: Some(|c, me| {
                    let k = c
                        .minion(me.eid)
                        .map_or(me.g(), |m| me.g().saturating_add(m.counter));
                    for (target, _) in one_minion_per_type(c, me.side, |_| true) {
                        c.buff(target, 3i32.saturating_mul(k), 3i32.saturating_mul(k));
                    }
                    c.counter_perm(me.side, me.eid, me.g());
                }),
                ..E
            },
        ),
        entry(
            136591,
            Script {
                flags: flag::TURN_USES,
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, e| {
                    if !aimed_at_me(c, me, e) {
                        return;
                    };
                    let allowed = c.minion_mut(me.eid).is_some_and(|m| {
                        if m.counter >= 3 {
                            return false;
                        };
                        m.counter += 1;
                        true
                    });
                    if allowed {
                        summon_n(c, me, SKELETON, me.g() as usize, false);
                    }
                }),
                ..E
            },
        ),
    ]
}
