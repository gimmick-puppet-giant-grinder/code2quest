//! "How to play": the keys to walk, talk and open the menu, drawn as keys. A large card when
//! the hero of a new game can move for the first time, and a page of the menu afterwards.

use super::create::Page;
use super::explore::{DIRS, walk_keys};
use super::kit::{AMBER, cap, key_cap};
use super::{App, CardKind, Click, FPS, Mode};
use crate::input::{Act, MAX_KEYS, display};
use crate::lang::tr;
use crate::render::png::{CH, CW};
use crate::ui::{self, INK, LEMON, PANEL, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// In a new game until the card is closed: it comes up once the hero can move, in a game
/// saved and loaded before that too. Saves made before the card existed do not have it.
pub const GUIDE_DUE: &str = "guide_due";

/// Frames the card stays up whatever is pressed: half a second.
pub const HOLD: u64 = FPS / 2;

/// Rows of the card, and of the page without its frame, title and last line.
const CARD_ROWS: i32 = 17;
const PAGE_ROWS: i32 = 10;

impl App {
    /// Bring up the card if it is due and nothing else has the hero.
    pub(super) fn open_guide(&mut self) {
        let free = matches!(self.stack.last(), Some(Mode::Explore)) && !self.closing();
        let due = |s: &super::Session| s.walk.is_none() && s.g.flags.contains(GUIDE_DUE);
        if free && !self.chapter_due() && self.session.as_ref().is_some_and(due) {
            let card = super::Card::new(CardKind::Guide, tr("How to play"), Vec::new());
            self.stack.push(Mode::Card(card));
        }
    }
}

/// The four keys of each set that walks, up, left, down and right, where they can be drawn
/// as single keys.
fn walk_sets(app: &App) -> Vec<[String; 4]> {
    let k = &app.ctx.keys;
    (0..MAX_KEYS)
        .filter_map(|i| {
            let set = DIRS.map(|a| k.keys(a).get(i).map(|n| cap(&display(n))));
            let [Some(u), Some(l), Some(d), Some(r)] = set else {
                return None;
            };
            Some([u, l, d, r])
        })
        .filter(|set| set.iter().all(|n| n.chars().count() == 1))
        .collect()
}

/// The keys and what they do, with the keys as they are now. `card`: with the frame, the
/// title and how to go on; without, as a page of the menu.
pub fn page(app: &App, card: bool) -> Page {
    let len = |s: &str| s.chars().count() as i32;
    let k = &app.ctx.keys;
    let key = |a: Act| cap(&k.label(a));
    let walk = walk_keys(k);
    let sets = walk_sets(app);
    // Four keys as they lie on the keyboard: one over three, each two cells wide.
    const SET_W: i32 = 8;
    const SET_GAP: i32 = 3;
    let sets_w = (sets.len() as i32 * (SET_W + SET_GAP) - SET_GAP).max(0);
    let (confirm, cancel) = (key(Act::Confirm), key(Act::Cancel));
    let left = [sets_w, len(&walk), len(&confirm) + 1, len(&cancel) + 1];
    let left = left.into_iter().max().unwrap_or(0);
    let what = [tr("Walk"), tr("Talk, look, confirm"), tr("Menu, go back")];
    let right = what.iter().map(|w| len(w)).max().unwrap_or(0);
    const GAP: i32 = 4;
    let table = left + GAP + right;
    let title = tr("How to play");
    let note = tr("You can change the keys in Settings, Controls.");
    let widest = table.max(len(note)).max(len(title) * 2);
    let (cols, rows, top) = if card {
        (widest + 6, CARD_ROWS, 4)
    } else {
        (widest, PAGE_ROWS, 0)
    };
    let mut p = Page::new(cols as u16, rows as u16);
    let ground = if card { INK } else { PANEL };
    p.canvas.fill(ground);
    if card {
        let (w, h) = (p.canvas.width as i32, p.canvas.height as i32);
        for (x, y, w, h) in [
            (2, 2, w - 4, 1),
            (2, h - 3, w - 4, 1),
            (2, 2, 1, h - 4),
            (w - 3, 2, 1, h - 4),
        ] {
            p.canvas.fill_rect(x, y, w, h, AMBER);
        }
        p.centred(1, title, LEMON, 2);
    }
    let x = (cols - table) / 2;
    let words_x = x + left + GAP;
    let cap_at = |p: &mut Page, x: i32, y: i32, name: &str| {
        let c = key_cap(name, ground);
        p.canvas.blit(&c, x * CW as i32, y * CH as i32);
        let r = Rect::new(x as u16, y as u16, len(name) as u16 + 1, 1);
        p.words.push((r, name.to_string()));
    };
    let mut sx = x + (left - sets_w) / 2;
    for [up, l, down, r] in &sets {
        cap_at(&mut p, sx + 3, top, up);
        cap_at(&mut p, sx, top + 1, l);
        cap_at(&mut p, sx + 3, top + 1, down);
        cap_at(&mut p, sx + 6, top + 1, r);
        sx += SET_W + SET_GAP;
    }
    p.put(x + (left - len(&walk)) / 2, top + 2, &walk, TEXT);
    p.put(words_x, top + 2, what[0], TEXT);
    for (i, name) in [&confirm, &cancel].into_iter().enumerate() {
        let y = top + 4 + 2 * i as i32;
        cap_at(&mut p, x + (left - len(name) - 1) / 2, y, name);
        p.put(words_x, y, what[i + 1], TEXT);
    }
    p.centred(top + 8, note, TEXT, 1);
    if card {
        let go = format!("{confirm}: {}", tr("begin"));
        p.centred(top + 10, &go, LEMON, 1);
        p.pick(((cols - len(&go)) / 2, top + 10, len(&go), 1), 0);
    }
    p
}

/// The card, in the middle of the screen and as large as fits it.
pub(super) fn draw_card(app: &App, buf: &mut Buffer) {
    let area = buf.area;
    let p = page(app, true);
    let room = Rect::new(0, 0, area.width, area.height.saturating_sub(1));
    let rect = paint(app, buf, &p, room, |r| ui::centered(area, r.0, r.1));
    // On top of whatever can be clicked behind it.
    if let Some((r, _)) = p.picks.first() {
        let k = rect.width / (p.canvas.width / CW).max(1) as u16;
        let r = Rect::new(
            rect.x + r.x * k,
            rect.y + r.y * k,
            r.width * k,
            r.height * k,
        );
        app.hits
            .borrow_mut()
            .insert(0, (r, Click::Key(Act::Confirm)));
    }
}

/// The page of the menu.
pub(super) fn draw_page(app: &App, buf: &mut Buffer, area: Rect) {
    let p = page(app, false);
    paint(app, buf, &p, area, |(w, h)| Rect::new(area.x, area.y, w, h));
}

/// Paint `p` as many times larger as fits `room`, where `place` puts it.
fn paint(
    app: &App,
    buf: &mut Buffer,
    p: &Page,
    room: Rect,
    place: impl Fn((u16, u16)) -> Rect,
) -> Rect {
    let (w, h) = ((p.canvas.width / CW) as u16, (p.canvas.height / CH) as u16);
    let k = (room.width / w).min(room.height / h).max(1);
    let rect = place((w * k, h * k));
    app.surface
        .paint_fine(buf, rect, &p.canvas.scaled(usize::from(k)));
    rect
}
