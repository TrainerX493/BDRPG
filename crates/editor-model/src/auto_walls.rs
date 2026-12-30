//! The brush's automatic boundary edits are part of the floor transaction, not
//! a compile-time effect. Derive them from the entire final floor batch.

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId};
use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
use bdrpg::spatial::{Cell, Edge, Side};
use std::collections::{BTreeMap, BTreeSet};

fn has_neighbor(map: &Dungeon, cell: Cell, side: Side) -> bool {
    cell.neighbor(side).is_some_and(|neighbor| {
        map.floors_within_ticks(neighbor, DEFAULT_ORDINARY_STEP_TICKS)
            .next()
            .is_some()
    })
}

fn can_join(boundary: &Boundary) -> bool {
    // Doors and explicit Openings are never joined away. When wall attachments
    // exist, a wall carrying one must also remain.
    boundary.kind == BoundaryKind::Wall
}

/// Hover only needs the full wall plan for a possible allocation failure.
/// Each edited floor can affect itself and the bounded range of levels in
/// each of four neighboring columns; at most four walls per affected floor.
pub(crate) fn may_exhaust(map: &Dungeon, brush: &[Edit]) -> bool {
    if !map.exterior_walls() {
        return false;
    }
    let touched: u128 = brush
        .iter()
        .map(|edit| match edit {
            Edit::Paint(..) | Edit::Erase(..) => 1,
            Edit::MoveFloorElevations(ids, _) => ids.len() as u128,
            _ => 0,
        })
        .sum();
    let levels = 2 * u128::from(DEFAULT_ORDINARY_STEP_TICKS) + 1;
    let upper_bound = touched * 4 * (1 + 4 * levels);
    let available = map
        .next_boundary_id()
        .map_or(0, |id| u128::from(u64::MAX - id.0) + 1);
    available < upper_bound
}

/// Extend an ordinary floor/fill/erase brush batch with explicit boundary edits.
/// Do not apply this to arbitrary commands (e.g. import, Paste or Finish-only).
pub(crate) fn edits(before: &Dungeon, brush: &[Edit]) -> Result<Vec<Edit>, EditError> {
    let mut changed = BTreeSet::new();
    for edit in brush {
        match edit {
            Edit::Paint(id, _) | Edit::Erase(id) => {
                changed.insert(*id);
            }
            Edit::MoveFloorElevations(ids, _) => changed.extend(ids.iter().copied()),
            _ => {}
        }
    }
    if changed.is_empty() {
        // An exact repaint may change a finish, but never backfills or joins.
        return Ok(Vec::new());
    }

    // Include every floor operation and PaintFinish before choosing boundaries.
    // This also catches conflicts in moves before we allocate any boundary IDs.
    let after = before.edited(brush)?;
    changed.retain(|id| before.floors().get(id) != after.floors().get(id));

    let mut joins = BTreeMap::<Edge, (NodeId, Side)>::new();
    for &id in &changed {
        let Some(&cell) = after.floors().get(&id) else {
            continue;
        };
        for side in Side::ALL {
            // Both endpoints must uniquely match, before walls and clearance.
            // This is the same structural pair used for painting a Step/Ramp.
            let Some(to) = after.finish_neighbor(id, side) else {
                continue;
            };
            if before.finish_neighbor(id, side) == Some(to) {
                // An existing pair (including a grouped elevation move) keeps
                // its authored walls. Only newly shared faces are joined.
                continue;
            }
            let other = after.floors()[&to];
            for (node, face, edge) in [
                (id, side, cell.edge(side)),
                (to, side.opposite(), other.edge(side.opposite())),
            ] {
                if after.boundaries().get(&edge).is_some_and(can_join) {
                    joins.entry(edge).or_insert((node, face));
                }
            }
        }
    }

    // Joining newly shared walls is independent of the new-wall setting.
    let mut edits: Vec<_> = joins
        .into_values()
        .map(|(id, side)| Edit::ClearBoundary(id, side))
        .collect();
    if !after.exterior_walls() {
        return Ok(edits);
    }

    // Only a changed floor or a surviving neighbor of its former position
    // can have a newly exposed side. Use the column index, not a map-wide scan.
    let mut affected = changed.clone();
    for &id in &changed {
        if let Some(&old) = before.floors().get(&id) {
            for neighbor in Side::ALL.into_iter().filter_map(|side| old.neighbor(side)) {
                affected.extend(
                    before
                        .floors_within_ticks(neighbor, DEFAULT_ORDINARY_STEP_TICKS)
                        .map(|(_, other)| other),
                );
            }
        }
    }

    let mut walls = BTreeMap::<Edge, (NodeId, Side)>::new();
    for id in affected {
        let Some(&cell) = after.floors().get(&id) else {
            continue;
        };
        for side in Side::ALL {
            let edge = cell.edge(side);
            if after.boundaries().contains_key(&edge) || has_neighbor(&after, cell, side) {
                continue;
            }
            // Painting a new or relocated floor may wall its exposed sides.
            // For an unchanged survivor, require an actual loss of adjacency;
            // an old gap elsewhere remains a gap, even with Auto Wall enabled.
            if changed.contains(&id) || has_neighbor(before, cell, side) {
                walls.entry(edge).or_insert((id, side));
            }
        }
    }

    // Canonical edge order makes IDs independent of drag direction. No partial
    // plan escapes on exhaustion, and the complete edit commits as one batch.
    let mut next = after.next_boundary_id().map(|id| id.0);
    for (id, side) in walls.into_values() {
        let fresh = next.ok_or(EditError::IdExhausted)?;
        next = fresh.checked_add(1);
        edits.push(Edit::SetBoundary(
            id,
            side,
            Boundary {
                id: BoundaryId(fresh),
                kind: BoundaryKind::Wall,
            },
        ));
    }
    Ok(edits)
}
