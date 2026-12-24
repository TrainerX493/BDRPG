//! cargo run --example strata_project -- NEW_DIR
//!
//! Saves two floors of one building as maps 1 (B2F Cistern) and 2 (B1F Gallery), and a room on
//! 3 m cells as map 3, for read-only comparison overlays. Compare B2F with B1F, raised 4 levels
//! so B1F's floor sits on B2F's ramp landing, from the desktop folder with:
//! cargo run -- NEW_DIR --map 1 --elevation 4 --compare 2 --compare-offset 0,0,4

#[cfg(not(target_family = "wasm"))]
#[path = "../fixtures/strata.rs"]
pub(crate) mod strata;

#[cfg(not(target_family = "wasm"))]
pub fn create_strata(
    directory: &std::path::Path,
) -> Result<bdrpg::storage::SaveReport, bdrpg::storage::SaveError> {
    let mut project = bdrpg::project::Project::default();
    project
        .add_map("B2F Cistern".into(), strata::b2f())
        .expect("a free map ID");
    project
        .add_map("B1F Gallery".into(), strata::b1f())
        .expect("a free map ID");
    project
        .add_map("Survey Annex".into(), strata::annex())
        .expect("a free map ID");
    project.create_new(directory)
}

#[cfg(all(not(target_family = "wasm"), not(test)))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::path::PathBuf;

    let mut args = std::env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err("Usage: strata_project NEW_DIR".into());
    };
    let directory = PathBuf::from(path);
    let report =
        create_strata(&directory).map_err(|err| format!("{}: {err}", directory.display()))?;
    println!(
        "Created {} with maps 1 (B2F Cistern), 2 (B1F Gallery) and 3 (Survey Annex)",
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
