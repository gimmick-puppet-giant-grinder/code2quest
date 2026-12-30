//! The rooms of Thornwick are as they look: a cell that blocks the way and is met from open
//! floor is at least half covered by what is drawn on it (a chair seen from the side, a little
//! less), every sign and chest can be used, and a chair does not keep the party from its table.

use code2quest::app::mapdraw::{Painter, TILE, paint_items};
use code2quest::app::view::chest_sprite;
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::content::{Autotile, Content, MapKind};
use code2quest::field::Field;
use code2quest::game::GameState;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::render::{Art, Canvas, Rgb};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

type Cell = (i32, i32);
const SIDES: [Cell; 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

/// How many of a cell's 256 pixels are drawn on, at least, if it blocks the way: half of them.
const HALF: usize = (TILE * TILE) as usize / 2;
/// The chairs seen from the side keep the drawing they have always had, narrower than half a
/// cell, and block the way as they always did. These five and no others, and no less than they
/// cover now.
const SIDE_CHAIRS: [&str; 5] = [
    "chair_side_l",
    "chair_side_r",
    "chair_side_l_rug",
    "chair_side_r_rug",
    "chair_side_l_rug_ne",
];
const SIDE_CHAIR: usize = 112;

fn ctx() -> Ctx {
    Ctx::boot(None).expect("content loads")
}

/// The rooms one can walk into from Thornwick.
fn rooms(c: &Content) -> BTreeSet<String> {
    let mut seen = BTreeSet::from(["thornwick".to_string()]);
    let mut open = VecDeque::from(["thornwick".to_string()]);
    while let Some(m) = open.pop_front() {
        for w in &c.map(&m).def.warps {
            if c.map(&w.to).def.kind == MapKind::Interior && seen.insert(w.to.clone()) {
                open.push_back(w.to.clone());
            }
        }
    }
    seen.remove("thornwick");
    seen
}

/// The states of the game a room looks different in: as a new game finds it, and with what each
/// of its patches waits for.
fn states(c: &Content, g: &GameState, id: &str) -> Vec<GameState> {
    let def = &c.map(id).def;
    let whens = def.patches.iter().map(|p| &p.when);
    let whens = whens.chain(def.patch_sets.iter().map(|p| &p.when));
    let whens: BTreeSet<&Vec<String>> = whens.collect();
    let mut out = vec![g.clone()];
    for when in whens {
        let mut g = g.clone();
        for w in when {
            if let Some(f) = w.strip_prefix("flag:") {
                g.flags.insert(f.into());
            } else if let Some(f) = w.strip_prefix("!flag:") {
                g.flags.remove(f);
            }
        }
        out.push(g);
    }
    out
}

/// Whether the furniture and the walls leave a cell to walk on; people do not count.
fn open(c: &Content, f: &Field, (x, y): Cell) -> bool {
    c.walk_at(|x, y| f.tile(x, y), x, y) && f.chest_at(x, y).is_none()
}

/// The cells of a room reached on foot from every way in.
fn floor(c: &Content, f: &Field) -> BTreeSet<Cell> {
    let ways = c.maps.values().flat_map(|m| &m.def.warps);
    let ins = ways.filter(|w| w.to == f.map_id).map(|w| w.pos);
    let mut seen: BTreeSet<Cell> = ins.collect();
    let mut queue: VecDeque<Cell> = seen.iter().copied().collect();
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in SIDES {
            let n = (x + dx, y + dy);
            if open(c, f, n) && f.joined(c, (x, y), n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen
}

/// How many pixels of each cell something is drawn on: fences, furniture and chests, not the
/// floor nor the shadows. Painted over two colours, what is drawn is the same on both.
fn covered(art: &Art, c: &Content, f: &Field) -> impl Fn(Cell) -> usize {
    let (w, h) = (f.width, f.height);
    let painter = Painter::new(art, c, f, 0);
    let all = (0, 0, w - 1, h - 1);
    let over = |ground: Rgb| {
        let mut canvas = Canvas::new((w * TILE) as usize, (h * TILE) as usize, ground);
        painter.paint_structures(&mut canvas, 0, 0, all);
        let mut items = painter.objects(all);
        items.iter_mut().for_each(|i| i.shadow = None);
        let pal = painter.palette();
        paint_items(&mut canvas, art, painter.palettes(pal), &mut items, 0, 0);
        for chest in &f.chests {
            let Some(sp) = chest_sprite(c, chest, false).and_then(|n| art.sprite(n)) else {
                continue;
            };
            let frame = sp.frame("base").unwrap_or(&sp.frames[0]).name.clone();
            let x = chest.at.0 * TILE + TILE / 2 - sp.width as i32 / 2;
            let y = (chest.at.1 + 1) * TILE - sp.height as i32;
            canvas.draw(pal, sp, &frame, x, y, Default::default());
        }
        canvas
    };
    let (a, b) = (over(Rgb(255, 0, 255)), over(Rgb(0, 255, 0)));
    move |(x, y)| {
        let cell = (0..TILE).flat_map(|dy| (0..TILE).map(move |dx| (dx, dy)));
        cell.filter(|(dx, dy)| {
            let at = ((x * TILE + dx) as usize, (y * TILE + dy) as usize);
            a.get(at.0, at.1) == b.get(at.0, at.1)
        })
        .count()
    }
}

/// The cells of the rooms of Thornwick that block the way beside open floor with less drawn on
/// them than `HALF`, or `SIDE_CHAIR` for the `SIDE_CHAIRS`. Walls, and what hangs on them, block
/// by themselves.
fn bare(art: &Art, c: &Content, g: &GameState) -> Vec<String> {
    let mut out = BTreeSet::new();
    for id in rooms(c) {
        for g in states(c, g, &id) {
            let f = Field::enter(&id, &g, c);
            let reached = floor(c, &f);
            let drawn = covered(art, c, &f);
            for (x, y) in (0..f.height).flat_map(|y| (0..f.width).map(move |x| (x, y))) {
                let tile = c.tile(f.tile(x, y).expect("in the room"));
                let wall = matches!(
                    tile.autotile,
                    Some(Autotile::Wall | Autotile::Overlay | Autotile::Roof)
                );
                let met = SIDES.iter().any(|d| reached.contains(&(x + d.0, y + d.1)));
                if wall || !met || open(c, &f, (x, y)) {
                    continue;
                }
                let n = drawn((x, y));
                let side_chair = SIDE_CHAIRS.contains(&tile.id.as_str());
                let least = if side_chair { SIDE_CHAIR } else { HALF };
                if n < least {
                    out.insert(format!("{id} ({x}, {y}) {}: {n} pixels", tile.id));
                }
            }
        }
    }
    out.into_iter().collect()
}

#[test]
fn what_blocks_the_way_in_the_rooms_of_thornwick_is_seen() {
    let ctx = ctx();
    let g = demo::demo_game(&ctx);
    let bare = bare(&ctx.art, &ctx.content, &g);
    assert!(bare.is_empty(), "{}", bare.join("\n"));
}

/// Only the side chairs may cover less than half a cell, and only down to what they cover now:
/// a bar stool that blocks the way drawn as one of them is told, and so is a chair drawn smaller.
#[test]
fn the_side_chairs_are_the_only_ones_let_off() {
    let mut ctx = ctx();
    let g = demo::demo_game(&ctx);
    let c = &mut ctx.content;
    let stool = c.tile_index["bar_stool"];
    let chair = c.tile_index["chair_side_l_rug_ne"];
    c.tiles[stool].walk = false;
    c.tiles[stool].sprite = c.tiles[c.tile_index["chair_side_r"]].sprite.clone();
    c.tiles[chair].sprite = "stool".into();
    assert_eq!(
        bare(&ctx.art, &ctx.content, &g),
        [
            "inn (2, 4) bar_stool: 112 pixels",
            "inn (3, 4) bar_stool: 112 pixels",
            "thornwick_cottage (5, 3) chair_side_l_rug_ne: 70 pixels",
        ]
    );
}

/// Whether a thing at `at` is used from the floor `reached`: from beside it, or over a chair
/// if it is a table.
fn used(c: &Content, f: &Field, reached: &BTreeSet<Cell>, at: Cell) -> bool {
    let tile = |x: i32, y: i32| f.tile(x, y).map(|t| c.tile(t));
    let table = tile(at.0, at.1).is_some_and(|t| t.is_table());
    SIDES.iter().any(|&(dx, dy)| {
        let n = (at.0 + dx, at.1 + dy);
        let seat = tile(n.0, n.1).is_some_and(|t| t.is_seat());
        reached.contains(&n) || (table && seat && reached.contains(&(n.0 + dx, n.1 + dy)))
    })
}

/// The cells of each chest of a room: two for a wide one, whose halves share an id.
fn chests(f: &Field) -> Vec<Vec<Cell>> {
    let mut by_id: BTreeMap<&str, Vec<Cell>> = BTreeMap::new();
    for h in &f.chests {
        by_id.entry(&h.id).or_default().push(h.at);
    }
    by_id.into_values().collect()
}

/// Whether what stands on `cells` is used from one of them at least: a wide chest opens from
/// either half.
fn used_from_any(c: &Content, f: &Field, reached: &BTreeSet<Cell>, cells: &[Cell]) -> bool {
    cells.iter().any(|&at| used(c, f, reached, at))
}

#[test]
fn a_wide_chest_is_reached_from_either_half_and_lost_when_both_are_shut() {
    let ctx = ctx();
    let c = &ctx.content;
    let mut f = Field::enter("aldren_house", &demo::demo_game(&ctx), c);
    // Two halves of one chest and a small one beside them, in the corner of the dining room.
    let half = code2quest::field::FieldChest {
        id: "wide".into(),
        at: (1, 12),
        item: None,
        count: 1,
        gold: 0,
        hidden: false,
        look: None,
        look_open: None,
        breaks: None,
        scene: None,
        text: Vec::new(),
        blocked: Vec::new(),
        blocked_once: false,
    };
    let at = |id: &str, x: i32| code2quest::field::FieldChest {
        id: id.into(),
        at: (x, 12),
        ..half.clone()
    };
    f.chests = vec![at("wide", 1), at("small", 4), at("wide", 2)];
    let cells = chests(&f);
    assert_eq!(cells, [vec![(4, 12)], vec![(1, 12), (2, 12)]]);
    let from = |cells: &[Cell], floor: &[Cell]| {
        used_from_any(c, &f, &floor.iter().copied().collect(), cells)
    };
    let (small, wide) = (&cells[0], &cells[1]);
    assert!(from(wide, &[(1, 11)]), "over the left half");
    assert!(from(wide, &[(2, 11)]), "over the right half");
    assert!(!from(wide, &[(4, 11), (2, 10)]), "both halves shut");
    assert!(
        !from(small, &[(2, 11)]),
        "a small one from its own cell only"
    );
}

#[test]
fn every_sign_and_chest_in_the_rooms_of_thornwick_is_reached() {
    let ctx = ctx();
    let c = &ctx.content;
    let g = demo::demo_game(&ctx);
    let (mut things, mut lost) = (0, BTreeSet::new());
    for id in rooms(c) {
        for g in states(c, &g, &id) {
            let f = Field::enter(&id, &g, c);
            let reached = floor(c, &f);
            let signs = c.map(&id).def.signs.iter().map(|s| ("sign", vec![s.at]));
            for (what, cells) in signs.chain(chests(&f).into_iter().map(|h| ("chest", h))) {
                things += 1;
                if !used_from_any(c, &f, &reached, &cells) {
                    lost.insert(format!("{id} {:?}: {what}", cells[0]));
                }
            }
        }
    }
    assert!(things > 50, "{things}");
    assert!(lost.is_empty(), "{lost:#?}");
}

/// What Confirm opens, from `at` facing `d`: the scene or the words, if any.
fn read(app: &mut App, map: &str, at: Cell, d: Dir) -> Option<String> {
    app.warp(map, at.0, at.1);
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.field.npcs.clear();
    (s.g.x, s.g.y, s.g.facing) = (at.0, at.1, d);
    app.press(Act::Confirm);
    let said = matches!(app.stack.last(), Some(Mode::Talk(_))).then(|| demo::said(app));
    app.stack.truncate(1);
    app.queue.clear();
    said
}

/// Walking up to something written on open floor steps onto it, past the words: in a room they
/// are on what blocks the way, and only a glint is read from where the party stands.
#[test]
fn nothing_written_in_the_rooms_of_thornwick_is_walked_over() {
    let ctx = ctx();
    let c = &ctx.content;
    let g = demo::demo_game(&ctx);
    let mut lost = BTreeSet::new();
    for id in rooms(c) {
        for g in states(c, &g, &id) {
            let f = Field::enter(&id, &g, c);
            for sign in &c.map(&id).def.signs {
                let told = sign.scene.is_none() || g.check_all(&sign.when, c);
                if told && open(c, &f, sign.at) && !f.glints(sign.at, &g, c) {
                    lost.insert(format!("{id} {:?}", sign.at));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

#[test]
fn the_hay_of_the_farm_is_read_at_each_stack() {
    let mut app = demo::village(ctx());
    app.ctx.settings.effects = false;
    for (at, d) in [
        ((3, 7), Dir::Left),
        ((3, 11), Dir::Left),
        ((9, 11), Dir::Right),
    ] {
        let said = read(&mut app, "farm", at, d).expect("the hay has its words");
        let words = said.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(words.contains("Only the hay is left"), "{at:?}: {said}");
    }
}

#[test]
fn over_a_chair_confirm_reads_the_table() {
    let mut app = demo::village(ctx());
    app.ctx.settings.effects = false;
    let c = app.ctx.content.clone();
    let g = app.session.as_ref().unwrap().g.clone();
    let mut read_over = 0;
    for id in rooms(&c) {
        let f = Field::enter(&id, &g, &c);
        let reached = floor(&c, &f);
        let signs = &c.map(&id).def.signs;
        let written = |at: Cell| signs.iter().any(|s| s.at == at);
        for &at in &reached {
            for d in DIRS {
                let (dx, dy) = d.delta();
                let (seat, behind) = ((at.0 + dx, at.1 + dy), (at.0 + 2 * dx, at.1 + 2 * dy));
                let tile = |p: Cell| f.tile(p.0, p.1).map(|t| c.tile(t));
                if !tile(seat).is_some_and(|t| t.is_seat()) || written(seat) {
                    continue;
                }
                let said = read(&mut app, &id, at, d);
                let table = tile(behind).is_some_and(|t| t.is_table());
                // Only a table is read over a chair, and only if it has something to say.
                assert_eq!(
                    said.is_some(),
                    table && written(behind),
                    "{id} {at:?} {d:?}: {said:?}"
                );
                read_over += usize::from(said.is_some());
            }
        }
    }
    assert!(read_over > 3, "{read_over}");
}
