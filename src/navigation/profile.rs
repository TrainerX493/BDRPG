//! Exact support for floor patches that meet at the authored centers.
use super::exact::{Fraction, Grid, Point, Scene, Shape};
use super::grade::{self, FloorGrades, Ramp, SmoothUphillStatus, WalkRoute};
use super::{Block, Obstruction};
use crate::dungeon::{Dungeon, NodeId};
use crate::layout::SurfaceRef;
use crate::metrics::Dimensions;
use crate::spatial::Cell;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Tile {
    axis: usize,
    rise: [i128; 2],
    flat: Option<Block>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Profiles {
    tiles: BTreeMap<NodeId, Tile>,
    runs: Vec<Ramp>,
}

fn axis(ramp: Ramp) -> (usize, i128) {
    let (axis, sign) = grade::axis_and_sign(ramp.ascent);
    (axis, sign as i128)
}

pub(super) fn remove_junctions(grades: &mut FloorGrades) {
    let mut axes = BTreeMap::<NodeId, u8>::new();
    for ramp in grades.ramps.values() {
        let mask = 1 << (axis(*ramp).0 / 2);
        *axes.entry(ramp.from).or_default() |= mask;
        *axes.entry(ramp.to).or_default() |= mask;
    }
    grades.ramps.retain(|id, ramp| {
        if axes[&ramp.from] == 3 || axes[&ramp.to] == 3 {
            grades.statuses.insert(*id, SmoothUphillStatus::Junction);
            false
        } else {
            true
        }
    });
}

fn rise(dungeon: &Dungeon, ramp: Ramp) -> i128 {
    let dims = dungeon.dimensions();
    i128::from(
        dims.height_mm10(dungeon.floors()[&ramp.to].level)
            - dims.height_mm10(dungeon.floors()[&ramp.from].level),
    )
}

pub(super) fn changed_surfaces(
    dungeon: &Dungeon,
    grades: &FloorGrades,
    grid: Grid,
) -> Vec<(Obstruction, Shape)> {
    let mut result = Vec::with_capacity(grades.ramps.len().saturating_mul(4));
    for (&owner, &ramp) in &grades.ramps {
        let (axis, sign) = axis(ramp);
        let rise = rise(dungeon, ramp);
        let cause = Obstruction::Surface(SurfaceRef::Floor(owner));
        for (at, side, dy) in [(ramp.from, sign, rise), (ramp.to, -sign, -rise)] {
            let cell = dungeon.floors()[&at];
            for delta in [0, dy] {
                result.push((cause, grid.half_floor(cell, axis, side, delta).0));
            }
        }
    }
    result
}

impl Profiles {
    pub(super) fn new(dungeon: &Dungeon, grades: &FloorGrades, grid: Grid) -> Self {
        let mut profiles = Self::default();
        let pitch = |ramp: Ramp| (ramp.ascent, rise(dungeon, ramp));
        let mut continuation = BTreeMap::new();
        for &ramp in grades.ramps.values() {
            let (axis, sign) = axis(ramp);
            let dy = rise(dungeon, ramp);
            for (owner, side, delta) in [(ramp.from, sign, dy), (ramp.to, -sign, -dy)] {
                let tile = profiles.tiles.entry(owner).or_insert(Tile {
                    axis,
                    rise: [0; 2],
                    flat: None,
                });
                debug_assert_eq!(tile.axis, axis);
                tile.rise[usize::from(side > 0)] = delta;
            }
            if grades
                .ramps
                .get(&ramp.to)
                .is_some_and(|&next| pitch(ramp) == pitch(next))
            {
                continuation.insert(ramp.to, ramp.from);
            }
        }
        for &ramp in grades.ramps.values() {
            if continuation.contains_key(&ramp.from) {
                continue;
            }
            let mut run = ramp;
            let grade = pitch(ramp);
            while let Some(next) = grades
                .ramps
                .get(&run.to)
                .filter(|next| pitch(**next) == grade)
            {
                run.to = next.to;
                for i in 0..3 {
                    run.bounds.min[i] = run.bounds.min[i].min(next.bounds.min[i]);
                    run.bounds.max[i] = run.bounds.max[i].max(next.bounds.max[i]);
                }
            }
            profiles.runs.push(run);
        }
        for (&id, tile) in &mut profiles.tiles {
            let cell = dungeon.floors()[&id];
            tile.flat = tile
                .rise
                .iter()
                .position(|&rise| rise == 0)
                .map(|i| grid.half_floor(cell, tile.axis, 2 * i as i128 - 1, 0).1);
        }
        profiles
    }

    pub(super) fn runs(&self) -> &[Ramp] {
        &self.runs
    }

    pub(super) fn flats(&self, id: NodeId) -> Option<&[Block]> {
        self.tiles.get(&id).map(|tile| tile.flat.as_slice())
    }

    pub(super) fn varies_on_face(&self, id: NodeId, normal_axis: usize) -> bool {
        self.tiles
            .get(&id)
            .is_some_and(|tile| tile.axis != normal_axis)
    }

    pub(super) fn solids(&self, grid: Grid, id: NodeId, cell: Cell) -> Option<[Shape; 2]> {
        let tile = self.tiles.get(&id)?;
        Some(std::array::from_fn(|i| {
            grid.half_floor(cell, tile.axis, 2 * i as i128 - 1, tile.rise[i])
                .0
        }))
    }

    pub(super) fn den(dims: Dimensions) -> i128 {
        2 * i128::from(dims.cell_mm)
    }

    pub(super) fn standing(
        &self,
        grid: Grid,
        dims: Dimensions,
        id: NodeId,
        cell: Cell,
    ) -> Option<Point> {
        let tile = self.tiles.get(&id)?;
        let mut point = grid.center(cell);
        point[1] = point[1] * Self::den(dims)
            + tile.rise[0].max(tile.rise[1]).max(0) * i128::from(dims.body_width_mm);
        Some(point)
    }

    pub(super) fn walk(
        &self,
        grid: Grid,
        dims: Dimensions,
        mut pair: [(NodeId, Cell); 2],
    ) -> Option<Walk> {
        if !pair.iter().any(|(id, _)| self.tiles.contains_key(id)) {
            return None;
        }
        let axis = if pair[0].1.x == pair[1].1.x { 2 } else { 0 };
        let mut origin = grid.center(pair[0].1);
        let other = grid.center(pair[1].1);
        let reverse = origin[axis] > other[axis];
        if reverse {
            pair.reverse();
            origin = other;
        }
        let den = Self::den(dims);
        let half = den / 2;
        let width = i128::from(dims.body_width_mm);
        // A centered cardinal walk only overlaps its two floor columns: body width < cell width.
        let mut support = Vec::with_capacity(8);
        for (i, (id, cell)) in pair.into_iter().enumerate() {
            let center = i as i128 * den;
            let floor = i128::from(dims.height_mm10(cell.level)) * den;
            let tile = self.tiles.get(&id);
            if let Some(tile) = tile.filter(|t| t.axis == axis) {
                for (j, rise) in tile.rise.into_iter().enumerate() {
                    let side = 2 * j as i128 - 1;
                    let face = center + side * half;
                    let slope = rise * side;
                    support_piece(
                        &mut support,
                        id,
                        [center.min(face), center.max(face)],
                        width,
                        floor - slope * center,
                        slope,
                    );
                }
            } else {
                let raised = tile.map_or(0, |t| t.rise[0].max(t.rise[1]).max(0)) * width;
                support_piece(
                    &mut support,
                    id,
                    [center - half, center + half],
                    width,
                    floor + raised,
                    0,
                );
            }
        }
        let mut knots = vec![0, den];
        knots.extend(
            support
                .iter()
                .flat_map(|l| l.domain)
                .filter(|p| (0..den).contains(p)),
        );
        knots.sort_unstable();
        knots.dedup();
        let mut legs = Vec::new();
        let mut previous = None::<(Point, NodeId)>;
        let point = |at, y| {
            let mut p = origin;
            p[axis] += grid.half_mm_units(at);
            p[1] = y;
            p
        };
        for span in knots.windows(2) {
            let [a, b] = [span[0], span[1]];
            let active: Vec<_> = support
                .iter()
                .filter(|l| l.domain[0] <= a && b <= l.domain[1])
                .map(|line| (line.id, [line.at(a), line.at(b)]))
                .collect();
            let mut tops = upper_envelope(&active);
            tops.sort_unstable_by_key(|p| p.2[0]);
            for (id, y, range) in tops {
                let (p, q) = (point(a, y[0]), point(b, y[1]));
                if range[0] == Fraction::ZERO {
                    if let Some((old, old_id)) = previous.filter(|(old, _)| old[1] != p[1]) {
                        debug_assert_eq!(old[axis], p[axis]);
                        let higher = if old[1] > p[1] { old_id } else { id };
                        let too_high = (old[1] - p[1]).abs() > i128::from(dims.step_mm10()) * den;
                        legs.push(Leg {
                            a: old,
                            b: p,
                            range: [Fraction::ZERO, Fraction::ONE],
                            too_high: too_high
                                .then_some(Obstruction::Surface(SurfaceRef::Floor(higher))),
                        });
                    }
                }
                legs.push(Leg {
                    a: p,
                    b: q,
                    range,
                    too_high: None,
                });
                if range[1] == Fraction::ONE {
                    previous = Some((q, id));
                }
            }
        }
        debug_assert!(!legs.is_empty());
        Some(Walk {
            legs,
            den,
            grid,
            axis,
            reverse,
        })
    }
}

#[derive(Clone, Copy)]
struct Line {
    id: NodeId,
    domain: [i128; 2],
    intercept: i128,
    slope: i128,
}

impl Line {
    fn at(self, x: i128) -> i128 {
        self.intercept + self.slope * x
    }
}

fn support_piece(
    lines: &mut Vec<Line>,
    id: NodeId,
    [lo, hi]: [i128; 2],
    width: i128,
    intercept: i128,
    slope: i128,
) {
    let domain = [lo - width, hi + width];
    let line = |domain, intercept, slope| Line {
        id,
        domain,
        intercept,
        slope,
    };
    if slope < 0 {
        lines.push(line([domain[0], lo + width], intercept + slope * lo, 0));
        lines.push(line(
            [lo + width, domain[1]],
            intercept - slope * width,
            slope,
        ));
    } else if slope > 0 {
        lines.push(line(
            [domain[0], hi - width],
            intercept + slope * width,
            slope,
        ));
        lines.push(line([hi - width, domain[1]], intercept + slope * hi, 0));
    } else {
        lines.push(line(domain, intercept, slope));
    }
}

type EnvelopeLeg = (NodeId, [i128; 2], [Fraction; 2]);

// Keep fractional switches as bounds on full affine legs, not rounded positions.
fn upper_envelope(lines: &[(NodeId, [i128; 2])]) -> Vec<EnvelopeLeg> {
    let mut result = Vec::with_capacity(lines.len());
    'line: for (i, &(id, y)) in lines.iter().enumerate() {
        let [mut lo, mut hi] = [Fraction::ZERO, Fraction::ONE];
        for (j, &(_, z)) in lines.iter().enumerate() {
            let (a, b) = (y[0] - z[0], y[1] - z[1]);
            match (a < 0, b < 0) {
                (true, true) => continue 'line,
                (true, false) => lo = lo.max(Fraction((-a) as u128, (b - a) as u128)),
                (false, true) => hi = hi.min(Fraction(a as u128, (a - b) as u128)),
                _ if a == 0 && b == 0 && j < i => continue 'line,
                _ => {}
            }
        }
        if lo < hi {
            result.push((id, y, [lo, hi]));
        }
    }
    result
}

struct Leg {
    a: Point,
    b: Point,
    range: [Fraction; 2],
    too_high: Option<Obstruction>,
}

pub(super) struct Walk {
    legs: Vec<Leg>,
    den: i128,
    grid: Grid,
    axis: usize,
    reverse: bool,
}

impl Walk {
    pub(super) fn obstruction(&self, scene: &Scene) -> Option<Obstruction> {
        let clipped = |a, b, range| scene.clipped_segment(a, b, self.den, range);
        #[cfg(test)]
        let clipped = |a, b, range| {
            let obstruction = clipped(a, b, range);
            super::profile_sweep_trace::clipped_segment(a, b, self.den, range, obstruction);
            obstruction
        };
        let sweep = |leg: &Leg, a, b, range| {
            if let Some(refusal) = leg.too_high {
                scene.segment(a, a, self.den).or(Some(refusal))
            } else {
                clipped(a, b, range)
            }
        };
        if self.reverse {
            let inv = |f: Fraction| Fraction(f.1 - f.0, f.1);
            self.legs
                .iter()
                .rev()
                .find_map(|leg| sweep(leg, leg.b, leg.a, [inv(leg.range[1]), inv(leg.range[0])]))
        } else {
            self.legs
                .iter()
                .find_map(|leg| sweep(leg, leg.a, leg.b, leg.range))
        }
    }

    pub(super) fn route(&self) -> WalkRoute {
        let sample = |leg: &Leg, t: Fraction| {
            if t == Fraction::ONE {
                return self.grid.meters(leg.b, self.den);
            }
            let p = self.grid.meters(leg.a, self.den);
            if t == Fraction::ZERO {
                return p;
            }
            let d = self
                .grid
                .meters(std::array::from_fn(|i| leg.b[i] - leg.a[i]), self.den);
            std::array::from_fn(|i| p[i] + d[i] * t.as_f64())
        };
        let mut points = Vec::with_capacity(self.legs.len() + 1);
        let mut heading = None;
        for leg in &self.legs {
            let dx = leg.b[self.axis] - leg.a[self.axis];
            let dy = leg.b[1] - leg.a[1];
            let straight = heading.is_some_and(|(x, y)| {
                dx * y == dy * x && (dx != 0 || dy.signum() == i128::signum(y))
            });
            if !straight {
                points.push(sample(leg, leg.range[0]));
            }
            heading = Some((dx, dy));
        }
        let last = self
            .legs
            .last()
            .expect("cardinal route covers at least one leg");
        points.push(sample(last, last.range[1]));
        if self.reverse {
            points.reverse();
        }
        WalkRoute::profiled(points)
    }
}
