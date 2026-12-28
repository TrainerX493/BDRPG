//! #161: a real `Session` against the model of MH1, "every map keeps its own work".
//!
//! The generator of the file above makes the histories. verification/map-work-161 holds the model
//! and its answers: after every step, what is on every map, and in the end all that Undo and Redo
//! bring back. What a step would make of a map comes from the reference [`Authored`], before the
//! [`Session`] is asked, and never from the `Session`: a wrong drawing can't agree with itself.
//! verification/map-work-161/README.md says what this shows, and how to make the answers again.
//! Agreement on these histories, not a proof.
//!
//! These are left out, because the model has them otherwise than a `Session` or not at all:
//!
//! - adding, renaming and deleting maps
//! - a setting that changes during a drag
//! - a new drag or another question while one is still up, and a Yes to Cut, if what it takes goes
//!   by the active elevation and that has changed since
//! - Wall Height for a map that isn't open
use super::*;
use std::fmt::Write;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::process;

/// Histories, and what happens in them according to the model.
const MODEL: &str = include_str!("../../../../verification/map-work-161/histories.txt");
const SEEDS: std::ops::Range<u64> = 1_610..1_634;
const STEPS: usize = 250;

/// The first ones change one map often enough to go past the limit on Undo.
fn steady(seed: u64) -> bool {
    seed < SEEDS.start + 2
}

/// The lines of [`MODEL`], after the hashes that it begins with. Those are of the two files that
/// gave its answers, and these must still be the same.
fn model() -> Vec<(&'static str, &'static str)> {
    let hashes = process::Command::new("sha256sum")
        .args(["answers.bend", "subject.bend"])
        .current_dir("../../verification/map-work-161")
        .output()
        .unwrap();
    assert!(hashes.status.success(), "{hashes:?}");
    let answers = MODEL.strip_prefix(std::str::from_utf8(&hashes.stdout).unwrap());
    let answers = answers.expect("histories.txt was made with another model");
    let lines = answers.lines().map(|line| line.split_once(" = ").unwrap());
    lines.collect()
}

/// Everything on a map but the IDs of floors, sides and portals. The reference can't know those
/// before the editor gives them, and `mixed_edits_on_several_maps_follow_the_rules_at_every_step`
/// checks them.
#[derive(Clone, Debug, PartialEq)]
struct Picture {
    floors: BTreeMap<Place, bool>,
    finishes: BTreeMap<Pair, Finish>,
    sides: BTreeMap<Line, Kind>,
    portals: Vec<(Place, Place)>,
    start: Option<(Place, Side)>,
    layout: LayoutRecords,
    outer_walls: bool,
    dimensions: Dimensions,
}

impl Picture {
    /// `new` are portals that `map` doesn't have yet.
    fn of(map: &Authored, new: &[(Place, Place)]) -> Self {
        let place = |id| map.place(id).unwrap();
        let portals = map.portals.values();
        let portals = portals.map(|&(from, to)| (place(from), place(to)));
        let mut portals: Vec<_> = portals.chain(new.iter().copied()).collect();
        portals.sort_unstable();
        Self {
            floors: map
                .floors
                .iter()
                .map(|(&at, floor)| (at, floor.1))
                .collect(),
            finishes: map.finishes.clone(),
            sides: map.sides.iter().map(|(&at, side)| (at, side.1)).collect(),
            portals,
            start: map.start.map(|(floor, facing)| (place(floor), facing)),
            layout: map.layout.clone(),
            outer_walls: map.outer_walls,
            dimensions: map.dimensions,
        }
    }
}

/// What the model says after a step: the open map, and for every map what it holds and whether
/// Undo and Redo have something.
#[derive(Clone, Debug)]
struct Word {
    open: usize,
    maps: Vec<(usize, bool, bool)>,
}

impl Word {
    fn read(word: &str) -> Self {
        let (open, maps) = word.split_once(':').unwrap();
        let map = |map: &str| {
            let holds = map.trim_end_matches(['<', '>']);
            (holds.parse().unwrap(), map.contains('<'), map.contains('>'))
        };
        Self {
            open: open.parse().unwrap(),
            maps: maps.split('.').map(map).collect(),
        }
    }

    fn here(&self) -> usize {
        self.maps[self.open].0
    }
}

/// A map's row in the end: what it holds, and each step for Undo and for Redo, nearest first.
fn read_row(row: &str) -> (usize, Vec<usize>, Vec<usize>) {
    let list = |steps: &str| steps.split('.').map(|n| n.parse().unwrap()).collect();
    let (row, redos) = row
        .split_once('>')
        .map_or((row, vec![]), |(r, s)| (r, list(s)));
    let (now, undos) = row
        .split_once('<')
        .map_or((row, vec![]), |(r, s)| (r, list(s)));
    (now.parse().unwrap(), undos, redos)
}

/// The question that is up.
#[derive(Clone, Copy)]
struct Up {
    map: usize,
    cut: bool,
    /// The active elevation when it came up.
    level: i32,
    /// What a Yes would make of the map.
    gives: usize,
    /// How many steps there were before it.
    since: usize,
}

/// One line for the model, and what it says.
struct History {
    question: Vec<String>,
    said: Option<Said>,
}

struct Said {
    question: Vec<&'static str>,
    words: Vec<Word>,
    rows: Vec<(usize, Vec<usize>, Vec<usize>)>,
}

impl Said {
    fn read((question, answer): (&'static str, &'static str)) -> Self {
        let (words, rows) = answer.split_once(" | ").unwrap();
        Self {
            question: question.split(' ').collect(),
            words: words.split(' ').map(Word::read).collect(),
            rows: rows.split(' ').map(read_row).collect(),
        }
    }
}

struct Tie {
    editor: Editor,
    /// Numbers stand for these in the questions and the answers.
    pictures: Vec<Picture>,
    up: Option<Up>,
    history: History,
    seen: BTreeMap<String, usize>,
}

impl Tie {
    fn new(random: &mut Random, steady: bool, said: Option<Said>) -> Self {
        let mut tie = Self {
            editor: Editor::new(random, steady),
            pictures: Vec::new(),
            up: None,
            history: History {
                question: Vec::new(),
                said,
            },
            seen: BTreeMap::new(),
        };
        // What the project has that was saved, before any Session opened it.
        let maps = tie.editor.maps.values();
        let maps: Vec<_> = maps.map(|map| Picture::of(&map.now.map, &[])).collect();
        let maps = maps.into_iter().map(|map| tie.number(map).to_string());
        let start = maps.collect::<Vec<_>>().join(".");
        tie.asks(start);
        tie.compare();
        tie
    }

    fn number(&mut self, picture: Picture) -> usize {
        let known = self.pictures.iter().position(|known| *known == picture);
        known.unwrap_or_else(|| {
            self.pictures.push(picture);
            self.pictures.len() - 1
        })
    }

    fn open(&self) -> usize {
        self.editor.open.0 as usize - 1
    }

    fn asks(&mut self, word: String) {
        if let Some(said) = &self.history.said {
            let asked = said.question.get(self.history.question.len());
            assert_eq!(asked, Some(&word.as_str()), "histories.txt is out of date");
        }
        self.history.question.push(word);
    }

    /// Every map of the Session is what the model says after the last step.
    fn compare(&self) {
        let Some(said) = &self.history.said else {
            return;
        };
        let word = &said.words[self.history.question.len() - 1];
        let session = &self.editor.session;
        assert_eq!(session.map_id().0 as usize - 1, word.open, "the open map");
        for ((id, map), &(holds, undo, redo)) in session.project().maps().iter().zip(&word.maps) {
            self.holds(*id, map.dungeon(), holds);
            let history = (map.can_undo(), map.can_redo());
            assert_eq!(history, (undo, redo), "Undo and Redo on map {}", id.0);
        }
    }

    fn holds(&self, id: MapId, map: &Dungeon, holds: usize) {
        let picture = Picture::of(&Authored::read(map), &[]);
        if picture != self.pictures[holds] {
            let known = self.pictures.iter().position(|known| *known == picture);
            let what = known.map_or("something else".into(), |n| format!("{n}"));
            panic!("map {} holds {what}, and {holds} by the model", id.0);
        }
    }

    /// Whether the histories have this. The top of this file says what they leave out, and why.
    fn has(&self, command: &Command) -> bool {
        match *command {
            Command::AddMap | Command::DeleteMap(_) | Command::RenameMap(..) => false,
            Command::WallHeight(map, _) if map != self.editor.open => false,
            Command::WallHeight(..)
            | Command::OuterWalls(_)
            | Command::Start(_)
            | Command::Facing(..)
            | Command::Smooth(..) => self.editor.drag.is_none(),
            Command::Press(_) | Command::Ask(_) => self.up.is_none(),
            Command::Confirm { .. } => self.up.is_some_and(|up| {
                let active = self.editor.asked.as_ref().unwrap().picked.levels.is_none();
                !(up.cut && active && up.level != self.editor.level)
            }),
            _ => true,
        }
    }

    /// What a change makes of the open map, by the reference. None when the editor refuses it.
    fn result(&self, command: &Command) -> Option<Picture> {
        let mut next = self.editor.map().clone();
        let mut portals = Vec::new();
        match *command {
            Command::Release => {
                next.draw(self.editor.drag.unwrap()).ok()?;
            }
            Command::Fill { seed, mode, finish } if editable(seed.2) => {
                next.fill(seed, mode, finish)?;
            }
            // Read-only. And doors are 2.2 m and need a lintel.
            Command::Fill { .. } | Command::WallHeight(_, 2_000) => return None,
            Command::WallHeight(_, mm) => next.dimensions.wall_height_mm = mm,
            Command::OuterWalls(on) => next.outer_walls = on,
            Command::Start(id) => {
                next.place(id)?;
                let there = next.start.filter(|(floor, _)| *floor == id);
                next.start = there.or(Some((id, Side::North)));
            }
            Command::Facing(id, facing) => {
                next.start.filter(|(floor, _)| *floor == id)?;
                next.start = Some((id, facing));
            }
            Command::Smooth(id, on) => {
                let at = next.place(id)?;
                if !editable(self.editor.level) || !editable(at.2) {
                    return None;
                }
                let up: Vec<_> = next.neighbors(at).filter(|to| to.2 > at.2).collect();
                let finish = if on { Finish::Ramp } else { Finish::Step };
                let up = up.into_iter().map(|to| (pair(at, to), finish));
                next.finishes.extend(up);
            }
            Command::Paste((x, z)) => {
                let (clip, level) = (self.editor.clip.as_ref()?, self.editor.level);
                next.paste(clip, (x, z), level)?;
                let place = |at: Place| (x + at.0, z + at.1, level + at.2);
                portals.extend(clip.portals.iter().map(|&(a, b)| (place(a), place(b))));
            }
            Command::Ask(picked) => {
                let found = next.found(picked, self.editor.level);
                next.remove(&found);
            }
            _ => unreachable!("{command:?} changes nothing"),
        }
        Some(Picture::of(&next, &portals))
    }

    /// A step that carries what the open map would be after it.
    fn change(&mut self, letter: &str, command: &Command) -> String {
        match self.result(command) {
            Some(picture) => format!("{letter}.{}", self.number(picture)),
            None => letter.into(),
        }
    }

    /// What the model is asked for this command, and what to call it. None when it's no step for
    /// the model. The editor calls the Session in the same way: see desktop/src/selection.rs.
    fn step(&mut self, command: &Command, cut: bool) -> Option<(String, String)> {
        let during = self.editor.drag.map_or("", |_| " during a drag");
        let (word, name) = match *command {
            Command::Copy(_) | Command::Turn { .. } | Command::Level(_) | Command::Save => {
                return None
            }
            Command::Open(map) => {
                let other = map != self.editor.open;
                let name = if other { "Open" } else { "Open the open map" };
                (format!("O.{}", map.0 - 1), name.into())
            }
            // No drag begins at a read-only elevation. One that was going on ends.
            Command::Press(drag) if !editable(drag.level) => {
                ("C".into(), "Press, read-only".into())
            }
            Command::Press(_) => ("G".into(), "Press".into()),
            Command::Release => match self.editor.drag {
                Some(drag) => {
                    let word = self.change("R", command);
                    return Some((word, format!("Release {:?}", drag.brush)));
                }
                // With something that would show if it counted.
                None => {
                    let mut other = self.editor.map().clone();
                    other.outer_walls = !other.outer_walls;
                    let other = self.number(Picture::of(&other, &[]));
                    (format!("R.{other}"), "Release without a drag".into())
                }
            },
            Command::Cancel if self.up.is_some() => ("C".into(), "No".into()),
            Command::Cancel => ("C".into(), "Escape".into()),
            Command::Undo => ("U".into(), "Undo".into()),
            Command::Redo => ("D".into(), "Redo".into()),
            Command::Ask(picked) => {
                let map = self.editor.map();
                let found = map.found(picked, self.editor.level);
                let name = if cut { "Cut" } else { "Delete" };
                if found.is_empty() || !found.editable() {
                    // Only the drag ends.
                    ("C".into(), format!("{name}, nothing to take"))
                } else if map.losses(&found, picked, cut).any() {
                    // More goes than was picked, so the editor asks first.
                    let gives = self.result(command).unwrap();
                    let gives = self.number(gives);
                    self.up = Some(Up {
                        map: self.open(),
                        cut,
                        level: self.editor.level,
                        gives,
                        since: self.history.question.len(),
                    });
                    (format!("A.{gives}"), format!("{name}, asks"))
                } else {
                    (self.change("E", command), name.into())
                }
            }
            Command::Confirm { .. } => ("Y".into(), self.yes()),
            _ => {
                let name = format!("{command:?}");
                let name = name.split(['(', ' ']).next().unwrap();
                (self.change("E", command), name.into())
            }
        };
        Some((word, format!("{name}{during}")))
    }

    /// What has happened since the question came up, by what the model says of the maps.
    fn yes(&self) -> String {
        let (up, open) = (self.up.unwrap(), self.open());
        let Some(said) = &self.history.said else {
            return String::new();
        };
        let words = &said.words[up.since - 1..self.history.question.len()];
        let then = words[0].maps[up.map].0;
        let touched = words.iter().any(|word| word.maps[up.map].0 != then);
        let now = words.last().unwrap().maps[open].0;
        if [now, then].contains(&up.gives) {
            // It would show nothing.
            return "Yes to what is there".into();
        }
        let what = match (open == up.map, touched, now == then) {
            (false, ..) => "Yes on another map",
            (_, false, _) if words.len() == 2 => "Yes",
            (_, false, _) => "Yes, the map is as it was",
            (_, _, true) => "Yes, the map was changed and is as it was",
            _ => "Yes, the map has changed",
        };
        what.into()
    }

    /// Calls the Session as the editor does. The reference checks it too, on the way.
    fn run(&mut self, command: &Command, cut: bool) {
        match *command {
            // The dialog drops its question. The Session doesn't hear of it.
            Command::Cancel if self.up.take().is_some() => self.editor.asked = None,
            Command::Ask(_) => {
                self.editor.run(&Command::Cancel);
                self.editor.run(command);
                if self.up.is_some() {
                    return;
                }
                let asked = self.editor.asked.as_ref();
                if asked.is_some_and(|asked| asked.found.editable()) {
                    self.editor.run(&Command::Confirm { cut });
                }
                self.editor.asked = None;
            }
            Command::Confirm { .. } => {
                let Up { cut, .. } = self.up.take().unwrap();
                self.editor.run(&Command::Confirm { cut });
            }
            _ => {
                self.editor.run(command);
            }
        }
    }

    fn act(&mut self, command: &Command, cut: bool) {
        let open = self.open();
        let step = self.step(command, cut);
        let ran = catch_unwind(AssertUnwindSafe(|| self.run(command, cut)));
        if let Some((word, name)) = step {
            let refused = ["E", "R"].contains(&word.as_str());
            self.asks(word);
            if let Some(said) = &self.history.said {
                let at = self.history.question.len() - 1;
                let [before, after] = [at - 1, at].map(|at| said.words[at].maps[open].0);
                let what = match (refused, before == after) {
                    (true, _) => "refused",
                    (_, true) => "nothing",
                    _ => "changed",
                };
                *self.seen.entry(format!("{name}: {what}")).or_default() += 1;
            }
        }
        // The model first, so that the test shows whether it notices.
        self.compare();
        if let Err(panic) = ran {
            resume_unwind(panic);
        }
    }

    /// Undo each map to its oldest step and Redo to its newest: the rows of the model, no more.
    fn walk(&mut self) {
        let Some(said) = &self.history.said else {
            return;
        };
        let maps: Vec<_> = self.editor.maps.keys().copied().collect();
        for (&id, (now, undos, redos)) in maps.iter().zip(&said.rows) {
            assert!(self.editor.session.open_map(id));
            self.editor.session.cancel_stroke();
            // Everything that it ever was, oldest first.
            let all: Vec<_> = undos.iter().rev().chain([now]).chain(redos).collect();
            let start = undos.len();
            let there = (0..start).rev().chain(1..all.len());
            let here = |session: &Session, holds| self.holds(id, session.map().dungeon(), holds);
            here(&self.editor.session, *now);
            for (step, at) in there.enumerate() {
                let session = &mut self.editor.session;
                let moved = if step < start {
                    session.undo()
                } else {
                    session.redo()
                };
                assert!(moved, "map {}: a step is missing", id.0);
                self.holds(id, self.editor.session.map().dungeon(), *all[at]);
                if step + 1 == start {
                    assert!(!self.editor.session.undo(), "map {}: a step too many", id.0);
                }
            }
            assert!(!self.editor.session.redo(), "map {}: a step too many", id.0);
        }
        let full = said.rows.iter().filter(|row| row.1.len() == UNDO_LIMIT);
        let full = full.count();
        *self.seen.entry("All 50 steps for Undo".into()).or_default() += full;
    }
}

fn play(seed: u64, said: Option<Said>) -> Tie {
    let mut random = Random(seed);
    let mut tie = Tie::new(&mut random, steady(seed), said);
    // An answer on another map, before either has changed.
    let everything = Picked {
        area: EVERYWHERE,
        levels: Some((0, 120)),
        floors: true,
        sides: true,
    };
    let first = [
        Command::Ask(everything),
        Command::Open(MapId(2)),
        Command::Confirm { cut: false },
    ];
    let mut first = first.into_iter();
    for step in 0..STEPS {
        let mut command = loop {
            let command = first.next().unwrap_or_else(|| tie.editor.next(&mut random));
            if tie.has(&command) {
                break command;
            }
        };
        if let (true, Command::OuterWalls(_)) = (tie.editor.steady, command) {
            // Each one is different, so that it shows which step Undo no longer has.
            command = Command::WallHeight(tie.editor.open, 2_500 + step as u32);
        }
        let cut = random.one_in(2);
        let written = format!("{command:?}");
        let _context = Context(seed, step, &written);
        tie.act(&command, cut);
    }
    let _context = Context(seed, STEPS, "walking the histories");
    tie.walk();
    tie
}

#[test]
fn every_map_keeps_what_the_model_says() {
    let model = model();
    assert_eq!(model.len(), SEEDS.count(), "histories.txt is out of date");
    let next = AtomicU64::new(0);
    let some = || {
        let mut seen = Vec::new();
        loop {
            let line = next.fetch_add(1, Ordering::Relaxed);
            let Some(&line_said) = model.get(line as usize) else {
                return seen;
            };
            let tie = play(SEEDS.start + line, Some(Said::read(line_said)));
            let asked = tie.history.said.unwrap().question.len();
            assert_eq!(
                tie.history.question.len(),
                asked,
                "histories.txt is out of date"
            );
            seen.extend(tie.seen);
        }
    };
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..cores).map(|_| scope.spawn(some)).collect();
        for thread in threads {
            for (what, times) in thread.join().expect("see the panic above") {
                *seen.entry(what).or_default() += times;
            }
        }
    });
    println!("{seen:#?}");
}

/// Writes the questions for the Bend model; its answers are histories.txt.
#[test]
#[ignore = "only for making histories.txt again"]
fn write_histories_for_the_bend_model() {
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/map-work-histories.txt");
    let mut questions = String::new();
    for seed in SEEDS {
        writeln!(questions, "{}", play(seed, None).history.question.join(" ")).unwrap();
    }
    std::fs::write(path, questions).unwrap();
    println!("{path}");
}
