from controls import *
more=[
 ("imeprefix",S,"let elevation_click = can_open_elevation","if can_open_elevation { ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Ime(_)))); }\n    let elevation_click = can_open_elevation",["raw_numeric_owner","raw_batched_field"]),
 ("fieldsuffix",S,"if secondary_candidate.is_some() {\n        editor.canvas.block_right_input(pass);","if secondary_candidate.is_some() {\n        if field_focus { ctx.memory_mut(|m| { if let Some(id) = m.focused() { m.surrender_focus(id); } }); }\n        editor.canvas.block_right_input(pass);",["raw_numeric_owner"]),
 ("release",C,"} else if now < press.deadline && !press.moved && on_map(pos) {","} else if now < press.deadline && !press.moved && on_map(pos) && session.clipboard().is_none() {",["right_click_turns_the_copy"]),
 ("copy",C,"self.inspection.pick(session, press.world, press.zoom);","self.inspection.pick(session, press.world, press.zoom);\n                                if session.clipboard().is_some() { session.rotate_clipboard(); }",["paste_again_stops","the_palette_and_inspection","right_click_turns_the_copy"]),
 ("shortcut",S,"if right_owns {\n        editor.canvas.claim_right_pass(pass);","if right_owns {\n        editor.canvas.claim_right_pass(pass);\n        if ctx.input(|i| i.key_pressed(Key::X)) { Action::Cut.run(editor); }",["right_capture_cancels_stroke"]),
 ("heldtimer",C,"RightMode::Paste if now >= press.deadline =>","RightMode::Paste if now >= press.deadline + 0.02 =>",["overlapping_left_and_right"]),
]
if __name__=="__main__":
    for entry in more:
        if entry[4]:
            try:run_control(entry)
            finally:receipt()
