//! With yaw only, each column is one plan ray through the compiled geometry.
use bdrpg::dungeon::{BoundaryKind, TransitionId};
use bdrpg::navigation::{Block, CompiledMap, LinkId, Ramp, StairFlight};

mod grade_walls;
use bdrpg::spatial::Side;
use bevy_egui::egui::{Color32, ColorImage};
use std::ops::Range;

const VOID: Color32 = Color32::from_rgb(28, 33, 43);
const WALL: Color32 = Color32::from_rgb(197, 170, 139);
const EXTERIOR: Color32 = Color32::from_rgb(165, 153, 139);
const DOOR: Color32 = Color32::from_rgb(239, 162, 72);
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
    let flights: Vec<_> = map
        .links()
        .range(LinkId::Transition(TransitionId(0))..)
        .filter_map(|(&link, _)| match link {
            LinkId::Transition(id) => map.stair_flight(id),
            LinkId::Neighbor(..) => None,
        })
        .collect();
    let trims = grade_walls::trims(map, &flights);
    for (edge, &block) in map.generated_walls() {
        if let Some(trim) = trims.get(edge) {
            for &(block, plane) in &trim.parts {
                frame.project(block, EXTERIOR, plane.map(Profile::Crest));
            }
            if let Some(contact) = trim.contact.filter(|face| face.visible_from(eye)) {
                frame.project(
                    contact.bounds,
                    EXTERIOR,
                    Some(Profile::Contact(contact.floor)),
                );
            }
        } else {
            frame.draw(block, EXTERIOR);
        }
    }
    for flight in flights {
        frame.flight(flight);
    }
    // Divide after multiplying, as for walls, so adjacent blocks share exact edges.
    let edge = |n: f64| n * f64::from(dims.cell_mm) / 1000.0;
    for (&id, cell) in map.floors().iter() {
        let color = floor_color(i64::from(cell.x), i64::from(cell.z));
        if let Some(flats) = map.graded_floor_flats(id) {
            for &flat in flats {
                frame.draw(flat, color);
            }
            continue;
        }
        let (x, y, z) = (
            f64::from(cell.x),
            dims.height(cell.level),
            f64::from(cell.z),
        );
        let slab = Block {
            min: [edge(x), y, edge(z)],
            max: [edge(x + 1.0), y, edge(z + 1.0)],
        };
        frame.draw(slab, color);
    }
    for &front in map.step_risers() {
        frame.draw(front, RISER);
    }
    for run in map.smooth_runs() {
        let plane = Plane::ramp(run);
        let cell = map.floors()[&run.from];
        let transverse = i64::from(if plane.axis == 0 { cell.z } else { cell.x });
        let checker = FloorColors {
            transverse,
            cell_m: dims.cell_meters(),
        };
        frame.project(run.bounds, FLOOR[0], Some(Profile::Surface(plane, checker)));
    }
    frame.image
}

fn floor_color(x: i64, z: i64) -> Color32 {
    FLOOR[((x ^ z) & 1) as usize]
}

#[derive(Clone, Copy)]
struct FloorColors {
    transverse: i64,
    cell_m: f64,
}

impl FloorColors {
    fn at(self, along_run: f64) -> Color32 {
        // The ramp is one cell wide. Resolve its original checker by world
        // position at the single real plane hit, not with extra surface pieces.
        floor_color((along_run / self.cell_m).floor() as i64, self.transverse)
    }
}

fn ascent_axis(side: Side) -> (usize, bool) {
    match side {
        Side::North => (2, false),
        Side::East => (0, true),
        Side::South => (2, true),
        Side::West => (0, false),
    }
}

#[derive(Clone, Copy)]
struct Plane {
    axis: usize,
    start: f64,
    height: f64,
    grade: f64,
}

impl Plane {
    fn through(axis: usize, low: [f64; 3], high: [f64; 3]) -> Self {
        Self {
            axis,
            start: low[axis],
            height: low[1],
            grade: (high[1] - low[1]) / (high[axis] - low[axis]),
        }
    }

    fn ramp(run: &Ramp) -> Self {
        let (axis, positive) = ascent_axis(run.ascent);
        let (mut low, mut high) = (run.bounds.min, run.bounds.max);
        if !positive {
            std::mem::swap(&mut low[axis], &mut high[axis]);
        }
        Self::through(axis, low, high)
    }

    fn height_at(self, axis_position: f64) -> f64 {
        self.height + self.grade * (axis_position - self.start)
    }
}

#[derive(Clone, Copy)]
enum Profile {
    /// A real, two-sided floor with no vertical faces.
    Surface(Plane, FloorColors),
    /// Render-only cap on a generated rectangular wall.
    Crest(Plane),
    /// Zero-thickness inside finish, clipped at the actual floor.
    Contact(Plane),
}

#[derive(Clone, Copy)]
enum Face {
    Top,
    Bottom,
    Vertical,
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

    fn project(&mut self, block: Block, color: Color32, profile: Option<Profile>) {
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
        let underside = color.lerp_to_gamma(VOID, 0.55);
        let (plane, cap) = if low >= 0.0 {
            (low, Face::Bottom)
        } else {
            (high, Face::Top)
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
            let incline = profile.map(|profile| {
                let plane = match profile {
                    Profile::Surface(plane, _)
                    | Profile::Crest(plane)
                    | Profile::Contact(plane) => plane,
                };
                let direction = if plane.axis == 0 { dx } else { dz };
                (
                    profile,
                    plane.height_at(self.eye[plane.axis]) - y,
                    direction * plane.grade,
                )
            });
            let x_face = match profile {
                Some(Profile::Contact(floor)) => floor.axis == 2,
                _ => nx > nz,
            };
            let face = if x_face {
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
                let (distance, surface) = if let Some((profile, at_eye, grade)) = incline {
                    let crest = matches!(profile, Profile::Crest(_));
                    let top = at_eye + grade * enter;
                    let (d, surface) = if matches!(profile, Profile::Contact(_)) {
                        // At one depth, span already clips the shared upper edge.
                        // Rechecking it in world space can drop the boundary row.
                        if hit < top {
                            continue;
                        }
                        (enter, Face::Vertical)
                    } else if crest && hit < low && slope > 0.0 {
                        (low / slope, Face::Bottom)
                    } else if crest && enter > 0.0 && low < hit && hit < top {
                        (enter, Face::Vertical)
                    } else if slope != grade && (!crest || hit >= top) {
                        // Solve against the same world plane along the entire run.
                        // A coplanar ray doesn't hit an identifiable surface.
                        let d = at_eye / (slope - grade);
                        (
                            d,
                            if slope < grade {
                                Face::Top
                            } else {
                                Face::Bottom
                            },
                        )
                    } else {
                        continue;
                    };
                    if d <= 0.0 || !(enter..=exit).contains(&d) {
                        continue;
                    }
                    (d, surface)
                } else if riser || (low < hit && hit < high) {
                    (enter, Face::Vertical)
                } else {
                    (plane / slope, cap)
                };
                if distance >= 0.0 && distance < self.depth[i] {
                    self.depth[i] = distance;
                    let surface_color = match profile {
                        Some(Profile::Surface(plane, checker)) => {
                            let step = if plane.axis == 0 { dx } else { dz };
                            checker.at(self.eye[plane.axis] + step * distance)
                        }
                        _ => color,
                    };
                    let shade = match surface {
                        Face::Top => surface_color,
                        Face::Bottom if matches!(profile, Some(Profile::Surface(..))) => {
                            surface_color.lerp_to_gamma(VOID, 0.55)
                        }
                        Face::Bottom => underside,
                        Face::Vertical => courses(
                            face,
                            (y + hit) / self.elevation,
                            enter / (self.focal * self.elevation),
                        ),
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

    fn equal_rises(smooth: bool, walls: bool) -> Dungeon {
        let mut middle = Cell::new(0, -1, 0);
        middle.level = "0.6".parse().unwrap();
        let mut high = Cell::new(0, -2, 0);
        high.level = "1.2".parse().unwrap();
        let mut edits = vec![
            Edit::SetExteriorWalls(walls),
            Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(2), middle),
            Edit::Paint(NodeId(3), high),
            Edit::Paint(NodeId(4), Cell::new(0, 1, 0)),
            Edit::Paint(NodeId(5), Cell::new(0, 2, 0)),
        ];
        if smooth {
            edits.extend([
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetSmoothUphill(NodeId(2), true),
            ]);
        }
        Dungeon::default().edited(&edits).unwrap()
    }

    #[test]
    fn one_planar_floor_replaces_both_wedges_and_the_middle_landing() {
        let eye = [1.0, 1.65, 5.0];
        let map = equal_rises(true, false).compile();
        let image = render(&map, eye, 0., [321, 181]);
        let focal = 160.5 / 40_f64.to_radians().tan();
        for x in [146, 160, 174] {
            for row in 130..=160 {
                // The plane through (z,y)=(1,0),(-1,.15),(-3,.30) has
                // y=.075(d-4) at depth d from this eye.
                let rise = (90. - row as f64) / focal;
                let distance = 1.95 / (0.075 - rise);
                assert!((4.0..8.0).contains(&distance));
                let fog = distance / 48.0;
                // Ordinary tile colors change at their plan boundaries, not via
                // a separate horizontal surface or a bevel at each color change.
                let z = ((eye[2] - distance) / 2.0).floor() as i32;
                let expected =
                    FLOOR[(z & 1) as usize].lerp_to_gamma(VOID, (fog * (2.0 - fog)) as f32);
                assert_eq!(image[(x, row)], expected, "plane sample at ({x},{row})");
            }
        }
    }

    #[test]
    fn both_flank_silhouettes_follow_the_same_line_in_both_finishes() {
        let eye = [1.0, 1.65, 5.0];
        let [width, height] = [801, 451];
        let focal = 400.5 / 40_f64.to_radians().tan();
        for smooth in [false, true] {
            let map = equal_rises(smooth, true).compile();
            let image = render(&map, eye, 0., [width, height]);
            for x in [0.1_f64, 1.9] {
                // The two inner faces (not their centerlines) are at x=.1 and x=1.9.
                // At z=.5 the crest is 3.0375 m; at z=-.5 it is 3.1125 m.
                for (z, y, hits) in [
                    (0.5, 3.020, true),
                    (0.5, 3.065, false),
                    (-0.5, 3.090, true),
                    (-0.5, 3.130, false),
                ] {
                    let depth = eye[2] - z;
                    let col = (400. + focal * (x - eye[0]) / depth).round() as usize;
                    let row = (225. - focal * (y - eye[1]) / depth).round() as usize;
                    assert_eq!(
                        image[(col, row)] != VOID,
                        hits,
                        "at ({x}, {y}, {z}), smooth={smooth}"
                    );
                }
            }
        }
    }

    #[test]
    fn crest_trim_keeps_both_original_wall_widths_bases_and_flat_ends() {
        for smooth in [false, true] {
            let map = equal_rises(smooth, true).compile();
            let trim = grade_walls::trims(&map, &[]);
            assert_eq!(trim.len(), 6);
            for (side, x_span) in [(Side::West, [-0.1, 0.1]), (Side::East, [1.9, 2.1])] {
                for node in [NodeId(1), NodeId(2), NodeId(3)] {
                    let edge = map.floors()[&node].edge(side);
                    let physical = map.generated_walls()[&edge];
                    let parts = &trim[&edge].parts;
                    let (part, plane) = parts.last().unwrap();
                    let plane = plane.unwrap();
                    assert_eq!([part.min[0], part.max[0]], x_span);
                    assert_eq!(part.min[1], physical.min[1]);
                    assert_eq!(plane.axis, 2);
                    assert!((plane.grade + 0.075).abs() < 1e-12);
                    for station in [part.min[2], part.max[2]] {
                        let top = plane.height_at(station);
                        assert!((top - (3.075 - 0.075 * station)).abs() < 1e-12);
                        assert!((top - physical.max[1]).abs() < 0.075 + 1e-12);
                    }
                    if node == NodeId(2) {
                        assert_eq!(parts.len(), 1);
                    } else {
                        let (flat, cap) = parts[0];
                        assert!(cap.is_none());
                        assert_eq!(flat.max[1], physical.max[1]);
                        let bounds = if node == NodeId(1) {
                            [1.0, 2.0]
                        } else {
                            [-4.0, -3.0]
                        };
                        assert_eq!([flat.min[2], flat.max[2]], bounds);
                    }
                }
            }
        }
    }

    #[test]
    fn no_daylight_at_the_wall_base_from_either_normal_eye_approach() {
        use std::f64::consts::PI;
        let mut high_apron = Cell::new(0, -3, 0);
        high_apron.level = "1.2".parse().unwrap();
        let map = equal_rises(true, true)
            .edited(&[Edit::Paint(NodeId(6), high_apron)])
            .unwrap()
            .compile();
        let focal = 400.5 / 40_f64.to_radians().tan();
        for (eye, yaw, direction) in [([1., 1.65, 5.], 0., 1.), ([1., 1.95, -5.], PI, -1.)] {
            let image = render(&map, eye, yaw, [801, 451]);
            for x in [0.1_f64, 1.9] {
                // At z=-0.05 the raised wall begins at 0.15 m and the plane is
                // at 0.07875 m. Aim into the old base clearance at y=0.12.
                let depth = (eye[2] + 0.05_f64).abs();
                let col = (400. + direction * focal * (x - eye[0]) / depth).round() as usize;
                let row = (225. - focal * (0.12 - eye[1]) / depth).round() as usize;
                assert_ne!(image[(col, row)], VOID, "wall base at {x}, yaw {yaw}");
            }
        }
        // Where physically accessible views from below could exist, the trim
        // leaves the real base intact, not a new opaque strip down to y=0.
        assert_eq!(
            render(&map, [1., 0.05, -0.05], FRAC_PI_2, [81, 61])[(40, 30)],
            VOID
        );
    }

    #[test]
    fn both_inside_walls_cover_the_join_with_the_smooth_finish() {
        let eye = [1., 1.65, 5.];
        let view = |walls| render(&equal_rises(true, walls).compile(), eye, 0., [768, 432]);
        let image = view(true);
        let floor = view(false);
        let focal = 384. / 40_f64.to_radians().tan();
        let face = EXTERIOR.lerp_to_gamma(VOID, 0.2);
        let mut leaks = Vec::new();
        // The 0.15 m join lands on pixel centers. All three rows miss the
        // mortar lines. The first floor pixel follows the actual incline.
        for (left, join, first_floor) in [(304, 348, 354), (307, 343, 347)] {
            let fog = 0.9 * focal / (383.5 - left as f64) / 48.;
            let wall = face.lerp_to_gamma(VOID, (fog * (2. - fog)) as f32);
            for col in [left, 767 - left] {
                for row in join - 1..=join + 1 {
                    if image[(col, row)] != wall {
                        leaks.push((col, row, image[(col, row)], wall));
                    }
                }
                assert_eq!(image[(col, first_floor)], floor[(col, first_floor)]);
            }
        }
        assert!(leaks.is_empty(), "column, row, actual, wall: {leaks:?}");
    }

    #[test]
    fn inside_faces_meet_the_true_plane_without_closing_exterior_or_underpass_air() {
        let base = equal_rises(true, true);
        let map = base.compile();
        let prefix =
            |map: &CompiledMap, x, y, z, yaw| render(map, [x, y, z], yaw, [81, 61])[(40, 30)];
        // Horizontal rays across both contact triangles. The plane at these
        // stations is .07875/.22875 m, below the .15/.30 m physical wall bases.
        for (station, floor, base_y) in [(-0.05, 0.07875, 0.15), (-2.05, 0.22875, 0.30)] {
            let gap = (floor + base_y) * 0.5;
            for yaw in [-FRAC_PI_2, FRAC_PI_2] {
                assert_ne!(prefix(&map, 1., gap, station, yaw), VOID);
                assert_eq!(prefix(&map, 1., floor - 0.01, station, yaw), VOID);
            }
            // Even the far interior face must not hide the original air from outside.
            assert_eq!(prefix(&map, -1., gap, station, FRAC_PI_2), VOID);
            assert_eq!(prefix(&map, 3., gap, station, -FRAC_PI_2), VOID);
        }
        for unchanged in [
            equal_rises(false, true),
            base.edited(&[Edit::SetSmoothUphill(NodeId(2), false)])
                .unwrap(),
            base.edited(&[Edit::Open(NodeId(2), Side::East)]).unwrap(),
            base.edited(&[Edit::Paint(NodeId(6), Cell::new(0, 1, -12))])
                .unwrap(),
        ] {
            let map = unchanged.compile();
            for yaw in [-FRAC_PI_2, FRAC_PI_2] {
                assert_eq!(prefix(&map, 1., 0.12, -0.05, yaw), VOID);
            }
        }
    }

    #[test]
    fn contact_visibility_is_geometric_and_stable_while_walking_the_lane() {
        let map = equal_rises(true, true).compile();
        let trims = grade_walls::trims(&map, &[]);
        let contacts: Vec<_> = trims.values().filter_map(|trim| trim.contact).collect();
        assert_eq!(contacts.len(), 4);
        let path = [5, 4, 1, 2, 3, 2, 1, 4, 5].map(NodeId);
        for pair in path.windows(2) {
            let route = map.walk_route(LinkId::Neighbor(pair[0], pair[1])).unwrap();
            for segment in route.points().windows(2) {
                for i in 0..=16 {
                    let t = f64::from(i) / 16.0;
                    let eye: [f64; 3] = std::array::from_fn(|axis| {
                        segment[0][axis] + t * (segment[1][axis] - segment[0][axis])
                    });
                    // An eye 1 mm above support (and the ordinary eye) sees
                    // matching faces throughout the approach and both joins.
                    for height in [0.001, 1.65] {
                        let mut raised = eye;
                        raised[1] += height;
                        // Turning has no effect on this position-only test.
                        assert!(contacts.iter().all(|face| face.visible_from(raised)));
                    }
                }
            }
        }
        for face in contacts {
            let station = (face.bounds.min[2] + face.bounds.max[2]) / 2.0;
            let ground = face.floor.height_at(station);
            for (x, expected) in [
                (0.09999, false),
                (0.10001, true),
                (1.89999, true),
                (1.90001, false),
            ] {
                assert_eq!(face.visible_from([x, ground + 0.00001, station]), expected);
            }
            assert!(!face.visible_from([1., ground - 0.00001, station]));
        }
    }

    #[test]
    fn authored_flanks_and_local_stacks_keep_the_original_blocks() {
        let base = equal_rises(false, true);
        assert!(!grade_walls::trims(&base.compile(), &[]).is_empty());
        for edit in [
            Edit::Open(NodeId(2), Side::East),
            Edit::SetBoundary(
                NodeId(2),
                Side::East,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::Paint(NodeId(6), Cell::new(0, -1, 12)),
            Edit::Paint(NodeId(6), Cell::new(0, 1, -12)),
            Edit::Paint(NodeId(6), Cell::new(1, -1, -12)),
        ] {
            let map = base.edited(&[edit]).unwrap().compile();
            assert!(grade_walls::trims(&map, &[]).is_empty());
        }
        let far = base
            .edited(&[Edit::Paint(NodeId(6), Cell::new(10, 10, -12))])
            .unwrap();
        assert_eq!(grade_walls::trims(&far.compile(), &[]).len(), 6);
    }

    #[test]
    fn a_local_legacy_flight_protects_the_grade_but_a_distant_one_does_not() {
        let base = equal_rises(false, true);
        let id = TransitionId(1);
        for (offset, trims) in [(0, 0), (20, 6)] {
            let map = base
                .edited(&[
                    Edit::Paint(NodeId(6), Cell::new(-2 + offset, -1, 12)),
                    Edit::Paint(NodeId(7), Cell::new(2 + offset, -1, 24)),
                    Edit::AddTransition(Transition {
                        id,
                        from: NodeId(6),
                        to: NodeId(7),
                        kind: TransitionKind::Stair,
                    }),
                    Edit::SetStairRun(id, true),
                ])
                .unwrap()
                .compile();
            assert_eq!(
                grade_walls::trims(&map, &[map.stair_flight(id).unwrap()]).len(),
                trims
            );
        }
        let whole = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(true),
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 1)),
                Edit::Paint(NodeId(3), Cell::new(0, -2, 2)),
            ])
            .unwrap()
            .compile();
        assert!(grade_walls::trims(&whole, &[]).is_empty());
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
    fn smooth_uphill_projects_a_thin_plane_with_real_open_space_below() {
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
            // 0.5 m into the two-metre profile, the plane is 0.0375 m.
            // The cross-ray sees its two-metre width at depths 1..3 m.
            let across = view(0.42);
            assert_eq!(across[(60, 69)], VOID, "above the incline {side:?}");
            assert_ne!(across[(60, 70)], VOID, "grazing the incline {side:?}");
            assert_ne!(across[(60, 87)], VOID, "near the edge {side:?}");
            assert_eq!(across[(60, 88)], VOID, "no vertical face {side:?}");
            assert_eq!(
                view(0.01)[(60, 60)],
                VOID,
                "open air under the incline {side:?}"
            );
            let underside = view(-0.1);
            assert_eq!(underside[(60, 60)], VOID, "underneath {side:?}");
            assert_ne!(underside[(60, 56)], VOID, "real underside {side:?}");
            assert!(underside[(60, 56)].r() < across[(60, 70)].r());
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
