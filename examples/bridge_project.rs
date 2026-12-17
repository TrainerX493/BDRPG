//! cargo run --example bridge_project -- NEW_DIR
//!
//! Saves Culvert Crossing as map 1. Walk under the bridge, up the stairs and back over it with:
//! cargo run --example walk -- project NEW_DIR 1 32 33 34 35 36 37 38 39 119 118 117 116 115 125 135 145 155

#[cfg(not(target_family = "wasm"))]
#[path = "../fixtures/bridge.rs"]
mod bridge;

#[cfg(not(target_family = "wasm"))]
#[path = "support/painted_perimeter.rs"]
mod painted_perimeter;

#[cfg(not(target_family = "wasm"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use bdrpg::project::Project;
    use std::path::PathBuf;

    let mut args = std::env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        return Err("Usage: bridge_project NEW_DIR".into());
    };
    let directory = PathBuf::from(path);
    let mut project = Project::default();
    project.add_map(
        "Culvert Crossing".into(),
        painted_perimeter::with_authored_perimeter(&bridge::map()),
    )?;
    std::fs::create_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    project.save(&directory)?;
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
