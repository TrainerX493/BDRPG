//! Strata: the saved sample, its ramp route and the maps Compare draws over each other.
#![cfg(target_os = "linux")]

mod common;
#[path = "../examples/strata_project.rs"]
mod generator;
use generator::strata;

use bdrpg::dungeon::{BoundaryId, NodeId};
use bdrpg::navigation::{CompiledMap, FollowError, LinkId, Travel, Traversal};
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::{Cell, Side};
use bdrpg::storage::SaveError;
use common::TestDir;
use std::fs;

const FOOT: NodeId = NodeId(174);
const MIDDLE: NodeId = NodeId(236);
const HEAD: NodeId = NodeId(214);
const OUTWARD: [u64; 18] = [
    84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 114, 134, 154, 174, 236, 214, 234,
];

fn assert_roundtrip(compiled: &CompiledMap) {
    assert_eq!(compiled.links().len(), 316);
    // The 80 exterior sides are now saved Wall records, alongside the seven
    // original boundaries. Their geometry and route remain the same.
    assert_eq!(compiled.boundaries().len(), 87);
    assert_eq!(compiled.ramps().len(), 2);
    assert_eq!(compiled.smooth_runs().len(), 1);
    let run = compiled.smooth_runs()[0];
    assert_eq!((run.from, run.to, run.ascent), (FOOT, HEAD, Side::South));
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(FOOT, HEAD)));
    assert!(!compiled.links().contains_key(&LinkId::Neighbor(HEAD, FOOT)));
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
    let names: Vec<_> = project
        .maps()
        .iter()
        .map(|(id, map)| (id.0, map.name.as_str()))
        .collect();
    assert_eq!(
        names,
        [(1, "B2F Cistern"), (2, "B1F Gallery"), (3, "Survey Annex")]
    );
    let cistern = project.maps()[&MapId(1)].dungeon();
    let gallery = project.maps()[&MapId(2)].dungeon();
    let annex = project.maps()[&MapId(3)].dungeon();
    assert_eq!(cistern.floors().len(), 100);
    assert_eq!(cistern.boundaries().len(), 87);
    assert_eq!(cistern.next_node_id(), Some(NodeId(237)));
    assert_eq!(cistern.floors()[&MIDDLE], Cell::new(13, 9, -2));
    assert_eq!(
        cistern.smooth_uphill_tiles().collect::<Vec<_>>(),
        [FOOT, MIDDLE]
    );
    assert!(cistern.transitions().is_empty());
    assert_eq!(cistern.dimensions().step_mm, 250);
    assert!(cistern.exterior_walls());

    // Compare's authored inputs remain: reference 0 at the shared origin and
    // displayed +0.4 elevation (1 m) reaches the Cistern landing. The east
    // room still extends one column past B2F; the Annex uses distinct units.
    let landing = Cell::new(13, 10, strata::B2F_LANDING);
    let reference = Cell::new(13, 10, 0);
    assert_eq!(cistern.at(landing), Some(HEAD));
    assert_eq!(gallery.at(reference), Some(NodeId(1214)));
    assert_eq!(cistern.dimensions(), gallery.dimensions());
    assert_eq!(
        cistern.dimensions().height(landing.level),
        gallery.dimensions().height(reference.level) + 1.
    );
    assert_eq!(gallery.at(Cell::new(17, 4, 0)), Some(NodeId(1098)));
    assert_eq!(cistern.at(Cell::new(17, 4, strata::B2F_BASE)), None);
    assert_eq!(cistern.at(Cell::new(17, 4, strata::B2F_LANDING)), None);
    assert_eq!(gallery.at(Cell::new(10, 4, 0)), Some(NodeId(1091)));
    assert_eq!(
        cistern.at(Cell::new(10, 4, strata::B2F_BASE)),
        Some(NodeId(91))
    );
    assert_eq!(cistern.dimensions().cell_mm, 2000);
    assert_eq!(gallery.dimensions().cell_mm, 2000);
    assert_eq!(annex.dimensions().cell_mm, 3000);
    assert_roundtrip(&cistern.compile());
}

#[test]
fn the_sample_has_all_three_maps_and_walks_its_ramp_both_ways() {
    let scratch = TestDir::new();
    let folder = scratch.0.join("strata");
    // This is the actual entry's writer, not a separate test-created project.
    generator::create_strata(&folder).unwrap();
    let manifest = folder.join("project.json");
    let created = fs::read(&manifest).unwrap();
    let (project, mut binding) = Project::open_bound(&folder).unwrap();
    assert_project(&project);
    let report = project.save_bound(&mut binding).unwrap();
    assert!(report.unsynced.is_none());
    assert_eq!(fs::read(&manifest).unwrap(), created);
    assert_project(&Project::open(&folder).unwrap());

    // Re-running the actual generator must preserve its existing output.
    assert!(matches!(
        generator::create_strata(&folder),
        Err(SaveError::BeforeReplace(_))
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
        Err(SaveError::BeforeReplace(_))
    ));
    assert_eq!(fs::read(old).unwrap(), b"existing disposable example");
    assert_eq!(fs::read_dir(folder).unwrap().count(), 1);
}
