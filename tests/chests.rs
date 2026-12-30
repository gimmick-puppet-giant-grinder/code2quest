//! Chests that open: what one says as it opens, one that is locked for good or only the first
//! time, one two cells wide, and the lid going up. Every chest drawn in the game answers.

use code2quest::app::{App, Ctx, Mode, Settings, demo, explore, view};
use code2quest::assets::Assets;
use code2quest::content::{Content, right_half};
use code2quest::game::Dir;
use code2quest::input::{Act, Keymap};
use code2quest::persistence::Store;
use code2quest::render::Art;
use ratatui::layout::Rect;
use std::collections::BTreeSet;

type Cell = (i32, i32);

/// A row of chests, one of each kind; the party walks on the row under it.
const YARD: &str = r##"
id = "yard"
name = "Yard"
kind = "town"
region = "Test"
grid = '''
##############
..............
..............
..............
'''

[[chests]]
id = "told"
at = [2, 1]
look = "test_box"
look_open = "test_box_open"
text = ["A sling with a broken band."]

[[chests]]
id = "given"
at = [4, 1]
look = "test_box"
look_open = "test_box_open"
text = ["An extra blanket."]
item = "herb"

[[chests]]
id = "locked"
at = [6, 1]
look = "test_box"
blocked = ["Something rolls inside."]

[[chests]]
id = "ribbon"
at = [8, 1]
look = "test_box"
look_open = "test_box_open"
blocked = ["The key hangs from the handle."]
blocked_once = true
text = ["A small blanket, folded in four."]

[[chests]]
id = "long"
at = [10, 1]
look = "test_long_l"
look_open = "test_long_l_open"
wide = true
text = ["A tablecloth for twelve."]
item = "herb"

[[chests]]
id = "plain"
at = [13, 1]
look = "test_still"
item = "herb"

[legend]
"." = "floor_wood"
"#" = "wall_ashlar"
"##;

/// Chests of one flat colour, each frame of an open one in its own.
fn drawings() -> (String, String) {
    let mut sprites = String::new();
    let mut tiles = String::new();
    let mut add = |id: &str, frames: &[(&str, &str)]| {
        sprites += &format!("sprite {id}\nsize 16 16\n");
        for (frame, colour) in frames {
            let row = format!("{}\n", colour.repeat(16));
            sprites += &format!("frame {frame}\n{}\n", row.repeat(16));
        }
        tiles += &format!(
            "\n[[tile]]\nid = \"{id}\"\nsprite = \"{id}\"\nwalk = false\nencounter = 0.0\nglyph = \"=\"\ncolor = \"tan\"\nlayer = \"object\"\n"
        );
    };
    for id in ["test_box", "test_long_l", "test_long_r", "test_still"] {
        add(id, &[("base", "m")]);
    }
    for id in ["test_box_open", "test_long_l_open", "test_long_r_open"] {
        add(id, &[("base", "W"), ("lid1", "n"), ("lid2", "Y")]);
    }
    (sprites, tiles)
}

fn load(yard: &str) -> Result<(Content, Art), Vec<String>> {
    let (sprites, tiles) = drawings();
    let files = Assets::embedded()
        .under("", "")
        .map(|(p, t)| {
            let more = if p == "data/tiles.toml" { &tiles } else { "" };
            (p.to_string(), format!("{t}{more}"))
        })
        .chain([
            ("assets/sprites/tiles/test_chests.sprite".into(), sprites),
            ("data/maps/yard.toml".into(), yard.to_string()),
        ])
        .collect::<Vec<(String, String)>>();
    let a = Assets::from_files(files);
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).map(|c| (c, art))
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

/// The yard, the party under the cell at `x` and facing it.
fn yard(x: i32, effects: bool) -> App {
    let (content, art) = load(YARD).unwrap_or_else(|e| panic!("{}", e.join("\n")));
    let settings = Settings {
        effects,
        language: "en".into(),
        ..Settings::default()
    };
    let keys = Keymap::parse(Keymap::default_text()).unwrap();
    let mut app = demo::village(Ctx::new(art, content, settings, keys));
    stand(&mut app, "yard", (x, 2), Dir::Up);
    app
}

fn stand(app: &mut App, map: &str, at: Cell, facing: Dir) {
    app.warp(map, at.0, at.1);
    ticks(app, 90);
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.g.facing = facing;
}

/// Everything said from now until the map is back.
fn read(app: &mut App) -> String {
    let mut said = Vec::new();
    for _ in 0..50 {
        ticks(app, 60);
        if !matches!(app.stack.last(), Some(Mode::Talk(_))) {
            return said.join(" ");
        }
        said.push(demo::said(app));
        app.press(Act::Confirm);
    }
    panic!("the talk never ended: {said:?}");
}

fn confirm(app: &mut App) -> String {
    app.press(Act::Confirm);
    read(app)
}

fn herbs(app: &App) -> u32 {
    app.session.as_ref().unwrap().g.count("herb")
}

fn open(app: &App, id: &str) -> bool {
    app.session.as_ref().unwrap().g.chests.contains(id)
}

/// The same game saved, and loaded in the same place.
fn reload(app: &mut App) {
    let mut store = Store::memory().unwrap();
    let s = app.session.as_ref().unwrap();
    let facing = s.g.facing;
    store.save(1, &s.g, "Yard").unwrap();
    let back = store.load(1).unwrap().unwrap();
    app.begin(back, None);
    let opened = std::mem::take(&mut app.queue);
    app.stack.extend(opened);
    ticks(app, 90);
    let s = app.session.as_mut().unwrap();
    s.banner = None;
    s.g.facing = facing;
}

/// The colour of a cell of the yard, all of which is in view.
fn colour(app: &App, (x, y): Cell) -> code2quest::render::Rgb {
    let s = app.session.as_ref().unwrap();
    let c = view::map_canvas(app, s, Rect::new(0, 0, 240, 70));
    let left = (c.width as i32 - s.field.width * 16) / 2;
    let top = (c.height as i32 - s.field.height * 16) / 2;
    assert!(left >= 0 && top >= 0, "the whole yard is in view");
    // Near the top of the cell: the hero's head covers the rest.
    let (px, py) = (left + x * 16 + 8, top + y * 16 + 3);
    c.pixels[py as usize * c.width + px as usize]
}

#[test]
fn a_chest_says_its_own_words_and_then_what_was_found() {
    let mut app = yard(2, false);
    let told = "A sling with a broken band.";
    assert_eq!(confirm(&mut app), told, "nothing about opening or empty");
    assert!(open(&app, "told"));
    assert_eq!(confirm(&mut app), told, "it is still in there");

    let mut app = yard(4, false);
    let had = herbs(&app);
    let said = confirm(&mut app);
    assert!(said.starts_with("An extra blanket."), "{said}");
    assert!(
        said.len() > "An extra blanket.".len(),
        "and the herb: {said}"
    );
    assert!(!said.contains("open the chest"), "{said}");
    assert_eq!(herbs(&app), had + 1);
    assert_eq!(confirm(&mut app), "The chest is empty.");
    assert_eq!(herbs(&app), had + 1, "once");
}

#[test]
fn a_locked_chest_stays_locked() {
    let mut app = yard(6, true);
    for _ in 0..3 {
        assert_eq!(confirm(&mut app), "Something rolls inside.");
        assert!(!open(&app, "locked"));
    }
}

#[test]
fn a_chest_locked_the_first_time_opens_the_second_even_after_a_load() {
    for between in [false, true] {
        let mut app = yard(8, false);
        assert_eq!(confirm(&mut app), "The key hangs from the handle.");
        assert!(!open(&app, "ribbon"));
        if between {
            reload(&mut app);
        }
        let blanket = "A small blanket, folded in four.";
        assert_eq!(confirm(&mut app), blanket, "loaded: {between}");
        assert!(open(&app, "ribbon"));
        reload(&mut app);
        assert!(open(&app, "ribbon"));
        assert_eq!(confirm(&mut app), blanket);
    }
}

#[test]
fn a_wide_chest_is_one_from_both_its_cells() {
    for x in [10, 11] {
        let mut app = yard(x, false);
        let had = herbs(&app);
        let shut = [(10, 1), (11, 1)].map(|at| colour(&app, at));
        let s = app.session.as_ref().unwrap();
        for at in [(10, 1), (11, 1)] {
            assert!(!s.field.walkable(at.0, at.1, &app.ctx.content, &s.g));
        }
        let said = confirm(&mut app);
        assert!(said.starts_with("A tablecloth for twelve."), "{said}");
        assert_eq!(herbs(&app), had + 1);
        let up = [(10, 1), (11, 1)].map(|at| colour(&app, at));
        assert!(up[0] != shut[0] && up[1] != shut[1], "both halves open");
        // The other half is the same chest.
        stand(&mut app, "yard", (21 - x, 2), Dir::Up);
        assert_eq!(confirm(&mut app), "The chest is empty.");
        assert_eq!(herbs(&app), had + 1, "once");
    }
}

#[test]
fn the_lid_goes_up_before_the_chest_opens() {
    let mut app = yard(10, true);
    let had = herbs(&app);
    let cells = [(10, 1), (11, 1)];
    let shut = cells.map(|at| colour(&app, at));
    app.press(Act::Confirm);
    let mut seen = vec![shut];
    for n in 0..explore::LID_UP {
        assert!(app.session.as_ref().unwrap().lid.is_some(), "frame {n}");
        let now = cells.map(|at| colour(&app, at));
        if seen.last() != Some(&now) {
            seen.push(now);
        }
        // Not opened twice, not walked away from, no menu over it.
        for act in [Act::Confirm, Act::Down, Act::Menu] {
            app.press(act);
        }
        let s = app.session.as_ref().unwrap();
        assert_eq!((s.g.x, s.g.y), (10, 2));
        assert!(s.walk.is_none() && !open(&app, "long"), "frame {n}");
        assert!(matches!(app.stack.last(), Some(Mode::Explore)));
        app.tick();
    }
    assert!(app.session.as_ref().unwrap().lid.is_none());
    seen.push(cells.map(|at| colour(&app, at)));
    assert_eq!(seen.len(), 4, "shut, two frames of the lid, open");
    for (i, a) in seen.iter().enumerate() {
        assert_eq!(a[0], a[1], "both halves together");
        assert!(seen[..i].iter().all(|b| b != a), "each its own drawing");
    }
    let said = read(&mut app);
    assert!(said.starts_with("A tablecloth for twelve."), "{said}");
    assert_eq!(herbs(&app), had + 1, "once");

    // Open for good, after a load too, and the lid does not go up again.
    let up = colour(&app, (10, 1));
    reload(&mut app);
    assert_eq!(colour(&app, (10, 1)), up);
    app.press(Act::Confirm);
    assert!(app.session.as_ref().unwrap().lid.is_none());
    assert_eq!(read(&mut app), "The chest is empty.");
}

/// Gold and nothing to carry it in: the lid goes up, stays up while that is said, and goes down
/// the same way. The chest is as it was, and gives everything the next time it can.
#[test]
fn a_chest_with_gold_is_shut_again_without_a_pouch() {
    let mut app = yard(4, true);
    let chests = &mut app.session.as_mut().unwrap().field.chests;
    chests.iter_mut().find(|c| c.id == "given").unwrap().gold = 60;
    app.session.as_mut().unwrap().g.gold = 0;
    app.session.as_mut().unwrap().g.take_item("coin_pouch", 1);
    let (had, shut) = (herbs(&app), colour(&app, (4, 1)));
    for _ in 0..2 {
        app.press(Act::Confirm);
        let mut seen = vec![shut];
        let mut said = String::new();
        for n in 0.. {
            assert!(n < 1000, "the lid never comes down");
            let now = colour(&app, (4, 1));
            if seen.last() != Some(&now) {
                seen.push(now);
            }
            if matches!(app.stack.last(), Some(Mode::Talk(_))) {
                ticks(&mut app, 60);
                assert_eq!(colour(&app, (4, 1)), now, "up while it is said");
                said += &demo::said(&app);
                app.press(Act::Confirm);
            } else if app.session.as_ref().unwrap().lid.is_none() {
                break;
            } else {
                app.press(Act::Down);
            }
            app.tick();
        }
        assert!(said.starts_with("Coins! But you have no pouch"), "{said}");
        assert_eq!(seen.len(), 7, "shut, twice on the way, open, and back");
        let back: Vec<_> = seen.iter().rev().copied().collect();
        assert_eq!(seen, back);
        let g = &app.session.as_ref().unwrap().g;
        assert_eq!((g.x, g.y), (4, 2), "nobody walked off meanwhile");
        assert!(!open(&app, "given"));
        assert_eq!((herbs(&app), g.gold), (had, 0), "nothing taken");
    }
    let g = &mut app.session.as_mut().unwrap().g;
    g.add_item("coin_pouch", 1);
    confirm(&mut app);
    assert!(open(&app, "given"));
    assert_eq!(herbs(&app), had + 1);
    assert_eq!(app.session.as_ref().unwrap().g.gold, 60);
}

#[test]
fn a_game_left_while_the_lid_goes_up_finds_the_chest_shut() {
    let mut app = yard(4, true);
    app.press(Act::Confirm);
    ticks(&mut app, 3);
    let had = herbs(&app);
    reload(&mut app);
    assert!(!open(&app, "given"));
    let said = confirm(&mut app);
    assert!(said.starts_with("An extra blanket."), "{said}");
    assert_eq!(herbs(&app), had + 1);
}

#[test]
fn without_effects_or_frames_a_chest_opens_at_once() {
    for (x, id, effects) in [(4, "given", false), (13, "plain", true)] {
        let mut app = yard(x, effects);
        app.press(Act::Confirm);
        assert!(app.session.as_ref().unwrap().lid.is_none(), "{id}");
        assert!(open(&app, id), "{id}");
    }
}

#[test]
fn mistakes_in_a_chest_are_found() {
    assert_eq!(right_half("long_chest_l").as_deref(), Some("long_chest_r"));
    let right = right_half("long_chest_l_open");
    assert_eq!(right.as_deref(), Some("long_chest_r_open"));
    assert_eq!(right_half("sea_chest"), None);

    let sign = "[[signs]]\nat = [11, 1]\ntext = [\"No.\"]\n\n[legend]";
    for (from, to, what) in [
        (
            "blocked = [\"The key hangs from the handle.\"]\n",
            "",
            "chest ribbon: blocked_once needs blocked",
        ),
        (
            "blocked = [\"Something rolls inside.\"]",
            "blocked = [\"Something rolls inside.\"]\nitem = \"herb\"",
            "chest locked: it never opens, and nobody finds what is in it",
        ),
        (
            "\"test_long_l\"",
            "\"test_box\"",
            "chest long: look test_box of a wide one is not a left half (_l)",
        ),
        (
            "\"test_long_l\"",
            "\"stair_l\"",
            "chest long: unknown look stair_r",
        ),
        (
            "look = \"test_long_l\"\nlook_open = \"test_long_l_open\"\n",
            "",
            "chest long: a wide one needs a look",
        ),
        (
            "[legend]",
            sign,
            "chest long: the sign at (11, 1) keeps it from opening",
        ),
        (
            "##############\n..............",
            "##############\n...........r..",
            "chest long: test_long_r is still on the map under it at (11, 1)",
        ),
        (
            "at = [13, 1]\n",
            "at = [13, 1]\nwide = true\n",
            "chest plain at (14, 1) is outside the map",
        ),
    ] {
        assert_eq!(YARD.matches(from).count(), 1, "{from}");
        let yard = YARD.replace(from, to) + "\"r\" = \"test_long_r\"\n";
        let errors = load(&yard).err().unwrap_or_default();
        let want = format!("map yard: {what}");
        assert!(errors.contains(&want), "{want}: {errors:#?}");
    }
}

/// A game saved before the chest of the hero's room could be drawn open, with its herb taken.
#[test]
fn the_sea_chest_already_emptied_in_an_old_game_is_open_and_answers() {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let g = &mut app.session.as_mut().unwrap().g;
    g.chests.insert("lighthouse_sea_chest".into());
    stand(&mut app, "lighthouse_upstairs", (5, 4), Dir::Left);
    reload(&mut app);
    let s = app.session.as_ref().unwrap();
    let chest = s.field.chest_at(4, 4).expect("your sea chest");
    assert_eq!(chest.id, "lighthouse_sea_chest");
    assert_eq!(
        view::chest_sprite(&app.ctx.content, chest, true),
        Some("sea_chest_open")
    );
    let had = herbs(&app);
    assert_ne!(confirm(&mut app), "", "it answers");
    assert_eq!(herbs(&app), had, "and gives nothing more");
}

/// Every chest on a map can be opened, or says something: none is only a drawing.
#[test]
fn every_chest_in_the_game_answers() {
    let c = Ctx::boot(None).expect("content loads").content;
    let is_chest = |tile: &str| {
        matches!(tile, "blanket_chest" | "sea_chest" | "chest_closed")
            || tile.starts_with("long_chest_")
    };
    let mut silent = Vec::new();
    // The chests of a generated floor are all made to open.
    for (id, m) in c.maps.iter().filter(|(_, m)| m.def.generator.is_none()) {
        let mut cells: BTreeSet<(Cell, &str)> = BTreeSet::new();
        for y in 0..m.height {
            for x in 0..m.width {
                let tile = m.tile_at(x, y).map(|t| c.tile(t).id.as_str());
                cells.extend(tile.map(|t| ((x, y), t)));
            }
        }
        cells.extend(m.def.patches.iter().map(|p| (p.at, p.tile.as_str())));
        for set in &m.def.patch_sets {
            for (y, row) in set.rows().iter().enumerate() {
                for (x, key) in row.chars().enumerate() {
                    let at = (set.at.0 + x as i32, set.at.1 + y as i32);
                    let tile = set.legend.get(&key.to_string());
                    cells.extend(tile.map(|t| (at, t.as_str())));
                }
            }
        }
        for (at, tile) in cells.into_iter().filter(|(_, t)| is_chest(t)) {
            // One that is hidden says nothing once it is found.
            let chest = (m.def.chests.iter()).any(|ch| !ch.hidden && ch.cells().any(|p| p == at));
            let sign = (m.def.signs.iter())
                .any(|s| s.at == at && (s.scene.is_some() || !s.text.is_empty()));
            if !chest && !sign {
                silent.push(format!("{id} {at:?}: {tile}"));
            }
        }
    }
    assert!(silent.is_empty(), "say nothing:\n{}", silent.join("\n"));
}

/// The chests at the lighthouse that only tell what is in them open like any other: the lid goes
/// up, then the words, those of that point of the story. They stay open, after a load too, and
/// tell it again.
#[test]
fn the_chests_that_only_tell_open_and_stay_open() {
    for (map, at, said, after) in [
        (
            "lighthouse_gran",
            (2, 5),
            "under the shawls",
            "Gran's shawls.",
        ),
        (
            "lighthouse_parents",
            (11, 6),
            "No sign of the left one",
            "Dad's right boot.",
        ),
        (
            "lighthouse_attic",
            (9, 7),
            "a lantern with no oil",
            "a lantern with no oil",
        ),
    ] {
        let mut app = demo::village(Ctx::boot(None).expect("content loads"));
        app.ctx.settings.effects = true;
        let content = app.ctx.content.clone();
        let g = &mut app.session.as_mut().unwrap().g;
        for f in ["massacre", "grandpa_clothes", "take_boat"] {
            g.flags.remove(f);
        }
        app.warp(map, 6, 5);
        let from = {
            let s = app.session.as_ref().unwrap();
            [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
                .into_iter()
                .map(|d| ((at.0 - d.delta().0, at.1 - d.delta().1), d))
                .find(|((x, y), _)| s.field.walkable(*x, *y, &content, &s.g))
                .unwrap_or_else(|| panic!("{map}: no way to it"))
        };
        stand(&mut app, map, from.0, from.1);
        let id = {
            let s = app.session.as_ref().unwrap();
            let chest = s.field.chest_at(at.0, at.1).expect("a chest");
            assert!(chest.held().is_none() && chest.gold == 0, "{map}");
            let look = |opened| view::chest_sprite(&content, chest, opened);
            assert_eq!(look(false), Some("sea_chest"));
            assert_eq!(look(true), Some("sea_chest_open"));
            chest.id.clone()
        };
        assert!(!open(&app, &id), "{map}: shut");
        app.press(Act::Confirm);
        assert!(
            app.session.as_ref().unwrap().lid.is_some(),
            "{map}: the lid"
        );
        let words = read(&mut app);
        assert!(words.contains(said), "{map}: {words}");
        assert!(!words.contains("empty"), "{map}: {words}");
        assert!(open(&app, &id), "{map}: open");
        reload(&mut app);
        assert!(open(&app, &id), "{map}: still open");
        let g = &mut app.session.as_mut().unwrap().g;
        g.flags.insert("massacre".into());
        app.press(Act::Confirm);
        assert!(app.session.as_ref().unwrap().lid.is_none(), "{map}: once");
        let words = read(&mut app);
        assert!(words.contains(after), "{map}: {words}");
    }
}

/// A chest on a map opens or is locked: none is a piece of furniture with only words.
#[test]
fn no_chest_is_only_furniture() {
    let c = Ctx::boot(None).expect("content loads").content;
    let is_chest = |t: &str| {
        matches!(t, "blanket_chest" | "sea_chest" | "chest_closed") || t.starts_with("long_chest_")
    };
    for (id, m) in &c.maps {
        let patched = m.def.patches.iter().map(|p| &p.tile);
        for t in m.def.legend.values().chain(patched) {
            assert!(!is_chest(t), "{id}: {t} is drawn as a tile, not a chest");
        }
    }
}

#[test]
fn a_chest_told_by_a_scene_holds_nothing_else() {
    let told = "text = [\"A sling with a broken band.\"]";
    let scene = "scene = \"gran_chest\"";
    assert!(load(&YARD.replace(told, scene)).is_ok());
    for more in ["item = \"herb\"", "gold = 5", "blocked = [\"Shut.\"]", told] {
        let errors = load(&YARD.replace(told, &format!("{scene}\n{more}"))).err();
        let errors = errors.unwrap_or_default();
        assert!(
            errors
                .iter()
                .any(|e| e.contains("its scene tells all there is")),
            "{more}: {errors:?}"
        );
    }
    let errors = load(&YARD.replace(told, "scene = \"nowhere\"")).err();
    let errors = errors.unwrap_or_default();
    assert!(errors.iter().any(|e| e.contains("unknown scene nowhere")));
}

/// Gran's cupboard shows her herbs until they are found, then stands open and empty, in a game
/// already begun with them found too.
#[test]
fn a_searched_cupboard_looks_searched() {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    app.ctx.settings.effects = true;
    stand(&mut app, "lighthouse", (3, 3), Dir::Left);
    let shown = |app: &App| {
        let s = app.session.as_ref().unwrap();
        let chest = s.field.chest_at(2, 3).expect("the cupboard");
        assert_eq!(chest.id, "lighthouse_cupboard");
        assert!(!s.field.walkable(2, 3, &app.ctx.content, &s.g));
        let sprite = view::chest_sprite(&app.ctx.content, chest, open(app, &chest.id));
        sprite.expect("it is always there").to_string()
    };
    assert_eq!(shown(&app), "cupboard_full");
    let had = herbs(&app);
    app.press(Act::Confirm);
    assert!(
        app.session.as_ref().unwrap().lid.is_some(),
        "its doors open"
    );
    let said = read(&mut app);
    assert!(!said.contains("chest"), "{said}");
    assert_eq!(herbs(&app), had + 1);
    assert_eq!(shown(&app), "cupboard_searched");
    let said = confirm(&mut app);
    assert!(said.contains("taken the herb already"), "{said}");
    assert_eq!(herbs(&app), had + 1, "once");
    reload(&mut app);
    assert_eq!(shown(&app), "cupboard_searched");

    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let g = &mut app.session.as_mut().unwrap().g;
    g.chests.insert("lighthouse_cupboard".into());
    stand(&mut app, "lighthouse", (3, 3), Dir::Left);
    assert_eq!(shown(&app), "cupboard_searched", "found in an older game");
}
