//! The box over the opening's frames is one: as tall and as low on every page, in every
//! language and on every screen down to the smallest, and out of the way when the hero is
//! made. On a narrow screen its words wrap instead of running off its right edge.

use code2quest::app::talk::stage_words;
use code2quest::app::{App, Ctx, MIN_SIZE, Mode, demo};
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::render::surface::Layer;
use code2quest::render::{Canvas, png, story};
use code2quest::ui;
use code2quest::web::proto::grid_for;

/// The row of the stage every band starts at.
const BAND: i32 = 160;

fn sizes() -> Vec<(u16, u16, u16)> {
    let mut all = vec![(MIN_SIZE.0, MIN_SIZE.1, 1), (100, 30, 1)];
    for (w, h) in [(844, 390), (1366, 768), (1536, 864), (1920, 1080)] {
        let (c, r, s) = grid_for(w, h, 100, 0);
        all.push((c, r, u16::from(s)));
    }
    all
}

fn tick(app: &mut App, n: usize) {
    for _ in 0..n {
        app.tick();
    }
}

fn creating(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Create(c)) if c.in_story())
}

/// The frame of the story on screen.
fn frame(app: &App) -> Option<String> {
    app.stack.iter().rev().find_map(|m| match m {
        Mode::Talk(t) => t.frame().map(String::from),
        _ => None,
    })
}

/// A new game in `lang`, past the prelude, with nothing moving in the frames.
fn opening(lang: &str) -> App {
    let mut ctx = Ctx::boot(None).expect("content");
    let mut settings = ctx.settings.clone();
    settings.language = lang.into();
    settings.effects = false;
    ctx.set_settings(settings);
    let mut app = App::new(ctx);
    tick(&mut app, 30);
    app.press(Act::Confirm);
    tick(&mut app, 3);
    app.press(Act::Confirm);
    tick(&mut app, 30);
    app
}

fn layers(app: &mut App, (cols, rows, scale): (u16, u16, u16)) -> Vec<Layer> {
    let s = u32::from(scale);
    app.surface
        .set_cell_size((png::CW as u32 * s, png::CH as u32 * s));
    let _ = demo::render(app, cols, rows);
    app.surface.take_layers()
}

/// The first row of the stage darker than the frame is drawn: where the band starts.
fn band_top(app: &App, ls: &[Layer]) -> i32 {
    let c = &ls[0].canvas;
    let id = frame(app).expect("a frame");
    let def = app.ctx.art.story.as_ref().unwrap().frame(&id).unwrap();
    let mut plain = Canvas::new(c.width, c.height, ui::INK);
    def.draw(&app.ctx.art, &mut plain, 0, true);
    let top = (0..c.height)
        .take_while(|&y| (0..c.width).all(|x| c.get(x, y) == plain.get(x, y)))
        .count();
    top as i32 - (c.height as i32 - story::STAGE_H) / 2
}

#[test]
fn the_box_is_as_tall_and_as_low_on_every_page_and_gone_from_the_making() {
    for lang in ["en", "it"] {
        for size in sizes() {
            let mut app = opening(lang);
            let (mut words, mut asked) = (0, 0);
            for _ in 0..200 {
                if frame(&app).is_none() {
                    break;
                }
                tick(&mut app, 20);
                let ls = layers(&mut app, size);
                let at = format!("{lang} {size:?} after {words} pages and {asked} steps");
                if creating(&app) {
                    // The making of the hero has the screen to itself: one picture, no frame.
                    assert_eq!(ls.len(), 1, "{at}");
                    asked += 1;
                    app.key(KeyEvent::from(KeyCode::Enter));
                } else {
                    assert_eq!(band_top(&app, &ls), BAND, "{at}");
                    words += 1;
                    tick(&mut app, 120);
                    app.press(Act::Confirm);
                }
                tick(&mut app, 20);
            }
            assert_eq!(
                asked, 6,
                "{lang} {size:?}: name, look, class, origin, points, summary"
            );
            assert!(words > 10, "{lang} {size:?}: {words}");
        }
    }
}

/// A page of the opening as long as a page gets: three lines of up to 36 characters.
const PAGE: &str = "Out there the world is cruel, Wren.\nStorms, wolves, and worse than both.\nStay where the lamp can see you.";

#[test]
fn a_page_keeps_its_own_lines_where_they_fit() {
    let (scale, lines) = stage_words(PAGE, usize::MAX, 72, 6);
    assert_eq!(scale, 2);
    assert_eq!(lines, PAGE.split('\n').collect::<Vec<_>>());
}

#[test]
fn on_a_narrow_box_the_words_wrap_instead_of_running_off() {
    // The words' box on a 100x30 terminal: 65 x 4 beside a speaker's face, 84 x 5 without.
    for (cols, rows) in [(65, 4), (84, 5), (40, 8)] {
        let (scale, lines) = stage_words(PAGE, usize::MAX, cols, rows);
        let scale = scale as usize;
        assert!(lines.len() * scale <= rows, "{cols}x{rows}: {lines:?}");
        for l in &lines {
            assert!(l.chars().count() * scale <= cols, "{cols}x{rows}: {l:?}");
        }
        // Every word is there, in order.
        assert_eq!(
            lines.join(" ").split_whitespace().collect::<Vec<_>>(),
            PAGE.split_whitespace().collect::<Vec<_>>(),
            "{cols}x{rows}"
        );
    }
}

#[test]
fn the_typing_shows_as_many_letters_whatever_the_breaks() {
    // "Out there the world" typed so far: 16 letters.
    let shown = "Out there the world".len();
    let (_, lines) = stage_words(PAGE, shown, 40, 8);
    let letters: usize = lines
        .iter()
        .map(|l| l.chars().filter(|c| !c.is_whitespace()).count())
        .sum();
    assert_eq!(letters, 16);
    assert_eq!(lines.join(" ").trim_end(), "Out there the world");
}
