from review import *
specimen('exact',{
    'workspace/elevation.rs':[('if let Some(level) = parse(&draft.text) {\n            *height = level;', 'if let Some(level) = parse(&draft.text) {\n            *height = Elevation::from_level(level.rounded_level());')],
    'compare.rs':[('Self::Fixed(fixed) => view_band(level) == fixed','Self::Fixed(fixed) => band_at_ticks(i64::from(level.tenths()) + 50) == i64::from(fixed)')],
    'canvas.rs':[('filter(|b| view_band(b.edge.level()) == band)','filter(|b| b.edge.level().rounded_level() == level.rounded_level())')]
},['::whole_band_switching','::fill_previews','::view_band_walls','::strata_lines_up','::paint_elevation_blur_preserves','::first_stack_pick','::pending_band_colors'])
specimen('dismiss',{
    'workspace/compare.rs':[('if edited {\n                        next.band = Band::Fixed(value);','if edited && !ui.input(|i| i.pointer.any_pressed()) {\n                        next.band = Band::Fixed(value);')],
    'compare.rs':[('format!("landing in band {active_band}")','format!("landing in band {}", plain(i32::from(active_band) * 10))')],
    'canvas.rs':[('if view_band(first.level) == band {','if first.level.rounded_level() == level.rounded_level() {')]
},['::comparison_number_keys','::view_band_frames','::view_band_extreme','::view_band_zero'])
