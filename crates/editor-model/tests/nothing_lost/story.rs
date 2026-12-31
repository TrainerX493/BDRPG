//! What is on a map, thing by thing: as the model says, and as the game has it.
use super::*;

/// The model counts cells and heights from 0. This much is added.
const CELLS: i32 = 20;
pub const HEIGHTS: i32 = 300;

/// A letter as in answers.bend, and the numbers that say which one it is.
type Key = (char, Vec<u64>);
/// With the numbers that say what it is.
pub type Things = BTreeMap<Key, Vec<u64>>;

/// Kinds of `H`, what hangs on a floor.
const ANCHOR: u64 = 1;
const OLDER_REQUEST: u64 = 2;
/// Kinds of `A`, what doesn't.
const SURFACE: u64 = 1;
const SURFACE_ANCHOR: u64 = 2;
pub const SIZE: u64 = 3;
pub const AUTO_WALL: u64 = 4;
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

pub fn written(((letter, which), what): (&Key, &Vec<u64>)) -> String {
    format!("{letter}{}", dots(&[&which[..], what].concat()))
}

pub fn dots(numbers: &[u64]) -> String {
    let numbers: Vec<_> = numbers.iter().map(u64::to_string).collect();
    numbers.join(".")
}

pub fn counted(along: i32, from: i32) -> u64 {
    u64::try_from(along + from).expect("too far out for this test")
}

pub fn at((x, z, level): Place) -> [u64; 3] {
    [
        counted(x, CELLS),
        counted(z, CELLS),
        counted(level, HEIGHTS),
    ]
}

pub fn on(line: Line) -> [u64; 4] {
    let [x, z, height] = at((line.x, line.z, line.level));
    [x, z, height, u64::from(line.west)]
}

pub fn place(numbers: &[u64]) -> Place {
    let [x, z, height] = [0, 1, 2].map(|n| numbers[n] as i32);
    (x - CELLS, z - CELLS, height - HEIGHTS)
}

pub fn line(numbers: &[u64]) -> Line {
    let (x, z, level) = place(numbers);
    let west = numbers[3] == 1;
    Line { x, z, level, west }
}

pub const SORTS: [Kind; 3] = [Kind::Wall, Kind::Door, Kind::Opening];

/// Where this is in a list.
pub fn index<T: PartialEq>(all: &[T], one: T) -> u64 {
    all.iter().position(|other| *other == one).unwrap() as u64
}

/// The model only asks whether two states are the same. So each one that comes up gets a number.
#[derive(Default)]
pub struct States(Vec<String>);

impl States {
    pub fn number(&mut self, state: String) -> u64 {
        let there = self.0.iter().position(|other| *other == state);
        let there = there.unwrap_or_else(|| {
            self.0.push(state);
            self.0.len() - 1
        });
        there as u64
    }
}

/// Everything on a map, in the game's numbers. `notes` is what the file had for it.
pub fn read(map: &Dungeon, notes: &str, states: &mut States) -> Things {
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
pub type Names = BTreeMap<(char, u64), u64>;

#[derive(Clone, Copy)]
pub struct Said {
    question: &'static str,
    answer: &'static str,
}

/// One map from its first step on. The model is asked about each map alone.
pub struct Story {
    name: String,
    asked: Vec<String>,
    /// The same steps in [`MODEL`], and what the model says to each. None makes a new list.
    said: Option<(Vec<&'static str>, Vec<&'static str>)>,
    /// The map by the model, in its numbers.
    now: Things,
    pub names: Names,
    /// Pasted floors with an older ramp request. In the model a paste gives none.
    uphill: BTreeSet<u64>,
    saved: (Names, BTreeSet<u64>),
    /// The last one.
    pub request: Request,
    pub steps: Steps,
}

/// How far Undo and Redo of a map go, for the list of what has to come up.
#[derive(Default)]
pub struct Steps {
    /// How many there are to undo, and to redo.
    pub there: [usize; 2],
    /// The last one, and how many of the same there were in a row, each with something to do.
    pub row: (&'static str, usize),
    /// Whether everything that can be undone was redone before.
    pub redone: bool,
    /// What came since the last step on this map that changed it.
    pub since: BTreeSet<&'static str>,
    /// What left nothing to undo, and nothing to redo.
    pub lost: [Option<&'static str>; 2],
}

impl Story {
    /// `map` is what the project file has, and `last` the highest numbers that it says were used.
    pub fn new(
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
            steps: Steps::default(),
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
    pub fn last(&self, letter: char) -> u64 {
        let all = self.names.range((letter, 0)..=(letter, u64::MAX));
        all.map(|(_, &number)| number).max().unwrap_or(0)
    }

    /// Ask for this step, and take over what the model says.
    pub fn step(&mut self, word: String) {
        if let Some((question, answer)) = &self.said {
            let at = self.asked.len();
            // The map at the start is compared with the game's, like every other, and then its word.
            if at > 0 {
                assert_eq!(question.get(at), Some(&word.as_str()), "{OUT_OF_DATE}");
            }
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

    pub fn ask(&mut self, request: Request) {
        self.step(request.word.clone());
        self.request = request;
    }

    /// What has to be on the map: what the model has, and the older ramp requests of pasted floors.
    pub fn things(&self) -> Things {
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
    pub fn map(&self) -> Authored {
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
            // No question goes by the number of a side or a portal.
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
    pub fn compare(&mut self, game: &Things) {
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

    pub fn finished(&self) -> String {
        if let Some((question, _)) = &self.said {
            assert_eq!(question.len(), self.asked.len(), "{OUT_OF_DATE}");
            assert_eq!(question[0], self.asked[0], "{OUT_OF_DATE}");
        }
        format!("{} {}\n", self.name, self.asked.join(" "))
    }
}

/// For messages, and for the list of what has to come up.
pub fn kind(((letter, which), what): (&Key, &Vec<u64>)) -> &'static str {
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

/// The lines of [`MODEL`] by their names, after the hashes that it begins with. Those are of the
/// files that gave its answers, and these must still be the same.
pub fn model() -> BTreeMap<&'static str, Said> {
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
