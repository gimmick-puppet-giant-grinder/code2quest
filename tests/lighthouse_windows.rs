//! The lighthouse's windows follow the hour, the same on every floor: the sea by day, dark
//! from dusk to dawn, and grey and still on the morning after the green light, until the hero
//! sails.

use code2quest::app::mapdraw::{Item, Painter};
use code2quest::app::{App, Ctx, Settings, demo, view};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::game::GameTime;
use code2quest::input::Keymap;
use code2quest::render::Art;
use ratatui::layout::Rect;

/// The five floors, each with how many windows it has.
const FLOORS: [(&str, usize); 5] = [
    ("lighthouse", 2),
    ("lighthouse_upstairs", 2),
    ("lighthouse_parents", 1),
    ("lighthouse_gran", 2),
    ("lighthouse_attic", 1),
];

const MORNING: [&str; 3] = ["bedtime", "massacre", "clock_still"];

fn app(flags: &[&str]) -> App {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    let content = match Content::load(&a, &art) {
        Ok(c) => c,
        Err(errors) => panic!("{}", errors.join("\n")),
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, Settings::default(), keys));
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.extend(flags.iter().map(|f| f.to_string()));
    app
}

/// What each window of a floor shows on the screen at `hour`: the drawing, of the three there
/// are, that most of its glass agrees with.
fn windows(app: &mut App, floor: &str, hour: u64) -> Vec<&'static str> {
    app.session.as_mut().unwrap().g.time = GameTime(hour * 60);
    app.warp(floor, 6, 5);
    let s = app.session.as_ref().unwrap();
    let c = view::map_canvas(app, s, Rect::new(0, 0, 240, 70));
    let art = &app.ctx.art;
    let (w, h) = (s.field.width, s.field.height);
    let (dx, dy) = (
        (c.width as i32 - w * 16) / 2,
        (c.height as i32 - h * 16) / 2,
    );
    assert!(dx >= 0 && dy >= 0, "{floor} fits the view");
    let mut painter = Painter::new(art, &app.ctx.content, &s.field, 0);
    painter.prepare(0, 0, w - 1, h - 1);
    let mut walls: Vec<Item> = painter
        .objects((0, 0, w - 1, h - 1))
        .into_iter()
        .filter(|i| i.sprite.starts_with("lh_") && i.sprite.contains("_top"))
        .collect();
    walls.sort_by_key(|i| i.x);
    let mut out = Vec::new();
    for wall in walls {
        let name = wall.sprite.trim_end_matches("_grey");
        let sprite = art.sprite(name).unwrap();
        let Some(night) = sprite.frame("n0") else {
            continue; // no window in this half of the wall
        };
        let grey = art.sprite(&format!("{name}_grey")).unwrap();
        let looks = [
            ("day", sprite.frame("base").unwrap()),
            ("night", night),
            ("grey", grey.frame("base").unwrap()),
        ];
        let glass: Vec<usize> = (0..night.pixels.len())
            .filter(|&i| {
                looks
                    .iter()
                    .any(|(_, f)| f.pixels[i] != looks[0].1.pixels[i])
            })
            .collect();
        assert!(glass.len() > 30, "{name}: a window has glass");
        let agrees = |f: &code2quest::render::sprite::Frame| {
            glass
                .iter()
                .filter(|&&i| {
                    let x = dx + wall.x + (i % sprite.width) as i32;
                    let y = dy + wall.y + (i / sprite.width) as i32;
                    let want = art.palette.colors[f.pixels[i].unwrap() as usize];
                    c.get(x as usize, y as usize) == want
                })
                .count()
        };
        let (shown, n) = looks
            .iter()
            .map(|(look, f)| (*look, agrees(f)))
            .max_by_key(|(_, n)| *n)
            .unwrap();
        // The bed and the wardrobe may stand before a corner of the glass, no more.
        assert!(
            n * 4 >= glass.len() * 3,
            "{floor} {name} at {hour}: {n} of {}",
            glass.len()
        );
        out.push(shown);
    }
    out
}

fn every_floor_shows(app: &mut App, hour: u64, look: &str) {
    for (floor, count) in FLOORS {
        let seen = windows(app, floor, hour);
        assert_eq!(seen, vec![look; count], "{floor} at {hour}:00");
    }
}

#[test]
fn every_floor_shows_the_same_hour() {
    let mut app = app(&[]);
    for hour in [7, 12, 17] {
        every_floor_shows(&mut app, hour, "day");
    }
    for hour in [18, 22, 0, 5, 6] {
        every_floor_shows(&mut app, hour, "night");
    }
}

#[test]
fn the_morning_after_the_green_light_is_grey_and_still() {
    let mut after = app(&MORNING);
    for hour in [0, 6, 12] {
        every_floor_shows(&mut after, hour, "grey");
    }
    for (name, _) in FLOORS {
        let map = after.ctx.content.map(name);
        for p in map.def.patches.iter().filter(|p| p.tile.ends_with("_grey")) {
            let sprite = after.ctx.art.sprite(&p.tile).unwrap();
            assert_eq!(sprite.frames.len(), 1, "{}: nothing moves", p.tile);
        }
    }
    // Once the hero has sailed the windows follow the hour again.
    let mut later = app(&[&MORNING[..], &["left_saltmere"]].concat());
    every_floor_shows(&mut later, 12, "day");
    every_floor_shows(&mut later, 0, "night");
}
