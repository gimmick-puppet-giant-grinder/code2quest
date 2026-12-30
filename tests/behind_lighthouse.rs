//! The chest on the beach behind the lighthouse: one walks round to it on the day of the
//! anniversary and on the morning after, the corner map keeps quiet about it, and it answers
//! like any other once it is open.

mod player;

use code2quest::app::{App, Click, demo};
use code2quest::input::Act;
use code2quest::render::Canvas;
use player::*;

type Cell = (i32, i32);

/// In front of the lighthouse's door.
const DOOR: Cell = (62, 18);
const CHEST: &str = "saltmere_behind";
const ITEM: &str = "honey_lozenge";

/// The beach west of the headland from the water to the rock, past the way under the trees.
const WEST_BEACH: [Cell; 3] = [(45, 13), (46, 13), (47, 13)];

/// The two times the island can be walked, by what the story has set.
const TIMES: [(&str, &[&str]); 2] = [
    ("the anniversary", &["clock_still", "plain_clothes"]),
    (
        "the morning after",
        &[
            "clock_still",
            "plain_clothes",
            "bedtime",
            "massacre",
            "saw_family",
        ],
    ),
];

fn at_the_door(dir: &TempDir, flags: &[&str]) -> App {
    let mut app = new_game(dir);
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.extend(flags.iter().map(|f| f.to_string()));
    // Through another map, so that the island is set up anew.
    app.warp("lighthouse", 6, 8);
    settle(&mut app);
    app.warp("saltmere", DOOR.0, DOOR.1);
    settle(&mut app);
    app.session.as_mut().unwrap().banner = None;
    app
}

fn chest(app: &App) -> Cell {
    let chests = &app.ctx.content.map("saltmere").def.chests;
    chests.iter().find(|c| c.id == CHEST).expect(CHEST).at
}

fn count(app: &App) -> u32 {
    let g = &app.session.as_ref().unwrap().g;
    g.inventory.get(ITEM).copied().unwrap_or(0)
}

/// Walk up to the chest, press Confirm and read it whole, with its lid at rest again.
fn read(app: &mut App) -> String {
    settle(app);
    let at = chest(app);
    face_and_use(app, at);
    let lid = |app: &App| app.session.as_ref().unwrap().lid.is_some();
    for _ in 0..200 {
        if !lid(app) || top(app) != "explore" {
            break;
        }
        ticks(app, 1);
    }
    ticks(app, 4);
    let said = settle_reading(app, true);
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The corner map as painted now.
fn corner(app: &App) -> Canvas {
    app.surface.take_layers();
    demo::render(app, 106, 30);
    let layers = app.surface.take_layers();
    let hits = app.hits.borrow();
    let on_it = hits.iter().find(|(_, c)| *c == Click::Key(Act::Minimap));
    let (area, _) = on_it.expect("the corner map");
    let layer = layers.iter().find(|l| l.area == *area);
    layer.expect("painted where it is clicked").canvas.clone()
}

#[test]
fn one_walks_round_to_it_both_times_and_it_always_answers() {
    for (when, flags) in TIMES {
        let dir = TempDir::new(&format!("behind-{}", when.replace(' ', "-")));
        let mut app = at_the_door(&dir, flags);
        let had = count(&app);
        let said = read(&mut app);
        assert!(said.contains("one for every summer"), "{when}: {said}");
        assert!(said.contains("The rest tomorrow."), "{when}: {said}");
        assert_eq!(count(&app), had + 2, "{when}");
        assert_eq!(map_id(&app), "saltmere", "{when}");
        // Open, it still has a word for whoever asks, and nothing more to give.
        assert!(!read(&mut app).is_empty(), "{when}: it no longer answers");
        assert_eq!(count(&app), had + 2, "{when}");
        // And the way back is open.
        assert!(walk_to(&mut app, &[DOOR]), "{when}: no way back");
    }
}

/// The beach to the west is the only way round: from the door nobody comes to the chest by the
/// other side of the headland.
#[test]
fn the_only_way_to_it_is_by_the_west() {
    for (when, flags) in TIMES {
        let dir = TempDir::new(&format!("behind-way-{}", when.replace(' ', "-")));
        let app = at_the_door(&dir, flags);
        let at = chest(&app);
        let beside = [(0, 1), (0, -1), (1, 0), (-1, 0)].map(|(x, y)| (at.0 + x, at.1 + y));
        let way = |shut: &[Cell]| first_step_around(&app, &beside, shut);
        assert!(way(&[]).is_some(), "{when}: no way to {at:?}");
        assert!(way(&WEST_BEACH).is_none(), "{when}: there is another way");
    }
}

#[test]
fn the_corner_map_does_not_tell_of_it() {
    for (when, flags) in TIMES {
        let dir = TempDir::new(&format!("behind-map-{}", when.replace(' ', "-")));
        let mut app = at_the_door(&dir, flags);
        let mut s = app.ctx.settings.clone();
        (s.panel, s.minimap, s.effects) = (true, true, false);
        app.set_settings(s);
        let at = chest(&app);
        // Beside it, where it would be in the middle of the map.
        let beside = [(0, 1), (0, -1), (1, 0), (-1, 0)].map(|(x, y)| (at.0 + x, at.1 + y));
        assert!(walk_to(&mut app, &beside), "{when}: no way to {at:?}");
        settle(&mut app);
        app.session.as_mut().unwrap().banner = None;
        let with = corner(&app);
        let field = &mut app.session.as_mut().unwrap().field;
        assert!(field.chest_at(at.0, at.1).is_some(), "{when}: it is there");
        field.chests.retain(|c| c.at != at);
        assert_eq!(with.pixels, corner(&app).pixels, "{when}: it is told");
    }
}
