//! The making of the hero, a full screen for each choice: every question whole and nothing
//! cut or on top of something else at the sizes people play at, Back to any earlier choice
//! with everything still chosen, and the look the player picked whatever the class.

use code2quest::app::create::{Create, Page, fit};
use code2quest::app::{App, Click, Ctx, MIN_SIZE, Mode, Settings, demo};
use code2quest::content::{Attr, Stats};
use code2quest::game::GameState;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::lang::tr;
use code2quest::render::{font, png};
use code2quest::ui;
use code2quest::web::proto::grid_for;
use ratatui::layout::Rect;
use std::collections::BTreeMap;

/// The smallest grid there is, a terminal, a phone on its side, and the windows of laptops
/// and large screens.
fn sizes() -> Vec<(u16, u16)> {
    let windows = [
        (844, 390),
        (1366, 768),
        (1536, 864),
        (1920, 1080),
        (1280, 720),
        (1366, 640),
        (1920, 950),
        (800, 600),
    ];
    let grids = windows.map(|(w, h)| {
        let (cols, rows, _) = grid_for(w, h, 100, 0);
        (cols, rows)
    });
    [MIN_SIZE, (100, 30)].into_iter().chain(grids).collect()
}

/// The questions, in the order they are asked.
const QUESTIONS: [[&str; 2]; 6] = [
    ["What is the little one's name?", "Come si chiama?"],
    ["What do you look like?", "Che aspetto hai?"],
    [
        "Who did you want to be when you grew up?",
        "Da grande, chi volevi diventare?",
    ],
    [
        "Where did you grow up on Saltmere?",
        "Dove hai passato l'infanzia, a Saltmere?",
    ],
    [
        "How do you want to spend your points?",
        "Come vuoi distribuire i punti?",
    ],
    ["Is this you?", "Sei tu?"],
];

fn ctx(lang: &str) -> Ctx {
    let mut ctx = Ctx::boot(None).expect("content loads");
    ctx.set_settings(Settings {
        effects: false,
        language: lang.into(),
        ..Settings::default()
    });
    ctx
}

/// The creator on its own, on the name.
fn alone(lang: &str) -> App {
    let mut app = App::new(ctx(lang));
    let c = Create::new(&app);
    app.stack = vec![Mode::Create(Box::new(c))];
    app
}

fn create(app: &App) -> &Create {
    match app.stack.last() {
        Some(Mode::Create(c)) => c,
        _ => panic!("the creator is not on top"),
    }
}

fn creating(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Create(_)))
}

fn tick(app: &mut App, n: usize) {
    for _ in 0..n {
        app.tick();
    }
}

fn enter(app: &mut App) {
    app.key(KeyEvent::from(KeyCode::Enter));
    app.tick();
}

fn esc(app: &mut App) {
    app.key(KeyEvent::from(KeyCode::Esc));
    app.tick();
}

/// The screen as laid out on a grid of `cols` x `rows` cells.
fn page_on(app: &App, cols: u16, rows: u16) -> Page {
    let (_, c, r) = fit(Rect::new(0, 0, cols, rows));
    app.ctx.enter_lang();
    create(app).page(app, c, r)
}

fn page(app: &App) -> Page {
    page_on(app, 100, 26)
}

/// The question at the top.
fn asks(app: &App) -> String {
    page(app).words[0].1.clone()
}

fn says(p: &Page, words: &str) -> bool {
    p.words.iter().any(|(_, w)| w == words)
}

/// Nothing past the edges, and no text on another.
fn assert_clean(p: &Page, at: &str) {
    use code2quest::render::png::{CH, CW};
    let (cols, rows) = (p.canvas.width / CW, p.canvas.height / CH);
    for (i, (r, w)) in p.words.iter().enumerate() {
        assert!(
            usize::from(r.right()) <= cols && usize::from(r.bottom()) <= rows,
            "{at}: {w:?} at {r:?} runs off {cols}x{rows}"
        );
        for (q, v) in &p.words[..i] {
            assert!(!r.intersects(*q), "{at}: {w:?} {r:?} over {v:?} {q:?}");
        }
    }
}

/// All six attributes on the screen, one to a row and one under the other: the whole name,
/// its value in `stats` right beside it, `gap` cells at most and then the whole of what it
/// does, on as many lines as it takes, with nothing drawn in between.
fn assert_attributes(p: &Page, stats: &Stats, gap: u16, at: &str) {
    use code2quest::render::png::{CH, CW};
    let name_w = Attr::ALL
        .map(|a| a.long().chars().count())
        .into_iter()
        .max();
    let name_w = name_w.unwrap() as u16;
    let all: Vec<&str> = p.words.iter().map(|(_, w)| w.as_str()).collect();
    let text = all.join(" ");
    let names = Attr::ALL.map(|a| {
        p.words
            .iter()
            .find(|(_, w)| w == a.long())
            .unwrap_or_else(|| panic!("{at}: no {}: {text}", a.long()))
            .0
    });
    for (k, a) in Attr::ALL.into_iter().enumerate() {
        let r = names[k];
        assert_eq!(r.x, names[0].x, "{at}: {} out of the column", a.long());
        assert!(
            k == 0 || r.y > names[k - 1].y,
            "{at}: {} under the one before",
            a.long()
        );
        let mut row: Vec<_> = p
            .words
            .iter()
            .filter(|(q, _)| q.y == r.y && q.x > r.x)
            .collect();
        row.sort_by_key(|(q, _)| q.x);
        let (value, v) = row[0];
        assert_eq!(v.trim(), stats.get(a).to_string(), "{at}: {}", a.long());
        assert!(
            value.x <= r.x + name_w + 1,
            "{at}: {} and its value",
            a.long()
        );
        let about = row[row.len() - 1].0;
        // Its lines under each other, up to the next attribute.
        let end = names.get(k + 1).map_or(u16::MAX, |n| n.y);
        let lines: Vec<&str> = (r.y..end)
            .map_while(|y| {
                let here = |(q, _): &&(Rect, String)| q.y == y && q.x == about.x;
                p.words.iter().find(here).map(|(_, w)| w.as_str())
            })
            .collect();
        assert_eq!(lines.join(" "), a.brief(), "{at}: {}", a.long());
        assert!(
            about.x <= value.right() + gap,
            "{at}: {} and what it does",
            a.long()
        );
        for y in usize::from(r.y) * CH..usize::from(r.bottom()) * CH {
            for x in usize::from(r.x) * CW..usize::from(about.x) * CW {
                let cell = ratatui::layout::Position::new((x / CW) as u16, r.y);
                let word = p.words.iter().any(|(q, _)| q.contains(cell));
                let empty = p.canvas.get(x, y) == code2quest::ui::INK;
                assert!(word || empty, "{at}: something beside {}", a.long());
            }
        }
    }
}

#[test]
fn every_choice_has_a_screen_with_nothing_cut_at_every_size() {
    for (l, lang) in ["en", "it"].into_iter().enumerate() {
        let mut app = alone(lang);
        app.ctx.enter_lang();
        // The longest name there can be.
        for _ in 0..12 {
            app.key(KeyEvent::from(KeyCode::Char('M')));
        }
        let choices = [
            1,
            1,
            app.ctx.content.classes.len(),
            app.ctx.content.backgrounds.len(),
            6,
            2,
        ];
        for (step, question) in QUESTIONS.iter().enumerate() {
            for k in 0..choices[step] {
                for (cols, rows) in sizes() {
                    let at = format!("{lang} {cols}x{rows} step {step} choice {k}");
                    let p = page_on(&app, cols, rows);
                    assert_eq!(p.words[0].1, question[l], "{at}");
                    assert_clean(&p, &at);
                    let back = format!("Esc: {}", tr("back"));
                    assert!(says(&p, &back), "{at}: the way back");
                    let c = &app.ctx.content;
                    // Every list has come round to its first when its screen is left.
                    let (class, first) = (c.classes[0].base, c.backgrounds[0].bonus);
                    let shown = match step {
                        2 => Some((c.classes[k].base, 2)),
                        3 => Some((class + c.backgrounds[k].bonus, 5)),
                        4 => Some((class + first, 13)),
                        5 => Some((class + first, 2)),
                        _ => None,
                    };
                    if let Some((stats, gap)) = shown {
                        assert_attributes(&p, &stats, gap, &at);
                    }
                    // The words of the one chosen, all of them.
                    let told = match step {
                        2 => format!("{} {}", c.classes[k].role, c.classes[k].description),
                        3 => c.backgrounds[k].description.clone(),
                        _ => String::new(),
                    };
                    let text = p.words.iter().map(|(_, w)| w.as_str());
                    let text = text.collect::<Vec<_>>().join(" ");
                    assert!(text.contains(&told), "{at}: {told:?} is not in {text:?}");
                }
                if choices[step] > 1 {
                    app.press(Act::Down);
                }
            }
            if step < 5 {
                enter(&mut app);
            }
        }
    }
}

#[test]
fn no_list_of_the_steps_is_shown() {
    let mut app = alone("en");
    for _ in 0..6 {
        let p = page(&app);
        for (_, w) in &p.words {
            assert!(!w.contains('·') && !w.starts_with("1 "), "{w}");
        }
        enter(&mut app);
    }
}

#[test]
fn the_origin_shows_what_it_adds_beside_every_attribute() {
    let mut app = alone("en");
    for _ in 0..3 {
        enter(&mut app);
    }
    let content = app.ctx.content.clone();
    for b in &content.backgrounds {
        let p = page(&app);
        assert!(says(&p, &b.name));
        for a in Attr::ALL {
            let row = p.words.iter().find(|(_, w)| w == a.long()).unwrap().0.y;
            let plus = p
                .words
                .iter()
                .find(|(r, w)| r.y == row && w.starts_with('+'))
                .map(|(_, w)| w.clone());
            let more = b.bonus.get(a);
            assert_eq!(plus, (more > 0).then(|| format!("+{more}")), "{}", b.id);
        }
        app.press(Act::Down);
    }
}

#[test]
fn the_same_hair_whatever_the_class() {
    let look = {
        let app = alone("en");
        let hair = |i: usize| {
            app.ctx
                .content
                .look(|part| if part == "hair" { i } else { 0 })
        };
        [hair(0), hair(1)]
    };
    let classes = Ctx::boot(None).unwrap().content.classes.len();
    for (picked, look) in look.iter().enumerate() {
        for class in 0..classes {
            let mut app = alone("en");
            enter(&mut app);
            for _ in 0..picked {
                app.press(Act::Right);
            }
            enter(&mut app);
            for _ in 0..class {
                app.press(Act::Down);
            }
            while creating(&app) {
                enter(&mut app);
            }
            let g = &app.session.as_ref().expect("the game began").g;
            assert_eq!(g.hero().class, app.ctx.content.classes[class].id);
            assert_eq!(&g.hero().recolor, look, "class {class}, hair {picked}");
        }
    }
}

/// Through the opening's frames to the next time it asks for the hero.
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

/// A new game of the real story, on the name.
fn story() -> App {
    story_in("en")
}

fn story_in(lang: &str) -> App {
    let mut app = App::new(ctx(lang));
    tick(&mut app, 30);
    app.press(Act::Confirm);
    tick(&mut app, 3);
    read_on(&mut app);
    app
}

#[test]
fn back_goes_to_the_choice_before_even_when_an_earlier_frame_asked_for_it() {
    let mut app = story();
    let q = |i: usize| QUESTIONS[i][0].to_string();
    assert_eq!(asks(&app), q(0));
    for c in "Ilka".chars() {
        app.key(KeyEvent::from(KeyCode::Char(c)));
    }
    enter(&mut app);
    assert!(!creating(&app), "the frame comes back after the name");
    read_on(&mut app);
    assert_eq!(asks(&app), q(1));
    app.press(Act::Right);
    enter(&mut app);
    read_on(&mut app);
    // The third class, the second origin, a point in the first attribute.
    app.press(Act::Down);
    app.press(Act::Down);
    enter(&mut app);
    app.press(Act::Down);
    enter(&mut app);
    app.press(Act::Right);
    enter(&mut app);
    assert_eq!(asks(&app), q(5));
    let last = page(&app).words;

    // Back from every screen to the first, across the story's frames.
    for i in (0..5).rev() {
        esc(&mut app);
        assert_eq!(asks(&app), q(i));
    }
    // A change there, and straight back to where the first Esc was pressed, without the
    // story in between.
    app.key(KeyEvent::from(KeyCode::Char('s')));
    enter(&mut app);
    assert!(creating(&app), "the story is not told again");
    assert_eq!(asks(&app), q(5));
    let mut again = page(&app).words;
    let name = again
        .iter_mut()
        .find(|(_, w)| w == "Ilkas")
        .expect("the name");
    name.1 = "Ilka".into();
    let words = |v: &[(Rect, String)]| v.iter().map(|(_, w)| w.clone()).collect::<Vec<_>>();
    assert_eq!(words(&again), words(&last), "everything still chosen");

    // Between the choices of one frame it is one screen at a time.
    for i in (2..5).rev() {
        esc(&mut app);
        assert_eq!(asks(&app), q(i));
    }
    for i in 3..6 {
        enter(&mut app);
        assert_eq!(asks(&app), q(i));
    }
    // From the points to the look and back: the points, not the last screen.
    app.press(Act::Down);
    enter(&mut app);
    for i in (1..4).rev() {
        esc(&mut app);
        assert_eq!(asks(&app), q(i));
    }
    enter(&mut app);
    assert_eq!(asks(&app), q(4), "back where the first Esc was pressed");
    enter(&mut app);
    assert_eq!(asks(&app), q(5));

    // "I want to change something." goes to the points, and Back from there.
    app.press(Act::Down);
    enter(&mut app);
    assert_eq!(asks(&app), q(4));
    esc(&mut app);
    assert_eq!(asks(&app), q(3));
    for _ in 0..3 {
        enter(&mut app);
    }
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.hero().name, "Ilkas");
    assert_eq!(g.hero().class, app.ctx.content.classes[2].id);
}

/// The bag of a new game: what everyone starts with, and `keepsake`.
fn first_bag(app: &App, keepsake: Option<&str>) -> BTreeMap<String, u32> {
    let mut bag = BTreeMap::new();
    let start = app.ctx.content.start.items.iter().map(String::as_str);
    for item in start.chain(keepsake) {
        *bag.entry(item.to_string()).or_default() += 1;
    }
    bag
}

#[test]
fn a_new_game_has_the_keepsake_of_the_chosen_origin_and_no_other() {
    let origins = Ctx::boot(None).unwrap().content.backgrounds.clone();
    for (i, origin) in origins.iter().enumerate() {
        let mut app = story();
        let bag = |app: &App| app.session.as_ref().unwrap().g.inventory.clone();
        assert_eq!(bag(&app), first_bag(&app, None), "nobody is chosen yet");
        // The name, the look and the class as they are, then this origin.
        for question in &QUESTIONS[..3] {
            assert_eq!(asks(&app), question[0]);
            enter(&mut app);
            read_on(&mut app);
        }
        assert_eq!(asks(&app), QUESTIONS[3][0]);
        for _ in 0..i {
            app.press(Act::Down);
        }
        while creating(&app) {
            enter(&mut app);
        }
        let wanted = first_bag(&app, origin.item.as_deref());
        assert_eq!(bag(&app), wanted, "{}", origin.id);
    }
}

/// A story whose opening does not ask for the hero: the creator's own screens come first, and
/// the hero they make is the one who plays.
#[test]
fn without_an_opening_that_asks_the_keepsake_comes_from_the_creator() {
    let mut app = alone("en");
    app.ctx.content.start.scene.clear();
    while creating(&app) {
        enter(&mut app);
    }
    let origin = app.ctx.content.backgrounds[0].item.clone();
    let wanted = first_bag(&app, origin.as_deref());
    assert_eq!(app.session.as_ref().unwrap().g.inventory, wanted);
}

#[test]
fn back_from_the_name_asks_before_the_title() {
    let mut app = story();
    esc(&mut app);
    assert_eq!(asks(&app), "Go back to the title screen?");
    // No is under the cursor; Esc is no too.
    enter(&mut app);
    assert_eq!(asks(&app), QUESTIONS[0][0]);
    esc(&mut app);
    esc(&mut app);
    assert_eq!(asks(&app), QUESTIONS[0][0]);
    esc(&mut app);
    app.press(Act::Up);
    enter(&mut app);
    tick(&mut app, 60);
    assert!(matches!(app.stack.last(), Some(Mode::Title(_))));
}

/// Click in the middle of what the screen numbers `what`.
fn click(app: &mut App, what: impl Fn(&App, usize) -> bool) {
    let _ = demo::render(app, 213, 60);
    let hits = app.hits.borrow().clone();
    let r = hits
        .iter()
        .find(|(_, c)| matches!(c, Click::Pick(i) if what(app, *i)))
        .expect("something to click")
        .0;
    app.click(r.x + r.width / 2, r.y + r.height / 2);
    app.tick();
}

#[test]
fn the_mouse_does_it_all() {
    const NEXT: usize = 1000;
    const BACK: usize = 1001;
    let mut app = alone("en");
    let next = |app: &mut App| click(app, |_, i| i == NEXT);
    next(&mut app);
    assert_eq!(asks(&app), QUESTIONS[1][0]);
    let hair = |app: &App| app.ctx.content.appearances[1].name.clone();
    click(&mut app, |_, i| i == 1);
    assert!(says(&page(&app), &hair(&app)), "the second hair");
    next(&mut app);
    click(&mut app, |_, i| i == 3);
    next(&mut app);
    click(&mut app, |_, i| i == BACK);
    assert_eq!(asks(&app), QUESTIONS[2][0]);
    next(&mut app);
    click(&mut app, |_, i| i == 1);
    next(&mut app);
    // More of the first attribute, twice, and one back.
    for i in [1, 1, 0] {
        click(&mut app, |_, k| k == i);
    }
    assert!(says(&page(&app), "Points left: 3"));
    next(&mut app);
    // Not me yet; then me.
    click(&mut app, |_, i| i == 1);
    assert_eq!(asks(&app), QUESTIONS[4][0]);
    next(&mut app);
    click(&mut app, |_, i| i == 0);
    assert!(!creating(&app));
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.hero().class, app.ctx.content.classes[3].id);
}

/// The confirm key's words at the foot, clicked.
fn click_confirm(app: &mut App) {
    click(app, |_, i| i == 1000);
}

/// A click on the confirm key does what the key does: with "I want to change something."
/// under the cursor it goes to the points, not into the game.
#[test]
fn a_click_on_confirm_takes_the_answer_under_the_cursor_at_the_end() {
    let mut app = alone("en");
    for _ in 0..5 {
        enter(&mut app);
    }
    assert_eq!(asks(&app), QUESTIONS[5][0]);
    app.press(Act::Down);
    assert!(says(&page(&app), "I want to change something."));
    click_confirm(&mut app);
    assert!(creating(&app), "the game did not begin");
    assert_eq!(asks(&app), QUESTIONS[4][0]);
    click_confirm(&mut app);
    assert_eq!(asks(&app), QUESTIONS[5][0]);
    click_confirm(&mut app);
    assert!(!creating(&app) && app.session.is_some(), "yes, that's me");
}

/// And with Yes under the cursor it does go back to the title.
#[test]
fn a_click_on_confirm_takes_the_answer_under_the_cursor_about_the_title() {
    let mut app = alone("en");
    esc(&mut app);
    assert_eq!(asks(&app), "Go back to the title screen?");
    click_confirm(&mut app);
    assert_eq!(asks(&app), QUESTIONS[0][0], "No is under the cursor first");
    esc(&mut app);
    app.press(Act::Up);
    click_confirm(&mut app);
    tick(&mut app, 60);
    assert!(matches!(app.stack.last(), Some(Mode::Title(_))));
}

/// Every letter with its shape. Two letters drawn alike read as the first of them.
fn letters() -> &'static [(char, [u8; 8])] {
    static LETTERS: std::sync::OnceLock<Vec<(char, [u8; 8])>> = std::sync::OnceLock::new();
    LETTERS.get_or_init(|| {
        ('!'..='~')
            .chain("àèéìòùÀÈÉÌÒÙ·◂▸▴▾’…".chars())
            .filter_map(|ch| Some((ch, shape(ch)?)))
            .collect()
    })
}

fn shape(ch: char) -> Option<[u8; 8]> {
    let row = |r: &str| {
        let dots = r.chars().enumerate();
        dots.fold(0, |m, (x, b)| m | u8::from(b == '#') << x)
    };
    Some(font::glyph(ch)?.map(row))
}

/// `text` as `read` finds it on a picture.
fn as_read(text: &str) -> String {
    let same = |ch: char| {
        let bits = shape(ch).unwrap_or_else(|| panic!("{ch} is not in the font"));
        letters().iter().find(|(_, l)| *l == bits).unwrap().0
    };
    let read = |c: char| if c == ' ' { ' ' } else { same(c) };
    text.chars().map(read).collect()
}

/// The creator as the player sees it on `cols` x `rows` cells, in the letters drawn: one
/// string a row. What is larger than the rest (the question, the name) does not read.
fn read(app: &App, (cols, rows): (u16, u16)) -> Vec<String> {
    app.surface.take_layers();
    let _ = demo::render(app, cols, rows);
    let layers = app.surface.take_layers();
    assert_eq!(layers.len(), 1, "one picture");
    let c = &layers[0].canvas;
    let (k, cols, rows) = fit(Rect::new(0, 0, cols, rows));
    let (k, cols, rows) = (usize::from(k), usize::from(cols), usize::from(rows));
    assert_eq!(
        (c.width, c.height),
        (cols * png::CW * k, rows * png::CH * k)
    );
    let inks = [ui::TEXT, ui::LEMON, ui::GREEN, ui::RUNE, ui::DIM];
    let cell = |col: usize, row: usize| {
        let mut bits = [0u8; 8];
        for (y, b) in bits.iter_mut().enumerate() {
            for x in 0..png::CW {
                let p = c.get((col * png::CW + x) * k, (row * png::CH + 2 + y) * k);
                *b |= u8::from(inks.contains(&p)) << x;
            }
        }
        if bits == [0; 8] {
            return ' ';
        }
        let letter = letters().iter().find(|(_, l)| *l == bits);
        letter.map_or('\u{fffd}', |(ch, _)| *ch)
    };
    (0..rows)
        .map(|row| (0..cols).map(|col| cell(col, row)).collect())
        .collect()
}

fn find(rows: &[String], what: &str) -> Option<(usize, usize)> {
    let what = as_read(what);
    rows.iter()
        .enumerate()
        .find_map(|(y, r)| r.find(&what).map(|i| (y, r[..i].chars().count())))
}

/// One space between words.
fn close_up(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whether one row reads `words`, however far apart.
fn on_a_row(rows: &[String], words: &str) -> bool {
    let words = as_read(words);
    rows.iter().any(|r| close_up(r).contains(&words))
}

/// The words of a choice, from where `text` starts, whole, to the foot.
fn assert_told(rows: &[String], text: &str, at: &str) {
    let start = text.split(' ').take(3).collect::<Vec<_>>().join(" ");
    let screen = rows.join("\n");
    let (y, x) = find(rows, &start).unwrap_or_else(|| panic!("{at}: no {start}\n{screen}"));
    let all: Vec<String> = rows[y..]
        .iter()
        .map(|r| r.chars().skip(x).collect())
        .collect();
    let all = close_up(&all.join(" "));
    assert!(all.contains(&as_read(text)), "{at}: {text}\n{screen}");
}

/// The keys at the foot, all of them and whole, on one row.
fn assert_keys(app: &App, rows: &[String], keys: &[(&str, &str)], at: &str) {
    let cap = |a: Act| {
        let l = app.ctx.keys.label(a);
        l[..1].to_uppercase() + &l[1..]
    };
    let mut want: Vec<String> = keys.iter().map(|(k, w)| format!("{k}: {w}")).collect();
    want.push(format!("{}: {}", cap(Act::Confirm), tr("confirm")));
    want.push(format!("{}: {}", cap(Act::Cancel), tr("back")));
    let row = close_up(&rows[rows.len() - 2]);
    assert_eq!(row, as_read(&want.join(" ")), "{at}: the keys");
}

/// The choice under the cursor is in sight, and the arrows after the names say whether
/// there are more above and below.
fn assert_chosen(rows: &[String], names: &[String], i: usize, at: &str) {
    let screen = rows.join("\n");
    let (_, x) = find(rows, &format!("▸ {}", names[i]))
        .unwrap_or_else(|| panic!("{at}: {} is not in sight\n{screen}", names[i]));
    let list: Vec<String> = rows
        .iter()
        .map(|r| r.chars().skip(x + 2).collect())
        .collect();
    let seen = |n: &String| {
        let n = as_read(n) + " ";
        list.iter().any(|r| r.starts_with(&n))
    };
    let column = x + 2 + names.iter().map(|n| n.chars().count()).max().unwrap() + 1;
    let arrow = |a: char| rows.iter().any(|r| r.chars().nth(column) == Some(a));
    let (above, below) = (names[..i].iter().all(seen), names[i..].iter().all(seen));
    assert_eq!(arrow('▴'), !above, "{at}: above\n{screen}");
    assert_eq!(arrow('▾'), !below, "{at}: below\n{screen}");
}

/// On the pictures themselves, at every size: the keys whole, each part of the look with all
/// its options, each class and origin reached and read to its last word, and a point put on
/// each attribute.
#[test]
fn every_choice_can_be_reached_and_read() {
    for (l, lang) in ["en", "it"].into_iter().enumerate() {
        let mut app = story_in(lang);
        app.ctx.enter_lang();
        let c = app.ctx.content.clone();
        let choose = (tr("Up and Down"), tr("choose"));
        let change = (tr("Left and Right"), tr("change"));
        let each = |app: &App, step: &str, check: &dyn Fn(&[String], &str)| {
            for size in sizes() {
                check(&read(app, size), &format!("{lang} {size:?} {step}"));
            }
        };
        let next = |app: &mut App, i: usize| {
            enter(app);
            read_on(app);
            assert_eq!(asks(app), QUESTIONS[i][l]);
        };

        assert_eq!(asks(&app), QUESTIONS[0][l]);
        each(&app, "name", &|rows, at| {
            assert_keys(&app, rows, &[(tr("Backspace"), tr("delete"))], at);
        });

        next(&mut app, 1);
        let mut parts: Vec<&str> = Vec::new();
        for a in &c.appearances {
            if !parts.contains(&a.part.as_str()) {
                parts.push(&a.part);
            }
        }
        for part in &parts {
            let title = match *part {
                "hair" => tr("Hair"),
                "skin" => tr("Skin"),
                "tunic" => tr("Tunic"),
                p => panic!("{p} has no name"),
            };
            for a in c.appearances.iter().filter(|a| a.part == *part) {
                each(&app, "look", &|rows, at| {
                    assert_keys(&app, rows, &[choose, change], at);
                    let screen = rows.join("\n");
                    let (y, _) = find(rows, &format!("▸ {title}"))
                        .unwrap_or_else(|| panic!("{at}: {title}\n{screen}"));
                    let option = format!("◂ {} ▸", a.name);
                    assert!(
                        on_a_row(&rows[y + 1..y + 2], &option),
                        "{at}: {option}\n{screen}"
                    );
                });
                app.press(Act::Right);
            }
            app.press(Act::Down);
        }

        next(&mut app, 2);
        let names: Vec<String> = c.classes.iter().map(|k| k.name.clone()).collect();
        let mut reached = Vec::new();
        for _ in 0..names.len() {
            let rows = read(&app, MIN_SIZE);
            let i = (0..names.len())
                .find(|&i| find(&rows, &format!("▸ {}", names[i])).is_some())
                .unwrap_or_else(|| panic!("{lang} class\n{}", rows.join("\n")));
            reached.push(i);
            let class = &c.classes[i];
            each(&app, "class", &|rows, at| {
                assert_keys(&app, rows, &[choose], at);
                assert_chosen(rows, &names, i, at);
                assert_told(rows, &class.role, at);
                assert_told(rows, &class.description, at);
                for a in Attr::ALL {
                    let row = format!("{} {} {}", a.long(), class.base.get(a), a.brief());
                    assert!(on_a_row(rows, &row), "{at}: {row}\n{}", rows.join("\n"));
                }
            });
            app.press(Act::Down);
        }
        reached.sort_unstable();
        assert_eq!(reached, (0..names.len()).collect::<Vec<_>>(), "{lang}");
        let class = &c.classes[c.classes.iter().position(|k| k.id == "warrior").unwrap()];
        while find(&read(&app, MIN_SIZE), &format!("▸ {}", class.name)).is_none() {
            app.press(Act::Down);
        }

        next(&mut app, 3);
        let names: Vec<String> = c.backgrounds.iter().map(|b| b.name.clone()).collect();
        for (i, b) in c.backgrounds.iter().enumerate() {
            let stats = GameState::hero_base(class.base, b.bonus, Stats::default());
            each(&app, "origin", &|rows, at| {
                assert_keys(&app, rows, &[choose], at);
                assert_chosen(rows, &names, i, at);
                assert_told(rows, &b.description, at);
                for a in Attr::ALL {
                    let plus = match b.bonus.get(a) {
                        0 => String::new(),
                        n => format!("{n:+} "),
                    };
                    let row = format!("{} {} {plus}{}", a.long(), stats.get(a), a.brief());
                    assert!(on_a_row(rows, &row), "{at}: {row}\n{}", rows.join("\n"));
                }
            });
            app.press(Act::Down);
        }

        next(&mut app, 4);
        let stats = class.base + c.backgrounds[0].bonus;
        for a in Attr::ALL {
            // The point goes to the attribute under the cursor, on its own row.
            app.press(Act::Right);
            each(&app, "points", &|rows, at| {
                assert_keys(&app, rows, &[choose, change], at);
                let (name, v) = (a.long(), stats.get(a) + 1);
                let row = format!("▸ {name} {v} +1 - + {}", a.brief());
                assert!(on_a_row(rows, &row), "{at}: {row}\n{}", rows.join("\n"));
            });
            app.press(Act::Left);
            app.press(Act::Down);
        }

        next(&mut app, 5);
        for i in 0..2 {
            each(&app, "summary", &|rows, at| {
                assert_keys(&app, rows, &[choose], at);
                let answers = [tr("Yes, that's me."), tr("I want to change something.")];
                assert!(on_a_row(rows, &format!("▸ {}", answers[i])), "{at}");
                assert!(on_a_row(rows, answers[1 - i]), "{at}");
                for a in Attr::ALL {
                    let row = format!("{} {} {}", a.long(), stats.get(a), a.brief());
                    assert!(on_a_row(rows, &row), "{at}: {row}\n{}", rows.join("\n"));
                }
            });
            app.press(Act::Down);
        }
    }
}

/// With more classes and origins than any screen has room for, the list scrolls to keep the
/// one under the cursor in sight.
#[test]
fn a_list_too_long_for_the_screen_scrolls() {
    let mut app = alone("en");
    let c = &mut app.ctx.content;
    let many = |i: usize| char::from(b'A' + i as u8);
    c.classes = (0..26)
        .map(|i| {
            let mut k = c.classes[i % c.classes.len()].clone();
            k.name = format!("Class {}", many(i));
            k
        })
        .collect();
    c.backgrounds = (0..26)
        .map(|i| {
            let mut b = c.backgrounds[i % c.backgrounds.len()].clone();
            b.name = format!("Origin {}", many(i));
            b
        })
        .collect();
    let c = c.clone();
    let classes: Vec<String> = c.classes.iter().map(|k| k.name.clone()).collect();
    let origins: Vec<String> = c.backgrounds.iter().map(|b| b.name.clone()).collect();
    enter(&mut app);
    enter(&mut app);
    for names in [classes, origins] {
        for i in 0..names.len() {
            for size in sizes() {
                assert_chosen(&read(&app, size), &names, i, &format!("{size:?}"));
            }
            app.press(Act::Down);
        }
        enter(&mut app);
    }
}

#[test]
fn what_an_attribute_does_is_told_in_italian_too() {
    let told = |lang: &str| {
        ctx(lang).enter_lang();
        Attr::ALL.map(|a| a.brief())
    };
    for (en, it) in told("en").into_iter().zip(told("it")) {
        assert_ne!(en, it, "translated");
    }
}

/// The hero as drawn on the page: its pixels, without the background, the words and the
/// attributes, which stand to its right.
fn figure(p: &Page) -> Vec<Option<code2quest::render::Rgb>> {
    use code2quest::render::png::{CH, CW};
    let c = &p.canvas;
    let table = p.words.iter().find(|(_, w)| w == Attr::ALL[0].long());
    let right = table.map_or(c.width, |(r, _)| usize::from(r.x) * CW);
    let mut out = Vec::new();
    for y in 0..c.height {
        for x in 0..right {
            let (cx, cy) = ((x / CW) as u16, (y / CH) as u16);
            let word = p
                .words
                .iter()
                .any(|(r, _)| r.contains(ratatui::layout::Position { x: cx, y: cy }));
            let px = c.get(x, y);
            out.push((!word && px != code2quest::ui::INK).then_some(px));
        }
    }
    out
}

/// In a new game the hero has plain clothes, on the look and at the end, and each of the six
/// tunics shows well on them.
#[test]
fn the_story_shows_plain_clothes_and_every_tunic_on_them() {
    let mut app = story();
    assert!(app.ctx.content.opening_creates_hero());
    enter(&mut app);
    read_on(&mut app);
    assert_eq!(asks(&app), QUESTIONS[1][0]);
    let tunics = app.ctx.content.appearances.iter();
    let tunics = tunics.filter(|a| a.part == "tunic").count();
    assert_eq!(tunics, 6);
    let all_differ = |looks: &[Vec<Option<code2quest::render::Rgb>>], at: &str| {
        for (i, a) in looks.iter().enumerate() {
            let drawn = a.iter().flatten().count();
            for (j, b) in looks[..i].iter().enumerate() {
                let changed = a.iter().zip(b).filter(|(x, y)| x != y).count();
                assert!(
                    changed * 10 >= drawn,
                    "{at}: tunics {j} and {i} differ in {changed} pixels of {drawn}"
                );
            }
        }
    };
    let plain = code2quest::content::HERO_SPRITE;
    assert_eq!(create(&app).sprite(&app), plain);
    app.press(Act::Down);
    let mut looks = Vec::new();
    for _ in 0..tunics {
        looks.push(figure(&page(&app)));
        app.press(Act::Right);
    }
    all_differ(&looks, "look");
    assert!(figure(&page(&app)) == looks[0], "and round again");

    // The mage, whose own clothes are nothing like these.
    enter(&mut app);
    read_on(&mut app);
    app.press(Act::Down);
    assert_ne!(app.ctx.content.classes[1].hero_sprite(), plain);
    for _ in 0..3 {
        enter(&mut app);
    }
    let mut looks = Vec::new();
    for _ in 0..tunics {
        assert_eq!(asks(&app), QUESTIONS[5][0]);
        assert_eq!(create(&app).sprite(&app), plain);
        looks.push(figure(&page(&app)));
        // Back to the look, the next tunic, and straight here again, in the same moment.
        for _ in 0..4 {
            app.key(KeyEvent::from(KeyCode::Esc));
        }
        assert_eq!(asks(&app), QUESTIONS[1][0]);
        app.press(Act::Down);
        app.press(Act::Right);
        app.key(KeyEvent::from(KeyCode::Enter));
    }
    all_differ(&looks, "summary");
}
