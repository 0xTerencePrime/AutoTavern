//! 37.2 choices reuse the standard Discover and targeting continuations.
use super::season_37_2::entry;
use super::*;

fn vanessa_tier(c: &Ctx, side: Side) -> u8 {
    let bought = c.player_stats(side).map_or(0, |p| p.minions_bought_turn);
    (1_i32.saturating_add(bought)).clamp(1, c.g.cfg.max_regular_tier as i32) as u8
}

pub(super) fn after_discover(c: &mut Ctx, side: Side, source: CardId, spell: CardId) {
    if db().get(db().normal_of(source)).dbf == 136342 {
        // The picked spell has entered the hand already. Reuse the existing
        // Magicfin Apprentice's targeted Battlecry and stored learned-spell ID.
        let mut apprentice = c.new_minion(side, crate::cardid!("BG33_890t"));
        apprentice.counter = spell.idx() as i32 + 1;
        apprentice.learned_spell = Some(crate::state::SpellRecord {
            card: spell,
            data: 0,
            mods: crate::state::SpellMods::NONE,
        });
        c.add_to_hand(side, Item::Minion(apprentice));
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        entry(
            136237,
            Script {
                flags: flag::PASSIVE,
                hero_power_uses: 0,
                start_of_turn: Some(|c, me| {
                    if c.g.turn != 1 {
                        return;
                    }
                    let Some(h) = c.power_mut(me.side, me.card) else {
                        return;
                    };
                    if h.uses_game != 0 {
                        return;
                    }
                    h.uses_game = 1;
                    if let Some(p) = c.player(me.side) {
                        p.gold = 0;
                        p.skipping = true;
                    }
                    super::timewarp::open(c, me.side, true);
                }),
                shown: Some(|c, sh| {
                    vec![
                        45,
                        c.player_ref(sh.side)
                            .map_or(45, |p| (45 - p.stats.gold_spent_total).max(0)),
                    ]
                }),
                ..E
            },
        ),
        entry(
            136100,
            Script {
                hero_power: Some(|c, me, _| {
                    let tier = vanessa_tier(c, me.side);
                    c.discover_minion(me.side, me.card, 3, |d| d.tier == tier);
                }),
                shown: Some(|c, sh| vec![vanessa_tier(c, sh.side) as i32]),
                ..E
            },
        ),
        entry(
            136342,
            Script {
                activate: Some((1, TargetSpec::None, |c, me, _| {
                    let tier = c.tier(me.side);
                    for _ in 0..me.g() {
                        c.discover_spell(me.side, me.card, 3, |d| d.tier <= tier);
                    }
                })),
                ..E
            },
        ),
        entry(
            136443,
            Script {
                // Normal announcement and official golden card image both show
                // cost 0; the API text omitted this parameter (E19).
                activate: Some((0, TargetSpec::Tavern, |c, me, target| {
                    if let Some(kw) = c.consume(me.side, me.eid, target, me.g()) {
                        c.give_kw(me.eid, bonus_keywords(kw));
                    }
                })),
                ..E
            },
        ),
        entry(
            136149,
            Script {
                activate: Some((0, TargetSpec::None, |c, me, _| {
                    let Some((answer, options)) = super::heroes_gen::warband_guess_with_empty(
                        c,
                        me.side,
                        cid("BG37_Giant_910t"),
                    ) else {
                        return;
                    };
                    if let Some(p) = c.player(me.side) {
                        p.minion_guesses.push((me.card, answer, me.g() as u8));
                    }
                    c.offer_discover(me.side, me.card, options);
                })),
                discover_pick: Some(|c, side, source, _bound, item| {
                    let answer = c.player(side).and_then(|p| {
                        let i = p.minion_guesses.iter().rposition(|x| x.0 == source)?;
                        Some(p.minion_guesses.remove(i))
                    });
                    if let Some((_, right, copies)) = answer
                        && item.card() == right
                    {
                        let reward = if right == cid("BG37_Giant_910t") {
                            cid("BG37_Giant_910t2")
                        } else {
                            right
                        };
                        for _ in 0..copies {
                            c.give_card(side, reward);
                        }
                    }
                    // This is a guess, never a discovered item. Wrong answers and
                    // full hands cannot leak the chosen descriptor into the hand.
                    None
                }),
                ..E
            },
        ),
        (
            "BG37_Giant_910t2",
            Script {
                spell: Some(|c, me, _| c.gain_gold(me.side, 3)),
                ..E
            },
        ),
    ]
}
