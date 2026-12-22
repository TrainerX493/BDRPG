//! cargo run --example bridge_project -- NEW_DIR
//!
//! Creates a fresh editable Culvert Crossing project as map 1. Walk under the bridge,
//! up two ordinary ramp sections and back over it with:
//! cargo run --example walk -- project NEW_DIR 1 32 33 34 35 36 37 38 39 157 119 118 117 116 115 125 135 145 155

#[cfg(not(target_family = "wasm"))]
#[path = "../fixtures/bridge.rs"]
pub(crate) mod bridge;

#[cfg(not(target_family = "wasm"))]
#[path = "support/painted_perimeter.rs"]
pub(crate) mod painted_perimeter;

#[cfg(not(target_family = "wasm"))]
fn culvert_crossing() -> bdrpg::dungeon::Dungeon {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Edit, NodeId};
    use bdrpg::spatial::{Cell, Side};

    // Keep the original authored perimeter and its IDs. Appending the middle
    // after it is built avoids painting a wall across its intended connections.
    // The legacy fixture remains intact for the historical flight tests.
    let plan = painted_perimeter::with_authored_perimeter(&bridge::map());
    let middle = NodeId(157);
    assert_eq!(plan.next_node_id(), Some(middle));
    assert_eq!(plan.next_boundary_id(), Some(BoundaryId(49)));
    plan.edited(&[
        Edit::RemoveTransition(bridge::UP),
        Edit::RemoveTransition(bridge::DOWN),
        Edit::Paint(middle, Cell::new(8, 2, 6)),
        Edit::SetBoundary(
            middle,
            Side::East,
            Boundary {
                id: BoundaryId(49),
                kind: BoundaryKind::Wall,
            },
        ),
        Edit::SetBoundary(
            middle,
            Side::West,
            Boundary {
                id: BoundaryId(50),
                kind: BoundaryKind::Wall,
            },
        ),
        Edit::SetSmoothUphill(bridge::STAIR_FOOT, true),
        Edit::SetSmoothUphill(middle, true),
    ])
    .expect("valid ordinary Culvert Crossing")
}

#[cfg(not(target_family = "wasm"))]
pub fn create_bridge(directory: &std::path::Path) -> Result<(), bdrpg::storage::CreateError> {
    use bdrpg::project::Project;
    use bdrpg::storage::CreateError;

    let mut project = Project::default();
    project
        .add_map("Culvert Crossing".into(), culvert_crossing())
        .map_err(CreateError::NotCreated)?;
    // A smooth map needs cardinal v3. Publish the complete editable copy to an
    // unused name; a parent-sync warning means it exists, not that creation failed.
    let (_, warning) = project
        .create_graded_copy(directory)
        .map_err(CreateError::NotCreated)?;
    warning.map_or(Ok(()), |err| Err(CreateError::CreatedButUnsynced(err)))
}

#[cfg(all(not(target_family = "wasm"), not(test)))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::path::PathBuf;

    let mut args = std::env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err("Usage: bridge_project NEW_DIR".into());
    };
    let directory = PathBuf::from(path);
    create_bridge(&directory).map_err(|err| format!("{}: {err}", directory.display()))?;
    println!(
        "Created {} with map 1 (Culvert Crossing)",
        directory.display()
    );
    Ok(())
}

#[cfg(target_family = "wasm")]
fn main() -> Result<(), &'static str> {
    Err("projects are native only")
}
