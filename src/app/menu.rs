//! The pause menu and its pages, plus the settings screen. Every change goes through a
//! `GameState` method; the menu only chooses and shows the result.

use super::coffin::scene_waits;
use super::kit::{
    AMBER, CARD, CARD_HI, EDGE, LINE, SEA, bar, big_text, cap, coffin_icon, hp_color,
    in_the_coffin, key_cap, member_face, on, style, wrap,
};
use super::options::{Section, SettingsUi};
use super::talk::Talk;
use super::town::{Prompt, PromptKind};
use super::{App, Flow, Mode, view};
use crate::content::script::QuestPhase;
use crate::content::{ItemKind, SkillKind, Slot, Target};
use crate::input::Act;
use crate::lang::{tr, trf};
use crate::render::png::{CH, CW};
use crate::render::{Canvas, Rgb};
use crate::ui::icons::{Icon, ink as icon_ink};
use crate::ui::{self, DIM, GOLD, GREEN, INK, LEMON, PANEL, RED, RUNE, SKY, TEXT, VIOLET};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear};
use ratatui::widgets::{Paragraph, Widget, Wrap};

/// A page of the menu. The list on the left shows them all in three groups; the page of the
/// entry chosen there shows on the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Items,
    Equip,
    Skills,
    Status,
    Formation,
    Quests,
    Codex,
    Bestiary,
    People,
    World,
    Map,
    Save,
    Settings,
    Keys,
    Guide,
    Quit,
}

/// The pages in the order of the list, and where each group starts.
const PAGES: [Page; 16] = [
    Page::Items,
    Page::Equip,
    Page::Skills,
    Page::Status,
    Page::Formation,
    Page::Quests,
    Page::Codex,
    Page::Bestiary,
    Page::People,
    Page::World,
    Page::Map,
    Page::Save,
    Page::Settings,
    Page::Keys,
    Page::Guide,
    Page::Quit,
];
const GROUP_STARTS: [usize; 3] = [0, 5, 11];

fn group_title(k: usize) -> &'static str {
    match k {
        0 => tr("Party"),
        1 => tr("Journal"),
        _ => tr("Game"),
    }
}

impl Page {
    fn label(self) -> &'static str {
        match self {
            Page::Items => tr("Items"),
            Page::Equip => tr("Equipment"),
            Page::Skills => tr("Skills"),
            Page::Status => tr("Status"),
            Page::Formation => tr("Formation"),
            Page::Quests => tr("Quests"),
            Page::Codex => tr("Codex"),
            Page::Bestiary => tr("Bestiary"),
            Page::People => tr("People"),
            Page::World => tr("World"),
            Page::Map => tr("Map"),
            Page::Save => tr("Save"),
            Page::Settings => tr("Settings"),
            Page::Keys => tr("Keys"),
            Page::Guide => tr("How to play"),
            Page::Quit => tr("Quit to title"),
        }
    }

    /// One line under the page's title: what the page is for.
    fn subtitle(self) -> &'static str {
        match self {
            Page::Items => tr("What the party carries. Choose one to use it, or to read about it."),
            Page::Equip => tr("What each companion wears and wields."),
            Page::Skills => {
                tr("What each companion has learned. Healing works outside battle too.")
            }
            Page::Status => tr("Who your companions are and how they have grown."),
            Page::Formation => tr("Who walks in front, and who waits in reserve."),
            Page::Quests => tr("What you have taken on, and how it ended."),
            Page::Codex => tr("What you have read and heard on your way."),
            Page::Bestiary => tr("The creatures you have met, and what fighting them taught you."),
            Page::People => tr("The people you have met, and how things stand with them."),
            Page::World => tr("The powers of the land, and where you stand with each."),
            Page::Map => tr("Where you are, and what lies around you."),
            Page::Save => tr("Choose a slot. Saving over a full slot asks first."),
            Page::Settings => {
                tr("Changes are saved at once, and they stay the same in every save.")
            }
            Page::Keys => tr("What each key does."),
            Page::Guide => tr("The keys to walk, talk and open the menu."),
            Page::Quit => tr("Back to the title screen."),
        }
    }

    fn icon(self) -> Icon {
        match self {
            Page::Items => Icon::Bag,
            Page::Equip => Icon::Sword,
            Page::Skills => Icon::Spark,
            Page::Status => Icon::Person,
            Page::Formation => Icon::Flag,
            Page::Quests => Icon::Scroll,
            Page::Codex => Icon::Book,
            Page::Bestiary => Icon::Paw,
            Page::People => Icon::People,
            Page::World => Icon::Globe,
            Page::Map => Icon::Map,
            Page::Save => Icon::Quill,
            Page::Settings => Icon::Gear,
            Page::Keys => Icon::Keycap,
            Page::Guide => Icon::Help,
            Page::Quit => Icon::Door,
        }
    }

    /// The key that opens the page straight from the map, if there is one.
    fn shortcut(self) -> Option<Act> {
        match self {
            Page::Items => Some(Act::Inventory),
            Page::Status => Some(Act::Character),
            Page::Formation => Some(Act::Party),
            Page::Quests => Some(Act::Journal),
            Page::Codex => Some(Act::Codex),
            Page::Bestiary => Some(Act::Bestiary),
            Page::Map => Some(Act::Map),
            Page::Save => Some(Act::Save),
            Page::Keys => Some(Act::Help),
            _ => None,
        }
    }

    /// Whether the page has something to choose, so Enter on the list moves into it.
    fn interactive(self) -> bool {
        !matches!(self, Page::Map | Page::Guide | Page::Quit)
    }

    /// Whether the page is the settings, which open over the menu: a screen of their own.
    fn is_settings(self) -> bool {
        matches!(self, Page::Settings | Page::Keys)
    }

    /// The section the settings open on from here.
    fn section(self) -> Section {
        match self {
            Page::Keys => Section::Controls,
            _ => Section::Game,
        }
    }
}

/// The tabs of the Items page: what each shows.
const ITEM_TABS: usize = 3;

fn item_tab(kind: ItemKind) -> usize {
    match kind {
        ItemKind::Consumable => 0,
        ItemKind::Weapon | ItemKind::Armor => 1,
        ItemKind::Key | ItemKind::Collectible => 2,
    }
}

fn item_tab_label(tab: usize) -> &'static str {
    match tab {
        0 => tr("Consumables"),
        1 => tr("Gear"),
        _ => tr("Key items"),
    }
}

/// A second choice inside a page (who gets the herb, which piece of gear).
#[derive(Clone, Debug, PartialEq)]
enum Sub {
    None,
    /// Whether to use the item chosen in the bag: `no` with the cursor on "No", `why` it is no
    /// use now, if it is none.
    Ask {
        item: String,
        no: bool,
        why: Option<&'static str>,
    },
    /// Choose a party member to use an item or a skill on.
    Target {
        what: Use,
        cursor: usize,
    },
    /// Choose a piece of gear for a slot.
    Gear {
        slot: Slot,
        options: Vec<Option<String>>,
        cursor: usize,
    },
    /// First member picked in Formation.
    Picked(usize),
}

#[derive(Clone, Debug, PartialEq)]
enum Use {
    Item(String),
    Skill(String),
}

pub struct Menu {
    page: Page,
    /// Whether the keys move along the list of pages rather than inside the page.
    nav: bool,
    cursor: usize,
    member: usize,
    /// The Items page's tab.
    tab: usize,
    /// The parts the Status page was last drawn in, 0 for all of it at once.
    parts: std::cell::Cell<usize>,
    sub: Sub,
    note: String,
    /// Opened with a shortcut: Esc closes instead of going back to the list.
    direct: bool,
}

impl Menu {
    /// The menu, its list in hand, on its first page.
    pub fn main(app: &App) -> Menu {
        let mut m = Menu::open(app, Page::Items);
        m.nav = true;
        m.direct = false;
        m
    }

    /// The menu open on `page`, from its shortcut: the keys work inside the page.
    pub fn open(_app: &App, page: Page) -> Menu {
        Menu {
            page,
            nav: !page.interactive() || page.is_settings(),
            cursor: 0,
            member: 0,
            tab: 0,
            parts: std::cell::Cell::default(),
            sub: Sub::None,
            note: String::new(),
            direct: true,
        }
    }

    /// The page shown.
    pub fn page(&self) -> Page {
        self.page
    }

    /// Whether the keys move along the list of pages, not inside the page.
    pub fn on_list(&self) -> bool {
        self.nav
    }

    fn back(&mut self) -> Flow {
        if self.sub != Sub::None {
            self.sub = Sub::None;
            return Flow::Stay;
        }
        if self.nav || self.direct {
            return Flow::Close;
        }
        self.nav = true;
        self.note.clear();
        Flow::Stay
    }

    /// Show `page`, its list at the top.
    fn show(&mut self, page: Page) {
        self.page = page;
        self.cursor = 0;
        self.tab = 0;
        self.note.clear();
    }

    fn nav_key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        let at = PAGES.iter().position(|p| *p == self.page).unwrap_or(0);
        let n = PAGES.len();
        match act {
            Some(Act::Cancel | Act::Menu) => return Flow::Close,
            Some(Act::Up) => self.show(PAGES[(at + n - 1) % n]),
            Some(Act::Down) => self.show(PAGES[(at + 1) % n]),
            Some(Act::Confirm | Act::Right) => match self.page {
                Page::Quit if act == Some(Act::Confirm) => {
                    app.queue.push(Mode::Prompt(Prompt::yes_no(
                        PromptKind::QuitTitle,
                        tr("Quit"),
                        vec![
                            tr("Return to the title screen?").into(),
                            tr("The game is saved to the autosave slot first.").into(),
                        ],
                        tr("Quit to title"),
                    )))
                }
                p if p.is_settings() => {
                    let ui = SettingsUi::at(app, p.section(), false);
                    app.queue.push(Mode::Settings(Box::new(ui)));
                }
                p if p.interactive() => self.nav = false,
                _ => {}
            },
            Some(a) => {
                // A page's own key jumps to it.
                if let Some(p) = PAGES.iter().find(|p| p.shortcut() == Some(a)) {
                    self.show(*p);
                    self.nav = !p.interactive() || p.is_settings();
                }
            }
            None => {}
        }
        Flow::Stay
    }

    pub fn key(&mut self, app: &mut App, act: Option<Act>) -> Flow {
        if app.session.is_none() {
            return Flow::Close;
        }
        if self.nav {
            return self.nav_key(app, act);
        }
        if matches!(act, Some(Act::Cancel)) {
            return self.back();
        }
        if matches!(act, Some(Act::Menu)) && self.sub == Sub::None {
            return Flow::Close;
        }
        // Sub-choices first.
        match self.sub.clone() {
            Sub::Ask { item, no, why } => {
                match act {
                    Some(Act::Left | Act::Right | Act::Up | Act::Down) => {
                        self.sub = Sub::Ask { item, no: !no, why }
                    }
                    Some(Act::Confirm) if no => self.sub = Sub::None,
                    Some(Act::Confirm) if why.is_none() => return self.use_item(app, item),
                    _ => {}
                }
                return Flow::Stay;
            }
            Sub::Target { what, cursor } => {
                let n = app.session.as_ref().unwrap().g.active.len();
                match act {
                    Some(Act::Up) => {
                        self.sub = Sub::Target {
                            what,
                            cursor: (cursor + n - 1) % n,
                        }
                    }
                    Some(Act::Down) => {
                        self.sub = Sub::Target {
                            what,
                            cursor: (cursor + 1) % n,
                        }
                    }
                    Some(Act::Confirm) => {
                        self.apply_use(app, &what, cursor);
                        self.sub = Sub::None;
                    }
                    _ => {}
                }
                return Flow::Stay;
            }
            Sub::Gear {
                slot,
                options,
                cursor,
            } => {
                let n = options.len();
                match act {
                    Some(Act::Up) => {
                        self.sub = Sub::Gear {
                            slot,
                            options,
                            cursor: (cursor + n - 1) % n,
                        }
                    }
                    Some(Act::Down) => {
                        self.sub = Sub::Gear {
                            slot,
                            options,
                            cursor: (cursor + 1) % n,
                        }
                    }
                    Some(Act::Confirm) => {
                        let content = &app.ctx.content;
                        let s = app.session.as_mut().unwrap();
                        let id = s.g.party[self.member].id.clone();
                        self.note =
                            s.g.equip(&id, slot, options[cursor].as_deref(), content)
                                .unwrap_or_else(|e| e);
                        self.sub = Sub::None;
                    }
                    _ => {}
                }
                return Flow::Stay;
            }
            _ => {}
        }
        let party_n = app.session.as_ref().unwrap().g.party.len();
        match self.page {
            Page::Equip | Page::Skills | Page::Status
                if matches!(act, Some(Act::Left | Act::Right)) =>
            {
                let d = if act == Some(Act::Left) {
                    party_n - 1
                } else {
                    1
                };
                self.member = (self.member + d) % party_n;
                self.cursor = 0;
                self.note.clear();
            }
            Page::Items if matches!(act, Some(Act::Left | Act::Right)) => {
                let d = if act == Some(Act::Left) {
                    ITEM_TABS - 1
                } else {
                    1
                };
                self.tab = (self.tab + d) % ITEM_TABS;
                self.cursor = 0;
                self.note.clear();
            }
            _ => {
                let n = self.rows(app);
                match act {
                    Some(Act::Up) if n > 0 => self.cursor = (self.cursor + n - 1) % n,
                    Some(Act::Down) if n > 0 => self.cursor = (self.cursor + 1) % n,
                    Some(Act::Confirm) => return self.confirm(app),
                    _ => {}
                }
            }
        }
        Flow::Stay
    }

    /// How many rows the current page lists.
    fn rows(&self, app: &App) -> usize {
        let s = app.session.as_ref().unwrap();
        match self.page {
            Page::Items => tab_items(app, self.tab).len(),
            Page::Equip => Slot::ALL.len(),
            Page::Skills => skills(app, self.member).len(),
            Page::Formation => s.g.party.len(),
            Page::Quests => quests(app).len(),
            Page::Codex => codex(app).len(),
            Page::Bestiary => bestiary(app).len(),
            Page::People => people(app).len(),
            Page::World => listed_factions(&app.ctx.content).count(),
            Page::Save => 5,
            Page::Status => self.parts.get(),
            _ => 0,
        }
    }

    fn confirm(&mut self, app: &mut App) -> Flow {
        let content = &app.ctx.content;
        match self.page {
            Page::Items => {
                let list = tab_items(app, self.tab);
                let Some(id) = list.get(self.cursor) else {
                    return Flow::Stay;
                };
                // Gear, most keys and keepsakes: what they are is on the card beside the list.
                if content.item(id).bag_use().is_some() {
                    self.note.clear();
                    self.sub = Sub::Ask {
                        item: id.clone(),
                        no: false,
                        why: no_use(app, id),
                    };
                }
            }
            Page::Equip => {
                let s = app.session.as_ref().unwrap();
                let slot = Slot::ALL[self.cursor];
                let id = &s.g.party[self.member].id;
                let mut options: Vec<Option<String>> =
                    s.g.equippable(id, slot, content)
                        .into_iter()
                        .map(Some)
                        .collect();
                if s.g.party[self.member].equipment.get(slot).is_some() {
                    options.push(None);
                }
                if options.is_empty() {
                    self.note = tr("Nothing in the bag fits there.").into();
                } else {
                    self.sub = Sub::Gear {
                        slot,
                        options,
                        cursor: 0,
                    };
                }
            }
            Page::Skills => {
                let list = skills(app, self.member);
                let Some(id) = list.get(self.cursor) else {
                    return Flow::Stay;
                };
                let sk = content.skill(id);
                if !matches!(
                    sk.kind,
                    SkillKind::Heal | SkillKind::Revive | SkillKind::Cure
                ) {
                    self.note = trf("{skill} is used in battle.", &[("skill", &sk.name)]);
                } else if matches!(sk.target, Target::AllAllies | Target::SelfOnly) {
                    self.apply_use(app, &Use::Skill(id.clone()), 0);
                } else {
                    self.sub = Sub::Target {
                        what: Use::Skill(id.clone()),
                        cursor: 0,
                    };
                }
            }
            Page::Formation => {
                let s = app.session.as_mut().unwrap();
                let order = formation_order(&s.g);
                let pick = self.cursor;
                match self.sub {
                    Sub::Picked(first) => {
                        self.sub = Sub::None;
                        let a = &order[first];
                        let b = &order[pick];
                        let ia = s.g.active.iter().position(|x| x == a);
                        let ib = s.g.active.iter().position(|x| x == b);
                        self.note = match (ia, ib) {
                            _ if first == pick => {
                                s.g.toggle_active(a, content).unwrap_or_else(|e| e)
                            }
                            (Some(x), Some(y)) => s.g.swap_active(x, y).unwrap_or_else(|e| e),
                            (Some(x), None) | (None, Some(x)) => {
                                let outside = if ia.is_some() { b } else { a };
                                s.g.replace_active(x, &outside.clone(), content)
                                    .unwrap_or_else(|e| e)
                            }
                            (None, None) => tr("Both are in reserve.").into(),
                        };
                    }
                    _ => self.sub = Sub::Picked(pick),
                }
            }
            Page::Quests => {
                let list = quests(app);
                let Some((id, phase)) = list.get(self.cursor) else {
                    return Flow::Stay;
                };
                if *phase == QuestPhase::Active {
                    app.session.as_mut().unwrap().g.toggle_follow(id);
                    self.note.clear();
                } else {
                    self.note = tr("Only a quest in progress can be followed.").into();
                }
            }
            Page::Save => {
                let slot = self.cursor as i64 + 1;
                let used = app
                    .ctx
                    .store
                    .as_ref()
                    .and_then(|st| st.list().ok())
                    .is_some_and(|l| l.iter().any(|i| i.slot == slot));
                if app.ctx.store.is_none() {
                    self.note = app
                        .ctx
                        .store_error
                        .as_ref()
                        .map(|e| e.text())
                        .unwrap_or_else(|| tr("Saving is not available.").into());
                } else if used {
                    app.queue.push(Mode::Prompt(Prompt::yes_no(
                        PromptKind::Overwrite(slot),
                        tr("Save"),
                        vec![trf("Overwrite slot {n}?", &[("n", &slot.to_string())])],
                        tr("Overwrite"),
                    )));
                } else {
                    save_to(app, slot);
                }
            }
            _ => {}
        }
        Flow::Stay
    }

    /// Use an item of the bag, its "Use" pressed: at once, or after picking on whom if there
    /// is anyone to pick.
    fn use_item(&mut self, app: &mut App, item: String) -> Flow {
        self.sub = Sub::None;
        let content = &app.ctx.content;
        let Some(u) = content.item(&item).bag_use() else {
            return Flow::Stay;
        };
        if let Some(scene) = &u.scene {
            // Out of the menu and into the scene, the item still in the bag.
            let scene = scene.clone();
            let g = app.session.as_ref().map(|s| &s.g);
            let t = match g.and_then(|g| scene_waits(g, content, &scene)) {
                Some(line) => Talk::lines(vec![line]),
                None => {
                    if let Some(s) = app.session.as_mut() {
                        s.heard = Some(item);
                    }
                    Talk::scene(app, &scene)
                }
            };
            app.queue.push(Mode::Talk(Box::new(t)));
            return Flow::Close;
        }
        let alone = app.session.as_ref().is_some_and(|s| s.g.active.len() < 2);
        let at_once = u.all || u.no_target() || alone;
        let what = Use::Item(item);
        if at_once {
            self.apply_use(app, &what, 0);
        } else {
            self.sub = Sub::Target { what, cursor: 0 };
        }
        Flow::Stay
    }

    fn apply_use(&mut self, app: &mut App, what: &Use, target: usize) {
        let content = &app.ctx.content;
        let s = app.session.as_mut().unwrap();
        let target_id =
            s.g.active
                .get(target)
                .cloned()
                .unwrap_or_else(|| s.g.party[0].id.clone());
        let before = s.g.map.clone();
        let result = match what {
            Use::Item(i) => s.g.use_item(i, &target_id, content),
            Use::Skill(k) => {
                let caster = s.g.party[self.member].id.clone();
                s.g.cast_field(&caster, k, &target_id, content)
            }
        };
        self.note = result.unwrap_or_else(|e| e);
        // A return charm moved the party: rebuild the map.
        if s.g.map != before || s.field.map_id != s.g.map {
            let (m, x, y) = (s.g.map.clone(), s.g.x, s.g.y);
            app.warp(&m, x, y);
        }
    }

    // ------------------------------------------------------------------ drawing

    pub fn draw(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let frame = ui::centered(area, area.width.min(FRAME_W), area.height.min(FRAME_H));
        window(app, buf, frame, Icon::Bag, tr("Menu"));
        let shape = Shape::of(frame);
        let foot = Rect::new(shape.page.x, shape.foot_y, shape.page.width, 1);
        // The line between the list and the page, and the one over the keys.
        for y in shape.page.y..shape.foot_y.saturating_sub(1) {
            buf.set_string(shape.divider, y, "│", style(EDGE));
        }
        let rule_y = shape.foot_y.saturating_sub(1);
        for x in shape.inner.x..shape.inner.right() {
            buf.set_string(x, rule_y, "─", style(EDGE));
        }
        self.draw_nav(app, buf, &shape);
        let body = self.draw_header(app, buf, &shape);
        match self.page {
            Page::Items => self.draw_items(app, buf, body),
            Page::Equip => self.draw_equip(app, buf, body),
            Page::Skills => self.draw_skills(app, buf, body),
            Page::Status => self.draw_status(app, buf, body),
            Page::Formation => self.draw_formation(app, buf, body),
            Page::Quests => self.draw_quests(app, buf, body),
            Page::Codex => self.draw_codex(app, buf, body),
            Page::Bestiary => self.draw_bestiary(app, buf, body),
            Page::People => self.draw_people(app, buf, body),
            Page::World => self.draw_world(app, buf, body),
            Page::Map => self.draw_map(app, buf, body),
            Page::Save => self.draw_save(app, buf, body),
            Page::Settings | Page::Keys => {
                SettingsUi::at(app, self.page.section(), false).draw_page(app, buf, body, false)
            }
            Page::Guide => super::guide::draw_page(app, buf, body),
            Page::Quit => {
                buf.set_stringn(
                    body.x,
                    body.y,
                    tr("The game is saved to the autosave slot first."),
                    usize::from(body.width),
                    t.text(),
                );
            }
        }
        if self.note.is_empty() {
            hints(app, buf, foot, &self.hints(app));
        } else {
            buf.set_stringn(
                foot.x,
                foot.y,
                ui::marquee(&self.note, foot.width.into(), app.frame),
                usize::from(foot.width),
                t.gold(),
            );
        }
        // On the Items page the party to choose from is on the item's card.
        if let Sub::Target { cursor, .. } = &self.sub
            && self.page != Page::Items
        {
            self.draw_target(app, buf, frame, *cursor);
        }
        if let Sub::Ask { item, no, why } = &self.sub {
            draw_ask(app, buf, frame, item, *no, *why);
        }
        if let Sub::Gear {
            options, cursor, ..
        } = &self.sub
        {
            self.draw_gear(app, buf, frame, options, *cursor);
        }
    }

    /// The keys that work now, for the bar along the bottom.
    fn hints(&self, app: &App) -> Vec<(Vec<String>, &'static str)> {
        let k = &app.ctx.keys;
        let enter = vec![cap(&k.label(Act::Confirm))];
        let esc = vec![cap(&k.label(Act::Cancel))];
        let sides = vec!["◂".to_string(), "▸".to_string()];
        if self.nav {
            let mut v = Vec::new();
            match self.page {
                Page::Quit => v.push((enter, tr("Quit to title"))),
                p if p.interactive() => v.push((enter, tr("Open"))),
                _ => {}
            }
            v.push((esc, tr("Close")));
            return v;
        }
        let back = (esc, tr("Back"));
        if let Sub::Ask { no, why, .. } = &self.sub {
            return match (no, why) {
                (false, None) => vec![(enter, tr("Use")), back],
                (false, Some(_)) => vec![back],
                (true, _) => vec![(enter, tr("No")), back],
            };
        }
        match self.page {
            Page::Items => vec![(enter, tr("Use")), (sides, tr("Tab")), back],
            Page::Equip => vec![(enter, tr("Change")), (sides, tr("Party member")), back],
            Page::Skills => vec![(enter, tr("Use")), (sides, tr("Party member")), back],
            Page::Status if self.parts.get() > 1 => {
                let turn = vec!["▴".to_string(), "▾".to_string()];
                vec![(sides, tr("Party member")), (turn, tr("Tab")), back]
            }
            Page::Status => vec![(sides, tr("Party member")), back],
            Page::Formation => vec![(enter, tr("Pick")), back],
            Page::Quests => match quests(app).get(self.cursor) {
                Some((id, QuestPhase::Active)) => {
                    let s = app.session.as_ref().unwrap();
                    let what = if s.g.follows(id) {
                        tr("Stop following")
                    } else {
                        tr("Follow")
                    };
                    vec![(enter, what), back]
                }
                _ => vec![back],
            },
            Page::Save => vec![(enter, tr("Save here")), back],
            _ => vec![back],
        }
    }

    /// The list of pages in three groups, and the journey so far under it.
    fn draw_nav(&self, app: &App, buf: &mut Buffer, shape: &Shape) {
        let rail = shape.rail;
        let surface = &app.surface;
        // Where the whole list does not fit, the group titles go and the list scrolls to
        // keep the chosen page in view.
        let groups = GROUP_STARTS.len() as u16;
        let full = groups * (1 + shape.gap) + PAGES.len() as u16 * shape.step;
        let titled = full <= rail.height;
        let at = PAGES.iter().position(|p| *p == self.page).unwrap_or(0);
        let skip = if titled {
            0
        } else {
            ui::scroll(at, usize::from(rail.height))
        };
        let mut y = rail.y;
        for (g, &start) in GROUP_STARTS.iter().enumerate() {
            let end = GROUP_STARTS.get(g + 1).copied().unwrap_or(PAGES.len());
            if y >= rail.bottom() {
                break;
            }
            if titled {
                buf.set_string(rail.x, y, group_title(g), style(GOLD));
                y += 1;
            }
            for &p in PAGES.iter().take(end).skip(start.max(skip)) {
                if y >= rail.bottom() {
                    break;
                }
                let here = p == self.page;
                let bg = if here { CARD_HI } else { PANEL };
                let row = Rect::new(rail.x, y, rail.width, 1);
                buf.set_style(row, on(TEXT, bg));
                // The gold mark of the chosen entry, then its icon.
                let mut c = Canvas::new(3 * CW, CH, bg);
                if here {
                    c.fill_rect(0, 0, 2, CH as i32, if self.nav { GOLD } else { EDGE });
                }
                p.icon().draw(&mut c, 4, 0);
                surface.paint_fine(buf, Rect::new(rail.x, y, 3, 1), &c);
                let label_w = rail.width.saturating_sub(5);
                buf.set_stringn(
                    rail.x + 4,
                    y,
                    p.label(),
                    usize::from(label_w),
                    style(if here { LEMON } else { TEXT }),
                );
                if shape.caps
                    && let Some(a) = p.shortcut()
                {
                    let key = cap(&app.ctx.keys.label(a));
                    let w = key.chars().count() as u16 + 1;
                    if w <= 5 {
                        let x = rail.right() - 1 - w;
                        surface.paint_fine(buf, Rect::new(x, y, w, 1), &key_cap(&key, bg));
                    }
                }
                y += if titled { shape.step } else { 1 };
            }
            if titled {
                y += shape.gap;
            }
        }
        if shape.journey {
            let card = Rect::new(rail.x, rail.bottom() - 9, rail.width, 9);
            draw_journey(app, buf, card);
        } else {
            let inner = shape.inner;
            let line = Rect::new(rail.x, inner.y, inner.right().saturating_sub(rail.x), 1);
            journey_line(app, buf, line);
        }
    }

    /// The page's icon and title, large when there is room, the line saying what the page
    /// is for and a rule under them. Returns the rest of the page.
    fn draw_header(&self, app: &App, buf: &mut Buffer, shape: &Shape) -> Rect {
        let page = (self.page.icon(), self.page.label(), self.page.subtitle());
        page_header(app, buf, shape.page, shape.big_header, page)
    }

    fn split(area: Rect, left: u16) -> (Rect, Rect) {
        let left = left.min(area.width / 2);
        (
            Rect::new(area.x, area.y, left, area.height),
            Rect::new(
                area.x + left + 2,
                area.y,
                area.width.saturating_sub(left + 2),
                area.height,
            ),
        )
    }

    /// A page's list, a row every other line when there is room, the chosen one as a band.
    fn list(
        &self,
        app: &App,
        buf: &mut Buffer,
        area: Rect,
        rows: &[(String, String, bool)],
        cursor: usize,
    ) {
        let step = if area.height >= 16 { 2 } else { 1 };
        let n = usize::from(area.height.div_ceil(step));
        let start = ui::scroll(cursor, n);
        for (k, (label, right, ok)) in rows.iter().enumerate().skip(start).take(n) {
            let shown = shortened(label, right, area.width);
            let y = area.y + (k - start) as u16 * step;
            let here = k == cursor && !self.nav;
            self.list_row(
                app,
                buf,
                Rect::new(area.x, y, area.width, 1),
                here,
                None,
                &shown,
                right,
                if *ok { TEXT } else { DIM },
            );
        }
    }

    fn draw_items(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let all = items(app);
        // The tabs, each with how many kinds of thing it holds.
        let mut x = area.x;
        for tab in 0..ITEM_TABS {
            let label = item_tab_label(tab);
            let n = all
                .iter()
                .filter(|i| item_tab(content.item(i).kind) == tab)
                .count()
                .to_string();
            let w = (label.chars().count() + n.len() + 3) as u16;
            if x + w > area.right() {
                break;
            }
            let here = tab == self.tab;
            let bg = if here { CARD_HI } else { PANEL };
            buf.set_style(Rect::new(x, area.y, w, 1), on(TEXT, bg));
            buf.set_string(x + 1, area.y, label, on(if here { LEMON } else { DIM }, bg));
            buf.set_string(
                x + 2 + label.chars().count() as u16,
                area.y,
                &n,
                on(if here { TEXT } else { DIM }, bg),
            );
            if here {
                // A gold line under the chosen tab.
                let mut line = Canvas::new(usize::from(w) * CW, CH, PANEL);
                line.fill_rect(0, 0, i32::from(w) * CW as i32, 2, GOLD);
                app.surface
                    .paint_fine(buf, Rect::new(x, area.y + 1, w, 1), &line);
            }
            x += w + 1;
        }
        let list = tab_items(app, self.tab);
        let list_w = (area.width * 9 / 20).clamp(30, 58).min(area.width);
        let rows = Rect::new(area.x, area.y + 3, list_w, area.height.saturating_sub(3));
        if list.is_empty() {
            buf.set_string(rows.x + 1, rows.y, tr("Nothing here yet."), style(DIM));
        }
        let step = item_step(list.len(), rows.height);
        let shown = usize::from(rows.height / step);
        let start = ui::scroll(self.cursor, shown.max(1));
        for (k, id) in list.iter().enumerate().skip(start).take(shown) {
            let y = rows.y + (k - start) as u16 * step;
            let here = k == self.cursor && !self.nav;
            let band = Rect::new(rows.x, y, rows.width, 2);
            let bg = item_band(app, buf, band, here, &item_icon(app, id, CARD_HI));
            let d = content.item(id);
            let n: u32 = alike(app, id).iter().map(|i| s.g.count(i)).sum();
            let q = format!("x{n}");
            let room = usize::from(rows.width.saturating_sub(q.len() as u16 + 6));
            buf.set_string(
                rows.x + 4,
                y,
                row_text(&d.name, room, here, app.frame),
                on(if here { LEMON } else { TEXT }, bg),
            );
            let kind = row_text(&item_kind_in(d, room), room, here, app.frame);
            buf.set_string(rows.x + 4, y + 1, kind, on(DIM, bg));
            buf.set_string(
                rows.right() - 1 - q.len() as u16,
                y,
                &q,
                on(if here { TEXT } else { DIM }, bg),
            );
        }
        // The chosen item on a card.
        let card_x = rows.right() + 3;
        if card_x + 20 > area.right() {
            return;
        }
        // Below the tabs where they run past the list.
        let top = if x > card_x { rows.y } else { area.y };
        let card = Rect::new(card_x, top, area.right() - card_x, area.bottom() - top);
        if let Some(id) = list.get(self.cursor) {
            self.item_card(app, buf, card, id);
        }
    }

    /// The item's picture, name, what it is and does, and for something to use on a member
    /// the party with what it would do for each.
    fn item_card(&self, app: &App, buf: &mut Buffer, card: Rect, id: &str) {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let d = content.item(id);
        let worth = (d.price > 0).then(|| {
            let n = crate::world::Prices::list(content).sell_price(d.price);
            trf("Worth {n} gold", &[("n", &n.to_string())])
        });
        item_head(app, buf, card, id, worth.as_deref());
        let width = usize::from(card.width.saturating_sub(4));
        let mut y = card.y + 5;
        let picking = match &self.sub {
            Sub::Target { cursor, .. } => Some(*cursor),
            _ => None,
        };
        // On a low card the words make way while the party is chosen from.
        let party = s.g.active_members().len() as u16;
        let party_rows = |step: u16| 1 + step * party;
        let words = s.g.text_now(&d.description, &d.description_when, content);
        let when = d.bag_use().map(|u| {
            if u.battle_only || u.damage > 0 || u.escape {
                tr("Only in battle.")
            } else if u.only_exploring() {
                tr("Only while exploring.")
            } else {
                tr("Works in battle and while exploring.")
            }
        });
        let text = wrap(words, width).len() + when.map_or(0, |w| wrap(w, width).len() + 1);
        let alone = picking.is_some() && y + text as u16 + party_rows(2) > card.bottom();
        for l in wrap(if alone { "" } else { words }, width) {
            if y >= card.bottom() {
                return;
            }
            buf.set_string(card.x + 2, y, &l, on(TEXT, CARD));
            y += 1;
        }
        y += 1;
        let Some(u) = d.bag_use() else {
            // Gear: what it adds.
            let mut stats = Vec::new();
            for (n, v) in [
                (tr("ATK"), d.attack),
                (tr("DEF"), d.defense),
                (tr("MAG"), d.magic),
            ] {
                if v != 0 {
                    stats.push(format!("{n} {v:+}"));
                }
            }
            for a in crate::content::Attr::ALL {
                let v = d.bonus.get(a);
                if v != 0 {
                    stats.push(format!("{} {v:+}", a.short()));
                }
            }
            if !stats.is_empty() && y < card.bottom() {
                buf.set_stringn(card.x + 2, y, stats.join("  "), width, on(RUNE, CARD));
                y += 1;
            }
            if !d.resist.is_empty() && y < card.bottom() {
                let r: Vec<&str> = d.resist.iter().map(|e| e.label()).collect();
                let text = trf("Resists {elements}", &[("elements", &r.join(", "))]);
                buf.set_stringn(card.x + 2, y, text, width, on(SEA, CARD));
            }
            return;
        };
        for l in wrap(when.filter(|_| !alone).unwrap_or(""), width) {
            if y >= card.bottom() {
                return;
            }
            buf.set_string(card.x + 2, y, &l, on(RUNE, CARD));
            y += 1;
        }
        if alone {
            y = card.y + 5;
        }
        if u.repel() > 0 && y < card.bottom() {
            let steps = trf(
                "No battles for {steps} steps.",
                &[("steps", &u.repel().to_string())],
            );
            buf.set_stringn(card.x + 2, y, steps, width, on(RUNE, CARD));
            y += 1;
        }
        let on_members = !(u.battle_only || u.damage > 0 || u.escape || u.no_target());
        // Three lines each where they all fit, or two; the whole party or nobody.
        let room = card.bottom().saturating_sub(y);
        let Some(step) = [3, 2].into_iter().find(|&step| party_rows(step) <= room) else {
            return;
        };
        if !on_members {
            return;
        }
        buf.set_string(card.x + 2, y, tr("Use on"), on(GOLD, CARD));
        y += step - 1;
        for (k, c) in s.g.active_members().iter().enumerate() {
            if y + 2 > card.bottom() {
                break;
            }
            let here = picking == Some(k) || (u.all && picking.is_some());
            let bg = if here { CARD_HI } else { CARD };
            let band = Rect::new(card.x + 1, y, card.width.saturating_sub(2), 2);
            buf.set_style(band, on(TEXT, bg));
            let mut face = Canvas::new(4 * CW, 2 * CH, bg);
            if here {
                face.fill_rect(0, 0, 2, 2 * CH as i32, GOLD);
            }
            face.blit(&member_face(&app.ctx.art, c, bg), 2, 0);
            app.surface
                .paint_fine(buf, Rect::new(band.x, y, 4, 2), &face);
            let dd = c.derive(content);
            let gain = if c.hp > 0 || u.revive > 0.0 {
                (u.heal_hp.max(if c.hp == 0 {
                    (f64::from(dd.max_hp) * u.revive) as i32
                } else {
                    0
                }))
                .min(dd.max_hp - c.hp)
                .max(0)
            } else {
                0
            };
            buf.set_string(
                band.x + 5,
                y,
                &c.name,
                on(if here { LEMON } else { TEXT }, bg),
            );
            mark_down(app, buf, (band.x + 5, y), c, bg);
            // Only what raises them has anything to add up.
            let adds = here && gain > 0;
            if !c.alive() && !adds {
                buf.set_string(band.x + 5, y + 1, in_the_coffin(), on(DIM, bg));
                y += step;
                continue;
            }
            if adds {
                let g = format!("+{gain}");
                buf.set_string(band.right() - 1 - g.len() as u16, y, &g, on(GREEN, bg));
            }
            app.surface.paint_fine(
                buf,
                Rect::new(band.x + 5, y + 1, 2, 1),
                &Icon::Heart.canvas(bg),
            );
            let v = format!("{}/{}", c.hp, dd.max_hp);
            let bar_cols = band.width.saturating_sub(10 + v.len() as u16 + 2);
            let hp = if here { c.hp + gain } else { c.hp };
            app.surface.paint_fine(
                buf,
                Rect::new(band.x + 8, y + 1, bar_cols, 1),
                &bar(bar_cols, hp, dd.max_hp, hp_color(hp, dd.max_hp), bg),
            );
            buf.set_string(band.right() - 1 - v.len() as u16, y + 1, &v, on(TEXT, bg));
            y += step;
        }
    }

    /// The party as tabs along the top of the page, a portrait and the name and class on
    /// each, the shown member lit. Returns the page under them.
    fn party_tabs(&self, app: &App, buf: &mut Buffer, area: Rect) -> Rect {
        let s = app.session.as_ref().unwrap();
        let wide = |c: &crate::game::Character| {
            let name_w = c.name.chars().count() + if c.alive() { 0 } else { 3 };
            5 + name_w.max(under_name(app, c).chars().count()) as u16 + 2
        };
        // Those that fit, scrolled to keep the shown member among them; an arrow at either
        // end where there are more.
        let widths: Vec<u16> = s.g.party.iter().map(wide).collect();
        let span = |from: usize, to: usize| widths[from..to].iter().map(|w| w + 1).sum::<u16>();
        let all = span(0, widths.len()) <= area.width + 1;
        let room = area.width.saturating_sub(if all { 0 } else { 4 });
        let first = (0..self.member)
            .find(|&k| all || span(k, self.member + 1) <= room + 1)
            .unwrap_or(self.member);
        let more = |buf: &mut Buffer, x: u16, arrow: &str| {
            buf.set_string(x, area.y, arrow, style(GOLD));
        };
        let mut x = area.x;
        if !all {
            if first > 0 {
                more(buf, x, "◂");
            }
            x += 2;
        }
        let end = x + room;
        for (k, c) in s.g.party.iter().enumerate().skip(first) {
            let class = under_name(app, c);
            let w = widths[k];
            if x + w > end || area.height < 3 {
                if !all {
                    more(buf, area.right() - 1, "▸");
                }
                break;
            }
            let here = k == self.member;
            let bg = if here { CARD_HI } else { CARD };
            buf.set_style(Rect::new(x, area.y, w, 2), on(TEXT, bg));
            app.surface
                .paint_fine(buf, Rect::new(x + 1, area.y, 4, 2), &face_tile(app, c, bg));
            buf.set_string(
                x + 5,
                area.y,
                &c.name,
                on(if here { LEMON } else { TEXT }, bg),
            );
            buf.set_string(x + 5, area.y + 1, class, on(DIM, bg));
            mark_down(app, buf, (x + 5, area.y), c, bg);
            if here {
                let mut line = Canvas::new(usize::from(w) * CW, CH, PANEL);
                line.fill_rect(0, 0, i32::from(w) * CW as i32, 2, GOLD);
                app.surface
                    .paint_fine(buf, Rect::new(x, area.y + 2, w, 1), &line);
            }
            x += w + 1;
        }
        let top = 4.min(area.height);
        Rect::new(area.x, area.y + top, area.width, area.height - top)
    }

    /// A row of a list in the page: a band when chosen, with the gold mark, `pic` (two or
    /// three cells) and the label, and `right` at the end.
    #[allow(clippy::too_many_arguments)]
    fn list_row(
        &self,
        app: &App,
        buf: &mut Buffer,
        r: Rect,
        here: bool,
        pic: Option<Canvas>,
        label: &str,
        right: &str,
        fg: Rgb,
    ) {
        let bg = if here { CARD_HI } else { PANEL };
        buf.set_style(r, on(TEXT, bg));
        let mut c = Canvas::new(3 * CW, CH, bg);
        if here {
            c.fill_rect(0, 0, 2, CH as i32, GOLD);
        }
        if let Some(p) = &pic {
            c.blit(p, 2, 0);
        }
        app.surface.paint_fine(buf, Rect::new(r.x, r.y, 3, 1), &c);
        let rw = right.chars().count() as u16;
        let room = usize::from(r.width.saturating_sub(rw + 5));
        buf.set_stringn(
            r.x + 4,
            r.y,
            label,
            room,
            on(if here { LEMON } else { fg }, bg),
        );
        buf.set_string(
            r.right().saturating_sub(1 + rw),
            r.y,
            right,
            on(if here { TEXT } else { DIM }, bg),
        );
    }

    fn draw_equip(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let rest = self.party_tabs(app, buf, area);
        let c = &s.g.party[self.member];
        let list_w = (rest.width * 9 / 20).clamp(30, 58).min(rest.width);
        let step = item_step(Slot::ALL.len(), rest.height);
        let shown = usize::from(rest.height / step).max(1);
        let start = ui::scroll(self.cursor, shown);
        for (k, slot) in Slot::ALL.iter().enumerate().skip(start).take(shown) {
            let y = rest.y + step * (k - start) as u16;
            let here = k == self.cursor && !self.nav;
            let item = c.equipment.get(*slot);
            let pic = match item {
                Some(i) => item_icon(app, i, CARD_HI),
                None => {
                    let mut p = Canvas::new(16, 16, CARD_HI);
                    slot_icon(*slot).draw(&mut p, 2, 2);
                    p
                }
            };
            let bg = item_band(app, buf, Rect::new(rest.x, y, list_w, 2), here, &pic);
            let name = item
                .map(|i| content.item(i).name.clone())
                .unwrap_or_else(|| tr("(nothing)").into());
            let room = usize::from(list_w.saturating_sub(5));
            let fg = match (here, item.is_some()) {
                (true, _) => LEMON,
                (false, true) => TEXT,
                (false, false) => DIM,
            };
            buf.set_string(
                rest.x + 4,
                y,
                row_text(&name, room, here, app.frame),
                on(fg, bg),
            );
            let label = row_text(slot.label(), room, here, app.frame);
            buf.set_string(rest.x + 4, y + 1, label, on(DIM, bg));
        }
        let card_x = rest.x + list_w + 3;
        if card_x + 20 <= rest.right()
            && let Some(i) = c.equipment.get(Slot::ALL[self.cursor])
        {
            self.item_card(
                app,
                buf,
                Rect::new(card_x, rest.y, rest.right() - card_x, rest.height),
                i,
            );
        }
    }

    fn draw_gear(
        &self,
        app: &App,
        buf: &mut Buffer,
        rect: Rect,
        options: &[Option<String>],
        cursor: usize,
    ) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let c = &s.g.party[self.member];
        let now = c.derive(content);
        let w = 56.min(rect.width);
        let h = (options.len() as u16 + 5).min(rect.height.saturating_sub(2));
        let r = Rect::new(rect.right() - w - 1, rect.y + 2, w, h);
        let inner = t.frame(buf, r, tr("Equip"));
        let shown = usize::from(inner.height.saturating_sub(2)).max(1);
        let start = ui::scroll(cursor, shown);
        for (k, o) in options.iter().enumerate().skip(start).take(shown) {
            let label = o
                .as_ref()
                .map(|i| content.item(i).name.clone())
                .unwrap_or_else(|| tr("(take off)").into());
            buf.set_line(
                inner.x,
                inner.y + (k - start) as u16,
                &t.row(label, k == cursor, true),
                inner.width,
            );
        }
        // Preview the change.
        let mut probe = c.clone();
        if let Sub::Gear { slot, .. } = &self.sub {
            probe.equipment.set(*slot, options[cursor].clone());
        }
        let then = probe.derive(content);
        let diff = |a: i32, b: i32| {
            let st = if b > a {
                t.good()
            } else if b < a {
                t.bad()
            } else {
                t.dim()
            };
            Span::styled(format!("{a}>{b} "), st)
        };
        let line = Line::from(vec![
            Span::styled(format!("{} ", tr("ATK")), t.dim()),
            diff(now.attack, then.attack),
            Span::styled(format!("{} ", tr("DEF")), t.dim()),
            diff(now.defense, then.defense),
            Span::styled(format!("{} ", tr("MAG")), t.dim()),
            diff(now.magic, then.magic),
            Span::styled(format!("{} ", tr("SPD")), t.dim()),
            diff(now.speed, then.speed),
        ]);
        buf.set_line(
            inner.x,
            inner.bottom().saturating_sub(1),
            &line,
            inner.width,
        );
    }

    fn draw_skills(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let rest = self.party_tabs(app, buf, area);
        let list = skills(app, self.member);
        let list_w = (rest.width * 9 / 20).clamp(30, 58).min(rest.width);
        if list.is_empty() {
            buf.set_string(rest.x + 4, rest.y, tr("No skills yet."), on(DIM, PANEL));
        }
        let top = self
            .cursor
            .saturating_sub(usize::from(rest.height / 2).saturating_sub(1));
        for (k, id) in list.iter().enumerate().skip(top) {
            let y = rest.y + 2 * (k - top) as u16;
            if y >= rest.bottom() {
                break;
            }
            let sk = content.skill(id);
            let here = k == self.cursor && !self.nav;
            let bg = if here { CARD_HI } else { PANEL };
            let mp = if sk.mp > 0 {
                format!("{} {}", sk.mp, tr("MP"))
            } else {
                String::new()
            };
            self.list_row(
                app,
                buf,
                Rect::new(rest.x, y, list_w, 1),
                here,
                Some(Icon::Spark.canvas(bg)),
                &sk.name,
                &mp,
                TEXT,
            );
        }
        let card_x = rest.x + list_w + 3;
        let Some(id) = list.get(self.cursor) else {
            return;
        };
        if card_x + 20 > rest.right() {
            return;
        }
        let card = Rect::new(card_x, rest.y, rest.right() - card_x, rest.height);
        let sk = content.skill(id);
        buf.set_style(card, on(TEXT, CARD));
        let width = usize::from(card.width.saturating_sub(4));
        buf.set_stringn(card.x + 2, card.y + 1, &sk.name, width, on(LEMON, CARD));
        let field = matches!(
            sk.kind,
            SkillKind::Heal | SkillKind::Revive | SkillKind::Cure
        );
        let kind = if field {
            tr("Works in battle and while exploring.")
        } else {
            tr("Only in battle.")
        };
        let mut y = card.y + 2;
        for l in wrap(kind, width) {
            buf.set_string(card.x + 2, y, l, on(DIM, CARD));
            y += 1;
        }
        y += 1;
        let mut lines: Vec<(String, Rgb)> = wrap(&sk.description, width)
            .into_iter()
            .map(|l| (l, TEXT))
            .collect();
        lines.push((String::new(), TEXT));
        if sk.mp > 0 {
            lines.push((trf("Costs {n} MP", &[("n", &sk.mp.to_string())]), SEA));
        }
        if !sk.runes.is_empty() {
            let names: Vec<String> = sk
                .runes
                .iter()
                .filter_map(|r| content.rune(r))
                .map(|r| r.name.clone())
                .collect();
            lines.push((
                trf("Runes: {runes}", &[("runes", &names.join(" + "))]),
                RUNE,
            ));
        }
        if let Some(e) = sk.element
            && e != crate::content::Element::None
        {
            lines.push((trf("Element: {element}", &[("element", e.label())]), AMBER));
        }
        for (l, fg) in lines {
            if y >= card.bottom() {
                break;
            }
            buf.set_stringn(card.x + 2, y, l, width, on(fg, CARD));
            y += 1;
        }
    }

    fn draw_status(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let content = &app.ctx.content;
        let art = &app.ctx.art;
        let s = app.session.as_ref().unwrap();
        let put = |buf: &mut Buffer, x: u16, y: u16, text: &str, st| {
            if y < area.bottom() && x < area.right() {
                buf.set_stringn(x, y, text, usize::from(area.right() - x), st);
            }
        };
        let rest = self.party_tabs(app, buf, area);
        let c = &s.g.party[self.member];
        let d = c.derive(content);
        let class = c.class_def(content);
        let top = rest.y;
        // What there is to read: the class, their story, what ails them.
        let effects: Vec<&str> = c.statuses.iter().map(|s| s.label()).collect();
        let mut told = vec![(tr("The class"), class.description.clone(), TEXT)];
        if let Some(comp) = content.companions.get(&c.id) {
            let bio = s.g.text_now(&comp.bio, &comp.description_when, content);
            told.push((tr("Their story"), bio.to_string(), TEXT));
        }
        told.push(if effects.is_empty() {
            (tr("Status effects"), tr("None.").to_string(), DIM)
        } else {
            (tr("Status effects"), effects.join(", "), RED)
        });
        let told_rows = |width: u16| {
            let rows = |(_, text, _): &(_, String, _)| wrap(text, width.into()).len() as u16 + 2;
            told.iter().map(rows).sum::<u16>() - 1
        };
        let tell = |buf: &mut Buffer, x: u16, mut y: u16, width: u16| {
            for (title, text, fg) in &told {
                put(buf, x, y, title, on(GOLD, CARD));
                y += 1;
                for l in wrap(text, width.into()) {
                    put(buf, x, y, &l, on(*fg, CARD));
                    y += 1;
                }
                y += 1;
            }
            y
        };
        let narrow = area.width < 84;
        let left_w = (area.width * 2 / 5)
            .clamp(if narrow { 32 } else { 36 }, 50)
            .min(area.width);
        // All of it on one page, or in parts that Up and Down go through: the numbers, the
        // words, and the gear with the words where it fits under them.
        let whole = rest.height >= (15 + told_rows(left_w - 4)).max(FIGHT_ROW + 8 + GEAR_ROWS * 2);
        if !whole {
            let words = told_rows(area.width - 4) + 2;
            let together = words + 1 + GEAR_ROWS <= rest.height;
            let parts = if together { 2 } else { 3 };
            self.parts.set(parts);
            let part = self.cursor.min(parts - 1);
            if part == 1 {
                buf.set_style(Rect::new(rest.x, top, rest.width, words), on(TEXT, CARD));
                tell(buf, rest.x + 2, top + 1, area.width - 4);
            }
            let gear = Rect::new(
                rest.x,
                if together { top + words + 1 } else { top },
                rest.width,
                GEAR_ROWS,
            );
            if part == parts - 1 {
                self.draw_worn(app, buf, gear, 1);
            }
            if part > 0 {
                return;
            }
        } else {
            self.parts.set(0);
        }
        // A page too low for all the numbers closes the rows left free among them.
        let tight = u16::from(rest.height < FIGHT_ROW + 6);
        let left = Rect::new(area.x, top, left_w, area.bottom().saturating_sub(top));
        buf.set_style(left, on(TEXT, CARD));
        // The figure, three times its size.
        let mut fig = Canvas::new(11 * CW, 6 * CH, CARD);
        fig.fill_rect(0, 0, 64, 72, LINE);
        fig.fill_rect(1, 1, 62, 70, SEA);
        if let Some(sp) = art.sprite(&c.sprite) {
            let map = super::view::recolor_map(art, &c.recolor);
            let mut small = Canvas::new(sp.width, sp.height, SEA);
            small.draw(
                &art.palette,
                sp,
                "down_0",
                0,
                0,
                crate::render::DrawOpts {
                    recolor: Some(&map),
                    ..Default::default()
                },
            );
            let ox = (62 - 3 * sp.width as i32) / 2 + 1;
            let oy = (70 - 3 * sp.height as i32) / 2 + 1;
            for y in 0..small.height {
                for x in 0..small.width {
                    fig.fill_rect(ox + 3 * x as i32, oy + 3 * y as i32, 3, 3, small.get(x, y));
                }
            }
        }
        app.surface
            .paint_fine(buf, Rect::new(left.x + 2, top + 1, 11, 6), &fig);
        let tx = left.x + 14;
        put(buf, tx, top + 1, &c.name, on(LEMON, CARD));
        let place = if s.g.active.contains(&c.id) {
            tr("In the line-up")
        } else {
            tr("In reserve")
        };
        // Class and place on a line, or on two.
        let line = format!("{} · {place}", class.name);
        let fits = tx + line.chars().count() as u16 <= left.right();
        if fits {
            put(buf, tx, top + 2, &line, on(DIM, CARD));
        } else {
            put(buf, tx, top + 2, &class.name, on(DIM, CARD));
            put(buf, tx, top + 3, place, on(DIM, CARD));
        }
        put(
            buf,
            tx,
            top + if fits { 4 } else { 5 },
            &trf("Level {n}", &[("n", &c.level.to_string())]),
            on(TEXT, CARD),
        );
        // HP, MP and experience as bars.
        let f = &content.formulas;
        let (from, to) = (f.xp_for_level(c.level), f.xp_for_level(c.level + 1));
        let xp_in = c.xp.saturating_sub(from) as i32;
        let xp_span = to.saturating_sub(from).max(1) as i32;
        let bars = [
            (
                Icon::Heart,
                tr("HP"),
                c.hp,
                d.max_hp,
                hp_color(c.hp, d.max_hp),
                format!("{}/{}", c.hp, d.max_hp),
            ),
            (
                Icon::Drop,
                tr("MP"),
                c.mp,
                d.max_mp,
                SKY,
                format!("{}/{}", c.mp, d.max_mp),
            ),
            (
                Icon::Star,
                tr("XP"),
                xp_in,
                xp_span,
                VIOLET,
                c.xp.to_string(),
            ),
        ];
        let mut y = top + 8 - tight;
        for (icon, label, cur, max, col, value) in bars {
            if y >= left.bottom() || max <= 0 {
                y += 2;
                continue;
            }
            app.surface
                .paint_fine(buf, Rect::new(left.x + 2, y, 2, 1), &icon.canvas(CARD));
            put(buf, left.x + 5, y, label, on(DIM, CARD));
            let vw = value.chars().count() as u16;
            let cols = left.width.saturating_sub(12 + vw + 2);
            app.surface.paint_fine(
                buf,
                Rect::new(left.x + 9, y, cols, 1),
                &bar(cols, cur, max, col, CARD),
            );
            put(
                buf,
                left.right() - 2 - vw,
                y,
                &value,
                on(if icon == Icon::Heart { TEXT } else { col }, CARD),
            );
            y += 2;
        }
        let next = c
            .xp_to_next(content)
            .map(|n| trf("Next level in {n}", &[("n", &n.to_string())]))
            .unwrap_or_else(|| tr("The highest level.").to_string());
        let next_x = (left.x + 9).min(left.right().saturating_sub(1 + next.chars().count() as u16));
        put(buf, next_x, y - 1, &next, on(DIM, CARD));
        if whole {
            tell(buf, left.x + 2, y + 1, left.width - 4);
        }

        // Right: attributes, the numbers of battle, and the gear.
        let gx = left.right() + 2;
        if gx + 30 > area.right() {
            return;
        }
        let right = Rect::new(gx, top, area.right() - gx, left.height);
        put(buf, gx, top, tr("Attributes"), style(GOLD));
        buf.set_style(
            Rect::new(gx, top + 1, right.width, 7 - 2 * tight).intersection(area),
            on(TEXT, CARD),
        );
        let half = right.width / 2;
        for (k, a) in crate::content::Attr::ALL.iter().enumerate() {
            let cx = gx + 1 + (k as u16 / 3) * half;
            let ry = top + 2 - tight + (k as u16 % 3) * 2;
            let v = d.stats.get(*a);
            put(buf, cx, ry, a.long(), on(TEXT, CARD));
            put(buf, cx + 15, ry, &format!("{v:>2}"), on(LEMON, CARD));
            let cols = half.saturating_sub(21);
            if ry < area.bottom() && cols > 2 {
                app.surface.paint_fine(
                    buf,
                    Rect::new(cx + 18, ry, cols, 1),
                    &bar(cols, v, 25, GOLD, CARD),
                );
            }
        }
        let fy = top + FIGHT_ROW - 2 * tight;
        put(buf, gx, fy, tr("In battle"), style(GOLD));
        let fight = [
            (tr("Attack"), d.attack.to_string()),
            (tr("Defence"), d.defense.to_string()),
            (tr("Magic"), d.magic.to_string()),
            (tr("Spirit"), d.spirit.to_string()),
            (tr("Speed"), d.speed.to_string()),
            (tr("Critical hit"), format!("{:.0}%", d.crit * 100.0)),
        ];
        let third = right.width / 3;
        let widest = fight.iter().map(|(l, _)| l.chars().count()).max();
        if usize::from(third) < widest.unwrap_or(0) + 3 {
            // Too narrow for three side by side: two columns, a name and its number on a line.
            let r = Rect::new(gx, fy + 1, right.width, 5);
            buf.set_style(r.intersection(area), on(TEXT, CARD));
            for (k, (label, value)) in fight.iter().enumerate() {
                let cx = gx + 1 + (k as u16 / 3) * half;
                let ry = fy + 2 + k as u16 % 3;
                put(buf, cx, ry, label, on(DIM, CARD));
                let vx = cx + 17 - value.chars().count() as u16;
                put(buf, vx, ry, value, on(TEXT, CARD));
            }
        } else {
            for (k, (label, value)) in fight.iter().enumerate() {
                let cx = gx + (k as u16 % 3) * third;
                let ry = fy + 1 + (k as u16 / 3) * 3;
                let r = Rect::new(cx, ry, third.saturating_sub(1), 2);
                buf.set_style(r.intersection(area), on(TEXT, CARD));
                put(buf, cx + 1, ry, label, on(DIM, CARD));
                put(buf, cx + 1, ry + 1, value, on(TEXT, CARD));
            }
        }
        if whole {
            let ey = fy + 8;
            let worn = Rect::new(gx, ey, right.width, area.bottom().saturating_sub(ey));
            self.draw_worn(app, buf, worn, 2);
        }
    }

    /// What the shown member wears, a slot every `step` lines under the title.
    fn draw_worn(&self, app: &App, buf: &mut Buffer, r: Rect, step: u16) {
        let content = &app.ctx.content;
        let c = &app.session.as_ref().unwrap().g.party[self.member];
        let put = |buf: &mut Buffer, x: u16, y: u16, text: &str, st| {
            buf.set_stringn(x, y, text, usize::from(r.right().saturating_sub(x)), st);
        };
        put(buf, r.x, r.y, tr("Equipment"), style(GOLD));
        for (k, slot) in Slot::ALL.iter().enumerate() {
            let ry = r.y + 1 + k as u16 * step;
            if ry >= r.bottom() {
                break;
            }
            buf.set_style(Rect::new(r.x, ry, r.width, 1), on(TEXT, CARD));
            let item = c.equipment.get(*slot);
            let pic = match item {
                Some(i) => {
                    let mut p = Canvas::new(3 * CW, CH, CARD);
                    p.blit(&item_icon(app, i, CARD), 1, -2);
                    p
                }
                None => slot_icon(*slot).canvas(CARD),
            };
            let pw = if item.is_some() { 3 } else { 2 };
            app.surface
                .paint_fine(buf, Rect::new(r.x + 1, ry, pw, 1), &pic);
            put(buf, r.x + 5, ry, slot.label(), on(DIM, CARD));
            match item {
                Some(i) => {
                    let def = content.item(i);
                    put(buf, r.x + 16, ry, &def.name, on(TEXT, CARD));
                    let plus = def.attack + def.defense + def.magic;
                    if plus != 0 {
                        let v = format!("{plus:+}");
                        put(buf, r.right() - 1 - v.len() as u16, ry, &v, on(GREEN, CARD));
                    }
                }
                None => put(buf, r.x + 16, ry, tr("none"), on(DIM, CARD)),
            }
        }
    }

    fn draw_formation(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let s = app.session.as_ref().unwrap();
        let order = formation_order(&s.g);
        let rows: Vec<(String, String, bool)> = order
            .iter()
            .enumerate()
            .map(|(k, id)| {
                let c = s.g.member(id).unwrap();
                let active = s.g.active.contains(id);
                let picked = self.sub == Sub::Picked(k);
                (
                    format!(
                        "{}{:<10} {}",
                        if picked { "* " } else { "" },
                        c.name,
                        under_name(app, c)
                    ),
                    if active {
                        format!("#{}", s.g.active.iter().position(|a| a == id).unwrap() + 1)
                    } else {
                        tr("reserve").into()
                    },
                    true,
                )
            })
            .collect();
        let (l, r) = Self::split(area, 40);
        let r = card(buf, r);
        self.list(app, buf, l, &rows, self.cursor);
        let lines = vec![
            Line::styled(tr("Pick one member, then another to swap them."), t.text()),
            Line::styled(
                tr("Pick the same member twice to move them between the line-up and the reserve."),
                t.text(),
            ),
            Line::from(""),
            Line::styled(tr("Members in front are attacked more often."), t.dim()),
        ];
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .render(r, buf);
    }

    /// The quests under a heading for each kind there is, main ones first. A title keeps its
    /// colour under the cursor, and is duller once the quest is over.
    fn quest_list(&self, app: &App, buf: &mut Buffer, area: Rect, list: &[(String, QuestPhase)]) {
        let content = &app.ctx.content;
        let g = &app.session.as_ref().unwrap().g;
        // The rows: a heading, or the place of a quest in the list.
        let mut rows: Vec<Result<usize, bool>> = Vec::new();
        let mut kind = None;
        for (k, (id, _)) in list.iter().enumerate() {
            let main = content.quests[id].is_main();
            if kind.replace(main) != Some(main) {
                rows.push(Err(main));
            }
            rows.push(Ok(k));
        }
        let step = if area.height >= 16 { 2 } else { 1 };
        let n = usize::from(area.height.div_ceil(step));
        let at = rows.iter().position(|r| *r == Ok(self.cursor));
        let start = ui::scroll(at.unwrap_or(0), n);
        for (i, row) in rows.iter().skip(start).take(n).enumerate() {
            let r = Rect::new(area.x, area.y + i as u16 * step, area.width, 1);
            let k = match row {
                Err(main) => {
                    let heading = if *main {
                        tr("Main quests")
                    } else {
                        tr("Side quests")
                    };
                    let fg = view::quest_color(*main);
                    buf.set_stringn(r.x, r.y, heading, usize::from(r.width), style(fg));
                    continue;
                }
                Ok(k) => *k,
            };
            let (id, phase) = &list[k];
            let q = &content.quests[id];
            let right = match phase {
                QuestPhase::Active if g.follows(id) => tr("followed"),
                QuestPhase::Done => tr("done"),
                QuestPhase::Failed => tr("failed"),
                QuestPhase::Expired => tr("expired"),
                _ => "",
            };
            let here = k == self.cursor && !self.nav;
            let bg = if here { CARD_HI } else { PANEL };
            let mut fg = view::quest_color(q.is_main());
            if *phase != QuestPhase::Active {
                fg = fg.lerp(PANEL, 0.45);
            }
            let label = shortened(&q.title, right, r.width);
            let sign = view::quest_icon(q.is_main()).canvas(bg);
            self.list_row(app, buf, r, here, Some(sign), &label, right, fg);
            let words = Rect::new(r.x + 4, r.y, label.chars().count() as u16, 1);
            buf.set_style(words.intersection(r), on(fg, bg));
        }
    }

    fn draw_quests(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let list = quests(app);
        let (l, r) = Self::split(area, 34);
        let r = card(buf, r);
        if list.is_empty() {
            empty_note(buf, l, tr("No quests yet."), t.dim());
        }
        self.quest_list(app, buf, l, &list);
        if let Some((id, _)) = list.get(self.cursor) {
            let q = &content.quests[id];
            let giver = content
                .npcs
                .get(&q.giver)
                .map(|n| n.name.clone())
                .unwrap_or_else(|| q.giver.clone());
            let color = t.color(view::quest_color(q.is_main()));
            let kind = if q.is_main() {
                tr("Main quest")
            } else {
                tr("Side quest")
            };
            let mut lines = vec![
                Line::styled(q.title.clone(), t.title().fg(color)),
                Line::styled(kind, t.text().fg(color)),
            ];
            if !q.found {
                lines.push(Line::styled(
                    trf("From {giver}", &[("giver", &giver)]),
                    t.dim(),
                ));
            }
            lines.push(Line::styled(q.description.clone(), t.text()));
            lines.push(Line::from(""));
            for o in &q.objectives {
                let done = s.g.objective_done(id, &o.id, content);
                let have = s.g.objective_progress(id, &o.id, content);
                let mark = if done { "✓" } else { "·" };
                let count = if o.count > 1 {
                    format!(" ({have}/{})", o.count)
                } else {
                    String::new()
                };
                let opt = if o.optional {
                    format!(" {}", tr("(optional)"))
                } else {
                    String::new()
                };
                lines.push(Line::from(vec![
                    Span::styled(format!("{mark} "), if done { t.good() } else { t.accent() }),
                    Span::styled(
                        format!(
                            "{}{count}{opt}",
                            s.g.text_now(&o.text, &o.text_when, content)
                        ),
                        if done { t.dim() } else { t.text() },
                    ),
                ]));
            }
            tale(app, buf, r, lines);
        }
    }

    fn draw_codex(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let list = codex(app);
        let (l, r) = Self::split(area, 32);
        let r = card(buf, r);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|(title, section, _)| (title.clone(), section.clone(), true))
            .collect();
        if rows.is_empty() {
            empty_note(buf, l, tr("Nothing recorded yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        if let Some((title, _, text)) = list.get(self.cursor) {
            let mut lines = vec![Line::styled(title.clone(), t.title()), Line::from("")];
            lines.extend(
                text.split('\n')
                    .map(|l| Line::styled(l.to_string(), t.text())),
            );
            tale(app, buf, r, lines);
        }
    }

    fn draw_bestiary(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let list = bestiary(app);
        let (l, r) = Self::split(area, 28);
        let r = card(buf, r);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|id| {
                let e = &s.g.bestiary[id];
                let def = content.enemy(id);
                (
                    if def.rare_of.is_some() {
                        format!("* {}", def.name)
                    } else {
                        def.name.clone()
                    },
                    format!("{}", e.defeated),
                    e.defeated > 0,
                )
            })
            .collect();
        if rows.is_empty() {
            empty_note(buf, l, tr("No creatures met yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        let Some(id) = list.get(self.cursor) else {
            return;
        };
        let def = content.enemy(id);
        let entry = &s.g.bestiary[id];
        let list_or = |v: Vec<&str>| {
            if v.is_empty() {
                tr("unknown").to_string()
            } else {
                v.join(", ")
            }
        };
        let mut lines = vec![
            Line::from(vec![
                Span::styled(def.name.clone(), t.title()),
                Span::styled(format!("   {}", def.species), t.dim()),
            ]),
            Line::styled(trf("Found in {place}", &[("place", &def.habitat)]), t.dim()),
        ];
        if let Some(base) = def.rare_of.as_deref().and_then(|b| content.enemies.get(b)) {
            lines.push(Line::styled(
                trf("Rare form of {base}", &[("base", &base.name)]),
                t.good(),
            ));
        }
        let desc_at = lines.len();
        lines.push(Line::styled(def.description.clone(), t.text()));
        // A phase with neither new art nor a name is the same creature: no form to list.
        let forms = def.phases.iter().enumerate().take(entry.forms as usize);
        for (n, p) in forms.filter(|(_, p)| !p.sprite.is_empty() || p.name.is_some()) {
            let name = p.name.as_deref().unwrap_or(&def.name);
            lines.push(Line::styled(
                match n {
                    0 => trf("Second form: {name}", &[("name", name)]),
                    1 => trf("Third form: {name}", &[("name", name)]),
                    _ => trf(
                        "Form {n}: {name}",
                        &[("n", &(n + 2).to_string()), ("name", name)],
                    ),
                },
                t.dim(),
            ));
        }
        if entry.defeated > 0 {
            lines.push(Line::from(vec![
                Span::styled(format!("{} ", tr("Weak to")), t.dim()),
                Span::styled(
                    list_or(entry.weaknesses.iter().map(|e| e.label()).collect()),
                    t.good(),
                ),
                Span::styled(format!("   {} ", tr("Resists")), t.dim()),
                Span::styled(
                    list_or(entry.resistances.iter().map(|e| e.label()).collect()),
                    t.bad(),
                ),
            ]));
            if !def.diet.is_empty() {
                lines.push(Line::styled(
                    trf("Eats {food}", &[("food", &def.diet)]),
                    t.dim(),
                ));
            }
        } else {
            lines.push(Line::styled(tr("Defeat one to learn more."), t.dim()));
        }
        lines.push(Line::styled(
            trf(
                "Seen {seen}   Defeated {defeated}",
                &[
                    ("seen", &entry.seen.to_string()),
                    ("defeated", &entry.defeated.to_string()),
                ],
            ),
            t.dim(),
        ));
        // The whole entry always shows, its last lines too. The picture above it is half size
        // when taller than half the card, and smaller still to leave the text the rows it
        // needs; when even a small picture leaves too few, there is none, and on a card too
        // short for the text alone the description is cut short.
        let mut text = Paragraph::new(lines.clone()).wrap(Wrap { trim: true });
        let needed = text_rows(&text, r.width);
        if needed > r.height {
            text = Paragraph::new(shorten(lines, desc_at, r)).wrap(Wrap { trim: true });
        }
        let room = r.height.saturating_sub(needed + 1);
        let mut text_area = r;
        let picture = view::sprite_canvas(app, &def.sprite, "idle_0", &def.recolor, CARD)
            .map(|c| {
                if c.height as u16 / 2 > r.height / 2 {
                    c.half()
                } else {
                    c
                }
            })
            .map(|c| {
                if (c.height as u16).div_ceil(2) > room {
                    c.shrink(usize::from(room) * 2)
                } else {
                    c
                }
            })
            .filter(|c| c.height >= 16);
        if let Some(c) = picture {
            let rows = (c.height as u16).div_ceil(2);
            app.surface
                .paint_small(buf, Rect::new(r.x, r.y, c.width as u16, rows), &c);
            text_area = Rect::new(
                r.x,
                r.y + rows + 1,
                r.width,
                r.height.saturating_sub(rows + 1),
            );
        }
        text.render(text_area, buf);
    }

    /// Factions, how they fare and how they see the party, and what is going on.
    fn draw_world(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let w = &app.session.as_ref().unwrap().g.world;
        let rows: Vec<(String, String, bool)> = listed_factions(content)
            .map(|f| {
                let cond = w.faction(&f.id).map_or("", |s| s.condition());
                (f.name.clone(), cond.to_string(), true)
            })
            .collect();
        // Wide enough for every name whole beside how it fares.
        let widest = (rows.iter())
            .map(|(name, cond, _)| (name.chars().count() + cond.chars().count() + 7) as u16)
            .max();
        let (l, r) = Self::split(area, widest.unwrap_or(0).clamp(30, 40));
        let r = card(buf, r);
        self.list(app, buf, l, &rows, self.cursor);
        let mut lines = Vec::new();
        if let Some(f) = listed_factions(content).nth(self.cursor) {
            let st = w.faction(&f.id).cloned().unwrap_or_default();
            lines.push(Line::from(vec![
                Span::styled(f.name.clone(), t.title()),
                Span::styled(
                    format!(
                        "   {}",
                        trf(
                            "{label}, led by {leader}",
                            &[("label", &f.label), ("leader", &f.leader)]
                        )
                    ),
                    t.dim(),
                ),
            ]));
            lines.push(Line::styled(f.goal.clone(), t.text()));
            lines.push(Line::default());
            let labels = [tr("Stores"), tr("Strength")];
            let w = labels.iter().map(|l| l.chars().count()).max().unwrap_or(0) + 1;
            for (label, v) in labels.into_iter().zip([st.resources, st.strength]) {
                lines.push(Line::from(vec![
                    Span::styled(format!("{label:<w$}"), t.dim()),
                    t.gauge(v, 100, 12, t.accent()),
                ]));
            }
            lines.push(Line::from(vec![
                Span::styled(format!("{} ", tr("Toward you")), t.dim()),
                Span::styled(st.regard(), t.gold()),
            ]));
        }
        lines.push(Line::default());
        lines.push(Line::styled(tr("News"), t.title()));
        let news = w.active_events(content);
        if news.is_empty() {
            lines.push(Line::styled(tr("Nothing out of the ordinary."), t.dim()));
        }
        for e in news {
            let who = content
                .factions
                .get(&e.faction)
                .map_or("", |f| f.name.as_str());
            lines.push(Line::from(vec![
                Span::styled(e.title.clone(), t.text()),
                Span::styled(format!("  ({who})"), t.dim()),
            ]));
        }
        tale(app, buf, r, lines);
    }

    fn draw_people(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let w = &s.g.world;
        let list = people(app);
        let (l, r) = Self::split(area, 30);
        let r = card(buf, r);
        let rows: Vec<(String, String, bool)> = list
            .iter()
            .map(|id| {
                let name = content
                    .npcs
                    .get(id)
                    .map(|n| n.name.clone())
                    .or_else(|| content.companions.get(id).map(|c| c.name.clone()))
                    .unwrap_or_else(|| id.clone());
                (name, w.npcs[id].toward_player.describe().into(), true)
            })
            .collect();
        let header = Line::from(vec![
            Span::styled(format!("{} ", tr("Standing:")), t.dim()),
            Span::styled(w.standing(), t.gold()),
            Span::styled(format!(" ({})", w.reputation), t.dim()),
        ]);
        buf.set_line(l.x, l.y, &header, l.width);
        let l = Rect::new(l.x, l.y + 2, l.width, l.height.saturating_sub(2));
        if rows.is_empty() {
            empty_note(buf, l, tr("You haven't met anyone yet."), t.dim());
        }
        self.list(app, buf, l, &rows, self.cursor);
        let Some(id) = list.get(self.cursor) else {
            let lines: Vec<Line> = w
                .chronicle
                .iter()
                .rev()
                .take(r.height as usize)
                .flat_map(|c| {
                    let mut l = vec![Line::styled(c.text.clone(), t.text())];
                    if let Some(tale) = app.ai.tales.get(&super::ai::entry_key(c)) {
                        l.push(Line::styled(format!("  {tale}"), t.dim()));
                    }
                    l
                })
                .collect();
            Paragraph::new(lines)
                .wrap(Wrap { trim: true })
                .render(r, buf);
            return;
        };
        let st = &w.npcs[id];
        let mut lines = Vec::new();
        if let Some(n) = content.npcs.get(id) {
            lines.push(Line::from(vec![
                Span::styled(n.name.clone(), t.title()),
                Span::styled(format!("   {}, {}", n.occupation, n.age), t.dim()),
            ]));
        } else if let Some(c) = content.companions.get(id) {
            lines.push(Line::styled(c.name.clone(), t.title()));
            let bio = s.g.text_now(&c.bio, &c.description_when, content);
            lines.push(Line::styled(bio.to_string(), t.dim()));
        }
        let rel = &st.toward_player;
        // The labels line up after the longest one in the language of the moment.
        let w = [tr("Friendship"), tr("Trust"), tr("Respect"), tr("Approval")]
            .iter()
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0)
            + 1;
        let bar = |label: &str, v: f32| {
            Line::from(vec![
                Span::styled(format!("{label:<w$}"), t.dim()),
                t.gauge(
                    ((v + 1.0) * 50.0) as i32,
                    100,
                    10,
                    if v >= 0.0 { t.good() } else { t.bad() },
                ),
            ])
        };
        lines.push(Line::from(""));
        lines.push(bar(tr("Friendship"), rel.friendship));
        lines.push(bar(tr("Trust"), rel.trust));
        lines.push(bar(tr("Respect"), rel.respect));
        if content.companions.contains_key(id) {
            lines.push(bar(tr("Approval"), rel.affection));
        }
        lines.push(Line::styled(
            trf("Talked {n} times", &[("n", &st.talks.to_string())]),
            t.dim(),
        ));
        let source = super::summary_source(st);
        if !source.is_empty() {
            let name = content
                .npcs
                .get(id)
                .map(|n| n.name.clone())
                .or_else(|| content.companions.get(id).map(|c| c.name.clone()))
                .unwrap_or_default();
            let summary = app
                .ai
                .summaries
                .get(id)
                .cloned()
                .unwrap_or_else(|| crate::ai::tasks::fallback_summary(&name, &source));
            lines.push(Line::from(""));
            lines.push(Line::styled(summary, t.text()));
        }
        let mems: Vec<&crate::world::Memory> = st
            .memories
            .iter()
            .filter(|m| m.category == "player")
            .rev()
            .take(4)
            .collect();
        if !mems.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::styled(tr("Remembers that you..."), t.accent()));
            for m in mems {
                let how = if m.source == "rumor" {
                    format!(" {}", tr("(heard it)"))
                } else {
                    String::new()
                };
                lines.push(Line::styled(format!("  {}{how}", m.text), t.text()));
            }
        }
        tale(app, buf, r, lines);
    }

    fn draw_map(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let f = &s.field;
        buf.set_string(area.x, area.y, &f.name, t.title());
        let area = Rect::new(
            area.x,
            area.y + 1,
            area.width,
            area.height.saturating_sub(1),
        );
        let scene = app.ctx.art.scene_palette(f.biome.as_deref());
        let colour = |x: i32, y: i32| f.tile(x, y).map(|i| scene.named(&content.tile(i).color));
        // The whole map, a pixel to a tile, at the largest whole zoom the page allows. A map
        // too large even at one device pixel a tile shrinks instead: each pixel stands for a
        // square of tiles and takes the colour most of them have.
        let (cw, ch) = app.surface.cell();
        let (aw, ah) = (
            (u32::from(area.width) * cw).max(1),
            (u32::from(area.height) * ch).max(1),
        );
        let (fw, fh) = (f.width.max(1) as u32, f.height.max(1) as u32);
        let n = fw.div_ceil(aw).max(fh.div_ceil(ah)).max(1);
        let (mw, mh) = (fw.div_ceil(n), fh.div_ceil(n));
        let zoom = (aw / mw).min(ah / mh).max(1);
        let (n, mw, mh) = (n as i32, mw as i32, mh as i32);
        // Rounded up, so the picture covers the page to its edges.
        let (pw, ph) = (aw.div_ceil(zoom) as i32, ah.div_ceil(zoom) as i32);
        let mut c = Canvas::new(pw as usize, ph as usize, INK);
        let (ox, oy) = ((pw - mw) / 2, (ph - mh) / 2);
        for my in 0..mh {
            for mx in 0..mw {
                let mut seen: Vec<(Rgb, u32)> = Vec::new();
                for y in my * n..(my * n + n).min(f.height) {
                    for x in mx * n..(mx * n + n).min(f.width) {
                        if let Some(col) = colour(x, y) {
                            match seen.iter_mut().find(|(c, _)| *c == col) {
                                Some((_, k)) => *k += 1,
                                None => seen.push((col, 1)),
                            }
                        }
                    }
                }
                if let Some((col, _)) = seen.iter().max_by_key(|(_, k)| *k) {
                    c.set(ox + mx, oy + my, *col);
                }
            }
        }
        // The party, blinking: a light square about a dozen device pixels across, ringed
        // dark when it covers more than one tile.
        if (app.frame / 10).is_multiple_of(2) {
            let m = (12 / zoom as i32).max(1) | 1;
            let (hx, hy) = (ox + s.g.x / n - m / 2, oy + s.g.y / n - m / 2);
            if m > 1 {
                c.fill_rect(hx - 1, hy - 1, m + 2, m + 2, INK);
            }
            c.fill_rect(hx, hy, m, m, Rgb(0xfb, 0xf6, 0xe9));
        }
        app.surface.paint_at(buf, area, zoom, &c);
    }

    fn draw_save(&self, app: &App, buf: &mut Buffer, area: Rect) {
        let infos = app
            .ctx
            .store
            .as_ref()
            .and_then(|s| s.list().ok())
            .unwrap_or_default();
        // Cards of five rows when there is room, else of three.
        let card_h: u16 = if area.height >= 40 { 5 } else { 3 };
        let mut y = area.y;
        buf.set_string(area.x, y, tr("Saved by the game"), style(GOLD));
        y += 1;
        let auto = infos.iter().find(|i| i.slot == 0);
        self.slot_card(
            app,
            buf,
            Rect::new(area.x, y, area.width, card_h),
            tr("Auto"),
            auto,
            false,
        );
        y += card_h + 1;
        buf.set_string(area.x, y, tr("Your slots"), style(GOLD));
        y += 1;
        for slot in 1..=5 {
            if y + card_h > area.bottom() {
                break;
            }
            let info = infos.iter().find(|i| i.slot == slot);
            let here = !self.nav && self.cursor + 1 == slot as usize;
            self.slot_card(
                app,
                buf,
                Rect::new(area.x, y, area.width, card_h),
                &slot.to_string(),
                info,
                here,
            );
            y += card_h + 1;
        }
        if cfg!(target_arch = "wasm32") && y < area.bottom() {
            let ny = area.bottom() - 1;
            app.surface
                .paint_fine(buf, Rect::new(area.x, ny, 2, 1), &Icon::Help.canvas(PANEL));
            buf.set_stringn(
                area.x + 3,
                ny,
                tr("In the browser your saves stay on this device. To keep a copy, export them from Settings."),
                usize::from(area.width.saturating_sub(3)),
                style(DIM),
            );
        }
    }

    /// One save on a card: its number, who and where, the chapter, the time played and when
    /// it was saved. An empty slot is an outline.
    #[allow(clippy::too_many_arguments)]
    fn slot_card(
        &self,
        app: &App,
        buf: &mut Buffer,
        r: Rect,
        name: &str,
        info: Option<&crate::persistence::SlotInfo>,
        here: bool,
    ) {
        let r = r.intersection(buf.area);
        if r.height == 0 {
            return;
        }
        let bg = if here { CARD_HI } else { CARD };
        match info {
            Some(_) => buf.set_style(r, on(TEXT, bg)),
            None => Block::default()
                .borders(Borders::ALL)
                .border_style(style(if here { GOLD } else { EDGE }))
                .style(on(TEXT, PANEL))
                .render(r, buf),
        }
        let bg = if info.is_some() { bg } else { PANEL };
        if here {
            let mut mark = Canvas::new(CW, usize::from(r.height) * CH, bg);
            mark.fill_rect(0, 0, 2, i32::from(r.height) * CH as i32, GOLD);
            app.surface
                .paint_fine(buf, Rect::new(r.x, r.y, 1, r.height), &mark);
        }
        // The number in a small box.
        let mid = r.y + r.height / 2;
        let bh = if r.height >= 5 { 3 } else { 1 };
        let boxr = Rect::new(r.x + 2, mid - bh / 2, 6, bh);
        buf.set_style(boxr, on(TEXT, LINE));
        let nw = name.chars().count() as u16;
        buf.set_string(
            boxr.x + (6u16.saturating_sub(nw)) / 2,
            mid,
            name,
            on(if info.is_some() { LEMON } else { DIM }, LINE),
        );
        let x = r.x + 10;
        let Some(i) = info else {
            buf.set_string(x, mid, tr("Empty"), on(DIM, bg));
            return;
        };
        let top = if r.height >= 5 { r.y + 1 } else { r.y };
        buf.set_string(
            x,
            top,
            format!("{}   {} {}", i.hero, tr("Lv"), i.level),
            on(if here { LEMON } else { TEXT }, bg),
        );
        app.surface
            .paint_fine(buf, Rect::new(x, top + 1, 2, 1), &Icon::Pin.canvas(bg));
        let right_w = 26;
        let room = usize::from(r.width.saturating_sub(10 + 3 + right_w + 2));
        buf.set_stringn(x + 3, top + 1, &i.location, room, on(TEXT, bg));
        let number = trf("Chapter {n}", &[("n", &i.chapter.to_string())]);
        // The chapter after the last one written has a number and no name yet.
        let chapter = match app.ctx.content.chapter(i.chapter) {
            _ if i.chapter == 0 => tr("Prologue").to_string(),
            Some(c) => format!("{number} · {}", c.name),
            None => number,
        };
        buf.set_stringn(x, top + 2, &chapter, room + 3, on(DIM, bg));
        let rx = r.right().saturating_sub(right_w);
        app.surface
            .paint_fine(buf, Rect::new(rx, top, 2, 1), &Icon::Clock.canvas(bg));
        buf.set_string(
            rx + 3,
            top,
            trf("Played {time}", &[("time", &play_time(i.play_seconds))]),
            on(TEXT, bg),
        );
        buf.set_string(
            rx + 3,
            top + 1,
            saved_ago(crate::persistence::now().saturating_sub(i.saved_at)),
            on(DIM, bg),
        );
    }

    fn draw_target(&self, app: &App, buf: &mut Buffer, rect: Rect, cursor: usize) {
        let t = &app.ctx.theme;
        let content = &app.ctx.content;
        let s = app.session.as_ref().unwrap();
        let n = s.g.active.len() as u16;
        let r = Rect::new(
            rect.right().saturating_sub(42),
            rect.y + 2,
            40.min(rect.width),
            n + 2,
        );
        let inner = t.frame(buf, r, tr("On whom?"));
        for (k, c) in s.g.active_members().iter().enumerate() {
            let d = c.derive(content);
            let mut line = t.row(format!("{:<10}", c.name), k == cursor, true);
            line.spans.push(if c.alive() {
                Span::styled(
                    format!("{} {}/{}", tr("HP"), c.hp, d.max_hp),
                    t.hp_style(c.hp, d.max_hp),
                )
            } else {
                Span::styled(in_the_coffin(), t.dim())
            });
            if d.max_mp > 0 && c.alive() {
                line.spans
                    .push(Span::styled(format!("  {} {}", tr("MP"), c.mp), t.mp()));
            }
            buf.set_line(inner.x, inner.y + k as u16, &line, inner.width);
        }
    }
}

/// Gold, time played, runes found and pages gathered: icon, name, value and its colour.
fn journey(app: &App) -> [(Icon, &'static str, String, Rgb); 4] {
    let content = &app.ctx.content;
    let g = &app.session.as_ref().unwrap().g;
    let pages: u32 = content
        .items
        .values()
        .filter(|i| i.id.starts_with("tidewright_page_"))
        .map(|i| g.count(&i.id))
        .sum();
    [
        (Icon::Coin, tr("Gold"), g.gold.to_string(), LEMON),
        (Icon::Clock, tr("Played"), play_time(g.play_seconds), TEXT),
        (
            Icon::Rune,
            tr("Runes"),
            format!("{} / {}", g.runes.len(), content.runes.len()),
            RUNE,
        ),
        (
            Icon::Page,
            tr("Tidewright's Pages"),
            pages.to_string(),
            TEXT,
        ),
    ]
}

/// The journey so far on a card, a name and its value every other line.
fn draw_journey(app: &App, buf: &mut Buffer, r: Rect) {
    buf.set_string(r.x, r.y, tr("Journey"), style(GOLD));
    let card = Rect::new(r.x, r.y + 1, r.width, r.height - 1);
    buf.set_style(card, on(TEXT, CARD));
    for (k, (icon, label, value, col)) in journey(app).into_iter().enumerate() {
        let y = card.y + 2 * k as u16;
        app.surface
            .paint_fine(buf, Rect::new(card.x + 1, y, 2, 1), &icon.canvas(CARD));
        let vw = value.chars().count() as u16;
        let room = card.width.saturating_sub(vw + 6);
        // A long name takes the line under it too, which is free.
        let lines = super::kit::wrap(label, usize::from(room));
        for (y, l) in (y..).zip(lines.iter().take(2)) {
            buf.set_string(card.x + 4, y, l, on(DIM, CARD));
        }
        buf.set_string(card.right() - 1 - vw, y, &value, on(col, CARD));
    }
}

/// The journey so far on one line, for menus too low for the card: with the icons where they
/// fit too, and as many of its parts as do.
fn journey_line(app: &App, buf: &mut Buffer, r: Rect) {
    let facts = journey(app);
    let len = |t: &str| t.chars().count() as u16;
    let title = tr("Journey");
    let bare = facts
        .iter()
        .map(|(_, l, v, _)| len(l) + len(v) + 3)
        .sum::<u16>()
        + len(title);
    let icons = bare + 3 * facts.len() as u16 <= r.width;
    buf.set_stringn(r.x, r.y, title, usize::from(r.width), style(GOLD));
    let mut x = r.x + len(title) + 2;
    for (icon, label, value, col) in facts {
        let pic = if icons { 3 } else { 0 };
        if x + pic + len(label) + 1 + len(&value) > r.right() {
            break;
        }
        if icons {
            app.surface
                .paint_fine(buf, Rect::new(x, r.y, 2, 1), &icon.canvas(PANEL));
            x += pic;
        }
        buf.set_string(x, r.y, label, style(DIM));
        x += len(label) + 1;
        buf.set_string(x, r.y, &value, style(col));
        x += len(&value) + 2;
    }
}

/// Where the numbers of battle start on the Status page, under the attributes, and the rows of
/// what a member wears: the title and a line a slot.
const FIGHT_ROW: u16 = 9;
const GEAR_ROWS: u16 = 1 + Slot::ALL.len() as u16;

/// The menu at its fullest, in cells: what the approved layout was drawn for.
const FRAME_W: u16 = 166;
const FRAME_H: u16 = 56;
/// A chosen option among others.
pub(super) const PILL: Rgb = Rgb(0x45, 0x3a, 0x60);

/// Where the parts of the menu go inside its frame, and how much of the list fits.
struct Shape {
    inner: Rect,
    /// The list of pages, and the journey under it.
    rail: Rect,
    divider: u16,
    page: Rect,
    /// The row of keys along the bottom.
    foot_y: u16,
    /// Rows from one entry of the list to the next, and between groups.
    step: u16,
    gap: u16,
    /// Room for the keys beside the entries, the journey and the large title.
    caps: bool,
    /// The journey as a card under the list; without room for it, a line along the top.
    journey: bool,
    big_header: bool,
}

impl Shape {
    fn of(frame: Rect) -> Shape {
        let inner = Rect::new(
            frame.x + 1,
            frame.y + 1,
            frame.width.saturating_sub(2),
            frame.height.saturating_sub(2),
        );
        let rail_w = if inner.width >= 140 {
            31
        } else if inner.width >= 100 {
            24
        } else {
            20
        };
        let foot_y = inner.bottom().saturating_sub(1);
        let top = inner.y + 1;
        // On a low screen the page goes down to the rule over the keys.
        let clear = if inner.height < 35 { 1 } else { 2 };
        let bottom = foot_y.saturating_sub(clear).max(top);
        let rail = Rect::new(inner.x + 1, top, rail_w, bottom - top);
        let divider = rail.right() + 1;
        let page_x = divider + 2;
        let page = Rect::new(
            page_x,
            top,
            inner.right().saturating_sub(1).saturating_sub(page_x),
            bottom - top,
        );
        let groups = GROUP_STARTS.len() as u16;
        let entries = PAGES.len() as u16;
        let journey_rows = 10;
        let (step, gap, journey) = if rail.height >= groups + 2 * entries + 2 + journey_rows {
            (2, 1, true)
        } else if rail.height >= groups + entries + 2 + journey_rows {
            (1, 1, true)
        } else if rail.height >= 2 * groups + entries {
            (1, 1, false)
        } else {
            (1, 0, false)
        };
        Shape {
            inner,
            rail,
            divider,
            page,
            foot_y,
            step,
            gap,
            caps: rail_w >= 24,
            journey,
            big_header: page.height >= 30 && page.width >= 60,
        }
    }
}

/// Keys as key caps, each followed by what it does, along `r`.
pub(super) fn hints(app: &App, buf: &mut Buffer, r: Rect, items: &[(Vec<String>, &str)]) {
    let mut x = r.x;
    for (keys, label) in items {
        for k in keys {
            let w = k.chars().count() as u16 + 1;
            if x + w > r.right() {
                return;
            }
            app.surface
                .paint_fine(buf, Rect::new(x, r.y, w, 1), &key_cap(k, PANEL));
            x += w + 1;
        }
        let lw = label.chars().count() as u16;
        if x + lw > r.right() {
            return;
        }
        buf.set_string(x, r.y, *label, style(DIM));
        x += lw + 4;
    }
}

/// The items in the bag that the Items page's tab `tab` shows.
fn tab_items(app: &App, tab: usize) -> Vec<String> {
    let content = &app.ctx.content;
    items(app)
        .into_iter()
        .filter(|i| item_tab(content.item(i).kind) == tab)
        .collect()
}

/// A page's title over `p`, the page area: its icon and name (twice the size when `big`), the
/// line under them, and under that the body, which it gives back.
pub(super) fn page_header(
    app: &App,
    buf: &mut Buffer,
    p: Rect,
    big: bool,
    (icon, title, subtitle): (Icon, &str, &str),
) -> Rect {
    if big {
        let cols = ((30 + 12 * title.chars().count()) as u16).div_ceil(CW as u16);
        let cols = cols.min(p.width);
        let mut c = Canvas::new(usize::from(cols) * CW, 2 * CH, PANEL);
        // The icon at twice its size, then the title at twice the font.
        let rows = icon.rows();
        for (j, row) in rows.iter().enumerate() {
            for (i, k) in row.chars().enumerate() {
                if let Some(col) = icon_ink(k) {
                    c.fill_rect(i as i32 * 2, 1 + j as i32 * 2, 2, 2, col);
                }
            }
        }
        big_text(&mut c, 30, 3, title, LEMON, 2);
        app.surface
            .paint_fine(buf, Rect::new(p.x, p.y, cols, 2), &c);
        buf.set_stringn(p.x, p.y + 2, subtitle, usize::from(p.width), style(DIM));
        for x in p.x..p.right() {
            buf.set_string(x, p.y + 3, "─", style(EDGE));
        }
        Rect::new(p.x, p.y + 5, p.width, p.height.saturating_sub(5))
    } else {
        app.surface
            .paint_fine(buf, Rect::new(p.x, p.y, 2, 1), &icon.canvas(PANEL));
        buf.set_stringn(p.x + 3, p.y, title, usize::from(p.width) - 3, style(LEMON));
        for x in p.x..p.right() {
            buf.set_string(x, p.y + 1, "─", style(EDGE));
        }
        Rect::new(p.x, p.y + 2, p.width, p.height.saturating_sub(2))
    }
}

/// Where a page goes in the menu drawn over `area`: the page area, the row of keys at the
/// bottom, all of the menu right of the list (to draw another page over it), and whether the
/// title is large.
pub(super) struct PagePlace {
    pub page: Rect,
    pub foot: Rect,
    pub cover: Rect,
    pub big: bool,
}

pub(super) fn page_place(area: Rect) -> PagePlace {
    let frame = ui::centered(area, area.width.min(FRAME_W), area.height.min(FRAME_H));
    let shape = Shape::of(frame);
    let x = shape.divider + 1;
    PagePlace {
        page: shape.page,
        foot: Rect::new(shape.page.x, shape.foot_y, shape.page.width, 1),
        cover: Rect::new(
            x,
            shape.page.y,
            shape.inner.right().saturating_sub(x),
            (shape.foot_y + 1).saturating_sub(shape.page.y),
        ),
        big: shape.big_header,
    }
}

/// A window in the menu's style: the plain gold frame on the panel, `icon` and `title` on
/// its top edge, like the place on the side panel.
pub(super) fn window(app: &App, buf: &mut Buffer, frame: Rect, icon: Icon, title: &str) {
    Clear.render(frame, buf);
    buf.set_style(frame, on(TEXT, PANEL));
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(style(GOLD))
        .style(on(TEXT, PANEL))
        .render(frame, buf);
    app.surface.paint_fine(
        buf,
        Rect::new(frame.x + 1, frame.y, 2, 1),
        &icon.canvas(PANEL),
    );
    buf.set_string(frame.x + 3, frame.y, format!(" {title} "), style(LEMON));
}

/// Lines from one item of a list to the next: three, a gap between them, when all of
/// `n` fit in `height`, else two.
pub(super) fn item_step(n: usize, height: u16) -> u16 {
    if n * 3 <= usize::from(height) { 3 } else { 2 }
}

/// A row of an item list, two lines high: a band when chosen, with the gold mark, and the
/// 16x16 picture whole, the text from four cells in. `pic` is drawn on CARD_HI, which
/// gives way to the band's colour. Gives that colour, for the text.
pub(super) fn item_band(app: &App, buf: &mut Buffer, r: Rect, here: bool, pic: &Canvas) -> Rgb {
    let bg = if here { CARD_HI } else { PANEL };
    buf.set_style(r, on(TEXT, bg));
    let mut c = Canvas::new(3 * CW, 2 * CH, bg);
    if here {
        c.fill_rect(0, 0, 2, 2 * CH as i32, GOLD);
    }
    for y in 0..pic.height {
        for x in 0..pic.width {
            let px = pic.get(x, y);
            if px != CARD_HI {
                c.fill_rect(2 + x as i32, 4 + y as i32, 1, 1, px);
            }
        }
    }
    app.surface
        .paint_fine(buf, Rect::new(r.x, r.y, 3, r.height.min(2)), &c);
    bg
}

/// The item's picture at twice its size in a small frame, for the top of its card: 7 by 3
/// cells. `lift` raises the picture inside the frame by that many pixels; `border` is the
/// frame's colour.
pub(super) fn item_picture(app: &App, id: &str, lift: i32, border: Rgb) -> Canvas {
    let mut pic = Canvas::new(7 * CW, 3 * CH, CARD);
    pic.fill_rect(0, 0, 36, 36, border);
    pic.fill_rect(1, 1, 34, 34, CARD_HI);
    let icon = item_icon(app, id, CARD_HI);
    for y in 0..icon.height {
        for x in 0..icon.width {
            let py = 2 + 2 * y as i32 - lift;
            if py >= 1 && py + 2 <= 35 {
                pic.fill_rect(2 + 2 * x as i32, py, 2, 2, icon.get(x, y));
            }
        }
    }
    pic
}

/// Where [`item_picture`] goes on a card.
pub(super) fn item_picture_at(card: Rect) -> Rect {
    Rect::new(card.x + 2, card.y + 1, 7, 3)
}

/// The top of an item's card: the card's ground, the picture at twice its size in a small
/// frame, the name, what it is, and `third` after a coin when given.
pub(super) fn item_head(app: &App, buf: &mut Buffer, card: Rect, id: &str, third: Option<&str>) {
    let d = app.ctx.content.item(id);
    buf.set_style(card, on(TEXT, CARD));
    let pic = item_picture(app, id, 0, LINE);
    app.surface.paint_fine(buf, item_picture_at(card), &pic);
    let tx = card.x + 10;
    let tw = usize::from(card.right().saturating_sub(tx + 1));
    let name = ui::marquee(&d.name, tw, app.frame);
    buf.set_string(tx, card.y + 1, name, on(LEMON, CARD));
    let kind = ui::marquee(&item_kind_in(d, tw), tw, app.frame);
    buf.set_string(tx, card.y + 2, kind, on(DIM, CARD));
    if let Some(text) = third {
        app.surface.paint_fine(
            buf,
            Rect::new(tx, card.y + 3, 2, 1),
            &Icon::Coin.canvas(CARD),
        );
        buf.set_stringn(
            tx + 3,
            card.y + 3,
            text,
            tw.saturating_sub(3),
            on(DIM, CARD),
        );
    }
}

/// A row's text in `room` characters: on the chosen row a carousel that shows all of it in
/// turn, on the others cut short with "…".
pub(super) fn row_text(text: &str, room: usize, here: bool, frame: u64) -> String {
    if here {
        ui::marquee(text, room, frame)
    } else {
        ui::ellipsize(text, room)
    }
}

/// What an item is, in a few words: its kind and, for something to use, what it does.
pub(super) fn item_kind_line(d: &crate::content::ItemDef) -> String {
    let kind = match d.kind {
        ItemKind::Consumable => tr("Consumable"),
        ItemKind::Weapon | ItemKind::Armor => d.slot.map_or(tr("Gear"), |s| s.label()),
        ItemKind::Key => tr("Key item"),
        ItemKind::Collectible => tr("Keepsake"),
    };
    let Some(u) = d
        .use_effect
        .as_ref()
        .filter(|_| d.kind == ItemKind::Consumable)
    else {
        return kind.to_string();
    };
    let does = if u.damage > 0 {
        tr("hurts an enemy")
    } else if u.escape {
        tr("ends a battle")
    } else if u.warp_home {
        tr("takes the party back to the inn")
    } else if u.repel() > 0 {
        tr("keeps battles away")
    } else if u.all {
        tr("helps the whole party")
    } else {
        tr("helps one ally")
    };
    format!("{kind} · {does}")
}

/// The same in `room` characters: what it does without its kind where the two do not fit.
fn item_kind_in(d: &crate::content::ItemDef, room: usize) -> String {
    let whole = item_kind_line(d);
    match whole.split_once(" · ") {
        Some((_, does)) if whole.chars().count() > room => does.to_string(),
        _ => whole,
    }
}

/// The frame of the `items` sprite that pictures an item: its own, else the one for its
/// kind (`type_weapon`, `type_consumable`, ...). None when the art has neither.
pub fn item_frame<'a>(app: &'a App, id: &str) -> Option<&'a str> {
    let d = app.ctx.content.item(id);
    let kind = match (d.kind, d.slot) {
        (_, Some(Slot::Weapon)) | (ItemKind::Weapon, None) => "type_weapon",
        (_, Some(Slot::Body)) | (ItemKind::Armor, None) => "type_body",
        (_, Some(Slot::Head)) => "type_head",
        (_, Some(Slot::Shield)) => "type_shield",
        (_, Some(Slot::Accessory)) => "type_accessory",
        (ItemKind::Consumable, None) => "type_consumable",
        (ItemKind::Key, None) => "type_key",
        (ItemKind::Collectible, None) => "type_collectible",
    };
    let sp = app.ctx.art.sprite("items")?;
    sp.frame(id)
        .or_else(|| sp.frame(kind))
        .map(|f| f.name.as_str())
}

/// An item's picture, 16 pixels square: its frame of the `items` sprite, else the bag.
pub fn item_icon(app: &App, id: &str, bg: Rgb) -> Canvas {
    let mut c = Canvas::new(16, 16, bg);
    let art = &app.ctx.art;
    match art.sprite("items").zip(item_frame(app, id)) {
        Some((sp, f)) => c.draw(
            &art.palette,
            sp,
            f,
            (16 - sp.width as i32) / 2,
            (16 - sp.height as i32) / 2,
            crate::render::DrawOpts::default(),
        ),
        None => Icon::Bag.draw(&mut c, -1, 2),
    }
    c
}

/// The line under a member's name: their class, or that they are in the coffin.
fn under_name<'a>(app: &'a App, c: &crate::game::Character) -> &'a str {
    if c.alive() {
        &c.class_def(&app.ctx.content).name
    } else {
        in_the_coffin()
    }
}

/// The little coffin after the name written at `at`, for whoever is in one.
fn mark_down(app: &App, buf: &mut Buffer, at: (u16, u16), c: &crate::game::Character, bg: Rgb) {
    if c.alive() {
        return;
    }
    let r = Rect::new(at.0 + c.name.chars().count() as u16 + 1, at.1, 2, 1);
    let icon = coffin_icon(&app.ctx.art, &c.id, &c.recolor, bg);
    app.surface.paint_fine(buf, r, &icon);
}

/// A member's head and shoulders, on a tile of four cells by two.
fn face_tile(app: &App, c: &crate::game::Character, bg: Rgb) -> Canvas {
    let mut t = Canvas::new(4 * CW, 2 * CH, bg);
    t.blit(&member_face(&app.ctx.art, c, bg), 0, 0);
    t
}

/// The small icon of an empty equipment slot.
fn slot_icon(slot: Slot) -> Icon {
    match slot {
        Slot::Weapon => Icon::Sword,
        Slot::Body | Slot::Head => Icon::Person,
        Slot::Shield => Icon::Flag,
        Slot::Accessory => Icon::Rune,
    }
}

/// How long ago a save was made, in words.
fn saved_ago(secs: u64) -> String {
    let n = |v: u64| v.to_string();
    match secs {
        0..60 => tr("just now").to_string(),
        60..3600 => trf("{n} min ago", &[("n", &n(secs / 60))]),
        3600..86_400 => trf("{n} h ago", &[("n", &n(secs / 3600))]),
        86_400..172_800 => tr("a day ago").to_string(),
        _ => trf("{n} days ago", &[("n", &n(secs / 86_400))]),
    }
}

pub fn slot_label(i: &crate::persistence::SlotInfo) -> String {
    format!(
        "{:<6} {:<10} {}{:<3} {}{:<2} {:<18} {}",
        if i.slot == 0 {
            tr("Auto").to_string()
        } else {
            trf("Slot {n}", &[("n", &i.slot.to_string())])
        },
        i.hero,
        tr("Lv"),
        i.level,
        tr("Ch"),
        i.chapter,
        i.location.chars().take(18).collect::<String>(),
        play_time(i.play_seconds)
    )
}

pub fn play_time(secs: u64) -> String {
    format!("{}:{:02}", secs / 3600, secs / 60 % 60)
}

/// Write a manual save.
pub fn save_to(app: &mut App, slot: i64) {
    let Some(s) = app.session.as_ref() else {
        return;
    };
    let Some(store) = app.ctx.store.as_mut() else {
        return;
    };
    let loc = s.field.name.clone();
    match store.save(slot, &s.g, &loc) {
        Ok(()) => {
            let _ = store.backup(0);
            app.toast(trf("Saved to slot {n}.", &[("n", &slot.to_string())]));
        }
        Err(e) => app.toast(trf("Save failed: {error}", &[("error", &e.to_string())])),
    }
}

/// The page's details as a card beside its list: fills `r` and gives the room inside.
fn card(buf: &mut Buffer, r: Rect) -> Rect {
    buf.set_style(r, on(TEXT, CARD));
    Rect::new(
        r.x + 2,
        r.y + 1,
        r.width.saturating_sub(4),
        r.height.saturating_sub(2),
    )
}

fn items(app: &App) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let mut list: Vec<String> = s.g.inventory.keys().cloned().collect();
    list.sort_by_key(|i| {
        let d = content.item(i);
        let k = match d.kind {
            ItemKind::Consumable => 0,
            ItemKind::Weapon => 1,
            ItemKind::Armor => 2,
            ItemKind::Collectible => 3,
            ItemKind::Key => 4,
        };
        (k, d.name.clone())
    });
    // Things that are all alike to look at take one row, under the one that is next.
    list.into_iter()
        .filter_map(|i| {
            let all = alike(app, &i);
            (all.first() == Some(&i)).then(|| next_of(app, all))
        })
        .collect()
}

/// This item and those in the bag that cannot be told from it: the same name and kind, each
/// with a scene of its own to play (the seven shells). In the order of their ids.
fn alike(app: &App, item: &str) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let plays = |d: &crate::content::ItemDef| d.bag_use().is_some_and(|u| u.scene.is_some());
    let d = content.item(item);
    if !plays(d) {
        return vec![item.to_string()];
    }
    let same = |i: &&String| {
        let o = content.item(i);
        o.name == d.name && o.kind == d.kind && plays(o)
    };
    let mut all: Vec<String> = s.g.inventory.keys().filter(same).cloned().collect();
    all.sort();
    all
}

/// The one to use next among things alike: after the last one used, then the first again.
fn next_of(app: &App, all: Vec<String>) -> String {
    let content = &app.ctx.content;
    let last = app.session.as_ref().and_then(|s| s.heard.as_ref());
    let name = |i: &String| &content.item(i).name;
    let last = last.filter(|l| name(l) == name(&all[0]));
    let next = last.and_then(|l| all.iter().find(|i| *i > l));
    next.unwrap_or(&all[0]).clone()
}

/// Why an item of the bag is no use now, if it is none.
fn no_use(app: &App, item: &str) -> Option<&'static str> {
    let content = &app.ctx.content;
    let g = &app.session.as_ref()?.g;
    let u = content.item(item).bag_use()?;
    if u.battle_only || u.damage > 0 || u.escape {
        return Some(tr("Only useful in battle."));
    }
    // Tried on a copy of the game, on everyone.
    let helps = |who: &String| g.clone().use_item(item, who, content).is_ok();
    (!u.no_target() && !g.active.iter().any(helps)).then(|| tr("Nobody needs it."))
}

/// The window that asks whether to use an item: its picture and name, what it is and does,
/// and the two buttons, with the reason under them when there is no using it now.
fn draw_ask(app: &App, buf: &mut Buffer, over: Rect, item: &str, no: bool, why: Option<&str>) {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let d = content.item(item);
    let width = 52.min(over.width.saturating_sub(4));
    let about = s.g.text_now(&d.description, &d.description_when, content);
    let words = wrap(about, usize::from(width.saturating_sub(6)));
    let why_rows = if why.is_some() { 2 } else { 0 };
    let height = 5 + words.len() as u16 + 3 + why_rows + 2;
    let r = ui::centered(over, width, height.min(over.height));
    Clear.render(r, buf);
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Plain)
        .border_style(style(GOLD))
        .style(on(TEXT, CARD))
        .render(r, buf);
    let inner = Rect::new(r.x + 1, r.y + 1, width - 2, r.height.saturating_sub(2));
    item_head(app, buf, inner, item, None);
    let mut y = inner.y + 5;
    // Whatever the room, the buttons and the reason keep theirs.
    let low = inner.bottom().saturating_sub(2 + why_rows);
    for l in &words {
        if y >= low {
            break;
        }
        buf.set_string(inner.x + 2, y, l, on(TEXT, CARD));
        y += 1;
    }
    let y = low;
    let mut x = inner.x + 2;
    for (label, here, on_no) in [(tr("Use"), !no, false), (tr("No"), no, true)] {
        let w = label.chars().count() as u16 + 6;
        let button = Rect::new(x, y, w, 1).intersection(inner);
        let bg = if here { PILL } else { CARD_HI };
        let fg = match (on_no || why.is_none(), here) {
            (false, _) => DIM,
            (true, true) => LEMON,
            (true, false) => TEXT,
        };
        buf.set_style(button, on(fg, bg));
        let mark = if here { "▸" } else { " " };
        let text = format!(" {mark} {label}");
        buf.set_stringn(x, y, text, usize::from(button.width), on(fg, bg));
        // A click presses the button under the cursor, or moves the cursor to the other.
        let act = if here { Act::Confirm } else { Act::Right };
        app.hits.borrow_mut().push((button, super::Click::Key(act)));
        x += w + 2;
    }
    if let Some(why) = why {
        let room = usize::from(inner.width.saturating_sub(4));
        buf.set_stringn(inner.x + 2, y + 2, why, room, on(AMBER, CARD));
    }
}

fn skills(app: &App, member: usize) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let Some(c) = s.g.party.get(member) else {
        return Vec::new();
    };
    let mut list = c.skills.clone();
    list.extend(
        c.spells(content, &s.g.runes)
            .into_iter()
            .map(|k| k.id.clone()),
    );
    list
}

fn formation_order(g: &crate::game::GameState) -> Vec<String> {
    let mut order = g.active.clone();
    for c in &g.party {
        if !order.contains(&c.id) {
            order.push(c.id.clone());
        }
    }
    order
}

/// The factions the World page lists and counts: all but the parked ones.
fn listed_factions(
    content: &crate::content::Content,
) -> impl Iterator<Item = &crate::content::FactionDef> {
    content.factions.values().filter(|f| !f.parked)
}

/// A row's label as it fits: one too long for its room ends in "…" and keeps a space before
/// the right column, so the two never run together.
fn shortened(label: &str, right: &str, width: u16) -> String {
    let room = usize::from(width).saturating_sub(right.chars().count() + 6);
    let gap = usize::from(!right.is_empty());
    if label.chars().count() + gap <= room {
        return label.to_string();
    }
    let keep = room.saturating_sub(gap + 1);
    label.chars().take(keep).chain(['…']).collect()
}

fn quests(app: &App) -> Vec<(String, QuestPhase)> {
    let s = app.session.as_ref().unwrap();
    let content = &app.ctx.content;
    let mut list: Vec<(String, QuestPhase, u64)> =
        s.g.quests
            .iter()
            .filter_map(|(id, q)| q.phase.map(|p| (id.clone(), p, q.started)))
            .filter(|(id, p, _)| *p != QuestPhase::Available && !content.quest_parked(id))
            .collect();
    // Main quests before side quests; in progress first, the latest first.
    list.sort_by_key(|(id, p, started)| {
        (
            !content.quests[id].is_main(),
            *p != QuestPhase::Active,
            u64::MAX - started,
        )
    });
    list.into_iter().map(|(a, b, _)| (a, b)).collect()
}

/// Runes, then lore entries: (title, section, text).
fn codex(app: &App) -> Vec<(String, String, String)> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let mut out = Vec::new();
    for r in &content.runes {
        if s.g.runes.contains(&r.id) {
            out.push((
                format!("{} ({})", r.name, r.meaning),
                tr("rune").into(),
                r.lore.clone(),
            ));
        }
    }
    for id in &s.g.lore {
        if let Some(l) = content.lore.get(id) {
            let note = match l.certainty.as_str() {
                "rumor" => tr("(A rumour. It may not be true.)"),
                "incomplete" => tr("(Pages are missing here.)"),
                "observation" => tr("(Your own notes.)"),
                _ => "",
            };
            let note = if note.is_empty() {
                String::new()
            } else {
                format!("\n\n{note}")
            };
            out.push((
                l.title.clone(),
                l.section.clone(),
                format!("{}{note}", l.text),
            ));
        }
    }
    out
}

/// People met (and companions), most talked-to first.
/// What an empty list says, broken between words inside the list's own column so it never
/// runs on under the card beside it.
fn empty_note(buf: &mut Buffer, list: Rect, text: &str, style: ratatui::style::Style) {
    let r = Rect::new(
        list.x + 2,
        list.y,
        list.width.saturating_sub(2),
        list.height,
    );
    Paragraph::new(text)
        .style(style)
        .wrap(Wrap { trim: true })
        .render(r, buf);
}

fn people(app: &App) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let mut list: Vec<(&String, u32)> =
        s.g.world
            .npcs
            .iter()
            .filter(|(id, n)| {
                (n.met || content.companions.contains_key(*id))
                    && (content.npcs.contains_key(*id) || content.companions.contains_key(*id))
            })
            .map(|(id, n)| (id, n.talks))
            .collect();
    list.sort_by_key(|(id, talks)| (std::cmp::Reverse(*talks), (*id).clone()));
    list.into_iter().map(|(id, _)| id.clone()).collect()
}

/// The lines with the one at `at` (a description) cut to the words that still let them all
/// fit in `area`, and an ellipsis.
fn shorten<'a>(mut lines: Vec<Line<'a>>, at: usize, area: Rect) -> Vec<Line<'a>> {
    let full: String = lines[at].spans.iter().map(|s| s.content.as_ref()).collect();
    let (style, span) = (
        lines[at].style,
        lines[at].spans.first().map(|s| s.style).unwrap_or_default(),
    );
    let words: Vec<&str> = full.split_whitespace().collect();
    for n in (0..=words.len()).rev() {
        let cut = if n == words.len() {
            full.clone()
        } else {
            let kept = words[..n].join(" ");
            format!("{}…", kept.trim_end_matches(['.', ',', ':', ';']))
        };
        lines[at] = Line::from(Span::styled(cut, span)).style(style);
        let rows = text_rows(
            &Paragraph::new(lines.clone()).wrap(Wrap { trim: true }),
            area.width,
        );
        if rows <= area.height || n == 0 {
            break;
        }
    }
    lines
}

/// How long a text too tall for its card rests at either end, and shows each line, in frames.
const TALE_REST: u64 = 4 * super::FPS;
const TALE_LINE: u64 = super::FPS;

/// The text of a page's card, wrapped. One too tall for it goes up a line at a time to its end
/// and starts again, as a name too long for its row does sideways.
fn tale(app: &App, buf: &mut Buffer, r: Rect, lines: Vec<Line>) {
    let text = Paragraph::new(lines).wrap(Wrap { trim: true });
    let over = u64::from(text_rows(&text, r.width).saturating_sub(r.height));
    let at = app.frame % (2 * TALE_REST + over * TALE_LINE);
    let up = (at.saturating_sub(TALE_REST)).div_ceil(TALE_LINE).min(over);
    text.scroll((up as u16, 0)).render(r, buf);
}

/// How many rows a wrapped paragraph takes at this width: drawn on a scratch buffer, so it
/// wraps exactly as it will on screen.
fn text_rows(text: &Paragraph, width: u16) -> u16 {
    let area = Rect::new(0, 0, width, 200);
    let mut scratch = Buffer::empty(area);
    text.clone().render(area, &mut scratch);
    (0..area.height)
        .rev()
        .find(|&y| (0..width).any(|x| !scratch[(x, y)].symbol().trim().is_empty()))
        .map_or(0, |y| y + 1)
}

/// The creatures met, each rare form right after its base.
fn bestiary(app: &App) -> Vec<String> {
    let content = &app.ctx.content;
    let s = app.session.as_ref().unwrap();
    let seen = |id: &str| s.g.bestiary.get(id).is_some_and(|b| b.seen > 0);
    let mut list = Vec::new();
    for e in content.enemies.values().filter(|e| e.rare_of.is_none()) {
        if seen(&e.id) {
            list.push(e.id.clone());
        }
        if let Some(r) = content.rare_form(&e.id).filter(|r| seen(&r.id)) {
            list.push(r.id.clone());
        }
    }
    list
}
