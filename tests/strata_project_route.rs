//! Actual Strata demo entry, ordinary ramp route and the authored inputs to Compare.
#![cfg(target_os = "linux")]

mod common;
#[path = "../examples/strata_project.rs"]
mod generator;
use generator::strata as legacy;

use bdrpg::dungeon::{BoundaryId, Dungeon, Edit, NodeId, TransitionId};
use bdrpg::navigation::{CompiledMap, FollowError, LinkId, Travel, Traversal};
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::{Cell, Side};
use bdrpg::storage::CreateError;
use common::TestDir;
use std::fs;

const FOOT: NodeId = NodeId(174);
const MIDDLE: NodeId = NodeId(236);
const HEAD: NodeId = NodeId(214);
const OUTWARD: [u64; 18] = [
    84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 114, 134, 154, 174, 236, 214, 234,
];

fn expected_cistern() -> Dungeon {
    // Test independently against the complete original fixture and fixed
    // reviewed IDs, rather than taking expected data from the generator.
    let old = legacy::b2f();
    assert_eq!(old.floors().len(), 99);
    assert_eq!(old.next_node_id(), Some(MIDDLE));
    old.edited(&[
        Edit::RemoveTransition(TransitionId(1)),
        Edit::RemoveTransition(TransitionId(2)),
        Edit::Paint(MIDDLE, Cell::new(13, 9, -2)),
        Edit::SetSmoothUphill(FOOT, true),
        Edit::SetSmoothUphill(MIDDLE, true),
    ])
    .unwrap()
}

fn assert_roundtrip(compiled: &CompiledMap) {
    assert_eq!(compiled.links().len(), 316);
    assert_eq!(compiled.generated_walls().len(), 80);
    assert_eq!(compiled.ramps().len(), 2);
    assert_eq!(compiled.smooth_runs().len(), 1);
    let run = compiled.smooth_runs()[0];
    assert_eq!((run.from, run.to, run.ascent), (FOOT, HEAD, Side::South));
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(FOOT, HEAD)));
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(HEAD, FOOT)));
    assert!(!compiled
        .links()
        .contains_key(&LinkId::Transition(TransitionId(1))));
    assert!(!compiled
        .links()
        .contains_key(&LinkId::Transition(TransitionId(2))));
    assert_eq!(compiled.standing_center(FOOT), Some([27., -1.8125, 17.]));
    assert_eq!(compiled.standing_center(MIDDLE), Some([27., -0.3125, 19.]));
    assert_eq!(compiled.standing_center(HEAD), Some([27., 1., 21.]));

    let path: Vec<_> = OUTWARD
        .iter()
        .copied()
        .chain(OUTWARD.iter().copied().rev().skip(1))
        .collect();
    let mut walker = compiled.try_preview().unwrap();
    assert_eq!(walker.current(), NodeId(84));
    let mut doors = Vec::new();
    for p in path.windows(2) {
        let (from, to) = (NodeId(p[0]), NodeId(p[1]));
        assert_eq!(walker.current(), from);
        let id = LinkId::Neighbor(from, to);
        let expected_travel = match (p[0], p[1]) {
            (87, 88) | (88, 87) => Travel::Door(BoundaryId(1)),
            (90, 91) | (91, 90) => Travel::Door(BoundaryId(2)),
            _ => Travel::Walk,
        };
        let link = compiled.links()[&id];
        assert_eq!(
            (link.from, link.to, link.travel),
            (from, to, expected_travel)
        );
        assert_eq!(compiled.traversal(id), Some(&Traversal::Walk));
        if let Travel::Door(boundary) = expected_travel {
            assert_eq!(walker.try_follow(id, |_| false), Err(FollowError::Denied));
            assert_eq!(walker.current(), from);
            doors.push(boundary);
        }
        walker.try_follow(id, |_| true).unwrap();
        assert_eq!(walker.current(), to);
    }
    assert_eq!(path.len() - 1, 34);
    assert_eq!(walker.current(), NodeId(84));
    assert_eq!(
        doors,
        [BoundaryId(1), BoundaryId(2), BoundaryId(2), BoundaryId(1)]
    );
}

fn assert_project(project: &Project) {
    let expected = [
        (MapId(1), "B2F Cistern", expected_cistern()),
        (MapId(2), "B1F Gallery", legacy::b1f()),
        (MapId(3), "Survey Annex", legacy::annex()),
    ];
    assert_eq!(project.maps().len(), 3);
    for (id, name, dungeon) in &expected {
        let actual = &project.maps()[id];
        assert_eq!(actual.name, *name);
        assert_eq!(actual.dungeon(), dungeon);
        assert_eq!(actual.dungeon().records(), dungeon.records());
    }
    let cistern = project.maps()[&MapId(1)].dungeon();
    let gallery = project.maps()[&MapId(2)].dungeon();
    let annex = project.maps()[&MapId(3)].dungeon();
    assert_eq!(cistern.floors().len(), 100);
    assert_eq!(cistern.boundaries().len(), 7);
    assert_eq!(cistern.next_node_id(), Some(NodeId(237)));
    assert_eq!(cistern.next_transition_id(), Some(TransitionId(3)));
    assert_eq!(
        cistern.smooth_uphill_tiles().collect::<Vec<_>>(),
        [FOOT, MIDDLE]
    );
    assert!(cistern.transitions().is_empty() && cistern.stair_runs().is_empty());
    assert_eq!(cistern.dimensions().step_mm, 250);
    assert!(cistern.exterior_walls());

    // Compare's authored inputs remain: reference 0 at the shared origin and
    // displayed +0.4 elevation (1 m) reaches the Cistern landing. The east
    // room still extends one column past B2F; the Annex uses distinct units.
    let landing = Cell::new(13, 10, legacy::B2F_LANDING);
    let reference = Cell::new(13, 10, 0);
    assert_eq!(cistern.at(landing), Some(HEAD));
    assert_eq!(gallery.at(reference), Some(NodeId(1214)));
    assert_eq!(cistern.dimensions(), gallery.dimensions());
    assert_eq!(
        cistern.dimensions().height(landing.level),
        gallery.dimensions().height(reference.level) + 1.
    );
    assert_eq!(gallery.at(Cell::new(17, 4, 0)), Some(NodeId(1098)));
    assert_eq!(cistern.at(Cell::new(17, 4, legacy::B2F_BASE)), None);
    assert_eq!(cistern.at(Cell::new(17, 4, legacy::B2F_LANDING)), None);
    assert_eq!(gallery.at(Cell::new(10, 4, 0)), Some(NodeId(1091)));
    assert_eq!(
        cistern.at(Cell::new(10, 4, legacy::B2F_BASE)),
        Some(NodeId(91))
    );
    assert_eq!(cistern.dimensions().cell_mm, 2000);
    assert_eq!(gallery.dimensions().cell_mm, 2000);
    assert_eq!(annex.dimensions().cell_mm, 3000);
    assert_roundtrip(&cistern.compile());
}

#[test]
fn strata_demo_generates_a_marked_copy_with_the_reviewed_route_and_all_three_maps() {
    let scratch = TestDir::new();
    let folder = scratch.0.join("strata");
    // This is the actual entry's writer, not a separate test-created project.
    generator::create_strata(&folder).unwrap();
    let manifest = folder.join("project.json");
    let created = fs::read(&manifest).unwrap();
    let raw: serde_json::Value = serde_json::from_slice(&created).unwrap();
    assert_eq!(raw["created_copy"].as_u64(), Some(1));
    let rows = raw["maps"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    for (row, (id, name)) in
        rows.iter()
            .zip([(1, "B2F Cistern"), (2, "B1F Gallery"), (3, "Survey Annex")])
    {
        assert_eq!(row["id"].as_u64(), Some(id));
        assert_eq!(row["name"].as_str(), Some(name));
        assert_eq!(row["cardinal_version"].as_u64(), Some(3));
    }

    let (project, v3, bound) = Project::open_with_copy(&folder).unwrap();
    assert!(v3);
    let mut bound = bound.expect("generated marked copy binds for ordinary Save");
    assert_project(&project);
    assert!(project.save_inside_copy(&mut bound).unwrap().is_none());
    assert_eq!(fs::read(&manifest).unwrap(), created);
    drop(bound);
    let (reopened, v3, bound) = Project::open_with_copy(&folder).unwrap();
    assert!(v3 && bound.is_some());
    assert_project(&reopened);

    // Re-running the actual generator must preserve its existing output.
    assert!(matches!(
        generator::create_strata(&folder),
        Err(CreateError::NotCreated(_))
    ));
    assert_eq!(fs::read(manifest).unwrap(), created);
}

#[test]
fn strata_demo_leaves_an_occupied_destination_unchanged() {
    let scratch = TestDir::new();
    let folder = scratch.0.join("occupied");
    fs::create_dir(&folder).unwrap();
    let old = folder.join("keep");
    fs::write(&old, b"existing disposable example").unwrap();
    assert!(matches!(
        generator::create_strata(&folder),
        Err(CreateError::NotCreated(_))
    ));
    assert_eq!(fs::read(old).unwrap(), b"existing disposable example");
    assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
}
