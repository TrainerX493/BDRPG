// The shared connection fixture (#51): its parser, an independent Rust reference and the kernel's answers.
// Shared by tests/connection_cases.rs and examples/bend_connections.rs.
use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::metrics::Dimensions;
use bdrpg::movement::continuation;
use bdrpg::navigation::Travel;
use bdrpg::spatial::{self, Cell, Heading};
use std::collections::{BTreeMap, BTreeSet};

pub const FIXTURE: &str = include_str!("../verification/connection-cases.txt");
pub const CATEGORIES: [&str; 4] = ["ordinary", "blocked", "malformed", "ambiguous"];

/// Bend's `Nat.read` refuses numbers past 2^48 - 1.
const NAT_MAX: u64 = (1 << 48) - 1;
/// The kernel's step allowance is at most 100 000 mm; see `step_mm`.
const REACH_MAX: u32 = 399;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Via {
    Walk,
    Door(u64),
    Portal,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Answer {
    Invalid,
    Heading {
        requested: u64,
        chosen: Option<u64>,
    },
    /// Sorted, so two answers compare as multisets.
    Links(Vec<(u64, u64, Via)>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Side {
    N,
    E,
    S,
    W,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Face {
    Wall,
    Door,
    Open,
}

#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub id: u64,
    pub x: i32,
    pub z: i32,
    pub level: i16,
}

#[derive(Clone, Debug)]
pub enum Query {
    Heading {
        heading: u64,
        turn: i32,
        max: u8,
        exits: Vec<u64>,
    },
    Plan {
        reach: u32,
        floors: Vec<Floor>,
        boundaries: Vec<(u64, Side, Face)>,
        portals: Vec<(u64, u64)>,
    },
}

#[derive(Clone, Debug)]
pub struct Request {
    pub label: String,
    /// The query exactly as Bend receives it.
    pub line: String,
    pub query: Query,
}

#[derive(Clone, Debug)]
pub struct Case {
    pub request: Request,
    pub expected: Answer,
}

fn nat(w: &str) -> Result<u64, String> {
    w.parse()
        .ok()
        .filter(|&n| n <= NAT_MAX)
        .ok_or(format!("{w:?} is not a number from 0 to 2^48 - 1"))
}

fn int<T: TryFrom<i64>>(w: &str) -> Result<T, String> {
    w.parse::<i64>()
        .ok()
        .and_then(|n| T::try_from(n).ok())
        .ok_or(format!("{w:?} is out of range"))
}

fn items(field: &str) -> Vec<&str> {
    if field == "-" {
        Vec::new()
    } else {
        field.split(',').collect()
    }
}

fn parts<const N: usize>(item: &str) -> Result<[&str; N], String> {
    item.split(':')
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| format!("{item:?} needs {N} parts"))
}

fn floor(item: &str) -> Result<Floor, String> {
    let [id, x, z, level] = parts(item)?;
    Ok(Floor {
        id: nat(id)?,
        x: int(x)?,
        z: int(z)?,
        level: int(level)?,
    })
}

fn boundary(item: &str) -> Result<(u64, Side, Face), String> {
    let [node, side, face] = parts(item)?;
    let side = match side {
        "N" => Side::N,
        "E" => Side::E,
        "S" => Side::S,
        "W" => Side::W,
        _ => return Err(format!("unknown side {side:?}")),
    };
    let face = match face {
        "wall" => Face::Wall,
        "door" => Face::Door,
        "open" => Face::Open,
        _ => return Err(format!("unknown face {face:?}")),
    };
    Ok((nat(node)?, side, face))
}

fn portal(item: &str) -> Result<(u64, u64), String> {
    let [from, to] = parts(item)?;
    Ok((nat(from)?, nat(to)?))
}

fn parse_query(words: &[&str]) -> Result<Query, String> {
    match *words {
        ["H", _, heading, turn, max, exits] => {
            let turn: i32 = int(turn)?;
            if turn.unsigned_abs() > (i32::MAX - 31) as u32 {
                return Err(format!("turn {turn} overflows the kernel's i32 ticks"));
            }
            Ok(Query::Heading {
                heading: nat(heading)?,
                turn,
                max: int(max)?,
                exits: items(exits)
                    .into_iter()
                    .map(nat)
                    .collect::<Result<_, _>>()?,
            })
        }
        ["M", _, reach, floors, boundaries, portals] => {
            let reach: u32 = int(reach)?;
            if reach > REACH_MAX {
                return Err(format!("reach {reach} is past {REACH_MAX}"));
            }
            Ok(Query::Plan {
                reach,
                floors: items(floors)
                    .into_iter()
                    .map(floor)
                    .collect::<Result<_, _>>()?,
                boundaries: items(boundaries)
                    .into_iter()
                    .map(boundary)
                    .collect::<Result<_, _>>()?,
                portals: items(portals)
                    .into_iter()
                    .map(portal)
                    .collect::<Result<_, _>>()?,
            })
        }
        _ => Err("expected H or M and five fields".into()),
    }
}

fn via(w: &str) -> Option<Via> {
    match w {
        "walk" => Some(Via::Walk),
        "portal" => Some(Via::Portal),
        _ => Some(Via::Door(nat(w.strip_prefix("door:")?).ok()?)),
    }
}

/// Reads an answer to `query` as the fixture and Bend write it.
pub fn answer(query: &Query, text: &str) -> Result<Answer, String> {
    let bad = || format!("malformed answer {text:?}");
    if text == "invalid" {
        return Ok(Answer::Invalid);
    }
    match query {
        Query::Heading { .. } => {
            let (requested, chosen) = text.split_once(' ').ok_or_else(bad)?;
            Ok(Answer::Heading {
                requested: nat(requested).map_err(|_| bad())?,
                chosen: match chosen {
                    "-" => None,
                    c => Some(nat(c).map_err(|_| bad())?),
                },
            })
        }
        Query::Plan { .. } => {
            let mut links = items(text)
                .into_iter()
                .map(|item| {
                    let (ends, travel) = item.split_once(':')?;
                    let (from, to) = ends.split_once('>')?;
                    Some((nat(from).ok()?, nat(to).ok()?, via(travel)?))
                })
                .collect::<Option<Vec<_>>>()
                .ok_or_else(bad)?;
            links.sort_unstable();
            Ok(Answer::Links(links))
        }
    }
}

pub fn request(line: &str) -> Result<Request, String> {
    let words: Vec<_> = line.split(' ').collect();
    let query = parse_query(&words)?;
    Ok(Request {
        label: words[1].into(),
        line: line.into(),
        query,
    })
}

/// Every case of the fixture text, with its expected answer.
pub fn cases(text: &str) -> Result<Vec<Case>, String> {
    let mut cases: Vec<Case> = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let at = |e: String| format!("fixture line {}: {e}", n + 1);
        let (sent, expected) = line
            .split_once(" = ")
            .ok_or_else(|| at("no \" = \"".into()))?;
        let request = request(sent).map_err(at)?;
        let label = &request.label;
        if !CATEGORIES.contains(&label.split('/').next().unwrap_or_default()) {
            return Err(at(format!("{label} names no category")));
        }
        if cases.iter().any(|c| c.request.label == *label) {
            return Err(at(format!("{label} appears twice")));
        }
        let expected = answer(&request.query, expected).map_err(at)?;
        cases.push(Case { request, expected });
    }
    Ok(cases)
}

/// The edge a face lies on: its north-west end, its level and whether it runs north-south.
fn edge(f: &Floor, side: Side) -> (i64, i64, i16, bool) {
    let (x, z) = (i64::from(f.x), i64::from(f.z));
    match side {
        Side::N => (x, z, f.level, false),
        Side::S => (x, z + 1, f.level, false),
        Side::W => (x, z, f.level, true),
        Side::E => (x + 1, z, f.level, true),
    }
}

fn toward(a: &Floor, b: &Floor) -> Option<(Side, Side)> {
    match (
        i64::from(b.x) - i64::from(a.x),
        i64::from(b.z) - i64::from(a.z),
    ) {
        (0, -1) => Some((Side::N, Side::S)),
        (1, 0) => Some((Side::E, Side::W)),
        (0, 1) => Some((Side::S, Side::N)),
        (-1, 0) => Some((Side::W, Side::E)),
        _ => None,
    }
}

/// The rules restated without the kernel: see docs/FORMAL-VERIFICATION.md#connection-fixture.
pub fn reference(query: &Query) -> Answer {
    match query {
        Query::Heading {
            heading,
            turn,
            max,
            exits,
        } => {
            if *heading >= 32 || exits.iter().any(|&e| e >= 32) {
                return Answer::Invalid;
            }
            let requested = (*heading as i64 + i64::from(*turn)).rem_euclid(32) as u64;
            let arc = |e: u64| e.abs_diff(requested).min(32 - e.abs_diff(requested));
            let near: BTreeSet<_> = exits
                .iter()
                .copied()
                .filter(|&e| arc(e) <= u64::from(*max))
                .collect();
            let chosen = if exits.contains(&requested) {
                Some(requested)
            } else if near.len() == 1 {
                near.first().copied()
            } else {
                None
            };
            Answer::Heading { requested, chosen }
        }
        Query::Plan {
            reach,
            floors,
            boundaries,
            portals,
        } => {
            for (i, a) in floors.iter().enumerate() {
                for b in &floors[i + 1..] {
                    if a.id == b.id || (a.x, a.z, a.level) == (b.x, b.z, b.level) {
                        return Answer::Invalid;
                    }
                }
            }
            let find = |id: u64| floors.iter().find(|f| f.id == id);
            let mut faces = BTreeMap::new();
            for (id, &(node, side, face)) in (1..).zip(boundaries) {
                let Some(f) = find(node) else {
                    return Answer::Invalid;
                };
                if faces.insert(edge(f, side), (face, id)).is_some() {
                    return Answer::Invalid;
                }
            }
            if portals
                .iter()
                .any(|&(from, to)| find(from).is_none() || find(to).is_none())
            {
                return Answer::Invalid;
            }
            let mut links = Vec::new();
            for a in floors {
                for b in floors {
                    let Some((out, back)) = toward(a, b) else {
                        continue;
                    };
                    if a.level.abs_diff(b.level) > *reach as u16 {
                        continue;
                    }
                    let pair = [(a, out), (b, back)];
                    let faces = pair.iter().filter_map(|(floor, side)| {
                        faces
                            .get(&edge(floor, *side))
                            .map(|&(face, id)| (floor.level, face, id))
                    });
                    if faces.clone().any(|(_, face, _)| face == Face::Wall) {
                        continue;
                    }
                    let via = faces
                        .filter(|(_, face, _)| *face == Face::Door)
                        .min_by_key(|(level, _, _)| *level)
                        .map_or(Via::Walk, |(_, _, id)| Via::Door(id));
                    links.push((a.id, b.id, via));
                }
            }
            links.extend(portals.iter().map(|&(from, to)| (from, to, Via::Portal)));
            links.sort_unstable();
            Answer::Links(links)
        }
    }
}

/// The same query answered by the kernel: `Heading` and `continuation` for headings; real
/// Paint, SetBoundary and AddTransition commands, then `compile`, for plans. The kernel's
/// rejections of malformed plans answer `Invalid`; any other error is the adapter's fault.
pub fn kernel(query: &Query) -> Result<Answer, String> {
    match query {
        Query::Heading {
            heading,
            turn,
            max,
            exits,
        } => {
            let index = |h: u64| u8::try_from(h).ok().and_then(Heading::from_index);
            let (Some(start), Some(exits)) = (
                index(*heading),
                exits.iter().map(|&e| index(e)).collect::<Option<Vec<_>>>(),
            ) else {
                return Ok(Answer::Invalid);
            };
            let requested = Heading::normalized(i32::from(start.index()) + turn);
            Ok(Answer::Heading {
                requested: requested.index().into(),
                chosen: continuation(requested, exits, *max).map(|h| h.index().into()),
            })
        }
        Query::Plan {
            reach,
            floors,
            boundaries,
            portals,
        } => {
            let d = Dimensions::default();
            // This historical model comparison explicitly selects the fixture's
            // physical link allowance; its signed reach input is not the new default.
            let step_mm = reach * d.elevation_mm + d.elevation_mm / 2;
            let mut edits = vec![Edit::SetDimensions(Dimensions { step_mm, ..d })];
            edits.extend(
                floors
                    .iter()
                    .map(|f| Edit::Paint(NodeId(f.id), Cell::new(f.x, f.z, f.level))),
            );
            edits.extend(boundaries.iter().zip(1..).map(|(&(node, side, face), id)| {
                let side = match side {
                    Side::N => spatial::Side::North,
                    Side::E => spatial::Side::East,
                    Side::S => spatial::Side::South,
                    Side::W => spatial::Side::West,
                };
                let kind = match face {
                    Face::Wall => BoundaryKind::Wall,
                    Face::Door => BoundaryKind::Door,
                    Face::Open => BoundaryKind::Opening,
                };
                Edit::SetBoundary(
                    NodeId(node),
                    side,
                    Boundary {
                        id: BoundaryId(id),
                        kind,
                    },
                )
            }));
            edits.extend(portals.iter().zip(1..).map(|(&(from, to), id)| {
                Edit::AddTransition(Transition {
                    id: TransitionId(id),
                    from: NodeId(from),
                    to: NodeId(to),
                    kind: TransitionKind::Portal,
                })
            }));
            let map = match Dungeon::default().edited(&edits) {
                Ok(map) => map,
                Err(
                    EditError::DuplicateNode(_)
                    | EditError::Occupied(_)
                    | EditError::MissingNode(_)
                    | EditError::EdgeOccupied(_),
                ) => return Ok(Answer::Invalid),
                Err(e) => return Err(format!("the kernel refused {query:?}: {e:?}")),
            };
            let mut links = map
                .compile_with_ordinary_step_mm(step_mm)
                .links()
                .values()
                .map(|l| {
                    let via = match l.travel {
                        Travel::Walk => Via::Walk,
                        Travel::Door(id) => Via::Door(id.0),
                        Travel::Transition(TransitionKind::Portal) => Via::Portal,
                        Travel::Transition(TransitionKind::Stair) => {
                            return Err(format!("unexpected stair in {query:?}"))
                        }
                    };
                    Ok((l.from.0, l.to.0, via))
                })
                .collect::<Result<Vec<_>, String>>()?;
            links.sort_unstable();
            Ok(Answer::Links(links))
        }
    }
}
