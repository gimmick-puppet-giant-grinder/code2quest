//! What Mira says in Reedholm, in five places, once each: with her along she says it and is
//! answered; without her, or with her in the coffin, the rest goes on without it.

mod player;

use code2quest::app::App;
use code2quest::app::talk::Talk;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use player::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Mira {
    Along,
    Away,
    Coffin,
}
const ALL: [Mira; 3] = [Mira::Along, Mira::Away, Mira::Coffin];

fn game(tag: &str, mira: Mira) -> (TempDir, App) {
    let dir = TempDir::new(&format!("reed-mira-{tag}-{mira:?}"));
    let mut app = landed(&dir);
    if mira != Mira::Away {
        act(&mut app, "recruit:mira");
        toughen(&mut app);
    }
    app.messages();
    if mira == Mira::Coffin {
        let g = &mut app.session.as_mut().unwrap().g;
        g.member_mut("mira").unwrap().hp = 0;
    }
    (dir, app)
}

fn act(app: &mut App, action: &str) {
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.apply_all(&[action.to_string()], &content);
}

/// Everything said from here until the party can walk again, on one line.
fn said(app: &mut App) -> String {
    ticks(app, 40);
    let s = settle_reading(app, true);
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// These words come in this order, or with `false` none of them does.
fn check(said: &str, words: &[&str], there: bool, what: &str) {
    let mut from = 0;
    for w in words {
        let at = said[from..].find(w);
        assert_eq!(at.is_some(), there, "{what}, \"{w}\": {said}");
        from += at.map_or(0, |i| i + w.len());
    }
}

/// Into the town by the road from the Vale.
fn arrive(app: &mut App) -> String {
    let warps = &app.ctx.content.map("vale").def.warps;
    let at = warps.iter().find(|w| w.to == "reedholm").unwrap().at;
    app.warp("vale", at.0, at.1 + 1);
    app.press(Act::Up);
    let s = said(app);
    assert_eq!((map_id(app), pos(app)), ("reedholm", (1, 44)));
    s
}

#[test]
fn she_sees_the_lake_before_a_step_is_taken() {
    for mira in ALL {
        let (_dir, mut app) = game("lake", mira);
        let words = ["a sea that has learned to keep still", "Give it time."];
        let first = arrive(&mut app);
        check(&first, &words, mira == Mira::Along, "arriving");
        // Out and in again: not twice.
        app.press(Act::Left);
        said(&mut app);
        let again = arrive(&mut app);
        check(&again, &words, false, "arriving again");
        // Back on her feet, she still has it to say.
        if mira == Mira::Coffin {
            act(&mut app, "heal");
            app.messages();
            let up = arrive(&mut app);
            check(&up, &words, true, "arriving with her up");
        }
    }
}

/// The meeting with the princess, answered with the choice `pick`.
fn meeting(app: &mut App, pick: usize) -> String {
    app.warp("reedholm", 4, 44);
    settle(app);
    let t = Talk::scene(app, "reedholm_arrival");
    app.queue.push(code2quest::app::Mode::Talk(Box::new(t)));
    let mut out = String::new();
    let mut picked = false;
    for _ in 0..3000 {
        ticks(app, 4);
        match app.stack.last() {
            Some(code2quest::app::Mode::Talk(t)) => {
                if !picked && t.answers() > 0 {
                    for _ in 0..pick {
                        app.press(Act::Down);
                    }
                    picked = true;
                } else {
                    out.push_str(&code2quest::app::demo::said(app));
                    out.push('\n');
                }
                app.press(Act::Confirm);
            }
            _ if picked => break,
            _ => {}
        }
    }
    assert!(flag(app, "met_ysmay"), "{out}");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn she_answers_the_princess_and_the_captain() {
    for mira in ALL {
        let there = mira == Mira::Along;
        let (_dir, mut app) = game("shared", mira);
        let s = meeting(&mut app, 0);
        let rest = ["nothing I need to explain", "these are my guests"];
        check(&s, &rest, true, "shared");
        check(&s, &["Neither could I."], there, "shared");
        let whole = [
            "nothing I need to explain",
            "My brother is alive",
            "Neither could I.",
            "these are my guests",
        ];
        if there {
            check(&s, &whole, true, "shared");
        }
        check(&s, &["My brother is alive"], there, "shared");
        assert!(flag(&app, "ysmay_trust"));

        let (_dir, mut app) = game("stranger", mira);
        let s = meeting(&mut app, 2);
        let rest = ["Then pass quietly.", "Reedholm is open to travellers"];
        check(&s, &rest, true, "stranger");
        let words = ["Charming, the general.", "Captain."];
        check(&s, &words[..1], there, "stranger");
        if there {
            let whole = [rest[0], words[0], words[1], rest[1]];
            check(&s, &whole, true, "stranger");
        }
        assert!(flag(&app, "ysmay_stranger"));
    }
}

#[test]
fn she_smells_the_garlic_the_first_time_in_the_inn() {
    for mira in ALL {
        let (_dir, mut app) = game("inn", mira);
        act(&mut app, "set:met_ysmay");
        let words = ["He's burnt the garlic."];
        for (n, there) in [(1, mira == Mira::Along), (2, false)] {
            app.warp("reedholm", 29, 17);
            app.press(Act::Up);
            let s = said(&mut app);
            assert_eq!(map_id(&app), "reedholm_inn");
            check(&s, &words, there, &format!("time {n}"));
        }
    }
}

#[test]
fn she_knows_worse_songs_than_nibs() {
    for mira in ALL {
        let (_dir, mut app) = game("nib", mira);
        act(&mut app, "set:met_ysmay");
        app.warp("reedholm", 27, 21);
        for (n, there) in [(1, mira == Mira::Along), (2, false)] {
            settle(&mut app);
            app.session.as_mut().unwrap().g.facing = Dir::Up;
            let t = Talk::npc(&mut app, "nib").expect("he talks");
            app.queue.push(code2quest::app::Mode::Talk(Box::new(t)));
            let s = said(&mut app);
            check(&s, &["That's the whole song."], true, "nib");
            let words = ["My brother knows worse ones."];
            check(&s, &words, there, &format!("time {n}"));
        }
        if mira == Mira::Coffin {
            assert!(!flag(&app, "nib_mira_song"), "kept for later");
        }
    }
}
