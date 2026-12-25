//! #161 and #227: generated mixes of opening a map, Wall Height, Cancel, Undo, Redo and Save on
//! two maps, through the editor's own routing: real pointer and key events in egui, the
//! shortcuts, the workspace and the dialogs, in memory. After every step both maps are compared
//! with an expectation that uses no code of the editor. A sample, not a proof.
use super::{hundredths, label, Dialog, FIELD};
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

/// What the field can hold and the height it stands for. A door needs more than the last one.
const HEIGHTS: [(&str, Option<u32>); 5] = [
    ("1.0", Some(2_500)),
    ("1.2", Some(3_000)),
    ("1.5", Some(3_750)),
    ("1.7", Some(4_250)),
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
    dialog: Option<String>,
}

impl Expected {
    fn height(&self, map: usize) -> u32 {
        self.maps[map].heights[self.maps[map].at]
    }

    /// The height that Apply would take, if its button is on.
    fn ready(&self) -> Option<u32> {
        let text = self.dialog.as_deref()?;
        let height = HEIGHTS.iter().find(|h| h.0 == text).unwrap().1;
        height.filter(|&mm| mm != self.height(self.open))
    }

    /// What the step does, and whether that changes anything. For Cancel, whether it threw away
    /// a height that Apply would have taken.
    fn step(&mut self, number: usize, step: Step) -> bool {
        let (current, ready) = (self.height(self.open), self.ready());
        let line = &mut self.maps[self.open];
        match step {
            Step::Open(map) | Step::Tab(map) => {
                let moved = map != self.open;
                if moved {
                    self.tabs[self.open] = Some(self.shown);
                    self.open = map;
                    // A tab comes back as it was left.
                    self.shown = self.tabs[map].unwrap_or(map);
                }
                if matches!(step, Step::Open(_)) {
                    self.shown = map;
                }
                self.tabs[map].get_or_insert(map);
                moved
            }
            Step::Inspect(map) => {
                let moved = map != self.shown;
                self.shown = map;
                moved
            }
            Step::Ask => {
                let on = self.open == self.shown;
                self.dialog = on.then(|| text_of(current).into());
                on
            }
            Step::Type(text) => {
                self.dialog = Some(HEIGHTS[text].0.into());
                false
            }
            Step::Apply => {
                let Some(height) = ready else {
                    // The button is off.
                    return false;
                };
                line.heights.truncate(line.at + 1);
                line.made.truncate(line.at + 1);
                line.heights.push(height);
                line.made.push(number);
                line.at += 1;
                self.dialog = None;
                true
            }
            Step::Cancel | Step::Escape | Step::ClickOutside => {
                self.dialog = None;
                ready.is_some()
            }
            // The dialog has the keys while it is up.
            Step::Undo | Step::Redo if self.dialog.is_some() => false,
            Step::Undo | Step::MenuUndo => {
                let can = line.at > 0;
                line.at -= usize::from(can);
                can
            }
            Step::Redo | Step::MenuRedo => {
                let can = line.at + 1 < line.heights.len();
                line.at += usize::from(can);
                can
            }
            Step::Save => {
                for map in 0..2 {
                    self.maps[map].saved = self.height(map);
                }
                false
            }
        }
    }
}

fn text_of(height: u32) -> &'static str {
    HEIGHTS.iter().find(|h| h.1 == Some(height)).unwrap().0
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
                    crate::dialogs::show(ui.ctx(), editor, None);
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
            },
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
                let name = if step == Step::MenuUndo {
                    "Undo"
                } else {
                    "Redo"
                };
                self.harness.get_by_label_contains(name).click();
            }
            Step::Save => self.harness.key_press_modifiers(command, Key::S),
        }
        self.harness.run();
    }

    /// Does one step in the editor and in the expectation, and says what [`Expected::step`]
    /// does. `astray` lets the editor send it to the other map.
    fn step(&mut self, number: usize, step: Step, astray: bool) -> bool {
        self.astray.set(astray);
        self.act(step);
        self.astray.set(false);
        let changed = self.expected.step(number, step);
        let editor = self.harness.state();
        if step == Step::Apply && changed {
            let made = (self.expected.open, number);
            self.numbers.insert(made, editor.session.revision());
        }
        if matches!(step, Step::Undo | Step::Redo) && self.expected.dialog.is_some() {
            // The field has an Undo of its own. Whatever it shows now is what Apply takes.
            if let Some(Dialog::WallHeight(draft)) = &editor.dialog {
                self.expected.dialog = Some(draft.text.clone());
            }
        }
        changed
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
        let saved = (0..2).all(|map| expected.height(map) == expected.maps[map].saved);
        same("unsaved", session.unsaved(), !saved)?;
        let dialog = match &editor.dialog {
            None => None,
            Some(Dialog::WallHeight(draft)) => Some((draft.map, draft.text.clone())),
            Some(_) => return Err("another dialog".into()),
        };
        let text = expected.dialog.clone();
        same("dialog", dialog, text.map(|text| (id(expected.open), text)))?;

        // What is on the screen.
        let height = expected.height(expected.shown);
        let mut dims = self.seeds[0].dimensions;
        dims.wall_height_mm = height;
        let seen = |label: &str| self.harness.query_by_label(label).is_some();
        same("height in the Inspector", seen(&label(dims)), true)?;
        let ask = self.harness.get_by_role_and_label(Role::Button, CHANGE);
        let on = !ask.accesskit_node().is_disabled();
        same("button", on, expected.open == expected.shown)?;
        if let Some(text) = &expected.dialog {
            let (number, name) = MAPS[expected.open];
            same("heading", seen(&format!("Map {number} · {name}")), true)?;
            let apply = self.harness.get_by_role_and_label(Role::Button, "Apply");
            let now = hundredths(dims, height).map(super::format);
            let off = Some(text) == now.as_ref() || text == HEIGHTS[4].0;
            same("Apply", !apply.accesskit_node().is_disabled(), !off)?;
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

/// How often each step was done, and what [`Expected::step`] said.
type Seen = BTreeMap<(String, bool), usize>;

fn replay(seed: u64, length: usize) -> Seen {
    let (mut random, mut seen) = (Random(seed), Seen::new());
    let mut desk = Desk::new();
    let mut steps = Vec::new();
    for number in 1..=length {
        let mut step = next(&mut random, &desk.expected);
        // Without the dialog, most steps that change nothing get two more tries.
        for _ in 0..2 {
            let expected = &desk.expected;
            let nothing = !expected.clone().step(number, step);
            if expected.dialog.is_none() && step != Step::Ask && nothing {
                step = next(&mut random, expected);
            }
        }
        steps.push(step);
        let changed = desk.step(number, step, false);
        if let Err(why) = desk.compare() {
            panic!("seed {seed}, step {number}: {why}\nafter {steps:?}");
        }
        let name = format!("{step:?}");
        let name = name.split('(').next().unwrap();
        *seen.entry((name.into(), changed)).or_default() += 1;
    }
    seen
}

#[test]
fn mixed_steps_on_two_maps_reach_the_right_one() {
    let histories: Vec<_> = (0..6)
        .map(|seed| std::thread::spawn(move || replay(seed, 50)))
        .collect();
    let mut seen = Seen::new();
    for history in histories {
        for (step, times) in history.join().expect("see the panic above") {
            *seen.entry(step).or_default() += times;
        }
    }
    println!("{seen:?}");
    for (step, changed) in [
        ("Open", true),
        ("Tab", true),
        ("Inspect", true),
        ("Ask", true),
        ("Ask", false),
        ("Type", false),
        ("Apply", true),
        ("Apply", false),
        ("Cancel", true),
        ("Escape", true),
        ("ClickOutside", true),
        ("Undo", true),
        ("Undo", false),
        ("Redo", true),
        ("Redo", false),
        ("MenuUndo", true),
        ("MenuRedo", true),
        ("Save", false),
    ] {
        assert!(
            seen.contains_key(&(step.into(), changed)),
            "{step} {changed}"
        );
    }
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
