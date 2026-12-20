use bdrpg::spatial::Elevation;
use editor_model::EDITABLE_ELEVATIONS;
use std::ops::RangeInclusive;

pub(super) const TICKS_PER_UNIT: i32 = 100;

pub(super) fn display_elevation(level: Elevation) -> f64 {
    f64::from(level.tenths()) / f64::from(TICKS_PER_UNIT)
}

pub(super) fn editable_display_range() -> RangeInclusive<f64> {
    display_elevation(Elevation::from_level(*EDITABLE_ELEVATIONS.start()))
        ..=display_elevation(Elevation::from_level(*EDITABLE_ELEVATIONS.end()))
}
