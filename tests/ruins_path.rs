//! The hill under the ruins of the Vale: the path climbs it by two flights of steps, and its slopes
//! are meadow to walk on, as easy to cross as the grass was.

use code2quest::assets::Assets;
use code2quest::content::{Content, TileDef};
use code2quest::render::Art;
use std::collections::{HashSet, VecDeque};

type Cell = (i32, i32);

/// The top and the bottom cell of each flight, from the ruins down.
const STEPS: [[Cell; 2]; 2] = [[(73, 30), (73, 31)], [(71, 35), (71, 36)]];
/// Where the path leaves the bridge, and the cell in front of the ruins' door.
const BRIDGE: Cell = (67, 50);
const DOOR: Cell = (72, 27);

fn content() -> Content {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    match Content::load(&a, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{}", errors.join("\n")),
    }
}

fn tile(c: &Content, at: Cell) -> &TileDef {
    c.tile(c.map("vale").tile_at(at.0, at.1).expect("on the Vale"))
}

fn walk(c: &Content, (x, y): Cell) -> bool {
    let m = c.map("vale");
    c.walk_at(|x, y| m.tile_at(x, y), x, y)
}

fn is_step(t: &TileDef) -> bool {
    t.id.starts_with("hill_steps_")
}

fn is_path(t: &TileDef) -> bool {
    t.id == "path" || t.terrain.as_deref() == Some("path")
}

/// Whether the path alone, with the steps on it, leads from the bridge to the door of the ruins
/// when `shut` cells are out of use.
fn the_path_arrives(c: &Content, shut: &[Cell]) -> bool {
    let mut seen = HashSet::from([BRIDGE]);
    let mut next = VecDeque::from([BRIDGE]);
    while let Some((x, y)) = next.pop_front() {
        if (x, y) == DOOR {
            return true;
        }
        for at in [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)] {
            let t = tile(c, at);
            let on = at == DOOR || is_path(t) || is_step(t);
            if on && walk(c, at) && !shut.contains(&at) && seen.insert(at) {
                next.push_back(at);
            }
        }
    }
    false
}

#[test]
fn the_path_climbs_to_the_ruins_by_both_flights_of_steps() {
    let c = content();
    assert!(is_path(tile(&c, BRIDGE)), "the path starts at the bridge");
    assert!(the_path_arrives(&c, &[]), "from the bridge to {DOOR:?}");
    for flight in STEPS {
        for at in flight {
            assert!(is_step(tile(&c, at)), "steps at {at:?}");
            assert!(!the_path_arrives(&c, &[at]), "the path goes by {at:?}");
        }
        // The path meets them above and below, and two free cells lie at either end.
        let [(x, top), (_, foot)] = flight;
        assert!(is_path(tile(&c, (x, top - 1))) && is_path(tile(&c, (x, foot + 1))));
        for y in [top - 2, top - 1, foot + 1, foot + 2] {
            assert!(walk(&c, (x, y)), "({x}, {y}) is free");
        }
    }
    let m = c.map("vale");
    let steps = (0..m.height)
        .flat_map(|y| (0..m.width).map(move |x| (x, y)))
        .filter(|&at| is_step(tile(&c, at)))
        .count();
    assert_eq!(steps, 4, "no steps anywhere else");
}

#[test]
fn the_slopes_are_walked_over_and_battles_come_as_on_the_grass_and_the_path() {
    let c = content();
    let of = |id: &str| c.tile(c.tile_index[id]).encounter;
    let m = c.map("vale");
    let mut slopes = 0;
    for y in 0..m.height {
        for x in 0..m.width {
            let t = tile(&c, (x, y));
            if t.id.starts_with("grass_hill_") {
                slopes += 1;
                assert_eq!(t.encounter, of("grass"), "({x}, {y})");
            } else if t.id.starts_with("path_hill_") || is_step(t) {
                assert_eq!(t.encounter, of("path"), "({x}, {y})");
            } else {
                continue;
            }
            assert!(walk(&c, (x, y)), "({x}, {y}) is walked over");
        }
    }
    assert!(slopes > 300, "only {slopes} cells of slope");
    // Beside the steps too: they mark the way, they are not the only one.
    for (x, y) in STEPS.into_iter().flatten() {
        for at in [(x - 1, y), (x + 1, y)] {
            assert!(tile(&c, at).id.starts_with("grass_hill_"), "{at:?}");
        }
    }
}
