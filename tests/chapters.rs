//! Chapters from `data/chapters.toml`: the ending card, the next chapter's opening (also when
//! the chapter is added after a save finished the one before), old saves that are already past
//! a chapter, and what `--check` refuses.

use code2quest::app::{App, Card, CardKind, Ctx, Mode, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::GameState;
use code2quest::game::state::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::lang::Lang;
use code2quest::persistence::Store;
use code2quest::persistence::cassette::Shelf;
use code2quest::render::Art;

const MAP: &str = "data/maps/hal_house.toml";
const CHAPTERS: &str = "data/chapters.toml";

/// A shelf that ends chapter 2 when examined, and the scene that opens chapter 3.
const SCENES: &str = r#"
[[scene]]
id = "test_end"
start = "a"

[scene.nodes.a]
say = [["The last page turns."]]
do = ["end_chapter:2"]

[[scene]]
id = "test_ch3"
start = "a"

[scene.nodes.a]
say = [["By morning the river has fallen."]]
do = ["set:ch3_began"]
"#;

const SHELF: &str = r#"
[[signs]]
at = [6, 1]
scene = "test_end"
"#;

const CHAPTER_THREE: &str = r#"
[[chapter]]
number = 3
name = "The Test Hour"

[chapter.opening]
title = "Chapter Three"
lines = ["A barge waits at the landing."]
scene = "test_ch3"

[chapter.ending]
title = "End of Chapter Three"
lines = ["Done."]
"#;

/// The real content, with `extra` appended to the files it names.
fn assets(extra: &[(&str, &str)]) -> Assets {
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    for (path, text) in extra {
        match files.iter_mut().find(|(p, _)| p == path) {
            Some((_, t)) => t.push_str(text),
            None => files.push((path.to_string(), text.to_string())),
        }
    }
    Assets::from_files(files)
}

fn load(extra: &[(&str, &str)]) -> Result<Content, Vec<String>> {
    let a = assets(extra);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art)
}

/// The game with the two chapters written so far, or with a third one too.
fn content(with_three: bool) -> Content {
    let mut extra = vec![(MAP, SHELF), ("data/scenes/test.toml", SCENES)];
    if with_three {
        extra.push((CHAPTERS, CHAPTER_THREE));
    }
    load(&extra).expect("content loads")
}

fn app(content: Content) -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).unwrap();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    App::new(Ctx::new(art, content, Settings::default(), keys))
}

/// Start playing `g`, as loading a save does.
fn play(app: &mut App, g: GameState) {
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
}

/// A game in chapter 2, with Thornwick's story behind it.
fn new_game(app: &App) -> GameState {
    let mut g = demo::demo_game(&app.ctx);
    g.flags.insert("thornwick_done".into());
    (g.chapter, g.chapter_opened) = (2, 2);
    g
}

/// Examine the shelf that ends chapter 2.
fn examine_shelf(app: &mut App) {
    app.warp("hal_house", 6, 2);
    // Arriving in Thornwick hangs out its banner, which the first key would take away.
    app.session.as_mut().unwrap().banner = None;
    app.session.as_mut().unwrap().g.facing = Dir::Up;
    app.press(Act::Confirm);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
}

/// Go through whatever comes up until the map is back, and return the titles of the cards
/// shown, in order.
fn cards_until_the_map(app: &mut App) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    let mut quiet = 0;
    for _ in 0..400 {
        app.tick();
        match app.stack.last() {
            Some(Mode::Card(c)) => {
                quiet = 0;
                if c.age == 1 {
                    seen.push(c.title.clone());
                }
                if c.age > 10 {
                    app.press(Act::Confirm);
                }
            }
            Some(Mode::Talk(_)) => {
                quiet = 0;
                app.press(Act::Confirm);
            }
            Some(Mode::Explore) => {
                let s = app.session.as_ref();
                quiet = if s.is_some_and(|s| s.walk.is_some()) {
                    0
                } else {
                    quiet + 1
                };
                if quiet > 5 {
                    return seen;
                }
            }
            _ => panic!("unexpected screen"),
        }
    }
    panic!("the map never came back; cards so far: {seen:?}");
}

fn chapter(app: &App) -> (u32, u32) {
    let g = &app.session.as_ref().unwrap().g;
    (g.chapter, g.chapter_opened)
}

fn flag(app: &App, f: &str) -> bool {
    app.session.as_ref().unwrap().g.flags.contains(f)
}

#[test]
fn the_last_chapter_written_ends_with_the_credits_and_the_next_opens_once_added() {
    // Today: chapter 2 is the last one.
    let mut a = app(content(false));
    let g = new_game(&a);
    play(&mut a, g);
    assert_eq!(cards_until_the_map(&mut a), Vec::<String>::new());
    examine_shelf(&mut a);
    assert_eq!(
        cards_until_the_map(&mut a),
        ["End of Chapter Two", "Credits"],
        "the ending card comes from data/chapters.toml"
    );
    assert_eq!(chapter(&a), (3, 2), "in chapter 3, not opened yet");

    // Playing the same scene again does not end chapter 2 twice.
    examine_shelf(&mut a);
    assert_eq!(cards_until_the_map(&mut a), Vec::<String>::new());
    assert_eq!(chapter(&a), (3, 2));
    let saved = a.session.as_ref().unwrap().g.clone();

    // Later: chapter 3 is written, and the save is loaded again.
    let mut b = app(content(true));
    play(&mut b, saved);
    assert_eq!(cards_until_the_map(&mut b), ["Chapter Three"]);
    assert!(flag(&b, "ch3_began"), "the opening scene played");
    assert_eq!(chapter(&b), (3, 3));

    // Once only.
    let again = b.session.as_ref().unwrap().g.clone();
    let mut c = app(content(true));
    play(&mut c, again);
    assert_eq!(cards_until_the_map(&mut c), Vec::<String>::new());
}

#[test]
fn with_the_next_chapter_written_its_opening_follows_the_ending() {
    let mut a = app(content(true));
    let g = new_game(&a);
    play(&mut a, g);
    examine_shelf(&mut a);
    assert_eq!(
        cards_until_the_map(&mut a),
        ["End of Chapter Two", "Chapter Three"],
        "no credits while the story goes on"
    );
    assert!(flag(&a, "ch3_began"));
    assert_eq!(chapter(&a), (3, 3));
}

/// The numbers moved up by one when Thornwick became chapter 1. A save past the Archive is in
/// chapter 3 whatever number it holds: 1 from before chapters were counted, or 2.
#[test]
fn a_save_that_already_took_the_leaf_continues_in_chapter_three() {
    for (number, opened) in [(1, 1), (2, 1), (2, 2)] {
        for done in [false, true] {
            let case = format!("chapter {number}, opened {opened}, Thornwick done: {done}");
            let mut a = app(content(true));
            let mut g = new_game(&a);
            g.flags.insert("leaf_taken".into());
            if !done {
                g.flags.remove("thornwick_done");
            }
            (g.chapter, g.chapter_opened) = (number, opened);
            play(&mut a, g);
            assert_eq!(cards_until_the_map(&mut a), ["Chapter Three"], "{case}");
            assert_eq!(chapter(&a), (3, 3), "{case}");
        }
    }
}

/// Press a direction, and go through what comes of it. The titles of the cards shown.
fn step(app: &mut App, act: Act) -> Vec<String> {
    app.session.as_mut().unwrap().banner = None;
    app.press(act);
    cards_until_the_map(app)
}

fn at(app: &App) -> (String, i32, i32) {
    let g = &app.session.as_ref().unwrap().g;
    (g.map.clone(), g.x, g.y)
}

/// Across the Drownway the story of Thornwick ends with its card, once, and with no credits. The
/// party stands where it stood, and the road goes on.
#[test]
fn the_road_east_ends_chapter_one_and_goes_on() {
    let real = Content::load(
        &Assets::embedded(),
        &Art::load(&Assets::embedded()).unwrap(),
    );
    let mut a = app(real.expect("content loads"));
    let mut g = demo::demo_game(&a.ctx);
    g.quests.clear();
    for f in [
        "wolves_done",
        "night_passed",
        "keeper_down",
        "nilo_met_after",
    ] {
        g.flags.insert(f.into());
    }
    g.recruit("mira", &a.ctx.content);
    g.add_item("coin_pouch", 1);
    g.repel_steps = 100_000;
    (g.map, g.x, g.y) = ("vale".into(), 183, 96);
    play(&mut a, g);
    assert_eq!(cards_until_the_map(&mut a), Vec::<String>::new());

    for _ in 0..90 {
        a.tick();
    }
    assert_eq!(step(&mut a, Act::Right), ["End of Chapter One"]);
    assert!(flag(&a, "thornwick_done"));
    assert_eq!(chapter(&a), (2, 2), "chapter 2 opens without a word");
    assert_eq!(at(&a), ("vale".into(), 184, 96));

    assert_eq!(step(&mut a, Act::Right), Vec::<String>::new());
    assert_eq!(at(&a), ("vale".into(), 185, 96), "a step east");
    assert_eq!(step(&mut a, Act::Left), Vec::<String>::new(), "only once");
    assert_eq!(at(&a), ("vale".into(), 184, 96));
}

/// Games saved past the Drownway before it ended a chapter: they were in chapter 1, and wake in
/// chapter 2 with no card. The way chapters are saved is the same in 0.1.3 and 0.1.3.1.
#[test]
fn a_save_from_past_the_drownway_wakes_in_chapter_two_without_a_card() {
    let text = include_str!("fixtures/saves_0.1.3/lake.json");
    for slot in [0, 1, 2] {
        let assets = Assets::embedded();
        let content = Content::load(&assets, &Art::load(&assets).unwrap()).unwrap();
        let shelf = Shelf::read(text, &content).expect("a cassette").shelf;
        let g = shelf.load(slot).expect("a game in the slot");
        assert!(g.flags.contains("thornwick_done") && !g.flags.contains("leaf_taken"));
        assert_eq!((g.chapter, g.chapter_opened), (1, 1), "slot {slot}");
        let map = g.map.clone();
        let mut a = app(content);
        play(&mut a, g);
        assert_eq!(cards_until_the_map(&mut a), Vec::<String>::new(), "{map}");
        assert_eq!(chapter(&a), (2, 2), "{map}");
        assert_eq!(at(&a).0, map);
    }
}

/// The card of chapter 1 in both languages, whole.
#[test]
fn the_card_of_chapter_one_fits_the_screen() {
    let assets = Assets::embedded();
    for (lang, says) in [
        (
            Lang::En,
            ["Where Three Can Eat", "that has stopped spinning."],
        ),
        (
            Lang::It,
            ["Dove mangiano in tre", "tasca che non gira più."],
        ),
    ] {
        let content = Content::load_lang(&assets, &Art::load(&assets).unwrap(), lang).unwrap();
        let end = content.chapter(1).unwrap().ending.clone();
        let mut a = app(content);
        let g = new_game(&a);
        play(&mut a, g);
        let card = Card::new(CardKind::ChapterEnd, end.title.clone(), end.lines);
        a.stack.push(Mode::Card(card));
        for _ in 0..60 {
            a.tick();
        }
        let text = demo::text(&demo::render(&a, 100, 34));
        for words in says {
            assert!(text.contains(words), "{words:?} is not on\n{text}");
        }
    }
}

#[test]
fn the_ending_card_is_a_full_screen_chapter_card() {
    let mut a = app(content(false));
    let g = new_game(&a);
    play(&mut a, g);
    examine_shelf(&mut a);
    for _ in 0..200 {
        a.tick();
        if let Some(Mode::Card(c)) = a.stack.last() {
            assert_eq!(c.kind, CardKind::ChapterEnd);
            let text = demo::text(&demo::render(&a, 100, 30));
            assert!(text.contains("The First Codex Leaf is yours."), "{text}");
            return;
        }
        if matches!(a.stack.last(), Some(Mode::Talk(_))) {
            a.press(Act::Confirm);
        }
    }
    panic!("no ending card");
}

#[test]
fn check_refuses_chapters_that_cannot_work() {
    let card = "[chapter.ending]\ntitle = \"E\"\nlines = [\"x\"]\n";
    let cases = [
        (
            CHAPTERS,
            format!("[[chapter]]\nnumber = 4\nname = \"Four\"\n{card}"),
            "chapter 4 is number 3 in the list",
        ),
        (
            CHAPTERS,
            format!(
                "[[chapter]]\nnumber = 3\nname = \"Three\"\n[chapter.opening]\ntitle = \"T\"\nlines = []\nscene = \"nowhere\"\n{card}"
            ),
            "chapter 3 plays unknown scene nowhere",
        ),
        (
            CHAPTERS,
            format!("[[chapter]]\nnumber = 3\nname = \"Three\"\ndone_when = [\"nonsense\"]\n{card}"),
            "bad condition",
        ),
        (
            "data/scenes/test.toml",
            "[[scene]]\nid = \"t\"\nstart = \"a\"\n[scene.nodes.a]\nsay = [[\"x\"]]\ndo = [\"end_chapter:5\"]\n".to_string(),
            "no chapter 5",
        ),
        (
            "data/scenes/test.toml",
            "[[scene]]\nid = \"t\"\nstart = \"a\"\n[scene.nodes.a]\nsay = [[\"x\"]]\ndo = [\"end_chapter\"]\n".to_string(),
            "end_chapter:1",
        ),
    ];
    for (path, text, want) in &cases {
        let errors = load(&[(*path, text.as_str())]).err().unwrap_or_default();
        assert!(
            errors.iter().any(|e| e.contains(want)),
            "{text:?} should fail with {want:?}, got {errors:?}"
        );
    }
    // Chapter 1 opens with start.toml, so it cannot have an opening of its own.
    let path = CHAPTERS;
    let mut files: Vec<(String, String)> = Assets::embedded()
        .under("", "")
        .map(|(p, t)| (p.to_string(), t.to_string()))
        .collect();
    let ch = files.iter_mut().find(|(p, _)| p == path).unwrap();
    ch.1 = ch.1.replace(
        "[chapter.ending]",
        "[chapter.opening]\ntitle = \"O\"\nlines = []\n\n[chapter.ending]",
    );
    let a = Assets::from_files(files);
    let errors = Content::load(&a, &Art::load(&a).unwrap())
        .err()
        .unwrap_or_default();
    assert!(
        errors
            .iter()
            .any(|e| e.contains("chapter 1 has no opening")),
        "{errors:?}"
    );
    content(true);
}

/// The list of saves says the number of a chapter that is not written yet, and its name too once
/// there is one. Only a game before chapter 1 is in the prologue.
#[test]
fn the_list_of_saves_numbers_a_chapter_with_no_name_yet() {
    for (lang, number, prologue) in [
        (Lang::En, "Chapter 3", "Prologue"),
        (Lang::It, "Capitolo 3", "Prologo"),
    ] {
        let assets = Assets::embedded();
        let art = Art::load(&assets).unwrap();
        let mut a = app(Content::load_lang(&assets, &art, lang).unwrap());
        let mut settings = a.ctx.settings.clone();
        settings.language = if lang == Lang::It { "it" } else { "en" }.into();
        a.ctx.set_settings(settings);
        assert!(a.ctx.content.chapter(3).is_none(), "not written yet");
        let mut g = new_game(&a);
        let mut store = Store::memory().unwrap();
        for (slot, n) in [(1, 0), (2, 2), (3, 3)] {
            g.chapter = n;
            store.save(slot, &g, "Yard").unwrap();
        }
        a.ctx.store = Some(store);
        g.chapter = 2;
        play(&mut a, g);
        cards_until_the_map(&mut a);
        a.press(Act::Save);
        let shown = demo::text(&demo::render(&a, 160, 60));
        let two = a.ctx.content.chapter(2).unwrap().name.clone();
        assert_eq!(shown.matches(prologue).count(), 1, "{shown}");
        assert!(shown.contains(&two), "{shown}");
        let row = shown.lines().find(|l| l.contains(number));
        let row = row.unwrap_or_else(|| panic!("no {number}\n{shown}"));
        assert!(!row.contains('·'), "a number alone: {row}");
    }
}
