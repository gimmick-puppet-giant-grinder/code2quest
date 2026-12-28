//! Main and side quests tell apart everywhere: a gold title and a star, or a sea green one and
//! a scroll, and always the word for it. The journal lists each kind under its own heading.

use code2quest::app::menu::{Menu, Page};
use code2quest::app::view::{quest_color, quest_icon};
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::game::Note;
use code2quest::render::Rgb;
use code2quest::ui::icons::Icon;
use code2quest::ui::{GOLD, RUNE};
use ratatui::buffer::Buffer;
use ratatui::style::Color;

/// The village with these quests as they say, and no other.
fn with(actions: &[&str]) -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    for n in ctx.content.npcs.values_mut() {
        n.parked = false;
    }
    let mut app = demo::village(ctx);
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.quests.clear();
    let actions: Vec<String> = actions.iter().map(|a| a.to_string()).collect();
    g.apply_all(&actions, &content);
    app
}

/// One main quest and one side quest of the data.
fn one_of_each() -> [(String, String); 2] {
    let ctx = Ctx::boot(None).expect("content loads");
    [true, false].map(|main| {
        let mut all = ctx.content.quests.values().filter(|q| q.is_main() == main);
        let q = all.next().expect("one of each kind");
        (q.id.clone(), q.title.clone())
    })
}

fn journal(app: &mut App) -> Buffer {
    let menu = Menu::open(app, Page::Quests);
    app.stack.push(Mode::Menu(Box::new(menu)));
    let buf = demo::render(app, 227, 64);
    app.stack.pop();
    buf
}

/// The rows where this text starts, with the colour of its first letter.
fn find(buf: &Buffer, text: &str) -> Vec<(u16, u16, Color)> {
    let mut out = Vec::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            let here = (text.chars().enumerate()).all(|(i, c)| {
                let x = x + i as u16;
                x < buf.area.width && buf[(x, y)].symbol() == c.to_string()
            });
            if here {
                out.push((x, y, buf[(x, y)].fg));
            }
        }
    }
    out
}

fn color(c: Rgb) -> Color {
    Color::Rgb(c.0, c.1, c.2)
}

#[test]
fn each_kind_has_its_colour_and_its_sign() {
    assert_eq!((quest_color(true), quest_color(false)), (GOLD, RUNE));
    assert!(matches!(quest_icon(true), Icon::Star));
    assert!(matches!(quest_icon(false), Icon::Scroll));
}

#[test]
fn the_journal_lists_each_kind_under_its_heading_in_its_colour() {
    let [(main, main_title), (side, side_title)] = one_of_each();
    let both = [format!("quest:start:{side}"), format!("quest:start:{main}")];
    let buf = journal(&mut with(&[&both[0], &both[1]]));
    let first = |text: &str| {
        // The list is on the left, what the chosen one is about on the right.
        let all = find(&buf, text);
        *all.iter()
            .min_by_key(|at| at.0)
            .unwrap_or_else(|| panic!("{text} in the journal"))
    };
    let (heading, title) = (first("Main quests"), first(&main_title));
    let (heading_2, title_2) = (first("Side quests"), first(&side_title));
    assert!(heading.1 < title.1 && title.1 < heading_2.1 && heading_2.1 < title_2.1);
    for (at, main) in [
        (heading, true),
        (title, true),
        (heading_2, false),
        (title_2, false),
    ] {
        assert_eq!(at.2, color(quest_color(main)), "{at:?}");
    }

    // A heading with nothing under it is not there.
    let buf = journal(&mut with(&[&both[1]]));
    assert_eq!(find(&buf, "Main quests").len(), 1);
    assert_eq!(find(&buf, "Side quests"), []);
    let buf = journal(&mut with(&[&both[0]]));
    assert_eq!(find(&buf, "Main quests"), []);
    assert_eq!(find(&buf, "Side quests").len(), 1);
}

#[test]
fn a_quest_that_is_over_keeps_its_colour_only_duller() {
    for ((id, title), main) in one_of_each().into_iter().zip([true, false]) {
        let start = format!("quest:start:{id}");
        let mut app = with(&[&start]);
        let content = app.ctx.content.clone();
        let g = &mut app.session.as_mut().unwrap().g;
        g.apply_all(&[format!("quest:fail:{id}")], &content);
        let buf = journal(&mut app);
        let (_, _, fg) = *find(&buf, &title).iter().min_by_key(|at| at.0).unwrap();
        let full = quest_color(main);
        let Color::Rgb(r, g, b) = fg else {
            panic!("{fg:?}");
        };
        assert_ne!(fg, color(full), "{title}: duller");
        // Still the same hue: the strongest and the weakest part of it are the same.
        let order = |c: [u8; 3]| {
            let mut i = [0, 1, 2];
            i.sort_by_key(|k| c[*k]);
            (i[0], i[2])
        };
        assert_eq!(order([r, g, b]), order([full.0, full.1, full.2]), "{title}");
    }
}

#[test]
fn the_messages_say_which_kind_it_is_and_keep_its_colour() {
    for ((id, title), main) in one_of_each().into_iter().zip([true, false]) {
        let mut app = with(&[]);
        let content = app.ctx.content.clone();
        let s = app.session.as_mut().unwrap();
        s.take_notes();
        let kind = if main { "main" } else { "side" };
        s.g.apply_all(&[format!("quest:start:{id}")], &content);
        let new = Note::Quest(format!("New {kind} quest: {title}"), main);
        assert_eq!(s.take_notes()[0], new);
        s.g.complete_quest(&id, &content);
        let kind = if main { "Main" } else { "Side" };
        let done = Note::Quest(format!("{kind} quest complete: {title}"), main);
        assert_eq!(s.take_notes()[0], done);
    }
}

/// In the box the whole line is in the colour of its kind, with the sign beside it.
#[test]
fn the_box_shows_a_quests_message_in_its_colour() {
    for main in [true, false] {
        let mut app = with(&[]);
        let draw = |app: &mut App, note: Note| {
            app.show_notes(vec![note]);
            for _ in 0..120 {
                app.tick();
            }
            // On a screen this size the box is a picture of its own, over the cells.
            app.surface.take_layers();
            demo::render(app, 227, 64);
            app.stack.pop();
            let ink = quest_color(main);
            let layers = app.surface.take_layers();
            let pixels = layers.iter().flat_map(|l| &l.canvas.pixels);
            pixels.filter(|p| **p == ink).count()
        };
        let plain = draw(&mut app, Note::Line("A quest of some kind".into()));
        let quest = draw(&mut app, Note::Quest("A quest of some kind".into(), main));
        assert!(quest > plain + 100, "main {main}: {plain} then {quest}");
    }
}
