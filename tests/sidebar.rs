//! The side panel: its buttons answer a click as their keys do, a click anywhere else does
//! nothing, and on every screen size it keeps the party and the buttons whole.

use code2quest::app::{App, Click, Ctx, Mode, demo};
use code2quest::field::Field;
use code2quest::input::Act;
use ratatui::layout::Rect;

fn village() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
}

fn hits(app: &App, w: u16, h: u16) -> Vec<(Rect, Act)> {
    demo::render(app, w, h);
    let key = |(r, c): &(Rect, Click)| match c {
        Click::Key(a) => (*r, *a),
        Click::Pick(_) => panic!("the panel has only keys"),
    };
    // The small map answers a click too, but it is not the panel's (see tests/minimap.rs).
    let hits = app.hits.borrow();
    let hits = hits.iter().map(key).filter(|h| h.1 != Act::Minimap);
    hits.collect()
}

fn text(app: &App, w: u16, h: u16) -> String {
    demo::text(&demo::render(app, w, h))
}

#[test]
fn the_buttons_answer_a_click_like_their_keys() {
    let mut app = village();
    let hits = hits(&app, 160, 45);
    let acts: Vec<Act> = hits.iter().map(|h| h.1).collect();
    assert_eq!(
        acts,
        [Act::Menu, Act::Map, Act::Journal, Act::Help, Act::Panel]
    );
    for (r, _) in &hits {
        assert!(
            r.x >= 128 && r.right() <= 160,
            "the buttons are in the panel: {r:?}"
        );
    }
    // A click on the map does nothing.
    app.click(40, 20);
    assert!(matches!(app.stack.last(), Some(Mode::Explore)));
    // A click on Menu opens the menu, as Tab does.
    let (menu, _) = hits[0];
    app.click(menu.x + 1, menu.y + 1);
    assert!(
        matches!(app.stack.last(), Some(Mode::Menu(_))),
        "the menu opens"
    );
}

#[test]
fn the_panel_fits_every_height() {
    let app = village();
    for h in [24, 30, 34, 45, 59] {
        let shown = text(&app, 160, h);
        let side: String = shown
            .lines()
            .map(|l| l.chars().skip(128).collect::<String>() + "\n")
            .collect();
        // The demo's four in front: Mira, who can't leave during the chapter, takes the last place.
        for name in ["Wren", "Corvin", "Ilka", "Mira"] {
            assert!(side.contains(name), "{h} rows: {name} is missing\n{side}");
        }
        let buttons = hits(&app, 160, h);
        assert_eq!(buttons.len(), 5, "{h} rows: five buttons\n{side}");
        for (r, _) in buttons {
            assert!(r.bottom() < h, "{h} rows: a button below the frame: {r:?}");
        }
    }
}

/// The key that hides the panel is in its top right corner in every window, clear of the name
/// of the place however long, and a click presses it.
#[test]
fn the_panel_shows_the_key_that_hides_it() {
    let mut app = village();
    let names = [
        "Thornwick",
        "The Lighthouse, Mum and Dad's room",
        "Archivio Sommerso, Scaffali allagati",
        "Twenty letters, all.",
    ];
    for name in names {
        for (w, h) in [
            (106, 24),
            (113, 25),
            (106, 26),
            (106, 30),
            (133, 37),
            (160, 45),
        ] {
            // Hiding the panel and showing it reads the name again.
            app.session.as_mut().unwrap().field.name = name.into();
            app.surface.take_layers();
            let hits = hits(&app, w, h);
            let layers = app.surface.take_layers();
            let at = format!("{name} {w}x{h}: {hits:?}");
            // Side by side or one over the other, never one on another.
            for (i, (a, _)) in hits.iter().enumerate() {
                assert!(a.width >= 4 && a.x > w - 32 && a.right() < w, "{at}");
                let rest = &hits[i + 1..];
                assert!(rest.iter().all(|(b, _)| !a.intersects(*b)), "{at}");
            }
            let (r, _) = hits.iter().find(|h| h.1 == Act::Panel).expect("a key");
            assert_eq!((r.y, r.right()), (0, w - 1), "{at}");
            let drawn = layers.iter().filter(|l| l.area.intersects(*r)).count();
            assert_eq!(drawn, 1, "its icon and its key: {at}");
            let shown = text(&app, w, h);
            let top: Vec<char> = shown.lines().next().unwrap().chars().collect();
            // A blank or the frame's line before it, and none of the name under it.
            assert!([' ', '─'].contains(&top[usize::from(r.x) - 1]), "{at}");
            let under = &top[usize::from(r.x)..usize::from(r.right())];
            assert!(under.iter().all(|c| [' ', '\u{e000}'].contains(c)), "{at}");
            let whole = name.chars().count() <= 20;
            assert_eq!(shown.contains(name), whole, "{at}");
            app.click(r.x + r.width / 2, r.y);
            assert!(!app.ctx.settings.panel, "{at}");
            app.press(Act::Panel);
        }
    }
}

/// The date says the day and the season apart, in either language.
#[test]
fn the_date_reads_as_a_date() {
    use code2quest::game::time::{DAYS_PER_SEASON, GameTime, MINUTES_PER_DAY};
    let mut app = village();
    for (code, season, day, date) in [
        ("en", 1, 1, "Agnese, 1st of Summer"),
        ("en", 1, 21, "Gilda, 21st of Summer"),
        ("it", 1, 1, "Agnese, 1° d'Estate"),
        ("it", 1, 2, "Berta, 2 d'Estate"),
        ("it", 1, 21, "Gilda, 21 d'Estate"),
        ("it", 1, 28, "Gilda, 28 d'Estate"),
        ("it", 0, 1, "Agnese, 1° di Primavera"),
        ("it", 2, 1, "Agnese, 1° d'Autunno"),
        ("it", 3, 24, "Clelia, 24 d'Inverno"),
    ] {
        let days = season * DAYS_PER_SEASON + day - 1;
        let time = GameTime(days * MINUTES_PER_DAY + 10 * 60);
        app.session.as_mut().unwrap().g.time = time;
        let mut s = app.ctx.settings.clone();
        s.language = code.into();
        app.set_settings(s);
        let shown = text(&app, 106, 30);
        assert!(shown.contains(date), "{code}: no {date:?} in\n{shown}");
    }
}

/// In a low window, in a zone and with a long objective, everyone's HP and MP are there, with
/// three digits too, and a blank stands between a bar and its number. Whoever is in the coffin
/// still shows their MP.
#[test]
fn a_low_panel_keeps_every_number_clear_of_its_bar() {
    let mut app = village();
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert("shell_1_sold".into());
    g.start_quest("seven_shells", &content);
    g.followed = Some("seven_shells".into());
    let zoned = {
        let f = Field::enter("vale", g, &content);
        let cells = (0..f.height).flat_map(|y| (0..f.width).map(move |x| (x, y)));
        let mut cells = cells.filter(|&(x, y)| f.zone(&content, x, y).is_some());
        cells
            .find(|&(x, y)| f.walkable(x, y, &content, g))
            .expect("a zone to stand in")
    };
    app.warp("vale", zoned.0, zoned.1);
    for (xp, dead) in [(0, false), (10_000_000, false), (0, true)] {
        let g = &mut app.session.as_mut().unwrap().g;
        g.award_xp(xp, &content);
        for m in &mut g.party {
            let d = m.derive(&content);
            (m.hp, m.mp) = (d.max_hp, d.max_mp);
        }
        if dead {
            g.member_mut("corvin").unwrap().hp = 0;
        }
        let members: Vec<_> = g.active_members().into_iter().cloned().collect();
        assert_eq!(members.len(), 4);
        if xp > 0 {
            assert!(members.iter().any(|c| c.hp > 99), "three digits");
        }
        for (w, h) in [(106, 24), (106, 25), (113, 25), (106, 26), (106, 30)] {
            app.surface.take_layers();
            let shown = text(&app, w, h);
            let layers = app.surface.take_layers();
            let at = format!("{xp} XP, {w}x{h}\n{shown}");
            if dead {
                let row = shown.lines().position(|l| l.contains("In the coffin"));
                let y = row.expect("a coffin");
                let line = shown.lines().nth(y).unwrap();
                let before = line.split("In the coffin").next().unwrap();
                let after = before.chars().count() + "In the coffin".len();
                let cell = (after as u16, y as u16).into();
                let touched = layers.iter().any(|l| l.area.contains(cell));
                assert!(!touched, "the drop touches the words: {at}");
            }
            for c in &members {
                let d = c.derive(&content);
                let mut values = vec![(c.mp, d.max_mp)];
                if c.alive() {
                    values.push((c.hp, d.max_hp));
                }
                for (cur, max) in values {
                    let v = format!(" {cur}/{max}");
                    // Among the rows, the one with a clear cell before the number.
                    let clear = shown.lines().enumerate().any(|(y, l)| {
                        let l: Vec<char> = l.chars().collect();
                        let v: Vec<char> = v.chars().collect();
                        (usize::from(w) - 32..l.len().saturating_sub(v.len() - 1)).any(|x| {
                            l[x..].starts_with(&v)
                                && (x..x + v.len()).all(|x| {
                                    let cell = (x as u16, y as u16).into();
                                    !layers.iter().any(|l| l.area.contains(cell))
                                })
                        })
                    });
                    assert!(clear, "{}:{v} is missing or touched: {at}", c.name);
                }
            }
        }
    }
}

#[test]
fn messages_fill_spare_rows_wrapped() {
    let mut app = village();
    let long = "News: grey blight in the barley north of the mill, and the farmers are worried.";
    app.session.as_mut().unwrap().log.push_back(long.into());
    // A tall screen leaves rows between the quest and the map.
    let side: String = text(&app, 160, 59)
        .lines()
        .map(|l| {
            l.chars()
                .skip(129)
                .collect::<String>()
                .trim_end()
                .to_string()
                + "\n"
        })
        .collect();
    assert!(side.contains("News: grey blight in the"), "{side}");
    assert!(
        side.contains("worried."),
        "the message wraps instead of being cut:\n{side}"
    );
}

#[test]
fn the_date_fits_the_panel_in_every_language() {
    use code2quest::game::time::{DAYS_PER_SEASON, GameTime, MINUTES_PER_DAY};
    let mut app = village();
    for code in ["en", "it"] {
        let mut s = app.ctx.settings.clone();
        s.language = code.into();
        app.ctx.set_settings(s);
        // The last week of each season: every weekday with every season, two-digit days.
        let days = (0..4).flat_map(|s| {
            (DAYS_PER_SEASON - 7..DAYS_PER_SEASON).map(move |d| s * DAYS_PER_SEASON + d)
        });
        for day in days {
            let session = app.session.as_mut().unwrap();
            session.g.time = GameTime(day * MINUTES_PER_DAY + 10 * 60);
            let date = session.g.time.short();
            let shown = text(&app, 160, 45);
            assert!(
                shown.lines().any(|l| l.contains(&date)),
                "{code}: {date:?} does not fit the panel"
            );
        }
    }
}

#[test]
fn a_place_name_too_long_for_the_panel_ends_in_an_ellipsis_between_words() {
    // On 80x24 the name stands in full on the status line; the panel's top edge is shorter.
    let mut app = village();
    let mut s = app.ctx.settings.clone();
    s.language = "it".into();
    app.ctx.set_settings(s);
    app.warp("archive_gate", 8, 12);
    let full = "Porta dell'Archivio Sommerso";
    assert_eq!(app.session.as_ref().unwrap().field.name, full);
    let mut cut = 0;
    for (w, h) in [(80, 24), (120, 34), (160, 45), (227, 64)] {
        let shown = text(&app, w, h);
        let line = shown
            .lines()
            .find(|l| l.contains("Porta"))
            .unwrap_or_else(|| panic!("{w}x{h}: no place name in\n{shown}"));
        let from = line.find("Porta").unwrap();
        let name = line[from..]
            // The frame's line, or the picture of the key that hides the panel.
            .split(['─', '│', '\u{e000}'])
            .next()
            .and_then(|l| l.split("  ").next())
            .unwrap()
            .trim_end();
        if name != full {
            cut += 1;
            let kept = name
                .strip_suffix('…')
                .unwrap_or_else(|| panic!("{w}x{h}: {name:?} is cut without an ellipsis"));
            assert!(
                full.starts_with(&format!("{kept} ")),
                "{w}x{h}: {name:?} is cut in the middle of a word"
            );
        }
    }
    assert!(cut > 0, "the name is too long somewhere");
}
