// The example's main is unused here; its analysis, text and fixtures are tested.
#[allow(dead_code)]
#[path = "../examples/reachability.rs"]
mod reachability;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::layout::SurfaceRef;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::reachability::analyze_cancellable;
use bdrpg::spatial::{Cell, Elevation, Side};
use reachability::{analyze, cardinal, door_and_shortcut, render, Report};
use std::collections::BTreeSet;

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const C: NodeId = NodeId(3);
const D: NodeId = NodeId(4);
const E: NodeId = NodeId(5);

fn ids(list: &[NodeId]) -> BTreeSet<NodeId> {
    list.iter().copied().collect()
}

fn portal(id: u64, from: NodeId, to: NodeId) -> Edit {
    Edit::AddTransition(Transition {
        id: TransitionId(id),
        from,
        to,
        kind: TransitionKind::Portal,
    })
}

/// A and B share an open edge; C, D and E stand apart. Start is A.
fn rooms(extra: &[Edit]) -> Dungeon {
    let mut edits = vec![
        Edit::Paint(A, Cell::new(0, 0, 0)),
        Edit::Paint(B, Cell::new(1, 0, 0)),
        Edit::Paint(C, Cell::new(5, 5, 0)),
        Edit::Paint(D, Cell::new(6, 5, 0)),
        Edit::Paint(E, Cell::new(-5, -5, 0)),
        Edit::SetStart(Some(A)),
    ];
    edits.extend_from_slice(extra);
    Dungeon::default().edited(&edits).unwrap()
}

fn report(map: &Dungeon) -> Report {
    analyze(&map.compile()).unwrap()
}

#[test]
fn a_one_way_portal_reaches_a_wing_with_no_way_back() {
    // A -> C, and C opens onto D. E -> A points into Start but nothing reaches E.
    let map = rooms(&[portal(1, A, C), portal(2, E, A)]);
    assert_eq!(
        report(&map),
        Report {
            start: A,
            reachable: ids(&[A, B, C, D]),
            unreachable: ids(&[E]),
            no_way_back: ids(&[C, D]),
        }
    );
}

#[test]
fn parallel_links_a_self_loop_and_a_return_through_a_later_arrival() {
    // Two portals A -> C and a portal C -> C change nothing. B is first reached by walking
    // from A, so the way back from the wing, D -> B, is a later arrival at B, not the move
    // that first reached it. E -> B arrives at B too, but nothing reaches E.
    let map = rooms(&[
        portal(1, A, C),
        portal(2, A, C),
        portal(3, C, C),
        portal(4, D, B),
        portal(5, E, B),
    ]);
    assert_eq!(
        report(&map),
        Report {
            start: A,
            reachable: ids(&[A, B, C, D]),
            unreachable: ids(&[E]),
            no_way_back: ids(&[]),
        }
    );
}

#[test]
fn a_return_portal_makes_the_wing_two_way() {
    // D -> A closes the loop, so every space in the wing can get back to Start.
    let map = rooms(&[portal(1, A, C), portal(2, D, A)]);
    assert_eq!(
        report(&map),
        Report {
            start: A,
            reachable: ids(&[A, B, C, D]),
            unreachable: ids(&[E]),
            no_way_back: BTreeSet::new(),
        }
    );
}

#[test]
fn a_walk_between_neighbors_is_two_way_and_islands_are_unreachable() {
    // C-D form a second connected island; E stands alone. No transitions at all.
    let map = rooms(&[]);
    assert_eq!(
        report(&map),
        Report {
            start: A,
            reachable: ids(&[A, B]),
            unreachable: ids(&[C, D, E]),
            no_way_back: BTreeSet::new(),
        }
    );
}

#[test]
fn authored_flat_fork_and_separate_wing_have_reciprocal_walks() {
    const START: NodeId = NodeId(31);
    const FORK: NodeId = NodeId(7);
    const NORTH_ARM: NodeId = NodeId(61);
    const NORTH_END: NodeId = NodeId(26);
    const EAST_ARM: NodeId = NodeId(52);
    const SOUTH_END: NodeId = NodeId(17);
    const WING_ENTRY: NodeId = NodeId(83);
    const WING_END: NodeId = NodeId(29);

    //         NORTH_END
    //             |
    //         NORTH_ARM
    //             |
    // START --- FORK --- EAST_ARM
    //                       |
    //                   SOUTH_END   .   WING_ENTRY --- WING_END
    //
    // The dot at (1, 1) is an empty cell. These are ordinary flat floors on
    // today's four-way grid, with no boundaries or authored transitions.
    let floors = Dungeon::default()
        .edited(&[
            Edit::SetExteriorWalls(false),
            Edit::Paint(START, Cell::new(-2, 0, 0)),
            Edit::Paint(FORK, Cell::new(-1, 0, 0)),
            Edit::Paint(NORTH_ARM, Cell::new(-1, -1, 0)),
            Edit::Paint(NORTH_END, Cell::new(-1, -2, 0)),
            Edit::Paint(EAST_ARM, Cell::new(0, 0, 0)),
            Edit::Paint(SOUTH_END, Cell::new(0, 1, 0)),
            Edit::Paint(WING_ENTRY, Cell::new(2, 1, 0)),
            Edit::Paint(WING_END, Cell::new(3, 1, 0)),
        ])
        .expect("ordinary flat fixture");

    // Derive the sets and walk orders from the authored layout, not from
    // the compiled links used by the report. Switch only the authored Start.
    let main: &[NodeId] = &[START, FORK, NORTH_ARM, NORTH_END, EAST_ARM, SOUTH_END];
    let wing: &[NodeId] = &[WING_ENTRY, WING_END];
    let main_walk: &[NodeId] = &[
        START, FORK, NORTH_ARM, NORTH_END, NORTH_ARM, FORK, EAST_ARM, SOUTH_END, EAST_ARM, FORK,
        START,
    ];
    let wing_walk: &[NodeId] = &[WING_ENTRY, WING_END, WING_ENTRY];
    for (walk, reachable, unreachable, [near, far]) in [
        (main_walk, main, wing, [SOUTH_END, WING_ENTRY]),
        (wing_walk, wing, main, [WING_ENTRY, SOUTH_END]),
    ] {
        let start = walk[0];
        let map = floors
            .edited(&[Edit::SetStart(Some(start))])
            .expect("authored Start is on a floor")
            .compile();
        assert_eq!(
            analyze(&map).expect("reachable-space report"),
            Report {
                start,
                reachable: ids(reachable),
                unreachable: ids(unreachable),
                no_way_back: BTreeSet::new(),
            },
            "Start {start:?}"
        );

        // Replay both branches (or the local wing walk) without resetting
        // the Preview. Try crossing the gap from its actual near floor.
        let mut preview = map.try_preview().expect("can stand at authored Start");
        for pair in walk.windows(2) {
            let [from, to] = [pair[0], pair[1]];
            assert_eq!(preview.current(), from);
            if from == near {
                let gap = LinkId::Neighbor(near, far);
                assert_eq!(
                    preview.try_follow(gap, |_| true),
                    Err(FollowError::MissingLink(gap)),
                    "{gap:?}"
                );
                assert_eq!(preview.current(), near, "{gap:?}");
            }
            let link = LinkId::Neighbor(from, to);
            assert_eq!(map.traversal(link), Some(&Traversal::Walk), "{link:?}");
            assert!(preview.follow(link), "{link:?}");
            assert_eq!(preview.current(), to, "{link:?}");
        }
        assert_eq!(preview.current(), start);
    }
}

#[test]
fn walls_split_neighbors_and_doors_join_them() {
    let side = |kind| {
        rooms(&[Edit::SetBoundary(
            A,
            Side::East,
            Boundary {
                id: BoundaryId(1),
                kind,
            },
        )])
    };
    assert_eq!(report(&side(BoundaryKind::Wall)).reachable, ids(&[A]));
    for kind in [BoundaryKind::Door, BoundaryKind::Opening] {
        let found = report(&side(kind));
        assert_eq!(found.reachable, ids(&[A, B]), "{kind:?}");
        assert!(found.no_way_back.is_empty(), "{kind:?}");
    }
}

/// A is the opposing .30 floor, B is the .90 roof over the walled zero
/// floor, and C is an ordinary lower exit. The wall's own-column cap
/// leaves the B/A step physically blocked without suppressing its link.
fn capped_wall_rooms(extra: &[Edit]) -> Dungeon {
    let lower = NodeId(9);
    let mut edits = vec![
        Edit::Paint(A, Cell::new(0, 0, 3)),
        Edit::Paint(B, Cell::new(1, 0, 9)),
        Edit::Paint(C, Cell::new(-1, 0, 3)),
        Edit::Paint(lower, Cell::new(1, 0, 0)),
        Edit::SetBoundary(
            lower,
            Side::West,
            Boundary {
                id: BoundaryId(1),
                kind: BoundaryKind::Wall,
            },
        ),
        Edit::SetStart(Some(A)),
    ];
    edits.extend_from_slice(extra);
    Dungeon::default().edited(&edits).unwrap()
}

#[test]
fn a_link_with_a_blocked_traversal_is_not_followed() {
    let lower = NodeId(9);
    let wall = Obstruction::AuthoredBoundary(Cell::new(1, 0, 0).edge(Side::West), BoundaryId(1));
    let blocked = capped_wall_rooms(&[]).compile();
    for (from, to) in [(A, B), (B, A)] {
        assert_eq!(
            blocked.traversal(LinkId::Neighbor(from, to)),
            Some(&Traversal::Blocked(wall))
        );
    }
    for (from, to) in [(A, lower), (lower, A)] {
        assert_eq!(blocked.traversal(LinkId::Neighbor(from, to)), None);
    }
    for (from, to) in [(A, C), (C, A)] {
        assert_eq!(
            blocked.traversal(LinkId::Neighbor(from, to)),
            Some(&Traversal::Walk)
        );
    }
    assert_eq!(
        analyze(&blocked).unwrap(),
        Report {
            start: A,
            reachable: ids(&[A, C]),
            unreachable: ids(&[B, lower]),
            no_way_back: BTreeSet::new(),
        }
    );

    // The two formerly contrasted same-height upper walks now both clear:
    // the wall ends at its own column's first upper floor (or nominal top).
    for level in [4, 12] {
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(A, Cell::new(0, 0, level)),
                Edit::Paint(B, Cell::new(1, 0, level)),
                Edit::Paint(lower, Cell::new(0, 0, 0)),
                Edit::SetBoundary(
                    lower,
                    Side::East,
                    Boundary {
                        id: BoundaryId(1),
                        kind: BoundaryKind::Wall,
                    },
                ),
                Edit::SetStart(Some(A)),
            ])
            .unwrap()
            .compile();
        for (from, to) in [(A, B), (B, A)] {
            assert_eq!(
                map.traversal(LinkId::Neighbor(from, to)),
                Some(&Traversal::Walk)
            );
        }
        assert_eq!(
            analyze(&map).unwrap(),
            Report {
                start: A,
                reachable: ids(&[A, B]),
                unreachable: ids(&[lower]),
                no_way_back: BTreeSet::new(),
            }
        );
    }
}

#[test]
fn a_usable_portal_beside_a_blocked_walk_to_the_same_space_is_followed() {
    // A -> B has a blocked walk before its portal in link order. The
    // independent ordinary lower exit C must still work and return.
    let lower = NodeId(9);
    let map = capped_wall_rooms(&[portal(1, A, B)]).compile();
    let wall = Obstruction::AuthoredBoundary(Cell::new(1, 0, 0).edge(Side::West), BoundaryId(1));
    let walk = LinkId::Neighbor(A, B);
    let portal = LinkId::Transition(TransitionId(1));
    assert_eq!(
        map.links()
            .iter()
            .filter_map(|(&id, link)| (link.from == A && link.to == B).then_some(id))
            .collect::<Vec<_>>(),
        [walk, portal]
    );
    assert_eq!(map.traversal(walk), Some(&Traversal::Blocked(wall)));
    assert_eq!(
        map.traversal(LinkId::Neighbor(B, A)),
        Some(&Traversal::Blocked(wall))
    );
    assert_eq!(map.traversal(portal), Some(&Traversal::Portal));
    for (from, to) in [(A, C), (C, A)] {
        assert_eq!(
            map.traversal(LinkId::Neighbor(from, to)),
            Some(&Traversal::Walk)
        );
    }
    assert_eq!(
        analyze(&map).unwrap(),
        Report {
            start: A,
            reachable: ids(&[A, B, C]),
            unreachable: ids(&[lower]),
            no_way_back: ids(&[B]),
        }
    );
}

#[test]
fn every_reported_route_replays_in_a_preview() {
    // The report's verdicts must agree with walking: each reachable space is reached by
    // following some sequence of links, and each no-way-back space has no link sequence
    // home. Check both against a brute-force search over `Preview::try_follow`.
    let map = rooms(&[portal(1, A, C), portal(2, E, A)]).compile();
    let found = analyze(&map).unwrap();
    let links: Vec<LinkId> = map.links().keys().copied().collect();
    // Every route of up to four links from Start, as the sequence of spaces visited.
    let mut frontier = vec![vec![]];
    let mut visits: BTreeSet<Vec<NodeId>> = BTreeSet::new();
    for _ in 0..4 {
        let mut next = Vec::new();
        for route in &frontier {
            for &id in &links {
                let mut player = map.try_preview().unwrap();
                let mut walked: Vec<NodeId> = vec![player.current()];
                for &step in route {
                    assert!(player.follow(step));
                    walked.push(player.current());
                }
                if player.follow(id) {
                    walked.push(player.current());
                    visits.insert(walked);
                    let mut longer: Vec<LinkId> = route.clone();
                    longer.push(id);
                    next.push(longer);
                }
            }
        }
        frontier = next;
    }
    let reached: BTreeSet<NodeId> = visits.iter().flatten().copied().collect();
    assert_eq!(reached, found.reachable);
    for &space in &found.reachable {
        let returns = visits.iter().any(|walk| {
            let at = walk.iter().position(|&n| n == space);
            at.is_some_and(|i| walk[i + 1..].contains(&A))
        });
        assert_eq!(returns, !found.no_way_back.contains(&space), "{space:?}");
    }
}

#[test]
fn a_missing_or_obstructed_start_is_an_error() {
    let missing = rooms(&[Edit::SetStart(None)]);
    assert_eq!(analyze(&missing.compile()), Err(FollowError::MissingStart));
    // A floor one step above Start's cell leaves no headroom on it.
    let roof = NodeId(9);
    let covered = rooms(&[Edit::Paint(roof, Cell::new(0, 0, 7))]);
    assert_eq!(
        analyze(&covered.compile()),
        Err(FollowError::Blocked(Obstruction::Surface(
            SurfaceRef::Floor(roof)
        )))
    );
}

#[test]
fn cancellation_never_returns_a_partial_report() {
    let map = rooms(&[portal(1, A, C), portal(2, E, A)]).compile();
    let expected = Report {
        start: A,
        reachable: ids(&[A, B, C, D]),
        unreachable: ids(&[E]),
        no_way_back: ids(&[C, D]),
    };
    let mut checkpoints = 0;
    assert_eq!(
        analyze_cancellable(&map, || {
            checkpoints += 1;
            false
        }),
        Ok(Some(expected))
    );
    // More than a check at just the start and end: forward exploration, replay,
    // backward traversal and report assembly must all be interruptible.
    assert!(checkpoints > map.links().len());
    for stop_at in 1..=checkpoints {
        let mut calls = 0;
        assert_eq!(
            analyze_cancellable(&map, || {
                calls += 1;
                calls == stop_at
            }),
            Ok(None),
            "cancel at checkpoint {stop_at}"
        );
        assert_eq!(calls, stop_at, "the cancellation ends this run");
    }
}

#[test]
fn stacked_fractional_spaces_keep_their_exact_ids_and_cells() {
    let lower = Cell {
        x: 5,
        z: -1,
        level: Elevation::from_tenths(-3).unwrap(),
    };
    let upper = Cell {
        level: Elevation::from_tenths(81).unwrap(),
        ..lower
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(A, Cell::new(0, 0, 0)),
            Edit::Paint(B, lower),
            Edit::Paint(C, upper),
            Edit::SetStart(Some(A)),
            portal(1, A, C),
        ])
        .unwrap()
        .compile();
    let report = analyze_cancellable(&map, || false).unwrap().unwrap();
    assert_eq!(
        report,
        Report {
            start: A,
            reachable: ids(&[A, C]),
            unreachable: ids(&[B]),
            no_way_back: ids(&[C]),
        }
    );
    assert_eq!(
        render(&map, &report),
        "Start at 1 at (0, 0) elevation 0\n\
         Reachable: 2 of 3 Tile Spaces\n\
         Unreachable (1):\n  \
         2 at (5, -1) elevation -0.3\n\
         No way back (1):\n  \
         3 at (5, -1) elevation 8.1\n"
    );
}

#[test]
fn the_fixtures_report_every_space_reachable_and_returning() {
    let cardinal = cardinal::map().compile();
    assert_eq!(
        render(&cardinal, &analyze(&cardinal).unwrap()),
        "Start at 10 at (-1, 0) elevation 0\n\
         Reachable: 4 of 4 Tile Spaces\n\
         Unreachable: none\n\
         No way back: none\n"
    );
    // The archive's shortcut portal is one-way, but the door route walks back to Start.
    let archive = door_and_shortcut::map().compile();
    assert_eq!(
        render(&archive, &analyze(&archive).unwrap()),
        "Start at 1 at (0, 1) elevation 0\n\
         Reachable: 5 of 5 Tile Spaces\n\
         Unreachable: none\n\
         No way back: none\n"
    );
}

#[test]
fn the_report_lists_each_problem_space_with_its_cell() {
    let map = rooms(&[portal(1, A, C)]).compile();
    assert_eq!(
        render(&map, &analyze(&map).unwrap()),
        "Start at 1 at (0, 0) elevation 0\n\
         Reachable: 4 of 5 Tile Spaces\n\
         Unreachable (1):\n  \
         5 at (-5, -5) elevation 0\n\
         No way back (2):\n  \
         3 at (5, 5) elevation 0\n  \
         4 at (6, 5) elevation 0\n"
    );
}

#[test]
fn an_obstructed_space_says_what_blocks_it() {
    let roof = NodeId(9);
    let map = rooms(&[Edit::Paint(roof, Cell::new(-5, -5, 7))]).compile();
    assert_eq!(
        render(&map, &analyze(&map).unwrap()),
        "Start at 1 at (0, 0) elevation 0\n\
         Reachable: 2 of 6 Tile Spaces\n\
         Unreachable (4):\n  \
         3 at (5, 5) elevation 0\n  \
         4 at (6, 5) elevation 0\n  \
         5 at (-5, -5) elevation 0, obstructed by Surface(Floor(NodeId(9)))\n  \
         9 at (-5, -5) elevation 7\n\
         No way back: none\n"
    );
}
