//! People of any size and a hero sprite per class: `--check` refuses a class sprite that is
//! missing or lacks a frame and warns when appearance choices would not show on it, the
//! creator dresses the hero in the class's sprite, and saves made with the generic sprite
//! move to it.

use code2quest::app::{App, Ctx, Settings, demo};
use code2quest::assets::Assets;
use code2quest::content::{Content, PERSON_FRAMES};
use code2quest::input::{Act, Keymap};
use code2quest::render::Art;
use code2quest::ui::TEXT;

/// A 24 x 26 person in plain ink, with the given frames.
fn tall_sprite(name: &str, frames: &[&str]) -> String {
    let mut t = format!("sprite {name}\nsize 24 26\n");
    for f in frames {
        t.push_str(&format!("frame {f}\n"));
        for _ in 0..26 {
            t.push_str(&"K".repeat(24));
            t.push('\n');
        }
    }
    t
}

/// The real content with the warrior and the mage wearing `sprite`, defined by `sprite_file`.
fn assets(sprite: &str, sprite_file: &str) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let t = if p == "data/classes.toml" {
                ["warrior", "mage"].iter().fold(t.to_string(), |t, id| {
                    t.replacen(
                        &format!("sprite = \"hero_{id}\"\n"),
                        &format!("sprite = \"{sprite}\"\n"),
                        1,
                    )
                })
            } else {
                t.to_string()
            };
            (p.to_string(), t)
        })
        .chain([("assets/sprites/tall_test.sprite".into(), sprite_file.into())])
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

fn load(a: &Assets) -> (Art, Result<Content, Vec<String>>) {
    let art = Art::load(a).expect("art loads");
    let content = Content::load(a, &art);
    (art, content)
}

#[test]
fn class_sprites_are_checked() {
    let (_, missing) = load(&assets("nobody", &tall_sprite("tall", &["down_0"])));
    let errors = missing.unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "class warrior: no sprite nobody")
    );

    let (_, partial) = load(&assets("tall", &tall_sprite("tall", &PERSON_FRAMES[..7])));
    let errors = partial.unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e == "class warrior: sprite tall has no frame right_1"),
        "{errors:?}"
    );

    // Whole, but drawn without the hair, skin and tunic colours: every choice is a no-op.
    let (_, whole) = load(&assets("tall", &tall_sprite("tall", &PERSON_FRAMES)));
    let content = whole.expect("a whole class sprite loads");
    assert!(
        content.warnings.iter().any(|w| w
            .starts_with("class warrior: sprite tall has none of the colours")
            && w.contains("hair")),
        "{:?}",
        content.warnings
    );
    // The real hero sprite takes every choice.
    let (_, real) = load(&Assets::embedded());
    assert_eq!(real.unwrap().warnings, Vec::<String>::new());
}

#[test]
fn the_class_sprite_dresses_the_hero_in_the_creator_and_in_old_saves() {
    let a = assets("tall", &tall_sprite("tall", &PERSON_FRAMES));
    let (art, content) = load(&a);
    let content = content.expect("content loads");
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let ctx = Ctx::new(art, content, Settings::default(), keys);

    // The mage in the creator, on the page about looks. On a 160 x 48 grid the page is 108 x 32
    // cells of 6 x 12 pixels, and the figure has 22 rows of it, 264 pixels. With the light edge
    // around it the 24 x 26 sprite is 26 x 28, so 9 times is the most that fits whole (10 would
    // take 280). The 16 x 16 hero would be a square.
    let mut creator = demo::screen(ctx, "create");
    creator.press(Act::Cancel);
    for _ in 0..20 {
        creator.tick();
    }
    demo::render(&creator, 160, 48);
    let layers = creator.surface.take_layers();
    assert_eq!(layers.len(), 1, "the page is one picture");
    let page = &layers[0].canvas;
    assert_eq!((page.width, page.height), (108 * 6, 32 * 12));
    let palette = &creator.ctx.art.palette;
    let ink = palette.colors[usize::from(palette.index('K').unwrap())];
    // Out from the middle of the figure, as far as its plain ink goes.
    let (cx, cy) = (page.width / 2, (7 + 11) * 12);
    let left = (0..cx).rev().take_while(|&x| page.get(x, cy) == ink);
    let right = (cx..page.width).take_while(|&x| page.get(x, cy) == ink);
    let above = (0..cy).rev().take_while(|&y| page.get(cx, y) == ink);
    let below = (cy..page.height).take_while(|&y| page.get(cx, y) == ink);
    let (x0, y0) = (cx - left.count(), cy - above.count());
    let (x1, y1) = (cx + right.count(), cy + below.count());
    assert_eq!((x1 - x0, y1 - y0), (24 * 9, 26 * 9), "24 x 26, 9 times");
    // Whole: nothing over it, and the edge on all four sides.
    for y in y0..y1 {
        for x in x0..x1 {
            assert_eq!(page.get(x, y), ink, "the figure at {x}, {y}");
        }
        for x in (x0 - 9..x0).chain(x1..x1 + 9) {
            assert_eq!(page.get(x, y), TEXT, "the edge at {x}, {y}");
        }
    }
    for x in x0..x1 {
        for y in (y0 - 9..y0).chain(y1..y1 + 9) {
            assert_eq!(page.get(x, y), TEXT, "the edge at {x}, {y}");
        }
    }

    // A save from before the warrior had a sprite of its own.
    let mut app = App::new(creator.ctx);
    let mut g = demo::demo_game(&app.ctx);
    assert_eq!(g.party[0].class, "warrior");
    g.party[0].sprite = "hero".into();
    let companion = g.party[1].sprite.clone();
    app.begin(g, None);
    let s = app.session.as_ref().unwrap();
    assert_eq!(s.g.party[0].sprite, "tall");
    assert_eq!(s.g.party[1].sprite, companion, "companions keep their own");
    // And the game draws it on the map.
    demo::render(&app, 160, 48);
}
