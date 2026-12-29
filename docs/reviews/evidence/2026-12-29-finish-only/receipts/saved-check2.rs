use bdrpg::{dungeon::*, spatial::*, navigation::*, project::Project, metrics::Dimensions, layout::*};
use editor_model::{Session,Tool};
use std::{path::PathBuf,collections::BTreeMap};
fn cell(x:i32,z:i32,h:i32)->Cell {Cell{x,z,level:Elevation::from_tenths(h).unwrap()}}
fn open(name:&str, edits:Vec<Edit>)->Session {
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures").join(name);
    let mut p=Project::default();
    p.add_map("Review".into(),Dungeon::default().edited(&edits).unwrap()).unwrap();
    p.create_new(&root).unwrap();
    let mut s=Session::open(&root,None).unwrap();
    s.tool=Tool::Floor;
    s.set_finish_only(true);
    s
}
fn dab(s:&mut Session,h:i32,point:(f32,f32),ramp:bool,changes:bool){
    s.elevation=Elevation::from_tenths(h).unwrap();
    s.set_smooth_paint_default(ramp);
    let before=s.map().dungeon().records();
    let rev=s.revision();
    assert_eq!(s.would_change(point),changes);
    s.begin_stroke(point);
    if let Some(st)=s.stroke(){
        assert_eq!(st.edges().len(),usize::from(changes));
        assert!(st.cells().is_empty());
    } else {assert!(!changes);}
    assert_eq!(before,s.map().dungeon().records());
    assert_eq!(s.finish_stroke().unwrap(),changes);
    assert_eq!(s.revision(),rev+u64::from(changes));
    if !changes {assert_eq!(s.map().dungeon().records(),before);}
}
fn ids(pairs:&[(u64,u64,Travel)])->BTreeMap<LinkId,Link>{
    let mut links=BTreeMap::new();
    for &(x,y,travel) in pairs {
        for (from,to) in [(NodeId(x),NodeId(y)),(NodeId(y),NodeId(x))] {
            links.insert(LinkId::Neighbor(from,to),Link{from,to,travel});
        }
    }
    links
}
fn links(m:&CompiledMap,expected:&BTreeMap<LinkId,Link>){
    assert_eq!(m.links(),expected);
    assert_eq!(m.traversals().len(),expected.len());
    for (&id,link) in expected {
        assert_eq!(m.traversal(id),Some(&Traversal::Walk));
        let mut p=m.try_preview_at(link.from).unwrap();
        assert_eq!(p.try_follow(id,|l|{assert_eq!(l,link);false}),Err(FollowError::Denied));
        assert_eq!(p.current(),link.from);
        assert!(p.follow(id));
        assert_eq!(p.current(),link.to);
        let route=m.walk_route(id).unwrap();
        let back=m.walk_route(LinkId::Neighbor(link.to,link.from)).unwrap();
        assert!(route.points().iter().eq(back.points().iter().rev()));
        println!("{id:?} {:?} {:?}",link.travel,route.points());
    }
}
#[test]
fn rotations(){
    for (i,(dx,dz,side)) in [(1,0,Side::East),(0,-1,Side::North),(-1,0,Side::West),(0,1,Side::South)].into_iter().enumerate(){
        for swap in [false,true]{
            let (hub,rise) = if swap {(NodeId(3),NodeId(87))} else {(NodeId(87),NodeId(3))};
            let other=NodeId(40);
            let mut edits=vec![Edit::Paint(hub,cell(-3,5,-50)),Edit::Paint(rise,cell(-3+dx,5+dz,20)),
                Edit::Paint(other,cell(-3-dx,5-dz,-67)),Edit::Paint(NodeId(61),cell(9,9,50)),
                Edit::Paint(NodeId(55),cell(9,10,51))];
            if swap {edits.reverse();}
            edits.extend([Edit::SetStart(Some(hub)),Edit::SetStartFacing(hub,side),
                Edit::SetDimensions(Dimensions{wall_height_mm:3550,door_height_mm:2850,..Default::default()}),
                Edit::SetBoundary(hub,side.opposite(),Boundary{id:BoundaryId(71),kind:BoundaryKind::Door}),
                Edit::SetBoundary(NodeId(55),Side::East,Boundary{id:BoundaryId(6),kind:BoundaryKind::Wall}),
                Edit::SetFinish(hub,rise,Finish::Step),Edit::SetFinish(other,hub,Finish::Step),
                Edit::SetFinish(NodeId(55),NodeId(61),Finish::Ramp)]);
            let mut s=open(&format!("rot{i}-{swap}"),edits);
            let orig=s.map().dungeon().records();
            assert_eq!(orig.allocations.nodes,Some(87));
            assert_eq!(orig.allocations.boundaries,Some(71));
            let mut expected=orig.clone();
            let row=expected.finishes.iter_mut().find(|r|r.0==NodeId(3)&&r.1==NodeId(87)).unwrap();
            assert_eq!(row.2,Finish::Step);
            row.2=Finish::Ramp;
            let expect=ids(&[(3,87,Travel::Walk),(40,hub.0,Travel::Door(BoundaryId(71))),(55,61,Travel::Walk)]);
            let center=|v:f32|(-2.5+v*dx as f32,5.5+v*dz as f32);
            println!("case {i} {swap} {orig:?}");
            links(s.compiled(),&expect);
            let id=LinkId::Neighbor(hub,rise);
            let stair=s.compiled().walk_route(id).unwrap();
            assert!(stair.points().windows(2).any(|w|w[0][0]==w[1][0]&&w[0][2]==w[1][2]&&w[0][1]<w[1][1]));
            dab(&mut s,-49,center(0.4),true,false);
            dab(&mut s,-50,center(0.4),true,true);
            assert_eq!(s.map().dungeon().records(),expected);
            links(s.compiled(),&expect);
            let plane=s.compiled().walk_route(id).unwrap();
            assert!(plane.points().windows(2).any(|w|w[0][1]<w[1][1]&&(w[0][0]!=w[1][0]||w[0][2]!=w[1][2])));
            assert_eq!(s.compiled().ramps()[&(hub,rise)].ascent,side);
            dab(&mut s,20,center(0.6),true,false);
            assert!(s.undo()&&!s.can_undo());
            dab(&mut s,-51,center(0.4),true,false);
            dab(&mut s,20,center(0.6),false,false);
            assert!(s.redo());
            assert_eq!(s.map().dungeon().records(),expected);
            s.save().unwrap();
            let reopened=Session::open(s.directory(),None).unwrap();
            assert!(!reopened.finish_only());
            assert_eq!(reopened.map().dungeon().records(),expected);
            dab(&mut s,20,center(0.6),false,true);
            assert_eq!(s.map().dungeon().records(),orig);
            s.begin_stroke(center(0.6));
            s.set_finish_only(false);
            assert!(s.stroke().is_none());
        }
    }
}
#[test]
fn gates(){
    let mut edits=vec![];
    for (id,x,h) in [(91,0,50),(21,1,50),(15,4,-51),(14,5,-49),(9,8,13),(33,9,84),
        (8,12,80),(27,13,117),(28,12,101),(41,16,-119),(19,17,-136),(10,20,0),(16,21,70),
        (3,24,0),(4,25,23)]{
        edits.push(Edit::Paint(NodeId(id),cell(x,0,h)));
    }
    edits.extend([Edit::SetStart(Some(NodeId(91))),Edit::SetExteriorWalls(true),
        Edit::SetBoundary(NodeId(15),Side::East,Boundary{id:BoundaryId(43),kind:BoundaryKind::Wall}),
        Edit::SetBoundary(NodeId(3),Side::East,Boundary{id:BoundaryId(78),kind:BoundaryKind::Door}),
        Edit::Layout(LayoutEdit::SetSubdivisions(20)),
        Edit::Layout(LayoutEdit::AddSurface(SurfaceId(8),Surface{min:[419,0],max:[421,20],level:Elevation::from_tenths(81).unwrap()}))]);
    let mut s=open("gates",edits);
    let mut records=s.map().dungeon().records();
    let base=s.compiled().links().clone();
    let physical=s.compiled().traversals().clone();
    println!("{records:?} {base:?} {physical:?}");
    for (h,x) in [(13,8.9),(84,9.1),(117,13.1),(80,12.9),(101,12.9),(50,1.9),(-136,17.1),(49,0.9)]{
        dab(&mut s,h,(x,0.5),true,false);
    }
    for (h,x,lo,hi,ramp) in [(50,1.1,21,91,false),(-49,5.1,14,15,true),(-119,16.9,19,41,true),(70,21.1,10,16,true),(23,25.1,3,4,true)] {
        dab(&mut s,h,(x,0.5),ramp,true);
        records.finishes.push((NodeId(lo),NodeId(hi),if ramp{Finish::Ramp}else{Finish::Step}));
        records.finishes.sort_by_key(|f|(f.0,f.1));
        assert_eq!(s.map().dungeon().records(),records);
        assert_eq!(s.compiled().links(),&base);
        assert_eq!(s.compiled().traversals(),&physical);
    }
    for (a,b) in [(10,16),(16,10)] {
        let id=LinkId::Neighbor(NodeId(a),NodeId(b));
        let obstruction=Obstruction::Surface(SurfaceRef::Custom(SurfaceId(8)));
        assert_eq!(s.compiled().traversal(id),Some(&Traversal::Blocked(obstruction)));
        let mut actor=s.compiled().try_preview_at(NodeId(a)).unwrap();
        assert_eq!(actor.try_follow(id,|_|true),Err(FollowError::Blocked(obstruction)));
        assert_eq!(actor.current(),NodeId(a));
    }
    assert!(!base.contains_key(&LinkId::Neighbor(NodeId(15),NodeId(14))));
    assert_eq!(base[&LinkId::Neighbor(NodeId(3),NodeId(4))].travel,Travel::Door(BoundaryId(78)));
    assert_eq!(base[&LinkId::Neighbor(NodeId(21),NodeId(91))].travel,Travel::Walk);
    assert!(s.compiled().ramps().contains_key(&(NodeId(3),NodeId(4))));
    assert!(!s.compiled().ramps().contains_key(&(NodeId(15),NodeId(14))));
    s.save().unwrap();
    assert_eq!(Session::open(s.directory(),None).unwrap().map().dungeon().records(),records);
}
#[test]
fn inspect_saved(){
    let folder=std::env::var("REVIEW_SAVED").unwrap();
    let p=Project::open(std::path::Path::new(&folder)).unwrap();
    for (id,m) in p.maps(){
        let d=m.dungeon();
        let c=d.compile();
        println!("{id:?} {:?} {:?}",d.records(),c.boundaries());
        let pairs=if id.0==1 {vec![(10,11,Travel::Walk),(10,12,Travel::Walk),(20,21,Travel::Door(BoundaryId(2))),(21,22,Travel::Walk)]} else {vec![(100,104,Travel::Walk),(100,102,Travel::Walk),(100,103,Travel::Walk)]};
        let expected=ids(&pairs);
        assert_eq!(c.links(),&expected);
        println!("links={:?} verdicts={:?} ramps={:?} risers={:?}",c.links(),c.traversals(),c.ramps(),c.step_risers());
        for (key,l) in c.links(){
            if l.from==NodeId(102) {
                assert!(matches!(c.try_preview_at(l.from),Err(FollowError::Blocked(Obstruction::Surface(SurfaceRef::Floor(NodeId(103)))))));
                assert_eq!(c.traversal(*key),Some(&Traversal::Blocked(Obstruction::Surface(SurfaceRef::Floor(NodeId(103))))));
                println!("{key:?} cannot stand on #102 under #103");
                continue;
            }
            let mut actor=c.try_preview_at(l.from).unwrap();
            let result=actor.try_follow(*key,|_|true);
            println!("{key:?} {result:?} {:?} {:?}",actor.current(),c.walk_route(*key));
            if c.traversal(*key)==Some(&Traversal::Walk) {
                assert_eq!(result,Ok(()));
                assert_eq!(actor.current(),l.to);
            } else {assert!(result.is_err());assert_eq!(actor.current(),l.from);}
        }
    }
}
