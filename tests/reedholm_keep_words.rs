//! What there is to read in Reedholm's keep: each text from a free cell, in both languages, and
//! nothing else says anything.

mod player;

use code2quest::app::App;
use code2quest::assets::Assets;
use code2quest::content::Content;
use code2quest::lang::Lang;
use code2quest::render::Art;
use player::*;

type Cell = (i32, i32);

/// The cells of each thing, and what it says in English and in Italian.
const WORDS: [(&[Cell], &str, &str); 10] = [
    (
        &[(15, 2)],
        "A pair of enormous boots, still wet. Nobody has the courage to move them.",
        "Un paio di stivali enormi, ancora bagnati. Nessuno ha il coraggio di spostarli.",
    ),
    (
        &[(14, 2)],
        "The cushion is worn on one side only. The king sat crooked.",
        "Il cuscino è consumato da una parte sola. Il re si sedeva storto.",
    ),
    (
        &[(24, 4)],
        "A silver cup. It is polished, and it is empty.",
        "Una coppa d'argento. È lucida, ed è vuota.",
    ),
    (
        &[(4, 1), (5, 1)],
        "A heron on one leg. Either it isn't finished, or it is very accurate.",
        "Un airone su una zampa sola. O non è finito, o è molto preciso.",
    ),
    (
        &[(3, 3)],
        "A lute. One string is new. The others are as old as the lute.",
        "Un liuto. Una corda è nuova. Le altre hanno l'età del liuto.",
    ),
    (
        &[(2, 3)],
        "An armchair turned to the window. From here you can see the whole quay.",
        "Una poltrona girata verso la finestra. Da qui si vede tutto il molo.",
    ),
    (
        &[(2, 18)],
        "The oven is still warm. They bake one loaf too many, out of habit.",
        "Il forno è ancora caldo. Ne cuociono una pagnotta in più, per abitudine.",
    ),
    (
        &[(1, 28), (2, 28), (6, 28), (7, 28)],
        "Smoked eel. Eel in oil. Eel. The last jar is labelled \"Guess\".",
        "Anguilla affumicata. Anguilla sott'olio. Anguilla. Sull'ultimo barattolo c'è scritto: \"Indovina\".",
    ),
    (
        &[(26, 27), (27, 27)],
        "A map of the lake, covered in notes. In one corner: \"Poor fishing here. Don't tell Tobb.\"",
        "Una mappa del lago, piena di appunti. In un angolo: \"Qui si pesca male. Non dirlo a Tobb.\"",
    ),
    (
        &[(27, 29)],
        "It is locked. There is a note on the lid: \"Forty-one keys, and it isn't any of those. A.\"",
        "È chiuso. Sul coperchio c'è un biglietto: \"Quarantuno chiavi, e non è nessuna di quelle. A.\"",
    ),
];

#[test]
fn everything_written_in_the_keep_is_read_from_a_free_cell() {
    let dir = TempDir::new("keep-words");
    let mut app: App = landed(&dir);
    app.warp("reedholm_keep", 14, 33);
    settle(&mut app);
    let signs = app.ctx.content.map("reedholm_keep").def.signs.clone();
    let mut left: Vec<Cell> = signs.iter().map(|s| s.at).collect();
    for (cells, english, _) in WORDS {
        for &at in cells {
            // Nothing read yet: furniture that has been says something else, on both halves.
            let g = &mut app.session.as_mut().unwrap().g;
            g.flags.retain(|f| !f.starts_with("touched:"));
            face_and_use(&mut app, at);
            let s = app.session.as_ref().unwrap();
            let here = (s.g.x, s.g.y);
            assert_eq!(top(&app), "talk", "{at:?} from {here:?} says nothing");
            assert!(s.field.walkable(here.0, here.1, &app.ctx.content, &s.g));
            let said = settle_reading(&mut app, true);
            let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
            let start: String = english.chars().take(20).collect();
            assert!(said.contains(&start), "{at:?}: {said}");
            left.retain(|c| *c != at);
        }
    }
    assert!(left.is_empty(), "signs of no thing listed: {left:?}");
}

#[test]
fn the_words_are_whole_in_both_languages() {
    let a = Assets::embedded();
    let art = Art::load(&a).expect("art loads");
    for lang in [Lang::En, Lang::It] {
        let c = Content::load_lang(&a, &art, lang).unwrap_or_else(|e| panic!("{}", e.join("\n")));
        let signs = &c.map("reedholm_keep").def.signs;
        for (cells, english, italian) in WORDS {
            let want = if lang == Lang::It { italian } else { english };
            for at in cells {
                let sign = signs.iter().find(|s| s.at == *at).expect("a sign");
                assert_eq!(sign.text, [want], "{at:?}");
            }
        }
    }
}
