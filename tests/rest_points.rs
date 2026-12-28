//! After a defeat the party wakes where it last rested: on the beach before any rest, in the
//! bed at the inn after the night there, and by the shrine it rested at, on the cell it spoke
//! to it from. The thread home leads to the same place.

mod player;

use code2quest::app::talk::Talk;
use code2quest::app::{App, Card, CardKind, Mode};
use code2quest::input::Act;
use player::*;

/// Lose a battle here, read on until the map is back, and tell where the hero woke.
fn wakes(app: &mut App) -> (String, (i32, i32)) {
    app.session.as_mut().unwrap().g.gold = 100;
    for c in &mut app.session.as_mut().unwrap().g.party {
        c.hp = 0;
    }
    let card = Card::new(CardKind::Defeat, "Fallen", Vec::new());
    app.queue.push(Mode::Card(card));
    ticks(app, 12);
    settle(app);
    let g = &app.session.as_ref().unwrap().g;
    assert_eq!(g.gold, 50, "half the gold is lost");
    assert!(
        g.party.iter().all(|c| c.alive()),
        "everyone is on their feet"
    );
    (g.map.clone(), (g.x, g.y))
}

fn play(app: &mut App, scene: &str) {
    let t = Talk::scene(app, scene);
    app.queue.push(Mode::Talk(Box::new(t)));
    ticks(app, 2);
    settle(app);
}

#[test]
fn the_party_wakes_where_it_last_rested() {
    let dir = TempDir::new("rest-points");
    let mut app = landed(&dir);
    assert_eq!(wakes(&mut app), ("coast".into(), (15, 33)), "just landed");

    play(&mut app, "thornwick_night");
    app.warp("vale", 180, 96);
    let bed = ("inn_upstairs".to_string(), (3, 3));
    assert_eq!(wakes(&mut app), bed, "after the night at the inn");

    // The Keeper's end leaves the party on the beach, and moves no bed.
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(
        &["recruit:mira".into(), "give:shell_nilo:1".into()],
        &content,
    );
    toughen(&mut app);
    app.warp("grotto_lair", 7, 9);
    play(&mut app, "keeper");
    assert!(flag(&app, "keeper_down"));
    assert_eq!(map_id(&app), "coast");
    assert_eq!(wakes(&mut app), bed, "after the Keeper");

    // The shrine, from two of its sides.
    for at in [(73, 119), (74, 118)] {
        app.warp("vale", at.0, at.1);
        let t = Talk::scene(&mut app, "wayshrine");
        app.queue.push(Mode::Talk(Box::new(t)));
        ticks(&mut app, 2);
        // The first answer is to rest.
        settle(&mut app);
        app.warp("coast", 15, 33);
        assert_eq!(wakes(&mut app), ("vale".into(), at), "by the shrine");
    }

    // The thread home goes there too.
    app.warp("coast", 15, 33);
    let g = &mut app.session.as_mut().unwrap().g;
    let thread = content
        .items
        .values()
        .find(|i| i.use_effect.as_ref().is_some_and(|u| u.warp_home))
        .expect("the thread home")
        .id
        .clone();
    g.add_item(&thread, 1);
    g.use_item(&thread, "hero", &content).unwrap();
    assert_eq!((g.map.as_str(), g.x, g.y), ("vale", 74, 118));
}

#[test]
fn moving_on_from_the_shrine_moves_no_bed() {
    let dir = TempDir::new("rest-points-pass");
    let mut app = landed(&dir);
    app.warp("vale", 73, 119);
    let t = Talk::scene(&mut app, "wayshrine");
    app.queue.push(Mode::Talk(Box::new(t)));
    // Its words read, the second answer is to go.
    let asks = |app: &App| matches!(app.stack.last(), Some(Mode::Talk(t)) if t.answers() > 0);
    for _ in 0..200 {
        ticks(&mut app, 4);
        if asks(&app) {
            break;
        }
        app.press(Act::Confirm);
    }
    assert!(asks(&app), "rest or go");
    app.press(Act::Down);
    app.press(Act::Confirm);
    settle(&mut app);
    assert_eq!(wakes(&mut app), ("coast".into(), (15, 33)));
}
