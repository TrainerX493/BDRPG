//! Exact contact for graded routes and wedges. X/Z use millimeters times the even
//! subgrid density. Y is in tenths of a millimeter, divided by a common denominator
//! where needed: 2 for half floors, twice the cell width for profile legs.

use super::{Block, Obstruction};
use crate::layout::Surface;
use crate::metrics::Dimensions;
use crate::spatial::Cell;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

pub(super) type Point = [i128; 3];

pub(super) struct Walk {
    points: [Point; 4],
    len: usize,
}

impl Walk {
    pub(super) fn points(&self) -> &[Point] {
        &self.points[..self.len]
    }
}

#[derive(Clone, Copy)]
pub(super) struct Grid {
    density: i128,
    dimensions: Dimensions,
}

impl Grid {
    pub(super) fn new(dimensions: Dimensions, density: u16) -> Self {
        Self {
            density: i128::from(density),
            dimensions,
        }
    }

    pub(super) fn center(self, cell: Cell) -> Point {
        let center = |coordinate| {
            (2 * i128::from(coordinate) + 1)
                * i128::from(self.dimensions.cell_mm)
                * (self.density / 2)
        };
        [
            center(cell.x),
            i128::from(self.dimensions.height_mm10(cell.level)),
            center(cell.z),
        ]
    }

    fn half_width(self) -> i128 {
        i128::from(self.dimensions.body_width_mm) * (self.density / 2)
    }

    fn half_mm(self, value: f64) -> i128 {
        // Walls and jambs use exact halves.
        let doubled = value * 2.0;
        debug_assert_eq!(doubled, doubled as i64 as f64);
        i128::from(doubled as i64) * (self.density / 2)
    }

    fn vertex(self, point: [f64; 3], y: i64) -> Point {
        [
            self.half_mm(point[0]),
            i128::from(y),
            self.half_mm(point[2]),
        ]
    }

    pub(super) fn block(self, block: Block, bottom: i64, top: i64) -> Shape {
        self.expand(
            self.vertex(block.min, bottom),
            self.vertex(block.max, top),
            1,
            None,
        )
    }

    pub(super) fn surface(self, surface: Surface) -> Shape {
        let y = i128::from(self.dimensions.height_mm10(surface.level));
        let edge = |v| i128::from(v) * i128::from(self.dimensions.cell_mm);
        let [a, b] = surface.min.map(edge);
        let [c, d] = surface.max.map(edge);
        self.expand([a, y, b], [c, y, d], 1, None)
    }

    pub(super) fn crest(self, low: Point, high: Point, axis: usize, sign: i128) -> Point {
        let mut point = low;
        point[axis] +=
            sign * (i128::from(self.dimensions.cell_mm) * self.density / 2 - self.half_width());
        point[1] = high[1];
        point
    }

    pub(super) fn walk(self, from: Cell, to: Cell) -> Walk {
        if from.level == to.level {
            let a = self.center(from);
            let b = self.center(to);
            return Walk {
                points: [a, b, b, b],
                len: 2,
            };
        }
        let descending = from.level > to.level;
        let (low, high) = if descending {
            (self.center(to), self.center(from))
        } else {
            (self.center(from), self.center(to))
        };
        let axis = if low[0] != high[0] { 0 } else { 2 };
        let top = self.crest(low, high, axis, (high[axis] - low[axis]).signum());
        let mut lift = top;
        lift[1] = low[1];
        let mut route = Walk {
            points: [low, lift, top, high],
            len: 4,
        };
        if descending {
            route.points[..route.len].reverse();
        }
        route
    }

    pub(super) fn half_mm_units(self, doubled: i128) -> i128 {
        doubled * (self.density / 2)
    }

    pub(super) fn meters(self, point: Point, den: i128) -> [f64; 3] {
        let horizontal = |v| (v / (self.density / 2)) as f64 / 2000.0;
        [
            horizontal(point[0]),
            point[1] as f64 / (den * 10_000) as f64,
            horizontal(point[2]),
        ]
    }

    pub(super) fn half_floor(
        self,
        cell: Cell,
        axis: usize,
        side: i128,
        rise: i128,
    ) -> (Shape, Block) {
        let at = self.center(cell);
        let half = i128::from(self.dimensions.cell_mm) * self.density / 2;
        let edge = at[axis] + side * half;
        let y = at[1] * 2;
        let mut low = at;
        let mut high = at;
        low[axis] = at[axis].min(edge);
        high[axis] = at[axis].max(edge);
        low[2 - axis] -= half;
        high[2 - axis] += half;
        low[1] = y.min(y + rise);
        high[1] = y.max(y + rise);
        let incline = (rise != 0).then_some(Incline {
            plane: Plane {
                axis,
                sign: side * rise.signum(),
                start: at[axis],
                length: half * 2,
                low_y: at[1],
                rise: rise.abs(),
            },
            half_width: self.half_width(),
            body_height: i128::from(self.dimensions.body_height_mm) * 10,
        });
        (
            self.expand(low, high, 2, incline.map(Slope::Plane)),
            Block {
                min: self.meters(low, 2),
                max: self.meters(high, 2),
            },
        )
    }

    pub(super) fn fan(
        self,
        cell: Cell,
        rise: [i128; 4],
        corners: [[i128; 2]; 2],
    ) -> impl Iterator<Item = (Shape, [[f64; 3]; 3])> {
        let center = self.center(cell);
        let half = self.half_mm_units(i128::from(self.dimensions.cell_mm));
        (0..8).map(move |index| {
            let axis = (index / 4) * 2;
            let i = index / 2 % 2;
            let j = index % 2;
            let r = rise[axis + i];
            let c = if axis == 0 {
                corners[i][j]
            } else {
                corners[j][i]
            };
            let u = 2 * i as i128 - 1;
            let v = 2 * j as i128 - 1;
            let mut origin = center;
            origin[1] *= 2;
            let mut edge = origin;
            edge[axis] += u * half;
            edge[1] += r;
            let mut corner = edge;
            corner[2 - axis] += v * half;
            corner[1] = origin[1] + c;
            let low = std::array::from_fn(|k| origin[k].min(edge[k]).min(corner[k]));
            let high = std::array::from_fn(|k| origin[k].max(edge[k]).max(corner[k]));
            let facet = Triangle {
                center,
                axis,
                u,
                v,
                r,
                c,
                half,
                width: self.half_width(),
                height: i128::from(self.dimensions.body_height_mm) * 10,
            };
            (
                self.expand(low, high, 2, Some(Slope::Facet(facet))),
                [origin, edge, corner].map(|p| self.meters(p, 2)),
            )
        })
    }

    fn expand(self, mut low: Point, mut high: Point, den: usize, incline: Option<Slope>) -> Shape {
        let half = self.half_width();
        for axis in [0, 2] {
            low[axis] -= half;
            high[axis] += half;
        }
        low[1] -= i128::from(self.dimensions.body_height_mm) * 10 * den as i128;
        Shape {
            low,
            high,
            den: den as i128,
            incline,
        }
    }

    fn span(self, a: Point, b: Point, den: i128) -> [[i64; 2]; 3] {
        let cell = self.density * i128::from(self.dimensions.cell_mm);
        let vertical =
            10 * den * i128::from(self.dimensions.wall_height_mm + self.dimensions.body_height_mm);
        std::array::from_fn(|axis| {
            let size = if axis == 1 { vertical } else { cell };
            let bucket =
                |n: i128| (n.div_euclid(size) + i128::from(n.rem_euclid(size) != 0)) as i64;
            [bucket(a[axis].min(b[axis])), bucket(a[axis].max(b[axis]))]
        })
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Plane {
    axis: usize,
    sign: i128,
    start: i128,
    length: i128,
    low_y: i128,
    rise: i128,
}

impl Plane {
    fn margin(self, p: Point, den: i128) -> i128 {
        // Signed world deltas < 2^65, rise < 2^20, route denominator <= 200,000.
        // The widest product stays below 2^103, including remote sweeps.
        (p[self.axis] - self.start) * self.sign * self.rise * den
            - self.length * (p[1] - self.low_y * den)
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Incline {
    plane: Plane,
    half_width: i128,
    body_height: i128,
}

impl Incline {
    fn margin(self, mut p: Point, den: i128, head: bool) -> i128 {
        // End-height bounds clip the footprint to this finite patch.
        let d = self.plane.sign * self.half_width;
        p[self.plane.axis] += if head { -d } else { d };
        if head {
            p[1] += self.body_height * den;
            -self.plane.margin(p, den)
        } else {
            self.plane.margin(p, den)
        }
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Slope {
    Plane(Incline),
    Facet(Triangle),
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Triangle {
    center: Point,
    axis: usize,
    u: i128,
    v: i128,
    r: i128,
    c: i128,
    half: i128,
    width: i128,
    height: i128,
}

impl Triangle {
    // Separating axes for a box and (0,0,0), (L,0,r/2), (L,L,c/2).
    // The box axes were clipped already. The diagonal, facet normal and
    // edge cross products leave five distinct vertical projections.
    fn overlaps(
        self,
        a: Point,
        b: Point,
        den: i128,
        clip: &mut impl FnMut(i128, i128) -> bool,
    ) -> bool {
        let local = |p: Point| {
            [
                (p[self.axis] - self.center[self.axis]) * self.u,
                (p[2 - self.axis] - self.center[2 - self.axis]) * self.v,
                2 * self.half * (p[1] - self.center[1] * den),
            ]
        };
        let [start, end] = [a, b].map(local);
        let diagonal = |p: Point| p[0] - p[1] + 2 * self.width;
        if !clip(diagonal(start), diagonal(end)) {
            return false;
        }
        let (r, c) = (self.r, self.c);
        for (x, z) in [(r, c - r), (r, 0), (0, c - r), (c, 0), (0, c)] {
            let project = |p: Point| p[2] - (x * p[0] + z * p[1]) * den;
            let at = project(start);
            let to = project(end);
            let extent = (x.abs() + z.abs()) * self.width;
            let low =
                (0.min(r - x).min(c - x - z) * self.half - extent - 2 * self.half * self.height)
                    * den;
            let high = (0.max(r - x).max(c - x - z) * self.half + extent) * den;
            if !clip(at - low, to - low) || !clip(high - at, high - to) {
                return false;
            }
        }
        true
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) struct Shape {
    low: Point,
    high: Point,
    den: i128,
    incline: Option<Slope>,
}

#[derive(Clone, Copy, Eq)]
pub(super) struct Fraction(pub(super) u128, pub(super) u128);

impl Fraction {
    pub(super) const ZERO: Self = Self(0, 1);
    pub(super) const ONE: Self = Self(1, 1);
    pub(super) fn as_f64(self) -> f64 {
        self.0 as f64 / self.1 as f64
    }
}

impl PartialEq for Fraction {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Ord for Fraction {
    fn cmp(&self, rhs: &Self) -> Ordering {
        let (mut a, mut b) = (self.0, self.1);
        let (mut c, mut d) = (rhs.0, rhs.1);
        if let (Some(left), Some(right)) = (a.checked_mul(d), b.checked_mul(c)) {
            return left.cmp(&right);
        }
        // Continued fractions avoid doubling the integer width on near-ties.
        let mut reverse = false;
        loop {
            let order = (a / b).cmp(&(c / d));
            if order != Ordering::Equal {
                return if reverse { order.reverse() } else { order };
            }
            let (r, s) = (a % b, c % d);
            if r == 0 || s == 0 {
                let order = r.cmp(&s);
                return if reverse { order.reverse() } else { order };
            }
            (a, b, c, d) = (b, r, d, s);
            reverse = !reverse;
        }
    }
}

impl PartialOrd for Fraction {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Shape {
    pub(super) fn is_inclined(self) -> bool {
        self.incline.is_some()
    }

    fn contact(
        self,
        a: Point,
        b: Point,
        den: i128,
        [mut first, mut last]: [Fraction; 2],
    ) -> Option<Fraction> {
        let mut clip = |s: i128, t: i128| -> bool {
            match (s > 0, t > 0) {
                (false, false) => return false,
                (false, true) => first = first.max(Fraction((-s) as u128, (t - s) as u128)),
                (true, false) => last = last.min(Fraction(s as u128, (s - t) as u128)),
                (true, true) => {}
            }
            first < last
        };
        for i in 0..3 {
            let (s, t, low, high) = if i == 1 {
                (
                    a[i] * self.den,
                    b[i] * self.den,
                    self.low[i] * den,
                    self.high[i] * den,
                )
            } else {
                (a[i], b[i], self.low[i], self.high[i])
            };
            if !clip(s - low, t - low) || !clip(high - s, high - t) {
                return None;
            }
        }
        if let Some(Slope::Facet(facet)) = self.incline {
            if !facet.overlaps(a, b, den, &mut clip) {
                return None;
            }
        } else if let Some(Slope::Plane(incline)) = self.incline {
            for head in [false, true] {
                if !clip(incline.margin(a, den, head), incline.margin(b, den, head)) {
                    return None;
                }
            }
        }
        Some(first)
    }
}

pub(super) struct Scene {
    solids: Vec<(Obstruction, Shape)>,
    buckets: HashMap<(i64, i64, i64), Vec<usize>>,
    wide: Vec<usize>,
    grid: Grid,
}

fn count(span: [[i64; 2]; 3]) -> u128 {
    span.into_iter()
        .map(|[a, b]| u128::from(a.abs_diff(b)) + 1)
        .product()
}

impl Scene {
    pub(super) fn new(grid: Grid, mut solids: Vec<(Obstruction, Shape)>) -> Self {
        let mut seen = HashSet::new();
        solids.retain(|(_, solid)| seen.insert(*solid));
        let mut scene = Self {
            solids,
            buckets: HashMap::new(),
            wide: Vec::new(),
            grid,
        };
        for (i, (_, solid)) in scene.solids.iter().enumerate() {
            let span = grid.span(solid.low, solid.high, solid.den);
            // Tall ramps and wide custom surfaces are not expanded into unbounded buckets.
            if count(span) > 128 {
                scene.wide.push(i);
            } else {
                let [[x0, x1], [y0, y1], [z0, z1]] = span;
                for x in x0..=x1 {
                    for y in y0..=y1 {
                        for z in z0..=z1 {
                            scene.buckets.entry((x, y, z)).or_default().push(i);
                        }
                    }
                }
            }
        }
        scene
    }

    fn for_each_near(&self, a: Point, b: Point, den: i128, mut visit: impl FnMut(usize)) {
        let span = self.grid.span(a, b, den);
        if count(span) > self.buckets.len() as u128 {
            (0..self.solids.len()).for_each(&mut visit);
            return;
        }
        self.wide.iter().copied().for_each(&mut visit);
        let [[x0, x1], [y0, y1], [z0, z1]] = span;
        for x in x0..=x1 {
            for y in y0..=y1 {
                for z in z0..=z1 {
                    if let Some(bucket) = self.buckets.get(&(x, y, z)) {
                        bucket.iter().copied().for_each(&mut visit);
                    }
                }
            }
        }
    }

    pub(super) fn segment(&self, a: Point, b: Point, den: i128) -> Option<Obstruction> {
        self.clipped_segment(a, b, den, [Fraction::ZERO, Fraction::ONE])
    }

    pub(super) fn clipped_segment(
        &self,
        a: Point,
        b: Point,
        den: i128,
        range: [Fraction; 2],
    ) -> Option<Obstruction> {
        let mut first = None;
        self.for_each_near(a, b, den, |i| {
            let Some(time) = self.solids[i].1.contact(a, b, den, range) else {
                return;
            };
            #[cfg(test)]
            super::flat_support_trace::exact_hit(time, i, self.solids[i].0);
            if first.is_none_or(|best| (time, i) < best) {
                first = Some((time, i));
            }
        });
        first.map(|(_, i)| self.solids[i].0)
    }

    pub(super) fn sweep(&self, route: &[Point], den: i128) -> Option<Obstruction> {
        route.windows(2).find_map(|p| self.segment(p[0], p[1], den))
    }
}

#[cfg(test)]
impl Scene {
    /// The solids that are left after repeated ones are dropped, in order.
    pub(super) fn sources(&self) -> Vec<Obstruction> {
        self.solids.iter().map(|(source, _)| *source).collect()
    }

    /// The solids in no bucket, if a search from `a` to `b` uses the buckets at all. The
    /// condition is a copy of the one in `for_each_near`, only good for counting. That the
    /// buckets are really used, `both_searches_find_every_hit` sees in the order of the hits.
    pub(super) fn wide_if_indexed(&self, a: Point, b: Point, den: i128) -> Option<&[usize]> {
        let indexed = count(self.grid.span(a, b, den)) <= self.buckets.len() as u128;
        indexed.then_some(&self.wide)
    }
}

#[cfg(test)]
mod tests {
    use super::Fraction;

    #[test]
    fn even_unrepresentable_cross_products_keep_order_and_equal_ratios() {
        let n = 1 << 100;
        assert!(Fraction(n - 1, n) < Fraction(n, n + 1));
        assert!(Fraction(n, n + 1) > Fraction(n - 1, n));
        assert!(Fraction(n, n * 2) == Fraction(n + 1, (n + 1) * 2));
    }
}
