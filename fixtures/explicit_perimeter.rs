// Fixture authoring only: write the selected exterior geometry as ordinary
// saved Wall records. No origin is retained and compile/record decoding don't
// call this helper. The reach is explicit for parameterized route scenarios.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit};
use bdrpg::spatial::Side;
use std::collections::BTreeMap;

pub fn with_perimeter(map: &Dungeon, reach_ticks: u32) -> Dungeon {
    let mut missing = BTreeMap::new();
    for (&id, &cell) in map.floors().iter() {
        for side in Side::ALL {
            let edge = cell.edge(side);
            if !map.boundaries().contains_key(&edge)
                && cell
                    .neighbor(side)
                    .is_none_or(|next| map.floors_within_ticks(next, reach_ticks).next().is_none())
            {
                missing.insert(edge, (id, side));
            }
        }
    }
    if missing.is_empty() {
        return map.clone();
    }
    let first = map.next_boundary_id().expect("fixture boundary IDs").0;
    let edits: Vec<_> = missing
        .into_values()
        .enumerate()
        .map(|(offset, (floor, side))| {
            Edit::SetBoundary(
                floor,
                side,
                Boundary {
                    id: BoundaryId(
                        first
                            .checked_add(offset as u64)
                            .expect("fixture boundary IDs"),
                    ),
                    kind: BoundaryKind::Wall,
                },
            )
        })
        .collect();
    map.edited(&edits)
        .expect("valid explicit fixture perimeter")
}
