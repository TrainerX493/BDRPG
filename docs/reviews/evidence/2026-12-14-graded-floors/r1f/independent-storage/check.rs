// Independent black-box checks. This binary runs only on new Linux fixtures.
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::navigation::LinkId;
use bdrpg::project::{CopySaveError, MapId, Project, SavedCopy};
use bdrpg::spatial::{Cell, Elevation};
use bdrpg::storage::{create_project, CreateError};
use editor_model::{Session, Tool};
use std::fs::{self, File, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::{symlink, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Barrier};

const DOC: &str = "project.json";
fn stamp(dir: &Path) -> (u64, u64, u32, i64, i64, Vec<u8>) {
    let f = dir.join(DOC);
    let m = fs::metadata(&f).unwrap();
    (
        m.dev(),
        m.ino(),
        m.mode(),
        m.mtime(),
        m.mtime_nsec(),
        fs::read(f).unwrap(),
    )
}
fn text(p: &Path) -> String {
    fs::read_to_string(p.join(DOC)).unwrap()
}
fn seed(p: &Path, bytes: &str) {
    fs::create_dir(p).unwrap();
    File::create_new(p.join(DOC))
        .unwrap()
        .write_all(bytes.as_bytes())
        .unwrap();
}
fn ro(p: &Path) {
    fs::set_permissions(p.join(DOC), Permissions::from_mode(0o400)).unwrap();
    fs::set_permissions(p, Permissions::from_mode(0o500)).unwrap();
}
fn count(p: &Path) -> usize {
    fs::read_dir(p).unwrap().count()
}
fn height(t: i32) -> Elevation {
    Elevation::from_tenths(t).unwrap()
}
fn cell(x: i32, z: i32, h: i32) -> Cell {
    Cell {
        x,
        z,
        level: height(h),
    }
}
fn doc(name: &str, x: i32) -> Project {
    let mut p = Project::default();
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(42), cell(x, -1, 9)),
            Edit::SetSmoothUphill(NodeId(42), true),
        ])
        .unwrap();
    assert_eq!(p.add_map(name.to_owned(), map).unwrap(), MapId(1));
    p
}
fn publish(p: &Project, dir: &Path) -> SavedCopy {
    let (b, w) = p.create_graded_copy(dir).unwrap();
    assert!(w.is_none());
    b
}
fn open(dir: &Path) -> (Project, SavedCopy) {
    let (p, v, b) = Project::open_with_copy(dir).unwrap();
    assert!(v);
    (p, b.unwrap())
}
fn valid(p: &mut Project, b: &mut SavedCopy, path: &Path, next: &str) {
    let was = stamp(path);
    assert!(p.rename_map(MapId(1), next.into()));
    assert!(p.save_inside_copy(b).unwrap().is_none());
    let (r, _) = open(path);
    assert_eq!(r.maps()[&MapId(1)].name, next);
    assert_eq!(
        r.maps()[&MapId(1)].dungeon().records(),
        p.maps()[&MapId(1)].dungeon().records()
    );
    assert_ne!(was.1, stamp(path).1);
    assert_eq!(count(path), 1);
}
fn refuse(p: &Project, b: &mut SavedCopy, a: &Path, z: &Path) {
    let was = (stamp(a), stamp(z), count(a), count(z));
    assert!(
        matches!(p.save_inside_copy(b),Err(CopySaveError::NotSaved(e)) if e.kind()==io::ErrorKind::InvalidInput)
    );
    assert_eq!(was, (stamp(a), stamp(z), count(a), count(z)));
}
fn pairs(root: &Path) {
    for (i, (name, x)) in [("Zed", 10), ("Oak", 7), ("Oak", 10)]
        .into_iter()
        .enumerate()
    {
        let a = root.join(format!("a{i}"));
        let z = root.join(format!("z{i}"));
        let mut p = doc("Oak", 7);
        let mut q = doc(name, x);
        let mut ap = publish(&p, &a);
        let mut zq = publish(&q, &z);
        assert_eq!(stamp(&a).5 == stamp(&z).5, i == 1);
        refuse(&p, &mut zq, &a, &z);
        refuse(&q, &mut ap, &a, &z);
        let mut moved = Box::new(p);
        let z_before = stamp(&z);
        valid(&mut moved, &mut ap, &a, "Oak-2");
        assert_eq!(stamp(&z), z_before);
        p = *moved;
        let lock = File::open(&z).unwrap();
        lock.try_lock().unwrap();
        refuse(&p, &mut zq, &a, &z);
        drop(lock);
        std::mem::swap(&mut p, &mut q);
        valid(&mut p, &mut zq, &z, "Lake");
        valid(&mut q, &mut ap, &a, "Hill");
        let (mut peer, mut fresh) = open(&z);
        refuse(&q, &mut fresh, &a, &z);
        let (mut stale, mut old) = open(&a);
        valid(&mut q, &mut ap, &a, "Hill-3");
        assert!(stale.rename_map(MapId(1), "stale".into()));
        let current = stamp(&a);
        assert!(matches!(
            stale.save_inside_copy(&mut old),
            Err(CopySaveError::Changed)
        ));
        assert_eq!(stamp(&a), current);
        let (mut new, mut modern) = open(&a);
        refuse(&stale, &mut modern, &a, &z);
        refuse(&new, &mut old, &a, &z);
        valid(&mut new, &mut modern, &a, "Opened");
        valid(&mut peer, &mut fresh, &z, "Pond");
        let sibling = root.join(format!("sibling{i}"));
        let mut another = publish(&peer, &sibling);
        valid(&mut peer, &mut another, &sibling, "Vale");
        valid(&mut peer, &mut fresh, &z, "Grove");
        assert_eq!(open(&sibling).0.maps()[&MapId(1)].name, "Vale");
        drop(peer);
        let orphan = doc("Grove", x);
        refuse(&orphan, &mut fresh, &a, &z);
    }
    println!("pairing: 3 document pairs x 7 wrong bindings rejected, including identical contents, busy, stale/fresh, dropped owner; both files intact; paired saves after moves, reopen, multiple destinations passed");
}
const LEADING: &str = r#"{"format":"bendy-dungeon-project","project_version":1,"last_map_id":9007199254740995,"maps":["#;
const LEGACY: &str = r#"[8,"Block",2,[[[9007199254740993,[-7,-8,-32768]],[9007199254740994,[10,6,32767]]],[],[],null,[[9007199254740999,null,null],[2000,3000,200,250,1200,2200,250,1650,1800,500,150],false,[],[4,0,0,[],[]]]],{"a" : 1.23000e+500, "b": "x\u0041"}]"#;
const SIMPLE: &str = r#"{"id":3,"name":"Knoll","cardinal_version":3,"records":{"floors":[[31,{"x":2,"z":3,"level_tenths":6}]],"boundaries":[],"transitions":[],"start":31,"spatial":{"allocations":{"nodes":47,"boundaries":null,"transitions":null},"dimensions":[2000,3000,200,250,1200,2200,250,1650,1800,500,150],"exterior_walls":false,"stair_runs":[],"layout":{"subdivisions":4,"last_surface_id":10,"last_anchor_id":2,"surfaces":[[9,{"min":[24,40],"max":[28,44],"level_tenths":-11}]],"anchors":[]},"smooth_uphill":[31]}}}"#;
fn raw(rows: &str, tail: &str) -> String {
    format!(
        r#"{LEADING}{rows}],"metadata":[ 1844674407370955161999, -0.000, "escaped\u0020word" ]{tail}}}"#
    )
}
fn markers(root: &Path) {
    let recognized = r#","created_copy":1"#;
    let mixed = format!("{SIMPLE},{LEGACY}");
    for (n, marker) in [
        "",
        "null",
        "0",
        "2",
        "-1",
        "1.0",
        "1e0",
        "true",
        "[1]",
        r#""1""#,
        r#"{"v":1}"#,
        "1",
    ]
    .iter()
    .enumerate()
    {
        for (i, rows) in [SIMPLE, &mixed].iter().enumerate() {
            let tail = if marker.is_empty() {
                String::new()
            } else {
                format!(r#","created_copy":{marker}"#)
            };
            let dir = root.join(format!("marker-{n}-{i}"));
            seed(&dir, &raw(rows, &tail));
            let before = stamp(&dir);
            let mut s = Session::open(&dir, None).unwrap();
            assert!(s.needs_copy());
            let bound = *marker == "1" && i == 0;
            assert_eq!(s.has_bound_copy(), bound);
            assert!(s.rename_map(MapId(3), "Bank"));
            if bound {
                assert!(s.save_inside_copy().unwrap().is_none());
                assert!(!s.unsaved())
            } else {
                assert!(s.save_inside_copy().is_err());
                assert!(s.unsaved());
                assert_eq!(stamp(&dir), before)
            }
        }
    }
    let good = raw(SIMPLE, recognized);
    for (i, (a, b)) in [
        ("level_tenths\":6", "level_tenths\":6.0"),
        ("level_tenths\":6", "level\":6"),
        (
            "level_tenths\":6",
            "level_tenths\":6,\"level_\\u0074enths\":7",
        ),
        (r#"{"x":2,"z":3,"level_tenths":6}"#, "[2,3,6]"),
        (
            r#"{"min":[24,40],"max":[28,44],"level_tenths":-11}"#,
            "[[24,40],[28,44],-11]",
        ),
        ("[31]", "[31,31]"),
        ("[31]", "[32]"),
        (r#","smooth_uphill":[31]"#, ""),
        ("cardinal_version\":3", "cardinal_version\":4"),
        ("created_copy\":1", "created_copy\":1,\"created_copy\":1"),
        (SIMPLE, LEGACY),
        (SIMPLE, ""),
    ]
    .into_iter()
    .enumerate()
    {
        let bad = good.replace(a, b);
        assert_ne!(bad, good);
        let dir = root.join(format!("bad-{i}"));
        seed(&dir, &bad);
        assert!(Project::open_with_copy(&dir).is_err(), "malformed {i}");
        assert_eq!(text(&dir), bad);
    }
    let source = root.join("mixed-in");
    seed(&source, &raw(&mixed, recognized));
    ro(&source);
    let was = stamp(&source);
    let mut s = Session::open(&source, None).unwrap();
    assert!(!s.has_bound_copy());
    let dir = root.join("mixed-out");
    s.create_copy(&dir).unwrap();
    assert!(s.has_bound_copy());
    for i in 0..2 {
        let (p, _) = open(&dir);
        let j = text(&dir);
        assert_eq!(j.matches("\"cardinal_version\": 3").count(), 2);
        assert!(j.contains(r#"[ 1844674407370955161999, -0.000, "escaped\u0020word" ]"#));
        assert!(j.contains(r#"{"a" : 1.23000e+500, "b": "x\u0041"}"#));
        let old = p.maps()[&MapId(8)].dungeon();
        assert_eq!(
            old.floors()[&NodeId(9007199254740993)].level.tenths(),
            -327680
        );
        assert_eq!(
            old.floors()[&NodeId(9007199254740994)].level.tenths(),
            327670
        );
        assert_eq!(old.next_node_id().unwrap().0, 9007199254741000);
        let other = p.maps()[&MapId(3)].dungeon();
        assert_eq!(
            other.records().spatial.unwrap().layout.surfaces[0]
                .1
                .level
                .tenths(),
            -11
        );
        assert!(other.smooth_uphill(NodeId(31)));
        assert_eq!(other.floors()[&NodeId(31)].level.tenths(), 6);
        assert!(s.rename_map(MapId(3), &format!("Bench-{i}")));
        assert!(s.save_inside_copy().unwrap().is_none());
    }
    assert_eq!(stamp(&source), was);
    println!("codec: 24 marker/version controls, 12 malformed rejections, mixed to marked v3; exact opaque project/map payloads, surface, levels, IDs, high-water and original preserved");
}
fn closed(p: &Path) -> Session {
    let mut s = Session::open(p, None).unwrap();
    assert!(s.has_bound_copy());
    assert!(!s.unsaved());
    assert!(s.set_smooth_uphill(NodeId(42), false).unwrap());
    assert!(s.unsaved());
    s
}
fn conflict(s: &mut Session, dir: &Path) {
    let before = s.map().dungeon().records();
    let r = s.revision();
    for _ in 0..2 {
        assert!(matches!(s.save_inside_copy(), Err(CopySaveError::Changed)));
        assert_eq!(s.map().dungeon().records(), before);
        assert!(s.unsaved() && s.can_undo() && s.has_bound_copy());
        assert_eq!(s.directory(), dir);
        assert_eq!(s.revision(), r);
    }
    assert!(s.undo() && !s.unsaved() && s.redo() && s.unsaved());
    assert_eq!(s.revision(), r);
}
fn conflicts(root: &Path) {
    for case in [
        "equal",
        "truncate",
        "append",
        "identical",
        "directory",
        "missing",
        "link",
        "unreadable",
        "readonly",
    ] {
        let dir = root.join(case);
        let file = dir.join(DOC);
        let held = root.join(format!("{case}-old"));
        let long = "n".repeat(20000) + "a";
        publish(&doc(&long, 4), &dir);
        let unrelated = dir.join("unrelated.txt");
        fs::write(&unrelated, "keep me").unwrap();
        let mut s = closed(&dir);
        let before = stamp(&dir);
        let time = fs::metadata(&file).unwrap().modified().unwrap();
        match case {
            "equal" | "truncate" | "append" => {
                let mut bytes = before.5.clone();
                match case {
                    "equal" => {
                        let i = text(&dir).find(&long).unwrap() + 18099;
                        bytes[i] = b'b'
                    }
                    "truncate" => bytes.truncate(8200),
                    _ => bytes.push(b' '),
                }
                fs::write(&file, &bytes).unwrap();
                File::open(&file).unwrap().set_modified(time).unwrap();
                assert_eq!(fs::metadata(&file).unwrap().ino(), before.1);
                assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), time);
                conflict(&mut s, &dir);
                assert_eq!(stamp(&dir).5, bytes);
                if case == "equal" {
                    let mut fresh = closed(&dir);
                    assert_ne!(fresh.map().name, long);
                    fresh.save_inside_copy().unwrap();
                    assert_eq!(open(&dir).0.maps()[&MapId(1)].name, fresh.map().name);
                    conflict(&mut s, &dir)
                }
            }
            "missing" | "identical" | "link" => {
                fs::rename(&file, &held).unwrap();
                if case == "identical" {
                    fs::copy(&held, &file).unwrap();
                }
                if case == "link" {
                    symlink(&held, &file).unwrap();
                }
                let ino = || fs::symlink_metadata(&file).ok().map(|m| m.ino());
                let check = ino();
                conflict(&mut s, &dir);
                assert_eq!(ino(), check);
                assert_eq!(fs::read(&held).unwrap(), before.5);
                if case == "identical" {
                    assert_eq!(stamp(&dir).5, before.5)
                }
            }
            "directory" => {
                fs::rename(&dir, &held).unwrap();
                fs::create_dir(&dir).unwrap();
                fs::hard_link(held.join(DOC), &file).unwrap();
                conflict(&mut s, &dir);
                assert_eq!(stamp(&dir), before);
                assert_eq!(stamp(&held), before);
                assert_eq!(fs::read(held.join("unrelated.txt")).unwrap(), b"keep me");
                continue;
            }
            "unreadable" => {
                fs::set_permissions(&file, Permissions::from_mode(0o000)).unwrap();
                assert!(File::open(&file).is_err());
                conflict(&mut s, &dir);
                fs::set_permissions(&file, Permissions::from_mode(0o600)).unwrap();
                assert_eq!(stamp(&dir), before);
            }
            "readonly" => {
                fs::set_permissions(&dir, Permissions::from_mode(0o500)).unwrap();
                let r = s.revision();
                assert!(
                    matches!(s.save_inside_copy(),Err(CopySaveError::NotSaved(e)) if e.kind()==io::ErrorKind::PermissionDenied)
                );
                assert_eq!(stamp(&dir), before);
                assert!(s.unsaved() && s.can_undo());
                assert_eq!(s.revision(), r);
                fs::set_permissions(&dir, Permissions::from_mode(0o700)).unwrap();
                assert!(s.save_inside_copy().unwrap().is_none());
                assert!(!s.unsaved());
            }
            _ => unreachable!(),
        }
        assert_eq!(fs::read(&unrelated).unwrap(), b"keep me");
        assert_eq!(count(&dir), if case == "missing" { 1 } else { 2 });
    }
    let dir = root.join("tin");
    publish(&doc("A", 1), &dir);
    let mut s = closed(&dir);
    let lock = File::open(&dir).unwrap();
    lock.try_lock().unwrap();
    let check = stamp(&dir);
    assert!(
        matches!(s.save_inside_copy(),Err(CopySaveError::NotSaved(e)) if e.kind()==io::ErrorKind::WouldBlock)
    );
    assert!(s.unsaved());
    assert_eq!(check, stamp(&dir));
    drop(lock);
    assert!(s.save_inside_copy().unwrap().is_none());
    let gate = Arc::new(Barrier::new(2));
    let workers: Vec<_> = ["Red", "Blue"]
        .into_iter()
        .map(|name| {
            let (mut d, mut tok) = open(&dir);
            let wait = gate.clone();
            std::thread::spawn(move || {
                assert!(d.rename_map(MapId(1), name.into()));
                wait.wait();
                match d.save_inside_copy(&mut tok) {
                    Ok(None) => Some(name),
                    Err(CopySaveError::NotSaved(e)) if e.kind() == io::ErrorKind::WouldBlock => {
                        None
                    }
                    Err(CopySaveError::Changed) => None,
                    _ => panic!("unexpected result"),
                }
            })
        })
        .collect();
    let winners: Vec<_> = workers
        .into_iter()
        .filter_map(|w| w.join().unwrap())
        .collect();
    assert_eq!(winners.len(), 1);
    assert_eq!(open(&dir).0.maps()[&MapId(1)].name, winners[0]);
    assert_eq!(count(&dir), 1);
    println!("conflicts: equal-size edit beyond 16 KiB at original mtime, truncate, append, same bytes/file or directory swap, missing, symlink and actual access failures; repeated refusals preserve state, undo/redo and unrelated bytes; fresh reopen succeeds; busy and two-writer race yield one winner");
}
fn create(root: &Path) {
    let p = root.join("race");
    let q = root.join("unused");
    let err = create_project(&p, |w| {
        w.write_all(b"unpublished")?;
        assert!(!p.exists());
        symlink(&q, &p)
    })
    .unwrap_err();
    assert!(matches!(err, CreateError::NotCreated(_)));
    assert_eq!(fs::read_link(&p).unwrap(), q);
    assert!(!q.exists());
    let n = count(root);
    assert!(create_project(&q, |w| {
        w.write_all(b"incomplete")?;
        Err(io::Error::other("stop"))
    })
    .is_err());
    assert!(!q.exists());
    assert_eq!(count(root), n);
    for len in [4095usize, 4096] {
        let mut dst = root.join(if len == 4095 { "é" } else { "ø" });
        fs::create_dir(&dst).unwrap();
        let name = if (len - dst.as_os_str().len() - 2 - DOC.len()).is_multiple_of(2) {
            "zz"
        } else {
            "a"
        };
        let padding = (len - dst.as_os_str().len() - 2 - DOC.len() - name.len()) / 2;
        dst = dst.join(format!("{}{name}", "./".repeat(padding)));
        assert_eq!(dst.join(DOC).as_os_str().len(), len);
        let result = doc("Plain", 3).create_graded_copy(&dst);
        if len == 4095 {
            assert!(result.unwrap().1.is_none());
            open(&dst);
        } else {
            assert_eq!(result.unwrap_err().raw_os_error(), Some(36));
            assert!(!root.join("ø").join(name).exists())
        }
    }
    println!("creation: dangling link during encode retained; failing encoder left no visible folder or residue; full UTF-8 manifest path 4095 bytes reopened and 4096 refused");
}
fn make(s: &mut Session, x: i32, z: i32, h: i32) -> NodeId {
    s.tool = Tool::Floor;
    s.elevation = height(h);
    s.begin_stroke((x as f32 + 0.5, z as f32 + 0.5));
    assert!(s.finish_stroke().unwrap());
    s.map().dungeon().at(cell(x, z, h)).unwrap()
}
fn brushes(root: &Path) {
    let original = root.join("plain");
    seed(&original, &raw(LEGACY, ""));
    ro(&original);
    let was = stamp(&original);
    let mut s = Session::open(&original, None).unwrap();
    assert!(!s.needs_copy() && !s.has_bound_copy() && !s.smooth_paint_default());
    s.set_smooth_paint_default(true);
    assert!(!s.unsaved() && !s.needs_copy());
    let id = s.add_map("Lane").unwrap();
    assert_eq!(id, MapId(9007199254740996));
    assert!(s.open_map(id));
    assert!(s.smooth_paint_default());
    for (i, t) in [0, 6, 12].into_iter().enumerate() {
        let node = make(&mut s, 0, -(i as i32), t);
        assert_eq!(node, NodeId(i as u64 + 1));
        assert!(s.map().dungeon().smooth_uphill(node));
    }
    assert!(s.set_smooth_uphill(NodeId(3), false).unwrap());
    assert!(s.set_start(NodeId(1)).unwrap());
    assert!(s.create_copy(&original).is_err());
    assert!(s.unsaved() && !s.has_bound_copy());
    assert_eq!(stamp(&original), was);
    let copy = root.join("lane");
    s.create_copy(&copy).unwrap();
    assert!(s.smooth_paint_default() && s.has_bound_copy() && !s.unsaved());
    for (i, x) in [-15, 25].into_iter().enumerate() {
        make(&mut s, x, 9, if i == 0 { -14 } else { 14 });
        let rev = s.revision();
        s.save_inside_copy().unwrap();
        assert_eq!(rev, s.revision());
        assert!(!s.unsaved() && s.can_undo());
        assert_eq!(stamp(&original), was);
    }
    let mut s = Session::open(&copy, Some(id)).unwrap();
    assert!(!s.smooth_paint_default());
    assert_eq!(
        s.map().dungeon().smooth_uphill_tiles().collect::<Vec<_>>(),
        [1, 2, 4, 5].map(NodeId)
    );
    let m = s.compiled();
    let mut preview = m.try_preview().unwrap();
    for (from, to) in [(1, 2), (2, 3), (3, 2), (2, 1)] {
        let link = LinkId::Neighbor(NodeId(from), NodeId(to));
        let route = m.walk_route(link).unwrap();
        for pair in route.points().windows(2) {
            for a in 0..=32 {
                let t = f64::from(a) / 32.;
                let z = pair[0][2] * (1. - t) + pair[1][2] * t;
                let y = pair[0][1] * (1. - t) + pair[1][1] * t;
                let expected = ((1. - z + 0.25) * 0.075).clamp(0., 0.3);
                assert!((y - expected).abs() < 1e-12)
            }
        }
        preview.try_follow(link, |_| true).unwrap();
        assert_eq!(preview.current(), NodeId(to));
    }
    let old = make(&mut s, 5, 5, 5);
    assert!(!s.map().dungeon().smooth_uphill(old));
    for x in 4..=6 {
        for z in 4..=6 {
            if (x, z) != (5, 5) {
                make(&mut s, x, z, 14);
            }
        }
    }
    s.set_smooth_paint_default(true);
    s.tool = Tool::Fill;
    assert!(s.fill((5.5, 5.5)).unwrap());
    let newer = s.map().dungeon().at(cell(5, 5, 14)).unwrap();
    assert_ne!(old, newer);
    assert!(s.map().dungeon().smooth_uphill(newer));
    assert!(!s.map().dungeon().smooth_uphill(old));
    assert!(s.undo());
    assert!(s.map().dungeon().at(cell(5, 5, 14)).is_none());
    assert!(s.redo());
    assert!(s.map().dungeon().smooth_uphill(newer));
    s.save_inside_copy().unwrap();
    let mut a = Session::open(&copy, Some(id)).unwrap();
    assert_eq!(s.map().dungeon().records(), a.map().dungeon().records());
    assert!(!a.smooth_paint_default());
    assert!(a.create_copy(&copy).is_err() && a.has_bound_copy());
    let occupied = stamp(&copy);
    let other = root.join("other");
    a.create_copy(&other).unwrap();
    assert!(a.set_smooth_uphill(old, true).unwrap());
    a.save_inside_copy().unwrap();
    assert_eq!(stamp(&copy), occupied);
    assert_eq!(stamp(&original), was);
    let mut plain = Session::open(&original, None).unwrap();
    let first = NodeId(9007199254740993);
    assert!(!plain.set_smooth_uphill(first, true).unwrap());
    let w = plain.add_map("steps").unwrap();
    assert!(plain.open_map(w));
    let tile = make(&mut plain, 1, 1, 10);
    assert!(plain.set_smooth_uphill(tile, true).unwrap());
    let whole = root.join("whole");
    plain.create_copy(&whole).unwrap();
    assert!(plain.undo());
    assert!(!plain.project().requires_v3() && plain.needs_copy());
    plain.save_inside_copy().unwrap();
    let mut fresh = Session::open(&whole, Some(w)).unwrap();
    assert!(fresh.has_bound_copy() && !fresh.project().requires_v3());
    make(&mut fresh, 1, 2, 20);
    fresh.save_inside_copy().unwrap();
    assert_eq!(text(&whole).matches("\"cardinal_version\": 3").count(), 2);
    assert_eq!(stamp(&original), was);
    println!("editor: read-only v2 extrema, shared Smooth, first copy, same-copy Saves, reopen, per-ID override, 4 route stops and sampled support, Fill at 1.4 above 0.5, undo/redo, fresh destination and whole-only return passed");
}
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;
static SYNC: AtomicUsize = AtomicUsize::new(0);
static ERROR: AtomicUsize = AtomicUsize::new(0);
static LATE: Mutex<Option<(PathBuf, Vec<u8>)>> = Mutex::new(None);
extern "C" {
    fn __real_fsync(fd: i32) -> i32;
    fn __errno_location() -> *mut i32;
}
#[no_mangle]
unsafe extern "C" fn __wrap_fsync(fd: i32) -> i32 {
    let index = SYNC.fetch_add(1, SeqCst) + 1;
    if let Some((f, bytes)) = LATE.lock().unwrap().take() {
        fs::write(f, bytes).unwrap();
    }
    if index == ERROR.load(SeqCst) {
        *__errno_location() = 5;
        return -1;
    }
    __real_fsync(fd)
}
fn fault(i: usize) {
    SYNC.store(0, SeqCst);
    ERROR.store(i, SeqCst);
}
fn faults(root: &Path) {
    let input = root.join("fault-base");
    seed(&input, &raw(LEGACY, ""));
    ro(&input);
    let was = stamp(&input);
    for i in 1..=3 {
        let mut s = Session::open(&input, None).unwrap();
        let map = s.add_map("safe").unwrap();
        assert!(s.open_map(map));
        make(&mut s, 2, 1, 9);
        let d = root.join(format!("sync-{i}"));
        let n = count(root);
        let r = s.revision();
        fault(i);
        let result = s.create_copy(&d);
        assert_eq!(SYNC.load(SeqCst), i);
        fault(0);
        assert_eq!(stamp(&input), was);
        assert_eq!(s.revision(), r);
        assert!(s.can_undo());
        if i < 3 {
            assert!(matches!(result, Err(CreateError::NotCreated(_))));
            assert_eq!(count(root), n);
            assert!(!d.exists());
            assert!(s.unsaved() && !s.has_bound_copy());
            assert_eq!(s.directory(), input);
        } else {
            assert!(matches!(result, Err(CreateError::CreatedButUnsynced(_))));
            assert!(!s.unsaved() && s.has_bound_copy());
            assert_eq!(s.directory(), d);
            assert_eq!(
                open(&d).0.maps()[&map].dungeon().records(),
                s.map().dungeon().records()
            );
            let initial = stamp(&d);
            make(&mut s, 3, 1, 11);
            let pending = s.revision();
            fault(1);
            let early = s.save_inside_copy();
            assert_eq!(SYNC.load(SeqCst), 1);
            fault(0);
            assert!(matches!(early,Err(CopySaveError::NotSaved(e)) if e.raw_os_error()==Some(5)));
            assert_eq!(stamp(&d), initial);
            assert_eq!(count(&d), 1);
            assert!(s.unsaved() && s.can_undo());
            assert_eq!(pending, s.revision());
            fault(2);
            let late = s.save_inside_copy();
            assert_eq!(SYNC.load(SeqCst), 2);
            fault(0);
            assert_eq!(late.unwrap().unwrap().raw_os_error(), Some(5));
            assert_eq!(count(&d), 1);
            assert!(!s.unsaved() && s.can_undo());
            assert_eq!(pending, s.revision());
            assert_eq!(
                open(&d).0.maps()[&map].dungeon().records(),
                s.map().dungeon().records()
            );
            make(&mut s, 4, 1, 12);
            assert!(s.save_inside_copy().unwrap().is_none());
            assert_eq!(stamp(&input), was);
        }
    }
    let d = root.join("during");
    publish(&doc("Hare", 4), &d);
    let mut s = closed(&d);
    let outside = text(&d).replace("Hare", "Bear").into_bytes();
    assert_ne!(outside, stamp(&d).5);
    *LATE.lock().unwrap() = Some((d.join(DOC), outside.clone()));
    fault(0);
    conflict(&mut s, &d);
    assert_eq!(SYNC.load(SeqCst), 1);
    assert!(LATE.lock().unwrap().is_none());
    assert_eq!(stamp(&d).5, outside);
    assert_eq!(count(&d), 1);
    assert_eq!(open(&d).0.maps()[&MapId(1)].name, "Bear");
    println!("faults: injected EIO at 3 creation + 2 in-copy sync points, verified failed/visible state, undo and next Save; genuine ordinary external edit at staging sync refused without losing either revision");
}
fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap());
    fs::create_dir(&root).unwrap();
    let first = root.join("v1");
    seed(
        &first,
        include_str!("../../fixtures/cardinal-project-v1.json"),
    );
    ro(&first);
    let before = stamp(&first);
    let s = Session::open(&first, None).unwrap();
    assert!(!s.has_bound_copy() && !s.needs_copy());
    assert_eq!(s.map_id(), MapId(9));
    let map = s.map().dungeon();
    assert_eq!(map.floors()[&NodeId(23)].level.tenths(), 40);
    assert_eq!(map.records().transitions.len(), 2);
    assert_eq!(map.records().boundaries.len(), 2);
    assert_eq!(stamp(&first), before);
    for t in -327680..=327670 {
        let e = height(t);
        assert_eq!(e.rounded_level() as i32, (t as f64 / 10.).round() as i32);
        assert_eq!(
            editor_model::editable_elevation(e),
            (-120..=120).contains(&t)
        );
        assert_eq!(e.to_string().parse::<Elevation>().unwrap(), e);
    }
    println!("legacy: read-only v1 fixture, door, wall, explicit links preserved; display/parse, editable range and band checked at 655351 ticks");
    pairs(&root);
    markers(&root);
    create(&root);
    brushes(&root);
    conflicts(&root);
    faults(&root);
    assert_eq!(stamp(&first), before);
}
