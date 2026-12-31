//! What a step asks for, worked out before the game hears of it: from the pointer, the brush, the
//! selection and the copy, and from the map as the model has it.
use super::story::{at, counted, dots, index, on, AUTO_WALL, HEIGHTS, SIZE, SORTS};
use super::*;

/// What the user asks for with a tool, worked out before the game hears of it.
#[derive(Clone, Debug, Default)]
pub struct Request {
    /// As the model reads it.
    pub word: String,
    /// What was picked, to erase it or to draw there.
    pub floors: BTreeSet<Place>,
    pub sides: BTreeSet<Line>,
    /// Floors that this can add, in the order in which the model numbers them, and those of a copy with
    /// an older ramp request.
    pub places: Vec<Place>,
    pub uphill: BTreeSet<Place>,
    /// What a cut copies.
    pub copy: Option<(Clip, i32)>,
}

impl Request {
    /// The letter of the step, what is for all of it, and each part of it.
    fn step<N: AsRef<[u64]>>(letter: char, all: &[u64], parts: impl Iterator<Item = N>) -> Self {
        let mut word = String::from(letter);
        let parts = parts.map(|part| dots(part.as_ref()));
        for part in (!all.is_empty())
            .then(|| dots(all))
            .into_iter()
            .chain(parts)
        {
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

/// Too low for the doors, which are 2.2 m and need a lintel.
pub const TOO_LOW: u32 = 2_000;

impl Tie {
    /// What the user asks for: the step for the model, if it is one. Or why the game has to refuse it,
    /// where the model has no such rule. Everything here is from the pointer, the brush, the
    /// selection, and the map as the model has it.
    pub fn request(&mut self, step: &Do) -> Result<Option<Request>, &'static str> {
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
                    Tool::Floor => Request::floors(places().collect(), level, stroke.finish, true),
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
                // By where they go, since a question can't depend on which portal has which number.
                let portals = clip.portals.iter().map(|&(from, to)| way(from, to));
                let portals: BTreeSet<_> = portals.zip(0..).collect();
                let portals = portals.into_iter().map(|(way, _)| way);
                let finishes = clip.finishes.iter();
                let finishes = finishes
                    .map(|&(from, to, f)| [way(from, to), vec![index(&FINISHES, f)]].concat());
                let parts = floors.iter().map(|&place| at(place).to_vec());
                let parts = parts.chain(
                    sides
                        .iter()
                        .map(|side| [&on(side.0)[..], &[side.1]].concat()),
                );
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
}

/// What a copy of this holds, and its lowest elevation.
pub fn copied(map: &Authored, found: &Found) -> Option<(Clip, i32)> {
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
