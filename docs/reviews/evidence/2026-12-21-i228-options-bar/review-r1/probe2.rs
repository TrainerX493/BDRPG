
/// REVIEW PROBE 2 (not part of the PR): fresh window per common size; print brush and Inspect tops.
#[test]
fn review_probe_common_sizes() {
    for (w, hgt, scale) in [
        (1280., 720., 1.), (1280., 800., 1.), (1366., 768., 1.), (1440., 900., 1.),
        (1536., 864., 1.), (1600., 900., 1.), (1680., 1050., 1.), (1920., 1080., 1.),
        (1920., 1080., 1.25), (1920., 1080., 1.5), (1366., 768., 1.5), (1920., 1200., 1.5),
        (2560., 1440., 1.5), (2560., 1600., 2.), (2880., 1800., 2.), (3840., 2160., 2.),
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
                tops.push(format!("{}={}", &name[..2], h.state().canvas.drawn.unwrap().0.top()));
            }
            h.state_mut().canvas.inspection.picking = true;
            h.run();
            tops.push(format!("INSPECT={}", h.state().canvas.drawn.unwrap().0.top()));
            h.state_mut().canvas.inspection.picking = false;
            h.run();
            let mapw = h.state().canvas.drawn.unwrap().0.width();
            eprintln!("PROBE2 {w}x{hgt}@{scale} range={range} mapw={mapw:.1} {}", tops.join(" "));
        }
    }
}
