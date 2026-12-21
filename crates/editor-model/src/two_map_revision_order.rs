use super::{Revisions, Session};
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::Cell;
use std::collections::BTreeMap;
use std::path::PathBuf;

const A: usize = 0;
const B: usize = 1;
type Labels = [BTreeMap<usize, u64>; 2];

#[derive(Clone, Copy)]
struct LabelView {
    past: &'static [usize],
    current: usize,
    future: &'static [usize],
}

fn at(past: &'static [usize], current: usize, future: &'static [usize]) -> LabelView {
    LabelView {
        past,
        current,
        future,
    }
}

#[derive(Clone, Copy)]
enum Call {
    Open,
    ChangeHeight(u32),
    EqualHeight(u32),
    Undo,
    Redo,
}

#[track_caller]
fn compare_private_labels(
    session: &Session,
    maps: [MapId; 2],
    labels: &Labels,
    expected: [LabelView; 2],
    row: usize,
) {
    let empty = Revisions::default();
    for (slot, wanted) in expected.into_iter().enumerate() {
        let actual = session.revisions.get(&maps[slot]).unwrap_or(&empty);
        let known = &labels[slot];
        assert_eq!(
            actual.current, known[&wanted.current],
            "row {row}, map {slot}: current"
        );
        let past: Vec<_> = wanted.past.iter().map(|symbol| known[symbol]).collect();
        assert_eq!(
            actual.undone.as_slice(),
            past.as_slice(),
            "row {row}, map {slot}: ordered past"
        );

        // The reference's future starts with the next Redo; the backing stack pops last.
        let next_first: Vec<_> = actual.redone.iter().rev().copied().collect();
        let future: Vec<_> = wanted.future.iter().map(|symbol| known[symbol]).collect();
        assert_eq!(next_first, future, "row {row}, map {slot}: ordered future");
    }
}

#[test]
fn subcap_private_revision_order_on_both_maps() {
    use Call::*;

    // Set up the fixture before either map has a history.
    let blank = Dungeon::default();
    let mut dimensions = blank.dimensions();
    dimensions.wall_height_mm = 3000;
    let fixture = blank.edited(&[Edit::SetDimensions(dimensions)]).unwrap();
    let mut project = Project::default();
    let maps = ["A", "B"].map(|name| project.add_map(name.into(), fixture.clone()).unwrap());
    let mut session = Session::new(project, PathBuf::new(), Some(maps[A]), false, None).unwrap();
    let mut labels: Labels = [BTreeMap::from([(0, 0)]), BTreeMap::from([(0, 0)])];

    // Hand-derived from the D2 chronological reference before Rust execution.
    // The map column qualifies each symbol. Changed symbols are call ordinals;
    // Open/equal Height leave both cursors alone, Undo/Redo move one.
    let seed = at(&[], 0, &[]);
    let a1 = at(&[0], 1, &[]);
    let a2 = at(&[0, 1], 2, &[]);
    let b4 = at(&[0], 4, &[]);
    let b5 = at(&[0, 4], 5, &[]);
    let b6 = at(&[0, 4, 5], 6, &[]);
    let b5_rewound = at(&[0, 4], 5, &[6]);
    let b4_rewound = at(&[0], 4, &[5, 6]);
    let a1_rewound = at(&[0], 1, &[2]);
    let a0_rewound = at(&[], 0, &[1, 2]);
    let tape = [
        (A, ChangeHeight(3375), [a1, seed]),
        (A, ChangeHeight(3550), [a2, seed]),
        (B, Open, [a2, seed]),
        (B, ChangeHeight(3375), [a2, b4]),
        (B, ChangeHeight(3550), [a2, b5]),
        (B, ChangeHeight(3860), [a2, b6]),
        (B, Undo, [a2, b5_rewound]),
        (B, Undo, [a2, b4_rewound]),
        (A, Open, [a2, b4_rewound]),
        (A, Undo, [a1_rewound, b4_rewound]),
        (A, Undo, [a0_rewound, b4_rewound]),
        (A, EqualHeight(3000), [a0_rewound, b4_rewound]),
        (A, Redo, [a1_rewound, b4_rewound]),
        (A, Redo, [a2, b4_rewound]),
    ];
    assert_eq!(session.map_id(), maps[A]);
    compare_private_labels(&session, maps, &labels, [seed, seed], 0);
    for (i, (slot, call, expected)) in tape.into_iter().enumerate() {
        let row = i + 1;
        let id = maps[slot];
        if !matches!(call, Open) {
            assert_eq!(session.map_id(), id, "row {row}: bound map");
        }
        match call {
            Open => assert!(session.open_map(id), "row {row}: Open"),
            ChangeHeight(mm) | EqualHeight(mm) => {
                let changed = matches!(call, ChangeHeight(_));
                assert_eq!(
                    session.set_wall_height(id, mm),
                    Ok(changed),
                    "row {row}: Height"
                );
                if changed {
                    // Bind fresh labels from the successful typed call, never from private lists.
                    let revision = session.revision();
                    let known = &mut labels[slot];
                    assert!(
                        !known.values().any(|&seen| seen == revision),
                        "row {row}: reused label"
                    );
                    assert_eq!(known.insert(row, revision), None);
                }
            }
            Undo => assert!(session.undo(), "row {row}: Undo"),
            Redo => assert!(session.redo(), "row {row}: Redo"),
        }
        assert_eq!(session.map_id(), id, "row {row}: open map");
        compare_private_labels(&session, maps, &labels, expected, row);
    }
}

struct IssuedFrame {
    label: (MapId, u64),
    dungeon: Dungeon,
}

struct FixtureMap {
    id: MapId,
    dimensions: Dimensions,
    floor: (NodeId, Cell),
}

impl FixtureMap {
    fn add(
        project: &mut Project,
        name: &str,
        dimensions: Dimensions,
        floor: (NodeId, Cell),
    ) -> Self {
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dimensions),
                Edit::Paint(floor.0, floor.1),
            ])
            .expect("valid synthetic seed");
        let id = project.add_map(name.into(), dungeon).unwrap();
        Self {
            id,
            dimensions,
            floor,
        }
    }

    fn primary(project: &mut Project) -> Self {
        Self::add(
            project,
            "A",
            Dimensions {
                wall_height_mm: 3_000,
                door_height_mm: 2_200,
                ..Dimensions::default()
            },
            (NodeId(7), Cell::new(2, -1, 0)),
        )
    }

    #[track_caller]
    fn capture(&self, session: &Session, wall_height_mm: u32) -> IssuedFrame {
        let map = session.map_id();
        assert_eq!(map, self.id);
        let dungeon = session.map().dungeon();
        assert_eq!(
            dungeon.dimensions(),
            Dimensions {
                wall_height_mm,
                ..self.dimensions
            }
        );
        let (id, cell) = self.floor;
        assert_eq!(dungeon.floors().len(), 1);
        assert_eq!(dungeon.floors().get(&id), Some(&cell));
        assert!(dungeon.boundaries().is_empty());
        let rebuilt = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    wall_height_mm,
                    ..self.dimensions
                }),
                Edit::Paint(id, cell),
            ])
            .unwrap();
        assert_eq!(dungeon, &rebuilt, "frame rebuilt from inputs");
        IssuedFrame {
            label: (map, session.revision()),
            dungeon: dungeon.clone(),
        }
    }

    #[track_caller]
    fn change(&self, session: &mut Session, wall_height_mm: u32) -> IssuedFrame {
        assert_eq!(session.map_id(), self.id);
        assert_eq!(session.set_wall_height(self.id, wall_height_mm), Ok(true));
        self.capture(session, wall_height_mm)
    }
}

#[track_caller]
fn compare_retained_pairs<'a>(
    checkpoint: &str,
    direction: &str,
    map: MapId,
    labels: impl ExactSizeIterator<Item = u64>,
    snapshots: impl ExactSizeIterator<Item = &'a Dungeon>,
    expected: &[&IssuedFrame],
) {
    assert_eq!(
        labels.len(),
        expected.len(),
        "{checkpoint}: {direction} label count"
    );
    assert_eq!(
        snapshots.len(),
        expected.len(),
        "{checkpoint}: {direction} snapshot count"
    );
    for (slot, ((label, snapshot), frame)) in labels.zip(snapshots).zip(expected).enumerate() {
        assert_eq!(
            (map, label),
            frame.label,
            "{checkpoint}: {direction} label in slot {slot}"
        );
        assert_eq!(
            snapshot, &frame.dungeon,
            "{checkpoint}: {direction} snapshot in slot {slot}"
        );
    }
}

#[track_caller]
fn compare_active_history(
    session: &Session,
    checkpoint: &str,
    current: &IssuedFrame,
    expected_past: &[&IssuedFrame],
    expected_future: &[&IssuedFrame],
) {
    assert_eq!(
        session.map_id(),
        current.label.0,
        "{checkpoint}: active map"
    );
    compare_map_history(session, checkpoint, current, expected_past, expected_future);
}

#[track_caller]
fn compare_map_history(
    session: &Session,
    checkpoint: &str,
    current: &IssuedFrame,
    expected_past: &[&IssuedFrame],
    expected_future: &[&IssuedFrame],
) {
    let (map, current_label) = current.label;
    let revisions = &session.revisions[&map];
    let project_map = &session.project().maps()[&map];
    assert_eq!(
        revisions.current, current_label,
        "{checkpoint}: current label"
    );
    assert_eq!(
        project_map.dungeon(),
        &current.dungeon,
        "{checkpoint}: current snapshot"
    );

    let (past, future) = project_map.retained_snapshots_for_test();
    compare_retained_pairs(
        checkpoint,
        "Undo",
        map,
        revisions.undone.iter().copied(),
        past,
        expected_past,
    );
    compare_retained_pairs(
        checkpoint,
        "Redo",
        map,
        revisions.redone.iter().rev().copied(),
        future,
        expected_future,
    );
}

#[test]
fn retained_revision_labels_match_snapshots_before_replay() {
    let mut project = Project::default();
    let map = FixtureMap::primary(&mut project);
    let mut session = Session::new(project, PathBuf::new(), Some(map.id), false, None).unwrap();

    let seed = map.capture(&session, 3_000);
    let first = map.change(&mut session, 3_375);
    let second = map.change(&mut session, 3_550);
    assert_ne!(seed.label, first.label);
    assert_ne!(seed.label, second.label);
    assert_ne!(first.label, second.label);

    compare_active_history(&session, "before Undo", &second, &[&seed, &first], &[]);

    assert!(
        session.undo(),
        "ordinary Undo should restore the first change"
    );
    compare_active_history(&session, "before Redo", &first, &[&seed], &[&second]);
}

#[test]
fn retained_revision_labels_match_snapshots_at_first_eviction_and_fork() {
    let height = |ordinal: u32| 3_000 + 25 * ordinal;
    let mut project = Project::default();
    let map = FixtureMap::primary(&mut project);
    let mut session = Session::new(project, PathBuf::new(), Some(map.id), false, None).unwrap();

    let change = |session: &mut Session, issued: &mut Vec<IssuedFrame>, ordinal| {
        let frame = map.change(session, height(ordinal));
        assert!(
            issued.iter().all(|previous| previous.label != frame.label),
            "edit {ordinal} reused an issued label"
        );
        issued.push(frame);
    };

    let mut issued = vec![map.capture(&session, height(0))];
    for ordinal in 1..=50 {
        change(&mut session, &mut issued, ordinal);
    }
    compare_active_history(
        &session,
        "before first eviction",
        &issued[50],
        &issued[..50].iter().collect::<Vec<_>>(),
        &[],
    );

    change(&mut session, &mut issued, 51);
    compare_active_history(
        &session,
        "after first eviction",
        &issued[51],
        &issued[1..51].iter().collect::<Vec<_>>(),
        &[],
    );

    assert!(session.undo(), "Undo must restore change 50");
    compare_active_history(
        &session,
        "after Undo, before replaying Redo",
        &issued[50],
        &issued[1..50].iter().collect::<Vec<_>>(),
        &[&issued[51]],
    );

    change(&mut session, &mut issued, 52);
    compare_active_history(
        &session,
        "after fork",
        &issued[52],
        &issued[1..51].iter().collect::<Vec<_>>(),
        &[],
    );
}

#[test]
fn inactive_peer_retained_pairs_survive_the_other_maps_fork() {
    let mut project = Project::default();
    let a = FixtureMap::primary(&mut project);
    let b = FixtureMap::add(
        &mut project,
        "Inactive peer",
        Dimensions {
            wall_height_mm: 3_600,
            door_height_mm: 2_350,
            ..Dimensions::default()
        },
        (NodeId(19), Cell::new(-3, 2, 0)),
    );
    assert_ne!(a.id, b.id);
    let mut session = Session::new(project, PathBuf::new(), Some(b.id), false, None).unwrap();

    let b0 = b.capture(&session, 3_600);
    let b1 = b.change(&mut session, 3_750);
    let b2 = b.change(&mut session, 3_925);
    let b3 = b.change(&mut session, 4_100);
    assert!(session.undo(), "B Undo should restore B2");
    assert!(session.undo(), "B Undo should restore B1");
    let b_past = [&b0];
    let b_future = [&b2, &b3];
    compare_active_history(&session, "B before switching to A", &b1, &b_past, &b_future);

    assert!(session.open_map(a.id), "A should become current");
    let a0 = a.capture(&session, 3_000);
    let a1 = a.change(&mut session, 3_300);
    assert!(session.undo(), "A Undo should restore A0");
    compare_active_history(&session, "A before its fork", &a0, &[], &[&a1]);
    compare_map_history(
        &session,
        "inactive B before A forks",
        &b1,
        &b_past,
        &b_future,
    );

    let a2 = a.change(&mut session, 3_450);
    let labels = [&a0, &a1, &a2, &b0, &b1, &b2, &b3].map(|frame| frame.label);
    for (index, label) in labels.iter().enumerate() {
        assert!(
            !labels[..index].contains(label),
            "reused map-qualified label"
        );
    }
    compare_active_history(&session, "A after its fork", &a2, &[&a0], &[]);
    compare_map_history(
        &session,
        "inactive B after A forks",
        &b1,
        &b_past,
        &b_future,
    );
}

#[test]
fn inactive_peer_keeps_both_redos_across_other_maps_first_eviction_and_fork() {
    let mut project = Project::default();
    let a = FixtureMap::primary(&mut project);
    let b = FixtureMap::add(
        &mut project,
        "Peer",
        Dimensions {
            wall_height_mm: 3_600,
            door_height_mm: 2_350,
            ..Dimensions::default()
        },
        (NodeId(19), Cell::new(-3, 2, 0)),
    );
    let expected = |map: &FixtureMap, label, wall_height_mm| {
        let (id, cell) = map.floor;
        IssuedFrame {
            label: (map.id, label),
            dungeon: Dungeon::default()
                .edited(&[
                    Edit::SetDimensions(Dimensions {
                        wall_height_mm,
                        ..map.dimensions
                    }),
                    Edit::Paint(id, cell),
                ])
                .unwrap(),
        }
    };
    let b0 = expected(&b, 0, 3_600);
    let b1 = expected(&b, 1, 3_750);
    let b2 = expected(&b, 2, 3_925);
    let mut session = Session::new(project, PathBuf::new(), Some(b.id), false, None).unwrap();
    assert!(!session.unsaved());
    assert_eq!(session.set_wall_height(b.id, 3_750), Ok(true));
    compare_active_history(&session, "B first edit", &b1, &[&b0], &[]);
    assert_eq!(session.set_wall_height(b.id, 3_925), Ok(true));
    compare_active_history(&session, "B second edit", &b2, &[&b0, &b1], &[]);
    assert!(session.undo());
    compare_active_history(&session, "B first Undo", &b1, &[&b0], &[&b2]);
    assert!(session.undo());
    let b_future = [&b1, &b2];
    compare_active_history(&session, "B second Undo", &b0, &[], &b_future);
    assert!(!session.unsaved());

    assert!(session.open_map(a.id));
    let height = |ordinal: u32| 3_000 + 25 * ordinal;
    let a_frames: Vec<_> = (0..=52)
        .map(|ordinal| {
            let label = if ordinal == 0 {
                0
            } else {
                u64::from(ordinal) + 2
            };
            expected(&a, label, height(ordinal))
        })
        .collect();
    assert_eq!(session.map_revision(a.id), 0);
    assert_eq!(session.map().dungeon(), &a_frames[0].dungeon);
    assert!(!session.can_undo());
    assert!(!session.can_redo());
    assert!(!session.unsaved());
    compare_map_history(&session, "B while A opens", &b0, &[], &b_future);
    for ordinal in 1..=51 {
        assert_eq!(session.set_wall_height(a.id, height(ordinal)), Ok(true));
        let index = ordinal as usize;
        let checkpoint = format!("A edit {ordinal}");
        let past: Vec<_> = a_frames[index.saturating_sub(50)..index].iter().collect();
        compare_active_history(&session, &checkpoint, &a_frames[index], &past, &[]);
        compare_map_history(&session, &checkpoint, &b0, &[], &b_future);
        assert_eq!(session.last_revision, u64::from(ordinal) + 2);
        assert!(session.unsaved());
    }

    assert!(session.undo());
    let past: Vec<_> = a_frames[1..50].iter().collect();
    compare_active_history(&session, "A Undo", &a_frames[50], &past, &[&a_frames[51]]);
    compare_map_history(&session, "B while A is undone", &b0, &[], &b_future);
    assert_eq!(session.last_revision, 53);
    assert!(session.unsaved());

    assert_eq!(session.set_wall_height(a.id, height(52)), Ok(true));
    let a_past: Vec<_> = a_frames[1..51].iter().collect();
    compare_active_history(&session, "A fork", &a_frames[52], &a_past, &[]);
    compare_map_history(&session, "B after A fork", &b0, &[], &b_future);
    assert_eq!(session.last_revision, 54);
    assert!(session.unsaved());

    assert!(session.open_map(b.id));
    compare_active_history(&session, "B reopened", &b0, &[], &b_future);
    compare_map_history(&session, "A after B reopens", &a_frames[52], &a_past, &[]);
    assert!(session.redo());
    compare_active_history(&session, "B first Redo", &b1, &[&b0], &[&b2]);
    compare_map_history(
        &session,
        "A after first B Redo",
        &a_frames[52],
        &a_past,
        &[],
    );
    assert_eq!(session.last_revision, 54);
    assert!(session.unsaved());
    assert!(session.redo());
    compare_active_history(&session, "B second Redo", &b2, &[&b0, &b1], &[]);
    compare_map_history(
        &session,
        "A after second B Redo",
        &a_frames[52],
        &a_past,
        &[],
    );
    assert_eq!(session.last_revision, 54);
    assert!(session.unsaved());
}

#[test]
fn all_twenty_legal_two_map_history_shuffles_match_authored_frames() {
    let mut schedules = 0;
    let mut a_undo_saw_clean = false;
    let mut a_undo_saw_dirty = false;
    // Each bit selects a map; three selections per map exhaust the legal shuffles.
    for mask in (0u32..64).filter(|mask| mask.count_ones() == 3) {
        schedules += 1;
        let mut project = Project::default();
        let a = FixtureMap::primary(&mut project);
        let b = FixtureMap::add(
            &mut project,
            "Peer",
            Dimensions {
                wall_height_mm: 3_600,
                door_height_mm: 2_350,
                ..Dimensions::default()
            },
            (NodeId(19), Cell::new(-3, 2, 0)),
        );
        let maps = [a, b];
        let changed_heights = [3_375, 3_925];
        let mut session =
            Session::new(project, PathBuf::new(), Some(maps[0].id), false, None).unwrap();
        let expected = |map: &FixtureMap, label, wall_height_mm| {
            let (id, cell) = map.floor;
            IssuedFrame {
                label: (map.id, label),
                dungeon: Dungeon::default()
                    .edited(&[
                        Edit::SetDimensions(Dimensions {
                            wall_height_mm,
                            ..map.dimensions
                        }),
                        Edit::Paint(id, cell),
                    ])
                    .unwrap(),
            }
        };
        let seeds = maps
            .each_ref()
            .map(|map| expected(map, 0, map.dimensions.wall_height_mm));
        let first = (mask & 1) as usize;
        let edited =
            [0, 1].map(|i| expected(&maps[i], if i == first { 1 } else { 2 }, changed_heights[i]));
        let check = |session: &Session,
                     prefixes: [usize; 2],
                     active: usize,
                     step: usize,
                     phase: &str| {
            let checkpoint = format!("schedule {mask:06b}, step {step}, {phase}");
            assert_eq!(session.map_id(), maps[active].id, "{checkpoint}");
            assert_eq!(
                session.last_revision,
                prefixes.iter().filter(|&&prefix| prefix != 0).count() as u64,
                "{checkpoint}: minted revisions",
            );
            assert_eq!(
                session.unsaved(),
                prefixes.iter().any(|prefix| matches!(prefix, 1 | 3)),
                "{checkpoint}: Saved",
            );
            for i in 0..2 {
                let seed = &seeds[i];
                let changed = &edited[i];
                match prefixes[i] {
                    0 => {
                        let map = &session.project().maps()[&maps[i].id];
                        assert_eq!(map.dungeon(), &seed.dungeon, "{checkpoint}");
                        assert_eq!(session.map_revision(maps[i].id), 0, "{checkpoint}");
                        if let Some(labels) = session.revisions.get(&maps[i].id) {
                            assert!(labels.undone.is_empty(), "{checkpoint}: ghost Undo labels");
                            assert!(labels.redone.is_empty(), "{checkpoint}: ghost Redo labels");
                        }
                        assert!(!map.can_undo() && !map.can_redo(), "{checkpoint}");
                        let (past, future) = map.retained_snapshots_for_test();
                        assert_eq!((past.len(), future.len()), (0, 0), "{checkpoint}");
                    }
                    1 | 3 => compare_map_history(session, &checkpoint, changed, &[seed], &[]),
                    2 => compare_map_history(session, &checkpoint, seed, &[], &[changed]),
                    _ => unreachable!("each map has exactly three actions"),
                }
            }
        };

        let mut prefixes = [0, 0];
        let mut active = 0;
        check(&session, prefixes, active, 0, "initial");
        for step in 0..6 {
            let target = ((mask >> step) & 1) as usize;
            if target != active {
                assert!(session.open_map(maps[target].id));
                active = target;
                check(&session, prefixes, active, step, "after Open");
            }
            match prefixes[target] {
                0 => assert_eq!(
                    session.set_wall_height(maps[target].id, changed_heights[target]),
                    Ok(true)
                ),
                1 => assert!(session.undo()),
                2 => assert!(session.redo()),
                _ => unreachable!("each map has exactly three actions"),
            }
            prefixes[target] += 1;
            check(&session, prefixes, active, step, "after action");
            if target == 0 && prefixes[0] == 2 {
                a_undo_saw_clean |= !session.unsaved();
                a_undo_saw_dirty |= session.unsaved();
            }
        }
    }
    assert_eq!(schedules, 20);
    assert!(a_undo_saw_clean && a_undo_saw_dirty);
}

#[test]
fn typed_feedback_follows_the_map_at_equal_revision_labels() {
    use super::Diagnostic;
    use bdrpg::layout::SurfaceRef;
    use bdrpg::navigation::{FollowError, Obstruction};

    let (a, b) = (MapId(1), MapId(2));
    let (a_start, alternate, roof, b_start) = (NodeId(1), NodeId(2), NodeId(3), NodeId(4));
    let a_frame = |revision, start| IssuedFrame {
        label: (a, revision),
        dungeon: Dungeon::default()
            .edited(&[
                Edit::Paint(a_start, Cell::new(0, 0, 0)),
                Edit::Paint(alternate, Cell::new(3, 0, 0)),
                Edit::Paint(roof, Cell::new(0, 0, 4)),
                Edit::SetStart(Some(start)),
            ])
            .unwrap(),
    };
    let a0 = a_frame(0, a_start);
    let a1 = a_frame(1, alternate);
    let b0 = IssuedFrame {
        label: (b, 0),
        dungeon: Dungeon::default()
            .edited(&[
                Edit::Paint(b_start, Cell::new(-3, 2, 0)),
                Edit::SetStart(Some(b_start)),
            ])
            .unwrap(),
    };
    let mut project = Project::default();
    assert_eq!(project.add_map("A".into(), a0.dungeon.clone()).unwrap(), a);
    assert_eq!(project.add_map("B".into(), b0.dungeon.clone()).unwrap(), b);
    let mut session = Session::new(project, PathBuf::new(), Some(a), false, None).unwrap();

    let cause = Obstruction::Surface(SurfaceRef::Floor(roof));
    let obstruction = Diagnostic::ObstructedFloor(a_start, cause);
    let blocked = [Diagnostic::BlockedStart(a_start, cause), obstruction];
    let blocked_preview = Err(FollowError::Blocked(cause));
    let check = |session: &Session,
                 step: &str,
                 active: &IssuedFrame,
                 diagnostics: &[Diagnostic],
                 preview: Result<NodeId, FollowError>| {
        assert_eq!(
            (session.map_id(), session.revision()),
            active.label,
            "{step}: active revision"
        );
        assert_eq!(session.map().dungeon(), &active.dungeon, "{step}: frame");
        let peer = &session.project().maps()[&b];
        assert_eq!(peer.name, "B", "{step}: B name");
        assert_eq!(peer.dungeon(), &b0.dungeon, "{step}: B frame");
        assert_eq!(session.map_revision(b), 0, "{step}: B revision");
        assert!(!peer.can_undo() && !peer.can_redo(), "{step}: B history");

        assert_eq!(
            session.diagnostics().collect::<Vec<_>>().as_slice(),
            diagnostics,
            "{step}: diagnostics"
        );
        assert_eq!(
            session.playable(),
            preview.map(|_| ()),
            "{step}: playability"
        );
        assert_eq!(
            session
                .compiled()
                .try_preview()
                .map(|preview| preview.current()),
            preview,
            "{step}: compiled Preview"
        );
    };

    check(&session, "initial A", &a0, &blocked, blocked_preview);
    assert!(!session.can_undo() && !session.can_redo());

    assert_eq!(session.set_start(alternate), Ok(true));
    compare_map_history(&session, "A edit", &a1, &[&a0], &[]);
    check(&session, "A edit", &a1, &[obstruction], Ok(alternate));

    assert!(session.undo());
    compare_map_history(&session, "A Undo", &a0, &[], &[&a1]);
    check(&session, "A Undo", &a0, &blocked, blocked_preview);

    assert!(session.open_map(b));
    compare_map_history(&session, "A while B is open", &a0, &[], &[&a1]);
    check(&session, "Open B at revision 0", &b0, &[], Ok(b_start));

    assert!(session.open_map(a));
    compare_map_history(&session, "A reopened", &a0, &[], &[&a1]);
    check(
        &session,
        "Open A at revision 0",
        &a0,
        &blocked,
        blocked_preview,
    );

    assert!(session.redo());
    compare_map_history(&session, "A Redo", &a1, &[&a0], &[]);
    check(&session, "A Redo", &a1, &[obstruction], Ok(alternate));
}
