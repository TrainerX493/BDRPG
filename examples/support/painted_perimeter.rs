use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit};
use bdrpg::spatial::Side;
use std::collections::BTreeSet;

pub fn with_authored_perimeter(map: &Dungeon) -> Dungeon {
    // Each level is outlined separately, so a wall would also close a step between
    // two. A larger step needs an authored opening, as Lantern Abbey has.
    let levels: BTreeSet<_> = map.floors().values().map(|c| c.level.tenths()).collect();
    assert!(
        levels
            .iter()
            .zip(levels.iter().skip(1))
            .all(|(&low, &high)| high - low > 10),
        "demo perimeter levels must be more than 0.1 Elevation apart"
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
    #[should_panic(expected = "demo perimeter levels must be more than 0.1 Elevation apart")]
    fn painted_demo_perimeter_rejects_levels_a_small_step_apart() {
        let plan = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 1)),
            ])
            .unwrap();
        let _ = with_authored_perimeter(&plan);
    }
}
