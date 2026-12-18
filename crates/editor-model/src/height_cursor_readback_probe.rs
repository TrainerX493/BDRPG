//! Disposable #161 readback prototype. No product path or disk access.

use super::Session;
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::project::{MapId, Project};
use bdrpg::records::MapRecords;
use bdrpg::spatial::{Cell, Side};
use std::path::PathBuf;

const TARGET: usize = 0;
const PEER: usize = 1;
const CAP: usize = 50;
const BRANCH: usize = CAP + 1;
const PEER_MM: [u32; 4] = [3000, 3550, 3730, 3860];

fn expected_height(map: usize, slot: usize) -> u32 {
    match (map, slot) {
        (TARGET, BRANCH) => 4225,
        (TARGET, i) => 3000 + i as u32,
        (PEER, i) => PEER_MM[i],
        _ => unreachable!(),
    }
}

fn seed(node: u64, wall: u64, x: i32, facing: Side) -> Dungeon {
    let floor = NodeId(node);
    Dungeon::default()
        .edited(&[
            Edit::Paint(floor, Cell::new(x, 0, 0)),
            Edit::SetBoundary(
                floor,
                Side::North,
                Boundary {
                    id: BoundaryId(wall),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::SetStart(Some(floor)),
            Edit::SetStartFacing(floor, facing),
        ])
        .unwrap()
}

struct Run {
    session: Session,
    maps: [MapId; 2],
    seed_records: [MapRecords; 2],
    seed_facing: [Option<Side>; 2],
    labels: [Vec<u64>; 2],
}

fn record_apply(session: &mut Session, id: MapId, mm: u32, labels: &mut Vec<u64>) {
    assert_eq!(session.map_id(), id);
    assert_eq!(session.set_wall_height(id, mm), Ok(true));
    assert_eq!(session.map().dungeon().dimensions().wall_height_mm, mm);
    let new_label = session.revision();
    assert!(!labels.contains(&new_label));
    labels.push(new_label);
}

// Each probe rebuilds this same prefix in a fresh, purely in-memory Session.
// Labels are observed when the legitimate frames are created; the oracle below
// uses those as identity tokens, not as predictions of numeric label allocation.
fn rebuild(branched: bool) -> Run {
    let a = seed(7, 23, 0, Side::East);
    let b = seed(16, 31, 4, Side::West);
    let seed_records = [a.records(), b.records()];
    let seed_facing = [a.start_facing(), b.start_facing()];
    let mut project = Project::default();
    let a = project.add_map("Target".into(), a).unwrap();
    let b = project.add_map("Peer".into(), b).unwrap();
    let mut session = Session::new(project, PathBuf::new(), Some(a), false, None).unwrap();

    let mut a_labels = vec![session.revision()];
    for slot in 1..=CAP {
        record_apply(
            &mut session,
            a,
            expected_height(TARGET, slot),
            &mut a_labels,
        );
    }
    assert!(session.undo());
    assert_eq!(session.revision(), a_labels[CAP - 1]);

    assert!(session.open_map(b));
    let mut b_labels = vec![session.revision()];
    for mm in PEER_MM.into_iter().skip(1) {
        record_apply(&mut session, b, mm, &mut b_labels);
    }
    assert!(session.undo());
    assert!(session.undo());
    assert_eq!(session.revision(), b_labels[1]);

    assert!(session.open_map(a));
    assert_eq!(session.revision(), a_labels[CAP - 1]);
    if branched {
        record_apply(
            &mut session,
            a,
            expected_height(TARGET, BRANCH),
            &mut a_labels,
        );
    }
    Run {
        session,
        maps: [a, b],
        seed_records,
        seed_facing,
        labels: [a_labels, b_labels],
    }
}

#[derive(Debug, Eq, PartialEq)]
struct MapReadback {
    records: MapRecords,
    facing: Option<Side>,
    availability: (bool, bool),
}

#[derive(Debug, Eq, PartialEq)]
struct Readback {
    open: MapId,
    revision: u64,
    active_availability: (bool, bool),
    maps: [MapReadback; 2],
}

fn observe(session: &Session, ids: [MapId; 2]) -> Readback {
    let maps = session.project().maps();
    assert_eq!(maps.len(), ids.len());
    Readback {
        open: session.map_id(),
        revision: session.revision(),
        active_availability: (session.can_undo(), session.can_redo()),
        maps: ids.map(|id| {
            let map = &maps[&id];
            MapReadback {
                records: map.dungeon().records(),
                facing: map.dungeon().start_facing(),
                availability: (map.can_undo(), map.can_redo()),
            }
        }),
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Undo,
    Redo,
}

#[derive(Clone, Copy)]
struct At {
    slot: usize,
    availability: (bool, bool),
}

fn at(slot: usize, can_undo: bool, can_redo: bool) -> At {
    At {
        slot,
        availability: (can_undo, can_redo),
    }
}

#[track_caller]
fn compare_view(run: &Run, view: &Readback, open: usize, expected: [At; 2], phase: &str) {
    assert_eq!(view.open, run.maps[open], "{phase}: open map");
    assert_eq!(
        view.revision, run.labels[open][expected[open].slot],
        "{phase}: current revision label"
    );
    assert_eq!(
        view.active_availability, expected[open].availability,
        "{phase}: open-map availability"
    );
    for (map, expected) in expected.into_iter().enumerate() {
        let mut records = run.seed_records[map].clone();
        records.spatial.as_mut().unwrap().dimensions.wall_height_mm =
            expected_height(map, expected.slot);
        assert_eq!(
            view.maps[map].records, records,
            "{phase}: map {map} records"
        );
        assert_eq!(
            view.maps[map].facing, run.seed_facing[map],
            "{phase}: map {map} Start facing"
        );
        assert_eq!(
            view.maps[map].availability, expected.availability,
            "{phase}: map {map} availability"
        );
    }
}

fn probe(
    phase: &str,
    branched: bool,
    open: usize,
    direction: Direction,
    path: &[At],
    peer: At,
    anchor: &[Vec<u64>; 2],
) {
    let mut run = rebuild(branched);
    let a_count = if branched { CAP + 2 } else { CAP + 1 };
    assert_eq!(
        run.labels[TARGET].as_slice(),
        &anchor[TARGET][..a_count],
        "{phase}: target label replay"
    );
    assert_eq!(run.labels[PEER], anchor[PEER], "{phase}: peer label replay");
    assert!(run.session.open_map(run.maps[open]));
    let before = observe(&run.session, run.maps);
    // path includes the start and every expected directional success, so
    // exactly path.len() attempts includes one more at the empty boundary.
    let actual: Vec<_> = (0..path.len())
        .map(|_| {
            let moved = match direction {
                Direction::Undo => run.session.undo(),
                Direction::Redo => run.session.redo(),
            };
            (moved, observe(&run.session, run.maps))
        })
        .collect();
    let compact = |view: &Readback| {
        (
            view.revision,
            view.maps.each_ref().map(|m| {
                (
                    m.records
                        .spatial
                        .as_ref()
                        .map(|r| r.dimensions.wall_height_mm),
                    m.availability,
                )
            }),
        )
    };
    let steps: Vec<_> = actual
        .iter()
        .map(|(moved, row)| (*moved, compact(row)))
        .collect();
    println!("{phase}: before {:?}; attempts {steps:?}", compact(&before));
    let pair = |active| {
        if open == TARGET {
            [active, peer]
        } else {
            [peer, active]
        }
    };
    compare_view(&run, &before, open, pair(path[0]), phase);
    for (i, (moved, readback)) in actual.iter().enumerate() {
        let should_move = i + 1 < path.len();
        let expected = path[(i + 1).min(path.len() - 1)];
        let step_name = format!("{phase}, attempt {}", i + 1);
        assert_eq!(*moved, should_move, "{step_name}: actual {readback:?}");
        compare_view(&run, readback, open, pair(expected), &step_name);
    }
}

#[test]
fn wall_height_history_projection_at_branch_boundary() {
    let anchor = rebuild(true).labels;
    let peer = at(1, true, true);
    let old_target = at(CAP - 1, true, true);
    let forked_target = at(BRANCH, true, false);

    // Independent reference paths, not computed from Session flags or results.
    let armed_undo: Vec<_> = std::iter::once(old_target)
        .chain((0..(CAP - 1)).rev().map(|slot| at(slot, slot > 0, true)))
        .collect();
    let branched_undo: Vec<_> = std::iter::once(forked_target)
        .chain((0..CAP).rev().map(|slot| at(slot, slot > 0, true)))
        .collect();
    let armed_redo = [old_target, at(CAP, true, false)];
    let branched_redo = [forked_target];
    let peer_undo = [peer, at(0, false, true)];
    let peer_redo = [peer, at(2, true, true), at(3, true, false)];
    use Direction::{Redo, Undo};
    for (phase, branched, open, dir, path, other) in [
        ("armed A Undo", false, TARGET, Undo, &armed_undo[..], peer),
        ("armed A Redo", false, TARGET, Redo, &armed_redo[..], peer),
        (
            "branched A Undo",
            true,
            TARGET,
            Undo,
            &branched_undo[..],
            peer,
        ),
        (
            "branched A Redo",
            true,
            TARGET,
            Redo,
            &branched_redo[..],
            peer,
        ),
        (
            "branched peer Undo",
            true,
            PEER,
            Undo,
            &peer_undo[..],
            forked_target,
        ),
        (
            "branched peer Redo",
            true,
            PEER,
            Redo,
            &peer_redo[..],
            forked_target,
        ),
    ] {
        probe(phase, branched, open, dir, path, other, &anchor);
    }
}

#[test]
fn wall_height_undo_redo_preserves_equal_height_revisions() {
    let mut dimensions = Dungeon::default().dimensions();
    dimensions.door_height_mm = 2000;
    dimensions.wall_height_mm = 3000;
    let dungeon = Dungeon::default()
        .edited(&[Edit::SetDimensions(dimensions)])
        .unwrap();
    let mut project = Project::default();
    let map = project.add_map("Repeated Height".into(), dungeon).unwrap();
    let mut session = Session::new(project, PathBuf::new(), Some(map), false, None).unwrap();

    let check = |session: &Session, height, revision, availability, phase| {
        assert_eq!(
            (
                session.map_id(),
                session.map().dungeon().dimensions().wall_height_mm,
                session.revision(),
                (session.can_undo(), session.can_redo()),
            ),
            (map, height, revision, availability),
            "{phase}"
        );
    };

    let initial = session.revision();
    check(&session, 3000, initial, (false, false), "initial");

    assert_eq!(session.set_wall_height(map, 3375), Ok(true));
    let raised = session.revision();
    assert_ne!(raised, initial);
    check(&session, 3375, raised, (true, false), "raised height");

    // Returning to an earlier height is still a change from the current height.
    assert_eq!(session.set_wall_height(map, 3000), Ok(true));
    let lowered = session.revision();
    assert_ne!(lowered, initial);
    assert_ne!(lowered, raised);
    check(&session, 3000, lowered, (true, false), "lowered height");

    for (phase, direction, height, revision, availability) in [
        ("first Undo", Direction::Undo, 3375, raised, (true, true)),
        ("second Undo", Direction::Undo, 3000, initial, (false, true)),
        ("first Redo", Direction::Redo, 3375, raised, (true, true)),
        ("second Redo", Direction::Redo, 3000, lowered, (true, false)),
    ] {
        let moved = match direction {
            Direction::Undo => session.undo(),
            Direction::Redo => session.redo(),
        };
        assert!(moved, "{phase}: expected a history move");
        check(&session, height, revision, availability, phase);
    }
}

#[test]
fn wall_height_rejection_preserves_both_maps_redo() {
    use super::{Rejection, RejectionTarget};
    use bdrpg::dungeon::EditError;
    use bdrpg::project::MapEditError;

    let target_seed = seed(7, 23, 0, Side::East);
    let peer_seed = seed(16, 31, 4, Side::West);
    let originals = [&target_seed, &peer_seed].map(|map| MapReadback {
        records: map.records(),
        facing: map.start_facing(),
        availability: (false, true),
    });
    let mut project = Project::default();
    let target = project.add_map("Target".into(), target_seed).unwrap();
    let peer = project.add_map("Peer".into(), peer_seed).unwrap();
    let maps = [target, peer];
    let mut session = Session::new(project, PathBuf::new(), Some(peer), false, None).unwrap();

    // Both futures are real changes at independently retained revision labels.
    let arm_redo = |session: &mut Session, id, mm| {
        assert!(session.open_map(id));
        let initial = session.revision();
        assert_eq!(session.set_wall_height(id, mm), Ok(true));
        assert_eq!(session.map().dungeon().dimensions().wall_height_mm, mm);
        let edited = session.revision();
        assert_ne!(edited, initial);
        assert!(session.undo());
        (initial, edited)
    };
    let (peer_initial, peer_edited) = arm_redo(&mut session, peer, 3860);
    let (target_initial, target_edited) = arm_redo(&mut session, target, 3375);

    // This separate edit reaches transaction validation and leaves a diagnostic.
    // Wall Height's argument refusal is returned to the caller, not published
    // over that diagnostic.
    let prior = Rejection {
        error: MapEditError::Edit(EditError::MissingNode(NodeId(99))),
        target: RejectionTarget::Map,
    };
    assert_eq!(session.set_start(NodeId(99)), Err(prior.error));
    assert_eq!(session.rejection(), Some(prior));
    let compiled = session.compiled().clone();
    let playable = session.playable();
    let mut expected = Readback {
        open: target,
        revision: target_initial,
        active_availability: (false, true),
        maps: originals,
    };
    assert_eq!(observe(&session, maps), expected, "both Redos armed");
    assert!(!session.unsaved());

    // Exceed the documented 100 m limit by one millimeter while staying
    // above the door height, so this exercises the upper bound.
    let refused = session.set_wall_height(target, 100_001);
    assert!(
        matches!(
            refused,
            Err(MapEditError::Edit(EditError::InvalidDimensions(_)))
        ),
        "100001 mm should be refused as invalid dimensions, got {refused:?}"
    );
    assert_eq!(observe(&session, maps), expected, "after invalid height");
    assert!(!session.unsaved());
    assert_eq!(session.rejection(), Some(prior));
    assert_eq!(session.compiled(), &compiled);
    assert_eq!(session.playable(), playable);

    // Availability alone cannot show that the correct future survived. Read
    // both restored revisions and complete authored records through real Redo.
    for (slot, initial, edited, mm) in [
        (TARGET, target_initial, target_edited, 3375),
        (PEER, peer_initial, peer_edited, 3860),
    ] {
        let id = maps[slot];
        if slot == PEER {
            assert!(session.open_map(id));
            expected.open = id;
            expected.revision = initial;
            expected.active_availability = (false, true);
            assert_eq!(observe(&session, maps), expected, "peer opened for Redo");
        }
        assert!(session.redo(), "map {id:?} still has its Redo");
        expected.revision = edited;
        expected.active_availability = (true, false);
        let frame = &mut expected.maps[slot];
        frame.availability = (true, false);
        let dimensions = &mut frame.records.spatial.as_mut().unwrap().dimensions;
        dimensions.wall_height_mm = mm;
        assert_eq!(observe(&session, maps), expected, "Redo on {id:?}");
        assert!(session.unsaved());
        assert_eq!(session.rejection(), None);
    }
}

#[test]
fn wall_height_and_start_facing_keep_ordered_history() {
    const START: NodeId = NodeId(7);
    let target_seed = seed(START.0, 23, 0, Side::East);
    let target_records = target_seed.records();
    let peer_seed = seed(16, 31, 4, Side::West);
    let expected_peer = MapReadback {
        records: peer_seed.records(),
        facing: Some(Side::West),
        availability: (false, false),
    };
    let mut project = Project::default();
    let peer = project.add_map("Peer".into(), peer_seed).unwrap();
    let target = project.add_map("Target".into(), target_seed).unwrap();
    let mut session = Session::new(project, PathBuf::new(), Some(target), false, None).unwrap();

    // Only wall height changes in these records, so their equality also checks
    // that the authored Start tile ID and the unrelated records are preserved.
    let check = |session: &Session, (height, facing), revision, availability, phase| {
        let actual = observe(session, [target, peer]);
        let mut records = target_records.clone();
        records.spatial.as_mut().unwrap().dimensions.wall_height_mm = height;
        assert_eq!(
            (actual.open, actual.revision, actual.active_availability),
            (target, revision, availability),
            "{phase}: active map, revision and history"
        );
        assert_eq!(
            actual.maps[TARGET].records, records,
            "{phase}: target records"
        );
        assert_eq!(
            actual.maps[TARGET].facing,
            Some(facing),
            "{phase}: target Start facing"
        );
        assert_eq!(actual.maps[PEER], expected_peer, "{phase}: untouched peer");
    };

    let before = (3000, Side::East);
    let taller = (3375, Side::East);
    let turned = (3375, Side::South);
    let initial = session.revision();
    check(&session, before, initial, (false, false), "initial");

    assert_eq!(session.set_wall_height(target, 3375), Ok(true));
    let height_revision = session.revision();
    assert_ne!(height_revision, initial);
    check(&session, taller, height_revision, (true, false), "raised");

    assert_eq!(session.set_start_facing(START, Side::South), Ok(true));
    let facing_revision = session.revision();
    assert!(![initial, height_revision].contains(&facing_revision));
    check(&session, turned, facing_revision, (true, false), "turned");

    for (phase, direction, authored, revision, availability) in [
        (
            "first Undo",
            Direction::Undo,
            taller,
            height_revision,
            (true, true),
        ),
        (
            "second Undo",
            Direction::Undo,
            before,
            initial,
            (false, true),
        ),
        (
            "first Redo",
            Direction::Redo,
            taller,
            height_revision,
            (true, true),
        ),
        (
            "second Redo",
            Direction::Redo,
            turned,
            facing_revision,
            (true, false),
        ),
    ] {
        let moved = match direction {
            Direction::Undo => session.undo(),
            Direction::Redo => session.redo(),
        };
        assert!(moved, "{phase}: expected a history move");
        check(&session, authored, revision, availability, phase);
    }
}
