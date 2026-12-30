//! The small map in the top right corner of the map: it opens and closes with a key of its own
//! or a click, and leaves a mark with that key when closed. A mark like it, in the corner below,
//! brings back the side panel.

use super::kit::{AMBER, CARD_HI, LINE, cap, key_cap};
use super::sidebar::{Danger, zone_danger};
use super::view::{TILE, sky};
use super::{App, Click, Mode, Session};
use crate::input::Act;
use crate::render::png::{CH, CW};
use crate::render::{Canvas, Rgb};
use crate::ui::icons::Icon;
use crate::ui::{GOLD, INK, LEMON, PANEL, RED};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// A tile of the map, in pixels, at least and at most.
const TILE_MIN: i32 = 3;
const TILE_MAX: i32 = 8;
/// The most cells it takes, and the smallest map of the game it opens over.
const SIZE: (u16, u16) = (22, 9);
const ROOM: (u16, u16) = (66, 20);
/// Rows left free above it: the page's own buttons show there when the mouse moves.
const TOP: u16 = 2;
/// How much of it is left when the hero is under it or this many of the scene's pixels away.
const FAINT: f32 = 0.3;
const NEAR: i32 = 2 * TILE;

/// The game's map as painted: its cells, device pixels per pixel, picture and where the hero is.
pub struct Scene<'a> {
    pub area: Rect,
    pub zoom: u32,
    pub canvas: &'a Canvas,
    pub hero: (i32, i32),
}

pub fn draw(app: &App, s: &Session, buf: &mut Buffer, scene: &Scene) {
    let area = scene.area;
    // A room that is all on the screen needs no map of itself.
    let whole = s.field.width * TILE <= scene.canvas.width as i32
        && s.field.height * TILE <= scene.canvas.height as i32;
    let roomy = area.width >= ROOM.0 && area.height >= ROOM.1;
    let talking = app.talk().is_some();
    // It makes way for a conversation and for the name of a place.
    let here = roomy && !whole && !talking && s.banner.is_none();
    app.minimap_here.set(here);
    if here {
        let art = if app.ctx.settings.minimap {
            open(app, s)
        } else {
            mark(app, Icon::Map, Act::Minimap)
        };
        paint(app, buf, scene, art, Act::Minimap);
    }
    if !app.ctx.settings.panel && roomy && !talking {
        let art = mark(app, Icon::Panel, Act::Panel);
        paint(app, buf, scene, art, Act::Panel);
    }
}

/// Paint `art` at the right edge, the panel's mark at the bottom and the rest at the top: solid,
/// or faint over the hero. It answers a click like the key of `act`.
fn paint(app: &App, buf: &mut Buffer, scene: &Scene, mut art: Canvas, act: Act) {
    let area = scene.area;
    // It goes dark with the scene, which already has.
    app.fade_scene(&mut art);
    // Whole cells, against the right edge; around the picture the game shows.
    let (cw, ch) = app.surface.cell();
    let (cols, rows) = (
        art.width.div_ceil(CW) as u16,
        art.height.div_ceil(CH) as u16,
    );
    let y = if act == Act::Panel {
        area.bottom() - rows - 1
    } else {
        area.y + TOP
    };
    let at = Rect::new(area.right() - cols - 1, y, cols, rows);
    let mut c = Canvas::new(usize::from(cols) * CW, usize::from(rows) * CH, INK);
    let (fine, zoom) = ((cw / CW as u32).max(1), scene.zoom.max(1));
    let pad = |cells: u16, cell: u32, size: usize| {
        (u32::from(cells) * cell).saturating_sub(size as u32 * zoom) / 2
    };
    let left = pad(area.width, cw, scene.canvas.width);
    let top = pad(area.height, ch, scene.canvas.height);
    let scene_at = |x: usize, y: usize| {
        let dx = u32::from(at.x - area.x) * cw + x as u32 * fine + fine / 2;
        let dy = u32::from(at.y - area.y) * ch + y as u32 * fine + fine / 2;
        let (sx, sy) = (
            dx.saturating_sub(left) / zoom,
            dy.saturating_sub(top) / zoom,
        );
        (sx as usize, sy as usize)
    };
    // The hero under it, or about to be: it turns faint.
    let (l, t) = scene_at(c.width - art.width, 0);
    let (r, b) = scene_at(c.width - 1, art.height - 1);
    let (hx, hy) = scene.hero;
    let near = hx + TILE + NEAR > l as i32
        && hx - NEAR < r as i32
        && hy + TILE + NEAR > t as i32
        && hy - NEAR < b as i32;
    let start = c.width - art.width;
    for y in 0..c.height {
        for x in 0..c.width {
            let (sx, sy) = scene_at(x, y);
            let under = if sx < scene.canvas.width && sy < scene.canvas.height {
                scene.canvas.get(sx, sy)
            } else {
                INK
            };
            let over = x >= start && y < art.height;
            let col = match over.then(|| art.get(x - start, y)) {
                Some(p) if near => under.lerp(p, FAINT),
                Some(p) => p,
                None => under,
            };
            c.set(x as i32, y as i32, col);
        }
    }
    app.surface.paint_fine(buf, at, &c);
    if matches!(app.stack.last(), Some(Mode::Explore)) {
        app.hits.borrow_mut().push((at, Click::Key(act)));
    }
}

/// The key of `act` drawn as a key, on `ground`, unless the player has left it without one.
fn key(app: &App, act: Act, ground: Rgb) -> Option<Canvas> {
    let name = cap(&app.ctx.keys.label(act));
    let name: String = name.chars().take(5).collect();
    (!name.is_empty()).then(|| key_cap(&name, ground))
}

/// The map with its key in the bottom right corner.
fn open(app: &App, s: &Session) -> Canvas {
    let (w, h) = (usize::from(SIZE.0) * CW, usize::from(SIZE.1) * CH);
    let mut c = picture(app, s, (w as i32, h as i32));
    if let Some(k) = key(app, Act::Minimap, LINE) {
        let (x, y) = (c.width as i32 - k.width as i32, c.height as i32 - CH as i32);
        c.blit(&k, x - 2, y - 1);
    }
    c
}

/// The mark left by what is closed: its icon and its key, in a dark frame that stands out on
/// grass and on snow.
fn mark(app: &App, icon: Icon, act: Act) -> Canvas {
    let key = key(app, act, CARD_HI);
    let wide = 2 * CW + 8 + key.as_ref().map_or(0, |k| k.width + 3);
    let mut c = Canvas::new(wide, CH + 6, LINE);
    c.fill_rect(1, 1, wide as i32 - 2, CH as i32 + 4, CARD_HI);
    c.blit(&icon.canvas(CARD_HI), 4, 3);
    if let Some(k) = key {
        c.blit(&k, 2 * CW as i32 + 7, 3);
    }
    c
}

/// The area around the party in a rounded frame of at most `w` x `h` pixels: each tile a small
/// square of its ground colour, people in yellow, chests in gold and the hero a blinking white
/// square. Tiles are as large as lets the whole map fit, from `TILE_MIN` to `TILE_MAX` pixels,
/// and the frame closes around them; a larger map is centred on the hero.
fn picture(app: &App, s: &Session, (w, h): (i32, i32)) -> Canvas {
    let content = &app.ctx.content;
    let f = &s.field;
    let g = &s.g;
    let (iw, ih) = (w - 6, h - 6);
    let tile = (iw / f.width.max(1))
        .min(ih / f.height.max(1))
        .clamp(TILE_MIN, TILE_MAX);
    // The tiles shown: the whole map, or as much of it as fits.
    let (vw, vh) = ((iw / tile).min(f.width), (ih / tile).min(f.height));
    let start = |pos: i32, size: i32, view: i32| (pos - view / 2).clamp(0, (size - view).max(0));
    let (ox, oy) = (start(g.x, f.width, vw), start(g.y, f.height, vh));
    // A frame three pixels thick with round corners.
    let (fw, fh) = (vw * tile + 6, vh * tile + 6);
    let mut c = Canvas::new(fw as usize, fh as usize, LINE);
    for (x, y) in [(0, 0), (fw - 1, 0), (0, fh - 1), (fw - 1, fh - 1)] {
        c.set(x, y, PANEL);
    }
    c.fill_rect(3, 3, fw - 6, fh - 6, INK);
    let (px, py) = (3, 3);
    let look = app.ctx.art.look(f.biome.as_deref(), sky(s));
    let scene = &look.scene;
    // Zones harder than the party are tinted, so danger shows before the party walks in.
    let dangers: Vec<(&str, Option<Danger>)> = f
        .zones(content)
        .iter()
        .map(|z| {
            let d = zone_danger(z, content, g).map(|(_, d)| d);
            (z.id.as_str(), d)
        })
        .collect();
    let danger_at = |x: i32, y: i32| {
        let z = f.zone(content, x, y)?;
        dangers
            .iter()
            .find(|(id, _)| *id == z.id)
            .and_then(|(_, d)| *d)
    };
    let chests = content.map(&f.map_id).def.chests.iter();
    let untold: Vec<&str> = (chests.filter(|c| c.off_map).map(|c| c.id.as_str())).collect();
    for ty in 0..vh {
        for tx in 0..vw {
            let (mx, my) = (ox + tx, oy + ty);
            let Some(idx) = f.tile(mx, my) else {
                continue;
            };
            let mut col = scene.named(&content.tile(idx).color);
            match danger_at(mx, my) {
                Some(Danger::Risky) => col = col.lerp(AMBER, 0.3),
                Some(Danger::Deadly) => col = col.lerp(RED, 0.45),
                _ => {}
            }
            // Not one still under the trees: it would tell of the way to it.
            let in_wood = content.tile(idx).forest.is_some();
            if f.chest_at(mx, my).is_some_and(|ch| {
                !in_wood
                    && !ch.hidden
                    && !untold.contains(&ch.id.as_str())
                    && ch.breaks.is_none()
                    && ch.opens()
                    && !g.chests.contains(&ch.id)
            }) {
                col = GOLD;
            }
            if f.npc_at(mx, my).is_some() {
                col = LEMON;
            }
            c.fill_rect(px + tx * tile, py + ty * tile, tile, tile, col);
        }
    }
    let (hx, hy) = (px + (g.x - ox) * tile, py + (g.y - oy) * tile);
    if (app.frame / 15).is_multiple_of(2) {
        c.fill_rect(hx - 1, hy - 1, tile + 2, tile + 2, LINE);
        c.fill_rect(hx, hy, tile, tile, Rgb(255, 255, 255));
    }
    c
}
