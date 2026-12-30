//! Histories that ask `Project::edit_map`, which every edit ends in, for things that no tool does:
//! Custom Surfaces and anchors, and numbers that are taken, were used before, come twice, are
//! skipped or come in another order.
//!
//! [`Paper`] is the reference here. It counts by itself, and says which thing is which.
use super::*;

const REQUESTS: std::ops::Range<u64> = 1..17;
const STEPS: usize = 200;
/// After them, the first history has this many changes of one map, and then these Undos. Many of the
/// changes are refused.
const CHANGES: usize = 130;
const UNDOS: usize = 55;

/// The highest number that was used of each kind. None before the first one: floors, sides and
/// portals may then begin with 0.
type Highest = [Option<u64>; 5];

/// What a map had at some moment, and which change made each thing.
#[derive(Clone)]
struct Sheet {
    map: Authored,
    highest: Highest,
    born: BTreeMap<Id, usize>,
}

/// One map by the reference.
struct Paper {
    id: MapId,
    story: Story,
    now: Sheet,
    past: Vec<Sheet>,
    future: Vec<Sheet>,
    saved: Sheet,
}

/// A change that is being written.
struct Request {
    edits: Vec<Edit>,
    wants: Vec<Want>,
    /// The map after it, as far as it goes through.
    map: Authored,
    before: Highest,
    new: BTreeSet<Id>,
    /// Which wrong request it has.
    wrong: Option<String>,
    /// What else is unusual about it.
    notes: Vec<String>,
    /// The kind that it made last.
    kind: usize,
    /// Something has changed already. Twice could be there and back again, and the question for the
    /// model has no word for that.
    changed: bool,
}

impl Request {
    fn has(&self, (kind, number): Id) -> bool {
        let map = &self.map;
        match kind {
            0 => map.floors.values().any(|floor| floor.0 == number),
            1 => map.sides.values().any(|side| side.0 == number),
            2 => map.portals.contains_key(&number),
            3 => map.layout.surfaces.iter().any(|(id, _)| id.0 == number),
            _ => map.layout.anchors.iter().any(|(id, _)| id.0 == number),
        }
    }

    fn there(&self, kind: usize) -> Vec<u64> {
        let all = records(&self.map).into_iter();
        let all = all.filter(|(id, _)| id.0 == kind);
        all.map(|(id, _)| id.1).collect()
    }

    /// The highest number so far, with those of this change.
    fn highest(&self, kind: usize) -> Option<u64> {
        let new = self.new.iter().filter(|id| id.0 == kind).map(|id| id.1);
        new.max().max(self.before[kind])
    }

    /// Mostly the next number. And what is unusual about it.
    fn number(&self, kind: usize, random: &mut Random) -> (u64, &'static str) {
        if self.highest(kind).is_none() && kind < 3 && random.one_in(3) {
            return (0, "0");
        }
        let next = self.highest(kind).map_or(1, |highest| highest + 1);
        let there = self.there(kind);
        let old = there.iter().filter(|&&id| !self.new.contains(&(kind, id)));
        let old: Vec<_> = old.copied().collect();
        let used = self.before[kind].unwrap_or(0);
        let gone: Vec<_> = (1..=used).filter(|id| !there.contains(id)).collect();
        let new: Vec<_> = self.new.iter().filter(|id| id.0 == kind).collect();
        let between: Vec<_> = (used + 1..next)
            .filter(|&id| !self.new.contains(&(kind, id)))
            .collect();
        match random.below(28) {
            0..=3 => (next + 1 + random.below(3) as u64, "skips some"),
            4..=12 if !between.is_empty() => (random.pick(&between), "below another new one"),
            13 | 14 if !old.is_empty() => (random.pick(&old), "that something has"),
            15 | 16 if !gone.is_empty() => (random.pick(&gone), "that something had"),
            17 | 18 if !gone.is_empty() && gone.last() == Some(&used) => {
                (used, "that was the last one")
            }
            19 | 20 if !new.is_empty() => (random.pick(&new).1, "twice in one change"),
            _ => (next, "the next"),
        }
    }

    /// One more edit: what it does to the map if nothing is wrong with it.
    fn edit(&mut self, edit: Edit, change: impl FnOnce(&mut Authored)) {
        self.edits.push(edit);
        let before = self.map.clone();
        change(&mut self.map);
        let wants = wants(&before, &self.map).into_iter();
        // The settings belong to the end of the change.
        self.wants
            .extend(wants.filter(|want| !matches!(want, Want::Now(REST, _))));
    }

    /// One that the game has to refuse, with everything else in this change.
    fn wrong(&mut self, edit: Edit, want: Want, why: String) {
        self.edits.push(edit);
        self.wants.push(want);
        self.wrong.get_or_insert(why);
    }

    /// Something new with this number. `why` it is refused, if it has to be.
    fn make(&mut self, id: Id, spare: i32, why: &'static str, random: &mut Random) -> bool {
        let (kind, number) = id;
        let mut then = self.map.clone();
        let floors: Vec<_> = then
            .floors
            .iter()
            .map(|(&at, floor)| (at, floor.0))
            .collect();
        let unit = i64::from(then.layout.subdivisions / 4);
        let edit = match kind {
            0 => {
                // Every floor has a place where nothing ever was, with no neighbors.
                let at = (3 * spare, 0, random.pick(&LEVELS[..4]));
                then.floors.insert(at, (number, false));
                Edit::Paint(NodeId(number), cell(at))
            }
            1 => {
                let edges = floors
                    .iter()
                    .flat_map(|&(at, id)| Side::ALL.map(|side| (id, side, Line::beside(at, side))));
                let free = edges.filter(|(_, _, line)| !then.sides.contains_key(line));
                let free: Vec<_> = free.collect();
                if free.is_empty() {
                    return false;
                }
                let (floor, side, line) = random.pick(&free);
                let (kind, ours) = random.pick(&[
                    (BoundaryKind::Wall, Kind::Wall),
                    (BoundaryKind::Door, Kind::Door),
                    (BoundaryKind::Opening, Kind::Opening),
                ]);
                then.sides.insert(line, (number, ours));
                let id = BoundaryId(number);
                Edit::SetBoundary(NodeId(floor), side, Boundary { id, kind })
            }
            2 => {
                if floors.is_empty() {
                    return false;
                }
                let (from, to) = (random.pick(&floors).1, random.pick(&floors).1);
                then.portals.insert(number, (from, to));
                Edit::AddTransition(Transition {
                    id: TransitionId(number),
                    from: NodeId(from),
                    to: NodeId(to),
                    kind: TransitionKind::Portal,
                })
            }
            3 => {
                let mut along = |least: usize| (least + random.below(9)) as i64 * unit;
                let min = [along(0), along(0)];
                let surface = Surface {
                    min,
                    max: [min[0] + along(2), min[1] + along(2)],
                    level: elevation(40),
                };
                let id = SurfaceId(number);
                then.layout.surfaces.push((id, surface));
                Edit::Layout(LayoutEdit::AddSurface(id, surface))
            }
            _ => {
                let surfaces = then.layout.surfaces.iter();
                let owners = surfaces.map(|&(id, _)| SurfaceRef::Custom(id));
                let owners = owners.chain(
                    floors
                        .iter()
                        .map(|floor| SurfaceRef::Floor(NodeId(floor.1))),
                );
                let owners: Vec<_> = owners.collect();
                if owners.is_empty() {
                    return false;
                }
                let offset = [unit * random.below(3) as i64, unit * random.below(3) as i64];
                let anchor = Anchor {
                    owner: random.pick(&owners),
                    offset,
                };
                let id = AnchorId(number);
                then.layout.anchors.push((id, anchor));
                Edit::Layout(LayoutEdit::AddAnchor(id, anchor))
            }
        };
        let used = self.before[kind] >= Some(number);
        if self.has(id) || used || self.new.contains(&id) {
            // What it would have been doesn't matter: nothing of this change happens.
            let why = format!("{why}: {}", KINDS[kind]);
            self.wrong(edit, Want::New(id, Record::Floor((0, 0, 0), false)), why);
        } else {
            self.edit(edit, |map| *map = then);
            self.new.insert(id);
        }
        true
    }

    /// Something goes, with what needs it.
    fn remove(&mut self, (kind, number): Id) {
        let edit = match kind {
            0 => Edit::Erase(NodeId(number)),
            1 => {
                let mut sides = self.map.sides.iter();
                let line = sides.find(|(_, side)| side.0 == number).unwrap().0;
                let (floor, side) = self.beside(*line);
                Edit::ClearBoundary(floor, side)
            }
            2 => Edit::RemoveTransition(TransitionId(number)),
            3 => Edit::Layout(LayoutEdit::RemoveSurface(SurfaceId(number))),
            _ => Edit::Layout(LayoutEdit::RemoveAnchor(AnchorId(number))),
        };
        self.edit(edit, |map| match kind {
            0 => {
                let at = map.place(number).unwrap();
                map.erase(|floor| floor == at);
            }
            1 => map.sides.retain(|_, side| side.0 != number),
            2 => map.portals.retain(|&id, _| id != number),
            3 => {
                let owner = SurfaceRef::Custom(SurfaceId(number));
                map.layout.surfaces.retain(|(id, _)| id.0 != number);
                map.layout
                    .anchors
                    .retain(|(_, anchor)| anchor.owner != owner);
            }
            _ => map.layout.anchors.retain(|(id, _)| id.0 != number),
        });
    }

    /// A floor and the side of it where this line is.
    fn beside(&self, line: Line) -> (NodeId, Side) {
        let floors = self.map.floors.iter();
        let mut sides = floors.flat_map(|(&at, floor)| Side::ALL.map(|side| (at, floor.0, side)));
        let (_, floor, side) = sides
            .find(|&(at, _, side)| Line::beside(at, side) == line)
            .unwrap();
        (NodeId(floor), side)
    }

    /// Something that is there changes and stays the same thing.
    fn change(&mut self, spare: i32, random: &mut Random) {
        let floors = self.there(0);
        let sides: Vec<_> = self
            .map
            .sides
            .iter()
            .map(|(&at, &side)| (at, side))
            .collect();
        match random.below(6) {
            // Up or down, with its sides.
            0 | 1 if !floors.is_empty() => {
                let level = random.pick(&LEVELS[..4]);
                let mut moved = vec![random.pick(&floors), random.pick(&floors)];
                moved.dedup();
                let edit = moved.iter().map(|&id| NodeId(id)).collect();
                self.edit(Edit::MoveFloorElevations(edit, elevation(level)), |map| {
                    for id in moved {
                        let from = map.place(id).unwrap();
                        let floor = map.floors.remove(&from).unwrap();
                        map.floors.insert((from.0, from.1, level), floor);
                        for side in Side::ALL {
                            let line = Line::beside(from, side);
                            if let Some(side) = map.sides.remove(&line) {
                                map.sides.insert(Line { level, ..line }, side);
                            }
                        }
                    }
                });
            }
            // Somewhere else, without its sides.
            2 if !floors.is_empty() => {
                let (id, to) = (random.pick(&floors), (3 * spare, 0, 0));
                self.edit(Edit::Move(NodeId(id), cell(to)), |map| {
                    let from = map.place(id).unwrap();
                    let floor = map.floors.remove(&from).unwrap();
                    map.floors.insert(to, floor);
                    map.drop_orphans();
                });
            }
            3 if !sides.is_empty() => {
                let (line, (id, was)) = random.pick(&sides);
                let (floor, side) = self.beside(line);
                let (kind, ours) = match was {
                    Kind::Wall => (BoundaryKind::Door, Kind::Door),
                    _ => (BoundaryKind::Wall, Kind::Wall),
                };
                let boundary = Boundary {
                    id: BoundaryId(id),
                    kind,
                };
                self.edit(Edit::SetBoundary(floor, side, boundary), |map| {
                    map.sides.insert(line, (id, ours));
                });
            }
            // Every Custom Surface and anchor gets other coordinates.
            4 => {
                let now = 12 - self.map.layout.subdivisions;
                let edit = Edit::Layout(LayoutEdit::SetSubdivisions(now));
                self.edit(edit, |map| {
                    let was = i64::from(map.layout.subdivisions);
                    let scale = |at: [i64; 2]| at.map(|one| one * i64::from(now) / was);
                    map.layout.subdivisions = now;
                    for (_, surface) in &mut map.layout.surfaces {
                        (surface.min, surface.max) = (scale(surface.min), scale(surface.max));
                    }
                    for (_, anchor) in &mut map.layout.anchors {
                        anchor.offset = scale(anchor.offset);
                    }
                });
            }
            _ => {
                let on = !self.map.outer_walls;
                self.edit(Edit::SetExteriorWalls(on), |map| map.outer_walls = on);
            }
        }
    }

    /// An opening. The game picks its number, the next one.
    fn open(&mut self, random: &mut Random) {
        let floors: Vec<_> = self.map.floors.iter().collect();
        let edges = floors
            .iter()
            .flat_map(|(&at, floor)| Side::ALL.map(|side| (floor.0, side, Line::beside(at, side))));
        let free = edges.filter(|(_, _, line)| !self.map.sides.contains_key(line));
        let free: Vec<_> = free.collect();
        if free.is_empty() {
            return;
        }
        let (floor, side, line) = random.pick(&free);
        let number = self.highest(1).map_or(1, |highest| highest + 1);
        self.edit(Edit::Open(NodeId(floor), side), |map| {
            map.sides.insert(line, (number, Kind::Opening));
        });
        self.new.insert((1, number));
        self.notes.push("Number that the game picks: side".into());
    }

    fn write(&mut self, spare: &mut i32, random: &mut Random) {
        *spare += 1;
        if random.one_in(2) {
            self.kind = random.pick(&[0, 0, 1, 1, 2, 3, 4]);
        }
        let kind = self.kind;
        let there: Vec<_> = (0..5)
            .flat_map(|kind| self.there(kind).into_iter().map(move |id| (kind, id)))
            .collect();
        match random.below(20) {
            0..=9 => {
                let (number, what) = self.number(kind, random);
                if self.make((kind, number), *spare, what, random) {
                    self.notes.push(format!("Number {what}: {}", KINDS[kind]));
                }
            }
            10 => self.open(random),
            11 | 12 if !there.is_empty() => self.remove(random.pick(&there)),
            // One thing goes, and something new wants its number.
            13 if !there.is_empty() => {
                let id = random.pick(&there);
                self.remove(id);
                self.make(id, *spare, "of what the same change removes", random);
            }
            // New, gone and new again. Without the last, the number is only used up.
            14 | 15 => {
                let id = (kind, self.highest(kind).map_or(1, |highest| highest + 1));
                if self.make(id, *spare, "", random) {
                    self.remove(id);
                    if random.one_in(2) {
                        *spare += 1;
                        self.make(
                            id,
                            *spare,
                            "that the same change gave out and took back",
                            random,
                        );
                    } else {
                        self.notes
                            .push(format!("Number only used up: {}", KINDS[kind]));
                    }
                }
            }
            // Nothing has this number.
            16 => {
                let id = 1 + random.below(3) as u64 + self.highest(0).unwrap_or(0);
                let (edit, want) = if random.one_in(2) {
                    let to = cell((3 * *spare, 0, 0));
                    let record = Record::Floor((3 * *spare, 0, 0), false);
                    (Edit::Move(NodeId(id), to), Want::Now((0, id), record))
                } else {
                    (Edit::Erase(NodeId(id)), Want::Gone((0, id)))
                };
                self.wrong(edit, want, "of nothing, to move or remove: floor".into());
            }
            // The other way round.
            17 => {
                let next = self.highest(kind).map_or(1, |highest| highest + 1);
                if self.make((kind, next + 1), *spare, "", random) {
                    *spare += 1;
                    self.make((kind, next), *spare, "", random);
                    let note = format!("Number below another new one: {}", KINDS[kind]);
                    self.notes.push(note);
                }
            }
            _ if !self.changed => {
                self.changed = true;
                self.change(*spare, random);
            }
            _ => {}
        }
    }
}

fn cell((x, z, level): Place) -> Cell {
    Cell {
        x,
        z,
        level: elevation(level),
    }
}

impl Paper {
    fn new(id: MapId, name: String, model: Option<&BTreeMap<&str, Said>>) -> Self {
        let map = Authored::read(&Dungeon::default());
        let mut story = Story::new(name, model);
        let now = Sheet {
            born: BTreeMap::from([(REST, story.mark())]),
            highest: [None; 5],
            map,
        };
        let rest = records(&now.map).pop().unwrap();
        story.change(vec![Want::New(rest.0, rest.1)], true);
        story.step("S".into());
        story.step("X".into());
        Self {
            id,
            story,
            saved: now.clone(),
            now,
            past: Vec::new(),
            future: Vec::new(),
        }
    }

    fn change(&mut self, request: Request, seen: &mut Seen) {
        let Request {
            mut wants,
            map,
            new,
            wrong,
            notes,
            ..
        } = request;
        let rest = records(&map).pop().unwrap();
        if rest != records(&self.now.map).pop().unwrap() {
            wants.push(Want::Now(rest.0, rest.1));
        }
        let follows = self.story.follows(&wants);
        let mark = self.story.mark();
        let heard = self.story.change(wants, true);
        if let Some(wrong) = wrong {
            saw(seen, format!("A number {wrong} refused"));
            return;
        }
        saw_all(seen, "Change", &heard, ["new", "changed", "gone"]);
        for note in notes {
            saw(seen, note);
        }
        for (kind, after) in follows {
            saw(seen, format!("New after {after}: {}", KINDS[kind]));
        }
        let mut next = self.now.clone();
        next.map = map;
        for &(kind, number) in &new {
            next.highest[kind] = next.highest[kind].max(Some(number));
            next.born.insert((kind, number), mark);
        }
        if (&next.map, next.highest) == (&self.now.map, self.now.highest) {
            return;
        }
        self.past.push(std::mem::replace(&mut self.now, next));
        if self.past.len() > UNDO_LIMIT {
            self.past.remove(0);
        }
        self.future.clear();
    }

    fn travel(&mut self, undo: bool, seen: &mut Seen) {
        let some = !(if undo { &self.past } else { &self.future }).is_empty();
        self.story.travel(undo, some, seen);
        let (from, to) = if undo {
            (&mut self.past, &mut self.future)
        } else {
            (&mut self.future, &mut self.past)
        };
        if let Some(mut sheet) = from.pop() {
            for (kind, highest) in sheet.highest.iter_mut().enumerate() {
                *highest = (*highest).max(self.now.highest[kind]);
            }
            to.push(std::mem::replace(&mut self.now, sheet));
        }
    }

    fn compare(&mut self, project: &Project) {
        self.story.compare(project.maps()[&self.id].dungeon());
        self.story.marks(&self.now.map, &self.now.born);
    }
}

fn play(seed: u64, model: Option<&BTreeMap<&str, Said>>) -> (Vec<Paper>, Seen) {
    let mut random = Random(seed);
    let start = Context(seed, 0, "at the start");
    let (mut seen, folder, mut spare) = (Seen::new(), TestDir::new(), 0);
    let mut project = Project::default();
    let mut papers = Vec::new();
    for n in 1..=2 {
        let id = project.add_map(format!("Map {n}"), Dungeon::default());
        papers.push(Paper::new(id.unwrap(), format!("r{seed}.{n}"), model));
    }
    project.save(&folder.0).unwrap();
    drop(start);
    let more = if seed == REQUESTS.start {
        CHANGES + UNDOS
    } else {
        0
    };
    for step in 0..STEPS + more {
        let mut on = random.below(papers.len());
        let mut name = match random.below(20) {
            0..=3 => "Undo",
            4..=6 if !papers[on].future.is_empty() || random.one_in(4) => "Redo",
            7 => "Save",
            8 => "Open again",
            _ => "change",
        };
        if step >= STEPS {
            on = 0;
            name = if step < STEPS + CHANGES {
                "change"
            } else {
                "Undo"
            };
        }
        let _context = Context(seed, step, name);
        let paper = &mut papers[on];
        match name {
            "change" => {
                let mut request = Request {
                    edits: Vec::new(),
                    wants: Vec::new(),
                    map: paper.now.map.clone(),
                    before: paper.now.highest,
                    new: BTreeSet::new(),
                    wrong: None,
                    notes: Vec::new(),
                    kind: 0,
                    changed: false,
                };
                for _ in 0..1 + random.below(4) {
                    request.write(&mut spare, &mut random);
                }
                let refused = request.wrong.is_some();
                let said = project.edit_map(paper.id, &request.edits);
                paper.change(request, &mut seen);
                paper.compare(&project);
                assert_eq!(said.is_err(), refused, "{said:?}");
            }
            "Undo" | "Redo" => {
                let undo = name == "Undo";
                if undo {
                    project.undo_map(paper.id);
                } else {
                    project.redo_map(paper.id);
                }
                paper.travel(undo, &mut seen);
            }
            "Save" => {
                project.save(&folder.0).unwrap();
                for paper in &mut papers {
                    paper.story.step("S".into());
                    paper.saved = paper.now.clone();
                }
            }
            _ => {
                project = Project::open(&folder.0).unwrap();
                for paper in &mut papers {
                    let heard = paper.story.step("X".into());
                    saw_all(&mut seen, name, &heard, ["back", "changed", "gone"]);
                    paper.now = paper.saved.clone();
                    (paper.past, paper.future) = (Vec::new(), Vec::new());
                }
            }
        }
        for paper in &mut papers {
            paper.compare(&project);
        }
    }
    (papers, seen)
}

/// Everything that has to come up, by what the model says. "Refused" is a change of which nothing
/// happens, whatever else is in it.
const EVERY: &str = "
Change: * new | * changed | * gone | rest changed | nothing
Number 0: floor | side | portal
Number the next: *
Number skips some: *
Number below another new one: *
Number only used up: *
Number that the game picks: side
A number that something has: * refused
A number that something had: * refused
A number that was the last one: * refused
A number twice in one change: * refused
A number of what the same change removes: * refused
A number that the same change gave out and took back: * refused
A number of nothing, to move or remove: floor refused
Undo: * back | * changed | * gone | rest changed | nothing | stops after 50 steps
Redo: * back | * changed | * gone | rest changed | nothing
Open again: * back | * gone | floor changed | side changed | rest changed | nothing
New after Undo: *
New after a removal: *
New after opening: *
";

#[test]
fn numbers_that_are_asked_for_are_given_as_the_model_says() {
    let model = model();
    let mut seen = Seen::new();
    let mut stories = 0;
    for (_, (papers, came_up)) in on_every_core(REQUESTS, |seed| play(seed, Some(&model))) {
        for paper in &papers {
            paper.story.finished();
        }
        stories += papers.len();
        for (what, times) in came_up {
            *seen.entry(what).or_default() += times;
        }
    }
    println!("{seen:#?}");
    let asked = model.keys().filter(|name| name.starts_with('r')).count();
    assert_eq!(stories, asked, "{OUT_OF_DATE}");
    all_came_up(&seen, EVERY);
}

/// The questions for the Bend model.
pub fn write() -> String {
    let all = on_every_core(REQUESTS, |seed| play(seed, None));
    let all = all.iter().flat_map(|(_, (papers, _))| papers);
    all.map(|paper| paper.story.finished()).collect()
}
