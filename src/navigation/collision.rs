//! Physical obstruction of the body's Collision Profile against compiled solids.
//!
//! `compile` inserts every solid once, then asks two questions: what obstructs a
//! body standing at a point, and what obstructs a body moving along a route. How
//! the answer is found (today a linear scan; a spatial index is planned, audit A13)
//! stays behind this interface.
//!
//! Reporting rule (current behavior, audit A15 L1): a route is checked segment by
//! segment in order; within the first obstructed segment, the reported
//! obstruction is the earliest inserted solid that obstructs it, not the first
//! one the body touches.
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
        self.solids
            .iter()
            .find_map(|&(source, block)| contact(block, from, to, self.dimensions).map(|_| source))
    }
}

/// Intersect a moving foot point with the open box expanded by the body's
/// square horizontal footprint and by its height above the foot point.
/// Returns the fraction of the segment at which contact begins.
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
    fn contact_reports_when_along_the_segment_it_begins() {
        let near = slab([900.0, 0.0, -100.0], [1100.0, 3000.0, 100.0]);
        let d = Dimensions::default();
        // The expanded box starts at 900 - 250 = 650 mm of a 4000 mm segment.
        let t = contact(near, [0.0; 3], [4000.0, 0.0, 0.0], d).unwrap();
        assert!((t - 650.0 / 4000.0).abs() < 1e-12);
        assert_eq!(contact(near, [0.0; 3], [0.0; 3], d), None);
    }
}
