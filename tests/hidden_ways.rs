//! The four hidden ways of Thornwick and what waits at their ends. Nilo's box goes with him on the
//! second day and comes back as it was left: full if nobody opened it, and never filled again.

mod player;

use code2quest::app::App;
use code2quest::game::GameTime;
use code2quest::game::state::Dir;
use player::*;

type Cell = (i32, i32);

const FROM: Cell = (45, 32);
const BEFORE: &[&str] = &[];
const DAY_2: &[&str] = &["set:wolves_done", "set:night_passed"];
const DAY_3: &[&str] = &["set:keeper_down", "set:nilo_met_after"];

fn act(app: &mut App, what: &[&str]) {
    let what: Vec<String> = what.iter().map(|w| w.to_string()).collect();
    let s = app.session.as_mut().unwrap();
    s.g.apply_all(&what, &app.ctx.content);
}

/// In the square, with this much more of the story behind.
fn later(app: &mut App, done: &[&str], hour: u64) {
    settle(app);
    act(app, done);
    app.session.as_mut().unwrap().g.time = GameTime(hour * 60);
    app.warp("thornwick", FROM.0, FROM.1);
    // On the same map as before nothing else looks again at what stands there.
    let s = app.session.as_mut().unwrap();
    s.field.refresh(&s.g, &app.ctx.content);
    settle(app);
    app.session.as_mut().unwrap().banner = None;
}

fn chest(app: &App, id: &str) -> Cell {
    let chests = &app.ctx.content.map("thornwick").def.chests;
    chests.iter().find(|c| c.id == id).expect(id).at
}

fn stands(app: &App, id: &str) -> bool {
    let s = app.session.as_ref().unwrap();
    s.field.chests.iter().any(|c| c.id == id)
}

fn count(app: &App, item: &str) -> u32 {
    let g = &app.session.as_ref().unwrap().g;
    g.inventory.get(item).copied().unwrap_or(0)
}

/// Until no lid moves on the map, where no key is taken meanwhile, or something is said.
fn still(app: &mut App) {
    for _ in 0..200 {
        if app.session.as_ref().unwrap().lid.is_none() || top(app) != "explore" {
            return;
        }
        ticks(app, 1);
    }
    panic!("the lid never rests");
}

/// Walk up to something, press Confirm and read it whole.
fn read(app: &mut App, at: Cell) -> String {
    settle(app);
    still(app);
    face_and_use(app, at);
    // The lid goes up before the words, and down again after them when the coins stay in.
    still(app);
    ticks(app, 4);
    let said = settle_reading(app, true);
    still(app);
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Walk to the end of a way and read what is said there: up to the cells that play it, and then
/// one step more, since walking reads through whatever is said on the way.
fn arrive(app: &mut App, scene: &str) -> String {
    settle(app);
    let cells = triggers_for(app, scene);
    assert!(!cells.is_empty(), "nothing plays {scene}");
    const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];
    let to = |at: Cell, d: Dir| (at.0 + d.delta().0, at.1 + d.delta().1);
    let near: Vec<Cell> = (cells.iter())
        .flat_map(|&at| DIRS.map(|d| to(at, d)))
        .filter(|at| !cells.contains(at))
        .collect();
    assert!(
        walk_around(app, &near, &cells),
        "no way to {scene}: {cells:?}"
    );
    let here = pos(app);
    let d = DIRS.into_iter().find(|d| cells.contains(&to(here, *d)));
    // The first press may only turn the hero.
    let mut said = String::new();
    for _ in 0..3 {
        if cells.contains(&pos(app)) {
            break;
        }
        app.press(act_for(d.unwrap()));
        ticks(app, 8);
        said += &settle_reading(app, true);
    }
    assert!(cells.contains(&pos(app)), "{scene}: not on it");
    said.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn nilos_box_waits_for_whoever_did_not_open_it() {
    let dir = TempDir::new("ways-den-late");
    let mut app = landed(&dir);
    later(&mut app, DAY_2, 8);
    assert!(!stands(&app, "nilo_den"), "gone with him");
    let said = arrive(&mut app, "den_gone");
    assert!(said.contains("nobody comes here"), "{said}");
    later(&mut app, DAY_3, 6);
    assert!(stands(&app, "nilo_den"), "back with him");
    let had = count(&app, "honey_lozenge");
    let den = chest(&app, "nilo_den");
    assert!(read(&mut app, den).contains("EVEN UNDERNEATH"));
    assert_eq!(count(&app, "honey_lozenge"), had + 1);
}

#[test]
fn nilos_box_once_opened_is_never_full_again() {
    let dir = TempDir::new("ways-den-early");
    let mut app = landed(&dir);
    later(&mut app, BEFORE, 10);
    arrive(&mut app, "way_den");
    let had = count(&app, "honey_lozenge");
    let den = chest(&app, "nilo_den");
    read(&mut app, den);
    assert_eq!(count(&app, "honey_lozenge"), had + 1);
    later(&mut app, DAY_2, 8);
    assert!(!stands(&app, "nilo_den"));
    let said = arrive(&mut app, "den_gone");
    assert!(said.contains("The box is gone."), "{said}");
    // It is said once.
    later(&mut app, &[], 8);
    assert_eq!(arrive(&mut app, "den_gone"), "");
    later(&mut app, DAY_3, 6);
    assert!(stands(&app, "nilo_den"));
    read(&mut app, den);
    assert_eq!(count(&app, "honey_lozenge"), had + 1, "it stays empty");
    // Also in a game saved and loaded.
    let g = app.session.as_ref().unwrap().g.clone();
    app.ctx.store.as_mut().unwrap().save(1, &g, "").unwrap();
    let mut app = reopen(app, &dir, 1);
    read(&mut app, den);
    assert_eq!(count(&app, "honey_lozenge"), had + 1);
}

#[test]
fn the_stakes_wait_for_the_pouch() {
    let dir = TempDir::new("ways-stakes");
    let mut app = landed(&dir);
    later(&mut app, BEFORE, 10);
    arrive(&mut app, "way_stakes");
    let at = chest(&app, "card_stakes");
    let had = gold(&app);
    assert!(read(&mut app, at).contains("no pouch"));
    assert_eq!(gold(&app), had);
    act(&mut app, &["give:coin_pouch:1"]);
    assert!(read(&mut app, at).contains("No cheating"));
    assert_eq!(gold(&app), had + 20);
    read(&mut app, at);
    assert_eq!(gold(&app), had + 20, "once");
}

#[test]
fn mira_speaks_once_a_day_by_the_stumps() {
    let dir = TempDir::new("ways-stumps");
    let mut app = landed(&dir);
    later(&mut app, BEFORE, 10);
    arrive(&mut app, "way_stumps");
    let stump = signs_for(&app, "two_stumps")[0];
    assert!(read(&mut app, stump).contains("you can see the sea"));
    later(&mut app, DAY_2, 8);
    act(&mut app, &["recruit:mira"]);
    assert!(read(&mut app, stump).contains("two sandwiches"));
    assert!(read(&mut app, stump).contains("you can see the sea"));
    // Not before she has seen him again.
    later(&mut app, &["set:keeper_down"], 6);
    assert!(read(&mut app, stump).contains("you can see the sea"));
    later(&mut app, DAY_3, 6);
    assert!(read(&mut app, stump).contains("Who brings him now?"));
    assert!(read(&mut app, stump).contains("you can see the sea"));
}

#[test]
fn somebody_counted_up_to_a_hundred() {
    let dir = TempDir::new("ways-tally");
    let mut app = landed(&dir);
    later(&mut app, BEFORE, 10);
    arrive(&mut app, "way_tally");
    let tree = signs_for(&app, "tally_tree")[0];
    assert!(read(&mut app, tree).contains("ninety-five"));
    assert!(read(&mut app, tree).contains("three places"));
}

/// The end of a way is marked as seen by getting there, and not before.
#[test]
fn a_way_is_known_from_its_end() {
    let dir = TempDir::new("ways-known");
    let mut app = landed(&dir);
    later(&mut app, BEFORE, 10);
    for way in ["way_den", "way_stakes", "way_stumps", "way_tally"] {
        assert!(!flag(&app, way), "{way} before");
        assert_eq!(arrive(&mut app, way), "", "{way} says nothing");
        assert!(flag(&app, way), "{way} after");
    }
}

/// A game saved under the trees, short of the end and at it, is loaded where it was: the way
/// goes on to its clearing, and back out to the square.
#[test]
fn nobody_who_saves_in_a_way_is_shut_in() {
    let dir = TempDir::new("ways-saved");
    let mut app = landed(&dir);
    later(&mut app, BEFORE, 10);
    let again = |mut app: App| {
        let g = app.session.as_ref().unwrap().g.clone();
        app.ctx.store.as_mut().unwrap().save(1, &g, "").unwrap();
        let there = pos(&app);
        let mut app = reopen(app, &dir, 1);
        app.session.as_mut().unwrap().banner = None;
        assert_eq!((map_id(&app), pos(&app)), ("thornwick", there));
        app
    };
    for way in ["way_den", "way_stakes", "way_stumps", "way_tally"] {
        let openers = triggers_for(&app, way);
        // The cells beside the ones that open its clearing: of these, the one on this side.
        let halfway: Vec<Cell> = openers
            .iter()
            .flat_map(|&(x, y)| [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)])
            .filter(|at| !openers.contains(at))
            .collect();
        assert!(
            walk_around(&mut app, &halfway, &openers),
            "{way}: {halfway:?}"
        );
        app = again(app);
        assert!(!flag(&app, way), "{way} opened too soon");
        arrive(&mut app, way);
        assert!(flag(&app, way), "{way} still shut");
        app = again(app);
        assert!(walk_to(&mut app, &[FROM]), "{way}: no way back");
    }
}
