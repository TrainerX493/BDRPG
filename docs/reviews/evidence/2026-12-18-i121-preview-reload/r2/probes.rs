
// ---- R2 reviewer probes (append to desktop/src/preview/panel/tests.rs) ----
fn probe_harness(editor: Editor, points: egui::Vec2, scale: f32) -> Harness<'static, Editor> {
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

fn probe_store(h: &Harness<'_, Editor>, id: &str, size: egui::Vec2) {
    h.ctx.data_mut(|d| {
        d.insert_persisted(
            egui::Id::new(id),
            egui::containers::panel::PanelState {
                outer_rect: egui::Rect::from_min_size(egui::pos2(0., 0.), size),
            },
        )
    });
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

// Is the whole refusal (any text naming the removed Tile Space) inside its clip rect?
fn probe_report(h: &Harness<'_, Editor>, tag: &str) -> bool {
    let shapes: Vec<_> = h
        .output()
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            egui::Shape::Text(t) if t.galley.text().contains("#10") && t.galley.text().contains("emoved") => {
                Some((s.clip_rect, t.visual_bounding_rect(), t.galley.elided))
            }
            _ => None,
        })
        .collect();
    let vis = shapes
        .iter()
        .any(|(clip, text, elided)| !elided && clip.contains_rect(*text));
    let view = h.state().play.walk.as_ref().and_then(|w| w.view.image.as_ref().map(|i| i.1.size()));
    eprintln!(
        "PROBE {tag}: content={:?} inspector_top={} view={view:?} refusal={shapes:?} visible={vis}",
        h.ctx.content_rect(),
        h.get_by_label("Inspector").rect().top()
    );
    vis
}

#[test]
fn probe_refusal_fits() {
    let mut fails = vec![];
    let mut case = |tag: String, mut h: Harness<'static, Editor>, store: Option<(&str, egui::Vec2)>| {
        if let Some((id, size)) = store {
            probe_store(&h, id, size);
            h.run();
        }
        probe_refuse(&mut h);
        if !probe_report(&h, &tag) {
            fails.push(tag);
        }
    };
    for scale in [1f32, 1.5] {
        for (w, hgt) in [(1366., 768.), (1280., 720.), (1280., 560.), (1280., 480.), (800., 600.)] {
            let root = tempfile::tempdir().unwrap();
            let h = probe_harness(corridor(root.path(), Some(NodeId(8))), egui::vec2(w, hgt) / scale, scale);
            case(format!("win{w}x{hgt}@{scale}"), h, None);
        }
        for dock in [50., 200.] {
            let root = tempfile::tempdir().unwrap();
            let h = probe_harness(corridor(root.path(), Some(NodeId(8))), egui::vec2(1366., 768.) / scale, scale);
            case(format!("dock{dock}@{scale}"), h, Some(("preview_playing", egui::vec2(230., dock))));
        }
        for col in [400., 500.] {
            let root = tempfile::tempdir().unwrap();
            let h = probe_harness(corridor(root.path(), Some(NodeId(8))), egui::vec2(1366., 768.) / scale, scale);
            case(format!("col{col}@{scale}"), h, Some(("right", egui::vec2(col, 700.))));
        }
    }
    assert!(fails.is_empty(), "refusal not fully visible: {fails:?}");
}

#[test]
fn probe_half_after_window_resize() {
    let root = tempfile::tempdir().unwrap();
    let mut h = probe_harness(corridor(root.path(), Some(NodeId(8))), egui::vec2(1280., 720.), 1.);
    h.get_by_label("Play").click();
    h.run();
    eprintln!("PROBE first walk at 720: inspector_top={}", h.get_by_label("Inspector").rect().top());
    h.get_by_label("Stop").click();
    h.run();
    h.set_size(egui::vec2(1280., 1000.));
    h.run();
    h.get_by_label("Play").click();
    h.run();
    eprintln!("PROBE second walk at 1000: inspector_top={} half={}", h.get_by_label("Inspector").rect().top(), h.ctx.content_rect().height() / 2.);
    h.set_size(egui::vec2(1280., 600.));
    h.run();
    eprintln!("PROBE same walk at 600: inspector_top={} half={}", h.get_by_label("Inspector").rect().top(), h.ctx.content_rect().height() / 2.);
}
