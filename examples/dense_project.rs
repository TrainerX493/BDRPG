//! Write a new project holding one filled square map with exterior walls, for editor benches.
//! cargo run --release --example dense_project -- NEW_DIR [SIZE] [--reference]
//! SIZE defaults to 128. --reference adds the same map again as map 2, to bench a comparison.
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

    let usage = "Usage: dense_project NEW_DIR [SIZE] [--reference]";
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let reference = args.last().is_some_and(|arg| arg == "--reference");
    if reference {
        args.pop();
    }
    let mut args = args.into_iter();
    let directory = PathBuf::from(args.next().ok_or(usage)?);
    let size: i32 = match args.next() {
        Some(arg) => arg
            .to_str()
            .and_then(|arg| arg.parse().ok())
            .filter(|&size| (1..=1024).contains(&size))
            .ok_or("SIZE must be a whole number from 1 to 1024")?,
        None => 128,
    };
    if args.next().is_some() {
        return Err(usage.into());
    }
    let mut project = Project::default();
    project
        .add_map(format!("Dense {size}x{size}"), dense::map(size))
        .map_err(|e| e.to_string())?;
    if reference {
        project
            .add_map(format!("Dense {size}x{size} reference"), dense::map(size))
            .map_err(|e| e.to_string())?;
    }
    std::fs::create_dir(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
    project.save(&directory).map_err(|e| e.to_string())?;
    let second = if reference {
        format!(" and map 2 (Dense {size}x{size} reference)")
    } else {
        String::new()
    };
    println!(
        "Created {} with map 1 (Dense {size}x{size}){second}",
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
