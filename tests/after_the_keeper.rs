//! What the hero did shows afterwards: the wolves of the mill come home and rest, nobody's enemy,
//! and Aldren's chairs stand at his table again once the four shells of his family are with him.

mod player;

use code2quest::app::App;
use code2quest::game::state::Dir;
use player::*;

type Cell = (i32, i32);

const PACK: [(&str, Cell); 3] = [
    ("mill_howlgrima", (81, 60)),
    ("mill_pup_a", (80, 61)),
    ("mill_pup_b", (82, 61)),
];
/// Under the old mill, where one stands to look at it.
const MILL: Cell = (79, 59);
const TOWN_GATE: Cell = (66, 77);

const CHAIRS: [(Cell, &str); 4] = [
    ((2, 7), "chair_side_r"),
    ((2, 9), "chair_side_r"),
    ((4, 6), "chair_side_l"),
    ((4, 8), "chair_side_l"),
];
const ALONE: Cell = (2, 5);
const TABLE: std::ops::RangeInclusive<i32> = 4..=10;
const STACK: Cell = (15, 6);

fn set(app: &mut App, flags: &[&str]) {
    let s = app.session.as_mut().unwrap();
    s.g.flags.extend(flags.iter().map(|f| f.to_string()));
    s.field.refresh(&s.g, &app.ctx.content);
}

fn does(app: &mut App, what: &[&str]) {
    let what: Vec<String> = what.iter().map(|w| w.to_string()).collect();
    let s = app.session.as_mut().unwrap();
    s.g.apply_all(&what, &app.ctx.content);
}

fn tile(app: &App, at: Cell) -> String {
    let i = app.session.as_ref().unwrap().field.tile(at.0, at.1);
    app.ctx.content.tile(i.expect("on the map")).id.clone()
}

fn at(app: &App, npc: &str) -> Option<Cell> {
    let npcs = &app.session.as_ref().unwrap().field.npcs;
    npcs.iter().find(|n| n.npc == npc).map(|n| (n.x, n.y))
}

/// Everything said by what is in front, as one line.
fn read_at(app: &mut App, at: Cell) -> String {
    settle(app);
    face_and_use(app, at);
    let said = settle_reading(app, true);
    let mut pages: Vec<String> = Vec::new();
    for l in said.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if pages.last().is_none_or(|p| p != l) {
            pages.push(l.to_string());
        }
    }
    pages.join(" ")
}

/// Whether the party can come to stand beside `at`.
fn reached(app: &App, at: Cell) -> bool {
    let beside = [(0, 1), (0, -1), (1, 0), (-1, 0)].map(|(x, y)| (at.0 + x, at.1 + y));
    beside.contains(&pos(app)) || first_step(app, &beside).is_some()
}

fn at_the_mill(dir: &TempDir, flags: &[&str]) -> App {
    let mut app = landed(dir);
    // The levels just given are news, and the first scene would tell them.
    app.session.as_mut().unwrap().g.messages.clear();
    set(&mut app, flags);
    app.warp("vale", TOWN_GATE.0, TOWN_GATE.1);
    settle(&mut app);
    app
}

#[test]
fn the_wolves_come_home_after_the_keeper_and_leave_the_way_to_the_mill() {
    let dir = TempDir::new("after-wolves");
    let mut app = at_the_mill(&dir, &["wolves_met", "wolves_done", "night_passed"]);
    for (npc, _) in PACK {
        assert_eq!(at(&app, npc), None, "{npc} is in the hills until then");
    }
    set(&mut app, &["keeper_down", "nilo_met_after"]);
    for (npc, home) in PACK {
        assert_eq!(at(&app, npc), Some(home), "{npc}");
    }
    let s = app.session.as_ref().unwrap();
    let mother = s.field.npcs.iter().find(|n| n.npc == PACK[0].0).unwrap();
    assert!(mother.fallen, "she lies down");

    // To the mill and back, and past all three, with no fight: the scene of the first day is over.
    assert!(walk_to(&mut app, &[MILL]), "the way to the mill is open");
    assert_eq!(pos(&app), MILL);
    for (npc, home) in PACK {
        assert!(reached(&app, home), "{npc} can be spoken to");
    }
    let xp = |app: &App| app.session.as_ref().unwrap().g.party[0].xp;
    let before = xp(&app);

    let first = read_at(&mut app, PACK[0].1);
    assert_eq!(
        first,
        "The she-wolf lifts her head, looks at you, and lays it down again. One of the cubs bites \
         your boot, out of habit.",
        "without Mira nobody asks"
    );
    for (_, home) in PACK {
        assert_eq!(
            read_at(&mut app, home),
            "The cubs are playing at who howls worst. They both win."
        );
    }
    assert_eq!(xp(&app), before, "nobody fought");
    assert!(walk_to(&mut app, &[TOWN_GATE]), "and back");
}

#[test]
fn mira_asks_about_the_wolves_whichever_of_them_is_spoken_to_first() {
    for (npc, home) in PACK {
        let dir = TempDir::new(&format!("after-{npc}"));
        let mut app = at_the_mill(
            &dir,
            &[
                "wolves_met",
                "wolves_done",
                "night_passed",
                "keeper_down",
                "nilo_met_after",
            ],
        );
        does(&mut app, &["recruit:mira"]);
        assert!(with_mira(&app));
        let said = read_at(&mut app, home);
        assert!(
            said.ends_with("out of habit. Friends of yours? We met over a few bites."),
            "{npc}: {said}"
        );
    }
}

/// With Mira in the coffin only what she says is left out, and what the hero answers her.
#[test]
fn the_wolves_are_looked_at_with_mira_in_the_coffin_too() {
    for (npc, home) in PACK {
        let dir = TempDir::new(&format!("after-down-{npc}"));
        let mut app = at_the_mill(
            &dir,
            &[
                "wolves_met",
                "wolves_done",
                "night_passed",
                "keeper_down",
                "nilo_met_after",
            ],
        );
        does(&mut app, &["recruit:mira"]);
        let g = &mut app.session.as_mut().unwrap().g;
        g.member_mut("mira").unwrap().hp = 0;
        let said = read_at(&mut app, home);
        assert!(said.starts_with("The she-wolf lifts her head"), "{said}");
        assert!(said.ends_with("out of habit."), "{npc}: {said}");
        assert!(flag(&app, "wolves_home_seen"), "{npc}");
    }
}

/// On the second day, with the four shells of his family in the bag, at Aldren's door.
fn with_the_shells(dir: &TempDir) -> App {
    let mut app = landed(dir);
    set(
        &mut app,
        &[
            "wolves_met",
            "wolves_done",
            "wolves_paid",
            "aldren_prima_1",
            "night_passed",
        ],
    );
    let shells = [
        "give:shell_1:1",
        "give:shell_2:1",
        "give:shell_3:1",
        "give:shell_4:1",
    ];
    does(&mut app, &shells);
    app.warp("thornwick", 54, 16);
    settle(&mut app);
    enter(&mut app, "aldren_house");
    app
}

fn one_chair(app: &mut App) {
    for (at, _) in CHAIRS {
        assert_eq!(tile(app, at), "floor_wood", "{at:?}");
    }
    assert_eq!(tile(app, ALONE), "chair_side_r");
}

#[test]
fn aldrens_chairs_are_back_when_the_hero_comes_in_again_and_never_before() {
    let dir = TempDir::new("after-chairs");
    let mut app = with_the_shells(&dir);
    one_chair(&mut app);
    assert_eq!(
        read_at(&mut app, (3, 10)),
        "It is very long. There is only one chair."
    );
    enter(&mut app, "aldren_upstairs");
    assert_eq!(tile(&app, STACK), "chairs_stacked");
    assert!(read_at(&mut app, STACK).starts_with("Four chairs, one on top of the other."));
    enter(&mut app, "aldren_house");

    // He takes the shells. Nothing moves while the hero is in the house, upstairs and down.
    talk_to(&mut app, "aldren");
    for n in 1..=4 {
        assert!(flag(&app, &format!("shell_{n}_home")), "shell {n}");
    }
    one_chair(&mut app);
    enter(&mut app, "aldren_upstairs");
    assert_eq!(tile(&app, STACK), "chairs_stacked");
    enter(&mut app, "aldren_house");
    one_chair(&mut app);

    // Nor when the game is closed and opened again in there.
    app.autosave(true);
    let mut app = reopen(app, &dir, 0);
    assert_eq!(map_id(&app), "aldren_house");
    one_chair(&mut app);

    // Out of the door, with not a word said, and in again.
    go_out(&mut app, Dir::Down, "thornwick");
    enter(&mut app, "aldren_house");
    for (at, chair) in CHAIRS {
        assert_eq!(tile(&app, at), chair, "{at:?}");
        assert!(reached(&app, at), "the chair at {at:?}");
    }
    assert_eq!(tile(&app, ALONE), "chair_side_r");
    assert!(reached(&app, ALONE), "the first chair");
    let signs = &app.ctx.content.map("aldren_house").def.signs;
    let table: Vec<Cell> = signs.iter().map(|s| s.at).filter(|a| a.0 == 3).collect();
    assert_eq!(table, TABLE.map(|y| (3, y)).collect::<Vec<_>>());
    for y in [4, 10] {
        assert!(reached(&app, (3, y)), "the table at (3, {y})");
        assert_eq!(
            read_at(&mut app, (3, y)),
            "It is very long. There are five chairs."
        );
    }

    // Aldren has a word about it, once.
    let (x, y) = at(&app, "aldren").expect("at home");
    let word = "I've put them back at the table. I don't know who for. But one eats better now.";
    assert_eq!(read_at(&mut app, (x, y)), word);
    let (x, y) = at(&app, "aldren").expect("at home");
    assert_ne!(read_at(&mut app, (x, y)), word);

    // Upstairs the stack is gone, and the floor under it says nothing.
    enter(&mut app, "aldren_upstairs");
    assert_eq!(tile(&app, STACK), "floor_wood");
    assert!(walk_to(&mut app, &[STACK]), "free floor");
    assert!(walk_to(&mut app, &[(14, 6)]));
    app.press(act_for(Dir::Right));
    app.press(code2quest::input::Act::Confirm);
    ticks(&mut app, 10);
    assert_eq!(top(&app), "explore");
}

/// Out of the house by the homing thread, the door is walked up to: it is done before going in.
#[test]
fn the_chairs_are_back_for_whoever_left_the_house_by_another_way() {
    let dir = TempDir::new("after-thread");
    let mut app = with_the_shells(&dir);
    talk_to(&mut app, "aldren");
    app.warp("thornwick", 56, 20);
    settle(&mut app);
    assert!(!flag(&app, "aldren_chairs"));
    enter(&mut app, "aldren_house");
    assert_eq!(tile(&app, CHAIRS[0].0), CHAIRS[0].1);
}
