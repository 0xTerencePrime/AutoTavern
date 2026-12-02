//! Returning Timewarp cards whose state outlives a combat or card identity (E35).
use super::*;
use crate::state::ShopSlot;

fn thief(c: &mut Ctx, me: Me, keep: bool) {
    let Some(p) = c.owner[me.side] else { return };
    let Some(history) = &c.g.previous_warbands[p] else {
        return;
    };
    let mut entries = history.minions.clone();
    // Choose physical prior-warband entries, retaining distinct copies' stats.
    c.g.rng.shuffle(&mut entries);
    entries.truncate(3);
    let options = entries
        .into_iter()
        .map(|old| {
            let card = db().find_dbf(old.dbf).expect("validated prior-game DBF");
            let mut m = c.new_minion(me.side, card);
            if keep {
                m.set_base_stats(old.attack, old.health);
                m.give(old.bonus_keywords);
            } else {
                m.set_base_stats(20, 20);
            }
            // Options do not reserve pool copies; the chosen item uses normal Discover.
            Item::Minion(m)
        })
        .collect();
    c.offer_discover(me.side, me.card, options);
}

fn summoning(c: &mut Ctx, me: Me, target: EntityId) {
    let Some(races) = c.find_any(target).map(|m| m.races) else {
        return;
    };
    if races.is_none() {
        return;
    }
    let Some(p) = c.owner[me.side] else { return };
    // Capture types and Tiers before changing a target that itself is in the Tavern.
    let slots: Vec<_> = c.g.players[p]
        .shop
        .iter()
        .filter_map(|s| s.item.as_minion().map(|m| (s.sid, m.tier)))
        .collect();
    for (sid, tier) in slots {
        let Some(card) = c.random_minion(|d| d.tier == tier && d.races.intersects(races)) else {
            continue;
        };
        let Some(pos) = c.g.players[p].shop.iter().position(|s| s.sid == sid) else {
            continue;
        };
        let old = c.g.players[p].shop.remove(pos);
        if let Item::Minion(m) = old.item {
            c.g.pool.return_minion(&m);
        }
        let mut m = c.new_minion(me.side, card);
        c.take_pool_copy(&mut m);
        c.apply_tavern_buffs(me.side, &mut m);
        // A fresh offer has a fresh identity, price and freeze state. All new-offer
        // replacement hooks run through the shared path, including Corrupted Herald.
        c.insert_shop_offer(me.side, pos, ShopSlot::new(m.eid, Item::Minion(m)));
    }
}

pub(super) fn transform_hand(c: &mut Ctx, side: Side, hid: EntityId) {
    if c.timewarp_suspended(side) {
        return;
    }
    let Some(p) = c.owner[side] else { return };
    let Some(i) = c.g.players[p]
        .hand
        .iter()
        .position(|h| h.hid == hid && h.transform.is_some())
    else {
        return;
    };
    let Some(card) = super::timewarp::random_minor_two_cost(c, side) else {
        return;
    };
    let item = if db().get(card).is_minion() {
        let mut m = c.new_minion(side, card);
        m.eid = hid; // hand links name the physical card, not its changing definition
        c.take_pool_copy(&mut m);
        Item::Minion(m)
    } else {
        Item::spell(card)
    };
    let old = std::mem::replace(&mut c.g.players[p].hand[i].item, item);
    if let Item::Minion(m) = old {
        c.g.pool.return_minion(&m);
    }
}

pub fn scripts() -> Vec<(&'static str, Script)> {
    let sc = Script {
        spell: Some(summoning),
        spell_target: TargetSpec::FriendlyOrTavern,
        ..E
    };
    vec![
        (
            "BG34_Treasure_902",
            Script {
                spell: Some(|c, me, _| thief(c, me, true)),
                ..E
            },
        ),
        (
            "BG34_Treasure_966",
            Script {
                spell: Some(|c, me, _| thief(c, me, false)),
                ..E
            },
        ),
        ("BG34_Giant_324", E),
        ("BG34_Giant_324t", sc),
        ("BG34_Giant_324_Gt", sc),
        // The recurring attachment is on HandCard; it survives changing this identity.
        ("BG34_Treasure_610", E),
    ]
}
