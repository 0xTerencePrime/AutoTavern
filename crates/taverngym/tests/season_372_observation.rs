//! Numeric public-state distinctions and the information boundary.
mod common;
use common::*;
use taverngym::obs::details::{NumericTable, observe};
use taverngym::state::{DeathrattleEffect, DeathrattleGrant, SpellMods, SpellRecord};

fn table<'a>(rows: &'a [NumericTable], name: &str) -> &'a NumericTable {
    rows.iter().find(|t| t.name == name).unwrap()
}
fn value(rows: &[NumericTable], name: &str, row: usize, column: &str) -> i64 {
    let t = table(rows, name);
    t.values[row * t.columns.len() + t.columns.iter().position(|c| *c == column).unwrap()]
}

#[test]
fn same_body_with_different_learned_spell_is_not_the_same_numeric_state() {
    let mut g = game(373601);
    set_board(&mut g, 0, &["BG33_890t"]);
    g.players[0].board[0].learned_spell = Some(SpellRecord {
        card: cid("BG28_814"),
        data: 0,
        mods: SpellMods { atk: 3, hp: 4 },
    });
    let a = observe(&g, 0);
    let dense = taverngym::obs::observe(&g, 0);
    g.players[0].board[0].learned_spell.as_mut().unwrap().card = cid("BG20_GEM");
    let z = observe(&g, 0);
    assert_eq!(
        dense.floats,
        taverngym::obs::observe(&g, 0).floats,
        "old summary alias"
    );
    assert_ne!(a, z);
    assert_eq!(
        value(&z, "nodes", 0, "learned_card"),
        cid("BG20_GEM").idx() as i64 + 1
    );
    assert_eq!(value(&z, "nodes", 0, "learned_attack"), 3);
    assert_eq!(value(&z, "nodes", 0, "learned_health"), 4);
}

#[test]
fn ordered_grants_are_untruncated_even_when_aggregate_stats_match() {
    let mut g = game(373602);
    set_board(&mut g, 0, &["BG23_353t"]);
    let m = &mut g.players[0].board[0];
    for i in 0..40 {
        m.attached.push(cid("BG28_814"));
        m.attachment_data.push(i);
        m.attachment_stats.push(Some((i, 40 - i)));
        m.deathrattle_grants.push(DeathrattleGrant {
            source: cid("BG28_814"),
            effect: DeathrattleEffect::CopyWithCounter {
                card: cid("BG36_202"),
                counter: i,
            },
            expires_on_turn: Some(9),
        });
    }
    let a = observe(&g, 0);
    assert_eq!(table(&a, "attachments").rows(), 40);
    assert_eq!(table(&a, "deathrattle_grants").rows(), 40);
    assert_eq!(value(&a, "deathrattle_grants", 39, "counter"), 39);
    let old_summary = taverngym::obs::observe(&g, 0).floats;
    g.players[0].board[0].attachment_stats.reverse();
    g.players[0].board[0].deathrattle_grants.reverse();
    assert_eq!(old_summary, taverngym::obs::observe(&g, 0).floats);
    assert_ne!(a, observe(&g, 0));
}

#[test]
fn growth_prices_and_known_empty_history_have_explicit_numeric_values() {
    use taverngym::history::{HistoryMode, PreviousWarband};
    let mut g = game(373603);
    g.players[0].shop.clear();
    let m = minion(&mut g, 0, "BG23_353t");
    let mut slot = taverngym::state::ShopSlot::new(m.eid, Item::Minion(m));
    slot.price = Some(7);
    slot.discount = 2;
    slot.frozen = true;
    g.players[0].shop.push(slot);
    g.players[0].stats.beast_atk = 19;
    g.players[0].stats.tavern_tier_hp[4] = 23;
    let a = observe(&g, 0);
    assert_eq!(value(&a, "statistics", 0, "beast_atk"), 19);
    assert_eq!(value(&a, "tavern_tiers", 4, "health"), 23);
    assert_eq!(value(&a, "roots", 0, "price"), 5);
    assert_eq!(value(&a, "shop_state", 0, "discount"), 2);
    assert_eq!(value(&a, "global", 0, "previous_warband_known"), 0);
    assert_eq!(value(&a, "global", 0, "last_combat_summons_known"), 0);
    g.previous_warbands[0] = Some(PreviousWarband {
        mode: HistoryMode::Solo,
        minions: vec![],
    });
    g.players[0].stats.last_combat_summons = Some(0);
    let z = observe(&g, 0);
    assert_eq!(table(&a, "previous_warband"), table(&z, "previous_warband"));
    assert_eq!(value(&z, "global", 0, "previous_warband_known"), 1);
    assert_eq!(value(&z, "global", 0, "last_combat_summons_known"), 1);
    assert_ne!(a, z);
}

#[test]
fn visible_capture_closure_is_iterative_and_independent_of_registry_ids() {
    let mut g = game(373604);
    set_board(&mut g, 0, &["BG23_353t"]);
    let mut body = minion(&mut g, 0, "BG19_010t");
    for _ in 0..160 {
        let id = g.capture_minion(body.clone());
        body.deathrattle_grants = vec![DeathrattleGrant {
            source: cid("BG28_814"),
            effect: DeathrattleEffect::SummonSnapshot {
                snapshot: id,
                copies: 2,
            },
            expires_on_turn: None,
        }];
    }
    g.players[0].board[0].deathrattle_grants = body.deathrattle_grants;
    let a = observe(&g, 0);
    assert_eq!(table(&a, "deathrattle_grants").rows(), 160);
    let hidden = minion(&mut g, 1, "BG36_202");
    g.capture_minion(hidden);
    assert_eq!(a, observe(&g, 0), "unreferenced captures are private");
    let shift = |m: &mut Minion| {
        for grant in &mut m.deathrattle_grants {
            if let DeathrattleEffect::SummonSnapshot { snapshot, .. } = &mut grant.effect {
                *snapshot += 100000;
            }
        }
    };
    let old = std::mem::take(&mut g.minion_snapshots);
    for (id, mut m) in old {
        shift(std::sync::Arc::make_mut(&mut m));
        g.minion_snapshots.insert(id + 100000, m);
    }
    shift(&mut g.players[0].board[0]);
    g.next_eid += 100000;
    assert_eq!(a, observe(&g, 0));
}

#[test]
fn hidden_answers_unseen_cards_and_power_memory_never_enter_numeric_tables() {
    let mut g = game(373605);
    set_board(&mut g, 0, &["BG23_353t"]);
    set_board(&mut g, 1, &["BG19_010t"]);
    let a = observe(&g, 0);
    g.players[0]
        .minion_guesses
        .push((db().find_dbf(136149).unwrap(), cid("BG19_010t"), 1));
    g.players[0].powers[0].memory.push(cid("BG19_010t"));
    g.players[0].powers[0].values.push(987654);
    set_board(&mut g, 1, &["BG36_202", "BG_TTN_401"]);
    give(&mut g, 1, "BG28_814");
    let secret = minion(&mut g, 1, "BG36_202");
    g.capture_minion(secret);
    assert_eq!(a, observe(&g, 0));
    // Deliberately scout the opponent: now those two bodies are visible.
    let seats = g.players.len();
    g.players[0].scouted.resize_with(seats, Default::default);
    g.players[0].scouted[1] = taverngym::state::Scouted {
        board: std::sync::Arc::new(g.players[1].board.clone()),
        turn: 1,
    };
    let visible = observe(&g, 0);
    assert_ne!(a, visible);
    let roots = table(&visible, "roots");
    assert_eq!(
        roots
            .values
            .chunks(roots.columns.len())
            .filter(|r| r[0] == 7)
            .count(),
        2
    );
}

#[test]
fn ordered_purchase_queue_and_hand_transform_survive_a_read_only_roundtrip() {
    use taverngym::state::{HandTransform, NextMinionBuyBuff, QueueMark};
    let mut g = game(373606);
    let hid = give(&mut g, 0, "BG28_814");
    g.players[0].hand[0].transform = Some(HandTransform::MinorTimewarpTwoCost);
    g.players[0].next_minion_buy = vec![
        NextMinionBuyBuff {
            atk: 20,
            hp: 20,
            multiplier: 1,
        },
        NextMinionBuyBuff {
            atk: 0,
            hp: 0,
            multiplier: 2,
        },
    ];
    let queued = g.alloc_eid();
    g.players[0].hand_queue.push(Item::Spell {
        card: cid("BG20_GEM"),
        data: 7,
        mods: SpellMods { atk: 5, hp: 6 },
    });
    g.players[0].hand_queue_marks.push(QueueMark {
        hid: queued,
        link: hid,
        held_gold: 19,
        transform: Some(HandTransform::MinorTimewarpTwoCost),
        ..Default::default()
    });
    let state = serde_json::to_value(&g).unwrap();
    let a = observe(&g, 0);
    assert_eq!(
        serde_json::to_value(&g).unwrap(),
        state,
        "observation must not mutate queue metadata"
    );
    let restored: Game = serde_json::from_value(state).unwrap();
    assert_eq!(a, observe(&restored, 0));
    assert_eq!(value(&a, "hand_state", 0, "transform"), 1);
    assert_eq!(value(&a, "hand_state", 1, "held_gold"), 19);
    let queued_node = value(&a, "hand_state", 1, "node") as usize - 1;
    assert_eq!(value(&a, "nodes", queued_node, "spell_data"), 7);
    assert_eq!(value(&a, "nodes", queued_node, "spell_attack"), 5);
    assert_eq!(value(&a, "nodes", queued_node, "spell_health"), 6);
    assert_eq!(
        value(&a, "hand_state", 1, "link_node"),
        value(&a, "hand_state", 0, "node")
    );
    g.players[0].next_minion_buy.reverse();
    assert_ne!(a, observe(&g, 0));
}

#[test]
fn stale_queue_metadata_is_observed_as_defaults_without_mutation() {
    use taverngym::state::QueueMark;
    let mut g = game(373607);
    g.players[0].hand_queue.push(Item::Spell {
        card: cid("BG20_GEM"),
        data: 7,
        mods: SpellMods { atk: 5, hp: 6 },
    });
    g.players[0].hand_queue_marks = vec![QueueMark::default(); 2];
    g.players[0].hand_queue_marks[0].held_gold = 999;
    let state = serde_json::to_value(&g).unwrap();
    let a = observe(&g, 0);
    assert_eq!(table(&a, "hand_state").rows(), 1);
    assert_eq!(value(&a, "hand_state", 0, "held_gold"), 0);
    assert_eq!(serde_json::to_value(&g).unwrap(), state);
    g.players[0].hand_queue_marks.clear();
    assert_eq!(a, observe(&g, 0));
}
