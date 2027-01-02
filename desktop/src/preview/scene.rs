//! A level camera shares one plan ray per column. Tilted views clip by row.
use bdrpg::dungeon::BoundaryKind;
use bdrpg::navigation::{Block, CompiledMap, Ramp};

mod grade_walls;
mod orthographic;
mod pitch;
mod ramp_fronts;
use bdrpg::spatial::Side;
use bevy_egui::egui::{Color32, ColorImage};
pub(super) use orthographic::{
    frame_selected_camera, render_orthographic, render_orthographic_highlighted,
    OrthographicCamera, OrthographicView,
};
use pitch::Pitch;
use std::ops::Range;

const VOID: Color32 = Color32::from_rgb(28, 33, 43);
const WALL: Color32 = Color32::from_rgb(166, 180, 200);
const DOOR: Color32 = Color32::from_rgb(236, 185, 91);
const RISER: Color32 = Color32::from_rgb(76, 164, 161);
const FLOOR: [Color32; 2] = [
    Color32::from_rgb(86, 105, 126),
    Color32::from_rgb(103, 123, 145),
];

#[cfg(test)]
fn render(map: &CompiledMap, eye: [f64; 3], yaw: f64, size: [usize; 2]) -> ColorImage {
    render_look(map, eye, yaw, 0., size, size)
}

pub(super) fn render_look(
    map: &CompiledMap,
    eye: [f64; 3],
    yaw: f64,
    pitch: f64,
    size: [usize; 2],
    samples: [usize; 2],
) -> ColorImage {
    let image = ColorImage::filled(size, VOID);
    if image.pixels.is_empty() {
        return image;
    }
    let dims = map.dimensions();
    let far = 24.0 * dims.cell_meters();
    let (sin, cos) = yaw.sin_cos();
    let width = size[0] as f64;
    let focal = 0.5 * width / 40_f64.to_radians().tan();
    let pitch = Pitch::new(pitch);
    let rays = (0..size[0])
        .map(|x| {
            let offset = (x as f64 + 0.5 - width * 0.5) / focal;
            if pitch.is_some() {
                [cos * offset, sin * offset]
            } else {
                [sin + cos * offset, -cos + sin * offset]
            }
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
        pitch,
        elevation_increment: f64::from(dims.elevation_mm) / 1000.0,
        texels_per_pixel: std::array::from_fn(|axis| {
            size[axis] as f64 / samples[axis].clamp(1, size[axis]) as f64
        }),
    };

    // The longest ray, at a corner of the image, sets how far a wall can be drawn.
    let corner = size.map(|n| n as f64 / (2. * focal));
    let reach = far * (1. + corner[0].powi(2) + corner[1].powi(2)).sqrt();
    visit_scene(map, eye, reach, |block, material, profile| {
        frame.project(block, material, profile);
    });
    frame.image
}

// The same compiled geometry and presentation surfaces serve both projections.
// The first-person eye and reach still limit the expensive sloped-wall work.
fn visit_scene(
    map: &CompiledMap,
    eye: [f64; 3],
    reach: f64,
    mut project: impl FnMut(Block, Material, Option<Profile>),
) {
    let dims = map.dimensions();
    let slopes = grade_walls::slopes(map, eye, reach);
    for plan in map.boundaries() {
        let material = match plan.boundary.kind {
            BoundaryKind::Wall => Material::Wall(WALL),
            BoundaryKind::Door => Material::Other(DOOR),
            BoundaryKind::Opening => continue,
        };
        grade_walls::draw(map, &slopes, plan.edge, &plan.blocks, |block, profile| {
            project(block, material, profile);
        });
    }
    // Divide after multiplying, as for walls, so adjacent blocks share exact edges.
    let edge = |n: f64| n * f64::from(dims.cell_mm) / 1000.0;
    for (&id, cell) in map.floors().iter() {
        let color = floor_color(i64::from(cell.x), i64::from(cell.z));
        if let Some(flats) = map.graded_floor_flats(id) {
            for &flat in flats {
                project(flat, Material::Other(color), None);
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
        project(slab, Material::Other(color), None);
    }
    for &front in map.step_risers() {
        project(front, Material::Other(RISER), None);
    }
    ramp_fronts::draw(map, eye, reach, |block, profile| {
        project(block, Material::Other(RISER), Some(profile));
    });
    for facet in map.floor_facets() {
        let [a, b, c] = facet.points;
        let bounds = Block {
            min: std::array::from_fn(|i| a[i].min(b[i]).min(c[i])),
            max: std::array::from_fn(|i| a[i].max(b[i]).max(c[i])),
        };
        let cell = map.floors()[&facet.floor];
        project(
            bounds,
            Material::Other(floor_color(cell.x.into(), cell.z.into())),
            Some(Profile::Facet(Triangle::new(a, b, c))),
        );
    }
    for run in map.smooth_runs() {
        let plane = Plane::ramp(run);
        let cell = map.floors()[&run.from];
        let transverse = i64::from(if plane.axis == 0 { cell.z } else { cell.x });
        let checker = FloorColors {
            transverse,
            cell_m: dims.cell_meters(),
        };
        project(
            run.bounds,
            Material::Other(FLOOR[0]),
            Some(Profile::Surface(plane, checker)),
        );
    }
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
struct Triangle {
    points: [[f64; 3]; 3],
    origin: [f64; 3],
    axis: usize,
    along: f64,
    across: f64,
    rise: f64,
    bend: f64,
}

impl Triangle {
    fn new(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> Self {
        let axis = if a[0] != b[0] { 0 } else { 2 };
        Self {
            points: [a, b, c],
            origin: a,
            axis,
            along: b[axis] - a[axis],
            across: c[2 - axis] - a[2 - axis],
            rise: b[1] - a[1],
            bend: c[1] - b[1],
        }
    }

    fn hit(self, eye: [f64; 3], ray: [f64; 3]) -> Option<(f64, Face)> {
        let u = (eye[self.axis] - self.origin[self.axis]) / self.along;
        let v = (eye[2 - self.axis] - self.origin[2 - self.axis]) / self.across;
        let du = ray[self.axis] / self.along;
        let dv = ray[2 - self.axis] / self.across;
        let slope = ray[1] - du * self.rise - dv * self.bend;
        let d = (self.origin[1] - eye[1] + u * self.rise + v * self.bend) / slope;
        let (along, across) = (u + du * d, v + dv * d);
        // Include the common diagonal in both ray tests despite roundoff.
        (d > 0. && along <= 1. + 1e-10 && across >= -1e-10 && across <= along + 1e-10)
            .then_some((d, if slope < 0. { Face::Top } else { Face::Bottom }))
    }
}

#[derive(Clone, Copy)]
enum Profile {
    Facet(Triangle),
    /// A real, two-sided floor with no vertical faces.
    Surface(Plane, FloorColors),
    /// A wall or door part between a sloped foot and a sloped top.
    Wall {
        foot: Plane,
        crest: Plane,
    },
}

/// The planes of a sloped wall part relative to one eye.
#[derive(Clone, Copy)]
struct WallCut {
    axis: usize,
    foot: [f64; 2],
    crest: [f64; 2],
}

impl WallCut {
    fn new(foot: Plane, crest: Plane, eye: [f64; 3]) -> Self {
        let at_eye = |plane: Plane| [plane.height_at(eye[plane.axis]) - eye[1], plane.grade];
        Self {
            axis: foot.axis,
            foot: at_eye(foot),
            crest: at_eye(crest),
        }
    }

    /// First hit on a ray inside the wall's plan outline from enter to exit.
    /// up and along are the ray's rise and its travel along the wall per unit.
    fn hit(self, enter: f64, exit: f64, up: f64, along: f64) -> Option<(f64, Face)> {
        let foot = |at: f64| (up - along * self.foot[1]) * at - self.foot[0];
        let crest = |at: f64| self.crest[0] - (up - along * self.crest[1]) * at;
        let (mut near, mut face) = (enter, Face::Vertical);
        if foot(near) < 0. {
            near = self.foot[0] / (up - along * self.foot[1]);
            face = Face::Bottom;
        }
        if crest(near) < 0. {
            near = self.crest[0] / (up - along * self.crest[1]);
            // A ray that enters through the top must still be above the foot.
            if foot(near) < 0. {
                return None;
            }
            face = Face::Top;
        }
        // A ray moving away from a plane would only have met it behind enter.
        (enter..=exit).contains(&near).then_some((near, face))
    }
}

#[derive(Clone, Copy)]
enum Face {
    Top,
    Bottom,
    Vertical,
}

#[derive(Clone, Copy)]
enum Material {
    Wall(Color32),
    Other(Color32),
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
    pitch: Option<Pitch>,
    elevation_increment: f64,
    texels_per_pixel: [f64; 2],
}

impl Frame {
    fn project(&mut self, block: Block, material: Material, profile: Option<Profile>) {
        if let Some(pitch) = self.pitch {
            return self.project_pitched(block, material, profile, pitch);
        }
        let (color, wall) = match material {
            Material::Wall(color) => (color, true),
            Material::Other(color) => (color, false),
        };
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
        let cut = match profile {
            Some(Profile::Wall { foot, crest }) => Some(WallCut::new(foot, crest, self.eye)),
            _ => None,
        };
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
            let incline = match profile {
                Some(Profile::Surface(plane, _)) => {
                    let direction = if plane.axis == 0 { dx } else { dz };
                    Some((
                        plane.height_at(self.eye[plane.axis]) - y,
                        direction * plane.grade,
                    ))
                }
                _ => None,
            };
            let x_face = nx > nz;
            let face = if x_face {
                color.lerp_to_gamma(VOID, 0.2)
            } else {
                color
            };
            let guides = wall.then(|| {
                let (normal_ray, normal_right) = if x_face {
                    (dx, self.cos)
                } else {
                    (dz, self.sin)
                };
                WallGuides::new(
                    self.elevation_increment,
                    self.focal,
                    enter,
                    self.texels_per_pixel,
                    normal_ray,
                    normal_right,
                )
            });
            for row in span(-high, -low, enter, exit, height, self.focal) {
                let i = row * width + col;
                if self.depth[i] <= enter {
                    continue;
                }
                let slope = (height as f64 * 0.5 - row as f64 - 0.5) / self.focal;
                let hit = slope * enter;
                let (distance, surface) = if let Some(Profile::Facet(facet)) = profile {
                    let Some(hit) = facet.hit(self.eye, [dx, slope, dz]) else {
                        continue;
                    };
                    hit
                } else if let Some(cut) = cut {
                    let along = if cut.axis == 0 { dx } else { dz };
                    match cut.hit(enter, exit, slope, along) {
                        Some(hit) => hit,
                        None => continue,
                    }
                } else if let Some((at_eye, grade)) = incline {
                    // Solve against the same world plane along the entire run.
                    // A coplanar ray doesn't hit an identifiable surface.
                    if slope == grade {
                        continue;
                    }
                    let d = at_eye / (slope - grade);
                    if d <= 0.0 || !(enter..=exit).contains(&d) {
                        continue;
                    }
                    (
                        d,
                        if slope < grade {
                            Face::Top
                        } else {
                            Face::Bottom
                        },
                    )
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
                        Face::Vertical => {
                            let world_y = y + hit;
                            if let Some(guides) = &guides {
                                guides.shade(face, world_y, hit)
                            } else {
                                courses(
                                    face,
                                    world_y / self.elevation_increment,
                                    enter / (self.focal * self.elevation_increment),
                                )
                            }
                        }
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

const GUIDES_PER_UNIT: f64 = 10.0;

struct WallGuides {
    tenths_per_meter: f64,
    vertical_footprint: f64,
    horizontal_footprint_per_meter: f64,
    at_horizon: GuideBands,
}

#[derive(Clone, Copy)]
struct GuideBands {
    pixels_per_tenth: f64,
    minor: f64,
    major: f64,
}

impl WallGuides {
    fn new(
        tenth_pitch: f64,
        focal: f64,
        depth: f64,
        texels_per_pixel: [f64; 2],
        normal_ray: f64,
        normal_right: f64,
    ) -> Self {
        let tenths_per_meter = tenth_pitch.recip();
        // On a vertical face at constant X or Z, depth is inversely proportional
        // to the ray's normal component. Bound that change across a half pixel
        // as well as the ordinary vertical change. If it spans the vanishing
        // direction, there is no finite footprint for a guide in that sample.
        let normal = normal_ray.abs();
        let half_change = (normal_right * texels_per_pixel[0] / (2. * focal)).abs();
        let remaining = normal - half_change;
        let (pitch, horizontal_footprint_per_meter) = if depth > 0.0 && remaining > 0.0 {
            (
                (focal / (depth * tenths_per_meter)) * (remaining / normal) / texels_per_pixel[1],
                tenths_per_meter * (2. * half_change / remaining),
            )
        } else {
            (0., 0.)
        };
        Self {
            tenths_per_meter,
            vertical_footprint: pitch.recip(),
            horizontal_footprint_per_meter,
            at_horizon: GuideBands::new(pitch),
        }
    }

    fn shade(&self, face: Color32, world_y: f64, relative_y: f64) -> Color32 {
        if self.at_horizon.major == 0.0 {
            return face;
        }
        let bands = if self.horizontal_footprint_per_meter == 0.0 {
            self.at_horizon
        } else {
            let footprint =
                self.vertical_footprint + self.horizontal_footprint_per_meter * relative_y.abs();
            GuideBands::new(footprint.recip())
        };
        bands.shade(face, world_y * self.tenths_per_meter)
    }
}

impl GuideBands {
    fn shade(self, face: Color32, height: f64) -> Color32 {
        if self.major == 0.0 {
            return face;
        }
        let coverage = |line: f64, edge: f64| {
            (edge - (height - line).abs() * self.pixels_per_tenth).clamp(0.0, 1.0)
        };
        let whole = (height / GUIDES_PER_UNIT).round() * GUIDES_PER_UNIT;
        let mut shade = self.major * coverage(whole, 1.3);
        if self.minor > 0.0 {
            let tenth = height.round();
            if tenth != whole {
                shade = shade.max(self.minor * coverage(tenth, 1.1));
            }
        }
        face.lerp_to_gamma(VOID, shade as f32)
    }

    fn new(pixels_per_tenth: f64) -> Self {
        // Fade each fixed pitch separately instead of switching to a coarser grid.
        let fade = |pitch: f64| {
            let t = ((pitch - 2.0_f64) * 0.5).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        Self {
            pixels_per_tenth,
            minor: 0.25 * fade(pixels_per_tenth),
            major: 0.48 * fade(pixels_per_tenth * GUIDES_PER_UNIT),
        }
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

/// Explicitly build an enclosed test fixture, without relying on the Auto Wall
/// authoring preference. A face with an eligible adjoining floor is left to
/// the fixture's own boundary edits; every other missing exterior face gets
/// the same saved Wall record used throughout the map.
#[cfg(test)]
pub(super) fn enclosed_fixture(map: bdrpg::dungeon::Dungeon) -> bdrpg::dungeon::Dungeon {
    use bdrpg::dungeon::{Boundary, BoundaryId, Edit};
    use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
    use std::collections::BTreeMap;
    let mut exposed = BTreeMap::new();
    for (&id, &cell) in map.floors().iter() {
        for side in Side::ALL {
            let edge = cell.edge(side);
            if !map.boundaries().contains_key(&edge)
                && cell.neighbor(side).is_none_or(|next| {
                    map.floors_within_ticks(next, DEFAULT_ORDINARY_STEP_TICKS)
                        .next()
                        .is_none()
                })
            {
                exposed.insert(edge, (id, side));
            }
        }
    }
    let first = map.next_boundary_id().expect("fixture boundary IDs").0;
    let edits: Vec<_> = exposed
        .into_values()
        .enumerate()
        .map(|(i, (id, side))| {
            Edit::SetBoundary(
                id,
                side,
                Boundary {
                    id: BoundaryId(first + i as u64),
                    kind: BoundaryKind::Wall,
                },
            )
        })
        .collect();
    map.edited(&edits).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, Dungeon, Edit, Finish, NodeId};
    use bdrpg::metrics::Dimensions;
    use bdrpg::spatial::{Cell, Edge, Elevation, Side};
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

    fn at(x: i32, z: i32, tenths: i32) -> Cell {
        Cell {
            x,
            z,
            level: Elevation::from_tenths(tenths).unwrap(),
        }
    }

    fn wall(at: NodeId, side: Side, id: u64) -> Edit {
        Edit::SetBoundary(
            at,
            side,
            Boundary {
                id: BoundaryId(id),
                kind: BoundaryKind::Wall,
            },
        )
    }

    fn wall_sample(image: &ColorImage, eye: [f64; 3], depth: f64, x: f64, y: f64) -> u8 {
        let [w, h] = image.size;
        let focal = w as f64 * 0.5 / 40_f64.to_radians().tan();
        let col = ((w - 1) as f64 * 0.5 + focal * (x - eye[0]) / depth).round() as usize;
        let row = ((h - 1) as f64 * 0.5 + focal * (eye[1] - y) / depth).round() as usize;
        let color = image[(col, row)];
        assert_ne!(color, VOID, "visible wall at height {y}");
        color.r()
    }

    #[test]
    fn vertical_look_projects_the_floor_ceiling_and_rays_beyond_the_zenith() {
        let size = [321, 181];
        let center = (160, 90);
        let room = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, 0, 12)),
            ])
            .unwrap()
            .compile();
        let eye = [1., 1.65, 1.9];
        let look = |degrees: f64| render_look(&room, eye, 0., degrees.to_radians(), size, size);
        assert_eq!(look(0.)[center], VOID);
        // At 45° down the center ray hits the floor ahead at z=0.25.
        // Looking up sees the underside of the stacked floor, not a shifted image.
        let down = look(-45.)[center];
        let up = look(65.)[center];
        assert_ne!(down, VOID);
        assert_ne!(up, VOID);
        assert!(down.r() > up.r());

        let behind = Dungeon::default()
            .edited(&[Edit::Paint(NodeId(1), Cell::new(0, 1, 12))])
            .unwrap()
            .compile();
        let up = |degrees: f64| {
            render_look(
                &behind,
                [1., 1.65, 1.999],
                0.,
                degrees.to_radians(),
                size,
                size,
            )
        };
        // 65° plus a 25.2° half-height reaches just behind the eye.
        assert_ne!(up(65.)[(160, 0)], VOID);
        assert_eq!(up(64.)[(160, 0)], VOID);
    }

    #[test]
    fn looking_straight_up_or_down_puts_that_surface_square_across_the_picture() {
        let size = [320, 180];
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, 0, 6)),
            ])
            .unwrap()
            .compile();
        let dims = map.dimensions();
        let eye = [1., 0.75, 1.];
        let focal = 160. / 40_f64.to_radians().tan();
        for (pitch, gap) in [
            (-90_f64, eye[1]),
            (90., dims.height(Elevation::from_level(6)) - eye[1]),
        ] {
            for yaw in [0_f64, 90.] {
                let image =
                    render_look(&map, eye, yaw.to_radians(), pitch.to_radians(), size, size);
                // A 2 m tile, seen from under or over its center, is a square in the middle.
                let half = focal / gap;
                for (x, y) in [
                    (159.5 - half, 90.),
                    (160.5 + half, 90.),
                    (160., 89.5 - half),
                    (160., 90.5 + half),
                ] {
                    if (0. ..320.).contains(&x) && (0. ..180.).contains(&y) {
                        assert_eq!(
                            image[(x as usize, y as usize)],
                            VOID,
                            "{pitch} {yaw} past {x},{y}"
                        );
                    }
                }
                let half = half.min(89.) - 2.;
                for (x, y) in [
                    (160. - half, 90.),
                    (160. + half, 90.),
                    (160., 90. - half),
                    (160., 90. + half),
                ] {
                    assert_ne!(
                        image[(x as usize, y as usize)],
                        VOID,
                        "{pitch} {yaw} at {x},{y}"
                    );
                }
            }
        }
    }

    #[test]
    fn looking_up_converges_vertical_edges_and_keeps_guides_at_world_heights() {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                wall(NodeId(1), Side::North, 1),
            ])
            .unwrap()
            .compile();
        let size = [321, 181];
        let look = |pitch| render_look(&map, [1., 1.65, 2.1], 0., pitch, size, size);
        let tilted = look(10_f64.to_radians());
        // Two metres from the 2 m-wide face, its projected half-width
        // narrows from about 100 px to 88 px going up the image.
        for x in [66, 254] {
            assert_eq!(tilted[(x, 20)], VOID);
            assert_ne!(tilted[(x, 160)], VOID);
        }
        let center = |height: f64| look((height - 1.65).atan2(2.))[(160, 90)].r();
        assert!(center(2.5) < center(2.75));
        assert!(center(2.75) < center(2.625));
    }

    #[test]
    fn pitching_down_hits_the_smooth_plane_or_the_stepped_front() {
        let size = [321, 181];
        let eye = [1., 1.65, 5.];
        let center = |smooth, depth: f64, y: f64| {
            let map = equal_rises(smooth, true).compile();
            let pitch = (y - eye[1]).atan2(depth);
            render_look(&map, eye, 0., pitch, size, size)[(160, 90)]
        };
        // The profile rises 0.075 m per metre, crossing a tile edge at z=0.
        for (depth, height, color) in [(4.5_f64, 0.0375_f64, FLOOR[0]), (5.5, 0.1125, FLOOR[1])] {
            let fog = depth.hypot(1.65 - height) / 48.;
            let expected = color.lerp_to_gamma(VOID, (fog * (2. - fog)) as f32);
            assert_eq!(center(true, depth, height), expected);
        }
        let fog = 5_f64.hypot(1.65 - 0.075) / 48.;
        let expected = RISER.lerp_to_gamma(VOID, (fog * (2. - fog)) as f32);
        assert_eq!(center(false, 5., 0.075), expected);
    }

    #[test]
    fn wall_guides_count_ten_intervals_in_one_displayed_unit() {
        for elevation_mm in [250, 300] {
            let dims = Dimensions {
                cell_mm: 750,
                door_width_mm: 600,
                wall_height_mm: 4200,
                elevation_mm,
                ..Dimensions::default()
            };
            let observer = NodeId(4);
            let mut edits = vec![
                Edit::SetDimensions(dims),
                Edit::Paint(NodeId(1), at(0, 0, 0)),
                Edit::Paint(NodeId(2), at(1, 0, 5)),
                Edit::Paint(NodeId(3), at(2, 0, 10)),
                Edit::Paint(observer, at(1, 5, 0)),
            ];
            for x in -1..=2 {
                let id = (x + 6) as u64;
                edits.push(Edit::Paint(NodeId(id), at(x, -1, -17)));
                edits.push(wall(NodeId(id), Side::South, id));
            }
            let dungeon = Dungeon::default().edited(&edits).unwrap();
            let mut stepped_shades = None;
            for smooth in [false, true] {
                let map = dungeon
                    .edited(&[
                        Edit::SetSmoothUphill(NodeId(1), smooth),
                        Edit::SetSmoothUphill(NodeId(2), smooth),
                    ])
                    .unwrap()
                    .compile();
                assert_eq!(map.smooth_runs().len(), usize::from(smooth));
                assert!(map.try_preview_at(observer).is_ok());
                let mut eye = map.standing_center(observer).unwrap();
                eye[1] += f64::from(dims.eye_mm) / 1000.;
                let image = render(&map, eye, 0., [769, 433]);
                let pitch = f64::from(elevation_mm) / 1000.;
                let sample = |n: f64| wall_sample(&image, eye, 4.025, -0.25, n * pitch);
                let marks: Vec<_> = (0..=10)
                    .map(|i| {
                        let mark = sample(f64::from(i));
                        let gap = sample(f64::from(i) + 0.5);
                        assert!(
                            mark + 6 < gap,
                            "{elevation_mm} mm/interval, mark {i}: line {mark}, gap {gap}"
                        );
                        mark
                    })
                    .collect();
                let minor = *marks[1..10].iter().min().unwrap();
                assert!(
                    marks[0] + 10 < minor && marks[10] + 10 < minor,
                    "stronger whole levels: {marks:?}"
                );
                if let Some(before) = &stepped_shades {
                    assert_eq!(before, &marks, "identical guides behind both finishes");
                } else {
                    stepped_shades = Some(marks);
                }
            }
        }
    }

    #[test]
    fn adjacent_walls_share_signed_guide_phase() {
        let dims = Dimensions {
            elevation_mm: 300,
            ..Dimensions::default()
        };
        let x = i32::MAX - 1;
        let z = i32::MIN + 1;
        let map = enclosed_fixture(
            Dungeon::default()
                .edited(&[
                    Edit::SetDimensions(dims),
                    Edit::Paint(NodeId(1), at(x, z, -47)),
                    Edit::Paint(NodeId(2), at(x + 1, z, -43)),
                    wall(NodeId(1), Side::South, 1),
                ])
                .unwrap(),
        )
        .compile();
        let seam = f64::from(x + 1) * 2.;
        let depth = 2.6;
        let eye = [seam, 0., f64::from(z + 1) * 2. + 0.1 + depth];
        let image = render(&map, eye, 0., [769, 433]);
        for across in [seam - 0.45, seam + 0.45] {
            let sample = |tick: f64| wall_sample(&image, eye, depth, across, tick * 0.30);
            for tick in [-3., -2., -1., 0., 1., 2., 3.] {
                assert!(
                    sample(tick) + 6 < sample(tick + 0.5),
                    "x={across} tick={tick}"
                );
            }
            assert!(sample(0.) + 10 < sample(-1.));
            assert!(sample(0.) + 10 < sample(1.));
        }
    }

    fn horizon(map: &CompiledMap, eye: [f64; 3], yaw: f64) -> Color32 {
        render(map, eye, yaw, [321, 181])[(160, 90)]
    }

    #[test]
    fn wall_guide_fade_loses_minors_before_majors_without_adding_lines() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    elevation_mm: 25,
                    ..Dimensions::default()
                }),
                Edit::Paint(NodeId(1), Cell::new(0, 0, -20)),
                wall(NodeId(1), Side::North, 1),
            ])
            .unwrap()
            .compile();
        let focal = 160.5 / 40_f64.to_radians().tan();
        let at = |depth, y| horizon(&map, [1., y, depth + 0.1], 0.).r();
        let contrast = |spacing| {
            let depth = 0.025 * focal / spacing;
            i16::from(at(depth, 0.1375)) - i16::from(at(depth, 0.125))
        };
        let close = contrast(5.);
        let transition = contrast(3.);
        assert!(
            close > transition && transition > 2,
            "close={close} transition={transition}"
        );
        assert_eq!(contrast(1.8), 0);
        let depth = 6.;
        assert_eq!(at(depth, 0.125), at(depth, 0.1375), "unresolved minor");
        assert!(
            at(depth, 0.25) + 10 < at(depth, 0.1375),
            "whole-level guide still resolved"
        );
        let far = 35.;
        assert_eq!(at(far, 0.25), at(far, 0.1375), "unresolved major too");
    }

    #[test]
    fn oblique_wall_guides_use_both_screen_axes_on_both_mirrors() {
        let size = [481, 271];
        let focal = 240.5 / 40_f64.to_radians().tan();
        let depth = 2.75;
        let row = 257;
        for (cell, side, hit, straight) in [
            (at(0, -1, -200), Side::South, [1., 0.1], 0.),
            (at(-1, 0, -200), Side::East, [0.1, 1.], -FRAC_PI_2),
        ] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::SetDimensions(Dimensions {
                        elevation_mm: 25,
                        ..Dimensions::default()
                    }),
                    Edit::Paint(NodeId(1), cell),
                    wall(NodeId(1), side, 1),
                ])
                .unwrap()
                .compile();
            let at = |yaw: f64, y: f64| {
                let (sin, cos) = yaw.sin_cos();
                let eye = [
                    hit[0] - sin * depth,
                    y + (row as f64 - 135.) * depth / focal,
                    hit[1] + cos * depth,
                ];
                let image = render(&map, eye, yaw, size);
                let shade = image[(240, row)];
                assert_ne!(shade, VOID, "{side:?} {yaw:.3}: wall at {y}");
                shade.r()
            };
            let minor = 0.325;
            let gap = 0.3375;
            assert!(at(straight, minor) + 3 < at(straight, gap));
            for turn in [-70_f64, 70.] {
                let yaw = straight + turn.to_radians();
                assert_eq!(at(yaw, minor), at(yaw, gap), "{side:?} at {turn}°");
                assert!(at(yaw, 0.25) + 8 < at(yaw, gap), "{side:?} at {turn}°");
            }
        }
    }

    #[test]
    fn oblique_wall_guides_resolve_on_the_near_region_without_false_far_lines() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    elevation_mm: 25,
                    ..Dimensions::default()
                }),
                Edit::Paint(NodeId(1), at(0, -1, -200)),
                Edit::Paint(NodeId(2), at(1, -1, -200)),
                wall(NodeId(1), Side::South, 1),
                wall(NodeId(2), Side::South, 2),
            ])
            .unwrap()
            .compile();
        let size = [481, 271];
        let focal = 240.5 / 40_f64.to_radians().tan();
        for (degrees, eye_x, near, far) in [(60_f64, 0.8, 150, 290), (-60., 3.2, 330, 190)] {
            let yaw = degrees.to_radians();
            let (sin, cos) = yaw.sin_cos();
            let depth = |col: usize| (cos - sin * (col as f64 - 240.) / focal).recip();
            let eye_y = 0.325 + 53. * depth(far) / focal;
            let image = render(&map, [eye_x, eye_y, 1.1], yaw, size);
            let at = |col: usize, y: f64| {
                let row = (135. + focal * (eye_y - y) / depth(col)).round() as usize;
                let shade = image[(col, row)];
                assert_ne!(shade, VOID, "{degrees}° wall at {col}, {y}");
                shade.r()
            };
            assert!(at(near, 0.325) + 10 < at(near, 0.3375), "{degrees}° near");
            assert_eq!(at(far, 0.325), at(far, 0.3375), "{degrees}° far");
            assert!(at(far, 0.25) + 10 < at(far, 0.3375), "{degrees}° far major");
        }
    }

    #[test]
    fn wall_contact_and_wall_above_use_the_same_guides() {
        let map = equal_rises(true, true).compile();
        for yaw in [-FRAC_PI_2, FRAC_PI_2] {
            let at = |y| horizon(&map, [1., y, -2.05], yaw);
            // The floor is 0.22875 m and the physical wall starts at 0.30 m.
            for (mark, gap) in [(0.25, 0.275), (0.50, 0.525)] {
                assert_ne!(at(mark), VOID);
                assert!(at(mark).r() + 6 < at(gap).r(), "yaw={yaw} mark={mark}");
            }
        }
    }

    #[test]
    fn wall_guides_do_not_shade_door_jambs_or_either_kind_of_riser() {
        let door = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::SetBoundary(
                    NodeId(1),
                    Side::North,
                    Boundary {
                        id: BoundaryId(1),
                        kind: BoundaryKind::Door,
                    },
                ),
            ])
            .unwrap()
            .compile();
        let stepped = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 1)),
            ])
            .unwrap()
            .compile();
        for (map, x, z, mark) in [(&door, 0.2, 1., 1.625), (&stepped, 1., 1., 0.125)] {
            let line = horizon(map, [x, mark, z], 0.);
            let between = horizon(map, [x, mark + 0.0125, z], 0.);
            assert_ne!(line, VOID);
            assert_eq!(line, between, "legacy vertical material at {mark}");
        }
    }

    #[test]
    fn clockwise_turn_reveals_the_east_door_in_front_of_the_far_wall() {
        let hall = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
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
        let enclosed_doorway = enclosed_fixture(doorway.clone());
        let turning = view(&enclosed_doorway, FRAC_PI_4);
        assert_eq!(turning[(43, 40)], VOID);
        assert_ne!(turning[(57, 40)], VOID);

        let east = view(&enclosed_doorway, FRAC_PI_2);
        let wall = view(&enclosed_fixture(hall), FRAC_PI_2);
        let frame = view(&doorway, FRAC_PI_2);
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
        let map = Dungeon::default().edited(&edits).unwrap();
        if walls {
            enclosed_fixture(map)
        } else {
            map
        }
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

    /// Every sloped wall, however far away.
    fn slopes(map: &CompiledMap) -> grade_walls::Slopes {
        grade_walls::slopes(map, [0.; 3], f64::INFINITY)
    }

    type DrawnPart = (Block, Option<Profile>);

    /// The parts Preview draws for one wall or door.
    fn drawn(map: &CompiledMap, edge: Edge) -> Vec<DrawnPart> {
        let slopes = slopes(map);
        let blocks = &map
            .boundaries()
            .iter()
            .find(|plan| plan.edge == edge)
            .expect("fixture boundary")
            .blocks;
        let mut parts = Vec::new();
        grade_walls::draw(map, &slopes, edge, blocks, |block, profile| {
            parts.push((block, profile));
        });
        parts
    }

    /// The drawn foot and top at a place along the wall.
    fn foot_and_top(parts: &[DrawnPart], axis: usize, station: f64) -> [f64; 2] {
        let (block, profile) = parts
            .iter()
            .find(|(block, _)| (block.min[axis]..=block.max[axis]).contains(&station))
            .expect("the wall is unbroken");
        match profile {
            Some(Profile::Wall { foot, crest }) => {
                let heights = [foot, crest].map(|plane| plane.height_at(station));
                assert!(block.min[1] <= heights[0] + 1e-9 && heights[1] <= block.max[1] + 1e-9);
                heights
            }
            _ => [block.min[1], block.max[1]],
        }
    }

    /// The actual floor height on a tile's centerline, from the compiled ramps.
    fn floor_height(map: &CompiledMap, id: NodeId, axis: usize, station: f64) -> f64 {
        let level = map.dimensions().height(map.floors()[&id].level);
        map.ramps()
            .values()
            .filter(|ramp| [ramp.from, ramp.to].contains(&id))
            .filter(|ramp| (ramp.bounds.min[axis]..=ramp.bounds.max[axis]).contains(&station))
            .map(|ramp| Plane::ramp(ramp).height_at(station))
            .next()
            .unwrap_or(level)
    }

    /// Nine places along a tile, from edge to edge.
    fn stations(map: &CompiledMap, id: NodeId, axis: usize) -> [f64; 9] {
        let cell = map.floors()[&id];
        let start = f64::from(if axis == 0 { cell.x } else { cell.z });
        std::array::from_fn(|i| (start + i as f64 / 8.) * map.dimensions().cell_meters())
    }

    fn close(a: [f64; 2], b: [f64; 2], what: &str) {
        assert!(
            (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9,
            "{what}: drawn {a:?}, expected {b:?}"
        );
    }

    #[test]
    fn ramp_walls_stand_on_the_floor_at_full_height_in_every_direction() {
        for ascent in Side::ALL {
            let (axis, _) = ascent_axis(ascent);
            let flanks = if axis == 0 {
                [Side::North, Side::South]
            } else {
                [Side::West, Side::East]
            };
            for side_only in [false, true] {
                // An equal climb, a steeper second rise, and a descent below zero.
                for levels in [[0, 60, 120, 120], [0, 30, 100, 100], [-70, 0, 10, 10]] {
                    let mut cell = at(0, 0, 0);
                    let mut edits = Vec::new();
                    for (i, tenths) in levels.into_iter().enumerate() {
                        let id = NodeId(i as u64 + 1);
                        cell.level = Elevation::from_tenths(tenths).unwrap();
                        edits.push(Edit::Paint(id, cell));
                        if side_only {
                            for (j, side) in flanks.into_iter().enumerate() {
                                edits.push(wall(id, side, (2 * i + j + 1) as u64));
                            }
                        }
                        if i < 2 {
                            edits.push(Edit::SetSmoothUphill(id, true));
                        }
                        cell = cell.neighbor(ascent).unwrap();
                    }
                    let map = Dungeon::default().edited(&edits).unwrap();
                    let map = if side_only {
                        map
                    } else {
                        enclosed_fixture(map)
                    }
                    .compile();
                    assert_eq!(map.ramps().len(), 2);
                    for id in (1..=4).map(NodeId) {
                        for side in flanks {
                            let parts = drawn(&map, map.floors()[&id].edge(side));
                            for station in stations(&map, id, axis) {
                                let floor = floor_height(&map, id, axis, station);
                                close(
                                    foot_and_top(&parts, axis, station),
                                    [floor, floor + 3.],
                                    &format!("{ascent:?} {levels:?} {id:?} {side:?} {station}"),
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn wall_tops_beside_a_ramp_run_on_over_an_equal_step() {
        // 0, 0.2 and 0.4 with a ramp on one of the two rises. The step beside it is
        // 500 mm and open, so the tops are one slope over both.
        for smooth in [1, 2].map(NodeId) {
            let mut edits = Vec::new();
            edits.extend((0..3).map(|i| Edit::Paint(NodeId(i as u64 + 1), at(0, -i, 20 * i))));
            edits.push(Edit::SetSmoothUphill(smooth, true));
            let map = enclosed_fixture(Dungeon::default().edited(&edits).unwrap()).compile();
            assert_eq!(
                map.ramps().keys().copied().collect::<Vec<_>>(),
                [(smooth, NodeId(smooth.0 + 1))]
            );
            for id in (1..=3).map(NodeId) {
                for side in [Side::West, Side::East] {
                    let parts = drawn(&map, map.floors()[&id].edge(side));
                    for station in stations(&map, id, 2) {
                        // The floors' centers are at z = 1, -1 and -3.
                        let climbed = ((1. - station) / 2.).clamp(0., 2.) * 0.5;
                        let top = foot_and_top(&parts, 2, station)[1];
                        let what = format!("{smooth:?} {id:?} {side:?} {station}");
                        assert!((top - (climbed + 3.)).abs() < 1e-9, "{what}: {top}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_wall_between_two_floors_reaches_the_lower_and_clears_the_higher() {
        // The middle of a climb, beside a landing at its height or a ramp going down.
        let base = authored_ramp_flanks(true);
        let edge = base.floors()[&NodeId(2)].edge(Side::East);
        let landing = base
            .edited(&[Edit::Paint(NodeId(5), at(1, -1, 60))])
            .unwrap();
        let opposite = landing
            .edited(&[
                Edit::Paint(NodeId(6), at(1, 0, 120)),
                Edit::Paint(NodeId(7), at(1, -2, 0)),
                Edit::SetSmoothUphill(NodeId(5), true),
                Edit::SetSmoothUphill(NodeId(7), true),
            ])
            .unwrap();
        for (map, ramps) in [(landing.compile(), 2), (opposite.compile(), 4)] {
            assert_eq!(map.ramps().len(), ramps);
            let parts = drawn(&map, edge);
            for station in stations(&map, NodeId(2), 2) {
                let [a, b] = [2, 5].map(|id| floor_height(&map, NodeId(id), 2, station));
                close(
                    foot_and_top(&parts, 2, station),
                    [a.min(b), a.max(b) + 3.],
                    &format!("{ramps} ramps at {station}"),
                );
            }
        }
        // A ramp leading away from the wall is level where the wall stands.
        let away = landing
            .edited(&[
                Edit::Paint(NodeId(6), at(2, -1, 100)),
                Edit::SetSmoothUphill(NodeId(5), true),
            ])
            .unwrap()
            .compile();
        assert_eq!(away.ramps().len(), 3);
        let parts = drawn(&away, edge);
        for station in stations(&away, NodeId(2), 2) {
            let floor = floor_height(&away, NodeId(2), 2, station);
            close(
                foot_and_top(&parts, 2, station),
                [floor.min(1.5), floor.max(1.5) + 3.],
                "ramp leading away",
            );
        }
        // A floor beside it at another level doesn't own the wall. Its top still
        // follows the ramp, and its foot never rises off the old base.
        let lower = base
            .edited(&[Edit::Paint(NodeId(5), at(1, -1, -60))])
            .unwrap()
            .compile();
        let parts = drawn(&lower, edge);
        for station in stations(&lower, NodeId(2), 2) {
            let floor = floor_height(&lower, NodeId(2), 2, station);
            close(
                foot_and_top(&parts, 2, station),
                [floor.min(1.5), floor + 3.],
                "lower floor beside",
            );
        }
    }

    #[test]
    fn a_ramp_wall_never_newly_pierces_a_floor_above() {
        // A gentler climb, so ramps can stack without joining each other.
        let climb = |first: u64, tenths: i32| {
            let mut edits = Vec::new();
            for i in 0..3 {
                let id = NodeId(first + i);
                edits.push(Edit::Paint(id, at(0, -(i as i32), tenths + 30 * i as i32)));
                if i < 2 {
                    edits.push(Edit::SetSmoothUphill(id, true));
                }
            }
            edits
        };
        let edge = at(0, -1, 30).edge(Side::East);
        let top = |above: &[Edit], ramps| {
            let mut edits = climb(1, 0);
            edits.push(wall(NodeId(2), Side::East, 1));
            edits.extend_from_slice(above);
            let map = Dungeon::default().edited(&edits).unwrap().compile();
            assert_eq!(map.ramps().len(), ramps);
            let parts = drawn(&map, edge);
            // The downhill and uphill ends. The level top is 3.75 m.
            [0., -2.].map(|station| foot_and_top(&parts, 2, station)[1])
        };
        let (sloped, level) = ([3.375, 4.125], [3.375, 3.75]);
        let floor = |x, tenths| [Edit::Paint(NodeId(9), at(x, -1, tenths))];
        assert_eq!(top(&[], 2), sloped);
        // A roof exactly on the nominal top or under the raised end still
        // suppresses the unsafe positive crest without changing the low crest.
        for tenths in [150, 160] {
            assert_eq!(top(&floor(0, tenths), 2), level, "roof at {tenths}");
        }
        // Inside the nominal wall: the actual compiled cap now shortens both
        // crests to the authored ceiling, not just the unsafe positive half.
        assert_eq!(top(&floor(0, 135), 2), [3.375, 3.375], "roof inside wall");
        assert_eq!(top(&floor(0, 170), 2), sloped, "clear roof");
        assert_eq!(top(&floor(1, 150), 2), level, "roof beside");
        // Only 60 ticks above the wall's base: the opposite terrace is not
        // a qualifying ceiling and the ordinary crest keeps its slope.
        assert_eq!(top(&floor(1, 90), 2), sloped, "terrace beside");
        // The parallel ramp's middle floor is exactly one wall height above
        // the base, so the compiled wall is not shortened; the slope fits.
        assert_eq!(top(&climb(11, 120), 4), sloped, "parallel ramp above");
    }

    #[test]
    fn a_ramp_wall_never_newly_pierces_a_ramp_crossing_above() {
        // The lower ramp climbs north to 0.7. The level wall top is 3 m and its
        // raised north end 3.875 m, beside the first tile.
        let top = |upper: [(i32, i32); 2]| {
            let low = if upper[0].1 < upper[1].1 { 11 } else { 12 };
            let map = Dungeon::default()
                .edited(&[
                    Edit::Paint(NodeId(1), at(0, 0, 0)),
                    Edit::Paint(NodeId(2), at(0, -1, 70)),
                    Edit::SetSmoothUphill(NodeId(1), true),
                    wall(NodeId(1), Side::East, 1),
                    Edit::Paint(NodeId(11), at(upper[0].0, 0, upper[0].1)),
                    Edit::Paint(NodeId(12), at(upper[1].0, 0, upper[1].1)),
                    Edit::SetSmoothUphill(NodeId(low), true),
                ])
                .unwrap()
                .compile();
            assert_eq!(map.ramps().len(), 2);
            let parts = drawn(&map, at(0, 0, 0).edge(Side::East));
            foot_and_top(&parts, 2, 0.)[1]
        };
        // 3.125 m where it crosses the wall, though its own tile is at 4 m.
        // The opposite 90-tick floor qualifies and fixes the new top at its
        // authored height (2.25 m); slope clipping is not part of this rule.
        assert_eq!(top([(0, 160), (1, 90)]), 2.25, "falling away over the wall");
        // Neither authored floor is below the nominal top in these cases:
        // keep the previous crossing/whole-thickness crest guards.
        assert_eq!(top([(0, 141), (1, 161)]), 3., "climbing away over the wall");
        // 3.9 m at the edge, but 3.8625 m over the near face of the wall.
        assert_eq!(top([(0, 141), (1, 171)]), 3., "low side of the wall");
        assert_eq!(top([(0, 200), (1, 130)]), 3.875, "clear crossing");
    }

    #[test]
    fn a_raised_wall_stays_below_a_junction_across_its_whole_thickness() {
        use bdrpg::dungeon::Finish::Ramp;
        for dx in [-1, 1] {
            let top = |center, north, side| {
                let a = at(0, 0, 0);
                let map = Dungeon::default()
                    .edited(&[
                        Edit::Paint(NodeId(1), a),
                        Edit::Paint(NodeId(2), at(dx, 0, 70)),
                        Edit::Paint(NodeId(3), at(0, 0, center)),
                        Edit::Paint(NodeId(4), at(0, -1, north)),
                        Edit::Paint(NodeId(5), at(dx, 0, side)),
                        Edit::SetFinish(NodeId(1), NodeId(2), Ramp),
                        Edit::SetFinish(NodeId(3), NodeId(4), Ramp),
                        Edit::SetFinish(NodeId(3), NodeId(5), Ramp),
                    ])
                    .unwrap();
                let map = enclosed_fixture(map).compile();
                assert_eq!(map.ramps().len(), 3);
                let edge = a.edge(Side::North);
                let physical = &map
                    .boundaries()
                    .iter()
                    .find(|plan| plan.edge == edge)
                    .unwrap()
                    .blocks[0];
                assert_eq!(physical.max[1], 3.);
                let parts = drawn(&map, edge);
                foot_and_top(&parts, 0, f64::from(1 + dx))[1]
            };
            assert_eq!(
                top(156, 166, 86),
                3.,
                "3.15 m corner below a 4.025 m midpoint"
            );
            assert_eq!(
                top(141, 171, 142),
                3.,
                "3.9 m at the edge, 3.86375 m inside"
            );
            assert_eq!(top(141, 171, 170), 3.875, "both faces clear");
        }
    }

    #[test]
    fn a_roof_counts_on_the_side_that_covers_the_wall() {
        let top = |high: i32, upper: [Cell; 2]| {
            let low = if upper[0].level < upper[1].level {
                11
            } else {
                12
            };
            let map = Dungeon::default()
                .edited(&[
                    Edit::Paint(NodeId(1), at(0, 0, 0)),
                    Edit::Paint(NodeId(2), at(0, -1, high)),
                    Edit::SetSmoothUphill(NodeId(1), true),
                    wall(NodeId(1), Side::East, 1),
                    Edit::Paint(NodeId(11), upper[0]),
                    Edit::Paint(NodeId(12), upper[1]),
                    Edit::SetSmoothUphill(NodeId(low), true),
                ])
                .unwrap()
                .compile();
            assert_eq!(map.ramps().len(), 2);
            let parts = drawn(&map, at(0, 0, 0).edge(Side::East));
            foot_and_top(&parts, 2, 0.)[1]
        };
        // A ramp falling across the wall: the qualified opposite floor at 90
        // is the lower ceiling, so the new whole-edge cap is 2.25 m.
        assert_eq!(top(30, [at(0, 0, 140), at(1, 0, 90)]), 2.25);
        // The adjacent ramp's authored 118-tick floor fixes the cap at
        // 2.95 m, even if that ramp climbs higher along the edge.
        assert_eq!(top(70, [at(1, 0, 118), at(1, -1, 148)]), 2.95);
    }

    #[test]
    fn a_steeper_ramp_above_keeps_the_wall_top_level() {
        // The floor above is 5 cm under the level top at the middle of the wall,
        // then climbs faster than the top would.
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), at(0, 0, 0)),
                Edit::Paint(NodeId(2), at(0, -1, 20)),
                Edit::Paint(NodeId(3), at(0, 0, 118)),
                Edit::Paint(NodeId(4), at(0, -1, 178)),
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetSmoothUphill(NodeId(3), true),
                wall(NodeId(1), Side::East, 1),
            ])
            .unwrap()
            .compile();
        assert_eq!(map.ramps().len(), 2);
        let parts = drawn(&map, at(0, 0, 0).edge(Side::East));
        // The qualified own-column 118-tick floor caps the entire edge at
        // 2.95 m. Both old crest halves are now fixed at that authored height.
        for station in [0., 1., 2.] {
            assert_eq!(foot_and_top(&parts, 2, station)[1], 2.95);
        }
    }

    #[test]
    fn shortened_ramp_flanks_keep_contact_under_a_flat_compiled_cap() {
        // Default cell=2 m, elevation tick=25 mm. The .30 floor's base is
        // .75 m, the low ramp corner .375 m, its nominal top 3.75 m.
        // An own-column roof at 140 ticks caps it to 3.50 m. With an
        // onward climb the far corner would be 1.125 m; do not raise the
        // shortened wall's foot above .75 m and expose a new visual gap.
        // The short door's 2.20 m head (2.95 m) survives that cap while the
        // 2.80 m head (3.55 m) does not. Neither case invents a lintel.
        for ascent in Side::ALL {
            let (axis, positive) = ascent_axis(ascent);
            let across = 2 - axis;
            let flanks = grade_walls::flanks(axis);
            for side in flanks {
                for onward in [false, true] {
                    for (kind, door_height_mm, capped) in [
                        (BoundaryKind::Wall, 2200, false),
                        (BoundaryKind::Wall, 2200, true),
                        (BoundaryKind::Door, 2200, false),
                        (BoundaryKind::Door, 2200, true),
                        (BoundaryKind::Door, 2800, true),
                    ] {
                        let low = at(0, 0, 0);
                        let middle = Cell {
                            level: Elevation::from_tenths(30).unwrap(),
                            ..low.neighbor(ascent).unwrap()
                        };
                        let next = Cell {
                            level: Elevation::from_tenths(60).unwrap(),
                            ..middle.neighbor(ascent).unwrap()
                        };
                        let mut edits = vec![
                            Edit::Paint(NodeId(1), low),
                            Edit::Paint(NodeId(2), middle),
                            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
                            Edit::SetDimensions(Dimensions {
                                door_height_mm,
                                ..Dimensions::default()
                            }),
                            Edit::SetBoundary(
                                NodeId(2),
                                side,
                                Boundary {
                                    id: BoundaryId(1),
                                    kind,
                                },
                            ),
                        ];
                        if onward {
                            edits.extend([
                                Edit::Paint(NodeId(3), next),
                                Edit::SetFinish(NodeId(2), NodeId(3), Finish::Ramp),
                            ]);
                        }
                        if capped {
                            edits.push(Edit::Paint(
                                NodeId(4),
                                Cell {
                                    level: Elevation::from_tenths(140).unwrap(),
                                    ..middle
                                },
                            ));
                        }
                        let map = Dungeon::default().edited(&edits).unwrap().compile();
                        let what = format!(
                            "{ascent:?} {side:?} onward={onward} {kind:?} {door_height_mm} capped={capped}"
                        );
                        assert_eq!(map.ramps().len(), if onward { 2 } else { 1 }, "{what}");
                        let edge = middle.edge(side);
                        let plan = &map.boundaries()[0];
                        assert_eq!(plan.edge, edge, "{what}");
                        assert_eq!(
                            plan.boundary,
                            Boundary {
                                id: BoundaryId(1),
                                kind
                            },
                            "{what}"
                        );
                        let center = map.dimensions().center(middle)[axis];
                        let sign = if positive { 1. } else { -1. };
                        let rise = |station: f64| {
                            let up = (station - center) * sign;
                            0.375 * if onward { up } else { up.min(0.) }
                        };
                        let top = if capped { 3.50 } else { 3.75 };
                        let head = 0.75 + f64::from(door_height_mm) / 1000.;
                        let door = kind == BoundaryKind::Door;
                        let lintel = door && head < top;
                        let spans = if door {
                            let mut spans =
                                vec![(center - 1., center - 0.6), (center + 0.6, center + 1.)];
                            if lintel {
                                spans.push((center - 0.6, center + 0.6));
                            }
                            spans
                        } else {
                            vec![(center - 1., center + 1.)]
                        };
                        assert_eq!(plan.blocks.len(), spans.len(), "{what}");
                        let parts = drawn(&map, edge);
                        let mut used = 0;
                        for (i, (raw, (start, end))) in plan.blocks.iter().zip(spans).enumerate() {
                            close([raw.min[axis], raw.max[axis]], [start, end], &what);
                            let is_lintel = door && i == 2;
                            let bottom = if is_lintel { head } else { 0.75 };
                            close([raw.min[1], raw.max[1]], [bottom, top], &what);
                            let mut coverage = Vec::new();
                            for &(part, profile) in &parts {
                                let lo = part.min[axis];
                                let hi = part.max[axis];
                                if lo < start - 1e-9 || hi > end + 1e-9 {
                                    continue;
                                }
                                assert!(lo < hi, "{what}");
                                used += 1;
                                coverage.push((lo, hi));
                                close(
                                    [part.min[across], part.max[across]],
                                    [raw.min[across], raw.max[across]],
                                    &what,
                                );
                                for station in [lo, (lo + hi) * 0.5, hi] {
                                    let expected_foot = if is_lintel {
                                        head
                                    } else if capped {
                                        bottom + rise(station).min(0.)
                                    } else {
                                        bottom + rise(station)
                                    };
                                    let expected_top =
                                        if capped { top } else { top + rise(station) };
                                    let heights = match profile {
                                        Some(Profile::Wall { foot, crest }) => {
                                            [foot.height_at(station), crest.height_at(station)]
                                        }
                                        None => [part.min[1], part.max[1]],
                                        _ => panic!("{what}: not a wall profile"),
                                    };
                                    close(heights, [expected_foot, expected_top], &what);
                                    assert!(
                                        part.min[1] <= heights[0] + 1e-9
                                            && heights[0] < heights[1]
                                            && heights[1] <= part.max[1] + 1e-9,
                                        "{what}"
                                    );
                                }
                                if capped {
                                    assert_eq!(part.max[1], top, "{what}: actual drawn box");
                                }
                            }
                            // Each physical part must have positive, contiguous
                            // projected coverage, with no lost or extra jamb/bar.
                            coverage.sort_by(|a, b| a.0.total_cmp(&b.0));
                            let mut at = start;
                            for (lo, hi) in coverage {
                                assert!((lo - at).abs() < 1e-9, "{what}: drawing gap at {at}");
                                at = hi;
                            }
                            assert!((at - end).abs() < 1e-9, "{what}: missing part at {at}");
                        }
                        assert_eq!(used, parts.len(), "{what}: stray drawing");
                        // A representative actual Preview ray from both wall
                        // faces through the lowered jamb/contact and flat top.
                        // Keep pixel work compact; all orientations above use
                        // the same real drawn geometry, not screenshot guesses.
                        if capped && onward && ascent == Side::North && side == Side::East {
                            let jamb_station = center - sign * 0.8;
                            let border = map.dimensions().center(middle)[across] + 1.;
                            for direction in [-1., 1.] {
                                let sample = |station, height| {
                                    let mut eye = [0., height, 0.];
                                    eye[axis] = station;
                                    eye[across] = border + direction;
                                    let mut target = eye;
                                    target[across] = border;
                                    look_at_pixel(&map, eye, target)
                                };
                                assert_ne!(sample(jamb_station, 0.60), VOID, "{what}: contact");
                                assert_eq!(sample(jamb_station, 0.40), VOID, "{what}: real void");
                                assert_ne!(sample(jamb_station, 3.48), VOID, "{what}: cap");
                                assert_eq!(sample(jamb_station, 3.52), VOID, "{what}: above cap");
                                if door {
                                    assert_eq!(sample(center, 1.5), VOID, "{what}: open head");
                                    assert_eq!(
                                        sample(center, 3.20) != VOID,
                                        lintel,
                                        "{what}: lintel"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_door_beside_a_ramp_keeps_its_doorway() {
        let door = Edit::SetBoundary(
            NodeId(2),
            Side::East,
            Boundary {
                id: BoundaryId(2),
                kind: BoundaryKind::Door,
            },
        );
        // The top is 0.45 m lower at the jamb and 0.75 m lower at the tile's edge.
        for (door_height_mm, low_top) in [(2200, 3.75), (2500, 3.75), (2560, 4.5), (2900, 4.5)] {
            let map = authored_ramp_flanks(true)
                .edited(&[
                    door.clone(),
                    Edit::SetDimensions(Dimensions {
                        door_height_mm,
                        ..Dimensions::default()
                    }),
                ])
                .unwrap()
                .compile();
            let edge = map.floors()[&NodeId(2)].edge(Side::East);
            let blocks = &map
                .boundaries()
                .iter()
                .find(|plan| plan.edge == edge)
                .unwrap()
                .blocks;
            let parts = drawn(&map, edge);
            let head = 1.5 + f64::from(door_height_mm) / 1000.;
            assert!((blocks[2].min[1] - head).abs() < 1e-9);
            // Between the jambs nothing hangs below the level door head.
            for (block, _) in &parts {
                if block.min[2] >= blocks[2].min[2] - 1e-9
                    && block.max[2] <= blocks[2].max[2] + 1e-9
                {
                    assert!((block.min[1] - head).abs() < 1e-9);
                }
            }
            for station in [blocks[0].min[2], blocks[0].max[2] - 1e-6] {
                let [foot, _] = foot_and_top(&parts, 2, station);
                assert!((foot - floor_height(&map, NodeId(2), 2, station)).abs() < 1e-9);
            }
            // The slope would cut into a taller doorway, so that half stays level.
            assert_eq!(foot_and_top(&parts, 2, 0.)[1], low_top);
            assert_eq!(foot_and_top(&parts, 2, -2.)[1], 5.25);
        }
    }

    /// A step between two tiles with a door on the lower one.
    fn door_on_the_lower_tile(ticks: i32, side: Side, finish: Finish) -> CompiledMap {
        let low = at(2, -3, 10);
        let high = low.neighbor(side).unwrap();
        let door = Boundary {
            id: BoundaryId(1),
            kind: BoundaryKind::Door,
        };
        Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), low),
                Edit::Paint(NodeId(2), at(high.x, high.z, 10 + ticks)),
                Edit::SetExteriorWalls(false),
                Edit::SetBoundary(NodeId(1), side, door),
                Edit::SetFinish(NodeId(1), NodeId(2), finish),
            ])
            .unwrap()
            .compile()
    }

    #[test]
    fn a_door_on_the_lower_tile_is_drawn_as_high_as_it_opens() {
        for side in Side::ALL {
            for finish in [Finish::Step, Finish::Ramp] {
                for ticks in [1, 20, 31, 32, 70] {
                    let map = door_on_the_lower_tile(ticks, side, finish);
                    let what = format!("{side:?} {finish:?} {ticks}");
                    let low = map.floors()[&NodeId(1)];
                    let blocks: Vec<_> = drawn(&map, low.edge(side))
                        .into_iter()
                        .map(|(block, profile)| {
                            assert!(profile.is_none(), "{what}");
                            block
                        })
                        .collect();
                    assert_eq!(blocks, map.boundaries()[0].blocks, "{what}");

                    // Seen from the middle of the lower tile: air up to 2.2 m over the higher
                    // floor, then what is left of the bar up to 3 m over the lower one.
                    let base = 0.25;
                    let opening = base + f64::from(ticks) * 0.025 + 2.2;
                    let [x, _, z] = map.dimensions().center(low);
                    let (axis, positive) = ascent_axis(side);
                    let look = |y: f64, across: f64| {
                        let mut to = [x, y, z];
                        to[axis] += if positive { 0.9 } else { -0.9 };
                        to[2 - axis] += across;
                        look_at_pixel(&map, [x, y, z], to)
                    };
                    let top = base + 3.;
                    let under = opening.min(top) - 0.02;
                    assert_eq!(look(under, 0.), VOID, "{what}: under the bar");
                    if ticks < 32 {
                        assert_ne!(look((opening + top) / 2., 0.), VOID, "{what}: the bar");
                    }
                    assert_eq!(look(top + 0.02, 0.), VOID, "{what}: over the frame");
                    for across in [-0.8, 0.8] {
                        assert_ne!(look(top - 0.02, across), VOID, "{what}: a post");
                    }
                }
            }
        }
    }

    #[test]
    fn a_door_beside_a_ramp_keeps_a_raised_doorway() {
        // The ramp's walls are 0.75 m lower at one end of the tile, and 0.45 m at the jamb.
        // So the slope would cut into an opening from 2.55 m up.
        for (ticks, bar, low_top) in [
            (1, Some(2.225), 3.75),
            (13, Some(2.525), 3.75),
            (15, Some(2.575), 4.5),
            (31, Some(2.975), 4.5),
            (32, None, 4.5),
            (70, None, 4.5),
        ] {
            let door = Boundary {
                id: BoundaryId(2),
                kind: BoundaryKind::Door,
            };
            let map = authored_ramp_flanks(false)
                .edited(&[
                    Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
                    Edit::SetFinish(NodeId(2), NodeId(3), Finish::Ramp),
                    Edit::Paint(NodeId(5), at(1, -1, 60 + ticks)),
                    Edit::SetBoundary(NodeId(2), Side::East, door),
                ])
                .unwrap()
                .compile();
            assert_eq!(map.ramps().len(), 2);
            let edge = map.floors()[&NodeId(2)].edge(Side::East);
            let parts = drawn(&map, edge);
            let mut over = 0;
            for (block, profile) in &parts {
                let Some(Profile::Wall { foot, crest }) = profile else {
                    panic!("{ticks}: a level part beside a ramp");
                };
                for z in [block.min[2], block.max[2]] {
                    assert!(foot.height_at(z) < crest.height_at(z), "{ticks} {z}");
                }
                // The jambs are 0.4 m wide.
                if block.max[2] > -1.6 + 1e-9 && block.min[2] < -0.4 - 1e-9 {
                    over += 1;
                    let bar = bar.expect("nothing is drawn over an opening without a bar");
                    assert!((block.min[1] - (1.5 + bar)).abs() < 1e-9, "{ticks}");
                }
            }
            assert_eq!(over > 0, bar.is_some(), "{ticks}");
            // The jambs still stand on the ramp, and the high end's top follows it.
            for (station, top) in [(0., low_top), (-2., 5.25)] {
                let floor = floor_height(&map, NodeId(2), 2, station);
                close(
                    foot_and_top(&parts, 2, station),
                    [floor.min(1.5), top],
                    &format!("{ticks} at {station}"),
                );
            }
        }
    }

    #[test]
    fn a_door_beside_a_ramp_looks_the_same_at_every_elevation() {
        // Two ramps with a door beside the middle tile, and how high its neighbor lies above it.
        // At the jamb the sloped top meets the end of the opening, or stays 0.15 m below it.
        for (ramp, step) in [(40, 20), (60, 14), (20, 26), (20, 40)] {
            for base in 0..=60 {
                let door = Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Door,
                };
                let map = Dungeon::default()
                    .edited(&[
                        Edit::Paint(NodeId(1), at(0, 0, base)),
                        Edit::Paint(NodeId(2), at(0, -1, base + ramp)),
                        Edit::Paint(NodeId(3), at(0, -2, base + 2 * ramp)),
                        Edit::Paint(NodeId(4), at(1, -1, base + ramp + step)),
                        Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
                        Edit::SetFinish(NodeId(2), NodeId(3), Finish::Ramp),
                        Edit::SetBoundary(NodeId(2), Side::East, door),
                    ])
                    .unwrap()
                    .compile();
                assert_eq!(map.ramps().len(), 2);
                let parts = drawn(&map, map.floors()[&NodeId(2)].edge(Side::East));
                let top = f64::from(base + ramp) * 0.025 + 3.;
                let [_, low_end] = foot_and_top(&parts, 2, 0.);
                assert!((low_end - top).abs() < 1e-9, "{ramp} {step} at {base}");
            }
        }
    }

    #[test]
    fn sloped_walls_look_the_same_through_a_barely_tilted_camera() {
        // Level and tilted views use separate ray setups.
        let map = authored_ramp_flanks(true).compile();
        let size = [161, 121];
        for (eye, yaw) in [
            ([1., 1.65, 1.], 0.3),
            ([1., 4.8, -3.], 2.8),
            ([-3., 1.65, 1.], 1.9),
            ([4., 6., -1.], -1.4),
        ] {
            let level = render_look(&map, eye, yaw, 0., size, size);
            let tilted = render_look(&map, eye, yaw, 1e-9, size, size);
            let differ = level
                .pixels
                .iter()
                .zip(&tilted.pixels)
                .filter(|(a, b)| (a.r()).abs_diff(b.r()) > 2)
                .count();
            // Rays through an exact edge may land on either side of it.
            assert!(differ < 40, "{differ} pixels differ from {eye:?}");
            assert!(level.pixels.iter().any(|&color| color != VOID));
        }
    }

    #[test]
    fn isolated_steps_keep_level_feet_under_a_straight_wall_top() {
        for smooth in [false, true] {
            let map = equal_rises(smooth, true).compile();
            let slopes = slopes(&map);
            assert_eq!(slopes.len(), 6);
            for (side, x_span) in [(Side::West, [-0.1, 0.1]), (Side::East, [1.9, 2.1])] {
                for node in [NodeId(1), NodeId(2), NodeId(3)] {
                    let edge = map.floors()[&node].edge(side);
                    let physical = map
                        .boundaries()
                        .iter()
                        .find(|plan| plan.edge == edge)
                        .unwrap()
                        .blocks[0];
                    let parts = drawn(&map, edge);
                    assert_eq!(parts.len(), if node == NodeId(2) { 1 } else { 2 });
                    for (part, _) in &parts {
                        assert_eq!([part.min[0], part.max[0]], x_span);
                    }
                    for station in stations(&map, node, 2) {
                        // Level to the first center, 0.15 m per tile, then level again.
                        let climb = 0.075 - 0.075 * station.clamp(-3., 1.);
                        let foot = if smooth { climb } else { physical.min[1] };
                        close(
                            foot_and_top(&parts, 2, station),
                            [foot, climb + 3.],
                            &format!("smooth={smooth} {node:?} {station}"),
                        );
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
        let map = enclosed_fixture(
            equal_rises(true, false)
                .edited(&[Edit::Paint(NodeId(6), high_apron)])
                .unwrap(),
        )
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
        let face = WALL.lerp_to_gamma(VOID, 0.2);
        let mut leaks = Vec::new();
        // The 0.15 m join lands on pixel centers. The finish and wall must
        // show one guide pattern without losing the adjacent floor pixel.
        for (left, join, first_floor) in [(304, 348, 354), (307, 343, 347)] {
            let depth = 0.9 * focal / (383.5 - left as f64);
            let fog = depth / 48.;
            for col in [left, 767 - left] {
                let normal_ray = (col as f64 - 383.5) / focal;
                let guides = WallGuides::new(0.25, focal, depth, [1.; 2], normal_ray, 1.);
                for row in join - 1..=join + 1 {
                    let relative_y = (215.5 - row as f64) / focal * depth;
                    let wall = guides
                        .shade(face, eye[1] + relative_y, relative_y)
                        .lerp_to_gamma(VOID, (fog * (2. - fog)) as f32);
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
    fn both_wall_faces_meet_the_ramp_and_leave_the_air_below_it_open() {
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
            // The same wall is solid down to the ramp from outside, too.
            for (x, yaw) in [(-1., FRAC_PI_2), (3., -FRAC_PI_2)] {
                assert_ne!(prefix(&map, x, gap, station, yaw), VOID);
                assert_eq!(prefix(&map, x, floor - 0.01, station, yaw), VOID);
            }
        }
        // At 0.12 m, halfway up the old gap, looking west and then east.
        for (changed, solid) in [
            (equal_rises(false, true), [false, false]),
            (
                base.edited(&[Edit::SetSmoothUphill(NodeId(1), false)])
                    .unwrap(),
                [false, false],
            ),
            (
                base.edited(&[Edit::SetSmoothUphill(NodeId(2), false)])
                    .unwrap(),
                [true, true],
            ),
            (
                base.edited(&[Edit::Open(NodeId(2), Side::East)]).unwrap(),
                [true, false],
            ),
            (
                enclosed_fixture(
                    base.edited(&[Edit::Paint(NodeId(6), Cell::new(0, 1, -12))])
                        .unwrap(),
                ),
                [true, true],
            ),
        ] {
            let map = changed.compile();
            let seen =
                [-FRAC_PI_2, FRAC_PI_2].map(|yaw| prefix(&map, 1., 0.12, -0.05, yaw) != VOID);
            assert_eq!(seen, solid);
        }
    }

    fn authored_ramp_flanks(smooth: bool) -> Dungeon {
        authored_ramp_flanks_at(smooth, 120)
    }

    fn authored_ramp_flanks_at(smooth: bool, high: i32) -> Dungeon {
        let mut edits = vec![
            Edit::Paint(NodeId(1), at(0, 0, 0)),
            Edit::Paint(NodeId(2), at(0, -1, 60)),
            Edit::Paint(NodeId(3), at(0, -2, high)),
            // Same-height perpendicular entrance to the ramp toe.
            Edit::Paint(NodeId(4), at(-1, 0, 0)),
            wall(NodeId(2), Side::West, 1),
            wall(NodeId(2), Side::East, 2),
            wall(NodeId(3), Side::West, 3),
            wall(NodeId(3), Side::East, 4),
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
    fn painted_ramp_walls_leave_no_gap_from_inside_outside_or_a_tilted_view() {
        let map = authored_ramp_flanks(true).compile();
        let pixel = |eye, yaw| render(&map, eye, yaw, [81, 61])[(40, 30)];
        for (station, floor, base) in [(-0.05, 0.7875, 1.5), (-2.05, 2.2875, 3.)] {
            let gap = (floor + base) / 2.;
            for (x, yaw) in [
                (1., -FRAC_PI_2),
                (1., FRAC_PI_2),
                (-1., FRAC_PI_2),
                (3., -FRAC_PI_2),
            ] {
                assert_ne!(pixel([x, gap, station], yaw), VOID);
                assert_ne!(pixel([x, base + 0.01, station], yaw), VOID);
                assert_eq!(pixel([x, floor - 0.01, station], yaw), VOID);
            }
        }
        assert_ne!(
            look_at_pixel(&map, [1., 1.65, -0.05], [1.9, 1.1, -0.05]),
            VOID
        );
        // From the approach, through the open side of the toe.
        for x in [-7., -5., -3., -1., 1.] {
            let eye = [x, 1.65, 1.];
            assert_ne!(look_at_pixel(&map, eye, [1.9, 1.1, -0.05]), VOID, "{x}");
        }
    }

    #[test]
    fn only_walls_beyond_reach_lose_their_slope() {
        // Adjoining climbs away from the eye in both directions along each axis.
        let mut edits = Vec::new();
        let mut id = 0;
        for lane in -8..8 {
            for tile in -12..12_i32 {
                id += 1;
                let level = 20 * (tile + 12).rem_euclid(6).min(6 - (tile + 12).rem_euclid(6));
                edits.push(Edit::Paint(NodeId(id), at(lane * 2, tile, level)));
                edits.push(wall(NodeId(id), Side::East, id));
                edits.push(Edit::SetSmoothUphill(NodeId(id), true));
            }
        }
        let map = Dungeon::default().edited(&edits).unwrap().compile();
        let all = slopes(&map);
        let (eye, reach) = ([1., 1.65, 1.], 9.);
        let kept = grade_walls::slopes(&map, eye, reach);
        assert!(!kept.is_empty() && kept.len() < all.len());
        for (edge, slope) in &all {
            let [low, high] = edge.endpoints().map(|end| end.map(|n| n as f64 * 2.));
            let near = [(0, 0), (1, 2)]
                .into_iter()
                .all(|(i, axis)| low[i] <= eye[axis] + reach && high[i] >= eye[axis] - reach);
            if near {
                assert_eq!(kept.get(edge), Some(slope), "{edge:?}");
            }
        }
    }

    #[test]
    fn moving_a_floor_moves_the_ramp_wall_with_it() {
        let base = authored_ramp_flanks(true);
        for high in [80, 120, 130] {
            let map = base
                .edited(&[Edit::Move(NodeId(3), at(0, -2, high))])
                .unwrap()
                .compile();
            assert_eq!(map.ramps().len(), 2);
            let edge = map.floors()[&NodeId(2)].edge(Side::East);
            let parts = drawn(&map, edge);
            for station in stations(&map, NodeId(2), 2) {
                let floor = floor_height(&map, NodeId(2), 2, station);
                close(
                    foot_and_top(&parts, 2, station),
                    [floor, floor + 3.],
                    &format!("upper floor at {high}"),
                );
            }
            // The uphill end rises with half of the edited difference.
            let end = 1.5 + f64::from(high - 60) * 0.025 / 2.;
            assert!((floor_height(&map, NodeId(2), 2, -2.) - end).abs() < 1e-9);
        }
    }

    fn look_at_pixel(map: &CompiledMap, eye: [f64; 3], target: [f64; 3]) -> Color32 {
        let dx = target[0] - eye[0];
        let dz = target[2] - eye[2];
        let yaw = dx.atan2(-dz);
        let pitch = (target[1] - eye[1]).atan2(dx.hypot(dz));
        let size = [81, 61];
        render_look(map, eye, yaw, pitch, size, size)[(40, 30)]
    }

    #[test]
    fn ramp_walls_leave_walls_and_air_at_other_levels_unchanged() {
        let base = authored_ramp_flanks(true)
            .edited(&[
                Edit::Paint(NodeId(5), at(0, -1, -120)),
                Edit::Paint(NodeId(6), at(0, -1, 240)),
                wall(NodeId(5), Side::East, 5),
                wall(NodeId(6), Side::East, 6),
            ])
            .unwrap();
        let stacked = base.compile();
        let without = base
            .edited(&[
                Edit::SetSmoothUphill(NodeId(1), false),
                Edit::SetSmoothUphill(NodeId(2), false),
            ])
            .unwrap()
            .compile();
        let slopes = slopes(&stacked);
        assert_eq!(slopes.len(), 4);
        for (id, tenths) in [(5, -120), (6, 240)] {
            let edge = at(0, -1, tenths).edge(Side::East);
            assert!(!slopes.contains_key(&edge), "wall {id} stays a level box");
        }
        for y in [-1.35, 7.65] {
            let px = |map| render(map, [1., y, -0.05], FRAC_PI_2, [81, 61])[(40, 30)];
            assert_ne!(px(&stacked), VOID);
            assert_eq!(px(&stacked), px(&without));
            let air = |map| render(map, [1., y, -0.05], -FRAC_PI_2, [81, 61])[(40, 30)];
            assert_eq!(air(&stacked), VOID);
            assert_eq!(air(&without), VOID);
        }
        for id in [BoundaryId(5), BoundaryId(6)] {
            let box_for = |map: &CompiledMap| {
                map.boundaries()
                    .iter()
                    .find(|plan| plan.boundary.id == id)
                    .unwrap()
                    .blocks[0]
            };
            assert_eq!(box_for(&stacked), box_for(&without));
        }
    }

    #[test]
    fn openings_and_steps_stay_as_they_are() {
        let opened = authored_ramp_flanks(true)
            .edited(&[Edit::Open(NodeId(2), Side::East)])
            .unwrap()
            .compile();
        let edge = opened.floors()[&NodeId(2)].edge(Side::East);
        assert!(drawn(&opened, edge).is_empty());
        assert_eq!(slopes(&opened).len(), 3);
        assert!(slopes(&authored_ramp_flanks(false).compile()).is_empty());
        // One smooth rise under a step: only the ramp's half of the middle wall slopes.
        let mixed = authored_ramp_flanks(true)
            .edited(&[Edit::SetSmoothUphill(NodeId(2), false)])
            .unwrap()
            .compile();
        let parts = drawn(&mixed, edge);
        close(foot_and_top(&parts, 2, 0.), [0.75, 3.75], "ramp end");
        for station in [-1., -1.5, -2.] {
            close(foot_and_top(&parts, 2, station), [1.5, 4.5], "step end");
        }
    }

    #[test]
    fn missing_or_nonwall_flanks_join_boundaries_and_local_stacks_keep_the_original_blocks() {
        let base = equal_rises(false, true);
        assert!(!slopes(&base.compile()).is_empty());
        let east = base.floors()[&NodeId(2)].edge(Side::East);
        for edit in [
            Edit::ClearBoundary(NodeId(2), Side::East),
            Edit::Open(NodeId(2), Side::East),
            Edit::Open(NodeId(2), Side::North),
            Edit::SetBoundary(
                NodeId(2),
                Side::East,
                Boundary {
                    id: base.boundaries()[&east].id,
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::Paint(NodeId(6), Cell::new(0, -1, 12)),
            Edit::Paint(NodeId(6), Cell::new(0, 1, -12)),
            Edit::Paint(NodeId(6), Cell::new(1, -1, -12)),
        ] {
            let map = base.edited(&[edit]).unwrap().compile();
            assert!(slopes(&map).is_empty());
        }
        let far = base
            .edited(&[Edit::Paint(NodeId(6), Cell::new(10, 10, -12))])
            .unwrap();
        assert_eq!(slopes(&far.compile()).len(), 6);
    }

    #[test]
    fn whole_level_steps_keep_the_original_blocks() {
        let whole = enclosed_fixture(
            Dungeon::default()
                .edited(&[
                    Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                    Edit::Paint(NodeId(2), Cell::new(0, -1, 1)),
                    Edit::Paint(NodeId(3), Cell::new(0, -2, 2)),
                ])
                .unwrap(),
        )
        .compile();
        assert!(slopes(&whole).is_empty());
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
                // An opening there changes nothing (#313).
                for map in [&floors, &open] {
                    assert_ne!(view(map, 0.075, reverse), VOID);
                    assert_eq!(view(map, -0.01, reverse), VOID);
                }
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
        let map = enclosed_fixture(
            Dungeon::default()
                .edited(&[
                    Edit::SetDimensions(dims),
                    Edit::Paint(NodeId(1), cell),
                    Edit::SetBoundary(
                        NodeId(1),
                        Side::West,
                        Boundary {
                            id: BoundaryId(1),
                            kind: BoundaryKind::Wall,
                        },
                    ),
                ])
                .unwrap(),
        )
        .compile();
        let mut eye = dims.center(cell);
        eye[1] += 0.6;
        let front = render(&map, eye, 0.0, [101, 81]);
        // The −0.3 and −0.4 guides are 20 pixels apart.
        assert!(front[(50, 40)].r() < front[(50, 43)].r());
        assert!(front[(50, 60)].r() < front[(50, 63)].r());
        let corner = render(&map, eye, -FRAC_PI_4, [101, 81]);
        for x in [25, 75] {
            assert!(corner[(x, 40)].r() < corner[(x, 43)].r());
        }
        eye[2] = f64::from(cell.z) * 2.0 + 0.1001;
        assert_ne!(render(&map, eye, 0.0, [1, 1])[(0, 0)], VOID);
    }
}
