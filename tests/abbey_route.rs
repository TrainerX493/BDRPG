//! Fresh Lantern Abbey: one ordinary ramp, the existing doorway, and a save round trip.
#![cfg(target_os = "linux")]

mod common;
#[path = "../examples/demo_project.rs"]
mod demo_project;

use bdrpg::dungeon::{Allocations, Boundary, BoundaryId, BoundaryKind, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, LinkId, SmoothUphillStatus, Travel, Traversal};
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::{Cell, Side};
use bdrpg::storage::SaveError;
use common::TestDir;
use std::{collections::BTreeSet, fs, io};

fn walk_both_ways(graph: &CompiledMap) {
    let route = [
        288, 265, 242, 219, 196, 173, 150, 127, 150, 173, 196, 219, 242, 265, 288,
    ];
    let mut walker = graph.try_preview().unwrap();
    assert_eq!(walker.current(), NodeId(route[0]));
    for pair in route.windows(2) {
        let [from, to] = [NodeId(pair[0]), NodeId(pair[1])];
        let id = LinkId::Neighbor(from, to);
        let travel = if matches!((from.0, to.0), (242, 219) | (219, 242)) {
            Travel::Door(BoundaryId(1))
        } else {
            Travel::Walk
        };
        assert_eq!(graph.links()[&id].travel, travel);
        assert_eq!(graph.traversal(id), Some(&Traversal::Walk));
        assert!(walker.follow(id), "{} -> {}", from.0, to.0);
        assert_eq!(walker.current(), to);
    }
}

#[test]
fn freshly_generated_abbey_keeps_its_walls_and_walks_the_ramp_both_ways() {
    let root = TestDir::new();
    let dir = root.0.join("abbey");
    demo_project::create_abbey(&dir).unwrap();
    let path = dir.join("project.json");
    let bytes = fs::read(&path).unwrap();
    let manifest: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(manifest["project_version"], 3);

    let (project, mut binding) = Project::open_bound(&dir).unwrap();
    assert_eq!(project.maps().len(), 1);
    let abbey = &project.maps()[&MapId(1)];
    assert_eq!(abbey.name, "Lantern Abbey");
    let map = abbey.dungeon();
    let records = map.records();
    assert_eq!(
        records.allocations,
        Allocations {
            nodes: Some(290),
            boundaries: Some(196),
            transitions: None,
        }
    );
    assert_eq!(records.layout.last_surface_id, 0);
    assert_eq!(records.layout.last_anchor_id, 0);
    assert_eq!(map.floors().len(), 158);
    assert_eq!(map.boundaries().len(), 196);
    assert_eq!(
        map.boundaries()
            .values()
            .map(|b| b.id)
            .collect::<BTreeSet<_>>(),
        (1..=196).map(BoundaryId).collect::<BTreeSet<_>>()
    );
    for (kind, count) in [
        (BoundaryKind::Wall, 188),
        (BoundaryKind::Door, 6),
        (BoundaryKind::Opening, 2),
    ] {
        assert_eq!(
            map.boundaries().values().filter(|b| b.kind == kind).count(),
            count
        );
    }
    assert!(!map.exterior_walls());
    assert_eq!(map.dimensions(), Dimensions::default());
    assert_eq!(map.start(), Some(NodeId(288)));
    assert_eq!(map.start_facing(), Some(Side::North));
    assert!(map.transitions().is_empty());
    assert_eq!(map.smooth_uphill_tiles().collect::<Vec<_>>(), [NodeId(196)]);
    assert_eq!(map.floors()[&NodeId(196)], Cell::new(11, 8, 0));
    assert_eq!(map.floors()[&NodeId(173)], Cell::new(11, 7, 4));

    for (floor, side, id, kind) in [
        (219, Side::South, 1, BoundaryKind::Door),
        (196, Side::North, 11, BoundaryKind::Opening),
        (173, Side::South, 12, BoundaryKind::Opening),
    ] {
        let edge = map.floors()[&NodeId(floor)].edge(side);
        assert_eq!(
            map.boundaries()[&edge],
            Boundary {
                id: BoundaryId(id),
                kind,
            }
        );
    }

    // The reviewed layout has exactly 440 directed links, including just one pair
    // joining different elevations. An intentional opening admits an ordinary walk,
    // not an additional authored overlay transition.
    let graph = map.compile();
    assert_eq!(graph.links().len(), 440);
    assert!(graph
        .links()
        .keys()
        .all(|id| matches!(id, LinkId::Neighbor(..))));
    let grades = graph
        .links()
        .iter()
        .filter(|(_, link)| map.floors()[&link.from].level != map.floors()[&link.to].level)
        .map(|(&id, _)| id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        grades,
        BTreeSet::from([
            LinkId::Neighbor(NodeId(196), NodeId(173)),
            LinkId::Neighbor(NodeId(173), NodeId(196)),
        ])
    );
    assert_eq!(
        graph.smooth_uphill_status(NodeId(196)),
        Some(SmoothUphillStatus::Inferred)
    );
    assert_eq!(graph.ramps().len(), 1);
    assert_eq!(graph.ramps()[&(NodeId(196), NodeId(173))].to, NodeId(173));
    assert_eq!(
        graph.ramps()[&(NodeId(196), NodeId(173))].ascent,
        Side::North
    );
    // The scripted tour still stops at the far edge of the raised chamber.
    assert!(!graph
        .links()
        .contains_key(&LinkId::Neighbor(NodeId(127), NodeId(104))));

    walk_both_ways(&graph);

    // A refused second generation into that occupied directory must change nothing.
    assert!(project.save_bound(&mut binding).unwrap().unsynced.is_none());
    let saved = fs::read(&path).unwrap();
    assert_eq!(saved, bytes);
    let reopened = Project::open(&dir).unwrap();
    let reopened_map = reopened.maps()[&MapId(1)].dungeon();
    assert_eq!(reopened_map.records(), records);
    walk_both_ways(&reopened_map.compile());
    assert!(matches!(
        demo_project::create_abbey(&dir),
        Err(SaveError::BeforeReplace(err)) if err.kind() == io::ErrorKind::AlreadyExists
    ));
    assert_eq!(fs::read(&path).unwrap(), saved);
}
