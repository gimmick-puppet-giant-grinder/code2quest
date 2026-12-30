//! Walking around: steps with a short animation, talking, opening chests, reading signs,
//! finding secret walls, map triggers, warps and random encounters.

use super::coffin::scene_waits;
use super::kit::cap;
use super::{App, Card, CardKind, Flow, Mode, Walk, menu, talk::Talk};
use crate::field::{Bump, Step, found_flag, secret_flag, touched_flag};
use crate::game::party::not_now;
use crate::game::{Dir, Note};
use crate::input::{Act, Keymap, display};
use crate::key::{KeyEvent, KeyEventKind};
use crate::lang::{tr, trf};

/// The walking direction of an action, if it is one.
pub fn dir_of(act: Option<Act>) -> Option<Dir> {
    match act {
        Some(Act::Up) => Some(Dir::Up),
        Some(Act::Down) => Some(Dir::Down),
        Some(Act::Left) => Some(Dir::Left),
        Some(Act::Right) => Some(Dir::Right),
        _ => None,
    }
}

pub fn key(app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
    if app.session.is_none() {
        return Flow::Close;
    }
    let dir = dir_of(act);
    // The held key drives walking; its repeats would only queue steps that outlast the key.
    if dir.is_some() && key.kind == KeyEventKind::Repeat {
        return Flow::Stay;
    }
    let s = app.session.as_mut().unwrap();
    // A coffin or a chest is opening: nobody goes anywhere.
    if s.rising.is_some() || s.lid.is_some() {
        return Flow::Stay;
    }
    let walking = s.walk.is_some();
    if dir.is_some() {
        // During a step the last direction pressed waits for its end, let go or not.
        s.queued = dir;
        if !walking {
            choose(app);
        }
        return Flow::Stay;
    }
    if walking {
        if key.kind != KeyEventKind::Repeat && act.is_some_and(commands) {
            s.command = act;
        }
        return Flow::Stay;
    }
    command(app, act);
    Flow::Stay
}

/// Whether an action does something on the map besides walking.
fn commands(act: Act) -> bool {
    matches!(
        act,
        Act::Confirm
            | Act::Cancel
            | Act::Menu
            | Act::Inventory
            | Act::Character
            | Act::Party
            | Act::Map
            | Act::Journal
            | Act::Codex
            | Act::Bestiary
            | Act::Save
            | Act::Help
            | Act::Panel
            | Act::Minimap
    )
}

/// Do what a key other than a direction asks for, with the hero standing still.
fn command(app: &mut App, act: Option<Act>) {
    // Enter or Esc takes a place's banner away, and does only that.
    if matches!(act, Some(Act::Confirm | Act::Cancel)) {
        let s = app.session.as_mut().unwrap();
        if s.banner.take().is_some() {
            return;
        }
    }
    let page = match act {
        Some(Act::Confirm) => {
            interact(app);
            return;
        }
        Some(Act::Menu | Act::Cancel) => {
            let m = menu::Menu::main(app);
            app.queue.push(Mode::Menu(Box::new(m)));
            return;
        }
        Some(Act::Inventory) => Some(menu::Page::Items),
        Some(Act::Character) => Some(menu::Page::Status),
        Some(Act::Party) => Some(menu::Page::Formation),
        Some(Act::Map) => Some(menu::Page::Map),
        Some(Act::Journal) => Some(menu::Page::Quests),
        Some(Act::Codex) => Some(menu::Page::Codex),
        Some(Act::Bestiary) => Some(menu::Page::Bestiary),
        Some(Act::Save) => Some(menu::Page::Save),
        Some(Act::Help) => {
            app.queue.push(Mode::Card(help_card(app)));
            return;
        }
        // Kept for the next game too, like any setting.
        Some(Act::Panel) => {
            let mut s = app.ctx.settings.clone();
            s.panel = !s.panel;
            app.set_settings(s);
            return;
        }
        // Nothing to open where it is not: in a room seen whole, on a small screen, under
        // the name of a place.
        Some(Act::Minimap) => {
            if !app.minimap_here.get() {
                return;
            }
            let mut s = app.ctx.settings.clone();
            s.minimap = !s.minimap;
            app.set_settings(s);
            return;
        }
        _ => None,
    };
    if let Some(p) = page {
        app.queue
            .push(Mode::Menu(Box::new(menu::Menu::open(app, p))));
    }
}

/// The keys that walk, in the order a set of them is named.
pub(super) const DIRS: [Act; 4] = [Act::Up, Act::Left, Act::Down, Act::Right];

/// The keys that walk, as the player reads them: "Arrows or WASD" with the default keys.
/// Each set of four keys in the same place of up, left, down and right is one name; with no
/// such set, the first key of each direction.
pub fn walk_keys(k: &Keymap) -> String {
    let mut sets = Vec::new();
    for i in 0..crate::input::MAX_KEYS {
        let Some(set) = DIRS
            .iter()
            .map(|a| k.keys(*a).get(i).map(String::as_str))
            .collect::<Option<Vec<&str>>>()
        else {
            continue;
        };
        sets.push(if set == ["up", "left", "down", "right"] {
            tr("Arrows").to_string()
        } else if set
            .iter()
            .all(|n| n.chars().all(|c| c.is_ascii_lowercase()) && n.len() == 1)
        {
            set.concat().to_uppercase()
        } else {
            set.iter().map(|n| display(n)).collect::<Vec<_>>().join(" ")
        });
    }
    if sets.is_empty() {
        return DIRS.map(|a| k.label(a)).join(" ");
    }
    sets.join(&format!(" {} ", tr("or")))
}

pub fn help_card(app: &App) -> Card {
    let k = &app.ctx.keys;
    let key = |a: Act| cap(&k.label(a));
    Card::new(
        CardKind::Help,
        tr("Keys"),
        key_rows(vec![
            (walk_keys(k), tr("walk")),
            (key(Act::Confirm), tr("talk, open, confirm")),
            (key(Act::Cancel), tr("back")),
            (key(Act::Menu), tr("menu")),
            (key(Act::Inventory), tr("items")),
            (key(Act::Character), tr("status")),
            (key(Act::Party), tr("formation")),
            (key(Act::Map), tr("large map")),
            (key(Act::Journal), tr("quests")),
            (key(Act::Codex), tr("codex")),
            (key(Act::Bestiary), tr("bestiary")),
            (key(Act::Save), tr("save")),
            (key(Act::Hasten), tr("hold to hurry, with an hourglass")),
            (key(Act::Panel), tr("show or hide the panel")),
            (key(Act::Minimap), tr("open or close the map")),
            ("Ctrl+C".into(), tr("save and quit")),
        ]),
    )
}

/// Keys and what they do, in two columns, every row as wide as the widest: a card centres
/// each line, and rows of one width keep the columns lined up.
fn key_rows(rows: Vec<(String, &str)>) -> Vec<String> {
    let keys = rows
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    let lines: Vec<String> = rows
        .iter()
        .map(|(k, what)| format!("{k:<keys$}  {what}"))
        .collect();
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    lines.into_iter().map(|l| format!("{l:<width$}")).collect()
}

/// Take the way the keys ask for: the direction pressed last, then the ones still down from
/// the newest to the oldest. The first that is open is taken at once; with none open the hero
/// turns to the first of them, and hears what it has to tell (`Field::bump`).
fn choose(app: &mut App) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let held = app.held.iter().rev().filter_map(|a| dir_of(Some(*a)));
    let asked = s.queued.take().into_iter();
    let mut turn = None;
    for d in asked.chain(held.filter(|d| !s.spent.contains(d))) {
        let step = s.field.step(&s.g, d, content);
        // A key down since the map before does not lead back there.
        let to = match &step {
            Step::Warp(m, ..) | Step::Exit(m, ..) => Some(m),
            Step::WarpRefused(why) => Some(&why.to),
            Step::Moved | Step::Blocked => None,
        };
        if to.is_some_and(|m| *m == s.left) && s.carried.contains(&d) {
            continue;
        }
        if matches!(step, Step::Blocked) {
            turn = turn.or(Some(d));
            continue;
        }
        s.g.facing = d;
        let down = |who: &String| s.g.down(who).then(|| s.g.member(who)).flatten();
        match step {
            // Said by someone in the coffin: the narrator says why instead.
            Step::WarpRefused(why) if why.speaker.as_ref().and_then(down).is_some() => {
                let name = why.speaker.as_ref().and_then(down).map(|c| c.name.clone());
                spend(app);
                app.show_lines(name.iter().map(|n| not_now(n)).collect());
            }
            Step::Blocked => {}
            Step::Moved => start_walk(s, d, None),
            Step::Warp(m, x, y) => {
                start_walk(s, d, Some((m, x, y)));
                let here = (s.g.x, s.g.y);
                let seen = s.field.seen_leaving(here, d, content);
                if let Some(w) = s.walk.as_mut().filter(|_| seen && app.ctx.settings.effects) {
                    w.door = super::DOOR_FRAMES;
                }
            }
            Step::Exit(m, x, y) => app.walk_to(&m, x, y),
            Step::WarpRefused(why) => {
                spend(app);
                match why.speaker {
                    Some(who) => {
                        let t = Talk::said_by(app, &who, why.text);
                        app.queue.push(Mode::Talk(Box::new(t)));
                    }
                    None => app.show_lines(vec![why.text]),
                }
            }
        }
        return;
    }
    if let Some(d) = turn {
        s.g.facing = d;
        let (dx, dy) = d.delta();
        // A key down since the map before did not mean to try it.
        let told = (!s.carried.contains(&d))
            .then(|| s.field.bump(&s.g, s.g.x + dx, s.g.y + dy, content))
            .flatten();
        if told.is_some() {
            spend(app);
        }
        match told {
            Some(Bump::Sign(sign)) => read_sign(app, &sign),
            Some(Bump::Shut(why)) => app.show_lines(vec![why]),
            None => {}
        }
    }
}

/// Walking has opened a scene or a message: the directions down now count no more until they
/// are let go, or it would open again as soon as it closes.
fn spend(app: &mut App) {
    let held: Vec<Dir> = app.held.iter().filter_map(|a| dir_of(Some(*a))).collect();
    if let Some(s) = app.session.as_mut() {
        s.spent = held;
    }
}

fn start_walk(s: &mut super::Session, dir: Dir, then: Option<(String, i32, i32)>) {
    let (dx, dy) = dir.delta();
    super::follow::advance(s, (s.g.x, s.g.y));
    s.walk = Some(Walk {
        from: (s.g.x, s.g.y),
        frame: 0,
        door: 0,
        then,
    });
    s.g.x += dx;
    s.g.y += dy;
    s.g.steps += 1;
}

pub fn tick(app: &mut App) -> Flow {
    if super::coffin::tick(app) {
        return Flow::Stay;
    }
    let dark = app.darkness().is_some();
    let content = &app.ctx.content;
    let Some(s) = app.session.as_mut() else {
        return Flow::Close;
    };
    s.run_clock(content);
    if !s.reading.is_empty() {
        s.g.flags.extend(s.reading.drain(..));
        s.field.refresh(&s.g, content);
    }
    // The banner counts its time once the scene is out of black.
    if let Some(b) = s.banner.as_mut()
        && !dark
    {
        b.age += 1;
        if b.age >= super::banner::BANNER_FRAMES {
            s.banner = None;
        }
    }
    let player = s.player_tiles();
    s.field.tick_npcs(&mut s.ui_rng, &player, content);
    let night = s.g.time.phase() == crate::game::DayPhase::Night;
    s.field
        .tick_animals(&mut s.ui_rng, &player, (s.g.x, s.g.y), night, content);
    if let Some(lid) = s.lid.as_mut() {
        lid.age += 1;
        if lid.shuts {
            if lid.age == LID_UP {
                leave_gold(app);
            } else if lid.age > 2 * LID_UP {
                s.lid = None;
            }
            return Flow::Stay;
        }
        if lid.age >= LID_UP {
            let id = s.lid.take().map(|l| l.chest);
            if let Some(c) = (s.field.chests.iter().find(|c| Some(&c.id) == id.as_ref())).cloned() {
                open_chest(app, &c);
            }
        }
        return Flow::Stay;
    }
    let frames = s.step_frames();
    if let Some(w) = s.walk.as_mut() {
        w.frame += 1;
        if w.frame < frames + w.door {
            return Flow::Stay;
        }
        let (then, from) = (w.then.take(), w.from);
        s.walk = None;
        after_step(app, then, from);
        if opened(app) {
            return Flow::Stay;
        }
        // What was pressed during the step comes before another one.
        let s = app.session.as_mut().unwrap();
        if let Some(act) = s.command.take() {
            if let Some(d) = s.queued
                && matches!(s.field.step(&s.g, d, &app.ctx.content), Step::Blocked)
            {
                s.g.facing = d;
            }
            command(app, Some(act));
            if opened(app) {
                return Flow::Stay;
            }
        }
    }
    // A chapter waits for the hero to stand still to open.
    if !app.chapter_due() {
        choose(app);
    }
    Flow::Stay
}

/// Whether something has just opened over the map or a chest on it, or the map is going dark:
/// what was pressed during the step is then forgotten.
fn opened(app: &mut App) -> bool {
    let lid = app.session.as_ref().is_some_and(|s| s.lid.is_some());
    let opened = lid || !app.queue.is_empty() || app.closing();
    if opened && let Some(s) = app.session.as_mut() {
        s.queued = None;
        s.command = None;
    }
    opened
}

/// The step from `from` ended.
fn after_step(app: &mut App, then: Option<(String, i32, i32)>, from: (i32, i32)) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    s.g.mend_walking(content);
    if let Some((m, x, y)) = then {
        app.walk_to(&m, x, y);
        return;
    }
    // A patch set kept only while the party stood on it goes once they step off; a tent
    // moves once it is out of sight.
    if s.field.sets_held(&s.g, content) {
        s.field.refresh(&s.g, content);
    } else {
        s.field.move_tents(&s.g, content);
    }
    // Map triggers.
    let map = s.field.map_id.clone();
    let here = (s.g.x, s.g.y);
    let trig = content
        .map(&map)
        .def
        .triggers
        .iter()
        .find(|t| {
            !t.on_arrive
                && t.at.contains(&here)
                && (t.repeat || !s.g.flags.contains(&trigger_flag(&map, &t.id)))
                && s.g.check_all(&t.when, content)
        })
        .cloned();
    // Someone who speaks in it is in the coffin. What happens once lets the party by and
    // waits for them; anything else keeps it off the cell.
    let waits = trig
        .as_ref()
        .and_then(|t| Some((t.repeat, scene_waits(&s.g, content, &t.scene)?)));
    let trig = match waits {
        Some((true, line)) => {
            (s.g.x, s.g.y) = from;
            super::follow::regroup(s);
            s.field.refresh(&s.g, content);
            spend(app);
            app.show_lines(vec![line]);
            return;
        }
        Some((false, _)) => None,
        None => trig,
    };
    if let Some(t) = trig {
        // Left in the middle, the game goes back to the step before.
        let before = (t.save_before || content.scene_walks(&t.scene)).then(|| {
            let mut was = s.g.clone();
            (was.x, was.y) = from;
            was.steps = was.steps.saturating_sub(1);
            was
        });
        if !t.repeat {
            s.g.flags.insert(trigger_flag(&map, &t.id));
        }
        spend(app);
        app.open_talk(|app| {
            Some(match before {
                Some(was) => Talk::scene_from(app, &t.scene, was),
                None => Talk::scene(app, &t.scene),
            })
        });
        return;
    }
    let s = app.session.as_mut().unwrap();
    if let Some(enemies) = s.field.roll_encounter(&mut s.g, content) {
        app.fight(enemies, None, None);
        // The scene before the very first battle; a battle by itself leaves the keys alone.
        if matches!(app.queue.last(), Some(Mode::Talk(_))) {
            spend(app);
        }
        return;
    }
    app.autosave(false);
}

/// The party has come onto its cell through a passage, or its game has just been opened here
/// (`loaded`): a scene that waits for it starts before anything of the map is seen.
pub fn arrived(app: &mut App, loaded: bool) {
    let content = &app.ctx.content;
    let Some(s) = app.session.as_mut() else {
        return;
    };
    let map = s.field.map_id.clone();
    let here = (s.g.x, s.g.y);
    let trig = content.map(&map).def.triggers.iter().find(|t| {
        t.on_arrive
            && (loaded || t.at.contains(&here))
            && (t.repeat || !s.g.flags.contains(&trigger_flag(&map, &t.id)))
            && s.g.check_all(&t.when, content)
            && scene_waits(&s.g, content, &t.scene).is_none()
    });
    let Some(t) = trig.cloned() else {
        return;
    };
    // Left in the middle, the game opens with the scene again.
    let before = (t.save_before || content.scene_walks(&t.scene)).then(|| s.g.clone());
    if !t.repeat {
        s.g.flags.insert(trigger_flag(&map, &t.id));
    }
    spend(app);
    app.open_talk(|app| {
        let mut talk = match before {
            Some(was) => Talk::scene_from(app, &t.scene, was),
            None => Talk::scene(app, &t.scene),
        };
        if loaded {
            talk.open_at_once(app);
        } else {
            talk.open_in_the_dark(app);
        }
        Some(talk)
    });
}

/// The furniture at a cell is being read: it shows it (`Field::touches`) once the words are
/// closed.
fn touch(app: &mut App, at: (i32, i32)) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let cells = s.field.touches(at, content);
    let flags = cells.iter().map(|c| touched_flag(&s.field.map_id, *c));
    s.reading = flags.filter(|f| !s.g.flags.contains(f)).collect();
}

/// Read a sign: something to examine plays its scene while its condition holds, and is
/// otherwise read like any sign (or, with nothing written, gives no answer at all).
fn read_sign(app: &mut App, sign: &crate::content::Sign) {
    touch(app, sign.at);
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let flag = touched_flag(&s.field.map_id, sign.at);
    if !sign.again.is_empty() && s.g.flags.contains(&flag) {
        app.show_lines(sign.again.clone());
        return;
    }
    let scene = sign
        .scene
        .clone()
        .filter(|_| s.g.check_all(&sign.when, content));
    if let Some(line) = scene.as_ref().and_then(|id| scene_waits(&s.g, content, id)) {
        app.show_lines(vec![line]);
        return;
    }
    let before = sign.save_before.then(|| s.g.clone());
    match scene {
        Some(id) => {
            app.open_talk(|app| {
                Some(match before {
                    Some(was) => Talk::scene_from(app, &id, was),
                    None => Talk::scene(app, &id),
                })
            });
        }
        None => app.show_lines(sign.text.clone()),
    }
}

/// Break a crate or barrel: it says so, gives what it held (or says it held nothing, or
/// plays its scene instead) and only its pieces are left, for good.
fn break_open(app: &mut App, chest: &crate::field::FieldChest) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    if let Some(line) = chest
        .scene
        .as_ref()
        .and_then(|id| scene_waits(&s.g, content, id))
    {
        app.show_lines(vec![line]);
        return;
    }
    let mut lines = vec![Note::Line(match chest.breaks {
        Some(crate::content::Breaks::Barrel) => tr("The barrel breaks.").to_string(),
        _ => tr("The crate breaks.").to_string(),
    })];
    let empty = chest.item.is_none() && chest.gold == 0;
    if empty && chest.scene.is_none() {
        lines.push(Note::Line(tr("There's nothing inside.").into()));
    }
    let mut reqs =
        s.g.open_chest(&chest.id, chest.held(), chest.gold, content)
            .unwrap_or_default();
    s.field.chests.retain(|c| c.id != chest.id);
    s.field.pieces.extend(chest.breaks.map(|b| (chest.at, b)));
    s.g.update_quests(content);
    lines.extend(s.take_notes());
    reqs.extend(chest.scene.clone().map(crate::game::Request::Scene));
    app.run_requests(reqs);
    app.show_notes(lines);
}

pub fn trigger_flag(map: &str, id: &str) -> String {
    format!("trigger:{map}:{id}")
}

/// The frames of an open chest's drawing that show its lid on the way up, in order.
pub const LIDS: [&str; 2] = ["lid1", "lid2"];
/// How many frames of the game the lid takes to be up: 0.17 s.
pub const LID_UP: u32 = 5;

/// A chest whose lid is going up. It opens, and gives what it holds, once the lid is up.
#[derive(Clone, Debug)]
pub struct Lid {
    pub chest: String,
    age: u32,
    /// There is gold in it and nothing to carry it in: the lid stays up while that is said,
    /// then goes down again.
    pub shuts: bool,
}

impl Lid {
    /// The frame it is drawn in now.
    pub fn frame(&self) -> &'static str {
        // Each of them for as long, near enough, on the way up as on the way down.
        let at = |age: u32| (age as usize * LIDS.len() / LID_UP as usize).min(LIDS.len() - 1);
        match self.age.checked_sub(LID_UP) {
            Some(0) if self.shuts => "base",
            Some(down) if self.shuts => LIDS[LIDS.len() - 1 - at(down - 1)],
            _ => LIDS[at(self.age)],
        }
    }
}

/// The flag of a chest that is locked only once, set when it has been tried.
pub fn tried_flag(chest: &str) -> String {
    format!("chest_tried:{chest}")
}

/// Whether the drawing of this chest, opened, has the frames of its lid going up.
fn has_lid(app: &App, chest: &crate::field::FieldChest) -> bool {
    super::view::chest_sprite(&app.ctx.content, chest, true)
        .and_then(|name| app.ctx.art.sprite(name))
        .is_some_and(|sp| LIDS.iter().all(|l| sp.frame(l).is_some()))
}

/// Confirm on a chest: what it says while locked or once empty, or else its lid goes up. One with
/// gold the party cannot carry yet is shut again, and is not opened.
fn use_chest(app: &mut App, chest: &crate::field::FieldChest) {
    let s = app.session.as_mut().unwrap();
    if s.g.chests.contains(&chest.id) {
        // What it only told about is still in there.
        if let Some(scene) = chest.scene.clone() {
            app.open_talk(|app| Some(Talk::scene(app, &scene)));
            return;
        }
        let emptied = app.ctx.content.emptied(&s.field.map_id, &chest.id);
        app.show_lines(if !emptied.is_empty() {
            emptied.to_vec()
        } else if chest.held().is_none() && chest.gold == 0 && !chest.text.is_empty() {
            chest.text.clone()
        } else {
            vec![tr("The chest is empty.").into()]
        });
        return;
    }
    let tried = tried_flag(&chest.id);
    let unlocked = chest.blocked_once && s.g.flags.contains(&tried);
    if !chest.blocked.is_empty() && !unlocked {
        if chest.blocked_once {
            s.g.flags.insert(tried);
        }
        app.show_lines(chest.blocked.clone());
        return;
    }
    let shuts = chest.gold > 0 && !s.g.takes_chest_gold(&app.ctx.content);
    if app.ctx.settings.effects && has_lid(app, chest) {
        app.session.as_mut().unwrap().lid = Some(Lid {
            chest: chest.id.clone(),
            age: 0,
            shuts,
        });
    } else if shuts {
        leave_gold(app);
    } else {
        open_chest(app, chest);
    }
}

/// Gold in a chest and nothing to carry it in: the start's `chest_gold` scene says so.
fn leave_gold(app: &mut App) {
    let scene = app.ctx.content.start.chest_gold.clone();
    app.open_talk(|app| Some(Talk::scene(app, &scene)));
}

/// Open a chest: what it says, then what the party finds in it.
fn open_chest(app: &mut App, chest: &crate::field::FieldChest) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let mut lines = Vec::new();
    if chest.scene.is_some() {
        // Its scene tells what is in it.
    } else if chest.text.is_empty() {
        // What glinted was seen already: only what it was is shown.
        if !chest.hidden {
            lines.push(Note::Line(tr("You open the chest.").into()));
        }
        if chest.item.is_none() && chest.gold == 0 {
            lines.push(Note::Line(tr("It's empty.").into()));
        }
    } else {
        lines.extend(chest.text.iter().cloned().map(Note::Line));
    }
    let mut reqs =
        s.g.open_chest(&chest.id, chest.held(), chest.gold, content)
            .unwrap_or_default();
    reqs.extend(chest.scene.clone().map(crate::game::Request::Scene));
    s.g.update_quests(content);
    lines.extend(s.take_notes());
    // Something slipped behind the books: the shelf shows a hand has been there.
    if chest.hidden && chest.look.is_none() {
        touch(app, chest.at);
    }
    app.run_requests(reqs);
    app.show_notes(lines);
}

/// The sign or the chest at a cell, if there is one: read it, or open it.
fn read_or_open(app: &mut App, at: (i32, i32)) -> bool {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    // Signs. The cell an animal started from says nothing once it has walked off: its sign
    // went with it. Nor do the pieces of what was broken.
    let map = content.map(&s.field.map_id);
    let broken = s.field.pieces.iter().any(|(cell, _)| *cell == at);
    if let Some(sign) = (map.def.signs.iter())
        .find(|x| x.at == at && !broken)
        .cloned()
    {
        if !s.field.animals.iter().any(|a| a.start == at) {
            read_sign(app, &sign);
        }
        return true;
    }

    // Chests. Once found, a hidden one is just what it was hidden in, unless it has words
    // for that.
    if let Some(chest) = s
        .field
        .chest_at(at.0, at.1)
        .filter(|c| {
            let silent = c.hidden && content.emptied(&s.field.map_id, &c.id).is_empty();
            !(silent && s.g.chests.contains(&c.id))
        })
        .cloned()
    {
        use_chest(app, &chest);
        return true;
    }
    false
}

/// Confirm on the map: whatever is in front of the party, else what glints under the hero.
fn interact(app: &mut App) {
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();
    let (dx, dy) = s.g.facing.delta();
    let (fx, fy) = (s.g.x + dx, s.g.y + dy);

    // Someone to talk to, also across a shop counter.
    let mut npc = s.field.npc_at(fx, fy);
    if npc.is_none()
        && s.field
            .tile(fx, fy)
            .is_some_and(|t| content.tile(t).counter)
    {
        npc = s.field.npc_at(fx + dx, fy + dy);
    }
    if let Some(i) = npc {
        if s.field.npcs[i].asleep {
            let name = content
                .npcs
                .get(&s.field.npcs[i].npc)
                .map_or("", |d| d.name.as_str());
            app.show_lines(vec![trf("{name} is fast asleep.", &[("name", name)])]);
            return;
        }
        let facing = s.g.facing.opposite();
        s.field.npcs[i].facing = facing;
        s.field.npcs[i].cooldown = 90;
        let id = s.field.npcs[i].npc.clone();
        app.open_talk(|app| Talk::npc(app, &id));
        return;
    }

    // An animal turns to the party for a moment; there may be something to say about it.
    if let Some(i) = s.field.animal_at(fx, fy) {
        let a = &mut s.field.animals[i];
        if a.step_anim == 0 && a.flight.is_none() {
            a.facing = s.g.facing.opposite();
            a.react = crate::field::REACT_FRAMES;
            a.cooldown = a.cooldown.max(30);
        }
        let (id, start) = (&content.tile(a.tile).id, a.start);
        // What is written for an animal goes with it: the sign of the cell it started from.
        let map = content.map(&s.field.map_id);
        if let Some(sign) = map.def.signs.iter().find(|x| x.at == start).cloned() {
            read_sign(app, &sign);
        } else if let Some(lines) = content.examine.get(id) {
            app.show_lines(lines.clone());
        }
        return;
    }

    // A crate or barrel to break comes before any sign on its cell.
    if let Some(chest) = s.field.chest_at(fx, fy).filter(|c| c.breaks.is_some()) {
        let chest = chest.clone();
        break_open(app, &chest);
        return;
    }

    if read_or_open(app, (fx, fy)) {
        return;
    }
    let content = &app.ctx.content;
    let s = app.session.as_mut().unwrap();

    // A lever: pulled, it sets its flag; pushed back, it clears it.
    if let Some(lever) = s.field.lever_at(content, fx, fy) {
        let on = s.g.flags.contains(&lever.flag);
        let mut told = Vec::new();
        let lines = if on && lever.once {
            vec![tr("The lever will not move back.").to_string()]
        } else if !s.g.check_all(&lever.when, content) {
            if lever.blocked.is_empty() {
                vec![tr("The lever will not move.").to_string()]
            } else {
                lever.blocked.clone()
            }
        } else {
            let text = if on { &lever.text_off } else { &lever.text };
            let lines = if !text.is_empty() {
                text.clone()
            } else if on {
                vec![tr("You push the lever back.").to_string()]
            } else {
                vec![tr("You pull the lever.").to_string()]
            };
            if on {
                s.g.flags.remove(&lever.flag);
            } else {
                s.g.flags.insert(lever.flag.clone());
            }
            s.g.update_quests(content);
            s.field.refresh(&s.g, content);
            told = s.take_notes();
            lines
        };
        let lines = lines.into_iter().map(Note::Line).chain(told).collect();
        app.show_notes(lines);
        return;
    }

    // A hidden passage on a drawn map, while it can be found.
    if let Some(secret) = s.field.secret_at(content, fx, fy)
        && s.g.check_all(&secret.when, content)
        && s.g.flags.insert(found_flag(&s.field.map_id, &secret.id))
    {
        let lines = if secret.text.is_empty() {
            vec![
                tr("The cracked stone gives way under your hand.").to_string(),
                tr("A narrow passage opens in the wall!").to_string(),
            ]
        } else {
            secret.text.clone()
        };
        s.g.update_quests(content);
        s.field.refresh(&s.g, content);
        let told = s.take_notes();
        let lines = lines.into_iter().map(Note::Line).chain(told).collect();
        app.show_notes(lines);
        return;
    }

    // A cracked wall on a generated floor.
    if let Some(f) = &s.field.floor
        && f.secret_wall == Some((fx, fy))
    {
        let flag = secret_flag(&s.field.map_id);
        if s.g.flags.insert(flag) {
            s.field.refresh(&s.g, content);
            app.show_lines(vec![
                tr("The cracked stone gives way under your hand.").into(),
                tr("A narrow passage opens in the wall!").into(),
            ]);
            return;
        }
    }

    // Last, what there is to say about this kind of tile, if anything.
    if let Some(lines) = s.field.tile(fx, fy).and_then(|t| content.examined(t)) {
        app.show_lines(lines.clone());
        return;
    }

    // Nothing in front: what glints under the hero is picked up from where they stand.
    let under = (s.g.x, s.g.y);
    if s.field.glints(under, &s.g, content) {
        read_or_open(app, under);
        return;
    }

    // A chair or a stool with nothing of its own does not keep the table behind it from being
    // read.
    let kind = |x: i32, y: i32| s.field.tile(x, y).map(|t| content.tile(t));
    let (bx, by) = (fx + dx, fy + dy);
    if kind(fx, fy).is_some_and(|t| t.is_seat())
        && let Some(table) = kind(bx, by).filter(|t| t.is_table())
    {
        let map = content.map(&s.field.map_id);
        if let Some(sign) = map.def.signs.iter().find(|x| x.at == (bx, by)).cloned() {
            read_sign(app, &sign);
        } else if let Some(lines) = content.examine.get(&table.id) {
            app.show_lines(lines.clone());
        }
    }
}
