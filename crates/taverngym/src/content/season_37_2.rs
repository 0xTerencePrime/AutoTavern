//! Public 37.2 effects. Registrations use verified DBF identities, independent
//! of provisional client string aliases. Pool activation is a separate gate.
use super::*;

pub(crate) fn card(dbf: u32) -> CardId {
    db().find_dbf(dbf)
        .unwrap_or_else(|| panic!("missing 37.2 DBF {dbf}"))
}

pub(super) fn entry(dbf: u32, script: Script) -> (&'static str, Script) {
    (db().get(card(dbf)).id.as_str(), script)
}

pub(super) fn mission(goal: u32) -> crate::state::MissionState {
    crate::state::MissionState {
        progress: 0,
        goal,
        completed: false,
    }
}

// Follow the engine's existing Treasure Parrot golden-card convention: a new
// golden can complete its own Mission, carrying the furthest unfinished part.
// The new Mission keyword's general merge policy remains a live-client check.
pub(super) fn merge_mission(golden: &mut Minion, parts: &[Minion]) {
    if let Some(state) = &mut golden.mission {
        state.progress = parts
            .iter()
            .filter_map(|m| m.mission)
            .filter(|m| !m.completed)
            .map(|m| m.progress)
            .max()
            .unwrap_or(0)
            .min(state.goal);
        state.completed = false;
    }
}

fn invocation(c: &mut Ctx, me: Me, target: EntityId) {
    let (stats, keyword) = match db().get(me.card).dbf {
        135223 => (3, Kw::TAUNT),
        135224 => (4, Kw::REBORN),
        135225 => (5, Kw::WINDFURY),
        135222 => (6, Kw::DIVINE_SHIELD),
        _ => unreachable!(),
    };
    spell_buff(c, me, target, stats, stats);
    if c.find_any(target).is_some_and(|m| m.is(Races::ELEMENTAL)) {
        c.give_kw_temp(target, keyword);
    }
}

// E47 / POLICY-S15-0003: English wins the unresolved Chinese Elemental restriction.
fn elemental_keyword_gain(c: &mut Ctx, me: Me, event: &Event) {
    let Event::BonusKeywordsGained { side, added, .. } = event else {
        return;
    };
    if *side != me.side {
        return;
    }
    for _ in 0..added.count_bonus() {
        // Golden text explicitly says twice; these are separate stat-gain events.
        for _ in 0..me.g() {
            if db().normal_of(me.card) == card(135874) {
                c.buff(me.eid, 3, 4);
            } else {
                for target in c.friendly(me.side) {
                    c.buff(target, 6, 6);
                }
            }
        }
    }
}

fn underrot_infestor(c: &mut Ctx, me: Me) {
    let attack = c.deathrattle_stats(me.side, me.eid).map_or(0, |s| s.0);
    let pos = if c.on_board(me.eid) {
        c.pos_right_of(me.eid)
    } else {
        me.pos
    };
    c.with_deferred_triples(|c| {
        // Both forms summon ordinary 1/1s. English "give" and the client
        // +{0}/+{1} enchantment add Attack, rather than set their final Attack.
        let summoned = c.summon_card(me.side, pos, cid("BGFYM_002t"), 2 * me.g() as usize);
        for target in summoned {
            c.buff(target, attack, 0);
        }
    });
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    let mut out = vec![
        entry(
            134613,
            Script {
                deathrattle: Some(underrot_infestor),
                ..E
            },
        ),
        entry(
            135874,
            Script {
                listens: ev::BONUS_KEYWORDS_GAINED,
                on_event: Some(elemental_keyword_gain),
                ..E
            },
        ),
        entry(
            135876,
            Script {
                listens: ev::BONUS_KEYWORDS_GAINED,
                on_event: Some(elemental_keyword_gain),
                ..E
            },
        ),
        entry(134521, E), // Hardy Felhound: its printed Resilient is a core keyword.
        entry(136260, E), // Cut-Rate Crewman: intrinsic pricing uses the unified quote.
        entry(136409, E), // Battlecry price aura is quoted live; selling removes it immediately.
        entry(
            134529,
            Script {
                end_of_turn: Some(|c, me| {
                    if let Some(p) = c.player(me.side) {
                        let discounts = &mut p.stats.battlecry_discounts;
                        discounts.resize(discounts.len().max(me.g() as usize), 0);
                        for amount in discounts.iter_mut().take(me.g() as usize) {
                            *amount = amount.saturating_add(1);
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134573,
            Script {
                start_of_turn: Some(|c, me| {
                    let n = c.player_ref(me.side).map_or(0, |p| p.shop.len());
                    let chosen = c.g.rng.sample_indices(n, 2);
                    if let Some(p) = c.player(me.side) {
                        for i in chosen {
                            p.shop[i].discount = p.shop[i].discount.saturating_add(me.g());
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            136262,
            Script {
                on_create: Some(|m| m.mission = Some(mission(1))),
                on_merge: Some(merge_mission),
                turn_end_check: Some(|c, me| {
                    if c.minion(me.eid).is_some_and(|m| m.atk >= 7)
                        && c.advance_mission(me.side, me.eid, 1)
                    {
                        c.add_max_gold(me.side, me.g());
                    }
                }),
                ..E
            },
        ),
        entry(
            135872,
            Script {
                on_create: Some(|m| m.mission = Some(mission(8))),
                on_merge: Some(merge_mission),
                shown: Some(|_, sh| {
                    vec![
                        8,
                        sh.minion
                            .and_then(|m| m.mission)
                            .map_or(8, |m| m.goal.saturating_sub(m.progress))
                            as i32,
                    ]
                }),
                listens: ev::BONUS_KEYWORDS_GAINED,
                on_event: Some(|c, me, event| {
                    if let Event::BonusKeywordsGained { side, added, .. } = event
                        && *side == me.side
                        && c.advance_mission(me.side, me.eid, added.count_bonus() as u32)
                    {
                        for _ in 0..me.g() {
                            c.give_card(me.side, crate::cardid!("BG26_175"));
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135703,
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    c.discount_tavern(me.side, me.g());
                })),
                ..E
            },
        ),
        entry(
            134577,
            Script {
                listens: ev::BOUGHT,
                on_event: Some(|c, me, event| {
                    if let Event::Bought { side, price, .. } = event
                        && *side == me.side
                        && *price <= 2
                    {
                        // Golden text says "twice": retain two separate stat events.
                        for _ in 0..me.g() {
                            for target in c.friendly_where(me.side, |m| m.is(Races::PIRATE)) {
                                c.buff(target, 4, 4);
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            134579,
            Script {
                listens: ev::BONUS_KEYWORDS_GAINED,
                on_event: Some(|c, me, event| {
                    if let Event::BonusKeywordsGained { side, added, .. } = event
                        && *side == me.side
                    {
                        for _ in 0..added.count_bonus() {
                            for target in c.friendly(me.side) {
                                gems_on(c, me.side, target, 2 * me.g());
                            }
                        }
                    }
                }),
                ..E
            },
        ),
        entry(
            135226,
            Script {
                spell: Some(|c, me, _| {
                    for id in [135223, 135224, 135225, 135222] {
                        c.give_card(me.side, card(id));
                    }
                }),
                ..E
            },
        ),
    ];
    for id in [135223, 135224, 135225, 135222] {
        out.push(entry(
            id,
            Script {
                spell: Some(invocation),
                spell_target: TargetSpec::FriendlyOrTavern,
                ..E
            },
        ));
    }
    out
}
