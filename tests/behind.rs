//! A tile with `behind`: whoever stands on it is drawn behind the object of its row, not in
//! front of it, and does not show through what covers them.

use code2quest::app::{App, Ctx, Settings, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::input::Keymap;
use code2quest::render::{Art, Rgb};
use ratatui::layout::Rect;

/// A yard with a solid block five cells wide and three rows high standing on (10, 5), and two
/// cells of the tile under test: one in its row, one in the row behind it.
const YARD: &str = r##"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
....................
....................
....................
....................
.........e..........
..........Be........
....................
....................
....................
'''

[legend]
"." = "grass"
"B" = "test_block"
"e" = "test_edge"
"##;

const IN_ITS_ROW: (i32, i32) = (11, 5);
const IN_THE_ROW_BEHIND: (i32, i32) = (9, 4);
const FAR: (i32, i32) = (1, 7);

fn app(field: &str) -> App {
    let tiles = format!(
        "\n[[tile]]\nid = \"test_block\"\nsprite = \"test_block\"\nwalk = false\nencounter = 0\n\
         glyph = \"B\"\ncolor = \"red\"\nlayer = \"object\"\nshadow = false\n\
         \n[[tile]]\nid = \"test_edge\"\nsprite = \"grass\"\nwalk = true\nencounter = 0\n\
         glyph = \".\"\ncolor = \"green\"\n{field}\n"
    );
    let mut block = String::from("sprite test_block\nsize 80 48\nframe base\n");
    for _ in 0..48 {
        block.push_str(&"m".repeat(80));
        block.push('\n');
    }
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| match p {
            "data/tiles.toml" => (p.to_string(), format!("{t}\n{tiles}")),
            _ => (p.to_string(), t.to_string()),
        })
        .chain([
            ("data/maps/yard.toml".to_string(), YARD.to_string()),
            ("assets/sprites/tiles/test_block.sprite".to_string(), block),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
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
    demo::village(Ctx::new(art, content, settings, keys))
}

/// The pixels of the block on the map, with the party standing on a cell.
fn block(app: &mut App, at: (i32, i32)) -> Vec<Rgb> {
    app.warp("yard", at.0, at.1);
    let s = app.session.as_ref().unwrap();
    let c = view::map_canvas(app, s, Rect::new(0, 0, 80, 30));
    assert!(c.width >= 320 && c.height >= 144, "the yard fits the view");
    let (left, top) = ((c.width - 320) / 2, (c.height - 144) / 2);
    (3 * 16..6 * 16)
        .flat_map(|y| (8 * 16..13 * 16).map(move |x| (x, y)))
        .map(|(x, y)| c.get(left + x, top + y))
        .collect()
}

#[test]
fn whoever_stands_on_it_is_behind_the_object_and_does_not_show_through() {
    let mut app = app("behind = true");
    let whole = block(&mut app, FAR);
    assert!(
        whole.iter().all(|p| *p == whole[0]),
        "nothing but the block"
    );
    for at in [IN_ITS_ROW, IN_THE_ROW_BEHIND] {
        assert!(block(&mut app, at) == whole, "the party shows at {at:?}");
    }
}

#[test]
fn without_it_they_are_in_front_and_show_through_as_ever() {
    let mut app = app("");
    let whole = block(&mut app, FAR);
    let shown = |app: &mut App, at| {
        let now = block(app, at);
        now.iter().zip(&whole).filter(|(a, b)| a != b).count()
    };
    let front = shown(&mut app, IN_ITS_ROW);
    let through = shown(&mut app, IN_THE_ROW_BEHIND);
    assert!(front > 100, "in front of the block: {front} pixels");
    assert!(
        0 < through && through < front,
        "a chequered figure through it: {through} pixels of {front}"
    );
}
