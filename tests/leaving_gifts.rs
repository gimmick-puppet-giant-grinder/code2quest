//! The cap and the compass of who left home before the story handed them over: a game saved
//! after the farewell finds both in the bag when it is loaded, once each, and nothing says so.

use code2quest::app::{App, Ctx, Mode, Settings};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::{Character, GameState};
use code2quest::input::Keymap;
use code2quest::persistence::Store;
use code2quest::render::Art;

const GIFTS: [(&str, &str); 2] = [
    ("lighthouse_cap", "cap_taken"),
    ("grandpa_compass", "compass_taken"),
];

/// The game's own data, with the two things put in where it does not have them.
fn app() -> App {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    let mut extra = String::new();
    for (id, _) in GIFTS {
        let line = format!("id = \"{id}\"");
        let known = files
            .iter()
            .any(|(p, t)| p.starts_with("data/items/") && t.contains(&line));
        if !known {
            extra += &format!(
                "[[item]]\n{line}\nname = \"{id}\"\nkind = \"key\"\ndescription = \"A test.\"\n\n"
            );
        }
    }
    if !extra.is_empty() {
        files.push(("data/items/zz_gifts.toml".into(), extra));
    }
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, Settings::default(), keys))
}

fn game(app: &App, flags: &[&str]) -> GameState {
    let c = &app.ctx.content;
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.flags.extend(flags.iter().map(|f| f.to_string()));
    g
}

/// Load `g` as a slot does, and see that nothing opens over the map: what it is then.
fn loaded(app: &mut App, g: GameState) -> GameState {
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    for _ in 0..30 {
        app.tick();
    }
    assert_eq!(app.stack.len(), 1);
    assert!(matches!(app.stack[0], Mode::Explore));
    app.session.as_ref().unwrap().g.clone()
}

fn counts(g: &GameState) -> [u32; 2] {
    GIFTS.map(|(item, _)| g.count(item))
}

#[test]
fn a_game_past_the_farewell_gets_the_cap_and_the_compass_once() {
    let mut app = app();
    let g = game(&app, &["farewell"]);
    let log = g.messages.len();
    let g = loaded(&mut app, g);
    assert_eq!(counts(&g), [1, 1]);
    assert!(GIFTS.iter().all(|(_, taken)| g.flags.contains(*taken)));
    assert_eq!(g.messages.len(), log, "nothing says so: {:?}", g.messages);

    // Saved and loaded again, there is still one of each.
    let dir = std::env::temp_dir().join(format!("c2q-leaving-gifts-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut store = Store::open(&dir).unwrap();
    store.save(1, &g, "home").unwrap();
    let g = store.load(1).unwrap().expect("the slot is full");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(counts(&loaded(&mut app, g)), [1, 1]);
}

#[test]
fn whoever_has_one_of_them_gets_only_the_other() {
    let mut app = app();
    // The cap was taken, and then lost or given away: it does not come back.
    let g = game(&app, &["farewell", "cap_taken"]);
    assert_eq!(counts(&loaded(&mut app, g)), [0, 1]);
    let mut g = game(&app, &["farewell", "compass_taken"]);
    g.add_item("grandpa_compass", 1);
    assert_eq!(counts(&loaded(&mut app, g)), [1, 1]);
}

#[test]
fn before_the_farewell_nothing_comes() {
    let mut app = app();
    let g = game(&app, &[]);
    let g = loaded(&mut app, g);
    assert_eq!(counts(&g), [0, 0]);
    assert!(GIFTS.iter().all(|(_, taken)| !g.flags.contains(*taken)));
}
