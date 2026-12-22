//! cargo run --example strata_project -- NEW_DIR  (Linux)
//!
//! Saves two floors of one building as maps 1 (B2F Cistern) and 2 (B1F Gallery), and a room on
//! 3 m cells as map 3, for read-only comparison overlays. Compare B2F with B1F, raised 4 levels
//! so B1F's floor sits on B2F's ramp landing, from the desktop folder with:
//! cargo run -- NEW_DIR --map 1 --elevation 4 --compare 2 --compare-offset 0,0,4

#[cfg(not(target_family = "wasm"))]
#[path = "../fixtures/strata.rs"]
pub(crate) mod strata;

#[cfg(not(target_family = "wasm"))]
fn modern_cistern() -> bdrpg::dungeon::Dungeon {
    use bdrpg::dungeon::{Edit, TransitionId};
    use bdrpg::spatial::Cell;

    // Start with the unchanged historical fixture, so the existing authored
    // floors and all seven boundaries keep their identities. The two rises
    // are 1.5 m each, below the ordinary neighbor allowance; auto walls and
    // the existing intentional openings determine the sides.
    let legacy = strata::b2f();
    let foot = legacy
        .at(Cell::new(
            strata::STAIR_FOOT.0,
            strata::STAIR_FOOT.1,
            strata::B2F_BASE,
        ))
        .expect("Cistern foot");
    let middle = legacy.next_node_id().expect("Cistern middle ID");
    legacy
        .edited(&[
            Edit::RemoveTransition(TransitionId(1)),
            Edit::RemoveTransition(TransitionId(2)),
            // The intermediate authored level -2 corresponds to toolbar -0.2.
            Edit::Paint(middle, Cell::new(13, 9, -2)),
            Edit::SetSmoothUphill(foot, true),
            Edit::SetSmoothUphill(middle, true),
        ])
        .expect("valid Cistern ordinary ramp replacement")
}

#[cfg(not(target_family = "wasm"))]
pub fn create_strata(directory: &std::path::Path) -> Result<(), bdrpg::storage::CreateError> {
    use bdrpg::project::Project;
    use bdrpg::storage::CreateError;

    let mut project = Project::default();
    project
        .add_map("B2F Cistern".into(), modern_cistern())
        .map_err(CreateError::NotCreated)?;
    project
        .add_map("B1F Gallery".into(), strata::b1f())
        .map_err(CreateError::NotCreated)?;
    project
        .add_map("Survey Annex".into(), strata::annex())
        .map_err(CreateError::NotCreated)?;
    // Smooth needs cardinal v3; publish the fresh marked copy directly. An
    // occupied folder is never overwritten and a sync warning means the
    // complete copy exists, not that creation was refused.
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
        return Err("Usage: strata_project NEW_DIR".into());
    };
    let directory = PathBuf::from(path);
    create_strata(&directory).map_err(|err| format!("{}: {err}", directory.display()))?;
    println!(
        "Created {} with maps 1 (B2F Cistern), 2 (B1F Gallery) and 3 (Survey Annex)",
        directory.display()
    );
    Ok(())
}

#[cfg(target_family = "wasm")]
fn main() -> Result<(), &'static str> {
    Err("projects are native only")
}
