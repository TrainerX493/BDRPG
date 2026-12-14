//! Physical finishes for ordinary neighbors. A ramp never adds a link.
use super::{collision::Solids, Block, Link, LinkId, Obstruction, Point, Traversal};
use crate::dungeon::{Dungeon, NodeId};
use crate::layout::SurfaceRef;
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
    TooSteep,
    /// A shape exists, independently of its physical traversal verdict.
    Inferred,
}

/// A wedge in meters. It rises along ascent from the lower face of bounds to the higher one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp {
    pub from: NodeId,
    pub to: NodeId,
    pub ascent: Side,
    pub bounds: Block,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkRoute {
    points: [Point; 4],
    len: usize,
}

impl WalkRoute {
    /// Foot positions in meters when returned by CompiledMap::walk_route.
    pub fn points(&self) -> &[[f64; 3]] {
        &self.points[..self.len]
    }

    pub(super) fn meters(mut self) -> Self {
        for point in &mut self.points[..self.len] {
            point[0] /= 1000.0;
            point[1] = (point[1] * 10.0).round() / 10_000.0;
            point[2] /= 1000.0;
        }
        self
    }

    fn flat(from: Point, to: Point) -> Self {
        Self {
            points: [from, to, to, to],
            len: 2,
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

fn axis_and_sign(side: Side) -> (usize, f64) {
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
    face: f64,
    axis: usize,
    sign: f64,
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
        Self {
            low,
            high,
            crest,
            face,
            axis,
            sign,
        }
    }
}

pub(super) fn walk_route(
    from: Cell,
    to: Cell,
    dimensions: Dimensions,
    subdivisions: u16,
    smooth: bool,
) -> WalkRoute {
    if from.level == to.level {
        return WalkRoute::flat(dimensions.center_mm(from), dimensions.center_mm(to));
    }
    let descending = from.level > to.level;
    let (lower, upper) = if descending { (to, from) } else { (from, to) };
    let Rise {
        low, high, crest, ..
    } = Rise::new(lower, upper, dimensions, subdivisions);
    let mut route = if smooth {
        WalkRoute {
            points: [low, crest, high, high],
            len: 3,
        }
    } else {
        let mut lift = crest;
        lift[1] = low[1];
        WalkRoute {
            points: [low, lift, crest, high],
            len: 4,
        }
    };
    if descending {
        route.points[..route.len].reverse();
    }
    route
}

/// The extra open plane in the body's expanded ramp solid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Incline {
    axis: usize,
    start: f64,
    crest: f64,
    low10: i64,
    high10: i64,
}

impl Incline {
    pub(super) fn bits(self) -> [u64; 5] {
        [
            self.axis as u64,
            self.start.to_bits(),
            self.crest.to_bits(),
            self.low10 as u64,
            self.high10 as u64,
        ]
    }

    /// Positive only below the highest ramp point inside the body footprint.
    pub(super) fn margin(self, p: Point) -> f64 {
        let delta = self.crest - self.start;
        let run2 = delta.abs() * 2.0;
        let u2 = (p[self.axis] - self.start) * delta.signum() * 2.0;
        let rise10 = self.high10 - self.low10;
        let y10 = (p[1] * 10.0).round() as i64;
        if y10 as f64 / 10.0 == p[1] {
            let above10 = y10 - self.low10;
            if u2.fract() == 0.0 && run2.fract() == 0.0 {
                return (u2 as i128 * i128::from(rise10) - run2 as i128 * i128::from(above10))
                    as f64;
            }
            return u2 * rise10 as f64 - run2 * above10 as f64;
        }
        // Legacy flights may have rational tread heights, not tenth-millimeter coordinates.
        u2 * rise10 as f64 - run2 * (p[1] * 10.0 - self.low10 as f64)
    }
}

#[derive(Default)]
pub(super) struct FloorGrades {
    pub(super) ramps: BTreeMap<NodeId, Ramp>,
    pub(super) statuses: BTreeMap<NodeId, SmoothUphillStatus>,
}

fn outgoing(links: &BTreeMap<LinkId, Link>, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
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

type LegacyFaces = BTreeSet<(NodeId, u8)>;

pub(super) fn legacy_faces(dungeon: &Dungeon) -> LegacyFaces {
    let floors = dungeon.floors();
    dungeon
        .stair_runs()
        .iter()
        .filter_map(|id| {
            let link = dungeon.transitions()[id];
            let side = direction(floors[&link.from], floors[&link.to])?;
            Some((link.from, side.heading().index()))
        })
        .collect()
}

pub(super) fn infer(
    dungeon: &Dungeon,
    links: &BTreeMap<LinkId, Link>,
    legacy_faces: &LegacyFaces,
    solids: &mut Solids,
) -> FloorGrades {
    use SmoothUphillStatus::*;
    let mut result = FloorGrades::default();
    let mut enabled = dungeon.smooth_uphill_tiles().peekable();
    if enabled.peek().is_none() {
        return result;
    }
    let dimensions = dungeon.dimensions();
    let subdivisions = dungeon.layout().subdivisions();
    let floors = dungeon.floors();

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
        let max_run2 = i64::from(dimensions.cell_mm - dimensions.body_width_mm);
        let status = if rising.next().is_some() {
            MultipleRises
        } else if !unique_on_face(dungeon, links, from, ascent)
            || !unique_on_face(dungeon, links, to, back)
        {
            Ambiguous
        } else if legacy_faces.contains(&(from, ascent.heading().index()))
            || legacy_faces.contains(&(to, back.heading().index()))
        {
            LegacyFlight
        } else if (upper10 - lower10) * 2 > max_run2 * 10 {
            TooSteep
        } else {
            let span = Rise::new(lower, upper, dimensions, subdivisions);
            let axis = span.axis;
            let toe = span.low[axis] + span.sign * f64::from(dimensions.body_width_mm) / 2.0;
            if (span.face - toe) * span.sign <= 0.0 {
                result.statuses.insert(from, TooSteep);
                continue;
            }
            let transverse = 2 - axis;
            let cross = floor_extent(lower, transverse, dimensions, subdivisions);
            let mut bounds = Block {
                min: span.low,
                max: span.high,
            };
            bounds.min[axis] = toe.min(span.face);
            bounds.max[axis] = toe.max(span.face);
            bounds.min[transverse] = cross[0];
            bounds.max[transverse] = cross[1];
            solids.insert_ramp(
                Obstruction::Surface(SurfaceRef::Floor(from)),
                bounds,
                Incline {
                    axis,
                    start: span.low[axis],
                    crest: span.crest[axis],
                    low10: lower10,
                    high10: upper10,
                },
            );
            bounds = bounds.meters();
            bounds.min[1] = dimensions.height(lower.level);
            bounds.max[1] = dimensions.height(upper.level);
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
    candidates: Vec<(NodeId, NodeId, Side)>,
) -> Vec<Block> {
    let dimensions = dungeon.dimensions();
    let subdivisions = dungeon.layout().subdivisions();
    let floors = dungeon.floors();
    candidates
        .into_iter()
        .filter_map(|(from, to, ascent)| {
            let key = LinkId::Neighbor(from, to);
            let back = ascent.opposite();
            if traversal[&key] != Traversal::Walk
                || traversal[&LinkId::Neighbor(to, from)] != Traversal::Walk
                || smooth(ramps, links[&key])
                || !unique_on_face(dungeon, links, from, ascent)
                || !unique_on_face(dungeon, links, to, back)
                || legacy_faces.contains(&(from, ascent.heading().index()))
                || legacy_faces.contains(&(to, back.heading().index()))
            {
                return None;
            }
            let (axis, sign) = axis_and_sign(ascent);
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
