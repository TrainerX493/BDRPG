use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit};
use bdrpg::spatial::Side;

pub fn with_authored_perimeter(map: &Dungeon) -> Dungeon {
    let mut next = map.next_boundary_id().expect("demo boundary IDs").0;
    let mut edits = vec![Edit::SetExteriorWalls(false)];
    for (&floor, &cell) in map.floors().iter() {
        for side in Side::ALL {
            // These demo plans outline each level separately and author their stair openings.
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
