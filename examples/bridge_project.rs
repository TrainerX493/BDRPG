//! cargo run --example bridge_project -- NEW_DIR
//!
//! Creates the Culvert Crossing project as map 1. Walk under the bridge,
//! up two ramp sections and back over it with:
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

    // Painting the middle after the perimeter keeps walls off its two connections.
    let plan = painted_perimeter::with_authored_perimeter(&bridge::plan());
    let middle = NodeId(157);
    assert_eq!(plan.next_node_id(), Some(middle));
    assert_eq!(plan.next_boundary_id(), Some(BoundaryId(49)));
    plan.edited(&[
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
        Edit::SetSmoothUphill(bridge::RAMP_FOOT, true),
        Edit::SetSmoothUphill(middle, true),
    ])
    .expect("valid Culvert Crossing")
}

#[cfg(not(target_family = "wasm"))]
pub fn create_bridge(
    directory: &std::path::Path,
) -> Result<bdrpg::storage::SaveReport, bdrpg::storage::SaveError> {
    let mut project = bdrpg::project::Project::default();
    project
        .add_map("Culvert Crossing".into(), culvert_crossing())
        .expect("a free map ID");
    project.create_new(directory)
}

#[cfg(all(not(target_family = "wasm"), not(test)))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::path::PathBuf;

    let mut args = std::env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err("Usage: bridge_project NEW_DIR".into());
    };
    let directory = PathBuf::from(path);
    let report =
        create_bridge(&directory).map_err(|err| format!("{}: {err}", directory.display()))?;
    println!(
        "Created {} with map 1 (Culvert Crossing)",
        directory.display()
    );
    if let Some(err) = report.unsynced {
        eprintln!("warning: the disk may not hold it yet: {err}");
    }
    Ok(())
}

#[cfg(target_family = "wasm")]
fn main() -> Result<(), &'static str> {
    Err("projects are native only")
}
