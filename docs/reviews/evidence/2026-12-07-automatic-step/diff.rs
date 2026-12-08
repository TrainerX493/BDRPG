// Replays the AR1 probes' maps through the base (`bdrpg_old`) and branch (`bdrpg`)
// compilers and classifies every difference. Exits 1 on anything outside (a)-(c)
// or on a removed link (d).
mod ar1;
mod budget;
mod lead;
mod tie;

use bdrpg::dungeon::Dungeon;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

#[derive(Default, Debug)]
struct Tally {
    maps: u64,
    changed: u64,
    new_step_links: u64,
    removed_walls: u64,
    verdicts_from_removed_walls: u64,
    occupancy_from_removed_walls: u64,
    removed_links: u64,
    unexplained: Vec<String>,
}

static TALLY: Mutex<Option<Tally>> = Mutex::new(None);

fn s(value: impl std::fmt::Debug) -> String {
    format!("{value:?}")
}

/// Node -> obstruction text from a compiled map's Debug output.
fn occupancy(compiled: &str) -> BTreeMap<String, String> {
    let body = compiled.split("occupancy: {").nth(1).unwrap();
    let body = &body[..body.find("}, start: ").unwrap()];
    let mut entries = BTreeMap::new();
    if body.is_empty() {
        return entries;
    }
    for entry in body.split(", NodeId(") {
        let entry = entry.trim_start_matches("NodeId(");
        let (node, obstruction) = entry.split_once("): ").unwrap();
        entries.insert(node.to_string(), obstruction.to_string());
    }
    entries
}

pub fn check(probe: &str, seed: u64, map: &Dungeon) {
    let records = map.records();
    assert_eq!(
        &Dungeon::from_records(&records).unwrap(),
        map,
        "{probe} {seed}: records"
    );
    let json = serde_json::to_string(&records).unwrap();
    let old_records: bdrpg_old::records::MapRecords = serde_json::from_str(&json).unwrap();
    let old = bdrpg_old::dungeon::Dungeon::from_records(&old_records)
        .unwrap()
        .compile();
    let new = map.compile();

    let dims = map.dimensions();
    let reach = i64::from(dims.step_mm / dims.elevation_mm);
    let floors = map.floors();
    let mut columns: BTreeMap<(i32, i32), Vec<i64>> = BTreeMap::new();
    for cell in floors.values() {
        columns
            .entry((cell.x, cell.z))
            .or_default()
            .push(cell.level.0.into());
    }
    let mut step_edges = BTreeSet::new();
    for cell in floors.values() {
        for side in bdrpg::spatial::Side::ALL {
            let Some(n) = cell.neighbor(side) else {
                continue;
            };
            let level = i64::from(cell.level.0);
            if columns.get(&(n.x, n.z)).is_some_and(|levels| {
                levels
                    .iter()
                    .any(|&l| l != level && (l - level).abs() <= reach)
            }) {
                step_edges.insert(s(cell.edge(side)));
            }
        }
    }

    let mut t = Tally::default();
    let mut unexplained = Vec::new();
    let mut odd = |what: String| unexplained.push(format!("{probe} seed {seed}: {what}"));
    for (what, a, b) in [
        ("floors", s(old.floors()), s(new.floors())),
        ("dimensions", s(old.dimensions()), s(new.dimensions())),
        ("boundaries", s(old.boundaries()), s(new.boundaries())),
    ] {
        if a != b {
            odd(format!("{what} differ"));
        }
    }
    for &id in map.transitions().keys() {
        let old_id = bdrpg_old::dungeon::TransitionId(id.0);
        if s(old.stair_flight(old_id)) != s(new.stair_flight(id)) {
            odd(format!("stair flight {id:?} differs"));
        }
    }

    let old_walls: BTreeMap<_, _> = old
        .generated_walls()
        .iter()
        .map(|(e, b)| (s(e), s(b)))
        .collect();
    let new_walls: BTreeMap<_, _> = new
        .generated_walls()
        .iter()
        .map(|(e, b)| (s(e), s(b)))
        .collect();
    let mut removed = BTreeSet::new();
    for (edge, block) in &old_walls {
        match new_walls.get(edge) {
            Some(b) if b == block => {}
            Some(_) => odd(format!("generated wall {edge} changed")),
            None if step_edges.contains(edge) => {
                t.removed_walls += 1;
                removed.insert(edge.clone());
            }
            None => odd(format!("generated wall {edge} removed off a step edge")),
        }
    }
    for edge in new_walls.keys().filter(|e| !old_walls.contains_key(*e)) {
        odd(format!("generated wall {edge} added"));
    }
    let removed_wall = |obstruction: &str| {
        obstruction
            .strip_prefix("GeneratedWall(")
            .and_then(|rest| rest.strip_suffix(')'))
            .is_some_and(|edge| removed.contains(edge))
    };

    let old_links: BTreeMap<_, _> = old
        .links()
        .iter()
        .map(|(id, link)| (s(id), (s(link), s(old.traversal(*id)))))
        .collect();
    for (id, link) in new.links() {
        let key = s(id);
        let verdict = s(new.traversal(*id));
        match old_links.get(&key) {
            Some((l, _)) if *l != s(link) => odd(format!("link {key} changed")),
            Some((_, v)) if *v != verdict => {
                let cause = v
                    .strip_prefix("Some(Blocked(")
                    .and_then(|r| r.strip_suffix("))"));
                if cause.is_some_and(removed_wall) {
                    t.verdicts_from_removed_walls += 1;
                } else {
                    odd(format!("verdict of {key}: {v} -> {verdict}"));
                }
            }
            Some(_) => {}
            None => {
                let (a, b) = (floors[&link.from], floors[&link.to]);
                let adjacent = (a.x.abs_diff(b.x) + a.z.abs_diff(b.z)) == 1;
                let rise = (i64::from(b.level.0) - i64::from(a.level.0)).abs();
                if matches!(id, bdrpg::navigation::LinkId::Neighbor(..))
                    && adjacent
                    && rise != 0
                    && rise <= reach
                {
                    t.new_step_links += 1;
                } else {
                    odd(format!("link {key} added"));
                }
            }
        }
    }
    let new_keys: BTreeSet<_> = new.links().keys().map(s).collect();
    for key in old_links.keys().filter(|k| !new_keys.contains(*k)) {
        t.removed_links += 1;
        odd(format!("link {key} removed"));
    }

    let (old_occupied, new_occupied) = (occupancy(&s(&old)), occupancy(&s(&new)));
    let nodes: BTreeSet<_> = old_occupied.keys().chain(new_occupied.keys()).collect();
    for node in nodes {
        let (a, b) = (old_occupied.get(node), new_occupied.get(node));
        if a != b {
            if a.is_some_and(|v| removed_wall(v)) {
                t.occupancy_from_removed_walls += 1;
            } else {
                odd(format!("occupancy of {node}: {a:?} -> {b:?}"));
            }
        }
    }

    let changed = t.new_step_links
        + t.removed_walls
        + t.verdicts_from_removed_walls
        + t.occupancy_from_removed_walls
        + unexplained.len() as u64
        > 0;
    let mut total = TALLY.lock().unwrap();
    let total = total.get_or_insert_with(Tally::default);
    total.maps += 1;
    total.changed += u64::from(changed);
    total.new_step_links += t.new_step_links;
    total.removed_walls += t.removed_walls;
    total.verdicts_from_removed_walls += t.verdicts_from_removed_walls;
    total.occupancy_from_removed_walls += t.occupancy_from_removed_walls;
    total.removed_links += t.removed_links;
    total.unexplained.extend(unexplained);
}

fn main() {
    let probe = std::env::args().nth(1).expect("probe name");
    match probe.as_str() {
        "lead" => lead::main(),
        "ar1" => ar1::main(),
        "budget" => budget::main(),
        "tie" => tie::main(),
        _ => panic!("unknown probe {probe}"),
    }
    let t = TALLY.lock().unwrap().take().unwrap_or_default();
    eprintln!(
        "diff {probe}: maps={} changed={} (a) new step links={} (b) removed generated walls={} \
         (c) verdicts={} occupancy={} (d) removed links={} unexplained={}",
        t.maps,
        t.changed,
        t.new_step_links,
        t.removed_walls,
        t.verdicts_from_removed_walls,
        t.occupancy_from_removed_walls,
        t.removed_links,
        t.unexplained.len()
    );
    for line in t.unexplained.iter().take(20) {
        eprintln!("  {line}");
    }
    if !t.unexplained.is_empty() {
        std::process::exit(1);
    }
}
