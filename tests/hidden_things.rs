//! What is hidden on the drawn maps can be found: from a cell beside it the hero turns to it,
//! presses Confirm and has it. What glints is walked over: there the hero steps on it and
//! presses Confirm. Anything else on ground one walks over would never be faced.
//! (tests/reachability.rs walks to the cells beside.)

mod player;

use code2quest::app::App;
use code2quest::input::Act;
use player::*;

/// The game as this condition wants it: something that has happened, or a quest under way,
/// whoever gives it.
fn as_asked(app: &mut App, when: &[String]) {
    for w in when {
        if let Some(flag) = w.strip_prefix("flag:") {
            let g = &mut app.session.as_mut().unwrap().g;
            g.flags.insert(flag.into());
            continue;
        }
        let quest = (w.strip_prefix("quest:")).and_then(|w| w.strip_suffix("=active"));
        let quest = quest.unwrap_or_else(|| panic!("how is {w} set?"));
        let giver = app.ctx.content.quests[quest].giver.clone();
        app.ctx.content.npcs.get_mut(&giver).unwrap().parked = false;
        let g = &mut app.session.as_mut().unwrap().g;
        g.start_quest(quest, &app.ctx.content);
    }
    app.messages();
    let g = &app.session.as_ref().unwrap().g;
    assert!(g.check_all(when, &app.ctx.content), "{when:?}");
}

#[test]
fn every_hidden_thing_can_be_taken_from_beside_it() {
    let dir = TempDir::new("hidden-things");
    let app = new_game(&dir);
    let mut hidden = Vec::new();
    for (map, m) in &app.ctx.content.maps {
        if m.def.generator.is_none() {
            let here = m.def.chests.iter().filter(|c| c.hidden);
            hidden.extend(here.map(|c| (map.clone(), c.clone())));
        }
    }
    drop(app);
    // The sea chest by the hero's bed is in plain sight, and is not counted here: tests/play.rs
    // opens it with every other chest on the island.
    assert!(hidden.len() >= 7, "only {} hidden things", hidden.len());

    let mut lost = Vec::new();
    for (map, chest) in hidden {
        let (id, (x, y)) = (chest.id.clone(), chest.at);
        let glints = (chest.look.as_deref()).is_some_and(|l| l.starts_with("glint"));
        let sides = [
            ((x, y + 1), Act::Up),
            ((x, y - 1), Act::Down),
            ((x + 1, y), Act::Left),
            ((x - 1, y), Act::Right),
        ];
        let taken = sides.into_iter().any(|(from, act)| {
            let dir = TempDir::new("hidden-thing");
            let mut app = new_game(&dir);
            let field = &app.ctx.content.maps[&map];
            if !app
                .ctx
                .content
                .walk_at(|x, y| field.tile_at(x, y), from.0, from.1)
            {
                return false;
            }
            as_asked(&mut app, &chest.when);
            app.warp(&map, from.0, from.1);
            settle(&mut app);
            app.session.as_mut().unwrap().banner = None;
            if pos(&app) != from {
                return false;
            }
            app.press(act);
            ticks(&mut app, if glints { 30 } else { 8 });
            // What glints is walked over: the hero is on it now, and has not taken it yet.
            let there = if glints { (x, y) } else { from };
            if pos(&app) != there || app.session.as_ref().unwrap().g.chests.contains(&id) {
                return false;
            }
            app.press(Act::Confirm);
            // The doors of a cupboard take a moment to open.
            ticks(&mut app, 8);
            app.session.as_ref().unwrap().g.chests.contains(&id)
        });
        if !taken {
            lost.push(format!("{map}: {id} at ({x}, {y})"));
        }
    }
    assert!(lost.is_empty(), "never taken:\n{}", lost.join("\n"));
}
