//! Culvert Crossing: the saved sample, its walk under and back over the bridge, and the
//! headroom below the deck.
#![cfg(target_os = "linux")]

#[path = "../examples/bridge_project.rs"]
mod bridge_project;
mod common;
#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{
    CompiledMap, FollowError, LinkId, Obstruction, SmoothUphillStatus, Travel, Traversal,
};
use bdrpg::project::{Binding, MapId, Project};
use bdrpg::records::{BoundaryRecord, MapRecords};
use bdrpg::spatial::{Cell, Side};
use bdrpg::storage::SaveError;
use bridge_project::bridge;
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

fn generated(root: &TestDir) -> (PathBuf, Project, Binding) {
    let directory = root.0.join("culvert");
    bridge_project::create_bridge(&directory).unwrap();
    let (project, binding) = Project::open_bound(&directory).unwrap();
    assert_eq!(project.maps().len(), 1);
    assert_eq!(project.maps()[&MapId(1)].name, "Culvert Crossing");
    (directory, project, binding)
}

/// The plan, and the sample's records built from it without the generator's own edits.
fn reviewed_records() -> (Dungeon, MapRecords) {
    let plan = bridge_project::painted_perimeter::with_authored_perimeter(&bridge::plan());
    assert_eq!(plan.floors().len(), 26);
    assert_eq!(plan.boundaries().len(), 48);
    let mut expected = plan.records();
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
    assert_eq!(expected.allocations.nodes, Some(156));
    assert_eq!(expected.allocations.boundaries, Some(48));
    assert_eq!(expected.allocations.transitions, None);
    expected.allocations.nodes = Some(157);
    expected.allocations.boundaries = Some(50);
    expected.smooth_uphill = vec![TOE, MIDDLE];
    (plan, expected)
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
fn the_sample_matches_its_reviewed_records_and_walks_its_tour_both_ways() {
    let root = TestDir::new();
    let (_, project, _) = generated(&root);
    let map = project.maps()[&MapId(1)].dungeon();
    let (plan, expected) = reviewed_records();
    assert_eq!(map.records(), expected);
    assert_eq!(map.start(), Some(START));
    assert_eq!(map.dimensions(), Dimensions::default());
    assert_eq!(map.at(Cell::new(4, 3, 0)), Some(UNDER));
    assert_eq!(map.at(Cell::new(4, 3, 12)), Some(OVER));
    assert!(!map.exterior_walls());
    assert!(map.transitions().is_empty());
    assert_eq!(map.floors()[&MIDDLE], Cell::new(8, 2, 6));

    let compiled = map.compile();
    let mut links: BTreeSet<_> = plan.compile().links().keys().copied().collect();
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
    assert_eq!(compiled.boundaries().len(), map.boundaries().len());
    assert!(compiled.obstructed_floors().is_empty());
    assert_eq!(compiled.ramps().len(), 2);
    assert_eq!(compiled.ramps()[&(TOE, MIDDLE)].to, MIDDLE);
    assert_eq!(compiled.ramps()[&(MIDDLE, HEAD)].to, HEAD);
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
        serde_json::from_str(include_str!("../fixtures/bridge-tour.json")).unwrap();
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
fn the_sample_saves_unchanged_and_never_overwrites_an_existing_folder() {
    let root = TestDir::new();
    let (directory, project, mut binding) = generated(&root);
    let path = directory.join("project.json");
    let bytes = fs::read(&path).unwrap();
    let before = project.maps()[&MapId(1)].dungeon().records();
    assert_eq!(before, reviewed_records().1);
    assert!(project.save_bound(&mut binding).unwrap().unsynced.is_none());
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let reopened = Project::open(&directory).unwrap();
    let map = reopened.maps()[&MapId(1)].dungeon();
    assert_eq!(map.records(), before);
    walk_both_ways(&map.compile());

    assert!(matches!(
        bridge_project::create_bridge(&directory),
        Err(SaveError::BeforeReplace(err)) if err.kind() == io::ErrorKind::AlreadyExists
    ));
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let occupied = root.0.join("occupied");
    fs::create_dir(&occupied).unwrap();
    let sentinel = occupied.join("keep.txt");
    fs::write(&sentinel, b"existing contents").unwrap();
    assert!(matches!(
        bridge_project::create_bridge(&occupied),
        Err(SaveError::BeforeReplace(err)) if err.kind() == io::ErrorKind::AlreadyExists
    ));
    assert_eq!(fs::read(sentinel).unwrap(), b"existing contents");
    assert!(!occupied.join("project.json").exists());
}

#[test]
fn a_side_step_onto_the_ramp_is_open_whatever_step_size_is_stored() {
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
    for step_mm in [1, 187, 188, 250] {
        let compiled = compile_at(step_mm);
        assert_eq!(
            compiled.dimensions(),
            Dimensions {
                step_mm,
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
            assert_eq!(compiled.traversal(id), Some(&Traversal::Walk));
            let mut player = compiled.try_preview_at(from).unwrap();
            player.try_follow(id, |_| true).unwrap();
            assert_eq!(player.current(), to);
        }
    }
    assert_eq!(modern.dimensions(), defaults);
}

#[test]
fn the_deck_is_a_separate_floor_with_exact_headroom_below_it() {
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

/// Walk the tour as far as the floor before the bridge, then try to step under it.
fn step_under(map: &Dungeon) -> (CompiledMap, Result<(), FollowError>) {
    step_under_compiled(map.compile())
}

fn step_under_compiled(compiled: CompiledMap) -> (CompiledMap, Result<(), FollowError>) {
    let before = bridge::node(false, 3, 3);
    let approach = [32, 33, 34].map(NodeId);
    assert_eq!(approach.last(), Some(&before));
    let mut player = compiled.try_preview().unwrap();
    for &to in &approach {
        assert!(player.follow(LinkId::Neighbor(player.current(), to)));
    }
    let mut asked = 0;
    let result = player.try_follow(LinkId::Neighbor(before, UNDER), |_| {
        asked += 1;
        true
    });
    // A blocked step stops before runtime permission and leaves the walker where it was.
    assert_eq!(asked, usize::from(result.is_ok()));
    let after = player.current();
    assert_eq!(after, if result.is_ok() { UNDER } else { before });
    (compiled, result)
}

#[test]
fn a_bridge_lower_than_the_walker_blocks_the_culvert_before_permission() {
    let low = |level, reach| {
        explicit_perimeter::with_perimeter(
            &bridge::plan()
                .edited(&[Edit::Move(OVER, Cell::new(4, 3, level))])
                .unwrap(),
            reach,
        )
    };
    // Author the original narrow-admission perimeter explicitly for this fixture.
    // The lowered deck's west/east Walls are the first contacts from either side;
    // the slab itself also leaves no room to stand under it.
    let parapet = |map: &Dungeon, level, side| {
        let edge = Cell::new(4, 3, level).edge(side);
        let record = map.boundaries()[&edge];
        assert_eq!(record.kind, BoundaryKind::Wall);
        Obstruction::AuthoredBoundary(edge, record.id)
    };
    let slab = Obstruction::Surface(SurfaceRef::Floor(OVER));
    // 250 mm steps and an 1800 mm walker: 1750 mm of headroom is too low, 2000 mm is enough.
    let narrow = low(7, 10);
    let (compiled, result) = step_under_compiled(narrow.compile_with_ordinary_step_mm(250));
    assert_eq!(
        result,
        Err(FollowError::Blocked(parapet(&narrow, 7, Side::West)))
    );
    assert_eq!(compiled.obstructed_floors().get(&UNDER), Some(&slab));
    for (x, side) in [(3, Side::West), (5, Side::East)] {
        assert_eq!(
            compiled.traversal(LinkId::Neighbor(bridge::node(false, x, 3), UNDER)),
            Some(&Traversal::Blocked(parapet(&narrow, 7, side)))
        );
    }
    let (compiled, result) = step_under(&low(8, 70));
    assert_eq!(result, Ok(()));
    assert!(compiled.obstructed_floors().is_empty());

    // The demo deck sits exactly 3000 mm up. A walker that tall fits; one millimetre more doesn't.
    let tall = |body_height_mm| {
        explicit_perimeter::with_perimeter(
            &bridge::plan()
                .edited(&[Edit::SetDimensions(Dimensions {
                    body_height_mm,
                    ..Dimensions::default()
                })])
                .unwrap(),
            70,
        )
    };
    let (compiled, result) = step_under(&tall(3000));
    assert_eq!(result, Ok(()));
    assert!(compiled.obstructed_floors().is_empty());
    let obstructed = tall(3001);
    let (compiled, result) = step_under(&obstructed);
    let level = bridge::DECK_LEVEL;
    assert_eq!(
        result,
        Err(FollowError::Blocked(parapet(
            &obstructed,
            level,
            Side::West
        )))
    );
    assert_eq!(compiled.obstructed_floors().get(&UNDER), Some(&slab));
}

#[test]
fn ordinary_admission_opens_eligible_deck_faces_but_does_not_clear_the_culvert() {
    let slab = Obstruction::Surface(SurfaceRef::Floor(OVER));
    for level in [7, 8] {
        let deck = Cell::new(4, 3, level);
        let lowered = explicit_perimeter::with_perimeter(
            &bridge::plan().edited(&[Edit::Move(OVER, deck)]).unwrap(),
            70,
        );
        let (compiled, result) = step_under(&lowered);
        let admitted = level == 7;
        assert_eq!(
            result,
            if admitted {
                Err(FollowError::Blocked(slab))
            } else {
                Ok(())
            }
        );
        assert_eq!(
            compiled.obstructed_floors().get(&UNDER),
            admitted.then_some(&slab)
        );
        for (x, side) in [(3, Side::West), (5, Side::East)] {
            let neighbor = bridge::node(false, x, 3);
            assert_eq!(
                lowered.boundaries().contains_key(&deck.edge(side)),
                !admitted
            );
            for link in [
                LinkId::Neighbor(neighbor, OVER),
                LinkId::Neighbor(OVER, neighbor),
            ] {
                // Nominal deck links are not a claim of physical traversal.
                assert_eq!(compiled.links().contains_key(&link), admitted);
            }
            assert_eq!(
                compiled.traversal(LinkId::Neighbor(neighbor, UNDER)),
                Some(&if admitted {
                    Traversal::Blocked(slab)
                } else {
                    Traversal::Walk
                })
            );
        }
    }
}

#[test]
fn without_side_walls_the_deck_slab_alone_blocks_a_walker_too_tall_for_it() {
    // This raw plan has no perimeter Walls, so only the slab is overhead and the verdict names it.
    let open = |edit| {
        bridge::plan()
            .edited(&[Edit::SetExteriorWalls(false), edit])
            .unwrap()
    };
    let lowered = |level| Edit::Move(OVER, Cell::new(4, 3, level));
    let slab = Obstruction::Surface(SurfaceRef::Floor(OVER));
    let (compiled, result) = step_under(&open(lowered(7)));
    assert_eq!(result, Err(FollowError::Blocked(slab)));
    assert_eq!(compiled.obstructed_floors().get(&UNDER), Some(&slab));
    let (compiled, result) = step_under(&open(lowered(8)));
    assert_eq!(result, Ok(()));
    assert!(compiled.obstructed_floors().is_empty());

    let tall = |body_height_mm| {
        Edit::SetDimensions(Dimensions {
            body_height_mm,
            ..Dimensions::default()
        })
    };
    let (compiled, result) = step_under(&open(tall(3000)));
    assert_eq!(result, Ok(()));
    assert!(compiled.obstructed_floors().is_empty());
    let (compiled, result) = step_under(&open(tall(3001)));
    assert_eq!(result, Err(FollowError::Blocked(slab)));
    assert_eq!(compiled.obstructed_floors().get(&UNDER), Some(&slab));
}
