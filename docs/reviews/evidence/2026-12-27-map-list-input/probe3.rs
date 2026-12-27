#[test]
fn review_224_full_workspace() {
    for (label, action) in MAP_LIST_COMMANDS {
        for held in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut h = workspace(root.path());
            h.state_mut().session.add_map("Court").unwrap();
            if matches!(action, Some(MapMenuAction::StopComparing(_))) {
                super::super::compare::choose(h.state_mut(), MapId(2));
            }
            h.state_mut().session.save().unwrap();
            h.run();
            let at = h.state().canvas.drawn.unwrap().0.center();
            if held && action.is_none() {
                h.input_mut().events.extend([Event::PointerMoved(at), primary(at, true)]);
                h.run();
                assert!(h.state().session.stroke().is_some());
            }
            if action.is_some() {
                open_row_menu(&mut h, "2  Court");
                if held {
                    h.state_mut().session.begin_stroke((4.5,4.5));
                    assert!(h.state().session.stroke().is_some());
                }
            }
            h.get_by_role_and_label(Role::Button, label).click_accesskit();
            if !held {
                h.input_mut().events.extend([Event::PointerMoved(at), primary(at, true)]);
            }
            h.run();
            assert!(h.state().session.stroke().is_none(), "{label} prior_stroke={held}");
            let first = &h.state().session.project().maps()[&MapId(1)];
            assert!(first.dungeon().floors().is_empty(), "{label} prior_stroke={held}");
            assert!(!first.can_undo());
            assert_eq!(h.state().session.map_revision(MapId(1)), 0);
            let e = h.state();
            match action {
                Some(MapMenuAction::Open(id)) => assert_eq!(e.session.map_id(), id),
                Some(MapMenuAction::Compare(id)) => assert_eq!(reference(e), Some(id)),
                Some(MapMenuAction::StopComparing(_)) => assert_eq!(reference(e), None),
                Some(MapMenuAction::Rename(id)) => assert_eq!(e.renaming.as_ref().map(|r| r.id), Some(id)),
                Some(MapMenuAction::Delete(id)) => assert!(matches!(e.dialog, Some(Dialog::Delete(target)) if target == id)),
                _ => assert_eq!(e.session.map_id(), MapId(3)),
            }
            h.input_mut().events.push(primary(at, false));
            h.run();
            let first = &h.state().session.project().maps()[&MapId(1)];
            assert!(first.dungeon().floors().is_empty());
            assert!(!first.can_undo());
            println!("accepted {label}, prior_stroke={held}");
        }
    }
}

#[test]
fn review_224_stale_comparison_and_active_delete() {
    let root=tempfile::tempdir().unwrap();
    let mut e=map_menu_editor(root.path(), None);
    let ctx=egui::Context::default();
    super::super::compare::choose(&mut e, MapId(2));
    for action in [MapMenuAction::Compare(MapId(2)),MapMenuAction::StopComparing(MapId(1))] {
        action.apply(&ctx,&mut e);
        assert_eq!(reference(&e), Some(MapId(2)));
        assert_eq!(e.session.stroke().unwrap().cells(),[(4,4),(5,4)]);
        assert_eq!(e.canvas.blocked_map_press_pass,None);
        no_paint_landed(&e);
    }
    MapMenuAction::Delete(MapId(1)).apply(&ctx,&mut e);
    assert!(matches!(e.dialog,Some(Dialog::Delete(MapId(1)))));
    assert!(e.session.stroke().is_none());
    assert_eq!(e.canvas.blocked_map_press_pass,Some(ctx.cumulative_pass_nr()));
    no_paint_landed(&e);
}
