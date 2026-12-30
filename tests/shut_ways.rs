//! A way that is shut says so to whoever walks into it, not only to whoever stands before it
//! and presses Confirm: Grandpa's stair at the lighthouse, the barred doors, the stones across a
//! path, the water over a bridge. It says it once for each time the key goes down.
//!
//! What must stay silent, because it would tell of something still hidden, is asked here too.

use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::state::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::lang::Lang;
use code2quest::render::Art;

type Cell = (i32, i32);

/// A shut way: the map, where the hero stands, the way walked, and what is said in English and
/// in Italian.
struct Shut {
    map: &'static str,
    from: Cell,
    to: Dir,
    says: [&'static str; 2],
}

const GRANDPA: [&str; 2] = [
    "Grandpa's room. It's always been shut, and Gran keeps the key.",
    "La stanza del nonno. È sempre stata chiusa, e la chiave la tiene la nonna.",
];
const TENT: [&str; 2] = [
    "The tent flap is tied shut. Whatever is inside is not for sale.",
    "Il lembo della tenda è legato stretto. Quello che c'è dentro non è in vendita.",
];
const FORGE: [&str; 2] = [
    "The door behind the bay is barred. Grunk does his work out here, where the air moves.",
    "La porta dietro il portico è sbarrata. Grunk lavora qui fuori, dove gira l'aria.",
];
const RUBBLE: [&str; 2] = [
    "It's all caved in, there's no way through. You can feel a bit of air between the stones.",
    "È crollato tutto, di qui non si passa. Tra i sassi si sente un filo d'aria.",
];
const BOULDER: [&str; 2] = [
    "A boulder covered in moss. The path goes on beyond it.",
    "Un masso coperto di muschio. Il sentiero continua dall'altra parte.",
];
const BRIDGE: [&str; 2] = [
    "The water has covered the bridge. Only the posts stick out.",
    "L'acqua ha coperto il ponte. Spuntano soltanto i pali.",
];
const STEPS: [&str; 2] = [
    "The steps go on under the water.",
    "I gradini continuano sott'acqua.",
];
const BLACK_DOOR: [&str; 2] = [
    "The black door does not move.",
    "La porta nera non si muove.",
];

const fn shut(map: &'static str, from: Cell, to: Dir, says: [&'static str; 2]) -> Shut {
    Shut {
        map,
        from,
        to,
        says,
    }
}

const WAYS: [Shut; 14] = [
    shut("lighthouse_gran", (6, 2), Dir::Right, GRANDPA),
    shut("lighthouse_gran", (8, 3), Dir::Up, GRANDPA),
    shut("archive_gate", (8, 3), Dir::Up, BLACK_DOOR),
    shut("nomad_forest", (7, 4), Dir::Up, TENT),
    shut("nomad_mountain", (7, 4), Dir::Up, TENT),
    shut("nomad_plains", (7, 4), Dir::Up, TENT),
    shut("nomad_water", (8, 5), Dir::Up, TENT),
    shut("thornwick", (83, 31), Dir::Up, FORGE),
    shut("warren", (13, 20), Dir::Down, RUBBLE),
    shut("warren", (14, 21), Dir::Left, RUBBLE),
    shut("vale", (153, 130), Dir::Up, BOULDER),
    shut("vale", (66, 57), Dir::Up, BRIDGE),
    shut("reedholm", (18, 26), Dir::Down, STEPS),
    shut("reedholm", (19, 26), Dir::Down, STEPS),
];

fn game(lang: Lang) -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = Content::load_lang(&a, &art, lang).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects: false,
        language: if lang == Lang::En { "en" } else { "it" }.into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    demo::village(Ctx::new(art, content, settings, keys))
}

/// The hero standing at `at` on `map` with only `flags` set, no key down and no battle coming.
fn put(app: &mut App, map: &str, at: Cell, flags: &[&str]) {
    app.keys_lost();
    app.session.as_mut().unwrap().g.flags = flags.iter().map(|f| f.to_string()).collect();
    app.warp(map, at.0, at.1);
    let s = app.session.as_mut().unwrap();
    s.walk = None;
    s.queued = None;
    s.banner = None;
    (s.g.x, s.g.y) = at;
    s.g.encounter_meter = -1e9;
}

fn send(app: &mut App, d: Dir, kind: KeyEventKind) {
    let code = match d {
        Dir::Up => KeyCode::Up,
        Dir::Down => KeyCode::Down,
        Dir::Left => KeyCode::Left,
        Dir::Right => KeyCode::Right,
    };
    app.key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind));
}

fn pos(app: &App) -> Cell {
    let g = &app.session.as_ref().unwrap().g;
    (g.x, g.y)
}

/// Every line said in the next second, read through with Confirm.
fn heard(app: &mut App) -> Vec<String> {
    let mut lines = Vec::new();
    for _ in 0..30 {
        app.tick();
        for _ in 0..200 {
            if !matches!(app.stack.last(), Some(Mode::Talk(_))) {
                break;
            }
            let line = demo::said(app);
            if !line.is_empty() && lines.last() != Some(&line) {
                lines.push(line);
            }
            app.press(Act::Confirm);
            app.tick();
        }
        assert!(
            matches!(app.stack.last(), Some(Mode::Explore)),
            "the map has the player again"
        );
    }
    lines
}

/// What is said while a key is kept down for a second.
fn walk_into(app: &mut App, d: Dir) -> Vec<String> {
    send(app, d, KeyEventKind::Press);
    let lines = heard(app);
    send(app, d, KeyEventKind::Release);
    lines
}

#[test]
fn a_shut_way_says_so_once_to_whoever_walks_into_it() {
    for (i, lang) in [Lang::En, Lang::It].into_iter().enumerate() {
        let mut app = game(lang);
        for w in &WAYS {
            put(&mut app, w.map, w.from, &[]);
            let lines = walk_into(&mut app, w.to);
            assert_eq!(lines.join(" "), w.says[i], "{} {:?}", w.map, w.from);
        }
    }
}

#[test]
fn it_says_it_again_when_the_key_goes_down_again() {
    let mut app = game(Lang::En);
    put(&mut app, "warren", (13, 20), &[]);
    for _ in 0..3 {
        assert_eq!(walk_into(&mut app, Dir::Down), [RUBBLE[0]]);
        assert_eq!(pos(&app), (13, 20));
    }
    // Grandpa's stair has something else to say from the second time on.
    put(&mut app, "lighthouse_gran", (6, 2), &[]);
    assert_eq!(walk_into(&mut app, Dir::Right), [GRANDPA[0]]);
    for _ in 0..2 {
        assert_eq!(
            walk_into(&mut app, Dir::Right),
            ["Once I looked through the keyhole. You couldn't see anything."]
        );
    }
}

/// With another key down that leads somewhere, the hero goes there and nothing is said.
#[test]
fn it_says_nothing_to_whoever_walks_along_it() {
    let mut app = game(Lang::En);
    put(&mut app, "reedholm", (17, 26), &[]);
    send(&mut app, Dir::Right, KeyEventKind::Press);
    send(&mut app, Dir::Down, KeyEventKind::Press);
    let mut past = Vec::new();
    for _ in 0..60 {
        app.tick();
        assert!(matches!(app.stack.last(), Some(Mode::Explore)));
        past.push(pos(&app));
        if pos(&app) == (20, 26) {
            break;
        }
    }
    for at in [(18, 26), (19, 26), (20, 26)] {
        assert!(past.contains(&at), "along the top of the steps: {past:?}");
    }
}

/// Once the way is open it is walked, in silence.
#[test]
fn an_open_way_is_walked_without_a_word() {
    let mut app = game(Lang::En);
    for (map, from, to, flag) in [
        ("warren", (13, 20), Dir::Down, "ilka_freed"),
        ("vale", (153, 130), Dir::Up, "boulder_moved"),
        ("vale", (66, 57), Dir::Up, "thornwick_done"),
    ] {
        put(&mut app, map, from, &[flag]);
        assert!(walk_into(&mut app, to).is_empty(), "{map} {from:?}");
        assert_ne!(pos(&app), from, "{map}: the hero went on");
    }
    // The morning after, the stair takes the hero up once the others are found.
    put(
        &mut app,
        "lighthouse_gran",
        (6, 2),
        &["massacre", "saw_family"],
    );
    send(&mut app, Dir::Right, KeyEventKind::Press);
    for _ in 0..30 {
        app.tick();
    }
    assert_eq!(app.session.as_ref().unwrap().g.map, "lighthouse_attic");
}

/// The sea before the ebb hides the grotto, and the flood hides the beach: only water is seen
/// there, and a word would tell of the way under it.
#[test]
fn what_is_still_hidden_says_nothing() {
    let mut app = game(Lang::En);
    for (map, from, to) in [
        ("vale", (234, 144), Dir::Up),
        ("vale", (235, 146), Dir::Right),
        ("vale", (179, 98), Dir::Up),
    ] {
        put(&mut app, map, from, &[]);
        assert!(walk_into(&mut app, to).is_empty(), "{map} {from:?}");
        assert_eq!(pos(&app), from, "{map}: the water keeps the hero out");
    }
    let c = &app.ctx.content;
    assert!(
        c.map("coast").def.signs.iter().all(|s| s.at != (7, 9)),
        "nothing to read where the grotto will open"
    );
}
