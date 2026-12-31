//! Bounded Rust readback against the seven checked #297 ordinary graph cases.
#![cfg(not(target_family = "wasm"))]

mod common;
#[path = "../fixtures/explicit_perimeter.rs"]
mod explicit_perimeter;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::navigation::{CompiledMap, Link, LinkId, Travel};
use bdrpg::project::Project;
use bdrpg::spatial::{Cell, Elevation, Side};
use common::TestDir;
use std::collections::{BTreeMap, BTreeSet};

// Authored projections and independent checked expected records from
// verification/ordinary-default-162/checks.bend. Coordinates are x=0;
// (id, z, exact saved elevation ticks), North is decreasing z.
const STEPS_03: &[(u64, i32, i32)] = &[(11, 2, 0), (37, 1, 30), (92, 0, 100)];
const STEPS_07: &[(u64, i32, i32)] = &[(211, 2, 0), (237, 1, 70), (292, 0, 100)];
const DIRECT_10: &[(u64, i32, i32)] = &[(411, 1, 0), (492, 0, 100)];
const ABOVE_CAP: &[(u64, i32, i32)] = &[(211, 2, 0), (237, 1, 71)];

const CHAIN_03: &[(u64, u64)] = &[(11, 37), (37, 11), (37, 92), (92, 37)];
const CHAIN_07: &[(u64, u64)] = &[(211, 237), (237, 211), (237, 292), (292, 237)];
const UNRELATED_PAIR: &[(u64, u64)] = &[(237, 292), (292, 237)];

/// Above the numbers of the outer walls.
const WALL: Boundary = Boundary {
    id: BoundaryId(100),
    kind: BoundaryKind::Wall,
};

fn site(z: i32, ticks: i32) -> Cell {
    Cell {
        x: 0,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

/// A map of these floors with Auto Wall on and the outer walls that it paints, saved and opened
/// again.
fn saved(rows: &[(u64, i32, i32)]) -> Dungeon {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    edits.extend(
        rows.iter()
            .map(|&(id, z, ticks)| Edit::Paint(NodeId(id), site(z, ticks))),
    );
    let map = walled(&Dungeon::default().edited(&edits).unwrap());
    let mut project = Project::default();
    let id = project.add_map("Steps".into(), map).unwrap();
    let dir = TestDir::new();
    project.save(&dir.0).unwrap();
    Project::open(&dir.0).unwrap().maps()[&id].dungeon().clone()
}

/// With a wall on every side that has no floor within 0.7.
fn walled(map: &Dungeon) -> Dungeon {
    explicit_perimeter::with_perimeter(map, 70)
}

fn authored(label: &str, dungeon: &Dungeon, rows: &[(u64, i32, i32)], wall: Option<(u64, Side)>) {
    let floors = dungeon
        .floors()
        .iter()
        .map(|(&id, &cell)| (id, cell))
        .collect::<BTreeMap<_, _>>();
    let expected = rows
        .iter()
        .map(|&(id, z, ticks)| (NodeId(id), site(z, ticks)))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(floors, expected, "{label}: authored floor identities/sites");
    assert_eq!(dungeon.dimensions().elevation_mm, 250, "{label}");
    assert_eq!(dungeon.dimensions().step_mm, 250, "{label}");
    assert!(dungeon.transitions().is_empty(), "{label}");
    assert!(dungeon.smooth_uphill_tiles().next().is_none(), "{label}");

    // East and west there is nothing. North and south there can be the next step.
    let step = |z, ticks: i32| {
        let mut rows = rows.iter();
        rows.any(|&(_, at, other)| at == z && ticks.abs_diff(other) <= 70)
    };
    let mut expected_walls = BTreeSet::new();
    for &(_, z, ticks) in rows {
        let ends = [(Side::North, z - 1), (Side::South, z + 1)];
        let ends = ends.into_iter().filter(|&(_, z)| !step(z, ticks));
        let outer = [Side::East, Side::West].into_iter();
        for face in outer.chain(ends.map(|(face, _)| face)) {
            expected_walls.insert(site(z, ticks).edge(face));
        }
    }
    let boundaries = dungeon.boundaries();
    if let Some((node, face)) = wall {
        let edge = expected[&NodeId(node)].edge(face);
        assert_eq!(boundaries.get(&edge), Some(&WALL), "{label}: authored wall");
        assert!(expected_walls.insert(edge), "{label}: an inner side");
    }
    assert!(
        boundaries.iter().map(|(&edge, _)| edge).eq(expected_walls),
        "{label}: authored sides"
    );
    let mut kinds = boundaries.iter().map(|(_, side)| side.kind);
    assert!(kinds.all(|kind| kind == BoundaryKind::Wall), "{label}");
}

fn graph(label: &str, compiled: &CompiledMap, predicted: &[(u64, u64)]) {
    // Literal expected full typed graph, not a projected subset of actual
    // keys/values. Map equality deliberately ignores the Bend list order.
    let expected = predicted
        .iter()
        .map(|&(from, to)| {
            let (from, to) = (NodeId(from), NodeId(to));
            (
                LinkId::Neighbor(from, to),
                Link {
                    from,
                    to,
                    travel: Travel::Walk,
                },
            )
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        expected.len(),
        predicted.len(),
        "{label}: distinct literals"
    );
    assert_eq!(compiled.links(), &expected, "{label}: complete typed graph");
}

#[test]
fn exact_ordinary_default_topology_matches_checked_bend_cases() {
    let steps03 = &saved(STEPS_03);
    authored("ord_chain03", steps03, STEPS_03, None);
    graph("ord_chain03", &steps03.compile(), CHAIN_03);

    let steps07 = &saved(STEPS_07);
    authored("ord_chain07", steps07, STEPS_07, None);
    graph("ord_chain07", &steps07.compile(), CHAIN_07);

    let direct10 = &saved(DIRECT_10);
    authored("ord_direct10_refused", direct10, DIRECT_10, None);
    graph("ord_direct10_refused", &direct10.compile(), &[]);

    // One exact supported tick above the configured default. Derive this
    // two-floor fixture through ordinary edits, preserving the surviving IDs.
    let above = steps07
        .edited(&[
            Edit::Erase(NodeId(292)),
            Edit::Move(NodeId(237), site(1, 71)),
        ])
        .unwrap();
    let above = walled(&above);
    authored("ord_above_cap_refused", &above, ABOVE_CAP, None);
    graph("ord_above_cap_refused", &above.compile(), &[]);

    // Both wall arms start from the same unchanged authored three-floor map.
    // Only the affected pair must disappear; the other pair remains.
    for (label, node, face) in [
        ("ord_lower_wall", 211, Side::North),
        ("ord_upper_wall", 237, Side::South),
    ] {
        let shut = steps07
            .edited(&[Edit::SetBoundary(NodeId(node), face, WALL)])
            .unwrap();
        authored(label, &shut, STEPS_07, Some((node, face)));
        graph(label, &shut.compile(), UNRELATED_PAIR);
    }

    // An explicit 250 mm graph allowance is 10 exact ticks at this fixture's
    // 250 mm elevation increment. It is not the current default or a change
    // to the stored step size. With and without walls on the steps that it refuses.
    let lower = explicit_perimeter::with_perimeter(steps03, 10);
    assert_eq!(lower.boundaries().len(), steps03.boundaries().len() + 4);
    for map in [steps03, &lower] {
        let compiled = map.compile_with_ordinary_step_mm(250);
        graph("ord_explicit_lower", &compiled, &[]);
    }
}
