//! Run a headless playtest. Arguments after the fixture name are destination node IDs.
#[path = "../fixtures/cardinal.rs"]
mod cardinal;
#[path = "../fixtures/door_and_shortcut.rs"]
mod door_and_shortcut;

use bdrpg::dungeon::NodeId;
use std::process::ExitCode;

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let map = match args.next().as_deref() {
        Some("cardinal") => cardinal::map(),
        Some("archive") => door_and_shortcut::map(),
        _ => return Err("Usage: cargo run --example walk -- <cardinal|archive> [node ...]".into()),
    };
    let revision = map.compile();
    let mut player = revision.preview().ok_or("Map has no start")?;
    println!("Start at {}", player.current().0);
    for arg in args {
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
