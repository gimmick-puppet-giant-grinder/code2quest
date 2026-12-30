//! Woods made of trees: every cell of a wood tile has a tree, and the trees hide no one and
//! nothing a player needs to see.

use code2quest::app::mapdraw::{GHOST_FROM, Item, Painter, TILE, hidden};
use code2quest::app::view::person_item;
use code2quest::assets::Assets;
use code2quest::content::{Content, Layer, MapKind};
use code2quest::field::{Field, LONGEST_BUSH_ROW};
use code2quest::game::{Character, GameState};
use code2quest::render::Art;
use std::collections::BTreeSet;

fn load() -> (Art, Content) {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    (art, content)
}

fn game(content: &Content) -> GameState {
    let class = &content.classes[0];
    let hero = Character::new(
        "hero",
        "Wren",
        class,
        class.hero_sprite(),
        class.base,
        content,
    );
    GameState::new(1, hero, content)
}

/// The maps with a wood on them.
fn wooded(content: &Content) -> Vec<String> {
    content
        .maps
        .iter()
        .filter(|(_, m)| m.tiles.iter().any(|&t| content.tile(t).forest.is_some()))
        .map(|(id, _)| id.clone())
        .collect()
}

/// The places on a map a player needs to see, with what is there: where people stand at any
/// hour, chests, signs, levers, triggers and ways out.
fn places(content: &Content, id: &str) -> Vec<((i32, i32), String)> {
    let d = &content.maps[id].def;
    let mut out: Vec<((i32, i32), String)> = Vec::new();
    out.extend(d.npcs.iter().map(|p| (p.at, format!("person {}", p.npc))));
    // A parked NPC's schedule is never read.
    for (nid, n) in content.npcs.iter().filter(|(_, n)| !n.parked) {
        for s in n.schedule.iter().filter(|s| s.map == id) {
            out.push((s.at, format!("person {nid} ({})", s.activity)));
        }
    }
    out.extend(d.chests.iter().map(|c| (c.at, "chest".to_string())));
    out.extend(d.signs.iter().map(|s| (s.at, "sign".to_string())));
    out.extend(d.levers.iter().map(|l| (l.at, "lever".to_string())));
    out.extend(d.warps.iter().map(|w| (w.at, "way out".to_string())));
    for t in &d.triggers {
        out.extend(t.at.iter().map(|&at| (at, "trigger".to_string())));
    }
    out
}

/// Whether a cell is part of a wood and one walks on it.
fn wooded_way(f: &Field, content: &Content, (x, y): (i32, i32)) -> bool {
    f.tile(x, y)
        .map(|t| content.tile(t))
        .is_some_and(|t| t.walk && t.forest.is_some())
}

/// How much the trees hide of someone standing on a cell.
fn share_hidden(art: &Art, content: &Content, f: &Field, (x, y): (i32, i32)) -> f32 {
    let (woods, _) = Painter::new(art, content, f, 0).woods_and_objects(whole(f));
    let sprite = content.classes[0].hero_sprite();
    let at = (x * TILE, y * TILE);
    let there = person_item(art, sprite, Vec::new(), at, "down_0".into());
    hidden(art, &there, &woods)
}

/// The conditions of each change of map `id` that lays another tile on a cell, with that tile.
fn changes(content: &Content, id: &str, at: (i32, i32)) -> Vec<(Vec<String>, usize)> {
    let m = &content.maps[id];
    let single = m.def.patches.iter().filter(|p| p.at == at);
    let mut out: Vec<_> = single
        .map(|p| (p.when.clone(), content.tile_index[&p.tile]))
        .collect();
    for (set, cells) in m.def.patch_sets.iter().zip(&m.sets) {
        let here = cells.iter().filter(|(c, _)| *c == at);
        out.extend(here.map(|&(_, tile)| (set.when.clone(), tile)));
    }
    out
}

/// Whether a change of the map on the cell itself leaves it in plain sight.
fn uncovered_by_a_change(art: &Art, content: &Content, id: &str, at: (i32, i32)) -> bool {
    changes(content, id, at).iter().any(|(when, _)| {
        let mut g = game(content);
        for flag in when.iter().filter_map(|w| w.strip_prefix("flag:")) {
            g.flags.insert(flag.into());
        }
        let f = Field::enter(id, &g, content);
        g.check_all(when, content) && share_hidden(art, content, &f, at) <= GHOST_FROM
    })
}

/// The wood of every map is made of trees: the tile has them, and each of its cells grows a
/// tree, or low bushes where one would hide something.
#[test]
fn every_cell_of_a_wood_grows_something() {
    let (art, content) = load();
    let canopy = content.tile_index["canopy"];
    let wood = content.tile(canopy).forest.as_ref().expect("its trees");
    assert!(!wood.trees.is_empty() && wood.low.is_some());
    let with: Vec<&String> = (content.maps.iter())
        .filter(|(_, m)| m.tiles.contains(&canopy))
        .map(|(id, _)| id)
        .collect();
    assert!(with.len() >= 4, "maps with a wood: {with:?}");
    for id in with {
        let f = Field::enter(id, &game(&content), &content);
        let cells = f.tiles.iter().filter(|&&t| t == canopy).count();
        let (woods, _) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        assert!(
            woods.len() >= cells,
            "{id}: {} on {cells} cells",
            woods.len()
        );
    }
}

/// What is wrong with the hidden ways of a map: something one can use while still under the
/// trees, reached without treading on what opens its clearing; an opener of a single cell,
/// where a game saved on it would not see it; a cell of a way that a change shuts under
/// whoever stands there.
fn wrong_ways(art: &Art, content: &Content, id: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let f = Field::enter(id, &game(content), content);
    let d = &content.maps[id].def;
    let cells: Vec<(i32, i32)> = (0..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .collect();
    let covered = |&at: &(i32, i32)| wooded_way(&f, content, at);
    for &at in cells.iter().filter(|at| covered(at)) {
        for (when, tile) in changes(content, id, at) {
            if !content.tile(tile).walk {
                bad.push(format!("{id} {at:?}: shut under the party by {when:?}"));
            }
        }
    }
    let mut openers = BTreeSet::new();
    for t in d.triggers.iter().filter(|t| t.at.iter().any(&covered)) {
        if t.at.len() < 2 {
            bad.push(format!("{id} {}: an opener needs two cells in a row", t.id));
        }
        openers.extend(t.at.iter().copied());
    }
    // Everywhere the party goes without an opener, from the open ground.
    let walks = |&(x, y): &(i32, i32)| content.walk_at(|x, y| f.tile(x, y), x, y);
    let mut todo: Vec<_> = cells
        .iter()
        .copied()
        .filter(|at| walks(at) && !covered(at) && !openers.contains(at))
        .collect();
    let mut been: BTreeSet<_> = todo.iter().copied().collect();
    let beside = |(x, y): (i32, i32)| [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
    while let Some(at) = todo.pop() {
        for n in beside(at) {
            if walks(&n) && !openers.contains(&n) && f.joined(content, at, n) && been.insert(n) {
                todo.push(n);
            }
        }
    }
    let chests = d.chests.iter().map(|c| (c.at, "chest"));
    let signs = d.signs.iter().map(|s| (s.at, "sign"));
    for (at, what) in chests.chain(signs) {
        let near = beside(at)
            .into_iter()
            .any(|n| been.contains(&n) && covered(&n));
        if near && share_hidden(art, content, &f, at) > GHOST_FROM {
            bad.push(format!(
                "{id} {at:?}: a {what} reached before its clearing opens"
            ));
        }
    }
    bad
}

fn whole(f: &Field) -> (i32, i32, i32, i32) {
    (0, 0, f.width - 1, f.height - 1)
}

#[test]
fn the_woods_hide_no_one_and_nothing_to_use() {
    let (art, content) = load();
    let g = game(&content);
    let sprite = content.classes[0].hero_sprite().to_string();
    let mut bad = Vec::new();
    let maps = wooded(&content);
    assert!(maps.len() >= 4, "wooded maps: {maps:?}");
    for id in &maps {
        let f = Field::enter(id, &g, &content);
        let (woods, _) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        for (at, what) in places(&content, id) {
            let who = person_item(
                &art,
                &sprite,
                Vec::new(),
                (at.0 * TILE, at.1 * TILE),
                "down_0".into(),
            );
            let h = hidden(&art, &who, &woods);
            // What the party discovers may be under the trees until a change of the map on its
            // own cell uncovers it, and what opens a clearing may lie on the covered way to it.
            let on_the_way = what == "trigger"
                && (content.maps[id].def.triggers.iter())
                    .filter(|t| t.at.contains(&at))
                    .any(|t| t.at.iter().any(|&at| wooded_way(&f, &content, at)));
            if h > 0.5 && !on_the_way && !uncovered_by_a_change(&art, &content, id, at) {
                bad.push(format!("{id} {at:?} {what}: {:.0}% hidden", h * 100.0));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} hidden by the woods:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn the_woods_hide_nothing_in_the_way() {
    let (art, content) = load();
    let g = game(&content);
    let mut bad = Vec::new();
    for id in wooded(&content) {
        let f = Field::enter(&id, &g, &content);
        let (woods, objects) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        let hide: BTreeSet<&str> = content
            .tiles
            .iter()
            .filter_map(|t| t.forest.as_ref()?.low.as_ref())
            .flat_map(|l| l.hide.iter().map(String::as_str))
            .collect();
        for o in &objects {
            // What stands in the way, and not one a wood may hide (`Low::hide`: trees,
            // mountains). Its cell is the one under the middle of the sprite's bottom edge.
            let w = art.sprite(&o.sprite).map_or(TILE, |s| s.width as i32);
            let cell = (
                (o.x + w / 2).div_euclid(TILE),
                (o.feet - 1).div_euclid(TILE),
            );
            let Some(t) = f.tile(cell.0, cell.1).map(|t| content.tile(t)) else {
                continue;
            };
            if t.walk || hide.contains(t.id.as_str()) {
                continue;
            }
            let h = hidden(&art, o, &woods);
            if h > GHOST_FROM {
                bad.push(format!("{id} {cell:?} {}: {:.0}% hidden", t.id, h * 100.0));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} objects hidden by the woods:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// Rows of bush cells longer than `LONGEST_BUSH_ROW` where a tree would hide something
/// wherever it stood: (map, first cell, why).
const LONG_BUSH_ROWS: &[(&str, (i32, i32), &str)] = &[];

#[test]
fn no_two_neighbouring_bushes_alike_and_no_long_straight_rows() {
    let (art, content) = load();
    let g = game(&content);
    let low: BTreeSet<&str> = content
        .tiles
        .iter()
        .filter_map(|t| t.forest.as_ref())
        .flat_map(|f| {
            f.low
                .iter()
                .flat_map(|l| l.bushes.iter().map(String::as_str))
        })
        .collect();
    let mut cells = 0;
    let (mut wrong, mut long) = (Vec::new(), Vec::new());
    for id in wooded(&content) {
        let f = Field::enter(&id, &g, &content);
        cells += f.bushes.len();
        // The bush in front never matches the one on its left nor the one above, so there are
        // never more than three alike in a row, across or down (never even two).
        for (&(x, y), &(front, _)) in &f.bushes {
            for n in [(x - 1, y), (x, y - 1)] {
                assert_ne!(
                    f.bushes.get(&n).map(|b| b.0),
                    Some(front),
                    "{id} ({x},{y}) and {n:?}"
                );
            }
        }
        // No row of bush cells longer than `LONGEST_BUSH_ROW`, but those `LONG_BUSH_ROWS`
        // lists, where no tree can stand in it without hiding something.
        let mut run: Vec<(i32, i32)> = Vec::new();
        let mut rows = Vec::new();
        let mut along: Vec<(i32, i32)> = f.bushes.keys().copied().collect();
        along.sort_by_key(|&(x, y)| (y, x));
        for (x, y) in along.into_iter().chain([(i32::MIN, i32::MIN)]) {
            if run.last().is_some_and(|&(px, py)| (px + 1, py) != (x, y)) {
                rows.push(std::mem::take(&mut run));
            }
            run.push((x, y));
        }
        for r in rows.iter().filter(|r| r.len() > LONGEST_BUSH_ROW) {
            let (x, y) = r[0];
            let row = format!("{id} row {y} from x {x}, {} cells", r.len());
            if LONG_BUSH_ROWS
                .iter()
                .any(|&(m, at, _)| m == id && at == (x, y))
            {
                long.push(row);
            } else {
                wrong.push(row);
            }
        }
        // No more than six bushes side by side standing at the same height.
        let (woods, _) = Painter::new(&art, &content, &f, 0).woods_and_objects(whole(&f));
        let mut bushes: Vec<&Item> = woods
            .iter()
            .filter(|o| low.contains(o.sprite.as_str()))
            .collect();
        bushes.sort_by_key(|o| (o.feet, o.x));
        let mut run = 1;
        for w in bushes.windows(2) {
            let (a, b) = (w[0], w[1]);
            run = if a.feet == b.feet && (b.x - a.x - TILE).abs() <= 6 {
                run + 1
            } else {
                1
            };
            assert!(
                run <= 6,
                "{id}: a straight row of bushes ending at x {} y {}",
                b.x,
                b.feet
            );
        }
    }
    assert!(cells > 0, "no bushes anywhere");
    assert!(
        wrong.is_empty(),
        "rows of bushes too long:\n{}",
        wrong.join("\n")
    );
    assert_eq!(
        long.len(),
        LONG_BUSH_ROWS.len(),
        "a long row listed that is no longer there: {long:?}"
    );
}

#[test]
fn a_woods_edge_stands_on_the_ground_around_it() {
    let (_, content) = load();
    let g = game(&content);
    let wood = |f: &Field, x: i32, y: i32| {
        f.tile(x, y)
            .is_none_or(|t| content.tile(t).forest.is_some())
    };
    let mut bad = Vec::new();
    for id in wooded(&content) {
        let f = Field::enter(&id, &g, &content);
        let (mut inner, mut edge) = (0, 0);
        for y in 0..f.height {
            for x in 0..f.width {
                if !wood(&f, x, y) {
                    continue;
                }
                let ground = f.ground_under(&content, x, y).expect("ground");
                let own = content.tile(ground).forest.is_some();
                // Inside the wood its own ground shows between the trees, at its edge the ground
                // around it. Under low bushes either: the nearest other ground if there is one.
                let inside = wood(&f, x - 1, y)
                    && wood(&f, x + 1, y)
                    && wood(&f, x, y - 1)
                    && wood(&f, x, y + 1);
                if inside && f.bushes.contains_key(&(x, y)) {
                    continue;
                }
                if inside {
                    if !own {
                        bad.push(format!(
                            "{id} ({x},{y}): inside the wood, not its own ground"
                        ));
                    }
                    inner += 1;
                } else {
                    // Next to open ground, that ground. Against mountains or the map's border
                    // with no ground near, the wood's own will do.
                    let open = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                        .into_iter()
                        .filter_map(|(x, y)| f.tile(x, y).map(|t| content.tile(t)))
                        .any(|t| t.layer == Layer::Ground && t.forest.is_none());
                    if own && open {
                        bad.push(format!("{id} ({x},{y}): at the edge, its own ground"));
                    }
                    edge += 1;
                }
            }
        }
        assert!(
            inner > 0 && edge > 0,
            "{id}: {inner} inside, {edge} at the edge"
        );
    }
    assert!(bad.is_empty(), "{}:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn someone_behind_a_tree_shows_through_and_in_front_does_not() {
    let (art, content) = load();
    let sprite = content.classes[0].hero_sprite().to_string();
    let tree = |feet: i32| {
        let sp = art.sprite("tree_c").unwrap();
        Item {
            feet,
            x: 8 - sp.width as i32 / 2 + 8,
            y: feet - sp.height as i32,
            sprite: "tree_c".into(),
            frame: sp.frames[0].name.clone(),
            recolor: Vec::new(),
            shadow: None,
            scenery: true,
            lit: false,
        }
    };
    let who = person_item(&art, &sprite, Vec::new(), (0, 0), "down_0".into());
    // A tree a cell lower stands in front and hides most of them: they show through.
    assert!(hidden(&art, &who, &[tree(who.feet + TILE)]) > GHOST_FROM);
    // The same tree a cell higher stands behind them: nothing to show.
    assert_eq!(hidden(&art, &who, &[tree(who.feet - TILE)]), 0.0);
    // Nothing in the way, nothing hidden.
    assert_eq!(hidden(&art, &who, &[]), 0.0);
}

/// The ground tiles and the declared grounds in the eight cells around (x, y).
fn ring(f: &Field, content: &Content, x: i32, y: i32) -> Vec<(usize, bool)> {
    let mut out = Vec::new();
    for (dx, dy) in (-1..=1).flat_map(|dy| (-1..=1).map(move |dx| (dx, dy))) {
        let Some(n) = f.tile(x + dx, y + dy).filter(|_| (dx, dy) != (0, 0)) else {
            continue;
        };
        let t = content.tile(n);
        match (&t.ground, t.layer) {
            (_, Layer::Ground) => out.push((n, true)),
            (Some(id), _) => out.extend(content.tile_index.get(id).map(|&g| (g, false))),
            _ => {}
        }
    }
    out
}

#[test]
fn every_object_outdoors_stands_on_some_ground() {
    // Where a sprite is see-through the ground under it shows; with none it would be ink.
    let (_, content) = load();
    let g = game(&content);
    let mut bad = Vec::new();
    let mut objects = 0;
    for (id, m) in &content.maps {
        if !matches!(m.def.kind, MapKind::Town | MapKind::Overworld) {
            continue;
        }
        let f = Field::enter(id, &g, &content);
        for y in 0..f.height {
            for x in 0..f.width {
                let Some(t) = f.tile(x, y) else { continue };
                if content.tile(t).layer == Layer::Ground {
                    continue;
                }
                objects += 1;
                if f.ground_under(&content, x, y).is_none() {
                    bad.push(format!("{id} ({x},{y}) {}", content.tile(t).id));
                }
            }
        }
    }
    assert!(objects > 1000, "{objects} objects");
    assert!(
        bad.is_empty(),
        "{} with no ground:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

#[test]
fn in_the_sea_or_in_a_wood_an_object_takes_their_ground() {
    // A cliff's foot among water stays on the water, whatever ground the cliff's other
    // pieces declare; an object ringed mostly by wood stands in it.
    let (_, content) = load();
    let g = game(&content);
    let (mut sea, mut woods, mut bad) = (0, 0, Vec::new());
    for id in content.maps.keys() {
        let f = Field::enter(id, &g, &content);
        for y in 0..f.height {
            for x in 0..f.width {
                let Some(t) = f.tile(x, y) else { continue };
                let d = content.tile(t);
                if d.layer == Layer::Ground || d.ground.is_some() {
                    continue;
                }
                let around = ring(&f, &content, x, y);
                let count = |p: &dyn Fn(usize) -> bool, real: bool| {
                    around
                        .iter()
                        .filter(|&&(g, r)| p(g) && (r || !real))
                        .count()
                };
                let wood = |g: usize| content.tile(g).forest.is_some();
                let water = |g: usize| content.tile(g).water;
                let tiles = around.iter().filter(|&&(g, r)| r && !wood(g)).count();
                let under = f.ground_under(&content, x, y).map(|g| content.tile(g));
                if 2 * count(&wood, false) > around.len() {
                    woods += 1;
                    if under.is_none_or(|u| u.forest.is_none()) {
                        bad.push(format!("{id} ({x},{y}) {}: in a wood, not on it", d.id));
                    }
                } else if 2 * count(&water, true) > tiles && tiles > 0 {
                    sea += 1;
                    if under.is_none_or(|u| !u.water) {
                        bad.push(format!("{id} ({x},{y}) {}: in water, not on it", d.id));
                    }
                }
            }
        }
    }
    assert!(sea > 10 && woods > 100, "{sea} in water, {woods} in woods");
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_trees_of_a_wood_stand_on_the_grid() {
    // As if everything were on a grid: each tree on the middle of its cell's bottom edge,
    // the rows not staggered and no tree strayed, at the north edge either.
    let (_, content) = load();
    let mut woods = 0;
    for d in &content.tiles {
        if let Some(f) = &d.forest {
            woods += 1;
            assert_eq!((f.shift, f.jitter), (0, (0, 0)), "{}", d.id);
            assert_eq!(f.north_edge, None, "{}", d.id);
        }
    }
    assert!(woods > 0);
    for id in ["forest", "forest_b", "pine_b"] {
        let d = content.tile(content.tile_index[id]);
        assert!(!d.jitter, "{id} strays from its cell");
    }
}

/// A wood with a way into it from the open ground on its east side, all under the trees, and a
/// chest at its end on (9, 9). `opener`: the cells of the silent trigger that opens the
/// clearing; `changed`: the cells the clearing takes.
fn grove(opener: &[(i32, i32)], changed: &[(i32, i32)]) -> (Art, Content) {
    let game = Assets::embedded();
    let tiles = game.get("data/tiles.toml").unwrap();
    let start = tiles.find("[[tile]]\nid = \"canopy\"\n").expect("the wood");
    let rest = &tiles[start + 1..];
    let end = start + 1 + rest.find("[[tile]]").unwrap_or(rest.len());
    let way = tiles[start..end]
        .replace(
            "id = \"canopy\"\n",
            "id = \"test_way\"\nterrain = \"canopy\"\n",
        )
        .replace("walk = false", "walk = true");
    assert!(way.contains("walk = true"));
    let mut rows = vec![vec!['%'; 24]; 18];
    rows[9][9..].fill('_');
    for row in &mut rows {
        row[23] = '.';
    }
    let grid: String = rows
        .iter()
        .map(|r| r.iter().collect::<String>() + "\n")
        .collect();
    let patches: String = changed
        .iter()
        .map(|(x, y)| {
            format!("[[patches]]\nat = [{x}, {y}]\ntile = \"grass\"\nwhen = [\"flag:found\"]\n\n")
        })
        .collect();
    let trigger = if opener.is_empty() {
        String::new()
    } else {
        let at: Vec<String> = opener.iter().map(|(x, y)| format!("[{x}, {y}]")).collect();
        let at = at.join(", ");
        format!("[[triggers]]\nid = \"open\"\nat = [{at}]\nscene = \"test_open\"\n\n")
    };
    let map = format!(
        "id = \"grove\"\nname = \"Grove\"\nkind = \"town\"\nregion = \"Test\"\n\
         grid = \'\'\'\n{grid}\'\'\'\n\n[legend]\n\"%\" = \"canopy\"\n\"_\" = \"test_way\"\n\
         \".\" = \"grass\"\n\n[[chests]]\nid = \"grove_chest\"\nat = [9, 9]\ngold = 5\n\n\
         {trigger}{patches}"
    );
    let scene = "[[scene]]\nid = \"test_open\"\nstart = \"a\"\n\n[scene.nodes.a]\nquiet = true\ndo = [\"set:found\"]\n";
    let files = game.under("", "").map(|(p, t)| {
        let more = if p == "data/tiles.toml" {
            way.as_str()
        } else {
            ""
        };
        (p.to_string(), format!("{t}\n{more}"))
    });
    let own = [
        ("data/maps/grove.toml".to_string(), map),
        ("data/scenes/test_open.toml".to_string(), scene.to_string()),
    ];
    let a = Assets::from_files(files.chain(own).collect::<Vec<_>>());
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{e:?}"));
    (art, content)
}

/// The clearing round the chest, and the two cells of the way before the one beside it.
const CLEARING: [(i32, i32); 5] = [(8, 9), (9, 9), (10, 9), (9, 8), (10, 8)];
const OPENER: [(i32, i32); 2] = [(12, 9), (13, 9)];

/// A chest in the wood itself, on a cell of it one walks on: the trees stand about it as
/// anywhere, so nothing tells it from outside. Once a flag opens a clearing there they give way
/// to low bushes, as about any chest.
#[test]
fn a_chest_in_the_wood_is_told_by_nothing_until_its_clearing_opens() {
    let (art, content) = grove(&[], &CLEARING);
    let mut g = game(&content);
    let about = |f: &Field| {
        let near = |&&(x, y): &&(i32, i32)| (7..=11).contains(&x) && (6..=13).contains(&y);
        f.bushes.keys().filter(near).count()
    };
    let mut f = Field::enter("grove", &g, &content);
    assert_eq!(about(&f), 0, "low bushes about it");
    let share = |f: &Field| share_hidden(&art, &content, f, (9, 9));
    assert!(share(&f) > GHOST_FROM, "the wood is open over it");
    g.flags.insert("found".into());
    f.refresh(&g, &content);
    assert!(about(&f) > 3, "trees still about the clearing");
    assert!(share(&f) < GHOST_FROM, "the chest is under the trees");
}

/// Every hidden way of the game: nothing at its end is used blind, before the clearing opens,
/// and no one is ever shut in it. The rule is tried on woods with each fault first.
#[test]
fn a_hidden_way_opens_its_clearing_before_anything_is_reached() {
    let told = |opener: &[(i32, i32)], changed: &[(i32, i32)]| {
        let (art, content) = grove(opener, changed);
        let shown = uncovered_by_a_change(&art, &content, "grove", (9, 9));
        (shown, wrong_ways(&art, &content, "grove"))
    };
    assert_eq!(told(&OPENER, &CLEARING), (true, Vec::new()));
    let fault = |opener: &[(i32, i32)], said: &str| {
        let (_, bad) = told(opener, &CLEARING);
        assert!(bad.iter().any(|b| b.contains(said)), "{said}: {bad:?}");
    };
    fault(&[], "reached before");
    fault(&[(9, 9), (8, 9)], "reached before");
    fault(&[(12, 9)], "two cells");
    // With nothing to uncover it the chest is simply lost in the wood.
    assert!(!told(&OPENER, &[(10, 9)]).0);
    let (art, content) = load();
    let bad: Vec<String> = wooded(&content)
        .iter()
        .flat_map(|id| wrong_ways(&art, &content, id))
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // The four of Thornwick are there to be looked at: what each hides, all of it under the
    // trees until its clearing opens, and the trigger on the way to it.
    let f = Field::enter("thornwick", &game(&content), &content);
    let d = &content.maps["thornwick"].def;
    let chests = d.chests.iter().map(|c| c.at);
    let lost: BTreeSet<(i32, i32)> = chests
        .chain(d.signs.iter().map(|s| s.at))
        .filter(|&at| share_hidden(&art, &content, &f, at) > GHOST_FROM)
        .collect();
    let ends = [(3, 15), (4, 15), (28, 56), (45, 3), (86, 5)];
    assert_eq!(lost, BTreeSet::from(ends));
    let ways: BTreeSet<(i32, i32)> = (d.triggers.iter())
        .filter(|t| t.at.iter().any(|&at| wooded_way(&f, &content, at)))
        .map(|t| t.at[0])
        .collect();
    assert_eq!(ways.len(), 4, "openers on the ways: {ways:?}");
}

/// The way played: a trigger without a word opens the clearing, at a walk and with the
/// hourglass, and from a game left under the trees, on the opener itself too.
#[test]
fn a_silent_trigger_opens_the_clearing_however_one_comes() {
    use code2quest::app::{App, Ctx, Settings, demo};
    use code2quest::input::{Act, Keymap};
    use code2quest::key::{KeyCode, KeyEvent};
    let start = |at: (i32, i32)| {
        let (art, content) = grove(&OPENER, &CLEARING);
        let settings = Settings {
            effects: false,
            ..Settings::default()
        };
        let keys = Keymap::parse(Keymap::default_text()).unwrap();
        let mut app = demo::village(Ctx::new(art, content, settings, keys));
        app.warp("grove", at.0, at.1);
        for _ in 0..5 {
            app.tick();
        }
        app
    };
    let state = |app: &App| {
        let s = app.session.as_ref().unwrap();
        let open = !wooded_way(&s.field, &app.ctx.content, (9, 9));
        ((s.g.x, s.g.y), s.g.flags.contains("found"), open)
    };
    // From the open ground, from the middle of the way, and from either cell of the opener; and
    // running from the open ground, three times as fast.
    let starts = [(23, 9), (16, 9), OPENER[1], OPENER[0]].map(|at| (at, false));
    for (from, running) in starts.into_iter().chain([((23, 9), true)]) {
        let mut app = start(from);
        if running {
            let g = &mut app.session.as_mut().unwrap().g;
            g.inventory.insert("ferry_glass".into(), 1);
            app.key(KeyEvent::from(KeyCode::Char('f')));
            assert_eq!(app.hurry(), 3);
        }
        assert_eq!(state(&app), (from, false, false), "before a step");
        for _ in 0..400 {
            if state(&app).0 == (10, 9) {
                break;
            }
            app.press(Act::Left);
            app.tick();
        }
        // A game left on the last cell of the opener has to step back on it.
        if from == OPENER[0] {
            assert!(!state(&app).1);
            for _ in 0..400 {
                if state(&app).1 {
                    break;
                }
                app.press(Act::Right);
                app.tick();
            }
        }
        let (at, found, open) = state(&app);
        assert!(found && open, "from {from:?}, at {at:?}: {found} {open}");
    }
}
