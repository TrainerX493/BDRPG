//! Linux-only, standalone R1 checks. Use an empty disposable directory.
//! Build from the repo root with run.sh. No other writer or external processes are used.
use bdrpg::{
    dungeon::{Dungeon, Edit, NodeId},
    project::{canonical_records, MapId, Project},
    spatial::Elevation,
    storage::{create_project, CreateError},
};
use editor_model::Session;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

fn input(root: &Path, name: &str, s: &str) -> PathBuf {
    let dir = root.join(name);
    fs::create_dir(&dir).unwrap();
    let mut file = fs::File::create_new(dir.join("project.json")).unwrap();
    file.write_all(s.as_bytes()).unwrap();
    dir
}

fn read(root: &Path) -> String {
    fs::read_to_string(root.join("project.json")).unwrap()
}

fn exact() {
    for t in -327680..=327670 {
        let e = Elevation::from_tenths(t).unwrap();
        let text = e.to_string();
        assert_eq!(e, text.parse().unwrap());
        assert_eq!(
            e.whole_level().map(i32::from),
            (t % 10 == 0).then_some(t / 10)
        );
        assert_eq!(
            i32::from(e.rounded_level()),
            ((t as f64) / 10.).round() as i32
        );
    }
    for s in [
        "-32768.1",
        "32767.1",
        "0.01",
        "-0.00",
        "nan",
        "1e0",
        "--0.4",
        "2147483648.0",
    ] {
        assert!(s.parse::<Elevation>().is_err());
    }
    println!("PASS all 655351 signed ticks (parse, display, whole, color) and malformed controls");
}

const V3: &str = r#"{
 "format":"bendy-dungeon-project","project_version":1,
 "last_map_id":18446744073709551615,
 "metadata":{"tiny":-3.14e-10000, "ext": [1e9200, "\u2603", -0.0]},
 "maps":[
 {"metadata":{"vendor": 184467440737095516161, "text": "\u03ba"},
  "records":{
   "spatial":{"smooth_uphill":[18446744073709551615,0],
     "allocations":{"nodes":18446744073709551615,"boundaries":120,"transitions":9007199254740993},
     "dimensions":[2000,3000,200,251,1200,2200,250,1650,1800,500,150],
     "exterior_walls":false,"stair_runs":[31],
     "layout":{"subdivisions":4,"last_surface_id":20,"last_anchor_id":44,
       "surfaces":[[10,{"min":[8,0],"max":[12,4],"level_tenths":-1}]],
       "anchors":[[40,{"owner":{"custom":10},"offset":[3,1]}],[44,{"owner":{"floor":0},"offset":[0,4]}]]}
   },
   "start":0,
   "floors":[[0,{"x":0,"z":0,"level_tenths":-327679}],[18446744073709551615,{"x":1,"z":1,"level_tenths":327669}]],
   "transitions":[{"id":31,"from":0,"to":18446744073709551615,"kind":"stair"}],
   "boundaries":[{"floor":0,"side":"north","boundary":{"id":100,"kind":"wall"}}]
  },
  "id":9007199254740993,"name":"Limits","cardinal_version":3
 }]
}"#;

fn mixed(root: &Path) {
    let src = input(root, "v3", V3);
    let (mut p, v3) = Project::open_with_source(&src).unwrap();
    let id = MapId(9007199254740993);
    let d = p.maps()[&id].dungeon();
    assert!(v3 && p.requires_v3());
    assert_eq!(d.start(), Some(NodeId(0)));
    assert_eq!(d.next_node_id(), None);
    assert_eq!(d.next_transition_id().unwrap().0, 9007199254740994);
    assert_eq!(d.floors()[&NodeId(0)].level.tenths(), -327679);
    assert_eq!(d.floors()[&NodeId(u64::MAX)].level.tenths(), 327669);
    assert!(d.smooth_uphill(NodeId(u64::MAX)) && d.smooth_uphill(NodeId(0)));
    assert!(serde_json::to_vec(&d.records()).is_err());
    let visible = serde_json::to_vec(&canonical_records(d)).unwrap();
    let revision = d.records();
    p.edit_map(id, &[Edit::SetSmoothUphill(NodeId(0), false)])
        .unwrap();
    assert_ne!(
        serde_json::to_vec(&canonical_records(p.maps()[&id].dungeon())).unwrap(),
        visible
    );
    assert!(p.undo_map(id));
    assert_eq!(
        serde_json::to_vec(&canonical_records(p.maps()[&id].dungeon())).unwrap(),
        visible
    );
    assert!(p.add_map("full".into(), Dungeon::default()).is_err());
    let out = root.join("large");
    p.create_new(&out).unwrap();
    let bytes = read(&out);
    assert_eq!(read(&src), V3);
    for token in [
        r#"{"tiny":-3.14e-10000, "ext": [1e9200, "\u2603", -0.0]}"#,
        r#"{"vendor": 184467440737095516161, "text": "\u03ba"}"#,
    ] {
        assert!(bytes.contains(token));
    }
    let reopened = Project::open(&out).unwrap();
    assert_eq!(reopened.maps()[&id].dungeon().records(), revision);
    println!("PASS exact max/zero IDs, opaque numbers and escapes, floor and custom anchors, explicit stair, boundary, provenance, dormant flags, capture records, undo");
    let invalid = [
        ("\"cardinal_version\":3", "\"cardinal_version\":2"),
        (
            "\"cardinal_version\":3",
            "\"cardinal_version\":3,\"cardinal_version\":2",
        ),
        ("\"cardinal_version\":3", "\"cardinal_version\":4"),
        ("\"project_version\":1", "\"project_version\":1.0"),
        (
            "\"last_map_id\":18446744073709551615",
            "\"last_map_id\":18446744073709551616",
        ),
        ("\"level_tenths\":-1", "\"level_tenths\":-1,\"level\":-1"),
        ("\"level_tenths\":-1", "\"level_tenths\":-1.0"),
        ("\"level_tenths\":-1", "\"level_tenths\":-327681"),
        (
            "\"level_tenths\":-1",
            "\"level_tenths\":-1,\"level_\\u0074enths\":-1",
        ),
        ("\"level_tenths\":327669", "\"level\":32767"),
        ("\"level_tenths\":327669", "\"level_tenths\":327671"),
        ("\"level_tenths\":327669", "\"level_tenths\":1e0"),
        ("\"start\":0,", ""),
        ("\"start\":0", "\"start\":1"),
        (
            "\"smooth_uphill\":[18446744073709551615,0]",
            "\"smooth_uphill\":[0,0]",
        ),
        (
            "\"smooth_uphill\":[18446744073709551615,0]",
            "\"smooth_uphill\":[0,1]",
        ),
        (
            "\"smooth_uphill\":[18446744073709551615,0]",
            "\"smooth_uphill\":null",
        ),
        ("\"stair_runs\":[31]", "\"stair_runs\":[31,31]"),
        ("\"boundaries\":120", "\"boundaries\":99"),
        ("\"last_anchor_id\":44", "\"last_anchor_id\":43"),
        ("\"offset\":[3,1]", "\"offset\":[5,1]"),
        (
            "\"nodes\":18446744073709551615",
            "\"nodes\":18446744073709551614",
        ),
        ("\"transitions\":9007199254740993", "\"transitions\":null"),
        (
            "\"transitions\":9007199254740993",
            "\"other\":9007199254740993",
        ),
    ];
    for (i, (a, b)) in invalid.iter().enumerate() {
        let changed = V3.replacen(a, b, 1);
        assert_ne!(changed, V3);
        let name = format!("rejection-{i}");
        assert!(
            Project::open(&input(root, &name, &changed)).is_err(),
            "{i} unexpectedly accepted"
        );
    }
    println!(
        "PASS {} malformed or ambiguous inputs rejected",
        invalid.len()
    );
}

fn positional(root: &Path) {
    let v1 = r#"["bendy-dungeon-project",1,1,[[1,"Old",1,[[[42,[0,1,-32768]]],[],[],42]]]]"#;
    let p1 = Project::open(&input(root, "v1", v1)).unwrap();
    assert_eq!(
        p1.maps()[&MapId(1)].dungeon().floors()[&NodeId(42)]
            .level
            .tenths(),
        -327680
    );
    let v2 = r#"["bendy-dungeon-project",1,2,[
      [1,"Old",2,[[[42,[0,1,32767]]],[],[],42,[[44,100,100],[2000,3000,200,250,1200,2200,250,1650,1800,500,150],false,[],[4,5,0,[[3,[[4,0],[8,4],-32768]]],[]]]]],
      [2,"Lower",2,[[[1,[0,0,-1]]],[],[],1,[[2,0,0],[2000,3000,200,250,1200,2200,250,1650,1800,500,150],true,[],[4,0,0,[],[]]]]]
    ]]"#;
    let src = input(root, "v2", v2);
    let mut s = Session::open(&src, Some(MapId(2))).unwrap();
    let d = s.project().maps()[&MapId(1)].dungeon();
    assert_eq!(d.floors()[&NodeId(42)].level.tenths(), 327670);
    assert_eq!(
        d.records().spatial.unwrap().layout.surfaces[0]
            .1
            .level
            .tenths(),
        -327680
    );
    assert!(!s.needs_copy());
    assert!(s.set_smooth_uphill(NodeId(1), true).unwrap());
    assert!(s.needs_copy());
    assert!(s.open_map(MapId(1)));
    assert!(!s.editable());
    assert!(s.open_map(MapId(2)));
    assert!(s.undo() && !s.needs_copy() && !s.unsaved());
    assert!(s.redo() && s.needs_copy());
    s.elevation = "-0.4".parse().unwrap();
    s.begin_stroke((1.5, 0.5));
    assert!(s.finish_stroke().unwrap());
    assert_eq!(s.map().dungeon().floors()[&NodeId(3)].level.tenths(), -4);
    let checkpoint = s.map().dungeon().records();
    let revision = s.revision();
    let taken = root.join("occupied");
    fs::create_dir(&taken).unwrap();
    assert!(matches!(
        s.create_copy(&taken),
        Err(CreateError::NotCreated(_))
    ));
    assert!(s.unsaved() && s.can_undo());
    assert_eq!(s.directory(), src);
    assert_eq!(s.revision(), revision);
    assert_eq!(s.map().dungeon().records(), checkpoint);
    let out = root.join("mixed");
    s.create_copy(&out).unwrap();
    assert_eq!(read(&src), v2);
    assert!(!s.unsaved() && s.needs_copy());
    assert_eq!(s.directory(), out);
    let file: serde_json::Value = serde_json::from_str(&read(&out)).unwrap();
    for i in 0..=1 {
        assert_eq!(file["maps"][i]["cardinal_version"], 2 + i);
        assert_eq!(
            file["maps"][i]["records"],
            serde_json::to_value(canonical_records(
                s.project().maps()[&MapId((i + 1) as u64)].dungeon()
            ))
            .unwrap()
        );
    }
    let r = Session::open(&out, Some(MapId(2))).unwrap();
    assert_eq!(r.map().dungeon().records(), checkpoint);
    assert_eq!(r.compiled().ramps()[&NodeId(1)].to, NodeId(3));
    assert!(s.undo() && s.undo());
    assert!(!s.project().requires_v3() && s.needs_copy());
    assert!(s.redo() && s.redo() && !s.unsaved());
    let wrong = v2.replace("[4,0,0,[],[]]]", "[4,0,0,[],[]],[1]]");
    assert_ne!(wrong, v2);
    assert!(Project::open(&input(root, "extra-column", &wrong)).is_err());
    println!("PASS positional v1/v2 extrema and units, mixed writer, selected map, retired ID, undo/redo, exact reopen, occupied target refusal, extra v2 column rejected");
}

fn no_partial(root: &Path) {
    let base = root.join("publication");
    fs::create_dir(&base).unwrap();
    let target = base.join("fresh");
    let result = create_project(&target, |w| {
        w.write_all(b"not complete")?;
        assert!(!target.try_exists()?);
        Err(io::Error::other("stop"))
    });
    assert!(matches!(result, Err(CreateError::NotCreated(_))));
    assert_eq!(fs::read_dir(&base).unwrap().count(), 0);
    let result = create_project(&target, |w| {
        w.write_all(b"not complete")?;
        assert!(!target.try_exists()?);
        std::os::unix::fs::symlink("no-such-target", &target)?;
        w.write_all(b"!")
    });
    assert!(matches!(result, Err(CreateError::NotCreated(_))));
    assert_eq!(fs::read_link(&target).unwrap(), Path::new("no-such-target"));
    assert_eq!(fs::read_dir(&base).unwrap().count(), 1);
    println!("PASS encoding abort and late dangling-link collision: no partial target, no fallback, no stage left behind");
}

fn replay(root: &Path, fixture: &Path) {
    let src = input(root, "legacy-lane", &read(fixture));
    let mut s = Session::open(&src, None).unwrap();
    for (ticks, z) in [(0, 0), (6, -1), (12, -2), (0, 1), (0, 2)] {
        s.elevation = Elevation::from_tenths(ticks).unwrap();
        s.begin_stroke((0.5, z as f32 + 0.5));
        assert!(s.finish_stroke().unwrap());
    }
    assert!(s.set_start(NodeId(1)).unwrap());
    for i in [1, 2] {
        assert!(s.set_smooth_uphill(NodeId(i), true).unwrap());
    }
    let target = root.join("fresh-lane");
    s.create_copy(&target).unwrap();
    assert_eq!(read(&src), read(fixture));
    let reopen = Session::open(&target, None).unwrap();
    assert_eq!(reopen.map().dungeon(), s.map().dungeon());
    assert_eq!(reopen.compiled().ramps().len(), 2);
    println!("PASS five-tile evidence replay through Session, unchanged synthetic source, two ramps reopened");
}

static FAIL_SYNC: AtomicUsize = AtomicUsize::new(0);
static FAIL_RENAME: AtomicUsize = AtomicUsize::new(0);
static SYNCS: AtomicUsize = AtomicUsize::new(0);
static RENAMES: AtomicUsize = AtomicUsize::new(0);
extern "C" {
    fn __real_fsync(fd: i32) -> i32;
    fn __real_renameat2(a: i32, b: *const i8, c: i32, d: *const i8, flags: u32) -> i32;
    fn __errno_location() -> *mut i32;
}
// Executable-local doubles for this single-threaded binary only, Linux x86_64.
#[no_mangle]
unsafe extern "C" fn __wrap_fsync(fd: i32) -> i32 {
    if SYNCS.fetch_add(1, SeqCst) + 1 == FAIL_SYNC.load(SeqCst) {
        *__errno_location() = 5; // EIO
        return -1;
    }
    __real_fsync(fd)
}
#[no_mangle]
unsafe extern "C" fn __wrap_renameat2(
    a: i32,
    b: *const i8,
    c: i32,
    d: *const i8,
    flags: u32,
) -> i32 {
    if RENAMES.fetch_add(1, SeqCst) + 1 == FAIL_RENAME.load(SeqCst) {
        *__errno_location() = 95; // EOPNOTSUPP
        return -1;
    }
    __real_renameat2(a, b, c, d, flags)
}
fn faults(root: &Path, fixture: &Path) {
    for (sync, rename) in [(1, 0), (2, 0), (3, 0), (0, 1), (0, 2)] {
        let dir = root.join(format!("fault-{sync}-{rename}"));
        fs::create_dir(&dir).unwrap();
        let src = input(&dir, "source", &read(fixture));
        let mut s = Session::open(&src, None).unwrap();
        s.elevation = "-0.6".parse().unwrap();
        s.begin_stroke((0.5, 0.5));
        assert!(s.finish_stroke().unwrap());
        assert!(s.set_smooth_uphill(NodeId(1), true).unwrap());
        let rev = s.revision();
        let data = s.map().dungeon().records();
        let dest = dir.join("copy");
        SYNCS.store(0, SeqCst);
        RENAMES.store(0, SeqCst);
        FAIL_SYNC.store(sync, SeqCst);
        FAIL_RENAME.store(rename, SeqCst);
        let result = s.create_copy(&dest);
        FAIL_SYNC.store(0, SeqCst);
        FAIL_RENAME.store(0, SeqCst);
        if sync == 3 {
            assert!(
                matches!(result, Err(CreateError::CreatedButUnsynced(_))),
                "{result:?}"
            );
            assert!(!s.unsaved());
            assert_eq!(s.directory(), dest);
            assert_eq!(
                Session::open(&dest, None)
                    .unwrap()
                    .map()
                    .dungeon()
                    .records(),
                data
            );
            assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        } else {
            assert!(
                matches!(result, Err(CreateError::NotCreated(_))),
                "{result:?}"
            );
            if rename > 0 {
                assert!(
                    matches!(result,Err(CreateError::NotCreated(e)) if e.kind()==io::ErrorKind::Unsupported)
                );
            }
            assert!(s.unsaved() && !dest.exists());
            assert_eq!(s.directory(), src);
            assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        }
        assert_eq!(read(&src), read(fixture));
        assert!(s.needs_copy() && s.can_undo());
        assert_eq!(s.revision(), rev);
        assert_eq!(s.map().dungeon().records(), data);
        println!("PASS simulated fault (sync {sync}, publish {rename}) observed syncs={} publishes={}, target={} dirty={}",SYNCS.load(SeqCst),RENAMES.load(SeqCst),dest.exists(),s.unsaved());
    }
}
fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let root = Path::new(&args[1]);
    fs::create_dir(root).unwrap();
    let fixture = Path::new(&args[2]);
    exact();
    mixed(root);
    positional(root);
    no_partial(root);
    replay(root, fixture);
    faults(root, fixture);
    // A valid Linux directory path close to PATH_MAX. Use redundant "./" instead of creating a deep tree.
    let src = input(root, "long-source", &read(fixture));
    let mut s = Session::open(&src, None).unwrap();
    s.elevation = "-0.6".parse().unwrap();
    s.begin_stroke((0.5, 0.5));
    assert!(s.finish_stroke().unwrap());
    let padding = "./".repeat((4090 - root.as_os_str().len() - 6) / 2);
    let target = root.join(format!("{padding}final"));
    let result = s.create_copy(&target);
    println!(
        "long copy dir len={} published={} dirty={} reopen={:?} canonical reopen={}",
        target.as_os_str().len(),
        result.is_ok(),
        s.unsaved(),
        Project::open(s.directory()).err().map(|e| e.kind()),
        Project::open(&root.join("final")).is_ok()
    );
}
