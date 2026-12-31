//! Parallel views of the shared scene, plus read-only authored custom surfaces.
//! Nothing in this transient raster belongs to the authored map or the walker.
use super::{grade_walls, visit_scene, FloorColors, Material, Plane, Profile, VOID};
use crate::inspect::Target;
use bdrpg::dungeon::BoundaryKind;
use bdrpg::layout::{Layout, Surface, SurfaceId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{Block, CompiledMap};
use bevy_egui::egui::{Color32, ColorImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::preview) enum OrthographicView {
    Front,
    Side,
    Top,
    Isometric,
}

impl OrthographicView {
    pub(in crate::preview) fn next(self) -> Self {
        match self {
            Self::Front => Self::Side,
            Self::Side => Self::Top,
            Self::Top | Self::Isometric => Self::Front,
        }
    }

    pub(in crate::preview) fn label(self) -> &'static str {
        match self {
            Self::Front => "Front",
            Self::Side => "Side",
            Self::Top => "Top",
            Self::Isometric => "Isometric",
        }
    }

    // Right, down and depth towards the eye, respectively:
    // North-facing Front, East-facing Side, North-up Top; the Isometric
    // eye is above the southeast corner, looking toward the northwest.
    fn axes(self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Front => [x, -y, z],
            Self::Side => [z, -y, -x],
            Self::Top => [x, z, y],
            Self::Isometric => [
                (x - z) * std::f64::consts::FRAC_1_SQRT_2,
                (x + z - 2. * y) / 6_f64.sqrt(),
                (x + y + z) / 3_f64.sqrt(),
            ],
        }
    }
}

// Every authored length is at most 100 m and cell coordinates are i32.
// The entire ordinary geometry is therefore within about 216 billion metres
// of the origin. Leave room for navigation outside the map, but bound both
// camera and projected arithmetic even for imported extreme maps.
const MAX_CAMERA_METRES: f64 = 1e12;
const MIN_SPAN_METRES: f64 = 1e-6;

fn short_side(size: [usize; 2]) -> Option<f64> {
    size.into_iter()
        .all(|n| (1..=768).contains(&n))
        .then_some(size[0].min(size[1]) as f64)
}

/// The transient centre in the view's two metric axes, and the metres visible
/// along the shorter raster side. Neither depends on the raster resolution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::preview) struct OrthographicCamera {
    center: [f64; 2],
    span: f64,
    min_span: f64,
    max_span: f64,
}

impl OrthographicCamera {
    fn valid(self) -> bool {
        self.center
            .into_iter()
            .all(|n| (-MAX_CAMERA_METRES..=MAX_CAMERA_METRES).contains(&n))
            && (MIN_SPAN_METRES..=MAX_CAMERA_METRES).contains(&self.min_span)
            && (self.min_span..=MAX_CAMERA_METRES).contains(&self.max_span)
            && (self.min_span..=self.max_span).contains(&self.span)
    }

    fn pixels_per_meter(self, size: [usize; 2]) -> Option<f64> {
        self.valid().then_some(short_side(size)? / self.span)
    }

    /// Positive raster delta moves the scene with the pointer.
    pub(in crate::preview) fn pan(&mut self, size: [usize; 2], delta: [f64; 2]) -> bool {
        let Some(ppm) = self.pixels_per_meter(size) else {
            return false;
        };
        let center = std::array::from_fn(|a| self.center[a] - delta[a] / ppm);
        if !center.iter().all(|n| n.is_finite()) {
            return false;
        }
        let center = center.map(|n| n.clamp(-MAX_CAMERA_METRES, MAX_CAMERA_METRES));
        if center == self.center {
            return false;
        }
        self.center = center;
        true
    }

    /// Scale > 1 zooms in. At the limit, apply the *actual* change of span
    /// about the anchor; when no further change is allowed, keep the view.
    pub(in crate::preview) fn zoom_about(
        &mut self,
        size: [usize; 2],
        anchor: [f64; 2],
        factor: f64,
    ) -> bool {
        let Some(short) = short_side(size) else {
            return false;
        };
        if !self.valid()
            || !factor.is_finite()
            || factor <= 0.
            || !anchor
                .into_iter()
                .zip(size)
                .all(|(p, n)| (0.0..=n as f64).contains(&p))
        {
            return false;
        }
        let span = (self.span / factor).clamp(self.min_span, self.max_span);
        if span == self.span {
            return false;
        }
        let center = std::array::from_fn(|a| {
            self.center[a] + (anchor[a] - size[a] as f64 * 0.5) * (self.span - span) / short
        });
        let next = Self {
            center,
            span,
            ..*self
        };
        // Reject at the absolute centre limit rather than shifting the anchor.
        if !next.valid() {
            return false;
        }
        *self = next;
        true
    }
}

pub(in crate::preview) fn render_orthographic(
    map: &CompiledMap,
    layout: &Layout,
    view: OrthographicView,
    size: [usize; 2],
    camera: Option<OrthographicCamera>,
) -> Option<(ColorImage, OrthographicCamera)> {
    render_orthographic_highlighted(map, layout, view, size, camera, None)
}

pub(in crate::preview) fn render_orthographic_highlighted(
    map: &CompiledMap,
    layout: &Layout,
    view: OrthographicView,
    size: [usize; 2],
    camera: Option<OrthographicCamera>,
    highlighted: Option<SurfaceId>,
) -> Option<(ColorImage, OrthographicCamera)> {
    let raster = rasterize_camera_highlighted(map, layout, view, size, camera, highlighted)?;
    let camera = camera.or_else(|| raster.fit.fitted_camera(map.dimensions().cell_meters()))?;
    Some((raster.image, camera))
}

/// Fit the actual drawn parts belonging to one live authored object, not
/// an occupancy box or a coordinate lookup. The global Fit remains distinct.
pub(in crate::preview) fn frame_selected_camera(
    map: &CompiledMap,
    layout: &Layout,
    target: Target,
    view: OrthographicView,
    size: [usize; 2],
) -> Option<OrthographicCamera> {
    short_side(size)?;
    let dims = map.dimensions();
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    let mut valid = true;
    let mut include_part = |block: Block, profile| {
        if !block
            .min
            .into_iter()
            .zip(block.max)
            .all(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo <= hi)
        {
            valid = false;
            return;
        }
        // Unlike a box fit, the extrema of a sloping part in Isometric
        // must come from its actual faces (including mixed-sign corners).
        faces(block, profile, |points| {
            for world in points {
                let point = view.axes(world);
                if !world.into_iter().chain(point).all(f64::is_finite) {
                    valid = false;
                    continue;
                }
                for a in 0..2 {
                    min[a] = min[a].min(point[a]);
                    max[a] = max[a].max(point[a]);
                }
            }
        });
    };
    match target {
        Target::CustomSurface(id) => include_part(
            custom_rectangle(
                *layout.custom_surfaces().get(&id)?,
                layout.subdivisions(),
                dims,
            ),
            None,
        ),
        Target::Tile(id) => {
            let cell = map.floors().get(&id)?;
            // A shared smooth run has no per-floor drawn part. Do not
            // manufacture a slab or attribute the entire run to this ID.
            if map.graded_floor_flats(id).is_some() {
                return None;
            }
            // Match visit_scene's ungraded floor slab exactly.
            let edge = |n: f64| n * f64::from(dims.cell_mm) / 1000.;
            let (x, y, z) = (
                f64::from(cell.x),
                dims.height(cell.level),
                f64::from(cell.z),
            );
            include_part(
                Block {
                    min: [edge(x), y, edge(z)],
                    max: [edge(x + 1.), y, edge(z + 1.)],
                },
                None,
            );
        }
        Target::Boundary(edge, id) => {
            // Never retarget a stale edge or ID to another authored wall,
            // and never substitute a generated wall for an opening.
            let plan = map
                .boundaries()
                .iter()
                .find(|plan| plan.edge == edge && plan.boundary.id == id)?;
            if !matches!(plan.boundary.kind, BoundaryKind::Wall | BoundaryKind::Door)
                || plan.blocks.is_empty()
            {
                return None;
            }
            let slopes = grade_walls::slopes(map, [0.; 3], f64::INFINITY);
            grade_walls::draw(map, &slopes, edge, &plan.blocks, include_part);
        }
        Target::Start(_) | Target::Link(_) => return None,
    }
    if !valid {
        return None;
    }
    Fit::new(view, size, min, max)?.fitted_camera(dims.cell_meters())
}

// Match the authored-obstruction conversion in Dungeon::compile: exact for
// coordinates on the half-mm lattice (including ordinary cell edges), and
// the same millimeter scale otherwise. No collision or layout changes.
fn custom_rectangle(surface: Surface, subdivisions: u16, dims: Dimensions) -> Block {
    let density = i128::from(subdivisions);
    let twice_cell_mm = 2 * i128::from(dims.cell_mm);
    let scale = f64::from(dims.cell_mm) / f64::from(subdivisions);
    let axis = |index: i64| {
        let twice_mm = i128::from(index) * twice_cell_mm;
        let mm = if twice_mm % density == 0 {
            (twice_mm / density) as f64 / 2.
        } else {
            index as f64 * scale
        };
        mm / 1000.
    };
    let [x0, z0] = surface.min.map(axis);
    let [x1, z1] = surface.max.map(axis);
    let y = dims.height(surface.level);
    Block {
        min: [x0, y, z0],
        max: [x1, y, z1],
    }
}

// Same authored-purple palette as the Diagnostics overlay.
const CUSTOM_SURFACE: Color32 = Color32::from_rgb(193, 161, 255);
// Same amber as Map View's inspected-side accent, distinct from the ordinary
// purple surface and door material.
const HIGHLIGHTED_SURFACE: Color32 = Color32::from_rgb(250, 222, 120);

#[cfg(test)]
fn rasterize(map: &CompiledMap, view: OrthographicView, size: [usize; 2]) -> Option<Raster> {
    rasterize_camera(map, &Layout::default(), view, size, None)
}

#[cfg(test)]
fn rasterize_camera(
    map: &CompiledMap,
    layout: &Layout,
    view: OrthographicView,
    size: [usize; 2],
    camera: Option<OrthographicCamera>,
) -> Option<Raster> {
    rasterize_camera_highlighted(map, layout, view, size, camera, None)
}

fn rasterize_camera_highlighted(
    map: &CompiledMap,
    layout: &Layout,
    view: OrthographicView,
    size: [usize; 2],
    camera: Option<OrthographicCamera>,
    highlighted: Option<SurfaceId>,
) -> Option<Raster> {
    // The dock has a capped texture budget. Never allocate an arbitrary image
    // or loop over its pixels until the request and scene bounds are checked.
    short_side(size)?;
    let mut parts = Vec::new();
    let mut min = [f64::INFINITY; 2];
    let mut max = [f64::NEG_INFINITY; 2];
    let mut valid = true;
    let mut include_part = |block: Block, material, profile| {
        // Each part's box is the tight axis-aligned enclosure of its actual
        // geometry, not an occupancy box extra to the compiled scene.
        valid &= block
            .min
            .into_iter()
            .zip(block.max)
            .all(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo <= hi);
        let mut include = |point| {
            let screen = view.axes(point);
            for a in 0..2 {
                min[a] = min[a].min(screen[a]);
                max[a] = max[a].max(screen[a]);
            }
        };
        if view == OrthographicView::Isometric {
            // An oblique projection mixes signed world axes. The extrema can
            // lie at mixed corners, not at min/max of the 3D box. Enclose all
            // actual faces conservatively, including sloped parts, but draw
            // only the existing real faces below (never the fit box).
            for x in [block.min[0], block.max[0]] {
                for y in [block.min[1], block.max[1]] {
                    for z in [block.min[2], block.max[2]] {
                        include([x, y, z]);
                    }
                }
            }
        } else {
            // The signed cardinal permutations need only the two opposite
            // corners. Preserve their established fitting path exactly.
            for point in [block.min, block.max] {
                include(point);
            }
        }
        parts.push((block, material, profile));
    };
    visit_scene(map, [0.; 3], f64::INFINITY, &mut include_part);
    // The first-person visitor deliberately remains ordinary-only. Include
    // independent authored rectangles for Geometry, not walkable floor IDs.
    for (&id, &surface) in layout.custom_surfaces() {
        // Only the actual identified authored part changes its pigment.
        // The ordinary depth test, clipping and equal-depth order decide
        // whether that pigment is visible, just as for every other part.
        let color = if highlighted == Some(id) {
            HIGHLIGHTED_SURFACE
        } else {
            CUSTOM_SURFACE
        };
        include_part(
            custom_rectangle(surface, layout.subdivisions(), map.dimensions()),
            Material::Other(color),
            None,
        );
    }
    if parts.is_empty() || !valid {
        return None;
    }
    let fit = match camera {
        Some(camera) => Fit {
            view,
            size,
            min: camera.center,
            extent: [0.; 2],
            pixels_per_meter: camera.pixels_per_meter(size)?,
        },
        None => Fit::new(view, size, min, max)?,
    };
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
                if points.iter().all(|point| point.finite()) {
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
        let pixels_per_meter = (0.88 * size[0] as f64 / extent[0])
            .min(0.88 * size[1] as f64 / extent[1])
            // Imported custom rectangles may be smaller than the camera's
            // absolute span limit. Fit at that limit instead of offering an
            // unusable camera or manufacturing physical thickness.
            .min(short_side(size)? / MIN_SPAN_METRES);
        (pixels_per_meter.is_finite() && pixels_per_meter > 0.).then_some(Self {
            view,
            size,
            min,
            extent,
            pixels_per_meter,
        })
    }

    fn fitted_camera(self, cell_metres: f64) -> Option<OrthographicCamera> {
        let span = (short_side(self.size)? / self.pixels_per_meter).max(MIN_SPAN_METRES);
        // At least 16x zoom in from the initial fit. For very large/sparse maps
        // continue down to a quarter-cell view so details remain reachable.
        // Limit zoom out to 16x the initial fit, capped at the absolute bound.
        let camera = OrthographicCamera {
            center: std::array::from_fn(|a| self.min[a] + self.extent[a] * 0.5),
            span,
            min_span: (span / 16.).min(cell_metres * 0.25).max(MIN_SPAN_METRES),
            max_span: (span * 16.).min(MAX_CAMERA_METRES),
        };
        camera.valid().then_some(camera)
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
    fn finite(self) -> bool {
        self.xy.into_iter().all(|n| n.is_finite())
            && self.depth.is_finite()
            && self.along.is_finite()
    }

    fn on_screen(self, size: [usize; 2]) -> bool {
        self.xy
            .into_iter()
            .zip(size)
            .all(|(p, n)| (0.0..n as f64).contains(&p))
    }

    fn interpolate(self, b: Self, c: Self, u: f64, v: f64) -> (f64, f64) {
        let mix = |a, b, c| a + ((b - a) * u + (c - a) * v);
        (
            mix(self.depth, b.depth, c.depth),
            mix(self.along, b.along, c.along),
        )
    }

    fn lerp(self, b: Self, t: f64) -> Self {
        let (depth, along) = self.interpolate(b, b, t, 0.);
        Self {
            xy: std::array::from_fn(|a| self.xy[a] + (b.xy[a] - self.xy[a]) * t),
            depth,
            along,
        }
    }
}

fn subtract(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

// Clip actual triangles against the four viewport half-planes. Interpolate
// the real depth and along-ramp metric coordinate at each new vertex. A
// triangle intersected by four lines can have at most seven vertices.
fn clipped_polygon(points: [Vertex; 3], size: [usize; 2]) -> Vec<Vertex> {
    let mut polygon = Vec::from(points);
    let mut next = Vec::with_capacity(7);
    for (axis, bound, lower) in [
        (0, 0., true),
        (0, size[0] as f64, false),
        (1, 0., true),
        (1, size[1] as f64, false),
    ] {
        let Some(mut a) = polygon.last().copied() else {
            break;
        };
        let inside = |p: Vertex| {
            if lower {
                p.xy[axis] >= bound
            } else {
                p.xy[axis] <= bound
            }
        };
        next.clear();
        for &b in &polygon {
            if inside(a) != inside(b) && a.xy[axis] != bound && b.xy[axis] != bound {
                let t = (bound - a.xy[axis]) / (b.xy[axis] - a.xy[axis]);
                let mut p = a.lerp(b, t.clamp(0., 1.));
                // Assign the clipped coordinate exactly to the clip plane.
                p.xy[axis] = bound;
                next.push(p);
            }
            if inside(b) {
                next.push(b);
            }
            a = b;
        }
        std::mem::swap(&mut polygon, &mut next);
    }
    polygon
}

// Intersect a real projected edge with the viewport slabs. Retain the original
// interpolation interval as well as the exact clip planes: attributes must
// belong to the real edge, and a rounded inboard end must not shift an entire
// row of pixel samples by one.
#[derive(Clone, Copy)]
struct ClipEnd {
    t: f64,
    planes: [Option<f64>; 2],
}

impl ClipEnd {
    fn position(self, a: Vertex, b: Vertex, size: [usize; 2]) -> [f64; 2] {
        let point = if self.t == 0. {
            a.xy
        } else if self.t == 1. {
            b.xy
        } else {
            a.lerp(b, self.t).xy
        };
        // Clamp roundoff only once a genuine intersection was established.
        // Never pull wholly offscreen geometry onto the raster border.
        std::array::from_fn(|axis| {
            self.planes[axis].unwrap_or_else(|| point[axis].clamp(0., size[axis] as f64))
        })
    }
}

fn clipped_interval(a: [f64; 2], b: [f64; 2], size: [usize; 2]) -> Option<[ClipEnd; 2]> {
    let delta = subtract(b, a);
    let mut lo = ClipEnd {
        t: 0.,
        planes: [None; 2],
    };
    let mut hi = ClipEnd {
        t: 1.,
        planes: [None; 2],
    };
    for axis in 0..2 {
        let limit = size[axis] as f64;
        if delta[axis] == 0. {
            if !(0.0..limit).contains(&a[axis]) {
                return None;
            }
            continue;
        }
        let (enter, leave) = if delta[axis] > 0. {
            (0., limit)
        } else {
            (limit, 0.)
        };
        let enter_t = (enter - a[axis]) / delta[axis];
        let leave_t = (leave - a[axis]) / delta[axis];
        if enter_t > lo.t {
            lo = ClipEnd {
                t: enter_t,
                planes: [None; 2],
            };
        }
        if enter_t == lo.t {
            lo.planes[axis] = Some(enter);
        }
        if leave_t < hi.t {
            hi = ClipEnd {
                t: leave_t,
                planes: [None; 2],
            };
        }
        if leave_t == hi.t {
            hi.planes[axis] = Some(leave);
        }
        if lo.t > hi.t {
            return None;
        }
    }
    if lo.t == hi.t {
        // A single tangent corner belongs to both entering/leaving planes.
        for axis in 0..2 {
            lo.planes[axis] = lo.planes[axis].or(hi.planes[axis]);
        }
        hi = lo;
    }
    Some([lo, hi])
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

    fn triangle(&mut self, points @ [a, b, c]: [Vertex; 3], paint: Paint) {
        let size = self.image.size;
        // Reject entirely outside faces without clipping or scanning pixels.
        if (0..2).any(|axis| {
            let [a, b, c] = [a.xy[axis], b.xy[axis], c.xy[axis]];
            a.max(b).max(c) < 0. || a.min(b).min(c) >= size[axis] as f64
        }) {
            return;
        }
        let area = cross(subtract(b.xy, a.xy), subtract(c.xy, a.xy));
        let covered = if area.abs() <= 1e-9 {
            false
        } else if points.iter().all(|&p| p.on_screen(size)) {
            // Exact fitted/interior path, without manufacturing clipped vertices.
            self.fill_triangle(points, paint)
        } else {
            let polygon = clipped_polygon(points, size);
            let mut covered = false;
            for i in 1..polygon.len().saturating_sub(1) {
                covered |= self.fill_triangle([polygon[0], polygon[i], polygon[i + 1]], paint);
            }
            covered
        };
        // An end-on or subpixel face still represents its true projected edges,
        // not the artificial clip-plane edges or fan diagonals. This depends on
        // sample coverage, not z-test success: occluded faces stay occluded.
        if !covered {
            self.edges(points, paint);
        }
    }

    fn fill_triangle(&mut self, [a, b, c]: [Vertex; 3], paint: Paint) -> bool {
        let ab = subtract(b.xy, a.xy);
        let ac = subtract(c.xy, a.xy);
        let area = cross(ab, ac);
        if !area.is_finite() || area.abs() <= 1e-9 {
            return false;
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
        covered
    }

    fn edges(&mut self, [a, b, c]: [Vertex; 3], paint: Paint) {
        for (p, q) in [(a, b), (b, c), (c, a)] {
            self.line(p, q, paint);
        }
    }

    fn line(&mut self, a: Vertex, b: Vertex, paint: Paint) {
        let size = self.image.size;
        let (lo, hi, start, end) = if a.on_screen(size) && b.on_screen(size) {
            (0., 1., a.xy, b.xy)
        } else {
            let Some([lo, hi]) = clipped_interval(a.xy, b.xy, size) else {
                return;
            };
            (lo.t, hi.t, lo.position(a, b, size), hi.position(a, b, size))
        };
        let delta = subtract(end, start);
        let steps = delta[0].abs().max(delta[1].abs()).ceil() as usize;
        for i in 0..=steps.max(1) {
            let u = i as f64 / steps.max(1) as f64;
            let t = lo + (hi - lo) * u;
            let point: [f64; 2] = std::array::from_fn(|axis| start[axis] + delta[axis] * u);
            // The right/bottom edges are half-open. Check before casting
            // negative or nonfinite floats to usize (which would paint pixel 0).
            if point
                .into_iter()
                .zip(size)
                .all(|(p, n)| (0.0..n as f64).contains(&p))
            {
                self.pixel(point.map(|p| p as usize), a.interpolate(b, b, t, 0.), paint);
            }
        }
    }
}

#[cfg(test)]
mod highlight_tests;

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

    fn custom(id: u64, min: [i64; 2], max: [i64; 2], ticks: i32) -> Edit {
        use bdrpg::layout::{LayoutEdit, SurfaceId};
        Edit::Layout(LayoutEdit::AddSurface(
            SurfaceId(id),
            Surface {
                min,
                max,
                level: Elevation::from_tenths(ticks).unwrap(),
            },
        ))
    }

    #[test]
    fn custom_only_geometry_projects_exact_rectangle_in_all_four_views() {
        use bdrpg::layout::LayoutEdit;
        use OrthographicView::{Front, Isometric, Side as SideView, Top};
        let dims = Dimensions {
            cell_mm: 3001,
            elevation_mm: 333,
            ..Dimensions::default()
        };
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dims),
                Edit::Layout(LayoutEdit::SetSubdivisions(6)),
                custom(1, [-6, -2], [2, 7], 37),
            ])
            .unwrap();
        let map = dungeon.compile();
        assert!(map.floors().is_empty());
        // Literal authored metric rectangle: the west edge is precisely a
        // cardinal-cell edge even with subdivisions not dividing millimeters.
        let x0 = -3001. / 1000.;
        let x1 = 6002. / 6000.;
        let z0 = -6002. / 6000.;
        let z1 = 21007. / 6000.;
        let y = 12321. / 10000.;
        let surface = *dungeon.layout().custom_surfaces().values().next().unwrap();
        let block = custom_rectangle(surface, 6, dims);
        assert_eq!(block.min[0], x0);
        for (actual, expected) in block.min.into_iter().zip([x0, y, z0]) {
            close(actual, expected);
        }
        for (actual, expected) in block.max.into_iter().zip([x1, y, z1]) {
            close(actual, expected);
        }
        // Odd dimensions place the fit center at the exact center of a real
        // pixel, so use independently calculated projected corners and depth.
        let size = [241, 161];
        let center = [(x0 + x1) * 0.5, y, (z0 + z1) * 0.5];
        let expected = [
            (Front, [x0, -y], [x1 - x0, 0.], z1),
            (SideView, [z0, -y], [z1 - z0, 0.], -x0),
            (Top, [x0, z0], [x1 - x0, z1 - z0], y),
            (
                Isometric,
                [(x0 - z1) / 2_f64.sqrt(), (x0 + z0 - 2. * y) / 6_f64.sqrt()],
                [
                    (x1 - x0 + z1 - z0) / 2_f64.sqrt(),
                    (x1 - x0 + z1 - z0) / 6_f64.sqrt(),
                ],
                (center[0] + y + center[2]) / 3_f64.sqrt(),
            ),
        ];
        for (view, min, extent, near) in expected {
            let raster = rasterize_camera(&map, dungeon.layout(), view, size, None).unwrap();
            for axis in 0..2 {
                close(raster.fit.min[axis], min[axis]);
                close(raster.fit.extent[axis], extent[axis]);
            }
            assert_eq!(raster.image[(size[0] / 2, size[1] / 2)], CUSTOM_SURFACE);
            close(raster.depth[size[1] / 2 * size[0] + size[0] / 2], near);
            assert_eq!(raster.image[(0, 0)], VOID);
            assert!(raster
                .image
                .pixels
                .iter()
                .all(|&p| p == CUSTOM_SURFACE || p == VOID));
            let (_, camera) =
                render_orthographic(&map, dungeon.layout(), view, size, None).unwrap();
            assert!(camera.valid());
        }
    }

    #[test]
    fn custom_and_ordinary_surfaces_keep_real_near_depth_and_ordinary_edges() {
        let view = OrthographicView::Top;
        // A lower rectangle extends west of an ordinary floor, while a
        // smaller upper rectangle occludes only part of that floor. Repeat
        // both custom draw orders: no ID ordering may substitute for depth.
        for [first, second] in [
            [
                custom(1, [-2, 0], [4, 4], -10),
                custom(2, [1, 1], [3, 3], 40),
            ],
            [
                custom(1, [1, 1], [3, 3], 40),
                custom(2, [-2, 0], [4, 4], -10),
            ],
        ] {
            let dungeon = Dungeon::default()
                .edited(&[
                    Edit::SetExteriorWalls(false),
                    tile(1, 0, 0, 0),
                    first,
                    second,
                ])
                .unwrap();
            let map = dungeon.compile();
            let raster = rasterize_camera(&map, dungeon.layout(), view, SIZE, None).unwrap();
            for (point, expected, depth) in [
                ([-0.5, 0., 1.], CUSTOM_SURFACE, -0.25),
                ([0.25, 0., 1.], FLOOR[0], 0.),
                ([1., 0., 1.], CUSTOM_SURFACE, 1.),
            ] {
                let (color, actual_depth) = sample(&raster, point);
                assert_eq!(color, expected);
                close(actual_depth, depth);
            }
        }
        // The same geometry can coincide in the oblique projection: translating
        // by (+2,+2,+2)m places the upper custom square nearer the eye without
        // changing the outline of the actual ordinary floor below it.
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, 0, 0, 0),
                custom(1, [4, 4], [8, 8], 80),
            ])
            .unwrap();
        let map = dungeon.compile();
        let size = [81, 61];
        let view = OrthographicView::Isometric;
        let (_, fitted) = render_orthographic(&map, dungeon.layout(), view, size, None).unwrap();
        let [u, v, near] = isometric_literal([3., 2., 3.]);
        let raster = rasterize_camera(
            &map,
            dungeon.layout(),
            view,
            size,
            Some(OrthographicCamera {
                center: [u, v],
                span: 0.5,
                ..fitted
            }),
        )
        .unwrap();
        assert!(raster.image.pixels.iter().all(|&p| p == CUSTOM_SURFACE));
        close(raster.depth[size[1] / 2 * size[0] + size[0] / 2], near);
    }

    #[test]
    fn smallest_extreme_custom_rectangles_fit_without_physical_thickness() {
        use bdrpg::layout::LayoutEdit;
        let dims = Dimensions {
            cell_mm: 2,
            door_width_mm: 1,
            wall_thickness_mm: 1,
            body_width_mm: 1,
            ..Dimensions::default()
        };
        let density = 65534;
        let far = i64::from(i32::MAX) * i64::from(density);
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dims),
                Edit::Layout(LayoutEdit::SetSubdivisions(density)),
                custom(1, [far, -far], [far + 1, -far + 1], -10),
            ])
            .unwrap();
        let map = dungeon.compile();
        let surface = *dungeon.layout().custom_surfaces().values().next().unwrap();
        let block = custom_rectangle(surface, density, dims);
        assert_eq!(block.min[1], block.max[1]);
        assert!(block.max[0] > block.min[0]);
        assert!(block.max[2] > block.min[2]);
        for view in [
            OrthographicView::Front,
            OrthographicView::Side,
            OrthographicView::Top,
            OrthographicView::Isometric,
        ] {
            for size in [[81, 61], [80, 60], [31, 91]] {
                let (image, camera) =
                    render_orthographic(&map, dungeon.layout(), view, size, None).unwrap();
                assert!(camera.valid());
                close(camera.span, MIN_SPAN_METRES);
                let count = image
                    .pixels
                    .iter()
                    .filter(|&&p| p == CUSTOM_SURFACE)
                    .count();
                assert!((1..30).contains(&count), "{view:?}: {count}");
            }
        }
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

    // Independent literal isometric projection for the test's geometry and
    // pixel-centre oracles, rather than asking the renderer where to sample.
    fn isometric_literal([x, y, z]: [f64; 3]) -> [f64; 3] {
        let s = 2_f64.sqrt();
        let t = 6_f64.sqrt();
        let n = 3_f64.sqrt();
        [
            x / s - z / s,
            x / t - 2. * y / t + z / t,
            x / n + y / n + z / n,
        ]
    }

    #[test]
    fn isometric_axes_and_fit_include_mixed_signed_corners() {
        let view = OrthographicView::Isometric;
        // Literal southeast/above viewpoint: E goes down-right, S goes
        // down-left, up goes straight up, all three equally foreshortened.
        let a = 0.5_f64.sqrt();
        let b = (1. / 6_f64).sqrt();
        let c = (1. / 3_f64).sqrt();
        let basis = [
            (view.axes([1., 0., 0.]), [a, b, c]),
            (view.axes([0., 1., 0.]), [0., -2. * b, c]),
            (view.axes([0., 0., 1.]), [-a, b, c]),
        ];
        for (actual, expected) in basis {
            for (got, want) in actual.into_iter().zip(expected) {
                close(got, want);
            }
            close(actual[0].hypot(actual[1]), (2. / 3_f64).sqrt());
            close(actual.iter().map(|n| n * n).sum(), 1.);
        }
        assert_eq!(view.next(), OrthographicView::Front);
        assert_eq!(view.label(), "Isometric");

        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, -2, -1, -20),
                tile(2, 0, 2, 30),
                tile(3, 4, -3, 60),
            ])
            .unwrap()
            .compile();
        let raster = rasterize(&map, view, SIZE).unwrap();
        // The literal boxes are [-4,-.5,-2]..[-2,-.5,0],
        // [0,.75,4]..[2,.75,6], [8,1.5,-6]..[10,1.5,-4].
        // In the oblique right axis, the farthest left and right corners
        // are (x,z)=(0,6) and (10,-6), *neither* a min or max 3D corner.
        let min = [-6. * a, -5. * b];
        let extent = [22. * a, 11.5 * b];
        for axis in 0..2 {
            close(raster.fit.min[axis], min[axis]);
            close(raster.fit.extent[axis], extent[axis]);
        }
        let ppm = (0.88 * SIZE[0] as f64 / extent[0]).min(0.88 * SIZE[1] as f64 / extent[1]);
        close(raster.fit.pixels_per_meter, ppm);
        // Each literal tile has visible interior, and every visible pixel
        // remains inside the usual 6% margins (with rounding allowance).
        for (point, color) in [
            ([-3., -0.5, -1.], FLOOR[1]),
            ([1., 0.75, 5.], FLOOR[0]),
            ([9., 1.5, -5.], FLOOR[1]),
        ] {
            let projected = isometric_literal(point);
            let [x, y] = std::array::from_fn(|axis| {
                (SIZE[axis] as f64 * 0.5 + (projected[axis] - min[axis] - extent[axis] * 0.5) * ppm)
                    .floor() as usize
            });
            assert_eq!(raster.image[(x, y)], color, "{point:?}");
            let v = min[1] + extent[1] * 0.5 + (y as f64 + 0.5 - SIZE[1] as f64 * 0.5) / ppm;
            // On y=height, x+z=sqrt(6)*v+2*height.
            close(
                raster.depth[y * SIZE[0] + x],
                2_f64.sqrt() * v + 3_f64.sqrt() * point[1],
            );
        }
        for (i, &color) in raster.image.pixels.iter().enumerate() {
            if color != VOID {
                let (x, y) = (i % SIZE[0], i / SIZE[0]);
                assert!(x > 44 && x < 724, "horizontal margin: {x}");
                assert!(y > 24 && y < 408, "vertical margin: {y}");
            }
        }
    }

    #[test]
    fn isometric_coincident_projection_clips_and_keeps_near_depth_in_both_orders() {
        let view = OrthographicView::Isometric;
        let size = [81, 61];
        // Translating a floor by (+2,+2,+2)m is along the eye direction:
        // its silhouette is identical, but it must fully occlude the far
        // floor. Assign IDs in both depth orders to check either draw order.
        for [first, second] in [
            [tile(1, 0, 0, 0), tile(2, 1, 1, 80)],
            [tile(1, 1, 1, 80), tile(2, 0, 0, 0)],
        ] {
            let map = Dungeon::default()
                .edited(&[Edit::SetExteriorWalls(false), first, second])
                .unwrap()
                .compile();
            let (_, fitted) =
                render_orthographic(&map, &Layout::default(), view, size, None).unwrap();
            let [u, v, _] = isometric_literal([3., 2., 3.]);
            // At this manual zoom the whole viewport lies inside the diamond
            // of each projected floor, despite every quad vertex being outside.
            let span = 0.5;
            let raster = rasterize_camera(
                &map,
                &Layout::default(),
                view,
                size,
                Some(OrthographicCamera {
                    center: [u, v],
                    span,
                    ..fitted
                }),
            )
            .unwrap();
            for y in 0..size[1] {
                let at_v = v + (y as f64 + 0.5 - size[1] as f64 * 0.5) * span / size[1] as f64;
                let near = 2_f64.sqrt() * at_v + 2. * 3_f64.sqrt();
                for x in 0..size[0] {
                    assert_eq!(raster.image[(x, y)], FLOOR[0]);
                    close(raster.depth[y * size[0] + x], near);
                }
            }
        }
    }

    #[test]
    fn isometric_manual_clipping_keeps_real_ramp_step_door_gap_and_wall() {
        let view = OrthographicView::Isometric;
        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, 0, 0, 0),
                tile(2, 1, 0, 30),
                tile(3, 2, 0, 60),
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetSmoothUphill(NodeId(2), true),
                tile(11, 6, 0, 40),
                tile(12, 6, 1, 0),
                tile(13, 9, 0, 0),
                side(13, Side::South, BoundaryKind::Door, 2),
                tile(14, 11, 2, 0),
                side(14, Side::South, BoundaryKind::Wall, 3),
            ])
            .unwrap()
            .compile();
        assert_eq!(map.ramps().len(), 2);
        assert!(!map.step_risers().is_empty());
        // Odd raster dimensions put the literal projected world point at the
        // exact centre of a real pixel, independent of screen rounding.
        let size = [81, 61];
        let (_, fitted) = render_orthographic(&map, &Layout::default(), view, size, None).unwrap();
        let span = 0.5;
        let manual = |world| {
            let [u, v, _] = isometric_literal(world);
            rasterize_camera(
                &map,
                &Layout::default(),
                view,
                size,
                Some(OrthographicCamera {
                    center: [u, v],
                    span,
                    ..fitted
                }),
            )
            .unwrap()
        };
        // True ramp y=.375*(x-1), extending x=1..5 and z=0..2. At
        // this zoom every pixel is inside the ramp, and all four projected
        // external vertices are outside. Solve the actual ramp intersection
        // from each pixel centre, including checker transitions after clip.
        let ramp_center = [3.5, 0.9375, 1.];
        let ramp = manual(ramp_center);
        let [u, v, _] = isometric_literal(ramp_center);
        let mut checker_seen = [false; 2];
        for y in 0..size[1] {
            for x in 0..size[0] {
                let u = u + (x as f64 + 0.5 - size[0] as f64 * 0.5) * span / size[1] as f64;
                let v = v + (y as f64 + 0.5 - size[1] as f64 * 0.5) * span / size[1] as f64;
                let wx = (6_f64.sqrt() * v + 2_f64.sqrt() * u - 0.75) / 1.25;
                let wz = wx - 2_f64.sqrt() * u;
                let wy = (wx - 1.) * 0.375;
                assert!((1. ..5.).contains(&wx) && (0. ..2.).contains(&wz));
                close(ramp.depth[y * size[0] + x], (wx + wy + wz) / 3_f64.sqrt());
                // Avoid choosing a side at the mathematically shared checker
                // seam, but demand color/depth everywhere else on both cells.
                let tile = wx / 2.;
                if (tile - tile.round()).abs() > 1e-8 {
                    let checker = tile.floor() as usize % 2;
                    assert_eq!(ramp.image[(x, y)], FLOOR[checker]);
                    checker_seen[checker] = true;
                }
            }
        }
        assert_eq!(checker_seen, [true, true]);
        // South-facing step at z=2 (not a solid floor), the real door
        // jamb/lintel at z=2.1, and the floor seen *through* its opening.
        // The floor point [18.65,0,1.45] has a ray through the opening at
        // [19.3,.65,2.1], not through its jamb or opaque lintel. A separate
        // authored south wall at z=6.1 retains its real front depth.
        for (point, paint) in [
            ([13., 0.5, 2.], RISER),
            ([19.8, 1.1, 2.1], DOOR),
            ([19., 2.6, 2.1], DOOR),
            ([18.65, 0., 1.45], FLOOR[1]),
            ([23., 1.2, 6.1], WALL),
        ] {
            let raster = manual(point);
            let pixel = [size[0] / 2, size[1] / 2];
            assert_eq!(raster.image[(pixel[0], pixel[1])], paint, "{point:?}");
            close(
                raster.depth[pixel[1] * size[0] + pixel[0]],
                point.into_iter().sum::<f64>() / 3_f64.sqrt(),
            );
        }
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
    fn a_door_on_a_step_opens_as_high_in_geometry_as_in_the_compiled_map() {
        // The door is on the lower tile, and seen from it. At 0.2 its opening is 2.7 m high
        // and the bar 0.3 m. At 0.32 the opening reaches the top of the frame.
        for (ticks, bar) in [(20, DOOR), (32, VOID)] {
            let map = Dungeon::default()
                .edited(&[
                    Edit::SetExteriorWalls(false),
                    tile(1, 0, 0, 0),
                    tile(2, 0, -1, ticks),
                    side(1, Side::North, BoundaryKind::Door, 1),
                ])
                .unwrap()
                .compile();
            let front = rasterize(&map, OrthographicView::Front, SIZE).unwrap();
            for (x, y, color) in [
                (1., 2.6, VOID),
                (1., 2.85, bar),
                (0.2, 2.9, DOOR),
                (1.8, 2.9, DOOR),
            ] {
                assert_eq!(sample(&front, [x, y, 0.1]).0, color, "{ticks}: {x}, {y}");
            }
        }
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
            assert!(render_orthographic(&empty, &Layout::default(), view, SIZE, None).is_none());
            for size in [[0, 24], [24, 0], [769, 1], [1, usize::MAX]] {
                assert!(render_orthographic(&far, &Layout::default(), view, size, None).is_none());
            }
            let (image, _) =
                render_orthographic(&far, &Layout::default(), view, [32, 18], None).unwrap();
            assert_eq!(image.size, [32, 18]);
            assert_eq!(image.pixels.len(), 32 * 18);
            assert!(image.pixels.iter().any(|&p| p != VOID));
            assert!(Fit::new(view, SIZE, [0., 0.], [f64::NAN, 2.]).is_none());
            assert!(Fit::new(view, SIZE, [-f64::MAX, 0.], [f64::MAX, 2.]).is_none());
        }
    }

    #[test]
    fn orthographic_pan_zoom_anchor_and_fit_use_metric_coordinates_in_all_views() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, -3, 1, -10),
                tile(2, 2, -2, 40),
            ])
            .unwrap()
            .compile();
        use OrthographicView::{Front, Isometric, Side, Top};
        for view in [Front, Side, Top, Isometric] {
            for size in [[768, 432], [205, 310]] {
                let (fitted, original) =
                    render_orthographic(&map, &Layout::default(), view, size, None).unwrap();
                for (anchor, factor) in [
                    ([size[0] as f64 * 0.2, size[1] as f64 * 0.75], 2.),
                    ([size[0] as f64 * 0.7, size[1] as f64 * 0.3], 0.5),
                    ([size[0] as f64 * 0.5, size[1] as f64 * 0.5], 1.5),
                ] {
                    let mut camera = original;
                    // Recover the world point from the known metric projection,
                    // independently of pan/zoom and the manual render path.
                    let fit = rasterize(&map, view, size).unwrap().fit;
                    let [u, v] = std::array::from_fn(|a| {
                        (anchor[a] - size[a] as f64 * 0.5) / fit.pixels_per_meter
                            + fit.min[a]
                            + fit.extent[a] * 0.5
                    });
                    let world = match view {
                        Front => [u, -v, 0.],
                        Side => [0., -v, u],
                        Top => [u, 0., v],
                        Isometric => [
                            u / 2_f64.sqrt() + v / 6_f64.sqrt(),
                            -2. * v / 6_f64.sqrt(),
                            -u / 2_f64.sqrt() + v / 6_f64.sqrt(),
                        ],
                    };
                    assert!(camera.zoom_about(size, anchor, factor));
                    close(camera.span, original.span / factor);
                    let after_zoom =
                        rasterize_camera(&map, &Layout::default(), view, size, Some(camera))
                            .unwrap();
                    let actual = after_zoom.fit.point(world, Paint::Solid(VOID)).xy;
                    close(actual[0], anchor[0]);
                    close(actual[1], anchor[1]);
                    assert!(camera.pan(size, [13., -7.]));
                    let after_pan =
                        rasterize_camera(&map, &Layout::default(), view, size, Some(camera))
                            .unwrap();
                    let actual = after_pan.fit.point(world, Paint::Solid(VOID)).xy;
                    close(actual[0], anchor[0] + 13.);
                    close(actual[1], anchor[1] - 7.);
                    // A resize keeps exactly the same metric camera and the
                    // same visible world span along the shorter viewport axis.
                    let resized = [421, 128];
                    let (_, effective) =
                        render_orthographic(&map, &Layout::default(), view, resized, Some(camera))
                            .unwrap();
                    assert_eq!(effective, camera);
                    let resized =
                        rasterize_camera(&map, &Layout::default(), view, resized, Some(camera))
                            .unwrap();
                    close(resized.fit.pixels_per_meter, 128. / camera.span);
                    assert_eq!(resized.fit.min, camera.center);
                    assert_ne!(after_pan.image.pixels, fitted.pixels);
                }
                let (restored, camera) =
                    render_orthographic(&map, &Layout::default(), view, size, None).unwrap();
                assert_eq!(restored.pixels, fitted.pixels);
                assert_eq!(camera, original);
            }
        }
    }

    fn test_raster(size: [usize; 2]) -> Raster {
        Raster {
            fit: Fit::new(OrthographicView::Top, size, [0., 0.], [1., 1.]).unwrap(),
            image: ColorImage::filled(size, VOID),
            depth: vec![f64::NEG_INFINITY; size[0] * size[1]],
        }
    }

    #[test]
    fn orthographic_clipped_faces_keep_actual_depth_and_ramp_checker_in_either_order() {
        // All three vertices are outside this viewport. A large central
        // intersection survives all four clip planes. World depth and checker
        // along-coordinate are affine functions of the original pixel plane.
        let points = [[-4., -2.], [12., -2.], [4., 10.]].map(|xy| Vertex {
            xy,
            depth: 10. + xy[0] + 2. * xy[1],
            along: (xy[0] - 0.25) * 0.5,
        });
        let far = points.map(|p| Vertex {
            depth: p.depth - 100.,
            ..p
        });
        let ramp = Paint::Ramp(
            0,
            FloorColors {
                transverse: 0,
                cell_m: 2.,
            },
        );
        for reverse in [false, true] {
            let mut raster = test_raster([8, 6]);
            let draws = [(points, ramp), (far, Paint::Solid(WALL))];
            for (points, paint) in if reverse { [draws[1], draws[0]] } else { draws } {
                raster.triangle(points, paint);
            }
            // Independent analytic intersection with each scanline:
            // left = -4 + (y+2)*2/3, right = 12 - (y+2)*2/3.
            for y in 0..6 {
                for x in 0..8 {
                    let center = [x as f64 + 0.5, y as f64 + 0.5];
                    let left = -4. + (center[1] + 2.) * 2. / 3.;
                    let right = 12. - (center[1] + 2.) * 2. / 3.;
                    let color = raster.image[(x, y)];
                    if (left..=right).contains(&center[0]) {
                        assert_eq!(color, FLOOR[usize::from(center[0] >= 4.25)], "{center:?}");
                        close(raster.depth[y * 8 + x], 10. + center[0] + 2. * center[1]);
                    } else {
                        assert_eq!(color, VOID, "clipping cannot expand the face at {center:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn orthographic_clipped_subpixel_edges_never_paint_an_offscreen_border() {
        let vertex = |x: f64, y: f64| Vertex {
            xy: [x, y],
            depth: 5. + x * 0.5,
            along: x + 0.25,
        };
        let mut raster = test_raster([8, 6]);
        // Both original endpoints lie far outside the viewport. A true
        // end-on floor crossing it must retain the original depth and ramp
        // checker at the sampled pixels, not clamp the outside endpoints.
        let ramp = Paint::Ramp(
            0,
            FloorColors {
                transverse: 0,
                cell_m: 2.,
            },
        );
        raster.triangle(
            [vertex(-1000., 2.2), vertex(1000., 2.2), vertex(0., 2.2)],
            ramp,
        );
        for y in 0..6 {
            for x in 0..8 {
                if y == 2 {
                    assert_eq!(raster.image[(x, y)], FLOOR[(x / 2) % 2]);
                    close(raster.depth[y * 8 + x], 5. + x as f64 * 0.5);
                } else {
                    assert_eq!(raster.image[(x, y)], VOID);
                }
            }
        }
        let before = raster.image.pixels.clone();
        // Near the top-left, disjoint despite overlapping bounding boxes.
        raster.line(vertex(-2., 1.), vertex(1., -2.), Paint::Solid(WALL));
        // Wholly outside, including on the half-open right and bottom edges.
        raster.line(vertex(-2., 0.), vertex(-2., 5.), Paint::Solid(WALL));
        raster.line(vertex(8., 0.), vertex(8., 5.), Paint::Solid(WALL));
        raster.line(vertex(0., 6.), vertex(7., 6.), Paint::Solid(WALL));
        raster.line(vertex(-2., 4.), vertex(2., 8.), Paint::Solid(WALL));
        assert_eq!(raster.image.pixels, before);

        // Nondegenerate face at a fractional, subpixel height still uses
        // its three genuine clipped edges when no sample centre falls in it.
        let mut tiny = test_raster([8, 6]);
        tiny.triangle(
            [vertex(-3., 1.1), vertex(9., 1.15), vertex(9., 1.25)],
            Paint::Solid(WALL),
        );
        for y in 0..6 {
            for x in 0..8 {
                assert_eq!(tiny.image[(x, y)], if y == 1 { WALL } else { VOID });
            }
        }
    }

    #[test]
    fn orthographic_manual_view_clips_real_ramp_step_and_door_openings() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, 0, 0, 0),
                tile(2, 1, 0, 30),
                tile(3, 2, 0, 60),
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetSmoothUphill(NodeId(2), true),
                tile(11, 6, 0, 40),
                tile(12, 6, 1, 0),
                side(12, Side::South, BoundaryKind::Opening, 1),
                tile(13, 9, 0, 0),
                side(13, Side::South, BoundaryKind::Door, 2),
                side(13, Side::North, BoundaryKind::Wall, 3),
            ])
            .unwrap()
            .compile();
        let size = [240, 160];
        let manual = |view, center, span| {
            let (_, fitted) =
                render_orthographic(&map, &Layout::default(), view, size, None).unwrap();
            rasterize_camera(
                &map,
                &Layout::default(),
                view,
                size,
                Some(OrthographicCamera {
                    center,
                    span,
                    ..fitted
                }),
            )
            .unwrap()
        };
        // The smooth run stretches x=1..5; the viewport is x=0.5..3.5.
        // Sample on the true ramp plane, crossing an omitted endpoint.
        let top = manual(OrthographicView::Top, [2., 1.], 2.);
        let [world_x, _] = top_pixel_world(&top, 2.5, 1.);
        let (color, depth) = sample(&top, [2.5, 0., 1.]);
        assert_eq!(color, FLOOR[1]);
        close(depth, (world_x - 1.) * 0.375);
        // The step is 2m wide; the 1.5m viewport crops both sides.
        let step = manual(OrthographicView::Front, [13., -0.5], 1.);
        let (color, depth) = sample(&step, [13., 0.5, 2.]);
        assert_eq!(color, RISER);
        close(depth, 2.);
        // Crop the doorway's bottom exterior. The true jamb and lintel
        // still occlude the north wall, with the opening left unfilled.
        let door = manual(OrthographicView::Front, [18.5, -1.8], 2.);
        for (point, expected_color, expected_depth) in [
            ([18.2, 1.2, 2.], DOOR, 2.1),
            ([19.8, 1.2, 2.], DOOR, 2.1),
            ([19., 2.6, 2.], DOOR, 2.1),
            ([19., 1.2, 0.], WALL, 0.1),
        ] {
            let (color, depth) = sample(&door, point);
            assert_eq!(color, expected_color);
            close(depth, expected_depth);
        }
    }

    #[test]
    fn orthographic_manual_extreme_navigation_is_bounded_and_fit_restores_sparse_map() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, i32::MIN + 1, i32::MAX - 1, -40),
                tile(2, i32::MAX - 1, i32::MIN + 1, 40),
            ])
            .unwrap()
            .compile();
        let view = OrthographicView::Top;
        let size = [32, 18];
        let (original, fitted) =
            render_orthographic(&map, &Layout::default(), view, size, None).unwrap();
        assert!(original.pixels.iter().any(|&p| p != VOID));
        let mut camera = fitted;
        // Zoom in to the quarter-cell cap even though the fitted map is
        // billions of metres wide, allowing inspection of sparse details.
        assert!(camera.zoom_about(size, [16., 9.], 1e300));
        close(camera.span, 0.5);
        let at_limit = camera;
        assert!(!camera.zoom_about(size, [0., 0.], 2.));
        assert_eq!(camera, at_limit);
        // Default cells are 2m wide: the two i32-extreme floor centres are
        // exactly these signed metric coordinates, at heights -1m and +1m.
        // Both floors have odd checker parity (one odd and one even index).
        // At the minimum 0.5m short span, the entire 8/9m x 0.5m viewport
        // is inside each 2m floor. All original quad vertices lie outside.
        assert_eq!(at_limit.center, [0., 0.]);
        for (center, height) in [
            ([-4_294_967_293., 4_294_967_293.], -1.),
            ([4_294_967_293., -4_294_967_293.], 1.),
        ] {
            let mut closeup = at_limit;
            assert!(closeup.pan(size, center.map(|m| -m * 36.)));
            assert_eq!(closeup.center, center);
            let raster =
                rasterize_camera(&map, &Layout::default(), view, size, Some(closeup)).unwrap();
            assert!(raster.image.pixels.iter().all(|&p| p == FLOOR[1]));
            for depth in raster.depth {
                close(depth, height);
            }

            // The chosen anchor is exactly 1/4m left and 1/8m above the
            // literal centre at 36 pixels/m. Those binary fractions survive
            // at these large signed coordinates; no loose pixel tolerance
            // or self-derived inverse projection is needed.
            let anchor = [7., 4.5];
            let world = [center[0] - 0.25, height, center[1] - 0.125];
            assert!(closeup.zoom_about(size, anchor, 0.5));
            let raster =
                rasterize_camera(&map, &Layout::default(), view, size, Some(closeup)).unwrap();
            let point = raster.fit.point(world, Paint::Solid(VOID)).xy;
            close(point[0], anchor[0]);
            close(point[1], anchor[1]);
            assert_eq!(sample(&raster, world), (FLOOR[1], height));
            assert!(closeup.pan(size, [4.5, 4.5]));
            let raster =
                rasterize_camera(&map, &Layout::default(), view, size, Some(closeup)).unwrap();
            let point = raster.fit.point(world, Paint::Solid(VOID)).xy;
            close(point[0], 11.5);
            close(point[1], 9.);
            assert_eq!(sample(&raster, world), (FLOOR[1], height));
            assert!(closeup.valid());
        }

        // Pan far beyond valid geometry, saturate at a finite absolute centre;
        // a blank but valid render remains navigable, not "unavailable".
        assert!(camera.pan(size, [1e100, -1e100]));
        assert_eq!(camera.center, [-MAX_CAMERA_METRES, MAX_CAMERA_METRES]);
        let (image, effective) =
            render_orthographic(&map, &Layout::default(), view, size, Some(camera)).unwrap();
        assert_eq!(effective, camera);
        assert!(image.pixels.iter().all(|&p| p == VOID));
        assert!(!camera.pan(size, [1e100, -1e100]));
        assert!(!camera.pan([0, 18], [1., 1.]));
        assert!(!camera.pan(size, [f64::NAN, 0.]));
        assert!(!camera.zoom_about(size, [16., 9.], f64::INFINITY));
        assert!(!camera.zoom_about(size, [f64::NAN, 9.], 2.));
        // Zoom-out overscroll cannot exceed 16x fit / the absolute span cap.
        camera = fitted;
        assert!(camera.zoom_about(size, [16., 9.], 1e-300));
        assert_eq!(camera.span, (fitted.span * 16.).min(MAX_CAMERA_METRES));
        assert!(!camera.zoom_about(size, [16., 9.], 0.5));
        let (restored, _) =
            render_orthographic(&map, &Layout::default(), view, size, None).unwrap();
        assert_eq!(restored.pixels, original.pixels);
    }
    // Derive the selected fit from literal world vertices and independent
    // screen axes. A correct camera has one scale and encloses every vertex.
    fn selected_fit_matches(
        camera: OrthographicCamera,
        view: OrthographicView,
        size: [usize; 2],
        vertices: &[[f64; 3]],
        cell_metres: f64,
    ) {
        assert!(camera.valid());
        let project = |[x, y, z]: [f64; 3]| match view {
            OrthographicView::Front => [x, -y],
            OrthographicView::Side => [z, -y],
            OrthographicView::Top => [x, z],
            OrthographicView::Isometric => {
                [(x - z) / 2_f64.sqrt(), (x + z - 2. * y) / 6_f64.sqrt()]
            }
        };
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        for &vertex in vertices {
            let screen = project(vertex);
            for a in 0..2 {
                min[a] = min[a].min(screen[a]);
                max[a] = max[a].max(screen[a]);
            }
        }
        let short = size[0].min(size[1]) as f64;
        let span = (short * (max[0] - min[0]) / (0.88 * size[0] as f64))
            .max(short * (max[1] - min[1]) / (0.88 * size[1] as f64))
            .max(MIN_SPAN_METRES);
        close(camera.span, span);
        close(
            camera.min_span,
            (span / 16.).min(cell_metres * 0.25).max(MIN_SPAN_METRES),
        );
        close(camera.max_span, (span * 16.).min(MAX_CAMERA_METRES));
        for a in 0..2 {
            close(camera.center[a], (min[a] + max[a]) * 0.5);
        }
        for &vertex in vertices {
            let screen = project(vertex);
            for a in 0..2 {
                let offset = (screen[a] - camera.center[a]) * short / camera.span;
                assert!(offset.abs() <= 0.44 * size[a] as f64 + 1e-6);
            }
        }
    }

    fn selection_views() -> [OrthographicView; 4] {
        [
            OrthographicView::Front,
            OrthographicView::Side,
            OrthographicView::Top,
            OrthographicView::Isometric,
        ]
    }

    #[test]
    fn selected_fit_uses_typed_flat_tile_and_fractional_surface_vertices() {
        use bdrpg::layout::{LayoutEdit, SurfaceId};
        let dims = Dimensions {
            cell_mm: 3001,
            elevation_mm: 333,
            ..Dimensions::default()
        };
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dims),
                Edit::SetExteriorWalls(false),
                Edit::Layout(LayoutEdit::SetSubdivisions(6)),
                tile(7, -2, 3, -30),
                tile(8, 100, -100, 0),
                // Same number, a different kind, a different place.
                custom(7, [-6, -2], [2, 7], 37),
            ])
            .unwrap();
        let map = dungeon.compile();
        let tile_vertices: Vec<_> = [-6.002, -3.001]
            .into_iter()
            .flat_map(|x| [9.003, 12.004].map(|z| [x, -0.999, z]))
            .collect();
        let surface_vertices: Vec<_> = [-3.001, 6002. / 6000.]
            .into_iter()
            .flat_map(|x| [-6002. / 6000., 21007. / 6000.].map(|z| [x, 1.2321, z]))
            .collect();
        for view in selection_views() {
            for size in [[241, 161], [81, 201]] {
                let floor = frame_selected_camera(
                    &map,
                    dungeon.layout(),
                    Target::Tile(NodeId(7)),
                    view,
                    size,
                )
                .unwrap();
                let surface = frame_selected_camera(
                    &map,
                    dungeon.layout(),
                    Target::CustomSurface(SurfaceId(7)),
                    view,
                    size,
                )
                .unwrap();
                selected_fit_matches(floor, view, size, &tile_vertices, 3.001);
                selected_fit_matches(surface, view, size, &surface_vertices, 3.001);
                assert_ne!(floor.center, surface.center);
                // Fit map still includes the distant tile, not the selected fit.
                let (_, global) =
                    render_orthographic(&map, dungeon.layout(), view, size, None).unwrap();
                assert!(global.span > floor.span && global.span > surface.span);
                for camera in [floor, surface] {
                    let (image, effective) =
                        render_orthographic(&map, dungeon.layout(), view, size, Some(camera))
                            .unwrap();
                    assert_eq!(effective, camera);
                    assert!(image.pixels.iter().any(|&color| color != VOID));
                }
            }
        }
    }

    #[test]
    fn selected_fit_uses_actual_sloped_wall_and_door_vertices() {
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(false),
                tile(1, 0, 0, 0),
                tile(2, 1, 0, 30),
                tile(3, 2, 0, 60),
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetSmoothUphill(NodeId(2), true),
                side(2, Side::South, BoundaryKind::Wall, 2),
                side(2, Side::North, BoundaryKind::Door, 3),
            ])
            .unwrap();
        let map = dungeon.compile();
        assert_eq!(map.ramps().len(), 2);
        assert!(map.graded_floor_flats(NodeId(2)).is_some());
        for (side, id, zs, blocks) in [
            (Side::South, BoundaryId(2), [1.9, 2.1], 1),
            (Side::North, BoundaryId(3), [-0.1, 0.1], 3),
        ] {
            let edge = map.floors()[&NodeId(2)].edge(side);
            let plan = map
                .boundaries()
                .iter()
                .find(|plan| plan.edge == edge)
                .unwrap();
            assert_eq!(plan.blocks.len(), blocks);
            // The outer face corners are at x=2 and x=4, on the ramp
            // y=.375*(x-1). The full-height wall or door jambs rise 3 m
            // above it. All lintel and inner-jamb vertices fit within
            // those actual sloped extremes. Mixed corners of the enclosing
            // AABB (for instance x=2,y=4.125) are absent from the scene.
            let vertices: Vec<_> = [(2., 0.375), (4., 1.125)]
                .into_iter()
                .flat_map(|(x, y)| {
                    zs.into_iter()
                        .flat_map(move |z| [[x, y, z], [x, y + 3., z]])
                })
                .collect();
            for view in selection_views() {
                let camera = frame_selected_camera(
                    &map,
                    dungeon.layout(),
                    Target::Boundary(edge, id),
                    view,
                    SIZE,
                )
                .unwrap();
                selected_fit_matches(camera, view, SIZE, &vertices, 2.);
            }
        }
        // The selected floor itself is part of a shared run, not an exact
        // separately drawn slab. The wall/door results do not imply a fit for it.
        for view in selection_views() {
            assert!(frame_selected_camera(
                &map,
                dungeon.layout(),
                Target::Tile(NodeId(2)),
                view,
                SIZE,
            )
            .is_none());
        }
    }

    #[test]
    fn selected_fit_refuses_nonphysical_missing_and_stale_typed_targets() {
        use bdrpg::dungeon::{Transition, TransitionId, TransitionKind};
        use bdrpg::layout::SurfaceId;
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetExteriorWalls(true),
                tile(1, 0, 0, 0),
                tile(2, 4, 0, 0),
                side(1, Side::North, BoundaryKind::Opening, 1),
                side(1, Side::South, BoundaryKind::Wall, 2),
                Edit::SetStart(Some(NodeId(1))),
                Edit::AddTransition(Transition {
                    id: TransitionId(1),
                    from: NodeId(1),
                    to: NodeId(2),
                    kind: TransitionKind::Portal,
                }),
            ])
            .unwrap();
        let map = dungeon.compile();
        let cell = map.floors()[&NodeId(1)];
        let opening = cell.edge(Side::North);
        let wall = cell.edge(Side::South);
        let unbound = cell.edge(Side::East);
        assert!(map.boundaries().iter().all(|plan| plan.edge != unbound));
        for target in [
            Target::Start(NodeId(1)),
            Target::Link(TransitionId(1)),
            Target::CustomSurface(SurfaceId(1)),
            Target::Tile(NodeId(99)),
            Target::Boundary(opening, BoundaryId(1)),
            Target::Boundary(opening, BoundaryId(2)),
            Target::Boundary(wall, BoundaryId(1)),
            Target::Boundary(wall, BoundaryId(99)),
            Target::Boundary(unbound, BoundaryId(2)),
        ] {
            assert!(
                frame_selected_camera(
                    &map,
                    dungeon.layout(),
                    target,
                    OrthographicView::Isometric,
                    SIZE,
                )
                .is_none(),
                "{target:?}"
            );
        }
        for invalid in [[0, 128], [768, 769]] {
            assert!(frame_selected_camera(
                &map,
                dungeon.layout(),
                Target::Tile(NodeId(1)),
                OrthographicView::Top,
                invalid,
            )
            .is_none());
        }
    }

    #[test]
    fn selected_fit_of_tiny_extreme_rectangle_stays_finite_in_all_views() {
        use bdrpg::layout::{LayoutEdit, SurfaceId};
        let dims = Dimensions {
            cell_mm: 2,
            door_width_mm: 1,
            wall_thickness_mm: 1,
            body_width_mm: 1,
            ..Dimensions::default()
        };
        let density = 65534;
        let far = i64::from(i32::MAX) * i64::from(density);
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dims),
                Edit::Layout(LayoutEdit::SetSubdivisions(density)),
                custom(7, [far, -far], [far + 1, -far + 1], -10),
            ])
            .unwrap();
        let map = dungeon.compile();
        for view in selection_views() {
            let size = [81, 61];
            let camera = frame_selected_camera(
                &map,
                dungeon.layout(),
                Target::CustomSurface(SurfaceId(7)),
                view,
                size,
            )
            .unwrap();
            assert!(camera.valid());
            close(camera.span, MIN_SPAN_METRES);
            let (image, effective) =
                render_orthographic(&map, dungeon.layout(), view, size, Some(camera)).unwrap();
            assert_eq!(effective, camera);
            assert!(image.pixels.contains(&CUSTOM_SURFACE));
        }
    }
}
