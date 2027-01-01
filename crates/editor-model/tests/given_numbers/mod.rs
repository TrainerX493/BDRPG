//! #161: the real editor against the model of ID1, "a number is never given twice".
//!
//! verification/given-numbers-161 holds the model and its answers: after every step, which floors,
//! sides, portals, Custom Surfaces and anchors are on the map, with their numbers, and the next free
//! number of each kind. Two kinds of histories ask it:
//!
//! - **The editor.** The generator of the file above drives a [`Session`]. Which things a change
//!   makes, moves and removes comes from the reference [`Authored`], before the [`Session`] is asked.
//!   The reference counts the numbers by itself. Only which of a change's new things gets which of
//!   its numbers is up to the editor.
//! - **Requests.** `requests` asks `Project::edit_map` for all five kinds and for wrong numbers.
//!
//! After every step the test compares every map, in any order: each number, what has it, and the
//! mark of that thing. The mark says which change made it. The game has no such mark: the test
//! follows each thing by itself, and the model gives its own. So a number that comes to belong to
//! another floor doesn't go unseen. Projects are really saved, closed and opened in between.
//!
//! Left out: Floor's "Finish only" (#389), freehand and line strokes and the wider brushes, which the
//! generator doesn't make, and requests that the game refuses for another reason than a number.
//! verification/given-numbers-161/README.md has the whole list, and how to make the answers again.
//! This is agreement on these histories, not a proof.
use super::*;
use std::collections::VecDeque;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::process;

mod requests;

/// Histories, and what happens in them according to the model.
const MODEL: &str = include_str!("../../../../verification/given-numbers-161/histories.txt");
const OUT_OF_DATE: &str = "histories.txt is out of date";

/// The kinds of the model. What has no number, such as the Start and the wall height, is together
/// one thing of the last kind.
const KINDS: [&str; 6] = [
    "floor",
    "side",
    "portal",
    "Custom Surface",
    "anchor",
    "rest",
];
const REST: Id = (5, 1);

/// Kind and number.
type Id = (usize, u64);

/// What a thing is, without its number.
#[derive(Clone, Debug, PartialEq)]
enum Record {
    /// And the ramp request that older files have.
    Floor(Place, bool),
    Side(Line, Kind),
    /// Where its two floors are.
    Portal(Option<Place>, Option<Place>),
    Surface(Surface),
    Anchor(Anchor),
    Rest {
        finishes: BTreeMap<Pair, Finish>,
        start: Option<(Option<Place>, Side)>,
        outer_walls: bool,
        dimensions: Dimensions,
        subdivisions: u16,
    },
}

/// Everything on a map by its number.
fn records(map: &Authored) -> Vec<(Id, Record)> {
    let floors = map.floors.iter().map(|(&at, floor)| (floor.0, at));
    let floors: BTreeMap<_, _> = floors.collect();
    let place = |id: u64| floors.get(&id).copied();
    let rest = Record::Rest {
        finishes: map.finishes.clone(),
        start: map.start.map(|(floor, facing)| (place(floor), facing)),
        outer_walls: map.outer_walls,
        dimensions: map.dimensions,
        subdivisions: map.layout.subdivisions,
    };
    let floors = map.floors.iter();
    let floors = floors.map(|(&at, &(id, smooth))| ((0, id), Record::Floor(at, smooth)));
    let sides = map.sides.iter();
    let sides = sides.map(|(&at, &(id, kind))| ((1, id), Record::Side(at, kind)));
    let portals = map.portals.iter();
    let portals =
        portals.map(|(&id, &(from, to))| ((2, id), Record::Portal(place(from), place(to))));
    let surfaces = map.layout.surfaces.iter();
    let surfaces = surfaces.map(|&(id, surface)| ((3, id.0), Record::Surface(surface)));
    let anchors = map.layout.anchors.iter();
    let anchors = anchors.map(|&(id, anchor)| ((4, id.0), Record::Anchor(anchor)));
    let all = floors.chain(sides).chain(portals);
    let mut all: Vec<_> = all.chain(surfaces).chain(anchors).collect();
    all.sort_by_key(|&(id, _)| id);
    all.push((REST, rest));
    all
}

/// What a change wants.
#[derive(Clone, Debug)]
enum Want {
    Gone(Id),
    Now(Id, Record),
    New(Id, Record),
}

/// What makes one map out of the other.
fn wants(before: &Authored, after: &Authored) -> Vec<Want> {
    let [before, after] = [before, after].map(records);
    let find = |all: &[(Id, Record)], id: Id| {
        let at = all.binary_search_by_key(&id, |&(id, _)| id);
        at.ok()
    };
    let gone = before.iter().filter(|(id, _)| find(&after, *id).is_none());
    let gone: Vec<_> = gone.map(|&(id, _)| Want::Gone(id)).collect();
    let mut now = Vec::new();
    let mut new = Vec::new();
    for (id, record) in after {
        match find(&before, id) {
            Some(at) if before[at].1 == record => {}
            Some(_) => now.push(Want::Now(id, record)),
            None => new.push(Want::New(id, record)),
        }
    }
    gone.into_iter().chain(now).chain(new).collect()
}

/// A change as the model reads it: `C,-0.2,=0.3,+0.10:12`.
fn word(wants: &[Want]) -> String {
    let mut runs: Vec<(char, usize, u64, u64)> = Vec::new();
    for want in wants {
        let (sign, (kind, number)) = match want {
            Want::Gone(id) => ('-', *id),
            Want::Now(id, _) => ('=', *id),
            Want::New(id, _) => ('+', *id),
        };
        match runs.last_mut() {
            Some(run) if (run.0, run.1, run.3 + 1) == (sign, kind, number) => run.3 = number,
            _ => runs.push((sign, kind, number, number)),
        }
    }
    let mut word = String::from("C");
    for (sign, kind, first, last) in runs {
        word += &format!(",{sign}{kind}.{first}");
        if last > first {
            word += &format!(":{last}");
        }
    }
    word
}

/// `0.10:12`
fn read_range(range: &str) -> impl Iterator<Item = Id> {
    let (kind, range) = range.split_once('.').unwrap();
    let (first, last) = range.split_once(':').unwrap_or((range, range));
    let kind = kind.parse().unwrap();
    (first.parse().unwrap()..=last.parse().unwrap()).map(move |number| (kind, number))
}

/// What the model says of a thing after a step.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Heard {
    Gone(Id),
    Came(Id),
    Changed(Id),
}

#[derive(Clone, Copy)]
struct Said {
    question: &'static str,
    answer: &'static str,
}

/// One map from its first step on. The model is asked about each map alone.
struct Story {
    name: String,
    /// The steps. A change's place in here is the mark of what it makes, and the first one is 1.
    asked: Vec<String>,
    /// The same steps in [`MODEL`], and what the model says after each. None makes a new list.
    said: Option<(Vec<&'static str>, Vec<&'static str>)>,
    /// The map by the model: each thing's mark, and the change that made it what it is now.
    things: BTreeMap<Id, (usize, usize)>,
    next: [u64; 5],
    /// What each change made of a thing, by the test.
    states: BTreeMap<(Id, usize), Record>,
    /// What the last change made new, if the editor may choose which of it gets which number.
    new: Vec<(Id, Record)>,
    /// What isn't on the map any more, and what took it away.
    lost: BTreeMap<Id, &'static str>,
    lost_when_saved: BTreeMap<Id, &'static str>,
    /// How many Undos in a row there were, each with something to undo.
    undone: usize,
}

impl Story {
    fn new(name: String, model: Option<&BTreeMap<&str, Said>>) -> Self {
        let said = model.map(|model| {
            let said = model.get(name.as_str()).expect(OUT_OF_DATE);
            let words = |text: &'static str| text.split(' ').collect();
            (words(said.question), words(said.answer))
        });
        Self {
            name,
            asked: Vec::new(),
            said,
            things: BTreeMap::new(),
            next: [1; 5],
            states: BTreeMap::new(),
            new: Vec::new(),
            lost: BTreeMap::new(),
            lost_when_saved: BTreeMap::new(),
            undone: 0,
        }
    }

    /// The mark of what the next change makes.
    fn mark(&self) -> usize {
        self.asked.len() + 1
    }

    /// A change of these things. `chosen` when each new one has to get the number that it has here.
    fn change(&mut self, wants: Vec<Want>, chosen: bool) -> Vec<Heard> {
        let (mark, word) = (self.mark(), word(&wants));
        self.new.clear();
        for want in wants {
            match want {
                Want::Gone(_) => {}
                Want::New(id, record) if !chosen => self.new.push((id, record)),
                Want::New(id, record) | Want::Now(id, record) => {
                    self.states.insert((id, mark), record);
                }
            }
        }
        self.step(word)
    }

    /// Ask for this step, and take over what the model says.
    fn step(&mut self, word: String) -> Vec<Heard> {
        let at = self.asked.len();
        let mut heard = Vec::new();
        if let Some((question, answer)) = &self.said {
            assert_eq!(question.get(at), Some(&word.as_str()), "{OUT_OF_DATE}");
            for item in answer[at].split(',').filter(|&item| item != ".") {
                let (sign, item) = item.split_at(1);
                match sign {
                    "+" => {
                        let (range, marks) = item.split_once('@').unwrap();
                        let (mark, state) = marks.split_once('/').unwrap_or((marks, marks));
                        let marks = (mark.parse().unwrap(), state.parse().unwrap());
                        heard.extend(read_range(range).map(|id| {
                            let old = self.things.insert(id, marks);
                            old.map_or(Heard::Came(id), |_| Heard::Changed(id))
                        }));
                    }
                    "-" => heard.extend(read_range(item).map(|id| {
                        self.things.remove(&id).unwrap();
                        Heard::Gone(id)
                    })),
                    ">" => {
                        let (kind, next) = read_range(item).next().unwrap();
                        self.next[kind] = next;
                    }
                    _ => panic!("{item}"),
                }
            }
        }
        // What went, for the list of what has to come up.
        let by = match word.as_str() {
            "U" => "Undo",
            "D" => "Redo",
            _ => "a removal",
        };
        match word.as_str() {
            "S" => self.lost_when_saved = self.lost.clone(),
            "X" => {
                let lost = self.lost_when_saved.keys().map(|&id| (id, "opening"));
                self.lost = lost.collect();
                self.lost_when_saved = self.lost.clone();
            }
            _ => {
                for heard in &heard {
                    match heard {
                        Heard::Gone(id) => {
                            self.lost.insert(*id, by);
                        }
                        Heard::Came(id) => {
                            self.lost.remove(id);
                        }
                        Heard::Changed(_) => {}
                    }
                }
            }
        }
        if word != "U" {
            self.undone = 0;
        }
        self.asked.push(word);
        heard
    }

    /// Undo or Redo. `some` if by the reference there is something to undo or redo.
    fn travel(&mut self, undo: bool, some: bool, seen: &mut Seen) {
        let (word, name) = if undo { ("U", "Undo") } else { ("D", "Redo") };
        let heard = self.step(word.into());
        saw_all(seen, name, &heard, ["back", "changed", "gone"]);
        if undo && !some && self.undone == UNDO_LIMIT && heard.is_empty() {
            saw(seen, "Undo: stops after 50 steps".into());
        }
        self.undone += usize::from(undo && some);
    }

    /// The map of the game after the last step: the numbers that the model has, and no others, each
    /// once and for the same thing.
    fn compare(&mut self, map: &Dungeon) {
        if self.said.is_none() {
            return;
        }
        let name = |(kind, number): Id| format!("{} {number}", KINDS[kind]);
        let game = Authored::read(map);
        // `Authored` keeps floors by their place, so it would hide a second one there.
        let floors = [map.floors().len(), game.floors.len()];
        assert!(floors[0] == floors[1], "two floors are in one place");
        let game = records(&game);
        for pair in game.windows(2) {
            let id = pair[0].0;
            assert!(id != pair[1].0, "{} is there twice", name(id));
        }
        for &(id, _) in &game {
            let known = self.things.contains_key(&id);
            assert!(known, "{} is there, and not by the model", name(id));
        }
        for &id in self.things.keys() {
            let there = game.binary_search_by_key(&id, |&(id, _)| id).is_ok();
            assert!(there, "{} isn't there, and is by the model", name(id));
        }
        let next = [
            map.next_node_id().map(|id| id.0),
            map.next_boundary_id().map(|id| id.0),
            map.next_transition_id().map(|id| id.0),
            map.layout().next_surface_id().map(|id| id.0),
            map.layout().next_anchor_id().map(|id| id.0),
        ];
        for ((kind, game), model) in KINDS.iter().zip(next).zip(self.next) {
            let game = game.unwrap();
            assert!(
                game == model,
                "the next {kind} is {game}, and {model} by the model"
            );
        }
        let last = self.asked.len();
        for (id, record) in game {
            let (mark, state) = self.things[&id];
            if (mark, state) == (last, last) && !self.states.contains_key(&(id, last)) {
                // The editor chose this number for one of the new things.
                let new = |one: &(Id, Record)| one.0 .0 == id.0 && one.1 == record;
                let Some(at) = self.new.iter().position(new) else {
                    panic!("{} is {record:?}, which nobody drew", name(id));
                };
                self.new.swap_remove(at);
                self.states.insert((id, last), record);
                continue;
            }
            let is = &self.states[&(id, state)];
            assert!(
                record == *is,
                "{} is {record:?}, and {is:?} by the model",
                name(id)
            );
        }
    }

    /// The marks that the model has, against those of the test, which has followed each thing.
    fn marks(&self, map: &Authored, born: &BTreeMap<Id, usize>) {
        if self.said.is_none() {
            return;
        }
        for (id, record) in records(map) {
            let (mark, state) = self.things[&id];
            assert_eq!(self.states[&(id, state)], record, "{id:?} in the reference");
            assert_eq!(mark, born[&id], "which change made {id:?}");
        }
    }

    /// What there was once, right before the first new number of each kind, and what took it away.
    fn follows(&self, wants: &[Want]) -> BTreeSet<(usize, &'static str)> {
        let first = (0..5).filter_map(|kind| {
            let new = wants.iter().filter_map(|want| match want {
                Want::New(id, _) if id.0 == kind => Some(id.1),
                _ => None,
            });
            Some((kind, new.min()?.checked_sub(1)?))
        });
        let lost = first.filter_map(|id| Some((id.0, *self.lost.get(&id)?)));
        lost.collect()
    }

    fn finished(&self) -> String {
        let asked = self.asked.join(" ");
        if let Some((question, _)) = &self.said {
            assert_eq!(question.len(), self.asked.len(), "{OUT_OF_DATE}");
        }
        format!("{} {asked}\n", self.name)
    }
}

/// The lines of [`MODEL`] by their names, after the hashes that it begins with. Those are of the
/// files that gave its answers, and these must still be the same.
fn model() -> BTreeMap<&'static str, Said> {
    let hashes = process::Command::new("sha256sum")
        .args(["answers.bend", "statements.bend", "subject.bend"])
        .current_dir("../../verification/given-numbers-161")
        .output()
        .unwrap();
    assert!(hashes.status.success(), "{hashes:?}");
    let answers = MODEL.strip_prefix(std::str::from_utf8(&hashes.stdout).unwrap());
    let answers = answers.expect("histories.txt was made with another model");
    let lines = answers.lines().map(|line| {
        let (question, answer) = line.split_once(" = ").unwrap();
        let (name, question) = question.split_once(' ').unwrap();
        (name, Said { question, answer })
    });
    lines.collect()
}

/// How often things came up.
type Seen = BTreeMap<String, usize>;

fn saw(seen: &mut Seen, what: String) {
    *seen.entry(what).or_default() += 1;
}

/// What a step did to the kinds of things.
fn saw_all(seen: &mut Seen, name: &str, heard: &[Heard], verbs: [&str; 3]) {
    let what = heard.iter().map(|heard| match heard {
        Heard::Came(id) => (id.0, verbs[0]),
        Heard::Changed(id) => (id.0, verbs[1]),
        Heard::Gone(id) => (id.0, verbs[2]),
    });
    for (kind, verb) in what.collect::<BTreeSet<_>>() {
        saw(seen, format!("{name}: {} {verb}", KINDS[kind]));
    }
    if heard.is_empty() {
        saw(seen, format!("{name}: nothing"));
    }
}

/// Fails if something in the list never came up. `a | b` stands for both, with what comes before the
/// colon, and `*` for each kind that has numbers.
fn all_came_up(seen: &Seen, every: &str) {
    let mut never = BTreeSet::new();
    for line in every.trim().lines() {
        let (name, every) = line.split_once(": ").unwrap();
        for what in every.split(" | ") {
            for kind in &KINDS[..5] {
                never.insert(format!("{name}: {}", what.replace('*', kind)));
            }
        }
    }
    never.retain(|what| !seen.contains_key(what));
    assert!(never.is_empty(), "never came up: {never:#?}");
}

/// What the project file has of a map.
#[derive(Clone)]
struct Filed {
    /// Its place in [`Tie::stories`].
    story: usize,
    name: String,
    map: Authored,
    used: Used,
    born: BTreeMap<Id, usize>,
}

/// A [`Session`] with the reference, and the model beside them.
struct Tie {
    editor: Editor,
    history: String,
    stories: Vec<Story>,
    /// The one of each map that there is.
    story: BTreeMap<MapId, usize>,
    /// Which change made each thing. The test follows the things by the reference, where a floor
    /// that moves stays the same floor, whatever number the game gives it later.
    born: BTreeMap<MapId, BTreeMap<Id, usize>>,
    filed: BTreeMap<MapId, Filed>,
    last_filed: u64,
    seen: Seen,
}

#[derive(Clone, Copy, Debug)]
enum Step {
    Do(Command),
    /// Close the project, with saving or without, and open it again.
    Reopen {
        save: bool,
    },
}

const EDITOR: std::ops::Range<u64> = 1_611..1_631;
const STEPS: usize = 260;

/// This one ends with more changes than Undo keeps, and then as many Undos.
fn long(seed: u64) -> bool {
    seed == EDITOR.start
}

impl Tie {
    fn new(seed: u64, random: &mut Random, model: Option<&BTreeMap<&str, Said>>) -> Self {
        let mut tie = Self {
            editor: Editor::new(random, false),
            history: format!("e{seed}"),
            stories: Vec::new(),
            story: BTreeMap::new(),
            born: BTreeMap::new(),
            filed: BTreeMap::new(),
            last_filed: 0,
            seen: Seen::new(),
        };
        // What the project has that was saved, before any Session opened it.
        let maps = tie.editor.maps.iter();
        let maps: Vec<_> = maps.map(|(&id, map)| (id, map.now.map.clone())).collect();
        for (id, map) in maps {
            tie.add_map(id, &map, model);
        }
        tie.file();
        tie.compare();
        tie
    }

    /// A new story, of a map that begins with this and has nothing to undo. One change of a new map
    /// that is then saved and opened makes the same, as files.bend proves.
    fn add_map(&mut self, id: MapId, map: &Authored, model: Option<&BTreeMap<&str, Said>>) {
        let name = format!("{}.{}", self.history, self.stories.len() + 1);
        let mut story = Story::new(name, model);
        let all = records(map);
        let born = all.iter().map(|&(id, _)| (id, story.mark()));
        self.born.insert(id, born.collect());
        let wants = all.into_iter().map(|(id, record)| Want::New(id, record));
        story.change(wants.collect(), true);
        story.step("S".into());
        story.step("X".into());
        self.story.insert(id, self.stories.len());
        self.stories.push(story);
    }

    /// Every map there is takes this step.
    fn each(&mut self, word: &str) -> Vec<(MapId, Vec<Heard>)> {
        let stories = &mut self.stories;
        let maps = self.story.iter();
        maps.map(|(&id, &story)| (id, stories[story].step(word.into())))
            .collect()
    }

    /// The model and the reference hear that everything was saved.
    fn save(&mut self) {
        self.each("S");
        self.file();
    }

    fn file(&mut self) {
        let maps = self.editor.maps.iter();
        let filed = maps.map(|(&id, map)| {
            let filed = Filed {
                story: self.story[&id],
                name: map.name.clone(),
                map: map.now.map.clone(),
                used: map.used,
                born: self.born[&id].clone(),
            };
            (id, filed)
        });
        self.filed = filed.collect();
        self.last_filed = self.editor.last_map;
    }

    /// And that the project was opened again, with what was saved.
    fn open(&mut self) -> Vec<(MapId, Vec<Heard>)> {
        let filed = self.filed.iter();
        self.story = filed.clone().map(|(&id, map)| (id, map.story)).collect();
        self.born = filed
            .clone()
            .map(|(&id, map)| (id, map.born.clone()))
            .collect();
        let maps = filed.map(|(&id, map)| {
            let history = MapHistory::new(&map.name, map.map.clone(), map.used, true);
            (id, history)
        });
        let editor = &mut self.editor;
        editor.maps = maps.collect();
        editor.last_map = self.last_filed;
        editor.last_revision = 0;
        editor.maps_changed = false;
        (editor.clip, editor.asked) = (None, None);
        let first = *editor.maps.keys().next().unwrap();
        editor.opened(first);
        self.each("X")
    }

    fn reopen(&mut self, save: bool) {
        if save {
            self.editor.session.save().unwrap();
            self.save();
        }
        let folder = self.editor._folder.0.clone();
        self.editor.session = Session::open(&folder, None).unwrap();
        let next = |tie: &Self| -> BTreeMap<_, _> {
            let maps = tie.story.iter();
            maps.map(|(&id, &story)| (id, tie.stories[story].next))
                .collect()
        };
        let before = next(self);
        let heard = self.open();
        let name = ["Open again, not saved", "Open again"][usize::from(save)];
        for (id, heard) in heard {
            saw_all(&mut self.seen, name, &heard, ["back", "changed", "gone"]);
            let next = self.stories[self.story[&id]].next;
            // A number that nobody saved comes again. It's the only way.
            if before.get(&id).is_some_and(|before| before[0] > next[0]) {
                saw(&mut self.seen, format!("{name}: floor numbers free again"));
            }
        }
    }

    /// The question for a change of the open map, from what the reference draws.
    fn change(&mut self, name: String, command: &Command) {
        let here = self.editor.here();
        let before = here.now.map.clone();
        let mut last = here.used;
        let elsewhere = matches!(command, Command::WallHeight(id, _) if *id != self.editor.open);
        let drawn = (!elsewhere).then(|| self.editor.drawn(command)).flatten();
        let refused = drawn.is_none();
        let wants = drawn.map_or(Vec::new(), |(mut next, portals)| {
            // The next free numbers, by the reference's own count.
            let mut number = |kind: usize| {
                last[kind] += 1;
                last[kind]
            };
            for floor in next.floors.values_mut().filter(|floor| floor.0 == NEW) {
                floor.0 = number(0);
            }
            for side in next.sides.values_mut().filter(|side| side.0 == NEW) {
                side.0 = number(1);
            }
            for (from, to) in portals {
                let ends = (next.floors[&from].0, next.floors[&to].0);
                next.portals.insert(number(2), ends);
            }
            wants(&before, &next)
        });
        let story = &mut self.stories[self.story[&self.editor.open]];
        for (kind, after) in story.follows(&wants) {
            saw(
                &mut self.seen,
                format!("New after {after}: {}", KINDS[kind]),
            );
        }
        let heard = story.change(wants, false);
        if refused {
            saw(&mut self.seen, format!("{name}: refused"));
        } else {
            saw_all(&mut self.seen, &name, &heard, ["new", "changed", "gone"]);
        }
    }

    fn act(&mut self, step: Step, model: Option<&BTreeMap<&str, Said>>) {
        let Step::Do(command) = step else {
            let Step::Reopen { save } = step else {
                unreachable!()
            };
            let ran = catch_unwind(AssertUnwindSafe(|| self.reopen(save)));
            return self.after(ran);
        };
        let drag = self.editor.drag;
        match command {
            Command::Release => {
                if let Some(drag) = drag {
                    self.change(format!("{:?}", drag.brush), &command);
                }
            }
            Command::Confirm { cut } => {
                let name = if cut { "Cut" } else { "Delete" };
                self.change(name.into(), &command);
            }
            Command::Fill { .. }
            | Command::Paste(_)
            | Command::WallHeight(..)
            | Command::OuterWalls(_)
            | Command::Start(_)
            | Command::Facing(..)
            | Command::Smooth(..) => {
                let name = format!("{command:?}");
                let name = name.split(['(', ' ']).next().unwrap();
                self.change(name.into(), &command);
            }
            // During a drag they only end it.
            Command::Undo | Command::Redo if drag.is_none() => {
                let undo = matches!(command, Command::Undo);
                let here = self.editor.here();
                let some = !(if undo { &here.past } else { &here.future }).is_empty();
                self.stories[self.story[&self.editor.open]].travel(undo, some, &mut self.seen);
            }
            _ => {}
        }
        let ran = catch_unwind(AssertUnwindSafe(|| {
            self.editor.run(&command);
            match command {
                Command::Save => self.save(),
                Command::AddMap => {
                    let id = MapId(self.editor.last_map);
                    let empty = Authored {
                        outer_walls: true,
                        ..Authored::read(&Dungeon::default())
                    };
                    self.add_map(id, &empty, model);
                }
                Command::DeleteMap(id) if !self.editor.maps.contains_key(&id) => {
                    self.story.remove(&id);
                    self.born.remove(&id);
                }
                _ => {}
            }
        }));
        self.after(ran);
    }

    fn after(&mut self, ran: std::thread::Result<()>) {
        // The model first, so that the test shows whether it notices.
        self.compare();
        if let Err(panic) = ran {
            resume_unwind(panic);
        }
        self.editor.compare();
        for (id, map) in &self.editor.maps {
            let story = &self.stories[self.story[id]];
            let born = self.born.get_mut(id).unwrap();
            for (id, _) in records(&map.now.map) {
                // What wasn't there a step ago, and never before, was made by this step.
                born.entry(id).or_insert(story.asked.len());
            }
            story.marks(&map.now.map, born);
        }
    }

    /// Every map of the project is what the model says after its last step.
    fn compare(&mut self) {
        let maps = self.editor.session.project().maps();
        let there: Vec<_> = maps.keys().collect();
        assert_eq!(there, self.story.keys().collect::<Vec<_>>(), "maps");
        for (id, map) in maps {
            self.stories[self.story[id]].compare(map.dungeon());
        }
    }
}

/// Everything that has to come up in the editor, by what the model says of the open map. "Rest" is
/// what has no number.
const EVERY: &str = "
Floor: floor new | floor changed | side new | side changed | side gone | portal changed | rest changed | nothing | refused
Erase: floor gone | side new | side gone | portal gone | anchor gone | rest changed | nothing
Wall: side new | side changed | nothing
Door: side new | side changed | nothing
Opening: side new | side changed | nothing
Clear: side gone | nothing
Fill: floor new | floor gone | side new | side gone | portal gone | anchor gone | rest changed | refused
Paste: floor new | side new | portal new | rest changed | nothing | refused
Delete: floor gone | side new | side gone | portal gone | anchor gone | rest changed | refused
Cut: floor gone | side new | side gone | portal gone | anchor gone | rest changed | refused
WallHeight: rest changed | nothing | refused
OuterWalls: rest changed | nothing
Start: rest changed | nothing | refused
Facing: rest changed | nothing | refused
Smooth: rest changed | nothing | refused
Undo: floor back | side back | portal back | anchor back
Undo: floor changed | side changed | portal changed | rest changed
Undo: floor gone | side gone | portal gone | nothing | stops after 50 steps
Redo: floor back | side back | portal back
Redo: floor changed | side changed | portal changed | rest changed
Redo: floor gone | side gone | portal gone | nothing
Open again: nothing
Open again, not saved: floor back | side back | portal back | anchor back
Open again, not saved: floor changed | side changed | portal changed | rest changed
Open again, not saved: floor gone | side gone | portal gone | nothing | floor numbers free again
New after Undo: floor | side | portal
New after Redo: floor | side | portal
New after a removal: floor | side | portal
New after opening: floor | side | portal
";

/// Walls that come and go around one floor, more often than Undo goes back, and then all of it back
/// and again.
fn many_changes(map: &Authored) -> VecDeque<Step> {
    let floors = map.floors.keys();
    let mut floors = floors.filter(|&&at| EVERYWHERE.holds(at) && editable(at.2));
    let at = *floors.next().unwrap();
    let mut steps = VecDeque::from([Step::Do(Command::Cancel)]);
    for n in 0..60 {
        let press = Command::Press(Drag {
            brush: if n % 2 == 0 { Tool::Wall } else { Tool::Clear },
            area: Area {
                min: (at.0, at.1),
                max: (at.0, at.1),
            },
            level: at.2,
            finish: Finish::Step,
        });
        steps.extend([Step::Do(press), Step::Do(Command::Release)]);
    }
    steps.extend([Step::Do(Command::Undo); UNDO_LIMIT + 2]);
    steps.extend([Step::Do(Command::Redo); UNDO_LIMIT / 2]);
    steps
}

/// New floors, sides and portals right after the last ones went. Left to chance, some of it would
/// hardly come up.
fn once_more(open: MapId, random: &mut Random) -> VecDeque<Step> {
    let beside = (SPAN * (1 + random.below(2) as i32), 0);
    let copied = Picked {
        area: EVERYWHERE,
        levels: Some((0, 120)),
        floors: true,
        sides: true,
    };
    let there = Picked {
        area: Area {
            min: beside,
            max: (beside.0 + SPAN - 1, SPAN),
        },
        ..copied
    };
    let delete = [Command::Ask(there), Command::Confirm { cut: false }].map(Step::Do);
    let level = Command::Level(0);
    let paste = [level, Command::Copy(copied), Command::Paste(beside)].map(Step::Do);
    let (undo, redo) = (Step::Do(Command::Undo), Step::Do(Command::Redo));
    let mut steps = vec![Step::Do(Command::Cancel)];
    steps.extend(delete.iter().chain(&paste));
    match random.below(5) {
        0 => steps.push(undo),
        1 => steps.extend(delete),
        2 => steps.extend(delete.into_iter().chain([undo, redo])),
        kind => {
            steps.extend(if kind == 3 {
                vec![undo]
            } else {
                delete.to_vec()
            });
            steps.extend([Step::Reopen { save: true }, Step::Do(Command::Open(open))]);
        }
    }
    steps.extend(paste);
    steps.into()
}

fn play(seed: u64, model: Option<&BTreeMap<&str, Said>>) -> Tie {
    let mut random = Random(seed);
    let start = Context(seed, 0, "at the start");
    let mut tie = Tie::new(seed, &mut random, model);
    drop(start);
    let mut next = VecDeque::new();
    for at in 0..STEPS {
        if long(seed) && at == 20 {
            next = many_changes(tie.editor.map());
        }
        if next.is_empty() {
            next = if random.one_in(50) {
                once_more(tie.editor.open, &mut random)
            } else if random.one_in(25) {
                let save = random.one_in(2);
                [Step::Reopen { save }].into()
            } else {
                [Step::Do(tie.editor.next(&mut random))].into()
            };
        }
        let step = next.pop_front().unwrap();
        if matches!(step, Step::Do(Command::Confirm { .. })) && tie.editor.asked.is_none() {
            // There was nothing to delete, so there is no question.
            continue;
        }
        let written = format!("{step:?}");
        let _context = Context(seed, at, &written);
        tie.act(step, model);
    }
    tie
}

/// All histories on every core, and what came up.
fn on_every_core<T: Send>(
    seeds: std::ops::Range<u64>,
    play: impl Fn(u64) -> T + Sync,
) -> Vec<(u64, T)> {
    let next = AtomicU64::new(seeds.start);
    let some = || {
        let mut all = Vec::new();
        loop {
            let seed = next.fetch_add(1, Ordering::Relaxed);
            if !seeds.contains(&seed) {
                return all;
            }
            all.push((seed, play(seed)));
        }
    };
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let mut all: Vec<_> = std::thread::scope(|scope| {
        let threads: Vec<_> = (0..cores).map(|_| scope.spawn(some)).collect();
        let threads = threads.into_iter();
        threads
            .flat_map(|thread| thread.join().expect("see the panic above"))
            .collect()
    });
    all.sort_by_key(|&(seed, _)| seed);
    all
}

#[test]
fn numbers_in_the_editor_are_those_of_the_model() {
    let model = model();
    let mut seen = Seen::new();
    let mut stories = 0;
    for (_, tie) in on_every_core(EDITOR, |seed| play(seed, Some(&model))) {
        for story in &tie.stories {
            story.finished();
        }
        stories += tie.stories.len();
        for (what, times) in tie.seen {
            *seen.entry(what).or_default() += times;
        }
    }
    println!("{seen:#?}");
    let asked = model.keys().filter(|name| name.starts_with('e')).count();
    assert_eq!(stories, asked, "{OUT_OF_DATE}");
    all_came_up(&seen, EVERY);
}

/// Writes the questions for the Bend model; its answers are histories.txt.
#[test]
#[ignore = "only for making histories.txt again"]
fn write_numbers_for_the_bend_model() {
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/given-numbers.txt");
    let editor = on_every_core(EDITOR, |seed| play(seed, None));
    let editor = editor.iter().flat_map(|(_, tie)| &tie.stories);
    let editor: String = editor.map(Story::finished).collect();
    std::fs::write(path, editor + &requests::write()).unwrap();
    println!("{path}");
}
