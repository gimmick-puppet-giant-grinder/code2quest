//! Zones: named parts of a drawn map, each with its own battles. The Vale grows into an open
//! world where the monsters get stronger the further the party goes.

use code2quest::app::{App, BATTLE_FADE_OUT_FRAMES, Ctx, Mode, Settings};
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState};
use code2quest::input::Keymap;
use code2quest::render::Art;
use std::collections::BTreeSet;

/// A table found nowhere else: only the zone that names it can bring its enemies.
const HILLS: &str = r#"

[[table]]
id = "test_hills"
steps = 10
backdrop = "bs_ruins"
groups = [
  { enemies = ["rust_sentinel"], weight = 3 },
  { enemies = ["inkling", "inkling"], weight = 1 },
]
"#;

/// The Vale's file without the zones of its own, everything else in it kept.
fn without_zones(vale: &str) -> String {
    vale.split("\n[[")
        .filter(|block| !block.starts_with("zones]]"))
        .collect::<Vec<_>>()
        .join("\n[[")
}

fn files(extra: &[(&str, String)]) -> Assets {
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let more = extra
                .iter()
                .filter(|(e, _)| *e == p)
                .map(|(_, x)| x.as_str())
                .collect::<String>();
            // A test that lays its own zones over the Vale sees only those, not
            // the Vale's own.
            let t = match more.is_empty() || !p.ends_with("maps/vale.toml") {
                true => t.to_string(),
                false => without_zones(t),
            };
            (p.to_string(), format!("{t}{more}"))
        })
        .collect::<Vec<(String, String)>>();
    Assets::from_files(files)
}

/// The real content with `zones` added to the Vale and the hills table.
fn load(zones: &str) -> (Art, Result<Content, Vec<String>>) {
    let a = files(&[
        ("data/maps/vale.toml", zones.to_string()),
        ("data/encounters.toml", HILLS.to_string()),
    ]);
    let art = Art::load(&a).unwrap();
    let content = Content::load(&a, &art);
    (art, content)
}

fn game(c: &Content, x: i32, y: i32) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    g.map = "vale".into();
    (g.x, g.y) = (x, y);
    g
}

/// Two walkable tiles of the Vale where battles can happen, far apart. The second is on grass:
/// a wood or a beach underfoot has a scene of its own, whatever the zone's.
fn two_places() -> ((i32, i32), (i32, i32)) {
    let c = Content::load(
        &Assets::embedded(),
        &Art::load(&Assets::embedded()).unwrap(),
    )
    .unwrap();
    let m = c.map("vale");
    let open: Vec<(i32, i32)> = (0..m.height)
        .flat_map(|y| (0..m.width).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            let t = c.tile(m.tile_at(x, y).unwrap());
            c.walk_at(|x, y| m.tile_at(x, y), x, y) && t.encounter > 0.0
        })
        .collect();
    let a = open[0];
    let grass = |&(x, y): &(i32, i32)| c.tile(m.tile_at(x, y).unwrap()).id == "grass";
    let b = (open.iter().rev().copied())
        .find(|p| p.0 > a.0 + 3 && grass(p))
        .unwrap();
    (a, b)
}

/// The hills over the whole Vale, and a quiet patch around `quiet` laid over them.
fn zones(quiet: (i32, i32)) -> String {
    let (x, y) = quiet;
    format!(
        r#"

[[zones]]
id = "hills"
name = "Test Hills"
encounters = "test_hills"
area = [[0, 0, 255, 191]]

[[zones]]
id = "green"
name = "Quiet Green"
area = [[{x}, {y}, {x}, {y}], [0, 0, 0, 0]]
"#
    )
}

/// Every enemy that came out of `rolls` rolls at a place.
fn met(c: &Content, at: (i32, i32), rolls: usize) -> BTreeSet<String> {
    let mut g = game(c, at.0, at.1);
    let f = Field::enter("vale", &g, c);
    let mut seen = BTreeSet::new();
    for _ in 0..rolls {
        if let Some(e) = f.roll_encounter(&mut g, c) {
            seen.extend(e);
        }
    }
    seen
}

#[test]
fn each_zone_brings_its_own_battles() {
    let (quiet, wild) = two_places();
    let (_, c) = load(&zones(quiet));
    let c = c.unwrap();
    let m = c.map("vale");
    // The later zone lies over the earlier one.
    assert_eq!(m.zone_at(quiet.0, quiet.1).unwrap().id, "green");
    assert_eq!(m.zone_at(wild.0, wild.1).unwrap().id, "hills");
    assert_eq!(m.zone_at(256, 0).map(|z| &z.id), None);

    let seen = met(&c, wild, 3000);
    assert!(!seen.is_empty());
    let hills: BTreeSet<String> = ["rust_sentinel", "inkling"].map(String::from).into();
    assert!(seen.is_subset(&hills), "{seen:?}");
    // No battles at all where the zone names no table.
    assert!(met(&c, quiet, 3000).is_empty());
}

#[test]
fn outside_every_zone_the_map_table_holds() {
    let (quiet, wild) = two_places();
    let small = format!(
        r#"

[[zones]]
id = "green"
name = "Quiet Green"
area = [[{0}, {1}, {0}, {1}]]
"#,
        quiet.0, quiet.1
    );
    let (_, c) = load(&small);
    let c = c.unwrap();
    let vale: BTreeSet<String> = c.encounters["vale"]
        .groups
        .iter()
        .flat_map(|g| g.enemies.clone())
        .collect();
    let seen = met(&c, wild, 3000);
    assert!(!seen.is_empty());
    assert!(seen.is_subset(&vale), "{seen:?}");
}

#[test]
fn a_battle_is_fought_on_its_zone_backdrop_and_at_night_on_its_night_one() {
    let (quiet, wild) = two_places();
    let (mut art, c) = load(&zones(quiet));
    let c = c.unwrap();
    let night = art.sprite("bs_ruins").unwrap().clone();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let backdrop = |art: &Art, hour: Option<u64>| {
        let ctx = Ctx::new(art.clone(), c.clone(), Settings::default(), keys.clone());
        let mut app = App::new(ctx);
        let mut g = game(&c, wild.0, wild.1);
        if let Some(h) = hour {
            g.time.advance_to_hour(h);
        }
        app.begin(g, None);
        let map = std::mem::take(&mut app.queue);
        app.stack.extend(map);
        app.start_battle(vec!["rust_sentinel".into()], None, None);
        // The battle opens once the map has gone dark.
        for _ in 0..BATTLE_FADE_OUT_FRAMES {
            app.tick();
        }
        match app.stack.last() {
            Some(Mode::Battle(b)) => b.backdrop().to_string(),
            _ => panic!("no battle"),
        }
    };
    assert_eq!(backdrop(&art, Some(12)), "bs_ruins");
    // At night without its own night picture, the day one stays.
    assert_eq!(backdrop(&art, Some(23)), "bs_ruins");
    art.sprites.sprites.insert("bs_ruins_night".into(), night);
    assert_eq!(backdrop(&art, Some(23)), "bs_ruins_night");
    assert_eq!(backdrop(&art, Some(12)), "bs_ruins");
}

#[test]
fn a_table_knows_the_level_it_is_meant_for() {
    let (_, c) = load("");
    let c = c.unwrap();
    // The strongest of each daytime group, averaged by weight: (6 * 3 + 6 * 1) / 4.
    assert_eq!(c.encounters["test_hills"].level(&c.enemies), 6);
    for t in c.encounters.values() {
        let lv = t.level(&c.enemies);
        let top = t
            .groups
            .iter()
            .flat_map(|g| &g.enemies)
            .map(|e| c.enemies[e].level)
            .max()
            .unwrap();
        assert!((1..=top).contains(&lv), "{}: {lv}", t.id);
    }
    // The Vale's mostly young beasts come out below its strongest.
    let vale = c.encounters["vale"].level(&c.enemies);
    println!("vale table: level {vale}");
    assert!(vale < 4);
}

#[test]
fn zones_are_checked() {
    let bad = r#"

[[zones]]
id = "a"
name = "A"
encounters = "nowhere"
area = [[0, 0, 3, 3]]

[[zones]]
id = "a"
name = " "
area = [[5, 5, 2, 2], [250, 186, 256, 191]]

[[zones]]
id = "b"
name = "B"
area = []
"#;
    let (_, c) = load(bad);
    let errs = c.unwrap_err().join("\n");
    for want in [
        "zone a: unknown encounter table nowhere",
        "zone a appears twice",
        "zone a has no name",
        "zone a: [5, 5, 2, 2] is not a rectangle",
        "zone a: [250, 186, 256, 191] is not a rectangle",
        "zone b covers nothing",
    ] {
        assert!(errs.contains(want), "missing {want:?} in:\n{errs}");
    }
}

#[test]
fn the_scenes_of_the_sand_are_checked() {
    let bad = r#"

[[sand_scenes]]
backdrop = "bs_nowhere"
area = [[0, 0, 3, 3]]

[[sand_scenes]]
backdrop = "bs_forest"
area = [[250, 186, 256, 191]]
"#;
    let (_, c) = load(bad);
    let errs = c.unwrap_err();
    assert_eq!(
        errs,
        [
            "map vale: sand scene bs_nowhere: no such backdrop sprite",
            "map vale: sand scene bs_forest: [250, 186, 256, 191] is not a rectangle inside \
             the map, top-left corner first",
        ]
    );
}

#[test]
fn a_zone_name_can_be_translated() {
    let a = files(&[
        ("data/maps/vale.toml", zones((1, 1))),
        ("data/encounters.toml", HILLS.to_string()),
        (
            "data/lang/it/maps/vale.toml",
            "\n[[zones]]\nid = \"hills\"\nname = \"Colline di prova\"\n".into(),
        ),
    ]);
    let art = Art::load(&a).unwrap();
    let it = Content::load_lang(&a, &art, code2quest::lang::Lang::It).unwrap();
    let names: Vec<&str> = it
        .map("vale")
        .def
        .zones
        .iter()
        .map(|z| z.name.as_str())
        .collect();
    assert_eq!(names, ["Colline di prova", "Quiet Green"]);
}

/// The hills over the whole Vale, tamer (or without battles) until a flag of the test is set.
fn story_zone(quiet: bool) -> String {
    let before = if quiet { "" } else { "encounters = \"vale\"" };
    format!(
        r#"

[[zones]]
id = "hills"
name = "Test Hills"
{before}
after = {{ when = ["flag:zz_later"], encounters = "test_hills" }}
area = [[0, 0, 255, 191]]
"#
    )
}

#[test]
fn a_zone_changes_its_battles_when_the_story_says_so() {
    let (_, wild) = two_places();
    let hills: BTreeSet<String> = ["rust_sentinel", "inkling"].map(String::from).into();
    for quiet in [false, true] {
        let (art, c) = load(&story_zone(quiet));
        let c = c.unwrap();
        let mut g = game(&c, wild.0, wild.1);
        let f = Field::enter("vale", &g, &c);
        let table = |g: &GameState| f.table(&c, g, wild).map(|t| t.id.clone());
        let seen = |g: &GameState| {
            let mut g = g.clone();
            (0..3000)
                .filter_map(|_| f.roll_encounter(&mut g, &c))
                .flatten()
                .collect::<BTreeSet<String>>()
        };
        // The panel's words for the danger, for a party of level 1.
        let keys = Keymap::parse(Keymap::default_text()).unwrap();
        let panel = |g: &GameState| {
            let mut ctx = Ctx::new(art.clone(), c.clone(), Settings::default(), keys.clone());
            ctx.set_system_lang(code2quest::lang::Lang::En);
            let mut app = App::new(ctx);
            app.begin(g.clone(), None);
            let pending = std::mem::take(&mut app.queue);
            app.stack.extend(pending);
            app.stack.truncate(1);
            rows(&app, 160, 45).join("\n")
        };

        let own = (!quiet).then(|| "vale".to_string());
        assert_eq!(table(&g), own);
        let before = seen(&g);
        assert_eq!(before.is_empty(), quiet);
        assert!(before.is_disjoint(&hills), "{before:?}");
        assert!(!panel(&g).contains("Monsters Lv 6"));

        g.flags.insert("zz_later".into());
        assert_eq!(table(&g).as_deref(), Some("test_hills"));
        assert_eq!(seen(&g), hills);
        assert!(panel(&g).contains("Monsters Lv 6"));
    }
}

#[test]
fn what_a_zone_becomes_is_checked() {
    let zone = |after: &str| {
        let bad = format!(
            "\n\n[[zones]]\nid = \"a\"\nname = \"A\"\nafter = {after}\narea = [[0, 0, 3, 3]]\n"
        );
        load(&bad).1.unwrap_err().join("\n")
    };
    for (after, want) in [
        (
            r#"{ when = ["flag:zz_later"], encounters = "nowhere" }"#,
            "zone a: unknown encounter table nowhere",
        ),
        (
            r#"{ when = [], encounters = "vale" }"#,
            "zone a: after has no conditions",
        ),
        (
            r#"{ when = ["nonsense"], encounters = "vale" }"#,
            "zone a: bad condition",
        ),
    ] {
        let errs = zone(after);
        assert!(errs.contains(want), "missing {want:?} in:\n{errs}");
    }
}

/// The screen as text, one string per row.
fn rows(app: &App, w: u16, h: u16) -> Vec<String> {
    let buf = code2quest::app::demo::render(app, w, h);
    (0..h)
        .map(|y| (0..w).map(|x| buf[(x, y)].symbol().to_string()).collect())
        .collect()
}

#[test]
fn the_panel_names_the_zone_and_the_level_of_its_monsters() {
    // The longest zone name the Vale will have, in both languages, at the two screen sizes
    // the online version gets at 1366x768 and 1920x1080.
    let zones = r#"

[[zones]]
id = "ruins"
name = "Ruins over the River"
encounters = "test_hills"
area = [[0, 0, 255, 191]]
"#;
    let a = files(&[
        ("data/maps/vale.toml", zones.to_string()),
        ("data/encounters.toml", HILLS.to_string()),
        (
            "data/lang/it/maps/vale.toml",
            "\n[[zones]]\nid = \"ruins\"\nname = \"Rovine oltre il fiume\"\n".into(),
        ),
    ]);
    let art = Art::load(&a).unwrap();
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let (_, wild) = two_places();
    for (lang, name, level, word) in [
        (
            code2quest::lang::Lang::En,
            "Ruins over the River",
            "Monsters Lv 6",
            "risky",
        ),
        (
            code2quest::lang::Lang::It,
            "Rovine oltre il fiume",
            "Mostri Liv 6",
            "rischiosa",
        ),
    ] {
        let c = Content::load_lang(&a, &art, lang).unwrap();
        let mut ctx = Ctx::new(art.clone(), c.clone(), Settings::default(), keys.clone());
        ctx.set_system_lang(lang);
        let mut app = App::new(ctx);
        // A party of level 4 meets level 6: two above, risky.
        let mut g = game(&c, wild.0, wild.1);
        g.party[0].level = 4;
        app.begin(g, None);
        let pending = std::mem::take(&mut app.queue);
        app.stack.extend(pending);
        app.stack.truncate(1);
        for (w, h) in [(227, 64), (160, 45)] {
            let screen = rows(&app, w, h);
            let side = |r: &String| r.chars().skip(usize::from(w) - 32).collect::<String>();
            let at = screen
                .iter()
                .position(|r| side(r).contains(name))
                .unwrap_or_else(|| panic!("{name} missing at {w}x{h}:\n{}", screen.join("\n")));
            let next = side(&screen[at + 1]);
            assert!(next.contains(level) && next.contains(word), "{next:?}");
            // Nothing runs into the frame on the right.
            assert!(side(&screen[at]).ends_with("│"), "{:?}", side(&screen[at]));
        }
    }
}
