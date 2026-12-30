//! Drawing the exploration screen: the map as pixel art, the party and NPCs, day and night
//! light, and the sidebar.

use super::mapdraw::Item;
use super::{App, PLACE_STEP_FRAMES, STAIR_FRAMES, Session, coffin};
use crate::content::MapKind;
use crate::field::NPC_STEP_FRAMES;
use crate::game::{Character, DayPhase, Dir};
use crate::lang::{tr, trf};
use crate::render::Light;
use crate::render::png::{CH, CW};
use crate::render::{Art, Canvas, DrawOpts, Rgb, Sky, Sprite};
use crate::ui::icons::Icon;
use crate::ui::{GOLD, INK, RUNE};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};

pub const TILE: i32 = 16;

/// The colour torches, runes and the merchants' cart lamp tint what they light: amber, warmer
/// than the text's lemon.
const LANTERN: Rgb = Rgb(0xf7, 0xc0, 0x6a);

/// Palette-key recolour pairs as palette indices for the canvas.
pub fn recolor_map(art: &Art, pairs: &[(char, char)]) -> Vec<(u8, u8)> {
    pairs
        .iter()
        .filter_map(|(a, b)| Some((art.palette.index(*a)?, art.palette.index(*b)?)))
        .collect()
}

pub fn dir_frame(dir: Dir, step: bool) -> String {
    format!("{}_{}", dir.name(), if step { 1 } else { 0 })
}

/// How a person is moving, for picking a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Standing. `bob` shows the step frame for a moment (people with only two frames per
    /// direction); `beat` counts the idle animation's beats.
    Still { bob: bool, beat: u64 },
    /// Walking. `step` is the two-frame pose (the step frame on every other tile); `quarter`
    /// is the place in a two-tile cycle, 0 to 3, for people with four frames per direction.
    Walk { step: bool, quarter: u32 },
}

/// A member of the party on the way to the next tile, `left` of the step's `frames` still to
/// go. `odd` changes with every tile, so each tile is one step, with the other foot.
fn stepping(odd: bool, left: u32, frames: u32) -> Motion {
    Motion::Walk {
        step: odd,
        quarter: 2 * u32::from(odd) + u32::from(left * 2 <= frames),
    }
}

/// The frame a person shows. Every person has `<dir>_0` and `<dir>_1`. With `<dir>_2` or
/// `<dir>_3` too the walk has four frames, `_0` standing in for a missing `_2` and `_1` for a
/// missing `_3`. `<dir>_idle_0` and `<dir>_idle_1` are an optional idle animation.
pub fn person_frame(sp: Option<&Sprite>, dir: Dir, motion: Motion) -> String {
    let d = dir.name();
    let has = |f: &str| sp.is_some_and(|s| s.frame(f).is_some());
    match motion {
        Motion::Walk { quarter, .. } if has(&format!("{d}_2")) || has(&format!("{d}_3")) => {
            let q = quarter % 4;
            let want = format!("{d}_{q}");
            if has(&want) {
                want
            } else {
                format!("{d}_{}", q % 2)
            }
        }
        Motion::Walk { step, .. } => dir_frame(dir, step),
        Motion::Still { beat, .. } if has(&format!("{d}_idle_0")) => {
            let second = format!("{d}_idle_1");
            if beat % 2 == 1 && has(&second) {
                second
            } else {
                format!("{d}_idle_0")
            }
        }
        Motion::Still { bob, .. } => dir_frame(dir, bob),
    }
}

/// A member of the party on the map: on their feet, or in a coffin that slides along.
fn member_item(
    app: &App,
    s: &Session,
    c: &Character,
    at: (i32, i32),
    facing: Dir,
    motion: Motion,
) -> Item {
    let art = &app.ctx.art;
    let open = coffin::is_open(app, s, &c.id);
    if c.alive() && !open {
        let frame = person_frame(art.sprite(&c.sprite), facing, motion);
        return person_item(art, &c.sprite, recolor_map(art, &c.recolor), at, frame);
    }
    let frame = if open {
        "open".to_string()
    } else {
        dir_frame(facing, false)
    };
    let tint = recolor_map(art, &[(coffin::RIBBON, coffin::ribbon(&c.id, &c.recolor))]);
    person_item(art, coffin::SPRITE, tint, at, frame)
}

/// A person whose tile has its top left at world pixel (`x`, `y`), step offset included. The
/// sprite stands centred on the tile with its feet on the tile's bottom edge, whatever its
/// size: a taller one reaches up into the tile above and a wider one spills over both sides,
/// without taking more room on the map. It is sorted by its feet like everything else.
/// The sprite a chest is drawn with. One with a look is that tile (an old pot, a hollow
/// tree), found or not, and never a chest; a glint is gone once found. One without is a
/// chest, and a hidden one never shows: what it was hidden in stays as it is.
pub fn chest_sprite<'c>(
    content: &'c crate::content::Content,
    chest: &crate::field::FieldChest,
    opened: bool,
) -> Option<&'c str> {
    if !chest.shown(opened) {
        return None;
    }
    match &chest.look {
        Some(look) => {
            let tile = if opened {
                chest.look_open.as_ref().unwrap_or(look)
            } else {
                look
            };
            let t = *content.tile_index.get(tile)?;
            Some(&content.tile(t).sprite)
        }
        None if opened => Some("chest_open"),
        None => Some("chest_closed"),
    }
}

/// The bubble with a "!" in it, drawn by the art (assets/sprites/ui/emotes.sprite). Without
/// it the hop shows on its own.
const EMOTE_SPRITE: &str = "emote_bang";

/// How far a person's shadow reaches past their feet on each side, in pixels.
const SHADOW_PAST_FEET: i32 = 5;

fn person_width(art: &Art, sprite: &str) -> i32 {
    art.sprite(sprite).map_or(TILE, |s| s.width as i32)
}

pub fn person_item(
    art: &Art,
    sprite: &str,
    recolor: Vec<(u8, u8)>,
    (x, y): (i32, i32),
    frame: String,
) -> Item {
    let sp = art.sprite(sprite);
    let (w, h) = sp.map_or((TILE, TILE), |s| (s.width as i32, s.height as i32));
    let feet = y + TILE;
    let left = x + TILE / 2 - w / 2;
    // The shadow lies under the feet and a little past them, within the sprite: a rod or a
    // staff held out wide does not widen it. For a sprite of a person's usual width it
    // spans the whole sprite.
    let (lo, hi) = sp.and_then(|s| s.feet).map_or((0, w - 1), |(a, b)| {
        (
            (a as i32 - SHADOW_PAST_FEET).max(0),
            (b as i32 + SHADOW_PAST_FEET).min(w - 1),
        )
    });
    Item {
        feet,
        x: left,
        y: feet - h,
        sprite: sprite.to_string(),
        frame,
        recolor,
        shadow: Some((
            left + (lo + hi + 1) / 2,
            feet - 1,
            ((hi - lo + 1) * 5 / 16).max(3),
        )),
        scenery: false,
        lit: false,
    }
}

/// The map and, on wide screens, the sidebar to its right; narrow screens have a status line
/// under the map instead. With the panel hidden (`panel` false) there is neither: the map
/// takes the whole area. Windows opened over the map stay inside the map, so the sidebar
/// keeps showing whole, except where it crowds the map (see `panel_crowds`).
pub fn layout(area: Rect, panel: bool) -> (Rect, Option<Rect>) {
    if !panel {
        return (area, None);
    }
    if area.width >= 100 && area.height >= 20 {
        let sw = 32;
        (
            Rect::new(area.x, area.y, area.width - sw, area.height),
            Some(Rect::new(area.right() - sw, area.y, sw, area.height)),
        )
    } else {
        (
            Rect::new(area.x, area.y, area.width, area.height.saturating_sub(2)),
            None,
        )
    }
}

/// Whether the panel would take more than a quarter of the width of `area`.
pub fn panel_crowds(area: Rect) -> bool {
    layout(area, true)
        .1
        .is_some_and(|side| side.width * 4 > area.width)
}

pub fn draw_explore(app: &App, buf: &mut Buffer, area: Rect) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let t = &app.ctx.theme;
    let panel = app.ctx.settings.panel;
    let (map_area, side) = layout(area, panel);
    let zoom = zoom(app, &s.field, area);
    app.lift_to.set(lift_for(app, s, area, map_area, zoom));
    let mut canvas = map_canvas_at(app, s, map_area, zoom, app.lift);
    super::banner::draw(app, &mut canvas);
    app.fade_scene(&mut canvas);
    app.surface.paint_at(buf, map_area, zoom, &canvas);
    let (hero, cam) = (hero_at(s), camera(s, app.surface.size(map_area, zoom)));
    let scene = super::minimap::Scene {
        area: map_area,
        zoom,
        canvas: &canvas,
        hero: (hero.0 - cam.0, hero.1 - cam.1 - app.lift),
    };
    super::minimap::draw(app, s, buf, &scene);
    match side {
        Some(r) => super::sidebar::draw(app, s, buf, r),
        None if !panel => {}
        None => {
            let line = Rect::new(area.x, area.bottom().saturating_sub(2), area.width, 2);
            let g = &s.g;
            let hero = g.hero();
            let d = hero.derive(&app.ctx.content);
            let text = vec![
                Line::from(vec![
                    Span::styled(format!(" {} ", s.field.name), t.title()),
                    Span::styled(format!(" {} ", g.time.clock()), t.dim()),
                    Span::styled(format!(" {}{} ", g.gold, tr("g")), t.gold()),
                    Span::styled(
                        format!(" {} {}/{} ", tr("HP"), hero.hp, d.max_hp),
                        t.hp_style(hero.hp, d.max_hp),
                    ),
                ]),
                Line::styled(s.log.back().cloned().unwrap_or_default(), t.dim()),
            ];
            Paragraph::new(text).style(t.base()).render(line, buf);
        }
    }
}

/// Pixel position offset of something stepping (moved this many frames ago).
fn step_offset(dir: Dir, left: u32, total: u32) -> (i32, i32) {
    let (dx, dy) = dir.delta();
    let k = (left as i32 * TILE) / total.max(1) as i32;
    (-dx * k, -dy * k)
}

/// The sky as the map shows it: outdoors it follows the clock minute by minute.
pub fn sky(s: &Session) -> Sky {
    if s.field.open_sky() {
        Sky::at(s.g.time.of_day())
    } else {
        Sky::DAY
    }
}

/// How much of a map the view aims to show: more of a wide one, drawn smaller.
pub fn aim(f: &crate::field::Field) -> (u32, u32) {
    if f.wide {
        crate::render::surface::AIM_WIDE
    } else {
        crate::render::surface::AIM
    }
}

/// How much larger than a town a room may be drawn, in whole steps of the zoom.
const ROOM_STEPS: u32 = 2;

/// How many steps closer the map may come when the panel closes, outdoors and in a room that
/// still fits whole. At 0 the zoom stays as it is beside the panel, and more of the map shows.
const CLOSER_OUTDOORS: u32 = 0;
const CLOSER_INDOORS: u32 = 1;

/// The size of a room in art pixels; None outdoors.
fn room(f: &crate::field::Field) -> Option<(u32, u32)> {
    matches!(f.kind, MapKind::Interior | MapKind::Dungeon)
        .then(|| ((f.width * TILE) as u32, (f.height * TILE) as u32))
}

/// Rows of letters the window is measured in for the zoom of a town, and the fewest rows and
/// columns.
const MEASURE_ROWS: u32 = 45;
const MEASURE_MIN: (u32, u32) = (100, 34);

/// Device pixels per art pixel for a town or the open land. It follows the window alone: the
/// room beside a panel in letters of about a forty-fifth of its height, whatever the size of
/// the letters on the screen, so larger ones never change how large the world is drawn.
fn town_zoom(app: &App, f: &crate::field::Field, screen: Rect) -> u32 {
    let (w, h) = app.surface.window_over(screen);
    let grid = |s: u32| (w / (CW as u32 * s), h / (CH as u32 * s));
    let scale = (1..=h.div_ceil(CH as u32 * MEASURE_MIN.1).max(1))
        .filter(|&s| grid(s).0 >= MEASURE_MIN.0 && grid(s).1 >= MEASURE_MIN.1)
        .min_by_key(|&s| (grid(s).1.abs_diff(MEASURE_ROWS), std::cmp::Reverse(s)))
        .unwrap_or(1);
    let (cols, rows) = grid(scale);
    let beside = layout(Rect::new(0, 0, cols as u16, rows as u16), true).0;
    let (aim_w, aim_h) = aim(f);
    let across = u32::from(beside.width) * CW as u32 * scale / aim_w;
    let down = u32::from(beside.height) * CH as u32 * scale / aim_h;
    across.min(down).max(1)
}

/// Device pixels per art pixel for a map over `area` where a town has `usual`. A room indoors
/// that fits whole is drawn as large as it still does, up to `ROOM_STEPS` past the zoom of a
/// town; one that does not fit is drawn like a town.
fn zoom_over(app: &App, f: &crate::field::Field, area: Rect, usual: u32) -> u32 {
    match room(f) {
        None => usual,
        Some(room) => (app.surface.fitting(area, room))
            .min(usual + ROOM_STEPS)
            .max(usual),
    }
}

/// Device pixels per art pixel for the map on a screen of `screen`: with the panel closed, the
/// zoom it has beside the panel, or up to `CLOSER_OUTDOORS` or `CLOSER_INDOORS` more.
pub fn zoom(app: &App, f: &crate::field::Field, screen: Rect) -> u32 {
    let open = zoom_over(app, f, layout(screen, true).0, town_zoom(app, f, screen));
    if app.ctx.settings.panel {
        return open;
    }
    let most = match room(f) {
        None => app.surface.zoom(screen, aim(f)).min(open + CLOSER_OUTDOORS),
        Some(room) => (app.surface.fitting(screen, room)).min(open + CLOSER_INDOORS),
    };
    most.max(open)
}

/// The visible part of the map alone over `area`, with nothing beside it.
pub fn map_canvas(app: &App, s: &Session, area: Rect) -> Canvas {
    let usual = app.surface.zoom(area, aim(&s.field));
    map_canvas_at(app, s, area, zoom_over(app, &s.field, area, usual), 0)
}

/// Where the hero stands in art pixels, a step in progress included.
fn hero_at(s: &Session) -> (i32, i32) {
    let (mut px, mut py) = (s.g.x * TILE, s.g.y * TILE);
    if let Some(w) = &s.walk {
        let frames = s.step_frames();
        let left = frames.saturating_sub(w.frame);
        let (ox, oy) = step_offset(s.g.facing, left, frames);
        px += ox;
        py += oy;
    }
    (px, py)
}

/// The top left of a view of `cw` x `ch` art pixels: around the hero, short of the map's edges,
/// or with a smaller map in the middle.
fn camera(s: &Session, (cw, ch): (i32, i32)) -> (i32, i32) {
    let (px, py) = hero_at(s);
    let along = |map: i32, view: i32, at: i32| {
        if map <= view {
            -(view - map) / 2
        } else {
            (at + TILE / 2 - view / 2).clamp(0, map - view)
        }
    };
    let f = &s.field;
    (
        along(f.width * TILE, cw, px),
        along(f.height * TILE, ch, py),
    )
}

/// Art pixels left between the feet of whoever talks and the box of the words.
const OVER_BOX: i32 = 2;

/// How far the view has to rise, in art pixels, for the hero and whoever speaks to stand whole
/// over the box of a conversation. It does not come down again before the conversation ends.
fn lift_for(app: &App, s: &Session, screen: Rect, map_area: Rect, zoom: u32) -> i32 {
    let Some(talk) = app.talk() else {
        return 0;
    };
    let room = if panel_crowds(screen) {
        screen
    } else {
        map_area
    };
    let size = app.surface.size(map_area, zoom);
    let top = room.bottom() - super::talk::box_rows(room);
    let rows = i32::from(top.saturating_sub(map_area.y).min(map_area.height));
    let shown = rows * size.1 / i32::from(map_area.height.max(1));
    // Whoever speaks stands on the map or walks in the line behind the hero.
    let line = super::follow::line(s);
    let party = super::follow::members(&s.g).into_iter().zip(&line);
    let speaker = (s.field.npcs.iter().map(|n| (n.npc.as_str(), n.y)))
        .chain(party.map(|(c, f)| (c.id.as_str(), f.at.1)))
        .find(|(id, _)| talk.speaking() == Some(id))
        .map_or(0, |(_, y)| y * TILE);
    let feet = hero_at(s).1.max(speaker) + TILE;
    let most = size.1 - shown + OVER_BOX;
    (feet + OVER_BOX - camera(s, size).1 - shown)
        .max(app.lift_to.get())
        .clamp(0, most)
}

/// The rows of the screen, in device pixels, between which the map shows a cell of row `y`.
pub fn row_on_screen(app: &App, s: &Session, screen: Rect, y: i32) -> (i32, i32) {
    let area = layout(screen, app.ctx.settings.panel).0;
    let zoom = zoom(app, &s.field, screen);
    let top = y * TILE - camera(s, app.surface.size(area, zoom)).1 - app.lift;
    let z = zoom as i32;
    (top * z, (top + TILE) * z)
}

/// Render the visible part of the map into a canvas of `app.surface.size(area, zoom)` pixels.
/// The view is `lift` art pixels lower on the map than around the hero.
fn map_canvas_at(app: &App, s: &Session, area: Rect, zoom: u32, lift: i32) -> Canvas {
    let art = &app.ctx.art;
    let content = &app.ctx.content;
    let (cw, ch) = app.surface.size(area, zoom);
    let mut c = Canvas::new(cw.max(1) as usize, ch.max(1) as usize, INK);
    let f = &s.field;
    let g = &s.g;
    // The scene's clock, still while the screen goes dark.
    let clock = app.scene_frame();

    let walking = s.walk.as_ref();
    let frames = s.step_frames();
    let (map_w, map_h) = (f.width * TILE, f.height * TILE);
    let (px, py) = hero_at(s);
    let (cam_x, cam_y) = camera(s, (cw, ch));
    let cam_y = cam_y + lift;

    let x0 = cam_x.div_euclid(TILE);
    let y0 = cam_y.div_euclid(TILE);
    let x1 = (cam_x + cw).div_euclid(TILE);
    let y1 = (cam_y + ch).div_euclid(TILE);
    let win = (x0, y0, x1, y1);
    let look = art.look(f.biome.as_deref(), sky(s));
    // Moonlight, sparkles and fireflies: the night proper, outdoors.
    let night = f.open_sky() && g.time.phase() == DayPhase::Night;
    let view = super::night::View {
        cam_x,
        cam_y,
        win,
        frame: clock,
    };
    let mut painter = super::mapdraw::Painter::new_at(art, content, f, clock, &look)
        .at_night(g.time.darkness() > 0.0);
    if f.open_sky() {
        painter = painter.in_light(super::mapdraw::Sun::at(g.time.of_day()));
    }
    painter.prepare(x0, y0, x1, y1);
    painter.paint_ground_with(&mut c, cam_x, cam_y, &mut s.ground.borrow_mut());
    painter.paint_decals(&mut c, cam_x, cam_y, win);
    painter.paint_floor(&mut c, cam_x, cam_y, win);
    if night {
        super::night::moonlight(&mut c, cam_x, cam_y);
        super::night::sparkles(&mut c, f, content, view);
    }

    // Objects, roofs, chests and people, sorted by their feet so nearer ones overlap.
    let mut items = painter.objects(win);
    // What can hide the party enough to show them through it: what stands on the map, the
    // trees above all, not roofs or people.
    let standing = items.len();
    items.extend(painter.animals(win));
    items.extend(painter.roofs(win));
    // The pieces of what was broken lie low: whoever is on their cell is over them.
    for &((x, y), kind) in &f.pieces {
        let name = kind.pieces();
        if let Some(sp) = art.sprite(name) {
            items.push(Item {
                feet: y * TILE + 1,
                x: x * TILE + TILE / 2 - sp.width as i32 / 2,
                y: y * TILE + TILE - sp.height as i32,
                sprite: name.into(),
                frame: sp.frames[0].name.clone(),
                recolor: Vec::new(),
                shadow: None,
                scenery: true,
                lit: false,
            });
        }
    }
    for chest in &f.chests {
        // While its lid goes up it is the open drawing, in one of the frames on the way.
        let lid = (s.lid.as_ref()).filter(|l| l.chest == chest.id);
        let opened = lid.is_some() || g.chests.contains(&chest.id);
        let Some(name) = chest_sprite(content, chest, opened) else {
            continue;
        };
        if let Some(sp) = art.sprite(name) {
            let feet = chest.at.1 * TILE + TILE;
            // A look is drawn like its tile on the map: moving with its `[anim]` table, and
            // with a shadow only where the tile has one. A chest stays still, shadow and all.
            let look = chest
                .look
                .as_ref()
                .and_then(|l| content.tile_index.get(l))
                .map(|&t| content.tile(t));
            let frame = lid
                .and_then(|l| sp.frame(l.frame()))
                .or_else(|| look.and_then(|_| painter.anim_frame(sp, chest.at.0, chest.at.1)))
                .or_else(|| sp.frame("base"))
                .unwrap_or(&sp.frames[0])
                .name
                .clone();
            let shadowed = look.is_none_or(|t| t.shadow.unwrap_or(!t.walk));
            let half = if chest.look.is_some() {
                (sp.width as i32 * 2 / 5).clamp(4, 12)
            } else {
                6
            };
            items.push(Item {
                feet,
                x: chest.at.0 * TILE + TILE / 2 - sp.width as i32 / 2,
                y: feet - sp.height as i32,
                sprite: name.into(),
                frame,
                recolor: Vec::new(),
                shadow: shadowed.then_some((chest.at.0 * TILE + TILE / 2, feet - 2, half)),
                scenery: chest.look.is_some(),
                lit: false,
            });
        }
    }
    let left = walking.map_or(0, |w| frames.saturating_sub(w.frame));
    // Along the middle of the boards of a pier, up onto them and down again as one walks: how
    // much higher than the ground, `left` of the way from the last cell still to go.
    let deck = |(x, y): (i32, i32)| f.tile(x, y).map_or(0, |t| content.tile(t).deck);
    let raise = |it: &mut Item, from: (i32, i32), at: (i32, i32), left: u32, frames: u32| {
        let (from, to, all) = (deck(from), deck(at), frames.max(1) as i32);
        let up = to + (from - to) * left.min(frames) as i32 / all;
        it.y -= up;
        if let Some(shadow) = it.shadow.as_mut() {
            shadow.1 -= up;
        }
    };
    for n in f.npcs.iter().filter(|n| !n.behind) {
        let Some(def) = content.npcs.get(&n.npc) else {
            continue;
        };
        let (ox, oy) = step_offset(n.facing, n.step_anim, NPC_STEP_FRAMES);
        let beat = clock / 24 + n.home.0 as u64;
        let motion = if n.step_anim > 0 {
            // The tile's parity changes with every step, so it tells the two steps of a cycle
            // apart; the second half of a step is the step frame.
            let second_half = n.step_anim <= NPC_STEP_FRAMES / 2;
            Motion::Walk {
                step: second_half,
                quarter: 2 * (n.x + n.y).rem_euclid(2) as u32 + u32::from(second_half),
            }
        } else {
            Motion::Still {
                bob: n.wander == 0 && beat.is_multiple_of(4),
                beat,
            }
        };
        let sprite = art.sprite(&def.sprite);
        // On the ground in the `fallen` frame, in bed in the `sleep` one (or standing still).
        let fallen = sprite
            .and_then(|sp| sp.first_of(&["fallen"]))
            .filter(|_| n.fallen);
        let sleep = sprite.and_then(|sp| sp.first_of(&["sleep"]));
        let frame = match (fallen, sleep) {
            (Some(f), _) => f.to_string(),
            (_, Some(f)) if n.asleep => f.to_string(),
            _ if n.asleep => person_frame(
                sprite,
                n.facing,
                Motion::Still {
                    bob: false,
                    beat: 0,
                },
            ),
            _ => person_frame(sprite, n.facing, motion),
        };
        let mut person = person_item(
            art,
            &def.sprite,
            recolor_map(art, &def.recolor),
            (n.x * TILE + ox, n.y * TILE + oy),
            frame,
        );
        let (dx, dy) = n.facing.delta();
        let (from, at) = ((n.x - dx, n.y - dy), (n.x, n.y));
        raise(&mut person, from, at, n.step_anim, NPC_STEP_FRAMES);
        // A hop with a "!" above the head, the shadow staying on the ground.
        let emote = s
            .emote
            .as_ref()
            .filter(|e| e.npc == n.npc)
            .and_then(|e| e.at(clock));
        if let Some(hop) = emote {
            person.y -= hop;
        }
        let (head, centre, feet) = (
            person.y,
            person.x + person_width(art, &def.sprite) / 2,
            person.feet,
        );
        items.push(person);
        if emote.is_some()
            && let Some(sp) = art.sprite(EMOTE_SPRITE)
        {
            let (w, h) = (sp.width as i32, sp.height as i32);
            items.push(Item {
                feet,
                x: centre - w / 2,
                y: head - h - 1,
                sprite: EMOTE_SPRITE.into(),
                frame: "base".into(),
                recolor: Vec::new(),
                shadow: None,
                scenery: false,
                lit: false,
            });
        }
    }
    // The party in a line behind the hero, the last of them first, so on one tile the one
    // in front is drawn over the one behind.
    let members = super::follow::members(g);
    let behind = |(x, y): (i32, i32)| {
        let tile = f.tile(x, y);
        tile.is_some_and(|t| content.tile(t).behind)
    };
    // Those who show through the trees in front of them.
    let mut seen = Vec::new();
    let door = app.in_door();
    // Coming out of a door, they are still behind the hero.
    let inside = door.is_some_and(|(cell, _)| cell != (g.x, g.y));
    for (i, (f, c)) in super::follow::line(s)
        .iter()
        .zip(&members)
        .enumerate()
        .rev()
    {
        let moving = f.from != f.at;
        let k = left as i32 * TILE / frames.max(1) as i32;
        let pos = (
            f.at.0 * TILE + (f.from.0 - f.at.0) * k,
            f.at.1 * TILE + (f.from.1 - f.at.1) * k,
        );
        let motion = if moving && left > 0 {
            stepping((g.steps + i as u64 + 1) % 2 == 1, left, frames)
        } else {
            Motion::Still {
                bob: false,
                beat: clock / 24 + i as u64 + 1,
            }
        };
        if inside {
            continue;
        }
        let mut item = member_item(app, s, c, pos, f.facing, motion);
        raise(&mut item, f.from, f.at, left, frames);
        if behind(f.at) || behind(f.from) {
            item.feet -= 1;
        } else {
            seen.push(item.clone());
        }
        items.push(item);
    }
    // In front the hero, or the first on their feet while the hero is in the coffin: the one the
    // player moves, who shows through more than the rest.
    let mut lead = None;
    let marching = super::follow::marching(g);
    let first = marching.first().copied().unwrap_or(g.hero());
    let motion = match walking {
        Some(w) if left == 0 => stepping(
            (g.steps + u64::from((w.frame - frames) / PLACE_STEP_FRAMES)).is_multiple_of(2),
            frames - (w.frame - frames) % PLACE_STEP_FRAMES,
            frames,
        ),
        Some(_) => stepping(g.steps % 2 == 1, left, frames),
        // Down the stairs as it goes dark: on with the same steps.
        None if app.in_door().is_some_and(|(_, d)| d < 1.0) && g.facing != Dir::Down => {
            let depth = app.in_door().map_or(0.0, |d| d.1);
            let gone = (depth * STAIR_FRAMES as f32).round() as u32 - 1;
            stepping(
                (g.steps + u64::from(gone / PLACE_STEP_FRAMES)).is_multiple_of(2),
                PLACE_STEP_FRAMES - gone % PLACE_STEP_FRAMES,
                PLACE_STEP_FRAMES,
            )
        }
        None => Motion::Still {
            bob: false,
            beat: clock / 24,
        },
    };
    // Roofs and treetops in front of the hero hide it, as they would anything else.
    let mut item = member_item(app, s, first, (px, py), g.facing, motion);
    let from = walking.map_or((g.x, g.y), |w| w.from);
    raise(&mut item, from, (g.x, g.y), left, frames);
    if behind((g.x, g.y)) || walking.is_some_and(|w| behind(w.from)) {
        item.feet -= 1;
    } else {
        lead = Some(item.clone());
    }
    let mut item = Some(item);
    let pals = painter.palettes(&look.people);
    let mut feet = painter.footings(win, &mut s.ground.borrow_mut());
    if let Some((cell, depth)) = door
        && let Some(t) = f.tile(cell.0, cell.1).map(|t| content.tile(t))
    {
        lead = None;
        feet.extend(match (&t.doorway, &t.stair) {
            (Some(d), _) => super::mapdraw::in_doorway(art, pals, (t, d), cell, depth, &mut item),
            (_, Some(st)) => super::mapdraw::on_stair(art, pals, st, cell, (1.0, depth), &mut item),
            _ => None,
        });
    } else if left > 0
        && walking.is_some_and(|w| w.door > 0)
        && let Some(st) = f
            .tile(g.x, g.y)
            .and_then(|t| content.tile(t).stair.as_ref())
    {
        // Already making for the middle of the steps.
        lead = None;
        let near = 1.0 - left as f32 / frames.max(1) as f32;
        let to = (near, 0.0);
        feet.extend(super::mapdraw::on_stair(
            art,
            pals,
            st,
            (g.x, g.y),
            to,
            &mut item,
        ));
    }
    items.extend(item);
    // With everything that stands on the map known, its shadows go on the ground.
    let (x, y) = (cam_x, cam_y);
    painter.paint_structures_under(&mut c, x, y, win, &mut s.ground.borrow_mut(), &mut items);
    let through =
        |p: &Item| super::mapdraw::hidden(art, p, &items[..standing]) > super::mapdraw::GHOST_FROM;
    seen.retain(through);
    let lead = lead.filter(through);
    // A firefly charm: its creature hovers behind the last of the line, from dusk to dawn
    // under the open sky, and gives a little light.
    let mut trailer_light = None;
    if f.open_sky()
        && matches!(g.time.phase(), DayPhase::Dusk | DayPhase::Night)
        && let Some(name) = super::follow::trailer(g, content)
        && let Some(sp) = art.sprite(name)
    {
        let k = left as i32 * TILE / frames.max(1) as i32;
        let ((tx, ty), facing) = super::follow::line(s)
            .last()
            .map_or(((px, py), g.facing), |f| {
                (
                    (
                        f.at.0 * TILE + (f.from.0 - f.at.0) * k,
                        f.at.1 * TILE + (f.from.1 - f.at.1) * k,
                    ),
                    f.facing,
                )
            });
        let (dx, dy) = facing.delta();
        let t = clock as f32 / 24.0;
        let cx = tx + TILE / 2 - dx * 7 + (t.sin() * 4.0).round() as i32;
        let cy = ty - 2 - dy * 5 + ((t * 1.7).cos() * 2.0).round() as i32;
        let (w, h) = (sp.width as i32, sp.height as i32);
        let frame = &sp.frames[(clock / 8) as usize % sp.frames.len().max(1)];
        items.push(Item {
            feet: ty + TILE + TILE / 2,
            x: cx - w / 2,
            y: cy - h / 2,
            sprite: name.into(),
            frame: frame.name.clone(),
            recolor: Vec::new(),
            shadow: None,
            scenery: true,
            lit: true,
        });
        trailer_light = Some(Light {
            x: cx - cam_x,
            y: cy - cam_y,
            radius: 14.0,
            warm: Some(LANTERN),
        });
    }
    // Leaves on the wind, over everything that stands.
    items.extend(painter.leaves(win).into_iter().map(|l| l.item));
    super::mapdraw::paint_items_with(&mut c, art, pals, &mut items, &mut feet, cam_x, cam_y);
    super::mapdraw::paint_ghosts(&mut c, art, pals, &seen, false, cam_x, cam_y);
    super::mapdraw::paint_ghosts(&mut c, art, pals, lead.as_slice(), true, cam_x, cam_y);
    if night {
        super::night::fireflies(&mut c, f, content, view);
    }

    // Light: dark maps get a lantern circle around the party, lit by torches too; outdoors
    // follows the clock, and after dark lamps and windows glow.
    let (lx, ly) = (px - cam_x + TILE / 2, py - cam_y + TILE / 2);
    let mut lights: Vec<Light> = trailer_light.into_iter().collect();
    for ty in (y0 - 2)..=(y1 + 2) {
        for tx in (x0 - 2)..=(x1 + 2) {
            let Some(t) = f.tile(tx, ty).map(|i| content.tile(i)) else {
                continue;
            };
            if let Some(r) = t.glow {
                lights.push(Light {
                    x: tx * TILE + TILE / 2 - cam_x,
                    y: ty * TILE + TILE / 2 - cam_y,
                    radius: f32::from(r),
                    warm: Some(t.glow_color.as_deref().map_or(LANTERN, |c| art.color(c))),
                });
            }
        }
    }
    let lantern = |r: f32| Light {
        x: lx,
        y: ly,
        radius: r,
        warm: None,
    };
    if f.dark {
        lights.push(lantern(44.0));
        c.lit(INK, 0.9, &lights);
    } else if look.glow > 0.0 {
        // Outdoors from dusk to dawn only fixed sources give light: no lantern follows the
        // party.
        c.glow(&lights, art.color("lemon"), art.color("flame"), look.glow);
    } else if f.kind == MapKind::Dungeon {
        lights.push(lantern(64.0));
        c.lit(INK, 0.6, &lights);
    }
    // Indoors there is nothing past the walls: the room sits in black.
    if f.kind == MapKind::Interior {
        let black = crate::render::Rgb(0, 0, 0);
        for y in 0..c.height as i32 {
            for x in 0..c.width as i32 {
                let (wx, wy) = (x + cam_x, y + cam_y);
                if wx < 0 || wy < 0 || wx >= map_w || wy >= map_h {
                    c.set(x, y, black);
                }
            }
        }
    }
    c
}

/// A star for a main quest, a scroll for a side quest, in the panel and the journal alike.
pub fn quest_icon(main: bool) -> Icon {
    if main { Icon::Star } else { Icon::Scroll }
}

/// Its colour everywhere: gold for a main quest, sea green for a side quest.
pub fn quest_color(main: bool) -> Rgb {
    if main { GOLD } else { RUNE }
}

/// The quest the panel beside the map shows, and what to do next in it.
pub struct Goal {
    pub title: String,
    pub step: String,
    pub main: bool,
}

/// The first unfinished objective of the quest followed (see `GameState::followed_quest`).
pub fn current_goal(app: &App, s: &Session) -> Option<Goal> {
    let content = &app.ctx.content;
    let g = &s.g;
    let id = g.followed_quest(content)?;
    let def = content.quests.get(id)?;
    let obj = def
        .objectives
        .iter()
        .find(|o| !o.optional && !g.objective_done(id, &o.id, content))
        .map(|o| {
            let have = g.objective_progress(id, &o.id, content);
            let text = g.text_now(&o.text, &o.text_when, content);
            if o.count > 1 {
                format!("{text} ({have}/{})", o.count)
            } else {
                text.to_string()
            }
        })
        .unwrap_or_else(|| {
            trf(
                "Report back to {giver}.",
                &[("giver", &giver_name(app, &def.giver))],
            )
        });
    Some(Goal {
        title: def.title.clone(),
        step: obj,
        main: def.is_main(),
    })
}

fn giver_name(app: &App, giver: &str) -> String {
    app.ctx
        .content
        .npcs
        .get(giver)
        .map(|n| n.name.clone())
        .unwrap_or_else(|| giver.to_string())
}

/// A sprite frame on its own canvas (menus, bestiary, creation preview).
pub fn sprite_canvas(
    app: &App,
    sprite: &str,
    frame: &str,
    recolor: &[(char, char)],
    bg: Rgb,
) -> Option<Canvas> {
    let art = &app.ctx.art;
    let sp = art.sprite(sprite)?;
    let mut c = Canvas::new(sp.width, sp.height, bg);
    let map = recolor_map(art, recolor);
    c.draw(
        &art.palette,
        sp,
        frame,
        0,
        0,
        DrawOpts {
            recolor: Some(&map),
            ..Default::default()
        },
    );
    Some(c)
}

/// A face for dialogue: the top of the front-facing frame, as tall as the sprite is wide (the
/// whole of a 16 x 16 sprite, head and shoulders of a taller one), on `bg`. A missing sprite
/// gives an empty 16 x 16 square.
pub fn portrait_canvas(art: &Art, sprite: &str, recolor: &[(char, char)], bg: Rgb) -> Canvas {
    let Some(sp) = art.sprite(sprite) else {
        return Canvas::new(16, 16, bg);
    };
    let mut c = Canvas::new(sp.width, sp.width.min(sp.height), bg);
    let map = recolor_map(art, recolor);
    c.draw(
        &art.palette,
        sp,
        "down_0",
        0,
        0,
        DrawOpts {
            recolor: Some(&map),
            ..Default::default()
        },
    );
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::{Palette, SpriteBook};

    /// A sprite of `w` x `h` with the given frames, all filled with ink.
    fn sprite_text(name: &str, w: usize, h: usize, frames: &[&str]) -> String {
        let mut t = format!("sprite {name}\nsize {w} {h}\n");
        for f in frames {
            t.push_str(&format!("frame {f}\n"));
            for _ in 0..h {
                t.push_str(&"K".repeat(w));
                t.push('\n');
            }
        }
        t
    }

    fn art(sprites: &[String]) -> Art {
        let palette = Palette::parse("[[color]]\nkey='K'\nname='ink'\nhex='#000000'").unwrap();
        let mut book = SpriteBook::default();
        for (i, s) in sprites.iter().enumerate() {
            book.add_file(&format!("t{i}"), s, &palette).unwrap();
        }
        Art {
            palette,
            biomes: Default::default(),
            tones: Default::default(),
            skies: Default::default(),
            sprites: book,
            title: None,
            story: None,
        }
    }

    #[test]
    fn people_stand_on_their_tile_whatever_their_size() {
        let a = art(&[
            sprite_text("small", 16, 16, &["down_0"]),
            sprite_text("tall", 24, 26, &["down_0"]),
            sprite_text("big", 32, 48, &["down_0"]),
        ]);
        // The tile at (2, 3): top left (32, 48), bottom edge at 64, centre x 40.
        let at = (32, 48);
        let small = person_item(&a, "small", Vec::new(), at, "down_0".into());
        assert_eq!((small.x, small.y, small.feet), (32, 48, 64), "as before");
        assert_eq!(small.shadow, Some((40, 63, 5)));
        let tall = person_item(&a, "tall", Vec::new(), at, "down_0".into());
        assert_eq!((tall.x, tall.y, tall.feet), (28, 38, 64));
        let big = person_item(&a, "big", Vec::new(), at, "down_0".into());
        assert_eq!((big.x, big.y, big.feet), (24, 16, 64));
        assert_eq!(big.shadow, Some((40, 63, 10)));
        // Sorted by the feet: a tall person one row down is drawn over a short one above.
        let below = person_item(&a, "big", Vec::new(), (32, 64), "down_0".into());
        assert!(below.feet > small.feet);
    }

    #[test]
    fn optional_frames_fall_back_to_the_two_frame_walk() {
        let a = art(&[
            sprite_text("two", 16, 16, &["down_0", "down_1"]),
            sprite_text("four", 16, 16, &["down_0", "down_1", "down_2", "down_3"]),
            sprite_text("three", 16, 16, &["down_0", "down_1", "down_2"]),
            sprite_text("feet", 16, 16, &["down_0", "down_1", "down_3"]),
            sprite_text(
                "idle",
                16,
                16,
                &["down_0", "down_1", "down_idle_0", "down_idle_1"],
            ),
        ]);
        let walk = |step, quarter| Motion::Walk { step, quarter };
        let still = |bob, beat| Motion::Still { bob, beat };
        let f = |name: &str, m| person_frame(a.sprite(name), Dir::Down, m);
        // Two frames: exactly as before, whatever the quarter.
        assert_eq!(f("two", walk(false, 3)), "down_0");
        assert_eq!(f("two", walk(true, 0)), "down_1");
        assert_eq!(f("two", still(true, 1)), "down_1");
        assert_eq!(f("two", still(false, 1)), "down_0");
        // Four frames: one per quarter of the cycle.
        for q in 0..4 {
            assert_eq!(f("four", walk(q % 2 == 1, q)), format!("down_{q}"));
        }
        // A missing third step frame falls back to the first.
        assert_eq!(f("three", walk(true, 3)), "down_1");
        // A missing middle frame is the standing one: the feet still take turns.
        let feet = [0, 1, 2, 3].map(|q| f("feet", walk(q > 1, q)));
        assert_eq!(feet, ["down_0", "down_1", "down_0", "down_3"]);
        // Idle frames take over from the bob.
        assert_eq!(f("idle", still(true, 0)), "down_idle_0");
        assert_eq!(f("idle", still(false, 1)), "down_idle_1");
        // An unknown sprite still names a frame.
        assert_eq!(f("missing", walk(true, 2)), "down_1");
    }

    /// One step a tile, in town and on the open land: the first half of the tile standing, the
    /// second on one foot, and the next tile on the other.
    #[test]
    fn a_tile_is_one_step_and_the_feet_take_turns() {
        let a = art(&[sprite_text("p", 16, 16, &["down_0", "down_1", "down_3"])]);
        for frames in [
            super::super::PLACE_STEP_FRAMES,
            super::super::OVERWORLD_STEP_FRAMES,
        ] {
            let half = frames as usize / 2;
            for (odd, foot) in [(false, "down_1"), (true, "down_3")] {
                let shown = (0..frames).map(|frame| {
                    let motion = stepping(odd, frames - frame, frames);
                    person_frame(a.sprite("p"), Dir::Down, motion)
                });
                let shown: Vec<String> = shown.collect();
                assert!(shown[..half].iter().all(|f| f == "down_0"), "{shown:?}");
                assert!(shown[half..].iter().all(|f| f == foot), "{shown:?}");
            }
        }
    }

    /// Whoever has a second foot to show: it differs from the first below the waist only, and
    /// the head and the feet stay where they are. The hero in every class and the companions
    /// all have it, in every direction.
    #[test]
    fn everyone_walks_with_both_feet() {
        /// The rows from the ground up that a step moves.
        const LEGS: usize = 6;
        let ctx = crate::app::Ctx::boot(None).unwrap();
        let a = &ctx.art;
        let mut party = vec![crate::content::HERO_SPRITE.to_string()];
        party.extend(ctx.content.classes.iter().map(|c| c.hero_sprite().into()));
        party.extend(ctx.content.companions.values().map(|c| c.sprite.clone()));
        for (name, sprite) in &a.sprites.sprites {
            let sp = Some(sprite);
            for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
                let d = dir.name();
                let px = |f: &str| sprite.frame(f);
                let (Some(stand), Some(one), Some(other)) = (
                    px(&format!("{d}_0")),
                    px(&format!("{d}_1")),
                    px(&format!("{d}_3")),
                ) else {
                    assert!(!party.contains(name), "{name} {d}: no second foot");
                    continue;
                };
                let steps = [0, 1, 2, 3].map(|quarter| {
                    let step = quarter > 1;
                    person_frame(sp, dir, Motion::Walk { step, quarter })
                });
                assert_eq!(steps[1], format!("{d}_1"), "{name}");
                assert_eq!(steps[3], format!("{d}_3"), "{name}");
                // The legs move; the rest and the ground they stand on do not.
                let w = sprite.width;
                let legs = stand.pixels.len() - LEGS * w;
                assert_ne!(one.pixels[legs..], other.pixels[legs..], "{name} {d}");
                assert_eq!(stand.pixels[..legs], other.pixels[..legs], "{name} {d}");
                let floor = other.pixels.len() - w;
                assert!(other.pixels[floor..].iter().any(Option::is_some), "{name}");
            }
        }
    }

    #[test]
    fn portraits_are_the_top_of_the_front_frame() {
        let bg = Rgb(9, 9, 9);
        let a = art(&[
            sprite_text("small", 16, 16, &["down_0"]),
            sprite_text("tall", 24, 26, &["down_0"]),
            sprite_text("big", 32, 48, &["down_0"]),
        ]);
        let size = |n| {
            let c = portrait_canvas(&a, n, &[], bg);
            (c.width, c.height, c.get(0, 0))
        };
        let ink = Rgb(0, 0, 0);
        assert_eq!(size("small"), (16, 16, ink));
        assert_eq!(size("tall"), (24, 24, ink));
        assert_eq!(size("big"), (32, 32, ink));
        assert_eq!(size("missing"), (16, 16, bg));
    }

    #[test]
    fn a_step_slides_the_same_distance_every_frame() {
        for kind in [MapKind::Overworld, MapKind::Town] {
            let frames = super::super::step_frames(kind);
            let offsets: Vec<i32> = (0..=frames)
                .map(|frame| step_offset(Dir::Right, frames - frame, frames).0)
                .collect();
            assert_eq!(offsets.first(), Some(&-TILE));
            assert_eq!(offsets.last(), Some(&0));
            let moves: Vec<i32> = offsets.windows(2).map(|w| w[1] - w[0]).collect();
            assert!(
                moves.iter().all(|&m| m == TILE / frames as i32),
                "uneven slide on {kind:?}: {offsets:?}"
            );
        }
    }
}
