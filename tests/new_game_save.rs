//! A new game takes the place of the autosave only once it really begins, with the hero on
//! the map. All through its opening nothing is written, whatever asks for it, so whoever goes
//! back to the title or closes the game finds the one from before.

use code2quest::app::title::Title;
use code2quest::app::{App, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::GameState;
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::persistence::{SlotInfo, Store};
use code2quest::render::Art;
use std::path::PathBuf;

/// The name, the look, the class, the origin, the points and the summary.
const STEPS: usize = 6;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("c2q-new-game-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        TempDir(p)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn settings() -> Settings {
    Settings {
        effects: false,
        language: "en".into(),
        ..Settings::default()
    }
}

/// The game just opened, on the title.
fn boot(dir: &TempDir) -> App {
    let mut ctx = Ctx::boot(Some(dir.0.clone())).expect("content loads");
    ctx.set_settings(settings());
    titled(ctx)
}

/// The same with an opening that does not ask for the hero: New Game starts with the
/// creator's screens on their own.
fn boot_unasked(dir: &TempDir) -> App {
    let files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/scenes/prologue.toml" {
                t.replace("\"create:", "\"set:asked_")
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .collect();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    let content = Content::load(&a, &art).expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut ctx = Ctx::new(art, content, settings(), keys);
    ctx.store = Some(Store::open(&dir.0).unwrap());
    titled(ctx)
}

fn titled(ctx: Ctx) -> App {
    let mut app = App::new(ctx);
    tick(&mut app, 3);
    assert!(on_title(&app));
    app
}

/// A game played for a while, in the autosave alone.
fn played(dir: &TempDir) {
    let mut app = boot(dir);
    let mut g = demo::demo_game(&app.ctx);
    g.party[0].name = "Odda".into();
    let store = app.ctx.store.as_mut().unwrap();
    store.save(0, &g, "Thornwick").unwrap();
}

fn tick(app: &mut App, n: usize) {
    for _ in 0..n {
        app.tick();
    }
}

fn press_key(app: &mut App, code: KeyCode) {
    app.key(KeyEvent::from(code));
    app.tick();
}

fn on_title(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Title(_)))
}

fn creating(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Create(_)))
}

/// Everything in the autosave: the game, and its line in the list of saves.
fn slot0(app: &App) -> Option<(GameState, SlotInfo)> {
    let store = app.ctx.store.as_ref().unwrap();
    let info = store.list().unwrap().into_iter().find(|i| i.slot == 0);
    store.load(0).unwrap().zip(info)
}

/// New Game on the title.
fn new_game(app: &mut App) {
    // With a save the cursor starts on Continue, under it.
    if Title::entries(app).contains(&"Continue") {
        app.press(Act::Up);
    }
    app.press(Act::Confirm);
    tick(app, 3);
    assert!(!on_title(app));
}

/// Through the frames of the opening to the next time it asks for the hero.
fn read_on(app: &mut App) {
    for _ in 0..200 {
        if creating(app) {
            return;
        }
        app.press(Act::Confirm);
        tick(app, 3);
    }
    panic!("the opening never asked for the hero");
}

/// This screen is done: on to the next.
fn confirm(app: &mut App) {
    press_key(app, KeyCode::Enter);
    read_on(app);
}

/// Everything that can ask for a save.
fn ask_to_save(app: &mut App) {
    app.save_on_leave();
    app.autosave(false);
    app.autosave(true);
    app.save_and_quit();
}

/// Back from the `step`th screen to the title.
fn back_to_title(app: &mut App, step: usize) {
    for _ in 0..=step {
        press_key(app, KeyCode::Esc);
    }
    // "Go back to the title screen?": Yes is over No.
    app.press(Act::Up);
    press_key(app, KeyCode::Enter);
    tick(app, 3);
    assert!(on_title(app), "from screen {step}");
}

#[test]
fn leaving_the_making_of_the_hero_keeps_the_game_from_before() {
    let dir = TempDir::new("kept");
    played(&dir);
    let was = slot0(&boot(&dir));
    assert!(was.is_some());
    for step in 0..STEPS {
        let mut app = boot(&dir);
        new_game(&mut app);
        ask_to_save(&mut app);
        assert!(slot0(&app) == was, "before the name");
        read_on(&mut app);
        for _ in 0..step {
            confirm(&mut app);
            ask_to_save(&mut app);
        }
        ask_to_save(&mut app);
        assert!(slot0(&app) == was, "on screen {step}");
        back_to_title(&mut app, step);
        assert!(slot0(&app) == was, "back from screen {step}");

        // Continue is under the cursor, and it is that game.
        assert!(Title::entries(&app).contains(&"Continue"));
        app.press(Act::Confirm);
        let g = &app.session.as_ref().expect("a game to go on with").g;
        assert_eq!(g.hero().name, "Odda", "from screen {step}");
    }
}

/// Between two questions too, while the story goes on.
#[test]
fn closing_the_game_between_the_questions_keeps_the_game_from_before() {
    let dir = TempDir::new("between");
    played(&dir);
    let mut app = boot(&dir);
    let was = slot0(&app);
    new_game(&mut app);
    read_on(&mut app);
    for asked in ["name", "look"] {
        press_key(&mut app, KeyCode::Enter);
        assert!(!creating(&app), "the story goes on after the {asked}");
        ask_to_save(&mut app);
        assert!(slot0(&app) == was, "after the {asked}");
        read_on(&mut app);
    }
}

#[test]
fn without_a_save_there_is_still_nothing_to_continue() {
    let dir = TempDir::new("none");
    for step in 0..STEPS {
        let mut app = boot(&dir);
        assert!(!Title::entries(&app).contains(&"Continue"));
        new_game(&mut app);
        read_on(&mut app);
        for _ in 0..step {
            confirm(&mut app);
        }
        ask_to_save(&mut app);
        back_to_title(&mut app, step);
        assert!(app.ctx.store.as_ref().unwrap().list().unwrap().is_empty());
        assert!(!Title::entries(&app).contains(&"Continue"), "{step}");
    }
}

/// Type a name, take the second hair and the second class, up to the summary.
fn choose(app: &mut App) {
    for c in "Ilka".chars() {
        app.key(KeyEvent::from(KeyCode::Char(c)));
    }
    confirm(app);
    app.press(Act::Right);
    confirm(app);
    app.press(Act::Down);
    for _ in 0..3 {
        confirm(app);
    }
}

/// The hero of `g` is the one `choose` makes.
fn assert_chosen(g: &GameState, app: &App) {
    let content = &app.ctx.content;
    let look = content.look(|part| usize::from(part == "hair"));
    let hero = g.hero();
    assert_eq!(hero.name, "Ilka");
    assert_eq!(hero.class, content.classes[1].id);
    assert_eq!(hero.recolor, look);
}

/// The map is on screen, or the card on how to play that comes up over it.
fn on_the_map(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Explore | Mode::Card(_)))
}

/// "Yes, that's me.", and through what is left of the opening until the hero is on the map.
/// All the way the autosave stays `was`.
fn to_the_map(app: &mut App, was: &Option<(GameState, SlotInfo)>) {
    app.key(KeyEvent::from(KeyCode::Enter));
    for pages in 0..1000 {
        if on_the_map(app) {
            assert!(pages > 10, "the frames after the summary");
            return;
        }
        ask_to_save(app);
        assert!(slot0(app) == *was, "{pages} pages after the summary");
        app.press(Act::Confirm);
        if !on_the_map(app) {
            app.tick();
        }
    }
    panic!("the opening never ends");
}

#[test]
fn the_new_game_is_saved_as_soon_as_its_hero_is_on_the_map() {
    let dir = TempDir::new("made");
    played(&dir);
    let mut app = boot(&dir);
    let was = slot0(&app);
    new_game(&mut app);
    read_on(&mut app);
    choose(&mut app);
    to_the_map(&mut app, &was);
    // Nobody has asked yet, and no step has been taken.
    let (g, _) = slot0(&app).expect("saved");
    assert_chosen(&g, &app);
    let playing = &app.session.as_ref().unwrap().g;
    assert!(!g.runes.is_empty(), "with all the opening gives");
    assert_eq!(g.runes, playing.runes);

    // Closed there and opened again.
    drop(app);
    let mut app = boot(&dir);
    app.press(Act::Confirm);
    let g = &app.session.as_ref().expect("a game to go on with").g;
    assert_chosen(g, &app);
    // From here on it is saved as ever, over a scene too.
    tick(&mut app, 3);
    app.show_lines(vec!["A word before you go.".into()]);
    app.session.as_mut().unwrap().g.gold = 77;
    app.save_and_quit();
    assert_eq!(slot0(&app).unwrap().0.gold, 77);
}

/// Closed during the frames after the summary, the game from before is still there.
#[test]
fn closing_the_game_after_the_summary_keeps_the_game_from_before() {
    let dir = TempDir::new("after");
    played(&dir);
    let mut app = boot(&dir);
    let was = slot0(&app);
    new_game(&mut app);
    read_on(&mut app);
    choose(&mut app);
    press_key(&mut app, KeyCode::Enter);
    app.press(Act::Confirm);
    assert!(!creating(&app) && !on_the_map(&app));
    app.save_and_quit();
    drop(app);
    let mut app = boot(&dir);
    assert!(slot0(&app) == was);
    app.press(Act::Confirm);
    let g = &app.session.as_ref().expect("a game to go on with").g;
    assert_eq!(g.hero().name, "Odda");
}

/// A scene can keep the game from before it, to be saved in its place. One kept before the
/// hero was made never takes the autosave.
#[test]
fn a_game_kept_before_the_hero_was_made_is_never_saved() {
    let dir = TempDir::new("scene");
    let mut app = boot(&dir);
    new_game(&mut app);
    read_on(&mut app);
    let s = app.session.as_mut().unwrap();
    let mut before = s.g.clone();
    before.flags.insert("zz_before".into());
    s.scene_save = Some(before);
    choose(&mut app);
    to_the_map(&mut app, &None);
    app.autosave(true);
    let (g, _) = slot0(&app).expect("saved");
    assert_chosen(&g, &app);
    assert!(!g.flags.contains("zz_before"));
}

/// The same screens on their own, for a story that does not ask.
#[test]
fn the_screens_on_their_own_keep_the_game_from_before_too() {
    let dir = TempDir::new("alone");
    played(&dir);
    let was = slot0(&boot(&dir));
    for step in 0..STEPS {
        let mut app = boot_unasked(&dir);
        new_game(&mut app);
        assert!(creating(&app) && app.session.is_none());
        for _ in 0..step {
            confirm(&mut app);
        }
        ask_to_save(&mut app);
        back_to_title(&mut app, step);
        assert!(slot0(&app) == was, "screen {step}");
        app.press(Act::Confirm);
        let g = &app.session.as_ref().expect("a game to go on with").g;
        assert_eq!(g.hero().name, "Odda");
    }
    let mut app = boot_unasked(&dir);
    new_game(&mut app);
    choose(&mut app);
    to_the_map(&mut app, &was);
    let (g, _) = slot0(&app).expect("saved");
    assert_chosen(&g, &app);
}
