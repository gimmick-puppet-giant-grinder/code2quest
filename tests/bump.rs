//! Walking into what shuts the way: a sign or a sealed door that asks to (`bump`) says so, once
//! while the key is down, and never in place of a way that is open.

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::render::Art;

/// Walls with a sign that asks to be walked into, one that does not, a sealed door, and a sign
/// over a door that has a sign of its own; the party walks on the row under them.
const YARD: &str = r##"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
##########
..........
..........
'''

[[signs]]
at = [1, 0]
text = ["A wall that speaks."]
bump = true

[[signs]]
at = [3, 0]
text = ["Only when asked."]

[[warps]]
at = [5, 0]
to = "inn"
pos = [5, 5]
when = ["flag:test_open"]
blocked = "The sealed door does not move."
bump = true

[[warps]]
at = [7, 0]
to = "inn"
pos = [5, 5]
when = ["flag:test_open"]
blocked = "Shut."
bump = true

[[signs]]
at = [7, 0]
text = ["Two pages about the door."]
bump = true

[legend]
"." = "floor_wood"
"#" = "wall_wood"
"##;

fn load(yard: &str) -> Result<(Content, Art), Vec<String>> {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([("data/maps/yard.toml".to_string(), yard.to_string())])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).map(|c| (c, art))
}

/// The party under the cell at `x`, looking away from it.
fn yard(x: i32) -> App {
    let (content, art) = load(YARD).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    app.warp("yard", x, 1);
    ticks(&mut app, 90);
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.g.facing = Dir::Down;
    app
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

fn key(app: &mut App, code: KeyCode, kind: KeyEventKind) {
    app.key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind));
}

fn talking(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Talk(_)))
}

/// What is said now, read to its end; nothing if nobody speaks.
fn read(app: &mut App) -> String {
    ticks(app, 60);
    let mut said = String::new();
    while talking(app) {
        said += &demo::said(app);
        app.press(Act::Confirm);
        ticks(app, 60);
    }
    said
}

fn at(app: &App) -> (i32, i32, Dir) {
    let g = &app.session.as_ref().unwrap().g;
    (g.x, g.y, g.facing)
}

#[test]
fn what_shuts_the_way_speaks_once_while_the_key_is_down() {
    for (x, says) in [
        (1, "A wall that speaks."),
        (5, "The sealed door does not move."),
        (7, "Two pages about the door."),
    ] {
        let mut app = yard(x);
        for _ in 0..2 {
            key(&mut app, KeyCode::Up, KeyEventKind::Press);
            assert_eq!(read(&mut app), says);
            assert_eq!(at(&app), (x, 1, Dir::Up));
            // Still down: not again, and the party is free to go another way.
            ticks(&mut app, 120);
            assert!(!talking(&app), "{says}: once");
            key(&mut app, KeyCode::Up, KeyEventKind::Release);
        }
        key(&mut app, KeyCode::Down, KeyEventKind::Press);
        ticks(&mut app, 4);
        assert_eq!(at(&app), (x, 2, Dir::Down));
    }
}

#[test]
fn nothing_else_speaks_by_being_walked_into() {
    for x in [3, 4] {
        let mut app = yard(x);
        key(&mut app, KeyCode::Up, KeyEventKind::Press);
        assert_eq!(read(&mut app), "", "{x}");
        assert_eq!(at(&app), (x, 1, Dir::Up));
    }
    let mut app = yard(3);
    app.session.as_mut().unwrap().g.facing = Dir::Up;
    app.press(Act::Confirm);
    assert_eq!(read(&mut app), "Only when asked.");
}

/// Two keys down: the way that is open is taken, and only at its end the wall speaks.
#[test]
fn an_open_way_comes_before_the_words() {
    let mut app = yard(1);
    key(&mut app, KeyCode::Right, KeyEventKind::Press);
    ticks(&mut app, 1);
    key(&mut app, KeyCode::Up, KeyEventKind::Press);
    ticks(&mut app, 30);
    assert!(!talking(&app), "it walks on");
    assert!(at(&app).0 > 3, "{:?}", at(&app));
}

#[test]
fn bump_is_checked() {
    for (from, to, what) in [
        (
            "at = [1, 0]",
            "at = [1, 1]",
            "sign at (1, 1): bump is for a cell that shuts the way",
        ),
        (
            "blocked = \"Shut.\"\n",
            "",
            "warp at (7, 0): bump goes with when and blocked, on a cell that shuts the way",
        ),
    ] {
        assert_eq!(YARD.matches(from).count(), 1, "{from}");
        let errors = load(&YARD.replace(from, to)).err().unwrap_or_default();
        let want = format!("map yard: {what}");
        assert!(errors.contains(&want), "{want}: {errors:#?}");
    }
}

/// A key kept down from the map before did not mean to try the wall it now leads to: nothing
/// is said until it is let go and pressed again.
#[test]
fn a_key_down_since_the_map_before_makes_nothing_speak() {
    let mut app = yard(4);
    app.warp("inn", 5, 5);
    ticks(&mut app, 90);
    key(&mut app, KeyCode::Up, KeyEventKind::Press);
    app.warp("yard", 1, 1);
    app.session.as_mut().unwrap().banner = None;
    assert_eq!(read(&mut app), "", "it leads on from the inn");
    assert_eq!(at(&app), (1, 1, Dir::Up));
    key(&mut app, KeyCode::Up, KeyEventKind::Release);
    key(&mut app, KeyCode::Up, KeyEventKind::Press);
    assert_eq!(read(&mut app), "A wall that speaks.");
}
