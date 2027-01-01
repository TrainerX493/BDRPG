//! #447: actual workspace Cut/Delete/Copy routing for saved connection losses.
use super::*;
use bdrpg::dungeon::Finish;
use editor_model::{Clipboard, Orientation, Selection};

fn select(
    h: &mut Harness<'_, Editor>,
    from: (i32, i32),
    to: (i32, i32),
    range: Option<(Elevation, Elevation)>,
    ids: &[NodeId],
) {
    let paint_level = h.state().session.elevation;
    key(h, Modifiers::COMMAND, egui::Key::M);
    assert_eq!(h.state().session.tool, Tool::Select);
    let selecting = &mut h.state_mut().canvas.selecting;
    selecting.filter.floors = true;
    selecting.filter.boundaries = false;
    selecting.range = range;
    h.run();
    let (a, b) = (tile_center(h, from.0, from.1), tile_center(h, to.0, to.1));
    let (frame, _) = h.state().canvas.drawn.unwrap();
    assert!(frame.contains(a) && frame.contains(b));
    drag(h, a, b);
    assert_eq!(h.state().session.elevation, paint_level);
    let contents = selected(h).unwrap();
    assert_eq!(contents.floors.as_slice(), ids);
    assert!(contents.boundaries.is_empty());
}

fn remove_key(h: &mut Harness<'_, Editor>, cut: bool) {
    let (modifiers, pressed) = if cut {
        (Modifiers::COMMAND, egui::Key::X)
    } else {
        (Modifiers::NONE, egui::Key::Delete)
    };
    key(h, modifiers, pressed);
}

fn question(h: &Harness<'_, Editor>, cut: bool, losses: &str) {
    assert!(matches!(
        h.state().dialog,
        Some(Dialog::RemoveSelection { cut: asked, .. }) if asked == cut
    ));
    let doing = if cut { "Cutting" } else { "Deleting" };
    assert!(h
        .query_by_label(&format!(
            "{doing} the selection also removes {losses}. Undo brings it all back."
        ))
        .is_some());
}

fn accept(h: &mut Harness<'_, Editor>, cut: bool) {
    let verb = if cut { "Cut" } else { "Delete" };
    // The Inspector has its own button. Take the one under the actual question.
    let heading = h
        .get_by_label(&format!("{verb} more than the selection?"))
        .rect()
        .center();
    let at = h
        .get_all_by_role_and_label(Role::Button, verb)
        .min_by_key(|b| (b.rect().center() - heading).length() as i64)
        .unwrap()
        .rect()
        .center();
    click(h, at, PointerButton::Primary);
    h.run();
    assert!(h.state().dialog.is_none());
}

fn status(h: &Harness<'_, Editor>, expected: &str) {
    assert_eq!(h.state().message.as_deref(), Some(expected));
    assert_status_text(h, expected, true);
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    active: MapId,
    maps: Vec<(MapId, Dungeon, u64, usize, bool)>,
    unsaved: bool,
    selection: Option<Selection>,
    clipboard: Option<Clipboard>,
    orientation: Orientation,
}

fn snapshot(h: &Harness<'_, Editor>) -> Snapshot {
    let editor = h.state();
    let session = &editor.session;
    Snapshot {
        active: session.map_id(),
        maps: session
            .project()
            .maps()
            .iter()
            .map(|(&id, map)| {
                (
                    id,
                    map.dungeon().clone(),
                    session.map_revision(id),
                    map.retained_undo_depth(),
                    map.can_redo(),
                )
            })
            .collect(),
        unsaved: session.unsaved(),
        selection: editor.canvas.selecting.selection(session.map_id()),
        clipboard: session.clipboard().cloned(),
        orientation: session.orientation(),
    }
}

// The three painted finishes from floor #5 lead to raised floors sharing
// columns with other floors; #1--#7 is a kept-only connection.
fn mixed_edits(more_steps: bool) -> [Edit; 7] {
    [
        Edit::Paint(NodeId(7), Cell::new(1, 0, 3)),
        Edit::Paint(NodeId(8), Cell::new(0, 1, 4)),
        Edit::Paint(NodeId(9), Cell::new(2, 1, 5)),
        Edit::SetFinish(NodeId(5), NodeId(7), Finish::Step),
        Edit::SetFinish(
            NodeId(8),
            NodeId(5),
            if more_steps {
                Finish::Step
            } else {
                Finish::Ramp
            },
        ),
        Edit::SetFinish(NodeId(5), NodeId(9), Finish::Ramp),
        Edit::SetFinish(NodeId(1), NodeId(7), Finish::Ramp),
    ]
}

#[test]
fn copied_crossing_finishes_are_counted_without_erasing_anything() {
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace_with(root.path(), &mixed_edits(true));
    // The neighboring raised floors share their columns with other floors. The count
    // follows the saved endpoint IDs, not an inferred traversable neighbor.
    select(&mut h, (1, 1), (1, 1), None, &[NodeId(5)]);
    let before = snapshot(&h);
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    status(
        &h,
        "Copied 1 floor and 0 sides. Left out 2 Steps and 1 Ramp",
    );
    let after = snapshot(&h);
    assert_eq!(after.maps, before.maps);
    assert_eq!(after.selection, before.selection);
    assert_eq!(after.active, before.active);
    assert_eq!(after.unsaved, before.unsaved);
    let copy = after.clipboard.unwrap();
    assert_eq!((copy.left_out().steps, copy.left_out().ramps), (2, 1));
    assert!(!h.state().session.can_undo());
    assert!(h.state().dialog.is_none());
}

#[test]
fn cutting_and_deleting_mixed_crossing_finishes_are_confirmed_and_undo_together() {
    for (cut, scale) in [(false, 1.), (true, 1.5)] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, hall, yard) =
            workspace_scaled(root.path(), &mixed_edits(!cut), vec2(1366., 768.), scale);
        // Start with real past and future edits on both maps, and a previous turned
        // copy. Cancelling must not replace the clipboard or discard that history.
        let mut hall_future = None;
        for map in [yard, hall] {
            let session = &mut h.state_mut().session;
            assert!(session.open_map(map));
            session.tool = Tool::Floor;
            for x in [8.5, 10.5] {
                session.begin_stroke((x, 3.5));
                assert!(session.finish_stroke().unwrap());
            }
            if map == hall {
                hall_future = Some(session.map().dungeon().clone());
            }
            assert!(session.undo());
            assert!(session.can_undo() && session.can_redo());
        }
        h.run();
        select(&mut h, (2, 1), (2, 1), None, &[NodeId(6)]);
        key(&mut h, Modifiers::COMMAND, egui::Key::C);
        assert!(h.state_mut().session.rotate_clipboard());
        select(&mut h, (1, 1), (1, 1), None, &[NodeId(5)]);

        let before = snapshot(&h);
        let dungeon = h.state().session.map().dungeon().clone();
        let depth = h.state().session.map().retained_undo_depth();
        let revision = h.state().session.revision();
        let losses = if cut {
            "1 Step and 2 Ramps"
        } else {
            "2 Steps and 1 Ramp"
        };

        remove_key(&mut h, cut);
        question(&h, cut, losses);
        assert_eq!(snapshot(&h), before, "showing the question edits nothing");
        h.get_by_role_and_label(Role::Button, "Cancel").click();
        h.run();
        assert!(h.state().dialog.is_none());
        assert_eq!(snapshot(&h), before, "Cancel leaves the exact prior state");
        // The pre-existing Redo is usable, not just reported as available.
        key(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, egui::Key::Z);
        assert_eq!(h.state().session.map().dungeon(), &hall_future.unwrap());
        key(&mut h, Modifiers::COMMAND, egui::Key::Z);
        assert_eq!(snapshot(&h), before);

        remove_key(&mut h, cut);
        question(&h, cut, losses);
        accept(&mut h, cut);
        let expected = if cut {
            format!("Cut 1 floor and 0 sides. The copy left out {losses}")
        } else {
            format!("Deleted 1 floor and 0 sides. Also removed {losses}")
        };
        status(&h, &expected);
        let session = &h.state().session;
        assert_eq!(
            session.map().dungeon(),
            &dungeon.edited(&[Edit::Erase(NodeId(5))]).unwrap()
        );
        assert_eq!(
            session.map().dungeon().finishes().collect::<Vec<_>>(),
            [(NodeId(1), NodeId(7), Finish::Ramp)]
        );
        assert_eq!(session.map().retained_undo_depth(), depth + 1);
        assert!(!session.can_redo());
        assert!(selected(&h).is_none());
        let after = snapshot(&h);
        assert_eq!(
            before.maps.iter().find(|m| m.0 == yard),
            after.maps.iter().find(|m| m.0 == yard)
        );
        if cut {
            let copy = session.clipboard().unwrap();
            assert_eq!((copy.left_out().steps, copy.left_out().ramps), (1, 2));
            assert_eq!(copy.floors().len(), 1);
            assert_eq!(session.orientation(), Orientation::default());
            assert_ne!(after.clipboard, before.clipboard);
        } else {
            assert_eq!(after.clipboard, before.clipboard);
            assert_eq!(after.orientation, before.orientation);
        }

        // One Undo restores the exact floor and all three connections (including
        // their original IDs); one Redo removes precisely the same records.
        let removed = session.map().dungeon().clone();
        let changed_revision = session.revision();
        key(&mut h, Modifiers::COMMAND, egui::Key::Z);
        assert_eq!(h.state().session.map().dungeon(), &dungeon);
        assert_eq!(h.state().session.revision(), revision);
        assert_eq!(h.state().session.map().retained_undo_depth(), depth);
        key(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, egui::Key::Z);
        assert_eq!(h.state().session.map().dungeon(), &removed);
        assert_eq!(h.state().session.revision(), changed_revision);
        assert_eq!(h.state().session.clipboard().cloned(), after.clipboard);
        assert_eq!(h.state().session.orientation(), after.orientation);
    }
}

#[test]
fn single_finish_needs_a_question_only_with_one_endpoint_selected() {
    for (cut, finish, name) in [
        (true, Finish::Step, "1 Step"),
        (false, Finish::Ramp, "1 Ramp"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let (mut h, _, _) = workspace_with(
            root.path(),
            &[
                Edit::Paint(NodeId(7), Cell::new(3, 1, 3)),
                Edit::SetFinish(NodeId(6), NodeId(7), finish),
            ],
        );
        let low = Elevation::from_level(0);
        let high = Elevation::from_level(3);
        let (at, level, id) = if cut {
            ((2, 1), low, NodeId(6))
        } else {
            ((3, 1), high, NodeId(7))
        };
        let before = h.state().session.map().dungeon().clone();
        select(&mut h, at, at, Some((level, level)), &[id]);
        key(&mut h, Modifiers::COMMAND, egui::Key::C);
        status(&h, &format!("Copied 1 floor and 0 sides. Left out {name}"));

        remove_key(&mut h, cut);
        question(&h, cut, name);
        accept(&mut h, cut);
        let expected = if cut {
            format!("Cut 1 floor and 0 sides. The copy left out {name}")
        } else {
            format!("Deleted 1 floor and 0 sides. Also removed {name}")
        };
        status(&h, &expected);
        assert_eq!(
            h.state()
                .session
                .map()
                .dungeon()
                .finish(NodeId(6), NodeId(7)),
            None
        );
        key(&mut h, Modifiers::COMMAND, egui::Key::Z);
        assert_eq!(h.state().session.map().dungeon(), &before);

        // The same connection is entirely within this range selection, so neither
        // operation needs to ask about it. Cutting keeps it in the copy.
        let old_copy = h.state().session.clipboard().unwrap().clone();
        select(
            &mut h,
            (2, 1),
            (3, 1),
            Some((low, high)),
            &[NodeId(6), NodeId(7)],
        );
        remove_key(&mut h, cut);
        assert!(h.state().dialog.is_none());
        assert!(selected(&h).is_none());
        status(
            &h,
            if cut {
                "Cut 2 floors and 0 sides"
            } else {
                "Deleted 2 floors and 0 sides"
            },
        );
        let session = &h.state().session;
        assert_eq!(
            session.map().dungeon(),
            &before
                .edited(&[Edit::Erase(NodeId(6)), Edit::Erase(NodeId(7))])
                .unwrap()
        );
        if cut {
            let copy = session.clipboard().unwrap();
            assert_eq!(copy.floors().len(), 2);
            assert!(!copy.left_out().any());

            // Actually paste the cut clipboard at its old spot. A new pair of
            // floor IDs must carry the same exact stored finish.
            key(&mut h, Modifiers::COMMAND, egui::Key::V);
            let (frame, view) = h.state().canvas.drawn.unwrap();
            let point = view.to_screen(frame, egui::pos2(3.0, 1.5));
            assert!(frame.contains(point));
            assert_eq!(h.state().session.elevation, low);
            click(&mut h, point, PointerButton::Primary);
            let pasted = h.state().session.map().dungeon();
            let a = pasted.at(Cell::new(2, 1, 0)).unwrap();
            let b = pasted.at(Cell::new(3, 1, 3)).unwrap();
            assert_ne!(a, NodeId(6));
            assert_ne!(b, NodeId(7));
            assert_eq!(pasted.finish(a, b), Some(finish));
            assert_eq!(pasted.finishes().count(), 1);
        } else {
            assert_eq!(session.clipboard(), Some(&old_copy));
        }
    }
}
