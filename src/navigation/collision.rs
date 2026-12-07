//! Physical obstruction of the body's Collision Profile against compiled solids.
//!
//! `compile` inserts every solid before its first query, then asks two questions:
//! what obstructs a body standing at a point, and what obstructs a body moving
//! along a route. How the answer is found (today a linear scan; a spatial index is
//! planned, audit A13) stays behind this interface. An implementation may rely on
//! all insertions preceding the first query.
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
//! Any replacement must preserve the reported obstruction, not only blocked
//! versus clear.
use super::{Block, Obstruction, Point};
use crate::metrics::Dimensions;

pub(super) struct Collision {
    solids: Vec<(Obstruction, Block)>,
    dimensions: Dimensions,
}

impl Collision {
    pub(super) fn new(dimensions: Dimensions) -> Self {
        Self {
            solids: Vec::new(),
            dimensions,
        }
    }

    /// Add a solid in millimeters, attributed to `source`.
    pub(super) fn insert(&mut self, source: Obstruction, block: Block) {
        self.solids.push((source, block));
    }

    /// The obstruction inside the standing volume of a body whose foot is at `point`.
    pub(super) fn at(&self, point: Point) -> Option<Obstruction> {
        self.segment(point, point)
    }

    /// The obstruction met by a body whose foot follows `route` (millimeters).
    /// A route with fewer than two points has no motion and is never obstructed.
    pub(super) fn sweep(&self, route: &[Point]) -> Option<Obstruction> {
        route
            .windows(2)
            .find_map(|pair| self.segment(pair[0], pair[1]))
    }

    fn segment(&self, from: Point, to: Point) -> Option<Obstruction> {
        let mut first: Option<(f64, Obstruction)> = None;
        for &(source, block) in &self.solids {
            let Some(enter) = contact(block, from, to, self.dimensions) else {
                continue;
            };
            // Nothing precedes 0 (-0.0, from a start against a high face, equals it too), and
            // the strict `<` below keeps the earliest-inserted of equal fractions.
            if enter == 0.0 {
                return Some(source);
            }
            if first.is_none_or(|(best, _)| enter < best) {
                first = Some((enter, source));
            }
        }
        first.map(|(_, source)| source)
    }
}

/// Intersect a moving foot point with the open box expanded by the body's
/// square horizontal footprint and by its height above the foot point, and
/// return the fraction of the segment at which the body enters it.
/// Touching a face, at rest or while moving, does not obstruct.
///
/// The fraction is a correctly rounded quotient of the values that decide
/// obstruction. Rounding is monotone, so equal quotients tie exactly and a
/// larger one never sorts first; quotients within an ulp may tie.
fn contact(block: Block, from: Point, to: Point, dimensions: Dimensions) -> Option<f64> {
    let half = f64::from(dimensions.body_width_mm) / 2.0;
    let height = f64::from(dimensions.body_height_mm);
    let low = [
        block.min[0] - half,
        block.min[1] - height,
        block.min[2] - half,
    ];
    let high = [block.max[0] + half, block.max[1], block.max[2] + half];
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
    use crate::dungeon::BoundaryId;
    use crate::layout::{SurfaceId, SurfaceRef};
    use crate::spatial::{Cell, Side};

    fn slab(min: Point, max: Point) -> Block {
        Block { min, max }
    }

    fn wall(id: u64) -> Obstruction {
        Obstruction::AuthoredBoundary(Cell::new(0, 0, 0).edge(Side::East), BoundaryId(id))
    }

    /// Default body: 500 mm wide, 1800 mm tall.
    fn world(solids: &[(Obstruction, Block)]) -> Collision {
        let mut collision = Collision::new(Dimensions::default());
        for &(source, block) in solids {
            collision.insert(source, block);
        }
        collision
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
        let near = (wall(1), slab([900.0, 0.0, -100.0], [1100.0, 3000.0, 100.0]));
        let far = (
            wall(2),
            slab([2300.0, 0.0, -100.0], [2400.0, 3000.0, 100.0]),
        );
        let route = [[0.0; 3], [2000.0, 0.0, 0.0], [4000.0, 0.0, 0.0]];
        assert_eq!(world(&[far, near]).sweep(&route), Some(wall(1)));
    }

    #[test]
    fn a_rising_body_meets_a_roof_through_its_head() {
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
}
