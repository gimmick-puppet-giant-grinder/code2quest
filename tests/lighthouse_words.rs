//! Few things speak in the lighthouse: only what tells of the family or of the story. The rest
//! of the furniture is there to be seen, and pressing Confirm on it does nothing.

mod player;

use code2quest::app::App;
use player::*;

type Cell = (i32, i32);

/// Each floor, where its stairs leave the hero, and what speaks on it: the cell, the tile
/// drawn there by day, and the scene or the first words of the sign.
type Floor = (
    &'static str,
    Cell,
    &'static [(Cell, &'static str, &'static str)],
);

const FLOORS: [Floor; 5] = [
    (
        "lighthouse",
        (6, 2),
        &[
            ((10, 3), "lh_bookshelf", "book"),
            ((2, 5), "table_long_n", "table"),
            ((2, 6), "table_long_s", "table"),
            ((3, 5), "chair_side_l", "table"),
            ((3, 6), "chair_side_l", "table"),
            ((4, 2), "lh_hearth", "hearth"),
            ((10, 7), "plant", "plant"),
            ((11, 5), "sea_chart", "A chart of the sea"),
            ((11, 6), "compass_wall", "compass_wall"),
            // Only the morning after: the broken cups and the three under their blankets.
            ((4, 5), "lh_floor_flag", "crockery"),
            ((3, 3), "lh_floor_flag", "covered_body"),
            ((7, 3), "floor_wood", "covered_body"),
            ((4, 6), "lh_floor_flag", "covered_body"),
        ],
    ),
    (
        "lighthouse_upstairs",
        (8, 4),
        &[
            ((4, 2), "bed_head", "sleep"),
            ((4, 3), "bed", "sleep"),
            ((2, 3), "lh_desk", "My desk. IGNIS"),
            ((11, 6), "lh_bookshelf", "Stories about the lands"),
        ],
    ),
    (
        "lighthouse_parents",
        (8, 4),
        &[
            ((2, 4), "bed", "parents_bed"),
            ((3, 4), "bed", "parents_bed"),
            ((11, 6), "sea_chest", "parents_chest"),
        ],
    ),
    (
        "lighthouse_gran",
        (8, 4),
        &[
            ((7, 2), "stair_gramps_w", "grandpa_door"),
            ((8, 2), "stair_gramps_e", "grandpa_door"),
            ((1, 5), "bed_head", "gran_bed"),
            ((1, 6), "bed", "gran_bed"),
            ((2, 5), "sea_chest", "gran_chest"),
            ((4, 2), "lh_bookshelf", "Gran's books"),
            ((4, 6), "lectern", "Gran's lectern"),
        ],
    ),
    (
        "lighthouse_attic",
        (7, 4),
        &[
            ((5, 2), "wardrobe", "wardrobe"),
            ((2, 3), "lh_desk_dusty", "grandpa_desk"),
            ((4, 3), "bed", "Grandpa's bed"),
            ((9, 7), "sea_chest", "Ropes, hooks"),
        ],
    ),
];

fn go_to(app: &mut App, map: &str, at: Cell) {
    app.warp(map, at.0, at.1);
    settle(app);
    // While the name of the place is on screen, Confirm only takes it away.
    app.session.as_mut().unwrap().banner = None;
}

fn tile_at(app: &App, (x, y): Cell) -> String {
    let field = &app.session.as_ref().unwrap().field;
    let tile = field.tile(x, y).expect("inside the map");
    app.ctx.content.tile(tile).id.clone()
}

#[test]
fn only_what_tells_something_speaks_and_each_sign_is_on_its_own_thing() {
    let dir = TempDir::new("speaks");
    let mut app = new_game(&dir);
    for (map, from, speaks) in FLOORS {
        go_to(&mut app, map, from);
        for &(at, tile, _) in speaks {
            assert_eq!(tile_at(&app, at), tile, "{map} {at:?}");
        }
        let mut want: Vec<(Cell, &str)> = speaks.iter().map(|&(at, _, says)| (at, says)).collect();
        let c = &app.ctx.content;
        let def = &c.map(map).def;
        for s in &def.signs {
            let says = match &s.scene {
                Some(scene) => scene.clone(),
                None => s.text[0].clone(),
            };
            let i = want
                .iter()
                .position(|(at, w)| *at == s.at && says.starts_with(w));
            let i = i.unwrap_or_else(|| panic!("{map} {:?} should say nothing: {says}", s.at));
            want.remove(i);
        }
        assert!(want.is_empty(), "{map}: no sign for {want:?}");
        // Nor does any other thing speak for being of its kind.
        for t in def.legend.values() {
            assert!(!c.examine.contains_key(t), "{map}: every {t} speaks");
        }
    }
}

#[test]
fn confirm_on_the_rest_of_the_furniture_does_nothing() {
    for flags in [&[][..], &["bedtime", "massacre", "saw_family"][..]] {
        let dir = TempDir::new("silent");
        let mut app = new_game(&dir);
        for f in flags {
            app.session.as_mut().unwrap().g.flags.insert(f.to_string());
        }
        for (map, from, at) in [
            ("lighthouse", (6, 2), (9, 5)),
            ("lighthouse_upstairs", (8, 4), (2, 7)),
            ("lighthouse_upstairs", (8, 4), (1, 5)),
            ("lighthouse_parents", (8, 4), (2, 7)),
            ("lighthouse_gran", (8, 4), (2, 3)),
        ] {
            go_to(&mut app, map, from);
            face_and_use(&mut app, at);
            assert_eq!(top(&app), "explore", "{flags:?}, {map} {at:?}");
        }
    }
}

/// Grandpa's compass hangs in the kitchen and spins; the morning after it is still.
/// (tests/keepsakes.rs has the hero take it off the wall.)
#[test]
fn the_compass_spins_then_stops() {
    for (flags, tile, says) in [
        (&[][..], "compass_wall", "never makes up its mind"),
        (
            &["bedtime", "massacre", "saw_family"][..],
            "compass_wall_still",
            "isn't spinning any more",
        ),
    ] {
        let dir = TempDir::new("compass");
        let mut app = new_game(&dir);
        for f in flags {
            app.session.as_mut().unwrap().g.flags.insert(f.to_string());
        }
        go_to(&mut app, "lighthouse", (6, 2));
        assert_eq!(tile_at(&app, (11, 6)), tile);
        let drawn = app.ctx.art.sprites.get(tile).unwrap().frames.len();
        if flags.is_empty() {
            assert!(drawn > 1, "{tile}: the needle turns, {drawn} drawings");
            assert!(app.ctx.content.anims.contains_key(tile), "{tile} moves");
        } else {
            assert_eq!(drawn, 1, "{tile}: the needle is still");
            assert!(!app.ctx.content.anims.contains_key(tile), "{tile} rests");
        }
        face_and_use(&mut app, (11, 6));
        let said = settle_reading(&mut app, true);
        let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(said.contains(says), "{flags:?}: {said}");
    }
}

/// What lies on the floor the morning after, and the blankets, never change the floor: under
/// every cell of the lighthouse the ground looks as it did the day before, in every state.
#[test]
fn the_floor_stays_the_rooms_own_in_every_state() {
    let morning = ["bedtime", "massacre", "saw_family", "grandpa_clothes"];
    let boat = [&morning[..], &["take_boat"]].concat();
    let farewell = [&boat[..], &["farewell"]].concat();
    let compass = [&farewell[..], &["compass_taken"]].concat();
    let states: [&[&str]; 5] = [&["bedtime"], &morning, &boat, &farewell, &compass];
    let look = |flags: &[&str], map: &str, from: Cell| -> Vec<(Cell, String)> {
        let dir = TempDir::new("floors");
        let mut app = new_game(&dir);
        let g = &mut app.session.as_mut().unwrap().g;
        g.flags.extend(flags.iter().map(|f| f.to_string()));
        app.warp(map, from.0, from.1);
        let c = &app.ctx.content;
        let field = &app.session.as_ref().unwrap().field;
        let cells = (0..field.height).flat_map(|y| (0..field.width).map(move |x| (x, y)));
        cells
            .map(|(x, y)| {
                let ground = field.ground_under(c, x, y).expect("a floor");
                ((x, y), c.tile(ground).sprite.clone())
            })
            .collect()
    };
    for (map, from, _) in FLOORS {
        let day = look(&[], map, from);
        for flags in states {
            for (was, is) in day.iter().zip(look(flags, map, from)) {
                assert_eq!(*was, is, "{map}, {flags:?}");
            }
        }
    }
    let day = look(&[], "lighthouse", (6, 2));
    for (at, floor) in [
        ((4, 5), "lh_floor_flag"),
        ((4, 6), "lh_floor_flag"),
        ((3, 3), "lh_floor_flag"),
        ((7, 3), "floor_wood"),
    ] {
        assert!(day.contains(&(at, floor.to_string())), "{at:?}: {floor}");
    }
}
