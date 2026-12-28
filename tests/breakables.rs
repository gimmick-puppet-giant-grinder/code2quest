//! Crates and barrels that break (`breaks` on a chest): confirmed in front of, one breaks
//! once, says so, gives what it held (or says it held nothing, or plays its scene instead)
//! and leaves its pieces for good: they are drawn there, walked over and say nothing, are
//! still there after a save, and it comes before any sign on its cell.

use code2quest::app::{App, Ctx, Mode, Settings, demo, view};
use code2quest::assets::Assets;
use code2quest::content::{Breaks, Content};
use code2quest::field::Field;
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::persistence::Store;
use code2quest::render::Art;
use ratatui::layout::Rect;

/// A row of grass: a crate with a herb (and a sign on it), an empty barrel and a barrel with
/// a scene.
const YARD: &str = r#"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
..........
..........
..........
'''

[[chests]]
id = "yard_crate"
at = [3, 1]
breaks = "crate"
item = "herb"

[[chests]]
id = "yard_barrel"
at = [5, 1]
breaks = "barrel"

[[chests]]
id = "yard_barrel_2"
at = [7, 1]
breaks = "barrel"
scene = "test_barrel"

[[signs]]
at = [3, 1]
text = ["Nailed shut. Not yours to open."]

[legend]
"." = "grass"
"#;

const SCENES: &str = r#"
[[scene]]
id = "test_barrel"
start = "a"

[scene.nodes.a]
say = [["Empty, like the other."]]
"#;

fn assets(yard: &str) -> Assets {
    // Pieces of a plain shape, whatever the drawn ones look like.
    let pieces = ["crate_broken", "barrel_broken"].map(|name| {
        let row = format!("{}\n", "m".repeat(16));
        format!("sprite {name}\nsize 16 6\nframe base\n{}", row.repeat(6))
    });
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = t.replace("sprite crate_broken\n", "sprite drawn_crate\n");
            let t = t.replace("sprite barrel_broken\n", "sprite drawn_barrel\n");
            (p.to_string(), t)
        })
        .chain([
            (
                "assets/sprites/tiles/test_pieces.sprite".to_string(),
                pieces.join("\n"),
            ),
            ("data/maps/yard.toml".to_string(), yard.to_string()),
            (
                "data/scenes/test_breakables.toml".to_string(),
                SCENES.to_string(),
            ),
        ])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(yard: &str) -> Result<Content, Vec<String>> {
    let a = assets(yard);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

/// The yard, the party at (`x`, 1) facing east, effects off.
fn yard(x: i32) -> App {
    yard_of(YARD, x)
}

fn yard_of(yard: &str, x: i32) -> App {
    let a = assets(yard);
    let art = Art::load(&a).expect("art loads");
    let content = match Content::load(&a, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{}", errors.join("\n")),
    };
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    app.warp("yard", x, 1);
    for _ in 0..30 {
        app.tick();
    }
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.g.facing = Dir::Right;
    app
}

/// Confirm in front of the party; every page said until the map is back.
fn confirm(app: &mut App) -> Vec<String> {
    app.press(Act::Confirm);
    let mut said = Vec::new();
    for _ in 0..100 {
        for _ in 0..60 {
            app.tick();
        }
        if !matches!(app.stack.last(), Some(Mode::Talk(_))) {
            return said;
        }
        said.push(demo::said(app));
        app.press(Act::Confirm);
    }
    panic!("the talk never ended: {said:?}");
}

#[test]
fn a_crate_breaks_once_gives_its_herb_and_is_gone_for_good() {
    let mut app = yard(2);
    let herbs = app.session.as_ref().unwrap().g.count("herb");
    let said = confirm(&mut app).join(" ");
    assert!(said.contains("The crate breaks."), "{said}");
    assert!(
        !said.contains("Nailed shut"),
        "the crate before the sign: {said}"
    );
    assert!(!said.contains("nothing inside"), "{said}");
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.count("herb"), herbs + 1, "the herb it held");
    assert!(s.g.chests.contains("yard_crate"));
    assert!(s.field.chest_at(3, 1).is_none(), "gone from the map");
    assert!(
        s.field.walkable(3, 1, &app.ctx.content, &s.g),
        "the cell is free"
    );

    // Not back after a save, and never broken twice.
    let mut store = Store::memory().unwrap();
    store.save(1, &s.g, "Yard").unwrap();
    let back = store.load(1).unwrap().unwrap();
    let f = Field::enter("yard", &back, &app.ctx.content);
    assert!(f.chest_at(3, 1).is_none(), "not back after loading");
    assert_eq!(f.pieces, [((3, 1), Breaks::Crate)], "its pieces are");
    assert!(f.chest_at(5, 1).is_some(), "the barrel still whole");
    let said = confirm(&mut app).join(" ");
    assert_eq!(said, "", "the pieces say nothing, nor does the sign");
    assert_eq!(app.session.as_ref().unwrap().g.count("herb"), herbs + 1);
}

#[test]
fn the_pieces_are_drawn_at_once_and_after_coming_back() {
    let draw = |app: &App| {
        let s = app.session.as_ref().unwrap();
        view::map_canvas(app, s, Rect::new(0, 0, 80, 30)).pixels
    };
    let mut app = yard(4);
    let whole = draw(&app);
    confirm(&mut app);
    let s = app.session.as_mut().unwrap();
    assert_eq!(s.field.pieces, [((5, 1), Breaks::Barrel)]);
    let broken = draw(&app);
    assert!(whole != broken, "no longer whole");
    let s = app.session.as_mut().unwrap();
    let pieces = std::mem::take(&mut s.field.pieces);
    assert!(draw(&app) != broken, "the pieces show");
    let s = app.session.as_mut().unwrap();
    s.field = Field::enter("yard", &s.g, &app.ctx.content);
    assert_eq!(s.field.pieces, pieces, "there on coming back");
    assert!(draw(&app) == broken);
}

#[test]
fn an_empty_barrel_says_so_and_one_with_a_scene_plays_it_instead() {
    let mut app = yard(4);
    let said = confirm(&mut app);
    assert_eq!(said, ["The barrel breaks.", "There's nothing inside."]);

    let mut app = yard(6);
    let said = confirm(&mut app).join(" | ");
    assert!(said.contains("The barrel breaks."), "{said}");
    assert!(said.contains("Empty, like the other."), "the scene: {said}");
    assert!(
        !said.contains("nothing inside"),
        "the scene instead: {said}"
    );
    assert!(app.session.as_ref().unwrap().field.chest_at(7, 1).is_none());
}

#[test]
fn breakable_chests_are_checked() {
    assert!(load(YARD).is_ok());
    let hidden = YARD.replace("breaks = \"crate\"", "breaks = \"crate\"\nhidden = true");
    assert_eq!(
        load(&hidden).unwrap_err(),
        ["map yard: chest yard_crate: one that breaks is neither hidden nor left open"]
    );
    let lost = YARD.replace("scene = \"test_barrel\"", "scene = \"nowhere\"");
    assert_eq!(
        load(&lost).unwrap_err(),
        ["map yard: chest yard_barrel_2: unknown scene nowhere"]
    );
    let plain = YARD.replace(
        "breaks = \"barrel\"\nscene = \"test_barrel\"",
        "scene = \"test_barrel\"",
    );
    assert_eq!(
        load(&plain).unwrap_err(),
        ["map yard: chest yard_barrel_2: a scene is only for one that breaks"]
    );
}

/// One can hold several of its item, given together; `count` needs an item to count.
#[test]
fn a_crate_can_hold_more_than_one() {
    let two = YARD.replace("item = \"herb\"", "item = \"herb\"\ncount = 2");
    let mut app = yard_of(&two, 2);
    let herbs = app.session.as_ref().unwrap().g.count("herb");
    let said = confirm(&mut app).join(" ");
    assert!(said.contains("x2"), "{said}");
    assert_eq!(app.session.as_ref().unwrap().g.count("herb"), herbs + 2);

    for bad in [
        YARD.replace("item = \"herb\"", "item = \"herb\"\ncount = 0"),
        YARD.replace("item = \"herb\"", "count = 2"),
    ] {
        assert_eq!(
            load(&bad).unwrap_err(),
            ["map yard: chest yard_crate: count is 1 or more, of an item"]
        );
    }
}

/// A chest with `when` is there only while its conditions hold: neither drawn nor opened
/// before.
#[test]
fn a_chest_whose_conditions_fail_is_not_there() {
    let page = YARD.replace(
        "[[signs]]",
        "[[chests]]\nid = \"yard_page\"\nat = [8, 2]\nitem = \"herb\"\nwhen = [\"flag:test_later\"]\n\n[[signs]]",
    );
    let a = assets(&page);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let ctx = Ctx::new(art, content, settings, keys);
    let mut g = demo::demo_game(&ctx);
    let f = Field::enter("yard", &g, &ctx.content);
    assert!(f.chest_at(8, 2).is_none(), "not there before");
    g.flags.insert("test_later".into());
    let f = Field::enter("yard", &g, &ctx.content);
    assert!(f.chest_at(8, 2).is_some(), "there once the flag is set");

    let bad = page.replace("flag:test_later", "flagg:test_later");
    let errors = load(&bad).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.starts_with("map yard: chest yard_page: ")),
        "{errors:?}"
    );
}
