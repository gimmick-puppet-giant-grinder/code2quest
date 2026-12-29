//! The authoritative game state and the rules that change it.
//!
//! Everything that changes the game (dialogue actions, quests, rewards, shops) goes through
//! [`GameState::apply`] or one of the small methods here. The UI asks; this module decides.

use super::character::Character;
use super::time::{DayPhase, GameTime};
use crate::content::script::{Action, Cond, Lasting, QuestPhase, Spot, parse_action, parse_cond};
use crate::content::{Content, Element, EncounterTable, Stats, TextWhen, Zone};
use crate::events::{EventKind, GameEvent};
use crate::lang::{tr, trf};
use crate::rng::Rng;
use crate::world::WorldState;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// 2: saves remember the maps' layout they were made on (`GameState::layout`).
pub const SAVE_VERSION: u32 = 2;
pub const PARTY_SIZE: usize = 4;
pub const MAX_STACK: u32 = 99;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Dir {
    #[default]
    Down,
    Up,
    Left,
    Right,
}

impl Dir {
    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Down => (0, 1),
            Dir::Up => (0, -1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }
    /// The way from one tile to the one next to it; None if they are not next to each other.
    pub fn toward(from: (i32, i32), to: (i32, i32)) -> Option<Dir> {
        [Dir::Down, Dir::Up, Dir::Left, Dir::Right]
            .into_iter()
            .find(|d| (from.0 + d.delta().0, from.1 + d.delta().1) == to)
    }
    pub fn name(self) -> &'static str {
        match self {
            Dir::Down => "down",
            Dir::Up => "up",
            Dir::Left => "left",
            Dir::Right => "right",
        }
    }
    /// The way called `name`, as `name` gives it.
    pub fn named(name: &str) -> Option<Dir> {
        [Dir::Down, Dir::Up, Dir::Left, Dir::Right]
            .into_iter()
            .find(|d| d.name() == name)
    }
    pub fn opposite(self) -> Dir {
        match self {
            Dir::Down => Dir::Up,
            Dir::Up => Dir::Down,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct QuestState {
    pub phase: Option<QuestPhase>,
    pub progress: BTreeMap<String, u32>,
    pub started: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct BestiaryEntry {
    pub seen: u32,
    pub defeated: u32,
    pub weaknesses: BTreeSet<Element>,
    pub resistances: BTreeSet<Element>,
    pub first_seen: u64,
    /// Maps it was defeated on, by id (older saves hold region names here).
    pub regions: BTreeSet<String>,
    /// The latest form of a boss seen in battle (0: only its first).
    #[serde(default)]
    pub forms: u32,
}

/// A visit to a travelling merchant's camp: who, and the half day of the tent the party
/// went in by, which says where on the map that tent stood.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NomadVisit {
    pub merchant: String,
    pub k: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub version: u32,
    pub seed: u64,
    pub rng: Rng,
    pub party: Vec<Character>,
    /// Ids of the active combatants, in formation order. The rest are in reserve.
    pub active: Vec<String>,
    pub inventory: BTreeMap<String, u32>,
    pub gold: u32,
    pub map: String,
    pub x: i32,
    pub y: i32,
    pub facing: Dir,
    pub flags: BTreeSet<String>,
    pub quests: BTreeMap<String, QuestState>,
    pub chests: BTreeSet<String>,
    pub runes: BTreeSet<String>,
    pub lore: BTreeSet<String>,
    pub bestiary: BTreeMap<String, BestiaryEntry>,
    pub time: GameTime,
    pub steps: u64,
    pub encounter_meter: f64,
    pub last_inn: (String, i32, i32),
    pub play_seconds: u64,
    /// The chapter being played, from 1.
    pub chapter: u32,
    /// The last chapter whose opening has been shown. Chapter 1 opens with `start.toml`, so
    /// this starts at 1; it lags behind `chapter` while the next chapter is not written yet.
    pub chapter_opened: u32,
    #[serde(default)]
    pub world: WorldState,
    /// The maps' layout the position was saved on (see `content::Layout`); 1 for saves
    /// made before layouts were counted.
    #[serde(default = "first_layout")]
    pub layout: u32,
    /// The quest the player chose to follow: the panel beside the map shows it while it is
    /// in progress (see [`GameState::followed_quest`]).
    #[serde(default)]
    pub followed: Option<String>,
    /// Steps left with no random battles, from a repellent.
    #[serde(default)]
    pub repel_steps: u32,
    /// Flags set for a while (`set:flag:1d`): the game minute each one clears at.
    #[serde(default)]
    pub flag_expiry: BTreeMap<String, u64>,
    /// The travelling merchant whose camp the party is in, and the half day of the tent it
    /// came in by (see `content::nomads`). None anywhere else.
    #[serde(default)]
    pub nomad_visit: Option<NomadVisit>,
    /// Events produced since the systems last looked; not saved.
    #[serde(skip)]
    pub pending: Vec<GameEvent>,
    /// Lines for the message log, newest last; not saved.
    #[serde(skip)]
    pub messages: Vec<String>,
    /// The lines among `messages` that show in a way of their own, each with its place there;
    /// not saved.
    #[serde(skip)]
    pub marks: Vec<(usize, Mark)>,
    /// Who has just stood up from the coffin, for the map to show; not saved.
    #[serde(skip)]
    pub risen: Vec<Risen>,
}

/// Someone who has just stood up from the coffin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Risen {
    pub who: String,
    /// Whether they have a word to say about it: of several raised together only the first
    /// in the line does.
    pub speaks: bool,
}

/// Something the party just received, for the window that shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Received {
    /// The item; None for gold.
    pub item: Option<String>,
    /// Its name, with how many when there is more than one.
    pub title: String,
}

impl Received {
    pub fn item(id: &str, n: u32, content: &Content) -> Received {
        let name = &content.item(id).name;
        Received {
            item: Some(id.to_string()),
            title: if n > 1 {
                format!("{name} x{n}")
            } else {
                name.clone()
            },
        }
    }

    pub fn gold(n: u32) -> Received {
        Received {
            item: None,
            title: trf("{gold} gold", &[("gold", &n.to_string())]),
        }
    }
}

/// What a line of the messages is about, when it is not told as plain words.
#[derive(Clone, Debug, PartialEq)]
pub enum Mark {
    /// Something received: a window shows it in place of the line.
    Got(Received),
    /// How a quest stands, a main one or not.
    Quest(bool),
}

/// Something to tell the player: a line, or the window of a thing received.
#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Line(String),
    /// A line on a quest, a main one or not, in its colour and with its sign.
    Quest(String, bool),
    Got(Received),
}

impl From<String> for Note {
    fn from(line: String) -> Note {
        Note::Line(line)
    }
}

/// Each item of `items` once, in order, with how many times it is there.
pub fn counted(items: &[String]) -> Vec<(&str, u32)> {
    let mut out: Vec<(&str, u32)> = Vec::new();
    for i in items {
        match out.iter_mut().find(|(id, _)| id == i) {
            Some((_, n)) => *n += 1,
            None => out.push((i, 1)),
        }
    }
    out
}

fn first_layout() -> u32 {
    1
}

/// What an action asks the app to do beyond changing state.
#[derive(Clone, Debug, PartialEq)]
pub enum Request {
    Shop(String),
    Inn(u32),
    Chapel(u32),
    Battle {
        enemies: Vec<String>,
        win_flag: Option<String>,
        backdrop: Option<String>,
    },
    Warp(String, i32, i32),
    Scene(String),
    /// This chapter just ended; show its closing card.
    EndChapter(u32),
    /// Let the player make this part of the hero: name, look or class.
    Create(String),
    /// In a scene: someone shows at this cell of the map.
    Appear(String, (i32, i32)),
    /// In a scene: someone walks to this spot.
    Walk(String, Spot),
    /// Someone on the map turns this way.
    Turn(String, Dir),
}

impl GameState {
    pub fn new(seed: u64, hero: Character, content: &Content) -> GameState {
        let s = &content.start;
        let mut g = GameState {
            version: SAVE_VERSION,
            seed,
            rng: Rng::derive(seed, "main"),
            active: vec![hero.id.clone()],
            party: vec![hero],
            inventory: BTreeMap::new(),
            gold: s.gold,
            map: s.map.clone(),
            x: s.pos.0,
            y: s.pos.1,
            facing: Dir::Down,
            flags: BTreeSet::new(),
            quests: BTreeMap::new(),
            chests: BTreeSet::new(),
            runes: BTreeSet::new(),
            lore: BTreeSet::new(),
            bestiary: BTreeMap::new(),
            time: GameTime(u64::from(s.minute)),
            steps: 0,
            encounter_meter: 0.0,
            repel_steps: 0,
            flag_expiry: BTreeMap::new(),
            nomad_visit: None,
            last_inn: (s.map.clone(), s.pos.0, s.pos.1),
            play_seconds: 0,
            chapter: 1,
            chapter_opened: 1,
            world: WorldState::new(seed, content),
            layout: content.layout.layout,
            followed: None,
            pending: Vec::new(),
            messages: Vec::new(),
            marks: Vec::new(),
            risen: Vec::new(),
        };
        for i in &s.items {
            g.add_item(i, 1);
        }
        // Plain clothes until the story hands over the class's.
        if !g.outfits_on(content)
            && let Some(hero) = g.party.first_mut()
        {
            hero.sprite = crate::content::HERO_SPRITE.to_string();
        }
        // The world has lived up to the day before the start: the first frame runs the
        // starting day only, whatever day of the calendar the story begins on.
        g.world.day = g.time.day() - 1;
        g
    }

    pub fn say(&mut self, text: impl Into<String>) {
        self.messages.push(text.into());
        if self.messages.len() > 200 {
            self.messages.drain(..50);
            self.marks.retain_mut(|(at, _)| {
                let kept = *at >= 50;
                *at = at.saturating_sub(50);
                kept
            });
        }
    }

    /// Say how a quest stands, a main one or not.
    fn say_quest(&mut self, line: String, main: bool) {
        self.marks.push((self.messages.len(), Mark::Quest(main)));
        self.say(line);
    }

    pub fn emit(&mut self, kind: EventKind) {
        let ev = GameEvent {
            minute: self.time.0,
            map: self.map.clone(),
            kind,
        };
        self.pending.push(ev);
    }

    pub fn hero(&self) -> &Character {
        &self.party[0]
    }

    pub fn member(&self, id: &str) -> Option<&Character> {
        self.party.iter().find(|c| c.id == id)
    }

    pub fn member_mut(&mut self, id: &str) -> Option<&mut Character> {
        self.party.iter_mut().find(|c| c.id == id)
    }

    /// Active party members in formation order.
    pub fn active_members(&self) -> Vec<&Character> {
        self.active
            .iter()
            .filter_map(|id| self.member(id))
            .collect()
    }

    /// Whether `who` ("hero" for the hero) is a member in the coffin.
    pub fn down(&self, who: &str) -> bool {
        let id = if who == "hero" { &self.hero().id } else { who };
        self.member(id).is_some_and(|c| !c.alive())
    }

    /// The first of the active members in the coffin, in formation order.
    pub fn first_down(&self) -> Option<&Character> {
        self.active_members().into_iter().find(|c| !c.alive())
    }

    pub fn reserve(&self) -> Vec<&Character> {
        self.party
            .iter()
            .filter(|c| !self.active.contains(&c.id))
            .collect()
    }

    pub fn count(&self, item: &str) -> u32 {
        self.inventory.get(item).copied().unwrap_or(0)
    }

    /// Add items, capped at 99 per kind. Returns how many fit.
    pub fn add_item(&mut self, item: &str, n: u32) -> u32 {
        let have = self.count(item);
        let fit = n.min(MAX_STACK - have.min(MAX_STACK));
        if fit > 0 {
            *self.inventory.entry(item.to_string()).or_insert(0) += fit;
        }
        fit
    }

    /// Add items and tell the player what came of it.
    fn receive_item(&mut self, item: &str, n: u32, content: &Content) {
        let fit = self.add_item(item, n);
        let name = &content.item(item).name;
        let line = match fit {
            0 => {
                self.say(trf("You can't carry any more {item}.", &[("item", name)]));
                return;
            }
            1 => trf("Received {item}.", &[("item", name)]),
            _ => trf(
                "Received {item} x{n}.",
                &[("item", name), ("n", &fit.to_string())],
            ),
        };
        let got = Mark::Got(Received::item(item, fit, content));
        self.marks.push((self.messages.len(), got));
        self.say(line);
    }

    /// Add gold and tell the player.
    fn receive_gold(&mut self, n: u32) {
        self.gold = self.gold.saturating_add(n);
        self.marks
            .push((self.messages.len(), Mark::Got(Received::gold(n))));
        self.say(trf("Received {gold} gold.", &[("gold", &n.to_string())]));
    }

    pub fn take_item(&mut self, item: &str, n: u32) -> bool {
        let have = self.count(item);
        if have < n {
            return false;
        }
        if have == n {
            self.inventory.remove(item);
        } else {
            self.inventory.insert(item.to_string(), have - n);
        }
        true
    }

    pub fn quest_phase(&self, id: &str) -> QuestPhase {
        self.quests
            .get(id)
            .and_then(|q| q.phase)
            .unwrap_or(QuestPhase::Available)
    }

    pub fn check(&self, text: &str, content: &Content) -> bool {
        match parse_cond(text) {
            Ok(c) => self.eval(&c, content),
            Err(_) => false,
        }
    }

    /// Move past chapters this game has already finished by their `done_when`. Saves from
    /// before chapters were tracked load as chapter 1 even when its ending was played.
    pub fn catch_up_chapters(&mut self, content: &Content) {
        while let Some(ch) = content.chapter(self.chapter)
            && !ch.done_when.is_empty()
            && self.check_all(&ch.done_when, content)
        {
            self.chapter += 1;
        }
    }

    /// The cap and the compass the hero leaves home with, for a game saved after the farewell
    /// and before the story handed them over: once each, and without a word.
    pub fn catch_up_keepsakes(&mut self, content: &Content) {
        if !self.flags.contains("farewell") {
            return;
        }
        for (item, taken) in [
            ("lighthouse_cap", "cap_taken"),
            ("grandpa_compass", "compass_taken"),
        ] {
            if content.items.contains_key(item) && self.flags.insert(taken.to_string()) {
                self.add_item(item, 1);
            }
        }
    }

    /// Dress a hero saved in the generic sprite in its class's own, once the class has one.
    /// Appearance choices are recolours, so they carry over.
    /// The start's `clock` condition: whether the clock runs on the map.
    pub fn clock_runs(&self, content: &Content) -> bool {
        let c = &content.start.clock;
        c.is_empty() || self.check(c, content)
    }

    /// The start's `spoils_gold` condition: whether monsters leave gold.
    pub fn spoils_gold(&self, content: &Content) -> bool {
        let c = &content.start.spoils_gold;
        c.is_empty() || self.check(c, content)
    }

    /// Whether the party can take gold out of a chest. A game that already has some keeps taking
    /// it, whatever it carries it in.
    pub fn takes_chest_gold(&self, content: &Content) -> bool {
        content.start.chest_gold.is_empty() || self.gold > 0 || self.spoils_gold(content)
    }

    /// The start's `outfits` condition: whether the hero wears their class's clothes yet.
    pub fn outfits_on(&self, content: &Content) -> bool {
        let c = &content.start.outfits;
        c.is_empty() || self.check(c, content)
    }

    /// Put on the class's clothes once the start's `outfits` condition holds.
    pub fn wear_class_sprite(&mut self, content: &Content) {
        if !self.outfits_on(content) {
            return;
        }
        let Some(hero) = self.party.first_mut() else {
            return;
        };
        if hero.sprite == crate::content::HERO_SPRITE
            && let Some(class) = content.class(&hero.class)
        {
            hero.sprite = class.hero_sprite().to_string();
        }
    }

    pub fn check_all(&self, conds: &[String], content: &Content) -> bool {
        conds.iter().all(|c| self.check(c, content))
    }

    /// The encounter table of a zone now: its `after` once those conditions hold, or its own.
    pub fn zone_table<'c>(
        &self,
        zone: &'c Zone,
        content: &'c Content,
    ) -> Option<&'c EncounterTable> {
        let id = match &zone.after {
            Some(a) if self.check_all(&a.when, content) => &a.encounters,
            _ => zone.encounters.as_ref()?,
        };
        content.encounters.get(id)
    }

    /// The words to show now: the first of `others` whose conditions hold, or `text`.
    pub fn text_now<'a>(
        &self,
        text: &'a str,
        others: &'a [TextWhen],
        content: &Content,
    ) -> &'a str {
        others
            .iter()
            .find(|o| self.check_all(&o.when, content))
            .map_or(text, |o| &o.text)
    }

    /// Conditions that roll dice (`chance:`) use a hash of the time so they stay stable within a
    /// game minute and do not consume the main random stream.
    fn eval(&self, cond: &Cond, content: &Content) -> bool {
        match cond {
            Cond::Not(c) => !self.eval(c, content),
            Cond::Any(need, list) => list.iter().filter(|c| self.eval(c, content)).count() >= *need,
            Cond::Flag(f) => self.flags.contains(f),
            // One whose giver is parked is suspended: nothing in the world takes it for in
            // progress, whatever an old save says.
            Cond::Quest(q, QuestPhase::Active) => self.in_progress(q) && !content.quest_parked(q),
            Cond::Quest(q, p) => self.quest_phase(q) == *p,
            Cond::Objective(q, o) => self.objective_done(q, o, content),
            Cond::Item(i, n) => self.count(i) >= *n,
            Cond::Party(p) => self.member(p).is_some(),
            Cond::Down(None) => self.first_down().is_some(),
            Cond::Down(Some(p)) => self.down(p),
            Cond::Place(p) => content
                .maps
                .get(&self.map)
                .is_some_and(|m| m.def.place.as_ref() == Some(p)),
            Cond::Time(t) => self.time.phase().label() == t,
            Cond::Gold(n) => self.gold >= *n,
            Cond::Level(n) => self.hero().level >= *n,
            Cond::Reputation(n) => self.world.reputation >= *n,
            Cond::Trust(npc, v) => self.world.trust_of(npc) >= *v,
            Cond::Faction(f, stat, v) => self.world.faction(f).is_some_and(|st| {
                *v <= match stat {
                    crate::content::script::FactionStat::Resources => st.resources,
                    crate::content::script::FactionStat::Strength => st.strength,
                }
            }),
            Cond::Standing(f, v) => self.world.faction(f).is_some_and(|st| st.standing >= *v),
            Cond::Event(e) => self.world.event_active(e),
            Cond::Chance(p) => {
                let h = crate::rng::hash_str(&format!("{}:{}", self.time.0, self.steps));
                (h % 1000) as f64 / 1000.0 < *p
            }
        }
    }

    /// Run the world for every game day that began since it last ran (at most a week, so a
    /// long jump stays bounded): memories fade, gossip spreads, factions make and trade, and a
    /// regional event may start. Returns what the party hears about, for the log.
    pub fn pass_days(&mut self, content: &Content) -> Vec<String> {
        let today = self.time.day();
        let mut news = Vec::new();
        let first = (self.world.day + 1).max(today.saturating_sub(6));
        for day in first..=today {
            self.world.daily(day, self.seed, content);
            self.world.simulate_factions(day, content);
            let eligible: Vec<&str> = content
                .world_events
                .iter()
                .filter(|e| self.check_all(&e.when, content))
                .map(|e| e.id.as_str())
                .collect();
            let minute = (day - 1) * crate::game::time::MINUTES_PER_DAY;
            if let Some(e) = self
                .world
                .roll_events(day, self.seed, content, &eligible, minute)
            {
                news.push(trf("News: {news}.", &[("news", &e.title)]));
            }
        }
        news
    }

    /// Price multipliers in a shop, from its keeper's faction.
    pub fn shop_prices(&self, shop: &str, content: &Content) -> crate::world::Prices {
        let def = content.shops.get(shop);
        let faction = def
            .and_then(|s| content.npcs.get(&s.keeper))
            .and_then(|n| n.faction.as_deref());
        let mut prices = self.world.prices(faction, content);
        // A shop that sells cheaper after dark does so from dusk to dawn, on what it sells.
        if matches!(self.time.phase(), DayPhase::Dusk | DayPhase::Night) {
            prices.buy *= 1.0 - def.map_or(0.0, |s| s.night_discount);
        }
        prices
    }

    fn in_progress(&self, quest: &str) -> bool {
        self.quests
            .get(quest)
            .is_some_and(|q| q.phase == Some(QuestPhase::Active))
    }

    /// The quest the panel beside the map shows: the one the player chose to follow while it
    /// is in progress, or else the one in progress taken on last.
    /// Never one whose giver is parked.
    pub fn followed_quest(&self, content: &Content) -> Option<&str> {
        self.followed
            .as_deref()
            .filter(|id| self.in_progress(id) && !content.quest_parked(id))
            .or_else(|| {
                self.quests
                    .iter()
                    .filter(|(_, q)| q.phase == Some(QuestPhase::Active))
                    .filter(|(id, _)| !content.quest_parked(id))
                    .max_by_key(|(_, q)| q.started)
                    .map(|(id, _)| id.as_str())
            })
    }

    /// Whether the player chose to follow `quest` and it is still in progress.
    pub fn follows(&self, quest: &str) -> bool {
        self.followed.as_deref() == Some(quest) && self.in_progress(quest)
    }

    /// Follow `quest`, or stop following it if it is the one followed. Only a quest in
    /// progress can be followed. Returns whether it is followed now.
    pub fn toggle_follow(&mut self, quest: &str) -> bool {
        if self.follows(quest) {
            self.followed = None;
        } else if self.in_progress(quest) {
            self.followed = Some(quest.to_string());
        }
        self.follows(quest)
    }

    pub fn objective_done(&self, quest: &str, obj: &str, content: &Content) -> bool {
        let Some(o) = content
            .quests
            .get(quest)
            .and_then(|d| d.objectives.iter().find(|o| o.id == obj))
        else {
            return false;
        };
        self.objective_progress(quest, obj, content) >= o.count
    }

    /// How far an objective has come, out of its `count`. Defeats, talks and visits are
    /// counted as they happen; things to gather are what the bag holds now, so the count
    /// goes up as they are picked up and down if they are sold or used; a flag or a recruit
    /// is all or nothing.
    pub fn objective_progress(&self, quest: &str, obj: &str, content: &Content) -> u32 {
        let Some(o) = content
            .quests
            .get(quest)
            .and_then(|d| d.objectives.iter().find(|o| o.id == obj))
        else {
            return 0;
        };
        let counted = self
            .quests
            .get(quest)
            .and_then(|q| q.progress.get(obj))
            .copied()
            .unwrap_or(0);
        let live = match o.done.split_once(':') {
            Some(("flag", f)) if self.flags.contains(f) => o.count,
            Some(("flags", list)) => {
                list.split('|').filter(|f| self.flags.contains(*f)).count() as u32
            }
            Some(("item", i)) => self.count(i),
            Some(("recruit", c)) if self.member(c).is_some() => o.count,
            _ => 0,
        };
        counted.max(live).min(o.count)
    }

    /// Run a list of action strings; collect requests for the app.
    /// Whether a flag set for a while is due to clear.
    pub fn flags_due(&self) -> bool {
        self.flag_expiry.values().any(|&t| t <= self.time.0)
    }

    /// Clear the flags set for a while whose time is up.
    pub fn expire_flags(&mut self) {
        let now = self.time.0;
        let due: Vec<String> = self
            .flag_expiry
            .iter()
            .filter(|(_, t)| **t <= now)
            .map(|(f, _)| f.clone())
            .collect();
        for f in due {
            self.flag_expiry.remove(&f);
            self.flags.remove(&f);
        }
    }

    pub fn apply_all(&mut self, actions: &[String], content: &Content) -> Vec<Request> {
        let mut out = Vec::new();
        for a in actions {
            match parse_action(a) {
                Ok(action) => {
                    if let Some(r) = self.apply(&action, content) {
                        out.push(r);
                    }
                }
                Err(e) => tracing::error!("skipping invalid action: {e}"),
            }
        }
        // A flag may have just let the hero put on their class's clothes.
        self.wear_class_sprite(content);
        out
    }

    pub fn apply(&mut self, action: &Action, content: &Content) -> Option<Request> {
        match action {
            Action::Set(f) => {
                self.flags.insert(f.clone());
                self.flag_expiry.remove(f);
                self.emit(EventKind::FlagSet(f.clone()));
            }
            Action::SetFor(f, lasting) => {
                let until = match *lasting {
                    Lasting::Hours(h) => self.time.0 + u64::from(h) * 60,
                    Lasting::Days(d) => self.time.dawn_after(u64::from(d)),
                };
                self.flags.insert(f.clone());
                self.flag_expiry.insert(f.clone(), until);
                self.emit(EventKind::FlagSet(f.clone()));
            }
            Action::Clear(f) => {
                self.flags.remove(f);
                self.flag_expiry.remove(f);
            }
            Action::Give(i, n) => {
                self.receive_item(i, *n, content);
                self.emit(EventKind::ItemGained(i.clone()));
            }
            Action::Take(i, n) => {
                if self.take_item(i, *n) {
                    self.say(trf(
                        "Handed over {item}.",
                        &[("item", &content.item(i).name)],
                    ));
                }
            }
            Action::Gold(n) => {
                if *n >= 0 {
                    self.receive_gold(*n as u32);
                } else {
                    self.gold = self.gold.saturating_sub(n.unsigned_abs() as u32);
                }
            }
            Action::Xp(n) => self.award_xp(u64::from(*n), content),
            Action::QuestStart(q) => self.start_quest(q, content),
            Action::QuestDone(q) => self.complete_quest(q, content),
            Action::QuestFail(q) => {
                if self.quest_phase(q) == QuestPhase::Active {
                    self.quests.entry(q.clone()).or_default().phase = Some(QuestPhase::Failed);
                    let def = &content.quests[q];
                    let line = trf("Quest failed: {quest}", &[("quest", &def.title)]);
                    self.say_quest(line, def.is_main());
                    self.emit(EventKind::QuestFailed(q.clone()));
                }
            }
            Action::ObjectiveDone(q, o) => {
                let need = content.quests[q]
                    .objectives
                    .iter()
                    .find(|x| x.id == *o)
                    .map(|x| x.count)
                    .unwrap_or(1);
                self.quests
                    .entry(q.clone())
                    .or_default()
                    .progress
                    .insert(o.clone(), need);
            }
            Action::Recruit(id) => self.recruit(id, content),
            Action::Leave(id) => {
                if let Some(pos) = self.party.iter().position(|c| c.id == *id) {
                    let c = self.party.remove(pos);
                    self.active.retain(|a| a != id);
                    self.say(trf("{name} left the party.", &[("name", &c.name)]));
                    self.emit(EventKind::CompanionLeft(id.clone()));
                }
            }
            Action::Shop(s) => return Some(Request::Shop(s.clone())),
            Action::Inn(p) => return Some(Request::Inn(*p)),
            Action::Chapel(p) => return Some(Request::Chapel(*p)),
            Action::Heal => {
                self.restore_all(content);
                self.say(tr("Everyone is rested and whole again."));
            }
            Action::Battle {
                enemies,
                win_flag,
                backdrop,
            } => {
                return Some(Request::Battle {
                    enemies: enemies.clone(),
                    win_flag: win_flag.clone(),
                    backdrop: backdrop.clone(),
                });
            }
            Action::Rune(r) => {
                if self.runes.insert(r.clone()) {
                    let rune = content.rune(r).expect("validated rune");
                    self.say(trf(
                        "You learned the rune {rune} ({meaning}).",
                        &[("rune", &rune.name), ("meaning", &rune.meaning)],
                    ));
                    self.emit(EventKind::RuneDiscovered(r.clone()));
                }
            }
            Action::Codex(l) => {
                if self.lore.insert(l.clone()) {
                    self.say(trf(
                        "Codex updated: {title}.",
                        &[("title", &content.lore[l].title)],
                    ));
                }
            }
            Action::Warp(m, x, y) => return Some(Request::Warp(m.clone(), *x, *y)),
            Action::Respawn(m, x, y) => self.last_inn = (m.clone(), *x, *y),
            Action::Raise(percent) => {
                let mut speaks = true;
                for who in self.active.clone() {
                    speaks &= !self.raise(&who, f64::from(*percent) / 100.0, speaks, content);
                }
            }
            Action::RespawnHere => self.last_inn = (self.map.clone(), self.x, self.y),
            Action::Scene(s) => return Some(Request::Scene(s.clone())),
            Action::Reputation(n) => self.world.reputation += n,
            Action::Trust(npc, d) => self.world.adjust_trust(npc, *d),
            Action::Standing(f, d) => self.world.adjust_standing(f, *d),
            Action::EndEvent(e) => self.world.events.retain(|a| a.id != *e),
            Action::Remember(npc, what) => {
                let minute = self.time.0;
                let map = self.map.clone();
                self.world.remember_player(npc, what, minute, &map);
            }
            Action::EndChapter(n) => {
                // Ending the same chapter twice (a replayed scene) does nothing.
                if *n == self.chapter {
                    self.chapter += 1;
                    return Some(Request::EndChapter(*n));
                }
                if *n > self.chapter {
                    tracing::warn!("end_chapter:{n} while playing chapter {}", self.chapter);
                }
            }
            Action::Wake(h) => self.time.wake(u64::from(*h)),
            Action::Hour(h) => self.time.pass_to_hour(u64::from(*h)),
            Action::Wait(p) => {
                if let Some(p) = crate::game::DayPhase::from_label(p) {
                    self.time.wait_for(p);
                }
            }
            Action::Create(what) => return Some(Request::Create(what.clone())),
            Action::Appear(npc, x, y) => return Some(Request::Appear(npc.clone(), (*x, *y))),
            Action::Walk(npc, to) => return Some(Request::Walk(npc.clone(), *to)),
            Action::Turn(npc, dir) => return Some(Request::Turn(npc.clone(), *dir)),
        }
        None
    }

    pub fn award_xp(&mut self, total: u64, content: &Content) {
        // Every living active member earns the full amount, so a small party is not punished
        // and new companions catch up.
        let ids: Vec<String> = self.active.clone();
        let living: Vec<String> = ids
            .into_iter()
            .filter(|id| self.member(id).is_some_and(|c| c.alive()))
            .collect();
        if living.is_empty() {
            return;
        }
        let each = total;
        let mut rng = self.rng.clone();
        let mut lines = Vec::new();
        for id in &living {
            let Some(c) = self.party.iter_mut().find(|c| &c.id == id) else {
                continue;
            };
            for up in c.gain_xp(each, content, &mut rng) {
                lines.push(trf(
                    "{name} reached level {level}!",
                    &[("name", &c.name), ("level", &up.level.to_string())],
                ));
                for s in &up.skills {
                    lines.push(trf(
                        "{name} learned {skill}.",
                        &[("name", &c.name), ("skill", &content.skill(s).name)],
                    ));
                }
            }
        }
        self.rng = rng;
        for l in lines {
            self.say(l);
        }
    }

    pub fn start_quest(&mut self, q: &str, content: &Content) {
        let again = content.quests[q].repeatable
            && matches!(
                self.quest_phase(q),
                QuestPhase::Done | QuestPhase::Failed | QuestPhase::Expired
            );
        if again || matches!(self.quest_phase(q), QuestPhase::Available) {
            let started = self.time.0;
            let st = self.quests.entry(q.to_string()).or_default();
            st.phase = Some(QuestPhase::Active);
            st.started = started;
            st.progress.clear();
            let def = &content.quests[q];
            let title = [("quest", def.title.as_str())];
            let line = if def.is_main() {
                trf("New main quest: {quest}", &title)
            } else {
                trf("New side quest: {quest}", &title)
            };
            self.say_quest(line, def.is_main());
            self.emit(EventKind::QuestStarted(q.to_string()));
        }
    }

    /// Start the quests that start by themselves and whose time has come. One that was started
    /// before, whatever became of it, does not start again. Whether any did.
    pub fn start_due_quests(&mut self, content: &Content) -> bool {
        let due: Vec<&String> = content
            .quests
            .values()
            .filter(|q| {
                !q.starts_when.is_empty()
                    && self.quest_phase(&q.id) == QuestPhase::Available
                    && !content.quest_parked(&q.id)
                    && self.check_all(&q.starts_when, content)
            })
            .map(|q| &q.id)
            .collect();
        for q in &due {
            self.start_quest(q, content);
        }
        !due.is_empty()
    }

    pub fn complete_quest(&mut self, q: &str, content: &Content) {
        if matches!(self.quest_phase(q), QuestPhase::Done) {
            return;
        }
        let def = content.quests[q].clone();
        self.quests.entry(q.to_string()).or_default().phase = Some(QuestPhase::Done);
        let title = [("quest", def.title.as_str())];
        let line = if def.is_main() {
            trf("Main quest complete: {quest}", &title)
        } else {
            trf("Side quest complete: {quest}", &title)
        };
        self.say_quest(line, def.is_main());
        if def.reward.gold > 0 {
            self.receive_gold(def.reward.gold);
        }
        for (i, n) in counted(&def.reward.items) {
            self.receive_item(i, n, content);
        }
        if def.reward.xp > 0 {
            self.say(trf(
                "The party gains {xp} experience.",
                &[("xp", &def.reward.xp.to_string())],
            ));
            self.award_xp(u64::from(def.reward.xp), content);
        }
        let actions = def.reward.actions.clone();
        self.apply_all(&actions, content);
        self.emit(EventKind::QuestCompleted(q.to_string()));
    }

    pub fn recruit(&mut self, id: &str, content: &Content) {
        if self.member(id).is_some() {
            return;
        }
        let def = &content.companions[id];
        let class = content.class(&def.class).expect("validated class");
        let mut c = Character::new(id, &def.name, class, &def.sprite, def.stats, content);
        c.equipment = Default::default();
        for g in &def.gear {
            if let Some(slot) = content.items.get(g).and_then(|i| i.slot) {
                c.equipment.set(slot, Some(g.clone()));
            }
        }
        // Bring them up to their starting level with average growth.
        let mut rng = Rng::derive(self.seed, &format!("recruit:{id}"));
        let target = content.formulas.xp_for_level(def.level);
        c.gain_xp(target, content, &mut rng);
        c.restore(content);
        let name = c.name.clone();
        self.party.push(c);
        if self.active.len() < PARTY_SIZE {
            self.active.push(id.to_string());
            self.say(trf("{name} joined the party!", &[("name", &name)]));
        } else if let Some(at) = self.gives_way(id, content) {
            let out = std::mem::replace(&mut self.active[at], id.to_string());
            self.say(trf("{name} joined the party!", &[("name", &name)]));
            let out = self.member(&out).map_or(out.clone(), |c| c.name.clone());
            self.say(trf("{name} moves to the reserve.", &[("name", &out)]));
        } else {
            self.say(trf(
                "{name} joined you and waits in reserve. Change the formation from the Party menu.",
                &[("name", &name)],
            ));
        }
        self.emit(EventKind::CompanionJoined(id.to_string()));
    }

    /// Record kills and quest progress after a won battle.
    pub fn record_defeat(&mut self, enemy: &str, map: &str, content: &Content) {
        let e = self.bestiary.entry(enemy.to_string()).or_default();
        e.defeated += 1;
        e.regions.insert(map.to_string());
        let count = e.defeated;
        if content.enemies.get(enemy).is_some_and(|d| d.boss) {
            self.emit(EventKind::BossDefeated(enemy.to_string()));
        } else {
            self.emit(EventKind::EnemyDefeated {
                enemy: enemy.to_string(),
                count,
            });
        }
        let target = format!("defeat:{enemy}");
        let active: Vec<String> = self
            .quests
            .iter()
            .filter(|(k, s)| s.phase == Some(QuestPhase::Active) && !content.quest_parked(k))
            .map(|(k, _)| k.clone())
            .collect();
        for q in active {
            for o in &content.quests[&q].objectives {
                if o.done == target {
                    let p = self
                        .quests
                        .get_mut(&q)
                        .unwrap()
                        .progress
                        .entry(o.id.clone())
                        .or_insert(0);
                    if *p < o.count {
                        *p += 1;
                        let line = format!(
                            "{}: {} ({}/{})",
                            content.quests[&q].title, o.text, *p, o.count
                        );
                        self.say(line);
                    }
                }
            }
        }
    }

    /// Mark talk/visit objectives.
    pub fn note(&mut self, kind: &str, id: &str, content: &Content) {
        let target = format!("{kind}:{id}");
        let active: Vec<String> = self
            .quests
            .iter()
            .filter(|(k, s)| s.phase == Some(QuestPhase::Active) && !content.quest_parked(k))
            .map(|(k, _)| k.clone())
            .collect();
        for q in active {
            for o in &content.quests[&q].objectives {
                if o.done == target {
                    self.quests
                        .get_mut(&q)
                        .unwrap()
                        .progress
                        .insert(o.id.clone(), o.count);
                }
            }
        }
    }

    /// Quests whose required objectives are all met (the giver still has to be told).
    pub fn quest_ready(&self, q: &str, content: &Content) -> bool {
        self.quest_phase(q) == QuestPhase::Active
            && content.quests[q]
                .objectives
                .iter()
                .filter(|o| !o.optional)
                .all(|o| self.objective_done(q, &o.id, content))
    }

    /// Fail or expire quests whose conditions say so. Called after each event batch.
    pub fn update_quests(&mut self, content: &Content) {
        let ids: Vec<String> = self.quests.keys().cloned().collect();
        for q in ids {
            // One whose giver is parked waits as it is, out of sight.
            if self.quest_phase(&q) != QuestPhase::Active || content.quest_parked(&q) {
                continue;
            }
            let def = &content.quests[&q];
            if !def.fail_when.is_empty() && def.fail_when.iter().any(|c| self.check(c, content)) {
                self.quests.get_mut(&q).unwrap().phase = Some(QuestPhase::Failed);
                let line = trf("Quest failed: {quest}", &[("quest", &def.title)]);
                self.say_quest(line, def.is_main());
                self.emit(EventKind::QuestFailed(q.clone()));
                continue;
            }
            if def.deadline_days > 0 {
                let started = self.quests[&q].started;
                if self.time.0
                    > started + u64::from(def.deadline_days) * super::time::MINUTES_PER_DAY
                {
                    self.quests.get_mut(&q).unwrap().phase = Some(QuestPhase::Expired);
                    let line = trf("Quest expired: {quest}", &[("quest", &def.title)]);
                    self.say_quest(line, def.is_main());
                    self.emit(EventKind::QuestFailed(q.clone()));
                }
            }
        }
    }

    pub fn party_alive(&self) -> bool {
        self.active_members().iter().any(|c| c.alive())
    }

    /// Bonus stats from the chosen background are folded into base stats at creation.
    pub fn hero_base(class_base: Stats, background: Stats, extra: Stats) -> Stats {
        class_base + background + extra
    }
}
