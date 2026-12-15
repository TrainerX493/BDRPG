use bdrpg::{
    dungeon::{Dungeon, NodeId, Edit, Boundary, BoundaryId, BoundaryKind},
    layout::{LayoutEdit, Surface, SurfaceId},
    navigation::{LinkId, Traversal, FollowError},
    spatial::{Cell, Elevation, Side},
    metrics::Dimensions,
};
const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const C: NodeId = NodeId(3);
fn cell(x: i32,z:i32,t:i32)->Cell{
    Cell{x,z,level:Elevation::from_tenths(t).unwrap()}
}
fn main() {
    for t in -327680..=327670 {
        let e = Elevation::from_tenths(t).unwrap();
        assert_eq!(e.to_string().parse(),Ok(e));
        assert_eq!(e.rounded_level(),(f64::from(t)/10.).round() as i16);
    }
    println!("655351 elevation round-trips + color bands OK");
    for s in Side::ALL {
        for n in [1,5,6,10] {
            let low = cell(0,0,-6);
            let mid = Cell{level: Elevation::from_tenths(-6+n).unwrap(),..low.neighbor(s).unwrap()};
            let top = Cell{level: Elevation::from_tenths(-6+2*n).unwrap(),..mid.neighbor(s).unwrap()};
            let d = Dungeon::default().edited(&[
                Edit::Paint(A,low), Edit::Paint(B,mid), Edit::Paint(C,top),
                Edit::SetExteriorWalls(true),
                Edit::SetSmoothUphill(A,true),Edit::SetSmoothUphill(B,true),
                Edit::SetBoundary(B,s,Boundary{id:BoundaryId(1),kind:BoundaryKind::Door})
            ]).unwrap();
            let m=d.compile();
            assert_eq!(m.ramps().len(),2);
            assert_eq!(m.links().len(),4);
            let mut p=m.try_preview_at(A).unwrap();
            for (a,b) in [(A,B),(B,C),(C,B),(B,A)] {
                let forward=LinkId::Neighbor(a,b);
                let back=LinkId::Neighbor(b,a);
                assert!(m.walk_route(forward).unwrap().points().iter().eq(m.walk_route(back).unwrap().points().iter().rev()));
                assert_eq!(p.try_follow(forward,|_|false),Err(FollowError::Denied));
                assert_eq!(p.current(),a);
                assert!(p.follow(forward));
                assert_eq!(p.current(),b);
            }
            let wall=d.edited(&[Edit::SetBoundary(A,s,Boundary{id:BoundaryId(2),kind:BoundaryKind::Wall})]).unwrap().compile();
            assert_eq!(wall.ramps().len(),1);
            assert!(!wall.links().contains_key(&LinkId::Neighbor(A,B)));
        }
    }
    println!("16 graded rows, doors, walls, forward/reverse, permission OK");

    // Sloping east, center travels 750 mm before crest. Trailing edge
    // clears the roof ending at x=1250 at 500/750 of the rise, +4 ticks.
    for base in [-39,-6,-1,0] {
        for h in [2007,2008,2009] {
            let d=Dimensions{body_height_mm:h,elevation_mm:251,..Default::default()};
            let m=Dungeon::default().edited(&[
                Edit::SetDimensions(d), Edit::Paint(A,cell(0,0,base)),
                Edit::Paint(B,cell(1,0,base+6)), Edit::SetSmoothUphill(A,true),
                Edit::Layout(LayoutEdit::SetSubdivisions(8)),
                Edit::Layout(LayoutEdit::AddSurface(SurfaceId(3),Surface{
                    min:[0,0],max:[5,8],level:Elevation::from_tenths(base+4+80).unwrap()
                }))
            ]).unwrap().compile();
            assert_eq!(m.ramps().len(),1);
            assert!(m.obstructed_floors().is_empty());
            let up=*m.traversal(LinkId::Neighbor(A,B)).unwrap();
            let down=*m.traversal(LinkId::Neighbor(B,A)).unwrap();
            let ok=[up,down].iter().all(|v|(*v==Traversal::Walk)==(h<=2008));
            println!("base={base} body={h} up={up:?} down={down:?} expected={} {}",if h<=2008{"walk"}else{"blocked"}, if ok{"ok"}else{"MISMATCH"});
        }
    }
}
