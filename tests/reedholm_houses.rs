//! The fifteen houses of Reedholm. In and out by day and by night, also with the key kept down,
//! everything written read, and everyone where they should be, at home and on the way there. What
//! a shut door does is asked of a copy of the town in `shut_doors.rs`.

mod player;

use code2quest::app::town::Prompt;
use code2quest::app::{App, Mode};
use code2quest::content::MapKind;
use code2quest::field::Field;
use code2quest::game::GameTime;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::rng::Rng;
use player::*;
use std::collections::BTreeSet;

type Cell = (i32, i32);

/// The house, its door in the town and the rug one comes in on.
const HOUSES: [(&str, Cell, Cell); 15] = [
    ("reedholm_inn", (29, 16), (7, 8)),
    ("aldous_house", (31, 33), (5, 7)),
    ("tobb_house", (14, 33), (4, 7)),
    ("odo_house", (23, 2), (3, 6)),
    ("net_house", (30, 3), (5, 6)),
    ("rinna_house", (38, 4), (3, 6)),
    ("corla_house", (15, 6), (4, 6)),
    ("gerd_house", (3, 9), (4, 6)),
    ("lise_house", (14, 12), (4, 6)),
    ("dagny_house", (3, 16), (4, 7)),
    ("wenna_house", (19, 24), (4, 6)),
    ("halde_house", (43, 31), (3, 6)),
    ("halvard_forge", (38, 40), (5, 6)),
    ("reedholm_boathouse", (52, 40), (6, 7)),
    ("field_house", (11, 41), (3, 6)),
];

/// Who works out in the town by day and sleeps at home: their house and their bed.
const OUT_BY_DAY: [(&str, &str, Cell); 11] = [
    ("aldous", "aldous_house", (6, 2)),
    ("nib", "aldous_house", (8, 2)),
    ("ree", "aldous_house", (10, 2)),
    ("odo", "odo_house", (1, 2)),
    ("rinna", "rinna_house", (1, 2)),
    ("corla", "corla_house", (7, 2)),
    ("lise", "lise_house", (7, 2)),
    ("dagny", "dagny_house", (3, 2)),
    ("wenna", "wenna_house", (8, 2)),
    ("halde", "halde_house", (1, 2)),
    ("halvard", "halvard_forge", (1, 2)),
];

/// Who is at home at any hour: where they stand by day and where they sleep.
const HOMEBODIES: [(&str, &str, Cell, Cell); 3] = [
    ("cradle_singer", "corla_house", (7, 4), (6, 2)),
    ("fish_smoker", "dagny_house", (6, 2), (1, 2)),
    ("field_keeper", "field_house", (3, 2), (6, 2)),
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

/// What is said when the party speaks to whoever sleeps at `t`, from beside the pillow or, past
/// the blanket, from the foot of the bed.
fn speak_to_sleeper(app: &mut App, t: Cell) -> String {
    let spots = spots_to_talk(app, t);
    let beside: Vec<Cell> = spots.iter().map(|(at, _)| *at).collect();
    assert!(walk_to(app, &beside), "{} {t:?}: no way", map_id(app));
    let here = pos(app);
    let (_, d) = spots.into_iter().find(|(at, _)| *at == here).unwrap();
    app.press(act_for(d));
    ticks(app, 2);
    app.press(Act::Confirm);
    ticks(app, 2);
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

/// The map of the town is the one of 0.1.3.2 but for its doors, so nobody is moved.
#[test]
fn a_game_saved_before_a_door_opens_there_and_goes_in() {
    for (house, door, rug) in HOUSES {
        for hour in [12, 23] {
            let dir = TempDir::new(&format!("house-saved-{house}-{hour}"));
            let mut app = before(&dir, door, hour);
            let g = app.session.as_ref().unwrap().g.clone();
            app.ctx.store.as_mut().unwrap().save(1, &g, "").unwrap();
            let mut app = reopen(app, &dir, 1);
            settle(&mut app);
            let step = (door.0, door.1 + 1);
            assert_eq!((map_id(&app), pos(&app)), ("reedholm", step), "{hour}h");
            enter(&mut app, house);
            assert_eq!((map_id(&app), pos(&app)), (house, rug), "{hour}h");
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
            // From further down where there is ground (the walk comes in from the side before
            // some houses on stilts), so that the door is walked into with the key already down.
            let from = [door.1 + 2, door.1 + 1].map(|y| (door.0, y));
            let s = app.session.as_ref().unwrap();
            let free = |at: &Cell| s.field.walkable(at.0, at.1, &app.ctx.content, &s.g);
            let from = from.into_iter().find(free).expect("ground by the door");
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
                    // The boathouse stands over the south gate, where the key would soon lead
                    // out of the town too: well away from its door is enough.
                    let gate = house == "reedholm_boathouse" && map_id(&app) == "reedholm";
                    if gate && pos(&app).1 > door.1 + 5 {
                        break;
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

/// The words of the things that change with the hour or with the story.
fn scene_words(scene: &str, hour: u64) -> &'static str {
    match (scene, hour) {
        ("odo_kettle", 12) => "It's been whistling for a while.",
        ("odo_kettle", _) => "It's still lukewarm.",
        ("wenna_hatch", _) => "Something is sloshing about down there.",
        ("keep_barge", _) => "The keep's barge.",
        other => panic!("no words for {other:?}"),
    }
}

#[test]
fn everything_written_in_the_houses_can_be_read_with_people_at_home() {
    for hour in [12, 23] {
        let mut count = 0;
        for (house, _, rug) in HOUSES {
            let dir = TempDir::new(&format!("house-read-{house}-{hour}"));
            let mut app = before(&dir, (29, 16), hour);
            let g = &mut app.session.as_mut().unwrap().g;
            g.flags.insert("reedholm_square_flooded".into());
            app.warp(house, rug.0, rug.1);
            let signs = app.ctx.content.map(house).def.signs.clone();
            for sign in signs {
                // Nothing read yet: furniture that has been says something else, on both halves.
                let g = &mut app.session.as_mut().unwrap().g;
                g.flags.retain(|f| !f.starts_with("touched:"));
                let said = plain(&read(&mut app, sign.at));
                let want: String = match &sign.scene {
                    Some(id) => scene_words(id, hour).into(),
                    None => sign.text[0].chars().take(20).collect(),
                };
                assert!(said.contains(&want), "{house} {:?}: {said}", sign.at);
                count += 1;
            }
        }
        assert_eq!(count, 55, "{hour}h");
    }
}

/// Every cell one gets to from `from`, a step at a time over the `open` ones.
fn reached(from: Cell, open: impl Fn(Cell) -> bool) -> BTreeSet<Cell> {
    let mut seen = BTreeSet::from([from]);
    let mut next = vec![from];
    while let Some((x, y)) = next.pop() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if open(n) && seen.insert(n) {
                next.push(n);
            }
        }
    }
    seen
}

#[test]
fn nobody_at_home_shuts_a_corner_off() {
    for (house, _, rug) in HOUSES {
        for hour in [12, 23] {
            let dir = TempDir::new(&format!("house-corner-{house}-{hour}"));
            let mut app = before(&dir, (29, 16), hour);
            app.warp(house, rug.0, rug.1);
            let s = app.session.as_ref().unwrap();
            let c = &app.ctx.content;
            let (w, h) = (s.field.width, s.field.height);
            let free = |at: Cell| s.field.walkable(at.0, at.1, c, &s.g);
            let floor = |at: Cell| c.walk_at(|x, y| s.field.tile(x, y), at.0, at.1);
            // With nobody at home, and with everyone in their place. Behind the bar of the inn
            // nobody gets either way.
            let (empty, lived_in) = (reached(rug, floor), reached(rug, free));
            let cells = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
            let lost: Vec<Cell> = cells
                .filter(|at| free(*at) && empty.contains(at) && !lived_in.contains(at))
                .collect();
            assert!(lost.is_empty(), "{house} {hour}h: {lost:?}");
        }
    }
}

#[test]
fn the_hatch_speaks_only_with_the_square_under_water() {
    let dir = TempDir::new("house-hatch");
    let mut app = before(&dir, (19, 24), 12);
    enter(&mut app, "wenna_house");
    face_and_use(&mut app, (2, 5));
    assert_eq!(top(&app), "explore", "nothing down there");
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert("reedholm_square_flooded".into());
    let said = plain(&read(&mut app, (2, 5)));
    assert!(said.contains("It's the pickles."), "{said}");
}

#[test]
fn the_barge_leaves_the_boathouse_when_corla_sends_it() {
    let dir = TempDir::new("house-barge");
    let mut app = before(&dir, (52, 40), 12);
    enter(&mut app, "reedholm_boathouse");
    let barge = (3..6).flat_map(|y| (8..11).map(move |x| (x, y)));
    let barge: Vec<Cell> = barge.collect();
    let floor = |app: &App| {
        let s = app.session.as_ref().unwrap();
        let free = |at: &&Cell| s.field.walkable(at.0, at.1, &app.ctx.content, &s.g);
        barge.iter().filter(free).count()
    };
    assert_eq!(floor(&app), 0, "it fills its place");
    let said = plain(&read(&mut app, (8, 5)));
    assert!(said.contains("The keep's barge."), "{said}");
    // Corla says yes out in the town, and one comes back.
    app.warp("reedholm", 52, 41);
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert("corla_boat".into());
    settle(&mut app);
    enter(&mut app, "reedholm_boathouse");
    assert_eq!(floor(&app), 9, "only the floor is left");
    assert!(walk_to(&mut app, &[(9, 4)]));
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
fn everyone_sleeps_at_home_and_is_out_or_up_by_day() {
    for (hour, night) in [(12, false), (23, true)] {
        let dir = TempDir::new(&format!("house-people-{hour}"));
        let mut app = before(&dir, (31, 33), hour);
        for (id, _, _) in OUT_BY_DAY {
            let s = app.session.as_ref().unwrap();
            let out = s.field.npcs.iter().any(|n| n.npc == id);
            assert_eq!(out, !night, "{hour}h: {id} in the town");
        }
        for (house, _, rug) in HOUSES {
            // Hollis has a test of his own, and Gerd spends the day at the keep.
            if house == "reedholm_inn" {
                continue;
            }
            let mut want: Vec<(&str, Cell, bool)> = Vec::new();
            for (id, _, bed) in OUT_BY_DAY.iter().filter(|p| night && p.1 == house) {
                want.push((*id, *bed, true));
            }
            if night && house == "gerd_house" {
                want.push(("gerd", (1, 2), true));
            }
            for (id, _, day, bed) in HOMEBODIES.iter().filter(|p| p.1 == house) {
                want.push((*id, if night { *bed } else { *day }, night));
            }
            app.warp(house, rug.0, rug.1);
            let s = app.session.as_ref().unwrap();
            let home = s.field.npcs.iter();
            let mut home: Vec<_> = home
                .map(|n| (n.npc.as_str(), (n.x, n.y), n.asleep))
                .collect();
            home.sort();
            want.sort();
            assert_eq!(home, want, "{house} {hour}h");
            for (id, at, asleep) in want {
                if asleep {
                    let said = plain(&speak_to_sleeper(&mut app, at));
                    assert!(said.contains("is fast asleep."), "{id}: {said}");
                } else {
                    talk_to(&mut app, id);
                }
            }
        }
    }
}

/// Whatever the lake does, everyone out in the town walks to their door in the evening, and is
/// back at their place in the morning.
#[test]
fn everyone_walks_home_in_the_evening_and_back_in_the_morning() {
    let lakes = [
        "",
        "lake_one_mark",
        "lake_kings_still",
        "reedholm_square_flooded",
    ];
    for lake in lakes {
        let dir = TempDir::new(&format!("house-evening-{lake}"));
        let app = before(&dir, (29, 16), 19);
        let c = app.ctx.content.clone();
        let mut g = app.session.as_ref().unwrap().g.clone();
        if !lake.is_empty() {
            g.flags.insert(lake.into());
        }
        let mut f = Field::enter("reedholm", &g, &c);
        let places = |f: &Field| -> Vec<(String, Cell)> {
            let at = |id| f.npcs.iter().find(|n| n.npc == id).map(|n| (n.x, n.y));
            let out = OUT_BY_DAY.iter();
            out.filter_map(|p| Some((p.0.to_string(), at(p.0)?)))
                .collect()
        };
        let day = places(&f);
        assert_eq!(day.len(), OUT_BY_DAY.len(), "{lake}");
        let mut rng = Rng::new(7);
        for hour in [20, 24 + 5] {
            let was = g.clone();
            g.time = GameTime(hour * 60);
            f.change_phase(&was, &g, &c);
            let on_foot = |f: &Field| {
                let n = f.npcs.iter().filter(|n| !n.route.is_empty());
                n.map(|n| n.npc.clone()).collect::<Vec<_>>()
            };
            let set_off = on_foot(&f);
            for (id, _, _) in OUT_BY_DAY {
                assert!(set_off.iter().any(|n| n == id), "{lake} {hour}h: {id}");
            }
            let mut frames = 0;
            while f.npcs.iter().any(|n| !n.route.is_empty() || n.leaving) {
                assert!(frames < 6000, "{lake} {hour}h: {:?}", on_foot(&f));
                f.tick_npcs(&mut rng, &[], &c);
                frames += 1;
            }
            let now = places(&f);
            if hour == 20 {
                assert!(now.is_empty(), "{lake}: still out: {now:?}");
            } else {
                // The children wander about from theirs.
                let still = |p: &&(String, Cell)| !["nib", "ree"].contains(&p.0.as_str());
                let (now, day) = (now.iter().filter(still), day.iter().filter(still));
                assert!(now.eq(day), "{lake}: not back");
            }
        }
    }
}

#[test]
fn every_door_of_the_town_leads_into_its_house() {
    let dir = TempDir::new("house-doors");
    let app = before(&dir, (29, 16), 12);
    let c = &app.ctx.content;
    let m = c.map("reedholm");
    for (house, door, rug) in HOUSES {
        let to: Vec<_> = m.def.warps.iter().filter(|w| w.at == door).collect();
        assert!(to.len() == 1 && to[0].to == house, "{house}");
        assert_eq!(to[0].pos, rug, "{house}");
        assert!(c.walk_at(|x, y| m.tile_at(x, y), door.0, door.1));
    }
    // Nothing says any more that a door is shut; only the drawing pinned to Aldous's is read.
    let doors: Vec<Cell> = HOUSES.iter().map(|h| h.1).collect();
    let signs = m.def.signs.iter().map(|s| s.at);
    let read: Vec<Cell> = signs.filter(|at| doors.contains(at)).collect();
    assert_eq!(read, [(31, 33)]);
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
