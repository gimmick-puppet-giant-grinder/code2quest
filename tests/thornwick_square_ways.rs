//! The square of Thornwick is full of stalls and people, and still a place to cross: at every
//! hour the party walks two abreast from the south road to each way out of it, whoever stands
//! there. What has its own words can be read, and Nilo has room to play.

use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::field::Field;
use code2quest::game::{Character, GameState, GameTime};
use code2quest::render::Art;
use std::collections::{BTreeSet, VecDeque};

type Cell = (i32, i32);

/// On the south road, below the bunting.
const SOUTH: Cell = (45, 38);

/// Where the ways out of the square are walked two abreast: the upper left of four cells.
const WAYS_OUT: [(&str, Cell); 4] = [
    ("the steps to Aldren's", (53, 21)),
    ("the west street", (30, 32)),
    ("the path to the north-west", (31, 23)),
    ("the east street", (60, 32)),
];

/// Nilo's place, and what is about it.
const NILO: Cell = (46, 28);

const DAY_1: &[&str] = &["set:clock_still"];
const EVENING: &[&str] = &["set:clock_still", "set:twondo_out", "set:wolves_done"];
const DAY_2: &[&str] = &["set:clock_still", "set:wolves_done", "set:night_passed"];
const AFTER: &[&str] = &[
    "set:wolves_done",
    "set:night_passed",
    "set:keeper_down",
    "set:nilo_met_after",
    "set:thornwick_done",
];

const MOMENTS: [(&str, &[&str], u64); 7] = [
    ("day 1, morning", DAY_1, 10),
    ("day 1, dusk", EVENING, 18),
    ("day 2", DAY_2, 8),
    ("after, dawn", AFTER, 5),
    ("after, day", AFTER, 12),
    ("after, dusk", AFTER, 18),
    ("after, night", AFTER, 23),
];

fn load() -> Content {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

fn game(c: &Content, done: &[&str], hour: u64) -> GameState {
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(1, hero, c);
    let done: Vec<String> = done.iter().map(|d| d.to_string()).collect();
    g.apply_all(&done, c);
    g.time = GameTime(hour * 60);
    g
}

/// Whether the ground of a cell can be walked and nobody stands on it. The animals are left
/// out: they get out of the way.
fn free(f: &Field, c: &Content, (x, y): Cell) -> bool {
    let animal = f.animals.iter().any(|a| a.start == (x, y));
    (animal || c.walk_at(|x, y| f.tile(x, y), x, y)) && !f.npcs.iter().any(|n| (n.x, n.y) == (x, y))
}

#[test]
fn the_square_is_crossed_two_abreast_whoever_is_there() {
    let c = load();
    for (name, done, hour) in MOMENTS {
        let f = Field::enter("thornwick", &game(&c, done, hour), &c);
        let wide = |(x, y): Cell| {
            [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)]
                .into_iter()
                .all(|at| free(&f, &c, at))
        };
        assert!(wide(SOUTH), "{name}: the south road");
        let mut seen = BTreeSet::from([SOUTH]);
        let mut queue = VecDeque::from([SOUTH]);
        while let Some((x, y)) = queue.pop_front() {
            for at in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if wide(at) && seen.insert(at) {
                    queue.push_back(at);
                }
            }
        }
        for (way, at) in WAYS_OUT {
            assert!(seen.contains(&at), "{name}: {way}");
        }
    }
}

#[test]
fn nothing_stands_about_nilos_place() {
    let c = load();
    for (name, done, hour) in MOMENTS {
        let f = Field::enter("thornwick", &game(&c, done, hour), &c);
        for x in NILO.0 - 1..=NILO.0 + 1 {
            for y in NILO.1 - 1..=NILO.1 + 1 {
                let walk = c.walk_at(|x, y| f.tile(x, y), x, y);
                assert!(walk, "{name}: ({x}, {y})");
            }
        }
    }
}

/// The stalls, the crates, the broth, the apples: each is read from a free cell before it, at
/// any hour.
#[test]
fn what_is_in_the_square_can_be_read() {
    let c = load();
    let square = |(x, y): Cell| (36..=56).contains(&x) && (22..=37).contains(&y);
    let signs: Vec<Cell> = (c.map("thornwick").def.signs.iter())
        .map(|s| s.at)
        .filter(|&at| square(at))
        .collect();
    assert!(signs.len() > 15, "{signs:?}");
    for (name, done, hour) in MOMENTS {
        let f = Field::enter("thornwick", &game(&c, done, hour), &c);
        for &(x, y) in &signs {
            let sides = [(x, y + 1), (x - 1, y), (x + 1, y), (x, y - 1)];
            let read = sides.into_iter().any(|at| free(&f, &c, at));
            assert!(read, "{name}: ({x}, {y})");
        }
    }
}
