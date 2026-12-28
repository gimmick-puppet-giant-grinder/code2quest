//! The wolves of the old mill: seen from the first day until they are beaten, a scene before
//! the fight, one line from the second time on, and they walk off before dusk.

mod player;

use code2quest::app::{App, Mode, demo};
use code2quest::game::state::Dir;
use code2quest::input::Act;
use player::*;

const PACK: [&str; 3] = ["mill_howlgrima", "mill_pup_a", "mill_pup_b"];
const HOME: [(i32, i32); 3] = [(84, 59), (85, 59), (85, 60)];
const BEFORE: [&str; 4] = [
    "Something growls behind the mill.",
    "A huge she-wolf comes out, with two cubs hidden between her legs. She howls, and she is \
     crying as she does it.",
    "Easy. I was just leaving.",
    "She isn't.",
];
const AGAIN: &str = "The she-wolf is still here. This time she was waiting for you.";
const AFTER: [&str; 2] = [
    "The she-wolf struggles to her feet. She gathers up her cubs one at a time and goes off \
     towards the hills.",
    "She kept looking at the sea. It wasn't me she was afraid of.",
];

fn pack(app: &App) -> Vec<Option<(i32, i32)>> {
    let npcs = &app.session.as_ref().unwrap().field.npcs;
    let at = |id: &str| npcs.iter().find(|n| n.npc == id).map(|n| (n.x, n.y));
    PACK.iter().map(|id| at(id)).collect()
}

/// The words before the very first battle of a game come between the scene and the fight:
/// they are not on trial here. Nor is what `toughen` had to say of the levels it gave, which
/// would come out with the first scene.
fn seen_a_battle(app: &mut App) {
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.insert(code2quest::app::FIRST_BATTLE_SEEN.into());
    app.messages();
}

fn hour(app: &App) -> (u64, u64) {
    let t = &app.session.as_ref().unwrap().g.time;
    (t.day(), t.hour())
}

/// Read on, every page once, until `screen` is on top.
fn read_until(app: &mut App, screen: &str) -> Vec<String> {
    let mut said: Vec<String> = Vec::new();
    for _ in 0..4000 {
        if top(app) == screen {
            return said;
        }
        if top(app) == "talk" {
            let page = demo::said(app)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !page.is_empty() && said.last() != Some(&page) {
                said.push(page);
            }
            app.press(Act::Confirm);
        }
        ticks(app, 4);
    }
    panic!("never came to {screen}: {said:?}");
}

/// Up to the mill, and what is said before the fight.
fn meet(app: &mut App) -> Vec<String> {
    settle(app);
    assert_eq!(pack(app), HOME.map(Some), "they are there to be seen");
    let cells = triggers_for(app, "mill_wolves");
    // Up to a cell beside them, and then one step: walking on would read the scene through.
    let sides = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];
    let near: Vec<(i32, i32)> = cells
        .iter()
        .flat_map(|c| sides.map(|d| (c.0 - d.delta().0, c.1 - d.delta().1)))
        .filter(|p| !cells.contains(p))
        .collect();
    assert!(walk_around(app, &near, &cells), "no way to the mill");
    let at = pos(app);
    let on = |d: &Dir| cells.contains(&(at.0 + d.delta().0, at.1 + d.delta().1));
    let d = sides.into_iter().find(on).expect("beside the scene");
    app.press(act_for(d));
    read_until(app, "battle")
}

#[test]
fn the_wolves_come_out_fight_and_walk_off_before_dusk() {
    let dir = TempDir::new("mill-won");
    let mut app = landed(&dir);
    seen_a_battle(&mut app);
    go_out(&mut app, Dir::Up, "vale");
    let day = hour(&app).0;
    assert_eq!(meet(&mut app).join(" "), BEFORE.join(" "));

    // The fight, up to the first words after it.
    for i in 0..3000 {
        if top(&app) == "talk" && demo::said(&app).starts_with("The she-wolf") {
            break;
        }
        assert!(i < 2999, "the fight never ends");
        app.press(Act::Confirm);
        ticks(&mut app, 4);
    }
    assert!(flag(&app, "wolves_done"));
    let stood = pack(&app);
    assert!(stood.iter().all(Option::is_some), "still there: {stood:?}");

    // They walk: some way on they are neither where they were nor gone.
    let mut on_the_way = false;
    let mut said: Vec<String> = Vec::new();
    for _ in 0..4000 {
        let Some(Mode::Talk(t)) = app.stack.last() else {
            break;
        };
        if t.walking() {
            let now = pack(&app);
            on_the_way |= now.iter().zip(&stood).all(|(n, s)| n.is_some() && n != s);
        } else {
            let page = demo::said(&app)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !page.is_empty() && said.last() != Some(&page) {
                said.push(page);
            }
            app.press(Act::Confirm);
        }
        ticks(&mut app, 1);
    }
    assert!(on_the_way, "they walk off");
    assert_eq!(said.join(" "), AFTER.join(" "));
    settle(&mut app);
    assert_eq!(pack(&app), [None; 3], "gone");
    assert_eq!(hour(&app), (day, 18), "dusk, the same day");
}

#[test]
fn after_a_defeat_one_line_and_the_fight() {
    let dir = TempDir::new("mill-lost");
    let mut app = landed(&dir);
    seen_a_battle(&mut app);
    go_out(&mut app, Dir::Up, "vale");
    let strong = app.session.as_ref().unwrap().g.party.clone();
    {
        let g = &mut app.session.as_mut().unwrap().g;
        for c in &mut g.party {
            c.hp = 1;
            c.level = 1;
            c.base = Default::default();
        }
    }
    let then = hour(&app);
    assert_eq!(meet(&mut app).join(" "), BEFORE.join(" "));
    settle(&mut app);
    assert!(!flag(&app, "wolves_done"), "lost");
    assert!(flag(&app, "wolves_met"), "she has been met");
    assert_eq!(hour(&app), then, "a defeat takes no time");
    app.session.as_mut().unwrap().g.party = strong;

    // Kept and opened again between the two times.
    app.autosave(true);
    let mut app = reopen(app, &dir, 0);
    go_out(&mut app, Dir::Up, "vale");
    assert_eq!(meet(&mut app).join(" "), AGAIN);
    settle(&mut app);
    assert!(flag(&app, "wolves_done"));
}

/// From every side the scene plays before anyone gets next to them, and they shut no road.
#[test]
fn nobody_gets_to_the_wolves_without_the_scene() {
    let dir = TempDir::new("mill-round");
    let mut app = landed(&dir);
    go_out(&mut app, Dir::Up, "vale");
    let cells = triggers_for(&app, "mill_wolves");
    let s = app.session.as_ref().unwrap();
    let open = |x, y| s.field.walkable(x, y, &app.ctx.content, &s.g);
    for (x, y) in HOME {
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let at = (x + dx, y + dy);
            assert!(
                HOME.contains(&at) || cells.contains(&at) || !open(at.0, at.1),
                "{at:?} is beside them with no scene"
            );
        }
    }
    // With the scene's cells shut too, Thornwick and the road east, as far as the high
    // water, are still one piece.
    let shut: Vec<(i32, i32)> = cells.iter().copied().chain(HOME).collect();
    for goal in [(66, 77), (175, 96)] {
        assert!(
            first_step_around(&app, &[goal], &shut).is_some() || pos(&app) == goal,
            "no way to {goal:?}"
        );
    }
}
