// Append after examples/history_cost.rs helpers, without its main. Build as in history/run.sh.
// No arguments. Run in an empty working directory.
use bdrpg::project::{MapId, Project};
use editor_model::{BrushShape, BrushSize, Session, Tool};
use std::path::Path;
fn fixture(col: bool) -> Dungeon {
    let mut d = initial_map(128, true).records();
    if col {
        for (_, cell) in &mut d.floors {
            std::mem::swap(&mut cell.x, &mut cell.z);
        }
        for wall in &mut d.boundaries {
            wall.side = match wall.side {
                Side::North => Side::West,
                Side::West => Side::North,
                Side::South => Side::East,
                Side::East => Side::South,
            }
        }
    }
    Dungeon::from_records(&d).unwrap()
}
fn retained(p: &mut Project, id: MapId) -> usize {
    // Pin only current storage; its index replaces the identical one that drops.
    let map = p.remove_map(id).unwrap();
    let start = live();
    let pin = map.dungeon().clone();
    drop(map);
    let own = start - live();
    drop(pin);
    own
}
fn run(col: bool, scenario: &str, dir: &Path, n: u64) {
    let mut p = Project::default();
    let d = fixture(col);
    let empty = p.add_map("M".into(), d.clone()).unwrap();
    p.save(dir).unwrap();
    let mut s = Session::open(dir, None).unwrap();
    drop(d);
    let fixed = retained(&mut p, empty);
    drop(p);
    let mut p = Project::default();
    for _ in 0..n {
        p.add_map("M".into(), fixture(col)).unwrap();
    }
    let initial = live();
    let mut counts = Vec::new();
    s.tool = Tool::Erase;
    s.brush_shape = BrushShape::Line;
    s.brush_size = BrushSize::One;
    for j in 0..50 {
        let offset = (2 * j - 49) as f32;
        let (a, b) = match scenario {
            "diag" => (
                (0.5 + (-offset).max(0.), 0.5 + offset.max(0.)),
                (127.5 - offset.max(0.), 127.5 - (-offset).max(0.)),
            ),
            "straight" => (
                (0.5, (10 + 2 * j) as f32 + 0.5),
                (127.5, (10 + 2 * j) as f32 + 0.5),
            ),
            "shallow" => ((0.5, 2.5 + j as f32 * 2.), (127.5, 26.5 + j as f32 * 2.)),
            _ => unreachable!(),
        };
        s.begin_stroke(a);
        s.extend_stroke(b);
        let cells = s.stroke().unwrap().cells();
        let edits: Vec<_> = cells
            .iter()
            .map(|&(x, z)| Edit::Erase(s.map().dungeon().at(Cell::new(x, z, 0)).unwrap()))
            .collect();
        assert!(!edits.is_empty());
        counts.push(edits.len());
        for id in (1..=n).map(MapId) {
            p.edit_map(id, &edits).unwrap();
        }
        assert!(s.finish_stroke().unwrap());
        assert_eq!(s.map().dungeon(), p.maps()[&MapId(1)].dungeon());
    }
    assert_eq!(s.revision(), 50);
    let total = counts.iter().sum::<usize>();
    assert_eq!(s.map().dungeon().floors().len(), 16384 - total);
    let after_edit = live();
    for i in 1..=n {
        let id = MapId(i);
        for _ in 0..50 {
            assert!(p.undo_map(id));
        }
        assert!(!p.undo_map(id));
        assert_eq!(p.maps()[&id].dungeon().floors().len(), 16384);
        assert_eq!(p.maps()[&id].dungeon().boundaries().len(), 32768);
    }
    for i in 1..=n {
        let id = MapId(i);
        for _ in 0..50 {
            assert!(p.redo_map(id));
        }
        assert!(!p.redo_map(id));
        assert_eq!(p.maps()[&id].dungeon(), s.map().dungeon());
    }
    let mut cost = 0;
    for i in 1..=n {
        let one = retained(&mut p, MapId(i)) - fixed;
        assert_eq!(cost, one * (i as usize - 1));
        cost += one;
    }
    println!("case={scenario} column={col} n={n} committed=50 undo=50 redo=50 total_cells={total} range={}..{} raw_before_B={initial} raw_after_B={after_edit} history_B={cost} MiB={:.3} within={}",
        counts.iter().min().unwrap(),counts.iter().max().unwrap(),cost as f64/1048576.,cost<=268435456);
}
fn main() {
    println!("8-map diagonal Erase (1-cell line) and straight control; rows vs columns");
    let start = live();
    for (scenario, col) in [
        ("straight", true),
        ("diag", false),
        ("diag", true),
        ("shallow", false),
        ("shallow", true),
    ] {
        let name = format!("{scenario}-{col}");
        let path = Path::new(&name);
        std::fs::create_dir(path).unwrap();
        run(col, scenario, path, 8);
        drop(name);
        assert_eq!(live(), start);
    }
}
