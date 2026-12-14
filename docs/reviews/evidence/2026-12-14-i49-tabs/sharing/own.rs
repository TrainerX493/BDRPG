// Append to examples/history_cost.rs above its main. Build with own.sh.
use bdrpg::{
    chunked::{Bucketed, Chunked},
    project::{MapId, Project},
};
use std::{collections::BTreeMap, ops::Bound::*};

fn ids<K: Bucketed + Copy + std::fmt::Debug>(as_key: impl Fn(u64) -> K) {
    let mut b = BTreeMap::new();
    let mut c = Chunked::default();
    for base in [0, 1 << 63, u64::MAX - 255] {
        for i in 0..256 {
            let id = base + (i * 73) % 256;
            let key = as_key(id);
            assert_eq!(b.insert(key, id), c.insert(key, id));
        }
    }
    let saved = c.clone();
    let keys: Vec<_> = b.keys().copied().collect();
    let mut n = 0;
    for i in 0..keys.len() - 1 {
        let (l, h) = (keys[i], keys[(i + 1 + (i % 49)).min(keys.len() - 1)]);
        assert!(l.bucket() <= h.bucket());
        for a in [Included(l), Excluded(l)] {
            for z in [Included(h), Excluded(h)] {
                assert!(b.range((a, z)).eq(c.range((a, z))));
                n += 1;
            }
        }
    }
    for i in (0..768).step_by(2) {
        assert_eq!(b.remove(&keys[i]), c.remove(&keys[i]));
    }
    assert!(b.iter().rev().eq(c.iter().rev()));
    assert_eq!(saved.len(), 768);
    println!(
        "extremes={} ranges={n} immutable_snapshot=true",
        std::any::type_name::<K>()
    );
}

fn data(dense: bool, column: bool) -> Dungeon {
    let mut r = initial_map(128, dense).records();
    if column {
        for (_, c) in &mut r.floors {
            std::mem::swap(&mut c.x, &mut c.z);
        }
        for b in &mut r.boundaries {
            b.side = match b.side {
                Side::North => Side::West,
                Side::South => Side::East,
                Side::East => Side::South,
                Side::West => Side::North,
            };
        }
    }
    Dungeon::from_records(&r).unwrap()
}

// Pin the current buckets before dropping the ProjectMap. The clone's indexes cancel out.
fn release(p: &mut Project, id: MapId) -> usize {
    let m = p.remove_map(id).unwrap();
    let before = live();
    let pin = m.dungeon().clone();
    drop(m);
    let cost = before - live();
    drop(pin);
    cost
}

fn check(name: &str, column: bool, n: u64, fixed: usize) {
    let before = live();
    let mut p = Project::default();
    let dense = name != "sparse";
    for _ in 0..n {
        p.add_map("A".into(), data(dense, column)).unwrap();
    }
    let init = live();
    let pin = p.maps()[&MapId(1)].dungeon().clone();
    let index = live() - init;
    drop(pin);
    for i in 1..=n {
        let id = MapId(i);
        for j in 0..50 {
            let m = p.maps()[&id].dungeon();
            let mut fresh = m.next_node_id().unwrap().0;
            let mut edits = Vec::new();
            let mut floor = |x, z| {
                let c = Cell::new(x, z, 0);
                edits.push(match m.at(c) {
                    Some(k) => Edit::Erase(k),
                    None => {
                        fresh += 1;
                        Edit::Paint(NodeId(fresh - 1), c)
                    }
                });
            };
            match name {
                "row" => {
                    for x in 0..128 {
                        floor(x, 10 + 2 * j);
                    }
                }
                "two" => {
                    for x in 16..112 {
                        for z in 1 + 2 * j..3 + 2 * j {
                            floor(x, z);
                        }
                    }
                }
                "repaint" => {
                    for x in 0..128 {
                        for z in 63..65 {
                            floor(x, z);
                        }
                    }
                }
                "sparse" | "clear" => {
                    for x in 0..128 {
                        let k = m.at(Cell::new(x, 64, 0)).unwrap();
                        edits.push(if j % 2 == 0 {
                            Edit::ClearBoundary(k, Side::North)
                        } else {
                            Edit::Open(k, Side::North)
                        });
                    }
                }
                _ => unreachable!(),
            }
            p.edit_map(id, &edits).unwrap();
        }
        let count = match name {
            "row" => 128 * 50,
            "two" => 2 * 96 * 50,
            _ => 0,
        };
        assert_eq!(p.maps()[&id].dungeon().floors().len(), 16384 - count);
        let after = p.maps()[&id].dungeon().clone();
        for _ in 0..50 {
            assert!(p.undo_map(id));
        }
        assert!(!p.undo_map(id));
        let m = p.maps()[&id].dungeon();
        assert_eq!(m.floors().len(), 16384);
        assert_eq!(m.boundaries().len(), if dense { 32768 } else { 2048 });
        for _ in 0..50 {
            assert!(p.redo_map(id));
        }
        assert!(!p.redo_map(id));
        assert_eq!(p.maps()[&id].dungeon(), &after);
    }
    let rss = rss_kib();
    let mut log = 0;
    for i in 1..=n {
        let one = release(&mut p, MapId(i)) - fixed;
        assert_eq!(log, one * (i as usize - 1));
        log += one;
    }
    drop(p);
    assert_eq!(live(), before);
    println!("workload={name} column_major={column} maps={n} history_B={log} index_B={index} project_B={} rss_KiB={rss:?} within={}",init-before,log<=256*1024*1024);
}
fn main() {
    ids(NodeId);
    ids(BoundaryId);
    let mut p = Project::default();
    let id = p.add_map("A".into(), Dungeon::default()).unwrap();
    let fixed = release(&mut p, id);
    for name in ["row", "two", "clear", "repaint", "sparse"] {
        for col in [false, true] {
            if col && name == "sparse" {
                continue;
            }
            check(name, col, 8, fixed);
        }
    }
}
