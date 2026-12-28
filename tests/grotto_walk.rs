//! The grotto under the shore: the walk from the sand to the Keeper's door is long, everything
//! in it is reached, and the warm pool before the door does what the wayside shrines do.

mod player;

use code2quest::app::{App, Card, CardKind, Mode};
use code2quest::field::Field;
use code2quest::game::{Dir, GameState};
use player::*;
use std::collections::{HashMap, VecDeque};

type Cell = (i32, i32);

const IN: Cell = (7, 36);
const DOOR: Cell = (23, 1);
const POOL: Cell = (25, 4);
const MIRA: &str = "If it boils, I'm getting out.";
const AGAIN: &str = "The water's still warm.";

fn game(app: &mut App) -> &mut GameState {
    &mut app.session.as_mut().unwrap().g
}

/// In the grotto with Mira, at the Ebb, coming in from the sand.
fn inside(dir: &TempDir) -> App {
    let mut app = landed(dir);
    let content = app.ctx.content.clone();
    let flags = ["night_passed", "grotto_known"].map(String::from);
    game(&mut app).flags.extend(flags);
    let gifts = ["recruit:mira".to_string(), "give:coin_pouch:1".to_string()];
    game(&mut app).apply_all(&gifts, &content);
    toughen(&mut app);
    put(&mut app, IN);
    app
}

/// On a cell of the grotto, with the place's name gone: it would take the first Confirm.
fn put(app: &mut App, (x, y): Cell) {
    app.warp("grotto", x, y);
    ticks(app, 40);
    app.session.as_mut().unwrap().banner = None;
}

/// How many steps every cell is from the way in, on foot.
fn steps(app: &App) -> HashMap<Cell, usize> {
    let s = app.session.as_ref().unwrap();
    let c = &app.ctx.content;
    let field = Field::enter("grotto", &s.g, c);
    let mut far = HashMap::from([(IN, 0)]);
    let mut queue = VecDeque::from([IN]);
    while let Some(p) = queue.pop_front() {
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            let n = (p.0 + d.delta().0, p.1 + d.delta().1);
            if !far.contains_key(&n) && field.walkable(n.0, n.1, c, &s.g) && field.joined(c, p, n) {
                far.insert(n, far[&p] + 1);
                queue.push_back(n);
            }
        }
    }
    far
}

fn beside((x, y): Cell) -> [Cell; 4] {
    [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)]
}

#[test]
fn the_way_to_the_door_is_long_and_everything_on_it_is_reached() {
    let dir = TempDir::new("grotto-walk");
    let app = inside(&dir);
    let far = steps(&app);
    let to_door = far[&DOOR];
    assert!(to_door >= 70, "only {to_door} steps to the door");

    let def = &app.ctx.content.map("grotto").def;
    let ids: Vec<&str> = def.chests.iter().map(|c| c.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "grotto_nook",
            "grotto_hollow",
            "grotto_low_west",
            "grotto_low_east"
        ]
    );
    let things = (def.chests.iter().map(|c| c.at)).chain(def.signs.iter().map(|s| s.at));
    for at in things {
        assert!(
            far.contains_key(&at) || beside(at).iter().any(|p| far.contains_key(p)),
            "{at:?} is out of reach"
        );
    }
    for side in beside(POOL) {
        assert!(far.contains_key(&side), "the pool from {side:?}");
    }
}

#[test]
fn the_two_low_chests_hold_a_feather_and_coins() {
    let dir = TempDir::new("grotto-chests");
    let mut app = inside(&dir);
    use_at(&mut app, (3, 29));
    assert!(has(&app, "kindling_feather"));

    put(&mut app, (20, 37));
    let before = gold(&app);
    use_at(&mut app, (21, 39));
    assert_eq!(gold(&app), before + 60);
    let def = &app.ctx.content.map("grotto").def;
    let coins = def.chests.iter().find(|c| c.at == (21, 39)).unwrap();
    assert!(coins.text[0].ends_with("All it says is 'bread'."));
}

#[test]
fn the_warm_pool_heals_raises_and_is_where_the_party_wakes() {
    let dir = TempDir::new("grotto-pool");
    let mut app = inside(&dir);
    for (i, from) in beside(POOL).into_iter().enumerate() {
        put(&mut app, from);
        // Mira in the coffin, the hero hurt: the pool asks all the same.
        game(&mut app).member_mut("mira").unwrap().hp = 0;
        game(&mut app).member_mut("hero").unwrap().hp = 1;
        face_and_use(&mut app, POOL);
        assert_eq!(top(&app), "talk", "{from:?}");
        // The first answer is to rest.
        let said = settle_reading(&mut app, true);
        assert!(said.contains("A warm pool among the shells."), "{said}");
        assert_eq!(said.contains(MIRA), i == 0, "{from:?}: {said}");
        assert_eq!(said.contains(AGAIN), i > 0, "{from:?}: {said}");
        let c = app.ctx.content.clone();
        for m in &game(&mut app).party {
            assert_eq!(m.hp, m.derive(&c).max_hp, "{} from {from:?}", m.id);
        }

        app.warp("coast", 15, 33);
        for m in &mut game(&mut app).party {
            m.hp = 0;
        }
        let card = Card::new(CardKind::Defeat, "Fallen", Vec::new());
        app.queue.push(Mode::Card(card));
        ticks(&mut app, 12);
        settle(&mut app);
        assert_eq!((map_id(&app), pos(&app)), ("grotto", from));
    }
}

/// Without Mira nobody speaks, and the rest counts all the same.
#[test]
fn the_warm_pool_says_nothing_of_miras_when_she_is_not_there() {
    let dir = TempDir::new("grotto-pool-alone");
    let mut app = inside(&dir);
    let g = game(&mut app);
    g.party.retain(|m| m.id != "mira");
    g.active.retain(|m| m != "mira");
    assert!(!with_mira(&app));
    let from = beside(POOL)[0];
    for again in [false, true] {
        put(&mut app, from);
        game(&mut app).member_mut("hero").unwrap().hp = 1;
        face_and_use(&mut app, POOL);
        let said = settle_reading(&mut app, true);
        assert!(said.contains("A warm pool among the shells."), "{said}");
        assert!(!said.contains(MIRA), "{said}");
        assert_eq!(said.contains(AGAIN), again, "{said}");
        assert!(flag(&app, "warm_pool_rested"), "it counts");
        let c = app.ctx.content.clone();
        let hero = game(&mut app).member_mut("hero").unwrap();
        assert_eq!(hero.hp, hero.derive(&c).max_hp);
    }
}
