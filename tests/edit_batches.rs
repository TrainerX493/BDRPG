//! A batch of edits does what the same edits do one at a time, or nothing at all (#161).
//! Generated batches of every kind of edit, right and wrong ones. A sample, not a proof.
//!
//! One thing differs: new numbers in a batch may come in any order. One that comes late does what
//! the next free number would do alone, but the record has the number asked for.
//! See edit_batches/README.md for a failed case’s replay and bounded reduction.
#![cfg(not(target_family = "wasm"))]

#[path = "common/bend_scene.rs"]
#[allow(dead_code)]
mod bend_scene;

#[path = "edit_batches/replay.rs"]
mod replay;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, EditOutcome, Finish, NodeId,
    Transition, TransitionId, TransitionKind,
};
use bdrpg::layout::{Anchor, AnchorId, LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::project::{MapEditError, Project};
use bdrpg::records::MapRecords;
use bdrpg::spatial::{Cell, Elevation, Side};
use bend_scene::Random;
use replay::{Admission, CaseFailure, Discrepancy, NumberUse, Outcome, Property, Step, Trace};
use std::collections::{BTreeMap, BTreeSet};

fn elevation(r: &mut Random) -> Elevation {
    Elevation::from_tenths(r.pick(&[0, 3, 70])).unwrap()
}

/// Few places, so that edits often meet.
fn cell(r: &mut Random) -> Cell {
    Cell {
        x: r.below(3) as i32,
        z: r.below(2) as i32,
        level: elevation(r),
    }
}

/// Mostly the next free number, sometimes a later one or one that was used. `gaps` leaves more.
fn number(r: &mut Random, next: u64, gaps: bool) -> u64 {
    match r.below(16) {
        0..=2 => next + 1 + r.below(3),
        3..=4 => next.saturating_sub(1 + r.below(3)).max(1),
        5..=9 if gaps => next + 1 + r.below(3),
        _ => next,
    }
}

/// Mostly one that is there.
fn any_of<T: Copy>(r: &mut Random, there: &[T], missing: T) -> T {
    if there.is_empty() || r.below(25) == 0 {
        missing
    } else {
        r.pick(there)
    }
}

/// Mostly possible on `map`, sometimes not. `gaps` is for [`number`].
fn any_edit(r: &mut Random, map: &Dungeon, gaps: bool) -> Edit {
    let floors: Vec<_> = map.floors().keys().copied().collect();
    // For an edit of a floor that isn't there: often one that this very group has erased.
    let mut gone = (1..map.next_node_id().unwrap().0).rev().map(NodeId);
    let gone = gone.find(|id| !floors.contains(id)).unwrap_or(NodeId(99));
    let floor = |r: &mut Random| any_of(r, &floors, gone);
    let side = r.pick(&Side::ALL);
    let layout = map.layout();
    let surfaces: Vec<_> = layout.custom_surfaces().keys().copied().collect();
    let kind = if floors.is_empty() {
        r.below(8)
    } else {
        r.below(31)
    };
    match kind {
        0..=5 => {
            let id = number(r, map.next_node_id().unwrap().0, gaps);
            Edit::Paint(NodeId(id), cell(r))
        }
        6..=7 => Edit::Erase(floor(r)),
        8 => Edit::Move(floor(r), cell(r)),
        9..=10 => {
            let ids = (0..1 + r.below(3)).map(|_| floor(r)).collect();
            Edit::MoveFloorElevations(ids, elevation(r))
        }
        11..=13 => {
            let id = floor(r);
            // The same side again keeps its ID, or it is refused.
            let there = map.floors().get(&id).map(|cell| cell.edge(side));
            let there = there.and_then(|edge| map.boundaries().get(&edge));
            let id_of_side = match there {
                Some(boundary) if r.below(6) != 0 => boundary.id.0,
                _ => number(r, map.next_boundary_id().unwrap().0, gaps),
            };
            let kinds = [BoundaryKind::Wall, BoundaryKind::Door];
            let boundary = Boundary {
                id: BoundaryId(id_of_side),
                kind: r.pick(&kinds),
            };
            Edit::SetBoundary(id, side, boundary)
        }
        14 => Edit::Open(floor(r), side),
        15 => Edit::ClearBoundary(floor(r), side),
        16 => Edit::SetExteriorWalls(r.below(2) == 0),
        17 => Edit::SetDimensions(Dimensions {
            // Too low for a door now and then.
            wall_height_mm: r.pick(&[2_000, 2_500, 3_000, 3_000]),
            ..Dimensions::default()
        }),
        18 => Edit::SetSmoothUphill(floor(r), r.below(2) == 0),
        19..=20 => {
            let id = number(r, map.next_transition_id().unwrap().0, gaps);
            Edit::AddTransition(Transition {
                id: TransitionId(id),
                from: floor(r),
                to: floor(r),
                kind: TransitionKind::Portal,
            })
        }
        21 => {
            let there: Vec<_> = map.transitions().keys().copied().collect();
            Edit::RemoveTransition(any_of(r, &there, TransitionId(99)))
        }
        22 => Edit::SetStart((r.below(4) != 0).then(|| floor(r))),
        23 => match map.start().filter(|_| r.below(4) != 0) {
            Some(start) => Edit::SetStartFacing(start, side),
            None => Edit::SetStartFacing(floor(r), side),
        },
        24..=26 => {
            let (id, finish) = (floor(r), r.pick(&[Finish::Step, Finish::Ramp]));
            // Mostly a floor beside it, at any height.
            let beside = map.floors().get(&id).and_then(|cell| cell.neighbor(side));
            let floors = map.floors().iter();
            let mut beside =
                floors.filter(|(_, at)| Some((at.x, at.z)) == beside.map(|b| (b.x, b.z)));
            match beside.next().filter(|_| r.below(8) != 0) {
                Some((&other, _)) => Edit::SetFinish(id, other, finish),
                None if r.below(6) == 0 => Edit::SetFinish(id, floor(r), finish),
                None => Edit::PaintFinish(id, finish),
            }
        }
        _ => Edit::Layout(match r.below(8) {
            0 => LayoutEdit::SetSubdivisions(r.pick(&[2, 4, 4, 8, 3])),
            1..=2 => {
                let id = number(r, layout.next_surface_id().unwrap().0, gaps);
                let low = r.below(4) as i64;
                let surface = Surface {
                    min: [low, 0],
                    max: [low + r.pick(&[0, 2, 2, 4]), 2],
                    level: elevation(r),
                };
                LayoutEdit::AddSurface(SurfaceId(id), surface)
            }
            3 => LayoutEdit::RemoveSurface(any_of(r, &surfaces, SurfaceId(99))),
            4..=6 => {
                let id = number(r, layout.next_anchor_id().unwrap().0, gaps);
                let owner = match r.below(3) {
                    0 => SurfaceRef::Custom(any_of(r, &surfaces, SurfaceId(99))),
                    _ => SurfaceRef::Floor(floor(r)),
                };
                let offset = [r.below(6) as i64, 1];
                LayoutEdit::AddAnchor(AnchorId(id), Anchor { owner, offset })
            }
            _ => {
                let there: Vec<_> = layout.records().anchors.iter().map(|a| a.0).collect();
                LayoutEdit::RemoveAnchor(any_of(r, &there, AnchorId(99)))
            }
        }),
    }
}

/// The namespace and number that an edit asks for, if it can make a record.
fn asked_number(edit: &Edit) -> Option<(char, u64)> {
    match *edit {
        Edit::Paint(id, _) => Some(('n', id.0)),
        Edit::SetBoundary(_, _, boundary) => Some(('b', boundary.id.0)),
        Edit::AddTransition(transition) => Some(('t', transition.id.0)),
        Edit::Layout(LayoutEdit::AddSurface(id, _)) => Some(('s', id.0)),
        Edit::Layout(LayoutEdit::AddAnchor(id, _)) => Some(('a', id.0)),
        _ => None,
    }
}

/// Whether an edit was refused because its number was given out before.
fn is_used(error: &EditError) -> bool {
    let error = format!("{error:?}");
    error.contains("Retired") || error.contains("Unavailable")
}

/// The same edit with another number.
fn with_number(edit: &Edit, number: u64) -> Edit {
    let mut edit = edit.clone();
    match &mut edit {
        Edit::Paint(id, _) => id.0 = number,
        Edit::SetBoundary(_, _, boundary) => boundary.id.0 = number,
        Edit::AddTransition(transition) => transition.id.0 = number,
        Edit::Layout(LayoutEdit::AddSurface(id, _)) => id.0 = number,
        Edit::Layout(LayoutEdit::AddAnchor(id, _)) => id.0 = number,
        _ => unreachable!(),
    }
    edit
}

/// Takes the record with this number away. None when it isn't there.
fn removal(map: &Dungeon, (space, number): (char, u64)) -> Option<Edit> {
    let (floors, layout) = (map.floors(), map.layout().records());
    let clear = |(&id, cell): (&NodeId, &Cell)| {
        let mut sides = Side::ALL.into_iter();
        let of_number = |side: &Side| {
            let boundary = map.boundaries().get(&cell.edge(*side));
            boundary.is_some_and(|boundary| boundary.id.0 == number)
        };
        Some(Edit::ClearBoundary(id, sides.find(of_number)?))
    };
    match space {
        'n' => {
            let id = NodeId(number);
            floors.contains_key(&id).then_some(Edit::Erase(id))
        }
        'b' => floors.iter().find_map(clear),
        't' => {
            let id = TransitionId(number);
            let there = map.transitions().contains_key(&id);
            there.then_some(Edit::RemoveTransition(id))
        }
        's' => {
            let there = layout.surfaces.iter().any(|s| s.0 .0 == number);
            there.then_some(Edit::Layout(LayoutEdit::RemoveSurface(SurfaceId(number))))
        }
        _ => {
            let there = layout.anchors.iter().any(|a| a.0 .0 == number);
            there.then_some(Edit::Layout(LayoutEdit::RemoveAnchor(AnchorId(number))))
        }
    }
}

/// Mostly makes a record in this namespace, often with a number that was skipped. Often takes a
/// late record away instead, or asks for its number again.
fn mixed_edit(
    r: &mut Random,
    map: &Dungeon,
    space: char,
    skipped: &BTreeSet<(char, u64)>,
    were_late: &[(char, u64)],
) -> Edit {
    let again = (!were_late.is_empty() && r.below(3) != 0).then(|| r.pick(were_late));
    if let Some(removal) = again.and_then(|number| removal(map, number)) {
        return removal;
    }
    // A map without floors can't have most of them.
    let mut tries = (0..40).map(|_| any_edit(r, map, true));
    let found = tries.find(|edit| asked_number(edit).is_some_and(|n| n.0 == space));
    let Some(edit) = found else {
        return any_edit(r, map, true);
    };
    if let Some((_, number)) = again.filter(|number| number.0 == space) {
        return with_number(&edit, number);
    }
    let free = skipped.iter().filter(|n| n.0 == space);
    let free: Vec<_> = free.map(|n| n.1).collect();
    if free.is_empty() || r.below(3) == 0 {
        edit
    } else {
        with_number(&edit, r.pick(&free))
    }
}

/// `edit` on `map` with a late number: what the next free number would do, but the new record
/// has the number asked for, and the highest numbers stay.
fn late(map: &Dungeon, edit: &Edit, (space, asked): (char, u64)) -> Result<Dungeon, EditError> {
    let next = next_numbers(map)[&space];
    let mut records = map.edited(&[with_number(edit, next)])?.records();
    let layout = &mut records.layout;
    // Nothing else refers to the new record yet.
    let numbers: Vec<_> = match space {
        'n' => records.floors.iter_mut().map(|f| &mut f.0 .0).collect(),
        'b' => {
            let boundaries = records.boundaries.iter_mut();
            boundaries.map(|b| &mut b.boundary.id.0).collect()
        }
        't' => records
            .transitions
            .iter_mut()
            .map(|t| &mut t.id.0)
            .collect(),
        's' => layout.surfaces.iter_mut().map(|s| &mut s.0 .0).collect(),
        _ => layout.anchors.iter_mut().map(|a| &mut a.0 .0).collect(),
    };
    let mut new = numbers.into_iter().filter(|number| **number == next);
    *new.next().unwrap() = asked;
    // In rising order, so that no number comes late here.
    records.floors.sort_by_key(|f| f.0);
    records.boundaries.sort_by_key(|b| b.boundary.id);
    records.transitions.sort_by_key(|t| t.id);
    records.layout.surfaces.sort_by_key(|s| s.0);
    records.layout.anchors.sort_by_key(|a| a.0);
    keep_numbers(&mut records, map);
    Ok(Dungeon::from_records(&records).unwrap())
}

/// The highest number used in each namespace, as in `map`.
fn keep_numbers(records: &mut MapRecords, map: &Dungeon) {
    let used = map.records();
    records.allocations = used.allocations;
    records.layout.last_surface_id = used.layout.last_surface_id;
    records.layout.last_anchor_id = used.layout.last_anchor_id;
}

/// The next free number in each namespace.
fn next_numbers(map: &Dungeon) -> BTreeMap<char, u64> {
    let layout = map.layout();
    [
        ('n', map.next_node_id().unwrap().0),
        ('b', map.next_boundary_id().unwrap().0),
        ('t', map.next_transition_id().unwrap().0),
        ('s', layout.next_surface_id().unwrap().0),
        ('a', layout.next_anchor_id().unwrap().0),
    ]
    .into()
}

/// The original one-at-a-time reference, shared by generation and explicit replay.
struct Reference {
    expected: Result<Dungeon, EditError>,
    skipped: BTreeSet<(char, u64)>,
    were_late: Vec<(char, u64)>,
}

impl Reference {
    fn new(start: &Dungeon) -> Self {
        Self {
            expected: Ok(start.clone()),
            skipped: BTreeSet::new(),
            were_late: Vec::new(),
        }
    }

    fn step(
        &mut self,
        edit: &Edit,
        mut seen: Option<&mut BTreeMap<String, usize>>,
    ) -> Option<(Admission, Dungeon)> {
        let Ok(map) = self.expected.clone() else {
            return None;
        };
        let mut note = |name| {
            if let Some(seen) = seen.as_deref_mut() {
                *seen.entry(name).or_default() += 1;
            }
        };
        let number_use =
            if let Some(number) = asked_number(edit).filter(|number| self.skipped.remove(number)) {
                self.were_late.push(number);
                self.expected = late(&map, edit, number);
                let whether = if self.expected.is_ok() {
                    "made"
                } else {
                    "refused"
                };
                note(format!("late-{}-{whether}", number.0));
                NumberUse::Late
            } else {
                let previously_late =
                    asked_number(edit).filter(|number| self.were_late.contains(number));
                let again = previously_late.filter(|&number| removal(&map, number).is_none());
                self.expected = map.edited(std::slice::from_ref(edit));
                // A batch gives out a number once, also when its record is gone.
                if let (Some(number), true) = (again, self.expected.as_ref().is_err_and(is_used)) {
                    note(format!("late-{}-again", number.0));
                }
                match (previously_late, again) {
                    (Some(_), Some(_)) => NumberUse::LateGone,
                    (Some(_), None) => NumberUse::LatePresent,
                    _ => NumberUse::Ordinary,
                }
            };
        let next = next_numbers(&map);
        for (space, after) in self.expected.iter().flat_map(next_numbers) {
            // Replay accepts only bounded generated-suite inputs. If a faulty model
            // unexpectedly advances the allocator far beyond them, stop this probe.
            if seen.is_none() && after.saturating_sub(next[&space]) > 256 {
                return None;
            }
            self.skipped
                .extend((next[&space]..after - 1).map(|n| (space, n)));
        }
        Some((
            Admission {
                number_use,
                outcome: Outcome::edit(&map, &self.expected),
            },
            map,
        ))
    }
}

/// Keep the existing assertions in their original order, but return the specific
/// violated property instead of inferring a failure identity from a panic message.
fn validate_case(
    start: &Dungeon,
    edits: &[Edit],
    expected: &Result<Dungeon, EditError>,
    batch: &Result<Dungeon, EditError>,
) -> Result<(), CaseFailure> {
    let reference = Outcome::edit(start, expected);
    macro_rules! equal {
        ($property:ident, $actual:expr, $expected:expr, $detail:expr) => {{
            let (actual, expected) = (&$actual, &$expected);
            if actual != expected {
                return Err(CaseFailure::new(
                    Property::$property,
                    reference.clone(),
                    ($detail)(actual, expected),
                    actual,
                    expected,
                ));
            }
        }};
    }
    let records = |map: &Result<Dungeon, _>| map.as_ref().map(Dungeon::records).map_err(|&e| e);
    equal!(
        BatchRecords,
        records(batch),
        records(expected),
        |actual: &Result<MapRecords, EditError>, expected: &Result<MapRecords, EditError>| match (
            actual, expected
        ) {
            (Ok(actual), Ok(expected)) => Discrepancy::records(actual, expected),
            _ => Discrepancy::Outcomes {
                actual: Outcome::edit(start, batch),
                expected: reference.clone(),
            },
        }
    );
    equal!(BatchState, batch, expected, |_, _| {
        Discrepancy::HiddenState
    });

    // In a project a batch is one step, and a refused one costs no Redo.
    let mut project = Project::default();
    let id = project
        .add_map("Map".into(), start.clone())
        .map_err(|error| {
            CaseFailure::new(
                Property::SeedMap,
                reference.clone(),
                Discrepancy::SetupError(format!("{error:?}")),
                &error,
                &"new map",
            )
        })?;
    let toggle = Edit::SetExteriorWalls(!start.exterior_walls());
    let seed = project.edit_map(id, &[toggle]);
    equal!(SeedEdit, seed, Ok(()), |actual, _| Discrepancy::SetupError(
        format!("{actual:?}")
    ));
    equal!(SeedUndo, project.undo_map(id), true, |_, _| {
        Discrepancy::False
    });
    let outcome = project.edit_map_with_outcome(id, edits);
    let after = &project.maps()[&id];
    let kept = (after.retained_undo_depth(), after.can_redo());
    match batch {
        Ok(batch) if batch != start => {
            equal!(
                ChangedOutcome,
                outcome,
                Ok(EditOutcome::Changed),
                Discrepancy::project
            );
            equal!(ChangedState, after.dungeon(), batch, Discrepancy::state);
            equal!(ChangedHistory, kept, (1, false), Discrepancy::history);
            // Undo gives everything back but the numbers.
            let mut back = start.records();
            keep_numbers(&mut back, batch);
            equal!(Undo, project.undo_map(id), true, |_, _| Discrepancy::False);
            let undone = project.maps()[&id].dungeon().records();
            equal!(UndoRecords, undone, back, Discrepancy::records);
            equal!(Redo, project.redo_map(id), true, |_, _| Discrepancy::False);
            equal!(
                RedoState,
                project.maps()[&id].dungeon(),
                batch,
                Discrepancy::state
            );
        }
        _ => {
            let expected = match batch {
                Ok(_) => Ok(EditOutcome::Unchanged),
                Err(error) => Err(MapEditError::Edit(*error)),
            };
            equal!(NoChangeOutcome, outcome, expected, Discrepancy::project);
            equal!(NoChangeState, after.dungeon(), start, Discrepancy::state);
            equal!(NoChangeHistory, kept, (0, true), Discrepancy::history);
        }
    }
    Ok(())
}

struct FailedCase {
    failure: CaseFailure,
    before: Vec<Dungeon>,
    final_reference: Result<Dungeon, EditError>,
}

fn generated_case(
    r: &mut Random,
    seen: &mut BTreeMap<String, usize>,
    start: &mut Dungeon,
    trace: &mut Trace,
) -> Result<(), Box<FailedCase>> {
    // Whatever a few edits leave behind. Record concrete commands before calling the model,
    // so even an unexpected panic leaves a trace; no serialization or replay on success.
    for _ in 0..r.below(20) {
        let edit = any_edit(r, start, false);
        trace.bootstrap.push(Step::pending(edit.clone()));
        let result = start.edited(&[edit]);
        trace.bootstrap.last_mut().unwrap().admission = Some(Admission {
            number_use: NumberUse::Ordinary,
            outcome: Outcome::edit(start, &result),
        });
        if let Ok(after) = result {
            *start = after;
        }
    }
    // One at a time, up to the first that is refused. Some batches mostly make one kind of
    // record and come back to numbers that they skipped.
    let mixed = (r.below(4) == 0).then(|| r.pick(&['n', 'b', 't', 's', 'a']));
    let mut reference = Reference::new(start);
    let mut edits = Vec::new();
    // Reference::step already owns this prior snapshot; keep at most eight for
    // failure-only effect inspection without another clone or record extraction.
    let mut before = Vec::new();
    let least = if mixed.is_some() { 4 } else { 1 };
    for _ in 0..least + r.below(9 - least) {
        let Ok(map) = &reference.expected else { break };
        let edit = match mixed {
            Some(space) if r.below(4) != 0 => {
                mixed_edit(r, map, space, &reference.skipped, &reference.were_late)
            }
            _ => any_edit(r, map, mixed.is_some()),
        };
        edits.push(edit.clone());
        trace.batch.push(Step::pending(edit.clone()));
        let (admission, previous) = reference
            .step(&edit, Some(seen))
            .expect("reachable reference");
        trace.batch.last_mut().unwrap().admission = Some(admission);
        before.push(previous);
    }

    let batch = start.edited(&edits);
    if let Err(failure) = validate_case(start, &edits, &reference.expected, &batch) {
        return Err(Box::new(FailedCase {
            failure,
            before,
            final_reference: reference.expected,
        }));
    }

    // Each edit that was accepted and each reason to refuse one, by its innermost name.
    let refusal = batch.as_ref().err();
    let accepted = &edits[..edits.len() - usize::from(refusal.is_some())];
    let names = accepted.iter().map(|edit| format!("{edit:?}"));
    let names = names.chain(refusal.map(|error| format!("{error:?}")));
    let whole = if refusal.is_none() {
        "accepted"
    } else {
        "refused"
    };
    let whole = [
        Some(whole),
        (!reference.were_late.is_empty()).then_some("any-late"),
    ];
    for name in names.chain(whole.into_iter().flatten().map(String::from)) {
        let name = name.replace("InvalidLayout(", "").replace("Layout(", "");
        let name = name.split(['(', ')', ' ']).next().unwrap();
        *seen.entry(name.into()).or_default() += 1;
    }
    Ok(())
}

#[test]
fn a_batch_equals_its_edits_in_order_or_changes_nothing() {
    let mut r = Random(161);
    let mut seen = BTreeMap::<String, usize>::new();
    for case in 0..8_000 {
        let mut trace = Trace::new(case);
        let mut start = Dungeon::default();
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            generated_case(&mut r, &mut seen, &mut start, &mut trace)
        })) {
            Ok(Ok(())) => {}
            Ok(Err(failure)) => replay::report_failure(trace, &start, *failure),
            Err(payload) => {
                replay::report_panic(&trace);
                std::panic::resume_unwind(payload);
            }
        }
    }
    println!("{seen:#?}");
    // Everything that can happen, and nothing else did.
    let every = "accepted refused any-late \
        late-n-made late-b-made late-t-made late-s-made late-a-made \
        late-n-refused late-b-refused late-t-refused late-s-refused late-a-refused \
        late-n-again late-b-again late-t-again late-s-again late-a-again \
        Paint Erase Move MoveFloorElevations SetBoundary Open ClearBoundary SetExteriorWalls \
        SetDimensions SetSmoothUphill SetFinish PaintFinish SetSubdivisions AddSurface \
        RemoveSurface AddAnchor RemoveAnchor AddTransition RemoveTransition SetStart \
        SetStartFacing \
        DuplicateNode Occupied MissingNode NotStart DuplicateBoundary EdgeOccupied \
        DuplicateTransition MissingTransition RetiredNode RetiredBoundary RetiredTransition \
        InvalidFinish InvalidDimensions InvalidSubdivisions UnrepresentableRescale \
        InvalidRectangle MissingSurface MissingAnchor UnavailableSurfaceId UnavailableAnchorId OutsideOwner";
    let every: BTreeSet<_> = every.split_whitespace().collect();
    assert_eq!(
        seen.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        every
    );
    for (name, times) in seen {
        let least = if name == "any-late" { 500 } else { 10 };
        assert!(times >= least, "{name}: only {times} times");
    }
}

/// The generated batches come to this case only after some 12,000.
#[test]
fn a_batch_cannot_start_on_a_floor_that_it_erased() {
    let place = |x| Cell {
        x,
        z: 0,
        level: Elevation::from_tenths(0).unwrap(),
    };
    let floors = [NodeId(1), NodeId(2)];
    let paint = [
        Edit::Paint(floors[0], place(0)),
        Edit::Paint(floors[1], place(1)),
    ];
    let start = Dungeon::default().edited(&paint).unwrap();
    let mut project = Project::default();
    let id = project.add_map("Map".into(), start.clone()).unwrap();
    let toggle = Edit::SetExteriorWalls(!start.exterior_walls());
    project.edit_map(id, &[toggle]).unwrap();
    assert!(project.undo_map(id));

    let batch = [Edit::Erase(floors[1]), Edit::SetStart(Some(floors[1]))];
    let refused = EditError::MissingNode(floors[1]);
    assert_eq!(start.edited(&batch), Err(refused));
    let outcome = project.edit_map_with_outcome(id, &batch);
    assert_eq!(outcome, Err(MapEditError::Edit(refused)));
    let after = &project.maps()[&id];
    assert_eq!(after.dungeon(), &start);
    assert_eq!((after.retained_undo_depth(), after.can_redo()), (0, true));
}
