//! The hero does what the keys say, always and as soon as it can: a tap given in the middle of
//! a step turns at its end, a key kept down walks whenever the way is free, a step once begun
//! ends, and two keys together take the way that is open. Real keys drive the real game, in the
//! Vale and in town.

mod player;

use code2quest::app::{App, Ctx, demo};
use code2quest::content::Content;
use code2quest::field::Step;
use code2quest::game::GameState;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use code2quest::key::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use code2quest::rng::Rng;
use player::*;

const DIRS: [Dir; 4] = [Dir::Up, Dir::Down, Dir::Left, Dir::Right];

fn send(app: &mut App, d: Dir, kind: KeyEventKind) {
    let c = match d {
        Dir::Up => 'w',
        Dir::Down => 's',
        Dir::Left => 'a',
        Dir::Right => 'd',
    };
    app.key(KeyEvent::new_with_kind(
        KeyCode::Char(c),
        KeyModifiers::NONE,
        kind,
    ));
}

fn down(app: &mut App, d: Dir) {
    send(app, d, KeyEventKind::Press);
}

fn up(app: &mut App, d: Dir) {
    send(app, d, KeyEventKind::Release);
}

fn enter_key(app: &mut App) {
    app.key(KeyEvent::from(KeyCode::Enter));
}

fn game(app: &mut App) -> &mut GameState {
    &mut app.session.as_mut().unwrap().g
}

fn map_id(app: &App) -> String {
    app.session.as_ref().unwrap().g.map.clone()
}

fn walking(app: &App) -> bool {
    app.session.as_ref().unwrap().walk.is_some()
}

fn facing(app: &App) -> Dir {
    app.session.as_ref().unwrap().g.facing
}

fn steps(app: &App) -> u64 {
    app.session.as_ref().unwrap().g.steps
}

fn pace(app: &App) -> u32 {
    app.session.as_ref().unwrap().step_frames()
}

fn village() -> App {
    demo::village(Ctx::boot(None).expect("content loads"))
}

/// The hero standing at `at` on `map`, no key down and no battle coming.
fn put(app: &mut App, map: &str, at: (i32, i32)) {
    app.keys_lost();
    app.warp(map, at.0, at.1);
    let s = app.session.as_mut().unwrap();
    s.walk = None;
    s.queued = None;
    (s.g.x, s.g.y) = at;
    s.g.encounter_meter = -1e9;
}

/// A party that wins any battle.
fn strengthen(app: &mut App) {
    let c = &app.ctx.content;
    let mut rng = Rng::derive(1, "moves");
    for m in &mut app.session.as_mut().unwrap().g.party {
        m.gain_xp(100_000_000, c, &mut rng);
        let d = m.derive(c);
        (m.hp, m.mp) = (d.max_hp, d.max_mp);
    }
}

/// The corner of a stretch of open ground on `map`, 8 cells by 5, with nobody near and nothing
/// that starts when it is walked on.
fn open_ground(app: &mut App, map: &str) -> (i32, i32) {
    put(app, map, (0, 0));
    let c = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let f = &s.field;
    let def = &c.map(map).def;
    let good = |x: i32, y: i32| {
        f.walkable(x, y, c, &s.g)
            && !def.triggers.iter().any(|t| t.at.contains(&(x, y)))
            && !def.warps.iter().any(|w| w.at == (x, y))
            && !f.npcs.iter().any(|n| {
                (x - n.home.0).abs() <= n.wander + 1 && (y - n.home.1).abs() <= n.wander + 1
            })
            && !f
                .animals
                .iter()
                .any(|a| (x - a.x).abs() <= 6 && (y - a.y).abs() <= 6)
    };
    (0..f.height)
        .flat_map(|y| (0..f.width).map(move |x| (x, y)))
        .find(|&(x, y)| (0..8).all(|i| (0..5).all(|j| good(x + i, y + j))))
        .unwrap_or_else(|| panic!("no open ground on {map}"))
}

/// Walking right, a tap of down for `tap` ticks from the `phase`th tick of a step, with the
/// right key kept down or let go just before: whether the next step is the one down.
fn turns(app: &mut App, (map, at): (&str, (i32, i32)), phase: u32, tap: u32, keep: bool) -> bool {
    put(app, map, at);
    let step = pace(app);
    down(app, Dir::Right);
    ticks(app, step + phase);
    let (x, y) = pos(app);
    if !keep {
        up(app, Dir::Right);
    }
    down(app, Dir::Down);
    for t in 1..=(step - phase).max(tap) {
        app.tick();
        if t == tap {
            up(app, Dir::Down);
        }
        if t == step - phase && (pos(app) != (x, y + 1) || !walking(app)) {
            return false;
        }
        if t < step - phase && pos(app) != (x, y) {
            return false;
        }
    }
    // Then the key still down leads on.
    let x = pos(app).0;
    ticks(app, 3 * step);
    (pos(app).0 > x) == keep
}

fn every_tap_turns(keep: bool) {
    let mut app = village();
    for map in ["vale", "thornwick"] {
        let at = open_ground(&mut app, map);
        let step = pace(&app);
        for tap in [1, 2, 3, 6] {
            let lost: Vec<u32> = (0..step)
                .filter(|p| !turns(&mut app, (map, at), *p, tap, keep))
                .collect();
            assert!(lost.is_empty(), "{map}, a tap of {tap}: lost at {lost:?}");
        }
    }
}

#[test]
fn a_tap_while_another_key_is_down_always_turns() {
    every_tap_turns(true);
}

#[test]
fn a_tap_after_letting_go_always_turns() {
    every_tap_turns(false);
}

#[test]
fn from_a_standstill_a_press_starts_the_step_at_once() {
    let mut app = village();
    for map in ["vale", "thornwick"] {
        let at = open_ground(&mut app, map);
        for d in [Dir::Right, Dir::Down] {
            put(&mut app, map, at);
            ticks(&mut app, 3);
            down(&mut app, d);
            let to = (at.0 + d.delta().0, at.1 + d.delta().1);
            assert!(walking(&app), "{map} {d:?}");
            assert_eq!(pos(&app), to, "{map} {d:?}");
        }
    }
}

#[test]
fn a_key_kept_down_goes_on_past_a_door() {
    let mut app = village();
    for effects in [true, false] {
        app.ctx.settings.effects = effects;
        put(&mut app, "thornwick", (10, 33));
        down(&mut app, Dir::Up);
        for _ in 0..200 {
            app.tick();
            if map_id(&app) == "inn" {
                break;
            }
        }
        assert_eq!(map_id(&app), "inn");
        ticks(&mut app, 60);
        assert_eq!(map_id(&app), "inn");
        assert!(pos(&app).1 < 7, "effects {effects}: at {:?}", pos(&app));
    }
}

#[test]
fn a_key_kept_down_goes_on_after_the_menu_and_a_battle() {
    let mut app = village();
    let at = open_ground(&mut app, "thornwick");
    put(&mut app, "thornwick", at);
    down(&mut app, Dir::Right);
    ticks(&mut app, 2);
    app.press(Act::Menu);
    ticks(&mut app, 10);
    assert_eq!(top(&app), "menu");
    let x = pos(&app).0;
    ticks(&mut app, 30);
    assert_eq!(pos(&app).0, x, "still under the menu");
    app.press(Act::Cancel);
    ticks(&mut app, 10);
    assert_eq!(top(&app), "explore");
    assert!(pos(&app).0 > x, "on again after the menu");

    let at = open_ground(&mut app, "vale");
    put(&mut app, "vale", at);
    strengthen(&mut app);
    down(&mut app, Dir::Right);
    app.start_battle(vec!["squawklepto".into()], None, None);
    let mut fought = false;
    for i in 0..4000 {
        app.tick();
        match top(&app) {
            "battle" => {
                fought = true;
                if i % 4 == 0 {
                    app.press(Act::Confirm);
                }
            }
            "explore" if fought && !app.closing() => break,
            _ => {}
        }
    }
    assert!(fought && top(&app) == "explore", "{}", top(&app));
    let x = pos(&app).0;
    ticks(&mut app, 60);
    assert!(pos(&app).0 > x, "on again after the battle");
}

#[test]
fn a_key_kept_down_goes_on_once_somebody_is_out_of_the_way() {
    let mut app = village();
    let at = open_ground(&mut app, "thornwick");
    put(&mut app, "thornwick", at);
    let s = app.session.as_mut().unwrap();
    let n = &mut s.field.npcs[0];
    (n.x, n.y) = (at.0 + 1, at.1);
    (n.home, n.wander) = ((n.x, n.y), 0);
    down(&mut app, Dir::Right);
    ticks(&mut app, 20);
    assert_eq!((pos(&app), facing(&app)), (at, Dir::Right), "in the way");
    assert_eq!(steps(&app), {
        let before = steps(&app);
        ticks(&mut app, 5);
        before
    });
    let n = &mut app.session.as_mut().unwrap().field.npcs[0];
    (n.x, n.y) = (at.0 + 1, at.1 + 3);
    n.home = (n.x, n.y);
    app.tick();
    assert!(walking(&app), "the way is free");
}

#[test]
fn up_pressed_early_takes_the_door_on_the_way() {
    let mut app = village();
    let door = (61, 30);
    let warps = &app.ctx.content.map("thornwick").def.warps;
    let to = warps.iter().find(|w| w.at == door).unwrap().to.clone();
    put(&mut app, "thornwick", (59, 32));
    down(&mut app, Dir::Right);
    down(&mut app, Dir::Up);
    let mut faced = Vec::new();
    for _ in 0..90 {
        app.tick();
        if map_id(&app) == "thornwick" && pos(&app).1 == 32 {
            faced.push(facing(&app));
        }
        if map_id(&app) == to {
            break;
        }
    }
    assert_eq!(map_id(&app), to, "stopped at {:?}", pos(&app));
    assert!(faced.iter().all(|d| *d == Dir::Right), "{faced:?}");
}

#[test]
fn a_step_once_begun_always_ends_at_its_own_pace() {
    let mut app = village();
    for map in ["vale", "thornwick"] {
        let at = open_ground(&mut app, map);
        let step = pace(&app);
        for (walked, phase) in (0..2).flat_map(|w| (0..step).map(move |p| (w, p))) {
            put(&mut app, map, at);
            let before = steps(&app);
            down(&mut app, Dir::Right);
            ticks(&mut app, walked * step + phase);
            up(&mut app, Dir::Right);
            let mut left = 0;
            while walking(&app) {
                app.tick();
                left += 1;
            }
            assert_eq!(left, step - phase, "{map}, let go at {phase}");
            assert_eq!(steps(&app) - before, u64::from(walked) + 1, "{map} {phase}");
            assert_eq!(pos(&app), (at.0 + walked as i32 + 1, at.1));
            ticks(&mut app, 2 * step);
            assert_eq!(steps(&app) - before, u64::from(walked) + 1, "no more");
        }
    }
}

#[test]
fn confirm_during_the_last_step_towards_somebody_speaks_to_them() {
    let mut app = village();
    let at = open_ground(&mut app, "thornwick");
    let step = pace(&app);
    // Straight at them, and passing under them with a tap up.
    for (who, tap) in [
        ((3, 1), None),
        ((1, 0), Some(Dir::Up)),
        ((2, 0), Some(Dir::Up)),
    ] {
        for phase in 0..step {
            put(&mut app, "thornwick", (at.0, at.1 + 1));
            let s = app.session.as_mut().unwrap();
            let n = s.field.npcs.iter_mut().find(|n| n.npc == "dozzo");
            let n = n.expect("Dozzo is about");
            (n.x, n.y) = (at.0 + who.0, at.1 + who.1);
            (n.home, n.wander) = ((n.x, n.y), 0);
            let walked = if tap.is_some() { who.0 } else { who.0 - 1 } as u32;
            down(&mut app, Dir::Right);
            ticks(&mut app, (walked - 1) * step + phase);
            up(&mut app, Dir::Right);
            if let Some(d) = tap {
                down(&mut app, d);
                up(&mut app, d);
            }
            enter_key(&mut app);
            ticks(&mut app, step + 1);
            assert_eq!(top(&app), "talk", "{who:?}, at tick {phase}");
            settle(&mut app);
        }
    }
    // With nothing ahead it does nothing, and the walk goes on without a pause.
    put(&mut app, "thornwick", at);
    let npcs = &mut app.session.as_mut().unwrap().field.npcs;
    npcs.retain(|n| n.npc != "dozzo");
    down(&mut app, Dir::Right);
    for i in 0..4 * step {
        if i == 1 {
            enter_key(&mut app);
        }
        assert!(walking(&app), "standing still on tick {i}");
        app.tick();
    }
    assert_eq!(pos(&app).0, at.0 + 5);
}

#[test]
fn a_shut_way_speaks_once_while_the_key_is_down() {
    let mut app = village();
    // Grandpa's door, before the others are found.
    let shut = |app: &mut App| {
        put(app, "lighthouse_gran", (6, 2));
        let g = game(app);
        g.flags.extend(["massacre".into(), "door_seen".into()]);
        g.flags.remove("saw_family");
        let s = app.session.as_mut().unwrap();
        s.field.refresh(&s.g, &app.ctx.content);
    };
    shut(&mut app);
    down(&mut app, Dir::Right);
    for _ in 0..2 {
        ticks(&mut app, 2);
        assert_eq!(top(&app), "talk", "it says why");
        settle(&mut app);
        ticks(&mut app, 60);
        assert_eq!(top(&app), "explore", "once");
        assert_eq!(pos(&app), (6, 2));
        // Let go and pressed again, it speaks again.
        up(&mut app, Dir::Right);
        down(&mut app, Dir::Right);
    }
    settle(&mut app);
    // Another way, pressed after, works at once.
    down(&mut app, Dir::Down);
    assert!(walking(&app));
}

fn code(app: &mut App, code: KeyCode, kind: KeyEventKind) {
    app.key(KeyEvent::new_with_kind(code, KeyModifiers::NONE, kind));
}

/// The first of these keys goes down and up while the second stays down: the hero walks on.
/// With the second up too, it stops.
#[test]
fn a_direction_lasts_until_the_last_of_its_keys_is_up() {
    use KeyEventKind::{Press, Release};
    let (d, arrow) = (KeyCode::Char('d'), KeyCode::Right);
    let mut app = village();
    let at = open_ground(&mut app, "vale");
    for (first, second) in [(d, arrow), (arrow, d)] {
        put(&mut app, "vale", at);
        let step = pace(&app);
        code(&mut app, first, Press);
        code(&mut app, second, Press);
        code(&mut app, first, Release);
        ticks(&mut app, 3 * step);
        assert_eq!(app.held, [Act::Right]);
        assert!(pos(&app).0 >= at.0 + 3, "{second:?} is still down");
        code(&mut app, second, Release);
        assert!(app.held.is_empty());
        ticks(&mut app, step);
        let end = pos(&app);
        ticks(&mut app, 3 * step);
        assert_eq!(pos(&app), end, "both are up");
    }
    // The older direction goes on as soon as the last key of the newer one is up.
    put(&mut app, "vale", at);
    for (c, kind) in [
        (d, Press),
        (KeyCode::Down, Press),
        (KeyCode::Char('s'), Press),
    ] {
        code(&mut app, c, kind);
    }
    code(&mut app, KeyCode::Down, Release);
    assert_eq!(app.held, [Act::Right, Act::Down]);
    code(&mut app, KeyCode::Char('s'), Release);
    assert_eq!(app.held, [Act::Right]);
    // A direction is as new as the newest of its keys still down.
    let turn = [(d, Press), (KeyCode::Char('s'), Press), (arrow, Press)];
    for (c, kind) in turn {
        code(&mut app, c, kind);
    }
    assert_eq!(app.held, [Act::Down, Act::Right]);
    code(&mut app, arrow, Release);
    assert_eq!(app.held, [Act::Right, Act::Down], "s went down after d");
    for c in [d, KeyCode::Char('s')] {
        code(&mut app, c, Release);
    }
    assert!(app.held.is_empty());
    // The window loses the focus: none of them is down any more.
    code(&mut app, arrow, Press);
    app.keys_lost();
    assert!(app.held.is_empty());
    code(&mut app, d, Press);
    code(&mut app, d, Release);
    assert!(app.held.is_empty(), "the arrow went with the focus");
}

#[test]
fn a_key_let_go_ends_what_it_was_pressed_for() {
    use KeyEventKind::{Press, Release};
    let mut app = village();
    let at = open_ground(&mut app, "vale");
    put(&mut app, "vale", at);
    // Given to another action, or to none, while it is down.
    code(&mut app, KeyCode::Char('d'), Press);
    app.ctx.keys.set(Act::Right, vec!["8".into()]);
    app.ctx.keys.set(Act::Left, vec!["d".into()]);
    code(&mut app, KeyCode::Char('d'), Release);
    assert!(app.held.is_empty(), "d walked right when it went down");
    code(&mut app, KeyCode::Char('8'), Press);
    assert_eq!(app.held, [Act::Right], "8 does now");
    code(&mut app, KeyCode::Char('8'), Release);
    assert!(app.held.is_empty());
}

#[test]
fn a_direction_carried_through_a_door_stays_so_until_both_its_keys_are_up() {
    use KeyEventKind::{Press, Release};
    let mut app = village();
    put(&mut app, "thornwick", (10, 33));
    code(&mut app, KeyCode::Char('w'), Press);
    code(&mut app, KeyCode::Up, Press);
    for _ in 0..200 {
        app.tick();
        if map_id(&app) == "inn" {
            break;
        }
    }
    assert_eq!(map_id(&app), "inn");
    let carried = |app: &App| app.session.as_ref().unwrap().carried.clone();
    assert_eq!(carried(&app), [Dir::Up]);
    code(&mut app, KeyCode::Char('w'), Release);
    assert_eq!(carried(&app), [Dir::Up], "the arrow is still down");
    code(&mut app, KeyCode::Up, Release);
    assert!(carried(&app).is_empty(), "both are up");
}

#[test]
fn a_direction_spent_on_a_scene_stays_spent_until_both_its_keys_are_up() {
    use KeyEventKind::{Press, Release};
    let (d, arrow) = (KeyCode::Char('d'), KeyCode::Right);
    // Grandpa's door, that says why it is shut, and the attic's trigger, that plays a scene.
    for map in ["lighthouse_gran", "lighthouse_attic"] {
        let mut app = village();
        app.ctx.settings.effects = false;
        put(&mut app, map, (0, 0));
        let g = game(&mut app);
        g.flags.extend(["massacre".into(), "door_seen".into()]);
        for f in ["saw_family", "grandpa_clothes", "take_boat"] {
            g.flags.remove(f);
        }
        let s = app.session.as_mut().unwrap();
        s.field.refresh(&s.g, &app.ctx.content);
        let (from, way) = match map {
            "lighthouse_gran" => ((6, 2), Dir::Right),
            _ => {
                let cells = [(8, 3), (8, 4), (9, 5)];
                let onto = cells.iter().find_map(|at| beside(&app, *at, &cells));
                onto.expect("a way onto the trigger")
            }
        };
        (game(&mut app).x, game(&mut app).y) = from;
        let (letter, named) = match way {
            Dir::Up => (KeyCode::Char('w'), KeyCode::Up),
            Dir::Down => (KeyCode::Char('s'), KeyCode::Down),
            Dir::Left => (KeyCode::Char('a'), KeyCode::Left),
            Dir::Right => (d, arrow),
        };
        code(&mut app, letter, Press);
        code(&mut app, named, Press);
        ticks(&mut app, 20);
        assert_eq!(top(&app), "talk", "{map}: it speaks");
        settle(&mut app);
        let spent = |app: &App| app.session.as_ref().unwrap().spent.clone();
        assert_eq!(spent(&app), [way], "{map}");
        let stood = pos(&app);
        code(&mut app, letter, Release);
        assert_eq!(spent(&app), [way], "{map}: the other is still down");
        ticks(&mut app, 60);
        assert_eq!((top(&app), pos(&app)), ("explore", stood), "{map}");
        code(&mut app, named, Release);
        assert!(spent(&app).is_empty(), "{map}: both are up");
        ticks(&mut app, 60);
        assert_eq!((top(&app), pos(&app)), ("explore", stood), "{map}");
    }
}

/// Make conditions hold, those a test can set by hand; false if one of them is of another kind.
fn satisfy(g: &mut GameState, conds: &[String], c: &Content) -> bool {
    for w in conds {
        let one = w.strip_prefix("any:").unwrap_or(w).split('|').next();
        let one = one.unwrap();
        let (no, what) = match one.strip_prefix('!') {
            Some(what) => (true, what),
            None => (false, one),
        };
        // `down` stands alone: nobody is in the coffin here, which `!down` asks for.
        match (what.split_once(':').unwrap_or((what, "")), no) {
            (("flag", f), false) => {
                g.flags.insert(f.to_string());
            }
            (("flag", f), true) => {
                g.flags.remove(f);
            }
            (("item", i), false) => {
                g.add_item(i, 1);
            }
            (("item", i), true) => {
                g.inventory.remove(i);
            }
            (("time", t), no) => {
                let hour = match (t, no) {
                    ("dusk", false) => 18,
                    ("night", false) => 22,
                    ("dawn", false) => 5,
                    _ => 12,
                };
                g.time.wake(hour);
            }
            _ => {}
        }
    }
    g.check_all(conds, c)
}

/// A cell beside `at`, and the way to step from it onto `at`, off the cells of `avoid`.
fn beside(app: &App, at: (i32, i32), avoid: &[(i32, i32)]) -> Option<((i32, i32), Dir)> {
    let s = app.session.as_ref().unwrap();
    let c = &app.ctx.content;
    DIRS.into_iter().find_map(|d| {
        let from = (at.0 - d.delta().0, at.1 - d.delta().1);
        let mut g = s.g.clone();
        (g.x, g.y) = from;
        (s.field.walkable(from.0, from.1, c, &g)
            && !avoid.contains(&from)
            && matches!(s.field.step(&g, d, c), Step::Moved | Step::Warp(..)))
        .then_some((from, d))
    })
}

#[test]
fn a_scene_walked_into_plays_once_while_the_key_is_down() {
    let mut app = village();
    app.ctx.settings.effects = false;
    strengthen(&mut app);
    let real = app.session.as_ref().unwrap().g.clone();
    let c = app.ctx.content.clone();
    let mut played = Vec::new();
    for (map, m) in c.maps.iter().filter(|(_, m)| m.def.generator.is_none()) {
        for t in &m.def.triggers {
            let back = format!("{:?}", c.scenes[&t.scene]).contains(&format!("warp:{map}:"));
            if !t.repeat && !back {
                continue;
            }
            let name = format!("{map} {}", t.id);
            app.stack.truncate(1);
            app.queue.clear();
            app.session = Some(code2quest::app::Session::new(real.clone(), &c));
            // A scene that waits for the party to arrive is walked into from the map before.
            let ways = c.maps.iter().flat_map(|(from, m)| {
                let ways = m.def.warps.iter();
                ways.map(move |w| (from, w))
            });
            let mut ways = ways.filter(|(_, w)| w.to == *map && t.at.contains(&w.pos));
            let (start, cells) = if t.on_arrive {
                let (from, w) = ways.next().expect("a way in");
                (from, vec![w.at])
            } else {
                (map, t.at.clone())
            };
            // Away from it: ground under the party keeps its patches.
            put(&mut app, start, (0, 0));
            let g = game(&mut app);
            g.flags.insert("first_battle_seen".into());
            // Nilo is well again only once the Keeper is down, and the Drownway dry.
            if t.when.iter().any(|w| w == "flag:nilo_met_after") {
                g.flags.insert("keeper_down".into());
            }
            assert!(satisfy(g, &t.when, &c), "{name}: {:?}", t.when);
            let s = app.session.as_mut().unwrap();
            s.field.refresh(&s.g, &c);
            let all: Vec<_> = m.def.triggers.iter().flat_map(|t| t.at.clone()).collect();
            let onto = |avoid| cells.iter().find_map(|at| beside(&app, *at, avoid));
            let (from, d) = onto(&all)
                .or_else(|| onto(&cells))
                .or_else(|| onto(&[]))
                .unwrap_or_else(|| panic!("{name}: no way onto it"));
            (game(&mut app).x, game(&mut app).y) = from;
            down(&mut app, d);
            ticks(&mut app, 20);
            assert_ne!(top(&app), "explore", "{name}: it plays");
            // Through it to its end, whatever it opens.
            let mut quiet = 0;
            for i in 0..6000 {
                app.tick();
                match top(&app) {
                    "explore" if !app.closing() => {
                        quiet += 1;
                        if quiet == 90 {
                            break;
                        }
                    }
                    other => {
                        assert_eq!(quiet, 0, "{name}: {other} opens again");
                        if i % 4 == 0 {
                            app.press(Act::Confirm);
                        }
                    }
                }
            }
            assert_eq!(quiet, 90, "{name}: {} never ends", top(&app));
            played.push(name);
        }
    }
    for must in [
        "lighthouse not_yet",
        "lighthouse_attic look_again",
        "thornwick mira_gate",
        "vale ferry",
        "vale boulder",
        "vale mira_bridge",
        "vale drownway_flooded",
        "reedholm old_quay",
        "reedholm altar",
        "reedholm shrine_stranded",
        "archive_vault warden",
    ] {
        assert!(played.iter().any(|p| p == must), "{must} was not tried");
    }
}

/// The ways out that lead straight, in the same direction, to another way out: the key goes on
/// through it to a third map, and never back. The boathouse stands over Reedholm's south gate.
const ON_TO_A_THIRD: [&str; 2] = [
    "archive_1 (7, 10) Down: archive_1 > archive_gate > vale",
    "reedholm_boathouse (6, 7) Down: reedholm_boathouse > reedholm > vale",
];

/// Passages whose cell is ground only after a point of the story, besides their conditions:
/// the grotto's mouth at the ebb, and Grandpa's door once it is broken.
const BARE: [(&str, (i32, i32), &str); 2] = [
    ("coast", (7, 9), "night_passed"),
    ("lighthouse_gran", (7, 2), "massacre"),
];

/// Every way out of every map, each passage with its conditions holding, with the key that
/// takes it kept down, or let go and pressed again while the screen is dark (`again`): how
/// many were tried, and those where the map does not change just once in a while.
fn bounces(effects: bool, again: bool) -> (usize, Vec<String>) {
    let mut app = village();
    app.ctx.settings.effects = effects;
    let real = app.session.as_ref().unwrap().g.clone();
    let c = app.ctx.content.clone();
    // The scenes that wait for the party on the other side have played: the key is on trial.
    let mut real = real;
    for (map, m) in &c.maps {
        for t in m.def.triggers.iter().filter(|t| t.on_arrive) {
            real.flags.insert(format!("trigger:{map}:{}", t.id));
        }
    }
    let (mut tried, mut out, mut untried) = (0, Vec::new(), Vec::new());
    for (map, m) in &c.maps {
        // The state of the game each way out is open in, and every cell and side it is taken
        // from. Off the edge, one for each side.
        let mut states: Vec<Vec<String>> = vec![Vec::new()];
        for w in &m.def.warps {
            let bare = BARE.iter().find(|(m, at, _)| m == map && *at == w.at);
            let mut when = w.when.clone();
            when.extend(bare.map(|(.., flag)| format!("flag:{flag}")));
            if !states.contains(&when) {
                states.push(when);
            }
        }
        let mut ways: Vec<((i32, i32), Dir, String)> = Vec::new();
        let (mut open, mut edges) = (Vec::new(), Vec::new());
        for when in states {
            app.stack.truncate(1);
            app.queue.clear();
            app.session = Some(code2quest::app::Session::new(real.clone(), &c));
            put(&mut app, map, (0, 0));
            assert!(satisfy(game(&mut app), &when, &c), "{map}: {when:?}");
            let s = app.session.as_mut().unwrap();
            s.field.refresh(&s.g, &c);
            let (w, h) = (s.field.width, s.field.height);
            for (x, y) in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
                if !s.field.walkable(x, y, &c, &s.g) {
                    continue;
                }
                for d in DIRS {
                    let mut g = s.g.clone();
                    (g.x, g.y) = (x, y);
                    let to = match s.field.step(&g, d, &c) {
                        Step::Warp(to, ..) => to,
                        Step::Exit(to, ..) if !edges.contains(&d) => {
                            edges.push(d);
                            to
                        }
                        _ => continue,
                    };
                    let way = ((x, y), d, to);
                    if !ways.contains(&way) {
                        ways.push(way.clone());
                        open.push((s.g.clone(), way));
                    }
                }
            }
        }
        for w in &m.def.warps {
            let onto = |((x, y), d, to): &((i32, i32), Dir, String)| {
                (x + d.delta().0, y + d.delta().1) == w.at && *to == w.to
            };
            if !ways.iter().any(onto) {
                untried.push(format!("{map} {:?} to {}", w.at, w.to));
            }
        }
        for (ready, (from, d, to)) in open {
            app.stack.truncate(1);
            app.queue.clear();
            app.session = Some(code2quest::app::Session::new(ready, &c));
            put(&mut app, map, from);
            down(&mut app, d);
            let mut went = vec![map.clone()];
            let mut pressed = false;
            for _ in 0..300 {
                app.tick();
                if again && !pressed && app.closing() {
                    up(&mut app, d);
                    down(&mut app, d);
                    pressed = true;
                }
                if top(&app) != "explore" {
                    break;
                }
                game(&mut app).encounter_meter = -1e9;
                let now = map_id(&app);
                if went.last() != Some(&now) {
                    went.push(now);
                }
            }
            tried += 1;
            assert_eq!(pressed, again, "{map} {from:?} {d:?}: pressed in the dark");
            if went.len() != 2 || went[1] != to {
                went.truncate(6);
                out.push(format!("{map} {from:?} {d:?}: {}", went.join(" > ")));
            }
        }
    }
    assert!(untried.is_empty(), "never tried: {untried:#?}");
    (tried, out)
}

#[test]
fn a_key_pressed_again_in_the_dark_does_not_lead_back() {
    let (tried, wrong) = bounces(true, true);
    assert!(tried > 80, "{tried}");
    assert_eq!(wrong, ON_TO_A_THIRD, "{tried} tried");
}

#[test]
fn a_key_kept_down_changes_map_once_with_effects_on() {
    let (tried, wrong) = bounces(true, false);
    assert!(tried > 80, "{tried}");
    assert_eq!(wrong, ON_TO_A_THIRD, "{tried} tried");
}

#[test]
fn a_key_kept_down_changes_map_once_with_effects_off() {
    let (tried, wrong) = bounces(false, false);
    assert!(tried > 80, "{tried}");
    assert_eq!(wrong, ON_TO_A_THIRD, "{tried} tried");
}

#[test]
fn losing_the_focus_ends_the_step_and_stops_the_hero() {
    let mut app = village();
    for map in ["vale", "thornwick"] {
        let at = open_ground(&mut app, map);
        let step = pace(&app);
        for phase in 0..step {
            put(&mut app, map, at);
            down(&mut app, Dir::Right);
            ticks(&mut app, phase);
            down(&mut app, Dir::Down);
            app.keys_lost();
            assert!(app.held.is_empty());
            let mut left = 0;
            while walking(&app) {
                app.tick();
                left += 1;
            }
            assert_eq!(left, step - phase, "{map} {phase}");
            ticks(&mut app, 3 * step);
            assert_eq!(pos(&app), (at.0 + 1, at.1), "{map} {phase}");
        }
    }
}

#[test]
fn tapping_is_never_faster_than_holding() {
    const FIVE_SECONDS: u32 = 150;
    let mut app = village();
    for map in ["vale", "thornwick"] {
        let at = open_ground(&mut app, map);
        let step = pace(&app);
        // The steps taken in five seconds; every few, the ground slides back under the hero.
        let mut gone = |on: u32, off: u32| {
            put(&mut app, map, at);
            let before = steps(&app);
            down(&mut app, Dir::Right);
            for t in 1..=FIVE_SECONDS {
                app.tick();
                if off > 0 && t % (on + off) == on {
                    up(&mut app, Dir::Right);
                } else if off > 0 && t % (on + off) == 0 {
                    down(&mut app, Dir::Right);
                }
                let s = app.session.as_mut().unwrap();
                if s.g.x >= at.0 + 4 {
                    s.g.x -= 3;
                    if let Some(w) = s.walk.as_mut() {
                        w.from.0 -= 3;
                    }
                }
            }
            steps(&app) - before
        };
        let held = gone(1, 0);
        assert_eq!(held, u64::from(FIVE_SECONDS / step) + 1, "{map}");
        for on in 1..=step + 2 {
            for off in 1..=step + 2 {
                let taps = gone(on, off);
                assert!(taps <= held, "{map}: {on} down, {off} up: {taps} > {held}");
            }
        }
    }
}
