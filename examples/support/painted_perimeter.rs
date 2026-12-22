use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit};
use bdrpg::spatial::Side;
use std::collections::BTreeSet;

pub fn with_authored_perimeter(map: &Dungeon) -> Dungeon {
    // These historical flight plans outline each level separately and author
    // their stair openings. This assertion checks their original physical riser
    // spacing; the current ordinary neighbor admission limit is independent.
    let levels: BTreeSet<_> = map.floors().values().map(|cell| cell.level).collect();
    let dimensions = map.dimensions();
    assert!(
        levels
            .iter()
            .zip(levels.iter().skip(1))
            .all(|(&low, &high)| !dimensions.allows_step(low, high)),
        "demo perimeter levels must be beyond the physical riser allowance"
    );

    let mut next = map.next_boundary_id().expect("demo boundary IDs").0;
    let mut edits = vec![Edit::SetExteriorWalls(false)];
    for (&floor, &cell) in map.floors().iter() {
        for side in Side::ALL {
            if cell.neighbor(side).and_then(|next| map.at(next)).is_some()
                || map.boundaries().contains_key(&cell.edge(side))
            {
                continue;
            }
            edits.push(Edit::SetBoundary(
                floor,
                side,
                Boundary {
                    id: BoundaryId(next),
                    kind: BoundaryKind::Wall,
                },
            ));
            next += 1;
        }
    }
    map.edited(&edits).expect("valid demo perimeter")
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::NodeId;
    use bdrpg::spatial::Cell;

    #[test]
    #[should_panic(expected = "demo perimeter levels must be beyond the physical riser allowance")]
    fn painted_demo_perimeter_rejects_physical_riser_levels() {
        let plan = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 1)),
            ])
            .unwrap();
        let _ = with_authored_perimeter(&plan);
    }
}
