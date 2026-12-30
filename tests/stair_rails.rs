//! The stairs with a rail in front, at every place there is one: from the row of the steps the
//! hero goes down without moving aside, or up; from the row of the rail they stop in front of it,
//! as at a wall.

use code2quest::app::{App, Ctx, PLACE_STEP_FRAMES, demo};
use code2quest::field::Step;
use code2quest::game::Dir;
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

/// The room, the first step, and the floor below.
const DOWN: [(&str, (i32, i32), &str); 7] = [
    ("inn_upstairs", (10, 2), "inn"),
    ("aldren_upstairs", (11, 2), "aldren_house"),
    ("shop", (10, 2), "shop_cellar"),
    ("lighthouse_upstairs", (9, 3), "lighthouse"),
    ("lighthouse_parents", (9, 3), "lighthouse_upstairs"),
    ("lighthouse_gran", (9, 3), "lighthouse_parents"),
    ("lighthouse_attic", (9, 3), "lighthouse_gran"),
];

/// The same for the stairs up; the lighthouse's have one row only.
const UP: [(&str, (i32, i32), &str); 3] = [
    ("inn", (10, 2), "inn_upstairs"),
    ("aldren_house", (11, 2), "aldren_upstairs"),
    ("shop_cellar", (6, 1), "shop"),
];

/// In `map`, on the rug beside `step` or `below` it, facing away from the stairs, with nothing
/// of the story that would start there.
fn beside(map: &str, step: (i32, i32), below: i32) -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.ctx.settings.effects = true;
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.retain(|f| f != "massacre" && f != "bedtime");
    g.flags.remove("grandpa_clothes");
    app.warp(map, step.0 - 1, step.1 + below);
    for _ in 0..90 {
        app.tick();
    }
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.g.facing = Dir::Left;
    app
}

fn right(app: &mut App, kind: KeyEventKind) {
    let key = KeyEvent::new_with_kind(KeyCode::Right, KeyModifiers::NONE, kind);
    app.key(key);
}

fn at(app: &App) -> (String, i32, i32) {
    let g = &app.session.as_ref().unwrap().g;
    (g.map.clone(), g.x, g.y)
}

#[test]
fn the_steps_are_taken_from_their_own_row() {
    for (map, step, below) in DOWN {
        let mut app = beside(map, step, 0);
        let s = app.session.as_ref().unwrap();
        let there = s.field.step(&s.g, Dir::Right, &app.ctx.content);
        assert!(matches!(&there, Step::Warp(m, ..) if m == below), "{map}");
        let stair = app.ctx.content.tile(s.field.tile(step.0, step.1).unwrap());
        let stair = stair.stair.clone().expect("seen taken");
        assert_eq!(stair.foot, 16, "{map}: straight onto the steps");
        assert!(stair.by.0 > 0 && stair.by.1 > 0, "{map}: along them, down");
        right(&mut app, KeyEventKind::Press);
        for _ in 0..90 {
            app.tick();
        }
        assert_eq!(at(&app).0, below, "{map}");
    }
}

#[test]
fn the_rail_stops_whoever_walks_at_it() {
    for (map, step, _) in DOWN.into_iter().chain(UP) {
        let mut app = beside(map, step, 1);
        let here = at(&app);
        right(&mut app, KeyEventKind::Press);
        for _ in 0..60 {
            app.tick();
            let s = app.session.as_ref().unwrap();
            assert!(s.walk.is_none() && !app.closing(), "{map}: still");
            assert_eq!((at(&app), s.g.facing), (here.clone(), Dir::Right));
        }
        // And from the rail one steps up to the steps' row.
        right(&mut app, KeyEventKind::Release);
        app.press(code2quest::input::Act::Up);
        for _ in 0..PLACE_STEP_FRAMES + 1 {
            app.tick();
        }
        assert_eq!(at(&app), (map.to_string(), step.0 - 1, step.1), "{map}");
    }
}

#[test]
fn the_steps_up_are_taken_from_their_own_row() {
    for (map, step, above) in UP {
        let mut app = beside(map, step, 0);
        right(&mut app, KeyEventKind::Press);
        for _ in 0..90 {
            app.tick();
        }
        assert_eq!(at(&app).0, above, "{map}");
        // And back down onto the rug in front of the steps.
        let back = app.ctx.content.map(above).def.warps.iter();
        for w in back.filter(|w| w.to == map) {
            assert_eq!(w.pos, (step.0 - 1, step.1), "{above} to {map}");
        }
    }
}

/// Coming up from the floor below, the party stands in front of the steps, its back to them,
/// and the same key goes down again.
#[test]
fn coming_up_one_is_in_front_of_the_steps() {
    let c = Ctx::boot(None).expect("content loads").content;
    for (map, step, below) in DOWN {
        let up = c.map(below).def.warps.iter().filter(|w| w.to == map);
        let mut ways = 0;
        for w in up {
            // Grandpa's room: past the scenes that wait on the rug.
            let want = match map {
                "lighthouse_attic" => (7, 3),
                _ => (step.0 - 1, step.1),
            };
            assert_eq!(w.pos, want, "{below} to {map}");
            ways += 1;
        }
        assert!(ways > 0, "{map}");
    }
}
