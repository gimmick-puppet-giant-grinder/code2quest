//! Quests nobody asks for: they start by themselves, once, with what the party has found or
//! understood, and the journal does not say who they are from. And two things an objective can
//! do: count flags, and say something else while a condition holds.

use code2quest::app::view::current_goal;
use code2quest::app::{App, Ctx, Mode, demo};
use code2quest::assets::Assets;
use code2quest::content::script::QuestPhase;
use code2quest::content::{Content, TextWhen};
use code2quest::input::Act;
use code2quest::render::Art;

const FOUND: &str = "rook_remedy";

/// The village with no quest taken on, and one that starts by itself: "zz_heard" starts it, and
/// two flags out of three end its only objective.
fn village() -> App {
    let mut ctx = Ctx::boot(None).expect("content loads");
    for n in ctx.content.npcs.values_mut() {
        n.parked = false;
    }
    for q in ctx.content.quests.values_mut() {
        q.starts_when.clear();
    }
    let q = ctx.content.quests.get_mut(FOUND).unwrap();
    q.found = true;
    q.starts_when = vec!["flag:zz_heard".into(), "!flag:zz_late".into()];
    q.objectives.truncate(1);
    let o = &mut q.objectives[0];
    o.text = "Take them home".into();
    o.text_when = vec![TextWhen {
        when: vec!["flag:zz_sold".into()],
        text: "Take them home. One was sold.".into(),
    }];
    o.done = "flags:zz_a|zz_b|zz_c".into();
    o.count = 2;
    let mut app = demo::village(ctx);
    app.session.as_mut().unwrap().g.quests.clear();
    ticks(&mut app, 5);
    app
}

fn ticks(app: &mut App, n: u32) {
    for _ in 0..n {
        app.tick();
    }
}

fn set(app: &mut App, flag: &str) {
    let s = app.session.as_mut().unwrap();
    s.g.flags.insert(flag.into());
    s.g.update_quests(&app.ctx.content);
}

fn phase(app: &App) -> QuestPhase {
    app.session.as_ref().unwrap().g.quest_phase(FOUND)
}

fn step(app: &App) -> String {
    let goal = current_goal(app, app.session.as_ref().unwrap());
    goal.expect("a quest in progress").step
}

fn talking(app: &App) -> bool {
    matches!(app.stack.last(), Some(Mode::Talk(_)))
}

/// Everything said until the map is back.
fn read(app: &mut App) -> String {
    let mut said = String::new();
    for _ in 0..50 {
        ticks(app, 60);
        if !talking(app) {
            return said;
        }
        said += &demo::said(app);
        app.press(Act::Confirm);
    }
    panic!("the talk never ended: {said}");
}

#[test]
fn a_quest_nobody_asks_for_starts_once_when_the_party_is_free() {
    let mut app = village();
    assert_eq!(phase(&app), QuestPhase::Available);

    // Not over a menu: it waits for the map.
    app.press(Act::Menu);
    set(&mut app, "zz_heard");
    ticks(&mut app, 10);
    assert_eq!(phase(&app), QuestPhase::Available);
    app.press(Act::Cancel);
    ticks(&mut app, 3);
    assert_eq!(phase(&app), QuestPhase::Active);
    let title = app.ctx.content.quests[FOUND].title.clone();
    let said = read(&mut app);
    assert!(said.contains(&title), "{said}");
    ticks(&mut app, 60);
    assert!(!talking(&app), "said once");

    // Over in any way, it does not start again.
    for over in [QuestPhase::Done, QuestPhase::Failed] {
        let g = &mut app.session.as_mut().unwrap().g;
        g.quests.get_mut(FOUND).unwrap().phase = Some(over);
        ticks(&mut app, 60);
        assert_eq!(phase(&app), over);
        assert!(!talking(&app));
    }
}

#[test]
fn it_does_not_start_when_it_is_too_late_or_its_person_is_away() {
    let mut app = village();
    set(&mut app, "zz_late");
    set(&mut app, "zz_heard");
    ticks(&mut app, 10);
    assert_eq!(phase(&app), QuestPhase::Available);

    let mut app = village();
    let giver = app.ctx.content.quests[FOUND].giver.clone();
    app.ctx.content.npcs.get_mut(&giver).unwrap().parked = true;
    set(&mut app, "zz_heard");
    ticks(&mut app, 10);
    assert_eq!(phase(&app), QuestPhase::Available);
}

#[test]
fn an_objective_counts_flags_and_its_words_follow_the_story() {
    let mut app = village();
    // One was already set before the quest: it counts.
    set(&mut app, "zz_b");
    set(&mut app, "zz_heard");
    ticks(&mut app, 3);
    read(&mut app);
    assert_eq!(step(&app), "Take them home (1/2)");
    set(&mut app, "zz_sold");
    assert_eq!(step(&app), "Take them home. One was sold. (1/2)");
    app.press(Act::Journal);
    let shown = demo::text(&demo::render(&app, 160, 45));
    assert!(shown.contains("One was sold."), "{shown}");
    app.press(Act::Cancel);
    app.session.as_mut().unwrap().g.flags.remove("zz_sold");
    assert_eq!(step(&app), "Take them home (1/2)");
    set(&mut app, "zz_c");
    let g = &app.session.as_ref().unwrap().g;
    let id = &app.ctx.content.quests[FOUND].objectives[0].id;
    assert!(g.objective_done(FOUND, id, &app.ctx.content));
}

#[test]
fn the_journal_does_not_say_who_a_found_quest_is_from() {
    let mut app = village();
    set(&mut app, "zz_heard");
    ticks(&mut app, 3);
    read(&mut app);
    let giver = app.ctx.content.quests[FOUND].giver.clone();
    let from = format!("From {}", app.ctx.content.npcs[&giver].name);
    app.press(Act::Journal);
    let shown = demo::text(&demo::render(&app, 160, 45));
    assert!(!shown.contains(&from), "{shown}");
    app.ctx.content.quests.get_mut(FOUND).unwrap().found = false;
    let shown = demo::text(&demo::render(&app, 160, 45));
    assert!(shown.contains(&from), "{shown}");
}

#[test]
fn mistakes_in_these_fields_are_found() {
    let load = |lines: &str, done: &str| {
        let quest = format!(
            "[[quest]]\nid = \"zz_quest\"\ntitle = \"T\"\nkind = \"side\"\ngiver = \"grumbolt\"\n\
             description = \"D\"\n{lines}\nobjectives = [{{ id = \"o\", text = \"O\", {done} }}]\n"
        );
        let files = Assets::embedded()
            .under("", "")
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .chain([("data/quests/zz_test.toml".to_string(), quest)])
            .collect::<Vec<_>>();
        let assets = Assets::from_files(files);
        let art = Art::load(&assets).expect("art loads");
        Content::load(&assets, &art).err().unwrap_or_default()
    };
    let good = "done = \"flags:a|b\", count = 2";
    assert!(load("starts_when = [\"flag:a\"]", good).is_empty());
    for (lines, done, what) in [
        (
            "",
            "done = \"flags:a|b\", count = 3",
            "lists 2 flags and wants 3",
        ),
        ("starts_when = [\"flagg:a\"]", good, "quest zz_quest: "),
        (
            "",
            "done = \"flag:a\", text_when = [{ when = [\"flagg:a\"], text = \"X\" }]",
            "quest zz_quest: text_when: ",
        ),
    ] {
        let errors = load(lines, done);
        assert!(
            errors.iter().any(|e| e.contains(what)),
            "{what}: {errors:#?}"
        );
    }
}
