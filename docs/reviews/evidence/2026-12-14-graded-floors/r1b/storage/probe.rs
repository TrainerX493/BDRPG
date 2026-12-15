// Linux R1b. Build this as a standalone Rust executable; see run.sh.
use bdrpg::{
    dungeon::{Edit,NodeId},
    navigation::{LinkId,SmoothUphillStatus},
    project::{canonical_records,MapId,Project},
    spatial::{Cell,Elevation},
    storage::{create_project,CreateError},
};
use editor_model::{editable_elevation,Session};
use std::{fs,io::Write,os::unix::fs::PermissionsExt,path::{Path,PathBuf}};

fn write_synthetic(root: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let dir=root.join(name);
    fs::create_dir(&dir).unwrap();
    let mut f=fs::File::create_new(dir.join("project.json")).unwrap();
    f.write_all(bytes).unwrap();
    f.set_permissions(fs::Permissions::from_mode(0o400)).unwrap();
    fs::set_permissions(&dir, fs::Permissions::from_mode(0o500)).unwrap();
    dir
}

fn ledger(root:&Path) {
    for t in -327680_i32..=327670 {
        let e=Elevation::from_tenths(t).unwrap();
        assert_eq!(editable_elevation(e), (-120..=120).contains(&t));
        assert_eq!(e.to_string().parse::<Elevation>().unwrap(), e);
        assert_eq!(e.rounded_level() as i32, (t as f64 / 10.).round() as i32);
        assert_eq!(e.whole_level().map(i32::from), (t%10==0).then_some(t/10));
    }
    let rows=(i16::MIN..=i16::MAX).enumerate().map(|(i,l)|format!("[{i},[0,{i},{l}]]")).collect::<Vec<_>>().join(",");
    let v1=format!(r#"["bendy-dungeon-project",1,1,[[1,"Raw",1,[[{rows}],[],[],0]]]]"#);
    let metadata=r#"{"mixed": [1e+7700, -0.0, "\u0065", 18446744073709551618]}"#;
    let outer=r#"[{"k":2,"k":3}, -1.000e-5000]"#;
    let v2=format!(r#"["bendy-dungeon-project",1,150,[[1,"Raw",2,[[{rows}],[],[],0,[[65536,100,101],[2000,3000,200,250,1200,2200,250,1650,1800,500,150],false,[],[4,5,0,[[3,[[4,0],[8,4],-32768]]],[]]]],{metadata}],[25,"Graded",2,[[[1,[0,0,-1]]],[],[],1,[[29,0,0],[2000,3000,200,250,1200,2200,250,1650,1800,500,150],true,[],[4,0,0,[],[]]]]]],{outer}]"#);
    for (name,body) in [("v1",v1),("v2",v2)] {
        let input=write_synthetic(root,name,body.as_bytes());
        let (mut p,src)=Project::open_with_source(&input).unwrap();
        assert!(!src && !p.requires_v3());
        let map=p.maps()[&MapId(1)].dungeon();
        assert_eq!(map.floors().len(),65536);
        for (i,h) in (i16::MIN..=i16::MAX).enumerate() {
            assert_eq!(map.floors()[&NodeId(i as u64)], Cell::new(0,i as i32,h));
        }
        if name=="v1" {continue;}
        let old=map.records();
        assert_eq!(map.next_node_id(),Some(NodeId(65537)));
        let id=MapId(25);
        let owner=NodeId(1);
        p.edit_map(id,&[Edit::SetSmoothUphill(owner,true)]).unwrap();
        assert!(p.requires_v3());
        assert!(p.undo_map(id)&&!p.requires_v3()&&p.redo_map(id));
        let plain=Cell::new(-1,-1,12);
        p.edit_map(id,&[Edit::Move(owner,plain)]).unwrap();
        let after_move=p.maps()[&id].dungeon().clone();
        assert!(after_move.smooth_uphill(owner));
        assert_eq!(after_move.compile().smooth_uphill_status(owner), Some(SmoothUphillStatus::NoRise));
        assert!(serde_json::to_vec(&after_move.records()).is_err());
        p.edit_map(id,&[Edit::Erase(owner)]).unwrap();
        assert!(!p.requires_v3() && p.undo_map(id));
        assert_eq!(p.maps()[&id].dungeon(), &after_move);
        let target=root.join("mixed");
        p.create_new(&target).unwrap();
        let raw=fs::read_to_string(target.join("project.json")).unwrap();
        for item in [metadata,outer,r#""cardinal_version": 2"#,r#""cardinal_version": 3"#,r#""level_tenths": 120"#,r#""last_map_id": 150"#]{
            assert!(raw.contains(item),"{item}");
        }
        let (mut q,graded)=Project::open_with_source(&target).unwrap();
        assert!(graded && q.requires_v3());
        assert_eq!(old,q.maps()[&MapId(1)].dungeon().records());
        assert_eq!(q.maps()[&id].dungeon(), &after_move);
        assert_eq!(q.maps()[&id].dungeon().next_node_id(), Some(NodeId(30)));
        assert_eq!(q.add_map("next".into(),Default::default()).unwrap(),MapId(151));
        assert_eq!(fs::read(input.join("project.json")).unwrap(),body.as_bytes());
    }
    println!("PASS signed tick, display, rounding and exact edit domain x655351; positional v1 and v2 x65536 whole heights; mixed copy preserves opaque lexical metadata, dormant preference, move, erase/undo and retired IDs");
}

fn first_copy(root:&Path,fixture:&Path) {
    let bytes=fs::read(fixture.join("project.json")).unwrap();
    let src=write_synthetic(root,"source",&bytes);
    assert_eq!(fs::metadata(src.join("project.json")).unwrap().permissions().mode()&0o777,0o400);
    for n in [4102_usize,4096,4095,0] {
        let mut s=Session::open(&src,None).unwrap();
        for (z,t) in [(0,0),(-1,6),(-2,12),(1,0),(2,0)] {
            s.elevation=Elevation::from_tenths(t).unwrap();
            s.begin_stroke((0.5,z as f32+0.5));
            assert!(s.finish_stroke().unwrap());
        }
        s.set_start(NodeId(1)).unwrap();
        assert_eq!(s.compiled().step_risers().len(),2);
        let links=s.compiled().links().clone();
        for i in [1,2] {assert!(s.set_smooth_uphill(NodeId(i),true).unwrap());}
        assert_eq!(&links,s.compiled().links());
        let snap=s.map().dungeon().clone();
        let rev=s.revision();
        let target=if n==0 {root.join("lane")} else {
            let bare=root.join(format!("é-{n}"));
            let spare=n-bare.join("project.json").as_os_str().len();
            let p=root.join(format!("{}é-{n}{}","./".repeat(spare/2), "x".repeat(spare%2)));
            assert_eq!(p.join("project.json").as_os_str().len(),n);
            p
        };
        let old_count=fs::read_dir(root).unwrap().count();
        if n>=4096 {
            let failure=s.create_copy(&target);
            assert!(matches!(failure,Err(CreateError::NotCreated(ref e)) if e.raw_os_error()==Some(36)),"{failure:?}");
            assert!(s.unsaved() && s.needs_copy() && s.can_undo());
            assert_eq!(s.directory(),src);
            assert_eq!(fs::read_dir(root).unwrap().count(),old_count);
            assert!(matches!(create_project(&target, |_| panic!("encoder invoked before preflight")),Err(CreateError::NotCreated(_))));
        } else {
            s.create_copy(&target).unwrap();
            assert!(!s.unsaved() && s.needs_copy() && s.can_undo());
            assert_eq!(s.directory().as_os_str(),target.as_os_str());
            let reopened=Session::open(s.directory(),None).unwrap();
            assert!(!reopened.unsaved() && reopened.needs_copy());
            assert_eq!(&snap,reopened.map().dungeon());
            let file:serde_json::Value=serde_json::from_slice(&fs::read(target.join("project.json")).unwrap()).unwrap();
            let row=&file["maps"][0];
            assert_eq!(row["cardinal_version"],3);
            assert_eq!(row["records"],serde_json::to_value(canonical_records(&snap)).unwrap());
            assert_eq!(row["records"]["transitions"],serde_json::json!([]));
            assert_eq!(row["records"]["spatial"]["stair_runs"],serde_json::json!([]));
            assert_eq!(row["records"]["spatial"]["smooth_uphill"],serde_json::json!([1,2]));
            assert_eq!(row["records"]["spatial"]["allocations"]["nodes"],5);
            let map=reopened.compiled();
            assert_eq!(map.smooth_runs().len(),1);
            assert!(map.step_risers().is_empty());
            let mut actor=map.try_preview().unwrap();
            for (a,b) in [(1,2),(2,3),(3,2),(2,1)] {
                let edge=LinkId::Neighbor(NodeId(a),NodeId(b));
                let route=map.walk_route(edge).unwrap();
                assert_eq!(route.points().first().copied(),map.standing_center(NodeId(a)));
                assert_eq!(route.points().last().copied(),map.standing_center(NodeId(b)));
                for w in route.points().windows(2) {
                    for i in 0..=128 {
                        let point=|ax:usize| w[0][ax]+(w[1][ax]-w[0][ax])*i as f64/128.;
                        let ideal=(0.075*(1.25-point(2))).clamp(0.,0.30);
                        assert!((point(1)-ideal).abs()<1e-12);
                    }
                }
                assert!(actor.follow(edge));
                assert_eq!(actor.current(),NodeId(b));
            }
        }
        assert_eq!(s.map().dungeon(), &snap);
        assert_eq!(s.revision(), rev);
        assert_eq!(s.map_id(), MapId(1));
        assert_eq!(fs::read(src.join("project.json")).unwrap(),bytes);
        assert_eq!(fs::read_dir(&src).unwrap().count(),1);
    }
    println!("PASS synthetic read-only source 0400/0500; manifest lengths 4102 and 4096 refused before encoder; 4095 accepted, verbatim session path and reopen; real five-tile copy, exact supports, one continuous plane, no added link, four ordinary stops");
}

fn provenance(root:&Path) {
    let original=fs::read_to_string(root.join("lane/project.json")).unwrap();
    let mut file:serde_json::Value=serde_json::from_str(&original).unwrap();
    let record=&mut file["maps"][0]["records"];
    record["spatial"]["smooth_uphill"]=serde_json::json!([]);
    for floor in record["floors"].as_array_mut().unwrap() {
        floor[1]["level_tenths"]=serde_json::json!(0);
    }
    let src=write_synthetic(root,"source3",&serde_json::to_vec(&file).unwrap());
    let mut s=Session::open(&src,None).unwrap();
    assert!(s.needs_copy() && !s.project().requires_v3() && !s.unsaved());
    assert!(s.set_smooth_uphill(NodeId(1),true).unwrap());
    assert!(s.project().requires_v3() && s.unsaved());
    assert!(s.undo() && !s.unsaved() && !s.project().requires_v3() && s.needs_copy());
    assert!(s.rename_map(MapId(1),"Plain"));
    let dir=root.join("plain-copy");
    s.create_copy(&dir).unwrap();
    assert!(!s.needs_copy() && !s.unsaved());
    let loaded=Session::open(&dir,None).unwrap();
    assert!(!loaded.needs_copy() && loaded.map().name=="Plain");
    let raw=fs::read_to_string(dir.join("project.json")).unwrap();
    assert!(raw.contains(r#""cardinal_version": 2"#)&& !raw.contains("smooth_uphill") && !raw.contains("level_tenths"));
    let bad=[
        (r#""cardinal_version": 3"#,r#""cardinal_version": 4"#),
        (r#""cardinal_version": 3"#,r#""cardinal_version": 2"#),
        (r#""level_tenths": 6"#,r#""level_tenths": 0.6"#),
        (r#""level_tenths": 6"#,r#""level_tenths": 6e0"#),
        (r#""level_tenths": 6"#,r#""level_tenths": 6,"level_\u0074enths": 6"#),
        (r#""level_tenths": 6"#,r#""level_tenths": 6,"level": 6"#),
        (r#""level_tenths": 6"#,r#""level_tenths": 4294967302"#),
        (r#""level_tenths": 6"#,r#""level_tenths": -327681"#),
        (r#""smooth_uphill": ["#,r#""smooth_uphill": [],"smooth_uphill": ["#),
        (r#""smooth_uphill": ["#,r#""smooth_uphill": [6,"#),
        (r#""smooth_uphill": ["#,r#""smooth_uphill": [2,"#),
        (r#""smooth_uphill": ["#,r#""smooth_uphill": [1.0,"#),
        (r#""smooth_uphill": ["#,r#""unknown": ["#),
    ];
    for (k,(a,b)) in bad.iter().enumerate(){
        let invalid=original.replacen(a,b,1);
        assert_ne!(invalid,original);
        let path=write_synthetic(root,&format!("bad-{k}"),invalid.as_bytes());
        let err=Project::open(&path).unwrap_err();
        if k==0 {assert!(err.to_string().contains("unsupported cardinal version 4"));}
    }
    println!("PASS whole-only v3 source protection independent of dirty and current data, adoption of first named v2 copy; 13 malformed controls including actual unsupported v4 decode");
}

fn main(){
    let args=std::env::args_os().collect::<Vec<_>>();
    let root=Path::new(&args[1]);
    fs::create_dir(root).unwrap();
    ledger(root);
    first_copy(root,Path::new(&args[2]));
    provenance(root);
}
