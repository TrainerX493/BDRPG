//! Disposable #161 readback prototype. No product path or disk access.

mod mixed_history;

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

#[test]
fn wall_height_fork_replaces_only_its_maps_start_facing_future() {
    const ORIGINAL_START: NodeId = NodeId(7);
    const CURRENT_START: NodeId = NodeId(9);
    const PEER_START: NodeId = NodeId(16);
    const HEIGHT: u32 = 3375;

    let target_seed = seed(ORIGINAL_START.0, 23, 0, Side::East)
        .edited(&[Edit::Paint(CURRENT_START, Cell::new(2, 0, 0))])
        .unwrap();
    let peer_seed = seed(PEER_START.0, 31, 4, Side::West);
    let seeds = [target_seed.records(), peer_seed.records()];
    let mut project = Project::default();
    let target = project.add_map("Target".into(), target_seed).unwrap();
    let peer = project.add_map("Peer".into(), peer_seed).unwrap();
    let ids = [target, peer];
    let mut session = Session::new(project, PathBuf::new(), Some(target), false, None).unwrap();
    let mut rows = Vec::new();
    let mut read = |session: &Session, phase| rows.push((phase, observe(session, ids)));

    let original_revision = session.revision();
    read(&session, "initial");
    assert_eq!(session.set_start(CURRENT_START), Ok(true));
    let moved_revision = session.revision();
    read(&session, "Set Start");
    assert_eq!(
        session.set_start_facing(CURRENT_START, Side::South),
        Ok(true)
    );
    let abandoned_revision = session.revision();
    read(&session, "turn the new Start");
    assert!(session.undo());
    read(&session, "Undo Target facing");

    assert!(session.open_map(peer));
    let peer_initial = session.revision();
    read(&session, "open peer");
    assert_eq!(session.set_start_facing(PEER_START, Side::East), Ok(true));
    let peer_future = session.revision();
    read(&session, "turn peer");
    assert!(session.undo());
    read(&session, "Undo peer facing");

    assert!(session.open_map(target));
    read(&session, "both futures armed");
    assert_eq!(session.set_wall_height(target, HEIGHT), Ok(true));
    let fork_revision = session.revision();
    read(&session, "Wall Height forks Target");
    assert!(
        !session.redo(),
        "the abandoned South facing must not return"
    );
    read(&session, "Target Redo unavailable");

    assert!(session.open_map(peer));
    read(&session, "reopen peer");
    assert!(
        session.redo(),
        "the peer's independent facing change must survive"
    );
    read(&session, "Redo peer facing");

    assert!(session.open_map(target));
    read(&session, "reopen Target");
    assert!(session.undo());
    read(&session, "Undo Wall Height");
    assert!(session.undo());
    read(&session, "Undo Set Start");
    assert!(session.redo());
    read(&session, "Redo Set Start");
    assert!(session.redo());
    read(&session, "Redo Wall Height");
    assert!(
        !session.redo(),
        "Redo must stop at the replacement Wall Height"
    );
    read(&session, "Target future exhausted");

    // Labels are tokens observed at real commits, not predictions of numeric
    // allocation. Once minted, the same label must return on history moves.
    assert_ne!(moved_revision, original_revision);
    assert!(![original_revision, moved_revision].contains(&abandoned_revision));
    assert_ne!(peer_initial, peer_future);
    assert!(![original_revision, moved_revision, abandoned_revision].contains(&fork_revision));

    // Independent expected trace: (height, Start ID, facing), then (Undo, Redo).
    // Every other authored field must equal the original fixture.
    type Frame = ((u32, NodeId, Side), (bool, bool));
    let frame = |slot: usize, ((height, start, facing), availability): Frame| {
        let mut records = seeds[slot].clone();
        records.start = Some(start);
        records.spatial.as_mut().unwrap().dimensions.wall_height_mm = height;
        MapReadback {
            records,
            facing: Some(facing),
            availability,
        }
    };
    let at = |slot: usize, revision, target, peer| {
        let maps = [frame(TARGET, target), frame(PEER, peer)];
        Readback {
            open: ids[slot],
            revision,
            active_availability: maps[slot].availability,
            maps,
        }
    };
    let empty = (false, false);
    let undo_only = (true, false);
    let redo_only = (false, true);
    let both = (true, true);
    let original = (3000, ORIGINAL_START, Side::East);
    let moved = (3000, CURRENT_START, Side::North);
    let abandoned = (3000, CURRENT_START, Side::South);
    let forked = ((HEIGHT, CURRENT_START, Side::North), undo_only);
    let peer_west = (3000, PEER_START, Side::West);
    let peer_empty = (peer_west, empty);
    let peer_armed = (peer_west, redo_only);
    let peer_redone = ((3000, PEER_START, Side::East), undo_only);
    let armed = (moved, both);

    let expected = [
        at(TARGET, original_revision, (original, empty), peer_empty),
        at(TARGET, moved_revision, (moved, undo_only), peer_empty),
        at(
            TARGET,
            abandoned_revision,
            (abandoned, undo_only),
            peer_empty,
        ),
        at(TARGET, moved_revision, armed, peer_empty),
        at(PEER, peer_initial, armed, peer_empty),
        at(PEER, peer_future, armed, peer_redone),
        at(PEER, peer_initial, armed, peer_armed),
        at(TARGET, moved_revision, armed, peer_armed),
        at(TARGET, fork_revision, forked, peer_armed),
        at(TARGET, fork_revision, forked, peer_armed),
        at(PEER, peer_initial, forked, peer_armed),
        at(PEER, peer_future, forked, peer_redone),
        at(TARGET, fork_revision, forked, peer_redone),
        at(TARGET, moved_revision, armed, peer_redone),
        at(
            TARGET,
            original_revision,
            (original, redo_only),
            peer_redone,
        ),
        at(TARGET, moved_revision, armed, peer_redone),
        at(TARGET, fork_revision, forked, peer_redone),
        at(TARGET, fork_revision, forked, peer_redone),
    ];
    assert_eq!(rows.len(), expected.len());
    for ((phase, actual), wanted) in rows.into_iter().zip(expected) {
        assert_eq!(actual, wanted, "{phase}");
    }
}
