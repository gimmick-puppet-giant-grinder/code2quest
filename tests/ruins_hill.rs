//! The ruins' hill in the Vale: its battles are fought in the open, among the ruins, while the
//! dungeons keep the archive's hall; and the ruins stand on 3x3 cells with one way in, from
//! below, shut until the Archive reopens.

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::{Field, Step};
use code2quest::game::{Dir, GameTime};
use code2quest::input::Keymap;
use code2quest::render::Art;

/// The way into the Archive, in the middle of the ruins' front row.
const DOOR: (i32, i32) = (72, 26);

fn app() -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = match Content::load(&a, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{}", errors.join("\n")),
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    demo::village(Ctx::new(art, content, Settings::default(), keys))
}

/// The scene of a battle that starts at `at` on `map` at `hour`.
fn scene(map: &str, at: (i32, i32), hour: u64) -> String {
    let mut app = app();
    app.warp(map, at.0, at.1);
    app.session.as_mut().unwrap().g.time = GameTime(hour * 60);
    app.start_battle(vec!["inkling".into()], None, None);
    for _ in 0..600 {
        if let Some(Mode::Battle(b)) = app.stack.last() {
            return b.backdrop().to_string();
        }
        app.tick();
    }
    panic!("no battle on {map}");
}

#[test]
fn the_hill_is_fought_on_in_the_open_and_the_dungeons_in_the_hall() {
    let c = app().ctx.content;
    assert_eq!(
        c.encounters["vale_ruins"].backdrop.as_deref(),
        Some("bs_ruins_open")
    );
    for (hour, want) in [
        (6, "bs_ruins_open"),
        (12, "bs_ruins_open"),
        (0, "bs_ruins_open_night"),
    ] {
        assert_eq!(scene("vale", (74, 27), hour), want, "at {hour}:00");
    }
    for map in [
        "warren",
        "warren_hall",
        "archive_gate",
        "archive_1",
        "archive_2",
        "archive_3",
        "archive_vault",
    ] {
        for hour in [12, 0] {
            assert_eq!(scene(map, (5, 5), hour), "bs_ruins", "{map} at {hour}:00");
        }
    }
    // No other table of battles is fought there.
    for t in c.encounters.values().filter(|t| t.id != "vale_ruins") {
        assert_ne!(t.backdrop.as_deref(), Some("bs_ruins_open"), "{}", t.id);
    }
}

#[test]
fn the_ruins_have_one_way_in_from_below_and_it_is_shut() {
    let mut app = app();
    app.warp("vale", DOOR.0, DOOR.1 + 2);
    let c = &app.ctx.content;
    let mut g = app.session.as_ref().unwrap().g.clone();
    let f = Field::enter("vale", &g, c);
    assert_eq!(c.tile(f.tile(DOOR.0, DOOR.1).unwrap()).id, "ow_ruins");
    // The walls cannot be walked; the row where only the tower tops reach can.
    for (x, y) in [(71, 25), (72, 25), (73, 25), (71, 26), (73, 26)] {
        assert!(!f.walkable(x, y, c, &g), "({x}, {y}) is wall");
    }
    for x in 71..=73 {
        assert!(f.walkable(x, 24, c, &g), "({x}, 24) is open ground");
    }
    // Up the path to the foot of the ruins, and there the way in is shut.
    assert!(matches!(f.step(&g, Dir::Up, c), Step::Moved));
    g.y -= 1;
    match f.step(&g, Dir::Up, c) {
        Step::WarpRefused(r) => {
            assert_eq!(r.to, "archive_gate");
            assert_eq!(r.text, "The entrance is flooded. There's no way through.");
        }
        _ => panic!("the way in is shut"),
    }
    // The day the Archive reopens, the same step leads in.
    g.flags.insert("archive_reopened".into());
    match Field::enter("vale", &g, c).step(&g, Dir::Up, c) {
        Step::Warp(to, x, y) => assert_eq!((to.as_str(), x, y), ("archive_gate", 8, 12)),
        _ => panic!("the way in is open"),
    }
}
