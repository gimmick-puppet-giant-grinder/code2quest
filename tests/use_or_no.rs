//! Nothing in the bag is used before "Use" is pressed in the window that asks: "No" and Back
//! go back to the list, and an item that is no use now says why. The shells, alike to look at,
//! take one row and are listened to in turn.

use code2quest::app::menu::{Menu, Page};
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::game::GameState;
use code2quest::input::Act;

/// The village, in English, with these things in the bag and nothing else.
fn with(bag: &[(&str, u32)]) -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    let mut settings = ctx.settings.clone();
    settings.language = "en".into();
    settings.effects = false;
    ctx.set_settings(settings);
    let mut app = demo::village(ctx);
    let g = game(&mut app);
    g.inventory.clear();
    for (id, n) in bag {
        g.add_item(id, *n);
    }
    app
}

fn game(app: &mut App) -> &mut GameState {
    &mut app.session.as_mut().unwrap().g
}

/// The bag on its first tab, or on the last one, of the key items.
fn open(app: &mut App, keys: bool) {
    let menu = Menu::open(app, Page::Items);
    app.stack.push(Mode::Menu(Box::new(menu)));
    if keys {
        app.press(Act::Left);
    }
}

fn screen(app: &App) -> String {
    demo::text(&demo::render(app, 160, 45))
}

/// Whether the window that asks is open: its two buttons on one row.
fn asks(app: &App) -> bool {
    let buttons = |l: &str| l.contains("Use  ") && l.contains("No  ") && l.contains('▸');
    screen(app).lines().any(buttons)
}

fn hurt(app: &mut App) {
    for c in &mut game(app).party {
        c.hp = 1;
    }
}

#[test]
fn nothing_is_spent_before_use_is_pressed() {
    let mut app = with(&[("herb", 3)]);
    hurt(&mut app);
    open(&mut app, false);
    assert!(!asks(&app));
    // "No", then Back: nothing happens, and the list is there again.
    for way_out in [&[Act::Right, Act::Confirm][..], &[Act::Cancel][..]] {
        app.press(Act::Confirm);
        assert!(asks(&app), "{}", screen(&app));
        assert_eq!(game(&mut app).count("herb"), 3);
        for a in way_out {
            app.press(*a);
        }
        assert!(!asks(&app) && matches!(app.stack.last(), Some(Mode::Menu(_))));
        assert_eq!(game(&mut app).count("herb"), 3);
        assert!(game(&mut app).party.iter().all(|c| c.hp == 1));
    }
    // "Use" asks on whom, and going back from there spends nothing either.
    app.press(Act::Confirm);
    app.press(Act::Confirm);
    assert!(!asks(&app));
    assert_eq!(game(&mut app).count("herb"), 3, "not yet");
    app.press(Act::Cancel);
    assert_eq!(game(&mut app).count("herb"), 3);
    for _ in 0..3 {
        app.press(Act::Confirm);
    }
    assert_eq!(game(&mut app).count("herb"), 2, "used");
    assert!(game(&mut app).active_members()[0].hp > 1);
}

#[test]
fn alone_there_is_no_one_to_pick() {
    let mut app = with(&[("herb", 1)]);
    game(&mut app).active.truncate(1);
    hurt(&mut app);
    open(&mut app, false);
    app.press(Act::Confirm);
    assert_eq!(game(&mut app).count("herb"), 1);
    app.press(Act::Confirm);
    assert_eq!(game(&mut app).count("herb"), 0, "used on the hero at once");
    assert!(game(&mut app).active_members()[0].hp > 1);
}

#[test]
fn an_item_that_is_no_use_now_says_why() {
    let content = Ctx::boot(None).expect("content loads").content;
    let for_battle = (content.items.values())
        .find(|d| d.bag_use().is_some_and(|u| u.battle_only || u.damage > 0))
        .expect("something for battle");
    for (id, why) in [
        (for_battle.id.as_str(), "Only useful in battle."),
        ("herb", "Nobody needs it."),
    ] {
        let mut app = with(&[(id, 2)]);
        let content = app.ctx.content.clone();
        for c in &mut game(&mut app).party {
            c.restore(&content);
        }
        open(&mut app, false);
        assert!(!screen(&app).contains(why));
        app.press(Act::Confirm);
        assert!(asks(&app) && screen(&app).contains(why), "{}", screen(&app));
        // "Use" is off: pressing it does nothing.
        app.press(Act::Confirm);
        assert!(asks(&app));
        assert_eq!(game(&mut app).count(id), 2);
        app.press(Act::Cancel);
        assert!(!asks(&app));
    }
}

#[test]
fn the_shells_take_one_row_and_are_listened_to_in_turn() {
    let mut app = with(&[
        ("shell_2", 1),
        ("shell_3", 1),
        ("shell_6", 1),
        ("shell_small", 1),
    ]);
    let mut heard = Vec::new();
    for _ in 0..4 {
        open(&mut app, true);
        let text = screen(&app);
        let rows = |what: &str| text.lines().filter(|l| l.contains(what)).count();
        assert_eq!(rows("x3"), 1, "one row for the three\n{text}");
        assert_eq!(rows("Small Shell"), 1, "the small one apart\n{text}");
        app.press(Act::Confirm);
        app.press(Act::Confirm);
        assert!(matches!(app.stack.last(), Some(Mode::Talk(_))));
        heard.push(app.session.as_ref().unwrap().heard.clone().unwrap());
        for _ in 0..100 {
            if matches!(app.stack.last(), Some(Mode::Explore)) {
                break;
            }
            app.press(Act::Confirm);
            app.tick();
        }
    }
    assert_eq!(heard, ["shell_2", "shell_3", "shell_6", "shell_2"]);
    let content = &app.ctx.content;
    let scene = |id: &str| {
        let u = content.item(id).bag_use().unwrap();
        u.scene.clone().unwrap()
    };
    let scenes: std::collections::BTreeSet<_> = heard.iter().map(|i| scene(i)).collect();
    assert_eq!(scenes.len(), 3, "a scene for each");
    // They are still three things in the bag.
    assert_eq!(game(&mut app).inventory.len(), 4);
}
