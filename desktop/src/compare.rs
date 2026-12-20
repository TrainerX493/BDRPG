//! Read-only comparison overlays: another map of the project drawn on the active map's grid, so
//! floors can be lined up. Each active map keeps its own settings for the editor session.
//!
//! Nothing here edits a map. The overlay reads the reference map's authored records and draws
//! them; it never reaches the session's strokes, fills, inspection, compiled revision, history or
//! saved files, so painting, picking and Preview behave as if it were absent.
use bdrpg::dungeon::{BoundaryKind, Dungeon};
use bdrpg::metrics::Dimensions;
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use bevy_egui::egui::{self, pos2, vec2, Color32, Mesh, Painter, Pos2, Rect, Vec2};
use editor_model::{Session, EDITABLE_ELEVATIONS};
use std::collections::{BTreeMap, BTreeSet};

/// Reference ink: an azure kept apart from the cyan and violet navigation links, the amber
/// diagnostics and the brown-grey active floors.
pub const INK: Color32 = Color32::from_rgb(96, 168, 226);
const FILL: Color32 = Color32::from_rgb(58, 128, 186);
pub const DEFAULT_OPACITY: u8 = 45;
/// Whole cells either way. Far beyond any authored map, and small enough for exact f32 drawing.
pub const MAX_OFFSET_CELLS: i32 = 100_000;
/// Tenths either way: from the lowest to the highest elevation and back.
pub const MAX_HEIGHT_TENTHS: i32 = Elevation::MAX_TENTHS - Elevation::MIN_TENTHS;

/// Which of the reference's own elevation bands to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// The band that lands on the active map's displayed band after the height offset.
    Follow,
    /// One band of the reference, in its own levels, whatever band the Map View shows. The
    /// height offset changes only the heights the legend says it lands at.
    Fixed(i16),
}

impl Band {
    /// A fixed band kept to the levels a map can be edited at.
    pub fn clamped(self) -> Self {
        match self {
            Band::Fixed(band) => {
                Band::Fixed(band.clamp(*EDITABLE_ELEVATIONS.start(), *EDITABLE_ELEVATIONS.end()))
            }
            Band::Follow => Band::Follow,
        }
    }
}

/// Where the reference sits on the active map's grid. Whole cells across, tenths up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Offset {
    pub x: i32,
    pub z: i32,
    pub height_tenths: i32,
}

impl Offset {
    pub fn clamped(self) -> Self {
        Self {
            x: self.x.clamp(-MAX_OFFSET_CELLS, MAX_OFFSET_CELLS),
            z: self.z.clamp(-MAX_OFFSET_CELLS, MAX_OFFSET_CELLS),
            height_tenths: self
                .height_tenths
                .clamp(-MAX_HEIGHT_TENTHS, MAX_HEIGHT_TENTHS),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub reference: MapId,
    pub visible: bool,
    /// Percent, 0 to 100.
    pub opacity: u8,
    pub floors: bool,
    pub boundaries: bool,
    pub outline_only: bool,
    /// The legend in the Map View's corner.
    pub legend: bool,
    pub offset: Offset,
    pub band: Band,
}

impl Settings {
    pub fn new(reference: MapId) -> Self {
        Self {
            reference,
            visible: true,
            opacity: DEFAULT_OPACITY,
            floors: true,
            boundaries: true,
            outline_only: false,
            legend: true,
            offset: Offset::default(),
            band: Band::Follow,
        }
    }

    /// Which reference floors and boundaries to draw while the active map shows `active_band`.
    pub fn filter(&self, active_band: i16) -> Filter {
        match self.band {
            Band::Fixed(band) => Filter::Fixed(band),
            Band::Follow => Filter::Lands {
                active_band,
                height_tenths: self.offset.height_tenths,
            },
        }
    }
}

/// The reference heights an overlay draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    /// Heights whose band, after the height offset, is the active band: exact heights, so a
    /// fractional offset can split one of the reference's own bands.
    Lands {
        active_band: i16,
        height_tenths: i32,
    },
    /// One of the reference's own bands, before the offset.
    Fixed(i16),
}

impl Filter {
    pub fn shows(self, level: Elevation) -> bool {
        match self {
            Self::Lands {
                active_band,
                height_tenths,
            } => band(level.tenths() + height_tenths) == i32::from(active_band),
            Self::Fixed(fixed) => level.rounded_level() == fixed,
        }
    }
}

/// [`Elevation::rounded_level`] for any tenths, including heights an offset moves out of range.
pub fn band(tenths: i32) -> i32 {
    tenths.signum() * ((tenths.abs() + 5) / 10)
}

/// Why a reference can't be drawn on the active map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsupported {
    /// Different cell widths in mm: active, then reference.
    CellWidth(u32, u32),
    /// Different elevation steps in mm: active, then reference.
    ElevationStep(u32, u32),
}

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match *self {
            Self::CellWidth(active, reference) => write!(
                f,
                "its cells are {reference} mm wide and this map's are {active} mm"
            ),
            Self::ElevationStep(active, reference) => write!(
                f,
                "its elevation step is {reference} mm and this map's is {active} mm"
            ),
        }
    }
}

/// The first unit difference that would make the reference draw at the wrong physical size.
/// Only cell width and elevation step place geometry on a top-down grid.
pub fn units(active: Dimensions, reference: Dimensions) -> Result<(), Unsupported> {
    if active.cell_mm != reference.cell_mm {
        return Err(Unsupported::CellWidth(active.cell_mm, reference.cell_mm));
    }
    if active.elevation_mm != reference.elevation_mm {
        return Err(Unsupported::ElevationStep(
            active.elevation_mm,
            reference.elevation_mm,
        ));
    }
    Ok(())
}

/// What the legend and the capture sidecar say about the overlay this frame.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub reference: MapId,
    pub name: String,
    pub filter: Filter,
    /// Distinct reference heights drawn, in tenths, lowest first.
    pub heights: Vec<i32>,
    pub filtered_floor_runs: usize,
    pub filtered_boundaries: usize,
    pub unsupported: Option<Unsupported>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Wall,
    Door,
    Opening,
    Generated,
}

/// Draw data for one reference revision and filter, in the reference's own cell units. The X and
/// Z offsets are applied while drawing, so moving the reference across never rebuilds it. A
/// height change does when the filter follows the active band, because it changes which
/// reference heights land there; so does a new reference revision or Generated walls setting.
#[derive(Default)]
struct Plan {
    key: Option<(MapId, u64, Option<Filter>, bool)>,
    floors: Vec<[[i64; 2]; 2]>,
    /// Footprint sides with no drawn floor across them, merged into straight runs.
    outline: Vec<[[i64; 2]; 2]>,
    lines: Vec<(Edge, Line)>,
    exact: BTreeSet<i32>,
    generated: Option<GeneratedWalls>,
}

/// Only the wall edges are retained. The reference's compiled map is not kept in the session.
struct GeneratedWalls {
    key: (MapId, u64),
    edges: Vec<Edge>,
}

impl GeneratedWalls {
    fn read(key: (MapId, u64), map: &Dungeon) -> Self {
        let compiled = map.compile();
        Self {
            key,
            edges: compiled.generated_walls().keys().copied().collect(),
        }
    }
}

impl Plan {
    fn rebuild(&mut self, key: (MapId, u64, Option<Filter>, bool), map: &Dungeon) {
        if self.key == Some(key) {
            return;
        }
        self.key = Some(key);
        self.floors.clear();
        self.outline.clear();
        self.lines.clear();
        self.exact.clear();
        let (reference, revision, filter, show_generated) = key;
        let Some(filter) = filter else {
            return;
        };
        // Highest floor first in each column, the way the active map shows a band.
        let mut cells: Vec<Cell> = map
            .floors()
            .values()
            .filter(|c| filter.shows(c.level))
            .copied()
            .collect();
        cells.sort_unstable_by_key(|c| (c.z, c.x, std::cmp::Reverse(c.level)));
        cells.dedup_by_key(|c| (c.x, c.z));
        self.exact.extend(cells.iter().map(|c| c.level.tenths()));
        for run in cells.chunk_by(|a, b| a.z == b.z && a.x.checked_add(1) == Some(b.x)) {
            let (first, last) = (run[0], run[run.len() - 1]);
            self.floors.push([
                [i64::from(first.x), i64::from(first.z)],
                [i64::from(last.x) + 1, i64::from(first.z) + 1],
            ]);
        }
        let columns: BTreeSet<(i32, i32)> = cells.iter().map(|c| (c.x, c.z)).collect();
        let open = |x: i32, z: i32, side: Side| {
            let (dx, dz) = match side {
                Side::North => (0, -1),
                Side::East => (1, 0),
                Side::South => (0, 1),
                Side::West => (-1, 0),
            };
            match (x.checked_add(dx), z.checked_add(dz)) {
                (Some(nx), Some(nz)) => !columns.contains(&(nx, nz)),
                _ => true,
            }
        };
        // Horizontal runs from north and south sides, vertical runs from east and west sides.
        for side in [Side::North, Side::South] {
            let mut sides: Vec<(i64, i64)> = cells
                .iter()
                .filter(|c| open(c.x, c.z, side))
                .map(|c| {
                    let [[x, z], _] = c.edge(side).endpoints();
                    (z, x)
                })
                .collect();
            sides.sort_unstable();
            for run in sides.chunk_by(|a, b| a.0 == b.0 && a.1.checked_add(1) == Some(b.1)) {
                let (z, from, to) = (run[0].0, run[0].1, run[run.len() - 1].1);
                self.outline.push([[from, z], [to + 1, z]]);
            }
        }
        for side in [Side::West, Side::East] {
            let mut sides: Vec<(i64, i64)> = cells
                .iter()
                .filter(|c| open(c.x, c.z, side))
                .map(|c| {
                    let [[x, z], _] = c.edge(side).endpoints();
                    (x, z)
                })
                .collect();
            sides.sort_unstable();
            for run in sides.chunk_by(|a, b| a.0 == b.0 && a.1.checked_add(1) == Some(b.1)) {
                let (x, from, to) = (run[0].0, run[0].1, run[run.len() - 1].1);
                self.outline.push([[x, from], [x, to + 1]]);
            }
        }
        self.lines.extend(
            map.boundaries()
                .iter()
                .filter(|(edge, _)| filter.shows(edge.level()))
                .map(|(&edge, boundary)| {
                    let line = match boundary.kind {
                        BoundaryKind::Wall => Line::Wall,
                        BoundaryKind::Door => Line::Door,
                        BoundaryKind::Opening => Line::Opening,
                    };
                    (edge, line)
                }),
        );
        if show_generated && map.exterior_walls() && !self.exact.is_empty() {
            let wall_key = (reference, revision);
            let generated = self
                .generated
                .get_or_insert_with(|| GeneratedWalls::read(wall_key, map));
            if generated.key != wall_key {
                *generated = GeneratedWalls::read(wall_key, map);
            }
            self.lines.extend(
                generated
                    .edges
                    .iter()
                    .copied()
                    .filter(|edge| filter.shows(edge.level()))
                    .map(|edge| (edge, Line::Generated)),
            );
        }
        // One line per drawn side: an authored boundary wins over a generated wall.
        self.lines
            .sort_by_key(|&(edge, line)| (edge.endpoints(), line == Line::Generated));
        self.lines.dedup_by_key(|(edge, _)| edge.endpoints());
    }
}

/// Comparison settings for each active map, and the reference's draw cache.
#[derive(Default)]
pub struct Comparisons {
    by_map: BTreeMap<MapId, Settings>,
    plan: Plan,
    pub shown: Option<Shown>,
}

impl Comparisons {
    pub fn get(&self, active: MapId) -> Option<&Settings> {
        self.by_map.get(&active)
    }

    pub fn get_mut(&mut self, active: MapId) -> Option<&mut Settings> {
        self.by_map.get_mut(&active)
    }

    /// Compare `active` with `reference`. A new reference starts at the maps' shared origin and
    /// follows the active band; display choices carry over from the one it replaces.
    pub fn set_reference(&mut self, active: MapId, reference: MapId) -> bool {
        if active == reference {
            return false;
        }
        let settings = self
            .by_map
            .entry(active)
            .or_insert(Settings::new(reference));
        if settings.reference != reference {
            *settings = Settings {
                reference,
                visible: true,
                offset: Offset::default(),
                band: Band::Follow,
                ..*settings
            };
            self.release_unreferenced();
        }
        true
    }

    /// Compare the session's open map with `settings.reference`, as `--compare` asks.
    pub fn start(&mut self, session: &Session, settings: Settings) -> Result<(), String> {
        let active = session.map_id();
        let reference = settings.reference;
        if !session.project().maps().contains_key(&reference) {
            return Err(format!("--compare: no map {} in this project", reference.0));
        }
        if !self.set_reference(active, reference) {
            return Err(format!(
                "--compare: map {} is the open map; choose another",
                reference.0
            ));
        }
        self.by_map.insert(
            active,
            Settings {
                offset: settings.offset.clamped(),
                ..settings
            },
        );
        Ok(())
    }

    pub fn remove(&mut self, active: MapId) -> Option<Settings> {
        let removed = self.by_map.remove(&active);
        if removed.is_some() {
            self.release_unreferenced();
        }
        removed
    }

    /// Forget comparisons whose active or reference map left the project. Returns the deleted
    /// reference of `active`, if its comparison was one of them.
    pub fn prune(&mut self, project: &Project, active: MapId) -> Option<MapId> {
        let maps = project.maps();
        let mut lost = None;
        let count = self.by_map.len();
        self.by_map.retain(|&id, settings| {
            let keep = maps.contains_key(&id) && maps.contains_key(&settings.reference);
            if !keep && id == active {
                lost = Some(settings.reference);
            }
            keep
        });
        if count != self.by_map.len() {
            self.release_unreferenced();
        }
        lost
    }

    /// The draw plan and the generated edges may be from different references. A hidden
    /// comparison still counts until its settings are actually removed or replaced.
    fn release_unreferenced(&mut self) {
        let by_map = &self.by_map;
        let used = |reference| {
            by_map
                .values()
                .any(|settings| settings.reference == reference)
        };
        if self
            .plan
            .generated
            .as_ref()
            .is_some_and(|walls| !used(walls.key.0))
        {
            self.plan.generated = None;
        }
        if self
            .plan
            .key
            .is_some_and(|(reference, ..)| !used(reference))
        {
            self.plan = Plan {
                generated: self.plan.generated.take(),
                ..Plan::default()
            };
        }
    }

    /// The settings to draw with this frame: the open map's comparison when it is shown, its
    /// units match and its opacity is above zero.
    fn drawing(&self, session: &Session) -> Option<Settings> {
        let shown = self.shown.as_ref()?;
        let settings = *self.by_map.get(&session.map_id())?;
        (shown.unsupported.is_none() && settings.visible && settings.opacity > 0)
            .then_some(settings)
    }

    /// Prepare this frame's overlay and draw the reference floors' fill and hatching into
    /// `mesh`. Call it after the neighbor bands and before the active floors, so the active
    /// map's floors cover it. `level` is the elevation the Map View shows.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_under(
        &mut self,
        mesh: &mut Mesh,
        session: &Session,
        level: Elevation,
        show_generated: bool,
        frame: Rect,
        view: crate::canvas::View,
        visible: Rect,
    ) {
        self.shown = None;
        let active = session.map_id();
        let Some(&settings) = self.by_map.get(&active) else {
            return;
        };
        let project = session.project();
        let Some(reference) = project.maps().get(&settings.reference) else {
            return;
        };
        let map = reference.dungeon();
        let unsupported = units(session.map().dungeon().dimensions(), map.dimensions()).err();
        let filter = settings.filter(level.rounded_level());
        // A hidden reference keeps its plan from the last time it was shown. One whose units
        // differ has none, so nothing of a reference shown before it can be drawn under its name.
        if unsupported.is_some() {
            self.plan = Plan::default();
        }
        let fresh = settings.visible && unsupported.is_none();
        if fresh {
            let key = (
                settings.reference,
                session.map_revision(settings.reference),
                Some(filter),
                show_generated && settings.boundaries && settings.opacity > 0,
            );
            self.plan.rebuild(key, map);
        }
        self.shown = Some(Shown {
            reference: settings.reference,
            name: reference.name.clone(),
            filter,
            heights: if fresh {
                self.plan.exact.iter().copied().collect()
            } else {
                Vec::new()
            },
            filtered_floor_runs: if fresh { self.plan.floors.len() } else { 0 },
            filtered_boundaries: if fresh { self.plan.lines.len() } else { 0 },
            unsupported,
        });
        let Some(settings) = self.drawing(session) else {
            return;
        };
        if !settings.floors || settings.outline_only {
            return;
        }
        let place = Placement::new(&settings, frame, view, visible);
        let (alpha, seen, to_screen) = (place.alpha, place.seen, |p: Pos2| place.to_screen(p));
        let fill = FILL.gamma_multiply(alpha * 0.6);
        // A diagonal through every other cell, so reference floors read apart from any
        // elevation colour. The stripes run on across rows; below 12 points a cell they would
        // only blur the fill and cost a quad per cell.
        let hatch = (view.zoom >= 12.).then(|| INK.gamma_multiply(alpha * 0.7));
        for &run in &self.plan.floors {
            let [a, b] = run.map(|p| place.world(p));
            let rect = Rect::from_min_max(a, b);
            if !rect.intersects(seen) {
                continue;
            }
            mesh.add_colored_rect(
                Rect::from_min_max(to_screen(rect.min), to_screen(rect.max)),
                fill,
            );
            let Some(hatch) = hatch else {
                continue;
            };
            let z = run[0][1];
            for x in place.visible_hatches(run) {
                segment(
                    mesh,
                    to_screen(place.world([x, z + 1])),
                    to_screen(place.world([x + 1, z])),
                    1.25,
                    hatch,
                );
            }
        }
    }

    /// Draw the reference's floor outline, walls, doors and openings into `mesh`, above the
    /// active floors and grid and below every active wall, preview and marker. Draws nothing
    /// unless [`Self::paint_under`] ran first this frame.
    pub fn paint_over(
        &self,
        mesh: &mut Mesh,
        session: &Session,
        frame: Rect,
        view: crate::canvas::View,
        visible: Rect,
    ) {
        let Some(settings) = self.drawing(session) else {
            return;
        };
        let place = Placement::new(&settings, frame, view, visible);
        let (alpha, seen, to_screen) = (place.alpha, place.seen, |p: Pos2| place.to_screen(p));
        let ink = INK.gamma_multiply((alpha * 1.5).min(1.));
        let width = (0.06 * view.zoom).clamp(1.5, 3.);
        if settings.floors {
            let clip = Rect::from_min_max(to_screen(seen.min), to_screen(seen.max)).expand(width);
            for &run in &self.plan.outline {
                let [a, b] = run.map(|p| to_screen(place.world(p)));
                if Rect::from_two_pos(a, b).intersects(clip) {
                    dashed_in(mesh, a, b, width, ink, view.zoom, Some(clip));
                }
            }
        }
        if !settings.boundaries {
            return;
        }
        for &(edge, line) in &self.plan.lines {
            let [a, b] = edge.endpoints().map(|p| place.world(p));
            if !Rect::from_two_pos(a, b).expand(0.1).intersects(seen) {
                continue;
            }
            let (a, b) = (to_screen(a), to_screen(b));
            match line {
                Line::Wall => solid(mesh, a, b, width * 1.6, ink),
                Line::Generated => dashed(mesh, a, b, width * 1.3, ink, view.zoom),
                Line::Opening => dashed(mesh, a, b, width * 0.8, ink.gamma_multiply(0.8), 0.),
                Line::Door => {
                    solid(mesh, a, a.lerp(b, 0.2), width * 2.2, ink);
                    solid(mesh, a.lerp(b, 0.8), b, width * 2.2, ink);
                    solid(mesh, a.lerp(b, 0.2), a.lerp(b, 0.8), width * 0.7, ink);
                }
            }
        }
    }

    /// The legend in the Map View's lower right, like the active map's hover hints: which map
    /// is which and the heights drawn. The bar above the Map View shows the offset and opacity.
    /// `active` is the colour the active map's floors are drawn in.
    pub fn legend(&self, painter: &Painter, frame: Rect, session: &Session, active: Color32) {
        let Some(shown) = &self.shown else {
            return;
        };
        let Some(settings) = self.by_map.get(&session.map_id()) else {
            return;
        };
        if !settings.legend {
            return;
        }
        let font = egui::FontId::proportional(12.);
        let clean = |name: &str| name.replace(['\n', '\r'], " ");
        let mut rows = vec![
            (
                active,
                format!(
                    "Active · {} {}",
                    session.map_id().0,
                    clean(&session.map().name)
                ),
            ),
            (
                INK,
                format!("Reference · {} {}", shown.reference.0, clean(&shown.name)),
            ),
        ];
        let detail = if let Some(problem) = shown.unsupported {
            format!("Not drawn: {problem}")
        } else if !settings.visible {
            "Hidden".to_owned()
        } else {
            heights(shown, settings)
        };
        rows.push((Color32::TRANSPARENT, detail));
        let width = (frame.width() * 0.5).clamp(120., 440.);
        let galleys: Vec<_> = rows
            .into_iter()
            .map(|(swatch, text)| {
                let galley = painter.layout(text, font.clone(), HINT, width);
                (swatch, galley)
            })
            .collect();
        let inner = vec2(
            galleys.iter().map(|(_, g)| g.size().x).fold(0., f32::max) + 16.,
            galleys.iter().map(|(_, g)| g.size().y + 2.).sum::<f32>(),
        );
        let min = frame.right_bottom() - inner - vec2(12., 12.);
        if min.x < frame.left() || min.y < frame.top() {
            return;
        }
        painter.rect_filled(
            Rect::from_min_size(min, inner).expand(4.),
            2.,
            crate::canvas::BACKGROUND.gamma_multiply(0.92),
        );
        let mut y = min.y;
        for (swatch, galley) in galleys {
            if swatch != Color32::TRANSPARENT {
                painter.rect_filled(
                    Rect::from_min_size(
                        pos2(min.x, y + galley.size().y / 2. - 4.),
                        Vec2::splat(9.),
                    ),
                    2.,
                    swatch,
                );
            }
            let height = galley.size().y;
            painter.galley(pos2(min.x + 16., y), galley, HINT);
            y += height + 2.;
        }
    }
}

/// Which reference heights are drawn and where they land, such as "Reference 0, 0.05 at 0.4, 0.45".
pub fn heights(shown: &Shown, settings: &Settings) -> String {
    let source = match shown.filter {
        Filter::Lands { active_band, .. } => {
            format!("landing in band {}", plain(i32::from(active_band) * 10))
        }
        Filter::Fixed(band) => format!("its band {}", plain(i32::from(band) * 10)),
    };
    if shown.heights.is_empty() {
        return format!("No reference floors {source}");
    }
    let list = |values: &mut dyn Iterator<Item = i32>| {
        let mut text: Vec<String> = values.take(4).map(plain).collect();
        if shown.heights.len() > 4 {
            text.push("…".into());
        }
        text.join(", ")
    };
    format!(
        "Reference {} at {} ({source})",
        list(&mut shown.heights.iter().copied()),
        list(
            &mut shown
                .heights
                .iter()
                .map(|&t| t + settings.offset.height_tenths)
        )
    )
}

/// `X,Z,HEIGHT`: whole cells across, and a height with at most one decimal place.
pub fn parse_offset(text: &str) -> Option<Offset> {
    let mut parts = text.split(',');
    let (Some(x), Some(z), Some(height), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    let offset = Offset {
        x: x.trim().parse().ok()?,
        z: z.trim().parse().ok()?,
        height_tenths: parse_tenths(height.trim())?,
    };
    (offset.clamped() == offset).then_some(offset)
}

/// A decimal with at most one place, such as `-2.5`, in tenths.
pub fn parse_tenths(text: &str) -> Option<i32> {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (whole, fraction) = digits.split_once('.').unwrap_or((digits, "0"));
    let ok = |s: &str, max: usize| {
        !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_digit())
    };
    if !ok(whole, 7) || !ok(fraction, 1) {
        return None;
    }
    let magnitude = whole.parse::<i32>().ok()? * 10 + fraction.parse::<i32>().ok()?;
    Some(if negative { -magnitude } else { magnitude })
}

fn plain(t: i32) -> String {
    display_ticks(t).trim_start_matches('+').to_owned()
}

const HINT: Color32 = Color32::from_rgb(214, 220, 228);

/// Format exact ticks in the editor’s displayed elevation units.
pub fn display_ticks(t: i32) -> String {
    let sign = match t.signum() {
        1 => "+",
        -1 => "-",
        _ => "",
    };
    let m = t.unsigned_abs();
    let unit = crate::elevation::TICKS_PER_UNIT as u32;
    match m % unit {
        0 => format!("{sign}{}", m / unit),
        frac if frac.is_multiple_of(10) => format!("{sign}{}.{}", m / unit, frac / 10),
        frac => format!("{sign}{}.{frac:02}", m / unit),
    }
}

fn bar(a: Pos2, b: Pos2, width: f32) -> Rect {
    let half = if a.x == b.x {
        vec2(width / 2., 0.)
    } else {
        vec2(0., width / 2.)
    };
    Rect::from_two_pos(a, b).expand2(half)
}

/// Where and how strongly the reference draws this frame, shared by both passes so its fill
/// and its edges can't drift apart.
struct Placement {
    /// Opacity as a fraction.
    alpha: f32,
    /// The offset across, in cells.
    shift: [i64; 2],
    /// The part of the active Map View in sight.
    seen: Rect,
    frame: Rect,
    view: crate::canvas::View,
}

impl Placement {
    fn new(settings: &Settings, frame: Rect, view: crate::canvas::View, visible: Rect) -> Self {
        Self {
            alpha: f32::from(settings.opacity.min(100)) / 100.,
            shift: [i64::from(settings.offset.x), i64::from(settings.offset.z)],
            seen: visible,
            frame,
            view,
        }
    }

    fn world(&self, [x, z]: [i64; 2]) -> Pos2 {
        pos2((x + self.shift[0]) as f32, (z + self.shift[1]) as f32)
    }

    fn to_screen(&self, p: Pos2) -> Pos2 {
        self.view.to_screen(self.frame, p)
    }

    fn visible_hatches(&self, [[first, z], [end, _]]: [[i64; 2]; 2]) -> impl Iterator<Item = i64> {
        // Keep the phase in reference cells even though the clip is in active cells.
        let from = first.max((self.seen.min.x.floor() as i64).saturating_sub(self.shift[0]));
        let to = end.min((self.seen.max.x.ceil() as i64).saturating_sub(self.shift[0]));
        hatch_columns(from, to, z)
    }
}

/// A straight line of `width` points at any angle.
fn segment(mesh: &mut Mesh, a: Pos2, b: Pos2, width: f32, color: Color32) {
    let along = b - a;
    if along.length_sq() == 0. {
        return;
    }
    let across = along.normalized().rot90() * (width / 2.);
    let base = mesh.vertices.len() as u32;
    for p in [a - across, a + across, b + across, b - across] {
        mesh.colored_vertex(p, color);
    }
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
}

fn hatch_columns(from: i64, to: i64, z: i64) -> impl Iterator<Item = i64> {
    let skip = (from ^ z) & 1;
    (from.saturating_add(skip)..to).step_by(2)
}

fn solid(mesh: &mut Mesh, a: Pos2, b: Pos2, width: f32, color: Color32) {
    mesh.add_colored_rect(bar(a, b, width), color);
}

/// Dashes of a quarter cell, so they line up with the grid. Below 8 points per cell they would
/// blur into noise, so the line is drawn thin and solid. `zoom` 0 means fine dots at any zoom.
fn dashed(mesh: &mut Mesh, a: Pos2, b: Pos2, width: f32, color: Color32, zoom: f32) {
    dashed_in(mesh, a, b, width, color, zoom, None);
}

fn dashed_in(
    mesh: &mut Mesh,
    a: Pos2,
    b: Pos2,
    width: f32,
    color: Color32,
    zoom: f32,
    clip: Option<Rect>,
) {
    let length = a.distance(b);
    let dash = if zoom == 0. { 3. } else { zoom * 0.25 };
    if (zoom != 0. && zoom < 8.) || length <= dash {
        let (a, b) = if let Some(clip) = clip {
            (a.clamp(clip.min, clip.max), b.clamp(clip.min, clip.max))
        } else {
            (a, b)
        };
        solid(mesh, a, b, (width * 0.6).max(1.), color);
        return;
    }
    let (start, end) = clip.map_or((0., length), |clip| {
        if a.y == b.y {
            (clip.min.x - a.x, clip.max.x - a.x)
        } else {
            (clip.min.y - a.y, clip.max.y - a.y)
        }
    });
    let first = (start.max(0.) / dash).floor() as usize & !1;
    let last = (end.min(length) / dash).ceil() as usize;
    for i in (first..last).step_by(2) {
        let from = i as f32 * dash / length;
        let to = ((i + 1) as f32 * dash / length).min(1.);
        solid(mesh, a.lerp(b, from), a.lerp(b, to), width, color);
    }
}

#[cfg(test)]
mod tests;
