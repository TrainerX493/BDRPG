//! Stable exports for the offline workshop. The passage world is local to its calling thread.
use crate::movement;
use crate::passage::{Join, World, DIRECTIONS};
use crate::spatial::Heading;
use std::cell::RefCell;

thread_local! { static WORLD: RefCell<World> = RefCell::new(World::default()); }

#[no_mangle]
pub extern "C" fn clear() {
    WORLD.with(|w| *w.borrow_mut() = World::default());
}

#[no_mangle]
pub extern "C" fn add(x: i32, y: i32, heading: u32, length: i32, level: i32, walls: u32) -> bool {
    WORLD.with(|w| w.borrow_mut().append(x, y, heading, length, level, walls))
}

#[no_mangle]
pub extern "C" fn vector(heading: usize, axis: usize) -> i32 {
    let (x, y) = DIRECTIONS[heading % DIRECTIONS.len()];
    if axis == 0 {
        x
    } else {
        y
    }
}

#[no_mangle]
pub extern "C" fn connection(id: usize, side: usize) -> i32 {
    WORLD.with(|w| match w.borrow().connection(id, side) {
        Join::Connected((other, _)) => other as i32,
        Join::Empty => -1,
        Join::Wall => -2,
        Join::High => -3,
        Join::Ambiguous => -4,
    })
}

#[no_mangle]
pub extern "C" fn walk(input: i32) -> bool {
    WORLD.with(|w| w.borrow_mut().advance(input))
}

#[no_mangle]
pub extern "C" fn position(field: usize) -> i32 {
    let (id, cell, direction) = WORLD.with(|w| w.borrow().position());
    match field {
        0 => id as i32,
        1 => cell,
        _ => direction,
    }
}

/// Painted-map headings are 16 counterclockwise indices from east. Only the low 16
/// bits of the mask correspond to exits. A shallow bend spans at most 45 degrees.
#[no_mangle]
pub extern "C" fn painted_continuation(wanted: u32, exits: u32) -> i32 {
    let Some(requested) = u8::try_from(wanted).ok().and_then(Heading::from_workshop) else {
        return -1;
    };
    let available = (0..16)
        .filter(|index| exits & (1 << index) != 0)
        .filter_map(Heading::from_workshop);
    match movement::continuation(requested, available, 4) {
        Some(heading) => ((8 - i32::from(heading.index())).rem_euclid(32)) / 2,
        None => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::painted_continuation;

    /// The signed heading model's answers (#55, #97): verification/production-97/headings.bend.
    const ANSWERS: &str = include_str!("../verification/production-97/headings.txt");

    /// Every question that the Workshop can ask, so this is complete and not a sample.
    #[test]
    fn every_painted_continuation_matches_the_heading_model() {
        let mut checked = 0;
        for (wanted, line) in (0..).zip(ANSWERS.lines()) {
            let mut words = line.split(' ');
            assert_eq!(words.next(), Some(wanted.to_string().as_str()));
            // The model needs only the exits up to two places away, for all 65,536 sets.
            assert_eq!(words.next_back(), Some("65536"));
            let near: Vec<i32> = words
                .map(|w| if w == "-" { -1 } else { w.parse().unwrap() })
                .collect();
            assert_eq!(near.len(), 32);
            for exits in 0..1 << 16 {
                let bit = |place: u32| (exits >> ((wanted + 14 + place) % 16) & 1) << place;
                let five: u32 = (0..5).map(bit).sum();
                assert_eq!(
                    painted_continuation(wanted, exits),
                    near[five as usize],
                    "{wanted} with exits {exits:#018b}"
                );
                checked += 1;
            }
        }
        assert_eq!(checked, 16 << 16);
        // Not a heading, and bits that aren't an exit.
        for wanted in (16..=1024).chain([u32::MAX - 15, u32::MAX]) {
            assert_eq!(painted_continuation(wanted, 0xffff), -1);
        }
        assert_eq!(painted_continuation(0, 0xffff_0000), -1);
        assert_eq!(painted_continuation(3, 0xffff_0004), 2);
    }
}
