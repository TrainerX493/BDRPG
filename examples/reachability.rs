//! Report which Tile Spaces can't be reached from Start, and which can be reached but have
//! no way back to Start. Arguments select a map as in `walk`.
//!
//! See [the shared analysis](bdrpg::reachability) for the traversal assumptions and costs.
#[path = "../fixtures/cardinal.rs"]
pub mod cardinal;
#[path = "../fixtures/door_and_shortcut.rs"]
pub mod door_and_shortcut;

use bdrpg::dungeon::NodeId;
use bdrpg::navigation::{CompiledMap, FollowError};
pub use bdrpg::reachability::{analyze, Report};
use std::fmt::Write;
use std::process::ExitCode;

const USAGE: &str = "Usage: reachability project DIR MAP_ID | reachability <cardinal|archive>";

fn describe(map: &CompiledMap, id: NodeId) -> String {
    let cell = map.floors()[&id];
    let mut line = format!(
        "{} at ({}, {}) elevation {}",
        id.0, cell.x, cell.z, cell.level
    );
    if let Some(cause) = map.obstructed_floors().get(&id) {
        write!(line, ", obstructed by {cause:?}").unwrap();
    }
    line
}

/// The text the example prints for a map with a usable Start.
pub fn render(map: &CompiledMap, report: &Report) -> String {
    let mut out = format!(
        "Start at {}\nReachable: {} of {} Tile Spaces\n",
        describe(map, report.start),
        report.reachable.len(),
        map.floors().len()
    );
    for (title, ids) in [
        ("Unreachable", &report.unreachable),
        ("No way back", &report.no_way_back),
    ] {
        if ids.is_empty() {
            writeln!(out, "{title}: none").unwrap();
        } else {
            writeln!(out, "{title} ({}):", ids.len()).unwrap();
            for &id in ids {
                writeln!(out, "  {}", describe(map, id)).unwrap();
            }
        }
    }
    out
}

fn run() -> Result<String, String> {
    let mut args = std::env::args_os().skip(1);
    let map = match args.next().as_deref().and_then(|arg| arg.to_str()) {
        Some("cardinal") => cardinal::map(),
        Some("archive") => door_and_shortcut::map(),
        #[cfg(not(target_family = "wasm"))]
        Some("project") => {
            use bdrpg::project::{MapId, Project};
            let directory = args.next().ok_or("Expected a project directory")?;
            let directory = std::path::PathBuf::from(directory);
            let id = args
                .next()
                .and_then(|arg| arg.to_str()?.parse().ok())
                .ok_or("Expected a numeric map ID")?;
            let project =
                Project::open(&directory).map_err(|e| format!("{}: {e}", directory.display()))?;
            let map = project.maps().get(&MapId(id));
            map.ok_or_else(|| format!("Unknown map ID {id}"))?
                .dungeon()
                .clone()
        }
        _ => return Err(USAGE.into()),
    };
    if args.next().is_some() {
        return Err(USAGE.into());
    }
    let revision = map.compile();
    match analyze(&revision) {
        Ok(report) => Ok(render(&revision, &report)),
        Err(FollowError::MissingStart) => Err("Map has no start".into()),
        Err(FollowError::Blocked(cause)) => Err(format!(
            "Start {} is obstructed by {cause:?}",
            map.start().map_or(0, |id| id.0)
        )),
        Err(error) => Err(format!("Cannot preview from start: {error:?}")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(report) => {
            print!("{report}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
