#!/usr/bin/env python3
"""Run the elevation conversion and input mutations in disposable sources only."""
import argparse
import os
from pathlib import Path
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("source", type=Path)
parser.add_argument("logs", type=Path)
args = parser.parse_args()
source = args.source.resolve(strict=True)
logs = args.logs.resolve(strict=True)
if any((p / ".git").exists() for p in (source, *source.parents)):
    parser.error("use an unpacked disposable tree outside any Git checkout")
if logs.is_relative_to(source) or not (source / "fixtures/door_and_shortcut.rs").is_file():
    parser.error("use a separate log directory and export the unchanged fixtures/")
main = "desktop/src/main.rs"
scene = "desktop/src/preview/scene.rs"
checks = [
    ("display-scale", {
        "desktop/src/elevation.rs": [("TICKS_PER_UNIT: i32 = 100", "TICKS_PER_UNIT: i32 = 10")],
    }, ["paint_elevation_display_round_trips", "graded_capture_keeps_script_units"]),
    ("drop-hundredths", {
        "desktop/src/workspace/elevation.rs": [
            ("Elevation::from_tenths(sign * ticks).filter",
             "Elevation::from_tenths(sign * (ticks / 10 * 10)).filter"),
        ],
    }, ["paint_elevation_takes_exact_hundredths", "paint_elevation_keeps_legacy_levels_and_reopens"]),
    ("reinterpret-machine", {
        main: [('value("--elevation")?\n                        .parse()\n                        .map_err(|_| bad("--elevation"))?',
                'value("--elevation")?\n                        .parse::<Elevation>()\n                        .ok()\n                        .and_then(|raw| Elevation::from_tenths(raw.tenths() * 10))\n                        .ok_or_else(|| bad("--elevation"))?')],
        "desktop/src/capture.rs": [
            ("    match level.whole_level() {\n        Some(n) => json!(n),\n"
             "        None => json!(f64::from(level.tenths()) / 10.0),\n    }",
             "    json!(crate::elevation::display_elevation(level))"),
        ],
    }, ["capture_elevation_accepts_whole_levels",
        "graded_capture_keeps_script_units", "plane_camera_reports_the_upper_lintel"]),
    ("old-guide-decade", {
        scene: [("let tenths_per_meter = tenth_pitch.recip();",
                 "let tenths_per_meter = 10.0 * tenth_pitch.recip();")],
    }, ["wall_guides_count_ten_intervals"]),
    ("hide-oblique-footprint", {
        scene: [
            ("tenths_per_meter * (2. * half_change / remaining),", "0.,"),
        ],
    }, ["oblique_wall_guides_resolve_on_the_near_region", "oblique_wall_guides_use_both_screen_axes"]),
]


elev = "desktop/src/workspace/elevation.rs"
shortcut = "desktop/src/shortcuts.rs"
claim = (
    "    let elevation_click = can_open_elevation\n"
    "        && crate::workspace::claim_elevation_click_text(ctx, editor.session.map_id());"
)
checks.extend([
    ("pointer-before-tab", {elev: [(
        "        if map_press {\n            single_primary_gesture(&input.events)?.press?;",
        "        if map_press {\n"
        "            if before.iter().any(|event| matches!(event, Event::PointerButton { .. })) { return None; }\n"
        "            single_primary_gesture(&input.events)?.press?;",
    )]}, ["native_map_press_uses_the_owned_tab_prefix_or_refuses_the_edit"]),
    ("invalid-tab-fallback", {elev: [(
        "        } else {\n            resolved = Some(false);\n        }\n    }\n"
        "    let rejected = ambiguous_map_tab",
        "        }\n    }\n    let rejected = ambiguous_map_tab",
    )]}, ["native_map_press_uses_the_owned_tab_prefix_or_refuses_the_edit"]),

    ("first-release-text", {elev: [(
        "                resolved = apply_edits(\n"
        "                    ui,\n                    id,\n                    &mut draft,\n"
        "                    height,\n                    &batch.keys[..end.unwrap_or(batch.keys.len())],\n"
        "                )\n                .0\n                .or(resolved);",
        "                // Mutant: ignore the verified activation's text prefix.",
    )]}, ["first_elevation_click_keeps_the_sign_through_key_release_and_paint"]),
    ("disabled-accesskit", {elev: [(
        "        if adjust_unfocused(ui, id, height, interactive) {",
        "        if adjust_unfocused(ui, id, height, true) {",
    )]}, ["denied_elevation_accessibility_actions_never_change_or_advertise_a_height"]),
    ("rebound-digit", {shortcut: [(claim, "    let elevation_click = false;")]},
     ["the_spinner_release_owns_a_rebound_digit_only_after_its_own_click"]),
    ("previous-focus-veto", {shortcut: [(
        claim,
        claim.replace("= can_open_elevation", "= can_open_elevation && !ctx.egui_wants_keyboard_input()"),
    )]}, ["spinner_release_transfers_from_exterior_or_find_before_editing_the_sign"]),

    ("reject-activation-boundary", {elev: [(
        "    widget.ctx.input(|input| {\n        if !uninterrupted_keyboard_batch(input)",
        "    widget.ctx.input(|input| {\n        if !uninterrupted_keyboard_batch(input)\n"
        "            || input.key_pressed(Key::Enter) || input.key_pressed(Key::Tab)",
    )]}, ["spinner_release_submits_text_before_native_enter_or_tab_navigation"]),

    ("drop-destination-suffix", {elev: [(
        "let keys = batch.keys.into_iter().skip(at + 1).collect::<Vec<_>>();",
        "let keys = Vec::<Event>::new();",
    )]}, ["opening_tab_suffix_reaches_its_native_neighbor_and_never_a_later_click"]),

    ("coalesce-next-physical-tab", {elev: [(
        "    ui.memory_mut(|mem| {\n"
        "        mem.surrender_focus(id);\n"
        "        mem.move_focus(egui::FocusDirection::Next);\n"
        "    });",
        "    let _ = id; // No first native departure; the following Tab advances only once.",
    )]}, ["opening_tab_and_next_update_tab_take_both_native_focus_steps"]),
    ("schedule-previous-too-late", {elev: [(
        "            mem.move_focus(egui::FocusDirection::Previous);\n"
        "            mem.interested_in_focus(id, ui.layer_id());",
        "            mem.move_focus(egui::FocusDirection::None);",
    )]}, ["opening_tab_and_next_update_tab_take_both_native_focus_steps"]),
    ("route-cancelled-draft-digit", {shortcut: [(
        "        crate::workspace::discard_cancelled_elevation_keys(\n"
        "            ctx,\n"
        "            editor.session.map_id(),\n"
        "            &editor.canvas,\n"
        "        );",
        "        // Mutant: hand the cancelled draft digit to shortcuts.",
    )]}, ["escape_does_not_release_the_spinner_digit_to_a_rebound_shortcut"]),
    ("reject-opening-escape", {elev: [(
        "    widget.ctx.input(|input| {\n        if !uninterrupted_keyboard_batch(input)",
        "    widget.ctx.input(|input| {\n        if !stable_keyboard_batch(input)",
    )]}, ["escape_does_not_release_the_spinner_digit_to_a_rebound_shortcut"]),
    ("restore-default-not-prior-policy", {elev: [(
        "opts.input_options.surrender_focus_on = policy.0",
        "opts.input_options.surrender_focus_on = egui::SurrenderFocusOn::Clicks",
    )]}, ["opening_tab_suffix_reaches_its_native_neighbor_and_never_a_later_click"]),
])

cancel = "escape_cancels_owned_elevation_text_without_arming_fill"
checks.extend([
    ("reject-cancelled-map-press", {elev: [(
        "let map_press = pressed && canvas.drawn.is_some() && canvas.has_map_press(ctx);",
        "let map_press = !pressed && canvas.drawn.is_some() && canvas.has_map_press(ctx);",
    )]}, [cancel]),
    ("reject-cancelled-spinner-press", {elev: [(
        "&& (widget.is_pointer_button_down_on() || widget.clicked_by(PointerButton::Primary))",
        "&& widget.clicked_by(PointerButton::Primary)",
    )]}, [cancel]),
    ("claim-foreign-cancelled-gesture", {elev: [(
        "if !spinner && !map_press {",
        "if !spinner && !map_press && !pressed && !released {",
    )]}, [cancel]),
    ("consume-after-opening-escape", {elev: [(
        ".extract_if(start..end, |event| keyboard_edit(event))",
        ".extract_if(start.., |event| keyboard_edit(event))",
    )]}, ["escape_releases_only_the_post_cancel_shortcut_on_spinner_opening"]),
])
details = {
    "reject-cancelled-map-press": "canvas B: the next click must not erase the three connected floors",
    "reject-cancelled-spinner-press": "spinner down B: the next click must not erase the three connected floors",
    "claim-foreign-cancelled-gesture": "foreign click B: genuine diversion",
    "consume-after-opening-escape": 'draft="" later=false wall_press=true',
}

for label, edits, selectors in checks:
    originals = {}
    try:
        for relative, replacements in edits.items():
            file = source / relative
            assert file.is_file() and file.resolve() == file, relative
            originals[file] = file.read_bytes()
            contents = originals[file].decode("utf-8")
            for old, new in replacements:
                assert contents.count(old) == 1, (label, relative, old, contents.count(old))
                contents = contents.replace(old, new, 1)
            file.write_bytes(contents.encode("utf-8"))
        result = subprocess.run(
            ["cargo", "+1.100.1", "test", "--manifest-path", "desktop/Cargo.toml", "--locked",
             "--offline", "--bin", "bdrpg-editor", "--", *selectors, "--test-threads=1"],
            cwd=source, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        )
        log = logs / f"negative-{label}.log"
        log.write_text(result.stdout)
        killed = re.findall(r"^test (\S+) \.\.\. FAILED$", result.stdout, re.M)
        assert result.returncode == 101 and "test result: FAILED" in result.stdout and killed, log.name
        assert result.stdout.count("panicked at") >= len(killed), (log.name, killed)
        assert all(any(selector in test for test in killed) for selector in selectors), (
            log.name, selectors, killed
        )
        if label in details:
            assert details[label] in result.stdout, (log.name, details[label])
        print(f"CAUGHT {label}: {', '.join(killed)}", flush=True)
    finally:
        for file, contents in originals.items():
            file.write_bytes(contents)
