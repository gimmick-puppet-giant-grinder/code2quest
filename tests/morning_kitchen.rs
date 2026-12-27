//! The morning after, in the lighthouse's kitchen: the scene starts in the black between the
//! two floors, and nobody ever sees the room without the three on its floor.

mod player;

use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::field::Field;
use code2quest::game::GameState;
use code2quest::input::Act;
use player::*;

const THREE: [(&str, (i32, i32)); 3] = [("father", (7, 3)), ("gran", (4, 6)), ("mother", (3, 3))];

/// The hero awake on `map`, on the morning after.
fn morning(app: &App, map: &str, at: (i32, i32)) -> GameState {
    let mut g = app.session.as_ref().unwrap().g.clone();
    g.map = map.into();
    (g.x, g.y) = at;
    g.flags = ["clock_still", "bedtime", "massacre", "first_battle_seen"]
        .map(String::from)
        .into();
    g
}

/// The game opened, as from the title.
fn open(app: &mut App, g: GameState) {
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
}

fn seen(app: &App) -> bool {
    let g = &app.session.as_ref().unwrap().g;
    g.flags.contains("saw_family")
}

/// Whether the picture on screen has anything of the map in it, and on the kitchen's map that
/// the three lie where they fell.
fn look(app: &App, when: &str) -> bool {
    let s = app.session.as_ref().unwrap();
    let covered = match app.stack.last() {
        Some(Mode::Talk(t)) => t.full_screen(),
        _ => false,
    };
    let black = app.darkness() == Some(1.0) || app.talk_darkness() == Some(1.0);
    let shown = !covered && !black;
    if s.g.map == "lighthouse" {
        let mut lying: Vec<_> = s.field.npcs.iter().map(|n| (&*n.npc, (n.x, n.y))).collect();
        lying.sort();
        assert_eq!(lying, THREE, "{when}");
        assert!(!shown || seen(app), "{when}: the kitchen before its scene");
    }
    shown
}

/// Read the scene to its end, looking at every frame; the hero is then at the stairs' foot,
/// with the room in sight.
fn read(app: &mut App, name: &str) {
    for i in 0..3000 {
        let shown = look(app, &format!("{name}, frame {i}"));
        if top(app) == "explore" && seen(app) && shown {
            assert_eq!(pos(app), (6, 2), "{name}");
            return;
        }
        if i % 4 == 0 && top(app) == "talk" {
            app.press(Act::Confirm);
        }
        app.tick();
    }
    panic!("{name}: the scene never ends");
}

#[test]
fn coming_down_the_kitchen_is_never_seen_without_the_three() {
    for effects in [true, false] {
        let mut app = demo::village(Ctx::boot(None).expect("content loads"));
        app.ctx.settings.effects = effects;
        let g = morning(&app, "lighthouse_upstairs", (8, 4));
        open(&mut app, g);
        let name = format!("effects {effects}");
        // Onto the stairs, step by step.
        let down: Vec<_> = {
            let warps = &app.ctx.content.map("lighthouse_upstairs").def.warps;
            let down = warps.iter().filter(|w| w.to == "lighthouse");
            down.map(|w| w.at).collect()
        };
        for i in 0..200 {
            look(&app, &format!("{name}, on the stairs {i}"));
            if app.session.as_ref().unwrap().g.map == "lighthouse" {
                break;
            }
            let walking = app.session.as_ref().unwrap().walk.is_some();
            if !walking && !app.closing() {
                let d = first_step(&app, &down).expect("a way down");
                app.press(act_for(d));
            }
            app.tick();
        }
        assert_eq!(top(&app), "talk", "{name}: the scene is there at once");
        read(&mut app, &name);
        // Once only.
        for _ in 0..60 {
            app.tick();
            assert_eq!(top(&app), "explore", "{name}");
        }
    }
}

#[test]
fn a_game_saved_in_the_kitchen_before_the_scene_opens_with_it() {
    let mut app = demo::village(Ctx::boot(None).expect("content loads"));
    let c = app.ctx.content.clone();
    let g = morning(&app, "lighthouse", (6, 2));
    let f = Field::enter("lighthouse", &g, &c);
    let cells: Vec<(i32, i32)> = (0..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .filter(|&(x, y)| f.walkable(x, y, &c, &g))
        .chain(THREE.map(|(_, at)| at))
        .collect();
    assert!(cells.len() > 20, "{cells:?}");
    for at in cells {
        let g = morning(&app, "lighthouse", at);
        open(&mut app, g);
        assert_eq!(top(&app), "talk", "{at:?}");
        read(&mut app, &format!("saved on {at:?}"));
    }
}
