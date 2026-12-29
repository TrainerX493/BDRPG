use bdrpg::spatial::Elevation;
use editor_model::EDITABLE_ELEVATIONS;
use std::ops::RangeInclusive;

pub(super) const TICKS_PER_UNIT: i32 = 100;

/// Map View bands use the displayed whole-number scale, with the lower
/// half-unit boundary excluded and the upper included. Work on exact ticks;
/// Euclidean division gives the same rule at negative heights and offset
/// heights that do not fit a stored Elevation.
pub(super) fn band_at_ticks(ticks: i64) -> i64 {
    let unit = i64::from(TICKS_PER_UNIT);
    ticks.div_euclid(unit) + i64::from(ticks.rem_euclid(unit) > unit / 2)
}

pub(super) fn view_band(level: Elevation) -> i16 {
    // The stored elevation extrema are only ±3277 displayed bands.
    band_at_ticks(i64::from(level.tenths())) as i16
}

pub(super) fn editable_bands() -> RangeInclusive<i16> {
    view_band(Elevation::from_level(*EDITABLE_ELEVATIONS.start()))
        ..=view_band(Elevation::from_level(*EDITABLE_ELEVATIONS.end()))
}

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
