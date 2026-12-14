// #48 R1. Compile with ROOT pointing to review checkout; argv[1] is the synthetic runs directory.
// The bevy_egui path here re-exports real egui types only; no window, renderer or app launch.
#![allow(dead_code)]
extern crate self as bevy_egui;
pub extern crate egui;
mod inspect { include!(concat!(env!("ROOT"),"/desktop/src/inspect.rs")); }
mod diagnoses { include!(concat!(env!("ROOT"),"/desktop/src/diagnoses.rs")); }
use bdrpg::{dungeon::{BoundaryId,NodeId,TransitionId}, project::MapId, spatial::Side};
use editor_model::{Session,Tool};
use diagnoses::{rows,Kind::*};
use inspect::Target::{Boundary,Tile,Link};
use std::{fs,path::PathBuf};

fn main() {
    let runs = PathBuf::from(std::env::args_os().nth(1).unwrap());
    let bad = runs.join("checks");
    let ok = runs.join("repaired");
    let read_inputs = || [&bad,&ok].map(|p| fs::read(p.join("project.json")).unwrap());
    let input = read_inputs();
    let mut s = Session::open(&bad, Some(MapId(1))).unwrap();
    let mut clean = Session::open(&ok, Some(MapId(1))).unwrap();
    for map in 1..=5 {
        if map > 1 {assert!(clean.open_map(MapId(map)));}
        assert_eq!(rows(&clean),vec![]);
    }
    let hall = rows(&s);
    assert_eq!(hall.len(),12);
    for (a,b,id) in [(35,58,2),(73,96,3),(89,112,4),(147,170,6),(153,176,9),(219,242,1)] {
        let d = s.map().dungeon();
        let edge = d.floors()[&NodeId(a)].edge(Side::South);
        let door = Boundary(edge,BoundaryId(id));
        for (from,to) in [(a,b),(b,a)] {
            let x = hall.iter().find(|r| r.label == format!("Blocked #{from} to #{to}")).unwrap();
            assert_eq!(x.kind,BlockedLink);
            assert_eq!(x.target, Some(Tile(NodeId(from))));
            assert_eq!(&x.related,[Tile(NodeId(to)),door].as_slice());
            assert!(x.detail.starts_with(&format!("Blocked by Door #{id} ·")));
            assert!(x.target.iter().chain(&x.related).all(|t| t.bounds(d).is_some()));
        }
    }
    assert!(s.open_map(MapId(2)));
    let deck = rows(&s);
    assert_eq!(deck.len(),2);
    let mut k=deck.iter();
    let start=k.next().unwrap();
    assert_eq!(start.kind, Start);
    assert_eq!(start.target,Some(inspect::Target::Start(NodeId(101))));
    assert_eq!(start.related,[Tile(NodeId(101)),Tile(NodeId(201))]);
    let floor=k.next().unwrap();
    assert_eq!(floor.kind,ObstructedFloor);
    assert_eq!(floor.target,Some(Tile(NodeId(101))));
    assert_eq!(floor.related,[Tile(NodeId(201))]);
    assert!(s.playable().is_err());
    assert!(s.set_start(NodeId(102)).unwrap());
    assert!(s.playable().is_ok());
    assert_eq!(rows(&s),[floor.clone()]);
    assert!(s.undo()); assert_eq!(rows(&s),deck); assert!(!s.unsaved());
    assert!(s.redo()); assert_eq!(rows(&s),[floor.clone()]);
    assert!(s.open_map(MapId(3)));
    let stairs=rows(&s);
    assert_eq!(stairs.len(),2);
    for (i,kind,a,b,id) in [(0,AbstractStair,1,2,17),(1,InvalidStairRun,3,4,23)] {
        assert_eq!(stairs[i].kind,kind);
        assert_eq!(stairs[i].target,Some(Link(TransitionId(id))));
        assert_eq!(stairs[i].related,[Tile(NodeId(a)),Tile(NodeId(b))]);
    }
    assert!(s.open_map(MapId(4)));
    let missing=rows(&s);
    assert_eq!(missing.len(),1);
    assert_eq!(missing[0].kind,Start);
    assert!(missing[0].target.is_none() && missing[0].detail.starts_with("Map #4 ·"));
    assert!(s.set_start(NodeId(12)).unwrap()); assert!(rows(&s).is_empty());
    assert!(s.undo()); assert_eq!(rows(&s),missing);
    assert!(s.redo()); assert!(rows(&s).is_empty());
    assert!(s.open_map(MapId(5)));
    s.tool=Tool::Opening;
    for (p,side) in [((0.5,0.9),"South"),((0.1,0.5),"West")] {
        s.begin_stroke(p); assert!(s.finish_stroke().is_err());
        assert_eq!(s.revision(),0);
        let failed=rows(&s);
        assert_eq!(failed.len(),1); assert_eq!(failed[0].kind,Rejected);
        assert_eq!(failed[0].target,Some(Tile(NodeId(1))));
        assert!(failed[0].related.is_empty());
        assert!(failed[0].detail.contains(&format!("{side} side")));
    }
    assert!(s.open_map(MapId(1))); assert_eq!(rows(&s),hall);
    assert!(s.open_map(MapId(5))); assert!(rows(&s).is_empty());
    s.begin_stroke((0.9,0.5)); assert!(s.finish_stroke().is_err());
    s.begin_stroke((0.5,0.1)); assert!(s.finish_stroke().unwrap());
    assert!(rows(&s).is_empty()); assert!(s.undo()); assert!(rows(&s).is_empty());
    assert!(s.open_map(MapId(2))); assert_eq!(rows(&s),[floor.clone()]);
    assert_eq!(input,read_inputs());
    println!("Synthetic galleries: 12 directed door causes/targets; starts, floor, stairs, 3 refusals, revisions, repaired maps and untouched files OK");
    let mut n = 0;
    for item in fs::read_dir(&runs).unwrap() {
        let file = item.unwrap().path();
        let name = file.file_name().unwrap().to_str().unwrap();
        if !(name.starts_with("s7-") || name.starts_with("s8f-")) || !name.ends_with(".json") {continue;}
        let sidecar:serde_json::Value=serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        let png=fs::read(file.with_extension("png")).unwrap();
        assert_eq!(sidecar["png_blake3"],blake3::hash(&png).to_hex().to_string(),"{name}");
        n+=1;
    }
    assert_eq!(n,34);
    println!("{n} native PNG BLAKE3 values matched sidecars");
}
