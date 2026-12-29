//! The player's own keys and the first steps card, through the real interface: the controls
//! page of the settings, keys pressed on it, Apply, and the keys found again after a
//! restart (natively in `settings.toml`, online in the cassette).

use code2quest::app::controls::{Ask, Controls};
use code2quest::app::guide::{self, GUIDE_DUE, HOLD};
use code2quest::app::menu::{Menu, Page};
use code2quest::app::options::{Section, SettingsUi};
use code2quest::app::settings::{BATTLE_SPEEDS, TEXT_SPEEDS};
use code2quest::app::{App, Card, CardKind, Click, Ctx, Mode, Settings, demo, explore, title};
use code2quest::input::{Act, Keymap, MAX_KEYS};
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::persistence::cassette::Shelf;
use std::collections::BTreeMap;
use std::path::PathBuf;

struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> TempDir {
        let p = std::env::temp_dir().join(format!("c2q-{tag}-{}", std::process::id()));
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

fn boot(dir: &TempDir) -> App {
    App::new(Ctx::boot(Some(dir.0.clone())).expect("content loads"))
}

fn press(app: &mut App, code: KeyCode) {
    app.key(KeyEvent::new(code, KeyModifiers::NONE));
    app.tick();
}

/// The controls screen, opened over whatever is on screen.
fn open_controls(app: &mut App) {
    let s = SettingsUi::at(app, Section::Controls, true);
    app.stack.push(Mode::Settings(Box::new(s)));
    // From the sections to the first row.
    press(app, KeyCode::Down);
}

fn controls(app: &App) -> &Controls {
    match app.stack.last() {
        Some(Mode::Settings(s)) => s.controls(),
        _ => panic!("the settings are not on top"),
    }
}

/// Move the cursor from the first row to row `n` (the actions in `keybindings.toml` order,
/// then Reset and Apply).
fn down(app: &mut App, n: usize) {
    for _ in 0..n {
        press(app, KeyCode::Down);
    }
}

fn row(act: Act) -> usize {
    Act::all().position(|a| a == act).unwrap()
}

const RESET: usize = code2quest::input::ACTS;
const APPLY: usize = RESET + 1;

fn keys(k: &Keymap, act: Act) -> Vec<&str> {
    k.keys(act).iter().map(String::as_str).collect()
}

fn char_act(app: &App, c: char) -> Option<Act> {
    app.ctx
        .keys
        .action(&KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE))
}

fn guide_up(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Card(c)) if c.kind == CardKind::Guide)
}

/// Enter on every screen until `done`.
fn play_until(app: &mut App, done: impl Fn(&App) -> bool) {
    for _ in 0..4000 {
        if done(app) {
            return;
        }
        if !matches!(app.stack.last(), Some(Mode::Explore)) {
            app.key(KeyEvent::from(KeyCode::Enter));
        }
        for _ in 0..4 {
            app.tick();
        }
    }
    panic!("the game never got there");
}

/// Whether the hero is on the map with nothing over it.
fn free(app: &App) -> bool {
    let walking = app.session.as_ref().is_some_and(|s| s.walk.is_some());
    matches!(app.stack.last(), Some(Mode::Explore))
        && !walking
        && !app.closing()
        && app.queue.is_empty()
}

/// A new game from the title, through its whole opening, to the card.
fn new_game_to_guide(app: &mut App) {
    app.stack = vec![Mode::Title(title::Title::new(&app.ctx))];
    app.queue.clear();
    app.session = None;
    // With a save the cursor starts on Continue, under New Game.
    if app
        .ctx
        .store
        .as_ref()
        .is_some_and(|s| s.latest().ok().flatten().is_some())
    {
        app.press(Act::Up);
    }
    play_until(app, |app| guide_up(app) || free(app));
    assert!(guide_up(app), "no card before the hero can move");
    let below = &app.stack[app.stack.len() - 2];
    assert!(matches!(below, Mode::Explore), "over the map");
}

fn tick(app: &mut App, n: u64) {
    for _ in 0..n {
        app.tick();
    }
}

#[test]
fn how_to_play_comes_up_in_every_new_game() {
    let dir = TempDir::new("guide");
    let mut app = boot(&dir);
    for game in ["the first game", "the one right after"] {
        new_game_to_guide(&mut app);
        assert!(guide_up(&app), "{game}");
        tick(&mut app, HOLD);
        press(&mut app, KeyCode::Enter);
        assert!(free(&app), "{game}: closed, and the hero can go");
        tick(&mut app, 90);
        assert!(free(&app), "{game}: once is enough");
    }
    // After a restart too: the browser remembers nothing about it.
    let mut app = boot(&dir);
    new_game_to_guide(&mut app);
}

#[test]
fn a_key_already_down_does_not_close_how_to_play() {
    let dir = TempDir::new("guide-held");
    let mut app = boot(&dir);
    new_game_to_guide(&mut app);
    let enter = |app: &mut App, kind: KeyEventKind| {
        app.key(KeyEvent::new_with_kind(
            KeyCode::Enter,
            KeyModifiers::NONE,
            kind,
        ));
    };
    // Held from the last line of the opening, for much longer than the first half second.
    for _ in 0..40 {
        enter(&mut app, KeyEventKind::Repeat);
        tick(&mut app, 3);
    }
    assert!(guide_up(&app), "held");
    enter(&mut app, KeyEventKind::Release);
    assert!(guide_up(&app), "let go");
    enter(&mut app, KeyEventKind::Press);
    assert!(free(&app), "pressed anew");
}

#[test]
fn how_to_play_ignores_every_key_for_half_a_second() {
    let dir = TempDir::new("guide-hold");
    let mut app = boot(&dir);
    new_game_to_guide(&mut app);
    assert_eq!(HOLD, 15);
    let age = |app: &App| match app.stack.last() {
        Some(Mode::Card(c)) => c.age,
        _ => panic!("the card is gone"),
    };
    while age(&app) < HOLD {
        app.key(KeyEvent::from(KeyCode::Enter));
        app.key(KeyEvent::from(KeyCode::Esc));
        assert!(guide_up(&app), "at {}", age(&app));
        app.tick();
    }
    app.key(KeyEvent::from(KeyCode::Enter));
    assert!(free(&app));
}

/// Back to the title and on with the game saved last, as Continue does.
fn carry_on(app: &mut App) {
    app.stack = vec![Mode::Title(title::Title::new(&app.ctx))];
    app.queue.clear();
    app.session = None;
    app.press(Act::Confirm);
    assert!(app.session.is_some(), "a game to go on with");
}

/// Whether the card has been read is in the save: left before closing it, it is there again;
/// closed, or in a game saved before there was one, it is not.
#[test]
fn the_save_remembers_how_to_play() {
    let dir = TempDir::new("guide-save");
    let mut app = boot(&dir);
    new_game_to_guide(&mut app);
    app.autosave(true);
    carry_on(&mut app);
    tick(&mut app, 5);
    assert!(guide_up(&app), "not read yet");
    tick(&mut app, HOLD);
    press(&mut app, KeyCode::Enter);
    let g = &app.session.as_ref().unwrap().g;
    assert!(!g.flags.contains(GUIDE_DUE), "nothing of it stays behind");
    app.autosave(true);
    // From here on the save is what an older version wrote: without the entry.
    carry_on(&mut app);
    tick(&mut app, 60);
    assert!(free(&app), "read, or saved before there was a card");
}

/// The card's texts, checked to stand clear of each other.
fn card_words(app: &App, card: bool) -> Vec<String> {
    app.ctx.enter_lang();
    let p = guide::page(app, card);
    for (i, (r, w)) in p.words.iter().enumerate() {
        assert!(usize::from(r.right()) * 6 <= p.canvas.width, "{w}");
        assert!(usize::from(r.bottom()) * 12 <= p.canvas.height, "{w}");
        for (q, v) in &p.words[..i] {
            assert!(!r.intersects(*q), "{w:?} over {v:?}");
        }
    }
    p.words.into_iter().map(|(_, w)| w).collect()
}

#[test]
fn how_to_play_shows_the_players_keys() {
    let dir = TempDir::new("guide-keys");
    let mut app = boot(&dir);
    let has = |words: &[String], want: &[&str]| {
        for w in want {
            assert!(words.iter().any(|x| x == w), "{w} in {words:?}");
        }
    };
    let words = card_words(&app, true);
    has(
        &words,
        &["How to play", "Arrows or WASD", "Walk", "Enter", "Esc"],
    );
    has(
        &words,
        &["▴", "◂", "▾", "▸", "W", "A", "S", "D", "Enter: begin"],
    );
    let mut s = app.ctx.settings.clone();
    s.keys.insert("up".into(), vec!["up".into(), "q".into()]);
    s.keys.insert("confirm".into(), vec!["n".into()]);
    app.set_settings(s);
    let words = card_words(&app, true);
    has(&words, &["Arrows or QASD", "Q", "N", "N: begin"]);
    assert!(!words.iter().any(|w| w == "W" || w == "Enter"));
    let help = explore::help_card(&app);
    assert_eq!(help.lines[0].trim_end(), "Arrows or QASD  walk");
    // A card centres each line: the rows are as wide, so the columns stay lined up.
    let width = help.lines[0].chars().count();
    assert!(help.lines.iter().all(|l| l.chars().count() == width));
}

#[test]
fn how_to_play_is_large_and_whole_at_every_size() {
    for (lang, want) in [
        (
            "en",
            [
                "How to play",
                "Arrows or WASD",
                "Walk",
                "Talk, look, confirm",
                "Menu, go back",
                "Show or hide the panel",
                "Open or close the map",
                "You can change the keys in Settings, Controls.",
                "Enter: begin",
            ],
        ),
        (
            "it",
            [
                "Come si gioca",
                "Frecce o WASD",
                "Cammina",
                "Parla, guarda, conferma",
                "Menu, torna indietro",
                "Mostra o nascondi il pannello",
                "Apri o chiudi la mappa",
                "Puoi cambiare i tasti in Impostazioni, Comandi.",
                "Invio: comincia",
            ],
        ),
    ] {
        let mut ctx = Ctx::boot(None).expect("content loads");
        ctx.set_settings(Settings {
            language: lang.into(),
            ..Settings::default()
        });
        let mut app = App::new(ctx);
        let foot = if lang == "it" {
            ["Su e Giù: scegli", "Invio: conferma"]
        } else {
            ["Up and Down: choose", "Enter: confirm"]
        };
        let sizes = [(1280, 720), (1366, 640), (1920, 950), (800, 600)];
        for (w, h) in sizes {
            let (cols, rows, _) = code2quest::web::proto::grid_for(w, h, 100, 0);
            let text = demo::text(&demo::render(&app, cols, rows));
            let lines: Vec<&str> = text.lines().take(rows.into()).collect();
            let low = lines[lines.len() - 3..].join("\n");
            for f in foot {
                assert!(low.contains(f), "title {w}x{h}: {f} in {low:?}");
            }
        }
        let words = card_words(&app, true);
        for w in want {
            assert!(words.iter().any(|x| x == w), "{lang}: {w} in {words:?}");
        }
        app = demo::village(app.ctx);
        let card = Card::new(CardKind::Guide, "", Vec::new());
        app.stack.push(Mode::Card(card));
        for (w, h) in sizes {
            let (cols, rows, _) = code2quest::web::proto::grid_for(w, h, 100, 0);
            app.surface.take_layers();
            demo::render(&app, cols, rows);
            let r = app.surface.take_layers().last().expect("the card").area;
            let at = format!("{lang} {w}x{h}: {r:?} on {cols}x{rows}");
            assert!(r.right() <= cols && r.bottom() <= rows, "{at}");
            assert!(r.width * 2 >= cols && r.height * 2 >= rows, "large, {at}");
            assert!(r.x.abs_diff(cols - r.right()) <= 1, "in the middle, {at}");
            assert!(r.y.abs_diff(rows - r.bottom()) <= 1, "in the middle, {at}");
        }
    }
}

#[test]
fn keys_changed_and_applied_are_saved_and_come_back() {
    let dir = TempDir::new("remap");
    let mut app = boot(&dir);
    open_controls(&mut app);

    // Items: its only key, I, becomes U.
    down(&mut app, row(Act::Inventory));
    press(&mut app, KeyCode::Enter);
    assert!(controls(&app).listening());
    press(&mut app, KeyCode::Char('u'));
    assert!(!controls(&app).listening());
    assert_eq!(keys(controls(&app).draft(), Act::Inventory), ["u"]);
    assert!(controls(&app).changed(&app));
    // Nothing counts before Apply.
    assert_eq!(char_act(&app, 'i'), Some(Act::Inventory));
    assert_eq!(char_act(&app, 'u'), None);

    down(&mut app, APPLY - row(Act::Inventory));
    press(&mut app, KeyCode::Enter);
    assert_eq!(controls(&app).note(), Some("Keys saved."));
    assert!(!controls(&app).changed(&app));
    assert_eq!(char_act(&app, 'u'), Some(Act::Inventory));
    assert_eq!(char_act(&app, 'i'), None);
    let own = BTreeMap::from([("inventory".to_string(), vec!["u".to_string()])]);
    assert_eq!(app.ctx.settings.keys, own, "only the change is kept");

    // After a restart.
    let app = boot(&dir);
    assert_eq!(app.ctx.settings.keys, own);
    assert_eq!(char_act(&app, 'u'), Some(Act::Inventory));
    assert_eq!(char_act(&app, 'i'), None);
    assert_eq!(keys(&app.ctx.keys, Act::Map), ["m"], "the others as before");
}

#[test]
fn the_players_keys_travel_in_the_cassette() {
    let ctx = Ctx::boot(None).expect("content loads");
    let settings = Settings {
        keys: BTreeMap::from([
            ("inventory".to_string(), vec!["n".to_string()]),
            ("up".to_string(), vec!["up".to_string(), "q".to_string()]),
        ]),
        ..Settings::default()
    };
    let shelf = Shelf::default();
    let back = Shelf::read(&shelf.write(&settings), &ctx.content).unwrap();
    assert_eq!(
        Settings::default().merged(&back.settings.unwrap()),
        settings
    );
}

/// Settings written by an older version, with an entry the game no longer has.
#[test]
fn a_settings_file_with_a_removed_entry_still_loads() {
    let dir = TempDir::new("old-settings");
    std::fs::write(
        dir.0.join("settings.toml"),
        "text_speed = \"fast\"\ndays_away = 7\nguide_seen = true\nbattle_speed = \"slow\"\n",
    )
    .unwrap();
    let app = boot(&dir);
    assert_eq!(app.ctx.settings.text_speed, "fast");
    assert_eq!(app.ctx.settings.battle_speed, "slow");
}

/// A game saved a year ago goes on from the same minute.
#[test]
fn the_world_stands_still_while_the_game_is_closed() {
    let dir = TempDir::new("closed");
    let mut app = boot(&dir);
    let g = demo::demo_game(&app.ctx);
    let minute = g.time.0;
    let store = app.ctx.store.as_mut().unwrap();
    store.save(1, &g, "Thornwick").unwrap();
    drop(app);
    let db = rusqlite::Connection::open(dir.0.join("saves.db")).unwrap();
    let year = 365 * 24 * 3600;
    let old = db.execute("UPDATE saves SET saved_at = saved_at - ?1", [year]);
    assert_eq!(old.unwrap(), 1);
    drop(db);
    let mut app = boot(&dir);
    title::load(&mut app, 1).expect("slot 1 loads");
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.time.0, minute);
}

#[test]
fn keys_from_a_file_are_cleaned_up() {
    let dir = TempDir::new("keys-file");
    std::fs::write(
        dir.0.join("settings.toml"),
        r#"
[keys]
teleport = ["t"]
inventory = ["n", "hyperspace", "n", "u", "v", "y"]
map = ["n", "g"]
menu = []
codex = []
"#,
    )
    .unwrap();
    let app = boot(&dir);
    let own = &app.ctx.settings.keys;
    assert_eq!(own.get("teleport"), None, "an unknown action");
    assert_eq!(
        own["inventory"],
        ["n", "u", "v"],
        "unknown, twice, too many"
    );
    assert_eq!(own["map"], ["g"], "a key of another action");
    assert_eq!(own.get("menu"), None, "the menu always has a key");
    assert_eq!(keys(&app.ctx.keys, Act::Menu), ["tab"]);
    assert_eq!(
        own["codex"],
        Vec::<String>::new(),
        "an action can be left without keys"
    );
    assert!(keys(&app.ctx.keys, Act::Codex).is_empty());
}

#[test]
fn a_key_of_another_action_swaps_or_moves_and_never_leaves_one_without_keys() {
    let mut app = App::new(Ctx::boot(None).expect("content loads"));
    open_controls(&mut app);
    down(&mut app, row(Act::Inventory));

    // In place of I: M is the map's. Asked whether to swap them, no leaves both as they are.
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char('m'));
    let taken = Ask::Take {
        name: "m".into(),
        other: Act::Map,
    };
    assert_eq!(controls(&app).ask(), Some(&taken));
    let text = demo::text(&demo::render(&app, 133, 50));
    assert!(
        text.contains("M is already a key of Large map. Swap them?"),
        "{text}"
    );
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(controls(&app).ask(), None);
    assert!(!controls(&app).changed(&app));
    // Yes: the map takes I.
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char('m'));
    press(&mut app, KeyCode::Enter);
    let draft = controls(&app).draft();
    assert_eq!(keys(draft, Act::Inventory), ["m"]);
    assert_eq!(keys(draft, Act::Map), ["i"]);
    assert_eq!(
        controls(&app).note(),
        Some("M was a key of Large map: Large map takes I instead.")
    );

    // In the free place: C moves here, Status is left with none.
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char('c'));
    let text = demo::text(&demo::render(&app, 133, 50));
    assert!(
        text.contains("C is already a key of Status. Move it here?"),
        "{text}"
    );
    press(&mut app, KeyCode::Enter);
    let draft = controls(&app).draft();
    assert_eq!(keys(draft, Act::Inventory), ["m", "c"]);
    assert!(keys(draft, Act::Character).is_empty());
    assert_eq!(controls(&app).note(), Some("C moved here from Status."));

    // Tab is the menu's only key: refused.
    press(&mut app, KeyCode::Right);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Tab);
    let draft = controls(&app).draft();
    assert_eq!(keys(draft, Act::Inventory), ["m", "c"]);
    assert_eq!(keys(draft, Act::Menu), ["tab"]);
    assert!(
        controls(&app)
            .note()
            .unwrap()
            .starts_with("Tab is the only key of Menu")
    );

    // A key it already has.
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Char('m'));
    assert_eq!(controls(&app).note(), Some("M is already a key of Items."));

    // Delete takes a key off, but not the menu's last one.
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Delete);
    assert_eq!(keys(controls(&app).draft(), Act::Inventory), ["m"]);
    for _ in row(Act::Menu)..row(Act::Inventory) {
        press(&mut app, KeyCode::Up);
    }
    // The cursor comes onto the free place after Tab: Delete there does nothing.
    press(&mut app, KeyCode::Delete);
    assert_eq!(keys(controls(&app).draft(), Act::Menu), ["tab"]);
    assert_eq!(controls(&app).note(), None);
    press(&mut app, KeyCode::Left);
    press(&mut app, KeyCode::Delete);
    assert_eq!(keys(controls(&app).draft(), Act::Menu), ["tab"]);
    assert_eq!(controls(&app).note(), Some("Menu needs at least one key."));

    // A key that cannot be bound, and Esc while listening.
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Home);
    assert_eq!(controls(&app).note(), Some("That key cannot be used."));
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Esc);
    assert!(!controls(&app).listening());
    assert!(matches!(app.stack.last(), Some(Mode::Settings(_))));
}

/// Items' only key, I, becomes U, not applied yet.
fn change_a_key(app: &mut App) {
    open_controls(app);
    down(app, row(Act::Inventory));
    press(app, KeyCode::Enter);
    press(app, KeyCode::Char('u'));
    assert!(controls(app).changed(app));
}

#[test]
fn leaving_with_changes_asks_whether_to_apply_drop_or_stay() {
    // Which answer, whether it leaves, and whose key U is after.
    for (answer, leaves, u) in [
        (0, true, Some(Act::Inventory)),
        (1, true, None),
        (2, false, None),
    ] {
        let mut app = App::new(Ctx::boot(None).expect("content loads"));
        change_a_key(&mut app);
        press(&mut app, KeyCode::Esc);
        assert_eq!(controls(&app).ask(), Some(&Ask::Leave));
        let text = demo::text(&demo::render(&app, 133, 50));
        for a in ["Apply", "Drop the changes", "Stay here"] {
            assert!(text.contains(a), "{a}\n{text}");
        }
        down(&mut app, answer);
        press(&mut app, KeyCode::Enter);
        let there = matches!(app.stack.last(), Some(Mode::Settings(_)));
        assert_eq!(there, !leaves, "answer {answer}");
        assert_eq!(char_act(&app, 'u'), u, "answer {answer}");
        if there {
            assert!(controls(&app).changed(&app), "the changes are still there");
        }
    }
    // With nothing changed, Esc just leaves.
    let mut app = App::new(Ctx::boot(None).expect("content loads"));
    open_controls(&mut app);
    press(&mut app, KeyCode::Esc);
    assert!(!matches!(app.stack.last(), Some(Mode::Settings(_))));
}

#[test]
fn apply_works_only_with_something_to_apply() {
    let mut app = App::new(Ctx::boot(None).expect("content loads"));
    open_controls(&mut app);
    // Reset is the last row: past it, the sections again.
    down(&mut app, RESET + 1);
    press(&mut app, KeyCode::Right);
    let section = |app: &App| match app.stack.last() {
        Some(Mode::Settings(s)) => s.section(),
        _ => panic!("the settings are not on top"),
    };
    assert_eq!(section(&app), Section::Game);
    let applies = |app: &App| {
        let _ = demo::render(app, 133, 50);
        let what = 1000 + APPLY * code2quest::input::MAX_KEYS;
        app.hits
            .borrow()
            .iter()
            .any(|(_, c)| *c == Click::Pick(what))
    };
    app.stack.pop();
    open_controls(&mut app);
    assert!(!applies(&app), "nothing to click either");
    app.stack.pop();
    change_a_key(&mut app);
    assert!(applies(&app));
}

#[test]
fn reset_brings_back_the_default_keys_once_applied() {
    let dir = TempDir::new("reset");
    let mut app = boot(&dir);
    let mut s = app.ctx.settings.clone();
    s.keys.insert("inventory".into(), vec!["n".into()]);
    app.set_settings(s);
    open_controls(&mut app);
    assert_eq!(keys(controls(&app).draft(), Act::Inventory), ["n"]);

    down(&mut app, RESET);
    press(&mut app, KeyCode::Enter);
    // It asks first, no under the cursor.
    assert_eq!(controls(&app).ask(), Some(&Ask::Reset));
    press(&mut app, KeyCode::Enter);
    assert_eq!(keys(controls(&app).draft(), Act::Inventory), ["n"]);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Up);
    press(&mut app, KeyCode::Enter);
    assert_eq!(controls(&app).draft(), &app.ctx.default_keys);
    assert_eq!(
        controls(&app).note(),
        Some("The default keys are back. Apply to keep them.")
    );
    assert_eq!(char_act(&app, 'n'), Some(Act::Inventory), "not yet");

    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.ctx.keys, app.ctx.default_keys);
    assert!(app.ctx.settings.keys.is_empty());
    assert!(boot(&dir).ctx.settings.keys.is_empty(), "saved");
}

#[test]
fn the_title_and_the_menu_open_the_same_controls() {
    let mut app = App::new(Ctx::boot(None).expect("content loads"));
    assert!(matches!(app.stack.last(), Some(Mode::Title(_))));
    let settings = title::Title::entries(&app)
        .iter()
        .position(|e| *e == "Settings")
        .unwrap();
    down(&mut app, settings);
    press(&mut app, KeyCode::Enter);
    let table = |app: &App| {
        let text = demo::text(&demo::render(app, 133, 50));
        for t in [
            "Game",
            "Audio and graphics",
            "Controls",
            "Talk, open, confirm",
            "Restore the defaults",
            "Apply changes",
            "Up and Down: choose",
            "Left and Right: change",
            "Esc: back",
        ] {
            assert!(text.contains(t), "{t}\n{text}");
        }
    };
    // From the first section to the last, one to the left.
    press(&mut app, KeyCode::Left);
    table(&app);
    assert!(controls(&app).draft() == &app.ctx.keys);
    press(&mut app, KeyCode::Esc);
    assert!(matches!(app.stack.last(), Some(Mode::Title(_))));

    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let menu = Menu::open(&app, Page::Keys);
    app.stack.push(Mode::Menu(Box::new(menu)));
    press(&mut app, KeyCode::Enter);
    assert!(controls(&app).draft() == &app.ctx.keys);
    table(&app);
}

/// Every section and every question, at the sizes people play at, in both languages: the
/// sections, the buttons and the keys at the foot are always there, whole.
#[test]
fn nothing_of_the_settings_is_cut_at_any_size() {
    for lang in ["en", "it"] {
        let mut ctx = Ctx::boot(None).expect("content loads");
        ctx.set_settings(Settings {
            language: lang.into(),
            ..Settings::default()
        });
        let mut app = demo::village(ctx);
        let it = lang == "it";
        let t = |en: &'static str, italian: &'static str| if it { italian } else { en };
        for (w, h) in [(1280, 720), (1366, 640), (1920, 950), (800, 600)] {
            let (cols, rows, _) = code2quest::web::proto::grid_for(w, h, 100, 0);
            for full in [true, false] {
                for section in [Section::Game, Section::Picture, Section::Controls] {
                    if !full {
                        let menu = Menu::open(&app, Page::Settings);
                        app.stack.push(Mode::Menu(Box::new(menu)));
                    }
                    let s = SettingsUi::at(&app, section, full);
                    app.stack.push(Mode::Settings(Box::new(s)));
                    press(&mut app, KeyCode::Down);
                    let text = demo::text(&demo::render(&app, cols, rows));
                    let mut want = vec![
                        t("Game", "Gioco"),
                        t("Audio and graphics", "Audio e grafica"),
                        t("Controls", "Comandi"),
                        t("Up and Down: choose", "Su e Giù: scegli"),
                        t("Left and Right: change", "Sinistra e Destra: cambia"),
                        t("Esc: back", "Esc: indietro"),
                        t(" Back ", " Indietro "),
                    ];
                    if section == Section::Controls {
                        want.extend([
                            t("Restore the defaults", "Ripristina predefiniti"),
                            t("Apply changes", "Applica modifiche"),
                        ]);
                        // Every key of an action has its place, up to the last one.
                        let first = 1000 + row(Act::Cancel) * MAX_KEYS;
                        let places = app
                            .hits
                            .borrow()
                            .iter()
                            .filter(|(r, c)| {
                                r.width >= 11
                                    && matches!(c, Click::Pick(n)
                                        if (first..first + MAX_KEYS).contains(n))
                            })
                            .count();
                        assert_eq!(places, MAX_KEYS, "{lang} {w}x{h} full {full}");
                    }
                    for x in want {
                        assert!(text.contains(x), "{lang} {w}x{h} {section:?}: {x}\n{text}");
                    }
                    app.stack.truncate(1);
                }
            }
        }
    }
}

/// Click on the choice `word` in the row called `label`.
fn click_choice(app: &mut App, label: &str, word: &str) {
    let (cols, rows) = (160, 45);
    let buf = demo::render(app, cols, rows);
    let choice = format!(" {word} ");
    let at = (0..rows).find_map(|y| {
        let row: Vec<&str> = (0..cols).map(|x| buf[(x, y)].symbol()).collect();
        let starts = |x: usize, what: &str| row[x..].concat().starts_with(what);
        let from = (0..row.len()).find(|&x| starts(x, label))?;
        let x = (from + label.len()..row.len()).find(|&x| starts(x, &choice))?;
        Some((x as u16 + 1, y))
    });
    let (x, y) = at.unwrap_or_else(|| panic!("no {word} for {label}\n{}", demo::text(&buf)));
    app.click(x, y);
    app.tick();
}

/// From every choice of a row, a click on any of them picks that one and changes nothing
/// else: from the title and over the menu.
fn assert_clicks(section: Section, label: &str, words: &[&str], set: fn(&mut Settings, usize)) {
    for full in [true, false] {
        let mut app = demo::village(Ctx::boot(None).expect("content loads"));
        if !full {
            let menu = Menu::open(&app, Page::Settings);
            app.stack.push(Mode::Menu(Box::new(menu)));
        }
        let s = SettingsUi::at(&app, section, full);
        app.stack.push(Mode::Settings(Box::new(s)));
        for (from, before) in words.iter().enumerate() {
            for (to, word) in words.iter().enumerate() {
                let mut want = app.ctx.settings.clone();
                set(&mut want, from);
                app.set_settings(want.clone());
                click_choice(&mut app, label, word);
                set(&mut want, to);
                assert_eq!(
                    app.ctx.settings, want,
                    "{label}, full {full}: from {before} a click on {word}"
                );
            }
        }
    }
}

#[test]
fn a_click_on_a_speed_picks_that_speed() {
    assert_clicks(Section::Game, "Text speed", &TEXT_SPEEDS, |s, i| {
        s.text_speed = TEXT_SPEEDS[i].into();
    });
    assert_clicks(Section::Game, "Battle speed", &BATTLE_SPEEDS, |s, i| {
        s.battle_speed = BATTLE_SPEEDS[i].into();
    });
}

#[test]
fn a_click_on_the_effects_on_or_off_picks_it() {
    assert_clicks(Section::Picture, "Effects", &["on", "off"], |s, i| {
        s.effects = i == 0;
    });
}

/// Every action is looked up in one keymap, whatever the screen: a key of two actions would
/// do only the first. In the defaults each key has one action, and each reads differently on
/// the screen, so S (walk down) and Shift+S (save) are not shown as the same key.
#[test]
fn no_default_key_is_shared_or_shown_twice() {
    let k = Keymap::parse(Keymap::default_text()).unwrap();
    let mut seen: BTreeMap<String, Act> = BTreeMap::new();
    let mut shown: BTreeMap<String, Act> = BTreeMap::new();
    for act in Act::all() {
        for key in k.keys(act) {
            if let Some(other) = seen.insert(key.clone(), act) {
                panic!("{key:?} is a key of {other:?} and of {act:?}");
            }
            // Letters are shown as capitals: compare without case.
            let name = code2quest::input::display(key).to_uppercase();
            if let Some(other) = shown.insert(name.clone(), act) {
                panic!("{name:?} shows for {other:?} and for {act:?}");
            }
        }
    }
    assert_eq!(keys(&k, Act::Save), ["S"]);
    assert_eq!(code2quest::input::display("S"), "Shift+S");
}
