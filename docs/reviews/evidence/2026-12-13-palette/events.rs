// Reuse the production input and UI sender from the desktop focus test.
use bevy::input::keyboard::{Key as K, KeyCode as C, KeyboardInput};
use ButtonState::{Pressed, Released};
let key = |key_code, logical_key, state| WindowEvent::KeyboardInput(KeyboardInput {
    key_code, logical_key, state, window, repeat: false, text: None,
});
let center = if scale == 1.0 { 673.0 } else { 445.0 };
let right = |state| WindowEvent::MouseButtonInput(MouseButtonInput {
    window, button: MouseButton::Right, state,
});
// Each space separates updates. @ anchors the palette; 0 and 1 are occupied.
let send = |a: &mut App, stream: &str| {
    for block in stream.split_whitespace() {
        let mut v = Vec::new();
        for c in block.chars() {
            let event = match c {
                '0' => moved(center),
                '1' => moved(center + 64.0),
                '@' => moved(center - 120.0),
                '^' => WindowEvent::CursorMoved(CursorMoved {
                    window, position: Vec2::new(center - 60.0, row - 46.0), delta: None,
                }),
                '*' | '#' | '!' => WindowEvent::CursorMoved(CursorMoved {
                    window, position: match c {
                        '*' => Vec2::new(center - 120.0, row + 46.0), // Blank cell
                        '#' => Vec2::new(92., 260.), // Brushes > Floor
                        _ => Vec2::new(429., 38.), // Exterior walls
                    }, delta:None,
                }),
                '[' => down(), ']' => up(),
                '{' => right(Pressed), '}' => right(Released),
                '-' => focus(false), '+' => focus(true),
                _ => {
                    let code = match c {
                        'j' => C::KeyJ, 'k' => C::KeyK, 'l' => C::KeyL, 'p' => C::KeyP,
                        'S' => C::KeyS, 'e' => C::KeyE, 'b' => C::KeyB, '~' => C::Escape,
                        _ => panic!("Unknown input {c}"),
                    };
                    let logical = if c == '~' { K::Escape }
                        else { K::Character(c.to_ascii_lowercase().to_string().into()) };
                    if c == 'S' { v.push(key(C::ControlLeft, K::Control, Pressed)); }
                    v.push(key(code, logical.clone(), Pressed));
                    v.push(key(code, logical, Released));
                    if c == 'S' { v.push(key(C::ControlLeft, K::Control, Released)); }
                    continue;
                }
            };
            v.push(event);
        }
        frame(a, &v);
    }
};
let mut checked = 0;
for (initial, cases) in [
    ("0[1", &["jS]", "]jS", "jS ]", "jk]", "jl ]", "j~]", "-+jS ]", "jS-+]", "j~ ]", "j ] ~"][..]),
    ("@j", &["~", "0[]", "0[ ]", "0[]S", "S0[ ]", "0[]k", "l0[]", "0[]b", "-+0[]", "^[ ]"][..]),
    ("@ { }", &["~", "0[]", "0[S ]", "k0[]", "0[]l", "-+", "^[ ]"][..]),
    ("", &["0[]jS", "0[]jk", "0[]jl", "p", "0[1jk]", "0[1jl]", "0[1jk ]", "0[1jl ]",
        "0{ -+}", "0{ -} +", "0j ~"][..]),
    ("@j", &["^[ ~]", "^[]~", "^[ -+]", "^[]*", "*[]^ ~", "0[]^[]", "^[]0[]",
        "#[]", "#[ ]", "![]", "![ ]", "0[]!"][..]),
    ("@ { }", &["^[ ~]", "^[]~", "^[ -+]", "^[]*", "*[]^ ~", "0[]^[]", "^[]0[]",
        "#[]", "#[ ]", "![]", "![ ]", "0[]!"][..]),
] {
    for &steps in cases {
        let t = tempfile::tempdir().unwrap();
        let mut e = editor(t.path());
        let config = t.path().join("keys");
        fs::write(&config, "Quick Tool Palette=J\nUndo=K\nRedo=L\n").unwrap();
        e.keymap = Keymap::from_path(Ok(config), e.session.directory());
        assert!(e.keymap.path.is_ok());
        e.canvas.set_view(crate::canvas::View::new(egui::vec2(0.5, 0.5), 64.));
        let s = &mut e.session;
        s.begin_stroke((0.5, 0.5));
        s.extend_stroke((2.5, 0.5));
        assert!(s.finish_stroke().unwrap());
        s.save().unwrap();
        let first = s.map().dungeon().clone();
        let manifest = s.directory().join("project.json");
        let bytes = fs::read(&manifest).unwrap();
        s.tool = Tool::Erase;
        for x in [2.5, 1.5] {
            s.begin_stroke((x, 0.5));
            assert!(s.finish_stroke().unwrap());
        }
        let third = s.map().dungeon().clone();
        assert!(s.undo() && s.can_redo() && s.can_undo() && s.unsaved());
        let second = s.map().dungeon().clone();
        app.world_mut().insert_resource(e);
        send(&mut app, "+ 0");
        send(&mut app, initial);
        let held = initial.contains('[');
        assert_eq!(app.world().resource::<Editor>().session.stroke().is_some(), held);
        assert_eq!(app.world().resource::<Editor>().canvas.palette_open(), initial.starts_with('@'), "{scale} {initial}");
        if initial.starts_with('@') { frame(&mut app, &[]); }
        send(&mut app, steps);
        let e = app.world().resource::<Editor>();
        let s = &e.session;
        let saved = steps.contains('S');
        let held = held || steps.starts_with("0[1j");
        let rev = if !held && steps.contains('k') { 1 }
            else if !held && steps.contains('l') { 3 } else { 2 };
        let brush = if matches!(steps, "^[ ]" | "^[]*" | "^[]0[]") { Tool::Wall }
            else if steps.contains('b') { Tool::Fill } else { Tool::Erase };
        let expected = match rev { 1 => &first, 3 => &third, _ => &second };
        let state = (s.revision(), s.unsaved(), s.can_redo(), s.tool, e.canvas.palette_open());
        assert_eq!(state, (rev, !saved && rev != 1, rev != 3, brush, false), "{scale} {initial:?} {steps:?}");
        assert!(e.dialog.is_none() && s.stroke().is_none() && s.can_undo());
        assert_eq!(s.map().dungeon(), expected);
        let disk = Session::open(s.directory(), None).unwrap();
        assert_eq!(disk.map().dungeon(), if saved { &second } else { &first });
        if !saved { assert_eq!(bytes, fs::read(&manifest).unwrap()); }
        let toggled = steps.contains('!');
        if toggled {
            send(&mut app, "![]");
            let s = &app.world().resource::<Editor>().session;
            assert_eq!(s.revision(), 4, "fresh exterior: {scale} {initial:?} {steps:?}");
            assert_ne!(s.map().dungeon().exterior_walls(), expected.exterior_walls());
            send(&mut app, "k");
        } else if steps.contains('#') {
            send(&mut app, "#[]");
            let s = &app.world().resource::<Editor>().session;
            assert_eq!(s.tool, Tool::Floor, "fresh brush: {scale} {initial:?} {steps:?}");
            assert_eq!(s.map().dungeon(), expected);
        }
        send(&mut app, if steps == "0j ~" { "0[]" } else { "e 0[]" });
        let s = &app.world().resource::<Editor>().session;
        assert_eq!(s.revision(), if toggled {5} else {4}, "fresh press: {scale} {initial:?} {steps:?}");
        assert!(s.map().dungeon().at(bdrpg::spatial::Cell::new(0, 0, 0)).is_none());
        send(&mut app, "k");
        assert_eq!(app.world().resource::<Editor>().session.map().dungeon(), expected);
        checked += 1;
    }
}
println!("palette {scale}x: {checked} Bevy batches, saves/reopens and fresh clicks passed");
