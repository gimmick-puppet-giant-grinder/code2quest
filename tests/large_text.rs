//! Words and rooms as large as the window allows: the size of the letters and the zoom of
//! every room in the windows people play in, and the panel closed where it would crowd the
//! map.

use code2quest::app::menu::{Menu, Page};
use code2quest::app::town::Shop;
use code2quest::app::{App, Ctx, Mode, Settings, demo, view};
use code2quest::content::MapKind;
use code2quest::field::Field;
use code2quest::input::Act;
use code2quest::lang::tr;
use code2quest::render::png::{CH, CW};
use code2quest::render::surface::AIM;
use code2quest::ui::INK;
use code2quest::web::proto::grid_for;
use ratatui::layout::Rect;

/// Each window with the height of its letters and the zoom of a town there, in device pixels.
const WINDOWS: [((u32, u32), u32, u32); 5] = [
    ((1280, 720), 24, 3),
    ((1366, 640), 24, 3),
    ((1920, 950), 36, 4),
    ((1920, 1080), 36, 5),
    ((2560, 1440), 48, 7),
];

/// The game on a page of `w` x `h` device pixels, and its grid.
fn open(app: &mut App, (w, h): (u32, u32)) -> Rect {
    let (cols, rows, scale) = grid_for(w, h, 100, 0);
    let s = u32::from(scale);
    app.surface.set_cell_size((CW as u32 * s, CH as u32 * s));
    app.surface.set_window((w, h));
    Rect::new(0, 0, cols, rows)
}

fn village() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
}

/// The lowest screen there is a layout for, and those of `WINDOWS`.
const GRIDS: [(u16, u16); 3] = [(100, 26), (106, 26), (106, 30)];

fn in_language(code: &str) -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    ctx.set_settings(Settings {
        language: code.into(),
        ..Settings::default()
    });
    demo::village(ctx)
}

fn text(app: &App, (cols, rows): (u16, u16)) -> String {
    demo::text(&demo::render(app, cols, rows))
}

/// Where the map goes on a screen of `area`.
fn map_area(app: &App, area: Rect) -> Rect {
    view::layout(area, app.panel_shown(area)).0
}

#[test]
fn letters_are_a_thirty_eighth_of_the_window_or_more() {
    for ((w, h), letter, _) in WINDOWS {
        let (cols, rows, scale) = grid_for(w, h, 100, 0);
        assert_eq!(CH as u32 * u32::from(scale), letter, "{w}x{h}");
        assert!(letter * 38 >= h, "{w}x{h}: letters of {letter}");
        assert!(cols >= 100 && rows >= 26, "{w}x{h}: {cols}x{rows}");
    }
    // Nearly square windows have no room for a hundred columns of larger letters: theirs are no
    // smaller than they were.
    for ((w, h, ratio), letter) in [
        ((1280, 960, 100), 24),
        ((1280, 1024, 100), 24),
        ((1600, 1200, 100), 24),
        ((2702, 2276, 200), 48),
    ] {
        let (cols, _, scale) = grid_for(w, h, ratio, 0);
        assert!(CH as u32 * u32::from(scale) >= letter, "{w}x{h}");
        assert!(cols >= 100, "{w}x{h}: {cols} columns");
    }
    // Every window from 1280 across, but for those so narrow for their height that a hundred
    // columns of such letters do not fit.
    for w in (1280..=3840).step_by(8) {
        for h in (600..=2160).step_by(8) {
            let (cols, _, scale) = grid_for(w, h, 100, 0);
            let letter = CH as u32 * u32::from(scale);
            let next = w / (CW as u32 * (u32::from(scale) + 1));
            assert!(
                letter * 38 >= h || next < 100,
                "{w}x{h}: letters of {letter} on {cols} columns, {next} at the next size"
            );
        }
    }
}

#[test]
fn a_room_that_fits_is_shown_whole_and_as_large_as_it_can_be() {
    let mut app = village();
    let content = app.ctx.content.clone();
    let mut rooms = 0;
    for (window, _, town) in WINDOWS {
        let area = open(&mut app, window);
        let area = map_area(&app, area);
        let (cw, ch) = app.surface.cell();
        let (w, h) = (u32::from(area.width) * cw, u32::from(area.height) * ch);
        for id in content.maps.keys() {
            let f = Field::enter(id, &app.session.as_ref().unwrap().g, &content);
            let z = view::zoom(&app, &f, area);
            let at = format!("{id} at {window:?}");
            if !matches!(f.kind, MapKind::Interior | MapKind::Dungeon) {
                assert_eq!(z, app.surface.zoom(area, view::aim(&f)), "{at}: as before");
                if !f.wide {
                    assert_eq!(z, town, "{at}");
                }
                continue;
            }
            rooms += 1;
            let fits = |z: u32| {
                let px = view::TILE as u32 * z;
                f.width as u32 * px <= w && f.height as u32 * px <= h
            };
            if fits(town) {
                assert!(fits(z), "{at}: whole");
                assert!(
                    z == town + 2 || !fits(z + 1),
                    "{at}: {z}, and more would fit"
                );
                assert!((town..=town + 2).contains(&z), "{at}: {z}, a town {town}");
            } else {
                assert_eq!(z, town, "{at}: larger than the screen, as before");
            }
        }
    }
    assert!(rooms >= 5 * 25, "{rooms}");
}

/// The zoom of some rooms, written out: small, long, tall, and one that never fits.
#[test]
fn small_houses_fill_more_of_the_window() {
    let mut app = village();
    let content = app.ctx.content.clone();
    for (id, zooms) in [
        ("thornwick_cottage", [5, 5, 6, 7, 9]),
        ("shop", [4, 4, 6, 6, 8]),
        ("chapel", [3, 3, 4, 5, 7]),
        ("reedholm_keep", [3, 3, 4, 5, 7]),
    ] {
        for ((window, _, _), zoom) in WINDOWS.into_iter().zip(zooms) {
            let area = open(&mut app, window);
            let f = Field::enter(id, &app.session.as_ref().unwrap().g, &content);
            let area = map_area(&app, area);
            assert_eq!(view::zoom(&app, &f, area), zoom, "{id} at {window:?}");
        }
    }
}

#[test]
fn a_room_is_in_the_middle_and_all_of_it_at_one_zoom() {
    let mut app = village();
    app.warp("thornwick_cottage", 5, 5);
    for _ in 0..200 {
        app.tick();
    }
    let s = app.session.as_mut().unwrap();
    assert_eq!(s.field.map_id, "thornwick_cottage");
    s.banner = None;
    for (window, _, _) in WINDOWS {
        let area = open(&mut app, window);
        app.surface.take_layers();
        demo::render(&app, area.width, area.height);
        let layers = app.surface.take_layers();
        assert_eq!(
            layers.len(),
            1,
            "{window:?}: the room and its people, one picture"
        );
        let f = &app.session.as_ref().unwrap().field;
        assert_eq!(layers[0].zoom, view::zoom(&app, f, area), "{window:?}");
        let c = &layers[0].canvas;
        let lit = |x: usize, y: usize| c.get(x, y) != INK;
        let xs: Vec<usize> = (0..c.width)
            .filter(|&x| (0..c.height).any(|y| lit(x, y)))
            .collect();
        let ys: Vec<usize> = (0..c.height)
            .filter(|&y| (0..c.width).any(|x| lit(x, y)))
            .collect();
        let (left, right) = (xs[0], c.width - 1 - xs[xs.len() - 1]);
        let (above, below) = (ys[0], c.height - 1 - ys[ys.len() - 1]);
        assert!(left.abs_diff(right) <= 1, "{window:?}: {left} and {right}");
        assert!(
            above.abs_diff(below) <= 1,
            "{window:?}: {above} and {below}"
        );
    }
}

#[test]
fn a_panel_wider_than_a_quarter_starts_closed_and_its_key_opens_it() {
    let mut app = village();
    for (window, _, _) in WINDOWS {
        let area = open(&mut app, window);
        assert!(!app.panel_shown(area), "{window:?}");
    }
    // Just a quarter, and a little more.
    assert!(app.panel_shown(Rect::new(0, 0, 128, 36)));
    assert!(!app.panel_shown(Rect::new(0, 0, 127, 36)));

    let area = open(&mut app, (1280, 720));
    let shown = |app: &App| {
        demo::render(app, area.width, area.height);
        app.panel_shown(area)
    };
    assert!(!shown(&app));
    app.press(Act::Panel);
    assert!(shown(&app), "one press opens it");
    assert_eq!(map_area(&app, area).width, area.width - 32);
    // The next game starts from the same settings.
    let mut next = village();
    next.set_settings(app.ctx.settings.clone());
    assert!(next.panel_shown(area), "open as the player left it");
    app.press(Act::Panel);
    assert!(!shown(&app));
    // Closed by the player, it is closed on a wide screen too.
    assert!(!app.panel_shown(Rect::new(0, 0, 160, 45)));
}

/// The zoom of a town is the one it had: only how much of the map is in view changes.
#[test]
fn towns_keep_their_zoom_beside_the_panel() {
    let mut app = village();
    let area = open(&mut app, (1920, 1080));
    let beside = view::layout(area, true).0;
    assert_eq!(app.surface.zoom(beside, AIM), 4);
}

#[test]
fn a_conversation_keeps_its_words_at_twice_the_size() {
    let mut app = demo::screen(Ctx::boot(None).expect("content loads"), "dialogue");
    let said = demo::said(&app);
    let word = said.split_whitespace().max_by_key(|w| w.len()).unwrap();
    for (window, _, _) in WINDOWS {
        let area = open(&mut app, window);
        // Words at the size of the interface are in the cells; larger ones are a picture. With
        // the panel open too.
        for panel in [false, true] {
            app.ctx.settings.panel = panel;
            app.ctx.settings.panel_chosen = true;
            let cells = text(&app, (area.width, area.height));
            assert!(!cells.contains(word), "{window:?}: {word}\n{cells}");
        }
    }
}

/// Every number, word and piece of gear of every member, whole, whether the page shows all of
/// it or in parts, and the tab of the member shown.
#[test]
fn the_status_page_tells_all_on_the_lowest_screens() {
    for lang in ["en", "it"] {
        for grid in GRIDS {
            let mut app = in_language(lang);
            let content = app.ctx.content.clone();
            let party = app.session.as_ref().unwrap().g.party.clone();
            app.stack
                .push(Mode::Menu(Box::new(Menu::open(&app, Page::Status))));
            for c in &party {
                let mut seen = String::new();
                for _ in 0..3 {
                    let shown = text(&app, grid);
                    assert!(
                        shown.contains(&c.name),
                        "{lang} {grid:?}: {}\n{shown}",
                        c.name
                    );
                    seen.push_str(&shown);
                    app.press(Act::Down);
                }
                let class = c.class_def(&content);
                let line_up = [tr("In the line-up"), tr("In reserve")];
                let mut want = vec![class.name.as_str(), tr("Spirit"), tr("Critical hit")];
                want.extend(code2quest::content::Attr::ALL.iter().map(|a| a.long()));
                let worn = code2quest::content::Slot::ALL.iter();
                want.extend(worn.filter_map(|s| c.equipment.get(*s)).map(|i| {
                    let item: &str = content.item(i).name.as_str();
                    item
                }));
                want.extend(class.description.split_whitespace());
                if let Some(comp) = content.companions.get(&c.id) {
                    want.extend(comp.bio.split_whitespace());
                }
                for w in want {
                    assert!(seen.contains(w), "{lang} {grid:?} {}: {w}\n{seen}", c.name);
                }
                assert!(line_up.iter().any(|l| seen.contains(l)), "{lang} {grid:?}");
                app.press(Act::Right);
            }
        }
    }
}

#[test]
fn a_shop_compares_for_everyone_and_then_asks_how_many() {
    for lang in ["en", "it"] {
        for grid in GRIDS {
            let mut app = in_language(lang);
            let s = app.session.as_mut().unwrap();
            s.g.gold = 9000;
            let names: Vec<String> =
                s.g.active_members()
                    .iter()
                    .map(|c| c.name.clone())
                    .collect();
            for id in ["reedholm_armoury", "bucklara_armour"] {
                let shop = Shop::new(&app, id);
                app.stack.push(Mode::Shop(Box::new(shop)));
                for _ in 0..4 {
                    let shown = text(&app, grid);
                    for n in &names {
                        assert!(shown.contains(n), "{lang} {grid:?} {id}: {n}\n{shown}");
                    }
                    app.press(Act::Confirm);
                    let shown = text(&app, grid);
                    let asked = [tr("How many"), "9000"];
                    assert!(shown.contains(asked[0]), "{lang} {grid:?} {id}\n{shown}");
                    assert!(shown.contains(asked[1]), "{lang} {grid:?} {id}\n{shown}");
                    app.press(Act::Cancel);
                    app.press(Act::Down);
                }
                app.stack.pop();
            }
        }
    }
}

/// With the panel open where it crowds the map, the menu takes the whole screen as it does
/// with the panel closed.
#[test]
fn the_menu_is_as_wide_whether_the_panel_is_open_or_not() {
    let mut app = village();
    app.stack
        .push(Mode::Menu(Box::new(Menu::open(&app, Page::Items))));
    app.ctx.settings.panel_chosen = true;
    for grid in GRIDS {
        app.ctx.settings.panel = false;
        let closed = text(&app, grid);
        app.ctx.settings.panel = true;
        assert_eq!(text(&app, grid), closed, "{grid:?}");
    }
}

/// Choosing whom to use something on shows everyone who can be chosen.
#[test]
fn an_item_is_offered_to_the_whole_party() {
    for lang in ["en", "it"] {
        for grid in GRIDS {
            let mut app = in_language(lang);
            let s = app.session.as_mut().unwrap();
            for c in &mut s.g.party {
                c.hp = 1;
            }
            let names: Vec<String> =
                s.g.active_members()
                    .iter()
                    .map(|c| c.name.clone())
                    .collect();
            s.g.inventory.clear();
            s.g.add_item("herb", 1);
            app.stack
                .push(Mode::Menu(Box::new(Menu::open(&app, Page::Items))));
            app.press(Act::Confirm);
            app.press(Act::Confirm);
            let shown = text(&app, grid);
            assert!(shown.contains(tr("Use on")), "{lang} {grid:?}\n{shown}");
            for n in &names {
                assert!(shown.contains(n), "{lang} {grid:?}: {n}\n{shown}");
            }
        }
    }
}
