//! The small map in the top right corner: it opens and closes with a key of its own (N unless
//! the player changes it) or a click, the choice is kept for the next game, and it makes way
//! for whatever needs the room.

use code2quest::app::talk::Talk;
use code2quest::app::{
    App, BATTLE_FADE_OUT_FRAMES, Click, Ctx, FADE_IN_FRAMES, Mode, Settings, demo, view,
};
use code2quest::input::{Act, Keymap};
use code2quest::key::{KeyCode, KeyEvent};
use code2quest::render::surface::Layer;
use code2quest::ui::INK;
use code2quest::web::proto::grid_for;
use ratatui::layout::Rect;
use std::collections::BTreeMap;

/// The common windows, the lowest ones too.
const WINDOWS: [(u32, u32); 7] = [
    (1920, 1080),
    (1920, 950),
    (1920, 911),
    (1366, 640),
    (1366, 607),
    (1280, 720),
    (2560, 1440),
];

/// The village with no transitions, and no name of a place up.
fn village() -> App {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let s = Settings {
        effects: false,
        ..app.ctx.settings.clone()
    };
    app.set_settings(s);
    app.session.as_mut().unwrap().banner = None;
    app
}

fn set(app: &mut App, panel: bool, minimap: bool) {
    let mut s = app.ctx.settings.clone();
    (s.panel, s.minimap) = (panel, minimap);
    app.set_settings(s);
}

/// The small map or its mark on a screen of `w` x `h` cells, as painted, and all the layers.
fn corner(app: &App, (w, h): (u16, u16)) -> (Option<Layer>, Vec<Layer>) {
    app.surface.take_layers();
    demo::render(app, w, h);
    let layers = app.surface.take_layers();
    let hits = app.hits.borrow();
    let at = (hits.iter()).find(|(_, c)| *c == Click::Key(Act::Minimap));
    let layer = at.map(|(r, _)| {
        let found = layers.iter().find(|l| l.area == *r);
        found.expect("painted where it is clicked").clone()
    });
    (layer, layers)
}

/// The cells it takes: the map is tall, the mark is small.
fn cells(app: &App, grid: (u16, u16)) -> Option<Rect> {
    corner(app, grid).0.map(|l| l.area)
}

const GRID: (u16, u16) = (106, 30);
const MAP: (u16, u16) = (22, 9);

fn is_map(r: Rect) -> bool {
    (r.width, r.height) == MAP
}

fn is_mark(r: Rect) -> bool {
    r.width <= 6 && r.height <= 2
}

#[test]
fn it_has_its_own_free_key_that_can_be_changed() {
    let k = Keymap::parse(Keymap::default_text()).unwrap();
    assert_eq!(Act::parse("minimap"), Some(Act::Minimap));
    assert_eq!(k.keys(Act::Minimap), ["n"]);
    assert_eq!(k.owner("n"), Some(Act::Minimap));
    for a in Act::all().filter(|&a| a != Act::Minimap) {
        assert!(!k.keys(a).iter().any(|key| key == "n"), "{a:?} has N too");
    }
    // The large map keeps M.
    assert_eq!(k.owner("m"), Some(Act::Map));
    let own = BTreeMap::from([("minimap".to_string(), vec!["l".to_string()])]);
    assert_eq!(k.with(&own).owner("l"), Some(Act::Minimap));
    // Whoever had already given N to something else keeps it there.
    let own = BTreeMap::from([("inventory".to_string(), vec!["n".to_string()])]);
    let n = KeyEvent::from(KeyCode::Char('n'));
    assert_eq!(k.with(&own).action(&n), Some(Act::Inventory));
    // And is not told that it opens the small map.
    assert_eq!(k.label(Act::Minimap), "n");
    assert_eq!(k.with(&own).label(Act::Minimap), "");
    assert_eq!(k.with(&own).label(Act::Inventory), "n");
}

#[test]
fn it_starts_open_and_the_choice_is_kept_for_the_next_game() {
    let dir = std::env::temp_dir().join(format!("c2q-minimap-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    assert!(Settings::load(None).minimap);
    let mut app = village();
    app.press(Act::Minimap);
    assert!(!app.ctx.settings.minimap);
    app.ctx.settings.save(Some(&dir));
    assert!(!Settings::load(Some(&dir)).minimap);
    // Settings written before it could close keep the rest and show it.
    std::fs::write(dir.join("settings.toml"), "panel = false\n").unwrap();
    let old = Settings::load(Some(&dir));
    assert!(old.minimap && !old.panel);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn it_opens_and_closes_in_every_window_with_the_panel_open_and_closed() {
    let mut app = village();
    for (w, h) in WINDOWS {
        let (cols, rows, _) = grid_for(w, h, 100, 0);
        for panel in [true, false] {
            set(&mut app, panel, true);
            let area = view::layout(Rect::new(0, 0, cols, rows), panel).0;
            let open = cells(&app, (cols, rows)).expect("the map");
            app.press(Act::Minimap);
            let closed = cells(&app, (cols, rows)).expect("the mark");
            app.press(Act::Minimap);
            assert_eq!(cells(&app, (cols, rows)), Some(open), "back as it was");
            let at = format!("{w}x{h}, panel {panel}: {open:?} {closed:?}");
            assert!(is_map(open) && is_mark(closed), "{at}");
            for r in [open, closed] {
                // In the corner of the map, below the page's own buttons.
                assert_eq!((r.right(), r.y), (area.right() - 1, 2), "{at}");
                assert!(r.bottom() < area.bottom(), "{at}");
            }
        }
    }
}

#[test]
fn a_click_on_it_or_on_its_mark_does_what_the_key_does() {
    let mut app = village();
    let open = cells(&app, GRID).unwrap();
    // Anywhere else on the map nothing happens.
    app.click(open.x - 2, open.y);
    assert!(app.ctx.settings.minimap);
    app.click(open.x + 1, open.y + 1);
    assert!(!app.ctx.settings.minimap);
    let mark = cells(&app, GRID).unwrap();
    // Where the map was there is only the game now.
    app.click(open.x + 1, open.y + 4);
    assert!(!app.ctx.settings.minimap);
    app.click(mark.x + 1, mark.y);
    assert!(app.ctx.settings.minimap);
    assert_eq!(cells(&app, GRID), Some(open));
}

#[test]
fn the_panel_never_has_a_map_of_its_own() {
    let mut app = village();
    for minimap in [true, false] {
        set(&mut app, true, minimap);
        for (w, h) in [(106, 25), (106, 30), (133, 37), (160, 45), (160, 60)] {
            let side = view::layout(Rect::new(0, 0, w, h), true).1.unwrap();
            let (_, layers) = corner(&app, (w, h));
            let large = |l: &Layer| l.area.x >= side.x && l.area.height > 3;
            assert!(!layers.iter().any(large), "{w}x{h}");
        }
    }
}

#[test]
fn it_makes_way_for_a_conversation_and_comes_back_as_it_was() {
    for minimap in [true, false] {
        let mut app = village();
        set(&mut app, true, minimap);
        let before = cells(&app, GRID);
        let npc = app.session.as_ref().unwrap().field.npcs[0].npc.clone();
        let talk = Talk::npc(&mut app, &npc).unwrap();
        app.stack.push(Mode::Talk(Box::new(talk)));
        let (hit, layers) = corner(&app, GRID);
        assert!(hit.is_none());
        let at = before.unwrap();
        assert!(!layers.iter().any(|l| l.area == at), "still painted");
        app.stack.pop();
        assert_eq!(cells(&app, GRID), before);
        assert_eq!(app.ctx.settings.minimap, minimap);
    }
}

#[test]
fn a_room_seen_whole_and_a_small_screen_have_none() {
    let mut app = village();
    // A phone: too little of the map is left.
    assert_eq!(cells(&app, (60, 34)), None);
    app.press(Act::Minimap);
    assert!(app.ctx.settings.minimap, "nothing to close");
    let d = app.ctx.content.map("thornwick_cottage").clone();
    app.warp("thornwick_cottage", d.width / 2, d.height / 2 + 1);
    app.stack.truncate(1);
    app.session.as_mut().unwrap().banner = None;
    assert_eq!(cells(&app, GRID), None);
    app.press(Act::Minimap);
    assert!(app.ctx.settings.minimap, "nothing to close");
}

/// While the name of a place is up it is away, and the key does not change what comes back.
#[test]
fn it_makes_way_for_the_name_of_a_place() {
    let mut app = village();
    app.warp("vale", 100, 100);
    app.stack.truncate(1);
    app.warp("thornwick", 40, 30);
    app.stack.truncate(1);
    assert!(app.session.as_ref().unwrap().banner.is_some());
    assert_eq!(cells(&app, GRID), None);
    app.press(Act::Minimap);
    assert!(app.ctx.settings.minimap);
    app.session.as_mut().unwrap().banner = None;
    assert!(is_map(cells(&app, GRID).unwrap()));
}

/// It goes dark with the scene before a battle, open or closed.
#[test]
fn it_fades_with_the_scene() {
    let mut app = village();
    let s = Settings {
        effects: true,
        ..app.ctx.settings.clone()
    };
    app.set_settings(s);
    for _ in 0..FADE_IN_FRAMES {
        app.tick();
    }
    app.stack.truncate(1);
    app.session.as_mut().unwrap().banner = None;
    let edge = |app: &mut App, minimap: bool| {
        app.ctx.settings.minimap = minimap;
        let c = corner(app, GRID).0.expect("on the map").canvas;
        c.get(c.width / 2, 0)
    };
    let solid = [true, false].map(|m| edge(&mut app, m));
    let enemy = app.ctx.content.enemies.keys().next().unwrap().clone();
    app.start_battle(vec![enemy], None, None);
    for _ in 0..BATTLE_FADE_OUT_FRAMES / 2 {
        app.tick();
    }
    let d = app.darkness().expect("half way to black");
    assert!(d > 0.1 && d < 1.0, "{d}");
    for (minimap, solid) in [true, false].into_iter().zip(solid) {
        assert_eq!(edge(&mut app, minimap), solid.lerp(INK, d), "{minimap}");
    }
}

/// The hero under it, or two steps from it, shows through.
#[test]
fn it_turns_faint_over_the_hero() {
    let mut app = village();
    // 1280x720, two pixels to a pixel of the font.
    app.surface.set_cell_size((12, 24));
    app.surface.set_window((1280, 720));
    // The colour of its frame, unless the game shows through.
    let frame = |app: &App| {
        let c = corner(app, GRID).0.expect("the map").canvas;
        c.get(c.width / 2, 1)
    };
    let solid = frame(&app);
    app.warp("reedholm", 58, 6);
    app.stack.truncate(1);
    app.session.as_mut().unwrap().banner = None;
    assert_ne!(frame(&app), solid);
    // Away from it, solid again.
    app.warp("reedholm", 20, 40);
    app.stack.truncate(1);
    app.session.as_mut().unwrap().banner = None;
    assert_eq!(frame(&app), solid);
}

/// With the panel hidden a mark with its key stays at the bottom of the screen, and a click on
/// it brings the panel back.
#[test]
fn a_mark_brings_the_panel_back() {
    let mark = |app: &App, (w, h): (u16, u16)| {
        demo::render(app, w, h);
        let hits = app.hits.borrow();
        let at = hits.iter().find(|(_, c)| *c == Click::Key(Act::Panel));
        at.map(|(r, _)| *r)
    };
    let mut app = village();
    for (w, h) in WINDOWS {
        let (cols, rows, _) = grid_for(w, h, 100, 0);
        for minimap in [true, false] {
            set(&mut app, false, minimap);
            let r = mark(&app, (cols, rows)).expect("the mark");
            assert!(is_mark(r), "{w}x{h}: {r:?}");
            assert_eq!((r.right(), r.bottom()), (cols - 1, rows - 1), "{w}x{h}");
            assert!(!cells(&app, (cols, rows)).unwrap().intersects(r));
            app.click(r.x + 1, r.y);
            assert!(app.ctx.settings.panel, "{w}x{h}");
        }
    }
    // Away during a conversation.
    set(&mut app, false, true);
    let npc = app.session.as_ref().unwrap().field.npcs[0].npc.clone();
    let talk = Talk::npc(&mut app, &npc).unwrap();
    app.stack.push(Mode::Talk(Box::new(talk)));
    assert_eq!(mark(&app, GRID), None);
}

/// A chest at the end of a hidden way does not show on it while the trees stand over it, and
/// does once its clearing is open.
#[test]
fn a_chest_still_in_the_wood_does_not_show_on_it() {
    let mut app = village();
    set(&mut app, true, true);
    app.warp("thornwick", 29, 50);
    app.session.as_mut().unwrap().banner = None;
    let content = app.ctx.content.clone();
    let at = (28, 56);
    let den = |app: &App| {
        let f = &app.session.as_ref().unwrap().field;
        assert!(f.chest_at(at.0, at.1).is_some(), "the chest of the den");
        content.tile(f.tile(at.0, at.1).unwrap()).forest.is_some()
    };
    // Whether the map differs without the chest.
    let shows = |app: &mut App| {
        let with = corner(app, GRID).0.unwrap();
        let chests = app.session.as_ref().unwrap().field.chests.clone();
        let s = app.session.as_mut().unwrap();
        s.field.chests.retain(|c| c.at != at);
        let without = corner(app, GRID).0.unwrap();
        app.session.as_mut().unwrap().field.chests = chests;
        with.canvas.pixels != without.canvas.pixels
    };
    assert!(den(&app), "under the trees at first");
    assert!(!shows(&mut app), "it tells of the den");
    // Every flag the changes on its cell hang on: the clearing opens.
    let m = &content.maps["thornwick"];
    let sets = m.def.patch_sets.iter().zip(&m.sets);
    let here = sets.filter(|(_, cells)| cells.iter().any(|(c, _)| *c == at));
    let flags: Vec<String> = here
        .flat_map(|(set, _)| &set.when)
        .filter_map(|w| w.strip_prefix("flag:"))
        .map(String::from)
        .collect();
    assert!(!flags.is_empty(), "nothing opens the den");
    let s = app.session.as_mut().unwrap();
    s.g.flags.extend(flags);
    s.field.refresh(&s.g, &content);
    assert!(!den(&app), "the clearing is open");
    assert!(shows(&mut app), "the chest found does not show");
}
