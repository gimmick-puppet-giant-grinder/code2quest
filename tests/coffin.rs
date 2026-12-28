//! Whoever falls ends up in a coffin: it follows the party behind those on their feet, only
//! what raises them brings them back, and whatever they have a part in waits for them.

mod player;

use code2quest::app::coffin::{scene_waits, talk_waits};
use code2quest::app::talk::Talk;
use code2quest::app::{App, Mode, demo, follow};
use code2quest::content::Content;
use code2quest::content::script::{Action, parse_action};
use code2quest::game::{Dir, GameState};
use code2quest::input::Act;
use player::*;

/// A game on the Coast with these companions, and nothing random about.
fn with(dir: &TempDir, companions: &[&str]) -> App {
    let mut app = landed(dir);
    let content = app.ctx.content.clone();
    let g = game(&mut app);
    for c in companions {
        g.apply_all(&[format!("recruit:{c}")], &content);
        assert!(g.active.iter().any(|a| a == c), "{c} travels along");
    }
    app.messages();
    toughen(&mut app);
    app.messages();
    app
}

fn game(app: &mut App) -> &mut GameState {
    &mut app.session.as_mut().unwrap().g
}

fn fall(app: &mut App, who: &str) {
    game(app).member_mut(who).unwrap().hp = 0;
}

fn order(app: &App) -> Vec<String> {
    let g = &app.session.as_ref().unwrap().g;
    let ids = follow::marching(g).into_iter().map(|c| c.id.clone());
    ids.collect()
}

fn play(app: &mut App, t: Talk) {
    app.queue.push(Mode::Talk(Box::new(t)));
    ticks(app, 2);
}

/// Take one step, and stop.
fn step(app: &mut App, d: Dir) {
    app.press(act_for(d));
    ticks(app, 30);
}

#[test]
fn the_living_walk_first_and_the_coffins_after() {
    let dir = TempDir::new("coffin-line");
    let mut app = with(&dir, &["mira", "ilka"]);
    assert_eq!(order(&app), ["hero", "mira", "ilka"]);
    fall(&mut app, "mira");
    assert_eq!(order(&app), ["hero", "ilka", "mira"]);
    fall(&mut app, "hero");
    assert_eq!(order(&app), ["ilka", "hero", "mira"], "she leads");
    let line = follow::line(app.session.as_ref().unwrap());
    assert_eq!(line.len(), 2, "two coffins behind her");

    // The keys lead her as they did the hero, and the coffins come along.
    let from = pos(&app);
    let d = [Dir::Up, Dir::Left, Dir::Right, Dir::Down]
        .into_iter()
        .find(|d| {
            step(&mut app, *d);
            pos(&app) != from
        })
        .expect("a way to go");
    let line = follow::line(app.session.as_ref().unwrap());
    assert_eq!(line[0].at, from, "after a step {d:?}");
    // Drawn without a hitch, in the panel and in the menu too.
    demo::render(&app, 160, 48);
}

#[test]
fn the_coffins_come_through_doors_and_saves() {
    let dir = TempDir::new("coffin-save");
    let mut app = with(&dir, &["mira"]);
    fall(&mut app, "mira");
    app.warp("vale", 180, 96);
    assert_eq!(order(&app), ["hero", "mira"]);
    app.autosave(true);
    let mut app = load(app, &dir, 0);
    assert!(game(&mut app).down("mira"));
    assert_eq!(order(&app), ["hero", "mira"]);
    let line = follow::line(app.session.as_ref().unwrap());
    assert_eq!(line.len(), 1);
}

#[test]
fn only_what_raises_them_brings_them_back() {
    let dir = TempDir::new("coffin-raise");
    let mut app = with(&dir, &["mira"]);
    let content = app.ctx.content.clone();
    fall(&mut app, "mira");
    let g = game(&mut app);
    let not_enough = "Mira is in the coffin. This is not enough.";
    let mut raising = Vec::new();
    for (id, item) in &content.items {
        let Some(u) = &item.use_effect else { continue };
        if u.battle_only || u.damage > 0 || u.escape || u.warp_home || u.repel() > 0 {
            continue;
        }
        if u.scene.is_some() {
            continue;
        }
        let mut g = g.clone();
        g.add_item(id, 1);
        let had = g.count(id);
        let said = g.use_item(id, "mira", &content);
        if u.revive > 0.0 {
            raising.push(id.clone());
            assert!(said.is_ok() && !g.down("mira"), "{id}");
        } else {
            assert!(g.down("mira"), "{id} raised her");
            if !u.all {
                assert_eq!(said, Err(not_enough.to_string()), "{id}");
                assert_eq!(g.count(id), had, "{id} is not spent");
            }
        }
    }
    assert!(!raising.is_empty(), "the feather does");

    // Skills from the menu.
    for (id, s) in &content.skills {
        use code2quest::content::SkillKind;
        if !matches!(
            s.kind,
            SkillKind::Heal | SkillKind::Revive | SkillKind::Cure
        ) {
            continue;
        }
        let mut g = g.clone();
        let _ = g.cast_field("hero", id, "mira", &content);
        assert_eq!(g.down("mira"), s.kind != SkillKind::Revive, "{id}");
    }

    // Experience and the road.
    g.award_xp(1_000_000, &content);
    for _ in 0..200 {
        g.steps += 1;
        g.mend_walking(&content);
    }
    assert!(g.down("mira"));
}

#[test]
fn raised_on_the_map_they_step_out_and_say_it_once() {
    let dir = TempDir::new("coffin-words");
    let mut app = with(&dir, &["mira"]);
    let content = app.ctx.content.clone();
    fall(&mut app, "mira");
    let g = game(&mut app);
    assert!(g.raise("mira", 0.4, true, &content));
    ticks(&mut app, 5);
    assert_eq!(top(&app), "explore", "the coffin opens first");
    ticks(&mut app, 60);
    assert_eq!(demo::said(&app), "Narrow, but comfortable.");
    settle(&mut app);
    ticks(&mut app, 120);
    assert_eq!(top(&app), "explore", "once");

    // Raised together, only the first in the line speaks.
    fall(&mut app, "mira");
    fall(&mut app, "hero");
    game(&mut app).restore_all(&content);
    ticks(&mut app, 60);
    let said = settle_reading(&mut app, true);
    assert!(
        said.contains("dragged") && !said.contains("Narrow"),
        "{said}"
    );
}

/// Every scene and talk a companion has a line in.
fn parts_of<'c>(content: &'c Content, who: &str) -> Vec<(&'c str, bool)> {
    let speaks = |n: &code2quest::content::Node| {
        n.speaker.as_deref() == Some(who) && !n.optional && !n.say.is_empty()
    };
    content
        .scenes
        .iter()
        .filter(|(_, s)| s.nodes.values().any(speaks))
        .map(|(id, s)| {
            let serves = s.nodes.values().any(|n| {
                let choices = n.choices.iter().flat_map(|c| &c.actions);
                n.actions.iter().chain(choices).any(|a| is_service(a))
            });
            (id.as_str(), serves)
        })
        .collect()
}

fn is_service(a: &str) -> bool {
    matches!(
        parse_action(a),
        Ok(Action::Shop(_) | Action::Inn(_) | Action::Chapel(_) | Action::Heal)
    )
}

/// No scene a companion speaks in plays with them in the coffin and has them speak, and one
/// that waits spends nothing.
#[test]
fn what_a_companion_speaks_in_waits_for_them() {
    let dir = TempDir::new("coffin-waits");
    let mut app = with(&dir, &["mira", "ilka"]);
    let content = app.ctx.content.clone();
    let states: [&[&str]; 4] = [
        &[],
        &["night_passed"],
        &["night_passed", "keeper_down"],
        &["night_passed", "keeper_down", "nilo_met_after"],
    ];
    let mut waited = 0;
    for who in ["mira", "ilka"] {
        let name = content.companions[who].name.clone();
        for flags in states {
            let mut g = game(&mut app).clone();
            g.flags.extend(flags.iter().map(|f| f.to_string()));
            g.member_mut(who).unwrap().hp = 0;
            for (id, _) in parts_of(&content, who) {
                let before = format!("{g:?}");
                if let Some(line) = scene_waits(&g, &content, id) {
                    assert_eq!(line, format!("Not with {name} in the coffin."), "{id}");
                    waited += 1;
                }
                assert_eq!(before, format!("{g:?}"), "{id}: asking spends nothing");
            }
            for (npc, def) in &content.npcs {
                let entry = def.talk.iter().find(|e| g.check_all(&e.when, &content));
                let Some(entry) = entry else { continue };
                let line = talk_waits(&g, &content, npc, &entry.node);
                waited += usize::from(line.is_some());
            }
        }
    }
    assert!(waited > 20, "{waited}");
    // The ones the story cannot do without.
    let mut g = game(&mut app).clone();
    g.member_mut("mira").unwrap().hp = 0;
    for id in [
        "keeper",
        "leaving",
        "mira_wants_nilo",
        "mira_wants_pouch",
        "mira_wants_nilo_gate",
        "niche_mira",
        "lair_enter",
        "shells_sold",
    ] {
        assert!(scene_waits(&g, &content, id).is_some(), "{id}");
    }
    g.flags.insert("keeper_down".into());
    for (npc, node) in [
        ("nilo", "nilo_after"),
        ("dozzo", "dopo_1"),
        ("ommelda", "dopo_1"),
        ("scribbolo", "dopo_1"),
        ("waddlo", "see_nilo"),
    ] {
        assert!(talk_waits(&g, &content, npc, node).is_some(), "{npc}");
    }
    assert!(talk_waits(&g, &content, "skrimpa", "dopo_1").is_none());
    assert!(scene_waits(&g, &content, "cottage_mira_bed").is_none());
}

/// Answer the talk with these picks, and tell whether it came to a shop, a bed or a rest.
/// Whoever is at 0 HP, or at 1, is whole again after a rest.
fn comes_to_a_service(app: &mut App, npc: &str, picks: &[usize]) -> bool {
    let Some(t) = Talk::npc(app, npc) else {
        return false;
    };
    let mut picks = picks.iter();
    app.stack.truncate(1);
    app.stack.push(Mode::Talk(Box::new(t)));
    for _ in 0..400 {
        app.tick();
        let hurt = game(app).party.iter().any(|c| c.hp <= 1);
        if matches!(top(app), "shop" | "prompt") || !hurt {
            return true;
        }
        let Some(Mode::Talk(t)) = app.stack.last() else {
            return false;
        };
        if t.answers() > 0 {
            let Some(n) = picks.next() else {
                return false;
            };
            for _ in 0..*n {
                app.press(Act::Down);
            }
        }
        app.press(Act::Confirm);
    }
    false
}

/// Every shop, inn and place of rest answers with anyone in the coffin, whoever speaks on
/// the way to it: the same answers lead there as with everyone on their feet.
#[test]
fn shops_inns_and_rests_answer_with_anyone_in_the_coffin() {
    let dir = TempDir::new("coffin-services");
    let mut app = with(&dir, &["mira"]);
    let content = app.ctx.content.clone();
    game(&mut app).gold = 1000;
    let start = game(&mut app).clone();
    let states: [&[&str]; 3] = [&[], &["night_passed"], &["night_passed", "keeper_down"]];
    let mut picks: Vec<Vec<usize>> = Vec::new();
    for a in 0..4 {
        for b in 0..3 {
            for c in 0..3 {
                picks.push(vec![a, b, c]);
            }
        }
    }
    let mut services = 0;
    for (npc, def) in &content.npcs {
        let serves = def.nodes.values().any(|n| {
            let choices = n.choices.iter().flat_map(|c| &c.actions);
            n.actions.iter().chain(choices).any(|a| is_service(a))
        });
        if !serves {
            continue;
        }
        for flags in states {
            for picks in &picks {
                let mut reset = |down: Option<&str>| {
                    let mut g = start.clone();
                    g.flags.extend(flags.iter().map(|f| f.to_string()));
                    match down {
                        Some(who) => g.member_mut(who).unwrap().hp = 0,
                        None => g.member_mut("mira").unwrap().hp = 1,
                    }
                    *game(&mut app) = g;
                    app.queue.clear();
                    comes_to_a_service(&mut app, npc, picks)
                };
                if !reset(None) {
                    continue;
                }
                services += 1;
                for who in ["hero", "mira"] {
                    assert!(reset(Some(who)), "{npc} {flags:?} {picks:?} without {who}");
                }
            }
        }
    }
    assert!(services > 10, "{services}");
}

#[test]
fn the_ways_out_hold_the_party_and_the_rest_lets_it_by() {
    let dir = TempDir::new("coffin-ways");
    let mut app = with(&dir, &["mira"]);
    let content = app.ctx.content.clone();
    let not_now = "Not with Mira in the coffin.";
    game(&mut app)
        .flags
        .extend(["night_passed", "keeper_down"].map(String::from));

    // The bridge: held on the near side, with nothing done.
    app.warp("vale", 180, 96);
    ticks(&mut app, 40);
    fall(&mut app, "mira");
    let flags = game(&mut app).flags.clone();
    step(&mut app, Dir::Right);
    assert_eq!(demo::said(&app), not_now);
    settle(&mut app);
    assert_eq!(pos(&app), (180, 96));
    assert_eq!(game(&mut app).flags, flags);
    // And the way back is open.
    step(&mut app, Dir::Left);
    assert_eq!(pos(&app), (179, 96));

    // The niche lets them by without a word, and plays once she is back.
    game(&mut app).flags.remove("keeper_down");
    app.warp("grotto", 12, 10);
    ticks(&mut app, 40);
    step(&mut app, Dir::Right);
    assert_eq!((top(&app), pos(&app)), ("explore", (13, 10)));
    let flag_of_it = "trigger:grotto:niche_mira";
    assert!(!flag(&app, flag_of_it));

    // The Keeper's door stays shut.
    app.warp("grotto", 23, 2);
    ticks(&mut app, 40);
    step(&mut app, Dir::Up);
    assert_eq!(demo::said(&app), not_now);
    settle(&mut app);
    assert_eq!(map_id(&app), "grotto");

    game(&mut app).restore_all(&content);
    settle(&mut app);
    ticks(&mut app, 60);
    settle(&mut app);
    app.warp("grotto", 12, 10);
    ticks(&mut app, 40);
    step(&mut app, Dir::Right);
    assert_eq!(top(&app), "talk");
    assert!(flag(&app, flag_of_it));
}

/// Won against the Keeper with one of the two down: the water raises them, they have their
/// word, and the scene goes on to its end.
#[test]
fn after_the_keeper_whoever_fell_is_back_for_the_end() {
    for (who, word) in [
        ("hero", "I dreamt I was being dragged along."),
        ("mira", "Narrow, but comfortable."),
    ] {
        for scene in ["keeper", "lair_table"] {
            let dir = TempDir::new(&format!("coffin-{scene}-{who}"));
            let mut app = with(&dir, &["mira"]);
            let content = app.ctx.content.clone();
            let give = ["give:shell_nilo:1".to_string(), "set:night_passed".into()];
            game(&mut app).apply_all(&give, &content);
            app.messages();
            app.warp("grotto_lair", 7, 9);
            ticks(&mut app, 40);
            let t = Talk::scene(&mut app, scene);
            play(&mut app, t);
            for _ in 0..3000 {
                if top(&app) == "battle" {
                    break;
                }
                app.press(Act::Confirm);
                ticks(&mut app, 4);
            }
            assert_eq!(top(&app), "battle");
            app.stack.pop();
            fall(&mut app, who);
            game(&mut app).flags.insert("keeper_beaten".into());
            let said = settle_reading(&mut app, true);
            let at = |words: &str| {
                said.find(words)
                    .unwrap_or_else(|| panic!("{scene} {who}: no {words:?} in {said}"))
            };
            assert!(at("the lid lifts") < at(word));
            assert!(at(word) < at("The Keeper belches"));
            assert!(at("The Keeper belches") < at("What kind of"), "{said}");
            assert!(flag(&app, "keeper_down"));
            let c = game(&mut app).member(who).unwrap();
            assert_eq!(
                c.hp,
                (f64::from(c.derive(&content).max_hp) * 0.5).round() as i32
            );
        }
    }
}

#[test]
fn each_ribbon_has_the_colour_of_who_is_inside() {
    use code2quest::app::coffin::ribbon;
    let own = ["oswin", "ilka", "maelis", "corvin", "mira"].map(|id| ribbon(id, &[]));
    assert_eq!(own, ['Y', 'H', 'W', 'B', 'o']);
    // The hero's is the light shade of the tunic they chose.
    let teal = [('u', 'm'), ('b', 't'), ('B', 'T'), ('c', 'C')];
    assert_eq!(ribbon("hero", &teal), 'C');
}

#[test]
fn no_ribbon_is_lost_on_the_wood() {
    use code2quest::app::coffin::{RIBBON, SPRITE, ribbon};
    let dir = TempDir::new("coffin-wood");
    let app = boot(&dir);
    let art = &app.ctx.art;
    let index = |key: char| art.palette.index(key).expect("a key of the palette");
    let wood = ['K', 'm', 'n', 'u', 'U'].map(index);
    // The coffin itself, once it is drawn, has no other colour but the ribbon's.
    if let Some(coffin) = art.sprite(SPRITE) {
        for f in &coffin.frames {
            let mut keys = f.pixels.iter().flatten();
            assert!(
                keys.all(|k| wood.contains(k) || *k == index(RIBBON)),
                "{}: a colour that is not in the list",
                f.name
            );
        }
    }
    let tunics: Vec<_> = (app.ctx.content.appearances.iter())
        .filter(|a| a.part == "tunic")
        .collect();
    assert_eq!(tunics.len(), 6);
    for t in tunics {
        let key = ribbon("hero", &t.recolor);
        assert!(!wood.contains(&index(key)), "{}: {key} is the wood's", t.id);
        assert_eq!(key == 'L', t.id == "tunic_brown", "{}", t.id);
    }
    for id in ["hero", "mira", "oswin", "ilka", "maelis", "corvin"] {
        assert!(!wood.contains(&index(ribbon(id, &[]))), "{id}");
    }
}
