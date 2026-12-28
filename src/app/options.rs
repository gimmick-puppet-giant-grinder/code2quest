//! The settings: three sections always in sight along the top (the game, sound and picture,
//! the controls), the rows of the one chosen under them, and at the foot the keys that work.
//! The same page opens from the title, in a window of its own, and over the game's menu, in
//! the place of its pages.
//!
//! Everything counts at once, but for the keys: those wait for Apply (see `controls`), and
//! leaving with changes to them asks what to do.

use super::controls::{Ask, Controls};
use super::kit::{CARD, CARD_HI, EDGE, LINE, cap, on, style, wrap};
use super::menu::{self, PILL};
use super::settings::{self, BATTLE_SPEEDS, TEXT_SPEEDS};
use super::{App, Click, Flow, Mode};
use crate::input::Act;
use crate::key::KeyEvent;
use crate::lang::{Lang, tr, trf};
use crate::render::Canvas;
use crate::render::png::{CH, CW};
use crate::ui::icons::Icon;
use crate::ui::{self, DIM, GOLD, LEMON, PANEL, RUNE, TEXT};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Game,
    Picture,
    Controls,
}

const SECTIONS: [Section; 3] = [Section::Game, Section::Picture, Section::Controls];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Row {
    TextSpeed,
    BattleSpeed,
    Effects,
    Language,
    Ai,
    Export,
    Import,
}

impl Section {
    fn label(self) -> &'static str {
        match self {
            Section::Game => tr("Game"),
            Section::Picture => tr("Audio and graphics"),
            Section::Controls => tr("Controls"),
        }
    }

    /// Its rows. The online version has no AI yet, and its saves go in and out of the browser
    /// as files. The controls have their own (see `Controls::rows`).
    fn rows(self) -> &'static [Row] {
        use Row::*;
        match self {
            Section::Game if cfg!(target_arch = "wasm32") => {
                &[TextSpeed, BattleSpeed, Language, Export, Import]
            }
            Section::Game => &[TextSpeed, BattleSpeed, Language, Ai],
            Section::Picture => &[Effects],
            Section::Controls => &[],
        }
    }
}

impl Row {
    /// What the setting does, in a line or two.
    fn help(self) -> &'static str {
        match self {
            Row::TextSpeed => tr(
                "How fast the words of a conversation appear. Enter always shows the rest of a line at once.",
            ),
            Row::BattleSpeed => tr("How long each move of a battle stays on screen."),
            Row::Effects => {
                tr("Fades between scenes, flashes and shaking. Off makes every change immediate.")
            }
            Row::Language => tr("The game's language. Auto follows your system or browser."),
            Row::Ai => tr(
                "An optional language model that gives people their own words. Enter to set it up.",
            ),
            Row::Export => {
                tr("Every save in a file, to keep a copy or to play in another browser.")
            }
            Row::Import => tr("Saves from a file exported before."),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Row::TextSpeed => tr("Text speed"),
            Row::BattleSpeed => tr("Battle speed"),
            Row::Effects => tr("Effects"),
            Row::Language => tr("Language"),
            Row::Ai => tr("AI"),
            Row::Export => tr("Export saves"),
            Row::Import => tr("Import saves"),
        }
    }
}

/// A speed setting as the player reads it.
fn speed_name(speed: &str) -> &'static str {
    match speed {
        "slow" => tr("slow"),
        "fast" => tr("fast"),
        "instant" => tr("instant"),
        _ => tr("normal"),
    }
}

/// What a click picks (see `Click::Pick`): a section, one of a row's arrows, one of its
/// choices (`CHOICES` numbers to a row), a key of the table, an answer to what the page
/// asks, or Back.
const SECTION: usize = 0;
const LESS: usize = 100;
const MORE: usize = 200;
const CHOICE: usize = 300;
const CHOICES: usize = 10;
pub(super) const TABLE: usize = 1000;
const ANSWER: usize = 9000;
const BACK: usize = 9999;

/// The width of the page drawn from the title.
const PAGE_W: u16 = 110;

pub struct SettingsUi {
    section: Section,
    /// The row under the keys; none while they are on the sections.
    cursor: Option<usize>,
    controls: Controls,
    pub full_screen: bool,
}

impl SettingsUi {
    pub fn new(app: &App, full_screen: bool) -> SettingsUi {
        SettingsUi::at(app, Section::Game, full_screen)
    }

    /// Open on one of the sections.
    pub fn at(app: &App, section: Section, full_screen: bool) -> SettingsUi {
        SettingsUi {
            section,
            cursor: None,
            controls: Controls::new(app),
            full_screen,
        }
    }

    pub fn section(&self) -> Section {
        self.section
    }

    /// The keys being changed.
    pub fn controls(&self) -> &Controls {
        &self.controls
    }

    fn rows(&self, app: &App) -> usize {
        match self.section {
            Section::Controls => self.controls.rows(app),
            s => s.rows().len(),
        }
    }

    fn turn(&mut self, d: usize) {
        let at = SECTIONS.iter().position(|s| *s == self.section);
        self.section = SECTIONS[(at.unwrap_or(0) + d) % SECTIONS.len()];
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>, key: &KeyEvent) -> Flow {
        if self.controls.listening() {
            self.controls.listen(key);
            return Flow::Stay;
        }
        if self.controls.ask().is_some() {
            return match act {
                Some(Act::Up | Act::Left) => self.controls.turn_answer(false),
                Some(Act::Down | Act::Right) => self.controls.turn_answer(true),
                Some(Act::Cancel) => self.controls.answer(app, None),
                Some(Act::Confirm) => {
                    let chosen = self.controls.chosen_answer();
                    self.controls.answer(app, chosen)
                }
                _ => Flow::Stay,
            };
        }
        let n = self.rows(app);
        match act {
            Some(Act::Cancel | Act::Menu) => return self.leave(app),
            // The sections are the row over the first.
            Some(Act::Up) => {
                self.cursor = match self.cursor {
                    None => Some(n - 1),
                    Some(k) => k.checked_sub(1),
                }
            }
            Some(Act::Down) => {
                self.cursor = match self.cursor {
                    None => Some(0),
                    Some(k) => Some(k + 1).filter(|k| *k < n),
                }
            }
            _ => match (self.cursor, act) {
                (None, Some(Act::Left)) => self.turn(SECTIONS.len() - 1),
                (None, Some(Act::Right)) => self.turn(1),
                (None, Some(Act::Confirm)) => self.cursor = Some(0),
                (Some(k), _) if self.section == Section::Controls => {
                    self.controls.key(app, k, act, key)
                }
                (Some(k), Some(Act::Left)) => self.change(app, k, -1),
                (Some(k), Some(Act::Right | Act::Confirm)) => self.change(app, k, 1),
                _ => {}
            },
        }
        self.keep_in(app);
        Flow::Stay
    }

    /// The cursor stays on the page when a row goes: Apply, once there is nothing to apply.
    fn keep_in(&mut self, app: &App) {
        let last = self.rows(app).saturating_sub(1);
        self.cursor = self.cursor.map(|k| k.min(last));
        self.controls.keep_slot(self.cursor);
    }

    /// Out of the settings, unless there are keys to apply or drop first.
    fn leave(&mut self, app: &App) -> Flow {
        if !self.controls.changed(app) {
            return Flow::Close;
        }
        self.controls.ask_about(Ask::Leave);
        Flow::Stay
    }

    pub fn pick(&mut self, app: &mut App, what: usize) -> Flow {
        if self.controls.ask().is_some() {
            return match what {
                ANSWER..BACK => self.controls.answer(app, Some(what - ANSWER)),
                _ => Flow::Stay,
            };
        }
        self.controls.stop_listening();
        match what {
            BACK => return self.leave(app),
            TABLE..ANSWER => {
                self.cursor = Some(self.controls.pick(app, what - TABLE));
            }
            CHOICE..TABLE => {
                let (k, i) = ((what - CHOICE) / CHOICES, (what - CHOICE) % CHOICES);
                self.cursor = Some(k);
                self.choose(app, k, i);
            }
            MORE..CHOICE => {
                self.cursor = Some(what - MORE);
                self.change(app, what - MORE, 1);
            }
            LESS..MORE => {
                self.cursor = Some(what - LESS);
                self.change(app, what - LESS, -1);
            }
            _ => {
                if let Some(s) = SECTIONS.get(what - SECTION) {
                    self.section = *s;
                    self.cursor = None;
                }
            }
        }
        self.keep_in(app);
        Flow::Stay
    }

    /// Row `k` is the `i`th of its choices.
    fn choose(&self, app: &mut App, k: usize, i: usize) {
        let mut s = app.ctx.settings.clone();
        match self.section.rows().get(k) {
            Some(Row::TextSpeed) if i < TEXT_SPEEDS.len() => s.text_speed = TEXT_SPEEDS[i].into(),
            Some(Row::BattleSpeed) if i < BATTLE_SPEEDS.len() => {
                s.battle_speed = BATTLE_SPEEDS[i].into()
            }
            Some(Row::Effects) => s.effects = i == 0,
            _ => return,
        }
        app.set_settings(s);
    }

    /// The next (or the one before) of what row `k` can be, or what its button does.
    fn change(&mut self, app: &mut App, k: usize, d: i32) {
        let Some(row) = self.section.rows().get(k) else {
            return;
        };
        let mut s = app.ctx.settings.clone();
        match row {
            Row::TextSpeed => s.text_speed = settings::cycle(&s.text_speed, &TEXT_SPEEDS, d),
            Row::BattleSpeed => {
                s.battle_speed = settings::cycle(&s.battle_speed, &BATTLE_SPEEDS, d)
            }
            Row::Effects => s.effects = !s.effects,
            Row::Language => s.language = settings::cycle(&s.language, &settings::LANGUAGES, d),
            Row::Ai => {
                let ai = super::aisettings::AiSettings::new(self.full_screen);
                app.queue.push(Mode::AiSettings(ai));
                return;
            }
            Row::Export => {
                let any = app
                    .ctx
                    .store
                    .as_ref()
                    .and_then(|st| st.latest().ok().flatten())
                    .is_some();
                if any {
                    app.page_ask = Some(super::PageAsk::Export);
                } else {
                    app.toast(tr("No saves to export yet."));
                }
                return;
            }
            Row::Import => {
                app.page_ask = Some(super::PageAsk::Import);
                return;
            }
        }
        app.set_settings(s);
    }

    // ---------------------------------------------------------------- drawing

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let (page, foot, big) = if self.full_screen {
            buf.set_style(area, app.ctx.theme.base());
            let frame = ui::centered(area, area.width.min(PAGE_W + 6), area.height.min(40));
            menu::window(app, buf, frame, Icon::Gear, tr("Settings"));
            let inner = Rect::new(
                frame.x + 1,
                frame.y + 1,
                frame.width.saturating_sub(2),
                frame.height.saturating_sub(2),
            );
            let foot_y = inner.bottom().saturating_sub(1);
            for x in inner.x..inner.right() {
                buf.set_string(x, foot_y.saturating_sub(1), "─", style(EDGE));
            }
            let page = Rect::new(
                inner.x + 2,
                inner.y + 1,
                inner.width.saturating_sub(4),
                foot_y.saturating_sub(2).saturating_sub(inner.y),
            );
            (page, Rect::new(page.x, foot_y, page.width, 1), false)
        } else {
            let place = menu::page_place(area);
            for y in place.cover.top()..place.cover.bottom() {
                let blank = " ".repeat(usize::from(place.cover.width));
                buf.set_string(place.cover.x, y, blank, on(TEXT, PANEL));
            }
            // The line over the keys, under the list too.
            let rule_y = place.foot.y.saturating_sub(1);
            for x in place.cover.x..place.cover.right() {
                buf.set_string(x, rule_y, "─", style(EDGE));
            }
            (place.page, place.foot, place.big)
        };
        let body = if self.full_screen {
            page
        } else {
            menu::page_header(
                app,
                buf,
                page,
                big,
                (Icon::Gear, tr("Settings"), self.about()),
            )
        };
        self.draw_page(app, buf, body, true);
        self.draw_foot(app, buf, foot);
        if let Some((question, answers, at)) = self.controls.question() {
            self.draw_question(app, buf, page, &question, &answers, at);
        }
    }

    /// The line under the title: when what is changed here counts.
    fn about(&self) -> &'static str {
        match self.section {
            Section::Controls => tr("What each key does."),
            _ => tr("Changes are saved at once, and they stay the same in every save."),
        }
    }

    /// The sections, and the rows of the one chosen. `focused`: the keys are on this page.
    pub fn draw_page(&self, app: &App, buf: &mut Buffer, area: Rect, focused: bool) {
        self.draw_sections(app, buf, area, focused);
        let body = Rect::new(
            area.x,
            area.y + 2,
            area.width,
            area.height.saturating_sub(2),
        );
        let cursor = self.cursor.filter(|_| focused);
        if self.section == Section::Controls {
            self.controls.draw(app, buf, body, cursor, focused);
        } else {
            self.draw_rows(app, buf, body, cursor, focused);
        }
    }

    fn draw_sections(&self, app: &App, buf: &mut Buffer, area: Rect, focused: bool) {
        let mut x = area.x;
        for (i, s) in SECTIONS.iter().enumerate() {
            let here = *s == self.section;
            let lit = here && focused && self.cursor.is_none();
            let text = format!("  {}  ", s.label());
            let w = text.chars().count() as u16;
            if x + w > area.right() {
                break;
            }
            let (ink, bg) = match (here, lit) {
                (_, true) => (LEMON, EDGE),
                (true, _) => (LEMON, PILL),
                _ => (TEXT, CARD),
            };
            buf.set_string(x, area.y, text, on(ink, bg));
            if focused {
                hit(app, Rect::new(x, area.y, w, 1), SECTION + i);
            }
            x += w + 1;
        }
    }

    /// Choices side by side, values between arrows, buttons; under them, what the chosen one
    /// does.
    fn draw_rows(
        &self,
        app: &App,
        buf: &mut Buffer,
        area: Rect,
        cursor: Option<usize>,
        focused: bool,
    ) {
        let s = &app.ctx.settings;
        let rows = self.section.rows();
        let step: u16 = if usize::from(area.height) >= rows.len() * 2 + 5 {
            2
        } else {
            1
        };
        // The same column in every section, so it does not jump from one to the next.
        let label_w = SECTIONS
            .iter()
            .flat_map(|s| s.rows())
            .map(|r| r.label().chars().count())
            .max()
            .unwrap_or(0) as u16;
        let val_x = area.x + 2 + (label_w + 4).max(24).min(area.width / 2);
        let language = match Lang::parse(&s.language) {
            Some(l) => l.name().to_string(),
            None => trf(
                "Auto ({language})",
                &[("language", app.ctx.system_lang.name())],
            ),
        };
        let card = Rect::new(area.x, area.y, area.width, rows.len() as u16 * step);
        buf.set_style(card.intersection(area), on(TEXT, CARD));
        for (k, row) in rows.iter().enumerate() {
            let y = area.y + k as u16 * step;
            if y >= area.bottom() {
                return;
            }
            let here = cursor == Some(k);
            let bg = if here { CARD_HI } else { CARD };
            band(app, buf, Rect::new(area.x, y, area.width, 1), here, bg);
            let ink = if here { LEMON } else { TEXT };
            buf.set_string(area.x + 2, y, row.label(), on(ink, bg));
            let choices = |buf: &mut Buffer, opts: &[(&str, bool)]| {
                let mut x = val_x;
                for (i, (name, on_it)) in opts.iter().enumerate() {
                    let text = format!(" {name} ");
                    let w = text.chars().count() as u16;
                    if x + w > area.right() {
                        break;
                    }
                    let st = if *on_it {
                        on(LEMON, PILL)
                    } else {
                        on(TEXT, LINE)
                    };
                    buf.set_string(x, y, &text, st);
                    if focused {
                        hit(app, Rect::new(x, y, w, 1), CHOICE + k * CHOICES + i);
                    }
                    x += w + 1;
                }
            };
            let arrows = |buf: &mut Buffer, value: &str| {
                let room = usize::from(area.right().saturating_sub(val_x));
                let text = format!("◂ {value} ▸");
                let w = text.chars().count().min(room) as u16;
                buf.set_stringn(val_x, y, text, room, on(RUNE, bg));
                if focused {
                    hit(app, Rect::new(val_x, y, 2.min(w), 1), LESS + k);
                    hit(
                        app,
                        Rect::new(val_x + 2.min(w), y, w.saturating_sub(2), 1),
                        MORE + k,
                    );
                }
            };
            match row {
                Row::TextSpeed => choices(
                    buf,
                    &TEXT_SPEEDS.map(|v| (speed_name(v), v == s.text_speed)),
                ),
                Row::BattleSpeed => choices(
                    buf,
                    &BATTLE_SPEEDS.map(|v| (speed_name(v), v == s.battle_speed)),
                ),
                Row::Effects => choices(buf, &[(tr("on"), s.effects), (tr("off"), !s.effects)]),
                Row::Language => arrows(buf, &language),
                Row::Ai => arrows(buf, &app.ai.status()),
                Row::Export | Row::Import => {
                    let text = if *row == Row::Export {
                        tr("to a file")
                    } else {
                        tr("from a file")
                    };
                    let w = text.chars().count() as u16 + 5;
                    let r = Rect::new(val_x, y, w, 1).intersection(area);
                    buf.set_style(r, on(TEXT, PILL));
                    app.surface.paint_fine(
                        buf,
                        Rect::new(val_x, y, 2, 1),
                        &Icon::Scroll.canvas(PILL),
                    );
                    buf.set_string(val_x + 3, y, text, on(TEXT, PILL));
                    if focused {
                        hit(app, r, MORE + k);
                    }
                }
            }
        }
        // What the chosen setting does.
        let Some(row) = cursor.and_then(|k| rows.get(k)) else {
            return;
        };
        let lines = wrap(row.help(), usize::from(area.width.saturating_sub(6)));
        let y = card.bottom() + 1;
        let help = Rect::new(area.x, y, area.width, lines.len() as u16 + 2);
        if help.bottom() <= area.bottom() {
            buf.set_style(help, on(TEXT, CARD));
            app.surface.paint_fine(
                buf,
                Rect::new(area.x + 1, y + 1, 2, 1),
                &Icon::Help.canvas(CARD),
            );
            for (k, l) in lines.iter().enumerate() {
                buf.set_string(area.x + 4, y + 1 + k as u16, l, on(TEXT, CARD));
            }
        }
    }

    /// The keys that work, in the same ink as the rest, and Back for the mouse.
    fn draw_foot(&self, app: &App, buf: &mut Buffer, r: Rect) {
        let k = &app.ctx.keys;
        let esc = cap(&k.label(Act::Cancel));
        let mut keys = vec![
            (tr("Up and Down").to_string(), tr("choose")),
            (tr("Left and Right").to_string(), tr("change")),
            (esc.clone(), tr("back")),
        ];
        if self.controls.listening() {
            keys = vec![("Esc".to_string(), tr("back"))];
        }
        let texts: Vec<String> = keys
            .iter()
            .map(|(k, what)| format!("{k}: {what}"))
            .collect();
        let button = format!(" {} ", tr("Back"));
        let button_w = button.chars().count() as u16;
        let button_x = r.right().saturating_sub(button_w);
        let words: u16 = texts.iter().map(|t| t.chars().count() as u16).sum();
        let gap = (button_x.saturating_sub(r.x + words) / texts.len() as u16).clamp(1, 4);
        let mut x = r.x;
        for t in &texts {
            let room = usize::from(button_x.saturating_sub(x + 1));
            buf.set_stringn(x, r.y, t, room, on(TEXT, PANEL));
            x += t.chars().count() as u16 + gap;
        }
        buf.set_string(button_x, r.y, button, on(TEXT, PILL));
        hit(app, Rect::new(button_x, r.y, button_w, 1), BACK);
    }

    /// What the page asks, in a window over it, with its answers one under the other.
    fn draw_question(
        &self,
        app: &App,
        buf: &mut Buffer,
        page: Rect,
        question: &str,
        answers: &[&str],
        at: usize,
    ) {
        let w = page.width.min(64);
        let lines = wrap(question, usize::from(w.saturating_sub(6)));
        let h = (lines.len() + answers.len()) as u16 + 5;
        let r = ui::centered(page, w, h.min(page.height));
        menu::window(app, buf, r, Icon::Keycap, tr("Controls"));
        for (k, l) in lines.iter().enumerate() {
            buf.set_string(r.x + 3, r.y + 2 + k as u16, l, on(TEXT, PANEL));
        }
        let top = r.y + 3 + lines.len() as u16;
        for (k, a) in answers.iter().enumerate() {
            let here = k == at;
            let bg = if here { CARD_HI } else { PANEL };
            let row = Rect::new(r.x + 2, top + k as u16, r.width.saturating_sub(4), 1);
            band(app, buf, row, here, bg);
            let ink = if here { LEMON } else { TEXT };
            buf.set_string(row.x + 2, row.y, *a, on(ink, bg));
            hit(app, row, ANSWER + k);
        }
    }
}

/// A click on `r` picks `what`.
pub(super) fn hit(app: &App, r: Rect, what: usize) {
    app.hits.borrow_mut().push((r, Click::Pick(what)));
}

/// A row's card, with the gold mark of the chosen one.
pub(super) fn band(app: &App, buf: &mut Buffer, r: Rect, here: bool, bg: crate::render::Rgb) {
    buf.set_style(r, on(TEXT, bg));
    if here {
        let mut mark = Canvas::new(CW, CH, bg);
        mark.fill_rect(0, 0, 2, CH as i32, GOLD);
        app.surface
            .paint_fine(buf, Rect::new(r.x, r.y, 1, 1), &mark);
    }
}

/// A button of the page: lit under the cursor, dim when it would do nothing.
pub(super) fn button(buf: &mut Buffer, r: Rect, text: &str, here: bool, works: bool) {
    let (ink, bg) = match (here, works) {
        (true, _) => (LEMON, EDGE),
        (_, true) => (TEXT, PILL),
        _ => (DIM, CARD),
    };
    buf.set_style(r, on(ink, bg));
    buf.set_string(r.x + 2, r.y, text, on(ink, bg));
}
