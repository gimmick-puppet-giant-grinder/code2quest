//! The four side quests of Thornwick: the ring for C., the seven shells, the message in the
//! bottle and Skrimpa's golden pot. None is needed, none runs out, and each is rewarded once in
//! whatever order things are done.

mod player;

use code2quest::app::talk::Talk;
use code2quest::app::view::current_goal;
use code2quest::app::{App, Mode, demo};
use code2quest::content::script::QuestPhase;
use code2quest::game::state::Dir;
use code2quest::input::Act;
use player::*;

const QUESTS: [&str; 4] = ["for_c", "seven_shells", "sea_post", "good_pot"];
const TALK: &str = "Goodbye.";

/// Talk to someone and pick these answers in turn. Any other question gets a goodbye, where
/// there is one, or its first answer. Returns everything said.
fn ask(app: &mut App, npc: &str, answers: &[&str]) -> String {
    settle(app);
    let talk = Talk::npc(app, npc).unwrap_or_else(|| panic!("{npc} says nothing"));
    converse(app, talk, answers)
}

fn converse(app: &mut App, talk: Talk, answers: &[&str]) -> String {
    app.queue.push(Mode::Talk(Box::new(talk)));
    ticks(app, 2);
    let (mut said, mut left) = (String::new(), answers);
    for _ in 0..600 {
        ticks(app, 4);
        let Some(Mode::Talk(t)) = app.stack.last() else {
            assert!(left.is_empty(), "never asked: {left:?}\n{said}");
            settle(app);
            return said;
        };
        let page = demo::said(app);
        if !said.ends_with(&page) {
            said += &page;
        }
        let shown = demo::text(&demo::render(app, 120, 40));
        let asks = |label: &str| shown.lines().any(|l| l.contains(&format!("  {label}")));
        let on = |app: &App, label: &str| {
            let cursor = format!("{} {label}", app.ctx.theme.cursor());
            demo::text(&demo::render(app, 120, 40)).contains(&cursor)
        };
        let wanted = match left.first() {
            Some(a) if t.answers() > 0 && (asks(a) || on(app, a)) => {
                left = &left[1..];
                Some(*a)
            }
            _ if t.answers() > 0 && (asks(TALK) || on(app, TALK)) => Some(TALK),
            _ => None,
        };
        if let Some(label) = wanted {
            for n in 0.. {
                assert!(n < 12, "{label:?} is not reached");
                if on(app, label) {
                    break;
                }
                app.press(Act::Down);
                ticks(app, 1);
            }
        }
        app.press(Act::Confirm);
    }
    panic!("the talk never ends: {said}");
}

fn phase(app: &App, q: &str) -> QuestPhase {
    app.session.as_ref().unwrap().g.quest_phase(q)
}

fn count(app: &App, item: &str) -> u32 {
    app.session.as_ref().unwrap().g.count(item)
}

/// What the panel says to do for a quest.
fn goal(app: &mut App, quest: &str) -> String {
    let s = app.session.as_mut().unwrap();
    s.g.followed = Some(quest.into());
    let goal = current_goal(app, app.session.as_ref().unwrap());
    goal.expect("a quest in progress").step
}

/// Everything left on the sand of the Coast, and what each started.
fn comb_the_coast(app: &mut App) {
    for n in 1..=7 {
        let at = signs_for(app, &format!("shell_pick_{n}"));
        use_at(app, *at.first().expect("a shell on the Coast"));
    }
    assert_eq!(phase(app, "sea_post"), QuestPhase::Available);
    let at = signs_for(app, "coast_bottle");
    use_at(app, *at.first().expect("the bottle"));
    free(app);
    assert_eq!(phase(app, "sea_post"), QuestPhase::Active);
}

/// Let whatever starts by itself start, and read it.
fn free(app: &mut App) {
    settle(app);
    ticks(app, 5);
    settle(app);
}

fn set(app: &mut App, flags: &[&str]) {
    let g = &mut app.session.as_mut().unwrap().g;
    g.flags.extend(flags.iter().map(|f| f.to_string()));
}

/// The morning after the Ebb, with Mira.
fn day_two(app: &mut App) {
    set(
        app,
        &["wolves_done", "night_passed", "asked_home", "grotto_known"],
    );
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.recruit("mira", &content);
    toughen(app);
}

fn day_three(app: &mut App) {
    set(app, &["keeper_beaten", "keeper_down", "nilo_met_after"]);
}

fn go_to(app: &mut App, map: &str, at: (i32, i32)) {
    app.warp(map, at.0, at.1);
    free(app);
    // The first Confirm would only take the name of the place away.
    app.session.as_mut().unwrap().banner = None;
}

fn beat_skarrow(app: &mut App) -> String {
    toughen(app);
    let (x, y) = {
        go_to(app, "warren_hall", (6, 17));
        *triggers_for(app, "king_battle").first().expect("Skarrow")
    };
    go_to(app, "warren_hall", (x, y + 1));
    app.press(Act::Up);
    ticks(app, 12);
    let said = settle_reading(app, true);
    assert!(flag(app, "king_down"), "{said}");
    said
}

/// Every shell to its place, those the hero still has.
fn shells_home(app: &mut App) {
    for who in ["aldren", "grumbolt", "twinda"] {
        // The first words with each of them are their own.
        ask(app, who, &[]);
        ask(app, who, &["Leave the shell"]);
    }
    let table = Talk::scene(app, "empty_house_table");
    converse(app, table, &["Leave the shell"]);
}

/// All four over, and what they gave is there once.
fn all_done(app: &App) {
    for q in QUESTS {
        assert_eq!(phase(app, q), QuestPhase::Done, "{q}");
    }
    for i in ["oak_bracelet", "grumbolt_charm"] {
        assert_eq!(count(app, i), 1, "{i}");
    }
    assert_eq!(count(app, "rock_mint"), 2);
    for i in ["wooden_ring", "golden_pot"] {
        assert_eq!(count(app, i), 0, "{i}");
    }
}

#[test]
fn all_four_are_played_in_one_game() {
    let dir = TempDir::new("side-all");
    let mut app = landed(&dir);
    comb_the_coast(&mut app);
    go_out(&mut app, Dir::Up, "vale");
    enter(&mut app, "thornwick");
    use_at(&mut app, (3, 10));
    free(&mut app);
    assert_eq!(phase(&app, "for_c"), QuestPhase::Active);
    assert_eq!(goal(&mut app, "for_c"), "Find out who C. is.");

    // The first day: she would rather it were kept, and it can be shown again.
    ask(
        &mut app,
        "choppina",
        &["Show her the ring", "I'd rather keep it myself."],
    );
    assert_eq!(phase(&app, "for_c"), QuestPhase::Active);
    assert!(has(&app, "wooden_ring"));
    let said = ask(&mut app, "choppina", &["Show her the ring", "Keep it."]);
    assert!(said.contains("Side quest complete: For C."), "{said}");
    ask(&mut app, "scribbolo", &[]);
    assert_eq!(goal(&mut app, "sea_post"), "Find somebody who reads a lot");
    ask(&mut app, "scribbolo", &[]);
    assert_eq!(goal(&mut app, "sea_post"), "Go back to Scribbolo, later on");
    ask(&mut app, "skrimpa", &[]);
    assert!(has(&app, "coin_pouch"));

    // The shells have a voice only once Nilo's is heard.
    day_two(&mut app);
    free(&mut app);
    assert_eq!(phase(&app, "seven_shells"), QuestPhase::Available);
    set(&mut app, &["heard_nilo", "heard_cave"]);
    free(&mut app);
    assert_eq!(goal(&mut app, "seven_shells"), "Take the shells home (0/7)");
    ask(&mut app, "aldren", &[]);
    ask(&mut app, "aldren", &["Leave the shell"]);
    assert_eq!(goal(&mut app, "seven_shells"), "Take the shells home (4/7)");
    for who in ["grumbolt", "twinda"] {
        ask(&mut app, who, &[]);
        ask(&mut app, who, &["Leave the shell"]);
    }
    let table = Talk::scene(&mut app, "empty_house_table");
    converse(&mut app, table, &["Leave the shell"]);
    assert_eq!(goal(&mut app, "seven_shells"), "Call on Grumbolt");
    let said = ask(&mut app, "grumbolt", &[]);
    assert!(said.contains("Side quest complete: Seven Shells"), "{said}");

    day_three(&mut app);
    ask(&mut app, "scribbolo", &[]);
    assert_eq!(phase(&app, "sea_post"), QuestPhase::Active, "Mira first");
    let said = ask(&mut app, "scribbolo", &[]);
    assert!(said.contains("Post from the Sea"), "{said}");
    let said = ask(&mut app, "scribbolo", &[]);
    assert!(said.contains("put you down among the visitors"), "{said}");

    // Skrimpa: her first words to Mira, the pot turned down, and asked for again.
    ask(&mut app, "skrimpa", &[]);
    assert_eq!(phase(&app, "good_pot"), QuestPhase::Available);
    ask(&mut app, "skrimpa", &["Buy another one."]);
    assert_eq!(phase(&app, "good_pot"), QuestPhase::Available);
    ask(&mut app, "skrimpa", &["I'll bring it back."]);
    let tracks = "Follow the tracks to the hills in the south";
    assert_eq!(goal(&mut app, "good_pot"), tracks);
    let warren = app.ctx.content.map("warren").def.chests[0].at;
    go_to(&mut app, "warren", (warren.0, warren.1 + 1));
    assert_eq!(goal(&mut app, "good_pot"), "Get the pot back");
    let said = beat_skarrow(&mut app);
    assert!(said.contains("The crown rolls down"), "{said}");
    assert!(said.contains("It's a pot."), "{said}");
    assert_eq!(goal(&mut app, "good_pot"), "Take it back to Skrimpa");
    let had = gold(&app);
    let said = ask(&mut app, "skrimpa", &[]);
    assert!(said.contains("washing it twice"), "{said}");
    assert_eq!(gold(&app), had + 100);
    all_done(&app);

    // Nothing starts or pays twice.
    let had = gold(&app);
    free(&mut app);
    for who in ["choppina", "grumbolt", "scribbolo", "skrimpa"] {
        ask(&mut app, who, &[]);
    }
    all_done(&app);
    assert_eq!(gold(&app), had);
}

/// The ring shown after the Keeper, the bottle never shown before, a shell sold and bought back,
/// and Skarrow beaten before a word with Skrimpa about her pot.
#[test]
fn they_end_the_same_in_the_most_awkward_order() {
    let dir = TempDir::new("side-awkward");
    let mut app = landed(&dir);
    comb_the_coast(&mut app);
    ask(&mut app, "skrimpa", &[]);
    ask(&mut app, "skrimpa", &["Sell"]);
    assert!(flag(&app, "shell_1_sold"));
    day_two(&mut app);
    set(&mut app, &["heard_nilo", "heard_cave"]);
    free(&mut app);
    assert_eq!(
        goal(&mut app, "seven_shells"),
        "Take the shells home. Skrimpa still has some. (0/7)"
    );
    day_three(&mut app);
    let had = gold(&app);
    beat_skarrow(&mut app);
    assert!(has(&app, "golden_pot") && gold(&app) >= had);
    assert_eq!(phase(&app, "good_pot"), QuestPhase::Available);

    // Her first words, then straight to the pot, with the shell still to buy back.
    ask(&mut app, "skrimpa", &[]);
    app.session.as_mut().unwrap().g.gold = 30;
    let said = ask(&mut app, "skrimpa", &["Buy back", "Buy back"]);
    assert!(said.contains("My pot!"), "{said}");
    assert_eq!(
        gold(&app),
        100,
        "a hundred for the pot, thirty for the shell"
    );
    assert_eq!(phase(&app, "good_pot"), QuestPhase::Done);
    assert_eq!(goal(&mut app, "seven_shells"), "Take the shells home (0/7)");
    shells_home(&mut app);
    ask(&mut app, "grumbolt", &[]);
    assert_eq!(phase(&app, "seven_shells"), QuestPhase::Done);

    // The bottle is shown after Mira is written down, then read.
    for says in ["There we are: Mira.", "six, counting the two", "one word"] {
        let said = ask(&mut app, "scribbolo", &[]);
        assert!(said.contains(says), "{says}: {said}");
    }
    go_to(&mut app, "thornwick", (45, 50));
    use_at(&mut app, (3, 10));
    free(&mut app);
    assert_eq!(phase(&app, "for_c"), QuestPhase::Active);
    ask(&mut app, "choppina", &["Show her the ring", "Keep it."]);
    all_done(&app);
}

/// A game from before these quests: the ring, the bottle and Nilo's voice are already there.
/// Each starts once, all together, and what was already given is not given again.
#[test]
fn a_game_that_already_has_everything_starts_each_once() {
    let dir = TempDir::new("side-old");
    let mut app = landed(&dir);
    day_two(&mut app);
    day_three(&mut app);
    set(&mut app, &["heard_nilo", "bottle_found", "king_down"]);
    let g = &mut app.session.as_mut().unwrap().g;
    g.add_item("wooden_ring", 1);
    g.add_item("bottle_message", 1);
    app.autosave(true);
    let mut app = reopen(app, &dir, 0);
    ticks(&mut app, 60);
    let said = settle_reading(&mut app, true);
    // A page still being written is read again once it is whole.
    let mut lines: Vec<&str> = said.lines().collect();
    lines.dedup();
    for title in ["For C.", "Seven Shells", "Post from the Sea"] {
        let new = format!("New side quest: {title}");
        assert_eq!(lines.iter().filter(|l| **l == new).count(), 1, "{said}");
    }
    app.autosave(true);
    let mut app = reopen(app, &dir, 0);
    ticks(&mut app, 60);
    assert_eq!(settle_reading(&mut app, true), "", "once");

    // Skarrow was beaten before there was a pot to take: it is still on his throne.
    go_to(&mut app, "warren_hall", (18, 3));
    let throne = signs_for(&app, "king_pot")[0];
    use_at(&mut app, throne);
    assert!(has(&app, "golden_pot"));
    app.session.as_mut().unwrap().g.facing = Dir::Up;
    app.press(Act::Confirm);
    settle(&mut app);
    assert_eq!(count(&app, "golden_pot"), 1, "once");

    // One that had given the ring and has the charm is not asked for either.
    let dir = TempDir::new("side-old-given");
    let mut app = landed(&dir);
    set(&mut app, &["heard_nilo", "charm_given", "bottle_found"]);
    let g = &mut app.session.as_mut().unwrap().g;
    g.add_item("oak_bracelet", 1);
    g.add_item("grumbolt_charm", 1);
    free(&mut app);
    for q in ["for_c", "seven_shells"] {
        assert_eq!(phase(&app, q), QuestPhase::Available, "{q}");
    }
}

/// The one to follow is chosen in the journal, among a main quest and a side one that are the
/// game's own.
#[test]
fn a_main_and_a_side_quest_share_the_panel_and_the_journal() {
    let dir = TempDir::new("side-panel");
    let mut app = landed(&dir);
    let content = app.ctx.content.clone();
    let g = &mut app.session.as_mut().unwrap().g;
    g.start_quest("where_is_nilo", &content);
    g.time.advance(30);
    g.add_item("wooden_ring", 1);
    ticks(&mut app, 3);
    let said = settle_reading(&mut app, true);
    assert!(said.contains("New side quest: For C."), "{said}");
    let screen = |app: &App| demo::text(&demo::render(app, 160, 45));
    let panel = |app: &App| {
        let lines = screen(app);
        let side = lines
            .lines()
            .map(|l| l.chars().skip(128).collect::<String>());
        side.collect::<Vec<_>>().join("\n")
    };
    let shown = panel(&app);
    assert!(
        shown.contains("Side quest") && shown.contains("For C."),
        "{shown}"
    );
    app.press(Act::Journal);
    // The main quest comes first.
    let shown = screen(&app);
    assert!(
        shown.contains("Main quest") && shown.contains("Where's Nilo?"),
        "{shown}"
    );
    app.press(Act::Down);
    let shown = screen(&app);
    assert!(shown.contains("Side quest"), "{shown}");
    assert!(
        !shown.contains("Choppina"),
        "nobody says who C. is\n{shown}"
    );
    app.press(Act::Up);
    app.press(Act::Confirm);
    app.press(Act::Cancel);
    let shown = panel(&app);
    assert!(
        shown.contains("Main quest") && shown.contains("Nilo"),
        "{shown}"
    );
}
