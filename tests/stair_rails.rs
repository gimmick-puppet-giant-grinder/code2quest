//! The stairs with a rail in front, at every place there is one: from the row of the steps the
//! hero goes down without moving aside, or up; from the row of the rail they stop in front of it,
//! as at a wall.

use code2quest::app::{App, Ctx, FPS, PLACE_STEP_FRAMES, STAIR_FRAMES, demo, view};
use code2quest::field::Step;
use code2quest::game::Dir;
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::layout::Rect;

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

/// Where the hero's feet are said to go is where the steps are drawn: the back edge of each step
/// is the first thing seen under the dark of the opening.
#[test]
fn the_treads_are_those_of_the_drawing() {
    let c = Ctx::boot(None).expect("content loads");
    let ink = c.art.palette.index('K').unwrap();
    for (row, last) in [("stair_down_w_n", 5), ("stair_down_round_w_n", 3)] {
        let stair = c.content.tile(c.content.tile_index[row]).stair.clone();
        let stair = stair.expect("a flight");
        let columns = ["w", "m", "e"].map(|c| row.replace("_w_n", &format!("_{c}_n")));
        let art: Vec<_> = columns.iter().filter_map(|n| c.art.sprite(n)).collect();
        // From the top of the cell, below the wall at the back of the opening.
        let edge = |x: i32| {
            let sp = art[x as usize / 16];
            let up = sp.height as i32 - 16;
            let at = |y: i32| sp.pixel(&sp.frames[0], x as usize % 16, (y + up) as usize);
            (6..16).find(|y| at(*y).is_some_and(|p| p != ink)).unwrap()
        };
        assert_eq!(stair.treads.len(), last, "{row}");
        for (n, (x, lower)) in stair.treads.iter().enumerate() {
            assert_eq!(edge(x + 2) - edge(3), *lower, "{row}: step {}", n + 2);
            assert!(edge(x + 2) > edge(x - 2), "{row}: a step at {x}");
        }
    }
}

/// Down every flight, frame by frame: the feet are on a step, no lower than it is drawn; the rail
/// hides the boots at most, so the hero is seen from the waist up until the screen is dark; and
/// it goes on, never back, for half a second.
#[test]
fn the_hero_walks_down_the_steps_in_full_view() {
    const BOOTS: i32 = 4;
    for (map, step, below) in DOWN {
        let mut app = beside(map, step, 0);
        right(&mut app, KeyEventKind::Press);
        let mut seen = Vec::new();
        for _ in 0..90 {
            app.tick();
            if at(&app).0 != map {
                break;
            }
            let Some((cell, depth)) = app.in_door() else {
                assert!(seen.is_empty(), "{map}: gone before the dark");
                continue;
            };
            assert_eq!(cell, step, "{map}");
            seen.push((depth, app.darkness().unwrap_or(0.0)));
        }
        assert_eq!(at(&app).0, below, "{map}");
        let tile = app.ctx.content.map(map).tile_at(step.0, step.1).unwrap();
        let stair = app.ctx.content.tile(tile).stair.clone().unwrap();
        let rail = stair.rail.expect("a rail").0;
        let mut last = (0.0, 0);
        for (depth, _) in &seen {
            let x = 8 + (stair.by.0 as f32 * depth).round() as i32;
            let (n, lower) = stair.tread(x);
            assert!(*depth >= last.0 && lower >= last.1, "{map}: on and down");
            assert!(lower - last.1 <= 2, "{map}: one step at a time, at {depth}");
            assert!(stair.foot + lower - rail <= BOOTS, "{map}: step {n}");
            last = (*depth, lower);
        }
        assert_eq!(last, (1.0, stair.by.1), "{map}: to the last step");
        let walked = seen.iter().filter(|(d, _)| *d < 1.0).count() + 1;
        assert_eq!(walked as u32, STAIR_FRAMES, "{map}");
        assert!(f64::from(STAIR_FRAMES) / FPS as f64 <= 0.5);
        // It begins to go dark half way, not before.
        let dark = seen.iter().find(|(_, k)| *k > 0.0).expect("it goes dark").0;
        assert!((0.4..0.8).contains(&dark), "{map}: {dark}");
    }
}

/// The steps are drawn on in the cell below, down to the rail: the boots are seen there too, and
/// under the handrail between its posts.
#[test]
fn the_boots_are_seen_down_to_the_rail_and_between_its_posts() {
    let area = Rect::new(0, 0, 160, 45);
    let shot = |app: &App| view::map_canvas(app, app.session.as_ref().unwrap(), area).pixels;
    for (map, step, _) in DOWN {
        let mut app = beside(map, step, 0);
        right(&mut app, KeyEventKind::Press);
        // The last frame before it begins to go dark.
        while app
            .in_door()
            .is_none_or(|(_, d)| d < 8.0 / STAIR_FRAMES as f32)
        {
            app.tick();
        }
        let tile = app.ctx.content.map(map).tile_at(step.0, step.1).unwrap();
        let whole = shot(&app);
        let mut with = |rail, posts| {
            let stair = app.ctx.content.tiles[tile].stair.as_mut().unwrap();
            (stair.rail, stair.posts) = (Some(rail), posts);
            shot(&app)
        };
        let boots = with((16, 16), None);
        assert!(
            whole != boots,
            "{map}: nothing of the hero below their own cell"
        );
        assert!(with((17, 17), None) != boots, "{map}: a row of boots");
        assert!(
            with((15, 15), Some((4, 6))) != with((15, 15), None),
            "{map}: posts"
        );
    }
}
