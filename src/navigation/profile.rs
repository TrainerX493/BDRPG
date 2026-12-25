//! Exact support for floor patches that meet at the authored centers.
use super::exact::{Fraction, Grid, Point, Scene, Shape};
use super::grade::{self, FloorGrades, Ramp, SmoothUphillStatus, WalkRoute};
use super::{Block, Obstruction};
use crate::dungeon::{Dungeon, NodeId};
use crate::layout::SurfaceRef;
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Side};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Tile {
    // Twice the height above the center in tenths of a mm, indexed by X-/+, Z-/+.
    rise: [i128; 4],
    corners: [[i128; 2]; 2],
    flat: Option<Block>,
}

impl Tile {
    fn axis(&self) -> Option<usize> {
        [0, 2].into_iter().find(|&axis| {
            let cross = 2 - axis;
            self.rise[cross..=cross + 1] == [0, 0]
                && (0..2).all(|i| self.edge(axis, i) == [self.rise[axis + i]; 2])
        })
    }

    fn edge(&self, axis: usize, i: usize) -> [i128; 2] {
        if axis == 0 {
            self.corners[i]
        } else {
            [self.corners[0][i], self.corners[1][i]]
        }
    }

    fn highest(&self) -> i128 {
        self.rise
            .iter()
            .chain(self.corners.iter().flatten())
            .copied()
            .max()
            .unwrap()
            .max(0)
    }

    fn pieces(
        &self,
        lines: &mut Vec<Line>,
        id: NodeId,
        axis: usize,
        center: i128,
        dims: Dimensions,
        floor: i128,
    ) {
        let half = i128::from(dims.cell_mm);
        let width = i128::from(dims.body_width_mm);
        let mut add = |i: usize, lo: i128, hi: i128, base: i128, slope: i128| {
            let side = 2 * i as i128 - 1;
            let ends = [center + side * lo, center + side * hi];
            support_piece(
                lines,
                id,
                [ends[0].min(ends[1]), ends[0].max(ends[1])],
                width,
                floor + base - side * slope * center,
                side * slope,
            );
        };
        if let Some(along) = self.axis() {
            if along != axis {
                support_piece(
                    lines,
                    id,
                    [center - half, center + half],
                    width,
                    floor + self.highest() * width,
                    0,
                );
            } else {
                for i in 0..2 {
                    add(i, 0, half, 0, self.rise[axis + i]);
                }
            }
            return;
        }
        // Clip the fan to the centered walking strip. Its extrema are on the
        // centerline, the two edges of the footprint or a diagonal between facets.
        for i in 0..2 {
            let r = self.rise[axis + i];
            add(i, 0, half, 0, r);
            for (j, c) in self.edge(axis, i).into_iter().enumerate() {
                let p = self.rise[2 - axis + j];
                add(i, 0, width, 0, c);
                add(i, 0, width, p * width, c - p);
                add(i, width, half, (c - r) * width, r);
            }
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Profiles {
    tiles: BTreeMap<NodeId, Tile>,
    steps: BTreeSet<(NodeId, NodeId)>,
    runs: Vec<Ramp>,
    facets: Vec<Facet>,
}

/// A triangle from the floor center to a side midpoint and its adjacent corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facet {
    pub floor: NodeId,
    pub points: [[f64; 3]; 3],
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
    grades.ramps.retain(|&(from, to), _| {
        if axes[&from] == 3 || axes[&to] == 3 {
            grades.statuses.insert(from, SmoothUphillStatus::Junction);
            false
        } else {
            true
        }
    });
}

type Corner = (NodeId, [usize; 2]);

fn join_corners(
    dungeon: &Dungeon,
    tiles: &mut BTreeMap<NodeId, Tile>,
    mut joins: BTreeMap<Corner, Vec<Corner>>,
) {
    // Only ramp-connected corners share a height. Floors directly above and
    // below the junction, and walls meeting it, must not enter the average.
    let height = |id| {
        i128::from(
            dungeon
                .dimensions()
                .height_mm10(dungeon.floors()[&id].level),
        )
    };
    while let Some((&start, _)) = joins.first_key_value() {
        let mut group = Vec::new();
        let mut stack = vec![start];
        let (mut low, mut high) = (height(start.0), height(start.0));
        while let Some(corner) = stack.pop() {
            if let Some(others) = joins.remove(&corner) {
                stack.extend(others);
                group.push(corner);
                let y = height(corner.0);
                low = low.min(y);
                high = high.max(y);
            }
        }
        for (id, [x, z]) in group {
            tiles.get_mut(&id).unwrap().corners[x][z] = low + high - 2 * height(id);
        }
    }
}

impl Profiles {
    pub(super) fn new(dungeon: &Dungeon, grades: &mut FloorGrades, grid: Grid) -> Self {
        let mut profiles = Self {
            steps: std::mem::take(&mut grades.steps),
            ..Self::default()
        };
        let mut joins = BTreeMap::<Corner, Vec<Corner>>::new();
        let mut uphill = BTreeMap::new();
        for &ramp in grades.ramps.values() {
            let (axis, sign) = axis(ramp);
            let dims = dungeon.dimensions();
            let dy = i128::from(
                dims.height_mm10(dungeon.floors()[&ramp.to].level)
                    - dims.height_mm10(dungeon.floors()[&ramp.from].level),
            );
            let i = usize::from(sign > 0);
            uphill.insert((ramp.from, axis + i), ramp);
            for (owner, end, delta) in [(ramp.from, i, dy), (ramp.to, 1 - i, -dy)] {
                profiles.tiles.entry(owner).or_default().rise[axis + end] = delta;
            }
            for j in 0..2 {
                let corner = |i| if axis == 0 { [i, j] } else { [j, i] };
                let a = (ramp.from, corner(i));
                let b = (ramp.to, corner(1 - i));
                joins.entry(a).or_default().push(b);
                joins.entry(b).or_default().push(a);
            }
        }
        join_corners(dungeon, &mut profiles.tiles, joins);
        for (&id, tile) in &mut profiles.tiles {
            let cell = dungeon.floors()[&id];
            if let Some(axis) = tile.axis() {
                tile.flat = (0..2)
                    .find(|&i| tile.rise[axis + i] == 0)
                    .map(|i| grid.half_floor(cell, axis, 2 * i as i128 - 1, 0).1);
            } else {
                for (.., points) in grid.fan(cell, tile.rise, tile.corners) {
                    profiles.facets.push(Facet { floor: id, points });
                }
            }
        }
        let planar = |id| profiles.tiles[&id].axis().is_some();
        let next = |ramp: Ramp| {
            let (axis, sign) = axis(ramp);
            let dir = axis + usize::from(sign > 0);
            let other = *uphill.get(&(ramp.to, dir))?;
            (planar(ramp.to)
                && profiles.tiles[&ramp.from].rise[dir] == profiles.tiles[&ramp.to].rise[dir])
                .then_some(other)
        };
        let continuation: BTreeSet<_> = grades
            .ramps
            .values()
            .filter_map(|r| next(*r).map(|r| r.from))
            .collect();
        for &ramp in grades.ramps.values() {
            if continuation.contains(&ramp.from) {
                continue;
            }
            let mut run = ramp;
            let mut last = ramp;
            while let Some(other) = next(last) {
                run.to = other.to;
                for i in 0..3 {
                    run.bounds.min[i] = run.bounds.min[i].min(other.bounds.min[i]);
                    run.bounds.max[i] = run.bounds.max[i].max(other.bounds.max[i]);
                }
                last = other;
            }
            // A fan already covers its entire tile. Clip the planar run at the shared face.
            let (axis, sign) = axis(ramp);
            for (id, part, from) in [(run.from, ramp, true), (run.to, last, false)] {
                if !planar(id) {
                    let end = if from == (sign > 0) {
                        &mut run.bounds.min
                    } else {
                        &mut run.bounds.max
                    };
                    end[axis] = (part.bounds.max[axis] + part.bounds.min[axis]) * 0.5;
                    let y = (part.bounds.max[1] + part.bounds.min[1]) * 0.5;
                    if from {
                        run.bounds.min[1] = y;
                    } else {
                        run.bounds.max[1] = y;
                    }
                }
            }
            if run.bounds.min[axis] < run.bounds.max[axis] {
                profiles.runs.push(run);
            }
        }
        profiles
    }

    pub(super) fn runs(&self) -> &[Ramp] {
        &self.runs
    }
    pub(super) fn facets(&self) -> &[Facet] {
        &self.facets
    }

    pub(super) fn floors(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.tiles.keys().copied()
    }

    pub(super) fn flats(&self, id: NodeId) -> Option<&[Block]> {
        self.tiles.get(&id).map(|tile| tile.flat.as_slice())
    }

    pub(super) fn midpoint(&self, id: NodeId, side: Side) -> f64 {
        let (axis, sign) = grade::axis_and_sign(side);
        self.tiles.get(&id).map_or(0., |t| {
            t.rise[axis + usize::from(sign > 0.)] as f64 / 20000.
        })
    }

    pub(super) fn edge(&self, id: NodeId, side: Side) -> Option<[f64; 2]> {
        let tile = self.tiles.get(&id)?;
        let (axis, sign) = grade::axis_and_sign(side);
        let i = usize::from(sign > 0.);
        let edge = tile.edge(axis, i);
        (tile.rise[axis + i] == 0 && edge != [0; 2]).then(|| edge.map(|v| v as f64 / 20000.))
    }

    pub(super) fn solids(
        &self,
        grid: Grid,
        id: NodeId,
        cell: Cell,
        changed: &mut Vec<(Obstruction, Shape)>,
    ) -> Option<Vec<Shape>> {
        let tile = self.tiles.get(&id)?;
        let source = Obstruction::Surface(SurfaceRef::Floor(id));
        let mut shapes = Vec::new();
        if let Some(axis) = tile.axis() {
            for i in 0..2 {
                let side = 2 * i as i128 - 1;
                let rise = tile.rise[axis + i];
                let shape = grid.half_floor(cell, axis, side, rise).0;
                if rise != 0 {
                    changed.push((source, grid.half_floor(cell, axis, side, 0).0));
                    changed.push((source, shape));
                }
                shapes.push(shape);
            }
        } else {
            for side in [-1, 1] {
                changed.push((source, grid.half_floor(cell, 0, side, 0).0));
            }
            for (shape, _) in grid.fan(cell, tile.rise, tile.corners) {
                changed.push((source, shape));
                shapes.push(shape);
            }
        }
        Some(shapes)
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
        point[1] = point[1] * Self::den(dims) + tile.highest() * i128::from(dims.body_width_mm);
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
        let [(a, from), (b, to)] = pair;
        let y = |cell: Cell| i128::from(dims.height_mm10(cell.level)) * den;
        let flat = |id, i| {
            self.tiles
                .get(&id)
                .is_none_or(|tile| tile.edge(axis, i) == [0, 0] && tile.rise[axis + i] == 0)
        };
        let lift = (self.steps.contains(&(a.min(b), a.max(b))) && flat(a, 1) && flat(b, 0))
            .then_some((
                if from.level < to.level {
                    half - width
                } else {
                    half + width
                },
                [(a, y(from)), (b, y(to))],
            ));
        // A centered cardinal walk only overlaps its two floor columns: body width < cell width.
        let mut support = Vec::with_capacity(8);
        for (i, (id, cell)) in pair.into_iter().enumerate() {
            let center = i as i128 * den;
            let floor = i128::from(dims.height_mm10(cell.level)) * den;
            if let Some(tile) = self.tiles.get(&id) {
                tile.pieces(&mut support, id, axis, center, dims, floor);
            } else {
                support_piece(
                    &mut support,
                    id,
                    [center - half, center + half],
                    width,
                    floor,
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
                        // Only the authored flat Step can use ordinary admission. A jump
                        // caused by a slope under the footprint still has the physical limit.
                        let too_high = (old[1] - p[1]).abs() > i128::from(dims.step_mm10()) * den
                            && lift != Some((a, [(old_id, old[1]), (id, p[1])]));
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
