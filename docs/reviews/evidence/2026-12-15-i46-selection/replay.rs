#[test]
fn replay_abbey_selection() {
    let base = std::path::PathBuf::from(std::env::var_os("ABBEY_REPLAY").unwrap());
    let saved = base.join("saved/lantern-abbey");
    let root = tempfile::tempdir().unwrap();
    let (mut h, _, _) = workspace(root.path());
    let editor = h.state_mut();
    editor.replace_session(Session::open(&saved, None).unwrap());
    editor
        .canvas
        .set_view(crate::canvas::View::new(vec2(13., 9.), 24.));
    h.run();
    assert_eq!(floors(&h), 158);
    key(&mut h, Modifiers::NONE, egui::Key::M);
    let a = tile_center(&h, 1, 1);
    let b = tile_center(&h, 4, 5);
    drag(&mut h, a, b);
    let selection = selected(&h).unwrap();
    assert_eq!(
        (selection.floors.len(), selection.boundaries.len()),
        (15, 1)
    );
    key(&mut h, Modifiers::COMMAND, egui::Key::C);
    key(&mut h, Modifiers::COMMAND, egui::Key::V);
    let (rect, view) = h.state().canvas.drawn.unwrap();
    let spot = view.to_screen(rect, egui::pos2(24.5, 15.25));
    click(&mut h, spot, PointerButton::Secondary);
    assert_eq!(h.state().session.orientation().degrees(), 90);
    key(&mut h, Modifiers::NONE, egui::Key::H);
    assert_eq!(h.state().session.orientation().degrees(), 270);
    assert!(h.state().session.orientation().mirrored);
    click(&mut h, spot, PointerButton::Primary);
    let snapshot = |h: &Harness<'_, Editor>, stage: &str, count| {
        let project = base.join(stage).join("lantern-abbey");
        std::fs::create_dir_all(&project).unwrap();
        assert_eq!(floors(h), count);
        h.state().session.project().save(&project).unwrap();
    };
    snapshot(&h, "placed", 173);
    key(&mut h, Modifiers::NONE, egui::Key::Escape);
    key(&mut h, Modifiers::COMMAND, egui::Key::Z);
    snapshot(&h, "undone", 158);
    key(&mut h, Modifiers::COMMAND | Modifiers::SHIFT, egui::Key::Z);
    snapshot(&h, "redone", 173);
    key(&mut h, Modifiers::COMMAND, egui::Key::S);
    assert!(!h.state().session.unsaved());
    let reopened = Session::open(&saved, None).unwrap();
    assert_eq!(reopened.map().dungeon(), h.state().session.map().dungeon());
}
