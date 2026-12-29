//! The controls, one of the sections of the settings: every action with its keys, changed one
//! key at a time. Nothing counts until Apply, which saves the keys with the settings; Reset
//! brings back the default keys, to apply in turn.
//!
//! A key another action already has is taken from it only after asking: that action gets the
//! key it replaces. An action the game cannot be played without (walking, confirm, back,
//! menu) never loses its last key, so a change that would leave it with none is refused.

use super::kit::{CARD, CARD_HI, EDGE, cap, key_cap, on, style};
use super::options::{TABLE, band, button, hit};
use super::{App, Flow};
use crate::input::{Act, Keymap, MAX_KEYS, display, key_name};
use crate::key::{KeyCode, KeyEvent};
use crate::lang::{tr, trf};
use crate::ui::{GREEN, LEMON, RED, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// Rows: every action, then Reset and, when there is something to apply, Apply.
const ACTS: usize = crate::input::ACTS;
const RESET: usize = ACTS;
const APPLY: usize = ACTS + 1;

/// The narrowest a place for a key gets: Backspace, drawn as a key.
const KEY_MIN: u16 = 12;
/// The narrowest the table gets.
const PANEL_MIN: u16 = 72;

/// What an action does, in the line under the list.
pub fn act_help(a: Act) -> &'static str {
    match a {
        Act::Up => tr("Moves the party north, and up in lists."),
        Act::Down => tr("Moves the party south, and down in lists."),
        Act::Left => tr("Moves the party west, and left in lists."),
        Act::Right => tr("Moves the party east, and right in lists."),
        Act::Confirm => tr("Talks to people, opens doors and chests, and chooses in menus."),
        Act::Cancel => tr("Goes back, or closes what is open. On the map it opens the menu."),
        Act::Menu => tr("Opens the menu with all its pages."),
        Act::Inventory => tr("Opens the menu at the items."),
        Act::Character => tr("Opens the menu at the party's status."),
        Act::Party => tr("Opens the menu at the formation."),
        Act::Map => tr("Opens the menu at the map."),
        Act::Journal => tr("Opens the menu at the quests."),
        Act::Codex => tr("Opens the menu at the codex."),
        Act::Bestiary => tr("Opens the menu at the bestiary."),
        Act::Save => tr("Opens the menu at the saves."),
        Act::Help => tr("Shows every key on one card."),
        Act::Hasten => tr("Held down with an hourglass in the bag, the game runs faster."),
        Act::Panel => {
            tr("Shows or hides the panel beside the map. Hidden, the map takes the whole screen.")
        }
        Act::Minimap => tr("Opens or closes the small map in the corner."),
    }
}

/// What an action does, as its row reads.
pub fn act_label(a: Act) -> &'static str {
    match a {
        Act::Up => tr("Walk up"),
        Act::Down => tr("Walk down"),
        Act::Left => tr("Walk left"),
        Act::Right => tr("Walk right"),
        Act::Confirm => tr("Talk, open, confirm"),
        Act::Cancel => tr("Back"),
        Act::Menu => tr("Menu"),
        Act::Inventory => tr("Items"),
        Act::Character => tr("Status"),
        Act::Party => tr("Formation"),
        Act::Map => tr("Map"),
        Act::Journal => tr("Quests"),
        Act::Codex => tr("Codex"),
        Act::Bestiary => tr("Bestiary"),
        Act::Save => tr("Save"),
        Act::Help => tr("Keys"),
        Act::Hasten => tr("Hold to hurry"),
        Act::Panel => tr("Panel"),
        Act::Minimap => tr("Small map"),
    }
}

/// What the page asks before going on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Leaving with changes: apply them, drop them, or stay.
    Leave,
    /// Whether to bring back the default keys.
    Reset,
    /// Whether to take the key `name` from `other`.
    Take { name: String, other: Act },
}

pub struct Controls {
    /// The keys as changed so far.
    draft: Keymap,
    /// The action whose key is being changed, and which of its keys: one past the last is the
    /// free place for one more.
    act: usize,
    slot: usize,
    /// Waiting for the key to put in the chosen place.
    listening: bool,
    /// What the last change did, and whether it was refused.
    note: Option<(String, bool)>,
    /// What it asks, and the answer under the cursor.
    ask: Option<(Ask, usize)>,
}

impl Controls {
    pub fn new(app: &App) -> Controls {
        Controls {
            draft: app.ctx.keys.clone(),
            act: 0,
            slot: 0,
            listening: false,
            note: None,
            ask: None,
        }
    }

    /// The keys as they would be applied.
    pub fn draft(&self) -> &Keymap {
        &self.draft
    }

    /// Changes not applied yet.
    pub fn changed(&self, app: &App) -> bool {
        self.draft != app.ctx.keys
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_ref().map(|(n, _)| n.as_str())
    }

    pub fn listening(&self) -> bool {
        self.listening
    }

    pub fn ask(&self) -> Option<&Ask> {
        self.ask.as_ref().map(|(a, _)| a)
    }

    pub(super) fn ask_about(&mut self, ask: Ask) {
        // The safe answer is the one under the cursor, but for a swap the player just made.
        let at = match ask {
            Ask::Reset => 1,
            _ => 0,
        };
        self.ask = Some((ask, at));
    }

    /// How many rows there are to choose from: Apply is one only with changes to apply.
    pub(super) fn rows(&self, app: &App) -> usize {
        ACTS + 1 + usize::from(self.changed(app))
    }

    /// The last place on the row: the free one if the action has room for one more key.
    fn last_slot(&self, row: usize) -> usize {
        Act::all()
            .nth(row)
            .map_or(0, |a| self.draft.keys(a).len().min(MAX_KEYS - 1))
    }

    pub(super) fn keep_slot(&mut self, row: Option<usize>) {
        self.slot = self.slot.min(self.last_slot(row.unwrap_or(0)));
    }

    /// A key on row `row` of the table.
    pub(super) fn key(&mut self, app: &mut App, row: usize, act: Option<Act>, key: &KeyEvent) {
        self.act = row;
        if key.code == KeyCode::Delete {
            self.clear();
            return;
        }
        match act {
            Some(Act::Left) => self.slot = self.slot.saturating_sub(1),
            Some(Act::Right) => self.slot = (self.slot + 1).min(self.last_slot(row)),
            Some(Act::Confirm) => match row {
                RESET => self.ask_about(Ask::Reset),
                APPLY => self.apply(app),
                _ => {
                    self.listening = true;
                    self.note = None;
                }
            },
            _ => {}
        }
    }

    pub(super) fn stop_listening(&mut self) {
        self.listening = false;
    }

    /// The key pressed for the chosen place, or Esc to leave it as it was.
    pub(super) fn listen(&mut self, key: &KeyEvent) {
        self.listening = false;
        match key.code {
            KeyCode::Esc => self.note = None,
            code => match key_name(code) {
                Some(name) => self.bind(name),
                None => self.note = Some((tr("That key cannot be used.").into(), true)),
            },
        }
    }

    /// A click on the table: on a key, to change it, or on one of the buttons. The row.
    pub(super) fn pick(&mut self, app: &mut App, what: usize) -> usize {
        let row = what / MAX_KEYS;
        self.act = row;
        match row {
            RESET => self.ask_about(Ask::Reset),
            APPLY if self.changed(app) => self.apply(app),
            APPLY => {}
            _ => {
                self.slot = (what % MAX_KEYS).min(self.last_slot(row));
                self.listening = true;
                self.note = None;
            }
        }
        row
    }

    // ---------------------------------------------------------------- asking

    /// What it asks now, the answers, and the one under the cursor.
    pub(super) fn question(&self) -> Option<(String, Vec<&'static str>, usize)> {
        let (ask, at) = self.ask.as_ref()?;
        let (text, answers) = match ask {
            Ask::Leave => (
                tr("Some keys have changed, and they are not applied yet.").to_string(),
                vec![tr("Apply"), tr("Drop the changes"), tr("Stay here")],
            ),
            Ask::Reset => (
                tr("Bring back the keys the game started with?").to_string(),
                vec![tr("Yes"), tr("No")],
            ),
            Ask::Take { name, other } => {
                let key = cap(&display(name));
                let vars = [("key", key.as_str()), ("other", act_label(*other))];
                let text = if self.replaced().is_some() {
                    trf("{key} is already a key of {other}. Swap them?", &vars)
                } else {
                    trf("{key} is already a key of {other}. Move it here?", &vars)
                };
                (text, vec![tr("Yes"), tr("No")])
            }
        };
        Some((text, answers, *at))
    }

    pub(super) fn turn_answer(&mut self, down: bool) -> Flow {
        let n = self.question().map_or(1, |(_, a, _)| a.len());
        if let Some((_, at)) = &mut self.ask {
            *at = (*at + if down { 1 } else { n - 1 }) % n;
        }
        Flow::Stay
    }

    pub(super) fn chosen_answer(&self) -> Option<usize> {
        self.ask.as_ref().map(|(_, at)| *at)
    }

    /// The answer given, none to go back to the page as it was.
    pub(super) fn answer(&mut self, app: &mut App, answer: Option<usize>) -> Flow {
        let Some((ask, _)) = self.ask.take() else {
            return Flow::Stay;
        };
        match (ask, answer) {
            (Ask::Leave, Some(0)) => {
                self.apply(app);
                return Flow::Close;
            }
            (Ask::Leave, Some(1)) => return Flow::Close,
            (Ask::Reset, Some(0)) => {
                self.draft = app.ctx.default_keys.clone();
                self.slot = 0;
                self.note = Some((
                    tr("The default keys are back. Apply to keep them.").into(),
                    false,
                ));
            }
            (Ask::Take { name, other }, Some(0)) => self.take(name, other),
            _ => {}
        }
        Flow::Stay
    }

    // ---------------------------------------------------------------- the keys

    /// The key now in the chosen place.
    fn replaced(&self) -> Option<&String> {
        self.draft.keys(Act::all().nth(self.act)?).get(self.slot)
    }

    /// Put `name` in the chosen place, asking first if another action has it.
    fn bind(&mut self, name: String) {
        let Some(act) = Act::all().nth(self.act) else {
            return;
        };
        self.note = None;
        match self.draft.owner(&name) {
            Some(own) if own == act => {
                self.note = Some((
                    trf(
                        "{key} is already a key of {action}.",
                        &[("key", &cap(&display(&name))), ("action", act_label(act))],
                    ),
                    false,
                ));
            }
            // With no key to give back, the other action would just lose its own.
            Some(other)
                if self.replaced().is_none()
                    && other.essential()
                    && self.draft.keys(other).len() == 1 =>
            {
                self.note = Some((
                    trf(
                        "{key} is the only key of {other}, which needs one. Put it in place of another key to swap them.",
                        &[("key", &cap(&display(&name))), ("other", act_label(other))],
                    ),
                    true,
                ));
            }
            Some(other) => self.ask_about(Ask::Take { name, other }),
            None => self.put(act, name),
        }
    }

    /// `name` goes from `other` to the chosen place, and the key it replaces, if there is
    /// one, the other way.
    fn take(&mut self, name: String, other: Act) {
        let Some(act) = Act::all().nth(self.act) else {
            return;
        };
        let mut theirs = self.draft.keys(other).to_vec();
        let Some(at) = theirs.iter().position(|k| *k == name) else {
            return;
        };
        let key = cap(&display(&name));
        let vars = [("key", key.as_str()), ("other", act_label(other))];
        let note = match self.replaced().cloned() {
            Some(old) => {
                let old_cap = cap(&display(&old));
                theirs[at] = old;
                trf(
                    "{key} was a key of {other}: {other} takes {old} instead.",
                    &[vars[0], vars[1], ("old", &old_cap)],
                )
            }
            None => {
                theirs.remove(at);
                trf("{key} moved here from {other}.", &vars)
            }
        };
        self.draft.set(other, theirs);
        self.put(act, name);
        self.note = Some((note, false));
    }

    fn put(&mut self, act: Act, name: String) {
        let mut mine = self.draft.keys(act).to_vec();
        if self.slot < mine.len() {
            mine[self.slot] = name;
        } else {
            mine.push(name);
        }
        self.draft.set(act, mine);
    }

    /// Take the chosen key off, unless it is the last key of an action the game needs.
    fn clear(&mut self) {
        let Some(act) = Act::all().nth(self.act) else {
            return;
        };
        let mut mine = self.draft.keys(act).to_vec();
        if self.slot >= mine.len() {
            return;
        }
        if mine.len() == 1 && act.essential() {
            self.note = Some((
                trf(
                    "{action} needs at least one key.",
                    &[("action", act_label(act))],
                ),
                true,
            ));
            return;
        }
        mine.remove(self.slot);
        self.draft.set(act, mine);
        self.note = None;
    }

    fn apply(&mut self, app: &mut App) {
        let mut s = app.ctx.settings.clone();
        s.keys = self.draft.changes(&app.ctx.default_keys);
        app.set_settings(s);
        self.note = Some((tr("Keys saved.").into(), false));
    }

    // ---------------------------------------------------------------- drawing

    /// The table, what the chosen row does or the last change did, and the two buttons, which
    /// are always there: where the table does not fit, it scrolls. `focused`: a click works.
    pub(super) fn draw(
        &self,
        app: &App,
        buf: &mut Buffer,
        area: Rect,
        cursor: Option<usize>,
        focused: bool,
    ) {
        let label_w = Act::all()
            .map(|a| act_label(a).chars().count())
            .max()
            .unwrap_or(0) as u16;
        // Room for the longest key name (Backspace) and for the words shown in a place.
        let slot_w = [tr("press a key"), tr("add"), "Backspace"]
            .iter()
            .map(|t| t.chars().count() as u16 + 3)
            .max()
            .unwrap_or(0)
            .max(KEY_MIN);
        let want = 2 + label_w + 4 + slot_w * MAX_KEYS as u16;
        let w = want.max(PANEL_MIN).min(area.width);
        let r = Rect::new(area.x, area.y, w, area.height);
        // In a narrow window the places draw closer, so every key of an action still shows.
        let gap = if want > r.width { 2 } else { 4 };
        let val_x = r.x + 2 + label_w + gap;
        let slot_w = slot_w
            .min(r.right().saturating_sub(val_x) / MAX_KEYS as u16)
            .max(KEY_MIN);
        // From the foot up: the buttons, a gap, the words, a gap, the table.
        const WORDS: u16 = 2;
        let room = r.height.saturating_sub(WORDS + 3).min(ACTS as u16);
        let row = cursor.unwrap_or(0).min(ACTS - 1);
        let first = crate::ui::scroll(row, usize::from(room));
        for (k, (i, act)) in Act::all()
            .enumerate()
            .skip(first)
            .take(usize::from(room))
            .enumerate()
        {
            let y = r.y + k as u16;
            let here = cursor == Some(i);
            let bg = if here { CARD_HI } else { CARD };
            band(app, buf, Rect::new(r.x, y, r.width, 1), here, bg);
            let ink = if here { LEMON } else { TEXT };
            buf.set_string(r.x + 2, y, act_label(act), on(ink, bg));
            let keys = self.draft.keys(act);
            for j in 0..MAX_KEYS {
                let x = val_x + j as u16 * slot_w;
                if x + slot_w > r.right() + 1 {
                    break;
                }
                let place = Rect::new(x, y, slot_w - 1, 1);
                let chosen = here && j == self.slot;
                let cell = if chosen { EDGE } else { bg };
                if chosen {
                    buf.set_style(place, on(TEXT, cell));
                }
                let words = usize::from(slot_w - 2);
                if chosen && self.listening {
                    // Whole even in a narrow place: what follows it waits for the key.
                    let ask = tr("press a key");
                    let w = ask.chars().count() as u16;
                    let at = (x + 1).min(r.right().saturating_sub(w + 1));
                    buf.set_string(at, y, ask, on(LEMON, cell));
                    break;
                } else if let Some(k) = keys.get(j) {
                    let name = cap(&display(k));
                    let w = name.chars().count() as u16 + 1;
                    app.surface.paint_fine(
                        buf,
                        Rect::new(x + 1, y, w.min(slot_w - 2), 1),
                        &key_cap(&name, cell),
                    );
                } else if chosen {
                    buf.set_stringn(x + 1, y, tr("add"), words, on(TEXT, cell));
                }
                if focused && j <= keys.len() {
                    hit(app, place, TABLE + i * MAX_KEYS + j);
                }
            }
        }
        // Where the table goes on past what shows.
        let edge = r.right().saturating_sub(1);
        if first > 0 {
            buf.set_string(edge, r.y, "▴", on(TEXT, CARD));
        }
        if first + usize::from(room) < ACTS && room > 0 {
            buf.set_string(edge, r.y + room - 1, "▾", on(TEXT, CARD));
        }
        let (words, ink) = match (&self.note, cursor) {
            (Some((n, bad)), _) => (n.as_str(), if *bad { RED } else { GREEN }),
            (None, Some(RESET)) => (tr("Puts back the keys the game started with."), TEXT),
            (None, Some(APPLY)) => (tr("Keeps the keys as they are here."), TEXT),
            (None, Some(i)) => (Act::all().nth(i).map_or("", act_help), TEXT),
            (None, None) => (
                tr("Choose a key and press Enter to change it, or Del to remove it. Then apply."),
                TEXT,
            ),
        };
        let y = r.y + room + 1;
        let lines = super::kit::wrap(words, usize::from(r.width.saturating_sub(2)));
        for (k, l) in lines.iter().take(usize::from(WORDS)).enumerate() {
            buf.set_string(r.x + 1, y + k as u16, l, style(ink));
        }
        let y = (y + WORDS + 1).min(r.bottom().saturating_sub(1));
        let mut x = r.x;
        for (row, text) in [
            (RESET, tr("Restore the defaults")),
            (APPLY, tr("Apply changes")),
        ] {
            let place = Rect::new(x, y, text.chars().count() as u16 + 4, 1);
            let works = row == RESET || self.changed(app);
            button(buf, place, text, cursor == Some(row), works);
            if focused && works {
                hit(app, place, TABLE + row * MAX_KEYS);
            }
            x += place.width + 2;
        }
    }
}
