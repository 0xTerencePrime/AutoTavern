//! Instance-sensitive 37.2 effects. The selected item carries its own parameters.
use super::season_37_2::entry;
use super::*;

fn scraps(c: &mut Ctx, me: Me) {
    for _ in 0..me.g() {
        // Reuse Jewelry Box's three independently represented Blood Gem variants.
        let data = c.g.rng.below(3) as i32 + 1;
        c.add_to_hand(
            me.side,
            Item::Spell {
                card: cid(BLOOD_GEM),
                data,
                mods: crate::state::SpellMods::NONE,
            },
        );
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        entry(
            135479,
            Script {
                activate: Some((0, TargetSpec::HandStatSpell, |c, me, hid| {
                    if let Some(h) = c
                        .player(me.side)
                        .and_then(|p| p.hand.iter_mut().find(|h| h.hid == hid))
                        && let Item::Spell { card, data, mods } = &mut h.item
                        && is_stat_tavern_spell(*card, *data)
                    {
                        mods.atk = mods.atk.saturating_add(3 * me.g());
                        mods.hp = mods.hp.saturating_add(3 * me.g());
                    }
                })),
                ..E
            },
        ),
        entry(136300, E), // Shared Game::spell_price and slot_price aura.
        entry(136270, E), // Shared all-zone bonus_of: 4/8 per actual discard.
        entry(
            135966,
            Script {
                battlecry: Some(|c, me, _| scraps(c, me)),
                deathrattle: Some(scraps),
                ..E
            },
        ),
        entry(
            135970,
            Script {
                listens: ev::SPELL_CAST,
                on_event: Some(|c, me, e| {
                    let Event::SpellCast {
                        side,
                        card,
                        target,
                        tavern: true,
                        data,
                        opt,
                        mods,
                    } = e
                    else {
                        return;
                    };
                    if *side != me.side
                        || !c.cast_on_friendly
                        || c.minion(me.eid).is_none_or(|m| m.counter != 0)
                    {
                        return;
                    }
                    // "it" is the original target, using its current left neighbor after resolution.
                    let Some((s, pos)) = c.locate(*target) else {
                        return;
                    };
                    if s != me.side || pos == 0 {
                        return;
                    }
                    let left = c.boards[s][pos - 1].eid;
                    let Some(spec) = effect_target_spec(*card) else {
                        return;
                    };
                    if !c.legal_targets(me.side, spec, 0).contains(&left) {
                        return;
                    }
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 1;
                    }
                    for _ in 0..me.g() {
                        c.cast_spell_with_mods(me.side, *card, *data, left, *opt, *mods);
                    }
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                ..E
            },
        ),
        entry(
            136274,
            Script {
                listens: ev::DISCARDED,
                on_event: Some(|c, me, e| {
                    if let Event::Discarded { side, item, .. } = e
                        && *side == me.side
                        && let Item::Minion(m) = item.as_ref()
                    {
                        let (a, h, kw) = (
                            m.atk.saturating_mul(me.g()),
                            m.max_hp.saturating_mul(me.g()),
                            m.kw.bonus(),
                        );
                        c.buff(me.eid, a, h);
                        c.give_kw(me.eid, kw);
                    }
                }),
                ..E
            },
        ),
        entry(
            136286,
            Script {
                flags: flag::TURN_USES,
                start_of_turn: Some(|c, me| {
                    if let Some(m) = c.minion_mut(me.eid) {
                        m.counter = 0;
                    }
                }),
                listens: ev::DISCARDED,
                on_event: Some(|c, me, e| {
                    let Event::Discarded { side, item, .. } = e else {
                        return;
                    };
                    if *side != me.side || c.minion(me.eid).is_none_or(|m| m.counter >= 3 * me.g())
                    {
                        return;
                    }
                    c.counter_perm(me.side, me.eid, 1);
                    let copy = match item.as_ref() {
                        Item::Minion(m) => Item::Minion(c.full_copy(m)),
                        spell => spell.clone(),
                    };
                    c.add_to_hand(me.side, copy);
                }),
                ..E
            },
        ),
    ]
}
