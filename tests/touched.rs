//! Furniture that only tells something: once read it stays as the party left it, both halves of
//! it, after a load too, and answers as before. Whatever has no such drawing looks the same.

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::touched_flag;
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::lang::Lang;
use code2quest::persistence::Store;
use code2quest::render::Art;
use std::collections::BTreeSet;

/// Two halves of a desk with one scene for the evening, another desk like it further on, a
/// shelf, and a plant that never changes; the party walks on the row under them.
const YARD: &str = r##"
id = "yard"
name = "Yard"
kind = "interior"
region = "Test"
grid = '''
.LR.LR.S.P
..........
..........
'''

[[signs]]
at = [1, 0]
text = ["A desk."]
scene = "gran_chest"
when = ["flag:test_evening"]

[[signs]]
at = [2, 0]
text = ["A desk."]
scene = "gran_chest"
when = ["flag:test_evening"]

[[signs]]
at = [4, 0]
text = ["A desk."]

[[signs]]
at = [5, 0]
text = ["A desk."]

[[signs]]
at = [7, 0]
text = ["A shelf full of books."]
again = ["Three books are left."]

[[signs]]
at = [9, 0]
text = ["A plant."]

[legend]
"." = "floor_wood"
"L" = "test_desk_l"
"R" = "test_desk_r"
"S" = "test_shelf"
"P" = "plant"
"##;

const KINDS: [&str; 6] = [
    "test_desk_l",
    "test_desk_r",
    "test_shelf",
    "test_desk_l_touched",
    "test_desk_r_touched",
    "test_shelf_touched",
];

fn load(change: fn(String) -> String) -> Result<(Content, Art), Vec<String>> {
    load_with(YARD, change)
}

fn load_with(yard: &str, change: fn(String) -> String) -> Result<(Content, Art), Vec<String>> {
    let mut tiles = String::new();
    for id in KINDS {
        tiles += &format!(
            "\n[[tile]]\nid = \"{id}\"\nsprite = \"cupboard\"\nwalk = false\nencounter = 0.0\n\
             glyph = \"n\"\ncolor = \"oak\"\nlayer = \"object\"\n"
        );
    }
    let tiles = change(tiles);
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let more = if p == "data/tiles.toml" { &tiles } else { "" };
            (p.to_string(), format!("{t}{more}"))
        })
        .chain([("data/maps/yard.toml".to_string(), yard.to_string())])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).map(|c| (c, art))
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

fn yard() -> App {
    let (content, art) = load(|t| t).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    app.warp("yard", 0, 1);
    ticks(&mut app, 90);
    app
}

/// What the cell at `x` says to whoever stands under it.
fn read(app: &mut App, x: i32) -> String {
    read_from(app, (x, 1))
}

/// What is read from a cell, facing up.
fn read_from(app: &mut App, from: (i32, i32)) -> String {
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    (s.g.x, s.g.y, s.g.facing) = (from.0, from.1, Dir::Up);
    app.press(Act::Confirm);
    let mut said = String::new();
    for _ in 0..20 {
        ticks(app, 60);
        if !matches!(app.stack.last(), Some(Mode::Talk(_))) {
            return said;
        }
        said += &demo::said(app);
        app.press(Act::Confirm);
    }
    panic!("the talk never ended: {said}");
}

/// The cells of the top row that show having been read.
fn touched(app: &App) -> Vec<i32> {
    let f = &app.session.as_ref().unwrap().field;
    let name = |x| &app.ctx.content.tile(f.tile(x, 0).unwrap()).id;
    (0..10).filter(|x| name(*x).ends_with("_touched")).collect()
}

fn reload(app: &mut App) {
    let mut store = Store::memory().unwrap();
    store
        .save(1, &app.session.as_ref().unwrap().g, "Yard")
        .unwrap();
    let back = store.load(1).unwrap().unwrap();
    app.begin(back, None);
    let opened = std::mem::take(&mut app.queue);
    app.stack.extend(opened);
    ticks(app, 90);
}

#[test]
fn furniture_read_once_stays_touched_and_still_answers() {
    let mut app = yard();
    assert!(touched(&app).is_empty(), "nothing read yet");
    assert_eq!(read(&mut app, 9), "A plant.");
    assert!(touched(&app).is_empty(), "a plant is a plant");
    assert_eq!(read(&mut app, 2), "A desk.");
    assert_eq!(
        touched(&app),
        [1, 2],
        "both halves, and not the desk further on"
    );
    assert_eq!(read(&mut app, 7), "A shelf full of books.");
    assert_eq!(touched(&app), [1, 2, 7]);
    reload(&mut app);
    assert_eq!(touched(&app), [1, 2, 7], "after a load");

    // The words change with the story: it stays as it was left, and tells the new ones.
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert("test_evening".into());
    assert!(read(&mut app, 1).contains("hawls"), "the scene");
    assert_eq!(touched(&app), [1, 2, 7]);
    assert_eq!(read(&mut app, 7), "Three books are left.", "from then on");

    let flag = touched_flag("yard", (7, 0));
    assert!(app.session.as_ref().unwrap().g.flags.contains(&flag));
}

#[test]
fn a_touched_tile_stands_like_the_one_it_was() {
    let walks = |t: String| {
        let (id, no) = ("id = \"test_shelf_touched\"", "walk = false");
        let i = t.find(id).unwrap();
        let j = i + t[i..].find(no).unwrap();
        format!("{}walk = true{}", &t[..j], &t[j + no.len()..])
    };
    let lost = |t: String| t.replace("\"test_shelf\"", "\"test_shelves\"");
    let want = "tile test_shelf_touched: it needs a tile test_shelf that walks and stands the \
                same, and is at most 4 pixels wider";
    for errors in [load(walks).err(), load(lost).err()] {
        let errors = errors.unwrap_or_default();
        assert!(errors.iter().any(|e| e == want), "{errors:#?}");
    }
}

/// Every piece of furniture that only tells something, in the rooms of the game, but the desks
/// of the school, whose dust is part of the story: read from where
/// one stands beside it, it takes its touched drawing. The two boards of Hal's bookshelf are
/// apart: one has a sign, the other a page behind the books.
#[test]
fn the_furniture_of_the_game_shows_it_was_read() {
    let c = Ctx::boot(None).expect("content loads").content;
    let kinds: Vec<&str> = (c.tiles.iter())
        .filter_map(|t| t.id.strip_suffix("_touched"))
        .collect();
    // The two halves of the wide ones count as two.
    assert_eq!(kinds.len(), 18, "{kinds:?}");
    let mut left: BTreeSet<&str> = kinds.iter().copied().collect();
    let mut pieces = 0;
    for (id, m) in c.maps.iter().filter(|(_, m)| m.def.generator.is_none()) {
        for sign in &m.def.signs {
            let patched = (m.def.patches.iter()).filter(|p| p.at == sign.at);
            let base = m
                .tile_at(sign.at.0, sign.at.1)
                .map(|t| c.tile(t).id.as_str());
            let shown = base.into_iter().map(|t| (t, None));
            for (tile, patch) in shown.chain(patched.map(|p| (p.tile.as_str(), Some(p)))) {
                if !kinds.contains(&tile) {
                    continue;
                }
                let mut app = demo::village(Ctx::boot(None).unwrap());
                let g = &mut app.session.as_mut().unwrap().g;
                for w in patch.iter().flat_map(|p| &p.when) {
                    match (w.strip_prefix("!flag:"), w.strip_prefix("flag:")) {
                        (Some(f), _) => drop(g.flags.remove(f)),
                        (_, Some(f)) => drop(g.flags.insert(f.into())),
                        _ => panic!("{id} {:?}: how is {w} set?", sign.at),
                    }
                }
                app.warp(id, 1, 1);
                let now = |app: &App, (x, y): (i32, i32)| {
                    let f = &app.session.as_ref().unwrap().field;
                    app.ctx.content.tile(f.tile(x, y).unwrap()).id.clone()
                };
                if now(&app, sign.at) != tile {
                    continue;
                }
                let cells = app.session.as_ref().unwrap().field.touches(sign.at, &c);
                assert!(cells.contains(&sign.at), "{id} {:?}", sign.at);
                let s = app.session.as_mut().unwrap();
                s.banner = None;
                let beside = [Dir::Up, Dir::Left, Dir::Right, Dir::Down].map(|d| {
                    let (dx, dy) = d.delta();
                    ((sign.at.0 - dx, sign.at.1 - dy), d)
                });
                let stand = (beside.into_iter())
                    .find(|((x, y), _)| s.field.walkable(*x, *y, &c, &s.g))
                    .unwrap_or_else(|| panic!("{id} {:?}: no way to it", sign.at));
                ((s.g.x, s.g.y), s.g.facing) = stand;
                app.press(Act::Confirm);
                for cell in &cells {
                    assert!(!now(&app, *cell).ends_with("_touched"), "not yet");
                }
                // Once the words are closed, whatever they were.
                app.stack.truncate(1);
                app.queue.clear();
                app.tick();
                for cell in cells {
                    assert!(now(&app, cell).ends_with("_touched"), "{id} {cell:?}");
                }
                left.remove(tile);
                pieces += 1;
            }
        }
    }
    assert!(left.is_empty(), "never seen touched: {left:?}");
    assert!(pieces >= 21, "{pieces}");
}

/// It changes as the words are closed, not under them.
#[test]
fn furniture_changes_once_the_words_are_closed() {
    let mut app = yard();
    let s = app.session.as_mut().unwrap();
    (s.g.x, s.g.y, s.g.facing, s.banner) = (7, 1, Dir::Up, None);
    app.press(Act::Confirm);
    ticks(&mut app, 60);
    assert!(matches!(app.stack.last(), Some(Mode::Talk(_))));
    assert!(touched(&app).is_empty(), "still being read");
    app.press(Act::Confirm);
    ticks(&mut app, 2);
    assert_eq!(touched(&app), [7]);
}

#[test]
fn only_furniture_that_shows_it_has_words_for_the_second_time() {
    let yard = YARD.replace(
        "text = [\"A plant.\"]",
        "text = [\"A plant.\"]\nagain = [\"Hm.\"]",
    );
    let errors = load_with(&yard, |t| t).err().unwrap_or_default();
    let want = "map yard: sign at (9, 0): again is for furniture that shows it was read";
    assert!(errors.iter().any(|e| e == want), "{errors:#?}");
}

/// The keep's larder has two pairs of shelves with the same words on all four. Once one is
/// read, the one beside it has a single jar left too, and says so; the far pair is still full.
#[test]
fn the_shelf_beside_the_one_read_in_the_larder_has_one_jar_left() {
    let a = Assets::embedded();
    for (lang, code, full, left) in [
        (
            Lang::En,
            "en",
            "Smoked eel. Eel in oil. Eel.",
            "One jar left. It says 'Guess'.",
        ),
        (
            Lang::It,
            "it",
            "Anguilla affumicata. Anguilla sott'olio.",
            "Di barattoli ne resta uno. C'è scritto 'Indovina'.",
        ),
    ] {
        let art = Art::load(&a).expect("art loads");
        let content = Content::load_lang(&a, &art, lang);
        let content = content.unwrap_or_else(|e| panic!("{}", e.join("\n")));
        let settings = Settings {
            effects: false,
            language: code.into(),
            ..Settings::default()
        };
        let keys = Keymap::parse(Keymap::default_text()).unwrap();
        let mut app = demo::village(Ctx::new(art, content, settings, keys));
        app.warp("reedholm_keep", 1, 29);
        ticks(&mut app, 90);
        for (x, says) in [(1, full), (2, left), (1, left), (6, full), (7, left)] {
            let said = read_from(&mut app, (x, 29));
            assert!(said.contains(says), "{code} ({x}, 28): {said}");
        }
    }
}
