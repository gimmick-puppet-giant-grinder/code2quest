//! What a suspended quest leaves lying about. A quest whose giver is parked cannot be taken,
//! so an item that is good for nothing else must not be there to pick up: `--check` warns.

use super::script::{Action, Cond, QuestPhase, parse_action, parse_cond};
use super::{Content, ItemKind, Node, TalkEntry};
use std::collections::{BTreeMap, BTreeSet};

/// What the world can give as it stands, and the scenes and maps it can come from.
#[derive(Default)]
struct Reach {
    /// Items to be had, each with where: the first place found.
    items: BTreeMap<String, String>,
    scenes: BTreeSet<String>,
    maps: BTreeSet<String>,
}

impl Content {
    /// An item that serves only suspended quests (it cannot be used, worn or sold) and can be
    /// picked up all the same.
    pub(super) fn leftover_warnings(&self) -> Vec<String> {
        let mut only: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for q in self.quests.values() {
            for o in &q.objectives {
                if let Ok(Cond::Item(i, _)) = parse_cond(&o.done)
                    && let Some((id, item)) = self.items.get_key_value(&i)
                    && matches!(item.kind, ItemKind::Key | ItemKind::Collectible)
                    && item.price == 0
                    && item.use_effect.is_none()
                {
                    only.entry(id).or_default().push(&q.id);
                }
            }
        }
        only.retain(|_, quests| quests.iter().all(|q| self.quest_parked(q)));
        if only.is_empty() {
            return Vec::new();
        }
        let found = self.within_reach();
        only.iter()
            .filter_map(|(item, quests)| {
                let place = found.items.get(*item)?;
                Some(format!(
                    "item {item} serves only {}, which is suspended, and can be picked up: {place}",
                    quests.join(", ")
                ))
            })
            .collect()
    }

    fn within_reach(&self) -> Reach {
        let set = self.flags_set();
        let can = |when: &[String]| {
            when.iter()
                .all(|w| parse_cond(w).is_ok_and(|c| self.can_hold(&c, &set)))
        };
        let mut r = Reach::default();
        let mut scenes = vec![self.start.scene.clone()];
        let mut maps = vec![self.start.map.clone()];
        for i in self.items.values() {
            scenes.extend(i.use_effect.as_ref().and_then(|u| u.scene.clone()));
        }
        for e in self.enemies.values() {
            let place = format!("enemy {}", e.id);
            for i in e.drops.iter().map(|d| &d.item).chain(&e.steal) {
                r.items.entry(i.clone()).or_insert_with(|| place.clone());
            }
        }
        for s in self.shops.values() {
            for i in &s.items {
                let place = format!("shop {}", s.id);
                r.items.entry(i.clone()).or_insert(place);
            }
        }
        // Actions give items, and lead to more scenes and maps.
        let act = |r: &mut Reach,
                   scenes: &mut Vec<String>,
                   maps: &mut Vec<String>,
                   place: &str,
                   actions: &[String]| {
            for a in actions {
                match parse_action(a) {
                    Ok(Action::Give(i, _)) => {
                        r.items.entry(i).or_insert_with(|| place.to_string());
                    }
                    Ok(Action::Scene(s)) => scenes.push(s),
                    Ok(Action::Warp(m, ..)) => maps.push(m),
                    _ => {}
                }
            }
        };
        for q in self.quests.values().filter(|q| !self.quest_parked(&q.id)) {
            let place = format!("quest {}", q.id);
            for i in &q.reward.items {
                r.items.entry(i.clone()).or_insert_with(|| place.clone());
            }
            act(&mut r, &mut scenes, &mut maps, &place, &q.reward.actions);
        }
        for n in self.npcs.values().filter(|n| !n.parked) {
            let place = format!("npc {}", n.id);
            for a in said(&n.nodes, None, &n.talk, &can) {
                act(&mut r, &mut scenes, &mut maps, &place, a);
            }
        }
        loop {
            if let Some(id) = maps.pop() {
                let Some(m) = self.maps.get(&id) else {
                    continue;
                };
                if !r.maps.insert(id.clone()) {
                    continue;
                }
                let d = &m.def;
                for c in d.chests.iter().filter(|c| can(&c.when)) {
                    let place = format!("map {id}, chest {}", c.id);
                    if let Some(i) = &c.item {
                        r.items.entry(i.clone()).or_insert(place);
                    }
                    scenes.extend(c.scene.clone());
                }
                scenes.extend(
                    (d.signs.iter().filter(|s| can(&s.when))).filter_map(|s| s.scene.clone()),
                );
                scenes
                    .extend((d.triggers.iter().filter(|t| can(&t.when))).map(|t| t.scene.clone()));
                let mut ways: Vec<_> = d.warps.iter().chain(&d.exit).collect();
                if let Some(g) = &d.generator {
                    ways.extend([&g.up, &g.down]);
                    for i in g.loot.iter().chain(&g.secret) {
                        let place = format!("map {id}");
                        r.items.entry(i.clone()).or_insert(place);
                    }
                }
                maps.extend(ways.iter().filter(|w| can(&w.when)).map(|w| w.to.clone()));
            } else if let Some(id) = scenes.pop() {
                let Some(s) = self.scenes.get(&id) else {
                    continue;
                };
                if !r.scenes.insert(id.clone()) {
                    continue;
                }
                let place = format!("scene {id}");
                for a in said(&s.nodes, s.start.as_ref(), &s.talk, &can) {
                    act(&mut r, &mut scenes, &mut maps, &place, a);
                }
            } else {
                return r;
            }
        }
    }

    /// Every flag that an action, a battle won or a lever sets.
    fn flags_set(&self) -> BTreeSet<String> {
        let nodes = (self.npcs.values().flat_map(|n| n.nodes.values()))
            .chain(self.scenes.values().flat_map(|s| s.nodes.values()));
        let actions = nodes
            .flat_map(|n| {
                n.actions
                    .iter()
                    .chain(n.choices.iter().flat_map(|c| &c.actions))
            })
            .chain(self.quests.values().flat_map(|q| &q.reward.actions));
        let mut out: BTreeSet<String> = actions
            .filter_map(|a| match parse_action(a) {
                Ok(Action::Set(f) | Action::SetFor(f, _)) => Some(f),
                Ok(Action::Battle { win_flag, .. }) => win_flag,
                _ => None,
            })
            .collect();
        let levers = self.maps.values().flat_map(|m| &m.def.levers);
        out.extend(levers.map(|l| l.flag.clone()));
        out
    }

    /// False only for what can never be: a flag nothing sets, a suspended quest under way.
    fn can_hold(&self, c: &Cond, set: &BTreeSet<String>) -> bool {
        match c {
            Cond::Flag(f) => f.contains(':') || set.contains(f),
            Cond::Quest(q, QuestPhase::Active) => !self.quest_parked(q),
            Cond::Any(need, list) => list.iter().filter(|c| self.can_hold(c, set)).count() >= *need,
            _ => true,
        }
    }
}

/// The actions of the nodes a talk can come to, from its entries or else from `start`.
fn said<'a>(
    nodes: &'a BTreeMap<String, Node>,
    start: Option<&'a String>,
    talk: &'a [TalkEntry],
    can: &impl Fn(&[String]) -> bool,
) -> Vec<&'a [String]> {
    let mut next: Vec<&String> = (talk.iter().filter(|t| can(&t.when)))
        .map(|t| &t.node)
        .chain(start)
        .collect();
    let (mut seen, mut out) = (BTreeSet::new(), Vec::new());
    while let Some(id) = next.pop() {
        let Some(n) = nodes.get(id).filter(|_| seen.insert(id)) else {
            continue;
        };
        next.extend(&n.go);
        if can(&n.when) {
            out.push(n.actions.as_slice());
            for c in n.choices.iter().filter(|c| can(&c.when)) {
                out.push(c.actions.as_slice());
                next.extend(&c.go);
            }
        }
    }
    out
}
