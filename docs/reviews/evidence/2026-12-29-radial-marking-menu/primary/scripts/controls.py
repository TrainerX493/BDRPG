from review import *
C="desktop/src/canvas.rs"
S="desktop/src/shortcuts.rs"
P="desktop/src/palette.rs"
I="desktop/src/input.rs"
W="desktop/src/workspace.rs"
N="desktop/src/workspace/inventory.rs"
L="desktop/src/selection.rs"
controls=[
 ("map",C,"let paste = self.selecting.pasting() && session.clipboard().is_some();","let paste = false;",["raw_paste_right_deadline","overlapping_left_and_right"]),
 
 ("hold",C,"RightMode::Mark if now >= press.deadline =>","RightMode::Mark if now > press.deadline =>",["right_menu_exact","map_tabs_and_popup","marking_menu_every_sector"]),
 ("short",C,"else if now < press.deadline && !press.moved","else if now <= press.deadline && !press.moved",["right_menu_exact"]),
 ("direction",S,"ctx.memory_mut(|mem| mem.move_focus(egui::FocusDirection::None));","",["raw_claimed_right_input"]),
 ("tab",S,"crate::workspace::tab_press(e)\n                    || keyboard_focus","false\n                    || keyboard_focus",["raw_tab_before"]),
 ("passive",S,"&& (editor.canvas.right_active() || new_right);","&& (editor.canvas.right_active() || new_right) && !keyboard_focus;",["passive_toolbar_button","passive_turn_focus"]),
 ("active",S,"&& (editor.canvas.right_active() || new_right);","&& (editor.canvas.right_active() || new_right) && (!editor.canvas.right_active() || !keyboard_focus);",["passive_turn_focus"]),
 ("ghost",C,"let hover = paste_hover","let hover = paste_hover.filter(|_| false)",["right_paste_deadlines"]),
 ("rotate",C,"session.rotate_clipboard();\n                                paste_hover","session.mirror_clipboard();\n                                paste_hover",["right_paste_deadlines","right_click_turns_the_copy","raw_paste_right_deadline"]),
 ("deadline",C,"if now >= press.deadline {\n                                self.selecting.stop_pasting();","if now > press.deadline {\n                                self.selecting.stop_pasting();",["right_paste_deadlines","raw_paste_right_deadline"]),
 ("timer",C,"RightMode::Paste if now >= press.deadline =>","RightMode::Paste if now >= press.deadline + 0.001 =>",["right_paste_deadlines","overlapping_left_and_right","passive_turn_focus"]),
 ("first",C,"if self.selecting.pasting() => return None,","if self.selecting.pasting() => continue,",["overlapping_left_and_right"]),
 ("stroke",C,"if !paste {\n                        session.cancel_stroke();","if !paste {",["right_capture_cancels_stroke"]),
 ("pick",C,"self.inspection.pick(session, press.world, press.zoom);","self.inspection.pick(session, press.world, press.zoom);\n                                self.inspection.set_picking(true);",["short_right_click_reuses","raw_right_input_uses","losing_and_regaining_focus","passive_toolbar_button","focus_map_dialog"]),
 ("target",C,"self.inspection.pick(session, press.world, press.zoom);","self.inspection.pick(session, press.world + vec2(1., 0.), press.zoom);",["short_right_click_reuses","right_click_turns_the_copy","raw_right_input_uses","raw_batched_field"]),
 ("movement",C,"self.origin.distance(at) > palette::MOVE_LIMIT","self.origin.distance(at) >= palette::MOVE_LIMIT",["exact_right_movement"]),
 ("stationary",C,"press.moved.then(|| ring.hit(pos)).flatten()","ring.hit(pos)",["marking_menu_every_sector"]),
 ("order",P,"Tool::Erase,\n    Tool::Wall,\n    Tool::Fill,","Tool::Fill,\n    Tool::Wall,\n    Tool::Erase,",["seven_equal_sectors"]),
 ("center",P,"if radius < self.inner() || radius > self.outer()","if radius > self.outer()",["seven_equal_sectors","right_menu_exact"]),
 ("corner",P,"let inset = (OUTER + PAD) * scale;","let inset = (OUTER - 5.) * scale;",["seven_equal_sectors","persistent_menu_fits","marking_menu_every_sector"]),
 ("click",P,"return Outcome::Chosen(brush);","return Outcome::Dismissed;",["persistent_menu_fits","dense_map_reveals","palette_dismissals","a_palette_drag"]),
 ("outline",P,"if clickable && response.has_focus() {","if clickable && response.has_focus() && false {",["persistent_radial_sectors"]),
 ("activate",P,"if clickable && response.clicked() && !response.clicked_by(PointerButton::Primary) {","if clickable && response.clicked() && !response.clicked_by(PointerButton::Primary) && false {",["persistent_radial_sectors"]),
 ("dismiss",P,"if !pos.is_finite() || !ring.bounds().contains(pos) {\n                return Outcome::Dismissed;","if !pos.is_finite() || !ring.bounds().contains(pos) {\n                return Outcome::Open;",["palette_dismissals","paste_again_stops","the_palette_and_inspection"]),
 ("field",S,"&& !field_focus\n        && number.is_none()","&& number.is_none()",["raw_numeric_owner","passive_toolbar_button"]),
 ("mixed",I,"if mixed {\n            start.interrupted = true;","if mixed && false {\n            start.interrupted = true;",["raw_right_input_uses"]),
 ("palette",C,"let paste = self.selecting.pasting() && session.clipboard().is_some();","let paste = session.clipboard().is_some();",["paste_again_stops","the_palette_and_inspection","right_click_turns_the_copy"]),
]
controls += [
 ("firstheld",C,"|| self.selecting.paste_pressed()\n            || self.drawn","|| false\n            || self.drawn",["overlapping_left_and_right"]),
 ("numowner",S,"if pressed.is_some() {\n        claim_opening_keys(ctx, editor);","if pressed.is_some() {\n        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, Event::Ime(_))));\n        claim_opening_keys(ctx, editor);",["raw_numeric_owner","raw_batched_field"]),
 ("cancel",C,"if let Some(tool) = press.moved.then(|| ring.hit(pos)).flatten() {","if let Some(tool) = press.moved.then(|| ring.hit(pos).or(Some(editor_model::Tool::Floor))).flatten() {",["right_menu_exact","exact_right_movement"]),
]
def run_control(entry):
    name,f,before,after,tests=entry
    if not tests:return
    names=json.loads((d/"changed.json").read_text())
    cases=[next(k for k in names if k.split("::")[-1].startswith(t)) for t in tests]
    ident="mut-"+name
    src,target=specimen(ident,{f:[(before,after)]})
    g.cargo(d,ident,src,target,["test","--locked","--offline","--","--exact","--test-threads=1",*cases],expect=(0,101))
    log=(d/(ident+".log")).read_text()
    assert "Compiling bdrpg-editor" in log and "Running unittests" in log and "Finished" in log,ident
    assert "test result:" in log
    records=[]
    for k in cases:
        assert "test "+k+" ... ok" in (d/"focused.log").read_text()
        found=re.search(r"thread '"+k+r"' .*panicked at (.*?):(\d+):\d+:\n([^\n]*)",log)
        if found:
            file,line,assertion=found.groups()
            num=int(line)
            assert file=="src/"+names[k]["file"].split("src/")[1] and names[k]["line"]<=num<=names[k]["end"],(k,found.groups())
            verdict="assertion failure" if "assertion" in assertion or "focus changed" in assertion or "focus" in assertion else "inspect"
        else:
            assert "test "+k+" ... ok" in log,(k,log[-700:])
            verdict="survived"
            file=line=assertion=None
        records.append(dict(test=k,verdict=verdict,location=file,line=line,assertion=assertion))
    print(name,[(r["test"].split("::")[-1][:18],r["line"],r["verdict"]) for r in records],flush=True)
    result=dict(patch_sha256=sha(d/(ident+".patch")),log_sha256=sha(d/(ident+".log")),cases=records)
    (d/(ident+".json")).write_text(json.dumps(result,indent=2))
def validate():
    for name,f,before,after,tests in controls:
        if not tests:continue
        n=(w/f).read_text().count(before)
        if n!=1:print(name,n)
def main():
    validate()
    for entry in controls:
        if not sys.argv[1:] or entry[0] in sys.argv[1:]:
            try:run_control(entry)
            finally:receipt()
if __name__=="__main__":main()