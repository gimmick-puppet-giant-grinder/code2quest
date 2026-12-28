//! The places of the Vale open from any side: Thornwick from every cell round it, and the wayside
//! shrines from the four cells beside them, with the road past them free.

mod player;

use code2quest::app::App;
use code2quest::input::Act;
use player::*;

type Cell = (i32, i32);

/// On the Vale with nothing left to happen on the way.
fn on_the_vale(dir: &TempDir) -> App {
    let mut app = new_game(dir);
    // Nilo met too, or Mira stops the party at the south gate.
    let flags = [
        "farewell",
        "night_passed",
        "thornwick_done",
        "keeper_down",
        "nilo_met_after",
    ];
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.extend(flags.map(String::from));
    app
}

fn put(app: &mut App, at: Cell) {
    app.warp("vale", at.0, at.1);
    settle(app);
    app.session.as_mut().unwrap().banner = None;
    assert_eq!((map_id(app), pos(app)), ("vale", at));
}

#[test]
fn thornwick_is_entered_from_every_free_cell_beside_it() {
    let dir = TempDir::new("village-sides");
    let mut app = on_the_vale(&dir);
    let mut tried = 0;
    for k in 65..=67 {
        for (from, act) in [
            ((k, 73), Act::Down),
            ((k, 77), Act::Up),
            ((64, k + 9), Act::Right),
            ((68, k + 9), Act::Left),
        ] {
            put(&mut app, from);
            app.press(act);
            ticks(&mut app, 8);
            settle(&mut app);
            assert_eq!(map_id(&app), "thornwick", "from {from:?}");
            assert_eq!(pos(&app), (45, 57), "from {from:?}");
            tried += 1;
        }
    }
    assert_eq!(tried, 12);
    // The way back starts from the last row of the village.
    leave_by(&mut app, (45, 59), Act::Down);
    assert_eq!((map_id(&app), pos(&app)), ("vale", (66, 77)));
}

#[test]
fn a_wayside_shrine_speaks_from_its_four_sides_and_only_when_asked() {
    let dir = TempDir::new("wayshrine-sides");
    let mut app = on_the_vale(&dir);
    for (x, y) in [(73, 118), (170, 93)] {
        for (from, act) in [
            ((x, y - 1), Act::Down),
            ((x + 1, y), Act::Left),
            ((x, y + 1), Act::Up),
            ((x - 1, y), Act::Right),
        ] {
            put(&mut app, from);
            assert_eq!(top(&app), "explore", "{from:?}: nothing opens by itself");
            app.press(act);
            ticks(&mut app, 8);
            assert_eq!(pos(&app), from, "the shrine stands in the way");
            assert_eq!(top(&app), "explore", "{from:?}: nothing opens by itself");
            app.press(Act::Confirm);
            ticks(&mut app, 2);
            assert_eq!(top(&app), "talk", "{from:?}");
            let said = settle_reading(&mut app, true);
            assert!(said.contains("wayside shrine"), "{from:?}: {said}");
        }
    }
}

#[test]
fn walking_in_front_of_the_shrine_opens_nothing() {
    let dir = TempDir::new("wayshrine-front");
    let mut app = on_the_vale(&dir);
    for (from, act) in [
        ((72, 119), Act::Right),
        ((74, 119), Act::Left),
        ((73, 120), Act::Up),
    ] {
        put(&mut app, from);
        app.press(act);
        ticks(&mut app, 8);
        assert_eq!(pos(&app), (73, 119), "from {from:?}");
        assert_eq!(top(&app), "explore", "from {from:?}");
    }
}

#[test]
fn the_roads_past_the_shrines_stay_open() {
    let dir = TempDir::new("wayshrine-roads");
    let mut app = on_the_vale(&dir);
    for (from, to) in [((73, 116), (76, 121)), ((165, 92), (173, 94))] {
        put(&mut app, from);
        assert!(walk_to(&mut app, &[to]), "{from:?} to {to:?}");
    }
}
