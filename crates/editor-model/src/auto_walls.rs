//! The brush's automatic boundary edits are part of the floor transaction, not
//! a compile-time effect. Derive them from the entire final floor batch.

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId};
use bdrpg::navigation::DEFAULT_ORDINARY_STEP_TICKS;
use bdrpg::spatial::{Cell, Edge, Side};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

fn has_neighbor(map: &Dungeon, cell: Cell, side: Side) -> bool {
    cell.neighbor(side).is_some_and(|neighbor| {
        map.floors_within_ticks(neighbor, DEFAULT_ORDINARY_STEP_TICKS)
            .next()
            .is_some()
    })
}

/// Whether these same two floors were already near on this side before the
/// brush. A new stacked choice must not make an old relationship retroactively
/// join, even if its former reciprocal uniqueness has changed.
fn were_near(map: &Dungeon, from: NodeId, to: NodeId, side: Side) -> bool {
    let (Some(&a), Some(&b)) = (map.floors().get(&from), map.floors().get(&to)) else {
        return false;
    };
    a.neighbor(side).is_some_and(|adjacent| {
        (adjacent.x, adjacent.z) == (b.x, b.z)
            && a.level.tenths().abs_diff(b.level.tenths()) <= DEFAULT_ORDINARY_STEP_TICKS
    })
}

fn can_join(boundary: &Boundary) -> bool {
    // Doors and explicit Openings are never joined away. When wall attachments
    // exist, a wall carrying one must also remain.
    boundary.kind == BoundaryKind::Wall
}

#[derive(Clone, Copy)]
struct SideClaim {
    edge: Edge,
    owner: NodeId,
    side: Side,
    boundary: Boundary,
}

/// A grouped ordinary Floor stroke may bring several saved sides to the same
/// edge, including a side already at the destination. Decide every collision
/// from the original supporters before clearing any losing Wall. The kernel's
/// raw MoveFloorElevations remains strict; only this authoring batch gets
/// explicit ClearBoundary edits before its one grouped move.
pub(crate) fn normalize_floor_moves<'a>(
    before: &Dungeon,
    brush: &'a [Edit],
) -> Result<Cow<'a, [Edit]>, EditError> {
    let Some((index, ids, elevation)) = brush.iter().enumerate().find_map(|(index, edit)| {
        if let Edit::MoveFloorElevations(ids, elevation) = edit {
            Some((index, ids, *elevation))
        } else {
            None
        }
    }) else {
        return Ok(Cow::Borrowed(brush));
    };
    // Ordinary Floor builds one group following its new floors, and appends
    // PaintFinish only at commit. Do not normalize a different edit protocol.
    if !brush[..index]
        .iter()
        .all(|edit| matches!(edit, Edit::Paint(..)))
        || !brush[index + 1..]
            .iter()
            .all(|edit| matches!(edit, Edit::PaintFinish(..)))
    {
        return Ok(Cow::Borrowed(brush));
    }

    let painted: BTreeSet<_> = brush[..index]
        .iter()
        .filter_map(|edit| match edit {
            Edit::Paint(_, cell) => Some(*cell),
            _ => None,
        })
        .collect();
    let mut seen = BTreeSet::new();
    let mut moves = BTreeMap::new();
    let mut destinations = BTreeSet::new();
    for &id in ids {
        if !seen.insert(id) {
            return Err(EditError::DuplicateNode(id));
        }
        let &old = before.floors().get(&id).ok_or(EditError::MissingNode(id))?;
        if old.level == elevation {
            continue;
        }
        let to = Cell {
            level: elevation,
            ..old
        };
        if before.at(to).is_some() || painted.contains(&to) || !destinations.insert(to) {
            return Err(EditError::Occupied(to));
        }
        moves.insert(id, (old, to));
    }

    let mut carried = BTreeSet::new();
    let mut claims = BTreeMap::<Edge, Vec<SideClaim>>::new();
    for (&id, &(old, to)) in &moves {
        for side in Side::ALL {
            let edge = old.edge(side);
            let Some(&boundary) = before.boundaries().get(&edge) else {
                continue;
            };
            // The same shared record can be seen from both moving floors.
            // It is carried only when there is no original nonmoving supporter.
            if old
                .neighbor(side)
                .and_then(|cell| before.at(cell))
                .is_some_and(|neighbor| !moves.contains_key(&neighbor))
                || !carried.insert(edge)
            {
                continue;
            }
            let target = to.edge(side);
            let group = claims.entry(target).or_default();
            if let Some(&stationary) = before
                .boundaries()
                .get(&target)
                .filter(|_| group.is_empty())
            {
                // The moving destination is empty ahead of the move; the
                // other original supporter is the only possible owner of
                // a stationary saved side at this edge.
                let owner = to
                    .neighbor(side)
                    .and_then(|cell| before.at(cell))
                    .ok_or(EditError::EdgeOccupied(target))?;
                group.push(SideClaim {
                    edge: target,
                    owner,
                    side: side.opposite(),
                    boundary: stationary,
                });
            }
            group.push(SideClaim {
                edge,
                owner: id,
                side,
                boundary,
            });
        }
    }

    let mut losers = BTreeMap::new();
    for (target, group) in claims {
        if group.len() <= 1 {
            continue;
        }
        // A Door or explicit Opening cannot be silently retired. Two of
        // them have no safe automatic choice, even if their kinds match.
        let mut protected = group.iter().filter(|claim| !can_join(&claim.boundary));
        let protected_winner = protected.next();
        if protected.next().is_some() {
            return Err(EditError::EdgeOccupied(target));
        }
        let winner = protected_winner
            .unwrap_or_else(|| group.iter().min_by_key(|claim| claim.boundary.id).unwrap());
        for claim in &group {
            if claim.edge != winner.edge {
                losers.insert(claim.edge, (claim.owner, claim.side));
            }
        }
    }
    if losers.is_empty() {
        return Ok(Cow::Borrowed(brush));
    }
    // A later group's refusal never exposes an earlier group's losing side.
    // Canonical original edge order and exact owner/side records keep both
    // source retirement and the grouped transfer independent of stroke order.
    let mut normalized = Vec::with_capacity(brush.len() + losers.len());
    normalized.extend_from_slice(&brush[..index]);
    normalized.extend(
        losers
            .into_values()
            .map(|(id, side)| Edit::ClearBoundary(id, side)),
    );
    normalized.extend_from_slice(&brush[index..]);
    Ok(Cow::Owned(normalized))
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
    plan(before, brush, &BTreeSet::new())
}

/// A confirmed Cut/Delete is the same floor removal as Erase, except that any
/// exact side explicitly picked for deletion must stay deleted, even when its
/// surviving neighbor is newly exposed. The distinction is specific to the
/// selection's raw ClearBoundary commands, not internal move normalization.
pub(crate) fn removal_edits(before: &Dungeon, removal: &[Edit]) -> Result<Vec<Edit>, EditError> {
    let explicitly_removed = removal
        .iter()
        .filter_map(|edit| match *edit {
            Edit::ClearBoundary(id, side) => before.floors().get(&id).map(|cell| cell.edge(side)),
            _ => None,
        })
        .collect();
    plan(before, removal, &explicitly_removed)
}

fn plan(
    before: &Dungeon,
    brush: &[Edit],
    explicitly_removed: &BTreeSet<Edge>,
) -> Result<Vec<Edit>, EditError> {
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
            let Some(adjacent) = cell.neighbor(side) else {
                continue;
            };
            // Open all newly related near floors on this side, including a
            // stack. This is a structural authoring rule, not route selection
            // or an assertion that a Step/Ramp can be painted unambiguously.
            for (other, to) in after.floors_within_ticks(adjacent, DEFAULT_ORDINARY_STEP_TICKS) {
                if were_near(before, id, to, side) {
                    continue;
                }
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
            if explicitly_removed.contains(&edge)
                || after.boundaries().contains_key(&edge)
                || has_neighbor(&after, cell, side)
            {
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
