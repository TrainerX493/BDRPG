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
//! change gets which of its new numbers is up to the editor, and [`Names`] keeps that.
//!
//! The model has no heights that can't be edited, no height that doors don't fit under, and no older
//! ramp request in a copy. There the test says itself what has to happen.
//!
//! Left out: what verification/nothing-lost-161/README.md lists, with how to make the answers again.
//! This is agreement on these histories, not a proof.
use super::given_numbers::on_every_core;
use super::*;
use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
use editor_model::EDITABLE_ELEVATIONS;
use pointer::Stroke;
use std::collections::VecDeque;
use std::process;

mod pointer;

/// Histories, and what is on the map in them according to the model.
const MODEL: &str = include_str!("../../../../verification/nothing-lost-161/histories.txt");
const OUT_OF_DATE: &str = "histories.txt is out of date";

/// The model counts cells and heights from 0. This much is added.
const CELLS: i32 = 20;
const HEIGHTS: i32 = 200;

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

/// Where the floors of a new project are. From 0 up to the third is just near enough, and to the
/// fourth just too far. The last two can't be edited. They are so far off that no stroke is near
/// one: the model would move them, and [`a_floor_that_cant_be_edited_stays`] has that case.
fn levels() -> [i32; 6] {
    let (low, high) = ends();
    let beyond = reach() + 1;
    [0, 5, reach(), beyond, high + beyond, low - beyond]
}

/// Where the tools are used.
fn brushes() -> [i32; 12] {
    let [zero, some, near, far, above, _] = levels();
    let (low, high) = ends();
    [
        zero, zero, zero, some, some, near, near, far, far, high, low, above,
    ]
}

/// A letter as in answers.bend, and the numbers that say which one it is.
type Key = (char, Vec<u64>);
/// With the numbers that say what it is.
type Things = BTreeMap<Key, Vec<u64>>;

/// Kinds of `H`, what hangs on a floor.
const ANCHOR: u64 = 1;
const OLDER_REQUEST: u64 = 2;
/// Kinds of `A`, what doesn't.
const SURFACE: u64 = 1;
const SURFACE_ANCHOR: u64 = 2;
const SIZE: u64 = 3;
const AUTO_WALL: u64 = 4;
const SUBDIVISIONS: u64 = 5;
const NOTES: u64 = 6;

/// `F1.20.20.200` or, without what it is, `F1`.
fn thing(word: &str) -> (Key, Vec<u64>) {
    let letter = word.chars().next().unwrap();
    let numbers = word[1..].split('.').filter(|number| !number.is_empty());
    let mut numbers: Vec<_> = numbers.map(|number| number.parse().unwrap()).collect();
    let which = match letter {
        'F' | 'S' | 'P' => 1,
        'J' | 'A' => 2,
        'H' => 3,
        'B' => 0,
        _ => panic!("{word}"),
    };
    let what = numbers.split_off(which);
    if letter == 'J' {
        numbers.sort_unstable();
    }
    ((letter, numbers), what)
}

fn written(((letter, which), what): (&Key, &Vec<u64>)) -> String {
    format!("{letter}{}", dots(&[&which[..], what].concat()))
}

fn dots(numbers: &[u64]) -> String {
    let numbers: Vec<_> = numbers.iter().map(u64::to_string).collect();
    numbers.join(".")
}

fn counted(along: i32, from: i32) -> u64 {
    u64::try_from(along + from).expect("too far out for this test")
}

fn at((x, z, level): Place) -> [u64; 3] {
    [counted(x, CELLS), counted(z, CELLS), counted(level, HEIGHTS)]
}

fn on(line: Line) -> [u64; 4] {
    let [x, z, height] = at((line.x, line.z, line.level));
    [x, z, height, u64::from(line.west)]
}

fn place(numbers: &[u64]) -> Place {
    let [x, z, height] = [0, 1, 2].map(|n| numbers[n] as i32);
    (x - CELLS, z - CELLS, height - HEIGHTS)
}

fn line(numbers: &[u64]) -> Line {
    let (x, z, level) = place(numbers);
    let west = numbers[3] == 1;
    Line { x, z, level, west }
}

const SORTS: [Kind; 3] = [Kind::Wall, Kind::Door, Kind::Opening];

/// Where this is in a list.
fn index<T: PartialEq>(all: &[T], one: T) -> u64 {
    all.iter().position(|other| *other == one).unwrap() as u64
}

/// The model only asks whether two states are the same. So each one that comes up gets a number.
#[derive(Default)]
struct States(Vec<String>);

impl States {
    fn number(&mut self, state: String) -> u64 {
        let there = self.0.iter().position(|other| *other == state);
        let there = there.unwrap_or_else(|| {
            self.0.push(state);
            self.0.len() - 1
        });
        there as u64
    }
}

/// Everything on a map, in the game's numbers. `notes` is what the file had for it.
fn read(map: &Dungeon, notes: &str, states: &mut States) -> Things {
    let mut all = Vec::new();
    let mut add = |letter: char, which: &[u64], what: &[u64]| {
        all.push(((letter, which.to_vec()), what.to_vec()));
    };
    for (id, &cell) in map.floors().iter() {
        let level = cell.level.tenths();
        add('F', &[id.0], &at((cell.x, cell.z, level)));
        assert_eq!(map.at(cell), Some(*id), "the floor of this cell");
    }
    for (edge, side) in map.boundaries().iter() {
        let ends = edge.endpoints().map(|[x, z]| (x as i32, z as i32));
        let line = Line::between(ends, edge.level().tenths());
        let sort = match side.kind {
            BoundaryKind::Wall => Kind::Wall,
            BoundaryKind::Door => Kind::Door,
            BoundaryKind::Opening => Kind::Opening,
        };
        let sort = index(&SORTS, sort);
        add('S', &[side.id.0], &[&on(line)[..], &[sort]].concat());
    }
    for (id, portal) in map.transitions() {
        assert_eq!((portal.id, portal.kind), (*id, TransitionKind::Portal));
        add('P', &[id.0], &[portal.from.0, portal.to.0]);
    }
    for (one, other, finish) in map.finishes() {
        add('J', &[one.0, other.0], &[index(&FINISHES, finish)]);
    }
    if let Some(floor) = map.start() {
        let facing = index(&Side::ALL, map.start_facing().unwrap());
        add('B', &[], &[floor.0, facing]);
    }
    for floor in map.smooth_uphill_tiles() {
        add('H', &[OLDER_REQUEST, 0, floor.0], &[0]);
    }
    let layout = map.layout().records();
    for (id, anchor) in layout.anchors {
        match anchor.owner {
            SurfaceRef::Floor(floor) => {
                let state = states.number(format!("offset {:?}", anchor.offset));
                add('H', &[ANCHOR, id.0, floor.0], &[state]);
            }
            SurfaceRef::Custom(_) => {
                let state = states.number(format!("{anchor:?}"));
                add('A', &[SURFACE_ANCHOR, id.0], &[state]);
            }
        }
    }
    for (id, surface) in layout.surfaces {
        let state = states.number(format!("{surface:?}"));
        add('A', &[SURFACE, id.0], &[state]);
    }
    for (n, size) in (0..).zip(sizes(map.dimensions())) {
        add('A', &[SIZE, n], &[states.number(size.to_string())]);
    }
    let settings = [
        (AUTO_WALL, map.exterior_walls().to_string()),
        (SUBDIVISIONS, layout.subdivisions.to_string()),
        (NOTES, notes.to_string()),
    ];
    for (kind, state) in settings {
        add('A', &[kind, 0], &[states.number(state)]);
    }
    let count = all.len();
    let things: Things = all.into_iter().collect();
    assert_eq!(things.len(), count, "something is there twice");
    things
}

/// All of them, the wall height first.
fn sizes(all: Dimensions) -> [u32; 10] {
    let Dimensions {
        cell_mm,
        wall_height_mm,
        wall_thickness_mm,
        elevation_mm,
        door_width_mm,
        door_height_mm,
        step_mm,
        eye_mm,
        body_height_mm,
        body_width_mm,
    } = all;
    [
        wall_height_mm,
        cell_mm,
        wall_thickness_mm,
        elevation_mm,
        door_width_mm,
        door_height_mm,
        step_mm,
        eye_mm,
        body_height_mm,
        body_width_mm,
    ]
}

/// The number in the model of each floor, side and portal that the game ever had. It's the same one,
/// but that the new things of one change can have theirs in another order.
type Names = BTreeMap<(char, u64), u64>;

/// What the user asks for with a tool, worked out before the game hears of it.
#[derive(Clone, Debug, Default)]
struct Request {
    /// As the model reads it.
    word: String,
    /// What was picked, to erase it or to draw there.
    floors: BTreeSet<Place>,
    sides: BTreeSet<Line>,
    /// Floors that this can add, in the order in which the model numbers them, and those of a copy with
    /// an older ramp request.
    places: Vec<Place>,
    uphill: BTreeSet<Place>,
    /// What a cut copies.
    copy: Option<(Clip, i32)>,
}

impl Request {
    /// The letter of the step, what is for all of it, and each part of it.
    fn step<N: AsRef<[u64]>>(letter: char, all: &[u64], parts: impl Iterator<Item = N>) -> Self {
        let mut word = String::from(letter);
        let parts = parts.map(|part| dots(part.as_ref()));
        for part in (!all.is_empty()).then(|| dots(all)).into_iter().chain(parts) {
            word += ",";
            word += &part;
        }
        Self {
            word,
            ..Self::default()
        }
    }

    fn erase(floors: BTreeSet<Place>, sides: BTreeSet<Line>) -> Self {
        let parts = floors.iter().map(|&place| at(place).to_vec());
        let parts = parts.chain(sides.iter().map(|&line| on(line).to_vec()));
        Self {
            floors: floors.clone(),
            sides: sides.clone(),
            ..Self::step('E', &[], parts)
        }
    }

    /// `moves` for the Floor brush. A fill leaves the floors that are there alone.
    fn floors(places: Vec<Place>, level: i32, finish: Finish, moves: bool) -> Self {
        let all = [
            counted(level, HEIGHTS),
            index(&FINISHES, finish),
            u64::from(moves),
        ];
        let cells = places.iter().map(|&place| [at(place)[0], at(place)[1]]);
        Self {
            floors: places.iter().copied().collect(),
            ..Self::step('P', &all, cells).adding(places)
        }
    }

    fn adding(self, places: Vec<Place>) -> Self {
        Self { places, ..self }
    }

    /// The Steps or Ramps of these pairs of floors.
    fn connect(pairs: BTreeSet<[u64; 2]>, finish: Finish) -> Self {
        Self::step('J', &[index(&FINISHES, finish)], pairs.into_iter())
    }

    fn set(kind: u64, number: u64, state: u64) -> Self {
        Self::step('T', &[kind, number, state], std::iter::empty::<[u64; 0]>())
    }
}

#[derive(Clone, Copy)]
struct Said {
    question: &'static str,
    answer: &'static str,
}

/// One map from its first step on. The model is asked about each map alone.
struct Story {
    name: String,
    asked: Vec<String>,
    /// The same steps in [`MODEL`], and what the model says to each. None makes a new list.
    said: Option<(Vec<&'static str>, Vec<&'static str>)>,
    /// The map by the model, in its numbers.
    now: Things,
    names: Names,
    /// Pasted floors with an older ramp request. In the model a paste gives none.
    uphill: BTreeSet<u64>,
    saved: (Names, BTreeSet<u64>),
    /// The last one.
    request: Request,
    /// How many Undos in a row there were, each with something to undo.
    undone: usize,
}

impl Story {
    /// `map` is what the project file has, and `last` the highest numbers that it says were used.
    fn new(
        name: String,
        map: Things,
        last: Used,
        model: Option<&BTreeMap<&str, Said>>,
    ) -> Self {
        let said = model.map(|model| {
            let said = model.get(name.as_str()).expect(OUT_OF_DATE);
            let words = |text: &'static str| text.split(' ').collect();
            (words(said.question), words(said.answer))
        });
        let names = map.keys().filter(|(letter, _)| "FSP".contains(*letter));
        let names: Names = names.map(|(kind, id)| ((*kind, id[0]), id[0])).collect();
        let mut story = Self {
            name,
            asked: Vec::new(),
            said,
            now: Things::new(),
            saved: (names.clone(), BTreeSet::new()),
            names,
            uphill: BTreeSet::new(),
            request: Request::default(),
            undone: 0,
        };
        for (letter, last) in ['F', 'S', 'P'].into_iter().zip(last) {
            assert_eq!(story.last(letter), last, "the last number is on the map");
        }
        let mut word = format!("M,N{}", dots(&last));
        for one in &map {
            word += &format!(",{}", written(one));
        }
        story.step(word);
        if story.said.is_none() {
            story.now = map;
        }
        story
    }

    /// The highest number that a kind ever had.
    fn last(&self, letter: char) -> u64 {
        let all = self.names.range((letter, 0)..=(letter, u64::MAX));
        all.map(|(_, &number)| number).max().unwrap_or(0)
    }

    /// Ask for this step, and take over what the model says.
    fn step(&mut self, word: String) {
        if let Some((question, answer)) = &self.said {
            let at = self.asked.len();
            assert_eq!(question.get(at), Some(&word.as_str()), "{OUT_OF_DATE}");
            let mut count = self.now.len();
            for item in answer[at].split(',') {
                let (sign, item) = item.split_at(1);
                match sign {
                    "+" => {
                        let (which, what) = thing(item);
                        self.now.insert(which, what);
                    }
                    "-" => assert!(self.now.remove(&thing(item).0).is_some(), "{item}"),
                    "#" => count = item.parse().unwrap(),
                    // The project was in order when it was opened: the third law.
                    "!" => panic!("the map isn't in order, says the model"),
                    "." => {}
                    _ => panic!("{sign}{item}"),
                }
            }
            assert_eq!(self.now.len(), count, "the model has something twice");
        }
        match word.as_str() {
            "S" => self.saved = (self.names.clone(), self.uphill.clone()),
            "X" => (self.names, self.uphill) = self.saved.clone(),
            _ => {}
        }
        self.request = Request::default();
        self.asked.push(word);
    }

    fn ask(&mut self, request: Request) {
        self.step(request.word.clone());
        self.request = request;
    }

    /// What has to be on the map: what the model has, and the older ramp requests of pasted floors.
    fn things(&self) -> Things {
        let mut things = self.now.clone();
        for &floor in &self.uphill {
            if things.contains_key(&('F', vec![floor])) {
                things.insert(('H', vec![OLDER_REQUEST, 0, floor]), vec![0]);
            }
        }
        things
    }

    /// The same in the form that the reference uses, for what it says of fills, selections, copies and
    /// connections. The numbers are those of the model.
    fn map(&self) -> Authored {
        let mut map = Authored::read(&Dungeon::default());
        let mut places = BTreeMap::new();
        for ((letter, which), what) in self.things() {
            match letter {
                'F' => {
                    places.insert(which[0], place(&what));
                    map.floors.insert(place(&what), (which[0], false));
                }
                'H' if which[0] == OLDER_REQUEST => {
                    map.floors.get_mut(&places[&which[2]]).unwrap().1 = true;
                }
                'S' => {
                    let sort = SORTS[what[4] as usize];
                    map.sides.insert(line(&what), (which[0], sort));
                }
                'P' => {
                    map.portals.insert(which[0], (what[0], what[1]));
                }
                'J' => {
                    let pair = pair(places[&which[0]], places[&which[1]]);
                    map.finishes.insert(pair, FINISHES[what[0] as usize]);
                }
                'B' => map.start = Some((what[0], Side::ALL[what[1] as usize])),
                _ => {}
            }
        }
        map
    }

    /// The number in the model, or a very high one for what has none.
    fn name(&self, letter: char, number: u64) -> u64 {
        let known = self.names.get(&(letter, number));
        known.copied().unwrap_or(1_000_000 + number)
    }

    /// A thing of the game in the numbers of the model.
    fn named(&self, ((letter, which), what): (&Key, &Vec<u64>)) -> (Key, Vec<u64>) {
        let (mut which, mut what) = (which.clone(), what.clone());
        match letter {
            'F' | 'S' => which[0] = self.name(*letter, which[0]),
            'P' => {
                which[0] = self.name('P', which[0]);
                what = what.iter().map(|&floor| self.name('F', floor)).collect();
            }
            'J' => {
                which = which.iter().map(|&floor| self.name('F', floor)).collect();
                which.sort_unstable();
            }
            'B' => what[0] = self.name('F', what[0]),
            'H' => which[2] = self.name('F', which[2]),
            _ => {}
        }
        ((*letter, which), what)
    }

    /// The numbers that the game gave to the new things of the last change. They have to be the ones
    /// that the model gave, each for the same place, side, or pair of floors, in any order.
    fn learn(&mut self, game: &Things) {
        for letter in ['F', 'S', 'P'] {
            let last = self.last(letter);
            let new = |which: &[u64]| !self.names.contains_key(&(letter, which[0]));
            let all = game.iter().filter(|((kind, _), _)| *kind == letter);
            let new = all.filter(|((_, which), _)| new(which));
            let new = new.map(|one| (one.0 .1[0], self.named(one).1));
            let mut new: Vec<(u64, Vec<u64>)> = new.collect();
            // Those of the model. Without its answers, floors have the order in which it would add them.
            // No question names a side or a portal.
            let known = |((kind, which), _): &(&Key, &Vec<u64>)| *kind == letter && which[0] > last;
            let known = self.now.iter().filter(known);
            let mut known: Vec<_> = known
                .map(|((_, which), what)| (which[0], what.clone()))
                .collect();
            if self.said.is_none() {
                if letter == 'F' {
                    let places = &self.request.places;
                    new.sort_by_key(|(_, what)| places.iter().position(|&one| one == place(what)));
                }
                let numbers = last + 1..;
                known = numbers.zip(new.iter().map(|new| new.1.clone())).collect();
            }
            let numbers = |all: &[(u64, Vec<u64>)]| -> BTreeSet<_> {
                all.iter().map(|&(number, _)| number).collect()
            };
            let (theirs, ours) = (numbers(&new), numbers(&known));
            assert_eq!(theirs, ours, "new {letter} in the game, and by the model");
            for (number, what) in new {
                // The sort of a side is compared later, with everything else.
                let same = |other: &Vec<u64>| match letter {
                    'S' => other[..4] == what[..4],
                    _ => *other == what,
                };
                let Some(at) = known.iter().position(|(_, other)| same(other)) else {
                    panic!("{letter}{number} is {what:?}, which is nothing new by the model");
                };
                let name = known.swap_remove(at).0;
                self.names.insert((letter, number), name);
                if letter == 'F' && self.request.uphill.contains(&place(&what)) {
                    self.uphill.insert(name);
                }
            }
        }
    }

    /// The map of the game after the last step: what the model has, and nothing else.
    fn compare(&mut self, game: &Things) {
        self.learn(game);
        let game: Things = game.iter().map(|one| self.named(one)).collect();
        if self.said.is_none() {
            let ours = |(letter, which): &Key| {
                *letter == 'H' && which[0] == OLDER_REQUEST && self.uphill.contains(&which[2])
            };
            self.now = game.into_iter().filter(|one| !ours(&one.0)).collect();
            return;
        }
        let model = self.things();
        for one in &model {
            let name = written((one.0, &Vec::new()));
            let what = kind(one);
            match game.get(one.0) {
                None => panic!("the {what} {name} is gone, and there by the model"),
                Some(is) => assert!(
                    is == one.1,
                    "the {what} {name} is {is:?}, and {:?} by the model",
                    one.1
                ),
            }
        }
        for one in &game {
            let (what, name) = (kind(one), written(one));
            let there = model.contains_key(one.0);
            assert!(there, "the {what} {name} is there, and not by the model");
        }
    }

    fn finished(&self) -> String {
        if let Some((question, _)) = &self.said {
            assert_eq!(question.len(), self.asked.len(), "{OUT_OF_DATE}");
        }
        format!("{} {}\n", self.name, self.asked.join(" "))
    }
}

/// For messages, and for the list of what has to come up.
fn kind(((letter, which), what): (&Key, &Vec<u64>)) -> &'static str {
    match (letter, which.first()) {
        ('F', _) => "floor",
        ('S', _) => ["wall", "door", "opening"][what[4] as usize],
        ('P', _) => "portal",
        ('J', _) => "finish",
        ('B', _) => "Start",
        ('H', Some(&ANCHOR)) => "anchor",
        ('H', _) => "older request",
        ('A', Some(&SURFACE)) => "Custom Surface",
        ('A', Some(&SURFACE_ANCHOR)) => "Surface's anchor",
        _ => "setting",
    }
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

/// Too low for the doors, which are 2.2 m and need a lintel.
const TOO_LOW: u32 = 2_000;

/// How often things came up.
type Counts = BTreeMap<String, usize>;

/// A [`Session`], and the model beside it.
struct Tie {
    session: Session,
    folder: TestDir,
    history: String,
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
    fn new(seed_: u64, random: &mut Random, model: Option<&BTreeMap<&str, Said>>) -> Self {
        let mut project = seed(random, levels());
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
            history: format!("h{seed_}"),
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
        let name = format!("{}.{}", self.history, self.stories.len() + 1);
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

    /// What the user asks for: the step for the model, if it is one. Or why the game has to refuse it,
    /// where the model has no such rule. Everything here is from the pointer, the brush, the
    /// selection, and the map as the model has it.
    fn request(&mut self, step: &Do) -> Result<Option<Request>, &'static str> {
        const LOCKED: &str = "a height that can't be edited";
        let map = self.story().map();
        let request = match *step {
            Do::Draw(ref stroke) => {
                if !can_change(stroke.level) {
                    return Err(LOCKED);
                }
                let (level, sides) = (stroke.level, || stroke.lines());
                let places = || stroke.cells().into_iter().map(|(x, z)| (x, z, level));
                match stroke.tool {
                    Tool::Floor if stroke.finish_only => {
                        Request::connect(across(&map, &sides()), stroke.finish)
                    }
                    Tool::Floor => {
                        Request::floors(places().collect(), level, stroke.finish, true)
                    }
                    Tool::Erase => Request::erase(places().collect(), BTreeSet::new()),
                    Tool::Clear => Request::erase(BTreeSet::new(), sides()),
                    tool => {
                        let sort = match tool {
                            Tool::Wall => Kind::Wall,
                            Tool::Door => Kind::Door,
                            _ => Kind::Opening,
                        };
                        let all = [index(&SORTS, sort)];
                        Request {
                            sides: sides(),
                            ..Request::step('W', &all, sides().into_iter().map(on))
                        }
                    }
                }
            }
            Do::Fill(seed, mode, finish) => {
                if !can_change(seed.2) {
                    return Err(LOCKED);
                }
                let mut filled = map.clone();
                filled
                    .fill(seed, mode, finish)
                    .ok_or("no pocket, but the outside")?;
                let only = |some: &Authored, other: &Authored| -> Vec<Place> {
                    let some = some.floors.keys().copied();
                    some.filter(|at| !other.floors.contains_key(at)).collect()
                };
                let gone = only(&map, &filled);
                if gone.is_empty() {
                    Request::floors(only(&filled, &map), seed.2, finish, false)
                } else {
                    Request::erase(gone.into_iter().collect(), BTreeSet::new())
                }
            }
            Do::Delete { picked, level, cut } => {
                let found = map.found(picked, level);
                let mut heights = found.floors.iter().map(|at| at.2);
                let mut sides = found.sides.iter().map(|line| line.level);
                if !heights.all(can_change) || !sides.all(can_change) {
                    return Err(LOCKED);
                }
                if found.is_empty() {
                    return Ok(None);
                }
                Request {
                    copy: cut.then(|| copied(&map, &found)).flatten(),
                    ..Request::erase(found.floors, found.sides)
                }
            }
            Do::Paste((x, z), level) => {
                let (clip, _) = self.clip.as_ref().ok_or("nothing copied")?;
                let to = |at: Place| (x + at.0, z + at.1, level + at.2);
                let side = |side: &(Line, Kind)| {
                    let (x, z, level) = to((side.0.x, side.0.z, side.0.level));
                    let west = side.0.west;
                    (Line { x, z, level, west }, index(&SORTS, side.1))
                };
                let floors: Vec<_> = clip.floors.iter().map(|floor| to(floor.0)).collect();
                let sides: Vec<_> = clip.sides.iter().map(side).collect();
                let mut heights = floors.iter().map(|at| at.2);
                if !heights.all(can_change) || !sides.iter().all(|side| can_change(side.0.level)) {
                    return Err(LOCKED);
                }
                let way = |from, to_| [at(to(from)), at(to(to_))].concat();
                let portals = clip.portals.iter().map(|&(from, to)| way(from, to));
                let finishes = clip.finishes.iter();
                let finishes = finishes
                    .map(|&(from, to, f)| [way(from, to), vec![index(&FINISHES, f)]].concat());
                let parts = floors.iter().map(|&place| at(place).to_vec());
                let parts = parts.chain(sides.iter().map(|side| [&on(side.0)[..], &[side.1]].concat()));
                let step = Request::step('C', &[], parts.chain(finishes).chain(portals));
                let uphill = clip.floors.iter().filter(|(_, older)| *older);
                Request {
                    uphill: uphill.map(|floor| to(floor.0)).collect(),
                    ..step.adding(floors)
                }
            }
            Do::Start(floor) => Request::step('B', &[floor], std::iter::empty::<[u64; 0]>()),
            Do::Facing(floor, facing) => {
                map.start
                    .filter(|start| start.0 == floor)
                    .ok_or("not the Start")?;
                let facing = [index(&Side::ALL, facing)];
                Request::step('F', &facing, std::iter::empty::<[u64; 0]>())
            }
            Do::Uphill(floor, level, finish) => {
                let place = map.place(floor);
                if !can_change(level) || place.is_some_and(|at| !can_change(at.2)) {
                    return Err(LOCKED);
                }
                let up = place.into_iter().flat_map(|at| {
                    let up = map.neighbors(at).filter(move |to| to.2 > at.2);
                    up.map(|to| [floor, map.floors[&to].0])
                });
                Request::connect(up.collect(), finish)
            }
            Do::WallHeight(TOO_LOW) => return Err("too low for the doors"),
            Do::WallHeight(mm) => Request::set(SIZE, 0, self.states.number(mm.to_string())),
            Do::AutoWall(on) => Request::set(AUTO_WALL, 0, self.states.number(on.to_string())),
            _ => return Ok(None),
        };
        Ok(Some(request))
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
        let start = |tie: &Self, floor| tie.number(floor);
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
            Do::Start(floor) => told(self.session.set_start(start(self, floor))),
            Do::Facing(floor, facing) => {
                let floor = start(self, floor);
                told(self.session.set_start_facing(floor, facing))
            }
            Do::Uphill(floor, level, finish) => {
                self.session.elevation = elevation(level);
                let floor = start(self, floor);
                told(self.session.set_smooth_uphill(floor, finish == Finish::Ramp))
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

    fn saw(&mut self, what: String) {
        *self.seen.entry(what).or_default() += 1;
    }

    /// What came up, for the list of what has to.
    fn count(
        &mut self,
        step: &Do,
        request: &Result<Option<Request>, &'static str>,
        before: &Things,
        after: &Things,
        said: Result<bool, String>,
    ) {
        let differs = before != after;
        let undone = self.stories[self.maps[&self.open]].undone;
        let name = match step {
            Do::Draw(stroke) => stroke.name(),
            Do::Delete { cut: true, .. } => "Cut".into(),
            Do::Uphill(..) => "Smooth uphill".into(),
            Do::Undo if differs => {
                if undone + 1 == UNDO_LIMIT {
                    self.saw("Undo: the 50th in a row".into());
                }
                self.story_mut().undone += 1;
                "Undo".into()
            }
            Do::Undo if undone == UNDO_LIMIT => "Undo, the 51st".into(),
            _ => {
                let written = format!("{step:?}");
                written.split(['(', ' ']).next().unwrap().into()
            }
        };
        if !matches!(step, Do::Undo) {
            self.story_mut().undone = 0;
        }
        match request {
            Err(why) => self.saw(format!("{name}: refused, {why}")),
            Ok(None) if !matches!(step, Do::Undo | Do::Redo) => {
                self.saw(format!("{name}: nothing asked"));
            }
            Ok(request) => {
                if let Err(why) = said {
                    // `Edit(EdgeOccupied(Edge {`
                    let mut why = why.split(['(', ' ']);
                    let why = why.find(|why| !["Edit", "Blocked"].contains(why)).unwrap();
                    return self.saw(format!("{name}: refused, {why}"));
                }
                let request = request.as_ref();
                if let (Do::Draw(stroke), Some(request)) = (step, request) {
                    if differs {
                        self.saw(format!("{name}: with {}", stroke.brush()));
                    }
                    if stroke.tool == Tool::Floor && !stroke.finish_only {
                        self.near(stroke.level, request, before, after);
                    }
                }
                let copy = self.clip.as_ref().filter(|_| matches!(step, Do::Paste(..)));
                if let Some((clip, _)) = copy {
                    let far = clip.portals.iter().any(|(from, to)| from != to);
                    if clip.turned && far && differs {
                        self.saw("Paste: a turned copy with a portal".into());
                    }
                    let lines = request.unwrap().word.split(',').skip(1);
                    let sides = lines.filter(|part| part.split('.').count() == 5).count();
                    let new = after.keys().filter(|which| which.0 == 'S');
                    let new = new.filter(|which| !before.contains_key(which)).count();
                    if new < sides {
                        self.saw("Paste: a side that is there already stays".into());
                    }
                }
                self.look(&name, request, before, after);
            }
        }
    }

    fn story_mut(&mut self) -> &mut Story {
        &mut self.stories[self.maps[&self.open]]
    }

    /// The floors in the painted cells that are right at the limit of what comes along.
    fn near(&mut self, level: i32, request: &Request, before: &Things, after: &Things) {
        for (which, what) in before.iter().filter(|(which, _)| which.0 == 'F') {
            let (x, z, from) = place(what);
            let (far, stayed) = ((from - level).abs(), after.get(which) == Some(what));
            if request.floors.contains(&(x, z, level)) {
                if far == reach() && !stayed {
                    self.saw("Floor: a floor comes from just near enough".into());
                }
                if far == reach() + 1 && stayed {
                    self.saw("Floor: a floor just too far away stays".into());
                }
            }
        }
    }

    /// What became of each thing. Undo, Redo and opening have no request.
    fn look(&mut self, name: &str, request: Option<&Request>, before: &Things, after: &Things) {
        let mut saw = BTreeSet::new();
        let floor = |number: u64| ('F', vec![number]);
        let moved = |number: u64| before.get(&floor(number)) != after.get(&floor(number));
        let floors = |things: &Things| -> BTreeSet<Place> {
            let floors = things.iter().filter(|(which, _)| which.0 == 'F');
            floors.map(|(_, what)| place(what)).collect()
        };
        let (were, are) = (floors(before), floors(after));
        for one in before {
            let (which, what) = one;
            let kind = kind(one);
            let beside: Vec<_> = match which.0 {
                'S' => line(what).places().into_iter().collect(),
                _ => Vec::new(),
            };
            let beside: Vec<_> = beside.iter().filter(|at| were.contains(at)).collect();
            match after.get(which) {
                Some(now) if now == what => {
                    saw.insert(format!("{kind} kept"));
                    let needs = match which.0 {
                        'P' => what,
                        'J' => &which.1,
                        'B' => &what[..1].to_vec(),
                        'H' => &which.1[2..].to_vec(),
                        _ => &Vec::new(),
                    };
                    if needs.iter().any(|&number| moved(number)) {
                        saw.insert(format!("{kind} kept, its floor moved"));
                    }
                    if beside.iter().any(|at| !are.contains(at)) {
                        saw.insert(format!("{kind} kept by its other floor"));
                    }
                }
                Some(now) if which.0 == 'S' && now[..4] != what[..4] => {
                    let both = ["", " with both floors"][usize::from(beside.len() == 2)];
                    saw.insert(format!("{kind} moved{both}"));
                }
                Some(_) => {
                    saw.insert(format!("{kind} changed"));
                }
                None => {
                    let picked = request.map(|request| match which.0 {
                        'F' => request.floors.contains(&place(what)),
                        'S' => request.sides.contains(&line(what)),
                        _ => false,
                    });
                    let how = match picked {
                        Some(true) => "erased",
                        Some(false) => "gone along",
                        None => "gone",
                    };
                    saw.insert(format!("{kind} {how}"));
                }
            }
        }
        for one in after.iter().filter(|one| !before.contains_key(one.0)) {
            saw.insert(format!("{} new", kind(one)));
        }
        if before == after {
            saw = ["nothing".into()].into();
        }
        for what in saw {
            self.saw(format!("{name}: {what}"));
        }
    }

    /// A few steps after each other that chance alone would hardly bring up.
    fn scene(&self, random: &mut Random) -> Vec<Do> {
        let map = self.story().map();
        let finish = random.pick(&FINISHES);
        let draw = |tool, from, to| Do::Draw(Stroke::over(tool, from, to, finish));
        let whole = Picked {
            area: EVERYWHERE,
            levels: Some((0, ends().1)),
            floors: true,
            sides: true,
        };
        let beside = (SPAN * (1 + random.below(3) as i32), random.below(3) as i32);
        let copy = [
            Do::Copy(whole, 0),
            Do::Turn {
                mirror: random.one_in(2),
            },
            Do::Paste(beside, 0),
            Do::Undo,
            Do::Redo,
            Do::Paste(beside, 0),
        ];
        let sides = map.sides.iter().filter(|side| can_change(side.0.level));
        let sides: Vec<_> = sides.collect();
        match random.below(3) {
            0 => copy.into(),
            // A copy of sides back where they are: first the same ones, and then another sort there.
            1 if !sides.is_empty() => {
                let (line, (_, sort)) = random.pick(&sides);
                let [(x, z, level), _] = line.places();
                let picked = Picked {
                    area: Area {
                        min: (x, z),
                        max: (x, z),
                    },
                    levels: None,
                    floors: false,
                    sides: true,
                };
                let found = map.found(picked, level);
                let (clip, _) = copied(&map, &found).unwrap();
                let walls = *sort == Kind::Wall;
                let other = [Tool::Wall, Tool::Opening][usize::from(walls)];
                let paste = Do::Paste(clip.from, level);
                let around = Stroke {
                    shape: BrushShape::Rectangle,
                    ..Stroke::over(other, (x, z, level), (x, z), finish)
                };
                let clear = Stroke::over(Tool::Clear, (x, z, level), (x, z), finish);
                vec![
                    Do::Copy(picked, level),
                    paste.clone(),
                    Do::Draw(clear),
                    paste.clone(),
                    Do::Draw(around),
                    paste,
                ]
            }
            // A room with a hole, which a fill closes. All of it comes up with its sides, and goes.
            _ => {
                let (x, z) = (-8, random.below(4) as i32);
                let level = random.pick(&[0, 5]);
                let at = |dx, dz| (x + dx, z + dz, level);
                let far = (x + 2, z + 2);
                let hole = draw(Tool::Erase, at(1, 1), (x + 1, z + 1));
                let side = |tool, dx, dz| draw(tool, at(dx, dz), (x + dx, z + dz));
                vec![
                    draw(Tool::Floor, at(0, 0), far),
                    hole,
                    Do::Fill(at(1, 1), FillMode::Contiguous, random.pick(&FINISHES)),
                    Do::Undo,
                    Do::Redo,
                    side(Tool::Wall, 1, 0),
                    side(Tool::Door, 2, 1),
                    side(Tool::Opening, 1, 2),
                    Do::Draw(Stroke::over(
                        Tool::Floor,
                        (x, z, level + 5),
                        far,
                        random.pick(&FINISHES),
                    )),
                    Do::Undo,
                    Do::Redo,
                    Do::Fill((x, z, level + 5), FillMode::Contiguous, finish),
                ]
            }
        }
    }

    /// Mostly something that the open map can act on, sometimes something that the game has to refuse.
    fn next(&self, random: &mut Random) -> Vec<Do> {
        let story = self.story();
        let map = story.map();
        let maps: Vec<_> = self.maps.keys().copied().collect();
        let places: Vec<_> = map.floors.keys().copied().collect();
        let place = |random: &mut Random| {
            if places.is_empty() || random.one_in(4) {
                let (x, z) = random.cell();
                (x, z, random.pick(&brushes()))
            } else {
                random.pick(&places)
            }
        };
        let floor = |random: &mut Random| {
            let at = place(random);
            let there = map.floors.get(&at).filter(|_| !random.one_in(15));
            there.map_or(story.last('F') + 1, |floor| floor.0)
        };
        let picked = |random: &mut Random, (x, z, _): Place| {
            let what = random.below(6);
            let size = random.pick(&[1, 2, 2, 3]);
            let mut end = |from: i32| from + random.below(size) as i32;
            let (min, max) = ((x, z), (end(x), end(z)));
            Picked {
                area: if random.one_in(5) {
                    EVERYWHERE
                } else {
                    Area { min, max }
                },
                levels: match random.below(6) {
                    0..=3 => None,
                    4 => Some((ends().1, 0)),
                    _ => Some((random.pick(&levels()), random.pick(&levels()))),
                },
                floors: what != 0,
                sides: what != 1,
            }
        };
        let finish = random.pick(&FINISHES);
        let one = match random.below(100) {
            0..=37 => Do::Draw(Stroke::random(random, &places)),
            38..=39 => {
                let mut stroke = Stroke::random(random, &places);
                if !can_change(stroke.level) {
                    // No stroke begins there, so Undo would be an ordinary one.
                    stroke.level = 0;
                }
                Do::LetGo(stroke, random.pick(&['E', 'U', 'R']))
            }
            40..=44 => {
                let modes = [
                    FillMode::Contiguous,
                    FillMode::BoundaryAware,
                    FillMode::AllMatching,
                ];
                // Half of the time in a pocket, if a few tries find one.
                let mut tries = (0..if random.one_in(2) { 20 } else { 0 }).map(|_| {
                    let (x, z) = random.cell();
                    (x, z, random.pick(&levels()[..4]))
                });
                let pocket = tries.find(|&at| {
                    let mut filled = map.clone();
                    let some = filled.fill(at, modes[0], finish).is_some();
                    some && filled.floors.len() > map.floors.len()
                });
                let at = pocket.unwrap_or_else(|| place(random));
                Do::Fill(at, random.pick(&modes), finish)
            }
            45..=52 => {
                let at = place(random);
                Do::Delete {
                    picked: picked(random, at),
                    level: at.2,
                    cut: random.one_in(2),
                }
            }
            53..=56 => {
                let at = place(random);
                Do::Copy(picked(random, at), at.2)
            }
            57..=58 => Do::Turn {
                mirror: random.one_in(2),
            },
            59..=65 if self.clip.is_none() && !random.one_in(5) => {
                let at = place(random);
                Do::Copy(picked(random, at), at.2)
            }
            59..=65 => {
                let (x, z) = random.cell();
                // Mostly beside the rest, where there is room, and now and then where it was. Sides
                // alone fit there.
                let beside = SPAN * random.below(3) as i32;
                let back = self.clip.as_ref().filter(|(clip, _)| {
                    let sides = clip.floors.is_empty();
                    random.one_in(if sides { 2 } else { 5 })
                });
                match back {
                    Some((clip, level)) => Do::Paste(clip.from, *level),
                    None => Do::Paste((x + beside, z), random.pick(&brushes())),
                }
            }
            66..=68 => Do::Start(floor(random)),
            69..=70 => {
                let start = map.start.map(|start| start.0);
                let start = start.filter(|_| !random.one_in(5));
                let start = start.unwrap_or_else(|| floor(random));
                Do::Facing(start, random.pick(&Side::ALL))
            }
            71..=74 => {
                // Mostly a floor with a side that goes up.
                let up = places.iter().filter(|&&at| can_change(at.2));
                let up = up.filter(|&&at| map.neighbors(at).any(|to| to.2 > at.2));
                let up: Vec<_> = up.copied().collect();
                let any = up.is_empty() || random.one_in(4);
                let at = if any { place(random) } else { random.pick(&up) };
                let level = if random.one_in(8) { levels()[4] } else { 0 };
                let floor = map.floors.get(&at).map_or(story.last('F') + 1, |f| f.0);
                Do::Uphill(floor, level, finish)
            }
            75 => Do::WallHeight(random.pick(&[TOO_LOW, 2_500, 3_000, 3_500])),
            76 => Do::AutoWall(random.one_in(2)),
            77..=84 => Do::Undo,
            85..=90 => Do::Redo,
            91..=94 => Do::Open(random.pick(&maps)),
            95 if maps.len() < 5 => Do::AddMap,
            95 => Do::DeleteMap(random.pick(&maps)),
            96..=97 => Do::Save,
            _ => Do::Reopen {
                save: random.one_in(2),
            },
        };
        match one {
            // What a change took away or made comes back, and goes again.
            Do::Draw(_) | Do::Fill(..) | Do::Delete { .. } | Do::Paste(..) if random.one_in(6) => {
                vec![one, Do::Undo, Do::Redo]
            }
            one => vec![one],
        }
    }
}

/// Many small changes, and Undo until the editor has nothing left. Then one more, and a few Redos.
fn many_changes(tie: &mut Tie, model: Option<&BTreeMap<&str, Said>>) {
    for n in 0..UNDO_LIMIT + 10 {
        let mm = [2_500, 3_000, 3_500][n % 3];
        tie.act(&Do::WallHeight(mm), model);
    }
    while tie.session.can_undo() {
        tie.act(&Do::Undo, model);
    }
    tie.act(&Do::Undo, model);
    for _ in 0..5 {
        tie.act(&Do::Redo, model);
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
    for at in 0..STEPS {
        if next.is_empty() {
            let scene = random.one_in(40);
            let steps = if scene { Tie::scene } else { Tie::next };
            next = steps(&tie, &mut random).into();
        }
        let step = next.pop_front().unwrap();
        let written = format!("{step:?}");
        let _context = Context(seed, at, &written);
        tie.act(&step, model);
    }
    if seed == HISTORIES.start {
        let _context = Context(seed, STEPS, "many changes");
        many_changes(&mut tie, model);
    }
    tie
}

/// The lines of [`MODEL`] by their names, after the hashes that it begins with. Those are of the
/// files that gave its answers, and these must still be the same.
fn model() -> BTreeMap<&'static str, Said> {
    let hashes = process::Command::new("sha256sum")
        .args(["answers.bend", "statements.bend", "subject.bend"])
        .current_dir("../../verification/nothing-lost-161")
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

/// Everything that has to come up, by what the model says of each thing. `*` stands for each kind,
/// `side` for a wall, a door and an opening, and `cells` and `sides` for each brush. "Gone along" is
/// what went although nobody picked it.
const EVERY: &str = "
Floor: * kept | cells | floor new | floor changed | nothing
Floor: side moved | side moved with both floors | side kept by its other floor
Floor: portal kept, its floor moved | finish kept, its floor moved | Start kept, its floor moved
Floor: anchor kept, its floor moved | older request kept, its floor moved
Floor: finish new | finish changed
Floor: a floor comes from just near enough | a floor just too far away stays
Floor: refused, AmbiguousFloorReplacement | refused, EdgeOccupied
Floor: refused, a height that can't be edited
Finish only: * kept | sides | finish new | finish changed | nothing
Finish only: refused, a height that can't be edited
Smooth uphill: * kept | finish new | finish changed | nothing
Smooth uphill: refused, a height that can't be edited
Erase: * kept | cells | floor erased | side gone along | side kept by its other floor
Erase: portal gone along | finish gone along | Start gone along | anchor gone along
Erase: older request gone along | nothing | refused, a height that can't be edited
Fill: * kept | floor erased | side gone along
Fill: wall kept by its other floor | door kept by its other floor
Fill: portal gone along | finish gone along | Start gone along | anchor gone along
Fill: older request gone along | floor new | finish new
Fill: refused, no pocket, but the outside | refused, a height that can't be edited
Delete: * kept | floor erased | side erased | side gone along
Delete: portal gone along | finish gone along | Start gone along | anchor gone along
Delete: older request gone along | refused, a height that can't be edited
Cut: * kept | floor erased | side erased | side gone along
Cut: portal gone along | finish gone along | Start gone along | anchor gone along
Cut: older request gone along | refused, a height that can't be edited
Wall: * kept | sides | wall new | door changed | opening changed | nothing
Wall: refused, a height that can't be edited
Door: * kept | with one side | door new | wall changed | opening changed | nothing
Door: refused, a height that can't be edited
Opening: * kept | sides | opening new | wall changed | door changed | nothing
Opening: refused, a height that can't be edited
Clear: * kept | sides | side erased | nothing | refused, a height that can't be edited
Paste: * kept | floor new | side new | portal new | finish new | older request new | nothing
Paste: a side that is there already stays | a turned copy with a portal
Paste: refused, Occupied | refused, EdgeOccupied | refused, NoFloor
Paste: refused, a height that can't be edited | refused, nothing copied
Start: * kept | Start new | Start changed | nothing | refused, MissingNode
Facing: * kept | Start changed | nothing | refused, not the Start
WallHeight: * kept | setting changed | nothing | refused, too low for the doors
AutoWall: * kept | setting changed | nothing
Undo: * kept | floor new | side new | portal new | finish new | Start new | anchor new
Undo: older request new | floor gone | side gone | portal gone | finish gone | Start gone
Undo: older request gone | floor changed | side changed | finish changed | Start changed
Undo: setting changed | side moved | side moved with both floors
Undo: the 50th in a row | nothing
Undo, the 51st: nothing
Redo: * kept | floor new | side new | portal new | finish new | Start new | older request new
Redo: floor gone | side gone | portal gone | finish gone | Start gone | anchor gone
Redo: older request gone | floor changed | side changed | finish changed | Start changed
Redo: setting changed | side moved | side moved with both floors | nothing
Open again: nothing
Open again, not saved: * kept | floor new | side new | portal new | finish new | anchor new
Open again, not saved: older request new | floor gone | side gone | portal gone | finish gone
Open again, not saved: floor changed | side changed | finish changed | Start changed
Open again, not saved: setting changed | nothing
LetGo: nothing asked
AddMap: nothing asked
DeleteMap: nothing asked
Turn: nothing asked
";

/// Every kind of thing on a map. A finish is a painted Step or Ramp.
const KINDS_OF_THINGS: [&str; 12] = [
    "floor",
    "wall",
    "door",
    "opening",
    "portal",
    "finish",
    "Start",
    "anchor",
    "older request",
    "Custom Surface",
    "Surface's anchor",
    "setting",
];

/// The brushes that the list wants for cells and for sides. Ctrl with each shape is there too.
fn every_brush() -> Vec<String> {
    let shapes = ["freehand 1", "freehand 2", "freehand 3"];
    let shapes = shapes.into_iter().chain(["line 1", "line 2", "line 3"]);
    let shapes = shapes.chain(["rectangle"]);
    shapes.map(|brush| format!("with {brush}")).collect()
}

/// All of [`EVERY`], written out.
fn every() -> Vec<String> {
    let mut all = Vec::new();
    for line in EVERY.trim().lines() {
        let (name, every) = line.split_once(": ").unwrap();
        for what in every.split(" | ") {
            let what: Vec<_> = if what == "cells" || what == "sides" {
                every_brush()
            } else if let Some(rest) = what.strip_prefix('*') {
                // There is one Start, and these two are about it.
                let start = ["Start", "Facing"].contains(&name);
                let kinds = KINDS_OF_THINGS.iter();
                let kinds = kinds.filter(|&&kind| !(start && kind == "Start"));
                kinds.map(|kind| format!("{kind}{rest}")).collect()
            } else if let Some(rest) = what.strip_prefix("side ") {
                let sorts = KINDS_OF_THINGS[1..4].iter();
                sorts.map(|sort| format!("{sort} {rest}")).collect()
            } else {
                vec![what.into()]
            };
            all.extend(what.iter().map(|what| format!("{name}: {what}")));
        }
    }
    for brush in ["Wall: with", "Floor: with"] {
        let ctrl = ["freehand 1, Ctrl", "line 1, Ctrl", "rectangle, Ctrl"];
        all.extend(ctrl.map(|ctrl| format!("{brush} {ctrl}")));
    }
    all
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

/// The model has no height that can't be edited, so there this one case is by hand: a floor above the
/// highest elevation that the tools change, and near enough to it that Floor would move it.
#[test]
fn a_floor_that_cant_be_edited_stays() {
    for (highest, up) in [(ends().1, 1), (ends().0, -1)] {
        let folder = TestDir::new();
        let above = highest + 5 * up;
        let paint = |id, level| {
            let (x, z, level) = (0, 0, elevation(level));
            Edit::Paint(NodeId(id), Cell { x, z, level })
        };
        let map = Dungeon::default().edited(&[paint(1, above)]).unwrap();
        let mut project = Project::default();
        project.add_map("One floor".into(), map).unwrap();
        project.save(&folder.0).unwrap();
        let mut session = Session::open(&folder.0, None).unwrap();
        let mut floor = |level| {
            session.elevation = elevation(level);
            session.begin_stroke(point((0, 0)));
            let said = session.finish_stroke();
            let floors = Authored::read(session.map().dungeon()).floors;
            let floors: Vec<_> = floors.iter().map(|(at, floor)| (floor.0, at.2)).collect();
            (said, floors)
        };
        let mut two = vec![(1, above), (2, highest)];
        two.sort_by_key(|floor| floor.1);
        assert_eq!(floor(highest), (Ok(true), two.clone()));
        assert_eq!(floor(above), (Ok(false), two));
    }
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
    let read = |name: &str| {
        let folder = "../../verification/nothing-lost-161";
        std::fs::read_to_string(format!("{folder}/{name}")).unwrap()
    };
    let (subject, laws, page) = (
        read("subject.bend"),
        read("statements.bend"),
        read("laws/NL1.md"),
    );
    let reach = reach();
    for file in [&subject, &laws] {
        let there = file.matches(&format!("Nat.add({reach}n, ")).count();
        assert_eq!((there, file.matches("Nat.add(").count()), (2, 2 + usize::from(file == &subject)));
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

/// More on a map of a new project than the generator puts there: where the Start faces, sizes, and
/// anchors with other offsets.
fn furnish(project: &mut Project, id: MapId, random: &mut Random) {
    let map = project.maps()[&id].dungeon();
    let sizes = Dimensions {
        wall_height_mm: random.pick(&[2_500, 3_000, 3_500]),
        door_width_mm: random.pick(&[1_100, 1_200]),
        eye_mm: random.pick(&[1_600, 1_700]),
        ..map.dimensions()
    };
    let mut edits = vec![
        Edit::SetDimensions(sizes),
        Edit::SetExteriorWalls(random.one_in(2)),
        Edit::SetStartFacing(map.start().unwrap(), random.pick(&Side::ALL)),
    ];
    let next = map.layout().next_anchor_id().unwrap().0;
    let floors: Vec<_> = map.floors().keys().copied().collect();
    for n in 0..4 {
        let owner = SurfaceRef::Floor(random.pick(&floors));
        let offset = [random.below(4) as i64, random.below(4) as i64];
        let anchor = Anchor { owner, offset };
        edits.push(Edit::Layout(LayoutEdit::AddAnchor(AnchorId(next + n), anchor)));
    }
    project.edit_map(id, &edits).unwrap();
}

/// What a copy of this holds, and its lowest elevation.
fn copied(map: &Authored, found: &Found) -> Option<(Clip, i32)> {
    let heights = found.floors.iter().map(|at| at.2);
    let heights = heights.chain(found.sides.iter().map(|line| line.level));
    Some((Clip::of(map, found)?, heights.min()?))
}

/// The connections across these sides, each by its two floors: a floor at the height of the side, and
/// the one across that it shares a finish with.
fn across(map: &Authored, sides: &BTreeSet<Line>) -> BTreeSet<[u64; 2]> {
    let mut pairs = BTreeSet::new();
    for line in sides {
        let [one, other] = line.places();
        for (here, there) in [(one, other), (other, one)] {
            let Some(floor) = map.floors.get(&here) else {
                continue;
            };
            let across = map.neighbors(here);
            let across = across.filter(|to| (to.0, to.1) == (there.0, there.1));
            pairs.extend(across.map(|to| {
                let mut pair = [floor.0, map.floors[&to].0];
                pair.sort_unstable();
                pair
            }));
        }
    }
    pairs
}
