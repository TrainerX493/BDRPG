//! Physical finishes for ordinary neighbors. A ramp never adds a link.
use super::{Block, Link, LinkId, Point, Travel, Traversal};
use crate::chunked::Chunked;
use crate::dungeon::{Dungeon, NodeId};
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Side};
use std::cmp::Ordering::{Equal, Greater, Less};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SmoothUphillStatus {
    Off,
    NoRise,
    MultipleRises,
    Ambiguous,
    LegacyFlight,
    Junction,
    TooSteep,
    /// A shape exists, independently of its physical traversal verdict.
    Inferred,
}

/// A planar surface in meters, rising along ascent between authored centers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp {
    pub from: NodeId,
    pub to: NodeId,
    pub ascent: Side,
    pub bounds: Block,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WalkRoute {
    ordinary: ([Point; 4], usize),
    profiled: Option<Box<[Point]>>,
}

impl WalkRoute {
    /// Body-base positions in meters when returned by CompiledMap::walk_route.
    pub fn points(&self) -> &[[f64; 3]] {
        self.profiled
            .as_deref()
            .unwrap_or(&self.ordinary.0[..self.ordinary.1])
    }

    pub(super) fn meters(mut self) -> Self {
        let (points, len) = &mut self.ordinary;
        for point in &mut points[..*len] {
            point[0] /= 1000.0;
            point[1] = (point[1] * 10.0).round() / 10_000.0;
            point[2] /= 1000.0;
        }
        self
    }

    fn flat(from: Point, to: Point) -> Self {
        Self {
            ordinary: ([from, to, to, to], 2),
            profiled: None,
        }
    }

    pub(super) fn profiled(points: Vec<Point>) -> Self {
        Self {
            ordinary: ([[0.; 3]; 4], 0),
            profiled: Some(points.into_boxed_slice()),
        }
    }
}

fn direction(from: Cell, to: Cell) -> Option<Side> {
    match (to.x.cmp(&from.x), to.z.cmp(&from.z)) {
        (Equal, Less) => Some(Side::North),
        (Greater, Equal) => Some(Side::East),
        (Equal, Greater) => Some(Side::South),
        (Less, Equal) => Some(Side::West),
        _ => None,
    }
}

pub(super) fn axis_and_sign(side: Side) -> (usize, f64) {
    match side {
        Side::North => (2, -1.0),
        Side::East => (0, 1.0),
        Side::South => (2, 1.0),
        Side::West => (0, -1.0),
    }
}

fn floor_extent(cell: Cell, axis: usize, dimensions: Dimensions, subdivisions: u16) -> [f64; 2] {
    let coord = if axis == 0 { cell.x } else { cell.z };
    let step = i64::from(subdivisions);
    let scale = f64::from(dimensions.cell_mm) / f64::from(subdivisions);
    [i64::from(coord) * step, (i64::from(coord) + 1) * step].map(|n| n as f64 * scale)
}

struct Rise {
    low: Point,
    high: Point,
    crest: Point,
}

impl Rise {
    fn new(lower: Cell, upper: Cell, dimensions: Dimensions, subdivisions: u16) -> Self {
        let side = direction(lower, upper).expect("a grade joins cardinal neighbors");
        let (axis, sign) = axis_and_sign(side);
        let low = dimensions.center_mm(lower);
        let high = dimensions.center_mm(upper);
        let faces = floor_extent(upper, axis, dimensions, subdivisions);
        let face = faces[usize::from(sign < 0.0)];
        let mut crest = low;
        crest[axis] = face - sign * f64::from(dimensions.body_width_mm) / 2.0;
        crest[1] = high[1];
        Self { low, high, crest }
    }
}

pub(super) fn walk_route(
    from: Cell,
    to: Cell,
    dimensions: Dimensions,
    subdivisions: u16,
) -> WalkRoute {
    if from.level == to.level {
        return WalkRoute::flat(dimensions.center_mm(from), dimensions.center_mm(to));
    }
    let descending = from.level > to.level;
    let (lower, upper) = if descending { (to, from) } else { (from, to) };
    let Rise {
        low, high, crest, ..
    } = Rise::new(lower, upper, dimensions, subdivisions);
    let mut lift = crest;
    lift[1] = low[1];
    let mut route = WalkRoute {
        ordinary: ([low, lift, crest, high], 4),
        profiled: None,
    };
    if descending {
        route.ordinary.0.reverse();
    }
    route
}

#[derive(Default)]
pub(super) struct FloorGrades {
    pub(super) ramps: BTreeMap<NodeId, Ramp>,
    pub(super) statuses: BTreeMap<NodeId, SmoothUphillStatus>,
}

pub(super) fn outgoing(
    links: &BTreeMap<LinkId, Link>,
    id: NodeId,
) -> impl Iterator<Item = NodeId> + '_ {
    links
        .range(LinkId::Neighbor(id, NodeId(0))..=LinkId::Neighbor(id, NodeId(u64::MAX)))
        .map(|(_, link)| link.to)
}

fn unique_on_face(
    dungeon: &Dungeon,
    links: &BTreeMap<LinkId, Link>,
    from: NodeId,
    side: Side,
) -> bool {
    let at = dungeon.floors()[&from];
    outgoing(links, from)
        .filter(|&other| direction(at, dungeon.floors()[&other]) == Some(side))
        .take(2)
        .count()
        == 1
}

/// Whether one floor stands behind a wall on this side, and no other floor
/// joins it there.
fn only_walled(
    floors: &Chunked<NodeId, Cell>,
    links: &BTreeMap<LinkId, Link>,
    walled: &BTreeSet<(NodeId, NodeId)>,
    from: NodeId,
    side: Side,
) -> bool {
    let there = |to: &NodeId| direction(floors[&from], floors[to]) == Some(side);
    !outgoing(links, from).any(|to| there(&to))
        && walled
            .range((from, NodeId(0))..=(from, NodeId(u64::MAX)))
            .filter(|(_, to)| there(to))
            .count()
            == 1
}

/// Neighbors at different heights that are close enough for an ordinary step.
pub(super) struct Steps<'a> {
    /// From the lower floor to the higher one, linked or walled.
    pub faces: Vec<(NodeId, NodeId, Side)>,
    /// Those that a wall keeps from being linked, in both directions.
    pub walled: &'a BTreeSet<(NodeId, NodeId)>,
}

type LegacyFaces = BTreeSet<(NodeId, u8)>;

pub(super) fn legacy_faces(dungeon: &Dungeon) -> LegacyFaces {
    let floors = dungeon.floors();
    dungeon
        .stair_runs()
        .iter()
        .filter_map(|id| {
            let link = dungeon.transitions()[id];
            let side = direction(floors[&link.from], floors[&link.to])?;
            Some([
                (link.from, side.heading().index()),
                (link.to, side.opposite().heading().index()),
            ])
        })
        .flatten()
        .collect()
}

pub(super) fn infer(
    dungeon: &Dungeon,
    links: &BTreeMap<LinkId, Link>,
    legacy_faces: &LegacyFaces,
) -> FloorGrades {
    use SmoothUphillStatus::*;
    let mut result = FloorGrades::default();
    let mut enabled = dungeon.smooth_uphill_tiles().peekable();
    if enabled.peek().is_none() {
        return result;
    }
    let dimensions = dungeon.dimensions();
    let floors = dungeon.floors();
    let legacy_landings: BTreeSet<_> = dungeon
        .stair_runs()
        .iter()
        .flat_map(|id| {
            let t = dungeon.transitions()[id];
            [t.from, t.to]
        })
        .collect();

    for from in enabled {
        let lower = floors[&from];
        let mut rising = outgoing(links, from).filter(|&to| floors[&to].level > lower.level);
        let Some(to) = rising.next() else {
            result.statuses.insert(from, NoRise);
            continue;
        };
        let upper = floors[&to];
        let ascent = direction(lower, upper).expect("ordinary link is cardinal");
        let back = ascent.opposite();
        let lower10 = dimensions.height_mm10(lower.level);
        let upper10 = dimensions.height_mm10(upper.level);
        let status = if rising.next().is_some() {
            MultipleRises
        } else if !unique_on_face(dungeon, links, from, ascent)
            || !unique_on_face(dungeon, links, to, back)
        {
            Ambiguous
        } else if legacy_faces.contains(&(from, ascent.heading().index()))
            || legacy_faces.contains(&(to, back.heading().index()))
            || legacy_landings.contains(&from)
            || legacy_landings.contains(&to)
        {
            LegacyFlight
        } else if upper10 - lower10 > i64::from(dimensions.cell_mm) * 10 {
            TooSteep
        } else {
            let low = dimensions.center(lower);
            let high = dimensions.center(upper);
            let (axis, _) = axis_and_sign(ascent);
            let cross = 2 - axis;
            let mut min = std::array::from_fn(|i| low[i].min(high[i]));
            let mut max = std::array::from_fn(|i| low[i].max(high[i]));
            let cross_cell = i64::from(if cross == 0 { lower.x } else { lower.z });
            let width = i64::from(dimensions.cell_mm);
            min[cross] = (cross_cell * width) as f64 / 1000.0;
            max[cross] = ((cross_cell + 1) * width) as f64 / 1000.0;
            let bounds = Block { min, max };
            result.ramps.insert(
                from,
                Ramp {
                    from,
                    to,
                    ascent,
                    bounds,
                },
            );
            Inferred
        };
        result.statuses.insert(from, status);
    }
    result
}

pub(super) fn step_risers(
    dungeon: &Dungeon,
    links: &BTreeMap<LinkId, Link>,
    traversal: &BTreeMap<LinkId, Traversal>,
    ramps: &BTreeMap<NodeId, Ramp>,
    legacy_faces: &LegacyFaces,
    profiles: &super::profile::Profiles,
    steps: Steps<'_>,
) -> Vec<Block> {
    let dimensions = dungeon.dimensions();
    let subdivisions = dungeon.layout().subdivisions();
    let floors = dungeon.floors();
    let ramped: BTreeSet<_> = ramps
        .values()
        .flat_map(|ramp| [ramp.from, ramp.to])
        .collect();
    let walled = steps.walled;
    steps
        .faces
        .into_iter()
        .filter_map(|(from, to, ascent)| {
            let key = LinkId::Neighbor(from, to);
            let back = ascent.opposite();
            let (axis, sign) = axis_and_sign(ascent);
            // Two kinds of step keep their front even where the climb is blocked:
            // one with a door on it, often blocked by the door's own head, and one
            // at the end of a ramp, where most climbs are too high for the body.
            let beside_ramp = ramped.contains(&from) || ramped.contains(&to);
            // A wall leaves no link at all, but stands on its own floor and may
            // show the gap below it.
            let wall = walled.contains(&(from, to));
            let clear = |key| {
                beside_ramp
                    || traversal[&key] == Traversal::Walk
                    || matches!(links[&key].travel, Travel::Door(_))
            };
            let shown = if wall {
                only_walled(floors, links, walled, from, ascent)
                    && only_walled(floors, links, walled, to, back)
            } else {
                clear(key)
                    && clear(LinkId::Neighbor(to, from))
                    && !smooth(ramps, links[&key])
                    && unique_on_face(dungeon, links, from, ascent)
                    && unique_on_face(dungeon, links, to, back)
            };
            if !shown
                || profiles.varies_on_face(from, axis)
                || profiles.varies_on_face(to, axis)
                || legacy_faces.contains(&(from, ascent.heading().index()))
                || legacy_faces.contains(&(to, back.heading().index()))
            {
                return None;
            }
            let lower = floors[&from];
            let upper = floors[&to];
            let cross = 2 - axis;
            let faces = floor_extent(upper, axis, dimensions, subdivisions);
            let face = faces[usize::from(sign < 0.0)] / 1000.0;
            let [low, high] =
                floor_extent(lower, cross, dimensions, subdivisions).map(|n| n / 1000.0);
            let mut min = [0.0, dimensions.height(lower.level), 0.0];
            let mut max = [0.0, dimensions.height(upper.level), 0.0];
            min[axis] = face;
            max[axis] = face;
            min[cross] = low;
            max[cross] = high;
            Some(Block { min, max })
        })
        .collect()
}

pub(super) fn smooth(ramps: &BTreeMap<NodeId, Ramp>, link: Link) -> bool {
    ramps.get(&link.from).is_some_and(|r| r.to == link.to)
        || ramps.get(&link.to).is_some_and(|r| r.to == link.from)
}
