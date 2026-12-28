//! What is hidden on the drawn maps can be found: from a cell beside it the hero turns to it,
//! presses Confirm and has it. On ground one walks over, the hero would step on it instead and
//! never face it. (tests/reachability.rs walks to the cells beside.) What waits for something is
//! looked for once that has happened.

mod player;

use code2quest::input::Act;
use player::*;

#[test]
fn every_hidden_thing_can_be_taken_from_beside_it() {
    let dir = TempDir::new("hidden-things");
    let app = new_game(&dir);
    let mut hidden = Vec::new();
    for (map, m) in &app.ctx.content.maps {
        if m.def.generator.is_none() {
            let here = m.def.chests.iter().filter(|c| c.hidden);
            hidden.extend(here.map(|c| (map.clone(), c.id.clone(), c.at, c.when.clone())));
        }
    }
    drop(app);
    assert!(hidden.len() >= 8, "only {} hidden things", hidden.len());

    let mut lost = Vec::new();
    for (map, id, (x, y), when) in hidden {
        let sides = [
            ((x, y + 1), Act::Up),
            ((x, y - 1), Act::Down),
            ((x + 1, y), Act::Left),
            ((x - 1, y), Act::Right),
        ];
        let taken = sides.into_iter().any(|(from, act)| {
            let dir = TempDir::new("hidden-thing");
            let mut app = new_game(&dir);
            let flags = when.iter().filter_map(|w| w.strip_prefix("flag:"));
            let flags = flags.map(String::from);
            let g = &mut app.session.as_mut().unwrap().g;
            g.flags.extend(flags);
            assert!(
                g.check_all(&when, &app.ctx.content),
                "{map}: {id}: {when:?}"
            );
            let field = &app.ctx.content.maps[&map];
            if !app
                .ctx
                .content
                .walk_at(|x, y| field.tile_at(x, y), from.0, from.1)
            {
                return false;
            }
            app.warp(&map, from.0, from.1);
            settle(&mut app);
            app.session.as_mut().unwrap().banner = None;
            if pos(&app) != from {
                return false;
            }
            app.press(act);
            ticks(&mut app, 8);
            if pos(&app) != from {
                return false;
            }
            app.press(Act::Confirm);
            ticks(&mut app, 2);
            app.session.as_ref().unwrap().g.chests.contains(&id)
        });
        if !taken {
            lost.push(format!("{map}: {id} at ({x}, {y})"));
        }
    }
    assert!(lost.is_empty(), "never taken:\n{}", lost.join("\n"));
}
