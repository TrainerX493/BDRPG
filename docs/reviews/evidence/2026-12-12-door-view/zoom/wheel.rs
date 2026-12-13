use bdrpg::{
    dungeon::{Dungeon, Edit, NodeId},
    project::Project,
    spatial::Cell,
};
use editor_model::Session;
use std::{fs, path::Path};

mod canvas {
    include!(concat!(env!("REVIEW_ROOT"), "/desktop/src/canvas.rs"));
    use egui::{Context, Event, Modifiers, MouseWheelUnit, PointerButton, RawInput, TouchPhase};

    pub fn reproduce(session: &mut Session, wheel: bool) -> bool {
        let mut canvas = Canvas::new(None);
        let ctx = Context::default();
        let mut frame = |canvas: &mut Canvas, session: &mut Session, events| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(840.0, 600.0))),
                predicted_dt: 1.0 / 60.0,
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| canvas.show(ui, session, &mut None))
                .drop_without_applying_deltas();
        };
        canvas.frame_map();
        let a = if wheel {
            pos2(420.0, 300.0)
        } else {
            pos2(210.0, 310.0)
        };
        frame(&mut canvas, session, vec![Event::PointerMoved(a)]);
        let Camera::Manual(initial) = canvas.camera else {
            panic!("expected fitted view")
        };
        assert!(initial.zoom < 2.0);
        let button = |pressed| Event::PointerButton {
            pos: a,
            pressed,
            button: PointerButton::Primary,
            modifiers: Modifiers::NONE,
        };
        let mut events = vec![button(true), button(false)];
        if wheel {
            events.push(Event::MouseWheel {
                unit: MouseWheelUnit::Line,
                delta: vec2(0.0, 1.0),
                modifiers: Modifiers::NONE,
                phase: TouchPhase::Move,
            });
        } else {
            events.extend([Event::PointerMoved(pos2(620.0, 325.0)), Event::Zoom(2.0)]);
        }
        frame(&mut canvas, session, events);
        let Camera::Manual(after) = canvas.camera else {
            panic!("expected manual view")
        };
        println!(
            "wheel={wheel}, zoom {} -> {}, revision {}, floors {:?}",
            initial.zoom,
            after.zoom,
            session.revision(),
            session
                .map()
                .dungeon()
                .floors()
                .values()
                .collect::<Vec<_>>()
        );
        session.revision() == 0 && session.stroke().is_none() && !session.unsaved()
    }
}

fn main() {
    let root = std::env::args().nth(1).unwrap();
    let mut ok = true;
    for (name, end, wheel) in [("pinch", 600, false), ("wheel", 414, true)] {
        let path = Path::new(&root).join(name);
        fs::create_dir(&path).unwrap();
        let d = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(end, 0, 0)),
            ])
            .unwrap();
        let mut p = Project::default();
        p.add_map("Sparse".into(), d).unwrap();
        p.save(&path).unwrap();
        let mut s = Session::open(&path, None).unwrap();
        s.tool = editor_model::Tool::Floor;
        ok &= canvas::reproduce(&mut s, wheel);
    }
    assert!(ok, "a click in the read-only overview must not edit");
}
