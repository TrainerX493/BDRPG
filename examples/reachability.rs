//! Report which Tile Spaces can't be reached from Start, and which can be reached but have
//! no way back to Start. Arguments select a map as in `walk`.
//!
//! Every move is decided by `Preview::try_follow`, the rule `walk` uses, with runtime
//! permission granted: a link counts only if it starts where the player stands and its
//! traversal is neither blocked nor an abstract stair. Links are directed, so a portal or
//! a one-way stair adds a way out without a way back.
//!
//! The search keys on the Tile Space alone. That is exact only while a move's verdict depends
//! on where the player stands and nothing else, as it does today. Once links depend on state
//! (keys, flags, facing), reachability needs explicit state assumptions
//! (docs/FORMAL-VERIFICATION.md) and this report no longer applies.
//!
//! Each candidate move replays a route from Start, so every verdict is the one a walk from
//! Start reaches. The example chooses this over starting a preview at each origin, which
//! `try_preview_at` (#89) allows but which is not shown to give the same verdicts. The search
//! keeps one link back per space and rebuilds a route only while its space is explored, so
//! its own storage is O(spaces + links). Time grows with links times route length: a filled
//! 128² map takes under a second, but a one-wide winding corridor with about as many spaces
//! takes about half a minute.
#[path = "../fixtures/cardinal.rs"]
pub mod cardinal;
#[path = "../fixtures/door_and_shortcut.rs"]
pub mod door_and_shortcut;

use bdrpg::dungeon::NodeId;
use bdrpg::navigation::{CompiledMap, FollowError, LinkId};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fmt::Write;
use std::process::ExitCode;

const USAGE: &str = "Usage: reachability project DIR MAP_ID | reachability <cardinal|archive>";

#[derive(Debug, Eq, PartialEq)]
pub struct Report {
    pub start: NodeId,
    /// Every Tile Space the player can reach from Start, including Start.
    pub reachable: BTreeSet<NodeId>,
    /// Tile Spaces the player can never reach from Start.
    pub unreachable: BTreeSet<NodeId>,
    /// Reachable Tile Spaces from which no route leads back to Start.
    pub no_way_back: BTreeSet<NodeId>,
}

/// Explore from Start. Each candidate move replays a route to its origin first, then asks
/// the preview whether the move succeeds.
pub fn analyze(map: &CompiledMap) -> Result<Report, FollowError> {
    let start = map.try_preview()?.current();
    let mut exits: BTreeMap<NodeId, Vec<LinkId>> = BTreeMap::new();
    for (&id, link) in map.links() {
        exits.entry(link.from).or_default().push(id);
    }
    // The move that first reached each space, so a route to it can be rebuilt on demand.
    let mut parents: BTreeMap<NodeId, Option<(NodeId, LinkId)>> = BTreeMap::from([(start, None)]);
    let mut arrivals: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
    let mut queue = VecDeque::from([start]);
    while let Some(origin) = queue.pop_front() {
        let route = route_to(&parents, origin);
        for &id in exits.get(&origin).into_iter().flatten() {
            let mut player = map.try_preview()?;
            for &step in &route {
                assert!(player.follow(step), "a recorded route replays");
            }
            if player.try_follow(id, |_| true).is_err() {
                continue;
            }
            let to = player.current();
            arrivals.entry(to).or_default().insert(origin);
            if let Entry::Vacant(slot) = parents.entry(to) {
                slot.insert(Some((origin, id)));
                queue.push_back(to);
            }
        }
    }
    // Every move out of a reachable space was tried above, so walking those moves
    // backwards from Start finds exactly the reachable spaces with a route back.
    let mut returning = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(to) = queue.pop_front() {
        for &from in arrivals.get(&to).into_iter().flatten() {
            if returning.insert(from) {
                queue.push_back(from);
            }
        }
    }
    let reachable: BTreeSet<NodeId> = parents.into_keys().collect();
    Ok(Report {
        start,
        unreachable: map
            .floors()
            .keys()
            .copied()
            .filter(|id| !reachable.contains(id))
            .collect(),
        no_way_back: reachable.difference(&returning).copied().collect(),
        reachable,
    })
}

/// The links from Start to `node`, following the move that first reached each space.
fn route_to(parents: &BTreeMap<NodeId, Option<(NodeId, LinkId)>>, mut node: NodeId) -> Vec<LinkId> {
    let mut route = Vec::new();
    while let Some((previous, link)) = parents[&node] {
        route.push(link);
        node = previous;
    }
    route.reverse();
    route
}

fn describe(map: &CompiledMap, id: NodeId) -> String {
    let cell = map.floors()[&id];
    let mut line = format!(
        "{} at ({}, {}) elevation {}",
        id.0, cell.x, cell.z, cell.level.0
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
