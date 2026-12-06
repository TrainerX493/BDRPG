//! Select a heading after the map has identified which routes are available.
use crate::spatial::Heading;

/// Prefer the requested heading, otherwise take the only exit inside the allowed turn.
/// Wall checks, route eligibility and conversion from a heading to a link belong to the caller.
pub fn continuation(
    requested: Heading,
    available: impl IntoIterator<Item = Heading>,
    max_turn_ticks: u8,
) -> Option<Heading> {
    let mut candidate = None;
    let mut ambiguous = false;
    for exit in available {
        if exit == requested {
            return Some(exit);
        }
        let delta = exit.index().abs_diff(requested.index());
        if delta.min(32 - delta) <= max_turn_ticks {
            if candidate.is_some_and(|previous| previous != exit) {
                ambiguous = true;
            }
            candidate = Some(exit);
        }
    }
    if ambiguous {
        None
    } else {
        candidate
    }
}
