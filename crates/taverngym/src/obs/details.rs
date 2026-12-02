//! Untruncated numeric public-mechanism state, alongside the compact observation.
//! References are local node numbers, never global capture-registry identifiers.
use std::collections::{HashMap, VecDeque};

use crate::cards::{CardId, db};
use crate::engine::Game;
use crate::state::{DeathrattleEffect, HandTransform, Item, Minion, Pending, PlayerStats};
use crate::types::{EntityId, Kw, PlayerId, Races};

pub const SCHEMA_VERSION: u32 = 2;

macro_rules! stat_columns {
    ($($field:ident),* $(,)?) => {
        const STAT_COLUMNS: &[&str] = &[$(stringify!($field)),*];
        fn stat_values(st: &PlayerStats) -> Vec<i64> { vec![$(st.$field as i64),*] }
    };
}
stat_columns!(
    tavern_buffed,
    ballers_sold,
    spells_cast,
    tavern_spells_cast,
    battlecries_triggered,
    deathrattles_triggered,
    elementals_played,
    cards_played,
    cards_discarded,
    golden_played,
    minions_bought,
    minions_bought_turn,
    cards_bought,
    minions_sold,
    gold_spent_total,
    gold_spent_turn,
    refreshes,
    undead_atk,
    undead_hp,
    beast_atk,
    beast_hp,
    automatons_summoned,
    beetle_atk,
    beetle_hp,
    eternal_knight_deaths,
    knight_bonus,
    gem_atk,
    gem_hp,
    elementals_played_turn,
    battlecries_turn,
    spellcraft_cast_turn,
    spellcraft_cast,
    volumizer_atk,
    volumizer_hp,
    magnetized,
    elem_give_atk,
    elem_give_hp,
    spell_atk,
    spell_hp,
    tavern_atk,
    tavern_trinket_bonus,
    tavern_hp,
    tavern_elemental_atk,
    tavern_elemental_hp,
    baller_bonus,
    lobster_bonus,
    combats_won,
    combats_lost,
    won_last,
    lost_last,
    tied_last,
    last_damage,
    streak,
    last_deity,
    last_returned_max,
    damage_taken_outside_combat,
    damage_taken_total,
    spell_discount_next,
    spells_cast_turn,
    tavern_spells_cast_turn,
    cards_played_turn,
    minions_played_turn,
);

const NODE_COLUMNS: &[&str] = &[
    "kind",
    "card",
    "instance_flags",
    "attack",
    "health",
    "max_health",
    "tier",
    "golden",
    "keywords",
    "bonus_keywords",
    "temporary_keywords",
    "shield_hits",
    "shield_max",
    "counter",
    "mission_present",
    "mission_progress",
    "mission_goal",
    "mission_completed",
    "gift_data",
    "first_play_reward_used",
    "player_bonus_attack",
    "player_bonus_health",
    "temporary_attack",
    "temporary_health",
    "tavern_temporary_attack",
    "tavern_temporary_health",
    "tavern_held_attack",
    "tavern_held_health",
    "activations",
    "triple_reward",
    "gems",
    "gem_attack",
    "gem_health",
    "doomed_turn",
    "cycle",
    "cycle_turn",
    "automaton_entered",
    "learned_card",
    "learned_instance_flags",
    "learned_data",
    "learned_attack",
    "learned_health",
    "spell_data",
    "spell_attack",
    "spell_health",
    "peak_attack",
    "peak_health",
    "avenge",
    "attacks",
    "destroyed",
    "attacked",
    "combat_only",
    "races",
];

// The order is part of schema v1. Tables with no rows still export their column count.
const GLOBAL: usize = 0;
const STATS: usize = 1;
const NODES: usize = 2;
const ROOTS: usize = 3;
const ATTACHMENTS: usize = 4;
const GRANTS: usize = 5;
const HAND: usize = 6;
const SHOP: usize = 7;
const QUEUE_GIFTS: usize = 8;
const NEXT_BUY: usize = 9;
const DISCOUNTS: usize = 10;
const TAVERN_RACES: usize = 11;
const TAVERN_TIERS: usize = 12;
const HISTORY: usize = 13;
const EFFECTS: usize = 14;
const SCHEDULED: usize = 15;
const OWED: usize = 16;
const SURVIVAL: usize = 17;
const LAST_SPELL: usize = 18;
const PENDING: usize = 19;
const TARGETS: usize = 20;
const REVERT: usize = 21;
const DEITY: usize = 22;
const FODDER: usize = 23;
const COUNTERS: usize = 24;
const DISCOVER_TARGETS: usize = 25;
const POWERS: usize = 26;

const SCHEMAS: &[(&str, &[&str])] = &[
    (
        "global",
        &[
            "turn",
            "recruit_turn",
            "previous_warband_known",
            "last_combat_summons_known",
            "last_combat_summons",
            "chronum_saved",
            "chronum_balance",
            "chronum_granted_turn",
            "hand_limit",
            "pool_profile",
        ],
    ),
    ("statistics", STAT_COLUMNS),
    ("nodes", NODE_COLUMNS),
    (
        "roots",
        &[
            "zone",
            "seat",
            "position",
            "node",
            "price_known",
            "price",
            "costs_health",
        ],
    ),
    (
        "attachments",
        &[
            "node",
            "order",
            "card",
            "instance_flags",
            "data",
            "stats_present",
            "attack",
            "health",
        ],
    ),
    (
        "deathrattle_grants",
        &[
            "node",
            "list",
            "order",
            "source_card",
            "source_instance_flags",
            "effect",
            "card",
            "instance_flags",
            "counter",
            "copies",
            "snapshot_node",
            "expires_known",
            "expires_on_turn",
        ],
    ),
    (
        "hand_state",
        &[
            "node",
            "locked",
            "held",
            "held_gold",
            "temporary",
            "transform",
            "combined",
            "link_node",
            "group",
            "group_left",
            "source_node",
        ],
    ),
    (
        "shop_state",
        &[
            "node",
            "frozen",
            "kept",
            "filled",
            "override_known",
            "override",
            "discount",
        ],
    ),
    ("queued_gifts", &["node", "order", "card", "instance_flags"]),
    ("next_minion_buy", &["attack", "health", "multiplier"]),
    ("battlecry_discounts", &["discount"]),
    ("tavern_races", &["races", "attack", "health"]),
    ("tavern_tiers", &["tier", "attack", "health"]),
    (
        "previous_warband",
        &[
            "card",
            "instance_flags",
            "attack",
            "health",
            "bonus_keywords",
        ],
    ),
    (
        "effects",
        &[
            "card",
            "instance_flags",
            "stacks",
            "spell_attack",
            "spell_health",
        ],
    ),
    (
        "scheduled",
        &[
            "card",
            "instance_flags",
            "turns_left",
            "target_node",
            "a",
            "b",
            "if_won",
            "spell_attack",
            "spell_health",
        ],
    ),
    (
        "owed",
        &[
            "node",
            "source_card",
            "source_instance_flags",
            "attacks_on_summon",
        ],
    ),
    ("survival_rewards", &["node"]),
    (
        "last_spell",
        &["card", "instance_flags", "data", "attack", "health"],
    ),
    (
        "pending",
        &[
            "kind",
            "source_card",
            "source_instance_flags",
            "source_node",
            "power_slot",
            "chronum",
            "major",
            "leave_index",
            "cancellable",
        ],
    ),
    ("targets", &["option", "node"]),
    (
        "revert_golden",
        &["node", "card", "instance_flags", "attack", "health"],
    ),
    (
        "deity",
        &[
            "card",
            "instance_flags",
            "attack",
            "health",
            "golden",
            "reborn",
            "threshold_known",
            "threshold",
        ],
    ),
    ("fodder_queue", &["count"]),
    (
        "card_counters",
        &["list", "card", "instance_flags", "value"],
    ),
    ("discover_targets", &["card", "instance_flags", "node"]),
    (
        "hero_powers",
        &[
            "slot",
            "card",
            "instance_flags",
            "uses_turn",
            "uses_game",
            "counter",
            "cost_mod",
            "cooldown",
            "level",
        ],
    ),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumericTable {
    pub name: &'static str,
    pub columns: &'static [&'static str],
    pub values: Vec<i64>,
}

impl NumericTable {
    pub fn rows(&self) -> usize {
        self.values.len() / self.columns.len()
    }
}

pub fn schema() -> serde_json::Value {
    serde_json::json!({
        "version": SCHEMA_VERSION, "dtype": "int64", "byte_order": "little",
        "tables": SCHEMAS.iter().map(|(name, cols)| (*name, *cols)).collect::<Vec<_>>(),
        "zones": {"board": 1, "hand": 2, "shop": 3, "choice": 4, "hand_queue": 5, "owed": 6, "opponent_board": 7},
        "node_kinds": {"minion": 1, "spell": 2, "definition": 3},
        "grant_lists": {"legacy_gained_dr": 0, "explicit_grants": 1},
        "grant_effects": {"copy": 0, "copy_counter": 1, "summon_card": 2, "summon_snapshot": 3},
        "hand_transforms": {"none": 0, "minor_timewarp_two_cost": 1},
        "counter_lists": {"levels": 0, "counters": 1, "turn_data": 2},
        "pool_profiles": {"Baseline": 0, "Season372Preview": 1},
        "pending_kinds": {"hero": 1, "discover": 2, "choose_one": 3, "target": 4, "hero_power": 5, "trinket": 6, "quest": 7, "timewarp": 8},
        "bitfields": {"keywords": Kw::NAMES, "races": Races::NAMES,
            "bonus_keyword_mask": Kw::BONUS.iter().fold(0, |bits, kw| bits | kw.0)},
        "cards": "Definition index + 1; 0 is absent. Instance flags are the separate CardId high bits, not part of the embedding index.",
        "scope": "Supplement to dense observations for the listed public mechanism fields; not a complete Markov state, private engine dump or resumable combat save. Hero power memory/values and quest reward option pairs are not included.",
        "references": "Node 0 means absent or no longer visible; other nodes are one-based rows. Table row order is meaningful. No hidden answers or unreferenced captures."
    })
}

fn card(c: CardId) -> i64 {
    c.idx() as i64 + 1
}
fn flags(c: CardId) -> i64 {
    (c.0 >> 16) as i64
}
fn transform(t: Option<HandTransform>) -> i64 {
    match t {
        None => 0,
        Some(HandTransform::MinorTimewarpTwoCost) => 1,
    }
}

struct Builder<'a> {
    g: &'a Game,
    tables: Vec<NumericTable>,
    entities: HashMap<EntityId, i64>,
    captures: HashMap<EntityId, i64>,
    groups: HashMap<EntityId, i64>,
    pending_bodies: VecDeque<(i64, &'a Minion)>,
}

impl<'a> Builder<'a> {
    fn new(g: &'a Game) -> Self {
        Self {
            g,
            tables: SCHEMAS
                .iter()
                .map(|(name, columns)| NumericTable {
                    name,
                    columns,
                    values: vec![],
                })
                .collect(),
            entities: HashMap::new(),
            captures: HashMap::new(),
            groups: HashMap::new(),
            pending_bodies: VecDeque::new(),
        }
    }

    fn row<const N: usize>(&mut self, table: usize, row: [i64; N]) {
        assert_eq!(
            self.tables[table].columns.len(),
            N,
            "numeric observation row width"
        );
        self.tables[table].values.extend(row);
    }

    fn node_ref(&self, eid: EntityId) -> i64 {
        self.entities.get(&eid).copied().unwrap_or(0)
    }

    fn group(&mut self, eid: EntityId) -> i64 {
        if eid == 0 {
            return 0;
        }
        let next = self.groups.len() as i64 + 1;
        *self.groups.entry(eid).or_insert(next)
    }

    fn simple_node(&mut self, id: CardId, spell: Option<(i32, crate::state::SpellMods)>) -> i64 {
        let n = self.tables[NODES].rows() as i64 + 1;
        let mut row = vec![0; NODE_COLUMNS.len()];
        row[0] = if spell.is_some() { 2 } else { 3 };
        row[1] = card(id);
        row[2] = flags(id);
        if let Some((data, mods)) = spell {
            for (name, value) in [
                ("spell_data", data),
                ("spell_attack", mods.atk),
                ("spell_health", mods.hp),
            ] {
                let column = NODE_COLUMNS.iter().position(|c| *c == name).unwrap();
                row[column] = value as i64;
            }
        }
        self.tables[NODES].values.extend(row);
        n
    }

    fn minion_node(&mut self, m: &'a Minion, entity: bool) -> i64 {
        let n = self.tables[NODES].rows() as i64 + 1;
        let mission = m.mission;
        let learned = m.learned_spell;
        self.row(
            NODES,
            [
                1,
                card(m.card),
                flags(m.card),
                m.atk as i64,
                m.hp as i64,
                m.max_hp as i64,
                m.tier as i64,
                m.golden as i64,
                m.kw.0 as i64,
                m.bonus_kw.0 as i64,
                m.temp_kw.0 as i64,
                m.shield_hits as i64,
                m.shield_max as i64,
                m.counter as i64,
                mission.is_some() as i64,
                mission.map_or(0, |x| x.progress) as i64,
                mission.map_or(0, |x| x.goal) as i64,
                mission.is_some_and(|x| x.completed) as i64,
                m.gift_data as i64,
                m.first_play_reward_used as i64,
                m.pbonus_atk as i64,
                m.pbonus_hp as i64,
                m.temp_atk as i64,
                m.temp_hp as i64,
                m.tavern_temp_atk as i64,
                m.tavern_temp_hp as i64,
                m.tavern_held_atk as i64,
                m.tavern_held_hp as i64,
                m.activations as i64,
                m.triple_reward as i64,
                m.gems as i64,
                m.gem_atk as i64,
                m.gem_hp as i64,
                m.doomed_turn as i64,
                m.cycle as i64,
                m.cycle_turn as i64,
                m.automaton_entered as i64,
                learned.map_or(0, |x| card(x.card)),
                learned.map_or(0, |x| flags(x.card)),
                learned.map_or(0, |x| x.data) as i64,
                learned.map_or(0, |x| x.mods.atk) as i64,
                learned.map_or(0, |x| x.mods.hp) as i64,
                0,
                0,
                0,
                m.peak_atk as i64,
                m.peak_hp as i64,
                m.avenge as i64,
                m.attacks as i64,
                m.destroyed as i64,
                m.attacked as i64,
                m.combat_only as i64,
                m.races.0 as i64,
            ],
        );
        if entity && m.eid != 0 {
            self.entities.insert(m.eid, n);
        }
        self.pending_bodies.push_back((n, m));
        n
    }

    fn item_node(&mut self, item: &'a Item, eid: EntityId) -> i64 {
        let n = match item {
            Item::Minion(m) => self.minion_node(m, true),
            Item::Spell { card, data, mods } => self.simple_node(*card, Some((*data, *mods))),
        };
        if eid != 0 {
            self.entities.insert(eid, n);
        }
        n
    }

    fn root(
        &mut self,
        zone: i64,
        seat: PlayerId,
        position: usize,
        node: i64,
        price: Option<(i32, bool)>,
    ) {
        self.row(
            ROOTS,
            [
                zone,
                seat as i64,
                position as i64,
                node,
                price.is_some() as i64,
                price.map_or(0, |x| x.0) as i64,
                price.is_some_and(|x| x.1) as i64,
            ],
        );
    }

    fn snapshot_node(&mut self, id: EntityId) -> i64 {
        if let Some(n) = self.captures.get(&id) {
            return *n;
        }
        let g = self.g;
        let Some(m) = g.minion_snapshots.get(&id) else {
            return 0;
        };
        let n = self.minion_node(m.as_ref(), false);
        self.captures.insert(id, n);
        n
    }

    /// Iterative closure: nested captures do not consume the call stack. Nodes
    /// are assigned by visible traversal order, not by global capture IDs.
    fn resolve_bodies(&mut self) {
        while let Some((node, m)) = self.pending_bodies.pop_front() {
            for (i, c) in m.attached.iter().copied().enumerate() {
                let stats = m.attachment_stats.get(i).copied().flatten();
                self.row(
                    ATTACHMENTS,
                    [
                        node,
                        i as i64,
                        card(c),
                        flags(c),
                        m.attachment_data.get(i).copied().unwrap_or(0) as i64,
                        stats.is_some() as i64,
                        stats.map_or(0, |x| x.0) as i64,
                        stats.map_or(0, |x| x.1) as i64,
                    ],
                );
            }
            for (i, c) in m.gained_dr.iter().copied().enumerate() {
                self.row(
                    GRANTS,
                    [node, 0, i as i64, 0, 0, 0, card(c), flags(c), 0, 1, 0, 0, 0],
                );
            }
            for (i, grant) in m.deathrattle_grants.iter().enumerate() {
                let (kind, c, variant, counter, copies, snapshot) = match grant.effect {
                    DeathrattleEffect::Copy(c) => (0, card(c), flags(c), 0, 1, 0),
                    DeathrattleEffect::CopyWithCounter { card: c, counter } => {
                        (1, card(c), flags(c), counter as i64, 1, 0)
                    }
                    DeathrattleEffect::SummonCard { card: c, copies } => {
                        (2, card(c), flags(c), 0, copies as i64, 0)
                    }
                    DeathrattleEffect::SummonSnapshot { snapshot, copies } => {
                        (3, 0, 0, 0, copies as i64, self.snapshot_node(snapshot))
                    }
                };
                self.row(
                    GRANTS,
                    [
                        node,
                        1,
                        i as i64,
                        card(grant.source),
                        flags(grant.source),
                        kind,
                        c,
                        variant,
                        counter,
                        copies,
                        snapshot,
                        grant.expires_on_turn.is_some() as i64,
                        grant.expires_on_turn.unwrap_or(0) as i64,
                    ],
                );
            }
        }
    }
}

/// Complete lists for the supported public mechanism fields. This supplements
/// the compact vector; it is not a dump of private engine state or a combat save.
pub fn observe(g: &Game, p: PlayerId) -> Vec<NumericTable> {
    let pl = &g.players[p];
    let mut b = Builder::new(g);
    b.row(
        GLOBAL,
        [
            g.turn as i64,
            pl.recruit_turn as i64,
            g.previous_warbands[p].is_some() as i64,
            pl.stats.last_combat_summons.is_some() as i64,
            pl.stats.last_combat_summons.unwrap_or(0) as i64,
            pl.chronum_saved as i64,
            pl.chronum_balance as i64,
            pl.chronum_granted_turn as i64,
            g.cfg.hand_size.max(pl.timewarp_hand_limit) as i64,
            match g.cfg.pool_profile {
                crate::config::PoolProfile::Baseline => 0,
                crate::config::PoolProfile::Season372Preview => 1,
            },
        ],
    );
    b.tables[STATS].values = stat_values(&pl.stats);
    for (i, m) in pl.board.iter().enumerate() {
        let n = b.minion_node(m, true);
        b.root(1, p, i, n, None);
    }
    for (i, h) in pl.hand.iter().enumerate() {
        let n = b.item_node(&h.item, h.hid);
        b.root(2, p, i, n, Some((0, false)));
    }
    for (i, s) in pl.shop.iter().enumerate() {
        let n = b.item_node(&s.item, s.sid);
        b.root(
            3,
            p,
            i,
            n,
            g.slot_price(p, i).map(|(price, health, _)| (price, health)),
        );
        b.row(
            SHOP,
            [
                n,
                s.frozen as i64,
                s.kept as i64,
                s.filled as i64,
                s.price.is_some() as i64,
                s.price.unwrap_or(0) as i64,
                s.discount as i64,
            ],
        );
    }
    // Match queue_marks' stale-metadata policy without mutating the game.
    let marks = if pl.hand_queue_marks.len() == pl.hand_queue.len() {
        pl.hand_queue_marks.as_slice()
    } else {
        &[]
    };
    let mut queue_nodes = Vec::with_capacity(pl.hand_queue.len());
    for (i, item) in pl.hand_queue.iter().enumerate() {
        let n = b.item_node(item, marks.get(i).map_or(0, |m| m.hid));
        b.root(5, p, i, n, None);
        queue_nodes.push(n);
    }
    for (i, (source, minion, attacks)) in pl.owed.iter().enumerate() {
        let n = b.minion_node(minion, true);
        b.root(6, p, i, n, None);
        b.row(OWED, [n, card(*source), flags(*source), *attacks as i64]);
    }
    for other in &g.players {
        if other.id == p {
            continue;
        }
        for (i, m) in g
            .board_shown(p, other.id, pl.sees_all_boards)
            .0
            .iter()
            .enumerate()
        {
            let n = b.minion_node(m, true);
            b.root(7, other.id, i, n, None);
        }
    }
    // Every visible physical card is registered before any link is resolved.
    for h in &pl.hand {
        let group = b.group(h.group);
        b.row(
            HAND,
            [
                b.node_ref(h.hid),
                h.locked as i64,
                h.held as i64,
                h.held_gold as i64,
                h.temporary as i64,
                transform(h.transform),
                h.combined as i64,
                b.node_ref(h.link),
                group,
                h.group_left as i64,
                b.node_ref(h.src),
            ],
        );
    }
    for (i, n) in queue_nodes.into_iter().enumerate() {
        let default_mark = crate::state::QueueMark::default();
        let m = marks.get(i).unwrap_or(&default_mark);
        b.row(
            HAND,
            [
                n,
                0,
                (m.held_gold > 0) as i64,
                m.held_gold as i64,
                m.temporary as i64,
                transform(m.transform),
                0,
                b.node_ref(m.link),
                0,
                0,
                b.node_ref(m.src),
            ],
        );
        for (i, c) in m.gifts.iter().copied().enumerate() {
            b.row(QUEUE_GIFTS, [n, i as i64, card(c), flags(c)]);
        }
    }
    own_metadata(&mut b, p);
    pending(&mut b, p);
    b.resolve_bodies();
    b.tables
}

fn own_metadata(b: &mut Builder<'_>, p: PlayerId) {
    let g = b.g;
    let pl = &g.players[p];
    for x in &pl.next_minion_buy {
        b.row(NEXT_BUY, [x.atk as i64, x.hp as i64, x.multiplier as i64]);
    }
    for x in &pl.stats.battlecry_discounts {
        b.row(DISCOUNTS, [*x as i64]);
    }
    for (r, a, h) in &pl.stats.tavern_race {
        b.row(TAVERN_RACES, [*r as i64, *a as i64, *h as i64]);
    }
    for tier in 0..pl.stats.tavern_tier_atk.len() {
        b.row(
            TAVERN_TIERS,
            [
                tier as i64,
                pl.stats.tavern_tier_atk[tier] as i64,
                pl.stats.tavern_tier_hp[tier] as i64,
            ],
        );
    }
    if let Some(history) = &g.previous_warbands[p] {
        for m in &history.minions {
            let id = db().find_dbf(m.dbf);
            b.row(
                HISTORY,
                [
                    id.map_or(0, card),
                    id.map_or(0, flags),
                    m.attack as i64,
                    m.health as i64,
                    m.bonus_keywords.0 as i64,
                ],
            );
        }
    }
    for e in &pl.effects {
        b.row(
            EFFECTS,
            [
                card(e.card),
                flags(e.card),
                e.stacks as i64,
                e.spell_mods.atk as i64,
                e.spell_mods.hp as i64,
            ],
        );
    }
    for s in &pl.scheduled {
        b.row(
            SCHEDULED,
            [
                card(s.script),
                flags(s.script),
                s.turns_left as i64,
                b.node_ref(s.target),
                s.a as i64,
                s.b as i64,
                s.if_won as i64,
                s.spell_mods.atk as i64,
                s.spell_mods.hp as i64,
            ],
        );
    }
    for id in &pl.survival_rewards {
        let n = b.node_ref(*id);
        if n != 0 {
            b.row(SURVIVAL, [n]);
        }
    }
    b.row(
        LAST_SPELL,
        [
            pl.stats.last_spell_cast.map_or(0, card),
            pl.stats.last_spell_cast.map_or(0, flags),
            pl.stats.last_spell_cast_data as i64,
            pl.stats.last_spell_cast_mods.atk as i64,
            pl.stats.last_spell_cast_mods.hp as i64,
        ],
    );
    for (eid, c, a, h) in &pl.revert_golden {
        let n = b.node_ref(*eid);
        if n != 0 {
            b.row(REVERT, [n, card(*c), flags(*c), *a as i64, *h as i64]);
        }
    }
    if let Some(d) = &pl.deity {
        b.row(
            DEITY,
            [
                card(d.card),
                flags(d.card),
                d.atk as i64,
                d.hp as i64,
                d.golden as i64,
                d.reborn as i64,
                d.awaken_after.is_some() as i64,
                d.awaken_after.unwrap_or(0) as i64,
            ],
        );
    }
    for n in &pl.fodder_queue {
        b.row(FODDER, [*n as i64]);
    }
    for (list, counters) in [&pl.levels, &pl.counters, &pl.turn_data]
        .into_iter()
        .enumerate()
    {
        for (c, n) in counters {
            b.row(COUNTERS, [list as i64, card(*c), flags(*c), *n as i64]);
        }
    }
    for (c, target) in &pl.discover_targets {
        b.row(DISCOVER_TARGETS, [card(*c), flags(*c), b.node_ref(*target)]);
    }
    for (slot, h) in pl.powers.iter().enumerate() {
        b.row(
            POWERS,
            [
                slot as i64,
                card(h.card),
                flags(h.card),
                h.uses_turn as i64,
                h.uses_game as i64,
                h.counter as i64,
                h.cost_mod as i64,
                h.cooldown as i64,
                h.level as i64,
            ],
        );
    }
    // Never serialize power memory/values or minion_guesses: these can hold
    // the correct answer to Holmes-style menus, not public observations.
}

fn pending(b: &mut Builder<'_>, p: PlayerId) {
    use crate::state::Continuation as C;
    let g = b.g;
    let pl = &g.players[p];
    let Some(top) = pl.pending.last() else {
        return;
    };
    let source = super::pending_source(g, p);
    let mut source_node = 0;
    let mut power_slot = -1;
    let mut chronum = 0;
    let mut major = 0;
    let mut leave = -1;
    let kind = match top {
        Pending::HeroSelect { options } => {
            for (i, c) in options.iter().copied().enumerate() {
                let n = b.simple_node(c, None);
                b.root(4, p, i, n, None);
            }
            1
        }
        Pending::Discover {
            source_eid,
            options,
            ..
        } => {
            source_node = source_eid.map_or(0, |id| b.node_ref(id));
            for (i, item) in options.iter().enumerate() {
                let n = b.item_node(item, 0);
                b.root(4, p, i, n, None);
            }
            2
        }
        Pending::ChooseOne { .. } => 3,
        Pending::Target { options, .. } => {
            for (i, id) in options.iter().enumerate() {
                b.row(TARGETS, [i as i64, b.node_ref(*id)]);
            }
            4
        }
        Pending::HeroPowerChoice { options, slot } => {
            power_slot = *slot as i64;
            for (i, c) in options.iter().copied().enumerate() {
                let n = b.simple_node(c, None);
                b.root(4, p, i, n, None);
            }
            5
        }
        Pending::Trinket { options, free, .. } => {
            for (i, c) in options.iter().copied().enumerate() {
                let n = b.simple_node(c, None);
                b.root(
                    4,
                    p,
                    i,
                    n,
                    Some((if *free { 0 } else { g.trinket_price(p, c) }, false)),
                );
            }
            6
        }
        Pending::Quest { options, .. } => {
            for (i, (q, _)) in options.iter().enumerate() {
                let n = b.simple_node(*q, None);
                b.root(4, p, i, n, None);
            }
            7
        }
        Pending::Timewarp {
            options,
            chronum: budget,
            major: is_major,
        } => {
            chronum = *budget as i64;
            major = *is_major as i64;
            leave = options.len() as i64;
            for (i, (item, cost)) in options.iter().enumerate() {
                let n = b.item_node(item, 0);
                b.root(4, p, i, n, Some((*cost, false)));
            }
            8
        }
    };
    if let Pending::ChooseOne { cont, .. } | Pending::Target { cont, .. } = top {
        match cont {
            C::Battlecry { eid, .. } | C::AttachedBattlecry { eid, .. } | C::Activate { eid } => {
                source_node = b.node_ref(*eid)
            }
            C::HandSpell { hid, .. } => source_node = b.node_ref(*hid),
            C::HeroPower { slot, .. } => power_slot = *slot as i64,
            C::Followup { first, .. } => source_node = b.node_ref(*first),
            C::Spell { .. } => {}
        }
    }
    b.row(
        PENDING,
        [
            kind,
            source.map_or(0, card),
            source.map_or(0, flags),
            source_node,
            power_slot,
            chronum,
            major,
            leave,
            top.cancellable() as i64,
        ],
    );
}
