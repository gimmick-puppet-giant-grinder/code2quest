//! Checks on the real game content in `data/`: it loads, every place can be reached, every quest
//! can be finished, and the fights are winnable without being trivial.

use code2quest::assets::Assets;
use code2quest::combat::{Aim, Battle, Command, Ev, Outcome, Side, Unit};
use code2quest::content::script::{Action, Cond, parse_action, parse_cond};
use code2quest::content::{Content, EncounterTable, MapKind, SkillKind, Slot, Target};
use code2quest::field::{Field, Step};
use code2quest::game::{Character, Dir, GameState, GameTime};
use code2quest::lang::Lang;
use code2quest::render::Art;
use code2quest::rng::Rng;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

fn content() -> Content {
    content_in(Lang::En)
}

fn content_in(lang: Lang) -> Content {
    let assets = Assets::embedded();
    let art = Art::load(&assets).expect("art loads");
    match Content::load_lang(&assets, &art, lang) {
        Ok(c) => c,
        Err(errors) => panic!("{} content errors:\n{}", errors.len(), errors.join("\n")),
    }
}

/// Every action string in dialogue, scenes and quest rewards.
fn all_actions(c: &Content) -> Vec<String> {
    let mut out = Vec::new();
    let mut nodes = |n: &code2quest::content::Node| {
        out.extend(n.actions.iter().cloned());
        for ch in &n.choices {
            out.extend(ch.actions.iter().cloned());
        }
    };
    for npc in c.npcs.values() {
        npc.nodes.values().for_each(&mut nodes);
    }
    for s in c.scenes.values() {
        s.nodes.values().for_each(&mut nodes);
    }
    for q in c.quests.values() {
        out.extend(q.reward.actions.iter().cloned());
    }
    out
}

/// Flags that conditions read but nothing sets yet, each with the reason: content that is
/// parked until the story it belongs to is in the game. When something sets one, it comes off.
const PARKED_CONTENT: &[(&str, &str)] = &[(
    "archive_reopened",
    "nothing reopens the Sunken Archive yet: its entrance stays flooded",
)];

/// Every condition string in the content.
fn all_conditions(c: &Content) -> Vec<String> {
    let mut out = Vec::new();
    for npc in c.npcs.values() {
        for t in &npc.talk {
            out.extend(t.when.iter().cloned());
        }
        for n in npc.nodes.values() {
            out.extend(n.when.iter().cloned());
            for ch in &n.choices {
                out.extend(ch.when.iter().cloned());
            }
        }
    }
    for s in c.scenes.values() {
        for t in &s.talk {
            out.extend(t.when.iter().cloned());
        }
        for n in s.nodes.values() {
            out.extend(n.when.iter().cloned());
            for ch in &n.choices {
                out.extend(ch.when.iter().cloned());
            }
        }
    }
    for m in c.maps.values() {
        let d = &m.def;
        d.warps
            .iter()
            .for_each(|w| out.extend(w.when.iter().cloned()));
        d.npcs
            .iter()
            .for_each(|p| out.extend(p.when.iter().cloned()));
        d.triggers
            .iter()
            .for_each(|t| out.extend(t.when.iter().cloned()));
        d.patches
            .iter()
            .for_each(|p| out.extend(p.when.iter().cloned()));
        d.chests
            .iter()
            .for_each(|ch| out.extend(ch.when.iter().cloned()));
    }
    if let Some(n) = &c.nomads {
        out.extend(n.when.iter().cloned());
    }
    for q in c.quests.values() {
        out.extend(q.starts_when.iter().cloned());
        let texts = q.objectives.iter().flat_map(|o| &o.text_when);
        out.extend(texts.flat_map(|t| t.when.iter().cloned()));
    }
    c.items
        .values()
        .flat_map(|i| &i.description_when)
        .chain(c.companions.values().flat_map(|p| &p.description_when))
        .for_each(|d| out.extend(d.when.iter().cloned()));
    out
}

#[test]
fn embedded_content_loads_without_errors() {
    let c = content();
    assert_eq!(c.classes.len(), 8, "eight classes");
    assert_eq!(c.runes.len(), 12, "twelve runes");
    assert!(c.maps.len() >= 12);
}

#[test]
fn every_map_is_reachable_from_the_start() {
    let c = content();
    let mut edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (id, m) in &c.maps {
        let e = edges.entry(id.clone()).or_default();
        for w in &m.def.warps {
            e.insert(w.to.clone());
        }
        if let Some(x) = &m.def.exit {
            e.insert(x.to.clone());
        }
        if let Some(g) = &m.def.generator {
            e.insert(g.up.to.clone());
            e.insert(g.down.to.clone());
        }
    }
    // The travelling merchants' tents lead from the map they roam into each camp, and every
    // camp back out to it.
    if let Some(n) = &c.nomads {
        for camp in &n.camp {
            edges.get_mut(&n.map).unwrap().insert(camp.map.clone());
            edges.get_mut(&camp.map).unwrap().insert(n.map.clone());
        }
    }
    // Scripted warps can happen anywhere: treat them as reachable from every map.
    let scripted: Vec<String> = all_actions(&c)
        .iter()
        .filter_map(|a| match parse_action(a) {
            Ok(Action::Warp(m, _, _)) => Some(m),
            _ => None,
        })
        .collect();
    let mut seen = BTreeSet::from([c.start.map.clone()]);
    let mut queue = VecDeque::from([c.start.map.clone()]);
    while let Some(m) = queue.pop_front() {
        let next = edges[&m].iter().chain(scripted.iter());
        for n in next {
            if seen.insert(n.clone()) {
                queue.push_back(n.clone());
            }
        }
    }
    // "chapel", the old spring, is left out on purpose: its map stays in the data with no way in,
    // because its building in Thornwick is another house now.
    let missing: Vec<&String> = c.maps.keys().filter(|m| !seen.contains(*m)).collect();
    assert_eq!(missing, ["chapel"], "maps with no way in");
    // Every NPC stands somewhere, the travelling merchants in their camps; parked ones nowhere.
    let placed: BTreeSet<&String> = c
        .maps
        .values()
        .flat_map(|m| m.def.npcs.iter().map(|p| &p.npc))
        .chain(
            c.nomads
                .iter()
                .flat_map(|n| n.merchant.iter().map(|m| &m.id)),
        )
        .collect();
    let unplaced: Vec<&String> = c
        .npcs
        .iter()
        .filter(|(id, n)| !n.parked && !placed.contains(id))
        .map(|(id, _)| id)
        .collect();
    assert!(unplaced.is_empty(), "npcs on no map: {unplaced:?}");
}

#[test]
fn every_chest_can_be_reached_on_foot() {
    let c = content();
    // Where the party can arrive on each hand-made map: the start, warps, exits, stairs and
    // scripted warps from anywhere.
    let mut arrivals: BTreeMap<String, Vec<(i32, i32)>> = BTreeMap::new();
    arrivals
        .entry(c.start.map.clone())
        .or_default()
        .push(c.start.pos);
    for m in c.maps.values() {
        let d = &m.def;
        let mut warps: Vec<&code2quest::content::Warp> = d.warps.iter().collect();
        warps.extend(d.exit.iter());
        if let Some(g) = &d.generator {
            warps.push(&g.up);
            warps.push(&g.down);
        }
        for w in warps {
            arrivals.entry(w.to.clone()).or_default().push(w.pos);
        }
    }
    for a in all_actions(&c) {
        if let Ok(Action::Warp(m, x, y) | Action::Respawn(m, x, y)) = parse_action(&a) {
            arrivals.entry(m).or_default().push((x, y));
        }
    }
    let mut problems = Vec::new();
    for (id, m) in &c.maps {
        if m.def.generator.is_some() || m.def.chests.is_empty() {
            continue;
        }
        // A tile counts as open if it is walkable now or once some patch has changed it.
        let open = |x: i32, y: i32| {
            m.tile_at(x, y).is_some_and(|t| c.tile(t).walk)
                || m.def
                    .patches
                    .iter()
                    .any(|p| p.at == (x, y) && c.tile(c.tile_index[&p.tile]).walk)
        };
        let chests: BTreeSet<(i32, i32)> = m
            .def
            .chests
            .iter()
            .filter(|ch| !ch.hidden)
            .flat_map(|ch| ch.cells())
            .collect();
        let starts = arrivals.get(id).cloned().unwrap_or_default();
        let mut seen: BTreeSet<(i32, i32)> = starts.iter().copied().collect();
        let mut queue: VecDeque<(i32, i32)> = starts.into_iter().collect();
        while let Some((x, y)) = queue.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (x + dx, y + dy);
                if open(n.0, n.1) && !chests.contains(&n) && seen.insert(n) {
                    queue.push_back(n);
                }
            }
        }
        for ch in &m.def.chests {
            // A wide one opens from either half.
            let beside = ch.cells().any(|(x, y)| {
                [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| seen.contains(&(x + dx, y + dy)))
            });
            if !beside {
                problems.push(format!("{id}: chest {} at {:?}", ch.id, ch.at));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "chests nobody can reach:\n{}",
        problems.join("\n")
    );
}

/// The walkable cells of `map` reached on foot from `from`, over steps or not.
fn on_foot(c: &Content, map: &str, from: (i32, i32), steps: bool) -> BTreeSet<(i32, i32)> {
    let m = &c.maps[map];
    let open = |(x, y): (i32, i32)| {
        m.tile_at(x, y).is_some_and(|t| {
            let t = c.tile(t);
            t.walk && (steps || !t.id.contains("stairs"))
        })
    };
    let mut seen = BTreeSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (x + dx, y + dy);
            if open(n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen
}

/// A map on the levels of its .levels file (`levels`): the scarps between them stop the party
/// (an inner corner or the shade at a foot is a piece of its level, so it can be walked on),
/// and without the steps whatever the party can walk over is on one level.
fn steps_only(c: &Content, map: &str, levels: &str) -> Vec<Vec<char>> {
    let m = &c.maps[map];
    // The heights are the first grid of the file, as tools/art/levels.py reads it: lines that
    // start with # are notes, and a blank line ends the grid (the skin, if any, comes after).
    // In the old format a digit is a level of earth, a-i one of rock and A-I one of tall earth:
    // the same height whatever its look, so each is read as its digit.
    let levels: Vec<Vec<char>> = levels
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip_while(|l| l.trim().is_empty())
        .take_while(|l| !l.trim().is_empty())
        .map(|l| {
            l.chars()
                .map(|ch| match ch {
                    'a'..='i' => (b'1' + (ch as u8 - b'a')) as char,
                    'A'..='I' => (b'1' + (ch as u8 - b'A')) as char,
                    _ => ch,
                })
                .collect()
        })
        .collect();
    assert!(
        levels.len() == m.height as usize && levels.iter().all(|r| r.len() == m.width as usize),
        "{map}: the heights in its .levels are not the size of the map"
    );
    let level = |(x, y): (i32, i32)| levels[y as usize][x as usize];
    let tile = |(x, y): (i32, i32)| c.tile(m.tile_at(x, y).unwrap());
    let cells: Vec<(i32, i32)> = (0..m.height)
        .flat_map(|y| (0..m.width).map(move |x| (x, y)))
        .collect();
    for &p in &cells {
        let t = tile(p);
        let open = t.id.contains("stairs") || t.id.contains("_in_") || t.id.contains("shade");
        if t.id.starts_with("scarp_") && !open {
            assert!(!t.walk, "{map}: {} at {p:?} lets the party through", t.id);
        }
    }
    let mut seen = BTreeSet::new();
    for &p in &cells {
        if !tile(p).walk || tile(p).id.contains("stairs") || seen.contains(&p) {
            continue;
        }
        let area = on_foot(c, map, p, false);
        let on: BTreeSet<char> = area.iter().map(|&q| level(q)).collect();
        assert_eq!(
            on.len(),
            1,
            "{map}: from {p:?} the party walks over levels {on:?}"
        );
        seen.extend(area);
    }
    levels
}

#[test]
fn saltmere_goes_up_and_down_only_by_its_steps() {
    // The island stands on the levels of data/maps/saltmere.levels: the lighthouse top, Gran's
    // garden, the low step over the shore, the west hill and the ground. The steps cut into
    // the scarps are the only way up or down.
    let c = content();
    let m = &c.maps["saltmere"];
    let levels = steps_only(&c, "saltmere", include_str!("../data/maps/saltmere.levels"));
    let level = |(x, y): (i32, i32)| levels[y as usize][x as usize];
    let tile = |(x, y): (i32, i32)| c.tile(m.tile_at(x, y).unwrap());
    let cells: Vec<(i32, i32)> = (0..m.height)
        .flat_map(|y| (0..m.width).map(move |x| (x, y)))
        .collect();
    // With them, every place on the lighthouse's own land is reached from its door: all but a
    // lone scarp piece, and islets with the sea all round.
    let door = m
        .def
        .warps
        .iter()
        .find(|w| w.to == "lighthouse")
        .unwrap()
        .at;
    let front = (door.0, door.1 + 1);
    let all = on_foot(&c, "saltmere", front, true);
    let sea = |p: (i32, i32)| matches!(tile(p).id.as_str(), "water" | "sea_rock" | "scarp_surf");
    let mut land = BTreeSet::from([front]);
    let mut queue = VecDeque::from([front]);
    while let Some((x, y)) = queue.pop_front() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if m.tile_at(n.0, n.1).is_some() && !sea(n) && land.insert(n) {
                queue.push_back(n);
            }
        }
    }
    let levels_seen: BTreeSet<char> = all.iter().map(|&q| level(q)).collect();
    assert!(
        levels_seen.len() > 2,
        "the door reaches only {levels_seen:?}"
    );
    for &p in &cells {
        let t = tile(p);
        if t.walk && land.contains(&p) && !t.id.starts_with("scarp_") {
            assert!(
                all.contains(&p),
                "{} at {p:?} cannot be reached from the lighthouse",
                t.id
            );
        }
    }
}

#[test]
fn the_demo_village_is_thornwick_and_the_demo_field_the_vale() {
    // The screenshots and the layout tests stand in the village with the most people, not on
    // the largest town map (Saltmere, the family's island), and in the largest open land.
    use code2quest::app::{Ctx, demo};
    for (screen, map) in [("village", "thornwick"), ("field", "vale")] {
        let app = demo::screen(Ctx::boot(None).unwrap(), screen);
        assert_eq!(
            app.session.as_ref().unwrap().g.map,
            map,
            "the {screen} screen"
        );
    }
}

#[test]
fn the_coast_leads_from_the_boat_to_its_chests_and_its_way_out() {
    // The hero comes ashore by the boat. From there every chest has a cell beside it the
    // party can stand on, and the path leaves the map at its edge, the one way out.
    let c = content();
    let m = &c.maps["coast"];
    let boats: Vec<_> = (0..m.width)
        .flat_map(|x| (0..m.height).map(move |y| (x, y)))
        .filter(|&(x, y)| c.tile(m.tile_at(x, y).unwrap()).id == "boat_r")
        .collect();
    assert_eq!(
        boats.len(),
        1,
        "one boat on the coast, its east half by the shore"
    );
    let boat = boats[0];
    let all = on_foot(&c, "coast", (boat.0 + 1, boat.1), true);
    for ch in &m.def.chests {
        let (x, y) = ch.at;
        let beside = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
        assert!(
            beside.iter().any(|p| all.contains(p)),
            "{} at {:?}",
            ch.id,
            ch.at
        );
    }
    assert_eq!(
        m.def.chests.len(),
        6,
        "the wreck's crate and three barrels, the spit and the tide pool"
    );
    let edge: Vec<_> = all
        .iter()
        .filter(|&&(x, y)| x == 0 || y == 0 || x == m.width - 1 || y == m.height - 1)
        .collect();
    assert!(!edge.is_empty(), "a way out");
    assert!(
        edge.iter().all(|&&(x, _)| x > m.width / 2),
        "only at the top right: {edge:?}"
    );
}

// --- Reedholm and its lake --------------------------------------------------------------------

/// Reedholm's cells that can be walked on with the lake's patch sets in `on` laid over the
/// map, in the file's order (the last one wins), as the game does.
fn reedholm_open(c: &Content, on: &[&str]) -> BTreeSet<(i32, i32)> {
    let m = &c.maps["reedholm"];
    let mut walk: BTreeMap<(i32, i32), bool> = BTreeMap::new();
    for y in 0..m.height {
        for x in 0..m.width {
            walk.insert((x, y), c.tile(m.tile_at(x, y).unwrap()).walk);
        }
    }
    for set in m
        .def
        .patch_sets
        .iter()
        .filter(|s| on.contains(&s.id.as_str()))
    {
        for (dy, row) in set.grid.lines().enumerate() {
            for (dx, ch) in row.chars().enumerate() {
                if ch == ' ' {
                    continue;
                }
                let tile = &set.legend[&ch.to_string()];
                let at = (set.at.0 + dx as i32, set.at.1 + dy as i32);
                walk.insert(at, c.tile(c.tile_index[tile]).walk);
            }
        }
    }
    walk.into_iter()
        .filter(|&(_, w)| w)
        .map(|(p, _)| p)
        .collect()
}

/// The cells reached on foot from `from` over `open`, never stepping on `stop`.
fn reach(
    open: &BTreeSet<(i32, i32)>,
    from: (i32, i32),
    stop: &BTreeSet<(i32, i32)>,
) -> BTreeSet<(i32, i32)> {
    let mut seen = BTreeSet::from([from]);
    let mut queue = VecDeque::from([from]);
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (x + dx, y + dy);
            if open.contains(&n) && !stop.contains(&n) && seen.insert(n) {
                queue.push_back(n);
            }
        }
    }
    seen
}

fn reedholm_trigger(c: &Content, id: &str) -> BTreeSet<(i32, i32)> {
    let m = &c.maps["reedholm"];
    let t = m.def.triggers.iter().find(|t| t.id == id).expect(id);
    t.at.iter().copied().collect()
}

#[test]
fn reedholm_opens_its_shrine_only_at_the_kings_still_and_at_dusk() {
    let c = content();
    let arrive = c.maps["vale"]
        .def
        .warps
        .iter()
        .find(|w| w.to == "reedholm")
        .expect("the Vale's way to Reedholm")
        .pos;
    let quay = reedholm_trigger(&c, "old_quay");
    let altar = reedholm_trigger(&c, "altar");
    let none = BTreeSet::new();
    // (sets on, the old quay's end reached, the altar reached)
    let cases: [(&[&str], bool, bool, &str); 6] = [
        (
            &["dusk_stones_sunk"],
            false,
            false,
            "the lake at the flood mark, by day",
        ),
        (
            &["dusk_stones", "dusk_stones_sunk"],
            false,
            false,
            "at the flood mark, at dusk",
        ),
        (
            &["lake_one_mark", "dusk_stones", "dusk_stones_sunk"],
            false,
            false,
            "one mark down, at dusk",
        ),
        (
            &["square_flooded", "dusk_stones", "dusk_stones_sunk"],
            false,
            false,
            "a mark up, at dusk",
        ),
        (
            &["lake_kings_still"],
            true,
            false,
            "the King's Still, by day",
        ),
        (
            &["lake_kings_still", "dusk_stones"],
            true,
            true,
            "the King's Still, at dusk",
        ),
    ];
    for (on, to_quay, to_altar, what) in cases {
        let seen = reach(&reedholm_open(&c, on), arrive, &none);
        assert_eq!(
            quay.iter().any(|p| seen.contains(p)),
            to_quay,
            "the old quay: {what}"
        );
        assert_eq!(
            altar.iter().any(|p| seen.contains(p)),
            to_altar,
            "the altar: {what}"
        );
    }
    // The old quay's trigger is the quay's end, and the swim back lands on the quay.
    let still = reedholm_open(&c, &["lake_kings_still"]);
    assert!(quay.iter().all(|p| still.contains(p)));
    for a in all_actions(&c) {
        if let Ok(Action::Warp(m, x, y)) = parse_action(&a)
            && m == "reedholm"
        {
            assert!(still.contains(&(x, y)), "{a} lands in the water");
        }
    }
}

#[test]
fn reedholm_keeps_its_people_in_reach_and_the_princess_in_the_way() {
    let c = content();
    let m = &c.maps["reedholm"];
    let arrive = c.maps["vale"]
        .def
        .warps
        .iter()
        .find(|w| w.to == "reedholm")
        .unwrap()
        .pos;
    let none = BTreeSet::new();
    // Everyone stands where the party can get to them, with the lake high or the square
    // flooded.
    for on in [
        &["dusk_stones_sunk"][..],
        &["square_flooded", "dusk_stones_sunk"],
    ] {
        let seen = reach(&reedholm_open(&c, on), arrive, &none);
        for p in &m.def.npcs {
            let (x, y) = p.at;
            let near = [(x, y), (x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
            assert!(
                near.iter().any(|q| seen.contains(q)),
                "{} at {:?} with {on:?}",
                p.npc,
                p.at
            );
        }
    }
    // The princess meets the party on the way in: every way on from the shore path crosses
    // her trigger, so nobody reaches the square or the keep's pier without meeting her.
    let ring = reedholm_trigger(&c, "ysmay_meets");
    let open = reedholm_open(&c, &["dusk_stones_sunk"]);
    let inside = reach(&open, arrive, &ring);
    let tobb = m.def.npcs.iter().find(|p| p.npc == "tobb").unwrap().at;
    assert!(inside.len() < 100, "{} cells before her", inside.len());
    assert!(!inside.contains(&tobb));
}

/// The cells a patch set covers.
fn reedholm_set_cells(c: &Content, id: &str) -> BTreeSet<(i32, i32)> {
    let set = c.maps["reedholm"]
        .def
        .patch_sets
        .iter()
        .find(|s| s.id == id)
        .expect(id);
    let mut out = BTreeSet::new();
    for (dy, row) in set.grid.lines().enumerate() {
        for (dx, ch) in row.chars().enumerate() {
            if ch != ' ' {
                out.insert((set.at.0 + dx as i32, set.at.1 + dy as i32));
            }
        }
    }
    out
}

#[test]
fn reedholm_stilt_stairs_come_down_on_the_boardwalk() {
    // Every house on piles stands on its door cell, shut while it has no room; the rest of
    // its foot is block over the water. Its stair comes down onto a landing right under the
    // door, one cell wide, and the boardwalk reaches the landing from the side it is drawn
    // for (from the south, the west or the east), all of it on foot from the way in.
    let c = content();
    let m = &c.maps["reedholm"];
    let g = GameState::new(0, zone_party(&c, 9, 1, 0).remove(0), &c);
    let field = Field::enter("reedholm", &g, &c);
    let id = |x: i32, y: i32| c.tile(m.tile_at(x, y).unwrap()).id.as_str();
    let arrive = c.maps["vale"]
        .def
        .warps
        .iter()
        .find(|w| w.to == "reedholm")
        .unwrap()
        .pos;
    let open = reedholm_open(&c, &["dusk_stones_sunk"]);
    let seen = reach(&open, arrive, &BTreeSet::new());
    let mut houses = 0;
    for y in 0..m.height {
        for x in 0..m.width {
            let house = id(x, y);
            let Some(kind) = house.strip_prefix("stilt_house_") else {
                continue;
            };
            houses += 1;
            let w = if kind == "long" { 2 } else { 1 };
            // A door is walked on only when a warp or a trigger is on it, as `lay` has it;
            // otherwise it is shut.
            let room = m.def.warps.iter().any(|w| w.at == (x, y))
                || m.def.triggers.iter().any(|g| g.at.contains(&(x, y)));
            assert_eq!(
                open.contains(&(x, y)),
                room,
                "{house} at ({x},{y}): the door"
            );
            for dy in [-1, 0] {
                for dx in -w..=w {
                    if (dx, dy) != (0, 0) {
                        assert_eq!(id(x + dx, y + dy), "block", "{house} at ({x},{y})");
                    }
                }
            }
            // The piles stand in the water, not on the boardwalk.
            for dx in (-w..=w).filter(|&d| d != 0) {
                let under = field.ground_under(&c, x + dx, y).unwrap();
                assert_eq!(c.tile(under).id, "water", "{house} at ({x},{y})");
            }
            let landing = (x, y + 1);
            let (from, sides) = match id(x, y + 1) {
                "stilt_landing_s" => ((x, y + 2), [(x - 1, y + 1), (x + 1, y + 1)]),
                "stilt_landing_w" => ((x - 1, y + 1), [(x + 1, y + 1), (x, y + 2)]),
                "stilt_landing_e" => ((x + 1, y + 1), [(x - 1, y + 1), (x, y + 2)]),
                other => panic!("{house} at ({x},{y}): {other} under the stair"),
            };
            let walk = id(from.0, from.1);
            assert!(
                ["dock", "boardwalk", "jetty"]
                    .iter()
                    .any(|p| walk.starts_with(p)),
                "{house} at ({x},{y}): the landing is reached from {walk}"
            );
            assert!(seen.contains(&landing) && seen.contains(&from));
            for s in sides {
                assert!(
                    !open.contains(&s),
                    "{house} at ({x},{y}): {s:?} beside the landing"
                );
            }
        }
    }
    assert_eq!(houses, 4);
}

#[test]
fn reedholm_dusk_stones_wind_round_to_the_shrine_steps() {
    // One line of stones from the old quay's end to the foot of the shrine's steps: never
    // more than three in a row, at least two bends, and beside no land on the way, so the
    // shrine's rock is reached only up its steps. The sunk set hides every one of them.
    let c = content();
    let m = &c.maps["reedholm"];
    let stones = reedholm_set_cells(&c, "dusk_stones");
    assert_eq!(stones, reedholm_set_cells(&c, "dusk_stones_sunk"));
    let mut door = None;
    for y in 0..m.height {
        for x in 0..m.width {
            if c.tile(m.tile_at(x, y).unwrap()).id == "lake_shrine" {
                door = Some((x, y));
            }
        }
    }
    let (dx, dy) = door.expect("the shrine");
    let ledge = (dx, dy + 1);
    let quay = *reedholm_trigger(&c, "old_quay").iter().next().unwrap();
    let land = reedholm_open(&c, &["lake_kings_still"]);
    let near = |(x, y): (i32, i32)| [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
    // Walk the line from the quay's end.
    let first = *stones
        .iter()
        .find(|&&s| near(s).contains(&quay))
        .expect("a stone off the quay's end");
    let mut path = vec![first];
    loop {
        let here = *path.last().unwrap();
        let next: Vec<_> = near(here)
            .into_iter()
            .filter(|n| stones.contains(n) && !path.contains(n))
            .collect();
        assert!(next.len() <= 1, "the stones fork at {here:?}");
        match next.first() {
            Some(&n) => path.push(n),
            None => break,
        }
    }
    assert_eq!(path.len(), stones.len(), "one line of stones");
    assert_eq!(
        *path.last().unwrap(),
        (dx, dy + 2),
        "the last stone, under the steps"
    );
    assert!(land.contains(&ledge) && land.contains(&(dx, dy)));
    // Bends and straight runs.
    let (mut run, mut longest, mut bends, mut way) = (2, 2, 0, None);
    for w in path.windows(2) {
        let d = (w[1].0 - w[0].0, w[1].1 - w[0].1);
        if way == Some(d) {
            run += 1;
        } else {
            if way.is_some() {
                bends += 1;
            }
            run = 2;
            way = Some(d);
        }
        longest = longest.max(run);
    }
    assert!(longest <= 3, "{longest} stones in a row");
    assert!(bends >= 2, "{bends} bends");
    // Beside no land, no other stone of the line, and the rock only at the end.
    for (i, &s) in path.iter().enumerate() {
        for n in near(s) {
            let ok = (i == 0 && n == quay)
                || (i + 1 == path.len() && n == ledge)
                || (i > 0 && n == path[i - 1])
                || path.get(i + 1) == Some(&n);
            assert!(
                ok || !(land.contains(&n) || stones.contains(&n)),
                "{s:?} beside {n:?}"
            );
        }
    }
}

/// Reedholm's pen, south of the street: every animal of the town is drawn inside it, and
/// however long they graze, with the party far off or standing in the gate, none of them
/// gets out. The fence and the gate (a path, which neither sheep nor hens walk on) keep them.
#[test]
fn reedholm_animals_stay_in_their_pen() {
    let c = content();
    let g = GameState::new(0, zone_party(&c, 9, 1, 0).remove(0), &c);
    let mut field = Field::enter("reedholm", &g, &c);
    let fence: Vec<(i32, i32)> = (0..field.height)
        .flat_map(|y| (0..field.width).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            field
                .tile(x, y)
                .is_some_and(|t| c.tile(t).id.starts_with("sheep_pen"))
        })
        .collect();
    let (x0, x1) = (
        fence.iter().map(|p| p.0).min().expect("a pen"),
        fence.iter().map(|p| p.0).max().unwrap(),
    );
    let (y0, y1) = (
        fence.iter().map(|p| p.1).min().unwrap(),
        fence.iter().map(|p| p.1).max().unwrap(),
    );
    let inside = |(x, y): (i32, i32)| x0 < x && x < x1 && y0 < y && y < y1;
    assert!(
        (3..=5).contains(&field.animals.len()),
        "{} animals",
        field.animals.len()
    );
    for a in &field.animals {
        assert!(inside(a.start), "{} at {:?}", c.tile(a.tile).id, a.start);
    }
    // The gate is the one gap in the fence, on the top side.
    let gate: Vec<(i32, i32)> = (x0..=x1)
        .map(|x| (x, y0))
        .filter(|p| !fence.contains(p))
        .collect();
    assert_eq!(gate.len(), 1, "{gate:?}");
    let far = (1, 44);
    let mut rng = Rng::new(7);
    let mut moved = 0;
    for frame in 0..20_000 {
        let hero = if frame % 4000 < 2000 { far } else { gate[0] };
        let before: Vec<_> = field.animals.iter().map(|a| (a.x, a.y)).collect();
        field.tick_animals(&mut rng, &[hero], hero, false, &c);
        for (a, b) in field.animals.iter().zip(&before) {
            moved += usize::from((a.x, a.y) != *b);
            assert!(
                inside((a.x, a.y)),
                "{} from {:?} got out to ({},{}) at frame {frame}",
                c.tile(a.tile).id,
                a.start,
                a.x,
                a.y
            );
        }
    }
    assert!(moved > 20, "they graze: {moved} steps");
}

#[test]
fn reedholm_canals_wind() {
    // The west canal (rows 15-26) and the south canal (columns 19-36, rows 27-33). The canal kit
    // chosen for Reedholm has straight canals with a quay, so a bank with a quay may run straight
    // for up to eight cells between bridges, steps down to the water, jetties or moored boats.
    // The old three cells were for round ponds and still hold for any run on a pond's shore.
    // Bridges, jetties, boats and the steps down to the water count as water. The steps count as
    // water here because they end in the canal and break the bank; the bends test below counts
    // them as land, because there only the shape of the canal's sides matters.
    let c = content();
    let m = &c.maps["reedholm"];
    let id = |x: i32, y: i32| c.tile(m.tile_at(x, y).unwrap()).id.as_str();
    let wet = |x: i32, y: i32| {
        let id = id(x, y);
        ["pond", "bridge_h", "bridge_v"].contains(&id)
            || (id.starts_with("canal_")
                && !id.starts_with("canal_quay")
                && !id.starts_with("canal_bollard"))
            || ["bridge_canal_", "dock_canal_", "boat_"]
                .iter()
                .any(|p| id.starts_with(p))
    };
    // A bridge, steps, a jetty or a moored boat on the bank's cell.
    let brk = |x: i32, y: i32| {
        let id = id(x, y);
        ["bridge", "dock", "boat_"]
            .iter()
            .any(|p| id.starts_with(p))
            || id.contains("stairs")
    };
    // Each bank cell: (where the bank is, broken there, on a pond). The runs too long for their
    // shore: three cells on a pond, eight on a quay.
    let too_long = |s: &[(i32, bool, bool)]| {
        let mut out = vec![];
        let (mut run, mut pond) = (0, false);
        for (i, &(v, cut, p)) in s.iter().enumerate() {
            if cut {
                (run, pond) = (0, false);
                continue;
            }
            if run > 0 && s[i - 1].0 == v {
                run += 1;
                pond |= p;
            } else {
                (run, pond) = (1, p);
            }
            let limit = if pond { 3 } else { 8 };
            if run > limit {
                out.push((i, run));
            }
        }
        out
    };
    let (mut west, mut east) = (vec![], vec![]);
    for y in 15..=26 {
        let xs: Vec<i32> = (6..=14).filter(|&x| wet(x, y)).collect();
        let (a, b) = (xs[0], *xs.last().unwrap());
        west.push((a, brk(a, y), id(a, y) == "pond"));
        east.push((b, brk(b, y), id(b, y) == "pond"));
    }
    let (mut north, mut south) = (vec![], vec![]);
    for x in 19..=36 {
        let ys: Vec<i32> = (27..=33).filter(|&y| wet(x, y)).collect();
        let (a, b) = (ys[0], *ys.last().unwrap());
        north.push((a, brk(x, a), id(x, a) == "pond"));
        south.push((b, brk(x, b), id(x, b) == "pond"));
    }
    for (bank, s) in [
        ("west", &west),
        ("east", &east),
        ("north", &north),
        ("south", &south),
    ] {
        let long = too_long(s);
        assert!(
            long.is_empty(),
            "the {bank} bank runs straight: {long:?} in {s:?}"
        );
    }
}

#[test]
fn reedholm_canal_bends_are_wide() {
    // The rule for the canals: a bend turns with an inner radius of two cells or more.
    // Every cut corner of the canal kit (canal_k_<a-d>...) lies in a diagonal run of two or more
    // cuts the same way, unless it is a step in width, where the banks at its two ends run the
    // same way; and no piece has land on two sides at a right angle or on a corner only.
    let c = content();
    let m = &c.maps["reedholm"];
    let id = |x: i32, y: i32| m.tile_at(x, y).map_or("", |t| c.tile(t).id.as_str());
    // The steps down to the water count as land here, as part of the canal's side; the wind test
    // above counts them as water, because there they break a straight bank.
    let wet = |x: i32, y: i32| {
        let id = id(x, y);
        (id.starts_with("canal_")
            && !id.starts_with("canal_quay")
            && !id.starts_with("canal_bollard")
            && !id.starts_with("canal_stairs"))
            || ["bridge_canal_", "dock_canal_", "boat_", "lake_sluice"]
                .iter()
                .any(|p| id.starts_with(p))
            || ["pond", "water"].contains(&id)
    };
    let cut = |x: i32, y: i32| {
        id(x, y)
            .strip_prefix("canal_k_")
            .and_then(|k| k.chars().next())
            .filter(|h| "abcd".contains(*h))
    };
    let mut bad = vec![];
    for y in 0..m.height {
        for x in 0..m.width {
            let i = id(x, y);
            if let Some(rest) = i.strip_prefix("canal_") {
                let (sides, corners) = rest.split_once("_x").unwrap_or((rest, ""));
                let shape = (sides == "o"
                    || (!sides.is_empty() && sides.chars().all(|ch| "nesw".contains(ch))))
                    && corners.chars().all(|ch| "nesw_".contains(ch));
                let right = ["ne", "es", "sw", "nw"]
                    .iter()
                    .any(|p| p.chars().all(|ch| sides.contains(ch)));
                if shape && right {
                    bad.push(format!("({x},{y}) {i}: land on two sides at a right angle"));
                } else if shape && !corners.is_empty() {
                    bad.push(format!("({x},{y}) {i}: land on a corner only"));
                }
            }
            let Some(h) = cut(x, y) else { continue };
            let ends = if "bd".contains(h) {
                [(-1, -1), (1, 1)]
            } else {
                [(1, -1), (-1, 1)]
            };
            let run: usize = 1 + ends
                .iter()
                .map(|&(dx, dy)| {
                    (1..)
                        .take_while(|&k| cut(x + k * dx, y + k * dy) == Some(h))
                        .count()
                })
                .sum::<usize>();
            if run >= 2 {
                continue;
            }
            let way = ends.map(|(dx, dy)| wet(x + dx, y + dy) != wet(x + dx, y));
            if way[0] != way[1] {
                bad.push(format!("({x},{y}) {i}: a single cut where the canal turns"));
            }
        }
    }
    assert!(bad.is_empty(), "the canal bends too tight: {bad:?}");
}

#[test]
fn tobbs_levers_follow_the_kings_ledger() {
    // The ledger: A takes the lake a mark down, B sends it a mark up, C takes it a mark down.
    // For each of the eight ways the sluices can stand, exactly one "Let the water go" is
    // offered, and it gives what the ledger's sums say. Only A and C, with B shut, reach the
    // King's Still (two marks down).
    let c = content();
    let levers = &c.npcs["tobb"].nodes["levers"];
    let holds = |when: &[String], open: &BTreeSet<&str>| {
        when.iter().all(|w| match parse_cond(w).unwrap() {
            Cond::Flag(f) => open.contains(f.as_str()),
            Cond::Not(inner) => match *inner {
                Cond::Flag(f) => !open.contains(f.as_str()),
                other => panic!("{other:?}"),
            },
            other => panic!("{other:?}"),
        })
    };
    let mut still = Vec::new();
    for bits in 0..8 {
        let open: BTreeSet<&str> = [("sluice_a", -1), ("sluice_b", 1), ("sluice_c", -1)]
            .iter()
            .enumerate()
            .filter(|(i, _)| bits & (1 << i) != 0)
            .map(|(_, (f, _))| *f)
            .collect();
        let marks: i32 = [("sluice_a", -1), ("sluice_b", 1), ("sluice_c", -1)]
            .iter()
            .filter(|(f, _)| open.contains(f))
            .map(|(_, d)| d)
            .sum();
        let runs: Vec<&str> = levers
            .choices
            .iter()
            .filter(|ch| ch.go.as_deref().is_some_and(|g| g.starts_with("run_")))
            .filter(|ch| holds(&ch.when, &open))
            .map(|ch| ch.go.as_deref().unwrap())
            .collect();
        let want = match marks {
            0 => "run_held",
            1 => "run_up",
            -1 => "run_one",
            -2 => "run_still",
            m => panic!("{m} marks"),
        };
        assert_eq!(runs, [want], "{open:?}");
        if want == "run_still" {
            still.push(open);
        }
    }
    assert_eq!(still, [BTreeSet::from(["sluice_a", "sluice_c"])]);
    // Each result sets the level it names and clears the others.
    // They come with his words, in the node after the narrator's.
    let acts = |node: &str| -> Vec<String> {
        let nodes = &c.npcs["tobb"].nodes;
        let told = &nodes[node];
        let his = &nodes[told.go.as_ref().unwrap()];
        told.actions.iter().chain(&his.actions).cloned().collect()
    };
    assert!(acts("run_still").contains(&"set:lake_kings_still".to_string()));
    assert!(acts("run_one").contains(&"set:lake_one_mark".to_string()));
    assert!(acts("run_up").contains(&"set:reedholm_square_flooded:1d".to_string()));
    for node in ["run_held", "run_one", "run_up", "run_still"] {
        assert!(
            !acts(node)
                .iter()
                .any(|a| a.starts_with("clear:lake_kings_still"))
        );
    }
}

/// A talk entry with no condition is small talk: a memory, a rumour or a line from the model may
/// follow it. In Thornwick, where a boy goes missing and then nobody knows his sister, none of
/// that may speak out of turn, so everyone there only says what their conditions choose.
#[test]
fn everything_thornwicks_people_say_has_a_condition() {
    let c = content();
    let mut placed: BTreeSet<&str> = BTreeSet::new();
    for m in c.maps.values() {
        if m.def.id == "thornwick" || m.def.place.as_deref() == Some("thornwick") {
            placed.extend(m.def.npcs.iter().map(|p| p.npc.as_str()));
        }
    }
    for id in ["nilo", "mira", "ommelda", "aldren", "grumbolt", "burpina"] {
        assert!(placed.contains(id), "{id} lives in Thornwick");
    }
    // The carter waits by the Drownway, outside the town, and tells the same story.
    placed.insert("waddlo");
    for id in placed {
        for (i, t) in c.npcs[id].talk.iter().enumerate() {
            assert!(!t.when.is_empty(), "{id}: talk entry {i} has no condition");
        }
    }
}

/// Quests set aside with their people, each with the reason.
const PARKED_QUESTS: &[(&str, &str)] = &[(
    "fallen_crate",
    "a quest of the old villagers: its crate is no longer in the Vale and the chapel has no way in",
)];

fn parked(id: &str) -> bool {
    PARKED_CONTENT.iter().any(|(x, _)| *x == id)
}

#[test]
fn quests_and_flags_refer_to_things_that_can_happen() {
    let c = content();
    let actions: Vec<Action> = all_actions(&c)
        .iter()
        .map(|a| parse_action(a).unwrap())
        .collect();
    // Flags that something can set.
    let mut settable: BTreeSet<String> = BTreeSet::new();
    // Enemies that can be fought.
    let mut fightable: BTreeSet<String> = c
        .encounters
        .values()
        .flat_map(|t| t.groups.iter().flat_map(|g| g.enemies.iter().cloned()))
        .collect();
    // Items that can be obtained.
    let mut obtainable: BTreeSet<String> = BTreeSet::new();
    let mut recruitable = BTreeSet::new();
    for a in &actions {
        match a {
            Action::Set(f) | Action::SetFor(f, _) => {
                settable.insert(f.clone());
            }
            Action::Battle {
                enemies, win_flag, ..
            } => {
                fightable.extend(enemies.iter().cloned());
                settable.extend(win_flag.iter().cloned());
            }
            Action::Give(i, _) => {
                obtainable.insert(i.clone());
            }
            Action::Recruit(p) => {
                recruitable.insert(p.clone());
            }
            _ => {}
        }
    }
    for m in c.maps.values() {
        obtainable.extend(m.def.chests.iter().filter_map(|ch| ch.item.clone()));
        if let Some(g) = &m.def.generator {
            obtainable.extend(g.loot.iter().cloned());
            obtainable.extend(g.secret.iter().cloned());
        }
    }
    for s in c.shops.values() {
        obtainable.extend(s.items.iter().cloned());
    }
    for e in c.enemies.values() {
        obtainable.extend(e.drops.iter().map(|d| d.item.clone()));
        obtainable.extend(e.steal.iter().cloned());
    }
    for q in c.quests.values() {
        obtainable.extend(q.reward.items.iter().cloned());
    }

    let mut problems = Vec::new();
    for q in c.quests.values() {
        let started = actions
            .iter()
            .any(|a| matches!(a, Action::QuestStart(x) if x == &q.id))
            || !q.starts_when.is_empty();
        let finished = actions
            .iter()
            .any(|a| matches!(a, Action::QuestDone(x) if x == &q.id));
        if !started || !finished {
            problems.push(format!(
                "quest {} is never {}",
                q.id,
                if started { "finished" } else { "started" }
            ));
        }
        for o in &q.objectives {
            let (kind, id) = o.done.split_once(':').unwrap();
            let ok = match kind {
                "flag" => settable.contains(id) || parked(id),
                "flags" => id.split('|').all(|f| settable.contains(f)),
                "defeat" => fightable.contains(id),
                "item" => obtainable.contains(id),
                "recruit" => recruitable.contains(id),
                "visit" => c.maps.contains_key(id),
                "talk" => c
                    .maps
                    .values()
                    .any(|m| m.def.npcs.iter().any(|p| p.npc == id)),
                _ => false,
            };
            if !ok && !PARKED_QUESTS.iter().any(|(x, _)| *x == q.id) {
                problems.push(format!("quest {}: objective {} can't happen", q.id, o.done));
            }
        }
    }
    // Every flag a condition looks at can be set by something (engine flags excepted).
    fn flags_in(cond: &Cond, out: &mut Vec<String>) {
        match cond {
            Cond::Flag(f) => out.push(f.clone()),
            Cond::Not(inner) => flags_in(inner, out),
            Cond::Any(_, list) => list.iter().for_each(|c| flags_in(c, out)),
            _ => {}
        }
    }
    let mut read = Vec::new();
    for text in all_conditions(&c) {
        flags_in(&parse_cond(&text).unwrap(), &mut read);
    }
    for f in &read {
        if !settable.contains(f)
            && !parked(f)
            && !f.starts_with("secret:")
            && !f.starts_with("trigger:")
        {
            problems.push(format!("flag {f} is checked but never set"));
        }
    }
    // A parked flag comes off the list as soon as something sets it, or nothing reads it.
    for (f, why) in PARKED_CONTENT {
        if settable.contains(*f) {
            problems.push(format!(
                "flag {f} is set now: take it off PARKED_CONTENT ({why})"
            ));
        }
        if !read.iter().any(|r| r == f) {
            problems.push(format!(
                "flag {f} is read by nothing: take it off PARKED_CONTENT"
            ));
        }
    }
    for p in c.companions.keys() {
        if !recruitable.contains(p) {
            problems.push(format!("companion {p} can never join"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

// --- Balance ---------------------------------------------------------------------------------

const CHAPTER_RUNES: [&str; 7] = ["ignis", "aqua", "vita", "ventus", "terra", "lux", "umbra"];

fn make(
    c: &Content,
    id: &str,
    class: &str,
    stats_from: Option<&str>,
    level: u32,
    gear: &[&str],
    seed: u64,
) -> Character {
    let class_def = c.class(class).unwrap();
    let base = match stats_from {
        Some(comp) => c.companions[comp].stats,
        None => class_def.base,
    };
    let mut ch = Character::new(id, id, class_def, "hero", base, c);
    if !gear.is_empty() {
        ch.equipment = Default::default();
        for g in gear {
            let slot: Slot = c.items[*g].slot.unwrap();
            ch.equipment.set(slot, Some(g.to_string()));
        }
    }
    let mut rng = Rng::derive(seed, id);
    ch.gain_xp(c.formulas.xp_for_level(level), c, &mut rng);
    ch.restore(c);
    ch
}

/// A plain, sensible player: revive, heal the hurt, cast the best damage spell, else hit the
/// weakest enemy.
fn choose(b: &Battle, i: usize, c: &Content, inv: &BTreeMap<String, u32>) -> Command {
    let u = &b.units[i];
    let allies = b.side(Side::Party);
    let foes = b.living(Side::Enemy);
    let silenced = u.has(code2quest::content::Status::Silence);
    let usable = |s: &str| {
        let sk = c.skill(s);
        u.mp >= sk.mp && (!silenced || sk.runes.is_empty())
    };
    if let Some(&dead) = allies.iter().find(|a| !b.units[**a].alive()) {
        if let Some(s) = u
            .skills
            .iter()
            .find(|s| c.skill(s).kind == SkillKind::Revive && usable(s))
        {
            return Command::Skill(s.clone(), Aim::One(dead));
        }
        if inv.get("kindling_feather").copied().unwrap_or(0) > 0 {
            return Command::Item("kindling_feather".into(), Aim::One(dead));
        }
    }
    let frac = |a: usize| f64::from(b.units[a].hp) / f64::from(b.units[a].max_hp.max(1));
    let living_allies: Vec<usize> = b.living(Side::Party);
    let hurt = living_allies
        .iter()
        .copied()
        .min_by(|a, z| frac(*a).partial_cmp(&frac(*z)).unwrap());
    if let Some(h) = hurt.filter(|h| frac(*h) < 0.5) {
        let heal = u
            .skills
            .iter()
            .filter(|s| c.skill(s).kind == SkillKind::Heal && usable(s))
            .max_by(|a, z| c.skill(a).power.partial_cmp(&c.skill(z).power).unwrap());
        if let Some(s) = heal {
            let aim = if c.skill(s).target == Target::AllAllies {
                Aim::AllAllies
            } else {
                Aim::One(h)
            };
            return Command::Skill(s.clone(), aim);
        }
        if h == i && frac(i) < 0.35 {
            for item in ["tonic", "herb"] {
                if inv.get(item).copied().unwrap_or(0) > 0 {
                    return Command::Item(item.into(), Aim::One(i));
                }
            }
        }
    }
    // Against a boss, a fighter with a cover skill shields the most fragile caster.
    if foes.iter().any(|f| b.units[*f].boss)
        && let Some(s) = u
            .skills
            .iter()
            .find(|s| c.skill(s).kind == SkillKind::Cover && usable(s))
        && let Some(&soft) = living_allies
            .iter()
            .filter(|a| **a != i && frac(**a) < 0.6)
            .max_by_key(|a| b.units[**a].magic - b.units[**a].defense)
    {
        return Command::Skill(s.clone(), Aim::One(soft));
    }
    let Some(&weakest) = foes.iter().min_by_key(|f| b.units[**f].hp) else {
        return Command::Defend;
    };
    // Best spell by a rough expected damage.
    let mut best: Option<(f64, String, Aim)> = None;
    for s in &u.skills {
        let sk = c.skill(s);
        if sk.kind != SkillKind::Magical || !usable(s) {
            continue;
        }
        for &t in &foes {
            let e = &b.units[t];
            let mut mult = 1.0;
            if let Some(el) = sk.element {
                if e.immune.contains(&el) {
                    mult = 0.0;
                } else if e.resist.contains(&el) {
                    mult = 0.5;
                } else if e.weak.contains(&el) {
                    mult = 1.5;
                }
            }
            let (dmg, aim) = if sk.target == Target::AllEnemies {
                (
                    (sk.power + f64::from(u.magic) * 0.55) * mult * 0.75 * foes.len() as f64,
                    Aim::AllEnemies,
                )
            } else {
                ((sk.power + f64::from(u.magic) * 0.55) * mult, Aim::One(t))
            };
            if best.as_ref().is_none_or(|(d, _, _)| dmg > *d) {
                best = Some((dmg, s.clone(), aim));
            }
        }
    }
    if let Some((dmg, s, aim)) = best
        && dmg > f64::from(u.attack) * 0.5
    {
        return Command::Skill(s, aim);
    }
    Command::Attack(weakest)
}

/// Play a battle to the end with `choose`, spending from `inv`. A battle that runs past 80
/// rounds counts as lost.
fn battle(
    c: &Content,
    runes: &[&str],
    party: &[Character],
    enemies: &[&str],
    inv: &mut BTreeMap<String, u32>,
    seed: u64,
) -> Battle {
    battle_or_flee(c, runes, party, (enemies, None), inv, seed, false)
}

/// What the party carries in these battles, for the creatures that steal it. A new game starts
/// with nothing, and an empty purse is never touched: the thieves would not be tried at all.
const PURSE: u32 = 40;

/// `choose`, by someone who can't use what a boss took from them.
fn choose_left(b: &Battle, i: usize, c: &Content, inv: &BTreeMap<String, u32>) -> Command {
    use code2quest::combat::Cmd;
    let mut seen = b.clone();
    if !b.allowed(i, Cmd::Skills) {
        seen.units[i].skills.clear();
    }
    if !b.allowed(i, Cmd::Fight) {
        seen.units[i].attack = 0; // any spell beats a blow it can't give
    }
    let none = BTreeMap::new();
    let bag = if b.allowed(i, Cmd::Items) { inv } else { &none };
    match choose(&seen, i, c, bag) {
        Command::Attack(_) if !b.allowed(i, Cmd::Fight) => Command::Defend,
        cmd => cmd,
    }
}

/// Like `battle`, and with `flee` the party tries to run once things look bad: someone is
/// down, or the party has less than a third of its HP left. `table` is the one that holds where
/// they fight.
fn battle_or_flee(
    c: &Content,
    runes: &[&str],
    party: &[Character],
    (enemies, table): (&[&str], Option<&EncounterTable>),
    inv: &mut BTreeMap<String, u32>,
    seed: u64,
    flee: bool,
) -> Battle {
    let runes: BTreeSet<String> = runes.iter().map(|s| s.to_string()).collect();
    let units: Vec<Unit> = party
        .iter()
        .map(|p| Unit::from_character(p, c, &runes))
        .collect();
    let defs: Vec<&code2quest::content::EnemyDef> = enemies.iter().map(|e| c.enemy(e)).collect();
    let mut b = Battle::new(units, &defs, Rng::derive(seed, "battle"));
    b.purse = PURSE;
    if let Some(t) = table {
        b.fought_on(t);
    }
    for _ in 0..80 {
        b.steal_commands();
        let mut cmds: Vec<(usize, Command)> = b
            .living(Side::Party)
            .into_iter()
            .map(|i| (i, choose_left(&b, i, c, inv)))
            .collect();
        if flee && in_trouble(&b) {
            cmds[0].1 = Command::Escape;
        }
        b.resolve_round(&cmds, c, inv);
        if b.outcome.is_some() {
            return b;
        }
    }
    b.outcome = Some(Outcome::Lost);
    b
}

fn in_trouble(b: &Battle) -> bool {
    let party = b.side(Side::Party);
    let (hp, max) = party.iter().fold((0, 0), |(h, m), i| {
        (h + b.units[*i].hp.max(0), m + b.units[*i].max_hp)
    });
    party.iter().any(|i| !b.units[*i].alive()) || hp * 3 < max
}

fn fight(
    c: &Content,
    runes: &[&str],
    party: &[Character],
    enemies: &[&str],
    inventory: &BTreeMap<String, u32>,
    seed: u64,
) -> Outcome {
    let mut inv = inventory.clone();
    battle(c, runes, party, enemies, &mut inv, seed)
        .outcome
        .unwrap_or(Outcome::Lost)
}

fn win_rate(
    c: &Content,
    runes: &[&str],
    party: impl Fn(u64) -> Vec<Character>,
    enemies: &[&str],
    inv: &BTreeMap<String, u32>,
    runs: u64,
) -> f64 {
    let wins = (0..runs)
        .filter(|s| fight(c, runes, &party(*s), enemies, inv, *s) == Outcome::Won)
        .count();
    wins as f64 / runs as f64
}

#[test]
fn a_new_hero_of_any_class_beats_a_bramblehog() {
    let c = content();
    let inv: BTreeMap<String, u32> = c.start.items.iter().fold(BTreeMap::new(), |mut m, i| {
        *m.entry(i.clone()).or_insert(0) += 1;
        m
    });
    for class in &c.classes {
        let rate = win_rate(
            &c,
            &CHAPTER_RUNES,
            |s| vec![make(&c, "hero", &class.id, None, 1, &[], s)],
            &["bramblehog"],
            &inv,
            100,
        );
        println!("level 1 {} vs bramblehog: {:.0}%", class.id, rate * 100.0);
        assert!(rate >= 0.9, "{} wins only {:.0}%", class.id, rate * 100.0);
    }
}

/// The runes a hero has on landing: the three Gran taught.
const FIRST_RUNES: [&str; 3] = ["ignis", "aqua", "vita"];

#[test]
fn a_new_hero_of_any_class_beats_each_creature_of_the_fields() {
    let c = content();
    let inv: BTreeMap<String, u32> = c.start.items.iter().fold(BTreeMap::new(), |mut m, i| {
        *m.entry(i.clone()).or_insert(0) += 1;
        m
    });
    for foe in ["squawklepto", "boingoar", "strawjack"] {
        for class in &c.classes {
            let rate = win_rate(
                &c,
                &FIRST_RUNES,
                |s| vec![make(&c, "hero", &class.id, None, 1, &[], s)],
                &[foe],
                &inv,
                100,
            );
            println!("level 1 {} vs {foe}: {:.0}%", class.id, rate * 100.0);
            assert!(
                rate >= 0.9,
                "{} wins only {:.0}% against {foe}",
                class.id,
                rate * 100.0
            );
        }
    }
}

/// A warrior of level 2 in front of `foe`.
fn against(c: &Content, foe: &str, seed: u64) -> Battle {
    let runes = FIRST_RUNES.map(String::from).into();
    let hero = Unit::from_character(&make(c, "hero", "warrior", None, 2, &[], seed), c, &runes);
    Battle::new(vec![hero], &[c.enemy(foe)], Rng::derive(seed, "battle"))
}

/// What the foe says it does in a round where the hero only defends, and the hero's wounds.
fn foes_round(b: &mut Battle, c: &Content) -> (Vec<String>, i32) {
    let hero = b.side(Side::Party)[0];
    b.units[hero].hp = b.units[hero].max_hp;
    let ev = b.resolve_round(&[(hero, Command::Defend)], c, &mut BTreeMap::new());
    let acts = ev.into_iter().filter_map(|e| match e {
        Ev::Act { actor, text, .. } if actor != hero => Some(text),
        _ => None,
    });
    (acts.collect(), b.units[hero].max_hp - b.units[hero].hp)
}

#[test]
fn the_new_creatures_use_each_move_as_often_as_its_weight_says() {
    let c = content();
    for (foe, words, share) in [
        ("crabboot", "braces", 0.25),
        ("snorehay", "snores", 0.4),
        ("toadbrella", "spores", 0.25),
    ] {
        let (mut turns, mut moves) = (0, 0);
        for s in 0..200 {
            let mut b = against(&c, foe, s);
            for _ in 0..10 {
                let (acts, _) = foes_round(&mut b, &c);
                turns += acts.len();
                moves += acts.iter().filter(|t| t.contains(words)).count();
                b.outcome = None;
            }
        }
        let got = moves as f64 / turns as f64;
        println!("{foe} {words}: {got:.3} of {turns} turns, {share} by weight");
        assert!(
            (got - share).abs() < 0.05,
            "{foe} {words}: {got:.3}, not {share}"
        );
    }
}

/// On the road to Reedholm the Stiltwader does more than strike: it wraps itself in its wings
/// and throws mud as often as the weights say. One turn a battle, since it does not wrap itself
/// twice nor throw mud at someone already blind.
#[test]
fn on_the_road_east_a_stiltwader_uses_each_move_as_often_as_its_weight_says() {
    let c = content();
    let turns = 2000;
    let mut said: BTreeMap<&str, u32> = BTreeMap::new();
    for s in 0..turns {
        let mut b = against(&c, "stiltwader", s);
        b.fought_on(&c.encounters["east_road"]);
        let (acts, _) = foes_round(&mut b, &c);
        for words in ["from behind its wings", "wraps itself", "flicks marsh mud"] {
            let n = acts.iter().filter(|t| t.contains(words)).count();
            *said.entry(words).or_insert(0) += n as u32;
        }
    }
    let all = u64::from(said.values().sum::<u32>());
    assert_eq!(all, turns, "one move a turn");
    for (words, share) in [
        ("from behind its wings", 0.6),
        ("wraps itself", 0.2),
        ("flicks marsh mud", 0.2),
    ] {
        let got = f64::from(said[words]) / turns as f64;
        println!("stiltwader {words}: {got:.3}, {share} by weight");
        assert!((got - share).abs() < 0.05, "{words}: {got:.3}, not {share}");
    }
}

/// Only the road east asks it, and only of the Stiltwader. Which enemies draw their moves by
/// weight everywhere is held in src/combat/tests.rs.
#[test]
fn no_other_table_has_moves_drawn_by_weight() {
    let c = content();
    let asks: Vec<(&str, &[String])> = (c.encounters.values())
        .filter(|t| !t.moves_by_weight.is_empty())
        .map(|t| (t.id.as_str(), t.moves_by_weight.as_slice()))
        .collect();
    assert_eq!(asks, [("east_road", &["stiltwader".to_string()][..])]);
}

#[test]
fn a_snoring_haystack_loses_its_turn() {
    for (lang, words) in [
        (Lang::En, "Snorehay snores."),
        (Lang::It, "Snorehay russa."),
    ] {
        snores_through(&content_in(lang), words);
    }
}

fn snores_through(c: &Content, words: &str) {
    let mut snores = 0;
    for s in 0..50 {
        let mut b = against(c, "snorehay", s);
        for _ in 0..5 {
            let (acts, wounds) = foes_round(&mut b, c);
            if acts == [words] {
                snores += 1;
                assert_eq!(wounds, 0, "asleep, it hits nobody");
            }
        }
    }
    assert!(snores > 50, "it snored {snores} times in 250 rounds");
}

#[test]
fn a_hero_of_level_two_beats_each_new_creature_of_the_meadows() {
    let c = content();
    let kit = landing_kit(&c);
    for foe in ["crabboot", "snorehay", "toadbrella"] {
        for class in &c.classes {
            let hero = |s| vec![make(&c, "hero", &class.id, None, 2, &[], s)];
            let rate = win_rate(&c, &FIRST_RUNES, hero, &[foe], &kit, 100);
            println!("level 2 {} vs {foe}: {:.0}%", class.id, rate * 100.0);
            assert!(rate >= 0.9, "{} wins {rate} against {foe}", class.id);
        }
    }
}

#[test]
fn thornwicks_fields_and_the_shore_have_their_own_creatures() {
    let c = content();
    let table = |zone: &str| {
        let z = c.map("vale").def.zones.iter().find(|z| z.id == zone);
        &c.encounters[z.unwrap().encounters.as_ref().unwrap()]
    };
    let foes = |zone: &str| -> BTreeSet<&str> {
        let groups = table(zone).groups.iter();
        groups
            .flat_map(|g| g.enemies.iter().map(String::as_str))
            .collect()
    };
    assert_eq!(
        foes("fields"),
        BTreeSet::from([
            "squawklepto",
            "boingoar",
            "strawjack",
            "snorehay",
            "toadbrella"
        ])
    );
    // Strawjack goes home at dusk; the others are out at any hour, one group each.
    let at_night: Vec<&str> = table("fields")
        .groups
        .iter()
        .filter(|g| g.enemies.iter().all(|e| c.enemy(e).out(true)))
        .flat_map(|g| g.enemies.iter().map(String::as_str))
        .collect();
    assert_eq!(
        at_night,
        ["boingoar", "squawklepto", "snorehay", "toadbrella"]
    );
    assert_eq!(foes("shore"), BTreeSet::from(["squawklepto", "crabboot"]));
    assert_eq!((table("shore").steps, table("fields").steps), (18, 10));
}

/// Once the Keeper is down the beasts round Thornwick come in groups. Nothing else changes.
#[test]
fn after_the_keeper_the_beasts_round_thornwick_come_in_groups() {
    let c = content();
    let t = &c.encounters["thornwick_after"];
    let groups: Vec<(String, f64)> = (t.groups.iter())
        .map(|g| (g.enemies.join(" "), g.weight))
        .collect();
    let want = [
        ("thornwolf copperbeak", 3.0),
        ("boingoar boingoar boingoar boingoar", 2.0),
        ("strawjack strawjack strawjack", 2.0),
        ("snorehay snorehay boingoar", 2.0),
        ("toadbrella toadbrella gloomcap", 2.0),
        ("thornwolf strawjack strawjack", 2.0),
        ("squawklepto squawklepto squawklepto", 1.0),
    ]
    .map(|(g, w)| (g.to_string(), w));
    assert_eq!((t.steps, groups), (14, want.to_vec()));

    let mut g = GameState::new(1, make(&c, "hero", "warrior", None, 5, &[], 1), &c);
    let now = |g: &GameState, map: &str| -> Vec<(String, Option<String>)> {
        (c.map(map).def.zones.iter())
            .map(|z| (z.id.clone(), g.zone_table(z, &c).map(|t| t.id.clone())))
            .collect()
    };
    let before: Vec<_> = c.maps.keys().map(|m| (m, now(&g, m))).collect();
    g.flags.insert("keeper_down".into());
    let mut changed = Vec::new();
    for (map, zones) in before {
        for (was, is) in zones.into_iter().zip(now(&g, map)) {
            if was != is {
                assert_eq!(is.1.as_deref(), Some("thornwick_after"));
                changed.push((map.as_str(), is.0));
            }
        }
    }
    let changed: Vec<_> = changed.iter().map(|(m, z)| (*m, z.as_str())).collect();
    assert_eq!(changed, [("vale", "fields"), ("vale", "shore")]);

    // By night strawjack stays in, and there is still something to meet.
    g.map = "vale".into();
    (g.x, g.y) = plain_cell(&c, &g, "thornwick_after");
    let field = Field::enter("vale", &g, &c);
    for (hour, straw) in [(12, true), (23, false)] {
        g.time.advance_to_hour(hour);
        let mut met = BTreeSet::new();
        for _ in 0..20_000 {
            g.steps += 1;
            met.extend(field.roll_encounter(&mut g, &c).into_iter().flatten());
        }
        assert_eq!(met.contains("strawjack"), straw, "at {hour}:00: {met:?}");
        for e in [
            "thornwolf",
            "boingoar",
            "snorehay",
            "toadbrella",
            "squawklepto",
        ] {
            assert!(met.contains(e), "{e} at {hour}:00: {met:?}");
        }
    }
}

/// A cell of the Vale where `table` holds as the story stands in `g`, on ground that neither
/// helps nor slows the monsters.
fn plain_cell(c: &Content, g: &GameState, table: &str) -> (i32, i32) {
    let field = Field::enter("vale", g, c);
    (0..field.height)
        .flat_map(|y| (0..field.width).map(move |x| (x, y)))
        .find(|&(x, y)| {
            field.walkable(x, y, c, g)
                && field.table(c, g, (x, y)).is_some_and(|t| t.id == table)
                && (field.tile(x, y)).is_some_and(|t| c.tile(t).encounter == 1.0)
        })
        .unwrap_or_else(|| panic!("no plain ground with {table}"))
}

/// Twenty thousand steps on the plain ground of every zone: the battles come as often as its
/// table says, and never one right after another.
#[test]
fn battles_come_as_often_as_the_tables_say() {
    let c = content();
    let hero = make(&c, "hero", "warrior", None, 5, &[], 1);
    let mut met = BTreeSet::new();
    // Before the Keeper and after it, when some zones change table.
    for (id, down) in c.maps.keys().flat_map(|id| [(id, false), (id, true)]) {
        let mut g = GameState::new(1, hero.clone(), &c);
        g.map = id.clone();
        if down {
            g.flags.insert("keeper_down".into());
        }
        let field = Field::enter(id, &g, &c);
        // One cell for each table, where the ground neither helps nor slows the monsters.
        let mut cells: BTreeMap<&str, (i32, i32)> = BTreeMap::new();
        for y in 0..field.height {
            for x in 0..field.width {
                let plain = field.walkable(x, y, &c, &g)
                    && field.tile(x, y).is_some_and(|t| c.tile(t).encounter == 1.0);
                if let (true, Some(t)) = (plain, field.table(&c, &g, (x, y))) {
                    cells.entry(t.id.as_str()).or_insert((x, y));
                }
            }
        }
        for (table, at) in cells {
            if !met.insert(table) {
                continue;
            }
            (g.x, g.y) = at;
            g.encounter_meter = 0.0;
            let steps = f64::from(c.encounters[table].steps);
            let (mut battles, mut since, mut closest) = (0, 0, u32::MAX);
            for _ in 0..20_000 {
                g.steps += 1;
                since += 1;
                if field.roll_encounter(&mut g, &c).is_some() {
                    battles += 1;
                    closest = closest.min(since);
                    since = 0;
                }
            }
            let mean = 20_000.0 / f64::from(battles);
            println!("{table} ({id}): {mean:.1} steps for {steps}, never under {closest}");
            assert!(
                (mean / steps - 1.0).abs() <= 0.15,
                "{table}: {mean:.1} for {steps}"
            );
            assert!(
                closest >= 3,
                "{table}: a battle {closest} steps after another"
            );
        }
    }
    for t in [
        "thornwick_shore",
        "thornwick_fields",
        "thornwick_after",
        "vale",
        "east_road",
    ] {
        assert!(met.contains(t), "{t} is walked");
    }
}

/// The road from the bridge to Reedholm keeps to its own monsters, those of a party that has
/// just finished the first chapter. The rams of the pastures stay off it.
#[test]
fn the_road_to_reedholm_stays_out_of_the_pastures() {
    let c = content();
    let mut g = GameState::new(1, make(&c, "hero", "warrior", None, 5, &[], 1), &c);
    // The lagoon covers the road until the Keeper is down.
    g.flags.insert("keeper_down".into());
    let field = Field::enter("vale", &g, &c);
    let table = |x, y| field.table(&c, &g, (x, y)).map(|t| t.id.as_str());
    let (from, to) = ((184, 96), (219, 67));
    for (x, y) in by_road(&field, &g, &c, from, to) {
        assert_eq!(table(x, y), Some("east_road"), "({x},{y}) on the way");
    }
    // And every stretch of it, not only the cells of the best way.
    let mut road = 0;
    for y in 60..=104 {
        for x in 184..=240 {
            if field.tile(x, y).is_some_and(|t| c.tile(t).id == "path") {
                road += 1;
                assert_eq!(table(x, y), Some("east_road"), "({x},{y}) of the road");
            }
        }
    }
    assert!(road > 100, "{road} cells of road");
    assert_eq!(
        table(188, 80),
        Some("vale_pasture"),
        "the meadows keep their rams"
    );
}

#[test]
fn the_grottos_creatures_are_fair_for_two_at_level_four() {
    // The hero and one companion, a thief with the class's own numbers.
    let c = content();
    let kit = BTreeMap::from([("herb".to_string(), 5)]);
    let knife = ["copper_dagger", "leather_jerkin"];
    for (foes, _) in zone_groups(&c, "grotto") {
        for class in &c.classes {
            let party = |s: u64| {
                vec![
                    make(&c, "hero", &class.id, None, 4, &[], s),
                    make(&c, "friend", "thief", None, 4, &knife, s),
                ]
            };
            let rate = win_rate(&c, &FIRST_RUNES, party, &foes, &kit, 100);
            println!("level 4 {} vs {foes:?}: {:.0}%", class.id, rate * 100.0);
            assert!(
                rate >= 0.9,
                "{} wins only {:.0}% against {foes:?}",
                class.id,
                rate * 100.0
            );
        }
    }
}

/// The blue bird of the fields does take coins: the tests of its balance would pass just as
/// well if it never did.
#[test]
fn the_blue_bird_snatches_coins() {
    let c = content();
    let class = &c.classes[0].id;
    let robbed = (0..100)
        .filter(|&s| {
            let party = [make(&c, "hero", class, None, 1, &[], s)];
            let mut inv = BTreeMap::new();
            let b = battle(&c, &FIRST_RUNES, &party, &["squawklepto"], &mut inv, s);
            b.units.iter().any(|u| u.pocket > 0) || b.purse < PURSE
        })
        .count();
    println!("robbed in {robbed} battles of 100");
    assert!(robbed > 0, "it never steals");
}

#[test]
fn howlgrima_can_be_beaten_alone_at_level_three_with_herbs() {
    let c = content();
    let inv = BTreeMap::from([("herb".to_string(), 5)]);
    let mut sum = 0.0;
    for class in &c.classes {
        let rate = win_rate(
            &c,
            &FIRST_RUNES,
            |s| vec![make(&c, "hero", &class.id, None, 3, &[], s)],
            &["howlgrima", "wolfetti", "wolfetti"],
            &inv,
            100,
        );
        println!("level 3 {} vs Howlgrima: {:.0}%", class.id, rate * 100.0);
        assert!(rate >= 0.5, "{} wins only {:.0}%", class.id, rate * 100.0);
        sum += rate;
    }
    let mean = sum / c.classes.len() as f64;
    assert!(mean <= 0.95, "too easy: {:.0}% on average", mean * 100.0);
}

#[test]
fn the_keeper_is_beatable_by_two_and_hard_without_items() {
    // The hero and one companion, a thief with the class's own numbers.
    let c = content();
    let kit = BTreeMap::from([("tonic".to_string(), 2), ("herb".to_string(), 5)]);
    let (mut with, mut without) = (0.0, 0.0);
    for class in &c.classes {
        let rate = |inv: &BTreeMap<String, u32>| {
            let party = |s: u64| {
                let knife = ["copper_dagger", "leather_jerkin"];
                vec![
                    make(&c, "hero", &class.id, None, 5, &[], s),
                    make(&c, "friend", "thief", None, 5, &knife, s),
                ]
            };
            win_rate(&c, &FIRST_RUNES, party, &["keeper"], inv, 100)
        };
        let (a, b) = (rate(&kit), rate(&BTreeMap::new()));
        println!(
            "level 5 {} and a thief vs the Keeper: {:.0}%, without items {:.0}%",
            class.id,
            a * 100.0,
            b * 100.0
        );
        assert!(a >= 0.5, "{} wins only {:.0}%", class.id, a * 100.0);
        with += a;
        without += b;
    }
    let n = c.classes.len() as f64;
    let (with, without) = (with / n, without / n);
    assert!(with <= 0.95, "too easy: {:.0}% on average", with * 100.0);
    assert!(
        without <= 0.5,
        "too easy without items: {:.0}% on average",
        without * 100.0
    );
}

#[test]
fn the_keeper_changes_form_and_never_seals_the_runes() {
    let c = content();
    let k = c.enemy("keeper");
    assert!(k.boss);
    assert!(k.steals_commands, "it takes a command every round");
    assert_eq!(k.phases.len(), 1);
    let p = &k.phases[0];
    assert_eq!((p.below, p.actions_per_round), (0.4, 2));
    assert!(p.attack.unwrap() < k.attack, "twice a round, but weaker");
    for a in k.actions.iter().chain(&p.actions) {
        let sealing = c
            .skills
            .get(&a.skill)
            .and_then(|s| s.status.as_ref())
            .is_some_and(|s| s.status == code2quest::content::Status::Silence);
        assert!(!sealing, "{} would leave nothing to do", a.skill);
    }
}

#[test]
fn the_archive_warden_is_a_fair_fight_at_level_nine() {
    let c = content();
    let party = |s: u64| {
        vec![
            make(
                &c,
                "oswin",
                "warrior",
                Some("oswin"),
                9,
                &["bronze_sword", "chain_shirt", "iron_helm", "wooden_buckler"],
                s,
            ),
            make(
                &c,
                "maelis",
                "priest",
                Some("maelis"),
                9,
                &["oak_mace", "quilted_robe", "wool_hood"],
                s,
            ),
            make(
                &c,
                "ilka",
                "thief",
                Some("ilka"),
                9,
                &["stingblade", "leather_jerkin", "leather_cap"],
                s,
            ),
            make(
                &c,
                "corvin",
                "mage",
                Some("corvin"),
                9,
                &["scholar_staff", "quilted_robe", "wool_hood"],
                s,
            ),
        ]
    };
    let inv = BTreeMap::from([
        ("tonic".to_string(), 5),
        ("herb".to_string(), 5),
        ("kindling_feather".to_string(), 1),
    ]);
    let rate = win_rate(&c, &CHAPTER_RUNES, party, &["archive_warden"], &inv, 60);
    println!("level 9 party vs Archive Warden: {:.0}%", rate * 100.0);
    assert!(
        (0.5..=0.95).contains(&rate),
        "warden win rate {:.0}%",
        rate * 100.0
    );
}

#[test]
fn the_pot_king_is_beatable_with_three() {
    let c = content();
    let party = |s: u64| {
        vec![
            make(
                &c,
                "hero",
                "warrior",
                None,
                6,
                &[
                    "bronze_sword",
                    "leather_jerkin",
                    "leather_cap",
                    "wooden_buckler",
                ],
                s,
            ),
            make(
                &c,
                "oswin",
                "warrior",
                Some("oswin"),
                6,
                &[
                    "militia_blade",
                    "leather_jerkin",
                    "leather_cap",
                    "wooden_buckler",
                ],
                s,
            ),
            make(
                &c,
                "ilka",
                "thief",
                Some("ilka"),
                5,
                &["copper_dagger", "leather_jerkin", "wool_hood"],
                s,
            ),
        ]
    };
    let inv = BTreeMap::from([("tonic".to_string(), 2), ("herb".to_string(), 6)]);
    let rate = win_rate(
        &c,
        &["ignis", "aqua", "vita", "ventus", "terra"],
        party,
        &["mudscrap_king", "mudscrap", "mudscrap"],
        &inv,
        60,
    );
    println!("level 5-6 trio vs Pot-King: {:.0}%", rate * 100.0);
    assert!(
        (0.5..=0.98).contains(&rate),
        "pot-king win rate {:.0}%",
        rate * 100.0
    );
}

#[test]
fn a_new_hero_survives_a_pair_with_starting_herbs() {
    let c = content();
    let inv: BTreeMap<String, u32> = c.start.items.iter().fold(BTreeMap::new(), |mut m, i| {
        *m.entry(i.clone()).or_insert(0) += 1;
        m
    });
    for class in &c.classes {
        let rate = win_rate(
            &c,
            &CHAPTER_RUNES,
            |s| vec![make(&c, "hero", &class.id, None, 1, &[], s)],
            &["bramblehog", "gnawer"],
            &inv,
            100,
        );
        println!(
            "level 1 {} vs bramblehog + gnawer: {:.0}%",
            class.id,
            rate * 100.0
        );
        assert!(rate >= 0.6, "{} wins only {:.0}%", class.id, rate * 100.0);
    }
}

#[test]
fn the_rootmother_is_hard_but_possible_after_the_chapter() {
    let c = content();
    let party = |s: u64| {
        vec![
            make(
                &c,
                "oswin",
                "warrior",
                Some("oswin"),
                12,
                &["militia_saber", "scale_mail", "iron_helm", "iron_shield"],
                s,
            ),
            make(
                &c,
                "maelis",
                "priest",
                Some("maelis"),
                12,
                &["flanged_mace", "lantern_robe", "wool_hood"],
                s,
            ),
            make(
                &c,
                "ilka",
                "thief",
                Some("ilka"),
                12,
                &["stingblade", "studded_leather", "feathered_cap"],
                s,
            ),
            make(
                &c,
                "corvin",
                "mage",
                Some("corvin"),
                12,
                &["rune_rod", "quilted_robe", "wool_hood"],
                s,
            ),
        ]
    };
    let inv = BTreeMap::from([
        ("tonic".to_string(), 6),
        ("lantern_dew".to_string(), 2),
        ("kindling_feather".to_string(), 2),
    ]);
    let after: Vec<&str> = CHAPTER_RUNES.iter().copied().chain(["fortis"]).collect();
    let rate = win_rate(&c, &after, party, &["rootmother"], &inv, 60);
    println!("level 12 party vs Rootmother: {:.0}%", rate * 100.0);
    assert!(
        (0.3..=0.95).contains(&rate),
        "rootmother win rate {:.0}%",
        rate * 100.0
    );
}

/// One way to close a quest in dialogue: who, behind which conditions, through which nodes.
struct Ending {
    npc: String,
    when: Vec<String>,
    nodes: BTreeSet<String>,
    closing: String,
}

/// Every action a dialogue node can run, its own and its choices'.
fn node_actions(n: &code2quest::content::Node) -> impl Iterator<Item = Action> + '_ {
    n.actions
        .iter()
        .chain(n.choices.iter().flat_map(|ch| ch.actions.iter()))
        .filter_map(|a| parse_action(a).ok())
}

/// A quest that can be closed in more than one place (the player picks who to give the thing
/// to) must close exactly once: every way in needs the quest to be active, the ways must rule
/// each other out, and the rewards are paid only by the node that closes the quest.
#[test]
fn quests_with_several_endings_close_once() {
    let c = content();
    // The nodes reachable from a talk entry through `go` and choices.
    let reachable = |npc: &code2quest::content::NpcDef, start: &str| {
        let mut seen = BTreeSet::from([start.to_string()]);
        let mut queue = VecDeque::from([start.to_string()]);
        while let Some(id) = queue.pop_front() {
            let Some(n) = npc.nodes.get(&id) else {
                continue;
            };
            let next =
                n.go.iter()
                    .chain(n.choices.iter().filter_map(|ch| ch.go.as_ref()));
            for g in next {
                if seen.insert(g.clone()) {
                    queue.push_back(g.clone());
                }
            }
        }
        seen
    };
    let closes = |n: &code2quest::content::Node, q: &str| {
        node_actions(n).any(|a| matches!(a, Action::QuestDone(ref x) if x == q))
    };
    let mut endings: BTreeMap<String, Vec<Ending>> = BTreeMap::new();
    for (npc_id, npc) in &c.npcs {
        for entry in &npc.talk {
            let nodes = reachable(npc, &entry.node);
            for id in &nodes {
                for a in node_actions(&npc.nodes[id]) {
                    if let Action::QuestDone(q) = a {
                        endings.entry(q).or_default().push(Ending {
                            npc: npc_id.clone(),
                            when: entry.when.clone(),
                            nodes: nodes.clone(),
                            closing: id.clone(),
                        });
                    }
                }
            }
        }
    }
    let mut problems = Vec::new();
    for (q, ways) in &endings {
        let distinct: BTreeSet<(&String, &String)> =
            ways.iter().map(|e| (&e.npc, &e.closing)).collect();
        if distinct.len() < 2 {
            continue;
        }
        // Open means not closed yet: taken on, or not even offered, when an ending can take
        // the quest on and close it in one talk (the crate brought back before Pell asks).
        let active = format!("quest:{q}=active");
        let available = format!("quest:{q}=available");
        for e in ways {
            if !e.when.contains(&active) && !e.when.contains(&available) {
                problems.push(format!(
                    "{q}: {}/{} can be reached without {active} or {available}",
                    e.npc, e.closing
                ));
            }
            // Gold and items are paid only where the quest closes, so only once.
            for id in &e.nodes {
                let n = &c.npcs[&e.npc].nodes[id];
                let pays = node_actions(n).any(|a| matches!(a, Action::Gold(_) | Action::Give(..)));
                if pays && !closes(n, q) {
                    problems.push(format!("{q}: {}/{id} pays before the quest closes", e.npc));
                }
            }
        }
        // Every pair of ways into different endings must contradict each other on some
        // condition, so that after one choice the other way is shut.
        for (i, a) in ways.iter().enumerate() {
            for b in &ways[i + 1..] {
                if (&a.npc, &a.closing) == (&b.npc, &b.closing) {
                    continue;
                }
                // A quest is in one state at a time, so two states of it exclude each other.
                fn state(x: &str) -> Option<(&str, &str)> {
                    x.split_once('=').filter(|(k, _)| k.starts_with("quest:"))
                }
                let excludes = a.when.iter().any(|x| {
                    b.when.contains(&format!("!{x}"))
                        || state(x).is_some_and(|(k, v)| {
                            b.when
                                .iter()
                                .any(|y| state(y).is_some_and(|(k2, v2)| k == k2 && v != v2))
                        })
                        || x.strip_prefix('!')
                            .is_some_and(|y| b.when.iter().any(|z| z == y))
                });
                if !excludes {
                    problems.push(format!(
                        "{q}: {}/{} and {}/{} can both be reached",
                        a.npc, a.closing, b.npc, b.closing
                    ));
                }
            }
        }
        // The quest's own reward must not pay gold or items on top of the endings.
        let r = &c.quests[q].reward;
        if r.gold > 0 || !r.items.is_empty() {
            problems.push(format!(
                "{q}: pays gold or items in the quest and in the endings"
            ));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn the_story_starts_at_eight_on_the_first_day_of_bloom() {
    // The barley is up and the harvest is ahead (Oswin, Dunstan, Tamsin's song), so the
    // calendar opens in Summer, not Spring. The anniversary starts at eight in the morning.
    let t = GameTime(content().start.minute as u64);
    assert_eq!(t.season(), "Summer");
    assert_eq!((t.day() - 1) % 28 + 1, 1, "first day of the season");
    assert_eq!((t.hour(), t.minute()), (8, 0), "eight in the morning");
}

/// A new game has no coins until the hero meets money in Thornwick: none to start with, none
/// in the chests of the island, its lighthouse, the boathouse or the beach of the landing, and
/// nobody on the island hands any over.
#[test]
fn there_are_no_coins_until_the_mainland() {
    let c = content();
    assert_eq!(c.start.gold, 0, "a new game starts with no coins");
    for map in [
        "saltmere",
        "lighthouse",
        "lighthouse_upstairs",
        "lighthouse_parents",
        "lighthouse_gran",
        "lighthouse_attic",
        "boathouse",
        "coast",
    ] {
        for chest in &c.map(map).def.chests {
            assert_eq!(chest.gold, 0, "{map}: {} has coins", chest.id);
        }
    }
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    for file in [
        "scenes/prologue.toml",
        "scenes/island.toml",
        "npcs/saltmere.toml",
    ] {
        let text = std::fs::read_to_string(data.join(file)).unwrap();
        assert!(!text.contains("\"gold:"), "{file} hands over coins");
    }
}

/// Before the hero comes down to the kitchen the morning after (`saw_family`), nothing on the
/// island shows or says that the family is dead. The picture of that morning belongs to the
/// discovery alone, which starts as the hero comes off the stairs; the three lie on the floor
/// from the night on, and what they "say" lying there is never reached while they are up and
/// about.
#[test]
fn nothing_tells_of_the_family_before_the_kitchen() {
    let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let files = |dir: &str| -> Vec<toml::Table> {
        let mut out = Vec::new();
        for e in std::fs::read_dir(data.join(dir)).unwrap() {
            let p = e.unwrap().path();
            if p.extension().is_some_and(|x| x == "toml") {
                out.push(toml::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap());
            }
        }
        out
    };
    let list = |t: &toml::Table, key: &str| -> Vec<toml::Table> {
        t.get(key)
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_table().cloned()).collect())
            .unwrap_or_default()
    };
    let when = |t: &toml::Table| -> Vec<String> {
        t.get("when")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let has = |w: &[String], c: &str| w.iter().any(|x| x == c);

    // The morning's picture: only in the discovery.
    let mut pictured = BTreeSet::new();
    for (dir, key) in [("scenes", "scene"), ("npcs", "npc")] {
        for f in files(dir) {
            for item in list(&f, key) {
                let id = item["id"].as_str().unwrap().to_string();
                let nodes = item.get("nodes").and_then(|n| n.as_table());
                for node in nodes.into_iter().flat_map(|t| t.values()) {
                    if node.get("frame").and_then(|v| v.as_str()) == Some("st9_morning") {
                        pictured.insert(id.clone());
                    }
                }
            }
        }
    }
    assert_eq!(pictured, BTreeSet::from(["discovery".to_string()]));
    // The discovery itself plays only the morning after, and only once the hero is downstairs.
    let mut discovery = 0;
    for f in files("maps") {
        for t in list(&f, "triggers") {
            if t.get("scene").and_then(|v| v.as_str()) == Some("discovery") {
                let w = when(&t);
                assert!(
                    has(&w, "flag:massacre") && has(&w, "!flag:saw_family"),
                    "{w:?}"
                );
                let arrive = t.get("on_arrive").and_then(|v| v.as_bool());
                assert_eq!(arrive, Some(true), "before the kitchen is seen");
                discovery += 1;
            }
        }
    }
    assert_eq!(discovery, 1, "one way into the discovery");

    // The three on the maps: up and about until bedtime, lying on the floor the morning after.
    let family = ["gran", "mother", "father"];
    let mut lying = BTreeSet::new();
    for f in files("maps") {
        for n in list(&f, "npcs") {
            let npc = n.get("npc").and_then(|v| v.as_str()).unwrap_or("");
            if !family.contains(&npc) {
                continue;
            }
            let w = when(&n);
            if n.get("pose").and_then(|v| v.as_str()) == Some("fallen") {
                assert!(has(&w, "flag:massacre"), "{npc} lies there early: {w:?}");
                lying.insert(npc.to_string());
            } else {
                assert!(
                    has(&w, "!flag:bedtime") || has(&w, "!flag:massacre"),
                    "{npc} up and about the morning after: {w:?}"
                );
            }
        }
    }
    assert_eq!(lying.len(), 3, "{lying:?}");

    // What they "say" lying there is never what they say while up: every way to those nodes
    // needs the morning after, which the standing three never see.
    for f in files("npcs") {
        for npc in list(&f, "npc") {
            let id = npc["id"].as_str().unwrap();
            if !family.contains(&id) {
                continue;
            }
            let own = format!("flag:{id}_fallen");
            for entry in npc
                .get("talk")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
            {
                let e = entry.as_table().unwrap();
                let node = e["node"].as_str().unwrap();
                if ["fallen", "fallen_again"].contains(&node) {
                    let w = when(e);
                    assert!(
                        w.iter().any(|c| c == "flag:massacre" || *c == own),
                        "{id}.{node}: {w:?}"
                    );
                }
            }
        }
    }
}

/// A sensible party for a zone of the open Vale: who has joined by then, at that level, with
/// the gear the shops sell by then.
fn zone_party(c: &Content, level: u32, size: usize, s: u64) -> Vec<Character> {
    geared_party(c, level, level, size, s)
}

/// Like `zone_party`, with the gear a party would wear at level `gear`.
fn geared_party(c: &Content, level: u32, gear: u32, size: usize, s: u64) -> Vec<Character> {
    let (hero, oswin, ilka, maelis): (&[&str], &[&str], &[&str], &[&str]) = if gear < 6 {
        (
            &["bronze_sword", "leather_jerkin", "leather_cap"],
            &["militia_blade", "leather_jerkin", "leather_cap"],
            &["copper_dagger", "leather_jerkin", "wool_hood"],
            &["oak_mace", "quilted_robe", "wool_hood"],
        )
    } else if gear < 10 {
        (
            &["bronze_sword", "chain_shirt", "iron_helm", "wooden_buckler"],
            &[
                "militia_saber",
                "chain_shirt",
                "iron_helm",
                "wooden_buckler",
            ],
            &["stingblade", "leather_jerkin", "leather_cap"],
            &["oak_mace", "quilted_robe", "wool_hood"],
        )
    } else {
        (
            &["militia_saber", "scale_mail", "iron_helm", "iron_shield"],
            &["militia_saber", "scale_mail", "iron_helm", "iron_shield"],
            &["stingblade", "studded_leather", "feathered_cap"],
            &["flanged_mace", "lantern_robe", "wool_hood"],
        )
    };
    let all = [
        make(c, "hero", "warrior", None, level, hero, s),
        make(c, "oswin", "warrior", Some("oswin"), level, oswin, s),
        make(c, "ilka", "thief", Some("ilka"), level, ilka, s),
        make(c, "maelis", "priest", Some("maelis"), level, maelis, s),
    ];
    all.into_iter().take(size).collect()
}

#[test]
fn every_open_vale_zone_is_fair_at_its_lowest_level() {
    let c = content();
    let inv = crossing_kit();
    for (table, level, size) in VALE_ZONES {
        for (foes, _) in zone_groups(&c, table) {
            for (l, at_least) in [(level, 0.9), (level + 1, 0.9)] {
                let rate = win_rate(
                    &c,
                    &CHAPTER_RUNES,
                    |s| zone_party(&c, l, size, s),
                    &foes,
                    &inv,
                    60,
                );
                assert!(
                    rate >= at_least,
                    "{table}: {foes:?} at level {l} won only {:.0}%",
                    rate * 100.0
                );
            }
            // Nobody should be knocked out before the party can act, most of the time.
            let falls = (0..60u64)
                .filter(|s| {
                    falls_in_the_first_round(&c, &zone_party(&c, level, size, *s), &foes, *s)
                })
                .count();
            assert!(
                falls <= 9,
                "{table}: {foes:?} knocks someone out in the first round {falls} times in 60"
            );
        }
    }
    // Going too far too soon should hurt: a party from an earlier zone loses to the new kind.
    // The rams are measured against the marsh party; the ruins party is only one level short,
    // and the crossing test covers that.
    let too_soon: [(&[&str], u32, usize); 3] = [
        (&["burrowtusk", "burrowtusk"], 1, 1),
        (&["stiltwader", "stiltwader"], 3, 2),
        (&["crag_ram", "crag_ram"], 5, 3),
    ];
    for (foes, level, size) in too_soon {
        let rate = win_rate(
            &c,
            &CHAPTER_RUNES,
            |s| zone_party(&c, level, size, s),
            foes,
            &inv,
            40,
        );
        println!(
            "too soon: level {level} x{size} vs {foes:?}: {:.0}%",
            rate * 100.0
        );
        assert!(
            rate <= 0.6,
            "{foes:?} too easy at level {level}: {:.0}%",
            rate * 100.0
        );
    }
}

#[test]
fn old_greymane_is_a_real_fight_on_the_high_pasture() {
    let c = content();
    let inv = BTreeMap::from([("tonic".to_string(), 4), ("herb".to_string(), 6)]);
    let rate = win_rate(
        &c,
        &CHAPTER_RUNES,
        |s| zone_party(&c, 10, 4, s),
        &["greymane"],
        &inv,
        60,
    );
    println!("level 10 four vs Old Greymane: {:.0}%", rate * 100.0);
    assert!(
        (0.35..=0.9).contains(&rate),
        "greymane win rate {:.0}%",
        rate * 100.0
    );
}

/// The zones of the open Vale: encounter table, lowest level of the zone, party size by then.
const VALE_ZONES: [(&str, u32, usize); 6] = [
    ("vale_hills", 3, 2),
    ("vale_heath", 4, 2),
    ("vale_marsh", 5, 3),
    ("vale_ruins", 6, 4),
    ("vale_pasture", 8, 4),
    ("vale_hollow_road", 10, 4),
];

/// The groups of a table that a crossing meets: everything but the named pack leader.
fn zone_groups<'a>(c: &'a Content, table: &str) -> Vec<(Vec<&'a str>, f64)> {
    c.encounters[table]
        .groups
        .iter()
        .filter(|g| !g.enemies.iter().any(|e| e == "greymane"))
        .map(|g| (g.enemies.iter().map(String::as_str).collect(), g.weight))
        .collect()
}

/// Does anyone in the party fall in the first round?
fn falls_in_the_first_round(c: &Content, party: &[Character], foes: &[&str], seed: u64) -> bool {
    let runes: BTreeSet<String> = CHAPTER_RUNES.iter().map(|s| s.to_string()).collect();
    let units: Vec<Unit> = party
        .iter()
        .map(|p| Unit::from_character(p, c, &runes))
        .collect();
    let defs: Vec<&code2quest::content::EnemyDef> = foes.iter().map(|e| c.enemy(e)).collect();
    let mut b = Battle::new(units, &defs, Rng::derive(seed, "battle"));
    let mut inv = BTreeMap::new();
    let cmds: Vec<(usize, Command)> = b
        .living(Side::Party)
        .into_iter()
        .map(|i| (i, choose(&b, i, c, &inv)))
        .collect();
    b.resolve_round(&cmds, c, &mut inv);
    b.side(Side::Party).iter().any(|i| !b.units[*i].alive())
}

/// The kit a party carries out of town into a zone with no inn.
fn crossing_kit() -> BTreeMap<String, u32> {
    BTreeMap::from([("herb".to_string(), 6), ("tonic".to_string(), 2)])
}

/// How a crossing of a zone with no inn went.
struct Crossing {
    made_it: bool,
    /// Herbs and tonics used, in battle and between battles.
    kit_used: u32,
    /// HP and MP left at the end, as a share of the party's full HP and MP.
    left: f64,
    /// Fights the party ran from.
    fled: u32,
}

/// Walk across a zone: `battles` fights in a row from its table, at its lowest level, with
/// the crossing kit. Between fights the party does what a player would: heal with spells while
/// the healer keeps enough MP for one more, then herbs on anyone under 40%, then a tonic on
/// anyone under 25%. Poison carries over, the fallen stay down unless someone can revive them,
/// and everyone alive earns the experience. With `flee`, the party tries to run from a fight
/// that goes badly: a fight it gets out of gives no experience, and the crossing goes on.
fn cross(
    c: &Content,
    table: &str,
    level: u32,
    size: usize,
    battles: usize,
    s: u64,
    flee: bool,
) -> Crossing {
    let mut members = zone_party(c, level, size, s).into_iter();
    let mut g = GameState::new(s, members.next().unwrap(), c);
    for m in members {
        g.active.push(m.id.clone());
        g.party.push(m);
    }
    g.inventory = crossing_kit();
    let kit: u32 = g.inventory.values().sum();
    let groups = zone_groups(c, table);
    let weights: Vec<f64> = groups.iter().map(|(_, w)| *w).collect();
    let mut pick = Rng::derive(s, "crossing");
    let mut fled = 0;
    for n in 0..battles {
        let foes = &groups[pick.weighted(&weights).unwrap()].0;
        let mut inv = std::mem::take(&mut g.inventory);
        let mut b = battle_or_flee(
            c,
            &CHAPTER_RUNES,
            &g.party,
            (foes.as_slice(), c.encounters.get(table)),
            &mut inv,
            s * 31 + n as u64,
            flee,
        );
        g.inventory = inv;
        match b.outcome {
            Some(Outcome::Won) => {
                b.write_back(&mut g.party);
                let xp = b.spoils().xp;
                g.award_xp(u64::from(xp), c);
            }
            Some(Outcome::Fled) => {
                b.write_back(&mut g.party);
                fled += 1;
            }
            _ => {
                return Crossing {
                    made_it: false,
                    kit_used: kit,
                    left: 0.0,
                    fled,
                };
            }
        }
        tend(&mut g, c);
    }
    let (mut now, mut full) = (0, 0);
    for m in &g.party {
        let d = m.derive(c);
        now += m.hp + m.mp;
        full += d.max_hp + d.max_mp;
    }
    Crossing {
        made_it: true,
        kit_used: kit - g.inventory.values().sum::<u32>(),
        left: f64::from(now) / f64::from(full.max(1)),
        fled,
    }
}

/// Between two fights: revive, heal with spells, then with the kit.
fn tend(g: &mut GameState, c: &Content) {
    let ids: Vec<String> = g.party.iter().map(|m| m.id.clone()).collect();
    let frac = |g: &GameState, id: &str| {
        let m = g.member(id).unwrap();
        f64::from(m.hp) / f64::from(m.derive(c).max_hp.max(1))
    };
    for caster in &ids {
        let skills = g.member(caster).unwrap().skills.clone();
        for kind in [SkillKind::Revive, SkillKind::Heal] {
            let Some(s) = skills
                .iter()
                .filter(|s| c.skill(s).kind == kind)
                .min_by_key(|s| c.skill(s).mp)
            else {
                continue;
            };
            let cost = c.skill(s).mp;
            for t in &ids {
                let wants = match kind {
                    SkillKind::Revive => !g.member(t).unwrap().alive(),
                    _ => g.member(t).unwrap().alive() && frac(g, t) < 0.5,
                };
                let spare = g.member(caster).unwrap().mp >= 2 * cost;
                if wants && spare {
                    let _ = g.cast_field(caster, s, t, c);
                }
            }
        }
    }
    for t in &ids {
        if !g.member(t).unwrap().alive() {
            continue;
        }
        while frac(g, t) < 0.4 && g.use_item("herb", t, c).is_ok() {}
        if frac(g, t) < 0.25 {
            let _ = g.use_item("tonic", t, c);
        }
    }
}

#[test]
fn crossing_a_vale_zone_wears_the_party_down_without_stopping_it() {
    // Five fights in a row at the zone's lowest level, with no inn on the way: most parties
    // that fight everything make it, most of them arrive tired, and one level early is
    // clearly riskier. A party that runs from bad fights nearly always gets through, paying in
    // experience instead: running away is there for that, so it only has a floor.
    let c = content();
    let mut bad = Vec::new();
    for (table, level, size) in VALE_ZONES {
        let runs: Vec<Crossing> = (0..200)
            .map(|s| cross(&c, table, level, size, 5, s, false))
            .collect();
        let made: Vec<&Crossing> = runs.iter().filter(|r| r.made_it).collect();
        let rate = made.len() as f64 / 200.0;
        let tired = made
            .iter()
            .filter(|r| r.kit_used >= 4 || r.left < 0.6)
            .count();
        let early = (0..200)
            .filter(|s| cross(&c, table, level - 1, size, 5, *s, false).made_it)
            .count() as f64
            / 200.0;
        let fleeing: Vec<Crossing> = (0..200)
            .map(|s| cross(&c, table, level, size, 5, s, true))
            .collect();
        let fled: u32 = fleeing.iter().map(|r| r.fled).sum();
        let flee_rate = fleeing.iter().filter(|r| r.made_it).count() as f64 / 200.0;
        println!(
            "{table}: {:.0}% make it, {tired} of {} tired; one level early {:.0}%; \
             running from bad fights {:.0}% ({fled} of 1000 fights fled)",
            rate * 100.0,
            made.len(),
            early * 100.0,
            flee_rate * 100.0
        );
        if flee_rate < 0.75 {
            bad.push(format!(
                "{table}: running from bad fights, {:.0}% make it",
                flee_rate * 100.0
            ));
        }
        if !(0.75..=0.97).contains(&rate) {
            bad.push(format!(
                "{table}: {:.0}% of crossings make it",
                rate * 100.0
            ));
        }
        if tired * 2 < made.len() {
            bad.push(format!(
                "{table}: only {tired} of {} crossings leave the party tired",
                made.len()
            ));
        }
        if early >= rate || early > 0.9 {
            bad.push(format!(
                "{table}: one level early {:.0}%, at the right level {:.0}%",
                early * 100.0,
                rate * 100.0
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn a_paid_camp_never_traps_the_party() {
    // The cheapest camp in the open Vale costs 20. The homing thread must cost less, and be on
    // sale in Thornwick from the start, so a party that cannot pay can always get home.
    let c = content();
    let cheapest_camp = 20;
    assert!(c.items["homing_thread"].price < cheapest_camp);
    let pell = &c.shops["pell_provisions"];
    assert!(pell.items.iter().any(|i| i == "homing_thread"));
    assert!(
        !pell.when.contains_key("homing_thread"),
        "the homing thread waits for nothing"
    );
    // And running away stays possible against anything: at least a quarter of first tries.
    assert!(c.formulas.escape_min >= 0.25);
}

/// The chance that the first try at running away works, as the engine works it out.
fn first_escape(c: &Content, party: &[Character], foes: &[&str]) -> f64 {
    let runes: BTreeSet<String> = CHAPTER_RUNES.iter().map(|s| s.to_string()).collect();
    let speed = |u: &mut dyn Iterator<Item = i32>| {
        let v: Vec<i32> = u.collect();
        f64::from(v.iter().sum::<i32>()) / v.len().max(1) as f64
    };
    let ours = speed(
        &mut party
            .iter()
            .map(|p| Unit::from_character(p, c, &runes).speed),
    );
    let defs: Vec<&code2quest::content::EnemyDef> = foes.iter().map(|e| c.enemy(e)).collect();
    let b = Battle::new(Vec::new(), &defs, Rng::derive(0, "escape"));
    let theirs = speed(&mut b.units.iter().map(|u| u.speed));
    let f = &c.formulas;
    (f.escape_base + (ours - theirs) * f.escape_per_dex).clamp(f.escape_min, f.escape_max)
}

/// How many tries it takes on average to get away, when the first has chance `p`.
fn mean_tries(c: &Content, p: f64) -> f64 {
    let f = &c.formulas;
    let (mut mean, mut still_here) = (0.0, 1.0);
    for k in 0..50 {
        let pk = (p + f64::from(k) * f.escape_per_try).clamp(f.escape_min, f.escape_max);
        mean += still_here * pk * f64::from(k + 1);
        still_here *= 1.0 - pk;
    }
    mean
}

#[test]
fn running_away_is_never_sure_and_never_hopeless() {
    // For every group a crossing can meet, at the zone's lowest level: the first try works
    // between a quarter and nine times in ten, and a party gets away in a few tries.
    let c = content();
    assert!(c.formulas.escape_max <= 0.9, "running away is never sure");
    for (table, level, size) in VALE_ZONES {
        let party = zone_party(&c, level, size, 0);
        let groups = zone_groups(&c, table);
        let firsts: Vec<f64> = groups
            .iter()
            .map(|(foes, _)| first_escape(&c, &party, foes))
            .collect();
        let total: f64 = groups.iter().map(|(_, w)| *w).sum();
        let avg: f64 = firsts
            .iter()
            .zip(&groups)
            .map(|(p, (_, w))| p * w)
            .sum::<f64>()
            / total;
        let (lo, hi) = firsts
            .iter()
            .fold((1.0_f64, 0.0_f64), |(l, h), p| (l.min(*p), h.max(*p)));
        let tries = mean_tries(&c, avg);
        println!(
            "{table}: first try {:.0}% (from {:.0}% to {:.0}%), {tries:.1} tries on average",
            avg * 100.0,
            lo * 100.0,
            hi * 100.0
        );
        for ((foes, _), p) in groups.iter().zip(&firsts) {
            assert!(
                (0.25..=0.9).contains(p),
                "{table}, {foes:?}: the first try works {:.0}% of the time",
                p * 100.0
            );
        }
        assert!(tries <= 2.5, "{table}: {tries:.1} tries to get away");
    }
}

/// Every string value in a TOML document, wherever it sits.
fn toml_strings(v: &toml::Value, out: &mut Vec<String>) {
    match v {
        toml::Value::String(s) => out.push(s.clone()),
        toml::Value::Array(a) => a.iter().for_each(|x| toml_strings(x, out)),
        toml::Value::Table(t) => t.values().for_each(|x| toml_strings(x, out)),
        _ => {}
    }
}

#[test]
fn the_bosses_go_by_their_chosen_names_in_both_languages() {
    // The new names were chosen on 2026-12-19. Ids, flags and sprites keep the old words, so
    // only what a player reads is checked, in English and in the Italian overlays.
    let old = [
        "Pot-King",
        "Grubb",
        "Archive Warden",
        "Rootmother",
        "Greymane",
        "Pentolone",
        "Guardiano dell'Archivio",
        "Madreradice",
        "Vecchia Criniera",
    ];
    let assets = Assets::embedded();
    let mut files = 0;
    for (path, text) in assets.under("data/", ".toml") {
        files += 1;
        let doc: toml::Value = toml::from_str(text).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut strings = Vec::new();
        toml_strings(&doc, &mut strings);
        for s in strings {
            for name in old {
                assert!(!s.contains(name), "{path} still says {name:?}: {s}");
            }
        }
    }
    assert!(files > 50, "the data files were found ({files})");
    let c = content();
    for (id, name) in [
        ("mudscrap_king", "Skarrow"),
        ("archive_warden", "Orrimund"),
        ("rootmother", "Vaedris"),
        ("greymane", "Ulfrath"),
    ] {
        assert_eq!(c.enemy(id).name, name);
    }
}

#[test]
fn thornwick_goes_up_and_down_only_by_its_steps() {
    // The village stands on two levels (data/maps/thornwick.levels): the ground with the gate,
    // the square and the pond, and two terraces to the north, the Warmwell's and Ada's. Wide
    // steps join them, and from the gate both are reached.
    let c = content();
    let levels = steps_only(
        &c,
        "thornwick",
        include_str!("../data/maps/thornwick.levels"),
    );
    let gate = c.maps["vale"]
        .def
        .warps
        .iter()
        .find(|w| w.to == "thornwick")
        .unwrap()
        .pos;
    let on: BTreeSet<char> = on_foot(&c, "thornwick", gate, true)
        .iter()
        .map(|&(x, y)| levels[y as usize][x as usize])
        .collect();
    assert_eq!(
        on,
        BTreeSet::from(['0', '1']),
        "the levels reached from the gate"
    );
}

#[test]
fn thornwick_every_door_and_secret_is_reached_from_the_gate() {
    // The village is walked into from the Vale at its south gate. Every building's door, and a
    // cell beside every chest, is reached from there; Kit's pot too, through the gap that is
    // always open in the hedge.
    let c = content();
    let m = &c.maps["thornwick"];
    let gate = c.maps["vale"]
        .def
        .warps
        .iter()
        .find(|w| w.to == "thornwick")
        .unwrap()
        .pos;
    let open = |(x, y): (i32, i32)| m.tile_at(x, y).is_some_and(|t| c.tile(t).walk);
    let mut reached = BTreeSet::from([gate]);
    let mut queue = VecDeque::from([gate]);
    while let Some((x, y)) = queue.pop_front() {
        for n in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if open(n) && reached.insert(n) {
                queue.push_back(n);
            }
        }
    }
    for w in &m.def.warps {
        assert!(
            reached.contains(&w.at),
            "the door to {} at {:?}",
            w.to,
            w.at
        );
    }
    // Every building drawn whole stands on its door: the forge too, whose door stays shut, is
    // reached at the cell in front.
    let mut doors = 0;
    for y in 0..m.height {
        for x in 0..m.width {
            let i = m.tile_at(x, y).unwrap();
            let t = c.tile(i);
            let closed = c.shut.values().any(|&s| s == i);
            if t.wall_shadow && (t.walk || closed) {
                doors += 1;
                let stand = if closed { (x, y + 1) } else { (x, y) };
                assert!(
                    reached.contains(&stand),
                    "the door of the {} at {:?}",
                    t.id,
                    (x, y)
                );
            }
        }
    }
    assert!(
        doors > m.def.warps.len(),
        "the forge, with no room, as well: {doors} doors"
    );
    let beside = |set: &BTreeSet<(i32, i32)>, (x, y): (i32, i32)| {
        [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
            .iter()
            .any(|n| set.contains(n))
    };
    for ch in &m.def.chests {
        assert!(beside(&reached, ch.at), "{} at {:?}", ch.id, ch.at);
    }
    assert!(
        m.def.chests.iter().any(|ch| ch.id == "thornwick_nook"),
        "Kit's pot is among them"
    );
}

#[test]
fn grunk_works_at_his_forge_on_the_square() {
    // Grunk stands outside his forge on the square and sells from it, but only to a hero with
    // Skrimpa's pouch: without it his wares never open.
    use code2quest::field::Field;
    let c = content();
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, &c);
    let g = GameState::new(7, hero, &c);
    let spots = |map: &str| -> Vec<(i32, i32)> {
        Field::enter(map, &g, &c)
            .npcs
            .iter()
            .filter(|n| n.npc == "grunk")
            .map(|n| n.home)
            .collect()
    };
    assert_eq!(spots("thornwick"), [(82, 31)], "outside the forge");
    assert!(spots("shop").is_empty(), "not in the general store");
    assert_eq!(c.shops["grunk_forge"].keeper, "grunk");
    let npc = &c.npcs["grunk"];
    // Whatever day it is, each time he can be asked for his goods there are two answers.
    let asked: Vec<&str> = npc
        .nodes
        .iter()
        .filter(|(_, n)| n.choices.iter().any(|ch| ch.go.as_deref() == Some("open")))
        .map(|(id, _)| id.as_str())
        .collect();
    assert!(asked.len() >= 3, "he sells on every visit: {asked:?}");
    for id in asked {
        let goes_to = |when: &str| -> Vec<&str> {
            npc.nodes[id]
                .choices
                .iter()
                .filter(|ch| ch.when.iter().any(|w| w == when))
                .filter_map(|ch| ch.go.as_deref())
                .collect()
        };
        assert_eq!(goes_to("item:coin_pouch"), ["open"], "{id}, with the pouch");
        assert_eq!(
            goes_to("!item:coin_pouch"),
            ["no_sacchetto"],
            "{id}, without it he sends the hero to Skrimpa"
        );
    }
    assert_eq!(npc.nodes["open"].actions, ["shop:grunk_forge"]);
    assert!(npc.nodes["no_sacchetto"].actions.is_empty());
}

// --- Things done in another order (PN3) -------------------------------------------------------

/// A new game in which `setup` has already done some things, then a talk with `npc` taking the
/// first open choice each time: everything said, and the game after it.
fn talk_after(setup: impl FnOnce(&mut GameState, &Content), npc: &str) -> (String, GameState) {
    use code2quest::app::{App, Ctx, Mode, demo, talk::Talk};
    use code2quest::input::Act;
    let mut app = App::new(Ctx::boot(None).expect("content loads"));
    // Only the written lines: no model is asked for small talk.
    app.ai.cfg.tasks.npc_dialogue = false;
    // As if whoever is parked were back: a quest of theirs is suspended otherwise.
    for n in app.ctx.content.npcs.values_mut() {
        n.parked = false;
    }
    let c = &app.ctx.content;
    let class = &c.classes[0];
    let hero = Character::new("hero", "Wren", class, class.hero_sprite(), class.base, c);
    let mut g = GameState::new(7, hero, c);
    setup(&mut g, c);
    app.begin(g, None);
    let q = std::mem::take(&mut app.queue);
    app.stack.extend(q);
    app.tick();
    let t = Talk::npc(&mut app, npc).expect("someone to talk to");
    app.stack.push(Mode::Talk(Box::new(t)));
    let mut said = String::new();
    for _ in 0..400 {
        if !matches!(app.stack.last(), Some(Mode::Talk(_))) {
            break;
        }
        said.push_str(&demo::said(&app));
        said.push('\n');
        app.press(Act::Confirm);
        for _ in 0..3 {
            app.tick();
        }
    }
    (said, app.session.expect("a game").g)
}

/// Whether it holds in the game `talk_after` leaves, with whoever is parked back as there.
fn holds(g: &GameState, cond: &str) -> bool {
    let mut c = content();
    for n in c.npcs.values_mut() {
        n.parked = false;
    }
    g.check_all(&[cond.to_string()], &c)
}

#[test]
fn hal_met_only_after_the_stone_is_home_still_welcomes_the_hero_and_teaches_ventus() {
    // Before, Hal opened with the news of the stone and his welcome never came: VENTUS, given
    // nowhere else, and the Archive quest were lost for good.
    let (said, g) = talk_after(
        |g, _| {
            g.flags.insert("lantern_returned".into());
        },
        "hal",
    );
    assert!(said.contains("You're ahead of an old man"), "{said}");
    assert!(g.runes.contains("ventus"), "VENTUS");
    assert!(holds(&g, "flag:met_hal"));
    assert!(holds(&g, "quest:sunken_archive=active"));
}

#[test]
fn rook_takes_the_caps_while_the_mudscraps_raid() {
    // Before, the raid's bounty came first at every talk, taken or not, and the caps for his
    // boy could not be handed in until the raid was over.
    let (said, g) = talk_after(
        |g, c| {
            g.start_quest("rook_remedy", c);
            g.add_item("gloomcap_cap", 3);
            g.award_xp(c.formulas.xp_for_level(3), c);
            g.world.events.push(code2quest::world::ActiveEvent {
                id: "mudscrap_raid".into(),
                until: u64::MAX,
            });
            assert!(g.check_all(&["event:mudscrap_raid".into(), "level:3".into()], c));
        },
        "rook",
    );
    assert!(said.contains("Three caps!"), "{said}");
    assert!(holds(&g, "quest:rook_remedy=done"));
}

#[test]
fn rook_sees_the_caps_found_before_he_asks() {
    let (said, g) = talk_after(
        |g, _| {
            g.add_item("gloomcap_cap", 3);
        },
        "rook",
    );
    assert!(said.contains("Are those gloomcaps in your pack?"), "{said}");
    assert!(said.contains("Three caps!"), "{said}");
    assert!(holds(&g, "quest:rook_remedy=done"));
}

#[test]
fn maelis_before_hal_and_hal_after_maelis() {
    let (said, g) = talk_after(|_, _| {}, "maelis");
    assert!(!said.contains("Hal sent you"), "{said}");
    assert!(
        said.contains("Have you been to see Elder Hal yet?"),
        "{said}"
    );
    assert!(holds(&g, "quest:lantern_stone=active"));

    let (said, g) = talk_after(|g, c| g.start_quest("lantern_stone", c), "hal");
    assert!(said.contains("Then you know more than most"), "{said}");
    assert!(!said.contains("Talk to Maelis"), "{said}");
    assert!(g.runes.contains("ventus"), "VENTUS");
}

#[test]
fn pell_knows_his_crate_when_it_comes_before_he_asks() {
    let (said, g) = talk_after(
        |g, _| {
            g.add_item("pells_crate", 1);
        },
        "pell",
    );
    assert!(said.contains("That's my crate!"), "{said}");
    assert!(holds(&g, "quest:fallen_crate=done"));
    assert!(!holds(&g, "item:pells_crate"), "the crate is handed back");
}

// --- The Vale's travelling merchants -----------------------------------------------------------

/// The items in data/items/nomads.toml, read from the file itself.
fn nomad_items() -> BTreeSet<String> {
    let f: toml::Value = toml::from_str(include_str!("../data/items/nomads.toml")).unwrap();
    f["item"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_nomads_sell_what_no_one_else_does() {
    let c = content();
    let ours = nomad_items();
    assert_eq!(ours.len(), 16, "{ours:?}");
    let mut sold = BTreeSet::new();
    for s in c.shops.values() {
        let nomad = s.id == "saffa" || s.id == "ilvo";
        for i in &s.items {
            if nomad {
                assert!(
                    ours.contains(i),
                    "{} sells {i}, which is not one of theirs",
                    s.id
                );
                sold.insert(i.clone());
            } else {
                assert!(!ours.contains(i), "{} sells the nomads' {i}", s.id);
            }
        }
    }
    assert_eq!(
        sold, ours,
        "every nomad item is on sale in one of the two packs"
    );
}

#[test]
fn the_nomads_strongest_pieces_wait_for_level_nine() {
    let c = content();
    for (shop, item) in [("saffa", "ninefold_knot"), ("ilvo", "squallbrand")] {
        let s = &c.shops[shop];
        assert_eq!(
            s.when.get(item).map(Vec::as_slice),
            Some(&["level:9".to_string()][..]),
            "{shop}: {item}"
        );
        assert!(c.items[item].price >= 1500, "{item} is dear");
    }
    // Everything else is on sale from the first visit.
    for shop in ["saffa", "ilvo"] {
        assert_eq!(c.shops[shop].when.len(), 1, "{shop}");
    }
}

#[test]
fn the_archive_shortcut_opens_only_once_orrimund_falls() {
    // Two rune plates, one in the courtyard and one in the vault by the stairs. Before the
    // boss both are cold; once he falls, each leads to the other, and the party arrives beside
    // the plate, not on it.
    let c = content();
    let mut g = GameState::new(0, zone_party(&c, 9, 1, 0).remove(0), &c);
    let gate = Field::enter("archive_gate", &g, &c);
    let vault = Field::enter("archive_vault", &g, &c);
    let tile = |f: &Field, x, y| c.tiles[f.tile(x, y).unwrap()].id.clone();
    assert_eq!(tile(&gate, 5, 5), "rune_plate_cold");
    assert_eq!(tile(&vault, 2, 11), "rune_plate_cold");
    (g.x, g.y) = (6, 5);
    assert!(matches!(gate.step(&g, Dir::Left, &c), Step::WarpRefused(_)));
    (g.x, g.y) = (3, 11);
    assert!(matches!(
        vault.step(&g, Dir::Left, &c),
        Step::WarpRefused(_)
    ));
    g.flags.insert("warden_down".to_string());
    let gate = Field::enter("archive_gate", &g, &c);
    let vault = Field::enter("archive_vault", &g, &c);
    (g.x, g.y) = (6, 5);
    match gate.step(&g, Dir::Left, &c) {
        Step::Warp(to, x, y) => assert_eq!((to.as_str(), x, y), ("archive_vault", 3, 11)),
        _ => panic!("the courtyard plate leads to the vault"),
    }
    (g.x, g.y) = (3, 11);
    match vault.step(&g, Dir::Left, &c) {
        Step::Warp(to, x, y) => assert_eq!((to.as_str(), x, y), ("archive_gate", 6, 5)),
        _ => panic!("the vault plate leads to the courtyard"),
    }
    assert_eq!(tile(&gate, 5, 5), "rune_plate_lit");
    assert_eq!(tile(&vault, 2, 11), "rune_plate_lit");
    assert!(gate.walkable(6, 5, &c, &g) && vault.walkable(3, 11, &c, &g));
}

// --- The dungeon wall ------------------------------------------------------------------------

/// A dungeon run on foot, map by map, from the door to the boss: what the party does on each
/// map, in order.
#[derive(Clone, Copy)]
enum Stop {
    /// Walk to this cell by the shortest way.
    Go((i32, i32)),
    /// Open every chest that can be reached, nearest first.
    Chests,
    /// On a generated floor: walk to the stairs down.
    Down,
    /// A companion joins here.
    Join(&'static str),
}

/// One map of a run. `from` is where the party enters it; None on a generated floor, where
/// it comes down by the up stairs.
struct Leg {
    map: &'static str,
    from: Option<(i32, i32)>,
    stops: &'static [Stop],
}

/// A dungeon as the story brings the party to it.
struct Dungeon {
    name: &'static str,
    /// The level the party is expected to have at its door (docs/CHAPTERS.md, C10).
    arrival: u32,
    /// Members at the door, from `zone_party`, before anyone joins inside.
    size: usize,
    runes: &'static [&'static str],
    /// What the party carries in, before any chest.
    kit: &'static [(&'static str, u32)],
    legs: &'static [Leg],
    boss: &'static [&'static str],
    /// The Vale zone by its door where the party would grow before trying it, and the door.
    farm_zone: &'static str,
    door: (i32, i32),
}

const DUNGEON_WALLS: [Dungeon; 2] = [
    Dungeon {
        name: "Goblin Warren",
        arrival: 5,
        size: 2,
        runes: &["ignis", "aqua", "vita", "ventus", "terra"],
        kit: &[("herb", 6), ("tonic", 2)],
        // The high tunnels: Ilka's cell, their chests, the stairs down. Then Skarrow's hall,
        // whose chests all lie past the king, across the passage he holds.
        legs: &[
            Leg {
                map: "warren",
                from: Some((14, 19)),
                stops: &[
                    Stop::Go((6, 12)),
                    Stop::Join("ilka"),
                    Stop::Chests,
                    Stop::Go((20, 1)),
                ],
            },
            Leg {
                map: "warren_hall",
                from: Some((6, 18)),
                stops: &[Stop::Go((15, 10))],
            },
        ],
        boss: &["mudscrap_king", "mudscrap", "mudscrap"],
        farm_zone: "hills",
        door: (80, 148),
    },
    Dungeon {
        name: "Sunken Archive",
        arrival: 9,
        size: 4,
        runes: &CHAPTER_RUNES,
        kit: &[("herb", 5), ("tonic", 5), ("kindling_feather", 1)],
        legs: &[
            Leg {
                map: "archive_1",
                from: None,
                stops: &[Stop::Chests, Stop::Down],
            },
            Leg {
                map: "archive_2",
                from: None,
                stops: &[Stop::Chests, Stop::Down],
            },
            Leg {
                map: "archive_3",
                from: None,
                stops: &[Stop::Chests, Stop::Down],
            },
        ],
        boss: &["archive_warden"],
        farm_zone: "ruins",
        door: (72, 26),
    },
];

/// Seconds a dungeon step takes (`PLACE_STEP_FRAMES`) and an overworld one
/// (`OVERWORLD_STEP_FRAMES`), at 30 frames a second.
const DUNGEON_STEP_S: f64 = 4.0 / 30.0;
const VALE_STEP_S: f64 = 8.0 / 30.0;
/// A guess at the time a player spends on a battle: picking the commands and watching a
/// round, plus the way in and the spoils.
const ROUND_S: f64 = 6.0;
const BATTLE_S: f64 = 6.0;

#[derive(Default)]
struct Run {
    /// The floor has no way down: a fault of the floor, not of the party.
    stuck: bool,
    reached_boss: bool,
    won: bool,
    battles: u32,
    fled: u32,
    steps: u32,
    rounds: u32,
}

impl Run {
    fn minutes(&self, step_s: f64) -> f64 {
        (f64::from(self.steps) * step_s
            + f64::from(self.rounds) * ROUND_S
            + f64::from(self.battles) * BATTLE_S)
            / 60.0
    }
}

/// The shortest way on foot from `from` to the first cell that is `goal`, without `from`.
/// A goal cell may be one the party cannot stand on, like the stairs. Stairs are never walked
/// over on the way: stepping on them leaves the floor.
fn route(
    field: &Field,
    g: &GameState,
    c: &Content,
    from: (i32, i32),
    goal: impl Fn((i32, i32)) -> bool,
) -> Option<Vec<(i32, i32)>> {
    let mut back: BTreeMap<(i32, i32), (i32, i32)> = BTreeMap::new();
    let mut q = VecDeque::from([from]);
    let mut seen = BTreeSet::from([from]);
    while let Some(p) = q.pop_front() {
        if p != from && goal(p) {
            let mut path = vec![p];
            let mut at = p;
            while let Some(&prev) = back.get(&at) {
                if prev == from {
                    break;
                }
                path.push(prev);
                at = prev;
            }
            path.reverse();
            return Some(path);
        }
        if p != from && !field.walkable(p.0, p.1, c, g) {
            continue;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (p.0 + dx, p.1 + dy);
            if seen.contains(&n) || n.0 < 0 || n.1 < 0 || n.0 >= field.width || n.1 >= field.height
            {
                continue;
            }
            let stairs = field.up_stairs() == Some(n) || field.down_stairs() == Some(n);
            if goal(n) || (!stairs && field.walkable(n.0, n.1, c, g)) {
                seen.insert(n);
                back.insert(n, p);
                q.push_back(n);
            }
        }
    }
    None
}

/// The way that meets the fewest monsters, which keeps to the road: `route` cuts across the
/// pastures.
fn by_road(
    field: &Field,
    g: &GameState,
    c: &Content,
    from: (i32, i32),
    to: (i32, i32),
) -> Vec<(i32, i32)> {
    let mut best: BTreeMap<(i32, i32), (i64, (i32, i32))> = BTreeMap::from([(from, (0, from))]);
    let mut open = BTreeSet::from([(0i64, from)]);
    while let Some((cost, p)) = open.pop_first() {
        if p == to {
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (p.0 + dx, p.1 + dy);
            if n != to && !field.walkable(n.0, n.1, c, g) {
                continue;
            }
            let Some(t) = field.tile(n.0, n.1) else {
                continue;
            };
            let next = cost + 50 + (c.tile(t).encounter * 1000.0) as i64;
            if best.get(&n).is_none_or(|b| next < b.0) {
                if let Some(b) = best.insert(n, (next, p)) {
                    open.remove(&(b.0, n));
                }
                open.insert((next, n));
            }
        }
    }
    let mut path = vec![to];
    while *path.last().unwrap() != from {
        path.push(best.get(path.last().unwrap()).expect("a way").1);
    }
    path.pop();
    path.reverse();
    path
}

/// Fight what the map sends while walking `path`, as `cross` does: run from fights that go
/// badly, tend the party between them. False when the party falls.
fn walk_through(
    field: &Field,
    g: &mut GameState,
    c: &Content,
    runes: &[&str],
    path: &[(i32, i32)],
    run: &mut Run,
    s: u64,
) -> bool {
    for &(x, y) in path {
        g.x = x;
        g.y = y;
        g.steps += 1;
        run.steps += 1;
        let Some(foes) = field.roll_encounter(g, c) else {
            continue;
        };
        let foes: Vec<&str> = foes.iter().map(String::as_str).collect();
        let mut inv = std::mem::take(&mut g.inventory);
        let mut b = battle_or_flee(
            c,
            runes,
            &g.party,
            (foes.as_slice(), field.table(c, g, (x, y))),
            &mut inv,
            s * 1009 + u64::from(run.battles),
            true,
        );
        g.inventory = inv;
        run.battles += 1;
        run.rounds += b.round;
        match b.outcome {
            Some(Outcome::Won) => {
                b.write_back(&mut g.party);
                let xp = b.spoils().xp;
                g.award_xp(u64::from(xp), c);
            }
            Some(Outcome::Fled) => {
                b.write_back(&mut g.party);
                run.fled += 1;
            }
            _ => return false,
        }
        tend(g, c);
    }
    true
}

/// One try at a dungeon at `level`, in the gear of level `gear`: walk it from the door with the
/// kit, then fight the boss with what is left.
fn run_dungeon(c: &Content, d: &Dungeon, level: u32, gear: u32, s: u64) -> Run {
    let mut members = geared_party(c, level, gear, d.size, s).into_iter();
    let mut g = GameState::new(s, members.next().unwrap(), c);
    for m in members {
        g.active.push(m.id.clone());
        g.party.push(m);
    }
    g.inventory = d.kit.iter().map(|(i, n)| (i.to_string(), *n)).collect();
    let mut run = Run::default();
    for leg in d.legs {
        let field = Field::enter(leg.map, &g, c);
        let mut at = leg
            .from
            .or_else(|| field.up_stairs())
            .unwrap_or_else(|| panic!("{}: no way in", leg.map));
        for stop in leg.stops {
            let path = match *stop {
                Stop::Join(id) => {
                    g.recruit(id, c);
                    continue;
                }
                Stop::Go(to) => route(&field, &g, c, at, |p| p == to)
                    .unwrap_or_else(|| panic!("{}: no way from {at:?} to {to:?}", leg.map)),
                Stop::Down => {
                    let down = field.down_stairs().expect("a generated floor");
                    let Some(path) = route(&field, &g, c, at, |p| p == down) else {
                        run.stuck = true;
                        return run;
                    };
                    path
                }
                Stop::Chests => {
                    let mut path = Vec::new();
                    let mut open: BTreeSet<(i32, i32)> = BTreeSet::new();
                    let mut here = at;
                    loop {
                        let shut: Vec<(i32, i32)> = field
                            .chests
                            .iter()
                            .map(|ch| ch.at)
                            .filter(|p| !open.contains(p))
                            .collect();
                        let next_to = |p: (i32, i32), q: (i32, i32)| {
                            (p.0 - q.0).abs() + (p.1 - q.1).abs() == 1
                        };
                        let stairs =
                            |p| field.up_stairs() == Some(p) || field.down_stairs() == Some(p);
                        let Some(leg_path) = route(&field, &g, c, here, |p| {
                            !stairs(p)
                                && field.walkable(p.0, p.1, c, &g)
                                && shut.iter().any(|q| next_to(p, *q))
                        }) else {
                            break;
                        };
                        here = *leg_path.last().unwrap();
                        for ch in &field.chests {
                            if next_to(here, ch.at)
                                && open.insert(ch.at)
                                && let Some(item) = &ch.item
                            {
                                *g.inventory.entry(item.clone()).or_insert(0) += 1;
                            }
                        }
                        path.extend(leg_path);
                    }
                    path
                }
            };
            if !walk_through(&field, &mut g, c, d.runes, &path, &mut run, s) {
                return run;
            }
            at = *path.last().unwrap_or(&at);
        }
    }
    run.reached_boss = true;
    let mut inv = std::mem::take(&mut g.inventory);
    let b = battle(c, d.runes, &g.party, d.boss, &mut inv, s * 7919);
    run.battles += 1;
    run.rounds += b.round;
    run.won = b.outcome == Some(Outcome::Won);
    run
}

/// Experience a member earns a minute in the zone by the dungeon's door, at `level`, with the
/// party the dungeon starts with: walking about and fighting what comes, and back to town
/// when it falls. Herbs and tonics are bought as needed.
fn farm_rate(c: &Content, d: &Dungeon, level: u32, s: u64) -> f64 {
    let mut members = zone_party(c, level, d.size, s).into_iter();
    let mut g = GameState::new(s, members.next().unwrap(), c);
    for m in members {
        g.active.push(m.id.clone());
        g.party.push(m);
    }
    let vale = Field::enter("vale", &g, c);
    let zone = vale
        .zones(c)
        .iter()
        .find(|z| z.id == d.farm_zone)
        .expect("farm zone");
    // The plain ground of the zone nearest the door.
    let ground = c.tiles.iter().position(|t| t.id == "grass");
    let spot = (0..vale.height)
        .flat_map(|y| (0..vale.width).map(move |x| (x, y)))
        .filter(|&(x, y)| zone.contains(x, y) && vale.tile(x, y) == ground)
        .min_by_key(|&(x, y)| (x - d.door.0).abs() + (y - d.door.1).abs())
        .expect("grass in the farm zone");
    (g.x, g.y) = spot;
    let mut run = Run::default();
    let (mut xp, mut walked) = (0u64, 0u32);
    while run.battles < 40 {
        g.inventory = BTreeMap::from([("herb".to_string(), 20), ("tonic".to_string(), 5)]);
        walked += 1;
        let Some(foes) = vale.roll_encounter(&mut g, c) else {
            continue;
        };
        let foes: Vec<&str> = foes.iter().map(String::as_str).collect();
        let mut inv = std::mem::take(&mut g.inventory);
        let mut b = battle_or_flee(
            c,
            d.runes,
            &g.party,
            (foes.as_slice(), vale.table(c, &g, (g.x, g.y))),
            &mut inv,
            s * 4099 + u64::from(run.battles),
            true,
        );
        run.battles += 1;
        run.rounds += b.round;
        match b.outcome {
            Some(Outcome::Won) => {
                b.write_back(&mut g.party);
                let won = u64::from(b.spoils().xp);
                xp += won;
                g.award_xp(won, c);
            }
            Some(Outcome::Fled) => b.write_back(&mut g.party),
            _ => {
                // Back to the inn: everyone up, and the walk there and back.
                for m in &mut g.party {
                    m.restore(c);
                }
                walked += 120;
            }
        }
        tend(&mut g, c);
    }
    run.steps = walked;
    xp as f64 / run.minutes(VALE_STEP_S)
}

#[test]
#[ignore = "a report for tuning, slow: cargo test --test content dungeon_walls -- --ignored --nocapture"]
fn dungeon_walls() {
    // A dungeon wall should send the party back to the Vale: at the level the story brings it
    // to the door, at most half the runs beat the boss, and 10 to 20 minutes of fighting in the
    // Vale nearby should be enough to make it a fair run. This prints, for each dungeon and
    // level, how runs go, in the gear the party arrives with and in the gear of that level
    // (what the shops and chests would have given it by then), and how long it takes to get
    // there from the arrival level.
    let c = content();
    let runs: u64 = std::env::var("C2Q_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    for d in &DUNGEON_WALLS {
        println!(
            "\n{} (arrives at level {}, {runs} runs a level)",
            d.name, d.arrival
        );
        let mut farm_min = 0.0;
        for level in d.arrival - 1..=d.arrival + 3 {
            // Runs stuck on a floor with no way down say nothing about the party: they are
            // counted apart and left out of the rest.
            let all: Vec<Run> = (0..runs)
                .map(|s| run_dungeon(&c, d, level, d.arrival, s))
                .collect();
            let geared: Vec<Run> = (0..runs)
                .map(|s| run_dungeon(&c, d, level, level, s))
                .filter(|r| !r.stuck)
                .collect();
            let geared =
                geared.iter().filter(|r| r.won).count() as f64 / geared.len().max(1) as f64;
            let stuck = all.iter().filter(|r| r.stuck).count();
            let tries: Vec<&Run> = all.iter().filter(|r| !r.stuck).collect();
            let n = tries.len() as f64;
            let won = tries.iter().filter(|r| r.won).count() as f64 / n;
            let reached = tries.iter().filter(|r| r.reached_boss).count() as f64 / n;
            let mean = |f: fn(&Run) -> f64| tries.iter().map(|r| f(r)).sum::<f64>() / n;
            let fights = mean(|r| f64::from(r.battles));
            let fled = mean(|r| f64::from(r.fled));
            let steps = mean(|r| f64::from(r.steps));
            let minutes = mean(|r| r.minutes(DUNGEON_STEP_S));
            let farm = if level > d.arrival {
                format!("{farm_min:.0} min in the Vale from level {}", d.arrival)
            } else {
                "-".to_string()
            };
            println!(
                "  level {level:>2}: {:>3.0}% beat the boss in the arrival gear, {:>3.0}% in the \
                 gear of the level, {:>3.0}% reach it; {fights:.1} fights ({fled:.1} fled), \
                 {steps:.0} steps, {minutes:.0} min; {farm}{}",
                won * 100.0,
                geared * 100.0,
                reached * 100.0,
                if stuck > 0 {
                    format!("; {stuck} stuck on a floor with no way down")
                } else {
                    String::new()
                }
            );
            if level >= d.arrival {
                let rate: f64 = (0..10).map(|s| farm_rate(&c, d, level, s)).sum::<f64>() / 10.0;
                let need = c.formulas.xp_for_level(level + 1) - c.formulas.xp_for_level(level);
                farm_min += need as f64 / rate;
            }
        }
    }
}

/// What a new hero carries on landing.
fn landing_kit(c: &Content) -> BTreeMap<String, u32> {
    c.start.items.iter().fold(BTreeMap::new(), |mut m, i| {
        *m.entry(i.clone()).or_insert(0) += 1;
        m
    })
}

#[test]
#[ignore = "a report for tuning, slow: cargo test --test content road_to_the_mill -- --ignored --nocapture"]
fn road_to_the_mill() {
    // The wolves of the mill are meant for level 3, 36 XP. This prints how much a new hero has
    // when they get there from the beach by the road, for each class, with a night in Thornwick.
    let c = content();
    let runs = 200;
    for class in &c.classes {
        let (mut arrived, mut xp, mut least, mut battles) = (0, 0, u64::MAX, 0);
        for s in 0..runs {
            let mut g = GameState::new(s, make(&c, "hero", &class.id, None, 1, &[], s), &c);
            g.inventory = landing_kit(&c);
            let field = Field::enter("vale", &g, &c);
            let mut run = Run::default();
            let made = [((22, 100), (66, 76)), ((66, 77), (77, 60))]
                .into_iter()
                .all(|(from, to)| {
                    let path = by_road(&field, &g, &c, from, to);
                    let made = walk_through(&field, &mut g, &c, &FIRST_RUNES, &path, &mut run, s);
                    g.party[0].restore(&c);
                    made
                });
            battles += run.battles;
            if made {
                arrived += 1;
                xp += g.party[0].xp;
                least = least.min(g.party[0].xp);
            }
        }
        println!(
            "{}: {arrived} of {runs} arrive, with {:.1} XP on average and {least} at least; {:.1} battles",
            class.id,
            xp as f64 / f64::from(arrived.max(1)),
            f64::from(battles) / runs as f64,
        );
    }
}

/// What a hero of `class` wears after spending 350 gold in Thornwick, the herbs and tonics of
/// `crossing_kit` included.
fn thornwick_gear(class: &str) -> &'static [&'static str] {
    match class {
        "warrior" => &["billhook", "padded_vest", "wooden_buckler"],
        "mage" => &["knotted_staff", "padded_vest", "straw_hat"],
        "priest" => &["nail_club", "padded_vest"],
        "thief" | "merchant" => &["scaling_knife", "padded_vest", "straw_hat"],
        "martial_artist" => &["resin_wraps", "padded_vest", "straw_hat"],
        "ranger" => &["hunting_bow", "travel_clothes", "straw_hat"],
        "paladin" => &["nail_club", "padded_vest", "wooden_buckler"],
        _ => panic!("{class}: what does it wear?"),
    }
}

/// `choose_left`, with the class's own moves in place of a plain blow when they do better.
fn choose_moves(b: &Battle, i: usize, c: &Content, inv: &BTreeMap<String, u32>) -> Command {
    use code2quest::combat::Cmd;
    use code2quest::content::BuffStat;
    let plain = choose_left(b, i, c, inv);
    let Command::Attack(t) = plain else {
        return plain;
    };
    let u = &b.units[i];
    let blow = b.physical_base(i, t, 1.0, 0.0, c);
    if !b.allowed(i, Cmd::Skills) || blow * 0.9 >= f64::from(b.units[t].hp) {
        return plain;
    }
    let foes = b.living(Side::Enemy);
    let left: i32 = foes.iter().map(|f| b.units[*f].hp).sum();
    let mut best = (blow * 1.05, plain);
    for s in &u.skills {
        let sk = c.skill(s);
        if u.mp < sk.mp {
            continue;
        }
        let (worth, aim) = match sk.kind {
            SkillKind::Physical => {
                let (lo, hi) = sk.hits.unwrap_or((1, 1));
                let hits = f64::from(lo + hi) / 2.0 * sk.accuracy.min(1.05);
                let on = |f: usize| b.physical_base(i, f, sk.power, sk.pierce, c) * hits;
                // A stunned or poisoned foe is worth something more.
                let more = 1.0 + sk.status.as_ref().map_or(0.0, |s| s.chance * 0.4);
                if sk.target == Target::AllEnemies {
                    let all = foes.iter().map(|f| on(*f)).sum::<f64>();
                    (all * more, Aim::AllEnemies)
                } else {
                    (on(t) * more, Aim::One(t))
                }
            }
            SkillKind::CoinToss => (sk.power + f64::from(u.luck) * 1.5, Aim::One(t)),
            SkillKind::Buff
                if sk.buff.as_ref().is_some_and(|b| b.stat == BuffStat::Attack)
                    && !u.stages.contains_key(&BuffStat::Attack)
                    && f64::from(left) > blow * 4.0 =>
            {
                (f64::MAX, Aim::One(i))
            }
            _ => continue,
        };
        if worth > best.0 {
            best = (worth, Command::Skill(s.clone(), aim));
        }
    }
    best.1
}

/// Between battles, the healing spells the party knows by its runes.
fn mend(g: &mut GameState, c: &Content) {
    let runes: BTreeSet<String> = FIRST_RUNES.iter().map(|s| s.to_string()).collect();
    let ids: Vec<String> = g.party.iter().map(|m| m.id.clone()).collect();
    for caster in &ids {
        let heal = (g.member(caster).unwrap().spells(c, &runes))
            .into_iter()
            .filter(|s| s.kind == SkillKind::Heal && s.target == Target::Ally)
            .min_by_key(|s| s.mp)
            .map(|s| s.id.clone());
        let Some(heal) = heal else { continue };
        for t in &ids {
            for _ in 0..6 {
                let m = g.member(t).unwrap();
                let hurt = m.alive() && f64::from(m.hp) < 0.7 * f64::from(m.derive(c).max_hp);
                if !hurt || g.cast_field(caster, &heal, t, c).is_err() {
                    break;
                }
            }
        }
    }
}

/// A battle met on the road, by a party that uses its moves and runs once someone falls or the
/// ones standing have less than a third of their HP left.
fn road_battle(
    c: &Content,
    g: &mut GameState,
    foes: &[String],
    table: Option<&EncounterTable>,
    seed: u64,
) -> Battle {
    let runes: BTreeSet<String> = FIRST_RUNES.iter().map(|s| s.to_string()).collect();
    let units = (g.party.iter())
        .map(|p| Unit::from_character(p, c, &runes))
        .collect();
    let defs: Vec<_> = foes.iter().map(|e| c.enemy(e)).collect();
    let mut b = Battle::new(units, &defs, Rng::derive(seed, "battle"));
    b.purse = PURSE;
    if let Some(t) = table {
        b.fought_on(t);
    }
    // Someone who came in fallen is no reason to run.
    let standing = b.living(Side::Party).len();
    for _ in 0..80 {
        b.steal_commands();
        let up = b.living(Side::Party);
        let mut cmds: Vec<(usize, Command)> = (up.iter())
            .map(|&i| (i, choose_moves(&b, i, c, &g.inventory)))
            .collect();
        let (hp, max) = up.iter().fold((0, 0), |(h, m), &i| {
            (h + b.units[i].hp, m + b.units[i].max_hp)
        });
        if up.len() < standing || hp * 3 < max {
            cmds[0].1 = Command::Escape;
        }
        b.resolve_round(&cmds, c, &mut g.inventory);
        if b.outcome.is_some() {
            return b;
        }
    }
    b.outcome = Some(Outcome::Lost);
    b
}

/// A hero of `class` and Mira, both at `level`, in what 350 gold buys in Thornwick.
fn with_mira(c: &Content, class: &str, level: u32, s: u64) -> GameState {
    let hero = make(c, "hero", class, None, level, thornwick_gear(class), s);
    let knife = ["copper_dagger", "leather_jerkin"];
    let mira = make(c, "mira", "thief", Some("mira"), level, &knife, s);
    let mut g = GameState::new(s, hero, c);
    g.active.push(mira.id.clone());
    g.party.push(mira);
    g.inventory = crossing_kit();
    g
}

#[test]
#[ignore = "a report for tuning, slow: cargo test --test content fields_after_the_keeper -- --ignored --nocapture"]
fn fields_after_the_keeper() {
    // Round Thornwick once the Keeper is down, for the hero and Mira at the same level, each
    // battle begun whole and with a full kit: at least 98 in 100 won, with between 75% and 92%
    // of the party's HP left on average, whoever falls counted as none. A party that runs has
    // not won. This prints it for each level and class, by day and by night, and by day in the
    // fields as they were before.
    let c = content();
    let var = |k: &str, or: u64| (std::env::var(k).ok().and_then(|v| v.parse().ok())).unwrap_or(or);
    let (runs, first) = (var("C2Q_RUNS", 250), var("C2Q_SEED", 0));
    for (table, hour) in [
        ("thornwick_after", 12),
        ("thornwick_after", 23),
        ("thornwick_fields", 12),
    ] {
        let down = table == "thornwick_after";
        let start = |class: &str, level: u32, s: u64| {
            let mut g = with_mira(&c, class, level, s);
            g.map = "vale".into();
            if down {
                g.flags.insert("keeper_down".into());
            }
            g.time.advance_to_hour(hour);
            g
        };
        let any = start("warrior", 5, 0);
        let field = Field::enter("vale", &any, &c);
        let at = plain_cell(&c, &any, table);
        for level in 5..=6 {
            println!("\n{table} at {hour}:00, level {level}, {runs} battles a class");
            for class in &c.classes {
                let (mut won, mut fled, mut left, mut fell) = (0, 0, 0.0, 0);
                for s in first..first + runs {
                    let mut g = start(&class.id, level, s);
                    (g.x, g.y) = at;
                    let foes = loop {
                        g.steps += 1;
                        if let Some(foes) = field.roll_encounter(&mut g, &c) {
                            break foes;
                        }
                    };
                    let b = road_battle(&c, &mut g, &foes, c.encounters.get(table), s * 1009);
                    won += u32::from(b.outcome == Some(Outcome::Won));
                    fled += u32::from(b.outcome == Some(Outcome::Fled));
                    let party = b.side(Side::Party);
                    let sum = |f: fn(&Unit) -> i32| -> f64 {
                        party.iter().map(|&i| f64::from(f(&b.units[i]))).sum()
                    };
                    left += sum(|u| u.hp.max(0)) / sum(|u| u.max_hp);
                    fell += u32::from(party.iter().any(|&i| b.units[i].hp <= 0));
                }
                let of = |n: f64| n * 100.0 / runs as f64;
                let (win, left) = (of(f64::from(won)), of(left));
                let wrong = match (win >= 98.0, (75.0..=92.0).contains(&left)) {
                    (true, true) => "",
                    (false, true) => ": TOO FEW WON",
                    (true, false) => ": HP OUT OF RANGE",
                    (false, false) => ": TOO FEW WON, HP OUT OF RANGE",
                };
                println!(
                    "  {:<15}{win:>5.1}% won, {:.1}% fled, {left:.1}% of the HP left; someone \
                     fell in {:.1}%{wrong}",
                    class.id,
                    of(f64::from(fled)),
                    of(f64::from(fell)),
                );
            }
        }
    }
}

/// Whether a hero of `class` and Mira, both at `level`, get from Thornwick to Reedholm by the
/// road, with a rest before the bridge.
fn reaches_reedholm(c: &Content, class: &str, level: u32, s: u64) -> bool {
    let mut g = with_mira(c, class, level, s);
    for f in [
        "keeper_down",
        "nilo_met_after",
        "thornwick_done",
        "wolves_done",
    ] {
        g.flags.insert(f.into());
    }
    let field = Field::enter("vale", &g, c);
    let mut battles = 0;
    for (from, to) in [((66, 77), (170, 94)), ((170, 94), (219, 67))] {
        for (x, y) in by_road(&field, &g, c, from, to) {
            (g.x, g.y) = (x, y);
            g.steps += 1;
            let Some(foes) = field.roll_encounter(&mut g, c) else {
                continue;
            };
            battles += 1;
            let table = field.table(c, &g, (x, y));
            let mut b = road_battle(c, &mut g, &foes, table, s * 1009 + battles);
            match b.outcome {
                Some(Outcome::Won) => {
                    b.write_back(&mut g.party);
                    g.award_xp(u64::from(b.spoils().xp), c);
                }
                Some(Outcome::Fled) => b.write_back(&mut g.party),
                _ => return false,
            }
            mend(&mut g, c);
            tend(&mut g, c);
        }
        for m in &mut g.party {
            m.restore(c);
        }
    }
    true
}

/// How many in 100 of `road_to_reedholm` should arrive: 65 at level 5 and 90 at level 6. At level
/// 6 three classes are held instead to what `road_to_reedholm` measured for them over 1000 runs,
/// less its error at 95%, so that it shows when the road gets worse for them: 89.7 less 1.9 for
/// the warrior, 75.8 less 2.6 for the mage and 74.7 less 2.7 for the priest. Measure them again
/// when what comes out on the way changes.
fn road_floor(class: &str, level: u32) -> f64 {
    match (level, class) {
        (5, _) => 65.0,
        (_, "warrior") => 87.8,
        (_, "mage") => 73.2,
        (_, "priest") => 72.0,
        _ => 90.0,
    }
}

#[test]
#[ignore = "a report for tuning, slow: cargo test --test content road_to_reedholm -- --ignored --nocapture"]
fn road_to_reedholm() {
    // From Thornwick to Reedholm by the road, for the hero and Mira at the same level, in what
    // 350 gold buys. This prints, for each level and class, how many arrive, and which fall
    // short of `road_floor`. The same runs give the same numbers until something on the road
    // or in the battles changes.
    let c = content();
    let runs: u64 = std::env::var("C2Q_RUNS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1000);
    for level in 5..=6 {
        println!("\nlevel {level}, {runs} runs a class");
        for class in &c.classes {
            let made = (0..runs)
                .filter(|&s| reaches_reedholm(&c, &class.id, level, s))
                .count();
            let share = made as f64 / runs as f64;
            let error = 196.0 * (share * (1.0 - share) / runs as f64).sqrt();
            let share = share * 100.0;
            let floor = road_floor(&class.id, level);
            let verdict = if share >= floor {
                ""
            } else if share + error >= floor {
                ": below, within the error"
            } else {
                ": BELOW"
            };
            println!(
                "  {:<15}{share:>5.1}% arrive, give or take {error:.1}; at least {floor:.1} \
                 wanted{verdict}",
                class.id
            );
        }
    }
}

/// `window` belongs to the fronts, and its words are for whoever passes in the street: no room that
/// can be entered has it on a wall, whatever its patches do.
#[test]
fn rooms_have_no_windows_seen_from_the_street() {
    let c = content();
    let entered: BTreeSet<&str> = c
        .maps
        .values()
        .flat_map(|m| m.def.warps.iter().map(|w| w.to.as_str()))
        .collect();
    let mut wrong = Vec::new();
    for (id, m) in &c.maps {
        if m.def.kind != MapKind::Interior || !entered.contains(id.as_str()) {
            continue;
        }
        let grid = m.tiles.iter().copied();
        let sets = m.sets.iter().flatten().map(|&(_, t)| t);
        let patches = m.def.patches.iter().map(|p| p.tile.as_str());
        let named = grid.chain(sets).map(|t| c.tile(t).id.as_str());
        if named.chain(patches).any(|t| t == "window") {
            wrong.push(id);
        }
    }
    assert!(wrong.is_empty(), "a window of the fronts in {wrong:?}");
}
