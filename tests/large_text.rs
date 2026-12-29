//! Words and rooms as large as the window allows: the size of the letters and the zoom of
//! every room in the windows people play in, with the panel beside the map open and closed.

use code2quest::app::menu::{Menu, Page};
use code2quest::app::talk::Talk;
use code2quest::app::town::Shop;
use code2quest::app::{App, Ctx, Mode, Settings, demo, view};
use code2quest::content::{Content, MapKind};
use code2quest::field::Field;
use code2quest::game::GameState;
use code2quest::input::Act;
use code2quest::lang::tr;
use code2quest::render::png::{CH, CW};
use code2quest::ui::INK;
use code2quest::web::proto::grid_for;
use ratatui::layout::Rect;

/// Each window with the height of its letters and the zoom of a town there, in device pixels:
/// the zoom beside the panel is the one towns and the Vale had before the letters grew.
const WINDOWS: [((u32, u32), u32, u32); 5] = [
    ((1280, 720), 24, 3),
    ((1366, 640), 24, 3),
    ((1920, 950), 36, 4),
    ((1920, 1080), 36, 4),
    ((2560, 1440), 48, 6),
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

/// The lowest screens there is a layout for, those of a browser with a bar more (1920x911 and
/// 1366x607), and those of `WINDOWS`.
const GRIDS: [(u16, u16); 7] = [
    (100, 24),
    (106, 24),
    (106, 25),
    (113, 25),
    (100, 26),
    (106, 26),
    (106, 30),
];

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

fn set_panel(app: &mut App, open: bool) {
    app.ctx.settings.panel = open;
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

/// The world is as large as it was in the other windows people play in too, the nearly square
/// ones among them, open and closed.
#[test]
fn the_vale_and_towns_keep_their_zoom_in_every_window() {
    let mut app = village();
    let content = app.ctx.content.clone();
    for (window, ratio, town) in [
        ((1600, 900), 100, 3),
        ((1536, 864), 125, 3),
        ((1280, 1024), 100, 2),
        ((1366, 768), 100, 3),
        ((1440, 900), 100, 3),
        ((1600, 1200), 100, 3),
        ((1680, 1050), 100, 4),
        ((1920, 1200), 100, 4),
        ((2880, 1800), 200, 7),
        ((3840, 2160), 200, 9),
    ] {
        let (cols, rows, scale) = grid_for(window.0, window.1, ratio, 0);
        let s = u32::from(scale);
        app.surface.set_cell_size((CW as u32 * s, CH as u32 * s));
        app.surface.set_window(window);
        let screen = Rect::new(0, 0, cols, rows);
        for id in ["vale", "thornwick"] {
            let f = Field::enter(id, &app.session.as_ref().unwrap().g, &content);
            for panel in [true, false] {
                set_panel(&mut app, panel);
                let z = view::zoom(&app, &f, screen);
                assert_eq!(z, town, "{id} at {window:?}, panel {panel}");
            }
        }
    }
}

/// How many device pixels the map has on a screen of `screen`, across and down.
fn map_size(app: &App, screen: Rect) -> (u32, u32) {
    let area = view::layout(screen, app.ctx.settings.panel).0;
    let (cw, ch) = app.surface.cell();
    (u32::from(area.width) * cw, u32::from(area.height) * ch)
}

#[test]
fn towns_and_the_vale_keep_their_zoom_with_the_panel_open_and_closed() {
    let mut app = village();
    let content = app.ctx.content.clone();
    for (window, _, town) in WINDOWS {
        let screen = open(&mut app, window);
        for id in content.maps.keys() {
            let f = Field::enter(id, &app.session.as_ref().unwrap().g, &content);
            if matches!(f.kind, MapKind::Interior | MapKind::Dungeon) {
                continue;
            }
            assert!(!f.wide, "{id}");
            for panel in [true, false] {
                set_panel(&mut app, panel);
                let z = view::zoom(&app, &f, screen);
                assert_eq!(z, town, "{id} at {window:?}, panel {panel}");
            }
        }
        // Eighteen tiles by twelve at least are in view beside the panel.
        set_panel(&mut app, true);
        let (w, h) = map_size(&app, screen);
        assert!(w / town >= 18 * 16 && h / town >= 12 * 16, "{window:?}");
    }
}

#[test]
fn a_room_that_fits_is_shown_whole_and_as_large_as_it_can_be() {
    let mut app = village();
    let content = app.ctx.content.clone();
    let mut rooms = 0;
    for (window, _, town) in WINDOWS {
        let screen = open(&mut app, window);
        for id in content.maps.keys() {
            let f = Field::enter(id, &app.session.as_ref().unwrap().g, &content);
            if !matches!(f.kind, MapKind::Interior | MapKind::Dungeon) {
                continue;
            }
            rooms += 1;
            let at = format!("{id} at {window:?}");
            let fits = |(w, h): (u32, u32), z: u32| {
                let px = view::TILE as u32 * z;
                f.width as u32 * px <= w && f.height as u32 * px <= h
            };
            set_panel(&mut app, true);
            let beside = map_size(&app, screen);
            let z = view::zoom(&app, &f, screen);
            if fits(beside, town) {
                assert!(fits(beside, z), "{at}: whole");
                assert!(
                    z == town + 2 || !fits(beside, z + 1),
                    "{at}: {z}, and more would fit"
                );
                assert!((town..=town + 2).contains(&z), "{at}: {z}, a town {town}");
            } else {
                assert_eq!(z, town, "{at}: larger than the screen, as before");
            }
            // With the panel closed, one step more at most, and only whole.
            set_panel(&mut app, false);
            let whole = map_size(&app, screen);
            let closed = view::zoom(&app, &f, screen);
            let want = z + u32::from(fits(whole, z + 1));
            assert_eq!(closed, want, "{at}: {z} beside the panel");
        }
    }
    assert!(rooms >= 5 * 25, "{rooms}");
}

/// The zoom of some rooms, written out, beside the panel and with it closed: small, long, tall,
/// and one that never fits.
#[test]
fn small_houses_fill_more_of_the_window() {
    let mut app = village();
    let content = app.ctx.content.clone();
    for (id, beside, alone) in [
        ("thornwick_cottage", [4, 5, 6, 6, 8], [5, 5, 7, 7, 9]),
        ("shop", [3, 3, 4, 4, 6], [4, 4, 5, 5, 7]),
        ("chapel", [3, 3, 4, 5, 7], [3, 3, 4, 5, 7]),
        ("reedholm_keep", [3, 3, 4, 4, 6], [3, 3, 4, 4, 6]),
    ] {
        for (k, (window, _, _)) in WINDOWS.into_iter().enumerate() {
            let screen = open(&mut app, window);
            let f = Field::enter(id, &app.session.as_ref().unwrap().g, &content);
            for (panel, zoom) in [(true, beside[k]), (false, alone[k])] {
                set_panel(&mut app, panel);
                let z = view::zoom(&app, &f, screen);
                assert_eq!(z, zoom, "{id} at {window:?}, panel {panel}");
            }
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
    set_panel(&mut app, false);
    for (window, _, _) in WINDOWS {
        let area = open(&mut app, window);
        app.surface.take_layers();
        demo::render(&app, area.width, area.height);
        let layers = app.surface.take_layers();
        assert_eq!(
            layers.len(),
            2,
            "{window:?}: the room and its people, one picture, and the mark of the panel"
        );
        let (mark, right, bottom) = (layers[1].area, area.right(), area.bottom());
        assert_eq!((mark.right(), mark.bottom()), (right - 1, bottom - 1));
        assert!(mark.width <= 8 && mark.height <= 3, "{window:?}: {mark:?}");
        // And beside the room, whose right edge is half its width from the middle.
        let (f, room) = (&app.session.as_ref().unwrap().field, &layers[0]);
        let edge = (room.canvas.width as i32 + f.width * view::TILE) / 2 * room.zoom as i32;
        let cell = CW as i32 * i32::from(grid_for(window.0, window.1, 100, 0).2);
        assert!(i32::from(mark.x) * cell >= edge, "{window:?}: {mark:?}");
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
fn the_panel_starts_open_and_the_players_choice_is_kept() {
    let mut app = village();
    for (window, _, _) in WINDOWS {
        let screen = open(&mut app, window);
        assert!(app.ctx.settings.panel);
        let shown = text(&app, (screen.width, screen.height));
        assert!(shown.contains(tr("Party")), "{window:?}\n{shown}");
    }
    app.press(Act::Panel);
    let mut next = village();
    next.set_settings(app.ctx.settings.clone());
    let screen = open(&mut next, (1280, 720));
    let shown = text(&next, (screen.width, screen.height));
    assert!(!shown.contains(tr("Party")), "{shown}");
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
            set_panel(&mut app, panel);
            let cells = text(&app, (area.width, area.height));
            assert!(!cells.contains(word), "{window:?}: {word}\n{cells}");
        }
    }
}

/// Where a conversation covers the panel it covers it from edge to edge: nothing of the panel
/// shows beside the box.
#[test]
fn a_conversation_leaves_no_strip_of_the_panel_beside_it() {
    let mut app = demo::screen(Ctx::boot(None).expect("content loads"), "dialogue");
    set_panel(&mut app, true);
    // The corners of the box, on the last row of the screen.
    let corners = |app: &App, screen: Rect| {
        let buf = demo::render(app, screen.width, screen.height);
        let row = screen.bottom() - 1;
        let at = |c: &str| (0..screen.width).find(|&x| buf[(x, row)].symbol() == c);
        (at("╰").or(at("└")), at("╯").or(at("┘")))
    };
    let square = [(1280, 1024)];
    for window in WINDOWS.into_iter().map(|w| w.0).chain(square) {
        let screen = open(&mut app, window);
        let edges = (Some(0), Some(screen.width - 1));
        assert_eq!(corners(&app, screen), edges, "{window:?}");
    }
    // With the panel closed the box is as wide as it was, in the middle.
    set_panel(&mut app, false);
    let screen = open(&mut app, (1280, 720));
    assert_eq!(corners(&app, screen), (Some(5), Some(100)));
}

/// The lowest cell of a room where two people can stand side by side.
fn lowest_pair(f: &Field, content: &Content, g: &GameState) -> (i32, i32) {
    let free = |x, y| f.walkable(x, y, content, g);
    (0..f.height)
        .rev()
        .flat_map(|y| (1..f.width).map(move |x| (x, y)))
        .find(|&(x, y)| free(x, y) && free(x - 1, y))
        .expect("two free cells")
}

/// Whoever talks at the bottom of a room stands whole over the box of the words: the view rises
/// for them a little at a time, stays there while they talk and comes back down after.
#[test]
fn whoever_talks_at_the_bottom_of_a_room_stands_over_the_box() {
    for (window, panel) in [
        ((1280, 720), true),
        ((1280, 720), false),
        ((1920, 1080), true),
        ((1920, 1080), false),
    ] {
        let mut app = village();
        set_panel(&mut app, panel);
        let screen = open(&mut app, window);
        let at = format!("{window:?}, panel {panel}");
        let content = app.ctx.content.clone();
        let s = app.session.as_mut().unwrap();
        s.g.map = "lighthouse".into();
        s.field = Field::enter("lighthouse", &s.g, &content);
        let (x, y) = lowest_pair(&s.field, &content, &s.g);
        (s.g.x, s.g.y) = (x, y);
        let gran = s.field.npcs.iter_mut().find(|n| n.npc == "gran").unwrap();
        (gran.x, gran.y) = (x - 1, y);
        // Each frame drawn, as in the game: how low the feet of the two are.
        let feet = |app: &mut App, frames: usize| -> Vec<i32> {
            (0..frames)
                .map(|_| {
                    demo::render(app, screen.width, screen.height);
                    app.tick();
                    let s = app.session.as_ref().unwrap();
                    view::row_on_screen(app, s, screen, y).1
                })
                .collect()
        };
        let before = feet(&mut app, 3);
        let zoom = view::zoom(&app, &app.session.as_ref().unwrap().field, screen);
        let row = app.surface.cell().1 as i32;
        let top = i32::from(screen.height - code2quest::app::talk::box_rows(screen)) * row;
        assert!(before[2] > top, "{at}: the box would cover them");

        let talk = Talk::npc(&mut app, "gran").expect("Gran has something to say");
        app.stack.push(Mode::Talk(Box::new(talk)));
        let up = feet(&mut app, 60);
        let still = *up.last().unwrap();
        assert!(still <= top, "{at}: feet at {still}, the box from {top}");
        assert!(
            still > top - 16 * zoom as i32,
            "{at}: no higher than needed"
        );
        let same = view::zoom(&app, &app.session.as_ref().unwrap().field, screen);
        assert_eq!(same, zoom, "{at}");

        while matches!(app.stack.last(), Some(Mode::Talk(_))) {
            app.press(Act::Confirm);
            for f in feet(&mut app, 2) {
                assert!(f <= top || app.stack.len() == 1, "{at}: feet at {f}");
            }
        }
        let down = feet(&mut app, 60);
        assert_eq!(down.last(), before.last(), "{at}: back where it was");
        // Never a jump: a few art pixels a frame at most.
        for way in [&up, &down] {
            for w in way.windows(2) {
                assert!((w[1] - w[0]).abs() <= 3 * zoom as i32, "{at}: {w:?}");
            }
        }
    }
}

/// A map entered in the middle of a conversation, with the view raised, opens around the hero.
#[test]
fn a_new_map_does_not_open_raised() {
    let mut app = village();
    let screen = open(&mut app, (1280, 720));
    let content = app.ctx.content.clone();
    let s = app.session.as_mut().unwrap();
    s.g.map = "lighthouse".into();
    s.field = Field::enter("lighthouse", &s.g, &content);
    let (x, y) = lowest_pair(&s.field, &content, &s.g);
    (s.g.x, s.g.y) = (x, y);
    let talk = Talk::npc(&mut app, "gran").expect("Gran has something to say");
    app.stack.push(Mode::Talk(Box::new(talk)));
    let feet =
        |app: &App, y: i32| view::row_on_screen(app, app.session.as_ref().unwrap(), screen, y).1;
    let flat = feet(&app, y);
    for _ in 0..60 {
        demo::render(&app, screen.width, screen.height);
        app.tick();
    }
    assert!(feet(&app, y) < flat, "the view is raised");
    app.stack.truncate(1);
    app.warp("shop", 5, 5);
    let y = app.session.as_ref().unwrap().g.y;
    let first = feet(&app, y);
    for _ in 0..30 {
        demo::render(&app, screen.width, screen.height);
        app.tick();
        assert_eq!(feet(&app, y), first, "the room does not slide");
    }
}

/// Whether `value` stands right under `label`, or after it on its line.
fn has_number(shown: &str, label: &str, value: &str) -> bool {
    let rows: Vec<Vec<char>> = shown.lines().map(|l| l.chars().collect()).collect();
    let label: Vec<char> = label.chars().collect();
    let word = |y: usize, x: usize| -> String {
        let row = rows.get(y).map_or(&[][..], |r| r.get(x..).unwrap_or(&[]));
        row.iter().take_while(|c| !c.is_whitespace()).collect()
    };
    (0..rows.len()).any(|y| {
        let at = rows[y].windows(label.len()).rposition(|w| w == label);
        at.is_some_and(|x| {
            let rest: String = rows[y][x + label.len()..].iter().collect();
            word(y + 1, x) == value || rest.split_whitespace().next() == Some(value)
        })
    })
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
                let d = c.derive(&content);
                let numbers = [
                    (tr("Attack"), d.attack.to_string()),
                    (tr("Defence"), d.defense.to_string()),
                    (tr("Magic"), d.magic.to_string()),
                    (tr("Spirit"), d.spirit.to_string()),
                    (tr("Speed"), d.speed.to_string()),
                    (tr("Critical hit"), format!("{:.0}%", d.crit * 100.0)),
                ];
                for part in 0..3 {
                    let shown = text(&app, grid);
                    if part == 0 {
                        for (label, value) in &numbers {
                            assert!(
                                has_number(&shown, label, value),
                                "{lang} {grid:?} {}: {label} {value}\n{shown}",
                                c.name
                            );
                        }
                        let next = c.xp_to_next(&content).unwrap().to_string();
                        assert!(shown.contains(&next), "{lang} {grid:?}: {next}\n{shown}");
                    }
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

/// With more pieces for a slot than a low screen has rows, the list scrolls inside its window.
#[test]
fn a_long_list_of_gear_scrolls_on_the_lowest_screens() {
    let mut app = village();
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    for id in content.items.keys() {
        g.add_item(id, 1);
    }
    let m = Menu::open(&app, Page::Equip);
    app.stack.push(Mode::Menu(Box::new(m)));
    app.press(Act::Confirm);
    if !text(&app, (160, 45)).contains(tr("(take off)")) {
        app.press(Act::Confirm);
    }
    assert!(text(&app, (160, 45)).contains(tr("(take off)")), "a list");
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..24 {
        for grid in [(100, 24), (106, 25)] {
            let shown = text(&app, grid);
            // The last row of the window says what the piece changes.
            assert!(
                shown.contains(&format!("{} ", tr("SPD"))),
                "{grid:?}\n{shown}"
            );
            seen.insert(shown);
        }
        app.press(Act::Down);
    }
    // Every step shows, so the chosen piece is always in sight: more of them than rows.
    assert!(seen.len() >= 2 * 20, "{} pictures", seen.len());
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
    for grid in GRIDS {
        set_panel(&mut app, false);
        let closed = text(&app, grid);
        set_panel(&mut app, true);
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
