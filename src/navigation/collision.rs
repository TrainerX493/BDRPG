//! Physical obstruction of the body's Collision Profile against compiled solids.
//!
//! `compile` inserts every solid before its first query, then asks two questions:
//! what obstructs a body standing at a point, and what obstructs a body moving
//! along a route. How the answer is found (today a linear scan; a spatial index is
//! planned, audit A13) stays behind this interface. An implementation may rely on
//! all insertions preceding the first query.
//!
//! Reporting rule (current behavior, audit A15 L1): a route is checked segment by
//! segment in order; within the first obstructed segment, the reported
//! obstruction is the earliest inserted solid that obstructs it, not the first
//! one the body touches.
//!
//! Insertion order is part of this interface. `compile` inserts authored
//! boundaries, then generated walls, then surfaces, then stair treads, and that
//! order decides which obstruction a player sees. Any replacement must preserve
//! the reported obstruction, not only blocked versus clear. Earliest-contact
//! reporting (issue #8) still needs insertion order to break ties among equally
//! early contacts, which are the norm for `at` and for segments that start inside
//! a solid.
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
        self.solids.iter().find_map(|&(source, block)| {
            obstructs(block, from, to, self.dimensions).then_some(source)
        })
    }
}

/// Intersect a moving foot point with the open box expanded by the body's
/// square horizontal footprint and by its height above the foot point.
/// Touching a face, at rest or while moving, does not obstruct.
fn obstructs(block: Block, from: Point, to: Point, dimensions: Dimensions) -> bool {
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
                return false;
            }
        } else {
            let a = (low[axis] - from[axis]) / delta;
            let b = (high[axis] - from[axis]) / delta;
            enter = enter.max(a.min(b));
            exit = exit.min(a.max(b));
            if enter >= exit {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::BoundaryId;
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

    /// Pins audit A15 L1: within one segment the earliest inserted solid is
    /// reported, even when the body touches another solid first. Issue #8 will
    /// change this to the first contact along the path.
    #[test]
    fn within_a_segment_insertion_order_decides_the_reported_obstruction() {
        let near = (wall(1), slab([900.0, 0.0, -100.0], [1100.0, 3000.0, 100.0]));
        let far = (
            wall(2),
            slab([2900.0, 0.0, -100.0], [3100.0, 3000.0, 100.0]),
        );
        let route = [[0.0; 3], [4000.0, 0.0, 0.0]];
        assert_eq!(world(&[far, near]).sweep(&route), Some(wall(2)));
        assert_eq!(world(&[near, far]).sweep(&route), Some(wall(1)));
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
}
