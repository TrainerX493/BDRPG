use bdrpg::dungeon::NodeId;
use bdrpg::navigation::{CompiledMap, LinkId, Traversal};
use std::f64::consts::FRAC_PI_2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pose {
    pub(super) eye: [f64; 3],
    pub(super) yaw: f64,
}

impl Pose {
    // Use the committed endpoints, not the requested destination: a refusal stays put.
    pub(super) fn between(
        map: &CompiledMap,
        from: NodeId,
        to: NodeId,
        link: Option<LinkId>,
        start_quarters: i32,
        turn: i32,
        t: f64,
    ) -> Result<Self, &'static str> {
        if !(0.0..=1.0).contains(&t) {
            return Err("preview time outside the move");
        }
        let dimensions = map.dimensions();
        let center = |node| {
            map.floors()
                .get(&node)
                .map(|&cell| dimensions.center(cell))
                .ok_or("missing preview floor")
        };
        let from = center(from)?;
        let to = center(to)?;
        let smooth = t * t * (3.0 - 2.0 * t);
        let traversal = link.and_then(|id| map.traversal(id)).copied();
        let mut eye = match (link, traversal) {
            _ if from == to => to,
            // Portals clear only their endpoints. Always land exactly on the final sample.
            (_, Some(Traversal::Portal)) => to,
            (_, Some(Traversal::Walk | Traversal::Stair)) if t == 1.0 => to,
            (Some(LinkId::Transition(id)), Some(Traversal::Stair)) => {
                let flight = map.stair_flight(id).ok_or("missing compiled stair")?;
                along(&flight.route, smooth)
            }
            (_, Some(Traversal::Walk)) if from[1] != to[1] => {
                // Automatic Steps lift half a body width short of the upper floor.
                let axis = if from[0] == to[0] { 2 } else { 0 };
                let offset = f64::from(dimensions.body_width_mm) / 2000.0;
                let uphill = (to[axis] - from[axis]).signum() * (to[1] - from[1]).signum();
                let mut lift = from;
                lift[axis] = (from[axis] + to[axis]) * 0.5 - uphill * offset;
                let mut drop = lift;
                drop[1] = to[1];
                along(&[from, lift, drop, to], smooth)
            }
            (_, Some(Traversal::Walk)) => {
                std::array::from_fn(|i| from[i] + (to[i] - from[i]) * smooth)
            }
            _ => return Err("missing traversable preview route"),
        };
        eye[1] += f64::from(dimensions.eye_mm) / 1000.0;
        let yaw = (f64::from(start_quarters) + f64::from(turn) * smooth) * FRAC_PI_2;
        Ok(Self { eye, yaw })
    }
}

// The compiled flight includes its vertical segments. Cutting across their corners
// could put the camera inside a tread or on the wrong side of a low ceiling.
fn along(route: &[[f64; 3]], fraction: f64) -> [f64; 3] {
    let length = |pair: &[[f64; 3]]| {
        (0..3)
            .map(|axis| (pair[1][axis] - pair[0][axis]).abs())
            .sum::<f64>()
    };
    let mut left = route.windows(2).map(length).sum::<f64>() * fraction;
    for pair in route.windows(2) {
        let distance = length(pair);
        if left < distance {
            return std::array::from_fn(|i| {
                pair[0][i] + (pair[1][i] - pair[0][i]) * (left / distance)
            });
        }
        left -= distance;
    }
    *route
        .last()
        .expect("the foot route contains both endpoints")
}
