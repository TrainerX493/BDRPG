use crate::stroke::paint;
use bdrpg::dungeon::{BoundaryKind, Dungeon, Edit};
use bdrpg::project::MapEditError;
use bdrpg::spatial::{Cell, Side};
use std::collections::{BTreeMap, HashSet};
use std::fmt;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FillMode {
    #[default]
    Contiguous,
    BoundaryAware,
    AllMatching,
}

#[derive(Debug)]
pub enum FillError {
    Unenclosed,
    TooLarge,
    Elevation,
    Edit(MapEditError),
}

impl fmt::Display for FillError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unenclosed => {
                f.write_str("empty cells need a closed ring of floors at this elevation")
            }
            Self::TooLarge => f.write_str("this fill would add more than 1,000,000 floors"),
            Self::Elevation => f.write_str("editing is limited to elevations −12 through 12"),
            Self::Edit(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for FillError {}

pub(crate) fn edits(map: &Dungeon, seed: Cell, mode: FillMode) -> Result<Vec<Edit>, FillError> {
    if let Some(node) = map.at(seed) {
        if mode == FillMode::AllMatching {
            return Ok(map
                .floors()
                .iter()
                .filter(|(_, cell)| cell.level == seed.level)
                .map(|(&id, _)| Edit::Erase(id))
                .collect());
        }
        let mut visited = HashSet::from([(seed.x, seed.z)]);
        let mut pending = vec![(seed, node)];
        let mut edits = Vec::new();
        while let Some((cell, id)) = pending.pop() {
            edits.push(Edit::Erase(id));
            for side in Side::ALL {
                let Some(next) = cell.neighbor(side) else {
                    continue;
                };
                if visited.contains(&(next.x, next.z))
                    || (mode == FillMode::BoundaryAware
                        && map
                            .boundaries()
                            .get(&cell.edge(side))
                            .is_some_and(|boundary| {
                                matches!(boundary.kind, BoundaryKind::Wall | BoundaryKind::Door)
                            }))
                {
                    continue;
                }
                if let Some(id) = map.at(next) {
                    visited.insert((next.x, next.z));
                    pending.push((next, id));
                }
            }
        }
        return Ok(edits);
    }

    empty_edits(map, seed, mode == FillMode::AllMatching)
}

#[derive(Clone, Copy)]
struct Gap {
    left: i32,
    right: i32,
}

struct Row {
    left_floor: i32,
    right_floor: i32,
    gaps: Vec<Gap>,
}

impl Row {
    fn new(mut floors: Vec<i32>) -> Self {
        floors.sort_unstable();
        Self {
            left_floor: floors[0],
            right_floor: floors[floors.len() - 1],
            gaps: floors
                .windows(2)
                .filter_map(|pair| {
                    let left = pair[0] + 1;
                    let right = pair[1] - 1;
                    (left <= right).then_some(Gap { left, right })
                })
                .collect(),
        }
    }
}

type GapId = (i32, usize);

fn empty_edits(map: &Dungeon, seed: Cell, all: bool) -> Result<Vec<Edit>, FillError> {
    let level = seed.level;
    let mut floors = BTreeMap::<_, Vec<_>>::new();
    for cell in map.floors().values().filter(|cell| cell.level == level) {
        floors.entry(cell.z).or_default().push(cell.x);
    }
    let rows: BTreeMap<_, _> = floors
        .into_iter()
        .map(|(z, floors)| (z, Row::new(floors)))
        .collect();

    let row = rows.get(&seed.z).ok_or(FillError::Unenclosed)?;
    let index = row.gaps.partition_point(|gap| gap.right < seed.x);
    let seed = row
        .gaps
        .get(index)
        .filter(|gap| gap.left <= seed.x)
        .map(|_| (seed.z, index))
        .ok_or(FillError::Unenclosed)?;
    let mut visited = HashSet::new();
    let mut gaps = Vec::new();
    if !collect_enclosed(&rows, seed, &mut visited, &mut gaps) {
        return Err(FillError::Unenclosed);
    }
    if all {
        for (&z, row) in &rows {
            for index in 0..row.gaps.len() {
                let id = (z, index);
                if !visited.contains(&id) {
                    collect_enclosed(&rows, id, &mut visited, &mut gaps);
                }
            }
        }
    }

    let count = gaps
        .iter()
        .map(|&(z, index)| {
            let gap = rows[&z].gaps[index];
            i64::from(gap.right) - i64::from(gap.left) + 1
        })
        .fold(0_i64, i64::saturating_add);
    if count > 1_000_000 {
        return Err(FillError::TooLarge);
    }
    let mut edits = Vec::with_capacity(count as usize);
    let mut next = map.next_node_id().map(|id| id.0);
    for (z, index) in gaps {
        let gap = rows[&z].gaps[index];
        for x in gap.left..=gap.right {
            edits.push(
                paint(&mut next, Cell { x, z, level })
                    .map_err(|e| FillError::Edit(MapEditError::Edit(e)))?,
            );
        }
    }
    Ok(edits)
}

fn collect_enclosed(
    rows: &BTreeMap<i32, Row>,
    seed: GapId,
    visited: &mut HashSet<GapId>,
    enclosed: &mut Vec<GapId>,
) -> bool {
    let start = enclosed.len();
    let mut leaks = false;
    let mut pending = vec![seed];
    visited.insert(seed);
    while let Some((z, index)) = pending.pop() {
        enclosed.push((z, index));
        let gap = rows[&z].gaps[index];
        for neighbor in [z.checked_sub(1), z.checked_add(1)] {
            let Some((z, row)) = neighbor.and_then(|z| rows.get(&z).map(|row| (z, row))) else {
                leaks = true;
                continue;
            };
            // A gap that reaches beyond either end of the neighboring row connects to the outside.
            leaks |= gap.left < row.left_floor || gap.right > row.right_floor;
            let first = row.gaps.partition_point(|other| other.right < gap.left);
            for (index, _) in (first..)
                .zip(&row.gaps[first..])
                .take_while(|(_, other)| other.left <= gap.right)
            {
                if visited.insert((z, index)) {
                    pending.push((z, index));
                }
            }
        }
    }
    if leaks {
        enclosed.truncate(start);
    }
    !leaks
}
