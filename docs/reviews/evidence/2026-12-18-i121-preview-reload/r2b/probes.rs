
// ---- R2b reviewer probes (append to desktop/src/preview/panel/tests.rs) ----
fn probe_h(editor: Editor, points: egui::Vec2, scale: f32) -> Harness<'static, Editor> {
    let mut h = Harness::builder()
        .with_size(points)
        .with_pixels_per_point(scale)
        .with_step_dt(1. / 30.)
        .with_max_steps(50)
        .build_ui_state(
            |ui, editor| {
                crate::shortcuts::route(ui.ctx(), editor);
                crate::workspace::show(ui, editor);
            },
            editor,
        );
    h.run();
    h
}

fn probe_refuse(h: &mut Harness<'static, Editor>) {
    use editor_model::Tool;
    h.get_by_label("Play").click();
    h.run();
    h.key_press(Key::ArrowUp);
    h.run();
    stroke(&mut h.state_mut().session, Tool::Erase, (3, 1));
    h.run();
    h.get_by_label("Reload").click();
    h.run();
    assert!(h.query_by_label("Resume").is_some());
}

// Every text shape in the status bar (below the last 30 pt), with clip and elision.
fn probe_status_texts(h: &Harness<'_, Editor>) -> Vec<(String, egui::Rect, egui::Rect, bool)> {
    let bottom = h.ctx.content_rect().bottom();
    h.output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.visual_bounding_rect().top() > bottom - 30. => Some((
                t.galley.text().to_string(),
                t.visual_bounding_rect(),
                s.clip_rect,
                t.galley.elided,
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn probe_status_crowding() {
    let mut bad = vec![];
    for scale in [1f32, 1.5] {
        for (w, hgt) in [(1366., 768.), (1280., 720.), (1024., 600.), (800., 600.)] {
            for crowd in ["plain", "longname", "readonly+msg", "all"] {
                let root = tempfile::tempdir().unwrap();
                let mut e = corridor(root.path(), Some(NodeId(8)));
                let id = e.session.map_id();
                if crowd == "longname" || crowd == "all" {
                    assert!(e.session.rename_map(id, &"Gallery".repeat(40)));
                }
                let mut h = probe_h(e, egui::vec2(w, hgt) / scale, scale);
                probe_refuse(&mut h);
                if crowd == "readonly+msg" || crowd == "all" {
                    h.state_mut().message = Some(format!(
                        "Could not save, so nothing changed: {}",
                        "folder/".repeat(40)
                    ));
                }
                if crowd == "all" {
                    // A read-only elevation is a view change, not an edit: the refusal holds.
                    h.state_mut().session.elevation =
                        bdrpg::spatial::Elevation::from_level(i16::MIN);
                }
                h.run();
                let width = h.ctx.content_rect().right();
                let texts = probe_status_texts(&h);
                let refusal = texts.iter().find(|t| t.0.contains("Removed"));
                let ok = refusal.is_some_and(|(_, r, c, el)| !el && c.contains_rect(*r) && r.right() <= width);
                let overflow: Vec<_> = texts
                    .iter()
                    .filter(|(_, r, c, _)| r.right() > width + 0.5 || !c.expand(0.5).contains_rect(*r))
                    .map(|t| t.0.chars().take(30).collect::<String>())
                    .collect();
                let elided: Vec<_> = texts.iter().filter(|t| t.3).map(|t| t.0.chars().take(24).collect::<String>()).collect();
                eprintln!(
                    "PROBE status {w}x{hgt}@{scale} {crowd}: refusal_ok={ok} refusal={:?} overflow={overflow:?} elided={elided:?}",
                    refusal.map(|r| r.1)
                );
                if !ok || !overflow.is_empty() {
                    bad.push(format!("{w}x{hgt}@{scale} {crowd}"));
                }
            }
        }
    }
    eprintln!("PROBE status bad: {bad:?}");
}

#[test]
fn probe_refusal_clears() {
    use editor_model::Tool;
    let gone = |h: &Harness<'_, Editor>| h.query_by_label("Tile Space #10 Removed.").is_none();
    // Undo
    let root = tempfile::tempdir().unwrap();
    let mut h = probe_h(corridor(root.path(), Some(NodeId(8))), egui::vec2(1366., 768.), 1.);
    probe_refuse(&mut h);
    assert!(!gone(&h));
    assert!(h.state_mut().session.undo());
    h.run();
    eprintln!("PROBE clears after Undo: {}", gone(&h));
    assert!(h.state_mut().session.redo());
    h.run();
    eprintln!("PROBE back after Redo (same revision, no new Reload): {}", !gone(&h));
    // Stop
    h.get_by_label("Stop").click();
    h.run();
    eprintln!("PROBE clears after Stop: {}", gone(&h));
    // Further edit
    let root = tempfile::tempdir().unwrap();
    let mut h = probe_h(corridor(root.path(), Some(NodeId(8))), egui::vec2(1366., 768.), 1.);
    probe_refuse(&mut h);
    stroke(&mut h.state_mut().session, Tool::Floor, (5, 5));
    h.run();
    eprintln!("PROBE clears after further edit: {}", gone(&h));
    // Step away (Resume, step back to #8)
    let root = tempfile::tempdir().unwrap();
    let mut h = probe_h(corridor(root.path(), Some(NodeId(8))), egui::vec2(1366., 768.), 1.);
    probe_refuse(&mut h);
    h.get_by_label("Resume").click();
    h.run();
    h.key_press(Key::ArrowDown);
    h.run();
    eprintln!("PROBE clears after stepping to #8: {}", gone(&h));
    // Map switch via Annex tab/outliner is covered by sync(); check directly.
    let root = tempfile::tempdir().unwrap();
    let mut h = probe_h(corridor(root.path(), Some(NodeId(8))), egui::vec2(1366., 768.), 1.);
    probe_refuse(&mut h);
    // Collapse the right column: walk pauses but stays; the refusal stays in the status bar.
    h.state_mut().right_open = false;
    h.run();
    eprintln!("PROBE with right column collapsed, refusal shown: {}", !gone(&h));
    // One-frame lag: an edit after the status bar is drawn.
    let root = tempfile::tempdir().unwrap();
    let mut h = probe_h(corridor(root.path(), Some(NodeId(8))), egui::vec2(1366., 768.), 1.);
    probe_refuse(&mut h);
    h.state_mut().session.undo();
    h.step();
    eprintln!("PROBE one step after Undo, gone: {}", gone(&h));
}

#[test]
fn probe_toolbar_and_columns() {
    use editor_model::Tool;
    for scale in [1f32, 1.5] {
        for (w, hgt) in [
            (1920., 1080.),
            (1366., 768.),
            (1280., 720.),
            (1024., 768.),
            (800., 600.),
            (640., 480.),
        ] {
            let root = tempfile::tempdir().unwrap();
            let mut h = probe_h(corridor(root.path(), Some(NodeId(8))), egui::vec2(w, hgt) / scale, scale);
            let (frame, view) = h.state().canvas.drawn.unwrap();
            let right = h.ctx.content_rect().right() - frame.right();
            let mut tops = vec![];
            for tool in [Tool::Floor, Tool::Erase, Tool::Wall, Tool::Door, Tool::Fill, Tool::Select] {
                h.state_mut().session.tool = tool;
                h.run();
                tops.push((format!("{tool:?}"), h.state().canvas.drawn.unwrap().0.top()));
            }
            eprintln!(
                "PROBE cols {w}x{hgt}@{scale}: left={:.1} map_w={:.1} right_col={:.1} cells_across={:.2} zoom={:.2} tops={tops:?}",
                frame.left(),
                frame.width(),
                right,
                frame.width() / view.zoom,
                view.zoom
            );
        }
    }
}
#[test]
fn probe_status_dump() {
    for (w, hgt, scale) in [(800f32, 600f32, 1.5f32), (900., 600., 1.5), (1000., 600., 1.5), (800., 600., 1.)] {
        for no_name in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut e = corridor(root.path(), Some(NodeId(8)));
            let id = e.session.map_id();
            if !no_name {
                assert!(e.session.rename_map(id, &"Gallery".repeat(40)));
            }
            let mut h = probe_h(e, egui::vec2(w, hgt) / scale, scale);
            probe_refuse(&mut h);
            h.state_mut().message = Some(format!("Could not save, so nothing changed: {}", "folder/".repeat(40)));
            h.state_mut().session.elevation = bdrpg::spatial::Elevation::from_level(i16::MIN);
            h.run();
            let width = h.ctx.content_rect().right();
            eprintln!("PROBE dump {w}x{hgt}@{scale} longname={} width={width}", !no_name);
            for (t, r, c, el) in probe_status_texts(&h) {
                eprintln!("PROBE   {:?} x {:.1}-{:.1} clip_right {:.1} elided={el}", t.chars().take(40).collect::<String>(), r.left(), r.right(), c.right());
            }
            for label in ["Elevation -3276.8 is read-only (edit -1.2 to 1.2)"] {
                eprintln!("PROBE   query {label}: {:?}", h.query_by_label(label).map(|n| n.rect()));
            }
        }
    }
}
