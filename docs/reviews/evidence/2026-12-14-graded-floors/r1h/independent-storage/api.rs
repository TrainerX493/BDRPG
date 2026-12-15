// Only synthetic directories, each made by this binary. Run on Linux as a non-root user.
use bdrpg::{
    dungeon::{Dungeon, Edit, NodeId},
    navigation::{LinkId, Traversal},
    project::{CopySaveError, MapId, Project, SavedCopy},
    spatial::{Cell, Elevation},
    storage::{create_project, CreateError},
};
use editor_model::Session;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::{
    fs::{self, File, Permissions},
    io::{self, Write},
    os::unix::fs::{symlink, MetadataExt, PermissionsExt},
    path::{Path, PathBuf},
    sync::{Arc, Barrier, Mutex},
};
const M: &str = "project.json";
fn text(p: &Path) -> String {
    fs::read_to_string(p.join(M)).unwrap()
}
fn meta(p: &Path) -> (u64, u64, u32, i64, i64) {
    let m = fs::symlink_metadata(p).unwrap();
    (m.dev(), m.ino(), m.mode(), m.mtime(), m.mtime_nsec())
}
fn snapshot(p: &Path) -> impl Eq + std::fmt::Debug {
    let mut entries: Vec<_> = fs::read_dir(p)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    entries.sort();
    (meta(p), meta(&p.join(M)), text(p), entries)
}
fn seed(p: &Path, s: &str) {
    fs::create_dir(p).unwrap();
    File::create_new(p.join(M))
        .unwrap()
        .write_all(s.as_bytes())
        .unwrap()
}
fn chmod(p: &Path, m: u32) {
    fs::set_permissions(p, Permissions::from_mode(m)).unwrap()
}
fn readonly(p: &Path) {
    chmod(&p.join(M), 0o400);
    chmod(p, 0o500)
}
fn level(n: i32) -> Elevation {
    Elevation::from_tenths(n).unwrap()
}
fn point(x: i32, z: i32, t: i32) -> Cell {
    Cell {
        x,
        z,
        level: level(t),
    }
}
fn document(name: &str, x: i32) -> Project {
    let mut p = Project::default();
    let d = Dungeon::default()
        .edited(&[
            Edit::Paint(NodeId(3), point(x, 7, -117)),
            Edit::SetSmoothUphill(NodeId(3), true),
        ])
        .unwrap();
    assert_eq!(p.add_map(name.into(), d).unwrap(), MapId(1));
    p
}
fn first(p: &Project, path: &Path) -> SavedCopy {
    let (b, w) = p.create_graded_copy(path).unwrap();
    assert!(w.is_none());
    b
}
fn open(path: &Path) -> (Project, SavedCopy) {
    let (p, v, b) = Project::open_with_copy(path).unwrap();
    assert!(v);
    (p, b.unwrap())
}
fn update(p: &mut Project, b: &mut SavedCopy, path: &Path, name: &str) {
    assert!(p.rename_map(MapId(1), name.into()));
    let old = meta(&path.join(M));
    assert!(p.save_inside_copy(b).unwrap().is_none());
    assert_ne!(old.1, meta(&path.join(M)).1);
    assert!(text(path).contains(&format!("\"name\": \"{name}\"")));
    assert_eq!(open(path).0.maps()[&MapId(1)].name, name)
}
fn mismatches(root: &Path) {
    let a = root.join("left");
    let b = root.join("right");
    let c = root.join("clone");
    let d = root.join("duplicate");
    let e = root.join("sibling");
    let mut docs = vec![
        document("Rill", 0),
        document("Ash", 9),
        document("Rill", 0),
        document("Rill", 1),
    ];
    let mut bindings: Vec<_> = docs
        .iter()
        .zip([&a, &b, &c, &d])
        .map(|(p, x)| first(p, x))
        .collect();
    assert_eq!(text(&a), text(&c));
    assert_ne!(text(&a), text(&d));
    bindings.push(first(&docs[0], &e));
    for x in [&a, &b, &c, &d, &e] {
        let (p, b) = open(x);
        docs.push(p);
        bindings.push(b);
    }
    let dirs = [&a, &b, &c, &d, &e];
    let snap = || dirs.map(|dir| snapshot(dir));
    let mut count = 0;
    for (i, p) in docs.iter().enumerate() {
        for (j, token) in bindings.iter_mut().enumerate() {
            if i == [0, 1, 2, 3, 0, 4, 5, 6, 7, 8][j] {
                continue;
            }
            let was = snap();
            assert!(
                matches!(p.save_inside_copy(token),Err(CopySaveError::NotSaved(err)) if err.kind()==io::ErrorKind::InvalidInput)
            );
            assert_eq!(was, snap());
            count += 1;
        }
    }
    assert_eq!(count, 80);
    let lock = File::open(&a).unwrap();
    lock.try_lock().unwrap();
    let was = snap();
    assert!(
        matches!(docs[1].save_inside_copy(&mut bindings[0]),Err(CopySaveError::NotSaved(e)) if e.kind()==io::ErrorKind::InvalidInput)
    );
    assert!(
        matches!(docs[0].save_inside_copy(&mut bindings[0]),Err(CopySaveError::NotSaved(e)) if e.kind()==io::ErrorKind::WouldBlock)
    );
    assert_eq!(snap(), was);
    drop(lock);
    docs.swap(0, 1);
    update(&mut docs[1], &mut bindings[0], &a, "Newer");
    assert_eq!(snapshot(&b), was[1]);
    update(&mut docs[1], &mut bindings[4], &e, "Other");
    update(&mut docs[0], &mut bindings[1], &b, "Ash B");
    update(&mut docs[6], &mut bindings[7], &c, "Reopen C");
    update(&mut docs[7], &mut bindings[8], &d, "Reopen D");
    let (mut fresh, mut f) = open(&a);
    assert!(docs[4].rename_map(MapId(1), "Stale".into()));
    let was = snap();
    for _ in 0..2 {
        assert!(matches!(
            docs[4].save_inside_copy(&mut bindings[5]),
            Err(CopySaveError::Changed)
        ));
        assert!(
            matches!(docs[4].save_inside_copy(&mut f),Err(CopySaveError::NotSaved(e)) if e.kind()==io::ErrorKind::InvalidInput)
        );
        assert_eq!(was, snap());
    }
    update(&mut fresh, &mut f, &a, "Fresh");
    println!("API: 80 foreign pairs plus busy and stale-model controls refused before publication; separate documents, exact duplicates and same names, moved owners, sibling copies and reopen checked.");
}
const V2: &str = r#"[2,"Plain",2,[[[1,[3,1,-32768]],[4,[4,1,32767]]],[],[],null,[[8,null,null],[2000,3000,200,250,1200,2200,250,1650,1800,500,150],true,[],[4,0,0,[],[]]]],{"n" : 1.0100e+501}]"#;
const V3: &str = r#"{"id":8,"name":"Row","cardinal_version":3,"metadata":[-0.000, "a\u0020b"],"records":{"floors":[[21,{"x":0,"z":1,"level_tenths":-11}]],"boundaries":[],"transitions":[],"start":21,"spatial":{"allocations":{"nodes":9007199254740997,"boundaries":null,"transitions":null},"dimensions":[2000,3000,200,250,1200,2200,250,1650,1800,500,150],"exterior_walls":true,"stair_runs":[],"layout":{"subdivisions":4,"last_surface_id":7,"last_anchor_id":0,"surfaces":[[7,{"min":[16,36],"max":[20,40],"level_tenths":29}]],"anchors":[]},"smooth_uphill":[21]}}}"#;
fn wire(rows: &str, m: &str) -> String {
    let tail = if m.is_empty() {
        "".to_owned()
    } else {
        format!(r#","created_copy":{m}"#)
    };
    format!(
        r#"{{"format":"bendy-dungeon-project","project_version":1,"last_map_id":11,"maps":[{rows}],"metadata":{{"large":18446744073709551618, "key":"\u00f1"}}{tail}}}"#
    )
}
fn formats(root: &Path) {
    let old = root.join("v1");
    seed(
        &old,
        &fs::read_to_string("fixtures/cardinal-project-v1.json").unwrap(),
    );
    readonly(&old);
    let before = snapshot(&old);
    let s = Session::open(&old, None).unwrap();
    assert!(!s.needs_copy() && !s.has_bound_copy());
    assert_eq!(s.map().dungeon().at(Cell::new(1, -1, 4)), Some(NodeId(23)));
    assert_eq!(before, snapshot(&old));
    let plain = root.join("v2");
    seed(&plain, &wire(V2, ""));
    readonly(&plain);
    let orig = snapshot(&plain);
    let mut s = Session::open(&plain, None).unwrap();
    for (id, v) in [(1, -327680), (4, 327670)] {
        assert_eq!(s.map().dungeon().floors()[&NodeId(id)].level.tenths(), v);
    }
    s.elevation = level(0);
    s.set_smooth_paint_default(true);
    assert!(!s.needs_copy() && !s.has_bound_copy() && !s.unsaved());
    for i in -121..=121 {
        let valid = (-120..=120).contains(&i);
        let pt = (0.5, 0.5);
        assert_eq!(s.preview_stroke_at(pt, level(i)).is_some(), valid);
        assert_eq!(s.would_change_at(pt, level(i)), valid);
        assert!(
            !s.needs_copy()
                && !s.has_bound_copy()
                && !s.unsaved()
                && !s.can_undo()
                && s.stroke().is_none()
        );
        assert_eq!(s.elevation.tenths(), 0);
    }
    assert!(s.set_smooth_uphill(NodeId(1), true).is_ok_and(|v| !v));
    let good = wire(V3, "1");
    for (i, bad) in [
        good.replace("\"level_tenths\":-11", "\"level\":-11"),
        good.replace("\"level_tenths\":29", "\"level_tenths\":327671"),
        good.replace("\"level_tenths\":-11", "\"level_tenths\":-11.0"),
        good.replace("{\"x\":0,\"z\":1,\"level_tenths\":-11}", "[0,1,-11]"),
        good.replace(
            "{\"min\":[16,36],\"max\":[20,40],\"level_tenths\":29}",
            "[[16,36],[20,40],29]",
        ),
        good.replace("\"smooth_uphill\":[21]", "\"smooth_uphill\":[21,21]"),
        good.replace("\"smooth_uphill\":[21]", "\"smooth_uphill\":[22]"),
        good.replace(",\"smooth_uphill\":[21]", ""),
        good.replace(
            "\"created_copy\":1",
            "\"created_copy\":1,\"created_copy\":1",
        ),
        good.replace("cardinal_version\":3", "cardinal_version\":4"),
        good.replace("project_version\":1", "project_version\":2"),
        wire(V2, "1"),
    ]
    .iter()
    .enumerate()
    {
        let p = root.join(format!("bad{i}"));
        seed(&p, bad);
        assert!(Session::open(&p, None).is_err(), "bad {i}");
        assert_eq!(&text(&p), bad);
    }
    for (j, rows) in [V3.to_owned(), format!("{V3},{V2}")].iter().enumerate() {
        for (i, token) in [
            "", "null", "\"1\"", "{}", "true", "1e0", "1.0", "0", "2", "[1]", "1",
        ]
        .iter()
        .enumerate()
        {
            let p = root.join(format!("marker-{j}-{i}"));
            seed(&p, &wire(rows, token));
            let before = snapshot(&p);
            let mut s = Session::open(&p, Some(MapId(8))).unwrap();
            let allowed = *token == "1" && j == 0;
            assert_eq!(s.has_bound_copy(), allowed);
            assert!(s.needs_copy());
            assert_eq!(
                s.map().dungeon().next_node_id(),
                Some(NodeId(9007199254740998))
            );
            assert!(s.rename_map(MapId(8), "Updated"));
            if allowed {
                assert!(s.save_inside_copy().unwrap().is_none());
                assert!(!s.unsaved());
            } else {
                assert!(s.save_inside_copy().is_err());
                assert_eq!(before, snapshot(&p));
                assert!(s.unsaved());
            }
            if i == 10 && j == 1 {
                let out = root.join("mixed");
                s.create_copy(&out).unwrap();
                let y = text(&out);
                for raw in [
                    r#"{"large":18446744073709551618, "key":"\u00f1"}"#,
                    r#"{"n" : 1.0100e+501}"#,
                    r#"[-0.000, "a\u0020b"]"#,
                    "9007199254740997",
                    "\"level_tenths\": 29",
                    "\"level_tenths\": -327680",
                ] {
                    assert!(y.contains(raw), "{raw}");
                }
                assert_eq!(y.matches("\"cardinal_version\": 3").count(), 2);
                assert_eq!(before, snapshot(&p));
                assert!(Session::open(&out, None).unwrap().has_bound_copy());
            }
        }
    }
    let lane = root.join("lane");
    for (i, t) in [0, 6, 12].into_iter().enumerate() {
        s.elevation = level(t);
        s.begin_stroke((i as f32 + 0.5, 0.5));
        assert!(s.finish_stroke().unwrap());
    }
    assert!(s.set_smooth_uphill(NodeId(11), false).unwrap());
    assert!(s.needs_copy() && !s.has_bound_copy());
    s.create_copy(&lane).unwrap();
    assert!(!s.unsaved() && s.can_undo() && s.smooth_paint_default());
    let mut t = Session::open(&lane, None).unwrap();
    assert!(!t.smooth_paint_default() && t.has_bound_copy());
    assert_eq!(
        t.map().dungeon().smooth_uphill_tiles().collect::<Vec<_>>(),
        [NodeId(9), NodeId(10)]
    );
    assert_eq!(t.compiled().smooth_runs().len(), 1);
    for (i, y) in [(9, 0.01875), (10, 0.16875), (11, 0.3)] {
        assert_eq!(t.compiled().standing_center(NodeId(i)).unwrap()[1], y);
    }
    for (a, b) in [(9, 10), (10, 11), (11, 10), (10, 9)] {
        let k = LinkId::Neighbor(NodeId(a), NodeId(b));
        assert_eq!(t.compiled().traversal(k), Some(&Traversal::Walk));
        let r = t.compiled().walk_route(k).unwrap();
        assert_eq!(
            r.points()[0],
            t.compiled().standing_center(NodeId(a)).unwrap()
        );
        assert_eq!(
            r.points().last().unwrap(),
            &t.compiled().standing_center(NodeId(b)).unwrap()
        );
    }
    let new = t.add_map("New").unwrap();
    t.set_smooth_paint_default(true);
    assert!(t.open_map(new));
    assert!(t.smooth_paint_default());
    t.elevation = level(-4);
    t.begin_stroke((2.5, 1.5));
    t.set_smooth_paint_default(false);
    assert!(t.finish_stroke().unwrap());
    assert!(t.map().dungeon().smooth_uphill(NodeId(1)));
    assert!(t.undo());
    assert!(t.map().dungeon().floors().is_empty());
    assert!(t.redo());
    t.save_inside_copy().unwrap();
    assert!(open(&lane).0.maps()[&new]
        .dungeon()
        .smooth_uphill(NodeId(1)));
    assert_eq!(orig, snapshot(&plain));
    for _ in 0..4 {
        assert!(s.undo());
    }
    assert!(!s.project().requires_v3() && s.has_bound_copy() && s.needs_copy());
    assert!(matches!(s.save_inside_copy(), Err(CopySaveError::Changed)));
    let wholecopy = root.join("whole");
    let mut u = Session::open(&plain, None).unwrap();
    u.elevation = level(0);
    u.set_smooth_paint_default(true);
    u.begin_stroke((0.5, 0.5));
    assert!(u.finish_stroke().unwrap());
    u.create_copy(&wholecopy).unwrap();
    assert!(u.undo() && !u.project().requires_v3());
    u.save_inside_copy().unwrap();
    assert!(u.can_redo());
    let mut w = Session::open(&wholecopy, None).unwrap();
    assert!(w.has_bound_copy() && !w.project().requires_v3());
    assert_eq!(w.map().dungeon().next_node_id(), Some(NodeId(10)));
    assert!(w.rename_map(MapId(2), "Still marked"));
    w.save_inside_copy().unwrap();
    assert!(text(&wholecopy).contains("\"created_copy\": 1"));
    w.create_copy(&root.join("whole-as")).unwrap();
    assert!(!w.needs_copy() && !w.has_bound_copy());
    assert!(!text(w.directory()).contains("created_copy"));
    assert_eq!(orig, snapshot(&plain));
    println!("Wire: read-only v1/v2, 243 exact preview cases, 12 malformed, 22 marker inputs, mixed metadata, retired IDs, shared preference, saved 3-stop lane, brush reset, whole-only Save and fresh export checked.");
}

// Linker helpers affect only this process's disposable Linux test folders.
static FAIL: AtomicUsize = AtomicUsize::new(0);
static CHANGE: Mutex<Option<PathBuf>> = Mutex::new(None);
extern "C" {
    fn __real_fsync(fd: i32) -> i32;
    fn __errno_location() -> *mut i32;
}
#[no_mangle]
unsafe extern "C" fn __wrap_fsync(fd: i32) -> i32 {
    if let Some(p) = CHANGE.lock().unwrap().take() {
        let off = fs::read_to_string(&p).unwrap().replace("Rill", "Drip");
        fs::write(p, off).unwrap();
    }
    if FAIL.load(SeqCst) > 0 && FAIL.fetch_sub(1, SeqCst) == 1 {
        *__errno_location() = 5;
        return -1;
    }
    __real_fsync(fd)
}
fn failure(root: &Path) {
    let origin = root.join("v2");
    let original = snapshot(&origin);
    let mut maker = Session::open(&origin, None).unwrap();
    maker.elevation = level(-1);
    maker.begin_stroke((1.5, 0.5));
    assert!(maker.finish_stroke().unwrap());
    for n in 1..=3 {
        let p = root.join(format!("create-{n}"));
        FAIL.store(n, SeqCst);
        let v = maker.create_copy(&p);
        assert_eq!(FAIL.load(SeqCst), 0);
        if n < 3 {
            assert!(matches!(v,Err(CreateError::NotCreated(e)) if e.raw_os_error()==Some(5)));
            assert!(!p.exists() && maker.unsaved() && !maker.has_bound_copy());
            assert_eq!(maker.directory(), origin);
        } else {
            assert!(
                matches!(v,Err(CreateError::CreatedButUnsynced(e)) if e.raw_os_error()==Some(5))
            );
            assert!(maker.has_bound_copy() && !maker.unsaved());
            assert_eq!(maker.directory(), p);
            assert_eq!(
                open(&p).0.maps()[&MapId(2)].dungeon(),
                maker.map().dungeon()
            );
        }
    }
    let copy = maker.directory().to_owned();
    let before = text(&copy);
    for bad in ["existing", "file", "link", "missing/new", "deny", "long"] {
        let mut p = root.join(bad);
        match bad {
            "existing" => fs::create_dir(&p).unwrap(),
            "file" => fs::write(&p, "unchanged").unwrap(),
            "link" => symlink(root.join("absent"), &p).unwrap(),
            "deny" => {
                fs::create_dir(&p).unwrap();
                chmod(&p, 0o500);
                p = p.join("child");
            }
            "long" => {
                p = root.join(format!(
                    "{}G",
                    "./".repeat((4088 - root.as_os_str().len()) / 2)
                ));
                assert!(p.as_os_str().len() < 4096 && p.join(M).as_os_str().len() >= 4096);
            }
            _ => {}
        }
        assert!(matches!(
            maker.create_copy(&p),
            Err(CreateError::NotCreated(_))
        ));
        assert_eq!(maker.directory(), copy);
        assert!(maker.has_bound_copy() && !maker.unsaved());
    }
    assert!(!root.join("G").exists());
    assert_eq!(fs::read_to_string(root.join("file")).unwrap(), "unchanged");
    assert_eq!(
        fs::read_link(root.join("link")).unwrap(),
        root.join("absent")
    );
    let late = root.join("occupied-late");
    let race = create_project(&late, |w| {
        assert!(!late.exists());
        w.write_all(b"pending")?;
        assert!(!late.exists());
        fs::create_dir(&late)?;
        fs::write(late.join("pin"), "not ours")
    });
    assert!(matches!(race, Err(CreateError::NotCreated(_))));
    assert!(!late.join(M).exists());
    assert_eq!(fs::read_to_string(late.join("pin")).unwrap(), "not ours");
    let partial = root.join("partial");
    assert!(create_project(&partial, |w| {
        w.write_all(b"{")?;
        Err(io::Error::other("interrupted"))
    })
    .is_err());
    assert!(!partial.exists());
    assert!(fs::read_dir(root).unwrap().all(|e| !e
        .unwrap()
        .file_name()
        .to_string_lossy()
        .starts_with(".bdrpg-")));
    let p = maker.directory().join(M);
    let m = meta(&p);
    assert!(maker.rename_map(MapId(2), "Rill"));
    for n in 1..=2 {
        FAIL.store(n, SeqCst);
        let outcome = maker.save_inside_copy();
        assert_eq!(FAIL.load(SeqCst), 0);
        if n == 1 {
            assert!(matches!(outcome,Err(CopySaveError::NotSaved(e)) if e.raw_os_error()==Some(5)));
            assert!(maker.unsaved());
            assert_eq!(text(&copy), before);
            assert_eq!(meta(&p), m);
        } else {
            assert_eq!(outcome.unwrap().unwrap().raw_os_error(), Some(5));
            assert!(!maker.unsaved());
            assert_ne!(meta(&p).1, m.1);
            assert_eq!(open(&copy).0.maps()[&MapId(2)].name, "Rill");
        }
        assert_eq!(fs::read_dir(&copy).unwrap().count(), 1);
    }
    maker.begin_stroke((2.5, 0.5));
    assert!(maker.finish_stroke().unwrap());
    assert!(maker.save_inside_copy().unwrap().is_none());
    let n = meta(&p);
    let expected = text(&copy).replace("Rill", "Drip");
    *CHANGE.lock().unwrap() = Some(p.clone());
    maker.begin_stroke((3.5, 0.5));
    assert!(maker.finish_stroke().unwrap());
    for _ in 0..2 {
        assert!(matches!(
            maker.save_inside_copy(),
            Err(CopySaveError::Changed)
        ));
        assert_eq!(text(&copy), expected);
        assert_eq!(meta(&p).1, n.1);
        assert!(maker.unsaved() && maker.can_undo());
        assert_eq!(fs::read_dir(&copy).unwrap().count(), 1);
    }
    assert_eq!(Session::open(&copy, None).unwrap().map().name, "Drip");
    assert_eq!(original, snapshot(&origin));
    println!("Publishing: 6 invalid destinations, collision after encoding, partial encoder, 5 simulated sync errors, real in-place late drift at staging sync, preserved dirty state and reusable warning baselines.");
}
fn conflicts(root: &Path) {
    for op in [
        "drift",
        "identical",
        "folder",
        "gone",
        "blocked",
        "link",
        "unwritable",
    ] {
        let copy = root.join(format!("conflict-{op}"));
        let p = copy.join(M);
        let prior = root.join(format!("prior-{op}"));
        let _b = first(&document("Rill", 2), &copy);
        let sentinel = copy.join(".bdrpg-copy-0-0.tmp");
        fs::write(&sentinel, "old stage").unwrap();
        let mut s = Session::open(&copy, None).unwrap();
        let original = text(&copy);
        let n = meta(&p);
        s.elevation = level(1);
        s.begin_stroke((2.5, 1.5));
        assert!(s.finish_stroke().unwrap());
        let dirty = s.map().dungeon().clone();
        let rev = s.revision();
        match op {
            "drift" => {
                let mut f = File::options().write(true).open(&p).unwrap();
                let time = f.metadata().unwrap().modified().unwrap();
                f.write_all(original.replace("Rill", "Gill").as_bytes())
                    .unwrap();
                f.set_modified(time).unwrap();
                assert_eq!(meta(&p), n);
            }
            "identical" => {
                fs::rename(&p, &prior).unwrap();
                fs::write(&p, &original).unwrap();
                assert_ne!(meta(&p).1, n.1);
            }
            "folder" => {
                fs::rename(&copy, &prior).unwrap();
                fs::create_dir(&copy).unwrap();
                for e in [M, ".bdrpg-copy-0-0.tmp"] {
                    fs::rename(prior.join(e), copy.join(e)).unwrap();
                }
                assert_eq!(meta(&p), n);
            }
            "gone" => fs::rename(&p, &prior).unwrap(),
            "blocked" => {
                chmod(&p, 0);
                assert!(fs::read(&p).is_err());
            }
            "link" => {
                fs::rename(&p, &prior).unwrap();
                symlink(&prior, &p).unwrap();
            }
            "unwritable" => chmod(&copy, 0o500),
            _ => unreachable!(),
        }
        let identity = fs::symlink_metadata(&p).ok().map(|m| m.ino());
        let pre = fs::read(&p).ok();
        for _ in 0..2 {
            let result = s.save_inside_copy();
            if op == "unwritable" {
                assert!(
                    matches!(result,Err(CopySaveError::NotSaved(e)) if e.kind()==io::ErrorKind::PermissionDenied)
                );
            } else {
                assert!(matches!(result, Err(CopySaveError::Changed)));
            }
            assert_eq!(s.map().dungeon(), &dirty);
            assert!(s.unsaved() && s.can_undo());
            assert_eq!(s.revision(), rev);
            assert_eq!(fs::read(&p).ok(), pre);
            assert_eq!(fs::symlink_metadata(&p).ok().map(|m| m.ino()), identity);
        }
        if op == "blocked" {
            chmod(&p, 0o600);
            assert_eq!(text(&copy), original);
        }
        if ["gone", "link", "identical"].contains(&op) {
            assert_eq!(fs::read_to_string(&prior).unwrap(), original);
        }
        assert_eq!(fs::read_to_string(sentinel).unwrap(), "old stage");
        assert!(s.undo() && s.unsaved());
        assert_eq!(s.map().dungeon().next_node_id(), Some(NodeId(5)));
        assert_eq!(s.map().dungeon().floors().len(), 1);
        assert!(s.redo() && s.unsaved());
        assert_eq!(s.map().dungeon(), &dirty);
        if op == "drift" {
            let mut fresh = Session::open(&copy, None).unwrap();
            assert_eq!(fresh.map().name, "Gill");
            fresh.rename_map(MapId(1), "Fresh");
            fresh.save_inside_copy().unwrap();
            assert_eq!(open(&copy).0.maps()[&MapId(1)].name, "Fresh");
        }
    }
    let p = root.join("concurrent");
    let _b = first(&document("Rill", 3), &p);
    let gate = Arc::new(Barrier::new(2));
    let jobs = ["A", "B"].map(|name| {
        let (mut doc, mut b) = open(&p);
        let g = gate.clone();
        std::thread::spawn(move || {
            assert!(doc.rename_map(MapId(1), name.into()));
            g.wait();
            match doc.save_inside_copy(&mut b) {
                Ok(None) => Some(name),
                Err(CopySaveError::Changed) => None,
                Err(CopySaveError::NotSaved(e)) if e.kind() == io::ErrorKind::WouldBlock => None,
                other => panic!("{other:?}"),
            }
        })
    });
    let wins = jobs
        .into_iter()
        .filter_map(|j| j.join().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(wins.len(), 1);
    assert_eq!(open(&p).0.maps()[&MapId(1)].name, wins[0]);
    println!("Identity: 7 refusal classes twice, including same inode/length/time drift, same-bytes file, changed folder with same file, permission failures, missing and symlink. Stale staging untouched; exactly one cooperating winner.");
}

static SWAP: Mutex<Option<(PathBuf, PathBuf)>> = Mutex::new(None);
static ON_READ: AtomicUsize = AtomicUsize::new(0);
extern "C" {
    fn __real_read(fd: i32, data: *mut u8, n: usize) -> isize;
}
#[no_mangle]
unsafe extern "C" fn __wrap_read(fd: i32, data: *mut u8, n: usize) -> isize {
    let done = __real_read(fd, data, n);
    if done > 0 && ON_READ.swap(0, SeqCst) == 1 {
        let (from, to) = SWAP.lock().unwrap().take().unwrap();
        fs::rename(from, to).unwrap();
    }
    done
}
fn read_window(root: &Path) {
    let dir = root.join("open-window");
    let other = root.join("incoming");
    let _ = first(&document("Read", 7), &dir);
    let _ = first(&document("Next", 9), &other);
    let before = text(&dir);
    let changed = text(&other);
    let file = dir.join(M);
    fs::hard_link(&file, root.join("read-original")).unwrap();
    *SWAP.lock().unwrap() = Some((other.join(M), file.clone()));
    ON_READ.store(1, SeqCst);
    let (p, is_v3, token) = Project::open_with_copy(&dir).unwrap();
    assert_eq!(ON_READ.load(SeqCst), 0);
    assert_eq!(p.maps()[&MapId(1)].name, "Read");
    assert!(is_v3 && token.is_none());
    assert_eq!(text(&dir), changed);
    assert_eq!(
        fs::read_to_string(root.join("read-original")).unwrap(),
        before
    );
    let (mut q, mut token) = open(&dir);
    assert_eq!(q.maps()[&MapId(1)].name, "Next");
    update(&mut q, &mut token, &dir, "New baseline");
    println!("Open: real replacement after reading original bytes withheld binding; deliberate reopen read and updated the new baseline.");
}

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap());
    fs::create_dir(&root).unwrap();
    mismatches(&root);
    formats(&root);
    failure(&root);
    conflicts(&root);
    read_window(&root);
}
