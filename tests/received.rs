//! Something received has a window of its own, with its picture, its name and the first
//! sentence of what it is: from chests, things hidden, crates, people and finished quests,
//! once each, in place of the line that said so. (What monsters leave is tested beside the
//! battle.)

use code2quest::app::talk::Talk;
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::lang::Lang;
use code2quest::render::Art;

/// A row of grass, each thing to open one cell from the next.
const YARD: &str = r#"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
..............
..............
..............
'''

[[chests]]
id = "yard_chest"
at = [3, 1]
item = "herb"

[[chests]]
id = "yard_gold"
at = [5, 1]
gold = 40

[[chests]]
id = "yard_hidden"
at = [7, 1]
hidden = true
item = "herb"

[[chests]]
id = "yard_crate"
at = [9, 1]
breaks = "crate"
item = "herb"

[[chests]]
id = "yard_barrel"
at = [11, 1]
breaks = "barrel"
gold = 5

[legend]
"." = "grass"
"#;

const SCENES: &str = r#"
[[scene]]
id = "zz_gifts"
start = "a"

[scene.nodes.a]
speaker = "hal"
say = [["Take these."]]
do = ["give:herb:3", "gold:+7", "give:leather_cap", "rune:fortis"]
go = "b"

[scene.nodes.b]
speaker = "hal"
say = [["Safe roads."]]

[[scene]]
id = "zz_quest"
start = "a"

[scene.nodes.a]
say = [["Three wolves."]]
do = ["quest:start:wolves_fold", "quest:done:wolves_fold"]

[[scene]]
id = "zz_two"
start = "a"

[scene.nodes.a]
say = [["Three hogs."]]
do = ["quest:start:thorns_barley", "quest:done:thorns_barley"]

[[scene]]
id = "zz_quiet"
start = "a"

[scene.nodes.a]
say = [["Not a word."]]
do = ["give:herb"]
quiet = true
"#;

fn app(lang: Lang) -> App {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .chain([
            ("data/maps/yard.toml".to_string(), YARD.to_string()),
            ("data/scenes/zz.toml".to_string(), SCENES.to_string()),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load_lang(&a, &art, lang).unwrap_or_else(|e| panic!("{e:?}"));
    let settings = Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    demo::village(Ctx::new(art, content, settings, keys))
}

/// What was told until the map is back: a line as it is, a window as its name in brackets.
fn told(app: &mut App) -> Vec<String> {
    let mut out = Vec::new();
    for _ in 0..50 {
        for _ in 0..60 {
            app.tick();
        }
        let Some(Mode::Talk(t)) = app.stack.last() else {
            return out;
        };
        out.push(match t.got() {
            Some(what) => {
                assert_eq!(t.page(), what.title);
                format!("[{}]", what.title)
            }
            None => t.page(),
        });
        app.press(Act::Confirm);
    }
    panic!("the talk never ended: {out:?}");
}

/// Confirm in front of the thing at (`x`, 1).
fn open(app: &mut App, x: i32) -> Vec<String> {
    app.warp("yard", x - 1, 1);
    for _ in 0..30 {
        app.tick();
    }
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.g.facing = Dir::Right;
    app.press(Act::Confirm);
    told(app)
}

fn scene(app: &mut App, id: &str) -> Vec<String> {
    let t = Talk::scene(app, id);
    app.stack.push(Mode::Talk(Box::new(t)));
    told(app)
}

fn log(app: &App) -> Vec<&String> {
    app.session.as_ref().unwrap().log.iter().collect()
}

#[test]
fn chests_hidden_things_crates_and_barrels_show_what_they_held_once() {
    let mut app = app(Lang::En);
    let g = &app.session.as_ref().unwrap().g;
    let (herbs, gold) = (g.count("herb"), g.gold);
    let herb = app.ctx.content.item("herb").name.clone();
    let herb = format!("[{herb}]");
    assert_eq!(open(&mut app, 3), ["You open the chest.", herb.as_str()]);
    assert_eq!(open(&mut app, 5), ["You open the chest.", "[40 gold]"]);
    assert_eq!(open(&mut app, 7), [herb.as_str()], "nothing before it");
    assert_eq!(open(&mut app, 9), ["The crate breaks.", herb.as_str()]);
    assert_eq!(open(&mut app, 11), ["The barrel breaks.", "[5 gold]"]);
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!((g.count("herb"), g.gold), (herbs + 3, gold + 45));
    let said = log(&app);
    assert!(
        !said.iter().any(|l| l.contains("Received")),
        "not said a second time beside the map: {said:?}"
    );
}

#[test]
fn gifts_come_one_after_the_other_and_the_talk_goes_on() {
    let mut app = app(Lang::En);
    let c = &app.ctx.content;
    let herbs = format!("[{} x3]", c.item("herb").name);
    let cap = format!("[{}]", c.item("leather_cap").name);
    let said = scene(&mut app, "zz_gifts");
    assert_eq!(said[..4], ["Take these.", &herbs, "[7 gold]", &cap]);
    assert!(said[4].contains("rune"), "other messages stay: {said:?}");
    assert_eq!(said[5..], ["Safe roads."]);
}

#[test]
fn a_quest_shows_its_gold_and_its_items_the_same_ones_together() {
    let mut app = app(Lang::En);
    let c = &app.ctx.content;
    let charm = format!("[{}]", c.item("bitter_charm").name);
    let herbs = format!("[{} x2]", c.item("herb").name);
    let boxes = |said: Vec<String>| -> Vec<String> {
        assert!(
            !said.iter().any(|l| l.contains("Received")),
            "no line as well: {said:?}"
        );
        said.into_iter().filter(|l| l.starts_with('[')).collect()
    };
    let said = scene(&mut app, "zz_quest");
    assert_eq!(boxes(said), ["[100 gold]", &charm]);
    let said = scene(&mut app, "zz_two");
    assert_eq!(boxes(said), ["[40 gold]", &herbs]);
}

#[test]
fn a_full_bag_says_so_and_a_quiet_gift_is_only_kept_in_the_log() {
    let mut app = app(Lang::En);
    let said = scene(&mut app, "zz_quiet");
    assert_eq!(said, ["Not a word."]);
    assert!(log(&app).iter().any(|l| l.starts_with("Received")));
    app.session.as_mut().unwrap().g.add_item("herb", 99);
    let said = open(&mut app, 3);
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[1].starts_with("You can't carry any more"), "{said:?}");
}

#[test]
fn only_confirm_closes_the_window() {
    let mut app = app(Lang::En);
    let t = Talk::scene(&mut app, "zz_gifts");
    app.stack.push(Mode::Talk(Box::new(t)));
    for _ in 0..60 {
        app.tick();
    }
    app.press(Act::Confirm);
    let title = |app: &App| match app.stack.last() {
        Some(Mode::Talk(t)) => t.got().map(|w| w.title.clone()),
        _ => None,
    };
    let first = title(&app).expect("the window is open");
    for act in [Act::Cancel, Act::Menu, Act::Up, Act::Right] {
        app.press(act);
        for _ in 0..200 {
            app.tick();
        }
        assert_eq!(title(&app).as_ref(), Some(&first), "{act:?}");
    }
    app.press(Act::Confirm);
    assert_eq!(title(&app).as_deref(), Some("7 gold"));
}

/// The window fits every screen, in the middle of it, the picture is at least 64 pixels across, and its pixels
/// are whole.
#[test]
fn the_window_fits_every_screen_with_a_large_sharp_picture() {
    use code2quest::web::proto::grid_for;
    for lang in [Lang::En, Lang::It] {
        let mut app = app(lang);
        let ids: Vec<String> = app.ctx.content.items.keys().cloned().collect();
        for (w, h) in [(1280, 720), (1366, 640), (1920, 950), (800, 600)] {
            let (cols, rows, scale) = grid_for(w, h, 100, 0);
            let scale = u32::from(scale);
            app.surface.set_cell_size((6 * scale, 12 * scale));
            for id in &ids {
                let what = code2quest::game::Received::item(id, 99, &app.ctx.content);
                let t = Talk::notes(vec![code2quest::game::Note::Got(what)]);
                app.stack.push(Mode::Talk(Box::new(t)));
                let area = ratatui::layout::Rect::new(0, 0, cols, rows);
                let mut buf = ratatui::buffer::Buffer::empty(area);
                let Some(Mode::Talk(t)) = app.stack.last() else {
                    unreachable!()
                };
                app.surface.take_layers();
                // The map is narrower than the screen, with the panel beside it.
                let map = ratatui::layout::Rect::new(0, 0, cols * 3 / 4, rows);
                t.draw(&app, &mut buf, map);
                let l = app.surface.take_layers().pop().expect("the window");
                let (cw, ch) = (l.canvas.width as u32, l.canvas.height as u32);
                assert_eq!(
                    (cw, ch),
                    (u32::from(l.area.width) * 6, u32::from(l.area.height) * 12),
                    "{id} at {w}x{h}: the drawing covers its cells"
                );
                assert!(l.area.x > 0 && l.area.y > 0, "{id} at {w}x{h}");
                assert!(l.area.right() < cols && l.area.bottom() < rows);
                let (left, right) = (l.area.x, cols - l.area.right());
                let (above, below) = (l.area.y, rows - l.area.bottom());
                assert!(left.abs_diff(right) <= 1 && above.abs_diff(below) <= 1);
                // The picture's tile, 4 pixels wider than it on either side.
                let panel = l.canvas.get(0, 0);
                let tile = (0..l.canvas.width).filter(|x| l.canvas.get(*x, 0) != panel);
                assert!(tile.count() as u32 * l.zoom >= 72, "{id} at {w}x{h}");
                // The last row over the mark is clear: no line of words is cut off.
                let y = l.canvas.height - 13;
                assert!(
                    (0..l.canvas.width).all(|x| l.canvas.get(x, y) == panel),
                    "{id} at {w}x{h}: words reach the bottom"
                );
                app.stack.pop();
            }
        }
    }
}
