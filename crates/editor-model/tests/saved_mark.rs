//! #163: the editor's unsaved mark against the model of SM1, "without the unsaved mark, everything
//! is saved".
//!
//! Plays generated histories in a real [`Session`] on real folders: strokes, fills, settings, cut,
//! copy and paste, Undo and Redo, adding, renaming and deleting maps, and saves that work or fail at
//! each of their steps. After every move it compares four things with what the Bend model says: the
//! mark, the project's folder, what a fresh reader finds in the file there, and the whole project.
//!
//! verification/saved-mark-163 holds the model and its answers. Its README.md says what this does and
//! doesn't show, and how to make histories.txt again. Checked histories, not a proof.
#![cfg(target_os = "linux")]

#[path = "../../../tests/common/mod.rs"]
mod common;
mod refuse;

use bdrpg::dungeon::{Finish, NodeId};
use bdrpg::project::{Found, MapId, Project, ProjectMap};
use bdrpg::records::MapRecords;
use bdrpg::spatial::{Elevation, Side};
use bdrpg::storage::save_steps::{before_steps, SaveStep};
use common::TestDir;
use editor_model::{
    BrushShape, BrushSize, CellRect, ConnectionFinishTarget, FillMode, Filter, Levels,
};
use editor_model::{Selection, Session, Tool};
use refuse::refuse;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::{env, fs, thread};

/// Histories, and what happens in them according to the model.
const MODEL: &str = include_str!("../../../verification/saved-mark-163/histories.txt");
/// A project with every kind of record: a portal, a Custom Surface, anchors, numbers that are used up,
/// maps that were deleted, metadata.
const RICH: &str = include_str!("../../../fixtures/project-v3.json");
/// Each has two parts: a session, and one that opens the folder where the first one ended.
const GENERAL_HISTORIES: u64 = 40;
/// Append four pairs of connection-finish histories, without changing any of the original seeds.
const HISTORIES: u64 = GENERAL_HISTORIES + 4;
const CONNECTION_MOVES: usize = 24;
const CONNECTION: (NodeId, NodeId) = (NodeId(22), NodeId(23));

/// What a history has most of.
#[derive(Clone, Copy, PartialEq)]
enum Mostly {
    Anything,
    /// New, renamed and deleted maps, and saves.
    Maps,
    /// More changes in a row than Undo keeps, then Undo, then Redo.
    Undo,
}

/// What has to come up in them.
const EVERY: &str =
    "Floor; Erase; Wall; Door; Opening; Clear; Fill; Fill: refused; Auto Wall; Wall Height; Wall \
    Height: refused; Smooth uphill; Start; Start: refused; Facing; Facing: refused; Cut; Delete; \
    Paste; Paste: refused; a stroke given up; an edit past what Undo keeps; Undo; Undo: nothing; \
    Undo ends the mark; Undo brings the mark; Redo; Redo: nothing; Redo ends the mark; Redo \
    brings the mark; portal goes: Erase; portal goes: Cut; portal comes: Undo; portal goes: Redo; \
    portal comes: Paste; portal goes: Undo; anchor goes: Erase; anchor goes: Cut; anchor comes: \
    Undo; anchor goes: Redo; New map; Delete map; Delete map: refused; Rename; Rename to the same \
    name; a name of spaces; Save; Save: Changed; Save: ChangedLate; Save: Lock; Save: Write; \
    Save: Sync; Save: Rename; Save: SyncFolder; Save As to a new folder; Save As to an empty \
    folder; Save As over a project; Save As over a damaged file; Save As to its own folder; Save \
    As to its own folder by a link; Save As: Changed; Save As: ChangedLate; Save As: Lock; Save \
    As: Write; Save As: Sync; Save As: Rename; Save As: SyncFolder; no mark; a mark; a mark for \
    another map than the open one; a mark only for used numbers; a mark only for the number of a \
    deleted map; a mark, and nothing to save; Connection finish; Connection finish: default; \
    Connection finish: explicit; Connection finish: Step east; Connection finish: Step west; \
    Connection finish: Ramp east; Connection finish: Ramp west; Connection finish: repeated; \
    Connection finish: stale; Connection finish: Undo clears \
    mark; Connection finish: Redo brings mark; Connection finish: failed save keeps mark; \
    Connection finish: saved; Connection finish: reopened";

/// Where a save fails. After the last one, the new file is already in place: that save works.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fail {
    /// Another program writes the file, before the first look or before the second.
    Changed,
    ChangedLate,
    Lock,
    Write,
    Sync,
    Rename,
    SyncFolder,
}

const FAILS: [Fail; 7] = [
    Fail::Changed,
    Fail::ChangedLate,
    Fail::Lock,
    Fail::Write,
    Fail::Sync,
    Fail::Rename,
    Fail::SyncFolder,
];

/// splitmix64
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize]
    }

    fn point(&mut self) -> (f32, f32) {
        let mut one = || self.below(24) as f32 / 4.0 - 1.9;
        (one(), one())
    }

    /// Mostly one level. Some are near enough to move or join floors, and two can't be edited.
    fn elevation(&mut self) -> Elevation {
        Elevation::from_tenths(self.pick(&[0, 0, 0, 0, 0, 0, 10, 5, -6, 130])).unwrap()
    }

    fn selection(&mut self) -> Selection {
        let mut cell = || (self.below(6) as i32 - 2, self.below(6) as i32 - 2);
        let area = CellRect::spanning(cell(), cell());
        let all = Levels::Range(Elevation::from_level(-2), Elevation::from_level(8));
        Selection {
            area,
            levels: self.pick(&[Levels::Active, all, all]),
            filter: Filter {
                floors: !self.one_in(6),
                boundaries: !self.one_in(6),
            },
        }
    }
}

/// A map as the model has it: numbers for its name and for what is on it, and how many numbers it
/// used since the history began.
type Sheet = Option<(usize, usize, i64)>;

fn show(maps: &[Sheet]) -> String {
    let show = |map: &Sheet| match map {
        Some((name, content, used)) => format!("{name}.{content}.{used}"),
        None => "x".into(),
    };
    maps.iter().map(show).collect::<Vec<_>>().join(",")
}

/// Which number is what.
#[derive(Default)]
struct Words {
    names: Vec<String>,
    contents: Vec<MapRecords>,
    /// How many numbers each map had used when the history began.
    first: BTreeMap<u64, i64>,
    /// Which highest numbers a map had when it had used this many.
    used: BTreeMap<(u64, i64), [Option<u64>; 5]>,
}

impl Words {
    fn name(&mut self, name: &str) -> usize {
        let known = self.names.iter().position(|known| known == name);
        known.unwrap_or_else(|| {
            self.names.push(name.into());
            self.names.len() - 1
        })
    }

    /// Everything on a map, with one number for all but the numbers that it used.
    fn sheet(&mut self, id: u64, map: &ProjectMap) -> (usize, usize, i64) {
        let highest = highest(map);
        let mut used = count(highest) - self.first.get(&id).copied().unwrap_or(0);
        if *self.used.entry((id, used)).or_insert(highest) != highest {
            // As many, but others: numbers were given back. The model never says this.
            used = -1;
        }
        let mut content = map.dungeon().records();
        content.allocations = Default::default();
        (
            content.layout.last_surface_id,
            content.layout.last_anchor_id,
        ) = (0, 0);
        let known = self.contents.iter().position(|known| *known == content);
        let content = known.unwrap_or_else(|| {
            self.contents.push(content);
            self.contents.len() - 1
        });
        (self.name(&map.name), content, used)
    }

    fn sheets(&mut self, project: &Project, last: u64) -> Vec<Sheet> {
        let maps = project.maps();
        let last = maps.keys().map(|id| id.0).fold(last, u64::max);
        let sheet = |id| Some(self.sheet(id, maps.get(&MapId(id))?));
        (1..=last).map(sheet).collect()
    }
}

/// What came up, and how often.
type Seen = BTreeMap<String, usize>;

/// One session, and what it does in the words of the model.
struct Play<'a> {
    dir: &'a Path,
    folders: &'a [PathBuf],
    session: Session,
    words: Words,
    /// The highest number that a map had.
    last: u64,
    /// The project's metadata (0) and each map's, as the file spells it.
    metadata: BTreeMap<u64, String>,
    /// The file and the project after the move before.
    shown: [String; 2],
    seen: Seen,
}

impl<'a> Play<'a> {
    fn new(dir: &'a Path, folders: &'a [PathBuf], session: Session) -> Self {
        let mut words = Words::default();
        // A new, empty map has content 0, as in the model.
        let empty = dir.join("empty");
        words.sheet(0, Session::create(&empty).unwrap().map());
        fs::remove_dir_all(empty).unwrap();
        let maps = session.project().maps().iter();
        words.first = maps.map(|(id, map)| (id.0, count(highest(map)))).collect();
        let (last, metadata) = read_text(&folders[0]);
        Self {
            dir,
            folders,
            session,
            words,
            last,
            metadata,
            shown: Default::default(),
            seen: Seen::new(),
        }
    }

    fn see(&mut self, what: impl Into<String>) {
        *self.seen.entry(what.into()).or_default() += 1;
    }

    /// What there is now, as the model shows it.
    fn look(&mut self) -> String {
        let at = self.session.directory();
        let folder = self.folders.iter().position(|folder| folder == at);
        let folder = folder.expect("the project is in one of the folders");
        let project = self.session.project();
        let now = self.words.sheets(project, self.last);
        let file = match Project::open(at) {
            Ok(fresh) => {
                let (last, metadata) = read_text(at);
                let file = self.words.sheets(&fresh, last);
                // The editor never changes the metadata, and every file has it. The model doesn't.
                let mut kept = self.metadata.clone();
                kept.retain(|&id, _| id == 0 || fresh.maps().contains_key(&MapId(id)));
                // Two maps have the same content and used numbers here exactly when the game says
                // that they are equal.
                for (id, map) in fresh.maps() {
                    if let Some(mine) = project.maps().get(id) {
                        let at = id.0 as usize - 1;
                        let same = without_name(file[at]) == without_name(now[at]);
                        assert_eq!(mine.dungeon() == map.dungeon(), same, "{id:?}");
                    }
                }
                (metadata == kept)
                    .then_some(file)
                    .ok_or("other_metadata".into())
            }
            Err(err) => Err(err.to_string().replace(' ', "_")),
        };

        let marked = self.session.unsaved();
        let open = self.open_map() as usize;
        self.see(match &file {
            Ok(file) if marked => why_marked(file, &now, open),
            _ => "no mark",
        });
        let now = [file.map_or_else(|err| err, |file| show(&file)), show(&now)];
        let mut look = format!("{}/{folder}", if marked { "U" } else { "S" });
        for (now, before) in now.iter().zip(&self.shown) {
            look += "/";
            look += if now == before { "=" } else { now };
        }
        self.shown = now;
        look
    }

    fn open_map(&self) -> u64 {
        self.session.map_id().0 - 1
    }

    fn on_the_screen(&mut self) -> (usize, usize, i64) {
        let (id, map) = (self.session.map_id(), self.session.map());
        self.words.sheet(id.0, map)
    }

    /// Portals and anchors on the open map.
    fn linked(&self) -> [usize; 2] {
        let map = self.session.map().dungeon();
        [
            map.transitions().len(),
            map.layout().records().anchors.len(),
        ]
    }

    fn see_linked(&mut self, what: &str, before: [usize; 2]) {
        let now = self.linked();
        for (i, kind) in ["portal", "anchor"].into_iter().enumerate() {
            if now[i] != before[i] {
                let how = if now[i] > before[i] { "comes" } else { "goes" };
                self.see(format!("{kind} {how}: {what}"));
            }
        }
    }

    fn edit<E>(
        &mut self,
        what: &str,
        edit: impl FnOnce(&mut Session) -> Result<bool, E>,
    ) -> String {
        let (before, linked) = (self.on_the_screen(), self.linked());
        let full = self.session.map().retained_undo_depth() == 50;
        let Ok(changed) = edit(&mut self.session) else {
            self.see(format!("{what}: refused"));
            return "F".into();
        };
        if changed {
            self.see(what);
            if full {
                self.see("an edit past what Undo keeps");
            }
        }
        self.see_linked(what, linked);
        let now = self.on_the_screen();
        let used = (now.2 - before.2).max(0);
        format!("C.{}.{}.{used}", self.open_map(), now.1)
    }

    /// The rich fixture has one unique rise between #22 and #23, independent of the other records.
    fn connection_target(&self, east: bool) -> ConnectionFinishTarget {
        let (left, right) = CONNECTION;
        let (from, to, side) = if east {
            (left, right, Side::East)
        } else {
            (right, left, Side::West)
        };
        let target = self.session.connection_finish_target(from, side).unwrap();
        assert_eq!((target.from(), target.to()), (from, to));
        target
    }

    fn connection_edit(
        &mut self,
        target: ConnectionFinishTarget,
        finish: Finish,
        stale: bool,
    ) -> String {
        let mut expected = self.session.map().dungeon().records();
        let (a, b) = CONNECTION;
        let stored = expected
            .finishes
            .iter()
            .find(|(from, to, _)| (*from, *to) == (a, b))
            .map(|(_, _, finish)| *finish);
        if !stale {
            assert_eq!(target.stored(), stored);
        }
        let change = !stale && stored != Some(finish);
        if change {
            expected
                .finishes
                .retain(|&(from, to, _)| (from, to) != (a, b));
            expected.finishes.push((a, b, finish));
            expected.finishes.sort_by_key(|&(from, to, _)| (from, to));
        }
        let history = (
            self.session.revision(),
            self.session.map().retained_undo_depth(),
            self.session.can_redo(),
        );
        let command = self.edit("Connection finish", |session| {
            let result = session.set_connection_finish(target, finish);
            assert_eq!(result.as_ref().ok().copied(), Some(change));
            // The selected finish is the only record that may change, including no new IDs.
            assert_eq!(session.map().dungeon().records(), expected);
            if !change {
                assert_eq!(
                    (
                        session.revision(),
                        session.map().retained_undo_depth(),
                        session.can_redo(),
                    ),
                    history
                );
            }
            result
        });
        if change {
            self.see(if stored.is_none() {
                "Connection finish: default"
            } else {
                "Connection finish: explicit"
            });
            self.see(match (finish, target.from() == a) {
                (Finish::Step, true) => "Connection finish: Step east",
                (Finish::Step, false) => "Connection finish: Step west",
                (Finish::Ramp, true) => "Connection finish: Ramp east",
                (Finish::Ramp, false) => "Connection finish: Ramp west",
            });
            command
        } else {
            self.see(if stale {
                "Connection finish: stale"
            } else {
                "Connection finish: repeated"
            });
            // The independent model sees a genuine no-op, rather than a change to equal content.
            "F".into()
        }
    }

    /// Keep the rich fixture's pair in place across two sessions. Force important transitions
    /// first, then mix independent seeded choices, Undo, Redo and Save; finish with a saved choice.
    fn connection_turn(
        &mut self,
        random: &mut Random,
        at: usize,
        east: bool,
        first_finish: Finish,
        stale: &mut Option<ConnectionFinishTarget>,
    ) -> String {
        let other = |finish| match finish {
            Finish::Step => Finish::Ramp,
            Finish::Ramp => Finish::Step,
        };
        match at {
            0 => {
                let target = self.connection_target(east);
                *stale = Some(target);
                let finish = target.stored().map(other).unwrap_or(first_finish);
                self.connection_edit(target, finish, false)
            }
            1 | 7 => {
                let target = self.connection_target(!east);
                self.connection_edit(target, target.stored().unwrap(), false)
            }
            2 | 8 => {
                let target = stale.unwrap();
                let current = self.connection_target(east);
                self.connection_edit(target, other(current.stored().unwrap()), true)
            }
            3 => {
                let marked = self.session.unsaved();
                let step = self.undo_or_redo("Undo", Session::undo);
                if marked && !self.session.unsaved() && step != "F" {
                    self.see("Connection finish: Undo clears mark");
                }
                step
            }
            4 => {
                let marked = self.session.unsaved();
                let step = self.undo_or_redo("Redo", Session::redo);
                if !marked && self.session.unsaved() && step != "F" {
                    self.see("Connection finish: Redo brings mark");
                }
                step
            }
            5 => {
                // SyncFolder is after replacement, where a save counts as worked.
                let fail = random.pick(&FAILS[..FAILS.len() - 1]);
                let step = self.save(None, false, Some(fail));
                if step == "S.0" && self.session.unsaved() {
                    self.see("Connection finish: failed save keeps mark");
                }
                step
            }
            6 | 23 => {
                let step = self.save(None, false, None);
                if step == "S.1" && !self.session.unsaved() {
                    self.see("Connection finish: saved");
                }
                step
            }
            9 | 22 => {
                let target = self.connection_target(!east);
                let finish = target.stored().map(other).unwrap_or(first_finish);
                self.connection_edit(target, finish, false)
            }
            _ => match random.below(7) {
                0..=3 => {
                    let target = self.connection_target(random.one_in(2));
                    self.connection_edit(target, random.pick(&[Finish::Step, Finish::Ramp]), false)
                }
                4 => self.undo_or_redo("Undo", Session::undo),
                5 => self.undo_or_redo("Redo", Session::redo),
                _ => self.save(None, false, None),
            },
        }
    }

    fn undo_or_redo(&mut self, what: &str, step: impl FnOnce(&mut Session) -> bool) -> String {
        let (linked, marked) = (self.linked(), self.session.unsaved());
        if !step(&mut self.session) {
            self.see(format!("{what}: nothing"));
            return "F".into();
        }
        self.see(what);
        self.see_linked(what, linked);
        if marked != self.session.unsaved() {
            let how = if marked { "ends" } else { "brings" };
            self.see(format!("{what} {how} the mark"));
        }
        format!("U.{}.{}", self.open_map(), self.on_the_screen().1)
    }

    fn save(&mut self, to: Option<usize>, by_link: bool, fail: Option<Fail>) -> String {
        let own = self.session.directory().to_path_buf();
        let mut folder = to.map_or(own.clone(), |to| self.folders[to].clone());
        if by_link {
            folder = self.dir.join("link");
            let _ = fs::remove_file(&folder);
            std::os::unix::fs::symlink(&own, &folder).unwrap();
        }
        let file = folder.join("project.json");
        let before = fs::read(&file).ok();
        let found = to.map(|_| Found::look(&folder).unwrap());
        let there = match &found {
            None => "Save",
            Some(_) if by_link => "Save As to its own folder by a link",
            Some(_) if folder == own => "Save As to its own folder",
            Some(Found::Nothing) if !folder.exists() => "Save As to a new folder",
            Some(Found::Nothing) => "Save As to an empty folder",
            Some(Found::Project(_)) => "Save As over a project",
            Some(Found::Unreadable(..)) => "Save As over a damaged file",
        };
        let session = &mut self.session;
        let save = || match found {
            None => session.save(),
            Some(found) => session.save_as(&folder, found),
        };
        let wrote = Arc::new(AtomicBool::new(false));
        let answer = match fail {
            None => save(),
            Some(fail) => failing(fail, &file, &wrote, save),
        };
        let works = answer.is_ok();
        if !works && wrote.load(Ordering::Relaxed) {
            let there = fs::read_to_string(&file).unwrap();
            assert_eq!(
                there, "something else",
                "{fail:?}: the save stopped, but replaced the file"
            );
            // The other program puts back what was there, in the same file.
            match before {
                Some(bytes) => fs::write(&file, bytes).unwrap(),
                None => fs::remove_file(&file).unwrap(),
            }
        }
        self.see(match fail {
            None => there.into(),
            Some(fail) => format!(
                "{}: {fail:?}",
                if to.is_some() { "Save As" } else { "Save" }
            ),
        });
        match to {
            None => format!("S.{}", works as u8),
            Some(to) => format!("V.{to}.{}", works as u8),
        }
    }

    /// One move of the user, in the words of the model.
    fn turn(&mut self, random: &mut Random, at: usize, mostly: Mostly) -> String {
        const NAMES: [&str; 5] = ["Map 1", "Hall", "Cellar", " Hall ", "Two landings"];
        let kind = match (mostly, at) {
            (Mostly::Maps, _) if !random.one_in(4) => {
                random.pick(&[36, 57, 75, 77, 78, 78, 81, 82, 87, 94])
            }
            (Mostly::Undo, 0..=79) if !random.one_in(12) => random.pick(&[0, 34, 34, 36]),
            (Mostly::Undo, 80..=139) if !random.one_in(20) => 57,
            (Mostly::Undo, 140..) if !random.one_in(4) => 69,
            _ => random.below(100),
        };
        let maps: Vec<MapId> = self.session.project().maps().keys().copied().collect();
        let map = random.pick(&maps);
        let floors = self.session.map().dungeon().floors().keys().copied();
        let floor = random.pick(&floors.chain([NodeId(987_654)]).collect::<Vec<_>>());
        self.session.elevation = random.elevation();
        match kind {
            0..=29 => {
                let brushes = [
                    Tool::Erase,
                    Tool::Wall,
                    Tool::Door,
                    Tool::Opening,
                    Tool::Clear,
                ];
                let tool = random.pick(&brushes);
                let tool = random.pick(&[Tool::Floor, Tool::Floor, tool, tool]);
                let shapes = [
                    BrushShape::Freehand,
                    BrushShape::Line,
                    BrushShape::Rectangle,
                ];
                let session = &mut self.session;
                session.tool = tool;
                session.brush_shape = random.pick(&shapes);
                session.brush_size = random.pick(&[BrushSize::One, BrushSize::One, BrushSize::Two]);
                session.set_finish_only(random.one_in(5));
                session.set_smooth_paint_default(random.one_in(3));
                if random.one_in(3) {
                    session.begin_stroke(random.point());
                } else {
                    session.begin_stroke_with_axis(random.point(), random.one_in(4));
                    session.extend_stroke(random.point());
                }
                match random.below(20) {
                    // Esc, Undo and Redo give a stroke up.
                    0 => {
                        session.cancel_stroke();
                        self.see("a stroke given up");
                        "F".into()
                    }
                    1 => self.undo_or_redo("Undo", Session::undo),
                    2 => self.undo_or_redo("Redo", Session::redo),
                    _ => self.edit(&format!("{tool:?}"), Session::finish_stroke),
                }
            }
            30..=33 => {
                let modes = [
                    FillMode::Contiguous,
                    FillMode::BoundaryAware,
                    FillMode::AllMatching,
                ];
                (self.session.tool, self.session.fill_mode) = (Tool::Fill, random.pick(&modes));
                self.edit("Fill", |session| session.fill(random.point()))
            }
            34..=35 => {
                let on = self.session.map().dungeon().exterior_walls() == random.one_in(6);
                self.edit("Auto Wall", |session| session.set_exterior_walls(on))
            }
            36..=39 => {
                let height = random.pick(&[3000, 3000, 3300, 4000, 2500, 0]);
                self.edit("Wall Height", |session| {
                    session.set_wall_height(session.map_id(), height)
                })
            }
            40..=41 => {
                let on = random.one_in(2);
                self.edit("Smooth uphill", |session| {
                    session.set_smooth_uphill(floor, on)
                })
            }
            42..=43 => self.edit("Start", |session| session.set_start(floor)),
            44 => {
                let side = random.pick(&Side::ALL);
                let start = self.session.map().dungeon().start().unwrap_or(floor);
                self.edit("Facing", |session| session.set_start_facing(start, side))
            }
            45..=47 => {
                self.session.copy(&random.selection());
                if random.one_in(2) {
                    self.session.rotate_clipboard();
                }
                if random.one_in(2) {
                    self.session.mirror_clipboard();
                }
                "F".into()
            }
            48..=51 => {
                let selection = random.selection();
                let Some(removal) = self.session.removal(&selection) else {
                    return "F".into();
                };
                match kind {
                    48 => self.edit("Delete", |session| session.remove(&removal)),
                    _ => self.edit("Cut", |session| session.cut(&selection, &removal)),
                }
            }
            52..=56 => {
                let at = (random.below(8) as i64 - 3, random.below(8) as i64 - 3);
                self.edit("Paste", |session| session.paste(at))
            }
            57..=68 => self.undo_or_redo("Undo", Session::undo),
            69..=74 => self.undo_or_redo("Redo", Session::redo),
            75..=76 => {
                let name = random.pick(&NAMES);
                let id = self.session.add_map(name).unwrap();
                self.last += 1;
                assert_eq!(id.0, self.last, "the number of a new map");
                self.see("New map");
                let added = format!("A.{}", self.words.name(name.trim()));
                // The editor opens it at once.
                if random.one_in(4) {
                    return added;
                }
                assert!(self.session.open_map(id));
                format!("{added}+O.{}", id.0 - 1)
            }
            77..=80 => {
                let name = random.pick(&NAMES);
                let saved = Project::open(self.session.directory()).unwrap_or_default();
                let name = match saved.maps().get(&map) {
                    Some(saved) if random.one_in(3) => &saved.name,
                    _ if random.one_in(8) => " ",
                    _ => name,
                };
                let renamed = self.session.rename_map(map, name);
                if name.trim().is_empty() {
                    self.see("a name of spaces");
                    return "F".into();
                }
                self.see(if renamed {
                    "Rename"
                } else {
                    "Rename to the same name"
                });
                format!("N.{}.{}", map.0 - 1, self.words.name(name.trim()))
            }
            81 => {
                let open = self.session.map_id();
                if !self.session.delete_map(map) {
                    self.see("Delete map: refused");
                    return "F".into();
                }
                self.see("Delete map");
                let deleted = format!("D.{}", map.0 - 1);
                // The editor opens another one.
                if map != open {
                    return deleted;
                }
                format!("{deleted}+O.{}", self.open_map())
            }
            82..=86 => {
                assert!(self.session.open_map(map));
                format!("O.{}", map.0 - 1)
            }
            87..=91 => self.save(None, false, None),
            92..=93 => self.save(None, false, Some(random.pick(&FAILS))),
            _ => {
                let to = random.below(self.folders.len() as u64) as usize;
                let own = self.folders[to] == self.session.directory();
                let fail = random.one_in(3).then(|| random.pick(&FAILS));
                self.save(Some(to), own && random.one_in(2), fail)
            }
        }
    }
}

fn without_name(map: Sheet) -> Option<(usize, i64)> {
    map.map(|(_, content, used)| (content, used))
}

/// What a save would have to write.
fn why_marked(file: &[Sheet], now: &[Sheet], open: usize) -> &'static str {
    let without_used = |maps: &[Sheet]| -> Vec<_> {
        let maps = maps
            .iter()
            .map(|map| map.map(|(name, content, _)| (name, content)));
        maps.collect()
    };
    let (there, new) = now.split_at(file.len().min(now.len()));
    if there != file {
        if without_used(there) == without_used(file) && new.is_empty() {
            "a mark only for used numbers"
        } else if now[open] == file.get(open).copied().flatten() {
            "a mark for another map than the open one"
        } else {
            "a mark"
        }
    } else if new.is_empty() {
        "a mark, and nothing to save"
    } else if new.iter().all(Option::is_none) {
        "a mark only for the number of a deleted map"
    } else {
        "a mark"
    }
}

/// How many numbers were used.
fn count(highest: [Option<u64>; 5]) -> i64 {
    highest.iter().flatten().sum::<u64>() as i64
}

/// The highest number that was used, of each kind.
fn highest(map: &ProjectMap) -> [Option<u64>; 5] {
    let map = map.dungeon().records();
    [
        map.allocations.nodes,
        map.allocations.boundaries,
        map.allocations.transitions,
        Some(map.layout.last_surface_id),
        Some(map.layout.last_anchor_id),
    ]
}

/// What the project reader doesn't tell: the highest number that a map had, and the metadata. The
/// editor and the fixture have each at the beginning of a line of its own.
fn read_text(folder: &Path) -> (u64, BTreeMap<u64, String>) {
    let text = fs::read_to_string(folder.join("project.json")).unwrap();
    let mut last = None;
    let mut map = 0;
    let mut metadata = BTreeMap::new();
    for line in text.lines() {
        let line = line.strip_suffix(',').unwrap_or(line);
        if let Some(value) = line.strip_prefix("  \"last_map_id\": ") {
            last = Some(value.parse().unwrap());
        } else if let Some(value) = line.strip_prefix("      \"id\": ") {
            map = value.parse().unwrap();
        } else if let Some(value) = line.strip_prefix("      \"metadata\": ") {
            metadata.insert(map, value.into());
        } else if let Some(value) = line.strip_prefix("  \"metadata\": ") {
            metadata.insert(0, value.into());
        }
    }
    metadata.retain(|_, text| text != "null");
    (last.unwrap(), metadata)
}

/// Runs `save` in a thread of its own, where another program or the system gets in its way. `wrote`
/// tells whether that program wrote the file.
fn failing<T: Send>(
    fail: Fail,
    file: &Path,
    wrote: &Arc<AtomicBool>,
    save: impl FnOnce() -> T + Send,
) -> T {
    let run = || {
        let write_before = |at: SaveStep| {
            let (file, wrote) = (file.to_path_buf(), wrote.clone());
            before_steps(move |step| {
                if step == at {
                    fs::write(&file, "something else").unwrap();
                    wrote.store(true, Ordering::Relaxed);
                }
            });
        };
        match fail {
            Fail::Changed => write_before(SaveStep::Compare),
            Fail::ChangedLate => write_before(SaveStep::CompareAgain),
            Fail::Lock => refuse(&[libc::SYS_flock], libc::ENOLCK),
            Fail::Write => refuse(&[libc::SYS_write], libc::ENOSPC),
            Fail::Sync => refuse(&[libc::SYS_fsync], libc::EIO),
            Fail::Rename => refuse(&[libc::SYS_renameat, libc::SYS_renameat2], libc::EIO),
            Fail::SyncFolder => before_steps(|step| {
                if step == SaveStep::Finish {
                    refuse(&[libc::SYS_fsync], libc::EIO);
                }
            }),
        }
        save()
    };
    thread::scope(|scope| scope.spawn(run).join()).unwrap()
}

/// A history as the model reads it, what the real editor had after each move, and what came up.
struct Told {
    line: String,
    real: Vec<String>,
    seen: Seen,
}

/// In memory where that can be, because thousands of saves sync slowly on some disks.
fn folder() -> TestDir {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let path = PathBuf::from(format!("/dev/shm/bdrpg-saved-mark-{}-{id}", process::id()));
    match fs::create_dir(&path) {
        Ok(()) => TestDir(path),
        Err(_) => TestDir::new(),
    }
}

/// Two sessions, a and b. The second one opens the folder where the first one ended. Odd histories
/// begin with the fixture, and the others with a new project. The four extra seeds begin with the
/// rich fixture and exercise just its connection finish.
fn play(seed: u64) -> [Told; 2] {
    let connections = (GENERAL_HISTORIES..HISTORIES).contains(&seed);
    let mut random = Random(seed);
    let dir = folder();
    let mut folders: Vec<PathBuf> = (0..6).map(|n| dir.0.join(n.to_string())).collect();
    // The project's own folder, an empty one, another project, a damaged one. Two aren't there.
    for (at, holds) in [(0, RICH), (2, ""), (3, RICH), (4, "{")] {
        if at > 0 || seed % 2 == 1 || connections {
            fs::create_dir(&folders[at]).unwrap();
            if !holds.is_empty() {
                fs::write(folders[at].join("project.json"), holds).unwrap();
            }
        }
    }
    let mut saved_finish = None;
    ["a", "b"].map(|part| {
        let new = part == "a" && seed.is_multiple_of(2) && !connections;
        let session = if new {
            Session::create(&folders[0])
        } else {
            Session::open(&folders[0], None)
        };
        let mut line = format!("{seed}{part}");
        let session = match session {
            Ok(session) => session,
            Err(err) => {
                line += " x";
                let (real, seen) = (vec![err.to_string()], Seen::new());
                return Told { line, real, seen };
            }
        };
        let mut play = Play::new(&dir.0, &folders, session);
        let mut real = vec![play.look()];
        line = line + " " + &play.shown[1];
        let (mostly, moves) = match (seed % 4, part) {
            (2, _) => (Mostly::Maps, 60),
            (3, "a") => (Mostly::Undo, 200),
            _ => (Mostly::Anything, 60),
        };
        let east = seed.is_multiple_of(2) != (part == "b");
        let first_finish = if seed % 4 < 2 {
            Finish::Step
        } else {
            Finish::Ramp
        };
        let mut stale = None;
        if connections
            && part == "b"
            && saved_finish.is_some()
            && play.connection_target(east).stored() == saved_finish
            && !play.session.unsaved()
        {
            play.see("Connection finish: reopened");
        }
        let moves = if connections { CONNECTION_MOVES } else { moves };
        for at in 0..moves {
            let step = if connections {
                play.connection_turn(&mut random, at, east, first_finish, &mut stale)
            } else {
                play.turn(&mut random, at, mostly)
            };
            line = line + " " + &step;
            real.push(play.look());
            if connections
                && part == "a"
                && at == moves - 1
                && step == "S.1"
                && !play.session.unsaved()
            {
                saved_finish = play.connection_target(east).stored();
            }
        }
        let ended = play.session.directory().to_path_buf();
        let seen = play.seen;
        let ended = folders.iter().position(|folder| *folder == ended).unwrap();
        folders.swap(0, ended);
        Told { line, real, seen }
    })
}

/// Plays them all, or as many as `SAVED_MARK_HISTORIES` says, on up to four cores.
fn every_history() -> Vec<Told> {
    let histories = env::var("SAVED_MARK_HISTORIES").map_or(HISTORIES, |n| n.parse().unwrap());
    let next = AtomicU64::new(0);
    let some = || {
        let mut all = Vec::new();
        loop {
            let seed = next.fetch_add(1, Ordering::Relaxed);
            if seed >= histories {
                return all;
            }
            all.push((seed, play(seed)));
        }
    };
    let mut all: Vec<_> = thread::scope(|scope| {
        let threads: Vec<_> = (0..4).map(|_| scope.spawn(some)).collect();
        let all = threads
            .into_iter()
            .flat_map(|some| some.join().expect("see the panic above"));
        all.collect()
    });
    all.sort_by_key(|&(seed, _)| seed);
    all.into_iter().flat_map(|(_, told)| told).collect()
}

/// The model's lines, after the hashes that they begin with. Those are of the files that gave its
/// answers, and these must still be the same. `SAVED_MARK_ANSWERS` names another file, without any.
fn model() -> String {
    if let Ok(path) = env::var("SAVED_MARK_ANSWERS") {
        return fs::read_to_string(path).unwrap();
    }
    let hashes = Command::new("sha256sum")
        .args(["answers.bend", "statements.bend", "subject.bend"])
        .current_dir("../../verification/saved-mark-163")
        .output()
        .unwrap();
    assert!(hashes.status.success(), "{hashes:?}");
    let answers = MODEL.strip_prefix(std::str::from_utf8(&hashes.stdout).unwrap());
    answers
        .expect("histories.txt was made with another model")
        .into()
}

#[test]
fn the_mark_and_the_file_are_as_the_bend_model_says() {
    let model = model();
    let histories = every_history();
    assert_eq!(
        histories.len(),
        model.lines().count(),
        "histories.txt is out of date"
    );
    let mut seen = Seen::new();
    let mut different = Vec::new();
    for (told, model) in histories.iter().zip(model.lines()) {
        let (line, says) = model.split_once(" = ").unwrap();
        let name = told.line.split(' ').next().unwrap();
        let moves = told.line.split(' ').skip(1).zip(line.split(' ').skip(1));
        let answers = told.real.iter().zip(says.split(' '));
        let mut all = moves.zip(answers).enumerate();
        let wrong = all.find_map(|(at, ((now, then), (real, says)))| {
            let what = if real != says {
                format!("the editor has {real}, and the model says {says}")
            } else if now != then {
                format!("histories.txt has {then} here. It's out of date, or the editor broke")
            } else {
                return None;
            };
            Some(format!("{name}, move {at}, {now}: {what}"))
        });
        match wrong {
            Some(wrong) => different.push(wrong),
            None => {
                assert_eq!(told.line, line, "histories.txt is out of date");
                let answers = says.split(' ').count();
                assert_eq!(told.real.len(), answers, "{name}: states and answers");
            }
        }
        for (what, times) in &told.seen {
            *seen.entry(what.clone()).or_default() += times;
        }
    }
    let states: usize = histories.iter().map(|told| told.real.len()).sum();
    println!("{} histories, {states} states: {seen:#?}", histories.len());
    assert!(
        different.is_empty(),
        "{} of {} histories differ, such as\n{}",
        different.len(),
        histories.len(),
        different[0]
    );
    let every = EVERY.split("; ");
    let missing: Vec<_> = every.filter(|what| !seen.contains_key(*what)).collect();
    assert!(missing.is_empty(), "never came up: {missing:?}");
    // Every dedicated pair must reopen the exact finish saved by its first session, unmarked.
    assert_eq!(
        seen.get("Connection finish: reopened")
            .copied()
            .unwrap_or(0),
        (HISTORIES - GENERAL_HISTORIES) as usize
    );
}

/// Writes the questions for the Bend model; its answers are histories.txt.
#[test]
#[ignore = "only for making histories.txt again"]
fn write_histories_for_the_bend_model() {
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/saved-mark.txt");
    let lines = every_history().into_iter().map(|told| told.line + "\n");
    fs::write(path, lines.collect::<String>()).unwrap();
    println!("{path}");
}

/// A new way to change a session has to come into the histories of this file. This goes by the text
/// of src: an `impl` of `Session` is only in lib.rs, and every `pub` function with `&mut self` there
/// is called here.
#[test]
fn the_histories_use_everything_that_can_change_a_session() {
    let grep = Command::new("grep")
        .args(["-rwE", "^ *impl.*Session", "src"])
        .output()
        .unwrap();
    for line in std::str::from_utf8(&grep.stdout).unwrap().lines() {
        assert_eq!(line, "src/lib.rs:impl Session {", "another impl of Session");
    }
    let this = include_str!("saved_mark.rs");
    let code = fs::read_to_string("src/lib.rs").unwrap();
    let mut ways = 0;
    for (at, _) in code.match_indices("\nimpl Session {\n") {
        if code[..at].ends_with("#[cfg(test)]") {
            continue;
        }
        let (functions, _) = code[at..].split_once("\n}\n").unwrap();
        for function in functions.split("\n    pub ").skip(1) {
            let (_, function) = function.split_once("fn ").unwrap();
            let (name, rest) = function.split_once('(').unwrap();
            let (arguments, _) = rest.split_once('{').unwrap();
            if arguments.contains("&mut self") {
                ways += 1;
                let calls = [format!("session.{name}("), format!("Session::{name})")];
                let used = calls.iter().any(|call| this.contains(call));
                assert!(used, "Session::{name} isn't in the histories");
            }
        }
    }
    assert!(ways >= 27, "found only {ways} functions");
}
