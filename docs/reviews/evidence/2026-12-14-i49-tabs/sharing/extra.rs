// Concatenate after examples/history_cost.rs helpers, replacing main.
use bdrpg::{
    chunked::Bucketed,
    project::{MapId, Project},
};
use editor_model::{BrushShape, BrushSize, Session, Tool};
use std::path::Path;
fn make(n: u64) -> Project {
    let mut p = Project::default();
    for _ in 0..n {
        p.add_map("A".into(), initial_map(128, true)).unwrap();
    }
    p
}
fn pin(p: &mut Project, id: MapId) -> usize {
    let m = p.remove_map(id).unwrap();
    let before = live();
    let keep = m.dungeon().clone();
    let with = live();
    drop(m);
    let dropped = live();
    drop(keep);
    (with - dropped) - (with - before)
}
fn erased(n: u64, len: usize, step: usize, fixed: usize) -> usize {
    let outside = live();
    let mut p = make(n);
    let base = live();
    for i in 1..=n {
        let id = MapId(i);
        for j in 0..50 {
            let x = 10 + j * step;
            let edits: Vec<_> = (8..8 + len)
                .map(|z| Edit::Erase(grid_node(128, x, z)))
                .collect();
            p.edit_map(id, &edits).unwrap();
        }
        assert_eq!(p.maps()[&id].dungeon().floors().len(), 128 * 128 - 50 * len);
    }
    let edited_delta = live() - base;
    for i in 1..=n {
        let id = MapId(i);
        for _ in 0..50 {
            assert!(p.undo_map(id));
        }
        assert!(!p.undo_map(id));
        assert_eq!(p.maps()[&id].dungeon().floors().len(), 128 * 128);
        assert_eq!(p.maps()[&id].dungeon().boundaries().len(), 32768);
    }
    let undo = live() - base;
    for i in 1..=n {
        let id = MapId(i);
        for _ in 0..50 {
            assert!(p.redo_map(id));
        }
        assert!(!p.redo_map(id));
        assert_eq!(p.maps()[&id].dungeon().floors().len(), 128 * 128 - 50 * len);
    }
    let rss = rss_kib();
    let mut log = 0;
    for i in 1..=n {
        let bytes = pin(&mut p, MapId(i)) - fixed;
        if i > 1 {
            assert_eq!(bytes * (i - 1) as usize, log);
        }
        log += bytes;
    }
    drop(p);
    assert_eq!(live(), outside);
    println!("erase maps={n} rows={len} step={step} live_gain_edited_B={edited_delta} undo_B={undo} redo_log_B={log} redone_RSS_KiB={rss:?}");
    log
}
fn meta(n: u64) -> usize {
    let path = format!("dense{n}");
    let dir = Path::new(&path);
    std::fs::create_dir(dir).unwrap();
    make(n).save(dir).unwrap();
    let outside = live();
    let p = Project::open(dir).unwrap();
    let authored = live() - outside;
    let current = p.maps()[&MapId(1)].dungeon().clone();
    let index = live() - outside - authored;
    drop(current);
    drop(p);
    assert_eq!(outside, live());
    let mut s = Session::open(dir, None).unwrap();
    let total = live() - outside;
    let extra = total - authored;
    let rss = rss_kib();
    if n > 1 {
        for _ in 0..2 {
            assert!(s.open_map(MapId(n)));
            assert!(s.open_map(MapId(1)));
        }
        assert_eq!(live() - outside, total);
    }
    drop(s);
    assert_eq!(outside, live());
    println!("meta maps={n} project_B={authored} map_clone_index_B={index} session_B={total} session_minus_project_B={extra} session_RSS_KiB={rss:?}");
    extra
}
fn real(len: usize, step: usize) {
    let dir = Path::new("dense4");
    let mut s = Session::open(dir, None).unwrap();
    let reference = initial_map(128, true);
    let mut direct = make(1);
    s.tool = Tool::Erase;
    s.brush_shape = BrushShape::Line;
    s.brush_size = BrushSize::One;
    let before = live();
    for j in 0..50 {
        let x = 10 + j * step;
        s.begin_stroke((x as f32 + 0.5, 8.5));
        s.extend_stroke((x as f32 + 0.5, 7.5 + len as f32));
        let cells = s.stroke().unwrap().cells();
        assert!(cells
            .iter()
            .copied()
            .eq((8..8 + len).map(|z| (x as i32, z as i32))));
        let edits: Vec<_> = cells
            .iter()
            .map(|&(x, z)| Edit::Erase(grid_node(128, x as usize, z as usize)))
            .collect();
        direct.edit_map(MapId(1), &edits).unwrap();
        assert!(s.finish_stroke().unwrap());
        assert_eq!(s.map().dungeon(), direct.maps()[&MapId(1)].dungeon());
    }
    assert!(s.unsaved());
    assert_eq!(s.revision(), 50);
    assert!(s.open_map(MapId(2)));
    assert_eq!(s.revision(), 0);
    assert_eq!(s.map().dungeon(), &reference);
    assert!(!s.can_undo());
    assert!(s.open_map(MapId(1)));
    assert_eq!(s.revision(), 50);
    assert_eq!(s.map().dungeon(), direct.maps()[&MapId(1)].dungeon());
    for _ in 0..50 {
        assert!(s.undo());
    }
    assert!(!s.undo());
    assert_eq!(s.map().dungeon(), &reference);
    assert!(!s.unsaved());
    assert!(s.open_map(MapId(2)));
    println!(
        "session rows={len} step={step} undo_all_inactive_plus_direct_log_gain_B={}",
        live() - before
    );
    assert!(s.open_map(MapId(1)));
    for _ in 0..50 {
        assert!(s.redo());
    }
    assert!(!s.redo());
    assert_eq!(s.map().dungeon(), direct.maps()[&MapId(1)].dungeon());
    println!("Session erase + map switch + 50 undo/redo match Project");
}
fn main() {
    let mut least = i64::MAX;
    for x in [i32::MIN, -1, 0, 1, i32::MAX] {
        let a = Cell::new(x, i32::MAX, i16::MAX).edge(Side::South);
        let b = Cell::new(x, i32::MIN, i16::MIN).edge(Side::East);
        let d = b.bucket() - a.bucket();
        assert!(a < b && d > 0);
        least = least.min(d);
    }
    println!("extreme adjacent-column min_gap={least}");
    let fixed = pin(&mut make(1), MapId(1));
    let one = meta(1);
    for n in [4, 8] {
        let m = meta(n);
        println!("inactive count={} extra_session_B={}", n - 1, m - one);
    }
    for n in [64, 72, 80, 88, 96, 104, 112] {
        for step in [1, 2] {
            erased(1, n, step, fixed);
        }
    }
    if let Some(arg) = std::env::args().nth(1) {
        let len = arg.parse().unwrap();
        let step = std::env::args().nth(2).unwrap().parse().unwrap();
        let single = erased(1, len, step, fixed);
        for n in [4, 8] {
            assert_eq!(single * n as usize, erased(n, len, step, fixed));
        }
        real(len, step);
    }
}
