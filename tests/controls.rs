//! The player's own keys and the first steps card, through the real interface: the controls
//! page of the settings, keys pressed on it, Apply, and the keys found again after a
//! restart (natively in `settings.toml`, online in the cassette).

use code2quest::app::controls::{Ask, Controls};
use code2quest::app::menu::{Menu, Page};
use code2quest::app::options::{Section, SettingsUi};
use code2quest::app::{App, CardKind, Click, Ctx, Mode, Settings, demo, explore, title};
use code2quest::input::{Act, Keymap, MAX_KEYS};
use code2quest::key::{KeyCode, KeyEvent, KeyModifiers};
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

/// A new game from the title, played through its opening, Enter on every screen. Returns how
/// many times the first steps card came up.
fn new_game_counting_guides(app: &mut App) -> usize {
    let c = title::Create::new(app);
    app.stack = vec![Mode::Create(Box::new(c))];
    let mut guides = 0;
    let mut was_guide = false;
    for _ in 0..3000 {
        let q = std::mem::take(&mut app.queue);
        app.stack.extend(q);
        let guide = matches!(app.stack.last(), Some(Mode::Card(c)) if c.kind == CardKind::Guide);
        if guide && !was_guide {
            guides += 1;
        }
        was_guide = guide;
        let walking = app.session.as_ref().is_some_and(|s| s.walk.is_some());
        match app.stack.last() {
            Some(Mode::Explore) if !walking && !app.closing() && app.queue.is_empty() => {
                return guides;
            }
            Some(Mode::Explore) => {}
            _ => app.key(KeyEvent::from(KeyCode::Enter)),
        }
        for _ in 0..4 {
            app.tick();
        }
    }
    panic!("the game never handed control back");
}

#[test]
fn the_first_steps_card_comes_once_and_is_remembered() {
    let dir = TempDir::new("guide");
    let mut app = boot(&dir);
    assert!(!app.ctx.settings.guide_seen);
    assert_eq!(
        new_game_counting_guides(&mut app),
        1,
        "the card on a new game"
    );
    assert!(
        app.ctx.settings.guide_seen,
        "closing the card marks it read"
    );
    let saved = std::fs::read_to_string(dir.0.join("settings.toml")).unwrap();
    assert!(saved.contains("guide_seen = true"), "{saved}");

    // Another new game, after a restart: no card.
    let mut app = boot(&dir);
    assert!(app.ctx.settings.guide_seen);
    assert_eq!(
        new_game_counting_guides(&mut app),
        0,
        "no card the second time"
    );
}

#[test]
fn the_first_steps_card_names_the_players_keys() {
    let dir = TempDir::new("guide-keys");
    let mut app = boot(&dir);
    let mut s = app.ctx.settings.clone();
    s.keys.insert("up".into(), vec!["up".into(), "q".into()]);
    s.keys.insert("menu".into(), vec!["n".into()]);
    app.set_settings(s);
    let card = explore::guide_card(&app);
    let rows: Vec<&str> = card.lines[..5].iter().map(|l| l.trim_end()).collect();
    assert_eq!(
        rows,
        [
            "Arrows or QASD  walk",
            "Enter           talk, open, confirm",
            "Esc             back",
            "N               menu",
            "H               all the keys",
        ]
    );
    // A card centres each line: the rows are as wide, so the columns stay lined up.
    let width = card.lines[0].chars().count();
    assert!(card.lines[..5].iter().all(|l| l.chars().count() == width));
    let help = explore::help_card(&app);
    assert_eq!(help.lines[0].trim_end(), "Arrows or QASD  walk");
    let width = help.lines[0].chars().count();
    assert!(help.lines.iter().all(|l| l.chars().count() == width));
}

#[test]
fn keys_changed_and_applied_are_saved_and_come_back() {
    let dir = TempDir::new("remap");
    let mut app = boot(&dir);
    open_controls(&mut app);

    // Items: its only key, I, becomes N.
    down(&mut app, row(Act::Inventory));
    press(&mut app, KeyCode::Enter);
    assert!(controls(&app).listening());
    press(&mut app, KeyCode::Char('n'));
    assert!(!controls(&app).listening());
    assert_eq!(keys(controls(&app).draft(), Act::Inventory), ["n"]);
    assert!(controls(&app).changed(&app));
    // Nothing counts before Apply.
    assert_eq!(char_act(&app, 'i'), Some(Act::Inventory));
    assert_eq!(char_act(&app, 'n'), None);

    down(&mut app, APPLY - row(Act::Inventory));
    press(&mut app, KeyCode::Enter);
    assert_eq!(controls(&app).note(), Some("Keys saved."));
    assert!(!controls(&app).changed(&app));
    assert_eq!(char_act(&app, 'n'), Some(Act::Inventory));
    assert_eq!(char_act(&app, 'i'), None);
    let own = BTreeMap::from([("inventory".to_string(), vec!["n".to_string()])]);
    assert_eq!(app.ctx.settings.keys, own, "only the change is kept");

    // After a restart.
    let app = boot(&dir);
    assert_eq!(app.ctx.settings.keys, own);
    assert_eq!(char_act(&app, 'n'), Some(Act::Inventory));
    assert_eq!(char_act(&app, 'i'), None);
    assert_eq!(keys(&app.ctx.keys, Act::Map), ["m"], "the others as before");
}

#[test]
fn the_players_keys_travel_in_the_cassette() {
    let ctx = Ctx::boot(None).expect("content loads");
    let settings = Settings {
        guide_seen: true,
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
        "text_speed = \"fast\"\ndays_away = 7\nbattle_speed = \"slow\"\n",
    )
    .unwrap();
    let app = boot(&dir);
    assert_eq!(app.ctx.settings.text_speed, "fast");
    assert_eq!(app.ctx.settings.battle_speed, "slow");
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
        text.contains("M is already a key of Map. Swap them?"),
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
        Some("M was a key of Map: Map takes I instead.")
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

/// Items' only key, I, becomes N, not applied yet.
fn change_a_key(app: &mut App) {
    open_controls(app);
    down(app, row(Act::Inventory));
    press(app, KeyCode::Enter);
    press(app, KeyCode::Char('n'));
    assert!(controls(app).changed(app));
}

#[test]
fn leaving_with_changes_asks_whether_to_apply_drop_or_stay() {
    // Which answer, whether it leaves, and whose key N is after.
    for (answer, leaves, n) in [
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
        assert_eq!(char_act(&app, 'n'), n, "answer {answer}");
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
