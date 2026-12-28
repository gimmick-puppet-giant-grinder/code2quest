//! The making of the hero, a full screen for each choice: every question whole and nothing
//! cut or on top of something else at the sizes people play at, Back to any earlier choice
//! with everything still chosen, and the look the player picked whatever the class.

use code2quest::app::create::{Create, Page, fit};
use code2quest::app::{App, Click, Ctx, Mode, Settings, demo};
use code2quest::content::{Attr, Stats};
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::lang::tr;
use code2quest::web::proto::grid_for;
use ratatui::layout::Rect;

/// The windows the screens are made for.
const SIZES: [(u32, u32); 4] = [(1280, 720), (1366, 640), (1920, 950), (800, 600)];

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

/// All six attributes on the screen, one to a row: the whole name, its value in `stats` right
/// beside it, `gap` cells at most and then what it does, with nothing drawn in between.
fn assert_attributes(p: &Page, stats: &Stats, gap: u16, at: &str) {
    use code2quest::render::png::{CH, CW};
    let name_w = Attr::ALL
        .map(|a| a.long().chars().count())
        .into_iter()
        .max();
    let name_w = name_w.unwrap() as u16;
    let all: Vec<&str> = p.words.iter().map(|(_, w)| w.as_str()).collect();
    let text = all.join(" ");
    let mut last = 0;
    for a in Attr::ALL {
        let (r, _) = p
            .words
            .iter()
            .find(|(_, w)| w == a.long())
            .unwrap_or_else(|| panic!("{at}: no {}: {text}", a.long()));
        assert!(r.y > last, "{at}: {} under the one before", a.long());
        last = r.y;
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
        let (about, words) = row[row.len() - 1];
        let first = a.brief().split(' ').next().unwrap();
        assert!(words.starts_with(first), "{at}: {words:?} of {}", a.long());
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
        // Its words, over as many rows as they take.
        for word in a.brief().split(' ') {
            assert!(text.contains(word), "{at}: {word} of {}", a.long());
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
                for (w, h) in SIZES {
                    let (cols, rows, _) = grid_for(w, h, 100, 0);
                    let at = format!("{lang} {w}x{h} step {step} choice {k}");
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
    let mut app = App::new(ctx("en"));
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
