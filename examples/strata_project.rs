//! cargo run --example strata_project -- NEW_DIR
//!
//! Saves two floors of one building as maps 1 (B2F Cistern) and 2 (B1F Gallery), and a room on
//! 3 m cells as map 3, for read-only comparison overlays. Compare B2F with B1F, raised 4 levels
//! so B1F's floor sits on B2F's stair landing, from the desktop folder with:
//! cargo run -- NEW_DIR --map 1 --elevation 4 --compare 2 --compare-offset 0,0,4

#[cfg(not(target_family = "wasm"))]
#[path = "../fixtures/strata.rs"]
mod strata;

#[cfg(not(target_family = "wasm"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use bdrpg::project::Project;
    use std::path::PathBuf;

    let mut args = std::env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err("Usage: strata_project NEW_DIR".into());
    };
    let directory = PathBuf::from(path);
    let mut project = Project::default();
    project.add_map("B2F Cistern".into(), strata::b2f())?;
    project.add_map("B1F Gallery".into(), strata::b1f())?;
    project.add_map("Survey Annex".into(), strata::annex())?;
    std::fs::create_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    project.save(&directory)?;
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
