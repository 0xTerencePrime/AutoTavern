//! The Timewarped Tavern (34.2 system; official 34.2 notes and the Developer Insight of
//! 2025-12-01, forum topic 154893).
//!
//! A visit is a `Pending::Timewarp`: five cards bought with Chronum instead of Gold. It is
//! opened at the start of a turn, before the normal recruit phase: by the global system on
//! turns 6 (Minor) and 9 (Major) when `RulesConfig::timewarp_enabled`, and by Morchie
//! (turn 5, Minor) and Murozond (turn 8, Major) through their hero powers.
//!
//! Offer rules implemented: 3 minions + 2 non-minions; three cards costing 1 and two costing 2 or
//! more; the Minor Timewarp offers a second Hero Power while the player has only one; typed cards
//! (`CardDef::tw_types`) need their type in the lobby and the player "in" it (2 minions for Minor,
//! 3 for Major); two of the three minions are tied to the most common type of the warband and hand;
//! at most one card of each other type; the card conditions listed in the Developer Insight.
//! Unspent Chronum is lost; only Timewarped Investment (offered in the Minor Timewarp of the global
//! system) carries one Chronum over to the Major Timewarp.

use super::*;
use crate::cards::{CardDef, CardKind};
use crate::state::Pending;

/// Timewarped Investment ("gain 1 extra Chronum at your next Timewarp").
const INVESTMENT: &str = "BG34_Treasure_300";

/// Timewarp "Power of X" spells (a second Hero Power; Minor Timewarp only).
fn is_power(d: &CardDef) -> bool {
    d.grants_hero_power.is_some()
}

/// Card-specific offer conditions (Developer Insight).
pub(crate) fn card_ok(c: &Ctx, side: Side, d: &CardDef) -> bool {
    let Some(pl) = c.player_ref(side) else {
        return false;
    };
    let board = &c.boards[side];
    let hero = pl.hero.map(|h| db().get(h).id.as_str()).unwrap_or("");
    let has = |f: fn(&Minion) -> bool| board.iter().any(f);
    match d.id.as_str() {
        "BG34_PreMadeChamp_004" | "BG34_Giant_595" | "BG34_PreMadeChamp_056" => {
            pl.stats.last_combat_summons.is_some_and(|n| n > 0)
        }
        "BG34_Treasure_966" => c.owner[side]
            .and_then(|p| c.g.previous_warbands[p].as_ref())
            .is_some_and(|h| h.minions.len() >= 6),
        // The six-minion restriction is documented for Thief only. Master Thief
        // needs real input, but does not inherit an unproven size restriction.
        "BG34_Treasure_902" => c.owner[side]
            .and_then(|p| c.g.previous_warbands[p].as_ref())
            .is_some_and(|h| !h.minions.is_empty()),
        // Timewarped Skipper: not for heroes whose minions sell or cost differently.
        "BG34_Giant_072" => ![
            "TB_BaconShop_HERO_10",
            "TB_BaconShop_HERO_49",
            "TB_BaconShop_HERO_27",
            "TB_BaconShop_HERO_55",
            "BG26_HERO_101",
            "TB_BaconShop_HERO_60",
        ]
        .contains(&hero),
        // Timewarped Lei: the hero needs a Buddy.
        "BG34_Giant_602" => c.owner[side]
            .and_then(|p| super::buddies_c::power_buddy(c, p))
            .is_some(),
        // Timewarped Saurolisk: not for N'Zoth.
        "BG34_Giant_202" => hero != "TB_BaconShop_HERO_93",
        // Timewarped Whirl-O-Tron: needs a Deathrattle minion.
        "BG34_Giant_599" => has(|m| crate::script::minion_has(m, crate::script::Hook::Deathrattle)),
        // Timewarped Murk-Eye: needs a Battlecry minion.
        "BG34_Giant_318" => has(|m| crate::script::minion_has(m, crate::script::Hook::Battlecry)),
        // Cards about "a friendly minion of each type" / "minions of different types": the
        // player must be "in" menagerie, three minions of different types (Developer
        // Insight; the cards carry no tag for it, so they are listed here).
        "BG34_Giant_679" | "BG34_Giant_205" | "BG34_Giant_684" => {
            let races: Vec<Races> = board
                .iter()
                .map(|m| m.races)
                .chain(c.hand_minions(side).into_iter().map(|x| x.2))
                .collect();
            distinct_types_of(&races) >= 3
        }
        _ => true,
    }
}

/// The cards a visit could offer this player, and the player's most common minion type
/// (warband and hand; ties random; `Races::NONE` without typed minions).
fn eligible(c: &mut Ctx, side: Side, major: bool) -> (Vec<&'static CardDef>, Races) {
    let Some(p) = c.owner[side] else {
        return (vec![], Races::NONE);
    };
    let tier = if major { 5 } else { 3 };
    let need = c.g.cfg.timewarp_type_min[usize::from(major)];
    let lobby = c.g.lobby_races;
    let all = c.g.cfg.content == crate::config::ContentMode::AllVanilla;
    // Minions of each type on board and in hand (all-type minions count for every type).
    let races: Vec<Races> = c.boards[side]
        .iter()
        .map(|m| m.races)
        .chain(c.hand_minions(side).into_iter().map(|x| x.2))
        .collect();
    let counts: Vec<(Races, usize)> = Races::ALL
        .iter()
        .map(|t| (t, races.iter().filter(|r| r.intersects(t)).count()))
        .collect();
    let mut in_types = counts
        .iter()
        .filter(|x| x.1 >= need)
        .fold(Races::NONE, |a, x| a.union(x.0));
    // Heroes tied to a type can always be offered its cards.
    if let Some(h) = c.g.players[p].hero {
        in_types = in_types.union(db().get(h).assoc);
    }
    // The most common type in the warband and hand (ties random), whatever its count: two of the
    // three minions are tied to it.
    // (Only types of this lobby: an all-type minion counts for every type.)
    let in_lobby = |x: &&(Races, usize)| x.0.intersects(lobby);
    let top = counts
        .iter()
        .filter(in_lobby)
        .map(|x| x.1)
        .filter(|n| *n > 0)
        .max();
    let tied: Vec<Races> = counts
        .iter()
        .filter(in_lobby)
        .filter(|x| Some(x.1) == top)
        .map(|x| x.0)
        .collect();
    let most = c.g.rng.pick(&tied).copied().unwrap_or(Races::NONE);
    // Being the most common type changes offer preference, not the published
    // 2/3-minion eligibility threshold. Hero-associated types are the explicit exception.
    let warband = c.boards[side].len();
    let powers = c.g.players[p].powers.len();
    let owned: Vec<CardId> = c.g.players[p].power_cards().collect();

    let cands: Vec<&CardDef> = db()
        .iter()
        .filter(|d| c.g.cfg.pools(d).timewarp && d.normal.is_none() && d.tier == tier)
        .filter(|d| !c.g.cfg.excluded_cards.contains(&d.id))
        .filter(|d| all || script(d.cid).is_some())
        .filter(|d| {
            // One and the same type must be in the lobby and one the player is in.
            d.tw_types.is_none() || d.tw_types.intersects(Races(lobby.0 & in_types.0))
        })
        .filter(|d| warband >= d.tw_min_minions as usize)
        .filter(|d| {
            if !is_power(d) {
                return true;
            }
            // A second Hero Power: only while the player has one, and not their own.
            let in_lobby = hero_power_pool(c.g);
            powers < 2
                && d.grants_hero_power
                    .is_some_and(|hp| !owned.contains(&hp) && in_lobby.contains(&hp))
        })
        // Timewarped Investment saves a Chronum for the Major Timewarp: only with the global
        // system, in the Minor one.
        .filter(|d| d.id != INVESTMENT || (c.g.cfg.timewarp_enabled && !major))
        .filter(|d| card_ok(c, side, d))
        .collect();
    (cands, most)
}

/// Minions for a Discover from the Timewarp ("Discover a 2-Cost minion from the Minor Timewarp",
/// Timeworn Candelabra): `n` different minions costing `cost` Chronum, chosen by the visit's own
/// rules -- only cards this player could be offered there, two of them tied to the most common type
/// when there are such cards, at most one of each other type. No source describes this Discover
/// itself; the simulator follows the visit's rules.
pub fn discover_minions(c: &mut Ctx, side: Side, major: bool, cost: i32, n: usize) -> Vec<CardId> {
    discover_cards(c, side, major, cost, n, true)
}

/// As `discover_minions`, for "Discover a 1-Cost card from the Major Timewarp" (Timewarped
/// Beanstalk): spells too unless `minions_only`. Second Hero Powers are never Discovered.
pub fn discover_cards(
    c: &mut Ctx,
    side: Side,
    major: bool,
    cost: i32,
    n: usize,
    minions_only: bool,
) -> Vec<CardId> {
    let (cands, most) = eligible(c, side, major);
    let cands: Vec<&CardDef> = cands
        .into_iter()
        .filter(|d| d.cost == cost && !is_power(d))
        .filter(|d| d.kind == CardKind::Minion || !minions_only)
        .collect();
    let mut picked: Vec<&CardDef> = vec![];
    let mut used = Races::NONE;
    while picked.len() < n {
        let lead = picked.len() < 2 && !most.is_none();
        let pool = |strict: bool| -> Vec<(CardId, u64)> {
            cands
                .iter()
                .filter(|d| !picked.iter().any(|x| x.cid == d.cid))
                .filter(|d| {
                    if strict {
                        d.tw_types.intersects(most)
                    } else {
                        d.tw_types.intersects(most) || !d.tw_types.intersects(used)
                    }
                })
                .map(|d| (d.cid, d.tw_weight as u64))
                .collect()
        };
        let mut ws = if lead { pool(true) } else { vec![] };
        if ws.is_empty() {
            ws = pool(false);
        }
        let Some(&cid) = c.weighted_distinct(ws, 1).first() else {
            break;
        };
        let d = db().get(cid);
        if !d.tw_types.intersects(most) {
            used = used.union(d.tw_types);
        }
        picked.push(d);
    }
    picked.into_iter().map(|d| d.cid).collect()
}

/// A single random card uses visit eligibility and intrinsic weights, without
/// imposing the full shop's most-common-type quota on a one-card transformation.
/// Generation eligibility is a preview convention, not client-verified (E35).
pub(crate) fn random_minor_two_cost(c: &mut Ctx, side: Side) -> Option<CardId> {
    let (cards, _) = eligible(c, side, false);
    let weights = cards
        .into_iter()
        .filter(|d| d.cost == 2 && !is_power(d))
        .map(|d| (d.cid, u64::from(d.tw_weight)))
        .collect();
    c.weighted_distinct(weights, 1).first().copied()
}

/// Build the offer: (card, Chronum cost), arranged by cost.
pub fn offer(c: &mut Ctx, side: Side, major: bool) -> Vec<(Item, i32)> {
    if c.owner[side].is_none() {
        return vec![];
    }
    let (cands, most) = eligible(c, side, major);
    let needs_power = !major && cands.iter().any(|d| is_power(d));
    let reserve_dear =
        usize::from(needs_power && !cands.iter().any(|d| is_power(d) && d.cost <= 1));

    // Buckets: (minion?, costs 1?).
    let bucket = |d: &CardDef| (d.kind == CardKind::Minion, d.cost <= 1);
    let weight = |d: &CardDef| -> u64 { d.tw_weight as u64 };
    let draw = |c: &mut Ctx, pool: Vec<&'static CardDef>| -> Option<&'static CardDef> {
        let ws: Vec<(CardId, u64)> = pool.iter().map(|d| (d.cid, weight(d))).collect();
        c.weighted_distinct(ws, 1).first().map(|x| db().get(*x))
    };
    // Two minions of the most common type come first (as many as there are): the shape of
    // the offer is then chosen around their costs.
    let mut lead: Vec<&'static CardDef> = vec![];
    for _ in 0..2 {
        if most.is_none() {
            break;
        }
        let pool: Vec<&CardDef> = cands
            .iter()
            .copied()
            .filter(|d| d.kind == CardKind::Minion && d.tw_types.intersects(most))
            .filter(|d| !lead.iter().any(|x| x.cid == d.cid))
            .filter(|d| !is_starcraft(d) || !lead.iter().any(|x| is_starcraft(x)))
            // If only expensive powers remain, don't consume both expensive
            // slots with preferred minions before reserving the guaranteed power.
            .filter(|d| {
                bucket(d).1 || lead.iter().filter(|x| !bucket(x).1).count() < 2 - reserve_dear
            })
            .collect();
        let Some(d) = draw(c, pool) else { break };
        lead.push(d);
    }
    let cheap_lead = lead.iter().filter(|d| bucket(d).1).count();
    // (cheap minions, cheap non-minions): 3 minions + 2 non-minions, 3 cheap + 2 dear.
    let mut shapes = [(3usize, 0usize), (2, 1), (1, 2)];
    c.g.rng.shuffle(&mut shapes);
    let mut best: Vec<&CardDef> = vec![];
    for (m1, s1) in shapes {
        if cheap_lead > m1 || lead.len() - cheap_lead > 3 - m1 {
            continue; // the leading minions don't fit this shape
        }
        let mut room = [[2 - s1, s1], [3 - m1, m1]]; // [minion?][cheap?]
        let mut picked: Vec<&CardDef> = vec![];
        let mut used = Races::NONE;
        let take = |d: &'static CardDef,
                    room: &mut [[usize; 2]; 2],
                    picked: &mut Vec<&CardDef>,
                    used: &mut Races| {
            let (m, cheap) = bucket(d);
            room[usize::from(m)][usize::from(cheap)] -= 1;
            if !d.tw_types.intersects(most) {
                *used = used.union(d.tw_types);
            }
            picked.push(d);
        };
        let fits = |d: &CardDef, room: &[[usize; 2]; 2], picked: &[&CardDef], used: Races| {
            let (m, cheap) = bucket(d);
            room[usize::from(m)][usize::from(cheap)] > 0
                && !picked.iter().any(|x| x.cid == d.cid)
                && (!is_starcraft(d) || !picked.iter().any(|x| is_starcraft(x)))
                // At most one card of a type that isn't the most common one.
                && (d.tw_types.intersects(most) || !d.tw_types.intersects(used))
        };
        // 1. The two minions of the most common type.
        for d in lead.iter().copied() {
            take(d, &mut room, &mut picked, &mut used);
        }
        // 2. The second Hero Power of the Minor Timewarp.
        if !major {
            let pool: Vec<&CardDef> = cands
                .iter()
                .copied()
                .filter(|d| is_power(d) && fits(d, &room, &picked, used))
                .collect();
            let power = draw(c, pool);
            if needs_power && power.is_none() {
                continue; // this shape cannot hold any of the actual eligible power costs
            }
            if let Some(d) = power {
                take(d, &mut room, &mut picked, &mut used);
            }
        }
        // 3. The rest (no further Hero Power).
        loop {
            let pool: Vec<&CardDef> = cands
                .iter()
                .copied()
                .filter(|d| !is_power(d) && fits(d, &room, &picked, used))
                .collect();
            let Some(d) = draw(c, pool) else { break };
            take(d, &mut room, &mut picked, &mut used);
        }
        if picked.len() > best.len() {
            best = picked;
        }
        if best.len() == 5 {
            break;
        }
    }
    // (When no shape can be filled completely, the fullest one is offered.)
    best.sort_by_key(|d| (d.cost, d.cid));
    best.into_iter()
        .map(|d| {
            let item = if d.kind == CardKind::Minion {
                Item::Minion(c.new_minion(side, d.cid))
            } else {
                Item::spell(d.cid)
            };
            (item, d.cost)
        })
        .collect()
}

/// Visit the Timewarped Tavern: the choice opens on top of the player's pending stack.
pub fn open(c: &mut Ctx, side: Side, major: bool) {
    let Some(p) = c.owner[side] else { return };
    let options = offer(c, side, major);
    if options.is_empty() {
        return;
    }
    let saved = std::mem::take(&mut c.g.players[p].chronum_saved);
    let chronum = if c.g.cfg.experimental_mode {
        let pl = &mut c.g.players[p];
        if pl.chronum_granted_turn != c.g.turn {
            pl.chronum_balance += c.g.cfg.timewarp_chronum;
            pl.chronum_granted_turn = c.g.turn;
        }
        pl.chronum_balance += saved;
        pl.chronum_balance
    } else {
        c.g.cfg.timewarp_chronum + saved
    };
    let kind = if major { "Major" } else { "Minor" };
    c.g.log(|| format!("p{p} visits the {kind} Timewarp with {chronum} Chronum"));
    c.g.players[p].pending.push(Pending::Timewarp {
        options,
        chronum,
        major,
    });
}

/// A card bought in the Timewarped Tavern. "Casts When Bought" spells are cast; anything
/// else goes to the hand, waiting for space if it is full (the real hand limit grows
/// temporarily). The hand, board and Hero Power "do not function" there: no buy triggers.
pub fn bought(c: &mut Ctx, side: Side, item: Item) {
    // The purchase itself stays inside the visit even if the final choice popped its menu.
    let old = std::mem::replace(&mut c.timewarp_purchase[side], true);
    bought_inner(c, side, item);
    // Also consume direct stat writes before the final purchase resumes reactions.
    c.mishmash_sync(side);
    c.timewarp_purchase[side] = old;
}

fn bought_inner(c: &mut Ctx, side: Side, item: Item) {
    let Some(p) = c.owner[side] else { return };
    let card = item.card();
    let name = &db().get(card).name;
    c.g.log(|| format!("p{p} takes {name} from the Timewarp"));
    if c.g.turn == 1
        && c.g.players[p]
            .power_cards()
            .any(|h| db().get(h).dbf == 136237)
    {
        let left = (45 - c.g.players[p].stats.gold_spent_total).max(0);
        if left > 0 {
            c.add_held_timewarp_purchase(side, item, left);
            return;
        }
    }
    if !matches!(item, Item::Minion(_))
        && script(card).is_some_and(|s| s.has_flag(flag::CAST_ON_BUY))
    {
        c.cast_spell(side, card, 0, 0, 0);
        return;
    }
    if c.g.cfg.experimental_mode {
        c.add_timewarp_purchase(side, item);
    } else if c.g.players[p].hand.len() >= c.g.cfg.hand_size {
        c.g.players[p].hand_queue.push(item);
    } else {
        c.add_to_hand(side, item);
    }
}

/// The StarCraft-themed assets; Ultralisk is currently outside the enabled offer pool.
fn is_starcraft(d: &CardDef) -> bool {
    matches!(
        d.id.as_str(),
        "BG34_Giant_597" | "BG34_Giant_598" | "BG34_Treasure_994"
    )
}

#[cfg(test)]
mod prior_game_tests {
    use super::*;
    use crate::history::{HistoryMode, PreviousMinion, PreviousWarband};

    fn offer_rule_fixture(profile: crate::config::PoolProfile) -> Game {
        let mut g = Game::new(
            373708,
            crate::RulesConfig {
                pool_profile: profile,
                lobby_types: ["MECHANICAL", "BEAST", "DEMON", "DRAGON", "MURLOC"]
                    .map(String::from)
                    .into(),
                ..crate::RulesConfig::default()
            },
        );
        g.players[0].set_hero_power(0, cid("TB_BaconShop_HP_035"));
        g.players[0].board = g.with_recruit(0, |c| {
            ["BG26_146", "BG26_146", "BG26_146", "BG_CFM_315"]
                .map(|id| c.new_minion(0, cid(id)))
                .into()
        });
        g
    }

    #[test]
    fn every_minor_offer_reserves_an_eligible_second_power_in_both_profiles() {
        for profile in [
            crate::config::PoolProfile::Baseline,
            crate::config::PoolProfile::Season372Preview,
        ] {
            let mut g = offer_rule_fixture(profile);
            g.with_recruit(0, |c| {
                assert!(eligible(c, 0, false).0.iter().any(|d| is_power(d)));
                for i in 0..80 {
                    let cards = offer(c, 0, false);
                    assert_eq!(cards.len(), 5);
                    assert_eq!(
                        cards
                            .iter()
                            .filter(|(item, _)| is_power(db().get(item.card())))
                            .count(),
                        1,
                        "{profile:?} draw {i}"
                    );
                }
            });
        }
    }

    #[test]
    fn ordinary_offers_obey_starcraft_limit_with_current_assets() {
        for profile in [
            crate::config::PoolProfile::Baseline,
            crate::config::PoolProfile::Season372Preview,
        ] {
            let mut g = offer_rule_fixture(profile);
            g.with_recruit(0, |c| {
                let mut seen = false;
                // Each current visit pool has only one eligible StarCraft root;
                // this checks real offers, not a reproduced multi-root collision.
                for i in 0..160 {
                    let major = i % 2 == 0;
                    assert!(eligible(c, 0, major).0.iter().any(|d| is_starcraft(d)));
                    let cards = offer(c, 0, major);
                    assert_eq!(cards.len(), 5);
                    let n = cards
                        .iter()
                        .filter(|(item, _)| is_starcraft(db().get(item.card())))
                        .count();
                    seen |= n == 1;
                    assert!(n <= 1, "{profile:?} draw {i}: {n} StarCraft cards");
                }
                assert!(seen, "not an empty eligibility test");
            });
        }
    }

    #[test]
    fn new_second_power_spells_are_classified_independently_of_card_id_prefix() {
        for dbf in [136057, 136058, 136060, 136061, 136062] {
            let d = db().get(db().find_dbf(dbf).unwrap());
            assert!(is_power(d), "new second-power spell {}", d.id);
        }
    }

    #[test]
    fn most_common_type_does_not_bypass_the_two_or_three_minion_gate() {
        for profile in [
            crate::config::PoolProfile::Baseline,
            crate::config::PoolProfile::Season372Preview,
        ] {
            for n in 0..=3 {
                let mut g = offer_rule_fixture(profile);
                g.players[0].board = g.with_recruit(0, |c| {
                    (0..4)
                        .map(|i| c.new_minion(0, cid(if i < n { "BG26_146" } else { "BG36_345" })))
                        .collect()
                });
                for major in [false, true] {
                    g.with_recruit(0, |c| {
                        let candidates = eligible(c, 0, major).0;
                        assert!(!candidates.is_empty());
                        let has_mech_offer = candidates
                            .iter()
                            .any(|d| d.tw_types.intersects(Races::MECH));
                        assert_eq!(
                            has_mech_offer,
                            n >= if major { 3 } else { 2 },
                            "{profile:?} n={n} major={major}"
                        );
                    });
                }
            }
        }
    }

    #[test]
    fn a_two_cost_second_power_also_has_a_reserved_offer_slot() {
        for with_preferred_minions in [false, true] {
            let mut g = offer_rule_fixture(crate::config::PoolProfile::Season372Preview);
            if !with_preferred_minions {
                g.players[0].board.clear();
            }
            let buttons = db().find_dbf(136060).unwrap();
            assert_eq!(db().get(buttons).cost, 2);
            g.cfg.excluded_cards = db()
                .iter()
                .filter(|d| is_power(d) && d.cid != buttons)
                .map(|d| d.id.clone())
                .collect();
            g.with_recruit(0, |c| {
                let powers: Vec<_> = eligible(c, 0, false)
                    .0
                    .into_iter()
                    .filter(|d| is_power(d))
                    .map(|d| d.cid)
                    .collect();
                assert_eq!(powers, vec![buttons]);
                for i in 0..80 {
                    let cards = offer(c, 0, false);
                    assert_eq!(cards.len(), 5, "draw {i}");
                    assert_eq!(
                        cards
                            .iter()
                            .filter(|(item, _)| item.card() == buttons)
                            .count(),
                        1,
                        "draw {i}"
                    );
                    assert_eq!(cards.iter().filter(|(_, cost)| *cost == 1).count(), 3);
                    assert_eq!(
                        cards
                            .iter()
                            .filter(|(item, _)| item.as_minion().is_some())
                            .count(),
                        3
                    );
                }
            });
        }
    }

    #[test]
    fn associated_hero_keeps_its_explicit_type_exception() {
        let mut g = offer_rule_fixture(crate::config::PoolProfile::Season372Preview);
        g.players[0].hero = Some(cid("TB_BaconShop_HERO_17"));
        assert_eq!(db().get(g.players[0].hero.unwrap()).assoc, Races::MECH);
        g.players[0].board = g.with_recruit(0, |c| {
            (0..4).map(|_| c.new_minion(0, cid("BG36_345"))).collect()
        });
        for major in [false, true] {
            g.with_recruit(0, |c| {
                assert!(
                    eligible(c, 0, major)
                        .0
                        .iter()
                        .any(|d| d.tw_types.intersects(Races::MECH))
                )
            });
        }
    }

    #[test]
    fn new_power_offers_exclude_owned_powers_and_all_powers_after_a_second_slot() {
        let mut g = Game::new(373705, crate::RulesConfig::season_372_preview());
        g.players[0].set_hero_power(0, cid("TB_BaconShop_HP_035"));
        let wanted: Vec<_> = [136057, 136058, 136060, 136061, 136062]
            .map(|id| db().find_dbf(id).unwrap())
            .into();
        g.with_recruit(0, |c| {
            let eligible = eligible(c, 0, false).0;
            for id in &wanted {
                assert!(eligible.iter().any(|d| d.cid == *id), "{:?}", id);
            }
            assert!(
                discover_cards(c, 0, false, 2, 200, false)
                    .iter()
                    .all(|id| !is_power(db().get(*id)))
            );
        });
        g.players[0].set_hero_power(0, cid("BG32_HERO_002p"));
        g.with_recruit(0, |c| {
            let cards = eligible(c, 0, false).0;
            assert!(
                !cards.iter().any(|d| d.dbf == 136060),
                "cannot offer your own Buttons power"
            );
            assert!(cards.iter().any(|d| d.dbf == 136062), "Zerek still allowed");
        });
        g.players[0].set_hero_power(1, cid("BG31_HERO_005p"));
        g.with_recruit(0, |c| {
            assert!(!eligible(c, 0, false).0.iter().any(|d| is_power(d)));
            for _ in 0..30 {
                assert!(
                    offer(c, 0, false)
                        .iter()
                        .all(|(item, _)| !is_power(db().get(item.card())))
                );
            }
        });
    }
    #[test]
    fn summon_gated_offers_use_actual_previous_combat_not_recruit_summons_or_deaths() {
        let mut g = Game::new(373305, crate::RulesConfig::default());
        let allowed = |g: &mut Game, yes| {
            g.with_recruit(0, |c| {
                for id in [
                    "BG34_PreMadeChamp_004",
                    "BG34_Giant_595",
                    "BG34_PreMadeChamp_056",
                ] {
                    assert_eq!(card_ok(c, 0, db().get(cid(id))), yes);
                }
            })
        };
        allowed(&mut g, false);
        // Recruiting a minion does not count as summoning during the last combat.
        g.with_recruit(0, |c| {
            c.summon_card(0, 0, cid("BGS_004"), 1);
        });
        allowed(&mut g, false);
        let out = g.simulate_combat(0, Some(1), None);
        g.apply_combat_result(0, Some(1), out);
        assert_eq!(g.players[0].stats.last_combat_summons, Some(0));
        allowed(&mut g, false);
        g.players[0].board = vec![Minion::new(g.alloc_eid(), cid("BG19_010"))];
        let mut foe = Minion::new(g.alloc_eid(), cid("BGS_004"));
        foe.set_stats(99, 999);
        g.players[1].board = vec![foe];
        let out = g.simulate_combat(0, Some(1), None);
        assert_eq!(out.stats[0].summons, 1);
        g.apply_combat_result(0, Some(1), out);
        allowed(&mut g, true);
        let mut restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        allowed(&mut restored, true);
        g.cfg.max_combat_attacks = 1;
        for p in 0..2 {
            g.players[p].board[0].set_stats(1, 9999);
        }
        let out = g.simulate_combat(0, Some(1), None);
        assert!(out.truncated);
        g.apply_combat_result(0, Some(1), out);
        assert_eq!(g.players[0].stats.last_combat_summons, None);
        allowed(&mut g, false);
    }
    #[test]
    fn thief_offer_uses_previous_game_size_and_master_does_not_inherit_unproven_gate() {
        let mut g = Game::new(373210, crate::RulesConfig::default());
        for n in 0..=7 {
            g.previous_warbands[0] = Some(PreviousWarband {
                mode: HistoryMode::Solo,
                minions: vec![
                    PreviousMinion {
                        dbf: db().get(cid("BG_CFM_315")).dbf,
                        attack: 1,
                        health: 1,
                        bonus_keywords: Kw::NONE
                    };
                    n
                ],
            });
            g.with_recruit(0, |c| {
                assert_eq!(card_ok(c, 0, db().get(cid("BG34_Treasure_966"))), n >= 6);
                assert_eq!(card_ok(c, 0, db().get(cid("BG34_Treasure_902"))), n > 0);
            });
        }
        g.previous_warbands[0] = None;
        g.with_recruit(0, |c| {
            assert!(!card_ok(c, 0, db().get(cid("BG34_Treasure_966"))))
        });
    }
}
