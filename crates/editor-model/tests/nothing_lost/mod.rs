//! #161: the real editor against the model of NL1, "nothing gets lost".
//!
//! verification/nothing-lost-161 holds the model and its answers: what is on the map after each step
//! of generated histories. A real [`Session`] does the same steps here, on several maps at a time,
//! and after every step each map has to hold exactly what the model says, in any order: floors, sides
//! with their sort, portals, painted Steps and Ramps, the Start and its facing, older ramp requests,
//! anchors with their offset, Custom Surfaces, every setting and size, and the notes of another
//! version in the file. Projects are really saved, closed and opened in between.
//!
//! What a step asks for comes from the pointer, the brush and the selection, and from the map as the
//! model has it, before the [`Session`] hears of it: see [`Tie::request`]. Only which new thing of a
//! change gets which of its new numbers is up to the editor, and [`story::Names`] keeps that.
//!
//! The model has no heights that can't be edited, no height that doors don't fit under, no largest
//! fill, and no older ramp request in a copy. There the test says itself what has to happen.
//!
//! Left out of the histories: requests that no tool makes, such as taking one portal away or adding a
//! Custom Surface, a question before Delete or Cut that is answered late, renaming maps, Save As, files
//! made by hand, other programs, the end of the grid and of the numbers, and the editor's own buttons
//! and keys. verification/nothing-lost-161/README.md says how to make the answers again. This is
//! agreement on these histories, not a proof.
use super::given_numbers::on_every_core;
use super::*;
use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
use editor_model::EDITABLE_ELEVATIONS;
use pointer::Stroke;
use request::{copied, Request, TOO_LOW};
use seen::{every, Counts};
use std::collections::VecDeque;
use std::process;
use steps::{furnish, in_between, levels, many_changes};
use story::{model, read, Said, States, Steps, Story, Things};

mod pointer;
mod request;
mod seen;
mod steps;
mod story;

/// Histories, and what is on the map in them according to the model.
const MODEL: &str = include_str!("../../../../verification/nothing-lost-161/histories.txt");
const OUT_OF_DATE: &str = "histories.txt is out of date";

// The numbers where the game's rules meet the model's come from the game itself: 0.70, and 1.2.

/// How far a floor may be from the painted height to come along.
fn reach() -> i32 {
    DEFAULT_ORDINARY_STEP_TICKS as i32
}

/// The lowest and the highest elevation that the tools change.
fn ends() -> (i32, i32) {
    let ends = [EDITABLE_ELEVATIONS.start(), EDITABLE_ELEVATIONS.end()];
    let [low, high] = ends.map(|&level| i32::from(level) * 10);
    (low, high)
}

fn can_change(level: i32) -> bool {
    (ends().0..=ends().1).contains(&level)
}

/// What to do next in the editor.
#[derive(Clone, Debug)]
enum Do {
    Draw(Stroke),
    /// A stroke that is let go of again, by Escape, or by Undo or Redo with the button still down.
    LetGo(Stroke, char),
    Fill(Place, FillMode, Finish),
    Delete {
        picked: Picked,
        level: i32,
        cut: bool,
    },
    Copy(Picked, i32),
    Turn {
        mirror: bool,
    },
    Paste((i32, i32), i32),
    /// These three with a floor by its number in the model.
    Start(u64),
    Facing(u64, Side),
    Uphill(u64, i32, Finish),
    WallHeight(u32),
    AutoWall(bool),
    Undo,
    Redo,
    Open(MapId),
    AddMap,
    DeleteMap(MapId),
    Save,
    /// Close the project, with saving or without, and open it again.
    Reopen {
        save: bool,
    },
}

/// A [`Session`], and the model beside it.
struct Tie {
    session: Session,
    folder: TestDir,
    seed: u64,
    /// How many steps there were.
    steps: usize,
    stories: Vec<Story>,
    /// The story of each map that there is, and of each that the project file has.
    maps: BTreeMap<MapId, usize>,
    filed: BTreeMap<MapId, usize>,
    /// What the file has for each map of another version's notes.
    notes: BTreeMap<MapId, String>,
    states: States,
    open: MapId,
    /// And the lowest elevation in it, where it was copied.
    clip: Option<(Clip, i32)>,
    seen: Counts,
}

const PROJECT_FILE: &str = "project.json";

impl Tie {
    fn new(seed: u64, random: &mut Random, model: Option<&BTreeMap<&str, Said>>) -> Self {
        let mut project = super::seed(random, levels());
        for id in [1, 2, 3].map(MapId) {
            furnish(&mut project, id, random);
        }
        let folder = TestDir::new();
        project.save(&folder.0).unwrap();
        // Notes that this version doesn't know, for each map and for the project.
        let file = folder.0.join(PROJECT_FILE);
        let text = std::fs::read_to_string(&file).unwrap();
        let none = "\"metadata\": null";
        assert_eq!(text.matches(none).count(), 4);
        let text = (1..=4).fold(text, |text, n| {
            text.replacen(none, &format!("\"metadata\": \"note {n}\""), 1)
        });
        std::fs::write(&file, text).unwrap();
        let mut tie = Self {
            session: Session::open(&folder.0, None).unwrap(),
            folder,
            seed,
            steps: 0,
            stories: Vec::new(),
            maps: BTreeMap::new(),
            filed: BTreeMap::new(),
            notes: BTreeMap::new(),
            states: States::default(),
            open: MapId(1),
            clip: None,
            seen: Counts::new(),
        };
        // What the project had before any Session opened it.
        for (&id, map) in project.maps() {
            let notes = format!("\"note {}\"", id.0);
            tie.add_map(id, map.dungeon(), notes, model);
        }
        tie.filed = tie.maps.clone();
        tie.read_notes();
        tie.compare();
        tie
    }

    fn add_map(
        &mut self,
        id: MapId,
        map: &Dungeon,
        notes: String,
        model: Option<&BTreeMap<&str, Said>>,
    ) {
        let name = format!("h{}.{}", self.seed, self.stories.len() + 1);
        let things = read(map, &notes, &mut self.states);
        self.notes.insert(id, notes);
        self.maps.insert(id, self.stories.len());
        let story = Story::new(name, things, used(map), model);
        self.stories.push(story);
    }

    /// The file has them in the order of the maps, and those of the whole project last.
    fn read_notes(&mut self) {
        let text = std::fs::read_to_string(self.folder.0.join(PROJECT_FILE)).unwrap();
        let notes = text.lines().filter_map(|line| {
            let notes = line.trim().strip_prefix("\"metadata\": ")?;
            Some(notes.trim_end_matches(',').to_string())
        });
        let mut notes: Vec<_> = notes.collect();
        assert_eq!(notes.pop().unwrap(), "\"note 4\"", "the project's notes");
        let maps = self.session.project().maps();
        assert_eq!(notes.len(), maps.len(), "maps in the file");
        self.notes = maps.keys().copied().zip(notes).collect();
    }

    fn story(&self) -> &Story {
        &self.stories[self.maps[&self.open]]
    }

    fn brush(&mut self, stroke: &Stroke) {
        let session = &mut self.session;
        session.elevation = elevation(stroke.level);
        session.tool = stroke.tool;
        session.set_finish_only(stroke.finish_only);
        session.set_smooth_paint_default(stroke.finish == Finish::Ramp);
        (session.brush_shape, session.brush_size) = (stroke.shape, stroke.size);
        session.begin_stroke_with_axis(stroke.points[0], stroke.ctrl);
        for &point in &stroke.points[1..] {
            session.extend_stroke(point);
        }
    }

    /// The number in the game of a floor of the model, or one that no floor has.
    fn number(&self, floor: u64) -> NodeId {
        let mut names = self.story().names.iter();
        let name = names.find(|(&(letter, _), &name)| (letter, name) == ('F', floor));
        NodeId(name.map_or(floor, |(&(_, number), _)| number))
    }

    /// Do it in the editor: whether that changed the map, or why it was refused.
    fn run(&mut self, step: &Do, model: Option<&BTreeMap<&str, Said>>) -> Result<bool, String> {
        fn told<T, E: std::fmt::Debug>(said: Result<T, E>) -> Result<T, String> {
            said.map_err(|error| format!("{error:?}"))
        }
        match *step {
            Do::Draw(ref stroke) => {
                self.brush(stroke);
                told(self.session.finish_stroke())
            }
            Do::LetGo(ref stroke, how) => {
                self.brush(stroke);
                match how {
                    'U' => Ok(self.session.undo()),
                    'R' => Ok(self.session.redo()),
                    _ => {
                        self.session.cancel_stroke();
                        told(self.session.finish_stroke())
                    }
                }
            }
            Do::Fill(at, mode, finish) => {
                self.session.elevation = elevation(at.2);
                self.session.fill_mode = mode;
                self.session
                    .set_smooth_paint_default(finish == Finish::Ramp);
                told(self.session.fill(point((at.0, at.1))))
            }
            Do::Delete { picked, level, cut } => {
                self.session.elevation = elevation(level);
                let selection = picked.selection();
                let Some(removal) = self.session.removal(&selection) else {
                    return Ok(false);
                };
                if !cut {
                    return told(self.session.remove(&removal));
                }
                let said = told(self.session.cut(&selection, &removal));
                if said.is_ok() {
                    self.clip = self.story().request.copy.clone();
                }
                said
            }
            Do::Copy(picked, level) => {
                self.session.elevation = elevation(level);
                self.session.copy(&picked.selection());
                let map = self.story().map();
                self.clip = copied(&map, &map.found(picked, level)).or(self.clip.take());
                Ok(false)
            }
            Do::Turn { mirror } => {
                if mirror {
                    self.session.mirror_clipboard();
                } else {
                    self.session.rotate_clipboard();
                }
                let clip = self.clip.take();
                self.clip = clip.map(|(clip, low)| (clip.turned(mirror), low));
                Ok(false)
            }
            Do::Paste((x, z), level) => {
                self.session.elevation = elevation(level);
                told(self.session.paste((x.into(), z.into())))
            }
            Do::Start(floor) => told(self.session.set_start(self.number(floor))),
            Do::Facing(floor, facing) => {
                let floor = self.number(floor);
                told(self.session.set_start_facing(floor, facing))
            }
            Do::Uphill(floor, level, finish) => {
                self.session.elevation = elevation(level);
                let (floor, ramps) = (self.number(floor), finish == Finish::Ramp);
                told(self.session.set_smooth_uphill(floor, ramps))
            }
            Do::WallHeight(mm) => told(self.session.set_wall_height(self.open, mm)),
            Do::AutoWall(on) => told(self.session.set_exterior_walls(on)),
            Do::Undo => Ok(self.session.undo()),
            Do::Redo => Ok(self.session.redo()),
            Do::Open(map) => {
                assert!(self.session.open_map(map));
                self.open = map;
                Ok(false)
            }
            Do::AddMap => {
                let id = self.session.add_map("Added").unwrap();
                assert!(!self.maps.contains_key(&id), "{id:?} is there already");
                let auto_wall = [Edit::SetExteriorWalls(true)];
                let new = Dungeon::default().edited(&auto_wall).unwrap();
                self.add_map(id, &new, "null".into(), model);
                Ok(false)
            }
            Do::DeleteMap(id) => {
                let deleted = self.session.delete_map(id);
                assert_eq!(deleted, self.maps.len() > 1, "whether a map was deleted");
                if deleted {
                    self.maps.remove(&id);
                    self.notes.remove(&id);
                }
                if id == self.open {
                    self.open = *self.maps.keys().next().unwrap();
                }
                Ok(false)
            }
            Do::Save => {
                self.save();
                Ok(false)
            }
            Do::Reopen { save } => {
                if save {
                    self.save();
                }
                self.session = Session::open(&self.folder.0, None).unwrap();
                self.maps = self.filed.clone();
                let name = ["Open again, not saved", "Open again"][usize::from(save)];
                for story in self.maps.clone().into_values() {
                    let before = self.stories[story].things();
                    self.stories[story].step("X".into());
                    let after = self.stories[story].things();
                    self.look(name, None, &before, &after);
                }
                self.open = *self.maps.keys().next().unwrap();
                self.clip = None;
                self.read_notes();
                Ok(false)
            }
        }
    }

    fn save(&mut self) {
        for &story in self.maps.values() {
            self.stories[story].step("S".into());
        }
        self.filed = self.maps.clone();
        self.session.save().unwrap();
        self.read_notes();
    }

    fn act(&mut self, step: &Do, model: Option<&BTreeMap<&str, Said>>) {
        let written = format!("{step:?}");
        let _context = Context(self.seed, self.steps, &written);
        self.steps += 1;
        let before = self.story().things();
        let request = self.request(step);
        let here = self.maps[&self.open];
        let asked = match (&request, step) {
            (Ok(Some(request)), _) => {
                self.stories[here].ask(request.clone());
                true
            }
            (_, Do::Undo | Do::Redo) => {
                let word = if matches!(step, Do::Undo) { "U" } else { "D" };
                self.stories[here].step(word.into());
                true
            }
            _ => false,
        };
        let said = self.run(step, model);
        self.compare();
        let after = self.stories[here].things();
        let changed = said.clone().unwrap_or(false);
        let differs = asked && before != after;
        assert_eq!(changed, differs, "whether it changed: {said:?}");
        self.count(step, &request, &before, &after, said);
    }

    /// Every map of the project is what the model says after its last step.
    fn compare(&mut self) {
        let maps = self.session.project().maps();
        let there: Vec<_> = maps.keys().collect();
        assert_eq!(there, self.maps.keys().collect::<Vec<_>>(), "maps");
        assert_eq!(self.session.map_id(), self.open, "the open map");
        for (id, map) in maps {
            let game = read(map.dungeon(), &self.notes[id], &mut self.states);
            self.stories[self.maps[id]].compare(&game);
        }
    }
}

const HISTORIES: std::ops::Range<u64> = 101..117;
const STEPS: usize = 240;

fn play(seed: u64, model: Option<&BTreeMap<&str, Said>>) -> Tie {
    let mut random = Random(seed ^ 0x161);
    let start = Context(seed, 0, "at the start");
    let mut tie = Tie::new(seed, &mut random, model);
    drop(start);
    let mut next = VecDeque::new();
    for _ in 0..STEPS {
        if next.is_empty() {
            let scene = random.one_in(40);
            let steps = if scene { Tie::scene } else { Tie::next };
            next = steps(&tie, &mut random).into();
        }
        tie.act(&next.pop_front().unwrap(), model);
    }
    match seed - HISTORIES.start {
        0 => many_changes(&mut tie, model),
        1 => in_between(&mut tie, model),
        _ => {}
    }
    tie
}

#[test]
fn nothing_gets_lost_in_the_editor() {
    let model = model();
    let mut seen = Counts::new();
    let mut stories = 0;
    for (_, tie) in on_every_core(HISTORIES, |seed| play(seed, Some(&model))) {
        for story in &tie.stories {
            story.finished();
        }
        stories += tie.stories.len();
        for (what, times) in tie.seen {
            *seen.entry(what).or_default() += times;
        }
    }
    assert_eq!(stories, model.len(), "{OUT_OF_DATE}");
    println!("{seen:#?}");
    let mut never = every();
    never.retain(|what| !seen.contains_key(what));
    assert!(never.is_empty(), "never came up: {never:#?}");
}

/// The model has no height that can't be edited, so there these two cases are by hand: a floor above
/// the highest elevation that the tools change, and near enough to it that Floor would move it, by
/// itself and with another near one in its cell.
#[test]
fn a_floor_that_cant_be_edited_stays() {
    for (highest, up) in [(ends().1, 1), (ends().0, -1)] {
        let (above, below) = (highest + 5 * up, highest - 20 * up);
        // One new stroke at `level` after another, and the floors in the cell after each.
        let strokes = |floors: &[(u64, i32)], levels: [i32; 2]| {
            let paint = |&(id, level)| {
                let (x, z, level) = (0, 0, elevation(level));
                Edit::Paint(NodeId(id), Cell { x, z, level })
            };
            let floors: Vec<_> = floors.iter().map(paint).collect();
            let mut session = opened(&floors);
            levels.map(|level| {
                session.elevation = elevation(level);
                session.begin_stroke(point((0, 0)));
                let said = session.finish_stroke();
                let floors = Authored::read(session.map().dungeon()).floors;
                let floors = floors.iter().map(|(at, floor)| (floor.0, at.2));
                (said, floors.collect::<BTreeSet<_>>())
            })
        };
        let two = |other| BTreeSet::from([(1, above), (other, highest)]);
        let one = strokes(&[(1, above)], [highest, above]);
        assert_eq!(one, [(Ok(true), two(2)), (Ok(false), two(2))]);
        // The model refuses this: two floors are near.
        let near = strokes(&[(1, above), (2, below)], [highest, above]);
        assert_eq!(near, [(Ok(true), two(2)), (Ok(false), two(2))]);
    }
}

/// A project of one map with these floors, saved and opened.
fn opened(floors: &[Edit]) -> Session {
    let folder = TestDir::new();
    let map = Dungeon::default().edited(floors).unwrap();
    let mut project = Project::default();
    project.add_map("Floors".into(), map).unwrap();
    project.save(&folder.0).unwrap();
    Session::open(&folder.0, None).unwrap()
}

/// A file of the package.
fn text(name: &str) -> String {
    let folder = "../../verification/nothing-lost-161";
    std::fs::read_to_string(format!("{folder}/{name}")).unwrap()
}

/// The model has 0.70 and 50 as numbers of its own, and the page has these and 1.2 in its text. All of
/// them have to be the game's.
#[test]
fn the_games_numbers_are_those_of_the_model_and_the_page() {
    let folder = TestDir::new();
    let mut session = Session::create(&folder.0).unwrap();
    for n in 0..100 {
        session.set_exterior_walls(n % 2 == 1).unwrap();
    }
    let mut undos = 0;
    while session.undo() {
        undos += 1;
    }
    let (subject, laws) = (text("subject.bend"), text("statements.bend"));
    let page = text("laws/NL1.md");
    let reach = reach();
    for file in [&subject, &laws] {
        let there = file.matches(&format!("Nat.add({reach}n, ")).count();
        assert_eq!(
            (there, file.matches("Nat.add(").count()),
            (2, 2 + usize::from(file == &subject))
        );
    }
    assert!(subject.contains(&format!("def limit() -> Nat:\n  {undos}n\n")));
    assert!(laws.contains(&format!("up_to(here <> undos, {undos}n)")));
    assert!(page.contains(&format!("at most 0.{reach} away")));
    assert!(page.contains(&format!("up to {undos} changes back")));
    let (low, high) = ends();
    let [low, high] = [-low, high].map(|end| f64::from(end) / 100.0);
    let ends = format!("at heights from −{low} to {high}");
    assert!(page.contains(&ends), "{ends}");
}

/// The model takes a Fill of any size, so the game's limit is by hand too: a room of 1,000 by 1,000
/// cells, and one with one cell more. One of the floors around them has the last number that there is.
/// So the smaller room is refused for that, and no million floors have to be added.
#[test]
fn a_fill_adds_at_most_a_million_floors() {
    let paint = |id, x, z| {
        let level = elevation(0);
        Edit::Paint(NodeId(id), Cell { x, z, level })
    };
    let ends = |at| at == 0 || at == 1_001;
    let around = (0..=1_001).flat_map(|x| (0..=1_001).map(move |z| (x, z)));
    let around = around.filter(|&(x, z)| ends(x) || ends(z));
    let mut most: Vec<_> = (1..)
        .zip(around)
        .map(|(id, (x, z))| paint(id, x, z))
        .collect();
    most.push(paint(u64::MAX, 1, 1_002));
    let mut too_many = most.clone();
    too_many.retain(|edit| !matches!(edit, Edit::Paint(_, Cell { x: 1, z: 1_001, .. })));
    let [most, too_many] = [most, too_many].map(|floors| {
        let mut session = opened(&floors);
        session.fill(point((1, 1))).unwrap_err().to_string()
    });
    let refused = "add more than 1,000,000 floors";
    assert!(most.contains("no free IDs left"), "{most}");
    assert!(too_many.contains(refused), "{too_many}");
    assert!(text("laws/NL1.md").contains(refused));
}

/// Writes the questions for the Bend model; its answers are histories.txt.
#[test]
#[ignore = "only for making histories.txt again"]
fn write_histories_for_nothing_lost() {
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/nothing-lost.txt");
    let all = on_every_core(HISTORIES, |seed| play(seed, None));
    let all = all.iter().flat_map(|(_, tie)| &tie.stories);
    std::fs::write(path, all.map(Story::finished).collect::<String>()).unwrap();
    println!("{path}");
}
