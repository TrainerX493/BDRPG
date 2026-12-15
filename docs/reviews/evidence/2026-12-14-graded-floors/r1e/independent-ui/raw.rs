#[cfg(test)]
pub(crate) fn raw_keys(seq: &str) -> Vec<Event> {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::World;
    use ButtonState::{Pressed,Released};
    let mut world = World::new();
    world.init_resource::<Messages<WindowEvent>>();
    world.init_resource::<Messages<EguiInputEvent>>();
    world.init_resource::<FrameStart>();
    world.init_resource::<HeldKeys>();
    let window = world.spawn(PrimaryWindow).id();
    world.spawn(PrimaryEguiContext);
    let mut key = |key_code, logical_key, state| {
        world.write_message(WindowEvent::KeyboardInput(KeyboardInput {
            key_code,logical_key,state,window,repeat:false,text:None,
        }));
    };
    for token in seq.split_whitespace() {
        let (code,logical)=match token {
            "Sp"=>(KeyCode::Space,Key::Space),
            "Enter"=>(KeyCode::Enter,Key::Enter),
            "U"=>(KeyCode::ArrowUp,Key::ArrowUp),
            "6"=>(KeyCode::Digit6,Key::Character("6".into())),
            "3"=>(KeyCode::Digit3,Key::Character("3".into())),
            "x"=>(KeyCode::KeyX,Key::Character("x".into())),
            "A"=>{key(KeyCode::ControlLeft,Key::Control,Pressed); (KeyCode::KeyA,Key::Character("a".into()))},
            "T"=>(KeyCode::Tab,Key::Tab),
            "ST"=>{key(KeyCode::ShiftLeft,Key::Shift,Pressed);(KeyCode::Tab,Key::Tab)},
            _=>unreachable!(),
        };
        key(code,logical.clone(),Pressed);
        key(code,logical,Released);
        if token=="A" {key(KeyCode::ControlLeft,Key::Control,Released);}
        if token=="ST" {key(KeyCode::ShiftLeft,Key::Shift,Released);}
    }
    world.run_system_once(mark_frame_start).unwrap();
    world.run_system_once(preserve_press_modifiers).unwrap();
    let events=world.resource_mut::<Messages<EguiInputEvent>>().drain().map(|msg|msg.event).collect();
    events
}
