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

/// Move to a whole tenth in the requested direction (also from a fine height).
/// The caller applies its own editable range and storage rules.
pub(super) fn step_tenths(hundredths: i64, delta: i32) -> i64 {
    let whole = hundredths.div_euclid(10);
    let tenth = match delta {
        1 => whole + 1,
        -1 if hundredths.rem_euclid(10) == 0 => whole - 1,
        -1 => whole,
        _ => return hundredths,
    };
    tenth * 10
}
