//! With yaw only, each column is one plan ray through the compiled geometry.
use bdrpg::dungeon::{BoundaryKind, TransitionId};
use bdrpg::navigation::{Block, CompiledMap, LinkId, StairFlight};
use bdrpg::spatial::Side;
use bevy_egui::egui::{Color32, ColorImage};
use std::ops::Range;

const VOID: Color32 = Color32::from_rgb(28, 33, 43);
const WALL: Color32 = Color32::from_rgb(197, 170, 139);
const EXTERIOR: Color32 = Color32::from_rgb(165, 153, 139);
const DOOR: Color32 = Color32::from_rgb(239, 162, 72);
const RAMP: Color32 = Color32::from_rgb(195, 173, 135);
const TREAD: Color32 = Color32::from_rgb(228, 204, 158);
const RISER: Color32 = Color32::from_rgb(172, 145, 108);
const FLOOR: [Color32; 2] = [
    Color32::from_rgb(120, 109, 94),
    Color32::from_rgb(138, 125, 106),
];

pub(super) fn render(map: &CompiledMap, eye: [f64; 3], yaw: f64, size: [usize; 2]) -> ColorImage {
    let image = ColorImage::filled(size, VOID);
    if image.pixels.is_empty() {
        return image;
    }
    let dims = map.dimensions();
    let far = 24.0 * dims.cell_meters();
    let (sin, cos) = yaw.sin_cos();
    let width = size[0] as f64;
    let focal = 0.5 * width / 40_f64.to_radians().tan();
    let rays = (0..size[0])
        .map(|x| {
            let offset = (x as f64 + 0.5 - width * 0.5) / focal;
            [sin + cos * offset, -cos + sin * offset]
        })
        .collect();
    let mut frame = Frame {
        depth: vec![far; image.pixels.len()],
        image,
        eye,
        sin,
        cos,
        focal,
        far,
        rays,
        elevation: f64::from(dims.elevation_mm) / 1000.0,
    };

    for plan in map.boundaries() {
        let color = if plan.boundary.kind == BoundaryKind::Door {
            DOOR
        } else {
            WALL
        };
        for &block in &plan.blocks {
            frame.draw(block, color);
        }
    }
    for &block in map.generated_walls().values() {
        frame.draw(block, EXTERIOR);
    }
    for (&link, _) in map.links().range(LinkId::Transition(TransitionId(0))..) {
        let LinkId::Transition(id) = link else {
            continue;
        };
        if let Some(flight) = map.stair_flight(id) {
            frame.flight(flight);
        }
    }
    // Divide after multiplying, as for walls, so adjacent blocks share exact edges.
    let edge = |n: f64| n * f64::from(dims.cell_mm) / 1000.0;
    for cell in map.floors().values() {
        let (x, y, z) = (
            f64::from(cell.x),
            dims.height(cell.level),
            f64::from(cell.z),
        );
        let slab = Block {
            min: [edge(x), y, edge(z)],
            max: [edge(x + 1.0), y, edge(z + 1.0)],
        };
        frame.draw(slab, FLOOR[((cell.x ^ cell.z) & 1) as usize]);
    }
    for &front in map.step_risers() {
        frame.draw(front, RISER);
    }
    for ramp in map.ramps().values() {
        frame.project(ramp.bounds, RAMP, Some(ramp.ascent));
    }
    frame.image
}

struct Frame {
    image: ColorImage,
    depth: Vec<f64>,
    eye: [f64; 3],
    sin: f64,
    cos: f64,
    focal: f64,
    far: f64,
    rays: Vec<[f64; 2]>,
    elevation: f64,
}

impl Frame {
    fn flight(&mut self, flight: &StairFlight) {
        // Compiled treads follow the link. Draw from the lower landing either way.
        let start = flight.route[0];
        let end = *flight.route.last().unwrap();
        let uphill = start[1] < end[1];
        let (low, high) = if uphill { (start, end) } else { (end, start) };
        let axis = if low[0] == high[0] { 2 } else { 0 };
        let mut bottom = low[1];
        let count = flight.treads.len();
        for i in 0..count {
            let tread = flight.treads[if uphill { i } else { count - 1 - i }];
            self.draw(tread, TREAD);
            let mut riser = tread;
            let front = low[axis].clamp(tread.min[axis], tread.max[axis]);
            riser.min[axis] = front;
            riser.max[axis] = front;
            riser.min[1] = bottom;
            self.draw(riser, RISER);
            bottom = tread.min[1];
        }
    }

    fn draw(&mut self, block: Block, color: Color32) {
        self.project(block, color, None);
    }

    fn project(&mut self, block: Block, color: Color32, ascent: Option<Side>) {
        let [x, y, z] = self.eye;
        let [x0, low, z0] = [block.min[0] - x, block.min[1] - y, block.min[2] - z];
        let [x1, high, z1] = [block.max[0] - x, block.max[1] - y, block.max[2] - z];
        let [width, height] = self.image.size;

        // The camera-space bounding box limits the work even for a dense map.
        let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        let (rx, rz) = ((x1 - x0) * 0.5, (z1 - z0) * 0.5);
        let center = self.sin * cx - self.cos * cz;
        let extent = self.sin.abs() * rx + self.cos.abs() * rz;
        let near = (center - extent).max(0.0);
        let far = (center + extent).min(self.far);
        if near > far || far <= 0.0 || span(-high, -low, near, far, height, self.focal).is_empty() {
            return;
        }
        let riser = x0 == x1 || z0 == z1;
        let side = self.cos * cx + self.sin * cz;
        let radius = self.cos.abs() * rx + self.sin.abs() * rz;
        let (plane, cap) = if low >= 0.0 {
            (low, color.lerp_to_gamma(VOID, 0.55))
        } else {
            (high, color)
        };
        for col in span(side - radius, side + radius, near, far, width, self.focal) {
            let [dx, dz] = self.rays[col];
            let (nx, fx) = slab(x0, x1, dx);
            let (nz, fz) = slab(z0, z1, dz);
            let enter = nx.max(nz).max(0.0);
            let exit = fx.min(fz).min(self.far);
            // A ray crosses a riser at one depth; a ray along its edge sees no face.
            let visible = if riser {
                enter == exit && enter > 0.0
            } else {
                enter < exit
            };
            if !visible {
                continue;
            }
            let incline = ascent.map(|side| {
                let (toe, crest, direction) = match side {
                    Side::North => (z1, z0, dz),
                    Side::East => (x0, x1, dx),
                    Side::South => (z0, z1, dz),
                    Side::West => (x1, x0, dx),
                };
                let grade = (high - low) / (crest - toe);
                let top = (low + (direction * enter - toe) * grade).clamp(low, high);
                (top, direction * grade)
            });
            let face = if nx > nz {
                color.lerp_to_gamma(VOID, 0.2)
            } else {
                color
            };
            for row in span(-high, -low, enter, exit, height, self.focal) {
                let i = row * width + col;
                if self.depth[i] <= enter {
                    continue;
                }
                let slope = (height as f64 * 0.5 - row as f64 - 0.5) / self.focal;
                let hit = slope * enter;
                let (distance, vertical) = if let Some((top, grade)) = incline {
                    // At the near face a ray either hits the side, climbs to the base,
                    // or converges with the inclined top before leaving the footprint.
                    let d = if hit < low && slope > 0. {
                        low / slope
                    } else if hit > top && slope < grade {
                        enter + (hit - top) / (grade - slope)
                    } else if enter > 0. && (low..=top).contains(&hit) {
                        enter
                    } else {
                        continue;
                    };
                    if d > exit {
                        continue;
                    }
                    (d, d == enter)
                } else {
                    let vertical = riser || (low < hit && hit < high);
                    (if vertical { enter } else { plane / slope }, vertical)
                };
                if distance >= 0.0 && distance < self.depth[i] {
                    self.depth[i] = distance;
                    let shade = if vertical {
                        courses(
                            face,
                            (y + hit) / self.elevation,
                            enter / (self.focal * self.elevation),
                        )
                    } else {
                        cap
                    };
                    let fog = distance / self.far;
                    self.image.pixels[i] = shade.lerp_to_gamma(VOID, (fog * (2.0 - fog)) as f32);
                }
            }
        }
    }
}

// Project a signed interval to pixel centres. At the eye plane an outward edge
// projects to infinity, clipped to the image, while a zero edge uses the far end.
fn span(min: f64, max: f64, near: f64, far: f64, size: usize, focal: f64) -> Range<usize> {
    let pixel = |n: f64| (((size as f64 - 1.0) * 0.5 + focal * n).ceil() as usize).min(size);
    let first = if min < 0.0 { near.abs() } else { far };
    let last = if max > 0.0 { near.abs() } else { far };
    pixel(min / first)..pixel(max / last)
}

fn slab(min: f64, max: f64, direction: f64) -> (f64, f64) {
    if direction > 0.0 {
        (min / direction, max / direction)
    } else if direction < 0.0 {
        (max / direction, min / direction)
    } else if min <= 0.0 && max >= 0.0 {
        (f64::NEG_INFINITY, f64::INFINITY)
    } else {
        (f64::INFINITY, f64::NEG_INFINITY)
    }
}

fn courses(face: Color32, level: f64, levels_per_pixel: f64) -> Color32 {
    if levels_per_pixel == 0.0 || levels_per_pixel >= 2.0 {
        return face;
    }
    let stride = if levels_per_pixel > 0.4 { 4.0 } else { 1.0 };
    let line = (level / stride).round() * stride;
    let coverage = (1.1 - (level - line).abs() / levels_per_pixel).clamp(0.0, 1.0);
    let strength = if line as i64 % 4 == 0 { 0.42 } else { 0.24 };
    face.lerp_to_gamma(VOID, strength * coverage as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, Dungeon, Edit, NodeId, Transition, TransitionKind};
    use bdrpg::metrics::Dimensions;
    use bdrpg::spatial::{Cell, Side};
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

    #[test]
    fn clockwise_turn_reveals_the_east_door_in_front_of_the_far_wall() {
        let hall = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
                Edit::SetExteriorWalls(true),
                Edit::Open(NodeId(1), Side::North),
            ])
            .unwrap();
        let doorway = hall
            .edited(&[Edit::SetBoundary(
                NodeId(1),
                Side::East,
                Boundary {
                    id: BoundaryId(2),
                    kind: BoundaryKind::Door,
                },
            )])
            .unwrap();
        let view = |d: &Dungeon, yaw| render(&d.compile(), [1.0, 1.65, 1.0], yaw, [101, 81]);
        let turning = view(&doorway, FRAC_PI_4);
        assert_eq!(turning[(43, 40)], VOID);
        assert_ne!(turning[(57, 40)], VOID);

        let east = view(&doorway, FRAC_PI_2);
        let wall = view(&hall, FRAC_PI_2);
        let frame = view(
            &doorway.edited(&[Edit::SetExteriorWalls(false)]).unwrap(),
            FRAC_PI_2,
        );
        assert_ne!(wall[(50, 40)], VOID);
        assert_eq!(east[(50, 40)], wall[(50, 40)]);
        assert_eq!(frame[(50, 40)], VOID);
        for trim in [(5, 40), (95, 40), (50, 0)] {
            assert_ne!(frame[trim], VOID);
            assert_ne!(east[trim], wall[trim]);
            assert_eq!(east[trim], frame[trim]);
        }
    }

    #[test]
    fn step_fronts_join_only_the_two_levels_in_all_four_directions() {
        use Side::*;
        let lower = Cell::new(0, 0, 0);
        for (i, side) in [North, East, South, West].into_iter().enumerate() {
            let mut upper = lower.neighbor(side).unwrap();
            upper.level = "0.6".parse().unwrap();
            let floors = Dungeon::default()
                .edited(&[Edit::Paint(NodeId(1), lower), Edit::Paint(NodeId(2), upper)])
                .unwrap();
            let view = |d: &Dungeon, y: f64, reverse: bool| {
                let cell = if reverse { upper } else { lower };
                let [x, _, z] = cell.center_meters();
                let yaw = (i + if reverse { 2 } else { 0 }) as f64 * FRAC_PI_2;
                render(&d.compile(), [x, y, z], yaw, [31, 31])[(15, 15)]
            };
            let open = floors.edited(&[Edit::Open(NodeId(1), side)]).unwrap();
            for reverse in [false, true] {
                assert_ne!(view(&floors, 0.075, reverse), VOID);
                assert_eq!(view(&floors, -0.01, reverse), VOID);
                assert_eq!(view(&open, 0.075, reverse), VOID);
            }
        }
    }

    #[test]
    fn smooth_uphill_projects_the_top_and_side_without_filling_the_space_below() {
        use Side::*;
        let floor = Cell::new(0, 0, 0);
        for (i, side) in [East, South, West, North].into_iter().enumerate() {
            let mut upper = floor.neighbor(side).unwrap();
            upper.level = "0.6".parse().unwrap();
            let map = Dungeon::default()
                .edited(&[
                    Edit::Paint(NodeId(1), floor),
                    Edit::Paint(NodeId(2), upper),
                    Edit::SetSmoothUphill(NodeId(1), true),
                ])
                .unwrap()
                .compile();
            let yaw = i as f64 * FRAC_PI_2;
            let view = |height| {
                let (sin, cos) = yaw.sin_cos();
                let eye = [1. + 0.5 * cos - 2. * sin, height, 1. + 0.5 * sin + 2. * cos];
                render(&map, eye, yaw, [121, 121])
            };
            // At one third of the run the top is 0.05 m high. The centre ray
            // crosses the two-metre width at depths 1..3 m, with focal length 72.1 px.
            let across = view(0.42);
            assert_eq!(across[(60, 68)], VOID, "above the incline {side:?}");
            assert_ne!(across[(60, 69)], VOID, "grazing the incline {side:?}");
            assert!(
                across[(60, 89)].r() > FLOOR[0].r(),
                "vertical side {side:?}"
            );
            assert_eq!(view(-0.1)[(60, 60)], VOID, "underneath {side:?}");
        }
    }

    #[test]
    fn courses_follow_world_elevation_across_a_corner_at_the_grid_limit() {
        let dims = Dimensions {
            elevation_mm: 300,
            eye_mm: 600,
            ..Dimensions::default()
        };
        let cell = Cell::new(i32::MAX, i32::MIN, -5);
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dims),
                Edit::Paint(NodeId(1), cell),
                Edit::SetExteriorWalls(true),
                Edit::SetBoundary(
                    NodeId(1),
                    Side::West,
                    Boundary {
                        id: BoundaryId(1),
                        kind: BoundaryKind::Wall,
                    },
                ),
            ])
            .unwrap()
            .compile();
        let mut eye = dims.center(cell);
        eye[1] += 0.6;
        let front = render(&map, eye, 0.0, [101, 81]);
        // The horizon cuts level -3, and the stronger line at -4 is 20 pixels below.
        assert!(front[(50, 60)].r() < front[(50, 40)].r());
        let corner = render(&map, eye, -FRAC_PI_4, [101, 81]);
        for x in [25, 75] {
            assert!(corner[(x, 40)].r() < corner[(x, 43)].r());
        }
        eye[2] = f64::from(cell.z) * 2.0 + 0.1001;
        assert_ne!(render(&map, eye, 0.0, [1, 1])[(0, 0)], VOID);
    }

    #[test]
    fn the_flight_adds_treads_below_two_overlapping_floors() {
        let base = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -2, 4)),
                Edit::Paint(NodeId(3), Cell::new(0, -2, 12)),
            ])
            .unwrap();
        let id = TransitionId(1);
        let stairs = base
            .edited(&[
                Edit::AddTransition(Transition {
                    id,
                    from: NodeId(1),
                    to: NodeId(2),
                    kind: TransitionKind::Stair,
                }),
                Edit::SetStairRun(id, true),
            ])
            .unwrap();
        let view = |d: &Dungeon| render(&d.compile(), [1.0, 1.65, 1.0], 0.0, [101, 101]);
        let image = view(&stairs);
        assert_ne!(image[(50, 30)], VOID);
        assert_ne!(image[(50, 60)], VOID);
        assert_eq!(view(&base)[(50, 75)], VOID);
        assert_ne!(image[(50, 75)], VOID);
    }

    #[test]
    fn stair_fronts_join_the_treads_without_closing_the_sides() {
        let eye = [1.0, 1.65, 1.0];
        for (x, z, yaw) in [
            (0, -2, 0.0),
            (2, 0, FRAC_PI_2),
            (0, 2, std::f64::consts::PI),
            (-2, 0, -FRAC_PI_2),
        ] {
            for (from, to) in [(1, 2), (2, 1)] {
                let id = TransitionId(1);
                let base = Dungeon::default()
                    .edited(&[
                        Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                        Edit::Paint(NodeId(2), Cell::new(x, z, 12)),
                        Edit::AddTransition(Transition {
                            id,
                            from: NodeId(from),
                            to: NodeId(to),
                            kind: TransitionKind::Stair,
                        }),
                    ])
                    .unwrap();
                let view = |map: &CompiledMap| render(map, eye, yaw, [161, 91]);
                assert_eq!(view(&base.compile())[(80, 45)], VOID);
                let map = base
                    .edited(&[Edit::SetStairRun(id, true)])
                    .unwrap()
                    .compile();
                let image = view(&map);
                assert!((0..91).all(|y| image[(80, y)] != VOID));
                assert!(image[(80, 54)].r() > image[(80, 50)].r());
                assert_eq!(image[(0, 0)], VOID);
                if z == -2 {
                    let side = render(&map, [-1., 0.125, 0.65], FRAC_PI_2, [101, 81]);
                    assert_eq!(side[(50, 40)], VOID);
                }
            }
        }
    }
}
