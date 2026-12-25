//! A batch of edits does what the same edits do one at a time, or nothing at all (#161).
//! Generated batches of every kind of edit, right and wrong ones. A sample, not a proof.
#![cfg(not(target_family = "wasm"))]

#[path = "common/bend_scene.rs"]
#[allow(dead_code)]
mod bend_scene;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, EditOutcome, NodeId, Transition,
    TransitionId, TransitionKind,
};
use bdrpg::layout::{Anchor, AnchorId, LayoutEdit, LayoutError, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::project::{MapEditError, Project};
use bdrpg::spatial::{Cell, Elevation, Side};
use bend_scene::Random;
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

/// Mostly the next free number, sometimes a later one or one that was used.
fn number(r: &mut Random, next: u64) -> u64 {
    match r.below(16) {
        0..=2 => next + 1 + r.below(3),
        3..=4 => next.saturating_sub(1 + r.below(3)).max(1),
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

/// Mostly possible on `map`, sometimes not.
fn any_edit(r: &mut Random, map: &Dungeon) -> Edit {
    let floors: Vec<_> = map.floors().keys().copied().collect();
    let floor = |r: &mut Random| any_of(r, &floors, NodeId(99));
    let side = r.pick(&Side::ALL);
    let layout = map.layout();
    let surfaces: Vec<_> = layout.custom_surfaces().keys().copied().collect();
    let kind = if floors.is_empty() {
        r.below(8)
    } else {
        r.below(28)
    };
    match kind {
        0..=5 => {
            let id = number(r, map.next_node_id().unwrap().0);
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
                _ => number(r, map.next_boundary_id().unwrap().0),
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
            let id = number(r, map.next_transition_id().unwrap().0);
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
        _ => Edit::Layout(match r.below(8) {
            0 => LayoutEdit::SetSubdivisions(r.pick(&[2, 4, 4, 8, 3])),
            1..=2 => {
                let id = number(r, layout.next_surface_id().unwrap().0);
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
                let id = number(r, layout.next_anchor_id().unwrap().0);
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

/// The namespace and number of the record that an edit makes.
fn new_number(edit: &Edit, map: &Dungeon) -> Option<(char, u64)> {
    match *edit {
        Edit::Paint(id, _) => Some(('n', id.0)),
        Edit::SetBoundary(_, _, boundary) => Some(('b', boundary.id.0)),
        // This one picks its own.
        Edit::Open(..) => Some(('b', map.next_boundary_id().unwrap().0)),
        Edit::AddTransition(transition) => Some(('t', transition.id.0)),
        Edit::Layout(LayoutEdit::AddSurface(id, _)) => Some(('s', id.0)),
        Edit::Layout(LayoutEdit::AddAnchor(id, _)) => Some(('a', id.0)),
        _ => None,
    }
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

fn is_about_a_used_number(error: EditError) -> bool {
    matches!(
        error,
        EditError::RetiredNode(_)
            | EditError::RetiredBoundary(_)
            | EditError::RetiredTransition(_)
            | EditError::InvalidLayout(
                LayoutError::UnavailableSurfaceId(_) | LayoutError::UnavailableAnchorId(_)
            )
    )
}

#[test]
fn a_batch_equals_its_edits_in_order_or_changes_nothing() {
    let mut r = Random(161);
    let mut seen = BTreeMap::<String, usize>::new();
    for case in 0..8_000 {
        // Whatever a few edits leave behind.
        let mut start = Dungeon::default();
        for _ in 0..r.below(20) {
            start = start.edited(&[any_edit(&mut r, &start)]).unwrap_or(start);
        }
        // One at a time, up to the first that is refused.
        let (mut map, mut edits, mut refused) = (start.clone(), Vec::new(), None);
        let mut given = BTreeSet::new();
        for _ in 0..1 + r.below(8) {
            let edit = any_edit(&mut r, &map);
            edits.push(edit.clone());
            let number = new_number(&edit, &map);
            match map.edited(&[edit]) {
                Ok(next) => {
                    map = next;
                    given.extend(number);
                }
                Err(error) => {
                    refused = Some((error, number));
                    break;
                }
            }
        }
        let what = || format!("case {case}: {edits:?}\non {:?}", start.records());

        // In one batch a new number may also be lower than one that the batch already gave out,
        // but not one that the map or the batch used.
        let any_order = refused.is_some_and(|(error, number)| {
            let free =
                |new: (char, u64)| new.1 >= next_numbers(&start)[&new.0] && !given.contains(&new);
            is_about_a_used_number(error) && number.is_some_and(free)
        });
        let refused = refused.map(|(error, _)| error);
        let batch = start.edited(&edits);
        let kind = match (&batch, refused) {
            (Ok(batch), None) => {
                assert_eq!(batch.records(), map.records(), "{}", what());
                assert_eq!(batch, &map, "{}", what());
                "all"
            }
            (Ok(_), Some(_)) if any_order => "numbers in any order",
            // The number was one of two faults. The batch names the other.
            (Err(error), Some(_)) if any_order && !is_about_a_used_number(*error) => "refused",
            (Err(error), Some(expected)) if !any_order => {
                assert_eq!(*error, expected, "{}", what());
                "refused"
            }
            _ => panic!("{batch:?}, not {refused:?}: {}", what()),
        };

        // In a project a batch is one step, and a refused one costs no Redo.
        let mut project = Project::default();
        let id = project.add_map("Map".into(), start.clone()).unwrap();
        let toggle = Edit::SetExteriorWalls(!start.exterior_walls());
        project.edit_map(id, &[toggle]).unwrap();
        assert!(project.undo_map(id));
        let outcome = project.edit_map_with_outcome(id, &edits);
        let after = &project.maps()[&id];
        let kept = (after.retained_undo_depth(), after.can_redo());
        match &batch {
            Ok(batch) if batch != &start => {
                assert_eq!(outcome, Ok(EditOutcome::Changed), "{}", what());
                assert_eq!(after.dungeon(), batch, "{}", what());
                assert_eq!(kept, (1, false), "{}", what());
                // Undo gives everything back but the numbers.
                let mut back = start.records();
                let used = batch.records();
                back.allocations = used.allocations;
                back.layout.last_surface_id = used.layout.last_surface_id;
                back.layout.last_anchor_id = used.layout.last_anchor_id;
                assert!(project.undo_map(id));
                let undone = project.maps()[&id].dungeon().records();
                assert_eq!(undone, back, "{}", what());
                assert!(project.redo_map(id));
                assert_eq!(project.maps()[&id].dungeon(), batch, "{}", what());
            }
            _ => {
                let expected = match &batch {
                    Ok(_) => Ok(EditOutcome::Unchanged),
                    Err(error) => Err(MapEditError::Edit(*error)),
                };
                assert_eq!(outcome, expected, "{}", what());
                assert_eq!(after.dungeon(), &start, "{}", what());
                assert_eq!(kept, (0, true), "{}", what());
            }
        }

        // Each edit that was accepted and each reason to refuse one, by its innermost name.
        let accepted = &edits[..edits.len() - usize::from(refused.is_some())];
        let names = accepted.iter().map(|edit| format!("{edit:?}"));
        let names = names.chain(refused.map(|error| format!("{error:?}")));
        for name in names.chain([kind.into()]) {
            let name = name.replace("InvalidLayout(", "").replace("Layout(", "");
            let name = name.split(['(', ')', ' ']).next().unwrap();
            *seen.entry(name.into()).or_default() += 1;
        }
    }
    println!("{seen:#?}");
    let every = "all numbers refused \
        Paint Erase Move MoveFloorElevations SetBoundary Open ClearBoundary SetExteriorWalls \
        SetDimensions SetSmoothUphill SetSubdivisions AddSurface RemoveSurface AddAnchor \
        RemoveAnchor AddTransition RemoveTransition SetStart SetStartFacing \
        DuplicateNode Occupied MissingNode NotStart DuplicateBoundary EdgeOccupied \
        DuplicateTransition MissingTransition RetiredNode RetiredBoundary RetiredTransition \
        InvalidDimensions InvalidSubdivisions UnrepresentableRescale InvalidRectangle \
        MissingSurface MissingAnchor UnavailableSurfaceId UnavailableAnchorId OutsideOwner";
    for name in every.split_whitespace() {
        let times = seen.get(name).copied().unwrap_or(0);
        assert!(times >= 5, "{name}: only {times} times");
    }
}
