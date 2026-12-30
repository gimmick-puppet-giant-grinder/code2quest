//! Whole buildings with `wall_shadow` cast a shadow on the ground. In a village it is their
//! sprite's own shape laid down from the foot of the wall, up and to the right, half as long as
//! they are tall: never before the front, on the side of the light or on water. It makes one
//! mask with the shadows of walls, so a pixel in both is darkened once, and none falls on a wall
//! or a roof. Buildings without the field cast nothing; the `block` cells around a building only
//! block the way. Grass and earth lie at their foot, by the ground they stand on.
//! Indoors the shift is `building_shadow`'s, shorter for shorter furniture.

use code2quest::app::mapdraw::{
    BUILDING_SHADOW, GroundCache, Item, Painter, SHADE, TILE, building_shadow, paint_items_with,
};
use code2quest::assets::Assets;
use code2quest::content::{Content, MapKind};
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::render::{Art, Canvas, Rgb};
use code2quest::ui::INK;

/// The ground colour the shadows fall on.
const BG: Rgb = Rgb(0x80, 0xa0, 0x60);
/// The test house: 3 tiles a side, with a hole at the bottom (between stilts) and its top
/// right corner cut off.
const HOUSE: i32 = 48;
/// The map, in tiles: the house with the field on the left half, the one without on the right.
const W: i32 = 32;
const H: i32 = 12;
/// How far right the second half starts.
const HALF: i32 = 16;
/// Where the house stands in each half, and the top left of its sprite in pixels.
const AT: (i32, i32) = (5, 6);
const SPRITE_AT: (i32, i32) = (
    AT.0 * TILE + TILE / 2 - HOUSE / 2,
    AT.1 * TILE + TILE - HOUSE,
);
/// The stone wall right of the house's top row.
const WALL: (i32, i32) = (7, 4);

/// Whether the house's sprite has a pixel at (x, y).
fn solid(x: i32, y: i32) -> bool {
    let inside = (0..HOUSE).contains(&x) && (0..HOUSE).contains(&y);
    let hole = (20..28).contains(&x) && (40..HOUSE).contains(&y);
    let corner = x >= HOUSE - 8 && y < 8;
    inside && !hole && !corner
}

fn house_sprite() -> String {
    let mut s = format!("sprite test_house\nsize {HOUSE} {HOUSE}\nframe base\n");
    for y in 0..HOUSE {
        for x in 0..HOUSE {
            s.push(if solid(x, y) { 'm' } else { '.' });
        }
        s.push('\n');
    }
    s
}

fn house_tile(id: &str, glyph: char, extra: &str) -> String {
    format!(
        "\n[[tile]]\nid = \"{id}\"\nsprite = \"test_house\"\nwalk = true\nencounter = 0\n\
         glyph = \"{glyph}\"\ncolor = \"red\"\ntall = true\nlayer = \"object\"\nshadow = false\n{extra}"
    )
}

/// One half of the map, from its top left: the house on (5, 6) with `block` under its
/// sprite, the stone wall on (7, 4), and a lone block far from anything.
const HALF_GRID: [&str; 12] = [
    "................",
    "................",
    "................",
    "................",
    "....bbb#........",
    "....bbb.........",
    "....bHb...b.....",
    "................",
    "................",
    "................",
    "................",
    "................",
];

fn map(kind: &str, half: &[&str; 12]) -> String {
    let mut grid = String::new();
    for row in half {
        grid.push_str(row);
        grid.push_str(&row.replace('H', "P"));
        grid.push('\n');
    }
    format!(
        "id = \"yard\"\nname = \"Yard\"\nkind = \"{kind}\"\nregion = \"Test\"\n\
         grid = '''\n{grid}'''\n\n[legend]\n\".\" = \"sand\"\n\"b\" = \"block\"\n\
         \"#\" = \"wall_stone\"\n\"w\" = \"water\"\n\"H\" = \"test_house\"\n\"P\" = \"test_house_plain\"\n"
    )
}

fn load(kind: &str, extra_tiles: &str, half: &[&str; 12]) -> Result<(Art, Content), Vec<String>> {
    let tiles = format!(
        "{}{}{extra_tiles}",
        house_tile("test_house", 'H', "wall_shadow = true\n"),
        house_tile("test_house_plain", 'P', ""),
    );
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/tiles.toml" {
                format!("{t}\n{tiles}")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([
            (
                "assets/sprites/tiles/test_house.sprite".to_string(),
                house_sprite(),
            ),
            ("data/maps/yard.toml".to_string(), map(kind, half)),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art)?;
    Ok((art, content))
}

/// The whole map, a town, each half laid out as `half`, with only its structures and their
/// shadows painted, on plain ground.
fn painted(half: &[&str; 12]) -> Canvas {
    painted_in("town", half)
}

/// The same on a map of `kind`.
fn painted_in(kind: &str, half: &[&str; 12]) -> Canvas {
    let (art, content) = load(kind, "", half).expect("content loads");
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        &content,
    );
    let g = GameState::new(1, hero, &content);
    let field = Field::enter("yard", &g, &content);
    let painter = Painter::new(&art, &content, &field, 0);
    let mut c = Canvas::new((W * TILE) as usize, (H * TILE) as usize, BG);
    painter.paint_structures(&mut c, 0, 0, (0, 0, W - 1, H - 1));
    c
}

/// Whether a pixel of a half lies in the wall's shadow: the wedge on the cell right of it and
/// the band on the cell below it.
fn wall_shadow(x0: i32, x: i32, y: i32) -> bool {
    let (tx, ty) = (x.div_euclid(TILE), y.div_euclid(TILE));
    let (dx, dy) = (x.rem_euclid(TILE), y.rem_euclid(TILE));
    let wall = (x0 + WALL.0, WALL.1);
    ((tx - 1, ty) == wall && dx < 4 - dy / 8) || ((tx, ty - 1) == wall && dy < 3)
}

/// How long the house's shadow is, half of its height but for the roof, and how far back its
/// depth shades.
const LONG: i32 = 14;
const DEPTH: i32 = 9;

/// Whether a pixel of a half lies in the outline of the house's shadow: its shape laid along
/// the ground, from the foot of its right side.
fn house_shadow(x0: i32, x: i32, y: i32) -> bool {
    let (dx, up) = (x - x0 * TILE - SPRITE_AT.0, SPRITE_AT.1 + HOUSE - 1 - y);
    let laid =
        |u: i32| (0..=LONG).contains(&u) && solid(dx - u, HOUSE - 1 - u * (HOUSE - 1) / LONG);
    dx >= HOUSE && (up - DEPTH..=up).any(laid)
}

/// Whether it lies in the shape of the house moved by `shift`, as shadows fall indoors.
fn house_shadow_by(shift: (i32, i32), x0: i32, x: i32, y: i32) -> bool {
    let (sx, sy) = shift;
    solid(x - x0 * TILE - SPRITE_AT.0 - sx, y - SPRITE_AT.1 - sy)
}

/// Every pixel of a half but the wall's own cell: in shadow when `dark` says so, otherwise
/// as it was. Returns how many are in shadow.
fn check(c: &Canvas, x0: i32, dark: impl Fn(i32, i32) -> bool) -> usize {
    let shaded = BG.lerp(INK, 0.35);
    let mut n = 0;
    for y in 0..H * TILE {
        for x in x0 * TILE..(x0 + HALF) * TILE {
            if (x.div_euclid(TILE), y.div_euclid(TILE)) == (x0 + WALL.0, WALL.1) {
                continue;
            }
            let want = if dark(x, y) { shaded } else { BG };
            n += usize::from(want == shaded);
            assert_eq!(
                c.get(x as usize, y as usize),
                want,
                "pixel ({x}, {y}): {}",
                if want == BG { "lit" } else { "in shadow" }
            );
        }
    }
    n
}

#[test]
fn a_building_casts_its_shape_along_the_ground() {
    let c = painted(&HALF_GRID);
    let dark = |x: i32, y: i32| c.get(x as usize, y as usize) != BG;
    // The same yard with nothing on it but the wall.
    let bare = HALF_GRID.map(|row| row.replace('H', "b"));
    let bare = painted(&std::array::from_fn(|y| bare[y].as_str()));
    let tones = SHADE.map(|tone| BG.lerp(INK, tone));
    let inside = |x: i32, y: i32| house_shadow(0, x, y);
    let right = SPRITE_AT.0 + HOUSE;
    let (mut n, mut whole) = (0, 0);
    for y in 0..H * TILE {
        for x in 0..HALF * TILE {
            let on_wall = (x.div_euclid(TILE), y.div_euclid(TILE)) == WALL;
            let here = c.get(x as usize, y as usize);
            if on_wall {
                let wall = bare.get(x as usize, y as usize);
                assert_eq!(here, wall, "the wall in shadow at {x}, {y}");
                continue;
            }
            // One of the two tones, also where the wall shades: never one shadow on another.
            assert!(here == BG || tones.contains(&here), "({x}, {y}): {here:?}");
            if wall_shadow(0, x, y) {
                assert!(dark(x, y), "the shadow of the wall at {x}, {y}");
                continue;
            }
            // The house is drawn over this later.
            if x < right && y < SPRITE_AT.1 + HOUSE {
                continue;
            }
            // Nothing outside the outline: before the house, left of it or further away.
            assert!(!dark(x, y) || inside(x, y), "({x}, {y}) is in shadow");
            n += i32::from(dark(x, y));
            // All of it well inside: only the far edge fades, in dots.
            let deep = (1..=10).all(|d| inside(x + d, y) && inside(x, y - d));
            assert!(!deep || dark(x, y), "({x}, {y}) is lit");
            whole += i32::from(inside(x, y));
        }
    }
    assert!(n * 5 > whole * 3 && whole > 150, "{n} of {whole} pixels");
    // It starts at the foot of the wall and is as long as it should be, no more.
    let reach = |x: i32| (0..H * TILE).any(|y| inside(x, y));
    assert!(dark(right, SPRITE_AT.1 + HOUSE - 2), "at the foot");
    // (The corner cut off its roof would reach the furthest.)
    assert!(reach(right + LONG - 4) && !reach(right + LONG));
}

/// Every building of the three villages that casts a shadow: just below the foot of each
/// column of its front nothing is in shadow, unless a wall or another building beside it
/// casts it there.
#[test]
fn nothing_dark_lies_before_a_building() {
    use code2quest::app::{Ctx, demo};
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    // Ground made darker by anything, whatever the tone.
    let tones: Vec<Rgb> = (1..=100).map(|t| BG.lerp(INK, t as f32 / 100.0)).collect();
    for map in ["thornwick", "saltmere", "reedholm"] {
        app.warp(map, 5, 5);
        let s = app.session.as_ref().unwrap();
        let (f, content, art) = (&s.field, &app.ctx.content, &app.ctx.art);
        let painter = Painter::new(art, content, f, 0);
        let (w, h) = (f.width * TILE, f.height * TILE);
        let mut c = Canvas::new(w as usize, h as usize, BG);
        painter.paint_structures(&mut c, 0, 0, (0, 0, f.width - 1, f.height - 1));
        let mut seen = 0;
        for ty in 0..f.height {
            for tx in 0..f.width {
                let d = content.tile(f.tile(tx, ty).unwrap());
                let Some(sp) = art.sprite(&d.sprite).filter(|_| d.wall_shadow) else {
                    continue;
                };
                // Whole buildings, not the nets and oars about them.
                if sp.width < 40 {
                    continue;
                }
                seen += 1;
                let frame = &sp.frames[0];
                let left = tx * TILE + TILE / 2 - sp.width as i32 / 2;
                let top = ty * TILE + TILE - sp.height as i32;
                let mut strip = 0;
                for x in 0..sp.width {
                    let Some(foot) = (0..sp.height)
                        .rev()
                        .find(|&y| sp.pixel(frame, x, y).is_some())
                    else {
                        continue;
                    };
                    for y in 1..=5 {
                        let (px, py) = (left + x as i32, top + foot as i32 + y);
                        if (0..w).contains(&px) && (0..h).contains(&py) {
                            strip += i32::from(tones.contains(&c.get(px as usize, py as usize)));
                        }
                    }
                }
                assert_eq!(strip, 0, "{map}: {} at ({tx}, {ty})", d.id);
            }
        }
        assert!(seen > 0, "{map}: no buildings");
    }
}

/// Every building of the three villages: the ground at its left, where the light comes from, is
/// lit, beside a porch, a plinth or eaves wider than the wall too.
#[test]
fn nothing_dark_lies_on_the_side_of_the_light() {
    use code2quest::app::{Ctx, demo};
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    for map in ["thornwick", "saltmere", "reedholm"] {
        app.warp(map, 5, 5);
        let s = app.session.as_ref().unwrap();
        let (f, content, art) = (&s.field, &app.ctx.content, &app.ctx.art);
        // One building at a time: what stands left of it may well shade its side.
        let buildings = (0..f.height).flat_map(|y| (0..f.width).map(move |x| (x, y)));
        let mut seen = 0;
        for (tx, ty) in buildings {
            let d = content.tile(f.tile(tx, ty).unwrap());
            let Some(sp) = art.sprite(&d.sprite).filter(|_| d.wall_shadow) else {
                continue;
            };
            if sp.width < 40 {
                continue;
            }
            seen += 1;
            let mut alone = f.clone();
            for (i, tile) in alone.tiles.iter_mut().enumerate() {
                let at = (i as i32 % f.width, i as i32 / f.width);
                if at != (tx, ty) {
                    *tile = content.tile_index["grass"];
                }
            }
            let (w, h) = (f.width * TILE, f.height * TILE);
            let mut c = Canvas::new(w as usize, h as usize, BG);
            let all = (0, 0, f.width - 1, f.height - 1);
            Painter::new(art, content, &alone, 0).paint_structures(&mut c, 0, 0, all);
            let mid = tx * TILE + TILE / 2;
            let dark = |x: i32| (0..h).any(|y| c.get(x as usize, y as usize) != BG);
            assert!(!(0..mid).any(dark), "{map}: {} at ({tx}, {ty})", d.id);
            assert!(
                (mid..w).any(dark) || d.id == "lake_shrine",
                "{map}: {}",
                d.id
            );
        }
        assert!(seen > 0, "{map}: no buildings");
    }
}

#[test]
fn a_building_without_it_casts_nothing() {
    let c = painted(&HALF_GRID);
    // Only the wall shades: the plain house and its blocks leave the sand as it was.
    check(&c, HALF, |x, y| wall_shadow(HALF, x, y));
}

#[test]
fn wall_shadow_is_only_for_objects() {
    let ground = "\n[[tile]]\nid = \"test_shady_sand\"\nsprite = \"sand\"\nwalk = true\n\
                  glyph = \"~\"\ncolor = \"red\"\nwall_shadow = true\n";
    let Err(errors) = load("town", ground, &HALF_GRID) else {
        panic!("the content is refused");
    };
    assert!(
        errors
            .iter()
            .any(|e| e
                == "tile test_shady_sand: wall_shadow is only for objects (layer = \"object\")"),
        "{errors:?}"
    );
}

/// The colours of water, in every frame of its texture.
fn water_colours(art: &Art) -> Vec<Rgb> {
    let frames = &art.sprite("water").expect("water").frames;
    let inks = frames.iter().flat_map(|f| f.pixels.iter().flatten());
    inks.map(|&i| art.palette.colors[usize::from(i)]).collect()
}

/// The ground of a village beside a tower four times as long as the house's shadow, all of it
/// sand but a column of `cell` two cells from the wall: for each pixel, whether it is in shadow
/// and whether it is water.
fn beside_tower(cell: &str) -> Vec<Vec<(bool, bool)>> {
    let tall = 128;
    let mut tower = format!("sprite test_tower\nsize {HOUSE} {tall}\nframe base\n");
    for _ in 0..tall {
        tower.push_str(&"m".repeat(HOUSE as usize));
        tower.push('\n');
    }
    let tile = house_tile("test_tower", 'T', "wall_shadow = true\n")
        .replace("sprite = \"test_house\"", "sprite = \"test_tower\"");
    // The foot of the tower on (3, 9), its wall ending with cell 4.
    let row = |x: &str| format!("..{x}.~........\n");
    let map = {
        let mut grid = String::new();
        for y in 0..12 {
            grid.push_str(&row(if y == 9 { "bTb" } else { "..." }));
        }
        format!(
            "id = \"yard\"\nname = \"Yard\"\nkind = \"town\"\nregion = \"Test\"\n\
             grid = \'\'\'\n{grid}\'\'\'\n\n[legend]\n\".\" = \"sand\"\n\"b\" = \"block\"\n\
             \"~\" = \"{cell}\"\n\"T\" = \"test_tower\"\n"
        )
    };
    let game = Assets::embedded();
    let files = game.under("", "").map(|(p, t)| {
        let more = if p == "data/tiles.toml" {
            tile.as_str()
        } else {
            ""
        };
        (p.to_string(), format!("{t}\n{more}"))
    });
    let own = [
        (
            "assets/sprites/tiles/test_tower.sprite".to_string(),
            tower.clone(),
        ),
        ("data/maps/yard.toml".to_string(), map),
    ];
    let a = Assets::from_files(files.chain(own).collect::<Vec<_>>());
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{e:?}"));
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        &content,
    );
    let f = Field::enter("yard", &GameState::new(1, hero, &content), &content);
    let painter = Painter::new(&art, &content, &f, 0);
    let (w, h) = (f.width * TILE, f.height * TILE);
    let mut c = Canvas::new(w as usize, h as usize, BG);
    painter.paint_structures(&mut c, 0, 0, (0, 0, f.width - 1, f.height - 1));
    let blue = water_colours(&art);
    let at = |x: i32, y: i32| {
        let dark = c.get(x as usize, y as usize) != BG;
        (dark, blue.contains(&painter.ground_px(x, y)))
    };
    (0..h)
        .map(|y| (0..w).map(|x| at(x, y)).collect())
        .collect::<Vec<Vec<(bool, bool)>>>()
}

/// A shadow falls on the ground before the first water, along the shore as it is drawn, and
/// neither on the water nor on the ground beyond it.
#[test]
fn a_building_casts_no_shadow_on_water() {
    let (dry, wet) = (beside_tower("sand"), beside_tower("water"));
    let (bank, beyond) = (6 * TILE, 7 * TILE);
    let (mut before, mut crossed) = (0, 0);
    for (y, (dry, wet)) in dry.iter().zip(&wet).enumerate() {
        for (x, (&(whole, _), &(cut, blue))) in dry.iter().zip(wet).enumerate() {
            let x = x as i32;
            assert!(!(cut && blue), "water in shadow at {x}, {y}");
            assert!(!cut || whole, "a shadow of its own at {x}, {y}");
            if x < bank - 3 {
                assert_eq!(cut, whole, "the ground before the water at {x}, {y}");
                before += i32::from(cut);
            } else if x >= beyond {
                assert!(!cut, "past the water at {x}, {y}");
                crossed += i32::from(whole);
            }
        }
    }
    assert!(before > 500, "{before} pixels before the water");
    assert!(crossed > 100, "{crossed} it would have reached beyond");
}

/// The three villages, one building at a time among their own water: its shadow and its foot
/// darken none of it, beside a canal, a moored boat or the shrine in the lake.
#[test]
fn no_water_of_a_village_is_in_a_building_s_shadow() {
    use code2quest::app::{Ctx, demo};
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let blue = water_colours(&app.ctx.art);
    for map in ["thornwick", "saltmere", "reedholm"] {
        app.warp(map, 5, 5);
        let s = app.session.as_ref().unwrap();
        let (f, content, art) = (&s.field, &app.ctx.content, &app.ctx.art);
        let cells = || (0..f.height).flat_map(|y| (0..f.width).map(move |x| (x, y)));
        // The bare ground of the map, water and all, with nothing on it that shades.
        let mut bare = f.clone();
        for ((x, y), tile) in cells().zip(bare.tiles.iter_mut()) {
            if let Some(ground) = f.ground_under(content, x, y) {
                *tile = ground;
            }
        }
        let (w, h) = (f.width * TILE, f.height * TILE);
        let mut wet = 0;
        for (tx, ty) in cells() {
            let idx = f.tile(tx, ty).unwrap();
            let d = content.tile(idx);
            let whole = art.sprite(&d.sprite).is_some_and(|sp| sp.width >= 40);
            if !d.wall_shadow || !(whole || d.long_shadow) {
                continue;
            }
            let mut alone = bare.clone();
            alone.tiles[(ty * f.width + tx) as usize] = idx;
            let painter = Painter::new(art, content, &alone, 0);
            // As far as a shadow can fall about it.
            let sp = art.sprite(&d.sprite).unwrap();
            let left = tx * TILE + TILE / 2 - sp.width as i32 / 2;
            let top = ty * TILE + TILE - sp.height as i32;
            let (cw, ch) = (sp.width as i32 + 100, sp.height as i32 + 20);
            let win = (
                left / TILE - 1,
                top / TILE - 1,
                (left + cw) / TILE,
                (top + ch) / TILE,
            );
            let mut c = Canvas::new(cw as usize, ch as usize, BG);
            painter.paint_structures(&mut c, left, top, win);
            let covered = |x: usize, y: usize| {
                let frame = &sp.frames[0];
                x < sp.width && y < sp.height && sp.pixel(frame, x, y).is_some()
            };
            for y in 0..c.height {
                for x in 0..c.width {
                    let dark = c.get(x, y) != BG && !covered(x, y);
                    if !dark && (x % 8, y % 8) != (0, 0) {
                        continue;
                    }
                    let (wx, wy) = (left + x as i32, top + y as i32);
                    let inside = (0..w).contains(&wx) && (0..h).contains(&wy);
                    if inside && blue.contains(&painter.ground_px(wx, wy)) {
                        wet += 1;
                        assert!(!dark, "{map}: {} at ({tx}, {ty}) on {wx}, {wy}", d.id);
                    }
                }
            }
        }
        assert!(wet > 0 || map == "thornwick", "{map}: no water looked at");
    }
}

#[test]
fn indoors_a_shadow_falls_as_far_as_the_sprite_is_tall() {
    // A chair, a keg or a sack one cell tall: close under it, not a block beside it.
    let indoors = |h| building_shadow(MapKind::Interior, h);
    assert_eq!(indoors(16), (2, 1));
    // A bar stool or a side shelf, a cell and a half; the throne; the test house.
    assert_eq!(indoors(24), (3, 2));
    assert_eq!(indoors(38), (4, 3));
    assert_eq!(indoors(HOUSE as usize), (6, 4));
    // Four cells and up: the full shift.
    assert_eq!(indoors(64), (8, 5));
    assert_eq!(indoors(256), (8, 5));
    // Outdoors every sprite casts the full shift, however short, and only to the right.
    for kind in [MapKind::Town, MapKind::Overworld, MapKind::Dungeon] {
        for h in [16, 24, 38, 48, 64, 256] {
            assert_eq!(
                building_shadow(kind, h),
                (BUILDING_SHADOW, 0),
                "{kind:?}, {h}"
            );
        }
    }
}

#[test]
fn indoors_the_house_casts_its_shape_moved_less() {
    // The same house on an interior map: its shape moved by (6, 4), not (8, 5).
    let shift = building_shadow(MapKind::Interior, HOUSE as usize);
    assert_eq!(shift, (6, 4));
    let c = painted_in("interior", &HALF_GRID);
    let n = check(&c, 0, |x, y| {
        wall_shadow(0, x, y) || house_shadow_by(shift, 0, x, y)
    });
    assert!(n > 2000, "{n} pixels in shadow");
}

/// The test house alone on a map of `ground`, its own cell leading inside if `door`.
fn yard(ground: &str, door: bool) -> (Art, Content, Field) {
    let house = house_tile("test_house", 'H', "wall_shadow = true\n");
    let mut grid = String::new();
    for row in HALF_GRID {
        grid.push_str(&row.replace('#', "."));
        grid.push('\n');
    }
    let warp = if door {
        "\n[[warps]]\nat = [5, 6]\nto = \"yard\"\npos = [1, 1]\n"
    } else {
        ""
    };
    let map = format!(
        "id = \"yard\"\nname = \"Yard\"\nkind = \"town\"\nregion = \"Test\"\ngrid = \'\'\'\n{grid}\'\'\'\n\n\
         [legend]\n\".\" = \"{ground}\"\n\"b\" = \"block\"\n\"H\" = \"test_house\"\n{warp}"
    );
    let game = Assets::embedded();
    let files = game.under("", "").map(|(p, t)| {
        let more = if p == "data/tiles.toml" {
            house.as_str()
        } else {
            ""
        };
        (p.to_string(), format!("{t}\n{more}"))
    });
    let own = [
        (
            "assets/sprites/tiles/test_house.sprite".to_string(),
            house_sprite(),
        ),
        ("data/maps/yard.toml".to_string(), map),
    ];
    let a = Assets::from_files(files.chain(own).collect::<Vec<_>>());
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{e:?}"));
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        &content,
    );
    let field = Field::enter("yard", &GameState::new(1, hero, &content), &content);
    (art, content, field)
}

/// What the foot of that house gets: how many pixels of its front, over its lowest rows, and
/// how many of those of its own cell.
fn grown(ground: &str, door: bool) -> (usize, usize) {
    let (art, content, field) = yard(ground, door);
    let painter = Painter::new(&art, &content, &field, 0);
    let win = (0, 0, field.width - 1, field.height - 1);
    let draw = |grow: bool| {
        let (w, h) = (field.width * TILE, field.height * TILE);
        let mut c = Canvas::new(w as usize, h as usize, BG);
        let mut feet = painter.footings(win, &mut GroundCache::new());
        let feet = if grow { &mut feet[..] } else { &mut [] };
        let pals = painter.palettes(&art.palette);
        paint_items_with(&mut c, &art, pals, &mut painter.objects(win), feet, 0, 0);
        c
    };
    let (bare, full) = (draw(false), draw(true));
    let (mut all, mut cell) = (0, 0);
    for y in 0..bare.height {
        for x in 0..bare.width {
            if bare.get(x, y) != full.get(x, y) {
                let (dx, dy) = (x as i32 - SPRITE_AT.0, y as i32 - SPRITE_AT.1);
                assert!((0..HOUSE).contains(&dx), "beside the house at {x}, {y}");
                assert!((HOUSE - 8..HOUSE).contains(&dy), "off its foot at {x}, {y}");
                all += 1;
                cell += usize::from(x as i32 / TILE == AT.0);
            }
        }
    }
    (all, cell)
}

#[test]
fn grass_and_earth_lie_at_the_foot_by_the_ground() {
    let (grass, before) = grown("grass", false);
    assert!(grass > 100 && before > 0, "{grass} and {before}");
    // None before a door.
    let (grass, before) = grown("grass", true);
    assert!(grass > 60 && before == 0, "{grass} and {before}");
    // Earth and sand are heaped lower than grass; paving leaves the wall as it is.
    for ground in ["path", "sand"] {
        let (heap, _) = grown(ground, false);
        assert!(heap > 40 && heap < 200, "{ground}: {heap}");
    }
    assert_eq!(grown("cobble", false), (0, 0));
}

#[test]
fn long_shadow_needs_wall_shadow() {
    let stall = house_tile("test_stall", 'S', "long_shadow = true\n");
    let Err(errors) = load("town", &stall, &HALF_GRID) else {
        panic!("the content is refused");
    };
    let told = "tile test_stall: long_shadow needs wall_shadow";
    assert!(errors.iter().any(|e| e == told), "{errors:?}");
}

/// Whoever stands in the door has their feet over the earth that comes up to it.
#[test]
fn nobody_in_a_door_has_earth_on_their_feet() {
    let (art, content, field) = yard("path", true);
    let painter = Painter::new(&art, &content, &field, 0);
    let win = (0, 0, field.width - 1, field.height - 1);
    for who in ["hero", "villager_f"] {
        let sprite = art.sprite(who).unwrap();
        let feet = AT.1 * TILE + TILE;
        let person = Item {
            feet,
            x: AT.0 * TILE + TILE / 2 - sprite.width as i32 / 2,
            y: feet - sprite.height as i32,
            sprite: who.into(),
            frame: "down_0".into(),
            recolor: Vec::new(),
            shadow: None,
            scenery: false,
            lit: false,
        };
        let (left, top) = (person.x as usize, person.y as usize);
        let mut items = painter.objects(win);
        items.push(person);
        let mut grown = painter.footings(win, &mut GroundCache::new());
        assert!(!grown.is_empty(), "earth at the door");
        let (w, h) = (field.width * TILE, field.height * TILE);
        let mut c = Canvas::new(w as usize, h as usize, BG);
        let pals = painter.palettes(&art.palette);
        paint_items_with(&mut c, &art, pals, &mut items, &mut grown, 0, 0);
        let frame = sprite.frame("down_0").unwrap();
        for y in 0..sprite.height {
            for x in 0..sprite.width {
                if let Some(ink) = sprite.pixel(frame, x, y) {
                    let own = art.palette.colors[usize::from(ink)];
                    assert_eq!(c.get(left + x, top + y), own, "{who} at {x}, {y}");
                }
            }
        }
    }
}

/// A shadow goes on down a scarp, over the lower ground, and stops where one rises.
#[test]
fn a_shadow_goes_down_a_scarp_and_never_up() {
    let flat = beside_tower("sand");
    let (down, up) = (beside_tower("scarp_rock_e"), beside_tower("scarp_rock_w"));
    let beyond = 7 * TILE as usize;
    let (mut low, mut high) = (0, 0);
    for (y, row) in flat.iter().enumerate() {
        for (x, &(whole, _)) in row.iter().enumerate().skip(beyond) {
            if whole {
                assert!(down[y][x].0, "lit on the lower ground at {x}, {y}");
                low += 1;
            }
            high += usize::from(up[y][x].0);
        }
    }
    assert!(low > 100, "{low} pixels past the scarp");
    assert_eq!(high, 0, "in shadow on the higher ground");
}

/// The lighthouse stands on the highest of three terraces: its shadow is the longest there is,
/// over the edge of its own and on the one below.
#[test]
fn the_lighthouse_shades_the_terrace_below() {
    use code2quest::app::{Ctx, demo};
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.warp("saltmere", 62, 19);
    let f = &app.session.as_ref().unwrap().field;
    let (content, art) = (&app.ctx.content, &app.ctx.art);
    let (tx, ty) = (62, 17);
    assert_eq!(content.tile(f.tile(tx, ty).unwrap()).id, "lighthouse_door");
    // With it, and with grass in its place: what differs is its own.
    let painted = |f: &Field| {
        let (left, top) = (tx * TILE, (ty - 9) * TILE);
        let mut c = Canvas::new(200, 180, BG);
        let win = (tx - 1, ty - 10, tx + 13, ty + 3);
        Painter::new(art, content, f, 0).paint_structures(&mut c, left, top, win);
        c
    };
    let mut without = f.clone();
    without.tiles[(ty * f.width + tx) as usize] = content.tile_index["grass"];
    let (with, without) = (painted(f), painted(&without));
    let own = |x: usize| {
        let rows = 0..with.height;
        rows.filter(|&y| with.get(x, y) != without.get(x, y))
            .count()
    };
    // Its terrace ends with cell 66.
    let edge = ((67 - tx) * TILE) as usize;
    let below: usize = (edge..200).map(own).sum();
    assert!(below > 400, "{below} pixels on the terrace below");
    let furthest = (0..200).rev().find(|&x| own(x) > 0).unwrap();
    assert!(
        furthest >= edge + 30,
        "it reaches {furthest}, the edge is at {edge}"
    );
}
