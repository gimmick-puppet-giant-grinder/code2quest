//! Title screen and the load screen.

pub use super::create::Create;
use super::menu::slot_label;
use super::options::SettingsUi;
use super::{App, Ctx, Flow, Mode};
use crate::input::Act;
use crate::lang::{tr, trf};
use crate::render::title::STAGE_H;
use crate::render::{Canvas, DrawOpts};
use crate::ui::{self, INK};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

pub struct Title {
    cursor: usize,
    pub age: u64,
    note: String,
}

impl Title {
    pub fn new(ctx: &Ctx) -> Title {
        // With a save, the cursor starts on Continue.
        let has_save = ctx
            .store
            .as_ref()
            .and_then(|s| s.latest().ok().flatten())
            .is_some();
        Title {
            cursor: usize::from(has_save),
            age: 0,
            note: String::new(),
        }
    }

    /// The main menu as shown: Continue only when a save exists.
    pub fn entries(app: &App) -> Vec<&'static str> {
        let has_save = app
            .ctx
            .store
            .as_ref()
            .and_then(|s| s.latest().ok().flatten())
            .is_some();
        // The order of the spec's main menu; Continue only when there is something to continue,
        // Load only where games are saved. The online version has no AI yet and no way out of
        // the page but closing it.
        let online = cfg!(target_arch = "wasm32");
        let mut v = vec!["New Game"];
        if has_save {
            v.push("Continue");
        }
        if app.ctx.store.is_some() {
            v.push("Load Game");
        }
        v.push("Settings");
        if !online {
            v.push("AI Configuration");
        }
        v.push("Credits");
        if !online {
            v.push("Exit");
        }
        v
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        let entries = Self::entries(app);
        let n = entries.len();
        match act {
            Some(Act::Up) => self.cursor = (self.cursor + n - 1) % n,
            Some(Act::Down) => self.cursor = (self.cursor + 1) % n,
            Some(Act::Cancel) => self.cursor = n - 1,
            Some(Act::Confirm) => match entries[self.cursor.min(n - 1)] {
                "Continue" => {
                    let latest = app
                        .ctx
                        .store
                        .as_ref()
                        .and_then(|s| s.latest().ok().flatten());
                    if let Some(info) = latest {
                        match load(app, info.slot) {
                            Ok(()) => return Flow::Close,
                            Err(e) => self.note = e,
                        }
                    }
                }
                "New Game" => {
                    // A story that makes the hero in its opening frames starts at once.
                    if app.ctx.content.opening_creates_hero() {
                        Create::new(app).start(app);
                        return Flow::Close;
                    }
                    return Flow::Swap(Mode::Create(Box::new(Create::new(app))));
                }
                "Load Game" => app.queue.push(Mode::Slots(Slots {
                    cursor: 0,
                    full_screen: true,
                    note: String::new(),
                })),
                "Settings" => app
                    .queue
                    .push(Mode::Settings(Box::new(SettingsUi::new(app, true)))),
                "AI Configuration" => app
                    .queue
                    .push(Mode::AiSettings(super::aisettings::AiSettings::new(true))),
                "Credits" => app.queue.push(Mode::Card(super::Card::new(
                    super::CardKind::Credits,
                    tr("Credits"),
                    super::title_credits(),
                ))),
                _ => app.quit = true,
            },
            _ => {}
        }
        Flow::Stay
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        buf.set_style(area, t.base());
        let entries = Self::entries(app);
        // The scene fills the whole screen; the menu lies over it on a veil.
        let (zoom, c) = title_canvas(app, area, self.age);
        app.surface.paint_at(buf, area, zoom, &c);
        // A failed load says why; otherwise the store says why saving is off or what it repaired.
        let note = if self.note.is_empty() {
            app.ctx
                .store_error
                .as_ref()
                .map(|e| e.text())
                .or_else(|| {
                    app.ctx
                        .store
                        .as_ref()
                        .and_then(|s| s.recovered.as_ref())
                        .map(|r| r.text())
                })
                .unwrap_or_default()
        } else {
            self.note.clone()
        };
        let rows = entries.len() as u16 + u16::from(!note.is_empty());
        // As wide as its longest line, the note included, with two cells each side.
        let widest = entries
            .iter()
            .map(|e| label(e).chars().count() + 2)
            .chain([note.chars().count()])
            .max()
            .unwrap_or(0);
        let w = (widest as u16 + 4).max(24).min(area.width);
        let h = (rows + 2).min(area.height);
        let menu = Rect::new(
            area.x + (area.width - w) / 2,
            area.bottom().saturating_sub(h + 4).max(area.y),
            w,
            h,
        );
        veiled(app, buf, menu);
        for (i, e) in entries.iter().enumerate() {
            buf.set_line(
                menu.x + 2,
                menu.y + 1 + i as u16,
                &t.row(label(e), i == self.cursor.min(entries.len() - 1), true),
                menu.width.saturating_sub(4),
            );
        }
        if !note.is_empty() {
            buf.set_stringn(
                menu.x + 2,
                menu.y + 1 + entries.len() as u16,
                &note,
                usize::from(menu.width.saturating_sub(4)),
                t.gold(),
            );
        }
        // The keys, along the bottom.
        let confirm = super::kit::cap(&app.ctx.keys.label(Act::Confirm));
        let keys = format!(
            "{}: {}   {confirm}: {}",
            tr("Up and Down"),
            tr("choose"),
            tr("confirm")
        );
        let foot = ui::centered(area, keys.chars().count() as u16 + 4, 1);
        let foot = Rect::new(foot.x, area.bottom().saturating_sub(2), foot.width, 1);
        veiled(app, buf, foot);
        buf.set_stringn(
            foot.x + 2,
            foot.y,
            &keys,
            usize::from(foot.width.saturating_sub(4)),
            t.text(),
        );
        let v = format!(" v{} ", crate::GAME_VERSION);
        let tag = Rect::new(
            area.right().saturating_sub(v.len() as u16),
            area.bottom().saturating_sub(1),
            (v.len() as u16).min(area.width),
            1.min(area.height),
        );
        veiled(app, buf, tag);
        buf.set_stringn(tag.x, tag.y, v, usize::from(tag.width), t.dim());
    }
}

/// A title menu entry as the player reads it.
fn label(entry: &str) -> &'static str {
    match entry {
        "New Game" => tr("New Game"),
        "Continue" => tr("Continue"),
        "Load Game" => tr("Load Game"),
        "Settings" => tr("Settings"),
        "AI Configuration" => tr("AI Configuration"),
        "Credits" => tr("Credits"),
        _ => tr("Exit"),
    }
}

/// Blank cells over the art, on a veil: the art shows through their background, dimmed.
pub(super) fn veiled(app: &App, buf: &mut Buffer, area: Rect) {
    let area = area.intersection(buf.area);
    for pos in area.positions() {
        buf[pos].reset();
    }
    buf.set_style(area, app.ctx.theme.base());
    app.surface.veil(area);
}

/// The title art, the night scene with the wordmark over its sky, and its zoom: it covers
/// the whole of `area`, cut at the edges, at full resolution.
fn title_canvas(app: &App, area: Rect, age: u64) -> (u32, Canvas) {
    let art = &app.ctx.art;
    let (zoom, (cw, ch)) = app.surface.cover_height(area, STAGE_H as u32);
    let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);
    if let Some(def) = &art.title {
        // The layered scene, at the game's 30 frames a second.
        def.draw(art, &mut c, age * 1000 / 30, !app.ctx.settings.effects);
        return (zoom, c);
    }
    if let Some(scene) = art.sprite("title_scene") {
        let frame = scene.frame_or_first("base");
        let (sw, sh) = (scene.width as i32, scene.height as i32);
        // Centred and cropped at the sides, standing on the bottom; beyond its edges the
        // scene's own border pixels continue, so wide and tall screens look intentional.
        let sx = (cw - sw) / 2;
        let sy = ch - sh;
        // The edge columns are dithered, so they continue in pairs to keep the checker.
        let edge = |x: i32| {
            if x < 0 {
                x.rem_euclid(2)
            } else if x >= sw {
                sw - 2 + (x - sw).rem_euclid(2)
            } else {
                x
            }
        };
        let px = |x: i32, y: i32| {
            frame.pixels[(y.clamp(0, sh - 1) * sw + edge(x)) as usize]
                .map(|i| art.palette.colors[i as usize])
                .unwrap_or(INK)
        };
        for y in 0..ch {
            for x in 0..cw {
                c.set(x, y, px(x - sx, y - sy));
            }
        }
    }
    // The big logo only when the whole scene fits below it, so it never hides the moon.
    let name = if ch >= 114 { "logo" } else { "logo_small" };
    if let Some(l) = art.sprite(name).or_else(|| art.sprite("logo")) {
        let lx = (cw - l.width as i32) / 2;
        // The logo floats gently.
        let bob = if (age / 30).is_multiple_of(2) { 0 } else { 1 };
        c.draw(&art.palette, l, "base", lx, 2 + bob, DrawOpts::default());
    }
    (zoom, c)
}

/// Load a slot and start playing it.
pub fn load(app: &mut App, slot: i64) -> Result<(), String> {
    let Some(store) = app.ctx.store.as_ref() else {
        return Err(tr("Saving is not available.").into());
    };
    match store.load(slot) {
        Ok(Some(g)) => {
            app.begin(g, None);
            app.toast(tr("Welcome back."));
            Ok(())
        }
        Ok(None) => Err(tr("That slot is empty.").into()),
        Err(e) => Err(trf("Could not load: {error}", &[("error", &e.to_string())])),
    }
}

pub struct Slots {
    cursor: usize,
    pub full_screen: bool,
    note: String,
}

impl Slots {
    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        match act {
            Some(Act::Cancel) => return Flow::Close,
            Some(Act::Up) => self.cursor = (self.cursor + 5) % 6,
            Some(Act::Down) => self.cursor = (self.cursor + 1) % 6,
            Some(Act::Confirm) => match load(app, self.cursor as i64) {
                Ok(()) => return Flow::Close,
                Err(e) => self.note = e,
            },
            _ => {}
        }
        Flow::Stay
    }

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let rect = ui::centered(area, 70, 12);
        let inner = t.frame(buf, rect, tr("Load Game"));
        let infos = app
            .ctx
            .store
            .as_ref()
            .and_then(|s| s.list().ok())
            .unwrap_or_default();
        for slot in 0..6i64 {
            let label = match infos.iter().find(|i| i.slot == slot) {
                Some(i) => slot_label(i),
                None if slot == 0 => tr("Auto   (empty)").into(),
                None => trf("Slot {n}   (empty)", &[("n", &slot.to_string())]),
            };
            buf.set_line(
                inner.x,
                inner.y + slot as u16,
                &t.row(label, slot as usize == self.cursor, true),
                inner.width,
            );
        }
        buf.set_stringn(
            inner.x,
            inner.y + 8,
            if self.note.is_empty() {
                tr("Enter: load   Esc: back")
            } else {
                &self.note
            },
            inner.width as usize,
            if self.note.is_empty() {
                t.dim()
            } else {
                t.gold()
            },
        );
    }
}
