
/// REVIEW PROBE R1b (not part of the PR): sweep widths, scales and settings. Every brush,
/// Inspect and paste must share the Map View top; report layouts where Inspect or paste is
/// taller than every brush (the bar then keeps more than the tallest brush), and layouts where
/// even the tallest bar keeps extra space.
#[test]
fn review_r1b_sweep() {
    let wide = Elevation::from_tenths(-12345).unwrap();
    let top = Elevation::from_tenths(32000).unwrap();
    let mut fails = Vec::new();
    let mut nonbrush = Vec::new();
    let mut extra = Vec::new();
    let mut groups = 0;
    let mut max_extra = 0.0_f32;
    for scale in [1.0_f32, 1.25, 1.5, 1.75, 2.0] {
        let root = tempfile::tempdir().unwrap();
        let mut h = map_view(root.path(), vec2(1366., 768.), scale);
        let mut phys = 1000.0_f32;
        while phys <= 2800.0 {
            h.set_size(vec2(phys, 800.0) / scale);
            for combo in 0..6 {
                {
                    let s = h.state_mut();
                    s.session.elevation = Elevation::from_level(0);
                    s.canvas.selecting.range = None;
                    s.session.brush_shape = BrushShape::Freehand;
                    s.session.brush_size = BrushSize::One;
                    s.session.set_smooth_paint_default(false);
                    match combo {
                        0 => {}
                        1 => {
                            s.session.brush_shape = BrushShape::Rectangle;
                            s.canvas.selecting.range = Some((wide, top));
                        }
                        2 => {
                            s.session.elevation = wide;
                            s.session.brush_size = BrushSize::Three;
                            s.session.brush_shape = BrushShape::Line;
                        }
                        3 => {
                            s.canvas.selecting.range =
                                Some((Elevation::from_level(0), Elevation::from_level(1)));
                            s.session.set_smooth_paint_default(true);
                        }
                        4 => {
                            s.session.elevation = Elevation::from_tenths(5).unwrap();
                        }
                        _ => {
                            s.session.elevation = top;
                            s.canvas.selecting.range = Some((wide, top));
                        }
                    }
                }
                h.ctx.set_theme(if combo == 4 { egui::Theme::Light } else { egui::Theme::Dark });
                let mut tops = Vec::new();
                let mut res = Vec::new();
                for (tool, _, name, _) in BRUSHES.iter() {
                    h.state_mut().session.tool = *tool;
                    h.run();
                    tops.push((name.to_string(), h.state().canvas.drawn.unwrap().0.top()));
                    res.push(h.state().options_bar.reserved);
                }
                h.state_mut().canvas.inspection.picking = true;
                h.run();
                tops.push(("Inspect".into(), h.state().canvas.drawn.unwrap().0.top()));
                let ri = h.state().options_bar.reserved;
                h.state_mut().canvas.inspection.picking = false;
                h.state_mut().canvas.selecting.start_pasting();
                h.run();
                assert!(h.state().canvas.selecting.pasting());
                tops.push(("Paste".into(), h.state().canvas.drawn.unwrap().0.top()));
                let rp = h.state().options_bar.reserved;
                h.state_mut().canvas.selecting.stop_pasting();
                h.run();
                let mapw = h.state().canvas.drawn.unwrap().0.width();
                groups += 1;
                let first = tops[0].1;
                let bad: Vec<_> = tops.iter().filter(|(_, t)| (t - first).abs() > 0.01).collect();
                if !bad.is_empty() {
                    fails.push(format!("phys {phys} @{scale} combo {combo} mapw {mapw:.1}: {tops:?}"));
                }
                let rb = res.iter().copied().fold(f32::INFINITY, f32::min);
                if ri.min(rp) + 0.5 < rb {
                    nonbrush.push(format!(
                        "phys {phys} @{scale} combo {combo} mapw {mapw:.1}: brushes' least reserved {rb:.2}, inspect {ri:.2}, paste {rp:.2}, top {first:.2}"
                    ));
                }
                let least = rb.min(ri).min(rp);
                max_extra = max_extra.max(least);
                if least > 0.01 {
                    extra.push(format!("phys {phys} @{scale} combo {combo}: least {least:.3}"));
                }
            }
            phys += 23.0;
        }
    }
    eprintln!("R1B groups={groups} fails={} nonbrush_taller={} extra={} max_extra={max_extra}", fails.len(), nonbrush.len(), extra.len());
    for f in &fails { eprintln!("R1B FAIL {f}"); }
    for f in &nonbrush { eprintln!("R1B NONBRUSH {f}"); }
    for f in extra.iter().take(40) { eprintln!("R1B EXTRA {f}"); }
}

/// REVIEW PROBE R1b: common windows, fresh per size, tops for every brush, Inspect and paste.
#[test]
fn review_r1b_common_sizes() {
    for (w, hgt, scale) in [
        (1280., 720., 1.), (1280., 800., 1.), (1366., 768., 1.), (1440., 900., 1.),
        (1536., 864., 1.), (1600., 900., 1.), (1680., 1050., 1.), (1920., 1080., 1.),
        (1850., 1080., 1.25), (1820., 1080., 1.25),
        (1920., 1080., 1.25), (1920., 1080., 1.5), (1366., 768., 1.5), (1920., 1200., 1.5),
        (2560., 1440., 1.5), (2560., 1600., 2.), (2880., 1800., 2.), (3840., 2160., 2.),
        (2560., 1440., 1.),
    ] {
        let root = tempfile::tempdir().unwrap();
        let mut h = map_view(root.path(), vec2(w, hgt), scale);
        for range in [false, true] {
            h.state_mut().canvas.selecting.range =
                range.then_some((Elevation::from_level(0), Elevation::from_level(1)));
            let mut tops = Vec::new();
            for (tool, _, name, _) in BRUSHES.iter() {
                h.state_mut().session.tool = *tool;
                h.run();
                tops.push(format!("{}={:.2}/{:.1}", &name[..2], h.state().canvas.drawn.unwrap().0.top(), h.state().options_bar.reserved));
            }
            h.state_mut().canvas.inspection.picking = true;
            h.run();
            tops.push(format!("IN={:.2}/{:.1}", h.state().canvas.drawn.unwrap().0.top(), h.state().options_bar.reserved));
            h.state_mut().canvas.inspection.picking = false;
            h.state_mut().canvas.selecting.start_pasting();
            h.run();
            tops.push(format!("PA={:.2}/{:.1}", h.state().canvas.drawn.unwrap().0.top(), h.state().options_bar.reserved));
            h.state_mut().canvas.selecting.stop_pasting();
            h.run();
            eprintln!("R1B2 {w}x{hgt}@{scale} range={range} {}", tops.join(" "));
        }
    }
}
