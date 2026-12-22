//! Exercise the native half of the same traces used by the packaged workshop tests.
#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::navigation::LinkId;
use bdrpg::spatial::{Cell, Side};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Route {
    name: String,
    cells: Vec<(i32, i32, i16)>,
    wall_after: Option<usize>,
    moves: Vec<Move>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Move {
    aim: u64,
    arrive: u64,
    native_arrive: Option<u64>,
}

fn node(index: u64) -> NodeId {
    NodeId(index + 1)
}

#[test]
fn native_walk_matches_workshop_route_fixtures() {
    let routes: Vec<Route> =
        serde_json::from_str(include_str!("../verification/movement-routes.json")).unwrap();
    for route in routes {
        let cells: Vec<_> = route
            .cells
            .iter()
            .map(|&(x, z, h)| Cell::new(x, z, h))
            .collect();
        let mut edits: Vec<_> = cells
            .iter()
            .enumerate()
            .map(|(i, &c)| Edit::Paint(node(i as u64), c))
            .collect();
        if let Some(i) = route.wall_after {
            let side = Side::ALL
                .into_iter()
                .find(|&s| cells[i].neighbor(s) == Some(cells[i + 1]))
                .unwrap();
            edits.push(Edit::SetBoundary(
                node(i as u64),
                side,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ));
        }
        edits.push(Edit::SetStart(Some(node(0))));
        // These shared historical Workshop traces deliberately retain the
        // old one-level (250 mm) admission, not the native #126 default.
        let compiled = Dungeon::default()
            .edited(&edits)
            .unwrap()
            .compile_with_ordinary_step_mm(250);
        let mut player = compiled.preview().unwrap();
        for step in route.moves {
            let from = player.current();
            let expected = node(step.native_arrive.unwrap_or(step.arrive));
            let moved = player.follow(LinkId::Neighbor(from, node(step.aim)));
            assert_eq!(moved, expected != from, "{}", route.name);
            assert_eq!(player.current(), expected, "{}", route.name);
        }
    }
}
