//! Who falls ends up in the coffin until someone raises them: they do not walk and do not
//! speak. A scene or a talk they have a part in waits for them, and nothing of it is spent;
//! only shops, inns and places of rest always answer, without the lines of whoever is missing.

use super::talk::Talk;
use super::{App, Mode, Session};
use crate::content::script::{self, Action};
use crate::content::{Content, Node};
use crate::game::party::{not_now, risen_line};
use crate::game::{GameState, Request};
use std::collections::BTreeSet;

/// The coffin on the map: `<dir>_0` closed, `open` as someone steps out.
pub const SPRITE: &str = "coffin";
/// The little one beside a name.
pub const ICON: &str = "icon_coffin";
/// The colour key of its ribbon, drawn in the colour of who is inside.
pub const RIBBON: char = 'R';
/// The colour of a coffin's ribbon: a companion's own, or the hero's tunic.
pub fn ribbon(id: &str, recolor: &[(char, char)]) -> char {
    match id {
        "mira" => 'o',
        "oswin" => 'Y',
        "ilka" => 'H',
        "maelis" => 'W',
        "corvin" => 'B',
        // The light shade of the tunic, the one that stands out on the wood.
        _ => {
            let tunic = recolor.iter().find(|(from, _)| *from == 'c');
            match tunic.map_or('c', |(_, to)| *to) {
                // The brown one's is the wood's own.
                'n' => 'L',
                key => key,
            }
        }
    }
}

/// Frames it stays open before they stand there and speak.
pub const OPEN_FRAMES: u64 = 24;

/// Coffins opening on the map.
#[derive(Clone, Debug)]
pub struct Rising {
    pub who: Vec<String>,
    pub since: u64,
    /// What they say once out, by whom.
    words: Vec<(String, String)>,
}

/// Where a talk or a scene is written.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Part {
    Npc(String),
    Scene(String),
}

impl Part {
    fn node<'c>(&self, content: &'c Content, id: &str) -> Option<&'c Node> {
        match self {
            Part::Npc(n) => content.npcs.get(n)?.nodes.get(id),
            Part::Scene(s) => content.scenes.get(s)?.nodes.get(id),
        }
    }

    /// Who speaks a node: the one it names, or the person talked to.
    fn speaker<'a>(&'a self, node: &'a Node) -> Option<&'a str> {
        match (node.speaker.as_deref(), self) {
            (Some(id), _) => Some(id),
            (None, Part::Npc(n)) => Some(n),
            (None, Part::Scene(_)) => None,
        }
    }
}

/// The node a scene opens with now.
pub fn scene_start(g: &GameState, content: &Content, id: &str) -> Option<String> {
    let scene = content.scenes.get(id)?;
    let node = scene.opening(|when| g.check_all(when, content))?;
    Some(node.to_string())
}

/// The member in the coffin that a talk from `start` has to wait for. It is played through
/// on copies of the game, every answer tried. None if all who speak in it are there, or if
/// it leads to a shop, a bed or a rest.
fn missing(g: &GameState, content: &Content, part: Part, start: String) -> Option<String> {
    g.first_down()?;
    let mut name = None;
    let mut seen = BTreeSet::new();
    let mut open = vec![(part, start, g.clone())];
    while let Some((part, id, mut g)) = open.pop() {
        if !seen.insert((part.clone(), id.clone())) {
            continue;
        }
        let Some(node) = part.node(content, &id) else {
            continue;
        };
        let go = node.go.iter().map(|go| (part.clone(), go.clone()));
        if !g.check_all(&node.when, content) {
            open.extend(go.map(|(p, id)| (p, id, g.clone())));
            continue;
        }
        if let Some(who) = part.speaker(node)
            && name.is_none()
            && !node.optional
            && !node.say.is_empty()
            && g.down(who)
        {
            name = Some(if who == "hero" {
                g.hero().name.clone()
            } else {
                g.member(who)?.name.clone()
            });
        }
        // A step of the talk: what it does, and the scenes it goes on in.
        let step = |g: &mut GameState, actions: &[String]| -> Option<Vec<(Part, String)>> {
            let serves = |a: &String| {
                matches!(
                    script::parse_action(a),
                    Ok(Action::Shop(_) | Action::Inn(_) | Action::Chapel(_) | Action::Heal)
                )
            };
            if actions.iter().any(serves) {
                return None;
            }
            let mut on = Vec::new();
            for r in g.apply_all(actions, content) {
                match r {
                    Request::Scene(id) => {
                        on.extend(scene_start(g, content, &id).map(|n| (Part::Scene(id), n)));
                    }
                    Request::Battle {
                        win_flag: Some(f), ..
                    } => {
                        g.flags.insert(f);
                    }
                    _ => {}
                }
            }
            Some(on)
        };
        let on = step(&mut g, &node.actions)?;
        open.extend(on.into_iter().map(|(p, id)| (p, id, g.clone())));
        if node.choices.is_empty() {
            open.extend(go.map(|(p, id)| (p, id, g.clone())));
        }
        for c in &node.choices {
            if !g.check_all(&c.when, content) {
                continue;
            }
            let mut g = g.clone();
            let on = step(&mut g, &c.actions)?;
            open.extend(on.into_iter().map(|(p, id)| (p, id, g.clone())));
            open.extend(c.go.iter().map(|go| (part.clone(), go.clone(), g.clone())));
        }
    }
    name
}

/// What the narrator says in place of a scene that has to wait for someone.
pub fn scene_waits(g: &GameState, content: &Content, id: &str) -> Option<String> {
    let start = scene_start(g, content, id)?;
    missing(g, content, Part::Scene(id.to_string()), start).map(|name| not_now(&name))
}

/// The same, in place of what an NPC has to say from `node`.
pub fn talk_waits(g: &GameState, content: &Content, npc: &str, node: &str) -> Option<String> {
    let part = Part::Npc(npc.to_string());
    missing(g, content, part, node.to_string()).map(|name| not_now(&name))
}

/// What those who have just stood up say, by whom.
pub fn words(g: &mut GameState) -> Vec<(String, String)> {
    std::mem::take(&mut g.risen)
        .into_iter()
        .filter(|r| r.speaks)
        .filter_map(|r| risen_line(&r.who).map(|l| (r.who, l.to_string())))
        .collect()
}

/// Open the coffins of those who have just been raised.
pub fn open(s: &mut Session, frame: u64) {
    if s.g.risen.is_empty() {
        return;
    }
    let who = s.g.risen.iter().map(|r| r.who.clone()).collect();
    s.rising = Some(Rising {
        who,
        since: frame,
        words: words(&mut s.g),
    });
}

/// Those raised by the actions of a scene: their coffins open at once, and what they say is
/// for the scene to show. In a `quiet` one they say nothing.
pub fn raised_here(s: &mut Session, frame: u64, quiet: bool) -> Vec<(String, String)> {
    open(s, frame);
    let words = s.rising.as_mut().map(|r| std::mem::take(&mut r.words));
    words.filter(|_| !quiet).unwrap_or_default()
}

/// One frame on the map with a coffin opening: whether the party waits for it.
pub fn tick(app: &mut App) -> bool {
    let frame = app.frame;
    let Some(s) = app.session.as_mut() else {
        return false;
    };
    // Someone raised while the first coffin is open waits for the next frame on the map.
    if s.rising.is_none() {
        open(s, frame);
    }
    let Some(r) = &mut s.rising else {
        return false;
    };
    if frame.saturating_sub(r.since) < OPEN_FRAMES {
        return true;
    }
    let words = std::mem::take(&mut r.words);
    s.rising = None;
    // The last goes under the others, so the first speaks first.
    for (who, line) in words.into_iter().rev() {
        let t = Talk::said_by(app, &who, line);
        app.queue.push(Mode::Talk(Box::new(t)));
    }
    !app.queue.is_empty()
}

/// Whether this member's coffin is open now.
pub fn is_open(app: &App, s: &Session, who: &str) -> bool {
    s.rising.as_ref().is_some_and(|r| {
        app.frame.saturating_sub(r.since) < OPEN_FRAMES && r.who.iter().any(|w| w == who)
    })
}
