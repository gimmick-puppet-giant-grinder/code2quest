//! The third morning in Thornwick: Nilo runs to meet the hero at the gate, before anybody looks
//! for him, and goes before Mira speaks of the Keeper. "Where's Nilo?" is over at the gate.

mod player;

use code2quest::app::talk::box_rows;
use code2quest::app::view::current_goal;
use code2quest::app::{App, Mode, demo, follow, view};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::render::png::{CH, CW};
use code2quest::web::proto::grid_for;
use player::*;
use ratatui::layout::Rect;

const DONE: &str = "Main quest complete: Where's Nilo?";

/// The third morning, outside Thornwick, with Mira and the quest in progress.
fn third_day(dir: &TempDir) -> App {
    let mut app = landed(dir);
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    for f in [
        "wolves_done",
        "night_passed",
        "asked_home",
        "grotto_known",
        "keeper_down",
        "skrimpa_prima_1",
    ] {
        g.flags.insert(f.into());
    }
    g.add_item("coin_pouch", 1);
    g.recruit("mira", &content);
    g.start_quest("where_is_nilo", &content);
    toughen(&mut app);
    go_out(&mut app, Dir::Up, "vale");
    app
}

fn nilo(app: &App) -> Option<(i32, i32)> {
    let npcs = &app.session.as_ref().unwrap().field.npcs;
    npcs.iter().find(|n| n.npc == "nilo").map(|n| (n.x, n.y))
}

fn goal(app: &App) -> String {
    let goal = current_goal(app, app.session.as_ref().unwrap());
    goal.expect("a quest in progress").step
}

fn searching(app: &App) -> bool {
    let g = &app.session.as_ref().unwrap().g;
    g.check("quest:where_is_nilo=active", &app.ctx.content)
}

/// One step, and everything said until the map is back.
fn step(app: &mut App, d: Dir) -> String {
    app.press(act_for(d));
    ticks(app, 10);
    settle_reading(app, true)
}

/// Each page of a scene as it plays, with where Nilo stands while it is read.
fn watch(app: &mut App, d: Dir) -> Vec<(String, Option<(i32, i32)>)> {
    app.press(act_for(d));
    let mut seen: Vec<(String, Option<(i32, i32)>)> = Vec::new();
    for _ in 0..4000 {
        ticks(app, 1);
        match top(app) {
            "explore" if app.session.as_ref().unwrap().walk.is_none() => return seen,
            "talk" => {
                let page = demo::said(app);
                if !page.trim().is_empty() && seen.last().is_none_or(|(last, _)| *last != page) {
                    seen.push((page, nilo(app)));
                }
                let Some(Mode::Talk(t)) = app.stack.last() else {
                    unreachable!()
                };
                if !t.walking() {
                    app.press(Act::Confirm);
                }
            }
            _ => {}
        }
    }
    panic!("the scene never ends");
}

#[test]
fn nilo_comes_running_and_the_quest_ends_at_the_gate() {
    let dir = TempDir::new("nilo-runs");
    let mut app = third_day(&dir);
    assert_eq!(goal(&app), "Go back to Nilo");
    enter(&mut app, "thornwick");
    assert_eq!(pos(&app), (45, 57));
    assert_eq!(nilo(&app), None, "nobody in the square yet");

    // Straight back out: Mira has not seen him.
    let said = step(&mut app, Dir::Down);
    assert!(said.contains("I want to see Nilo."), "{said}");
    assert_eq!((map_id(&app), pos(&app)), ("thornwick", (45, 57)));

    // One step in, and here he is, right in front of the hero.
    let pages = watch(&mut app, Dir::Up);
    let find = |words: &str| {
        let i = pages.iter().position(|(p, _)| p.contains(words));
        i.unwrap_or_else(|| panic!("{words:?} is not said: {pages:#?}"))
    };
    let run = find("There you are! There you are!");
    assert_eq!(pages[run].1, Some((45, 55)));
    assert_eq!(pages[find("And who's she?")].1, Some((45, 55)));
    // He is off to the square before Mira speaks of the Keeper.
    let (road, east) = (find("stone bastard"), find("the road east"));
    assert!(run < road && road < east);
    for i in [road, east] {
        let (_, y) = pages[i].1.expect("still on the map");
        assert!(y <= 42, "out of sight: {:?}", pages[i]);
    }
    let all: String = pages.iter().map(|(p, _)| p.as_str()).collect();
    assert!(!all.contains(DONE), "{all}");
    assert!(flag(&app, "nilo_met_after") && has(&app, "whistle_raw"));
    assert!(searching(&app), "not over yet");

    // A word with whoever one likes, Nilo too, and still nothing.
    talk_to(&mut app, "nilo");
    talk_to(&mut app, "dozzo");
    assert!(searching(&app));

    // At the gate it is over, once.
    assert!(walk_to(&mut app, &[(45, 57)]));
    let said = step(&mut app, Dir::Down);
    assert!(said.contains(DONE), "{said}");
    assert!(!searching(&app));
    assert_eq!(pos(&app), (45, 58), "and nobody turns back");
    assert_eq!(step(&mut app, Dir::Up), "");
    assert_eq!(step(&mut app, Dir::Down), "");
    go_out(&mut app, Dir::Down, "vale");
}

/// Mira speaks from the line, a tile below the hero: she stands whole over the box of the words
/// too, with the panel open and closed.
#[test]
fn mira_stands_over_the_box_when_she_speaks_from_the_line() {
    for (window, panel) in [
        ((1280, 720), true),
        ((1280, 720), false),
        ((1920, 1080), true),
        ((1920, 1080), false),
    ] {
        let at = format!("{window:?}, panel {panel}");
        let dir = TempDir::new("nilo-mira");
        let mut app = third_day(&dir);
        enter(&mut app, "thornwick");
        app.ctx.settings.panel = panel;
        let (cols, rows, scale) = grid_for(window.0, window.1, 100, 0);
        let cell = (CW as u32 * u32::from(scale), CH as u32 * u32::from(scale));
        app.surface.set_cell_size(cell);
        app.surface.set_window(window);
        let screen = Rect::new(0, 0, cols, rows);
        app.press(act_for(Dir::Up));
        let mut spoke = false;
        for _ in 0..4000 {
            demo::render(&app, cols, rows);
            ticks(&mut app, 1);
            let Some(Mode::Talk(t)) = app.stack.last() else {
                continue;
            };
            if t.speaking() == Some("mira") && !t.walking() {
                spoke = true;
                break;
            }
            if !t.walking() {
                app.press(Act::Confirm);
            }
        }
        assert!(spoke, "{at}: Mira has something to say");
        // The words are on screen for a while: the view has the time to rise.
        for _ in 0..30 {
            demo::render(&app, cols, rows);
            ticks(&mut app, 1);
        }
        let s = app.session.as_ref().unwrap();
        let behind = follow::line(s)[0].at;
        assert_eq!(behind, (s.g.x, s.g.y + 1), "{at}: below the hero");
        let feet = view::row_on_screen(&app, s, screen, behind.1).1;
        let top = i32::from(rows - box_rows(screen)) * cell.1 as i32;
        assert!(feet <= top, "{at}: feet at {feet}, the box from {top}");
    }
}

/// With Mira in the coffin the party walks in without a word, up to Burpina's. Once she is on
/// her feet Nilo comes the next time they pass.
#[test]
fn nilo_waits_for_whoever_is_in_the_coffin() {
    let dir = TempDir::new("nilo-waits");
    let mut app = third_day(&dir);
    enter(&mut app, "thornwick");
    let g = &mut app.session.as_mut().unwrap().g;
    g.member_mut("mira").unwrap().hp = 0;
    assert_eq!(step(&mut app, Dir::Up), "", "not a word");
    assert_eq!(pos(&app), (45, 56), "and on they go");
    enter(&mut app, "inn");
    go_out(&mut app, Dir::Down, "thornwick");
    assert!(!flag(&app, "nilo_met_after"));

    toughen(&mut app);
    set_off(&mut app, "nilo_runs");
    assert!(flag(&app, "nilo_met_after"));
}

/// A game past the gate with the search still open, as one saved before the gate closed it: the
/// road east does.
#[test]
fn the_road_east_closes_the_search_if_the_gate_did_not() {
    let dir = TempDir::new("nilo-east");
    let mut app = third_day(&dir);
    app.session
        .as_mut()
        .unwrap()
        .g
        .flags
        .insert("nilo_met_after".into());
    app.warp("vale", 183, 96);
    settle(&mut app);
    assert!(searching(&app));
    let said = step(&mut app, Dir::Right);
    assert!(said.contains(DONE), "{said}");
    assert!(!searching(&app) && flag(&app, "thornwick_done"));
}
