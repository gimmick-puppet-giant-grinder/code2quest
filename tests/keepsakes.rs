//! What the hero carries away from the island, the cap Mum was sewing and Grandpa's compass,
//! and the rhyme that Twinda half remembers.

mod player;

use code2quest::app::{App, demo};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use player::*;

/// The morning after, on the way out of the house: the three lie in the kitchen and the hero
/// has made up his mind to go.
fn on_the_way_out(dir: &TempDir) -> App {
    let mut app = new_game(dir);
    let mut g = app.session.as_ref().unwrap().g.clone();
    g.map = "lighthouse".into();
    (g.x, g.y) = (7, 8);
    g.flags = [
        "clock_still",
        "bedtime",
        "massacre",
        "saw_family",
        "door_seen",
        "grandpa_clothes",
        "take_boat",
    ]
    .map(String::from)
    .into();
    let store = app.ctx.store.as_mut().unwrap();
    store.save(1, &g, "Saltmere").unwrap();
    let mut app = reopen(app, dir, 1);
    app.session.as_mut().unwrap().banner = None;
    app
}

/// What is drawn where Grandpa's compass hangs in the kitchen.
fn on_the_wall(app: &App) -> &str {
    let tile = app.session.as_ref().unwrap().field.tile(11, 6).unwrap();
    &app.ctx.content.tile(tile).id
}

/// How many of the cap and of the compass the party has.
fn keepsakes(app: &App) -> (u32, u32) {
    let g = &app.session.as_ref().unwrap().g;
    (g.count("lighthouse_cap"), g.count("grandpa_compass"))
}

#[test]
fn the_hero_leaves_with_one_cap_and_one_compass_whether_or_not_he_goes_to_mum() {
    for visits in 0..=2 {
        let dir = TempDir::new(&format!("keepsakes-{visits}"));
        let mut app = on_the_way_out(&dir);
        assert_eq!(keepsakes(&app), (0, 0), "{visits} visits: nothing yet");
        for n in 0..visits {
            face_and_use(&mut app, (3, 3));
            let said = settle_reading(&mut app, true);
            assert_eq!(said.contains("the surprise"), n == 0, "visit {n}: {said}");
            assert_eq!(keepsakes(&app), (1, 0), "visit {n}: the cap, once");
        }
        // Beside the way out: walking there would already set the goodbye off.
        app.warp("lighthouse", 7, 8);
        settle(&mut app);
        app.session.as_mut().unwrap().banner = None;
        assert_eq!(
            on_the_wall(&app),
            "compass_wall_still",
            "{visits} visits: not taken yet"
        );
        app.press(Act::Left);
        ticks(&mut app, 8);
        let said = settle_reading(&mut app, true);
        assert!(flag(&app, "farewell"), "{visits} visits: {said}");
        assert_eq!(
            said.contains("Mum is holding"),
            visits == 0,
            "{visits} visits: {said}"
        );
        assert!(said.contains("points east"), "{visits} visits: {said}");
        assert_eq!(keepsakes(&app), (1, 1), "{visits} visits: one of each");
        assert_eq!(
            on_the_wall(&app),
            "floor_wood",
            "{visits} visits: off the wall"
        );
    }
}

/// She sings to the basket of wood across the room, not to the hero below her.
#[test]
fn twinda_sings_to_the_basket_of_wood() {
    let dir = TempDir::new("basket");
    let mut app = landed(&dir);
    app.warp("hesper_house", 2, 4);
    settle(&mut app);
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    for f in ["twinda_prima_1", "twinda_prima_2"] {
        s.g.flags.insert(f.into());
    }
    face_and_use(&mut app, (2, 3));
    let mut sung = 0;
    for n in 0..600 {
        if n > 0 && top(&app) == "explore" {
            break;
        }
        if demo::said(&app).contains("IGNIS") {
            sung += 1;
            let npcs = &app.session.as_ref().unwrap().field.npcs;
            let twinda = npcs.iter().find(|n| n.npc == "twinda").unwrap();
            assert_eq!(twinda.facing, Dir::Right, "frame {n}");
        }
        if n % 4 == 0 {
            app.press(Act::Confirm);
        }
        app.tick();
    }
    assert!(sung > 0, "the rhyme is sung");
}

/// Twinda greets, then talks, then sings the rhyme the hero ends for her. She sings it once.
#[test]
fn twinda_sings_the_rhyme_once_and_the_hero_ends_it() {
    let dir = TempDir::new("rhyme");
    let mut app = landed(&dir);
    app.warp("hesper_house", 3, 4);
    settle(&mut app);
    app.session.as_mut().unwrap().banner = None;
    for n in 1..=5 {
        face_and_use(&mut app, (2, 3));
        let said = settle_reading(&mut app, true);
        assert_eq!(
            said.contains("And wants to start again."),
            n == 3,
            "talk {n}: {said}"
        );
        assert_eq!(flag(&app, "twinda_prima_song"), n >= 3, "talk {n}");
    }
}

/// The good ladle and the shirt with a hole at the elbow are gone from the island's story.
#[test]
fn the_island_no_longer_speaks_of_the_ladle_or_the_torn_shirt() {
    let assets = code2quest::assets::Assets::embedded();
    for file in [
        "npcs/saltmere.toml",
        "scenes/prologue.toml",
        "scenes/island.toml",
    ] {
        for dir in ["data", "data/lang/it"] {
            let path = format!("{dir}/{file}");
            let text = assets.get(&path).expect("the file is there").to_lowercase();
            for gone in ["ladle", "mestolo", "elbow", "gomito", "camicia bucata"] {
                assert!(!text.contains(gone), "{path} still says {gone}");
            }
        }
    }
    // The light has one name in Italian.
    for (path, text) in assets.under("data/lang/it/", ".toml") {
        assert!(!text.to_lowercase().contains("fascio"), "{path}");
    }
}
