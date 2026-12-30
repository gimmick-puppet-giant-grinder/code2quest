//! Shadows outdoors: all that stands casts its own shape on the ground, to the right, long as
//! the sun rises and sets, short at noon and faint under the moon. Never before the front of a
//! building, never on water, and no darker where two cross.

use code2quest::app::mapdraw::{GroundCache, Painter, SHADE, Sun, TILE};
use code2quest::app::{App, Ctx, demo};
use code2quest::field::Field;
use code2quest::render::{Art, Canvas, Rgb};
use code2quest::ui::INK;

const BG: Rgb = Rgb(200, 200, 200);
const VILLAGES: [&str; 3] = ["thornwick", "saltmere", "reedholm"];
const HOURS: [u64; 4] = [6, 12, 18, 22];

fn village() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
}

/// The shadows of a window of a map and all that stands on it, on a plain ground; the walls and
/// fences are drawn too.
fn shaded(
    app: &App,
    f: &Field,
    minute: u64,
    win: (i32, i32, i32, i32),
    cache: &mut GroundCache,
) -> Canvas {
    let painter = Painter::new(&app.ctx.art, &app.ctx.content, f, 0).in_light(Sun::at(minute));
    let (w, h) = ((win.2 - win.0 + 1) * TILE, (win.3 - win.1 + 1) * TILE);
    let mut c = Canvas::new(w as usize, h as usize, BG);
    let mut items = painter.objects(win);
    let (x, y) = (win.0 * TILE, win.1 * TILE);
    painter.paint_structures_under(&mut c, x, y, win, cache, &mut items);
    c
}

fn whole(f: &Field) -> (i32, i32, i32, i32) {
    (0, 0, f.width - 1, f.height - 1)
}

#[test]
fn shadows_are_short_at_noon_and_faint_at_night() {
    let day: Vec<Sun> = (0..24 * 60).map(Sun::at).collect();
    let noon = day[12 * 60];
    assert!(
        day.iter()
            .all(|s| s.reach >= noon.reach && s.dark <= noon.dark)
    );
    for (rise, set) in [(6, 18), (8, 16), (10, 14)] {
        assert!(day[rise * 60].reach > noon.reach && day[set * 60].reach > noon.reach);
    }
    assert!(day[6 * 60].reach > day[9 * 60].reach && day[18 * 60].reach > day[15 * 60].reach);
    let night = day[23 * 60];
    assert!(night.dark < 0.6 * day[6 * 60].dark.min(day[18 * 60].dark) + 0.1);
    assert_eq!(night, day[3 * 60], "the moon stays");
    // Over a tree some four cells tall no step is more than a few pixels.
    for (m, s) in day.iter().enumerate() {
        let next = day[(m + 1) % day.len()];
        assert!((next.reach - s.reach).abs() * 64.0 < 4.5, "at minute {m}");
        assert!((next.dark - s.dark).abs() < 0.05, "at minute {m}");
    }
}

#[test]
fn at_no_hour_does_a_shadow_lie_before_a_building() {
    let mut app = village();
    for map in VILLAGES {
        app.warp(map, 5, 5);
        let f = &app.session.as_ref().unwrap().field;
        let (art, content) = (&app.ctx.art, &app.ctx.content);
        for hour in HOURS {
            let c = shaded(&app, f, hour * 60, whole(f), &mut GroundCache::new());
            let dark = [SHADE[0], SHADE[1]].map(|s| BG.lerp(INK, s * Sun::at(hour * 60).dark));
            let mut seen = 0;
            for (tx, ty) in (0..f.height).flat_map(|y| (0..f.width).map(move |x| (x, y))) {
                let d = content.tile(f.tile(tx, ty).unwrap());
                let Some(sp) = art
                    .sprite(&d.sprite)
                    .filter(|s| d.wall_shadow && s.width >= 40)
                else {
                    continue;
                };
                seen += 1;
                let left = tx * TILE + TILE / 2 - sp.width as i32 / 2;
                let top = ty * TILE + TILE - sp.height as i32;
                for x in 0..sp.width {
                    let solid = |y: &usize| sp.pixel(&sp.frames[0], x, *y).is_some();
                    let Some(foot) = (0..sp.height).rev().find(solid) else {
                        continue;
                    };
                    for y in 1..=5 {
                        let (px, py) = (left + x as i32, top + foot as i32 + y);
                        if px >= 0 && py >= 0 && (px as usize) < c.width && (py as usize) < c.height
                        {
                            let there = c.get(px as usize, py as usize);
                            assert!(
                                !dark.contains(&there),
                                "{map} {hour}: {} at ({tx}, {ty})",
                                d.id
                            );
                        }
                    }
                }
            }
            assert!(seen > 0, "{map}: no buildings");
        }
    }
}

/// The colours of water, in every frame of its texture.
fn water_colours(art: &Art) -> Vec<Rgb> {
    let frames = &art.sprite("water").expect("water").frames;
    let inks = frames.iter().flat_map(|f| f.pixels.iter().flatten());
    inks.map(|&i| art.palette.colors[usize::from(i)]).collect()
}

/// Without walls and fences, which are drawn: only the plain ground and the tones of a shadow.
#[test]
fn where_two_shadows_cross_it_is_no_darker_and_water_stays_clear() {
    let mut app = village();
    let blue = water_colours(&app.ctx.art);
    let mut wet = std::collections::BTreeMap::new();
    for map in VILLAGES.into_iter().chain(["coast"]) {
        app.warp(map, 5, 5);
        let f = &app.session.as_ref().unwrap().field;
        let content = &app.ctx.content;
        let painter = Painter::new(&app.ctx.art, content, f, 0);
        for hour in HOURS {
            let c = shaded(&app, f, hour * 60, whole(f), &mut GroundCache::new());
            let sun = Sun::at(hour * 60);
            let tones = [
                BG,
                BG.lerp(INK, SHADE[0] * sun.dark),
                BG.lerp(INK, SHADE[1] * sun.dark),
            ];
            let mut dark = 0;
            for (tx, ty) in (0..f.height).flat_map(|y| (0..f.width).map(move |x| (x, y))) {
                let d = content.tile(f.tile(tx, ty).unwrap());
                if d.autotile.is_some() {
                    continue;
                }
                for (dx, dy) in (0..TILE).flat_map(|y| (0..TILE).map(move |x| (x, y))) {
                    let there = c.get((tx * TILE + dx) as usize, (ty * TILE + dy) as usize);
                    let floor = d.layer == code2quest::content::defs::Layer::Floor;
                    if there != BG && !floor {
                        let ground = painter.ground_px(tx * TILE + dx, ty * TILE + dy);
                        if blue.contains(&ground) {
                            *wet.entry((map, hour, d.id.clone(), tx, ty)).or_insert(0) += 1;
                        }
                    }
                    let near = |(x, y): (i32, i32)| {
                        f.tile(tx + x, ty + y)
                            .is_some_and(|t| content.tile(t).autotile.is_some())
                    };
                    let around = (-1..=1).flat_map(|y| (-1..=1).map(move |x| (x, y)));
                    if !tones.contains(&there) {
                        assert!(
                            around.into_iter().any(near),
                            "{map} {hour}: ({tx}, {ty}) is {there:?}"
                        );
                    }
                    dark += usize::from(there != BG);
                }
            }
            assert!(dark > 2000, "{map} {hour}: {dark} pixels in shadow");
        }
    }
    assert!(wet.is_empty(), "pixels of water in shadow: {wet:?}");
}

/// Everything in the way of the light, one at a time: its shadow is no wider than itself at its
/// foot, lies to the right, and is longer as the sun is lower.
#[test]
fn a_shadow_falls_to_the_right_as_long_as_the_hour() {
    let mut app = village();
    app.warp("thornwick", 5, 5);
    let f = &app.session.as_ref().unwrap().field;
    let index = &app.ctx.content.tile_index;
    let mut looked = 0;
    for id in [
        "tree", "well", "lamppost", "barrel", "crate", "bench", "bush", "rock",
    ] {
        let Some(&idx) = index.get(id) else { continue };
        looked += 1;
        let mut alone = f.clone();
        alone.tiles.fill(index["grass"]);
        alone.tiles[(20 * f.width + 20) as usize] = idx;
        let furthest = |hour: u64| {
            let win = (14, 12, 32, 22);
            let c = shaded(&app, &alone, hour * 60, win, &mut GroundCache::new());
            let dark = |x: usize| (0..c.height).any(|y| c.get(x, y) != BG);
            let first = (0..c.width).find(|&x| dark(x)).expect("a shadow");
            let sp = app
                .ctx
                .art
                .sprite(&app.ctx.content.tile(idx).sprite)
                .unwrap();
            let left = (6 * TILE + TILE / 2) as usize - sp.width / 2;
            assert!(
                first + 3 >= left,
                "{id} {hour}: {first}, it stands from {left}"
            );
            (0..c.width).rev().find(|&x| dark(x)).unwrap()
        };
        let [dawn, noon, dusk] = [6, 12, 18].map(furthest);
        assert!(dawn > noon && dusk > noon, "{id}: {dawn}, {noon}, {dusk}");
    }
    assert!(looked >= 4, "{looked} things looked at");
}

/// What stands just out of view shades what is in it: walking, no shadow comes from nowhere.
#[test]
fn a_part_of_the_map_shows_the_shadows_of_the_whole() {
    let mut app = village();
    for map in VILLAGES {
        app.warp(map, 5, 5);
        let f = &app.session.as_ref().unwrap().field;
        let all = shaded(&app, f, 18 * 60, whole(f), &mut GroundCache::new());
        let mut cache = GroundCache::new();
        for y in (2..f.height - 14).step_by(9) {
            for x in (2..f.width - 22).step_by(13) {
                let c = shaded(&app, f, 18 * 60, (x, y, x + 20, y + 12), &mut cache);
                // Fences and walls at the very edge are drawn with their neighbours out of view.
                for (py, px) in (0..c.height).flat_map(|py| (0..c.width).map(move |px| (py, px))) {
                    let there = all.get((x * TILE) as usize + px, (y * TILE) as usize + py);
                    assert_eq!(c.get(px, py), there, "{map} ({x}, {y}): {px}, {py}");
                }
            }
        }
    }
}

/// The shadows of buildings follow the light one a frame, and all get there.
#[test]
fn as_the_light_moves_every_shadow_follows() {
    let mut app = village();
    app.warp("thornwick", 5, 5);
    let f = &app.session.as_ref().unwrap().field;
    let win = (40, 5, 70, 35);
    let mut cache = GroundCache::new();
    shaded(&app, f, 12 * 60, win, &mut cache);
    let fresh = shaded(&app, f, 18 * 60, win, &mut GroundCache::new());
    for _ in 0..30 {
        shaded(&app, f, 18 * 60, win, &mut cache);
    }
    let after = shaded(&app, f, 18 * 60, win, &mut cache);
    assert!(fresh.pixels == after.pixels);
}

/// The ways hidden in a wood: not even its shadow tells that there is one, at any hour.
#[test]
fn a_hidden_way_has_the_shadows_of_its_wood() {
    let mut app = village();
    let index = &app.ctx.content.tile_index;
    let (wood, way) = (index["canopy"], index["canopy_way"]);
    let mut ways = 0;
    for map in VILLAGES {
        app.warp(map, 5, 5);
        let f = &app.session.as_ref().unwrap().field;
        let mut closed = f.clone();
        for t in closed.tiles.iter_mut().filter(|t| **t == way) {
            *t = wood;
            ways += 1;
        }
        for hour in HOURS {
            let of = |f: &Field| shaded(&app, f, hour * 60, whole(f), &mut GroundCache::new());
            assert!(of(f).pixels == of(&closed).pixels, "{map} at {hour}");
        }
    }
    assert!(ways > 20, "{ways} cells of hidden ways");
}

/// Out in the valley, where the trees stand close to the river: a window at a time, no shadow
/// on a cell with nothing but water all round. Marshes and reeds are walked through, by people
/// with shadows of their own, and take them.
#[test]
fn no_shadow_lies_on_the_river() {
    let mut app = village();
    app.warp("vale", 72, 58);
    let f = &app.session.as_ref().unwrap().field;
    let content = &app.ctx.content;
    let river = |x: i32, y: i32| {
        let tile = f.tile(x, y).map(|t| content.tile(t));
        tile.is_some_and(|d| d.id == "river" || d.id == "pond" || d.water)
    };
    let around = |x: i32, y: i32| (-1..=1).all(|b| (-1..=1).all(|a| river(x + a, y + b)));
    // The sea has no trees near: only the windows with some of the river.
    let stream = |x: i32, y: i32| f.tile(x, y).is_some_and(|t| content.tile(t).id == "river");
    let mut open = 0;
    for top in (0..f.height).step_by(16) {
        for left in (0..f.width).step_by(24) {
            let win = (left, top, left + 23, top + 15);
            let cells = || (top..top + 16).flat_map(|y| (left..left + 24).map(move |x| (x, y)));
            if !cells().any(|(x, y)| stream(x, y)) {
                continue;
            }
            for hour in [6, 18] {
                let c = shaded(&app, f, hour * 60, win, &mut GroundCache::new());
                for (x, y) in cells().filter(|&(x, y)| around(x, y)) {
                    open += 1;
                    let px = ((x - left) * TILE) as usize;
                    let py = ((y - top) * TILE) as usize;
                    let side = TILE as usize;
                    let clear = (py..py + side).all(|b| (px..px + side).all(|a| c.get(a, b) == BG));
                    assert!(clear, "a shadow on the water at ({x}, {y}) at {hour}");
                }
            }
        }
    }
    assert!(open > 500, "{open} cells of open water");
}
