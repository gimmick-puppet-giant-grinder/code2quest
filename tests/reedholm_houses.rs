//! The three houses of Reedholm that open: the Heron's Rest, Old Aldous's and Tobb's. In and out
//! by day and by night, also with the key kept down, everything written read, and everyone where
//! they should be. The other doors of the town stay shut, each with its sign.

mod player;

use code2quest::app::town::Prompt;
use code2quest::app::{App, Mode, demo};
use code2quest::content::MapKind;
use code2quest::game::GameTime;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use player::*;

type Cell = (i32, i32);

/// The house, its door in the town and the rug one comes in on.
const HOUSES: [(&str, Cell, Cell); 3] = [
    ("reedholm_inn", (29, 16), (7, 8)),
    ("aldous_house", (31, 33), (5, 7)),
    ("tobb_house", (14, 33), (4, 7)),
];

/// The doors that are still shut.
const SHUT: [Cell; 12] = [
    (23, 2),
    (30, 3),
    (38, 4),
    (15, 6),
    (3, 9),
    (14, 12),
    (3, 16),
    (19, 24),
    (43, 31),
    (38, 40),
    (52, 40),
    (11, 41),
];

/// In front of a door of the town at this hour, with the princess already met.
fn before(dir: &TempDir, door: Cell, hour: u64) -> App {
    let mut app = landed(dir);
    app.messages();
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert("met_ysmay".into());
    g.flags.insert("ysmay_stranger".into());
    g.time = GameTime(hour * 60);
    app.warp("reedholm", door.0, door.1 + 1);
    settle(&mut app);
    app.session.as_mut().unwrap().banner = None;
    app
}

fn key(app: &mut App, c: char, kind: KeyEventKind) {
    app.key(KeyEvent::new_with_kind(
        KeyCode::Char(c),
        KeyModifiers::NONE,
        kind,
    ));
}

/// What is said when the party reads the thing at `t`, whole.
fn read(app: &mut App, t: Cell) -> String {
    face_and_use(app, t);
    assert_eq!(top(app), "talk", "{} {t:?} says nothing", map_id(app));
    settle_reading(app, true)
}

/// The words with the spaces and line breaks of the box left out.
fn plain(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn each_house_is_entered_on_its_rug_and_left_back_to_its_door() {
    for (house, door, rug) in HOUSES {
        for hour in [12, 23] {
            let dir = TempDir::new(&format!("house-{house}-{hour}"));
            let mut app = before(&dir, door, hour);
            let def = &app.ctx.content.map(house).def;
            assert_eq!(def.kind, MapKind::Interior);
            assert_eq!(def.place.as_deref(), Some("reedholm"));
            let town = app.ctx.content.map("reedholm").def.music.clone();
            assert_eq!(def.music, town);

            app.press(Act::Up);
            ticks(&mut app, 40);
            settle(&mut app);
            assert_eq!((map_id(&app), pos(&app)), (house, rug), "{hour}h");
            app.press(Act::Down);
            ticks(&mut app, 40);
            settle(&mut app);
            let out = (door.0, door.1 + 1);
            assert_eq!((map_id(&app), pos(&app)), ("reedholm", out), "{hour}h");
        }
    }
}

/// With Mira along too: at the inn she speaks as the party comes in, with the key still down.
#[test]
fn a_key_kept_down_goes_in_or_out_once() {
    for (house, door, rug) in HOUSES {
        for (hour, mira) in [(12, false), (23, false), (12, true), (23, true)] {
            let dir = TempDir::new(&format!("house-held-{house}-{hour}-{mira}"));
            let mut app = before(&dir, door, hour);
            if mira {
                join(&mut app);
            }
            // From further down, so that the door is walked into with the key already down.
            let from = (door.0, door.1 + 2);
            assert!(walk_to(&mut app, &[from]), "{house}: no way to {from:?}");
            settle(&mut app);
            for (c, to) in [('w', house), ('s', "reedholm")] {
                if c == 's' {
                    assert!(walk_to(&mut app, &[rug]));
                }
                let was = map_id(&app).to_string();
                key(&mut app, c, KeyEventKind::Press);
                let mut went = vec![was];
                for _ in 0..200 {
                    app.tick();
                    let now = map_id(&app).to_string();
                    if went.last() != Some(&now) {
                        went.push(now);
                    }
                }
                let speaks = mira && to == "reedholm_inn";
                assert_eq!(top(&app) == "talk", speaks, "{house} {hour}h");
                if speaks {
                    stays_until_the_key_is_let_go(&mut app, "burnt the garlic");
                    assert_eq!(pos(&app), rug);
                }
                key(&mut app, c, KeyEventKind::Release);
                settle(&mut app);
                assert_eq!(went.len(), 2, "{house} {hour}h: {went:?}");
                assert_eq!(went[1], to);
            }
        }
    }
}

/// Into the town from the Vale with the key down, and Mira about to speak of the lake.
#[test]
fn a_key_kept_down_into_the_town_waits_for_what_mira_says() {
    let dir = TempDir::new("town-held");
    let mut app = landed(&dir);
    join(&mut app);
    let warps = &app.ctx.content.map("vale").def.warps;
    let way = warps.iter().find(|w| w.to == "reedholm").expect("the road");
    let (x, y) = way.at;
    app.warp("vale", x, y + 1);
    settle(&mut app);
    app.session.as_mut().unwrap().g.repel_steps = 1000;
    assert!(!flag(&app, "trigger:reedholm:lake_first"));
    key(&mut app, 'w', KeyEventKind::Press);
    let mut went = vec![map_id(&app).to_string()];
    for _ in 0..200 {
        app.tick();
        let now = map_id(&app).to_string();
        if went.last() != Some(&now) {
            went.push(now);
        }
    }
    assert_eq!(went, ["vale", "reedholm"]);
    assert!(flag(&app, "trigger:reedholm:lake_first"));
    stays_until_the_key_is_let_go(&mut app, "a sea that has learned to keep still");
    assert_eq!(pos(&app), (1, 44));
    // Let go and pressed again, it walks.
    key(&mut app, 'w', KeyEventKind::Release);
    key(&mut app, 'd', KeyEventKind::Press);
    ticks(&mut app, 12);
    key(&mut app, 'd', KeyEventKind::Release);
    assert_ne!(pos(&app), (1, 44));
}

/// Mira joins the party, with nothing left to tell of it.
fn join(app: &mut App) {
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(&["recruit:mira".to_string()], &content);
    toughen(app);
    app.messages();
}

/// Someone speaks with a direction still held down: it is read whole, and the party stands where
/// it stood after it, on the same map, saying nothing more.
fn stays_until_the_key_is_let_go(app: &mut App, words: &str) {
    assert_eq!(top(app), "talk", "{words}");
    let was = (map_id(app).to_string(), pos(app));
    let said = plain(&settle_reading(app, true));
    assert!(said.contains(words), "{said}");
    for _ in 0..60 {
        app.tick();
        assert_eq!((map_id(app).to_string(), pos(app)), was, "{words}");
        assert_eq!(top(app), "explore", "{words}");
    }
}

#[test]
fn the_door_with_the_drawing_is_read_and_still_walked_into() {
    let dir = TempDir::new("house-drawing");
    let door = (31, 33);
    let mut app = before(&dir, door, 12);
    app.session.as_mut().unwrap().g.facing = Dir::Up;
    app.press(Act::Confirm);
    ticks(&mut app, 2);
    let said = plain(&settle_reading(&mut app, true));
    assert!(said.contains("A child's drawing of the statue"), "{said}");
    assert!(!said.contains("shut"), "{said}");
    enter(&mut app, "aldous_house");
}

#[test]
fn everything_written_in_the_three_houses_can_be_read() {
    let mut count = 0;
    for (house, _, rug) in HOUSES {
        let dir = TempDir::new(&format!("house-read-{house}"));
        let mut app = before(&dir, (29, 16), 12);
        app.warp(house, rug.0, rug.1);
        let signs = app.ctx.content.map(house).def.signs.clone();
        for sign in signs {
            let said = plain(&read(&mut app, sign.at));
            let want: String = sign.text[0].chars().take(20).collect();
            assert!(said.contains(&want), "{house} {:?}: {said}", sign.at);
            count += 1;
        }
    }
    assert_eq!(count, 9);
}

#[test]
fn hollis_keeps_the_bar_at_any_hour_and_the_party_wakes_by_the_door() {
    for hour in [6, 12, 19, 23] {
        let dir = TempDir::new(&format!("house-hollis-{hour}"));
        let mut app = before(&dir, (29, 16), hour);
        let here = |app: &App| {
            let s = app.session.as_ref().unwrap();
            let n = s.field.npcs.iter().find(|n| n.npc == "hollis");
            n.map(|n| (n.x, n.y))
        };
        assert_eq!(here(&app), None, "{hour}h: not out in the square");
        enter(&mut app, "reedholm_inn");
        assert_eq!(here(&app), Some((3, 2)), "{hour}h");
        // Across the bar, the first answer: a bed.
        app.session.as_mut().unwrap().g.gold = 100;
        talk_to(&mut app, "hollis");
        let g = &app.session.as_ref().unwrap().g;
        assert_eq!(g.gold, 85, "{hour}h: a bed is fifteen gold");
        assert_eq!(g.last_inn, ("reedholm_inn".to_string(), 9, 7));
        assert_eq!((map_id(&app), pos(&app)), ("reedholm_inn", (9, 7)));
    }
}

/// In the Heron's Rest with Mira, across the bar from Hollis, and the price of a bed asked.
fn at_the_bar(dir: &TempDir, gold: u32) -> App {
    let mut app = before(dir, (29, 16), 20);
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(&["recruit:mira".to_string()], &content);
    g.gold = gold;
    app.messages();
    enter(&mut app, "reedholm_inn");
    settle(&mut app);
    assert!(walk_to(&mut app, &[(3, 4)]));
    let prompt = Prompt::inn(&app, 15);
    app.stack.push(Mode::Prompt(prompt));
    app
}

#[test]
fn a_paid_night_wakes_everyone_by_the_door_out_of_black() {
    // With Mira on her feet, and with Mira in her coffin when the night begins.
    for fallen in [false, true] {
        let dir = TempDir::new(&format!("house-wake-{fallen}"));
        let mut app = at_the_bar(&dir, 100);
        if fallen {
            let g = &mut app.session.as_mut().unwrap().g;
            g.member_mut("mira").unwrap().hp = 0;
            assert!(g.down("mira"));
        }
        app.press(Act::Confirm);
        assert_eq!(pos(&app), (9, 7));
        assert!(app.darkness().is_some(), "out of black");
        let s = app.session.as_ref().unwrap();
        assert_eq!((s.g.gold, s.g.time.hour()), (85, 6));
        let line: Vec<Cell> = s.line.iter().map(|f| f.at).collect();
        assert_eq!(line, [(9, 7)], "Mira is there too");
        settle(&mut app);
        assert!(walk_to(&mut app, &[(7, 7)]), "and on they go");
    }
}

#[test]
fn a_party_short_of_gold_stays_where_it_is() {
    let dir = TempDir::new("house-short");
    let mut app = at_the_bar(&dir, 14);
    let was = app.session.as_ref().unwrap().g.last_inn.clone();
    app.press(Act::Confirm);
    assert_eq!(pos(&app), (3, 4));
    assert!(app.darkness().is_none());
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!((g.gold, g.time.hour()), (14, 20));
    assert_eq!(g.last_inn, was);
}

#[test]
fn hollis_still_gives_tobbs_pie() {
    let dir = TempDir::new("house-pie");
    let mut app = before(&dir, (29, 16), 12);
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert("tobb_pie_asked".into());
    enter(&mut app, "reedholm_inn");
    talk_to(&mut app, "hollis");
    assert!(flag(&app, "tobb_pie"));
}

#[test]
fn aldous_and_the_children_sleep_at_home_and_are_out_by_day() {
    let family = [("aldous", (6, 2)), ("nib", (8, 2)), ("ree", (10, 2))];
    for (hour, night) in [(12, false), (23, true)] {
        let dir = TempDir::new(&format!("house-family-{hour}"));
        let mut app = before(&dir, (31, 33), hour);
        for (id, _) in family {
            let s = app.session.as_ref().unwrap();
            let out = s.field.npcs.iter().any(|n| n.npc == id);
            assert_eq!(out, !night, "{hour}h: {id} in the town");
        }
        enter(&mut app, "aldous_house");
        let s = app.session.as_ref().unwrap();
        let home: Vec<_> = s.field.npcs.iter().filter(|n| n.asleep).collect();
        assert_eq!(home.len(), if night { 3 } else { 0 }, "{hour}h");
        if !night {
            assert!(s.field.npcs.is_empty(), "the house is empty by day");
            continue;
        }
        for (id, at) in family {
            let n = home.iter().find(|n| n.npc == id).expect(id);
            assert_eq!((n.x, n.y), at, "{id}");
        }
        for (_, at) in family {
            let said = plain(&read(&mut app, at));
            assert!(said.contains("is fast asleep."), "{said}");
        }
    }
}

#[test]
fn the_other_doors_stay_shut_with_their_signs() {
    let dir = TempDir::new("house-shut");
    let mut app = before(&dir, (29, 16), 12);
    let c = app.ctx.content.clone();
    let m = c.map("reedholm");
    for (house, door, _) in HOUSES {
        let to: Vec<_> = m.def.warps.iter().filter(|w| w.at == door).collect();
        assert!(to.len() == 1 && to[0].to == house, "{house}");
        assert!(c.walk_at(|x, y| m.tile_at(x, y), door.0, door.1));
    }
    for door in SHUT {
        assert!(!c.walk_at(|x, y| m.tile_at(x, y), door.0, door.1));
        assert!(m.def.warps.iter().all(|w| w.at != door), "{door:?}");
        let sign = m.def.signs.iter().find(|s| s.at == door);
        let sign = sign.unwrap_or_else(|| panic!("{door:?} has its sign"));
        app.warp("reedholm", door.0, door.1 + 1);
        settle(&mut app);
        app.session.as_mut().unwrap().banner = None;
        app.session.as_mut().unwrap().g.facing = Dir::Up;
        app.press(Act::Confirm);
        ticks(&mut app, 200);
        let want: String = sign.text[0].chars().take(20).collect();
        let said = plain(&demo::said(&app));
        assert!(said.contains(&want), "{door:?}: {said}");
        settle(&mut app);
    }
}

#[test]
fn the_windows_go_dark_at_night() {
    for (house, _, rug) in HOUSES {
        let dir = TempDir::new(&format!("house-windows-{house}"));
        let mut app = before(&dir, (29, 16), 12);
        let mut looks = Vec::new();
        for hour in [12, 23] {
            app.warp("reedholm", 29, 17);
            app.session.as_mut().unwrap().g.time = GameTime(hour * 60);
            app.warp(house, rug.0, rug.1);
            let f = &app.session.as_ref().unwrap().field;
            let row = (0..f.width).filter_map(|x| f.tile(x, 1));
            let row = row.map(|t| app.ctx.content.tile(t).id.clone());
            looks.push(row.filter(|t| t.starts_with("window")).collect::<Vec<_>>());
        }
        assert!(!looks[0].is_empty(), "{house}");
        let dark: Vec<_> = looks[0].iter().map(|w| format!("{w}_night")).collect();
        assert_eq!(looks[1], dark, "{house}");
    }
}
