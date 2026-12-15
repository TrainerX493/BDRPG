//! Independent Linux control: only the two fresh synthetic copies created here are used.
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::project::{CopySaveError, MapId, Project};
use bdrpg::spatial::{Cell, Elevation};
use std::fs;
use std::path::{Path, PathBuf};

fn model(name: &str, x: i32) -> Project {
    let tile = Cell { x, z: 2, level: Elevation::from_tenths(7).unwrap() };
    let mut project = Project::default();
    let map = Dungeon::default().edited(&[Edit::Paint(NodeId(21), tile)]).unwrap();
    assert_eq!(project.add_map(name.into(), map).unwrap(), MapId(1));
    project
}

fn manifest(dir: &Path) -> Vec<u8> {
    fs::read(dir.join("project.json")).unwrap()
}

fn name(dir: &Path) -> String {
    Project::open(dir).unwrap().maps()[&MapId(1)].name.clone()
}

fn observe(case: &str, path: &Path, initial: &[u8], proposed: &str, ok: bool) {
    let changed = manifest(path) != initial;
    let actual = name(path);
    assert_eq!(ok, changed);
    assert_eq!(ok, actual == proposed);
    println!("{case}: accepted={ok} changed={changed} name={actual}");
}

fn main() {
    let root = PathBuf::from(std::env::args_os().nth(1).unwrap());
    fs::create_dir(&root).unwrap();
    let (a, b) = (root.join("A"), root.join("B"));
    let mut alpha = model("Alpha", 5);
    let beta = model("Beta", -4);
    let (mut a_token, aw) = alpha.create_graded_copy(&a).unwrap();
    let (mut b_token, bw) = beta.create_graded_copy(&b).unwrap();
    assert!(aw.is_none() && bw.is_none());
    let id = MapId(1);
    let a0 = manifest(&a);
    let b0 = manifest(&b);
    assert_ne!(a0, b0);
    assert!(alpha.rename_map(id, "Alpha-1".into()));
    assert!(alpha.save_inside_copy(&mut a_token).unwrap().is_none());
    assert_eq!(name(&a), "Alpha-1");
    assert_eq!(manifest(&b), b0);
    let a1 = manifest(&a);
    let ok = alpha.save_inside_copy(&mut b_token).is_ok();
    observe("foreign creation binding", &b, &b0, "Alpha-1", ok);
    if ok { assert_eq!(manifest(&b), a1); }
    assert_eq!(manifest(&a), a1);

    let (_, _, b_reopened) = Project::open_with_copy(&b).unwrap();
    let b1 = manifest(&b);
    assert!(alpha.rename_map(id, "Alpha-2".into()));
    let ok = alpha.save_inside_copy(&mut b_reopened.unwrap()).is_ok();
    observe("foreign reopened binding", &b, &b1, "Alpha-2", ok);
    assert_eq!(manifest(&a), a1);

    let (mut stale, _, stale_token) = Project::open_with_copy(&a).unwrap();
    assert!(stale.rename_map(id, "Stale".into()));
    assert!(alpha.save_inside_copy(&mut a_token).unwrap().is_none());
    let a2 = manifest(&a);
    assert_eq!(name(&a), "Alpha-2");
    assert_ne!(a2, a1);
    assert!(matches!(stale.save_inside_copy(&mut stale_token.unwrap()), Err(CopySaveError::Changed)));
    assert_eq!(manifest(&a), a2);
    println!("same document with stale binding: refused; unchanged Alpha-2");
    let (fresh, _, fresh_token) = Project::open_with_copy(&a).unwrap();
    assert_eq!(fresh.maps()[&id].name, "Alpha-2");
    let ok = stale.save_inside_copy(&mut fresh_token.unwrap()).is_ok();
    observe("old model plus fresh same-path binding", &a, &a2, "Stale", ok);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 2);
    for dir in [&a, &b] { assert_eq!(fs::read_dir(dir).unwrap().count(), 1); }
}
