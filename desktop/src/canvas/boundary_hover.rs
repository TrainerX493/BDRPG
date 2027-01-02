//! Read-only Wall/Door hover readout of the current authored and compiled boundary.
use super::floor_hover::{connection, hover_cell, valid_hover_point};
use super::{display_elevation, nearest_edge, refused, Edge, Elevation, Plan, Rect, Session, Vec2};
use bdrpg::dungeon::{Boundary, BoundaryKind};
use bdrpg::metrics::{Dimensions, MAX_DIMENSION_MM};
use bdrpg::navigation::PlanBoundary;
use bevy_egui::egui::Pos2;
use editor_model::{editable_elevation, Tool};

/// The compiler constructs the vertical faces in whole tenths of a millimeter
/// and converts them to meters for rendering. Even the maximum authored
/// elevation and height total less than 3.3e10 mm10, so recovering the integer
/// is exact within rounding error. Require that exact compiler representation,
/// rather than invent a height for other geometry.
fn compiled_mm10(meters: f64) -> Option<i64> {
    let bound = i64::from(Elevation::MIN_TENTHS).abs() * i64::from(MAX_DIMENSION_MM)
        + 10 * i64::from(MAX_DIMENSION_MM);
    let mm10 = (meters * 10_000.).round();
    if !mm10.is_finite() || mm10.abs() > bound as f64 {
        return None;
    }
    let mm10 = mm10 as i64;
    (meters == (mm10 as f64 / 10.) / 1000.).then_some(mm10)
}

/// The editor's floor scale when the metric length lands on a hundredth of
/// that scale; otherwise retain the actual metric value, not rounded ticks.
fn units(dims: Dimensions, mm10: i64) -> String {
    let step = i64::from(dims.elevation_mm);
    if step > 0 && mm10 % step == 0 {
        let ticks = mm10 / step;
        let sign = if ticks < 0 { "-" } else { "" };
        let ticks = ticks.unsigned_abs();
        let mut text = format!("{sign}{}.{}", ticks / 100, (ticks % 100) / 10);
        if !ticks.is_multiple_of(10) {
            text.push(char::from(b'0' + (ticks % 10) as u8));
        }
        text
    } else {
        let sign = if mm10 < 0 { "-" } else { "" };
        let mm10 = mm10.unsigned_abs();
        format!("{sign}{}.{:04} m", mm10 / 10_000, mm10 % 10_000)
    }
}

/// All actual jambs (or the whole wall) share one flat compiled top. A
/// third Door block is the lintel; absent it we cannot claim an actual
/// finite opening clearance. Preview's sloping visual trim is separate.
fn compiled_heights(plan: &PlanBoundary, base: i64) -> Option<(i64, Option<i64>)> {
    let jambs = match plan.boundary.kind {
        BoundaryKind::Wall if plan.blocks.len() == 1 => 1,
        BoundaryKind::Door if matches!(plan.blocks.len(), 2 | 3) => 2,
        _ => return None,
    };
    let top = compiled_mm10(plan.blocks.first()?.max[1])?;
    if top <= base
        || plan.blocks[..jambs].iter().any(|block| {
            compiled_mm10(block.min[1]) != Some(base) || compiled_mm10(block.max[1]) != Some(top)
        })
    {
        return None;
    }
    let lintel = if let Some(block) = plan.blocks.get(jambs) {
        let bottom = compiled_mm10(block.min[1])?;
        if bottom <= base || bottom >= top || compiled_mm10(block.max[1]) != Some(top) {
            return None;
        }
        Some(bottom)
    } else {
        None
    };
    Some((top, lintel))
}

fn compiled_details(session: &Session, edge: Edge, boundary: Boundary) -> Option<String> {
    let dims = session.map().dungeon().dimensions();
    let base = i64::from(edge.level().tenths()) * i64::from(dims.elevation_mm);
    let label = format!(
        "{:?} #{} · Base {}",
        boundary.kind,
        boundary.id.0,
        display_elevation(edge.level())
    );
    let plans = session.compiled().boundaries();
    let plan = plans
        .binary_search_by_key(&edge, |plan| plan.edge)
        .ok()
        .map(|i| &plans[i])
        .filter(|plan| plan.boundary == boundary)?;
    if boundary.kind == BoundaryKind::Opening {
        return plan
            .blocks
            .is_empty()
            .then(|| format!("{label} · No solid"));
    }
    let (top, lintel) = compiled_heights(plan, base)?;
    let nominal = i64::from(dims.wall_height_mm) * 10;
    if top - base > nominal {
        return None;
    }
    let height_name = if boundary.kind == BoundaryKind::Door {
        "Frame"
    } else {
        "Height"
    };
    let cap = if top - base < nominal { " capped" } else { "" };
    let mut text = format!(
        "{label} · {height_name} {} (map {}) · Compiled top {}{cap}",
        units(dims, top - base),
        units(dims, nominal),
        units(dims, top)
    );
    if boundary.kind == BoundaryKind::Door {
        text.push_str(&format!(
            " · Opening setting {} from highest joined floor (or base) · {}",
            units(dims, i64::from(dims.door_height_mm) * 10),
            lintel.map_or_else(
                || "No lintel".to_owned(),
                |bottom| format!("Lintel starts {}", units(dims, bottom))
            )
        ));
    }
    Some(text)
}

impl Plan {
    pub(super) fn boundary_hover_label(
        &self,
        session: &Session,
        point: (f32, f32),
        brush: Elevation,
    ) -> Option<String> {
        if !valid_hover_point(point) {
            return None;
        }
        // Plan.walls is the same canonical/drawn edge ranking as the map.
        // The exact brush edge ranks first when present in the visible band.
        let actual = nearest_edge(point, brush);
        let index = self
            .walls
            .binary_search_by_key(&actual.endpoints(), |(edge, _)| edge.endpoints())
            .ok()?;
        let (edge, kind) = self.walls[index];
        let map = session.map().dungeon();
        let boundary = *map.boundaries().get(&edge)?;
        if boundary.kind != kind || (edge != actual && map.boundaries().contains_key(&actual)) {
            return None;
        }
        let (cell, side) = hover_cell(point, edge.level());
        if cell.edge(side) != edge {
            return None;
        }
        let endpoint = map.at(cell).map(|id| (id, side)).or_else(|| {
            cell.neighbor(side)
                .and_then(|other| map.at(other))
                .map(|id| (id, side.opposite()))
        });
        let mut text = compiled_details(session, edge, boundary)?;
        if edge != actual {
            text = format!(
                "Visible {text} · No boundary at brush {}",
                display_elevation(brush)
            );
        } else if matches!(
            (session.tool, kind),
            (Tool::Wall, BoundaryKind::Door | BoundaryKind::Opening)
                | (Tool::Door, BoundaryKind::Wall | BoundaryKind::Opening)
        ) {
            text.push_str(&format!(" · Brush {:?}", session.tool));
        }
        if !editable_elevation(brush) {
            text.push_str(" · Read-only brush elevation");
        }
        if let Some((id, side)) = endpoint {
            text.push_str(" · ");
            text.push_str(&connection(session, id, side));
        } else {
            text.push_str(" · No exact endpoint");
        }
        if let Some(error) = session.refusal_at(point, brush) {
            text = format!("{} · {text}", refused(error));
        }
        Some(text)
    }
}

/// Unlike the Floor fallback, never obscure a boundary or reserved caption
/// to show the additional read-only boundary details.
pub(super) fn clear_boundary_label(
    clip: Rect,
    target: Rect,
    pos: Pos2,
    size: Vec2,
    reserved: &[Rect],
) -> bool {
    let background = Rect::from_min_size(pos, size).expand(4.);
    clip.contains_rect(background)
        && !target.intersects(background)
        && reserved.iter().all(|rect| !rect.intersects(background))
}

#[cfg(test)]
mod tests;
