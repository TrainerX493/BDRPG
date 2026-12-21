//! Physical obstruction of the body's Collision Profile against compiled solids.
//!
//! `compile` inserts every solid into `Solids`, then indexes them once and asks
//! `Collision` two questions: what obstructs a body standing at a point, and what
//! obstructs a body moving along a route.
//!
//! Reporting rule (audit A15 L1): the reported obstruction is the one the body
//! touches first along the route. Segments are checked in route order, so any
//! contact in an earlier segment precedes every contact in a later one. Within a
//! segment, the earliest entry fraction wins.
//!
//! Insertion order is part of this interface. `compile` inserts authored
//! boundaries, then generated walls, then surfaces, then stair treads, and that
//! order breaks ties among equally early contacts. Ties are the norm for `at` and
//! for segments that start inside or against a solid, where contacts are at 0.
//!
//! The index (audit A13) buckets each solid, expanded by the body, into the
//! boxes it overlaps: squares of side `cell_mm` across, bands of wall height
//! plus body height up. `contact` never reports a solid whose expanded box
//! misses the segment's bounding box on any axis, so a segment evaluates only
//! the solids in buckets that box overlaps. It applies the same `contact` to the
//! same values as a full scan and keeps the least (fraction, insertion index),
//! so it reports what a full scan would.
#[cfg(test)]
use super::flat_support_trace::ContactSource;
use super::{Block, Obstruction, Point};
use crate::metrics::Dimensions;
use std::collections::{HashMap, HashSet};

/// A solid spanning more squares than this is checked by every query instead.
/// The body is narrower than a cell, so a floor or wall spans at most 3 × 3.
const MAX_SQUARES_PER_SOLID: u128 = 64;

type Buckets = HashMap<(i64, i64, i64), Vec<usize>>;

/// A solid as the open box the foot point must enter: expanded by the body's
/// square horizontal footprint and downward by its height.
#[derive(Clone, Copy)]
struct Expanded {
    low: Point,
    high: Point,
}

pub(super) struct Solids {
    solids: Vec<(Obstruction, Expanded)>,
    stair_legacy: Vec<(usize, Block)>,
    dimensions: Dimensions,
}

impl Solids {
    pub(super) fn new(dimensions: Dimensions) -> Self {
        Self {
            solids: Vec::new(),
            stair_legacy: Vec::new(),
            dimensions,
        }
    }

    #[cfg(test)]
    fn insert(&mut self, source: Obstruction, block: Block) {
        let height = f64::from(self.dimensions.body_height_mm);
        let expanded = self.expand_with_low_y(block, block.min[1] - height);
        self.solids.push((source, expanded));
    }

    pub(super) fn insert_flat(&mut self, source: Obstruction, block: Block) {
        #[cfg(test)]
        super::flat_support_trace::slab(source, block);
        self.insert_height(source, block, 10.0);
    }

    pub(super) fn insert_flat_with_stair_legacy(
        &mut self,
        source: Obstruction,
        block: Block,
        legacy: Block,
    ) {
        let slot = self.solids.len();
        self.insert_flat(source, block);
        // Different raw corners can still yield identical expanded boxes.
        if self.solids[slot].1.bits() != self.expand_height(legacy, 10.0).bits() {
            self.stair_legacy.push((slot, legacy));
        }
    }

    pub(super) fn insert_tread(&mut self, source: Obstruction, block: Block, risers: usize) {
        self.insert_height(source, block, (10 * risers) as f64);
    }

    fn insert_height(&mut self, source: Obstruction, block: Block, denominator: f64) {
        let expanded = self.expand_height(block, denominator);
        self.solids.push((source, expanded));
    }

    fn expand_height(&self, block: Block, denominator: f64) -> Expanded {
        // Recover the exact height numerator and subtract before dividing, so grazing stays equal.
        // |y| < 2^32 mm and denominator ≤ 10,240. The numerator fits below 2^46.
        let height = f64::from(self.dimensions.body_height_mm);
        let low_y = ((block.min[1] * denominator).round() - height * denominator) / denominator;
        self.expand_with_low_y(block, low_y)
    }

    fn expand_with_low_y(&self, block: Block, low_y: f64) -> Expanded {
        let half = f64::from(self.dimensions.body_width_mm) / 2.0;
        let low = [block.min[0] - half, low_y, block.min[2] - half];
        let high = [block.max[0] + half, block.max[1], block.max[2] + half];
        Expanded { low, high }
    }

    pub(super) fn index_with_stair_legacy(
        self,
        has_flight: bool,
    ) -> (Collision, Option<Collision>) {
        let legacy = (has_flight && !self.stair_legacy.is_empty()).then(|| {
            // Restore the raw legacy inputs in their original slots before deduplication.
            let mut inputs = self.solids.clone();
            for &(slot, raw) in &self.stair_legacy {
                inputs[slot].1 = self.expand_height(raw, 10.0);
            }
            Self::index_inputs(inputs, self.dimensions)
        });
        (self.index(), legacy)
    }

    /// Every insertion precedes every query.
    pub(super) fn index(self) -> Collision {
        Self::index_inputs(self.solids, self.dimensions)
    }

    fn index_inputs(inputs: Vec<(Obstruction, Expanded)>, dimensions: Dimensions) -> Collision {
        let Dimensions {
            cell_mm,
            wall_height_mm,
            body_height_mm,
            ..
        } = dimensions;
        let cell = f64::from(cell_mm);
        let band = f64::from(wall_height_mm) + f64::from(body_height_mm);
        let grid = Grid([cell, band, cell]);
        // `contact` gives a solid identical to an earlier one the same fraction, and the
        // earlier one wins the tie, so coincident solids after the first never report.
        let mut seen = HashSet::new();
        let solids: Vec<_> = inputs
            .into_iter()
            .filter(|(_, solid)| seen.insert(solid.bits()))
            .collect();
        let mut buckets = Buckets::default();
        let mut wide = Vec::new();
        for (i, (_, solid)) in solids.iter().enumerate() {
            let [[x0, x1], [y0, y1], [z0, z1]] = grid.span(solid.low, solid.high);
            if Grid::count(&[[x0, x1], [z0, z1]]) > MAX_SQUARES_PER_SOLID {
                wide.push(i);
                continue;
            }
            for x in x0..=x1 {
                for y in y0..=y1 {
                    for z in z0..=z1 {
                        buckets.entry((x, y, z)).or_default().push(i);
                    }
                }
            }
        }
        Collision {
            solids,
            grid,
            buckets,
            wide,
        }
    }
}

impl Expanded {
    fn bits(self) -> [u64; 6] {
        let [a, b, c] = self.low.map(f64::to_bits);
        let [d, e, f] = self.high.map(f64::to_bits);
        [a, b, c, d, e, f]
    }
}

/// Buckets with a side length in millimeters per axis.
#[derive(Clone, Copy)]
struct Grid([f64; 3]);

impl Grid {
    /// Per axis, the buckets covering the closed interval between `a` and `b`.
    /// Division and ceiling are monotone, so any value both intervals contain
    /// lands in a bucket both spans contain. Ceiling keeps a level-0 floor,
    /// expanded from -body height to 0, in one band.
    fn span(self, a: Point, b: Point) -> [[i64; 2]; 3] {
        std::array::from_fn(|axis| {
            let bucket = |v: f64| (v / self.0[axis]).ceil() as i64;
            [bucket(a[axis].min(b[axis])), bucket(a[axis].max(b[axis]))]
        })
    }

    fn count(spans: &[[i64; 2]]) -> u128 {
        spans.iter().fold(1, |n, [low, high]| {
            n.saturating_mul(u128::from(high.abs_diff(*low)) + 1)
        })
    }
}

pub(super) struct Collision {
    solids: Vec<(Obstruction, Expanded)>,
    grid: Grid,
    buckets: Buckets,
    wide: Vec<usize>,
}

impl Collision {
    /// The obstruction inside the standing volume of a body whose foot is at `point`.
    pub(super) fn at(&self, point: Point) -> Option<Obstruction> {
        #[cfg(test)]
        let _query = super::flat_support_trace::query(super::flat_support_trace::Query::Standing);
        self.segment(point, point)
    }

    /// The obstruction met by a body whose foot follows `route` (millimeters).
    /// A route with fewer than two points has no motion and is never obstructed.
    pub(super) fn sweep(&self, route: &[Point]) -> Option<Obstruction> {
        #[cfg(test)]
        let _query = super::flat_support_trace::query(super::flat_support_trace::Query::Sweep);
        route
            .windows(2)
            .find_map(|pair| self.segment(pair[0], pair[1]))
    }

    fn segment(&self, from: Point, to: Point) -> Option<Obstruction> {
        #[cfg(test)]
        super::flat_support_trace::segment(from, to);
        let mut first: Option<(f64, usize)> = None;
        #[cfg(test)]
        let contact_source = std::cell::Cell::new(ContactSource::FullScan);
        let mut consider = |i: usize| {
            let expanded = self.solids[i].1;
            #[cfg(test)]
            super::flat_support_trace::candidate(
                contact_source.get(),
                i,
                self.solids[i].0,
                Block {
                    min: expanded.low,
                    max: expanded.high,
                },
            );
            let Some(enter) = contact(expanded, from, to) else {
                return;
            };
            #[cfg(test)]
            super::flat_support_trace::hit(contact_source.get(), enter, i, self.solids[i].0);
            // -0.0, from a start against a high face, equals 0.0 here, as in a full scan.
            if first.is_none_or(|(best, j)| enter < best || (enter == best && i < j)) {
                first = Some((enter, i));
            }
        };
        let spans = self.grid.span(from, to);
        // A segment spanning more buckets than the index holds is cheaper to scan in full.
        if Grid::count(&spans) > self.buckets.len() as u128 {
            #[cfg(test)]
            super::flat_support_trace::used_index(false);
            (0..self.solids.len()).for_each(&mut consider);
        } else {
            #[cfg(test)]
            {
                super::flat_support_trace::used_index(true);
                contact_source.set(ContactSource::Wide);
            }
            self.wide.iter().copied().for_each(&mut consider);
            let [[x0, x1], [y0, y1], [z0, z1]] = spans;
            for x in x0..=x1 {
                for y in y0..=y1 {
                    for z in z0..=z1 {
                        if let Some(bucket) = self.buckets.get(&(x, y, z)) {
                            #[cfg(test)]
                            contact_source.set(ContactSource::Bucket((x, y, z)));
                            bucket.iter().copied().for_each(&mut consider);
                        }
                    }
                }
            }
        }
        #[cfg(test)]
        if let Some((enter, i)) = first {
            super::flat_support_trace::winner(enter, i, self.solids[i].0);
        }
        first.map(|(_, i)| self.solids[i].0)
    }
}

/// Intersect a moving foot point with an expanded solid and return the fraction
/// of the segment at which the body enters it.
/// Touching a face, at rest or while moving, does not obstruct.
///
/// The fraction is a correctly rounded quotient of the values that decide
/// obstruction. Rounding is monotone, so equal quotients tie exactly and a
/// larger one never sorts first; quotients within an ulp may tie.
fn contact(solid: Expanded, from: Point, to: Point) -> Option<f64> {
    let Expanded { low, high } = solid;
    let mut enter: f64 = 0.0;
    let mut exit: f64 = 1.0;
    for axis in 0..3 {
        let delta = to[axis] - from[axis];
        if delta == 0.0 {
            if from[axis] <= low[axis] || from[axis] >= high[axis] {
                return None;
            }
        } else {
            let a = (low[axis] - from[axis]) / delta;
            let b = (high[axis] - from[axis]) / delta;
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
            if enter >= exit {
                return None;
            }
        }
    }
    Some(enter)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::{BoundaryId, BoundaryKind};
    use crate::layout::{SurfaceId, SurfaceRef};
    use crate::navigation::{boundary_blocks, stair_flight};
    use crate::spatial::{Cell, Side};

    fn slab(min: Point, max: Point) -> Block {
        Block { min, max }
    }

    fn wall(id: u64) -> Obstruction {
        Obstruction::AuthoredBoundary(Cell::new(0, 0, 0).edge(Side::East), BoundaryId(id))
    }

    /// Default body: 500 mm wide, 1800 mm tall.
    fn world(solids: &[(Obstruction, Block)]) -> Collision {
        let mut world = Solids::new(Dimensions::default());
        for &(source, block) in solids {
            world.insert(source, block);
        }
        world.index()
    }

    #[test]
    fn an_empty_world_obstructs_nothing() {
        let collision = world(&[]);
        assert_eq!(collision.at([0.0; 3]), None);
        assert_eq!(collision.sweep(&[[0.0; 3], [2000.0, 0.0, 0.0]]), None);
    }

    #[test]
    fn a_route_without_motion_is_never_obstructed() {
        let collision = world(&[(wall(1), slab([-10.0; 3], [10.0; 3]))]);
        assert_eq!(collision.sweep(&[]), None);
        assert_eq!(collision.sweep(&[[0.0; 3]]), None);
        assert_eq!(collision.at([0.0; 3]), Some(wall(1)));
    }

    #[test]
    fn standing_volume_spans_body_height_above_the_foot() {
        // A roof exactly at body height grazes; one millimeter lower obstructs.
        let roof = |y| (wall(1), slab([-1000.0, y, -1000.0], [1000.0, y, 1000.0]));
        assert_eq!(world(&[roof(1800.0)]).at([0.0; 3]), None);
        assert_eq!(world(&[roof(1799.0)]).at([0.0; 3]), Some(wall(1)));
        // The floor under the foot never obstructs.
        assert_eq!(world(&[roof(0.0)]).at([0.0; 3]), None);
    }

    #[test]
    fn horizontal_contact_at_exactly_half_the_body_width_grazes() {
        let post = |x| (wall(1), slab([x, 0.0, -100.0], [x + 100.0, 3000.0, 100.0]));
        let route = [[0.0, 0.0, 1000.0], [0.0, 0.0, -1000.0]];
        assert_eq!(world(&[post(250.0)]).sweep(&route), None);
        assert_eq!(world(&[post(249.0)]).sweep(&route), Some(wall(1)));
    }

    #[test]
    fn the_first_obstructed_segment_decides() {
        let near = (wall(1), slab([900.0, 0.0, -100.0], [1100.0, 3000.0, 100.0]));
        let far = (
            wall(2),
            slab([2900.0, 0.0, -100.0], [3100.0, 3000.0, 100.0]),
        );
        let route = [[0.0; 3], [2000.0, 0.0, 0.0], [4000.0, 0.0, 0.0]];
        assert_eq!(world(&[far, near]).sweep(&route), Some(wall(1)));
        assert_eq!(world(&[far]).sweep(&route), Some(wall(2)));
    }

    #[test]
    fn within_a_segment_the_first_contact_is_reported_in_either_insertion_order() {
        let near = (wall(1), slab([900.0, 0.0, -100.0], [1100.0, 3000.0, 100.0]));
        let far = (
            wall(2),
            slab([2900.0, 0.0, -100.0], [3100.0, 3000.0, 100.0]),
        );
        let route = [[0.0; 3], [4000.0, 0.0, 0.0]];
        assert_eq!(world(&[far, near]).sweep(&route), Some(wall(1)));
        assert_eq!(world(&[near, far]).sweep(&route), Some(wall(1)));
    }

    /// R1's fixture in millimeters: a walk at level 4 meets an overhead slab at
    /// fraction 0.125 and a lower wall at 0.325.
    #[test]
    fn an_overhead_slab_met_first_is_reported_before_a_lower_wall() {
        let surface = Obstruction::Surface(SurfaceRef::Custom(SurfaceId(1)));
        let overhead = (
            surface,
            slab([1500.0, 2250.0, 0.0], [2500.0, 2250.0, 2000.0]),
        );
        let lower = (wall(1), slab([1900.0, 0.0, 0.0], [2100.0, 3000.0, 2000.0]));
        let route = [[1000.0, 1000.0, 1000.0], [3000.0, 1000.0, 1000.0]];
        assert_eq!(world(&[lower, overhead]).sweep(&route), Some(surface));
        assert_eq!(world(&[overhead, lower]).sweep(&route), Some(surface));
    }

    #[test]
    fn insertion_order_breaks_ties_when_a_segment_starts_inside_two_solids() {
        let a = (wall(1), slab([-100.0, 0.0, -100.0], [100.0, 1000.0, 100.0]));
        let b = (wall(2), slab([-100.0, 0.0, -100.0], [300.0, 1000.0, 100.0]));
        let route = [[0.0; 3], [2000.0, 0.0, 0.0]];
        assert_eq!(world(&[a, b]).sweep(&route), Some(wall(1)));
        assert_eq!(world(&[b, a]).sweep(&route), Some(wall(2)));
    }

    /// Diagonal motion enters one post through its x face at 1000/3000 and the
    /// other through its z face at 2000/6000: equal fractions, so a tie.
    #[test]
    fn insertion_order_breaks_ties_between_equally_early_contacts_on_different_axes() {
        let x_face = (
            wall(1),
            slab([1250.0, 0.0, 1750.0], [1450.0, 3000.0, 6000.0]),
        );
        let z_face = (wall(2), slab([0.0, 0.0, 2250.0], [1500.0, 3000.0, 2450.0]));
        let route = [[0.0; 3], [3000.0, 0.0, 6000.0]];
        assert_eq!(world(&[x_face, z_face]).sweep(&route), Some(wall(1)));
        assert_eq!(world(&[z_face, x_face]).sweep(&route), Some(wall(2)));
    }

    #[test]
    fn motion_that_ends_or_starts_on_a_face_grazes() {
        // Expanded post spans x 1000..1600; the foot moves along x.
        let post = (
            wall(1),
            slab([1250.0, 0.0, -100.0], [1350.0, 3000.0, 100.0]),
        );
        assert_eq!(world(&[post]).sweep(&[[0.0; 3], [1000.0, 0.0, 0.0]]), None);
        assert_eq!(
            world(&[post]).sweep(&[[1600.0, 0.0, 0.0], [3000.0, 0.0, 0.0]]),
            None
        );
        assert_eq!(
            world(&[post]).sweep(&[[0.0; 3], [1001.0, 0.0, 0.0]]),
            Some(wall(1))
        );
        // A rising step that stops exactly where a roof would enter the body.
        let roof = (
            wall(2),
            slab([-1000.0, 2000.0, -1000.0], [1000.0, 2000.0, 1000.0]),
        );
        assert_eq!(world(&[roof]).sweep(&[[0.0; 3], [0.0, 200.0, 0.0]]), None);
        assert_eq!(
            world(&[roof]).sweep(&[[0.0; 3], [0.0, 201.0, 0.0]]),
            Some(wall(2))
        );
    }

    /// Two solids in the standing volume tie at the start; insertion order decides.
    #[test]
    fn insertion_order_breaks_ties_in_the_standing_volume() {
        let a = (wall(1), slab([-100.0, 0.0, -100.0], [100.0, 1000.0, 100.0]));
        let b = (
            wall(2),
            slab([-100.0, 500.0, -100.0], [100.0, 1500.0, 100.0]),
        );
        assert_eq!(world(&[a, b]).at([0.0; 3]), Some(wall(1)));
        assert_eq!(world(&[b, a]).at([0.0; 3]), Some(wall(2)));
    }

    #[test]
    fn a_later_segment_cannot_win_with_a_smaller_fraction() {
        // The near post is entered at 0.325 and passed within segment 1; the far post is
        // entered at 0.025 of segment 2. A wider near post would tie at 0 in segment 2.
        let near = (wall(1), slab([900.0, 0.0, -100.0], [1100.0, 3000.0, 100.0]));
        let far = (
            wall(2),
            slab([2300.0, 0.0, -100.0], [2400.0, 3000.0, 100.0]),
        );
        let route = [[0.0; 3], [2000.0, 0.0, 0.0], [4000.0, 0.0, 0.0]];
        assert_eq!(world(&[far, near]).sweep(&route), Some(wall(1)));
    }

    #[test]
    fn a_post_entered_sideways_precedes_a_roof_entered_through_the_head() {
        // The head enters the roof through y at 2/3; the body enters the post through x at 1/2.
        let roof = (
            wall(2),
            slab([-3000.0, 2000.0, -1000.0], [3000.0, 2000.0, 1000.0]),
        );
        let post = (
            wall(1),
            slab([1250.0, 0.0, -100.0], [1350.0, 3000.0, 100.0]),
        );
        let route = [[0.0; 3], [2000.0, 300.0, 0.0]];
        assert_eq!(world(&[roof, post]).sweep(&route), Some(wall(1)));
    }

    #[test]
    fn touching_a_high_face_ties_with_starting_inside() {
        let a = (wall(1), slab([-100.0, 0.0, -100.0], [100.0, 1000.0, 100.0]));
        let b = (
            wall(2),
            slab([-1000.0, 0.0, -100.0], [-250.0, 1000.0, 100.0]),
        );
        let route = [[0.0; 3], [-2000.0, 0.0, 0.0]];
        assert_eq!(world(&[a, b]).sweep(&route), Some(wall(1)));
        assert_eq!(world(&[b, a]).sweep(&route), Some(wall(2)));
    }

    /// Xorshift, as in the AR1 probes.
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, n: u64) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0 % n
        }

        fn range(&mut self, low: u32, high: u32) -> u32 {
            low + self.below(u64::from(high - low) + 1) as u32
        }
    }

    fn random_dimensions(r: &mut Rng) -> Dimensions {
        if r.below(3) == 0 {
            return Dimensions::default();
        }
        let cell_mm = r.range(400, 4000);
        let wall_height_mm = r.range(500, 4000);
        let body_height_mm = r.range(200, 3000);
        let dimensions = Dimensions {
            cell_mm,
            wall_height_mm,
            wall_thickness_mm: r.range(1, cell_mm / 2),
            elevation_mm: r.range(1, 1000),
            door_width_mm: r.range(1, cell_mm - 1),
            door_height_mm: r.range(1, wall_height_mm - 1),
            step_mm: r.range(1, 400),
            eye_mm: r.range(1, body_height_mm),
            body_height_mm,
            body_width_mm: r.range(1, cell_mm - 1),
            tread_min_mm: r.range(1, 300),
        };
        dimensions.validate().unwrap();
        dimensions
    }

    /// The full scan in insertion order that the index must agree with.
    fn scan(solids: &[(Obstruction, Expanded)], from: Point, to: Point) -> Option<Obstruction> {
        let mut first: Option<(f64, Obstruction)> = None;
        for &(source, solid) in solids {
            let Some(enter) = contact(solid, from, to) else {
                continue;
            };
            if enter == 0.0 {
                return Some(source);
            }
            if first.is_none_or(|(best, _)| enter < best) {
                first = Some((enter, source));
            }
        }
        first.map(|(_, source)| source)
    }

    /// Seeded maps in the AR1 probes' style: stacked and uneven levels, walls,
    /// doors, cardinal and custom surfaces (some wide enough to skip the
    /// buckets), posts many bands tall, long flights with coincident and stacked
    /// copies, repeated solids, and lattice routes that tie exactly. Every solid
    /// has its own label, so a wrong tie-break shows.
    #[test]
    fn the_index_reports_what_a_full_scan_reports() {
        const CASES: u64 = 400;
        let (mut blocked, mut clear, mut wide, mut repeated) = (0, 0, 0, 0);
        for case in 1..=CASES {
            let mut r = Rng(case.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let dimensions = random_dimensions(&mut r);
            let cell = f64::from(dimensions.cell_mm);
            let size = 2 + r.below(5) as i32;
            let mut cells = Vec::new();
            for x in 0..size {
                for z in 0..size {
                    for _ in 0..1 + r.below(3) {
                        let level = (r.below(4) * 8 + r.below(3) * r.below(4)) as i16;
                        cells.push(Cell::new(x, z, level));
                    }
                }
            }
            let mut world = Solids::new(dimensions);
            let insert = |world: &mut Solids, block| {
                world.insert(wall(world.solids.len() as u64 + 1), block);
            };
            for _ in 0..r.below(2 * size as u64) {
                let edge = cells[r.below(cells.len() as u64) as usize]
                    .edge(Side::ALL[r.below(4) as usize]);
                let kind = [BoundaryKind::Wall, BoundaryKind::Door][r.below(2) as usize];
                for block in boundary_blocks(edge, kind, dimensions) {
                    insert(&mut world, block);
                }
            }
            for &cell in &cells {
                for side in Side::ALL {
                    if r.below(4) == 0 {
                        insert(
                            &mut world,
                            boundary_blocks(cell.edge(side), BoundaryKind::Wall, dimensions)[0],
                        );
                    }
                }
            }
            let floor = |c: Cell| {
                let y = dimensions.center_mm(c)[1];
                let (x, z) = (f64::from(c.x) * cell, f64::from(c.z) * cell);
                slab([x, y, z], [x + cell, y, z + cell])
            };
            for &c in &cells {
                insert(&mut world, floor(c));
            }
            let scale = cell / f64::from(2 + 2 * r.range(0, 3));
            for _ in 0..r.below(12) {
                let wide = if r.below(6) == 0 { 40.0 } else { 3.0 };
                let span = |r: &mut Rng| (r.below(4 * size as u64) as f64 - 4.0) * scale;
                let (x, z) = (span(&mut r), span(&mut r));
                let (w, d) = (
                    r.range(1, 8) as f64 * scale * wide / 3.0,
                    r.range(1, 8) as f64 * scale * wide / 3.0,
                );
                let y = f64::from(r.range(0, 30)) * f64::from(dimensions.elevation_mm);
                insert(&mut world, slab([x, y, z], [x + w, y, z + d]));
            }
            let band = f64::from(dimensions.wall_height_mm + dimensions.body_height_mm);
            for _ in 0..r.below(4) {
                let span = |r: &mut Rng| (r.below(4 * size as u64) as f64 - 4.0) * scale;
                let (x, z) = (span(&mut r), span(&mut r));
                let y = (r.below(30) as f64 - 4.0) * f64::from(dimensions.elevation_mm);
                let top = y + r.range(1, 5) as f64 * band;
                insert(&mut world, slab([x, y, z], [x + scale, top, z + scale]));
            }
            let mut routes: Vec<Vec<Point>> = Vec::new();
            for _ in 0..r.below(4) {
                let from = cells[r.below(cells.len() as u64) as usize];
                let mut to = from;
                to.level = crate::spatial::Elevation::from_level(
                    to.level.whole_level().unwrap() + 1 + r.below(24) as i16,
                );
                if r.below(2) == 0 {
                    to.x = r.range(0, size as u32 * 3) as i32 - size;
                } else {
                    to.z = r.range(0, size as u32 * 3) as i32 - size;
                }
                let (from, to) = if r.below(2) == 0 {
                    (from, to)
                } else {
                    (to, from)
                };
                // The flight, sometimes again in either direction, sometimes stacked higher.
                let up = |c: Cell, k: i16| Cell::new(c.x, c.z, c.level.whole_level().unwrap() + k);
                let k = 1 + r.below(24) as i16;
                let copies = [(from, to), (from, to), (to, from), (up(from, k), up(to, k))];
                for (i, &(from, to)) in copies.iter().enumerate() {
                    if i > 0 && r.below(3) != 0 {
                        continue;
                    }
                    if let Ok(flight) = stair_flight(from, to, dimensions) {
                        let risers = flight.treads.len();
                        for &tread in &flight.treads {
                            let source = wall(world.solids.len() as u64 + 1);
                            world.insert_tread(source, tread, risers);
                        }
                        routes.push(flight.route);
                    }
                }
            }
            for _ in 0..r.below(6) {
                let copy = world.solids[r.below(world.solids.len() as u64) as usize].1;
                world
                    .solids
                    .push((wall(world.solids.len() as u64 + 1), copy));
            }
            let solids = world.solids.clone();
            let collision = world.index();
            wide += usize::from(!collision.wide.is_empty());
            repeated += usize::from(collision.solids.len() < solids.len());
            for &c in &cells {
                for side in Side::ALL {
                    let to = c.neighbor(side).unwrap();
                    routes.push(vec![dimensions.center_mm(c), dimensions.center_mm(to)]);
                }
            }
            // Some routes reach far enough to span more buckets than the index holds.
            let lattice = |r: &mut Rng, reach: f64| {
                let across =
                    |r: &mut Rng| (r.below(4 * size as u64 + 8) as f64 - 4.0) * reach * cell / 4.0;
                let up = (r.below(40) as f64 - 4.0) * f64::from(dimensions.elevation_mm);
                [across(r), up, across(r)]
            };
            for _ in 0..40 {
                let reach = if r.below(10) == 0 { 6.0 } else { 1.0 };
                let mut route = vec![lattice(&mut r, reach)];
                for _ in 0..1 + r.below(3) {
                    let mut next = lattice(&mut r, reach);
                    if r.below(3) == 0 {
                        next[1] = route.last().unwrap()[1];
                    }
                    route.push(next);
                }
                routes.push(route);
            }
            for route in &routes {
                let expected = route
                    .windows(2)
                    .find_map(|pair| scan(&solids, pair[0], pair[1]));
                assert_eq!(
                    collision.sweep(route),
                    expected,
                    "case {case}, route {route:?}"
                );
                if expected.is_some() {
                    blocked += 1
                } else {
                    clear += 1
                }
                let start = route[0];
                assert_eq!(
                    collision.at(start),
                    scan(&solids, start, start),
                    "case {case}, at {start:?}"
                );
            }
        }
        assert!(
            blocked > 0 && clear > 0 && wide > 0 && repeated > 0,
            "{blocked} {clear} {wide} {repeated}"
        );
    }
}
