//! Walk a fixture or a saved project. Arguments after the map selector are destination node IDs.
#[path = "../fixtures/cardinal.rs"]
mod cardinal;
#[path = "../fixtures/door_and_shortcut.rs"]
mod door_and_shortcut;

use bdrpg::dungeon::NodeId;
use std::process::ExitCode;

const USAGE: &str = "Usage: walk create NEW_DIR | walk project DIR MAP_ID [node ...] \
                     | walk <cardinal|archive> [node ...]";

fn run() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1);
    let map = match args.next().as_deref().and_then(|arg| arg.to_str()) {
        Some("cardinal") => cardinal::map(),
        Some("archive") => door_and_shortcut::map(),
        #[cfg(not(target_family = "wasm"))]
        Some("create") => {
            use bdrpg::project::Project;
            let directory = args.next().ok_or("Expected a new directory path")?;
            let directory = std::path::PathBuf::from(directory);
            if args.next().is_some() {
                return Err("Expected one new directory path".into());
            }
            let mut project = Project::default();
            let fixtures = [
                ("Cardinal", cardinal::map()),
                ("Archive", door_and_shortcut::map()),
            ];
            for (name, map) in fixtures {
                project
                    .add_map(name.into(), map)
                    .map_err(|e| e.to_string())?;
            }
            let report = project
                .create_new(&directory)
                .map_err(|e| format!("{}: {e}", directory.display()))?;
            println!(
                "Created {} with maps 1 (Cardinal) and 2 (Archive)",
                directory.display()
            );
            if let Some(err) = report.unsynced {
                eprintln!("warning: the disk may not hold it yet: {err}");
            }
            return Ok(());
        }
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
    let revision = map.compile();
    let mut player = revision.preview().ok_or("Map has no start")?;
    println!("Start at {}", player.current().0);
    for arg in args {
        let arg = arg.to_str().ok_or("Expected a numeric node ID")?;
        let destination = NodeId(arg.parse().map_err(|_| format!("Invalid node ID: {arg}"))?);
        let from = player.current();
        let mut exits = revision
            .links()
            .iter()
            .filter(|(_, link)| link.from == from && link.to == destination);
        let (&id, link) = exits
            .next()
            .ok_or_else(|| format!("No connection from {} to {}", from.0, destination.0))?;
        if exits.next().is_some() {
            return Err(format!(
                "Multiple connections from {} to {}",
                from.0, destination.0
            ));
        }
        if !player.follow(id) {
            return Err(format!("Cannot follow {id:?}"));
        }
        println!("{} -> {} via {:?}", from.0, player.current().0, link.travel);
    }
    let exits: Vec<_> = revision
        .links()
        .values()
        .filter(|link| link.from == player.current())
        .map(|link| link.to.0)
        .collect();
    println!("Exits from {}: {:?}", player.current().0, exits);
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
