//! Bounded Rust readback against the seven checked #297 ordinary graph cases.
#![cfg(not(target_family = "wasm"))]

mod common;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::navigation::{CompiledMap, Link, LinkId, Travel};
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use common::TestDir;
use std::collections::BTreeMap;
use std::fs;

// The native #288 saved fixture, not a new translation of the compiled graph.
const FIXTURE: &[u8] =
    include_bytes!("../docs/reviews/evidence/2026-12-22-i126-ordinary-elevation/fixture.json");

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

const WALL: Boundary = Boundary {
    id: BoundaryId(1),
    kind: BoundaryKind::Wall,
};

fn site(z: i32, ticks: i32) -> Cell {
    Cell {
        x: 0,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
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
    assert!(dungeon.stair_runs().is_empty(), "{label}");
    assert!(dungeon.smooth_uphill_tiles().next().is_none(), "{label}");

    let expected_wall = wall.map(|(node, face)| (expected[&NodeId(node)].edge(face), WALL));
    let actual_walls = dungeon
        .boundaries()
        .iter()
        .map(|(&edge, &boundary)| (edge, boundary))
        .collect::<Vec<_>>();
    assert_eq!(
        actual_walls,
        expected_wall.into_iter().collect::<Vec<_>>(),
        "{label}: authored boundary"
    );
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
    let dir = TestDir::new();
    let manifest = dir.0.join("project.json");
    fs::write(&manifest, FIXTURE).unwrap();
    let project = Project::open(&dir.0).unwrap();

    let steps03 = project.maps()[&MapId(1)].dungeon();
    authored("ord_chain03", steps03, STEPS_03, None);
    graph("ord_chain03", &steps03.compile(), CHAIN_03);

    let steps07 = project.maps()[&MapId(3)].dungeon();
    authored("ord_chain07", steps07, STEPS_07, None);
    graph("ord_chain07", &steps07.compile(), CHAIN_07);

    let direct10 = project.maps()[&MapId(5)].dungeon();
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
    authored("ord_above_cap_refused", &above, ABOVE_CAP, None);
    graph("ord_above_cap_refused", &above.compile(), &[]);

    // Both wall arms start from the same unchanged authored three-floor map.
    // Only the affected pair must disappear; the other pair remains.
    for (label, node, face) in [
        ("ord_lower_wall", 211, Side::North),
        ("ord_upper_wall", 237, Side::South),
    ] {
        let walled = steps07
            .edited(&[Edit::SetBoundary(NodeId(node), face, WALL)])
            .unwrap();
        authored(label, &walled, STEPS_07, Some((node, face)));
        graph(label, &walled.compile(), UNRELATED_PAIR);
    }

    // An explicit 250 mm graph allowance is 10 exact ticks at this fixture's
    // 250 mm elevation increment. It is not the current default or a change
    // to the stored physical riser/transfer limit.
    graph(
        "ord_explicit_lower",
        &steps03.compile_with_ordinary_step_mm(250),
        &[],
    );

    authored("original map 3", steps07, STEPS_07, None);
    assert_eq!(fs::read(&manifest).unwrap().as_slice(), FIXTURE);
}
