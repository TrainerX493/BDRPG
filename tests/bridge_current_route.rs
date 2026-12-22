//! Current Culvert generator: compare the real fresh project with the reviewed authored
//! replacement, without changing the legacy bridge fixture or its historical route.
#![cfg(target_os = "linux")]

#[path = "../examples/bridge_project.rs"]
mod bridge_project;
mod common;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{
    CompiledMap, FollowError, LinkId, Obstruction, SmoothUphillStatus, Travel, Traversal,
};
use bdrpg::project::{MapId, Project, SavedCopy};
use bdrpg::records::{BoundaryRecord, MapRecords};
use bdrpg::spatial::{Cell, Side};
use bdrpg::storage::CreateError;
use common::TestDir;
use std::{collections::BTreeSet, fs, io, path::PathBuf};

const START: NodeId = NodeId(31);
const WEST_OF_TOE: NodeId = NodeId(38);
const TOE: NodeId = NodeId(39);
const MIDDLE: NodeId = NodeId(157);
const HEAD: NodeId = NodeId(119);
const UNDER: NodeId = NodeId(35);
const OVER: NodeId = NodeId(135);
const GRADE_LINKS: [LinkId; 4] = [
    LinkId::Neighbor(TOE, MIDDLE),
    LinkId::Neighbor(MIDDLE, TOE),
    LinkId::Neighbor(MIDDLE, HEAD),
    LinkId::Neighbor(HEAD, MIDDLE),
];
const OUTWARD: &[u64] = &[
    31, 32, 33, 34, 35, 36, 37, 38, 39, 157, 119, 118, 117, 116, 115, 125, 135, 145, 155,
];

fn generated(root: &TestDir) -> (PathBuf, Project, SavedCopy) {
    let directory = root.0.join("culvert");
    bridge_project::create_bridge(&directory).unwrap();
    let (project, graded, binding) = Project::open_with_copy(&directory).unwrap();
    assert!(graded, "the current sample should use the graded format");
    assert_eq!(project.maps().len(), 1);
    assert_eq!(project.maps()[&MapId(1)].name, "Culvert Crossing");
    let binding = binding.expect("the current sample should already be editable");
    (directory, project, binding)
}

/// Express the tested replacement directly as records on the unchanged historical
/// layout. This deliberately does not call the current generator's conversion.
fn reviewed_records() -> (Dungeon, MapRecords) {
    let legacy =
        bridge_project::painted_perimeter::with_authored_perimeter(&bridge_project::bridge::map());
    assert_eq!(legacy.floors().len(), 26);
    assert_eq!(legacy.boundaries().len(), 48);
    assert_eq!(legacy.transitions().len(), 2);
    let mut expected = legacy.records();
    expected.floors.push((MIDDLE, Cell::new(8, 2, 6)));
    for (side, id) in [(Side::East, BoundaryId(49)), (Side::West, BoundaryId(50))] {
        expected.boundaries.push(BoundaryRecord {
            floor: MIDDLE,
            side,
            boundary: Boundary {
                id,
                kind: BoundaryKind::Wall,
            },
        });
    }
    expected.transitions.clear();
    let spatial = expected.spatial.as_mut().unwrap();
    assert_eq!(spatial.allocations.nodes, Some(156));
    assert_eq!(spatial.allocations.boundaries, Some(48));
    assert_eq!(spatial.allocations.transitions, Some(2));
    spatial.allocations.nodes = Some(157);
    spatial.allocations.boundaries = Some(50);
    spatial.stair_runs.clear();
    spatial.smooth_uphill = vec![TOE, MIDDLE];
    (legacy, expected)
}

fn walk_both_ways(compiled: &CompiledMap) {
    let mut player = compiled.try_preview().unwrap();
    assert_eq!(player.current(), START);
    for &to in OUTWARD.iter().skip(1).chain(OUTWARD.iter().rev().skip(1)) {
        let to = NodeId(to);
        let id = LinkId::Neighbor(player.current(), to);
        assert_eq!(compiled.links()[&id].travel, Travel::Walk);
        assert_eq!(compiled.traversal(id), Some(&Traversal::Walk));
        player.try_follow(id, |_| true).unwrap();
        assert_eq!(player.current(), to);
    }
    assert_eq!(player.current(), START);
}

#[test]
fn current_culvert_generator_matches_reviewed_authored_records_and_route() {
    let root = TestDir::new();
    let (_, project, _) = generated(&root);
    let map = project.maps()[&MapId(1)].dungeon();
    let (legacy, expected) = reviewed_records();
    assert_eq!(map.records(), expected);
    assert_eq!(map.start_facing(), legacy.start_facing());
    assert_eq!(map.start(), Some(START));
    assert_eq!(map.dimensions(), Dimensions::default());
    assert_eq!(map.at(Cell::new(4, 3, 0)), Some(UNDER));
    assert_eq!(map.at(Cell::new(4, 3, 12)), Some(OVER));
    assert!(!map.exterior_walls());
    assert!(map.stair_runs().is_empty());
    assert!(map.transitions().is_empty());
    assert_eq!(map.floors()[&MIDDLE], Cell::new(8, 2, 6));

    let compiled = map.compile();
    let original = legacy.compile();
    assert_eq!(original.links().len(), 58);
    let mut links: BTreeSet<_> = original
        .links()
        .keys()
        .filter(|id| matches!(id, LinkId::Neighbor(..)))
        .copied()
        .collect();
    assert_eq!(links.len(), 56);
    for id in GRADE_LINKS {
        assert!(links.insert(id));
        assert_eq!(compiled.traversal(id), Some(&Traversal::Walk));
    }
    assert_eq!(links.len(), 60);
    assert_eq!(
        compiled.links().keys().copied().collect::<BTreeSet<_>>(),
        links
    );
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(TOE, HEAD)));
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(HEAD, TOE)));
    assert!(!compiled
        .links()
        .contains_key(&LinkId::Neighbor(UNDER, OVER)));
    assert!(!compiled
        .links()
        .contains_key(&LinkId::Neighbor(OVER, UNDER)));
    assert!(compiled.generated_walls().is_empty());
    assert!(compiled.obstructed_floors().is_empty());
    assert_eq!(compiled.ramps().len(), 2);
    assert_eq!(compiled.ramps()[&TOE].to, MIDDLE);
    assert_eq!(compiled.ramps()[&MIDDLE].to, HEAD);
    assert_eq!(
        compiled.smooth_uphill_status(TOE),
        Some(SmoothUphillStatus::Inferred)
    );
    assert_eq!(
        compiled.smooth_uphill_status(MIDDLE),
        Some(SmoothUphillStatus::Inferred)
    );
    assert_eq!(compiled.smooth_runs().len(), 1);
    let run = compiled.smooth_runs()[0];
    assert_eq!((run.from, run.to, run.ascent), (TOE, HEAD, Side::North));

    let tour: serde_json::Value =
        serde_json::from_str(include_str!("../fixtures/bridge-current-tour.json")).unwrap();
    assert_eq!(
        tour,
        serde_json::json!({
            "seed": 1213,
            "steps": [
                "right", 32, 33, 34, 35, 36, 37, 38, 39, "left", 157, 119,
                "left", 118, 117, 116, 115, "left", 125, 135, 145, 155
            ]
        })
    );
    let destinations: Vec<_> = tour["steps"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(serde_json::Value::as_u64)
        .collect();
    assert_eq!(destinations.as_slice(), &OUTWARD[1..]);
    walk_both_ways(&compiled);
}

#[test]
fn current_culvert_generator_reopens_and_never_overwrites_an_existing_folder() {
    let root = TestDir::new();
    let (directory, project, mut binding) = generated(&root);
    let path = directory.join("project.json");
    let bytes = fs::read(&path).unwrap();
    let manifest: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(manifest["created_copy"], serde_json::json!(1));
    assert_eq!(
        manifest["maps"][0]["cardinal_version"],
        serde_json::json!(3)
    );
    let before = project.maps()[&MapId(1)].dungeon().records();
    assert_eq!(before, reviewed_records().1);
    assert!(project.save_inside_copy(&mut binding).unwrap().is_none());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let (reopened, graded, binding) = Project::open_with_copy(&directory).unwrap();
    assert!(graded && binding.is_some());
    let map = reopened.maps()[&MapId(1)].dungeon();
    assert_eq!(map.records(), before);
    walk_both_ways(&map.compile());

    assert!(matches!(
        bridge_project::create_bridge(&directory),
        Err(CreateError::NotCreated(err)) if err.kind() == io::ErrorKind::AlreadyExists
    ));
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let occupied = root.0.join("occupied");
    fs::create_dir(&occupied).unwrap();
    let sentinel = occupied.join("keep.txt");
    fs::write(&sentinel, b"existing contents").unwrap();
    assert!(matches!(
        bridge_project::create_bridge(&occupied),
        Err(CreateError::NotCreated(err)) if err.kind() == io::ErrorKind::AlreadyExists
    ));
    assert_eq!(fs::read(sentinel).unwrap(), b"existing contents");
    assert!(!occupied.join("project.json").exists());
}

#[test]
fn current_culvert_generator_keeps_actual_perpendicular_support_transfer() {
    let root = TestDir::new();
    let (_, project, _) = generated(&root);
    let modern = project.maps()[&MapId(1)].dungeon();
    let defaults = modern.dimensions();
    assert_eq!(defaults.step_mm, 250);
    let stock = modern.compile();
    let compile_at = |step_mm| {
        modern
            .edited(&[Edit::SetDimensions(Dimensions {
                step_mm,
                ..defaults
            })])
            .unwrap()
            .compile()
    };
    let lower = compile_at(187);
    let upper = compile_at(188);

    // 1500 mm rise per 2000 mm center spacing and half-width 250 mm
    // give 187.5 mm supported height at the toe's center. A western
    // side entry lifts when its body reaches the x=16 m shared edge.
    let east = LinkId::Neighbor(WEST_OF_TOE, TOE);
    let west = LinkId::Neighbor(TOE, WEST_OF_TOE);
    let route = [
        [15., 0., 7.],
        [15.75, 0., 7.],
        [15.75, 0.1875, 7.],
        [17., 0.1875, 7.],
    ];
    let cause = Obstruction::Surface(SurfaceRef::Floor(TOE));
    for (compiled, physical, verdict) in [
        (&lower, 187, Traversal::Blocked(cause)),
        (&upper, 188, Traversal::Walk),
        (&stock, 250, Traversal::Walk),
    ] {
        assert_eq!(
            compiled.dimensions(),
            Dimensions {
                step_mm: physical,
                ..defaults
            }
        );
        assert_eq!(compiled.links(), stock.links());
        assert_eq!(compiled.ramps(), stock.ramps());
        assert_eq!(compiled.smooth_runs(), stock.smooth_runs());
        assert!(compiled.obstructed_floors().is_empty());
        assert_eq!(compiled.standing_center(TOE), Some([17., 0.1875, 7.]));
        assert_eq!(compiled.walk_route(east).unwrap().points(), &route);
        assert!(compiled
            .walk_route(west)
            .unwrap()
            .points()
            .iter()
            .eq(route.iter().rev()));
        for id in GRADE_LINKS {
            assert_eq!(compiled.traversal(id), Some(&Traversal::Walk));
        }
        for (from, to) in [(WEST_OF_TOE, TOE), (TOE, WEST_OF_TOE)] {
            let id = LinkId::Neighbor(from, to);
            assert_eq!(compiled.traversal(id), Some(&verdict));
            let mut player = compiled.try_preview_at(from).unwrap();
            if physical == 187 {
                assert_eq!(
                    player.try_follow(id, |_| true),
                    Err(FollowError::Blocked(cause))
                );
                assert_eq!(player.current(), from);
            } else {
                player.try_follow(id, |_| true).unwrap();
                assert_eq!(player.current(), to);
            }
        }
    }
    assert_eq!(modern.dimensions(), defaults);
}

#[test]
fn current_culvert_generator_keeps_the_separate_deck_and_exact_headroom() {
    let root = TestDir::new();
    let (_, project, _) = generated(&root);
    let modern = project.maps()[&MapId(1)].dungeon();
    let deck = Cell::new(4, 3, 12);
    assert_eq!(modern.at(deck), Some(OVER));
    assert_eq!(modern.at(Cell::new(4, 3, 0)), Some(UNDER));
    let slab = Obstruction::Surface(SurfaceRef::Floor(OVER));
    let defaults = modern.dimensions();
    for height in [1800, 3000, 3001] {
        let compiled = modern
            .edited(&[Edit::SetDimensions(Dimensions {
                body_height_mm: height,
                ..defaults
            })])
            .unwrap()
            .compile();
        assert_eq!(compiled.standing_center(UNDER), Some([9., 0., 7.]));
        assert_eq!(compiled.standing_center(OVER), Some([9., 3., 7.]));
        assert!(!compiled
            .links()
            .contains_key(&LinkId::Neighbor(UNDER, OVER)));
        assert!(!compiled
            .links()
            .contains_key(&LinkId::Neighbor(OVER, UNDER)));
        assert_eq!(
            compiled.obstructed_floors().get(&UNDER),
            (height == 3001).then_some(&slab)
        );
        // Its authored deck-face walls extend 100 mm toward both approaches.
        // For a body just too tall, each wall is the earliest collision there.
        for (from, side, id) in [
            (NodeId(34), Side::West, BoundaryId(39)),
            (NodeId(36), Side::East, BoundaryId(38)),
        ] {
            let link = LinkId::Neighbor(from, UNDER);
            assert_eq!(compiled.links()[&link].travel, Travel::Walk);
            let mut player = compiled.try_preview_at(from).unwrap();
            if height == 3001 {
                let cause = Obstruction::AuthoredBoundary(deck.edge(side), id);
                assert_eq!(compiled.traversal(link), Some(&Traversal::Blocked(cause)));
                assert_eq!(
                    player.try_follow(link, |_| true),
                    Err(FollowError::Blocked(cause))
                );
                assert_eq!(player.current(), from);
            } else {
                let back = LinkId::Neighbor(UNDER, from);
                assert_eq!(compiled.traversal(link), Some(&Traversal::Walk));
                assert_eq!(compiled.traversal(back), Some(&Traversal::Walk));
                player.try_follow(link, |_| true).unwrap();
                assert_eq!(player.current(), UNDER);
                player.try_follow(back, |_| true).unwrap();
                assert_eq!(player.current(), from);
            }
        }
    }
    assert_eq!(modern.dimensions(), defaults);
}
