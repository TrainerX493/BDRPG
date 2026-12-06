//! Compatibility model for endpoint-joined passage files.
use crate::spatial;

const STEP_LIMIT: i32 = 1;
// One tile is 1024 map units. Shared ends use exact integer coordinates.
pub(super) const DIRECTIONS: [(i32, i32); 16] = [
    (1024, 0),
    (946, -392),
    (724, -724),
    (392, -946),
    (0, -1024),
    (-392, -946),
    (-724, -724),
    (-946, -392),
    (-1024, 0),
    (-946, 392),
    (-724, 724),
    (-392, 946),
    (0, 1024),
    (392, 946),
    (724, 724),
    (946, 392),
];

#[derive(Clone, Copy)]
struct Piece {
    start: (i32, i32),
    heading: usize,
    length: i32,
    level: i32,
    closed: [bool; 2],
}

impl Piece {
    fn end(&self, side: usize) -> (i32, i32) {
        let (dx, dy) = DIRECTIONS[self.heading];
        let n = side as i32 * self.length;
        (self.start.0 + dx * n, self.start.1 + dy * n)
    }

    fn outward(&self, side: usize) -> spatial::Heading {
        let heading =
            spatial::Heading::from_workshop(self.heading as u8).expect("validated piece heading");
        if side == 0 {
            heading.opposite()
        } else {
            heading
        }
    }
}

type End = (usize, usize);

#[derive(Debug, PartialEq)]
pub(super) enum Join {
    Empty,
    Wall,
    High,
    Ambiguous,
    Connected(End),
}

fn candidate(pieces: &[Piece], (id, side): End) -> Join {
    let a = pieces[id];
    if a.closed[side] {
        return Join::Wall;
    }
    let point = a.end(side);
    let outward = a.outward(side);
    let mut open = None;
    let mut blocked = Join::Empty;
    for (other, b) in pieces.iter().enumerate().filter(|(other, _)| *other != id) {
        for entry in 0..2 {
            if b.end(entry) != point || outward == b.outward(entry) {
                continue;
            }
            if a.level.abs_diff(b.level) > STEP_LIMIT as u32 {
                if blocked == Join::Empty {
                    blocked = Join::High;
                }
            } else if b.closed[entry] {
                blocked = Join::Wall;
            } else if open.replace((other, entry)).is_some() {
                return Join::Ambiguous;
            }
        }
    }
    open.map_or(blocked, Join::Connected)
}

fn join(pieces: &[Piece], end: End) -> Join {
    let result = candidate(pieces, end);
    if let Join::Connected(other) = result {
        if candidate(pieces, other) != Join::Connected(end) {
            return Join::Ambiguous;
        }
    }
    result
}

pub(super) struct World {
    pieces: Vec<Piece>,
    current: usize,
    cell: i32,
    direction: i32,
}

impl Default for World {
    fn default() -> Self {
        Self {
            pieces: Vec::new(),
            current: 0,
            cell: 0,
            direction: 1,
        }
    }
}

impl World {
    pub(super) fn append(
        &mut self,
        x: i32,
        y: i32,
        heading: u32,
        length: i32,
        level: i32,
        walls: u32,
    ) -> bool {
        if self.pieces.len() >= 128
            || x.unsigned_abs() > 1_000_000
            || y.unsigned_abs() > 1_000_000
            || heading >= 16
            || !(1..=24).contains(&length)
            || level.unsigned_abs() > 16
            || walls > 3
        {
            return false;
        }
        self.pieces.push(Piece {
            start: (x, y),
            heading: heading as usize,
            length,
            level,
            closed: [walls & 1 != 0, walls & 2 != 0],
        });
        true
    }

    pub(super) fn connection(&self, id: usize, side: usize) -> Join {
        if id >= self.pieces.len() || side > 1 {
            return Join::Empty;
        }
        join(&self.pieces, (id, side))
    }

    pub(super) fn position(&self) -> (usize, i32, i32) {
        (self.current, self.cell, self.direction)
    }

    pub(super) fn advance(&mut self, input: i32) -> bool {
        if !matches!(input, -1 | 1) || self.pieces.is_empty() {
            return false;
        }
        let direction = self.direction * input;
        let next = self.cell + direction;
        if (0..self.pieces[self.current].length).contains(&next) {
            self.cell = next;
            return true;
        }
        let side = usize::from(direction > 0);
        if let Join::Connected((other, entry)) = join(&self.pieces, (self.current, side)) {
            self.current = other;
            self.cell = if entry == 0 {
                0
            } else {
                self.pieces[other].length - 1
            };
            self.direction = if entry == 0 { input } else { -input };
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passage(level: i32, reverse: bool) -> World {
        let room = Piece {
            start: (0, 0),
            heading: 0,
            length: 1,
            level: 0,
            closed: [false; 2],
        };
        let mut arm = Piece {
            start: room.end(1),
            heading: 1,
            level,
            ..room
        };
        if reverse {
            arm.start = arm.end(1);
            arm.heading = 9;
        }
        World {
            pieces: vec![room, arm],
            direction: 1,
            ..World::default()
        }
    }

    #[test]
    fn follows_angled_join_from_either_end_and_retraces_steps() {
        for difference in [-1, 0, 1] {
            for reverse in [false, true] {
                let mut w = passage(difference, reverse);
                assert!(w.advance(1));
                assert_eq!(w.current, 1);
                assert!(!w.advance(1));
                assert!(w.advance(-1));
                assert_eq!((w.current, w.direction), (0, 1));
            }
        }
    }

    #[test]
    fn tall_gaps_walls_and_ambiguous_joins_block_movement() {
        let mut w = passage(2, false);
        assert!(!w.advance(1));
        w.pieces[1].level = 0;
        w.pieces[1].closed[0] = true;
        assert!(!w.advance(1));
        w.pieces[1].closed[0] = false;
        w.pieces.push(Piece {
            heading: 2,
            ..w.pieces[1]
        });
        assert_eq!(join(&w.pieces, (0, 1)), Join::Ambiguous);
        assert_eq!(join(&w.pieces, (1, 0)), Join::Ambiguous);
    }
}
