//! Write a new project holding one filled square map with exterior walls, for editor benches.
//! cargo run --release --example dense_project -- NEW_DIR [SIZE]  (SIZE defaults to 128)
#[cfg(not(target_family = "wasm"))]
#[path = "../fixtures/dense.rs"]
mod dense;

use std::process::ExitCode;

#[cfg(target_family = "wasm")]
fn run() -> Result<(), String> {
    Err("projects are native only".into())
}

#[cfg(not(target_family = "wasm"))]
fn run() -> Result<(), String> {
    use bdrpg::project::Project;
    use std::path::PathBuf;

    let mut args = std::env::args_os().skip(1);
    let directory = PathBuf::from(args.next().ok_or("Usage: dense_project NEW_DIR [SIZE]")?);
    let size: i32 = match args.next() {
        Some(arg) => arg
            .to_str()
            .and_then(|arg| arg.parse().ok())
            .filter(|&size| (1..=1024).contains(&size))
            .ok_or("SIZE must be a whole number from 1 to 1024")?,
        None => 128,
    };
    let mut project = Project::default();
    project
        .add_map(format!("Dense {size}x{size}"), dense::map(size))
        .map_err(|e| e.to_string())?;
    std::fs::create_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    project.save(&directory).map_err(|e| e.to_string())?;
    println!(
        "Created {} with map 1 (Dense {size}x{size})",
        directory.display()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
