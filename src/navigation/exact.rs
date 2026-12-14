//! Exact contact for graded routes and wedges. X/Z use millimeters times the even
//! subgrid density. Y is in tenths of a millimeter, divided by the riser count
//! where needed. Only export these coordinates as floats after choosing the path.

use super::{Block, Obstruction};
use crate::layout::Surface;
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Side};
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
        // Walls, jambs and the legacy stair's horizontal construction use exact halves.
        let doubled = value * 2.0;
        debug_assert_eq!(doubled, doubled as i64 as f64);
        i128::from(doubled as i64) * (self.density / 2)
    }

    pub(super) fn legacy_vertex(self, point: [f64; 3], y: i64) -> Point {
        [
            self.half_mm(point[0]),
            i128::from(y),
            self.half_mm(point[2]),
        ]
    }

    pub(super) fn block(self, block: Block, bottom: i64, top: i64, den: usize) -> Shape {
        self.expand(
            self.legacy_vertex(block.min, bottom),
            self.legacy_vertex(block.max, top),
            den,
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

    pub(super) fn walk(self, from: Cell, to: Cell, smooth: bool) -> Walk {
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
        let mut route = if smooth {
            Walk {
                points: [low, top, high, high],
                len: 3,
            }
        } else {
            Walk {
                points: [low, lift, top, high],
                len: 4,
            }
        };
        if descending {
            route.points[..route.len].reverse();
        }
        route
    }

    pub(super) fn ramp(self, from: Cell, to: Cell, side: Side) -> (Shape, Block) {
        let (axis, sign) = match side {
            Side::North => (2, -1),
            Side::East => (0, 1),
            Side::South => (2, 1),
            Side::West => (0, -1),
        };
        let low = self.center(from);
        let high = self.center(to);
        let crest = self.crest(low, high, axis, sign);
        let cell_half = i128::from(self.dimensions.cell_mm) * self.density / 2;
        let toe = low[axis] + sign * self.half_width();
        let join = low[axis] + sign * cell_half;
        let mut min = low;
        let mut max = high;
        min[axis] = toe.min(join);
        max[axis] = toe.max(join);
        min[2 - axis] -= cell_half;
        max[2 - axis] += cell_half;
        let plane = Plane {
            axis,
            sign,
            start: low[axis],
            length: (crest[axis] - low[axis]).abs(),
            low_y: low[1],
            rise: high[1] - low[1],
        };
        let meters = |v: Point| {
            [
                v[0] as f64 / (self.density * 1000) as f64,
                v[1] as f64 / 10_000.0,
                v[2] as f64 / (self.density * 1000) as f64,
            ]
        };
        (
            self.expand(min, max, 1, Some(plane)),
            Block {
                min: meters(min),
                max: meters(max),
            },
        )
    }

    fn expand(self, mut low: Point, mut high: Point, den: usize, plane: Option<Plane>) -> Shape {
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
            plane,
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
        // Coordinate deltas are below 2^65, rise below 2^20, and at most 1024 risers
        // divide Y. Even a full-range leg stays below 2^96 before clipping.
        (p[self.axis] - self.start) * self.sign * self.rise * den
            - self.length * (p[1] - self.low_y * den)
    }
}

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub(super) struct Shape {
    low: Point,
    high: Point,
    den: i128,
    plane: Option<Plane>,
}

#[derive(Clone, Copy, Eq)]
struct Fraction(u128, u128);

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
    pub(super) fn is_ramp(self) -> bool {
        self.plane.is_some()
    }

    fn contact(self, a: Point, b: Point, den: i128) -> Option<Fraction> {
        let mut first = Fraction(0, 1);
        let mut last = Fraction(1, 1);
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
        if let Some(plane) = self.plane {
            if !clip(plane.margin(a, den), plane.margin(b, den)) {
                return None;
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

    pub(super) fn segment(
        &self,
        a: Point,
        b: Point,
        den: i128,
        ramps_only: bool,
    ) -> Option<Obstruction> {
        let mut first = None;
        self.for_each_near(a, b, den, |i| {
            let solid = self.solids[i].1;
            if ramps_only && solid.plane.is_none() {
                return;
            }
            let Some(time) = solid.contact(a, b, den) else {
                return;
            };
            if first.is_none_or(|best| (time, i) < best) {
                first = Some((time, i));
            }
        });
        first.map(|(_, i)| self.solids[i].0)
    }

    pub(super) fn sweep(
        &self,
        route: &[Point],
        den: i128,
        ramps_only: bool,
    ) -> Option<Obstruction> {
        route
            .windows(2)
            .find_map(|p| self.segment(p[0], p[1], den, ramps_only))
    }

    pub(super) fn all_contacts(
        &self,
        route: &[Point],
        den: usize,
        mut visit: impl FnMut(Obstruction),
    ) {
        let den = den as i128;
        for leg in route.windows(2) {
            self.for_each_near(leg[0], leg[1], den, |i| {
                let (source, shape) = self.solids[i];
                if shape.contact(leg[0], leg[1], den).is_some() {
                    visit(source);
                }
            });
        }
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
