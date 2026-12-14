use bdrpg::project::{MapId, Project};
use editor_model::{BrushShape, BrushSize, Session, Tool};
use std::path::Path;

const SIDE: usize = 128;
const STEPS: usize = 50;
const COLUMNS: std::ops::Range<usize> = 32..96;
const BUDGET: usize = 256 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Edit,
    Undo,
    Redo,
}
const PHASES: [Phase; 3] = [Phase::Edit, Phase::Undo, Phase::Redo];

fn sides(id: MapId, step: usize, wide: bool) -> impl Iterator<Item = (usize, usize)> {
    let row = id.0 as usize * 8 + step;
    let (xs, zs) = if wide {
        (0..SIDE, 63..65)
    } else {
        (COLUMNS, row..row + 1)
    };
    zs.flat_map(move |z| xs.clone().map(move |x| (x, z)))
}

fn prepare(dir: &Path, n: u64) {
    let mut p = Project::default();
    for i in 1..=n {
        let map = initial_map(SIDE, true)
            .edited(&[Edit::SetStart(Some(NodeId(i)))])
            .unwrap();
        assert_eq!(p.add_map(format!("Dense {i}"), map).unwrap(), MapId(i));
    }
    assert!(!dir.join("project.json").exists());
    p.save(dir).unwrap();
}

fn sample(label: &str, shell: usize) -> usize {
    let bytes = live();
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let kib = |name| -> u64 {
        status
            .lines()
            .find_map(|l| l.strip_prefix(name))
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap()
    };
    let (rss, peak) = (kib("VmRSS:"), kib("VmHWM:"));
    println!(
        "stage={label} rss_kib={rss} hwm_kib={peak} live_B={bytes} session_B={}",
        bytes - shell
    );
    bytes - shell
}

// This fixture gives every side a predictable ID. No stroke may add or retire one.
fn check_map(d: &Dungeon, id: MapId, done: usize, wide: bool) {
    assert_eq!(d.start(), Some(NodeId(id.0)));
    assert_eq!(d.floors().len(), SIDE * SIDE);
    assert_eq!(d.boundaries().len(), 2 * SIDE * SIDE);
    assert_eq!(d.next_node_id(), Some(NodeId((SIDE * SIDE + 1) as u64)));
    assert_eq!(
        d.next_boundary_id(),
        Some(BoundaryId((2 * SIDE * SIDE + 1) as u64))
    );
    for (&node, &cell) in d.floors().iter() {
        let index = node.0 as usize - 1;
        assert!(index < SIDE * SIDE);
        assert_eq!(
            cell,
            Cell::new((index % SIDE) as i32, (index / SIDE) as i32, 0)
        );
    }
    let start = id.0 as usize * 8;
    for (&edge, wall) in d.boundaries().iter() {
        let k = wall.id.0 as usize - 1;
        let (x, z) = (k / 2 % SIDE, k / 2 / SIDE);
        let side = if k % 2 == 0 { Side::North } else { Side::West };
        assert!(z < SIDE);
        assert_eq!(edge, Cell::new(x as i32, z as i32, 0).edge(side));
        let open = side == Side::North
            && if wide {
                done % 2 == 1 && (63..65).contains(&z)
            } else {
                COLUMNS.contains(&x) && (start..start + done).contains(&z)
            };
        assert_eq!(
            wall.kind,
            if open {
                BoundaryKind::Opening
            } else {
                BoundaryKind::Wall
            }
        );
    }
}

fn check_active(s: &Session, id: MapId, done: usize, redo: bool, wide: bool) {
    assert_eq!(s.map_id(), id);
    let revision = if done == 0 {
        0
    } else {
        (id.0 - 1) * STEPS as u64 + done as u64
    };
    assert_eq!(s.revision(), revision);
    assert_eq!((s.can_undo(), s.can_redo()), (done != 0, redo));
    assert_eq!(s.compiled().try_preview().unwrap().current(), NodeId(id.0));
    assert_eq!(
        s.compiled().links().len(),
        if wide {
            (done % 2) * 512
        } else {
            done * COLUMNS.len() * 2
        }
    );
}

fn edit(s: &mut Session, step: usize, wide: bool) {
    let id = s.map_id();
    if wide {
        s.tool = if step % 2 == 0 {
            Tool::Opening
        } else {
            Tool::Wall
        };
        s.begin_stroke((0.2, 63.1));
        s.extend_stroke((126.8, 63.1));
    } else {
        let z = (id.0 as usize * 8 + step) as f32 + 0.1;
        s.begin_stroke((32.2, z));
        s.extend_stroke((95.8, z));
    }
    let mut edges = s.stroke().unwrap().edges().to_vec();
    let mut expected: Vec<_> = sides(id, step, wide)
        .map(|(x, z)| Cell::new(x as i32, z as i32, 0).edge(Side::North))
        .collect();
    edges.sort_unstable();
    expected.sort_unstable();
    assert_eq!(edges, expected);
    assert!(s.finish_stroke().unwrap(), "no-op at step {step}");
}

fn run(dir: &Path, n: u64, wide: bool) -> [usize; 4] {
    let start = Instant::now();
    println!(
        "maps={n} size=128x128 dense=true steps=50 sides={} two_bands={wide}",
        if wide { 256 } else { 64 }
    );
    let shell = live();
    sample("shell", shell);
    let mut s = Session::open(dir, None).unwrap();
    let opened = sample("opened", shell);
    assert_eq!(s.project().maps().len(), n as usize);
    s.tool = Tool::Opening;
    s.brush_shape = BrushShape::Line;
    s.brush_size = if wide { BrushSize::Two } else { BrushSize::One };
    for i in 1..=n {
        assert!(s.open_map(MapId(i)));
        check_active(&s, MapId(i), 0, false, wide);
        check_map(s.map().dungeon(), MapId(i), 0, wide);
    }
    assert!(s.open_map(MapId(1)));
    assert!(!s.unsaved());
    let mut results = [sample("visited", shell), 0, 0, 0];
    println!("visited_growth_B={}", results[0] as i64 - opened as i64);
    for (index, phase) in PHASES.into_iter().enumerate() {
        for i in 1..=n {
            let id = MapId(i);
            assert!(s.open_map(id));
            let mut done = if phase == Phase::Undo { STEPS } else { 0 };
            check_active(&s, id, done, phase == Phase::Redo, wide);
            for step in 0..STEPS {
                match phase {
                    Phase::Edit => edit(&mut s, step, wide),
                    Phase::Undo => assert!(s.undo(), "lost undo on map {i} at {step}"),
                    Phase::Redo => assert!(s.redo(), "lost redo on map {i} at {step}"),
                }
                done = if phase == Phase::Undo {
                    done - 1
                } else {
                    done + 1
                };
                check_active(&s, id, done, phase != Phase::Edit && done < STEPS, wide);
            }
            if phase == Phase::Undo {
                assert!(!s.undo());
            }
            if phase == Phase::Redo {
                assert!(!s.redo());
            }
            check_active(&s, id, done, phase == Phase::Undo, wide);
        }
        let undone = phase == Phase::Undo;
        assert!(s.open_map(MapId(1)));
        assert_eq!(s.unsaved(), !undone && !wide);
        for (&id, map) in s.project().maps() {
            check_map(map.dungeon(), id, if undone { 0 } else { STEPS }, wide);
            assert_eq!((map.can_undo(), map.can_redo()), (!undone, undone));
        }
        results[index + 1] = sample(["edited", "undone", "redone"][index], shell);
        println!(
            "phase={phase:?} operations={} elapsed_ms={}",
            n * STEPS as u64,
            start.elapsed().as_millis()
        );
    }
    drop(s);
    assert_eq!(
        sample("released", shell),
        0,
        "live allocation after Session drop"
    );
    results
}

fn retained<T>(make: impl FnOnce() -> T) -> usize {
    let before = live();
    let value = make();
    let bytes = live() - before;
    drop(value);
    assert_eq!(live(), before);
    bytes
}

// Replay only after the RSS samples. Count what the kernel log owns beyond the same current maps.
fn account(dir: &Path, n: u64, session: [usize; 4], wide: bool) {
    let outside = live();
    let mut p = Project::open(dir).unwrap();
    let initial = live() - outside;
    let saved: usize = p
        .maps()
        .values()
        .map(|m| retained(|| m.dungeon().clone()))
        .sum();
    let mut metadata = 0;
    let mut smallest_compile = usize::MAX;
    for (i, session_bytes) in session.into_iter().enumerate() {
        if i > 0 {
            for id in (1..=n).map(MapId) {
                for step in 0..STEPS {
                    match PHASES[i - 1] {
                        Phase::Edit => {
                            let edits: Vec<_> = sides(id, step, wide)
                                .map(|(x, z)| {
                                    let node = grid_node(SIDE, x, z);
                                    if wide && step % 2 == 1 {
                                        Edit::SetBoundary(
                                            node,
                                            Side::North,
                                            Boundary {
                                                id: BoundaryId(node.0 * 2 - 1),
                                                kind: BoundaryKind::Wall,
                                            },
                                        )
                                    } else {
                                        Edit::Open(node, Side::North)
                                    }
                                })
                                .collect();
                            p.edit_map(id, &edits).unwrap();
                        }
                        Phase::Undo => assert!(p.undo_map(id)),
                        Phase::Redo => assert!(p.redo_map(id)),
                    }
                }
                if wide && i == 1 && id.0 == 6 {
                    let subtotal = live() - outside - initial;
                    println!("maps_edited=6 project_growth_B={subtotal}");
                }
            }
        }
        let project = live() - outside;
        let maps: usize = p
            .maps()
            .iter()
            .map(|(&id, m)| {
                check_map(m.dungeon(), id, if i % 2 == 1 { STEPS } else { 0 }, wide);
                heap_bytes(m.dungeon())
            })
            .sum();
        if i == 0 {
            metadata = initial.checked_sub(maps).unwrap();
        }
        let log = project.checked_sub(maps + metadata).unwrap();
        let compiled = retained(|| p.maps()[&MapId(1)].dungeon().compile());
        let residual = session_bytes
            .checked_sub(project + saved + compiled)
            .unwrap();
        let phase = ["visited", "edited", "undone", "redone"][i];
        println!("account={phase} maps_B={maps} project_metadata_B={metadata} saved_indices_B={saved} active_compile_B={compiled} history_B={log} session_other_B={residual}");
        smallest_compile = smallest_compile.min(compiled);
        assert!(
            residual < smallest_compile,
            "room for a second full compile"
        );
        let upper = log + residual;
        println!(
            "budget_B={BUDGET} history_with_other_B={upper} history_headroom_B={} within={}",
            BUDGET as i64 - log as i64,
            upper <= BUDGET
        );
        if !wide {
            assert!(upper <= BUDGET);
        }
    }
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n = args[2].parse().unwrap();
    assert!(matches!(n, 1 | 4 | 8));
    let dir = Path::new(&args[3]);
    match args[1].as_str() {
        "prepare" => prepare(dir, n),
        "ordinary" | "bands" => {
            let wide = args[1] == "bands";
            account(dir, n, run(dir, n, wide), wide);
        }
        _ => panic!("expected prepare, ordinary or bands"),
    }
}
