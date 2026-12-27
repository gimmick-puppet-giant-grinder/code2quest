//! The making of the hero: a full screen for each choice, one at a time. The name, the look,
//! the class, the origin, the points to spend, and a last look at who came out of it.
//!
//! The story asks for them in its opening frames (`create:`), a few at a time; Back goes to
//! the choice before even when an earlier frame asked for it, and confirming a choice of an
//! earlier frame comes straight back to where the player was, with everything still chosen.

use super::kit::{self, on};
use super::title::Title;
use super::{App, Click, Flow, Mode, view};
use crate::content::{Attr, Stats};
use crate::game::{Character, Dir, GameState};
use crate::input::Act;
use crate::key::{KeyCode, KeyEvent};
use crate::lang::{tr, trf};
use crate::render::{Canvas, Rgb};
use crate::ui::{self, DIM, GREEN, INK, LEMON, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Name,
    Look,
    Class,
    Background,
    Points,
    Confirm,
}

const STEPS: [Step; 6] = [
    Step::Name,
    Step::Look,
    Step::Class,
    Step::Background,
    Step::Points,
    Step::Confirm,
];

impl Step {
    /// Which of the story's `create:`s asks for this step.
    fn asked_by(self) -> usize {
        match self {
            Step::Name => 0,
            Step::Look => 1,
            _ => 2,
        }
    }
}

/// Points to spend on the attributes.
pub const POINTS: i32 = 4;
const NAME_MAX: usize = 12;
/// The name suggested, which the first key typed replaces.
const SUGGESTED: &str = "Wren";

/// What a click picks beside the choices of a list: on to the next screen, and back.
const NEXT: usize = 1000;
const BACK: usize = 1001;

#[derive(Clone)]
pub struct Create {
    step: Step,
    /// The last step to ask for now: the story asks for a few at a time.
    last: Step,
    /// Where the player was when they started going back.
    from: Option<Step>,
    /// Asked by the story (`create:`): the choices go into the game being played.
    story: bool,
    name: String,
    /// The name has been typed on, so the next key adds to it.
    typed: bool,
    /// Appearance parts in order, with the chosen option index.
    parts: Vec<(String, usize)>,
    class: usize,
    background: usize,
    extra: Stats,
    cursor: usize,
    /// Asking whether to go back to the title, and the answer under the cursor.
    leaving: Option<bool>,
    pub age: u64,
}

impl Create {
    pub fn new(app: &App) -> Create {
        let mut parts: Vec<(String, usize)> = Vec::new();
        for a in &app.ctx.content.appearances {
            if !parts.iter().any(|(p, _)| *p == a.part) {
                parts.push((a.part.clone(), 0));
            }
        }
        Create {
            step: Step::Name,
            last: Step::Confirm,
            from: None,
            story: false,
            name: SUGGESTED.into(),
            typed: false,
            parts,
            class: 0,
            background: 0,
            extra: Stats::default(),
            cursor: 0,
            leaving: None,
            age: 0,
        }
    }

    /// The steps the story asks for with `create:<what>`, picking up what was chosen at the
    /// story's earlier `create:`s.
    pub fn for_story(app: &mut App, what: &str) -> Create {
        let kept = app.session.as_mut().and_then(|s| s.creator.take());
        let mut c = match kept {
            Some(c) => *c,
            None => {
                let mut c = Create::new(app);
                if let Some(s) = &app.session {
                    let hero = s.g.hero();
                    c.name = hero.name.clone();
                    let classes = &app.ctx.content.classes;
                    if let Some(i) = classes.iter().position(|k| k.id == hero.class) {
                        c.class = i;
                    }
                }
                c
            }
        };
        (c.step, c.last) = match what {
            "name" => (Step::Name, Step::Name),
            "look" => (Step::Look, Step::Look),
            _ => (Step::Class, Step::Confirm),
        };
        c.story = true;
        c.from = None;
        c.cursor = 0;
        c.age = 0;
        c
    }

    /// Asked by the story, in the middle of its frames.
    pub fn in_story(&self) -> bool {
        self.story
    }

    /// The story's steps are done: put what was chosen on the hero being played, and keep
    /// the choices for the story's next `create:`.
    fn finish_story(&self, app: &mut App) {
        let content = &app.ctx.content;
        let recolor = self.recolor(app);
        let base = self.base(app);
        let Some(s) = app.session.as_mut() else {
            return;
        };
        if self.last == Step::Confirm {
            let class = content.classes[self.class].clone();
            let mut hero = Character::new(
                "hero",
                &self.name,
                &class,
                class.hero_sprite(),
                base,
                content,
            );
            if !s.g.outfits_on(content) {
                hero.sprite = crate::content::HERO_SPRITE.to_string();
            }
            s.g.party[0] = hero;
            if let Some(item) = content
                .backgrounds
                .get(self.background)
                .and_then(|b| b.item.clone())
            {
                s.g.add_item(&item, 1);
            }
        }
        let hero = &mut s.g.party[0];
        hero.name = self.name.clone();
        hero.recolor = recolor;
        s.creator = Some(Box::new(self.clone()));
    }

    /// The clothes the hero is shown in: in the story, plain ones until it hands over the
    /// class's.
    pub fn sprite<'a>(&self, app: &'a App) -> &'a str {
        let content = &app.ctx.content;
        let s = app.session.as_ref().filter(|_| self.story);
        if s.is_some_and(|s| !s.g.outfits_on(content)) {
            crate::content::HERO_SPRITE
        } else {
            content.classes[self.class].hero_sprite()
        }
    }

    fn options<'a>(app: &'a App, part: &str) -> Vec<&'a crate::content::Appearance> {
        app.ctx
            .content
            .appearances
            .iter()
            .filter(|a| a.part == part)
            .collect()
    }

    fn recolor(&self, app: &App) -> Vec<(char, char)> {
        app.ctx.content.look(|part| {
            self.parts
                .iter()
                .find(|(p, _)| p == part)
                .map_or(0, |(_, i)| *i)
        })
    }

    fn spent(&self) -> i32 {
        Attr::ALL.iter().map(|a| self.extra.get(*a)).sum()
    }

    fn bonus(&self, app: &App) -> Stats {
        let b = app.ctx.content.backgrounds.get(self.background);
        b.map(|b| b.bonus).unwrap_or_default()
    }

    fn base(&self, app: &App) -> Stats {
        let class = &app.ctx.content.classes[self.class];
        GameState::hero_base(class.base, self.bonus(app), self.extra)
    }

    /// The step before or after this one.
    fn beside(&self, d: i32) -> Option<Step> {
        let i = STEPS.iter().position(|s| *s == self.step)? as i32;
        STEPS.get(usize::try_from(i + d).ok()?).copied()
    }

    fn go(&mut self, step: Step) {
        self.step = step;
        self.cursor = 0;
    }

    /// This choice is made: on to the next screen, or the end of what is asked for now.
    fn next(&mut self, app: &mut App) -> Flow {
        if self.step == Step::Name {
            if self.name.trim().is_empty() {
                return Flow::Stay;
            }
            self.name = self.name.trim().to_string();
        }
        // A choice of an earlier frame goes straight back to where the player came from.
        let earlier = |f: &Step| self.story && f.asked_by() != self.step.asked_by();
        let on = self
            .from
            .filter(earlier)
            .or_else(|| self.beside(1).filter(|_| self.step != self.last));
        match on {
            Some(step) => {
                self.go(step);
                if self.from == Some(step) {
                    self.from = None;
                }
                Flow::Stay
            }
            None => {
                if self.story {
                    self.finish_story(app);
                } else {
                    self.start(app);
                }
                Flow::Close
            }
        }
    }

    fn back(&mut self) {
        match self.beside(-1) {
            Some(step) => {
                self.from.get_or_insert(self.step);
                self.go(step);
            }
            None => self.leaving = Some(false),
        }
    }

    /// The answer to whether to go back to the title.
    fn leave(&mut self, app: &mut App, yes: bool) -> Flow {
        self.leaving = None;
        if !yes {
            Flow::Stay
        } else if self.story {
            app.to_title();
            Flow::Close
        } else {
            Flow::Swap(Mode::Title(Title::new(&app.ctx)))
        }
    }

    fn change_part(&mut self, app: &App, k: usize, d: i32) {
        if let Some((part, i)) = self.parts.get_mut(k) {
            let n = Self::options(app, part).len().max(1) as i32;
            *i = (*i as i32 + d).rem_euclid(n) as usize;
        }
    }

    fn change_points(&mut self, k: usize, d: i32) {
        if d < 0 || self.spent() < POINTS {
            let v = self.extra.get_mut(Attr::ALL[k]);
            *v = (*v + d).max(0);
        }
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
        if let Some(yes) = self.leaving {
            match act {
                Some(Act::Up | Act::Down | Act::Left | Act::Right) => self.leaving = Some(!yes),
                Some(Act::Confirm) => return self.leave(app, yes),
                Some(Act::Cancel) => self.leaving = None,
                _ => {}
            }
            return Flow::Stay;
        }
        if self.step == Step::Name {
            // Letters are letters here, whatever they do elsewhere.
            match key.code {
                KeyCode::Char(c) if c.is_alphanumeric() || matches!(c, ' ' | '\'' | '-') => {
                    if !self.typed && self.name == SUGGESTED {
                        self.name.clear();
                    }
                    self.typed = true;
                    if self.name.chars().count() < NAME_MAX {
                        self.name.push(c);
                    }
                }
                KeyCode::Backspace => {
                    self.name.pop();
                    self.typed = true;
                }
                KeyCode::Enter => return self.next(app),
                KeyCode::Esc => self.back(),
                _ => {}
            }
            return Flow::Stay;
        }
        let content = &app.ctx.content;
        let turn = |i: usize, n: usize, d: i32| (i as i32 + d).rem_euclid(n.max(1) as i32) as usize;
        let d = match act {
            Some(Act::Up | Act::Left) => -1,
            Some(Act::Down | Act::Right) => 1,
            Some(Act::Cancel) => {
                self.back();
                return Flow::Stay;
            }
            Some(Act::Confirm) => {
                if self.step == Step::Confirm && self.cursor == 1 {
                    self.go(Step::Points);
                    return Flow::Stay;
                }
                return self.next(app);
            }
            _ => return Flow::Stay,
        };
        let sideways = matches!(act, Some(Act::Left | Act::Right));
        match self.step {
            Step::Look if sideways => self.change_part(app, self.cursor, d),
            Step::Look => self.cursor = turn(self.cursor, self.parts.len(), d),
            Step::Class => self.class = turn(self.class, content.classes.len(), d),
            Step::Background => {
                self.background = turn(self.background, content.backgrounds.len(), d);
            }
            Step::Points if sideways => self.change_points(self.cursor, d),
            Step::Points => self.cursor = turn(self.cursor, Attr::ALL.len(), d),
            Step::Confirm => self.cursor = turn(self.cursor, 2, d),
            Step::Name => {}
        }
        Flow::Stay
    }

    /// A click on one of the choices drawn (see `Page::pick`).
    pub fn pick(&mut self, app: &mut App, what: usize) -> Flow {
        if self.leaving.is_some() {
            return self.leave(app, what == 0);
        }
        // Two sides to a row: less and more.
        let (row, d) = (what / 2, if what.is_multiple_of(2) { -1 } else { 1 });
        match (self.step, what) {
            (_, NEXT) => return self.next(app),
            (_, BACK) => self.back(),
            (Step::Look, _) if row < self.parts.len() => {
                self.cursor = row;
                self.change_part(app, row, d);
            }
            (Step::Class, i) if i < app.ctx.content.classes.len() => self.class = i,
            (Step::Background, i) if i < app.ctx.content.backgrounds.len() => self.background = i,
            (Step::Points, _) if row < Attr::ALL.len() => {
                self.cursor = row;
                self.change_points(row, d);
            }
            (Step::Confirm, 0) => return self.next(app),
            (Step::Confirm, _) => self.go(Step::Points),
            _ => {}
        }
        Flow::Stay
    }

    pub fn start(&self, app: &mut App) {
        let content = &app.ctx.content;
        let class = content.classes[self.class].clone();
        let base = self.base(app);
        let sprite = class.hero_sprite().to_string();
        let mut hero = Character::new("hero", &self.name, &class, &sprite, base, content);
        hero.recolor = self.recolor(app);
        let seed = crate::clock::unix_ms()
            .wrapping_mul(1_000_003)
            .wrapping_add(app.frame)
            .max(7);
        let mut g = GameState::new(seed, hero, content);
        if let Some(item) = content
            .backgrounds
            .get(self.background)
            .and_then(|b| b.item.clone())
        {
            g.add_item(&item, 1);
        }
        let scene = (!content.start.scene.is_empty()).then(|| content.start.scene.clone());
        app.begin(g, scene);
        // The first time, the keys to play: on the map, once the opening scene is over.
        if !app.ctx.settings.guide_seen {
            let guide = Mode::Card(super::explore::guide_card(app));
            let at = app.queue.len().min(1);
            app.queue.insert(at, guide);
        }
        app.autosave(true);
    }

    // ---------------------------------------------------------------- drawing

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let (k, cols, rows) = fit(area);
        let page = self.page(app, cols, rows);
        buf.set_style(area, on(TEXT, INK));
        let rect = ui::centered(area, cols * k, rows * k);
        app.surface
            .paint_fine(buf, rect, &page.canvas.scaled(usize::from(k)));
        let mut hits = app.hits.borrow_mut();
        for (r, what) in &page.picks {
            let r = Rect::new(
                rect.x + r.x * k,
                rect.y + r.y * k,
                r.width * k,
                r.height * k,
            );
            hits.push((r, Click::Pick(*what)));
        }
        drop(hits);
        // Out of the black that the picture before it went into.
        if self.age < FADE && app.ctx.settings.effects {
            let dark = 1.0 - super::ease(self.age as f32 / FADE as f32);
            app.surface.dim(area, dark);
        }
    }

    /// The screen of this step, on `cols` x `rows` cells of the font.
    pub fn page(&self, app: &App, cols: u16, rows: u16) -> Page {
        let mut p = Page::new(cols, rows);
        if let Some(yes) = self.leaving {
            p.question(tr("Go back to the title screen?"));
            let y = i32::from(rows) / 2 - 1;
            let answers = [(tr("Yes"), yes), (tr("No"), !yes)];
            p.answers(y, &answers);
            p.keys(&self.foot(app, tr("Up and Down"), tr("choose")));
            return p;
        }
        match self.step {
            Step::Name => self.name_page(app, &mut p),
            Step::Look => self.look_page(app, &mut p),
            Step::Class | Step::Background => self.choice_page(app, &mut p),
            Step::Points => self.points_page(app, &mut p),
            Step::Confirm => self.last_page(app, &mut p),
        }
        p
    }

    /// The keys at the foot: `keys` do `what`, then confirm and back.
    fn foot(&self, app: &App, keys: &str, what: &str) -> Vec<(String, String, Option<usize>)> {
        let k = &app.ctx.keys;
        let label = |a: Act| kit::cap(&k.label(a));
        vec![
            (keys.to_string(), what.to_string(), None),
            (label(Act::Confirm), tr("confirm").to_string(), Some(NEXT)),
            (label(Act::Cancel), tr("back").to_string(), Some(BACK)),
        ]
    }

    fn name_page(&self, app: &App, p: &mut Page) {
        p.question(tr("What is the little one's name?"));
        let caret = if (self.age / 15).is_multiple_of(2) {
            "_"
        } else {
            " "
        };
        let name = format!("{}{caret}", self.name);
        let y = p.rows / 2 - 2;
        p.centred(y, &name, LEMON, 3);
        let w = (NAME_MAX as i32 + 2) * 3;
        p.line((p.cols - w) / 2, y + 4, w, DIM);
        let _ = app;
        p.keys(&[
            (tr("Backspace").into(), tr("delete").into(), None),
            (tr("Enter").into(), tr("confirm").into(), Some(NEXT)),
            ("Esc".into(), tr("back").into(), Some(BACK)),
        ]);
    }

    fn look_page(&self, app: &App, p: &mut Page) {
        p.question(tr("What do you look like?"));
        let (top, room) = p.body();
        // The hero in the middle, as large as the room allows, and the parts beside them.
        let w = self.figure(app, p, p.cols / 2, top, room, 9);
        let x = p.cols / 2 + w / 2 + 4;
        let step = 3;
        let y = top + (room - step * self.parts.len() as i32) / 2;
        for (k, (part, i)) in self.parts.iter().enumerate() {
            let here = k == self.cursor;
            let color = if here { LEMON } else { TEXT };
            let y = y + k as i32 * step;
            if here {
                p.put(x - 2, y, "▸", LEMON);
            }
            p.put(x, y, &part_name(part), color);
            let opts = Self::options(app, part);
            let name = opts.get(*i).map_or("", |a| a.name.as_str());
            p.put(x, y + 1, "◂", color);
            p.put(x + 2, y + 1, name, color);
            let end = x + 3 + len(name);
            p.put(end, y + 1, "▸", color);
            p.pick((x - 2, y + 1, 4 + len(name) / 2, 1), 2 * k);
            p.pick(
                (x + 2 + len(name) / 2, y + 1, 4 + len(name) / 2, 1),
                2 * k + 1,
            );
        }
        let mut keys = self.foot(app, tr("Up and Down"), tr("choose"));
        let change = (
            tr("Left and Right").to_string(),
            tr("change").to_string(),
            None,
        );
        keys.insert(1, change);
        p.keys(&keys);
    }

    /// The class and the origin: the list, and of the one chosen its words and the six
    /// attributes. The list scrolls if it must; the rest never moves.
    fn choice_page(&self, app: &App, p: &mut Page) {
        let content = &app.ctx.content;
        let class = &content.classes[self.class];
        // Each choice as its name, a line about it in yellow, and its description.
        let (ask, names, words, at, shown, added): (_, Vec<&str>, Vec<Vec<&str>>, _, _, _) =
            if self.step == Step::Class {
                let c = &content.classes;
                (
                    tr("What did you play at being?"),
                    c.iter().map(|c| c.name.as_str()).collect(),
                    c.iter()
                        .map(|c| vec![c.role.as_str(), c.description.as_str()])
                        .collect(),
                    self.class,
                    class.base,
                    Stats::default(),
                )
            } else {
                let b = &content.backgrounds;
                let bonus = self.bonus(app);
                (
                    tr("Where did you grow up on Saltmere?"),
                    b.iter().map(|b| b.name.as_str()).collect(),
                    b.iter().map(|b| vec![b.description.as_str()]).collect(),
                    self.background,
                    GameState::hero_base(class.base, bonus, Stats::default()),
                    bonus,
                )
            };
        p.question(ask);
        let (top, room) = p.body();
        let left = p.margin();
        let list_w = names.iter().map(|n| len(n)).max().unwrap_or(0) + 2;
        let x = left + list_w + 4;
        let width = p.cols - left - x;
        // As many rows for the words as the longest of them takes, so nothing moves.
        let wrapped = |words: &[&str]| -> Vec<String> {
            words
                .iter()
                .flat_map(|w| kit::wrap(w, width.max(1) as usize))
                .collect()
        };
        let tallest = words.iter().map(|w| wrapped(w).len()).max().unwrap_or(0) as i32;
        // Beside the list, or on narrow screens under it, across the page.
        let wide = p.cols >= WIDE;
        let (tx, tw) = if wide {
            (x, width)
        } else {
            (left, p.cols - 2 * left)
        };
        let table = Table::new(app, tx, tw, None);
        let list_room = if wide { room } else { room - table.rows() - 1 };
        for (i, l) in wrapped(&words[at]).iter().enumerate() {
            let role = self.step == Step::Class && i == 0;
            p.put(x, top + i as i32, l, if role { LEMON } else { TEXT });
        }
        let ty = if wide {
            top + tallest + 1
        } else {
            top + room - table.rows()
        };
        table.draw(p, ty, &shown, &added, None);
        p.list((left, top, list_room), &names, at);
        p.keys(&self.foot(app, tr("Up and Down"), tr("choose")));
    }

    fn points_page(&self, app: &App, p: &mut Page) {
        p.question(tr("How do you want to spend your points?"));
        let (top, room) = p.body();
        let left = POINTS - self.spent();
        let line = trf("Points left: {n}", &[("n", &left.to_string())]);
        p.centred(top, &line, if left > 0 { LEMON } else { DIM }, 1);
        let m = p.margin();
        let mut table = Table::new(app, m + 2, p.cols - 2 * m - 2, Some(left > 0));
        // Set apart where there is room for it.
        table.spread = table.rows() + Attr::ALL.len() as i32 <= room - 2;
        let y = top + 2 + (room - 2 - table.rows()).max(0) / 3;
        table.draw(p, y, &self.base(app), &self.extra, Some(self.cursor));
        let mut keys = self.foot(app, tr("Up and Down"), tr("choose"));
        let change = (
            tr("Left and Right").to_string(),
            tr("change").to_string(),
            None,
        );
        keys.insert(1, change);
        p.keys(&keys);
    }

    fn last_page(&self, app: &App, p: &mut Page) {
        let content = &app.ctx.content;
        p.question(tr("Is this you?"));
        let (top, room) = p.body();
        let left = p.margin();
        let who = [
            (self.name.as_str(), LEMON),
            (content.classes[self.class].name.as_str(), TEXT),
            (
                content
                    .backgrounds
                    .get(self.background)
                    .map_or("", |b| b.name.as_str()),
                TEXT,
            ),
        ];
        let answers = 2;
        let room = room - answers - 1;
        let who_w = who.iter().map(|(w, _)| len(w)).max().unwrap_or(0);
        if p.cols >= WIDE {
            // The hero over their name, the attributes beside them.
            let w = who_w.max(20);
            let tall = (room - 4).min(11);
            self.figure(app, p, left + w / 2, top, tall, 7);
            for (i, (l, color)) in who.iter().enumerate() {
                p.put(
                    left + (w - len(l)) / 2,
                    top + tall + 1 + i as i32,
                    l,
                    *color,
                );
            }
            let x = left + w + 4;
            let table = Table::new(app, x, p.cols - left - x, None);
            let y = top + (room - table.rows()).max(0) / 2;
            table.draw(p, y, &self.base(app), &Stats::default(), None);
        } else {
            let table = Table::new(app, left, p.cols - 2 * left, None);
            let tall = (room - table.rows() - 1).max(4);
            let w = self.figure(app, p, left + 6, top, tall, 7);
            for (i, (l, color)) in who.iter().enumerate() {
                p.put(left + 6 + w / 2 + 3, top + 1 + i as i32, l, *color);
            }
            let y = top + room - table.rows();
            table.draw(p, y, &self.base(app), &Stats::default(), None);
        }
        let yes = self.cursor == 0;
        p.answers(
            top + room + 1,
            &[
                (tr("Yes, that's me."), yes),
                (tr("I want to change something."), !yes),
            ],
        );
        p.keys(&self.foot(app, tr("Up and Down"), tr("choose")));
    }

    /// The hero turning on the spot, centred on column `mid`, in `room` rows from `top` and
    /// at most `most` times the art, with a light edge so dark hair shows on the dark. Its
    /// width in cells.
    fn figure(&self, app: &App, p: &mut Page, mid: i32, top: i32, room: i32, most: i32) -> i32 {
        const KEY: Rgb = Rgb(255, 0, 255);
        let sprite = self.sprite(app);
        let dirs = [Dir::Down, Dir::Left, Dir::Up, Dir::Right];
        let dir = dirs[((self.age / 45) % 4) as usize];
        let beat = (self.age / 12) as u32;
        let motion = view::Motion::Walk {
            step: beat % 2 == 1,
            quarter: beat % 4,
        };
        let frame = view::person_frame(app.ctx.art.sprite(sprite), dir, motion);
        let Some(fig) = view::sprite_canvas(app, sprite, &frame, &self.recolor(app), KEY) else {
            return 0;
        };
        let (w, h) = (fig.width as i32, fig.height as i32);
        let k = (room * CH / (h + 2)).clamp(1, most);
        let x0 = mid * CW - (w + 2) * k / 2;
        let y0 = top * CH + (room * CH - (h + 2) * k) / 2;
        let ink = |x: i32, y: i32| {
            let inside = x >= 0 && y >= 0 && x < w && y < h;
            inside
                .then(|| fig.get(x as usize, y as usize))
                .filter(|c| *c != KEY)
        };
        for y in -1..=h {
            for x in -1..=w {
                let near = [(-1, 0), (1, 0), (0, -1), (0, 1)];
                let edge = || {
                    near.iter()
                        .any(|(dx, dy)| ink(x + dx, y + dy).is_some())
                        .then_some(EDGE)
                };
                if let Some(c) = ink(x, y).or_else(edge) {
                    p.canvas
                        .fill_rect(x0 + (x + 1) * k, y0 + (y + 1) * k, k, k, c);
                }
            }
        }
        ((w + 2) * k + CW - 1) / CW
    }
}

/// Cells across from which the attributes stand beside a list instead of under it.
const WIDE: i32 = 98;
/// The page is never laid out wider or taller than this: past it, it is drawn larger.
const MOST: (u16, u16) = (108, 32);
/// What the page is made for: it is drawn as many times larger as this fits the screen.
const MADE_FOR: (u16, u16) = (100, 26);
/// Frames it takes to come out of black.
const FADE: u64 = 10;
/// The light edge round the hero.
const EDGE: Rgb = Rgb(0xe2, 0xdf, 0xe8);
const CW: i32 = crate::render::png::CW as i32;
const CH: i32 = crate::render::png::CH as i32;

/// How many times larger than the font the page is drawn on `area`, and its cells.
pub fn fit(area: Rect) -> (u16, u16, u16) {
    let k = (area.width / MADE_FOR.0)
        .min(area.height / MADE_FOR.1)
        .max(1);
    (
        k,
        (area.width / k).min(MOST.0),
        (area.height / k).min(MOST.1),
    )
}

fn len(s: &str) -> i32 {
    s.chars().count() as i32
}

/// A screen laid out on cells of the font and drawn as a picture, so it can be shown at any
/// whole size, with every text on it and where it is.
pub struct Page {
    pub canvas: Canvas,
    /// Each text with the cells it covers.
    pub words: Vec<(Rect, String)>,
    /// What a click picks, and where.
    pub picks: Vec<(Rect, usize)>,
    cols: i32,
    rows: i32,
}

impl Page {
    fn new(cols: u16, rows: u16) -> Page {
        let (cols, rows) = (i32::from(cols), i32::from(rows));
        Page {
            canvas: Canvas::new((cols * CW) as usize, (rows * CH) as usize, INK),
            words: Vec::new(),
            picks: Vec::new(),
            cols,
            rows,
        }
    }

    /// The first row under the question and how many there are above the keys.
    fn body(&self) -> (i32, i32) {
        let spare = (self.rows - 26).max(0) / 2;
        let top = 4 + spare;
        (top, self.rows - 3 - top)
    }

    fn margin(&self) -> i32 {
        ((self.cols - 96) / 2).max(2)
    }

    fn put(&mut self, x: i32, y: i32, text: &str, color: Rgb) {
        self.text(x, y, text, color, 1);
    }

    fn text(&mut self, x: i32, y: i32, text: &str, color: Rgb, size: i32) {
        kit::big_text(&mut self.canvas, x * CW, y * CH + 2, text, color, size);
        let rect = Rect::new(
            x.max(0) as u16,
            y.max(0) as u16,
            (len(text) * size) as u16,
            size as u16,
        );
        self.words.push((rect, text.to_string()));
    }

    fn centred(&mut self, y: i32, text: &str, color: Rgb, size: i32) {
        self.text((self.cols - len(text) * size) / 2, y, text, color, size);
    }

    fn line(&mut self, x: i32, y: i32, w: i32, color: Rgb) {
        self.canvas.fill_rect(x * CW, y * CH, w * CW, 1, color);
    }

    fn pick(&mut self, (x, y, w, h): (i32, i32, i32, i32), what: usize) {
        let r = Rect::new(x.max(0) as u16, y.max(0) as u16, w as u16, h as u16);
        self.picks.push((r, what));
    }

    /// The question at the top, twice the size where it fits.
    fn question(&mut self, text: &str) {
        let size = if len(text) * 2 + 4 <= self.cols { 2 } else { 1 };
        self.centred(1, text, TEXT, size);
    }

    /// Choices one under the other, scrolled to keep the one at `at` in sight.
    fn list(&mut self, (x, y, room): (i32, i32, i32), names: &[&str], at: usize) {
        let room = room.max(1) as usize;
        let first = at
            .saturating_sub(room / 2)
            .min(names.len().saturating_sub(room));
        let w = names.iter().map(|n| len(n)).max().unwrap_or(0) + 2;
        for (r, (i, name)) in names.iter().enumerate().skip(first).take(room).enumerate() {
            let row = y + r as i32;
            if i == at {
                self.put(x, row, "▸", LEMON);
            }
            self.put(x + 2, row, name, if i == at { LEMON } else { TEXT });
            self.pick((x, row, w, 1), i);
        }
        // Where the list goes on past what shows.
        if first > 0 {
            self.put(x + w + 1, y, "▴", DIM);
        }
        if first + room < names.len() {
            self.put(x + w + 1, y + room as i32 - 1, "▾", DIM);
        }
    }

    /// Answers one under the other in the middle, the chosen one lit.
    fn answers(&mut self, y: i32, answers: &[(&str, bool)]) {
        let w = answers.iter().map(|(a, _)| len(a)).max().unwrap_or(0);
        let x = (self.cols - w) / 2;
        for (i, (a, here)) in answers.iter().enumerate() {
            let y = y + i as i32;
            if *here {
                self.put(x - 2, y, "▸", LEMON);
            }
            self.put(x, y, a, if *here { LEMON } else { TEXT });
            self.pick((x - 2, y, w + 2, 1), i);
        }
    }

    /// The keys along the bottom, closer together if they must be.
    fn keys(&mut self, keys: &[(String, String, Option<usize>)]) {
        let texts: Vec<String> = keys
            .iter()
            .map(|(key, what, _)| format!("{key}: {what}"))
            .collect();
        let words: i32 = texts.iter().map(|t| len(t)).sum();
        let gaps = (texts.len() as i32 - 1).max(1);
        let gap = ((self.cols - 2 - words) / gaps).clamp(1, 6);
        let y = self.rows - 2;
        let mut x = (self.cols - words - gap * gaps) / 2;
        for (t, (_, _, pick)) in texts.iter().zip(keys) {
            self.put(x, y, t, TEXT);
            if let Some(what) = pick {
                self.pick((x, y, len(t), 1), *what);
            }
            x += len(t) + gap;
        }
    }
}

/// The six attributes one to a row: the whole name, a bar, the number and what it does. The
/// same on every screen, the bars on one scale.
struct Table {
    x: i32,
    /// Where what an attribute does starts, and its lines for each of them.
    about_x: i32,
    about: Vec<Vec<String>>,
    name_w: i32,
    /// The longest a bar can get, in points.
    most: i32,
    /// Points can be added and taken back here; whether there are any left.
    buttons: Option<bool>,
    /// A blank row after each.
    spread: bool,
}

/// Pixels of a bar for each point, the gap after it included.
const PIP: i32 = 4;

impl Table {
    fn new(app: &App, x: i32, width: i32, buttons: Option<bool>) -> Table {
        let c = &app.ctx.content;
        let top = |f: &dyn Fn(Attr) -> i32| Attr::ALL.into_iter().map(f).max().unwrap_or(0);
        let class = top(&|a| c.classes.iter().map(|k| k.base.get(a)).max().unwrap_or(0));
        let origin = top(&|a| {
            c.backgrounds
                .iter()
                .map(|b| b.bonus.get(a))
                .max()
                .unwrap_or(0)
        });
        let most = class + origin + POINTS;
        let name_w = Attr::ALL.iter().map(|a| len(a.long())).max().unwrap_or(0) + 1;
        // The name, the bar, the number, what was added (or the buttons), and the words.
        let about_x = x
            + name_w
            + (most * PIP + CW - 1) / CW
            + 1
            + 3
            + 3
            + 2
            + if buttons.is_some() { BUTTONS } else { 0 };
        let room = (x + width - about_x).max(12) as usize;
        Table {
            x,
            about_x,
            about: Attr::ALL
                .iter()
                .map(|a| kit::wrap(a.brief(), room))
                .collect(),
            name_w,
            most,
            buttons,
            spread: false,
        }
    }

    fn rows(&self) -> i32 {
        let words: usize = self.about.iter().map(|l| l.len().max(1)).sum();
        words as i32
            + if self.spread {
                Attr::ALL.len() as i32 - 1
            } else {
                0
            }
    }

    /// `stats` with the part of them that is in `added` in another colour.
    fn draw(&self, p: &mut Page, y: i32, stats: &Stats, added: &Stats, at: Option<usize>) {
        let bar_x = self.x + self.name_w;
        let bar_w = (self.most * PIP + CW - 1) / CW;
        let mut y = y;
        for (k, a) in Attr::ALL.into_iter().enumerate() {
            let here = at == Some(k);
            let color = if here { LEMON } else { TEXT };
            if here {
                p.put(self.x - 2, y, "▸", LEMON);
            }
            p.put(self.x, y, a.long(), color);
            let (v, more) = (stats.get(a), added.get(a));
            for i in 0..self.most {
                let ink = if i >= v {
                    EMPTY
                } else if i >= v - more {
                    GREEN
                } else {
                    ui::GOLD
                };
                p.canvas
                    .fill_rect(bar_x * CW + i * PIP, y * CH + 3, PIP - 1, 6, ink);
            }
            let x = bar_x + bar_w + 1;
            p.put(x, y, &format!("{v:>2}"), color);
            if more > 0 {
                p.put(x + 3, y, &format!("+{more}"), GREEN);
            }
            if let Some(left) = self.buttons {
                let lit = |can: bool| if can { LEMON } else { DIM };
                p.put(x + 8, y, "-", lit(more > 0));
                p.put(x + 11, y, "+", lit(left));
                p.pick((x + 7, y, 3, 1), 2 * k);
                p.pick((x + 10, y, 3, 1), 2 * k + 1);
            }
            for (i, l) in self.about[k].iter().enumerate() {
                p.put(self.about_x, y + i as i32, l, TEXT);
            }
            y += self.about[k].len().max(1) as i32 + i32::from(self.spread);
        }
    }
}

/// Cells the two buttons take.
const BUTTONS: i32 = 7;
/// The part of a bar with no points in it.
const EMPTY: Rgb = Rgb(0x2a, 0x2c, 0x46);

/// A part of the look (`hair`) as the player reads it.
fn part_name(part: &str) -> String {
    match part {
        "hair" => tr("Hair").to_string(),
        "skin" => tr("Skin").to_string(),
        "tunic" => tr("Tunic").to_string(),
        _ => kit::cap(part),
    }
}
