//! Parallel views of the same real scene parts that the first-person view draws.
//! Nothing in this transient raster belongs to the authored map or the walker.
use super::{visit_scene, FloorColors, Material, Plane, Profile, VOID};
use bdrpg::navigation::{Block, CompiledMap};
use bevy_egui::egui::{Color32, ColorImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::preview) enum OrthographicView {
    Front,
    Side,
    Top,
}

impl OrthographicView {
    pub(in crate::preview) fn next(self) -> Self {
        match self {
            Self::Front => Self::Side,
            Self::Side => Self::Top,
            Self::Top => Self::Front,
        }
    }

    pub(in crate::preview) fn label(self) -> &'static str {
        match self {
            Self::Front => "Front",
            Self::Side => "Side",
            Self::Top => "Top",
        }
    }

    // Right, down and depth towards the eye, respectively:
    // North-facing Front, East-facing Side, North-up Top.
    fn axes(self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Front => [x, -y, z],
            Self::Side => [z, -y, -x],
            Self::Top => [x, z, y],
        }
    }
}

pub(in crate::preview) fn render_orthographic(
    map: &CompiledMap,
    view: OrthographicView,
    size: [usize; 2],
) -> Option<ColorImage> {
    rasterize(map, view, size).map(|raster| raster.image)
}

fn rasterize(map: &CompiledMap, view: OrthographicView, size: [usize; 2]) -> Option<Raster> {
    // The dock has a capped texture budget. Never allocate an arbitrary image
    // or loop over its pixels until the request and scene bounds are checked.
    if size.into_iter().any(|n| n == 0 || n > 768) {
        return None;
    }
    let mut parts = Vec::new();
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    let mut valid = true;
    visit_scene(map, [0.; 3], f64::INFINITY, |block, material, profile| {
        // Each part's box is the tight axis-aligned enclosure of its actual
        // geometry, not an occupancy box extra to the compiled scene.
        valid &= block
            .min
            .into_iter()
            .zip(block.max)
            .all(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo <= hi);
        for point in [block.min, block.max] {
            let screen = view.axes(point);
            for a in 0..2 {
                min[a] = min[a].min(screen[a]);
                max[a] = max[a].max(screen[a]);
            }
        }
        parts.push((block, material, profile));
    });
    if parts.is_empty() || !valid {
        return None;
    }
    let fit = Fit::new(view, size, min, max)?;
    let mut raster = Raster {
        fit,
        image: ColorImage::filled(size, VOID),
        depth: vec![f64::NEG_INFINITY; size[0] * size[1]],
    };
    for (block, material, profile) in parts {
        let color = match material {
            Material::Wall(color) | Material::Other(color) => color,
        };
        let paint = match profile {
            Some(Profile::Surface(plane, checker)) => Paint::Ramp(plane.axis, checker),
            _ => Paint::Solid(color),
        };
        let mut valid = true;
        faces(block, profile, |points| {
            if points.iter().flatten().all(|p| p.is_finite()) {
                let points = points.map(|p| raster.fit.point(p, paint));
                if points.iter().all(|point| {
                    point
                        .xy
                        .iter()
                        .zip(size)
                        .all(|(&p, n)| (0.0..n as f64).contains(&p))
                }) {
                    raster.triangle(points, paint);
                } else {
                    valid = false;
                }
            } else {
                valid = false;
            }
        });
        if !valid {
            return None;
        }
    }
    Some(raster)
}

/// Only the real boundaries of each shared scene part. Flat surfaces and upright
/// fronts stay zero-thickness; a sloped wall uses its actual foot and crest, not
/// the solid extent of the broad-phase box.
fn faces(block: Block, profile: Option<Profile>, mut draw: impl FnMut([[f64; 3]; 3])) {
    let [x0, y0, z0] = block.min;
    let [x1, y1, z1] = block.max;
    let outline = [[x0, 0., z0], [x1, 0., z0], [x1, 0., z1], [x0, 0., z1]];
    let cap = |plane: Plane| {
        outline.map(|mut p| {
            p[1] = plane.height_at(p[plane.axis]);
            p
        })
    };
    if let Some(Profile::Facet(facet)) = profile {
        draw(facet.points);
        return;
    }
    let mut quad = |[a, b, c, d]: [[f64; 3]; 4]| {
        draw([a, b, c]);
        draw([a, c, d]);
    };
    let level = |height| outline.map(|[x, _, z]| [x, height, z]);
    let (bottom, top) = match profile {
        Some(Profile::Surface(plane, _)) => {
            quad(cap(plane));
            return;
        }
        Some(Profile::Wall { foot, crest }) => (cap(foot), cap(crest)),
        _ => (level(y0), level(y1)),
    };
    // A front lies in a single vertical plane. A flat lies in a single
    // horizontal plane. Neither has any imaginary solid faces.
    if x0 == x1 {
        quad([bottom[0], bottom[3], top[3], top[0]]);
    } else if z0 == z1 {
        quad([bottom[0], bottom[1], top[1], top[0]]);
    } else if profile.is_none() && y0 == y1 {
        quad(bottom);
    } else {
        quad(bottom);
        quad(top);
        for a in 0..4 {
            let b = (a + 1) % 4;
            quad([bottom[a], bottom[b], top[b], top[a]]);
        }
    }
}

#[derive(Clone, Copy)]
enum Paint {
    Solid(Color32),
    Ramp(usize, FloorColors),
}

impl Paint {
    fn coordinate(self, world: [f64; 3]) -> f64 {
        match self {
            Self::Solid(_) => 0.,
            Self::Ramp(axis, _) => world[axis],
        }
    }

    fn color(self, coordinate: f64) -> Color32 {
        match self {
            Self::Solid(color) => color,
            Self::Ramp(_, checker) => checker.at(coordinate),
        }
    }
}

#[derive(Clone, Copy)]
struct Fit {
    view: OrthographicView,
    size: [usize; 2],
    min: [f64; 2],
    extent: [f64; 2],
    pixels_per_meter: f64,
}

impl Fit {
    fn new(view: OrthographicView, size: [usize; 2], min: [f64; 2], max: [f64; 2]) -> Option<Self> {
        let extent = std::array::from_fn(|a| max[a] - min[a]);
        if extent.iter().any(|n| !n.is_finite() || *n < 0.) {
            return None;
        }
        // 6% margin at each edge and precisely the same metric scale in both
        // axes, even when the map has no visible height in this direction.
        let pixels_per_meter =
            (0.88 * size[0] as f64 / extent[0]).min(0.88 * size[1] as f64 / extent[1]);
        (pixels_per_meter.is_finite() && pixels_per_meter > 0.).then_some(Self {
            view,
            size,
            min,
            extent,
            pixels_per_meter,
        })
    }

    fn point(self, world: [f64; 3], paint: Paint) -> Vertex {
        let screen = self.view.axes(world);
        Vertex {
            xy: std::array::from_fn(|a| {
                self.size[a] as f64 * 0.5
                    + ((screen[a] - self.min[a]) - self.extent[a] * 0.5) * self.pixels_per_meter
            }),
            depth: screen[2],
            along: paint.coordinate(world),
        }
    }
}

#[derive(Clone, Copy)]
struct Vertex {
    xy: [f64; 2],
    depth: f64,
    along: f64,
}

impl Vertex {
    fn interpolate(self, b: Self, c: Self, u: f64, v: f64) -> (f64, f64) {
        let mix = |a, b, c| a + ((b - a) * u + (c - a) * v);
        (
            mix(self.depth, b.depth, c.depth),
            mix(self.along, b.along, c.along),
        )
    }
}

fn subtract(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

struct Raster {
    fit: Fit,
    image: ColorImage,
    depth: Vec<f64>,
}

impl Raster {
    fn pixel(&mut self, [x, y]: [usize; 2], (depth, along): (f64, f64), paint: Paint) {
        let [w, h] = self.image.size;
        if x >= w || y >= h {
            return;
        }
        let i = y * w + x;
        if depth > self.depth[i] {
            self.depth[i] = depth;
            self.image.pixels[i] = paint.color(along);
        }
    }

    fn triangle(&mut self, [a, b, c]: [Vertex; 3], paint: Paint) {
        let ab = subtract(b.xy, a.xy);
        let ac = subtract(c.xy, a.xy);
        let area = cross(ab, ac);
        if area.abs() <= 1e-9 {
            // A floor seen end-on is still visible as its exact projected edge
            // at one pixel resolution. Interpolate depth along those edges; do
            // not broaden the world surface into an extruded slab.
            self.edges([a, b, c], paint);
            return;
        }
        let bounds = |axis: usize| {
            let [a, b, c] = [a.xy[axis], b.xy[axis], c.xy[axis]];
            let first = a.min(b).min(c).floor() as usize;
            let last = a.max(b).max(c).ceil() as usize;
            first.min(self.image.size[axis])..last.min(self.image.size[axis])
        };
        let columns = bounds(0);
        let mut covered = false;
        for y in bounds(1) {
            for x in columns.clone() {
                let p = subtract([x as f64 + 0.5, y as f64 + 0.5], a.xy);
                let u = cross(p, ac) / area;
                let v = cross(ab, p) / area;
                // Include shared edges on both triangles despite rounding.
                if u >= -1e-10 && v >= -1e-10 && u + v <= 1. + 1e-10 {
                    covered = true;
                    self.pixel([x, y], a.interpolate(b, c, u, v), paint);
                }
            }
        }
        // A sparse fitted map can make an actual, nondegenerate face smaller than a
        // pixel or position it entirely between pixel centers. Represent its true
        // projected edges at pixel resolution rather than losing it. This is based
        // on sample coverage, not z-test success: a fully occluded face stays hidden.
        if !covered {
            self.edges([a, b, c], paint);
        }
    }

    fn edges(&mut self, [a, b, c]: [Vertex; 3], paint: Paint) {
        for (p, q) in [(a, b), (b, c), (c, a)] {
            self.line(p, q, paint);
        }
    }

    fn line(&mut self, a: Vertex, b: Vertex, paint: Paint) {
        let delta = subtract(b.xy, a.xy);
        let steps = delta[0].abs().max(delta[1].abs()).ceil() as usize;
        for i in 0..=steps.max(1) {
            let t = i as f64 / steps.max(1) as f64;
            let point = std::array::from_fn(|axis| (a.xy[axis] + delta[axis] * t) as usize);
            self.pixel(point, a.interpolate(b, b, t, 0.), paint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{DOOR, EXTERIOR, FLOOR, RISER, WALL};
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, Finish, NodeId};
    use bdrpg::spatial::{Cell, Elevation, Side};

    const SIZE: [usize; 2] = [768, 432];

    fn at(x: i32, z: i32, ticks: i32) -> Cell {
        Cell {
            x,
            z,
            level: Elevation::from_tenths(ticks).unwrap(),
        }
    }

    fn tile(id: u64, x: i32, z: i32, ticks: i32) -> Edit {
        Edit::Paint(NodeId(id), at(x, z, ticks))
    }

    fn side(id: u64, direction: Side, kind: BoundaryKind, boundary: u64) -> Edit {
        Edit::SetBoundary(
            NodeId(id),
            direction,
            Boundary {
                id: BoundaryId(boundary),
                kind,
            },
        )
    }

    fn sample(raster: &Raster, at: [f64; 3]) -> (Color32, f64) {
        let [x, y] = raster
            .fit
            .point(at, Paint::Solid(VOID))
            .xy
            .map(|p| p as usize);
        (
            raster.image[(x, y)],
            raster.depth[y * raster.image.size[0] + x],
        )
    }

    fn top_pixel_world(raster: &Raster, x: f64, z: f64) -> [f64; 2] {
        let pixel = raster.fit.point([x, 0., z], Paint::Solid(VOID)).xy;
        std::array::from_fn(|a| {
            (pixel[a].floor() + 0.5 - raster.fit.size[a] as f64 * 0.5) / raster.fit.pixels_per_meter
                + raster.fit.min[a]
                + raster.fit.extent[a] * 0.5
        })
    }

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-8, "{actual} != {expected}");
    }

    #[test]
    fn orthographic_axes_fit_asymmetric_signed_geometry_with_one_metric_scale() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, -2, -1, -20),
                tile(2, 0, 2, 30),
                tile(3, 4, -3, 60),
                // A second floor directly below #2 must not replace it in Top.
                tile(4, 0, 2, -10),
            ])
            .unwrap()
            .compile();
        use OrthographicView::{Front, Side as SideView, Top};
        let [front, side_view, top] =
            [Front, SideView, Top].map(|view| rasterize(&map, view, SIZE).unwrap());
        let specs = [
            (&front, [-4., -1.5], [14., 2.]),
            (&side_view, [-6., -1.5], [12., 2.]),
            (&top, [-4., -6.], [14., 12.]),
        ];
        for (raster, min, extent) in specs {
            assert_eq!(raster.fit.min, min);
            assert_eq!(raster.fit.extent, extent);
            let expected = (0.88 * 768. / extent[0]).min(0.88 * 432. / extent[1]);
            close(raster.fit.pixels_per_meter, expected);
            assert!(raster.image.pixels.iter().any(|&p| p != VOID));
            for (i, &p) in raster.image.pixels.iter().enumerate() {
                if p != VOID {
                    let x = i % SIZE[0];
                    let y = i / SIZE[0];
                    assert!(x > 44 && x < 724, "horizontal margin: {x}");
                    assert!(y > 24 && y < 408, "vertical margin: {y}");
                }
            }
        }
        let a = [-3., -0.5, -1.];
        let b = [1., 0.75, 5.];
        let c = [9., 1.5, -5.];
        let pos = |raster: &Raster, p| raster.fit.point(p, Paint::Solid(VOID)).xy;
        assert!(pos(&front, a)[0] < pos(&front, b)[0]);
        assert!(pos(&front, b)[1] > pos(&front, c)[1]);
        assert!(pos(&side_view, c)[0] < pos(&side_view, a)[0]);
        assert!(pos(&side_view, a)[0] < pos(&side_view, b)[0]);
        assert!(pos(&top, c)[1] < pos(&top, a)[1]);
        assert!(pos(&top, a)[1] < pos(&top, b)[1]);
        // Flat floors stay visible edge-on in both elevations, and stacked
        // top-down geometry is ordered by actual height, not insertion order.
        for (point, color) in [(a, FLOOR[1]), (b, FLOOR[0]), (c, FLOOR[1])] {
            for raster in [&front, &side_view, &top] {
                assert_eq!(sample(raster, point).0, color, "{point:?}");
            }
        }
        close(sample(&top, b).1, 0.75);
        assert_ne!(front.image.pixels, side_view.image.pixels);
        assert_ne!(front.image.pixels, top.image.pixels);
        assert_ne!(side_view.image.pixels, top.image.pixels);
        // Explicitly check the three near-depth conventions independent of
        // screen-axis matching and the fitting logic.
        assert_eq!(Front.axes([2., 3., 5.]), [2., -3., 5.]);
        assert_eq!(SideView.axes([2., 3., 5.]), [5., -3., -2.]);
        assert_eq!(Top.axes([2., 3., 5.]), [2., 5., 3.]);
        assert_eq!(
            [Front.next(), SideView.next(), Top.next()],
            [SideView, Top, Front]
        );
        assert_eq!(
            [Front.label(), SideView.label(), Top.label()],
            ["Front", "Side", "Top"]
        );
    }

    #[test]
    fn orthographic_real_runs_facets_steps_walls_and_door_openings() {
        // The isolated graded east-west run and the known four-way junction
        // occupy distinct regions. A plain step and door plus authored and
        // generated walls make Front/Top visibility independently observable.
        let edits = [
            Edit::SetExteriorWalls(true),
            tile(1, 0, 0, 0),
            tile(2, 1, 0, 30),
            tile(3, 2, 0, 60),
            Edit::SetSmoothUphill(NodeId(1), true),
            Edit::SetSmoothUphill(NodeId(2), true),
            tile(4, -4, 7, 0),
            tile(5, -4, 6, 30),
            tile(6, -3, 7, -10),
            tile(7, -4, 8, 60),
            tile(8, -5, 7, 20),
            Edit::PaintFinish(NodeId(4), Finish::Ramp),
            tile(11, 6, 0, 40),
            tile(12, 6, 1, 0),
            side(12, Side::South, BoundaryKind::Opening, 1),
            tile(13, 9, 0, 0),
            side(13, Side::South, BoundaryKind::Door, 2),
            side(13, Side::North, BoundaryKind::Wall, 3),
            tile(14, 11, 2, 0),
        ];
        let map = Dungeon::default().edited(&edits).unwrap().compile();
        assert_eq!(map.ramps().len(), 6);
        assert!(!map.smooth_runs().is_empty());
        assert_eq!(
            map.floor_facets()
                .iter()
                .filter(|f| f.floor == NodeId(4))
                .count(),
            8
        );
        assert!(!map.step_risers().is_empty());
        assert!(!map.generated_walls().is_empty());

        let top = rasterize(&map, OrthographicView::Top, SIZE).unwrap();
        // The smooth ramp is 1.5 m high over four meters between the end
        // centers at x=1 and x=5. Probe two actual pixel centers within it.
        for x in [1.5, 3.5] {
            let [world_x, _] = top_pixel_world(&top, x, 1.);
            let (color, depth) = sample(&top, [x, 0., 1.]);
            close(depth, (world_x - 1.) * 0.375);
            assert_eq!(color, if world_x < 2. { FLOOR[0] } else { FLOOR[1] });
        }
        // The NW facet of the four-way junction rises 0.375 m between the
        // center [-7, 0, 15] and the north midpoint / NW corner at z=14.
        let [_, world_z] = top_pixel_world(&top, -7.2, 14.45);
        let (color, depth) = sample(&top, [-7.2, 0., 14.45]);
        close(depth, (15. - world_z) * 0.375);
        assert_eq!(color, FLOOR[1]);

        let front = rasterize(&map, OrthographicView::Front, SIZE).unwrap();
        // Open south side of the lower step floor: no foreground wall hides
        // the real zero-thickness vertical face at z=2.
        let (color, depth) = sample(&front, [13., 0.5, 2.]);
        assert_eq!(color, RISER);
        close(depth, 2.);
        // Door at z=2: jamb, lintel and the true 1.2 m wide opening
        // below 2.2 m. The next visible surface through the hole is the
        // authored north wall at z=0.1, rather than a made-up solid door.
        for point in [[18.2, 1.2, 2.], [19.8, 1.2, 2.], [19., 2.6, 2.]] {
            let (color, depth) = sample(&front, point);
            assert_eq!(color, DOOR);
            close(depth, 2.1);
        }
        let (color, depth) = sample(&front, [19., 1.2, 0.]);
        assert_eq!(color, WALL);
        close(depth, 0.1);
        let (color, depth) = sample(&front, [23., 1.2, 6.]);
        assert_eq!(color, EXTERIOR);
        close(depth, 6.1);
        // The actual skewed generated crest over the isolated ramp is higher
        // at x=3.5 than x=1.5. This rejects drawing its entire bounding box.
        assert_eq!(sample(&front, [3.5, 3.7, 2.]).0, EXTERIOR);
        assert_eq!(sample(&front, [1.5, 3.7, 2.]).0, VOID);
        assert_eq!(sample(&front, [3.5, 4.1, 2.]).0, VOID);

        // Rotate the entire authored fixture 90° clockwise in world space:
        // (x,z) -> (-z,x), so an integer cell's lower X becomes -z-1.
        // Side's real near-depth is then the same as the original Front depth.
        let rotated = edits.map(|edit| match edit {
            Edit::Paint(id, cell) => Edit::Paint(
                id,
                Cell {
                    x: -cell.z - 1,
                    z: cell.x,
                    ..cell
                },
            ),
            Edit::SetBoundary(id, side, boundary) => Edit::SetBoundary(
                id,
                match side {
                    Side::North => Side::East,
                    Side::East => Side::South,
                    Side::South => Side::West,
                    Side::West => Side::North,
                },
                boundary,
            ),
            other => other,
        });
        let rotated = Dungeon::default().edited(&rotated).unwrap().compile();
        let side = rasterize(&rotated, OrthographicView::Side, SIZE).unwrap();
        // Same literal step, jamb, lintel, gap, generated wall, and sloped wall silhouette
        // from the east-facing Side, not a flat top-down floor or a box approximation.
        for (at, color, depth) in [
            ([13., 0.5, 2.], RISER, 2.),
            ([18.2, 1.2, 2.], DOOR, 2.1),
            ([19.8, 1.2, 2.], DOOR, 2.1),
            ([19., 2.6, 2.], DOOR, 2.1),
            ([19., 1.2, 0.], WALL, 0.1),
            ([23., 1.2, 6.], EXTERIOR, 6.1),
        ] {
            let [x, y, z] = at;
            let (actual, measured) = sample(&side, [-z, y, x]);
            assert_eq!(actual, color, "{at:?}");
            close(measured, depth);
        }
        assert_eq!(sample(&side, [-2., 3.7, 3.5]).0, EXTERIOR);
        assert_eq!(sample(&side, [-2., 3.7, 1.5]).0, VOID);
        assert_eq!(sample(&side, [-2., 4.1, 3.5]).0, VOID);
    }

    #[test]
    fn orthographic_open_ramp_side_rises_to_its_plane_not_its_enclosing_box() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, 0, 0, 0),
                tile(2, 1, 0, 30),
                tile(3, 2, 0, 60),
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetSmoothUphill(NodeId(2), true),
                tile(4, 0, 1, 0),
                tile(5, 1, 1, 0),
                tile(6, 2, 1, 0),
            ])
            .unwrap()
            .compile();
        assert_eq!(map.ramps().len(), 2);
        let front = rasterize(&map, OrthographicView::Front, SIZE).unwrap();
        for (x, height) in [(2.25, 0.46875), (3.5, 0.9375)] {
            let (color, depth) = sample(&front, [x, height - 0.1, 2.]);
            assert_eq!(color, RISER, "{x}");
            close(depth, 2.);
            assert_eq!(sample(&front, [x, height + 0.1, 2.]).0, VOID, "{x}");
        }
    }

    #[test]
    fn orthographic_near_faces_win_independent_of_scene_part_order() {
        // Authored walls are traversed before generated walls. Check both a
        // nearer authored wall and a nearer generated wall, never just the
        // case where the nearest face happens to be the last one drawn.
        for (north, east, expected) in [
            (Side::North, Side::East, EXTERIOR),
            (Side::South, Side::West, WALL),
        ] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::SetExteriorWalls(true),
                    tile(1, 0, 0, 0),
                    side(1, north, BoundaryKind::Wall, 1),
                    side(1, east, BoundaryKind::Wall, 2),
                ])
                .unwrap()
                .compile();
            let front = rasterize(&map, OrthographicView::Front, SIZE).unwrap();
            let side = rasterize(&map, OrthographicView::Side, SIZE).unwrap();
            for (raster, at, nearer) in [(&front, [1., 1.5, 1.], 2.1), (&side, [1., 1.5, 1.], 0.1)]
            {
                let (color, depth) = sample(raster, at);
                assert_eq!(color, expected);
                close(depth, nearer);
            }
        }
    }

    #[test]
    fn orthographic_sparse_subpixel_faces_remain_in_their_projected_pixels() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, 0, 0, -20),
                tile(2, 1000, 1000, 60),
                // Farther floor drawn after the nearer floor in the same subpixel footprint.
                tile(3, 0, 0, -40),
            ])
            .unwrap()
            .compile();
        for (size, regions) in [
            (SIZE, [[193, 194, 25, 26], [573, 574, 405, 406]]),
            ([32, 18], [[8, 8, 1, 1], [23, 23, 16, 16]]),
        ] {
            let top = rasterize(&map, OrthographicView::Top, size).unwrap();
            let mut seen = [false; 2];
            for (index, &color) in top.image.pixels.iter().enumerate() {
                if color == VOID {
                    continue;
                }
                let (x, y) = (index % size[0], index / size[0]);
                // These are calculated from the known 2002m extent, 6% margins,
                // and the two 2m floor squares, not from the projection helper.
                let region = regions
                    .iter()
                    .position(|&[x0, x1, y0, y1]| (x0..=x1).contains(&x) && (y0..=y1).contains(&y))
                    .expect("subpixel faces cannot paint outside their projected pixels");
                assert_eq!(color, FLOOR[0]);
                close(top.depth[index], [-0.5, 1.5][region]);
                seen[region] = true;
            }
            assert_eq!(
                seen,
                [true, true],
                "both sparse floors must remain visible at {size:?}"
            );
        }
    }

    #[test]
    fn orthographic_empty_invalid_and_extreme_bounds_remain_bounded() {
        use OrthographicView::{Front, Side as SideView, Top};
        let empty = Dungeon::default().compile();
        let far = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, i32::MIN + 1, i32::MAX - 1, -40),
                tile(2, i32::MAX - 1, i32::MIN + 1, 40),
            ])
            .unwrap()
            .compile();
        for view in [Front, SideView, Top] {
            assert!(render_orthographic(&empty, view, SIZE).is_none());
            for size in [[0, 24], [24, 0], [769, 1], [1, usize::MAX]] {
                assert!(render_orthographic(&far, view, size).is_none());
            }
            let image = render_orthographic(&far, view, [32, 18]).unwrap();
            assert_eq!(image.size, [32, 18]);
            assert_eq!(image.pixels.len(), 32 * 18);
            assert!(image.pixels.iter().any(|&p| p != VOID));
            assert!(Fit::new(view, SIZE, [0., 0.], [f64::NAN, 2.]).is_none());
            assert!(Fit::new(view, SIZE, [-f64::MAX, 0.], [f64::MAX, 2.]).is_none());
        }
    }
}
