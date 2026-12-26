//! Probe for #97's rounding at the edges of Tile Spaces. Copy it into `tests/` of a disposable
//! copy at each revision. It isn't part of the suite. See README.md beside it.
#![cfg(not(target_family = "wasm"))]

#[path = "common/bend_scene.rs"]
mod bend_scene;

use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{Block, CompiledMap};
use bdrpg::spatial::{Cell, Elevation, Side};
use bend_scene::Random;
use std::fmt::Write;

const POWERS: [u16; 6] = [2, 4, 8, 64, 1024, 32_768];
const OTHERS: [u16; 8] = [6, 22, 30, 38, 66, 480, 1002, 4560];

/// Up to 14 floors with steps, ramps, roofs, walls and doors on a 4 × 3 board.
fn random_map(r: &mut Random, numbers: &[u16]) -> (u16, Dungeon) {
    let cell_mm = r.pick(&[2000, 2000, 1999, 1990, 2880, 401, 3000, 100_000]);
    let body_width_mm = r
        .pick(&[500, 1, cell_mm / 3, cell_mm - 1, 1592])
        .clamp(1, cell_mm - 1);
    let wall_thickness_mm = r.pick(&[200, 1, cell_mm / 2, cell_mm * 4 / 5, cell_mm]);
    let elevation_mm = r.pick(&[250, 250, 100, 251]);
    let dims = Dimensions {
        cell_mm,
        wall_thickness_mm,
        wall_height_mm: r.pick(&[3000, 1000, 750]),
        elevation_mm,
        door_width_mm: r.pick(&[1200, body_width_mm]).clamp(1, cell_mm - 1),
        door_height_mm: 700,
        body_width_mm,
        ..Dimensions::default()
    };
    // Near enough for the search with doubles: distance times subdivisions below 2^50.
    let s = r.pick(numbers);
    let far = (1_i64 << 50) / i64::from(cell_mm) / i64::from(s) - 8;
    let corner = [0; 2].map(|_| {
        let at = r.pick(&[0, 0, -2, -7, 1000, i32::MIN, i32::MAX - 4]);
        i64::from(at).clamp(-far, far) as i32
    });
    let mut edits = vec![
        Edit::SetDimensions(dims),
        Edit::SetExteriorWalls(r.below(3) == 0),
        Edit::Layout(LayoutEdit::SetSubdivisions(s)),
    ];
    let mut id = 0;
    let mut levels = [[0; 3]; 4];
    for x in 0..4_i32 {
        for z in 0..3_i32 {
            if r.below(6) == 0 {
                continue;
            }
            // Mostly rising to the east, so that ramps form runs.
            let level = 30 * x * r.pick(&[1, 1, 0]) + r.pick(&[0, 0, 0, 10, 40]);
            levels[x as usize][z as usize] = level;
            let mut paint = |level| {
                id += 1;
                let [x, z] = [corner[0] + x, corner[1] + z];
                let level = Elevation::from_tenths(level).unwrap();
                edits.push(Edit::Paint(NodeId(id), Cell { x, z, level }));
            };
            paint(level);
            if r.below(5) == 0 {
                paint(level + r.pick(&[71, 72, 80, 120]));
            }
        }
    }
    let floors = id;
    let mut wall = 0;
    for floor in 1..=floors {
        if r.below(2) == 0 {
            edits.push(Edit::SetSmoothUphill(NodeId(floor), true));
        }
        for side in Side::ALL {
            if r.below(6) == 0 {
                wall += 1;
                let kind = r.pick(&[BoundaryKind::Wall, BoundaryKind::Wall, BoundaryKind::Door]);
                let id = BoundaryId(wall);
                edits.push(Edit::SetBoundary(
                    NodeId(floor),
                    side,
                    Boundary { id, kind },
                ));
            }
        }
    }
    let n = i64::from(s);
    for surface in 1..=r.below(4) {
        // Half of the corners are on an edge of a Tile Space.
        let from = [0, 1].map(|axis| {
            let inside = if r.below(2) == 0 {
                0
            } else {
                r.below(n as u64) as i64
            };
            (i64::from(corner[axis]) + r.below(3) as i64) * n + inside
        });
        let to = from.map(|v| {
            v + if r.below(2) == 0 {
                n
            } else {
                1 + r.below(n as u64) as i64
            }
        });
        let base = levels[r.below(4) as usize][r.below(3) as usize];
        let level = Elevation::from_tenths(base + r.pick(&[10, 40, 71, 72, 90])).unwrap();
        let surface_id = SurfaceId(surface);
        let surface = Surface {
            min: from,
            max: to,
            level,
        };
        edits.push(Edit::Layout(LayoutEdit::AddSurface(surface_id, surface)));
    }
    // Two faces can share an edge: keep what fits.
    let mut map = Dungeon::default();
    for edit in edits {
        if let Ok(next) = map.edited(std::slice::from_ref(&edit)) {
            map = next;
        }
    }
    (s, map)
}

/// A fingerprint, 64 bits, of the bits of every position that a caller can read. The slabs of
/// floors and Custom Surfaces, as the search has them, are not among those.
fn positions(map: &CompiledMap) -> u64 {
    let mut all = Vec::<[f64; 3]>::new();
    let mut blocks = |list: &[Block]| all.extend(list.iter().flat_map(|b| [b.min, b.max]));
    blocks(map.step_risers());
    blocks(
        &map.boundaries()
            .iter()
            .flat_map(|b| b.blocks.clone())
            .collect::<Vec<_>>(),
    );
    blocks(&map.generated_walls().values().copied().collect::<Vec<_>>());
    blocks(&map.ramps().values().map(|r| r.bounds).collect::<Vec<_>>());
    blocks(
        &map.smooth_runs()
            .iter()
            .map(|r| r.bounds)
            .collect::<Vec<_>>(),
    );
    for &id in map.floors().keys() {
        blocks(map.graded_floor_flats(id).unwrap_or(&[]));
    }
    all.extend(
        map.floors()
            .keys()
            .filter_map(|&id| map.standing_center(id)),
    );
    for &id in map.links().keys() {
        all.extend(map.walk_route(id).iter().flat_map(|r| r.points().to_vec()));
    }
    all.into_iter()
        .flatten()
        .fold(0xcbf2_9ce4_8422_2325, |hash, v| {
            (hash ^ v.to_bits())
                .wrapping_mul(0x0000_0100_0000_01b3)
                .rotate_left(23)
        })
}

/// One line for each map: its subdivisions, how many ramps, the fingerprint of its positions,
/// what blocks a floor, and the answer to each walk.
#[test]
fn write_compiled_maps() {
    for (name, numbers) in [("powers", &POWERS[..]), ("others", &OTHERS[..])] {
        let mut random = Random(97);
        let mut out = String::new();
        for _ in 0..20_000 {
            let (s, dungeon) = random_map(&mut random, numbers);
            let map = dungeon.compile();
            write!(out, "{s}|{}|{:016x}|", map.ramps().len(), positions(&map)).unwrap();
            for (id, cause) in map.obstructed_floors() {
                write!(out, "{}={cause:?};", id.0).unwrap();
            }
            out.push('|');
            for (id, verdict) in map.traversals() {
                write!(out, "{id:?}={verdict:?};").unwrap();
            }
            out.push('\n');
        }
        std::fs::write(format!("{}/{name}.txt", env!("CARGO_TARGET_TMPDIR")), out).unwrap();
    }
}

/// The old and the new way to work out a position, for every width of a Tile Space.
#[test]
fn powers_of_two_keep_every_position() {
    let mut compared = 0_u64;
    for s in (1..16).map(|n| 1_i64 << n) {
        for cell in 1..=100_000_i64 {
            let scale = cell as f64 / s as f64;
            for n in [
                i64::from(i32::MIN),
                -1_000_003,
                -7,
                -1,
                0,
                1,
                2,
                5,
                999,
                i64::from(i32::MAX),
            ] {
                // An edge of a Tile Space, then corners inside it.
                for corner in [0, 1, s / 2, s - 1] {
                    let index = n * s + corner;
                    let twice = i128::from(index) * i128::from(2 * cell);
                    let rounded = index as f64 * scale;
                    let on_half_mm = twice % i128::from(s) == 0;
                    let half_mm = (twice / i128::from(s)) as f64 / 2.0;
                    let old = if corner != 0 && on_half_mm {
                        half_mm
                    } else {
                        rounded
                    };
                    let new = if on_half_mm { half_mm } else { rounded };
                    assert_eq!(old.to_bits(), new.to_bits(), "{s} {cell} {index}");
                    compared += 1;
                }
                let edge = n as f64 * cell as f64;
                assert_eq!(
                    ((n * s) as f64 * scale).to_bits(),
                    edge.to_bits(),
                    "{s} {cell} {n}"
                );
            }
        }
    }
    println!("{compared} positions compared");
}
