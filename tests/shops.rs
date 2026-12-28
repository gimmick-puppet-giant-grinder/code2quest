//! The shops of Reedholm, the king's city: nothing sold in Thornwick, and in each kind of
//! gear something better than any other shop sells, at prices the party can come to.

use code2quest::assets::Assets;
use code2quest::content::{Content, ItemKind};
use code2quest::render::Art;
use std::collections::BTreeSet;

const CITY: [&str; 3] = [
    "reedholm_apothecary",
    "reedholm_armoury",
    "reedholm_boatwright",
];

fn content() -> Content {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    Content::load(&a, &art).unwrap_or_else(|e| panic!("{}", e.join("\n")))
}

fn wares<'c>(c: &'c Content, shops: &[&str]) -> BTreeSet<&'c str> {
    shops
        .iter()
        .flat_map(|s| c.shops[*s].items.iter().map(String::as_str))
        .collect()
}

#[test]
fn the_city_sells_nothing_from_thornwick_and_seven_things_quill_has() {
    let c = content();
    let city = wares(&c, &CITY);
    let thornwick = wares(&c, &["pell_provisions", "brannock_forge"]);
    assert!(
        city.is_disjoint(&thornwick),
        "{:?}",
        city.intersection(&thornwick)
    );
    // Feathers to bring the fallen back: nobody should have to walk back to the Archive. And
    // the weapons at about 300 gold: Quill waits at the Archive, which is shut.
    let quill = wares(&c, &["quill_wares"]);
    assert_eq!(
        city.intersection(&quill).copied().collect::<Vec<_>>(),
        [
            "flanged_mace",
            "iron_knuckles",
            "kindling_feather",
            "militia_saber",
            "rune_rod",
            "thorn_spear",
            "yew_bow"
        ]
    );
}

#[test]
fn the_armoury_beats_every_other_shop_in_each_kind_of_gear() {
    let c = content();
    // The travelling merchants' shops are left out, read from the nomads' data: they sell
    // elemental pieces meant to sit above the city's armoury, as rare wares from the road.
    let nomads: Vec<&str> = c
        .nomads
        .iter()
        .flat_map(|n| n.merchant.iter().map(|m| m.id.as_str()))
        .collect();
    let elsewhere: BTreeSet<&str> = c
        .shops
        .keys()
        .filter(|s| !CITY.contains(&s.as_str()) && !nomads.contains(&s.as_str()))
        .flat_map(|s| c.shops[s].items.iter().map(String::as_str))
        .collect();
    for id in &c.shops["reedholm_armoury"].items {
        let it = &c.items[id];
        // The same kind: a weapon of the same class, or armour for the same slot and weight.
        // The very same piece, sold by both, is not better than itself.
        let same = |o: &&&str| {
            if **o == id.as_str() {
                return false;
            }
            let o = &c.items[**o];
            o.kind == it.kind && o.class == it.class && o.slot == it.slot
        };
        let best = elsewhere
            .iter()
            .filter(same)
            .map(|o| {
                let o = &c.items[*o];
                match it.kind {
                    ItemKind::Weapon => o.attack.max(o.magic),
                    _ => o.defense,
                }
            })
            .max()
            .unwrap_or(0);
        let ours = match it.kind {
            ItemKind::Weapon => it.attack.max(it.magic),
            _ => it.defense,
        };
        assert!(
            ours > best,
            "{id}: {ours} is no better than {best} elsewhere"
        );
    }
}

/// Before the grotto a hero has about 200 gold: whatever the class, one weapon of Grunk's is
/// better than the one it starts with, and within reach.
#[test]
fn grunk_has_a_better_weapon_for_every_class_at_150_gold_or_less() {
    let c = content();
    for class in &c.classes {
        let first = class
            .starting_gear
            .iter()
            .map(|i| &c.items[i])
            .find(|i| i.kind == ItemKind::Weapon)
            .expect("a starting weapon");
        let better = c.shops["grunk_forge"].items.iter().any(|w| {
            let w = &c.items[w];
            class.weapons.contains(w.class.as_ref().unwrap())
                && w.price <= 150
                && w.attack >= first.attack
                && w.magic >= first.magic
                && w.attack + w.magic > first.attack + first.magic
        });
        assert!(better, "{}: nothing better than {}", class.id, first.id);
    }
}

/// The weapons and what they cost, as the shops of the city sell them.
#[test]
fn the_city_asks_what_was_agreed() {
    let c = content();
    let prices = [
        ("reedguard_blade", 550),
        ("boatwright_axe", 475),
        ("heron_spear", 410),
        ("keep_maul", 475),
        ("stillwater_staff", 550),
        ("gutting_knife", 325),
        ("reed_longbow", 425),
        ("tideiron_knuckles", 425),
        ("militia_saber", 320),
        ("ice_axe", 300),
        ("thorn_spear", 280),
        ("flanged_mace", 300),
        ("rune_rod", 320),
        ("yew_bow", 290),
        ("iron_knuckles", 290),
        ("lakeguard_mail", 725),
        ("eelskin_coat", 390),
        ("mistweave_robe", 490),
        ("lakeguard_helm", 320),
        ("keep_shield", 360),
        ("oilskin_hood", 225),
        ("boatmans_knot", 160),
        ("wind_ribbon", 160),
        ("lake_tonic", 60),
        ("still_dew", 75),
        ("marsh_salve", 30),
        ("tide_flask", 35),
    ];
    for (id, price) in prices {
        assert_eq!(c.items[id].price, price, "{id}");
        assert!(wares(&c, &CITY).contains(id), "{id} is sold in the city");
    }
}

/// The party comes to the city with a few hundred gold: whatever the class, the armoury has a
/// weapon better than any of Thornwick's at 325 gold or less.
#[test]
fn the_armoury_has_a_better_weapon_for_every_class_at_325_gold_or_less() {
    let c = content();
    let thornwick = wares(&c, &["grunk_forge", "skrimpa_goods", "bucklara_armour"]);
    for class in &c.classes {
        let wields = |i: &&code2quest::content::ItemDef| {
            i.kind == ItemKind::Weapon && class.weapons.contains(i.class.as_ref().unwrap())
        };
        let old: Vec<_> = thornwick
            .iter()
            .map(|i| &c.items[*i])
            .filter(wields)
            .collect();
        assert!(!old.is_empty(), "{}", class.id);
        // Better at what the class strikes with: magic for a staff, attack for the rest.
        let better = c.shops["reedholm_armoury"]
            .items
            .iter()
            .map(|i| &c.items[i])
            .filter(wields)
            .filter(|w| w.price <= 325)
            .any(|w| {
                let power = |i: &code2quest::content::ItemDef| (i.attack + i.magic, i.magic);
                old.iter().all(|o| {
                    let (new, was) = (power(w), power(o));
                    let magic = w.magic > 0;
                    new.0 > was.0 && (!magic || new.1 > was.1)
                })
            });
        assert!(better, "{}: nothing better at 325 gold", class.id);
    }
}

/// What the first monsters leave behind is worth 30 gold to any shop, and no shop sells it.
#[test]
fn the_monsters_charms_sell_for_thirty_gold() {
    let c = content();
    let sold: BTreeSet<&str> = (c.shops.values())
        .flat_map(|s| s.items.iter().map(String::as_str))
        .collect();
    for (enemy, charm, chance) in [
        ("squawklepto", "gullrak_feather", 0.04),
        ("boingoar", "boingoar_thorn", 0.04),
        ("strawjack", "scarecrow_button", 0.05),
        ("nessalt", "salt_tear", 0.05),
        ("howlgrima", "milk_tooth", 1.0),
    ] {
        let paid = f64::from(c.items[charm].price) * c.formulas.sell_ratio;
        assert_eq!(paid, 30.0, "{charm}");
        assert!(!sold.contains(charm), "{charm}");
        let drop = c.enemy(enemy).drops.iter().find(|d| d.item == charm);
        assert_eq!(drop.expect("it drops it").chance, chance, "{enemy}");
    }
}
