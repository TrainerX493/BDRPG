//! #161 and #227: generated mixes of opening a map, Wall Height, Cancel, Undo, Redo and Save on
//! two maps, through the editor's own routing: real pointer and key events in egui, the
//! shortcuts, the workspace and the dialogs, in memory. After every step both maps are compared
//! with an expectation that is written here, with its own table of heights. It takes two things
//! from the editor: which earlier text the height field goes back to on its own Undo or Redo,
//! and the number of each new revision, which must be one that no other revision has. A sample,
//! not a proof.
use super::{Dialog, FIELD};
use crate::shortcuts::Keymap;
use crate::Editor;
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::project::MapId;
use bdrpg::records::MapRecords;
use bdrpg::spatial::{Cell, Side};
use bevy_egui::egui::{accesskit::Role, vec2, Event, Key, Modifiers};
use editor_model::Session;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::cell::Cell as Shared;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

const MAPS: [(u64, &str); 2] = [(7, "Crypt"), (16, "Hall")];
const CHANGE: &str = "Change wall height…";

/// What the field can hold, the height it stands for and how the Inspector shows that. A door
/// needs more than the last one.
const HEIGHTS: [(&str, Option<(u32, &str)>); 5] = [
    ("1.0", Some((2_500, "Wall height: 1.0 (2.500 m)"))),
    ("1.2", Some((3_000, "Wall height: 1.2 (3.000 m)"))),
    ("1.5", Some((3_750, "Wall height: 1.5 (3.750 m)"))),
    ("1.7", Some((4_250, "Wall height: 1.7 (4.250 m)"))),
    ("0.5", None),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Step {
    /// A double click in the Map List.
    Open(usize),
    /// A click on a tab, once both maps have one.
    Tab(usize),
    /// One click in the Map List shows a map without opening it.
    Inspect(usize),
    /// The Inspector's button, which is off for a map that isn't open.
    Ask,
    Type(usize),
    Apply,
    Cancel,
    Escape,
    ClickOutside,
    Undo,
    Redo,
    /// The same from the Edit menu.
    MenuUndo,
    MenuRedo,
    Save,
}

/// One map: every height that it can go back or forward to.
#[derive(Clone, Debug)]
struct Timeline {
    heights: Vec<u32>,
    at: usize,
    /// The step that made each height, 0 at first.
    made: Vec<usize>,
    saved: u32,
}

#[derive(Clone, Debug)]
struct Expected {
    maps: [Timeline; 2],
    open: usize,
    shown: usize,
    /// Each map's tab, once it has one, and the map that was shown when it was left.
    tabs: [Option<usize>; 2],
    /// The text in the Wall Height dialog of the open map.
    dialog: Option<&'static str>,
    /// Every text that the dialog's field has had.
    held: Vec<&'static str>,
}

/// Said of Undo and Redo, by key or from the menu.
const ONLY_THE_OTHER: &str = "only the other way left";
const NEITHER: &str = "neither way left";
/// Of a step that nobody would miss.
const NOTHING: &str = "nothing";

impl Expected {
    fn height(&self, map: usize) -> u32 {
        self.maps[map].heights[self.maps[map].at]
    }

    /// The height that Apply would take, if its button is on.
    fn ready(&self) -> Option<u32> {
        let text = self.dialog?;
        let height = HEIGHTS.iter().find(|h| h.0 == text).unwrap().1;
        let height = height.map(|(mm, _)| mm);
        height.filter(|&mm| mm != self.height(self.open))
    }

    /// Whether the open map has something to undo, and to redo.
    fn history(&self) -> (bool, bool) {
        let line = &self.maps[self.open];
        (line.at > 0, line.at + 1 < line.heights.len())
    }

    fn unsaved(&self) -> bool {
        (0..2).any(|map| self.height(map) != self.maps[map].saved)
    }

    /// Does the step, and says what it did.
    fn step(&mut self, number: usize, step: Step) -> &'static str {
        let (current, ready, unsaved) = (self.height(self.open), self.ready(), self.unsaved());
        let (undo, redo) = self.history();
        let before = (self.open, self.shown);
        let line = &mut self.maps[self.open];
        match step {
            Step::Open(map) | Step::Tab(map) => {
                if map != self.open {
                    self.tabs[self.open] = Some(self.shown);
                    self.open = map;
                    // A tab comes back as it was left.
                    self.shown = self.tabs[map].unwrap_or(map);
                }
                if matches!(step, Step::Open(_)) {
                    self.shown = map;
                }
                self.tabs[map].get_or_insert(map);
            }
            Step::Inspect(map) => self.shown = map,
            Step::Ask => {
                if self.open != self.shown {
                    return "button off";
                }
                self.dialog = Some(text_of(current));
                self.held = vec![text_of(current)];
                return "dialog";
            }
            Step::Type(text) => {
                self.dialog = Some(HEIGHTS[text].0);
                self.held.push(HEIGHTS[text].0);
                return "typed";
            }
            Step::Apply => {
                let Some(height) = ready else {
                    return "button off";
                };
                line.heights.truncate(line.at + 1);
                line.made.truncate(line.at + 1);
                line.heights.push(height);
                line.made.push(number);
                line.at += 1;
                self.dialog = None;
                return "changed";
            }
            Step::Cancel | Step::Escape | Step::ClickOutside => {
                self.dialog = None;
                return match ready {
                    Some(_) => "a new height thrown away",
                    None => "no new height",
                };
            }
            Step::Undo | Step::Redo if self.dialog.is_some() => return "the dialog has the key",
            Step::Undo | Step::MenuUndo if undo => {
                line.at -= 1;
                return "changed";
            }
            Step::Redo | Step::MenuRedo if redo => {
                line.at += 1;
                return "changed";
            }
            Step::Undo | Step::MenuUndo | Step::Redo | Step::MenuRedo => {
                return if undo || redo {
                    ONLY_THE_OTHER
                } else {
                    NEITHER
                };
            }
            Step::Save => {
                for map in 0..2 {
                    self.maps[map].saved = self.height(map);
                }
                return if unsaved { "saved" } else { NOTHING };
            }
        }
        if before == (self.open, self.shown) {
            NOTHING
        } else {
            "changed"
        }
    }
}

/// The field's text and the Inspector's.
fn row_of(height: u32) -> (&'static str, &'static str) {
    let mut rows = HEIGHTS.iter().filter_map(|&(text, h)| h.map(|h| (text, h)));
    let (text, (_, shown)) = rows.find(|row| row.1 .0 == height).unwrap();
    (text, shown)
}

fn text_of(height: u32) -> &'static str {
    row_of(height).0
}

fn records(node: u64, x: i32) -> MapRecords {
    let node = NodeId(node);
    let wall = Boundary {
        id: BoundaryId(23),
        kind: BoundaryKind::Wall,
    };
    Dungeon::default()
        .edited(&[
            Edit::Paint(node, Cell::new(x, 0, 0)),
            Edit::SetBoundary(node, Side::North, wall),
            Edit::SetStart(Some(node)),
        ])
        .unwrap()
        .records()
}

struct Desk {
    harness: Harness<'static, Editor>,
    _folder: tempfile::TempDir,
    seeds: [MapRecords; 2],
    expected: Expected,
    /// The game's revision for the step that made a height.
    numbers: BTreeMap<(usize, usize), u64>,
    /// Whether Undo and Redo were on when the Edit menu was last open, and should have been.
    menu: [(bool, bool); 2],
    /// The next frames send their input to the other map, as a broken build would.
    astray: Rc<Shared<bool>>,
}

impl Desk {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let seeds = [records(18, 0), records(18, 4)];
        let maps = MAPS.iter().zip(&seeds).map(|(&(id, name), records)| {
            serde_json::json!({ "id": id, "name": name, "records": records })
        });
        let manifest = serde_json::json!({
            "format": "bendy-dungeon-project",
            "project_version": 2,
            "last_map_id": 16,
            "maps": maps.collect::<Vec<_>>(),
        });
        std::fs::write(folder.path().join("project.json"), manifest.to_string()).unwrap();
        let editor = Editor::new(
            Session::open(folder.path(), None).unwrap(),
            Keymap::for_capture(),
            None,
            None,
        );
        let astray = Rc::new(Shared::new(false));
        let astray_here = Rc::clone(&astray);
        let mut harness = Harness::builder()
            .with_size(vec2(1280., 720.))
            .with_step_dt(0.05)
            .build_ui_state(
                // The order of `ui` in main.rs.
                move |ui, editor| {
                    let wrong = astray_here.get();
                    let swap = |editor: &mut Editor| {
                        if wrong {
                            swap_maps(editor);
                        }
                    };
                    swap(editor);
                    crate::shortcuts::route(ui.ctx(), editor);
                    swap(editor);
                    crate::settle(ui.ctx(), editor, false);
                    crate::workspace::show(ui, editor);
                    swap(editor);
                    crate::dialogs::show(ui.ctx(), editor, None, false);
                    swap(editor);
                },
                editor,
            );
        harness.run();
        let line = Timeline {
            heights: vec![3_000],
            at: 0,
            made: vec![0],
            saved: 3_000,
        };
        Self {
            harness,
            _folder: folder,
            seeds,
            expected: Expected {
                maps: [line.clone(), line],
                open: 0,
                shown: 0,
                tabs: [Some(0), None],
                dialog: None,
                held: Vec::new(),
            },
            menu: [(false, false); 2],
            numbers: [((0, 0), 0), ((1, 0), 0)].into(),
            astray,
        }
    }

    fn click(&mut self, role: Role, label: &str) {
        self.harness.get_by_role_and_label(role, label).click();
    }

    /// Only real events. Nothing here calls the session.
    fn act(&mut self, step: Step) {
        let command = Modifiers::COMMAND | Modifiers::CTRL;
        match step {
            Step::Open(map) | Step::Inspect(map) => {
                // Not a second click of an earlier pair.
                self.harness.run_steps(8);
                let (id, name) = MAPS[map];
                self.click(Role::Button, &format!("{id}  {name}"));
                if let Step::Open(_) = step {
                    self.click(Role::Button, &format!("{id}  {name}"));
                }
            }
            Step::Tab(map) => {
                let (id, name) = MAPS[map];
                self.click(Role::Button, &format!("{id} · {name}"));
            }
            Step::Ask => self.click(Role::Button, CHANGE),
            Step::Type(text) => {
                self.click(Role::SpinButton, FIELD);
                self.harness.run();
                self.harness.key_press_modifiers(command, Key::A);
                let text = HEIGHTS[text].0.into();
                self.harness.event(Event::Text(text));
            }
            Step::Apply => self.click(Role::Button, "Apply"),
            Step::Cancel => self.click(Role::Button, "Cancel"),
            Step::Escape => self.harness.key_press(Key::Escape),
            Step::ClickOutside => self.harness.get_by_label("Brushes").click(),
            Step::Undo => self.harness.key_press_modifiers(command, Key::Z),
            Step::Redo => {
                let command = command | Modifiers::SHIFT;
                self.harness.key_press_modifiers(command, Key::Z);
            }
            Step::MenuUndo | Step::MenuRedo => {
                self.click(Role::Button, "Edit");
                self.harness.run();
                let [undo, redo] =
                    ["Undo", "Redo"].map(|name| self.harness.get_by_label_contains(name));
                let on = [&undo, &redo].map(|item| !item.accesskit_node().is_disabled());
                self.menu = [on.into(), self.expected.history()];
                let item = if step == Step::MenuUndo { undo } else { redo };
                item.click();
            }
            Step::Save => self.harness.key_press_modifiers(command, Key::S),
        }
        self.harness.run();
    }

    /// Does one step in the editor and in the expectation, and says what it should have done.
    /// `astray` lets the editor send it to the other map.
    fn step(&mut self, number: usize, step: Step, astray: bool) -> &'static str {
        self.astray.set(astray);
        self.act(step);
        self.astray.set(false);
        let did = self.expected.step(number, step);
        let editor = self.harness.state();
        if (step, did) == (Step::Apply, "changed") {
            let made = (self.expected.open, number);
            self.numbers.insert(made, editor.session.revision());
        }
        if matches!(step, Step::Undo | Step::Redo) && self.expected.dialog.is_some() {
            // The field has an Undo of its own. It can only go to a text that it has had.
            if let Some(Dialog::WallHeight(draft)) = &editor.dialog {
                let mut held = self.expected.held.iter().copied();
                self.expected.dialog = held.find(|&text| text == draft.text);
            }
        }
        did
    }

    fn compare(&self) -> Result<(), String> {
        fn same<T: PartialEq + std::fmt::Debug>(
            what: &str,
            game: T,
            expected: T,
        ) -> Result<(), String> {
            if game == expected {
                Ok(())
            } else {
                Err(format!("{what}: {game:?}, expected {expected:?}"))
            }
        }
        let editor = self.harness.state();
        let (session, expected) = (&editor.session, &self.expected);
        let id = |map: usize| MapId(MAPS[map].0);
        same("open map", session.map_id(), id(expected.open))?;
        same("shown map", editor.selected, id(expected.shown))?;
        let numbers: BTreeSet<_> = self.numbers.values().collect();
        // Both maps start at 0. Every other number is new.
        same("revisions", numbers.len(), self.numbers.len() - 1)?;
        let ids = session.project().maps().keys().map(|map| map.0);
        same("maps", ids.collect(), MAPS.map(|map| map.0).to_vec())?;
        for (map, line) in expected.maps.iter().enumerate() {
            let name = MAPS[map].1;
            let game = &session.project().maps()[&id(map)];
            let mut records = self.seeds[map].clone();
            records.dimensions.wall_height_mm = expected.height(map);
            same(name, game.dungeon().records(), records)?;
            let number = self.numbers[&(map, line.made[line.at])];
            same(name, session.map_revision(id(map)), number)?;
            let history = (line.at > 0, line.at + 1 < line.heights.len());
            same(name, (game.can_undo(), game.can_redo()), history)?;
        }
        same("unsaved", session.unsaved(), expected.unsaved())?;
        let dialog = match &editor.dialog {
            None => None,
            Some(Dialog::WallHeight(draft)) => Some((draft.map, draft.text.as_str())),
            Some(_) => return Err("another dialog".into()),
        };
        let text = expected.dialog.map(|text| (id(expected.open), text));
        same("dialog", dialog, text)?;

        // What is on the screen.
        let seen = |label: &str| self.harness.query_by_label(label).is_some();
        let (_, height) = row_of(expected.height(expected.shown));
        same(height, seen(height), true)?;
        let on = |button: &str| {
            let button = self.harness.get_by_role_and_label(Role::Button, button);
            !button.accesskit_node().is_disabled()
        };
        same(CHANGE, on(CHANGE), expected.open == expected.shown)?;
        same("Undo and Redo in the menu", self.menu[0], self.menu[1])?;
        if expected.dialog.is_some() {
            let (number, name) = MAPS[expected.open];
            same("heading", seen(&format!("Map {number} · {name}")), true)?;
            same("Apply", on("Apply"), expected.ready().is_some())?;
        }
        Ok(())
    }
}

/// The other map is open, until this runs again. Nothing else of the editor changes.
fn swap_maps(editor: &mut Editor) {
    let other = |map: MapId| MapId(MAPS[0].0 + MAPS[1].0 - map.0);
    let open = editor.session.map_id();
    editor.session.open_map(other(open));
    if let Some(Dialog::WallHeight(draft)) = &mut editor.dialog {
        draft.map = other(draft.map);
    }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

/// Anything that a person could do next.
fn next(r: &mut Random, expected: &Expected) -> Step {
    if expected.dialog.is_some() {
        // Mostly type a height first, and then mostly apply it.
        let ready = expected.ready().is_some();
        return match r.below(12) {
            0..=4 if ready => Step::Apply,
            0..=5 => Step::Type(r.below(HEIGHTS.len())),
            6 => Step::Apply,
            7 => Step::Cancel,
            8 => Step::Escape,
            9 => Step::ClickOutside,
            10 => Step::Undo,
            _ => Step::Redo,
        };
    }
    let map = r.below(2);
    match r.below(20) {
        0..=2 => Step::Open(map),
        3..=4 if expected.tabs[0].and(expected.tabs[1]).is_some() => Step::Tab(map),
        3..=6 => Step::Inspect(map),
        7..=12 => Step::Ask,
        13..=14 => Step::Undo,
        15..=16 => Step::Redo,
        17 => Step::MenuUndo,
        18 => Step::MenuRedo,
        _ => Step::Save,
    }
}

/// Everything that has to come up, and all that can but for `nothing`.
const EVERY: &str = "
Open: changed
Tab: changed
Inspect: changed
Ask: dialog | button off
Type: typed
Apply: changed | button off
Cancel: a new height thrown away | no new height
Escape: a new height thrown away | no new height
ClickOutside: a new height thrown away | no new height
Undo: changed | only the other way left | neither way left | the dialog has the key
Redo: changed | only the other way left | neither way left | the dialog has the key
MenuUndo: changed | only the other way left | neither way left
MenuRedo: changed | only the other way left | neither way left
Save: saved
";

/// How often each step did what [`Expected::step`] said.
type Seen = BTreeMap<String, usize>;

fn replay(seed: u64, length: usize) -> Seen {
    let (mut random, mut seen) = (Random(seed), Seen::new());
    let mut desk = Desk::new();
    let mut steps = Vec::new();
    for number in 1..=length {
        // Most steps that nobody would miss get two more tries.
        let mut step = next(&mut random, &desk.expected);
        for _ in 0..2 {
            if desk.expected.clone().step(number, step) == NOTHING {
                step = next(&mut random, &desk.expected);
            }
        }
        steps.push(step);
        let did = desk.step(number, step, false);
        if let Err(why) = desk.compare() {
            panic!("seed {seed}, step {number}: {why}\nafter {steps:?}");
        }
        let name = format!("{step:?}");
        let name = name.split('(').next().unwrap();
        *seen.entry(format!("{name}: {did}")).or_default() += 1;
    }
    seen
}

#[test]
fn mixed_steps_on_two_maps_reach_the_right_one() {
    let histories: Vec<_> = (0..12)
        .map(|seed| std::thread::spawn(move || replay(seed, 50)))
        .collect();
    let mut seen = Seen::new();
    for history in histories {
        for (step, times) in history.join().expect("see the panic above") {
            *seen.entry(step).or_default() += times;
        }
    }
    println!("{seen:#?}");
    let every = EVERY.trim().lines().flat_map(|line| {
        let (name, all) = line.split_once(": ").unwrap();
        all.split(" | ").map(move |did| format!("{name}: {did}"))
    });
    let every: BTreeSet<_> = every.collect();
    seen.retain(|step, _| !step.ends_with(": nothing"));
    let came_up = seen.into_keys().collect();
    let differ: Vec<_> = every.symmetric_difference(&came_up).collect();
    assert!(differ.is_empty(), "never, or not in the list: {differ:?}");
}

/// Runs steps, some of them sent to the wrong map. The first step after which something
/// differs, or none.
fn first_difference(steps: &[Step], astray: &[usize]) -> Option<usize> {
    let mut desk = Desk::new();
    (1..).zip(steps).find_map(|(number, &step)| {
        desk.step(number, step, astray.contains(&number));
        desk.compare().is_err().then_some(number)
    })
}

/// The comparison itself has to notice a step on the wrong map, when it happens.
#[test]
fn a_step_on_the_wrong_map_shows_at_that_step() {
    use Step::*;
    let steps = [
        Ask,
        Type(2),
        Apply,
        Open(1),
        Ask,
        Type(2),
        Apply,
        Undo,
        Open(0),
        Undo,
    ];
    assert_eq!(first_difference(&steps, &[]), None);
    assert_eq!(first_difference(&steps, &[7]), Some(7));
    // Both maps have the same history. Two steps back on the wrong one leave the project as
    // it should be, and only the comparison in between shows them.
    assert_eq!(first_difference(&steps, &[8, 10]), Some(8));
    let mut desk = Desk::new();
    for (number, &step) in (1..).zip(&steps) {
        desk.step(number, step, [8, 10].contains(&number));
    }
    assert_eq!(desk.compare(), Ok(()));
}
