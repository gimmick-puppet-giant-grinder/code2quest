//! What glints on the ground is picked up both ways: facing it from the next cell, and standing
//! on it. Walking over it picks up nothing, and whatever is in front comes first.

mod player;

use code2quest::app::App;
use code2quest::game::Dir;
use code2quest::input::Act;
use player::*;

/// Every cell that glints on these maps, with what it is there under.
fn glints(app: &App) -> Vec<(String, (i32, i32), Vec<String>)> {
    let glint = |t: &str| t == "glint" || t == "glint_faint";
    let mut out = Vec::new();
    for (id, m) in &app.ctx.content.maps {
        let patches = (m.def.patches.iter())
            .filter(|p| glint(&p.tile))
            .map(|p| (p.at, p.when.clone()));
        let chests = (m.def.chests.iter())
            .filter(|c| c.look.as_deref().is_some_and(glint))
            .map(|c| (c.at, c.when.clone()));
        out.extend(patches.chain(chests).map(|(at, w)| (id.clone(), at, w)));
    }
    out
}

/// The party on this map where the glint shows, on `cell`, nothing about to jump at them.
fn put(app: &mut App, map: &str, cell: (i32, i32), when: &[String]) {
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(&["recruit:mira".to_string()], &content);
    g.repel_steps = 1000;
    for w in when {
        if let Some(f) = w.strip_prefix("flag:") {
            g.flags.insert(f.to_string());
        } else if let Some(f) = w.strip_prefix("!flag:") {
            g.flags.remove(f);
        }
    }
    app.messages();
    toughen(app);
    // Going to the map the party is on already does not look at the conditions again.
    let s = app.session.as_mut().unwrap();
    s.field.refresh(&s.g, &content);
    app.warp(map, cell.0, cell.1);
    ticks(app, 40);
    settle(app);
    // The first Confirm would only take the name of the place away.
    app.session.as_mut().unwrap().banner = None;
}

fn shows(app: &App, at: (i32, i32)) -> bool {
    let s = app.session.as_ref().unwrap();
    let chest = (s.field.chest_at(at.0, at.1))
        .filter(|c| !s.g.chests.contains(&c.id))
        .and_then(|c| c.look.as_deref());
    let tile = s
        .field
        .tile(at.0, at.1)
        .map(|t| &app.ctx.content.tile(t).id);
    let mut ids = chest.into_iter().chain(tile.map(String::as_str));
    ids.any(|id| id.starts_with("glint"))
}

/// A free cell beside this one, and the way from it.
fn beside(app: &App, at: (i32, i32)) -> ((i32, i32), Dir) {
    let s = app.session.as_ref().unwrap();
    [Dir::Up, Dir::Down, Dir::Left, Dir::Right]
        .into_iter()
        .map(|d| ((at.0 - d.delta().0, at.1 - d.delta().1), d))
        .find(|((x, y), _)| s.field.walkable(*x, *y, &app.ctx.content, &s.g))
        .expect("a way to it")
}

#[test]
fn everything_that_glints_is_picked_up_from_beside_it_and_from_on_top() {
    let dir = TempDir::new("glints-all");
    let app = landed(&dir);
    let all = glints(&app);
    let on = |map: &str| all.iter().filter(|(m, ..)| m == map).count();
    assert_eq!(
        (on("coast"), on("saltmere"), on("thornwick"), all.len()),
        (9, 1, 1, 12),
        "and Skrimpa's pot, on the throne of the Warren"
    );
    for (map, at, when) in &all {
        for on_top in [false, true] {
            let what = format!("{map} {at:?}, on top: {on_top}");
            let dir = TempDir::new("glints-one");
            let mut app = landed(&dir);
            put(&mut app, map, *at, when);
            assert!(shows(&app, *at), "{what}: nothing picks it up by itself");
            let (cell, d) = beside(&app, *at);
            put(&mut app, map, cell, when);
            assert!(shows(&app, *at), "{what}: it glints");
            if on_top {
                app.press(act_for(d));
                ticks(&mut app, 30);
                assert_eq!((pos(&app), top(&app)), (*at, "explore"), "{what}");
                assert!(shows(&app, *at), "{what}: walking picks up nothing");
            } else {
                app.session.as_mut().unwrap().g.facing = d;
            }
            app.press(Act::Confirm);
            ticks(&mut app, 2);
            assert_eq!(top(&app), "talk", "{what}: it says what it is");
            settle(&mut app);
            app.warp(map, cell.0, cell.1);
            assert!(!shows(&app, *at), "{what}: picked up");
        }
    }
}

#[test]
fn what_is_in_front_comes_before_what_is_underfoot() {
    let dir = TempDir::new("glints-front");
    let mut app = landed(&dir);
    let at = (3, 10);
    put(&mut app, "thornwick", at, &[]);
    let s = app.session.as_mut().unwrap();
    s.g.facing = Dir::Right;
    let mut other = s.field.chest_at(at.0, at.1).expect("the ring").clone();
    (other.id, other.at, other.item) = ("in_front".into(), (4, 10), Some("herb".into()));
    s.field.chests.push(other);
    let taken = |app: &App, id: &str| app.session.as_ref().unwrap().g.chests.contains(id);
    app.press(Act::Confirm);
    ticks(&mut app, 2);
    assert!(taken(&app, "in_front") && !taken(&app, "thornwick_clearing"));
    settle(&mut app);
    app.press(Act::Confirm);
    ticks(&mut app, 2);
    assert!(taken(&app, "thornwick_clearing"), "then the ring");
}
