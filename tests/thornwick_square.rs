//! Who is in the square of Thornwick, hour by hour and day by day: somebody is always at work,
//! nobody is in two places or in none, and at night there is only the cat. On the second day
//! the place where Nilo plays is empty.

mod player;

use code2quest::app::talk::Talk;
use code2quest::app::{App, Mode};
use code2quest::field::Field;
use code2quest::game::GameTime;
use code2quest::game::state::Dir;
use player::*;
use std::collections::BTreeSet;

/// The cobbles and the grass round them, from the empty stall to the bunting.
const SQUARE: (std::ops::RangeInclusive<i32>, std::ops::RangeInclusive<i32>) = (36..=56, 22..=37);

/// The people who come and go. Mira is not one of them once she walks with the hero.
const PEOPLE: [&str; 5] = ["haybetta", "grumbolt", "choppina", "twondo", "nilo"];

struct Moment {
    name: &'static str,
    /// What the story has set, on top of a hero who has just landed.
    done: &'static [&'static str],
    hour: u64,
    here: &'static [&'static str],
}

const DAY_1: &[&str] = &[];
const ACCEPTED: &[&str] = &["quest:start:mill_wolves", "set:twondo_out"];
const NOT_MET: &[&str] = &["quest:start:mill_wolves"];
const EVENING: &[&str] = &[
    "quest:start:mill_wolves",
    "set:twondo_out",
    "set:wolves_done",
];
const DAY_2: &[&str] = &["set:wolves_done", "set:night_passed"];
const DAY_3: &[&str] = &[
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

const MOMENTS: [Moment; 10] = [
    Moment {
        name: "day 1, morning",
        done: DAY_1,
        hour: 10,
        here: &["grumbolt", "haybetta", "mira", "nilo"],
    },
    Moment {
        name: "day 1, afternoon",
        done: ACCEPTED,
        hour: 15,
        here: &["grumbolt", "mira", "nilo", "twondo"],
    },
    Moment {
        name: "day 1, afternoon, Twondo not met",
        done: NOT_MET,
        hour: 15,
        here: &["grumbolt", "haybetta", "mira", "nilo"],
    },
    Moment {
        name: "day 1, dusk",
        done: EVENING,
        hour: 18,
        here: &["grumbolt", "haybetta", "mira", "nilo", "twondo"],
    },
    Moment {
        name: "day 2",
        done: DAY_2,
        hour: 8,
        here: &["choppina", "twondo"],
    },
    Moment {
        name: "day 3",
        done: DAY_3,
        hour: 6,
        here: &["choppina", "nilo", "twondo"],
    },
    Moment {
        name: "after, dawn",
        done: AFTER,
        hour: 5,
        here: &[
            "choppina",
            "granddaughter",
            "haybetta",
            "lumo",
            "nilo",
            "silvandro",
            "wicko",
        ],
    },
    Moment {
        name: "after, day",
        done: AFTER,
        hour: 12,
        here: &[
            "eelwin",
            "granddaughter",
            "lumo",
            "nilo",
            "silvandro",
            "twondo",
            "wicko",
        ],
    },
    Moment {
        name: "after, dusk",
        done: AFTER,
        hour: 18,
        here: &["grumbolt", "haybetta", "nilo", "wicko"],
    },
    Moment {
        name: "after, night",
        done: AFTER,
        hour: 23,
        here: &[],
    },
];

fn act(app: &mut App, what: &[&str]) {
    let what: Vec<String> = what.iter().map(|w| w.to_string()).collect();
    let s = app.session.as_mut().unwrap();
    s.g.apply_all(&what, &app.ctx.content);
}

/// In the square below the statue, at a moment of the story.
fn at(dir: &TempDir, m: &Moment) -> App {
    let mut app = landed(dir);
    act(&mut app, m.done);
    app.session.as_mut().unwrap().g.time = GameTime(m.hour * 60);
    app.warp("thornwick", 45, 32);
    settle(&mut app);
    app.session.as_mut().unwrap().banner = None;
    app
}

fn moment(name: &str) -> &'static Moment {
    MOMENTS.iter().find(|m| m.name == name).expect(name)
}

/// Every map someone is on, now.
fn places(app: &App, npc: &str) -> Vec<String> {
    let c = &app.ctx.content;
    let g = &app.session.as_ref().unwrap().g;
    let maps = c.maps.iter().filter(|(_, m)| m.def.generator.is_none());
    maps.flat_map(|(id, _)| {
        let there = Field::enter(id, g, c).npcs;
        let there = there.into_iter().filter(|n| n.npc == npc);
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
fn the_square_has_its_people_at_every_moment() {
    for m in &MOMENTS {
        let dir = TempDir::new(&format!("square-{}", m.name.replace([' ', ','], "-")));
        let mut app = at(&dir, m);
        let here: BTreeSet<String> = {
            let s = app.session.as_ref().unwrap();
            let c = &app.ctx.content;
            let npcs = Field::enter("thornwick", &s.g, c).npcs.into_iter();
            npcs.filter(|n| SQUARE.0.contains(&n.home.0) && SQUARE.1.contains(&n.home.1))
                .map(|n| n.npc)
                .collect()
        };
        let want: BTreeSet<String> = m.here.iter().map(|n| n.to_string()).collect();
        assert_eq!(here, want, "{}", m.name);
        for npc in PEOPLE {
            // On the second day nobody knows of him.
            let known = npc != "nilo" || m.name != "day 2";
            let at = places(&app, npc);
            assert_eq!(at.len(), usize::from(known), "{}: {npc} at {at:?}", m.name);
        }
        let road_open = m.name.starts_with("after");
        let eelwin = places(&app, "eelwin");
        assert_eq!(
            eelwin.len(),
            usize::from(road_open),
            "{}: {eelwin:?}",
            m.name
        );
        for npc in m.here {
            talk_to(&mut app, npc);
        }
    }
}

#[test]
fn what_they_say_goes_with_where_they_are() {
    // Someone, the moment, and what they say the first and the second time.
    let said = [
        (
            "haybetta",
            "day 1, morning",
            ["Cabbages", "It takes me longer"],
        ),
        (
            "haybetta",
            "day 1, dusk",
            ["the scythe down", "the scythe down"],
        ),
        (
            "haybetta",
            "day 2",
            ["Has a child come by here?", "Has a child"],
        ),
        (
            "haybetta",
            "after, dawn",
            ["Cabbages", "It takes me longer"],
        ),
        (
            "haybetta",
            "after, dusk",
            ["the sea is bigger", "the sea is bigger"],
        ),
        (
            "grumbolt",
            "day 1, morning",
            ["fish, there's none", "The tide's"],
        ),
        ("grumbolt", "day 1, dusk", ["It's the Ebb", "It's the Ebb"]),
        (
            "grumbolt",
            "after, dusk",
            ["try rowing it", "the crate in the middle"],
        ),
        (
            "choppina",
            "day 2",
            ["Have you seen a child?", "Have you seen"],
        ),
        (
            "choppina",
            "after, dawn",
            ["I bring the wood", "I bring the wood"],
        ),
        (
            "twondo",
            "day 1, afternoon",
            ["too small for a shirt", "apologising"],
        ),
        (
            "twondo",
            "day 1, dusk",
            ["too small for a shirt", "consistent"],
        ),
        ("twondo", "day 2", ["Eight years old", "Eight years old"]),
        ("twondo", "day 3", ["Twinda slept", "Twinda slept"]),
        ("twondo", "after, day", ["say the prices", "say the prices"]),
        (
            "eelwin",
            "after, day",
            ["Eels from Reedholm", "the second one"],
        ),
        (
            "eelwin",
            "after, night",
            ["the quietest room", "the quietest room"],
        ),
    ];
    for (npc, when, lines) in said {
        let dir = TempDir::new(&format!(
            "square-says-{npc}-{}",
            when.replace([' ', ','], "-")
        ));
        let mut app = at(&dir, moment(when));
        for line in lines {
            let heard = words(&mut app, npc);
            assert!(heard.contains(line), "{npc}, {when}: {heard}");
        }
    }
}

#[test]
fn on_the_third_day_mira_asks_the_price_once() {
    let dir = TempDir::new("square-price");
    let mut app = at(&dir, moment("day 3"));
    act(&mut app, &["recruit:mira"]);
    settle(&mut app);
    assert!(words(&mut app, "twondo").contains("It's not for sale."));
    assert!(words(&mut app, "twondo").contains("Twinda slept"));
}

#[test]
fn asking_twondo_starts_the_search() {
    let dir = TempDir::new("square-search");
    let mut app = at(&dir, moment("day 2"));
    let looking = |app: &App| {
        let g = &app.session.as_ref().unwrap().g;
        g.check("quest:where_is_nilo=active", &app.ctx.content)
    };
    assert!(!looking(&app));
    talk_to(&mut app, "twondo");
    assert!(looking(&app));
}

/// He is met at home with the job already taken: he stays there until the party has left, and
/// is at his stall when they come to the square.
#[test]
fn twondo_never_leaves_while_the_party_is_in_his_house() {
    let dir = TempDir::new("square-twondo");
    let mut app = at(&dir, moment("day 1, afternoon, Twondo not met"));
    enter(&mut app, "hesper_house");
    talk_to(&mut app, "twondo");
    ticks(&mut app, 60);
    let here = |app: &App| {
        let npcs = &app.session.as_ref().unwrap().field.npcs;
        npcs.iter().any(|n| n.npc == "twondo")
    };
    assert!(here(&app), "he is still at home");
    assert!(!flag(&app, "twondo_out"));
    go_out(&mut app, Dir::Down, "thornwick");
    settle(&mut app);
    assert!(flag(&app, "twondo_out"));
    assert!(here(&app), "at his stall");
    assert_eq!(places(&app, "twondo"), ["thornwick"]);
}

/// Nobody is gone from one moment to the next: when the hour changes they walk off, to a door
/// or to where they are next.
#[test]
fn they_walk_off_when_the_hour_changes() {
    for (when, hour, who) in [
        ("after, day", 18, &["eelwin", "twondo"][..]),
        ("after, dusk", 20, &["grumbolt", "haybetta", "nilo"][..]),
    ] {
        let dir = TempDir::new(&format!("square-walk-{hour}"));
        let app = at(&dir, moment(when));
        let c = &app.ctx.content;
        let was = app.session.as_ref().unwrap().g.clone();
        let mut f = Field::enter("thornwick", &was, c);
        let mut g = was.clone();
        g.time = GameTime(hour * 60);
        f.change_phase(&was, &g, c);
        for npc in who {
            let n = f.npcs.iter().find(|n| n.npc == *npc);
            assert!(n.is_some_and(|n| !n.route.is_empty()), "{npc} at {hour}");
        }
    }
}
