//! Grandpa's pages. Their quest is suspended while Nell is away: none can be picked up, and
//! Vaedris gives the root and the rune alone. With the quest under way they are all there, and
//! she keeps the last one: whoever beats her gets it, once, whether they took the quest
//! before or after.

use code2quest::app::{App, Ctx, Mode, Session, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;

const PAGE: &str = "tidewright_page_6";
const QUEST: &str = "tidewright_pages";

/// Where the other pages lie on maps the party can get to.
const PAGES: [(&str, (i32, i32), &str); 3] = [
    ("vale", (36, 23), "tidewright_page_2"),
    ("warren_hall", (24, 3), "tidewright_page_3"),
    ("hal_house", (2, 1), "tidewright_page_5"),
];

/// A game in the Hollow Wood with Vaedris beaten and Thornwick's chapter over, one step below
/// the cells where she speaks. `nell`: she is about, so her quest is there to be taken.
fn wood(nell: bool) -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let mut content = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    content.npcs.get_mut("nell").unwrap().parked = !nell;
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let settings = Settings {
        text_speed: "instant".into(),
        effects: false,
        language: "en".into(),
        ..Settings::default()
    };
    let mut app = App::new(Ctx::new(art, content, settings, keys));
    let mut g = demo::demo_game(&app.ctx);
    g.map = "rootmother_hollow".into();
    (g.x, g.y) = (7, 6);
    g.repel_steps = 1000;
    g.flags.insert("thornwick_done".into());
    g.flags.insert("rootmother_down".into());
    assert_eq!(g.count(PAGE), 0, "the game starts without the page");
    app.session = Some(Session::new(g, &app.ctx.content));
    app.stack = vec![Mode::Explore];
    app
}

/// Step up to where Vaedris speaks and back, reading whatever she says; true if she spoke.
fn visit(app: &mut App) -> bool {
    let mut spoke = false;
    for (act, y) in [(Act::Up, 5), (Act::Down, 6)] {
        app.press(act);
        for _ in 0..200 {
            app.tick();
            if matches!(app.stack.last(), Some(Mode::Talk(_))) {
                spoke = true;
                app.press(Act::Confirm);
            }
        }
        let g = &app.session.as_ref().unwrap().g;
        assert!(matches!(app.stack.last(), Some(Mode::Explore)));
        assert_eq!((g.x, g.y), (7, y), "the step was not taken");
    }
    spoke
}

fn has(app: &App, item: &str) -> u32 {
    app.session.as_ref().unwrap().g.count(item)
}

fn take_the_quest(app: &mut App) {
    let g = &mut app.session.as_mut().unwrap().g;
    g.start_quest(QUEST, &app.ctx.content);
}

/// Confirm below each place where a page may lie; how many of them came out.
fn look_for_the_others(app: &mut App) -> Vec<u32> {
    let mut found = Vec::new();
    for (map, (x, y), page) in PAGES {
        app.warp(map, x, y + 1);
        for _ in 0..30 {
            app.tick();
        }
        let s = app.session.as_mut().unwrap();
        s.banner = None;
        s.g.facing = Dir::Up;
        for _ in 0..10 {
            app.press(Act::Confirm);
            for _ in 0..60 {
                app.tick();
            }
        }
        found.push(has(app, page));
    }
    found
}

/// The quest cannot be taken: not one page can be, in a game that has finished the chapter,
/// nor in an old save that took the quest while Nell was still about.
#[test]
fn while_the_quest_is_suspended_none_of_the_pages_can_be_taken() {
    for old_save in [false, true] {
        let mut app = wood(false);
        if old_save {
            let mut then = app.ctx.content.clone();
            then.npcs.get_mut("nell").unwrap().parked = false;
            let g = &mut app.session.as_mut().unwrap().g;
            g.start_quest(QUEST, &then);
        }
        assert!(visit(&mut app), "the gift");
        assert_eq!((has(&app, "rootheart"), has(&app, PAGE)), (1, 0));
        assert!(!visit(&mut app), "and nothing more");
        assert_eq!(has(&app, PAGE), 0);
        assert_eq!(look_for_the_others(&mut app), [0, 0, 0], "{old_save}");
    }
}

#[test]
fn with_the_quest_under_way_the_pages_are_where_they_were() {
    let mut app = wood(true);
    assert_eq!(look_for_the_others(&mut app), [0, 0, 0], "not taken yet");
    take_the_quest(&mut app);
    assert_eq!(look_for_the_others(&mut app), [1, 1, 1]);
}

#[test]
fn beaten_before_the_quest_is_taken_she_gives_the_page_after_it_once() {
    let mut app = wood(true);
    assert!(visit(&mut app), "the gift");
    assert_eq!((has(&app, "rootheart"), has(&app, PAGE)), (1, 0));
    assert!(!visit(&mut app), "nothing more until the quest is taken");

    take_the_quest(&mut app);
    assert!(visit(&mut app), "the page");
    assert_eq!((has(&app, "rootheart"), has(&app, PAGE)), (1, 1));
    assert!(!visit(&mut app), "the page comes once");
    assert_eq!(has(&app, PAGE), 1);
}

#[test]
fn beaten_with_the_quest_she_gives_the_page_with_the_gift_once() {
    let mut app = wood(true);
    take_the_quest(&mut app);
    assert!(visit(&mut app), "the gift");
    assert_eq!((has(&app, "rootheart"), has(&app, PAGE)), (1, 1));
    assert!(!visit(&mut app), "the page comes once");
    assert_eq!(has(&app, PAGE), 1);
}

#[test]
fn whoever_has_handed_the_pages_in_is_not_given_the_last_one_again() {
    let mut app = wood(true);
    take_the_quest(&mut app);
    assert!(visit(&mut app), "the gift, with the page");
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(&["quest:done:tidewright_pages".to_string()], &content);
    assert!(g.check("quest:tidewright_pages=done", &content));
    assert!(!visit(&mut app), "she has nothing left to give");
    assert_eq!(has(&app, PAGE), 1);
}

/// Who the Tidewright was is told only with the quest: by Nell, or at its end.
#[test]
fn the_tidewrights_page_of_the_codex_comes_only_with_the_quest() {
    let app = wood(false);
    let c = &app.ctx.content;
    let tells = |n: &code2quest::content::Node| {
        let mut all = n
            .actions
            .iter()
            .chain(n.choices.iter().flat_map(|c| &c.actions));
        all.any(|a| a == "codex:tidewright")
    };
    let npcs = c.npcs.values().filter(|n| n.nodes.values().any(tells));
    assert_eq!(npcs.map(|n| n.id.as_str()).collect::<Vec<_>>(), ["nell"]);
    assert!(c.npcs["nell"].parked);
    let scenes = c.scenes.values().flat_map(|s| s.nodes.values());
    assert!(!scenes.into_iter().any(tells));
    let quests = c.quests.values().filter(|q| {
        let mut given = q.reward.actions.iter();
        given.any(|a| a == "codex:tidewright")
    });
    assert_eq!(quests.map(|q| q.id.as_str()).collect::<Vec<_>>(), [QUEST]);
}

/// `--check` tells of what serves only a suspended quest and can be picked up all the same.
#[test]
fn check_warns_of_a_suspended_quests_things_left_about() {
    let warnings = |change: &dyn Fn(&str, &str) -> String| {
        let files = Assets::embedded()
            .under("", "")
            .map(|(p, t)| (p.to_string(), change(p, t)))
            .collect::<Vec<(String, String)>>();
        let a = Assets::from_files(files);
        let art = Art::load(&a).unwrap();
        let c = Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")));
        c.warnings
    };
    // Nothing as the game is. The page in the Archive does not count: nothing opens the way
    // to it.
    assert_eq!(warnings(&|_, t| t.to_string()), Vec::<String>::new());

    let open = |item: &'static str, quest: &'static str| {
        move |_: &str, t: &str| {
            t.replace(
                &format!("item = \"{item}\"\nwhen = [\"quest:{quest}=active\"]"),
                &format!("item = \"{item}\""),
            )
        }
    };
    let stone = "item lantern_stone serves only lantern_stone, which is suspended, and can be \
                 picked up: map warren_hall, chest warren_stone";
    assert_eq!(warnings(&open("lantern_stone", "lantern_stone")), [stone]);
    let page = "item tidewright_page_3 serves only tidewright_pages, which is suspended, and can \
                be picked up: map warren_hall, chest warren_page3";
    assert_eq!(
        warnings(&open("tidewright_page_3", "tidewright_pages")),
        [page]
    );
}
