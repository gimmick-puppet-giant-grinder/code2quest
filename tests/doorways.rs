//! Going into a building and out of it: the hero is seen passing the door, for less than a
//! third of a second, and no key pressed on the way out is kept waiting.

mod player;

use code2quest::app::{App, Ctx, DOOR_FRAMES, FPS, PLACE_STEP_FRAMES, Settings, demo, view};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use player::*;
use ratatui::layout::Rect;
use std::collections::BTreeSet;

/// In the square before the inn's door, by day.
fn at_the_inn(effects: bool) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.set_settings(Settings {
        effects,
        ..app.ctx.settings.clone()
    });
    ticks(&mut app, 30);
    let s = app.session.as_mut().unwrap();
    (s.g.x, s.g.y, s.g.facing) = (10, 32, Dir::Up);
    app
}

/// Tick until the hero is in the other map; the frames it took.
fn until_in(app: &mut App, map: &str) -> u32 {
    for n in 1..100 {
        app.tick();
        if map_id(app) == map {
            return n;
        }
    }
    panic!("never in {map}");
}

#[test]
fn the_hero_goes_in_before_it_goes_dark() {
    assert!(f64::from(DOOR_FRAMES) / FPS as f64 <= 0.3);
    let mut app = at_the_inn(true);
    app.press(Act::Up);
    ticks(&mut app, PLACE_STEP_FRAMES);
    let mut last = 0.0;
    for _ in 1..DOOR_FRAMES {
        let (door, depth) = app.in_door().expect("going in");
        assert_eq!(door, (10, 31));
        assert!(depth > last && !app.closing(), "farther in: {depth}");
        last = depth;
        app.press(Act::Down);
        app.tick();
    }
    ticks(&mut app, 2);
    assert!(app.closing(), "dark only once inside");
    assert_eq!(
        app.in_door(),
        Some(((10, 31), 1.0)),
        "and still out of sight"
    );
    until_in(&mut app, "inn");
    assert_eq!(app.in_door(), None);
}

#[test]
fn with_effects_off_a_door_takes_one_step() {
    let mut app = at_the_inn(false);
    app.press(Act::Up);
    assert!(until_in(&mut app, "inn") <= PLACE_STEP_FRAMES + 1);
    assert_eq!(app.in_door(), None);
}

/// The hero, just out of the inn: the screen is still black.
fn just_out() -> App {
    let mut app = at_the_inn(true);
    app.walk_to("inn", 5, 5);
    until_in(&mut app, "inn");
    ticks(&mut app, 30);
    app.session.as_mut().unwrap().g.facing = Dir::Down;
    app.walk_to("thornwick", 10, 32);
    until_in(&mut app, "thornwick");
    app
}

#[test]
fn the_hero_comes_out_as_the_dark_clears() {
    let mut app = just_out();
    assert_eq!(app.in_door(), Some(((10, 31), 1.0)));
    let mut last = 1.0;
    while let Some((_, depth)) = app.in_door() {
        assert!(depth <= last, "nearer: {depth}");
        last = depth;
        app.tick();
    }
    assert!(last < 0.3, "out in front of the door: {last}");
    assert!(app.darkness().is_some(), "before the dark is gone");
    // A key pressed at once counts at once.
    let mut app = just_out();
    app.press(Act::Down);
    ticks(&mut app, PLACE_STEP_FRAMES + 1);
    assert_eq!((pos(&app), app.in_door()), ((10, 33), None));
}

/// The inn's stair, taken from the side: along the steps first, then dark.
#[test]
fn the_hero_climbs_the_steps_before_it_goes_dark() {
    for (from, to, stair) in [
        ("inn", "inn_upstairs", (10, 2)),
        ("inn_upstairs", "inn", (10, 2)),
    ] {
        let mut app = at_the_inn(true);
        app.warp(from, stair.0 - 1, stair.1);
        ticks(&mut app, 30);
        app.press(Act::Right);
        ticks(&mut app, PLACE_STEP_FRAMES + 2);
        let (cell, depth) = app.in_door().expect("on the steps");
        assert!(
            cell == stair && depth < 1.0 && !app.closing(),
            "{from} {stair:?}"
        );
        until_in(&mut app, to);
    }
}

/// Every building one goes into from the open is seen opening, by its own door. The forge and
/// the boathouse are open in front: there is a fire in one and a boat in the other where the
/// hero would be.
#[test]
fn every_building_has_its_open_door() {
    const OPEN_IN_FRONT: [&str; 2] = ["boathouse", "forge"];
    let c = Ctx::boot(None).expect("content loads").content;
    let mut without = BTreeSet::new();
    let mut with = BTreeSet::new();
    for id in ["thornwick", "reedholm", "saltmere"] {
        let m = c.map(id);
        for w in &m.def.warps {
            let t = c.tile(m.tile_at(w.at.0, w.at.1).expect("a cell of the map"));
            let kinds = if t.doorway.is_some() {
                &mut with
            } else {
                &mut without
            };
            kinds.insert(t.id.as_str());
        }
    }
    assert_eq!(without.into_iter().collect::<Vec<_>>(), OPEN_IN_FRONT);
    assert_eq!(with.len(), 17, "{with:?}");
}

/// Whether the picture of the map changes with the pier's boards at the feet of whoever is on
/// them, and not in the middle.
fn on_boards(app: &mut App) -> bool {
    let area = Rect::new(0, 0, 160, 45);
    let shot = |app: &App| view::map_canvas(app, app.session.as_ref().unwrap(), area).pixels;
    let now = shot(app);
    let kept = app.ctx.content.tiles.clone();
    for t in &mut app.ctx.content.tiles {
        t.deck = 0;
    }
    let flat = shot(app);
    app.ctx.content.tiles = kept;
    now != flat
}

/// The pier of the pond, from the sand: up to the middle of the boards during the first step
/// onto them, there all along, and on the ground again once off.
#[test]
fn the_feet_are_in_the_middle_of_a_pier() {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let s = app.session.as_mut().unwrap();
    // Alone: the others would still be on the boards.
    let first = s.g.active[0].clone();
    s.g.active = vec![first];
    app.warp("thornwick", 19, 47);
    ticks(&mut app, 60);
    app.session.as_mut().unwrap().banner = None;
    assert!(!on_boards(&mut app), "on the sand");
    let step = |app: &mut App, act: Act| {
        app.press(act);
        ticks(app, PLACE_STEP_FRAMES + 2);
        (pos(app).0, on_boards(app))
    };
    assert_eq!(step(&mut app, Act::Left), (18, false));
    assert_eq!(step(&mut app, Act::Left), (17, true));
    assert_eq!(step(&mut app, Act::Left), (16, true));
    assert_eq!(step(&mut app, Act::Right), (17, true));
    assert_eq!(step(&mut app, Act::Right), (18, false));
}

/// A flight taken from the side has its middle and its rail, and every way up or down inside a
/// building or underground is seen taken.
#[test]
fn every_flight_is_climbed_in_its_middle() {
    let c = Ctx::boot(None).expect("content loads").content;
    let mut flights = 0;
    for t in c.tiles.iter().filter(|t| t.enter_from.is_some()) {
        if let Some(s) = &t.stair {
            // Up from the middle of the first step; down straight from the floor.
            if s.by.1 < 0 {
                assert!(s.foot < 16 && s.foot > -16, "{}: {}", t.id, s.foot);
            } else {
                assert_eq!(s.foot, 16, "{}", t.id);
            }
            // Where the steps are drawn behind their rail it hides the legs, never more: the
            // lighthouse's are in front of theirs.
            let hidden = s.rail.map_or(0, |(left, _)| s.foot - left);
            assert!(hidden <= 0, "{}: {hidden} pixels behind the rail", t.id);
            flights += 1;
        }
    }
    assert_eq!(flights, 5);
    for id in [
        "hatch_open",
        "rope_shaft",
        "rope_shaft_down",
        "stairs_up",
        "stairs_down",
    ] {
        let t = c.tile(c.tile_index[id]);
        assert!(t.stair.is_some(), "{id}");
    }
}
