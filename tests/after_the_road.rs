//! Those who come to Thornwick once the road is dry: nobody before the Keeper, a postman
//! and a grandmother with two children on the third day once Nilo has been seen again, all twelve
//! with the end of the chapter. By day they are about the town and in the evening at Burpina's,
//! whose twelve rooms they fill but for one. At night the children are asleep upstairs.

mod player;

use code2quest::app::talk::Talk;
use code2quest::app::{App, Mode};
use code2quest::field::Field;
use code2quest::game::GameTime;
use player::*;

const FIRST: [&str; 2] = ["orvelt", "ildegra"];
const CHILDREN: [&str; 2] = ["granddaughter", "lumo"];
const OTHERS: [&str; 8] = [
    "chalkina",
    "grindo",
    "lavrenna",
    "gorrund",
    "silvandro",
    "grunilde",
    "nibblo",
    "wicko",
];

const DAY_2: &[&str] = &["set:wolves_done", "set:night_passed"];
const DAY_3: &[&str] = &["set:wolves_done", "set:night_passed", "set:keeper_down"];
const SEEN: &[&str] = &[
    "set:wolves_done",
    "set:night_passed",
    "set:keeper_down",
    "set:nilo_met_after",
];
const AFTER: &[&str] = &[
    "set:wolves_done",
    "set:night_passed",
    "set:keeper_down",
    "set:nilo_met_after",
    "set:thornwick_done",
    "clear:clock_still",
];

fn act(app: &mut App, what: &[&str]) {
    let what: Vec<String> = what.iter().map(|w| w.to_string()).collect();
    let s = app.session.as_mut().unwrap();
    s.g.apply_all(&what, &app.ctx.content);
}

/// A game with this much of the story behind, on a map at an hour.
fn at(dir: &TempDir, done: &[&str], hour: u64, map: &str, (x, y): (i32, i32)) -> App {
    let mut app = landed(dir);
    act(&mut app, done);
    app.session.as_mut().unwrap().g.time = GameTime(hour * 60);
    app.warp(map, x, y);
    settle(&mut app);
    app.session.as_mut().unwrap().banner = None;
    app
}

/// Every map someone is on, now.
fn places(app: &App, npc: &str) -> Vec<String> {
    let c = &app.ctx.content;
    let g = &app.session.as_ref().unwrap().g;
    let maps = c.maps.iter().filter(|(_, m)| m.def.generator.is_none());
    maps.flat_map(|(id, _)| {
        let there = Field::enter(id, g, c).npcs.into_iter();
        let there = there.filter(|n| n.npc == npc);
        there.map(|_| id.clone()).collect::<Vec<_>>()
    })
    .collect()
}

fn words(app: &mut App, npc: &str) -> String {
    settle(app);
    let talk = Talk::npc(app, npc).unwrap_or_else(|| panic!("{npc} says nothing"));
    app.queue.push(Mode::Talk(Box::new(talk)));
    ticks(app, 2);
    let said = settle_reading(app, true);
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn they_come_in_two_waves_and_never_before_the_keeper() {
    let none: [&str; 0] = [];
    for (when, done, hour, first, others) in [
        ("day 1", &[][..], 10, &none[..], &none[..]),
        ("day 2", DAY_2, 8, &none[..], &none[..]),
        ("day 3, before Nilo", DAY_3, 6, &none[..], &none[..]),
        ("day 3", SEEN, 6, &["thornwick"][..], &none[..]),
        (
            "after, dawn",
            AFTER,
            5,
            &["thornwick"][..],
            &["thornwick"][..],
        ),
        (
            "after, day",
            AFTER,
            12,
            &["thornwick"][..],
            &["thornwick"][..],
        ),
        ("after, dusk", AFTER, 18, &["inn"][..], &["inn"][..]),
        ("after, night", AFTER, 23, &["inn"][..], &["inn"][..]),
    ] {
        let dir = TempDir::new(&format!("road-{}", when.replace([' ', ','], "-")));
        let app = at(&dir, done, hour, "thornwick", (45, 50));
        for npc in FIRST.into_iter().chain(CHILDREN) {
            // The children are put to bed, and their grandmother sits up with them.
            let upstairs = npc != "orvelt" && when == "after, night";
            let want = if upstairs {
                &["inn_upstairs"][..]
            } else {
                first
            };
            assert_eq!(places(&app, npc), want, "{when}: {npc}");
        }
        for npc in OTHERS {
            // The lamps are lit at dusk, and he is the last one in.
            let lamps = npc == "wicko" && when == "after, dusk";
            let want = if lamps { &["thornwick"][..] } else { others };
            assert_eq!(places(&app, npc), want, "{when}: {npc}");
        }
    }
}

/// Each is walked up to and spoken to where they stand, by day and in the evening, with
/// everybody else about.
#[test]
fn each_can_be_spoken_to_in_town_and_at_the_tavern() {
    let grown = || FIRST.into_iter().chain(OTHERS);
    for (done, hour, map, from, who) in [
        (
            SEEN,
            6,
            "thornwick",
            (45, 50),
            [&FIRST[..], &CHILDREN].concat(),
        ),
        (
            AFTER,
            12,
            "thornwick",
            (45, 50),
            grown().chain(CHILDREN).collect(),
        ),
        (AFTER, 18, "inn", (7, 8), CHILDREN.to_vec()),
        (
            AFTER,
            23,
            "inn",
            (7, 8),
            grown().filter(|n| *n != "ildegra").collect(),
        ),
        (AFTER, 23, "inn_upstairs", (10, 4), vec!["ildegra"]),
    ] {
        let dir = TempDir::new(&format!("road-talk-{map}-{hour}"));
        let mut app = at(&dir, done, hour, map, from);
        for npc in who {
            talk_to(&mut app, npc);
        }
    }
}

#[test]
fn each_has_something_else_to_say_the_second_time_and_in_the_evening() {
    let dir = TempDir::new("road-words");
    let mut app = at(&dir, AFTER, 12, "thornwick", (45, 50));
    for npc in FIRST.into_iter().chain(CHILDREN).chain(OTHERS) {
        app.session.as_mut().unwrap().g.time = GameTime(12 * 60);
        let first = words(&mut app, npc);
        let then = words(&mut app, npc);
        app.session.as_mut().unwrap().g.time = GameTime(23 * 60);
        let evening = words(&mut app, npc);
        assert!(
            first != then && then != evening && first != evening,
            "{npc}"
        );
    }
}

#[test]
fn ildegra_asks_mira_once() {
    let dir = TempDir::new("road-ildegra");
    let mut app = at(&dir, SEEN, 6, "thornwick", (45, 50));
    act(&mut app, &["recruit:mira"]);
    words(&mut app, "ildegra");
    assert!(words(&mut app, "ildegra").contains("It's a long story."));
    assert!(words(&mut app, "ildegra").contains("standing still"));
}

/// The first in town to say her name since it forgot her, once, and only with her there to hear.
#[test]
fn chalkina_greets_mira_by_name_once() {
    let dir = TempDir::new("road-chalkina");
    let mut app = at(&dir, AFTER, 12, "thornwick", (45, 50));
    assert!(words(&mut app, "chalkina").contains("three pupils"));
    assert!(words(&mut app, "chalkina").contains("two plus two"));
    act(&mut app, &["recruit:mira"]);
    let said = words(&mut app, "chalkina");
    assert!(
        said.contains("hello, Mira.") && said.contains("...Hello."),
        "{said}"
    );
    assert!(words(&mut app, "chalkina").contains("two plus two"));
}

/// Ten of them, the children in with their grandmother, and Eelwin: the twelfth room is the hero's. She still sets the party right.
#[test]
fn burpina_has_one_room_left() {
    let dir = TempDir::new("road-rooms");
    let mut app = at(&dir, AFTER, 23, "inn", (7, 8));
    let grown = FIRST.into_iter().chain(OTHERS).chain(["eelwin"]);
    let rooms = grown.filter(|n| places(&app, n)[0].starts_with("inn"));
    assert_eq!(rooms.count(), 11);
    let full = {
        let g = &mut app.session.as_mut().unwrap().g;
        let hp = g.party[0].hp;
        g.party[0].hp = 1;
        hp
    };
    assert!(words(&mut app, "burpina").contains("only one left!"));
    assert_eq!(app.session.as_ref().unwrap().g.party[0].hp, full);
}

/// At dusk nobody is gone from one moment to the next: they walk to Burpina's door.
#[test]
fn at_dusk_they_walk_to_the_tavern() {
    let dir = TempDir::new("road-dusk");
    let app = at(&dir, AFTER, 17, "thornwick", (45, 50));
    let c = &app.ctx.content;
    let was = app.session.as_ref().unwrap().g.clone();
    let mut f = Field::enter("thornwick", &was, c);
    let mut g = was.clone();
    g.time = GameTime(18 * 60);
    f.change_phase(&was, &g, c);
    let all = FIRST.into_iter().chain(CHILDREN).chain(OTHERS);
    for npc in all.filter(|n| *n != "wicko") {
        let n = f.npcs.iter().find(|n| n.npc == npc);
        assert!(n.is_some_and(|n| !n.route.is_empty()), "{npc} is gone");
    }
}

/// Each child has a bed of their own upstairs.
#[test]
fn at_night_the_children_are_asleep() {
    let dir = TempDir::new("road-asleep");
    let app = at(&dir, AFTER, 23, "inn_upstairs", (10, 4));
    let c = &app.ctx.content;
    let f = &app.session.as_ref().unwrap().field;
    for npc in CHILDREN {
        let n = f.npcs.iter().find(|n| n.npc == npc).unwrap();
        assert!(n.asleep, "{npc}");
        let bed = f.tile(n.x, n.y).map(|t| c.tile(t).id.as_str());
        assert_eq!(bed, Some("bed_head"), "{npc}");
    }
}

/// Two more pupils sit by Nilo: what the desks look like is what is said of them.
#[test]
fn three_desks_are_clean_once_the_children_go_to_school() {
    for (when, done, clean) in [("day-3", SEEN, 1), ("after", AFTER, 3)] {
        let dir = TempDir::new(&format!("road-school-{when}"));
        let app = at(&dir, done, 12, "school", (7, 8));
        let f = &app.session.as_ref().unwrap().field;
        let desks = [(3, 4), (7, 4), (11, 4), (3, 6), (7, 6), (11, 6)];
        let ids = desks.map(|(x, y)| app.ctx.content.tile(f.tile(x, y).unwrap()).id.clone());
        let dusty = ids.iter().filter(|d| *d == "desk_dusty").count();
        assert_eq!(6 - dusty, clean, "{when}: {ids:?}");
        assert_eq!(ids[5], "desk_carved", "{when}");
    }
}
