use bdrpg::{
    dungeon::{Dungeon, NodeId, Edit, },
    layout::{LayoutEdit, Surface, SurfaceId},
    navigation::{LinkId, Traversal, },
    spatial::{Cell, Elevation, },
    metrics::Dimensions,
};
const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const C: NodeId = NodeId(3);
fn cell(x: i32,z:i32,t:i32)->Cell{
    Cell{x,z,level:Elevation::from_tenths(t).unwrap()}
}

fn main() {
    // Stair through a real intermediate floor, both directions.
    use bdrpg::dungeon::{Transition,TransitionId,TransitionKind};
    let t=TransitionId(1);
    for (from,to) in [(C,B),(B,C)] {
        for smooth in [false,true] {
            let m=Dungeon::default().edited(&[
                Edit::Paint(C, Cell::new(-1,0,-1)),
                Edit::Paint(A, Cell::new(0,0,0)),
                Edit::Paint(B, Cell::new(1,0,1)),
                Edit::AddTransition(Transition{id:t,from,to,kind:TransitionKind::Stair}),
                Edit::SetStairRun(t,true),
                Edit::SetSmoothUphill(A,smooth),
            ]).unwrap().compile();
            let stair=*m.traversal(LinkId::Transition(t)).unwrap();
            let status=m.smooth_uphill_status(A).unwrap();
            println!("stair {}->{} smooth(A)={smooth} status={status:?} traversal={stair:?} {}",from.0,to.0,if stair==Traversal::Stair{"ok"}else{"MISMATCH"});
        }
    }
    // Same conflict inside a longer run. A high parallel flight should not disable the ground lane.
    let d=NodeId(4);
    for lift in [0,8] {
        for (from,to) in [(C,d),(d,C)] {
            for smooth in [false,true] {
                let m=Dungeon::default().edited(&[
                    Edit::Paint(C, Cell::new(-1,0,-1+lift)),
                    Edit::Paint(A, Cell::new(0,0,0)),
                    Edit::Paint(B, Cell::new(1,0,1)),
                    Edit::Paint(d, Cell::new(2,0,2+lift)),
                    Edit::AddTransition(Transition{id:t,from,to,kind:TransitionKind::Stair}),
                    Edit::SetStairRun(t,true),
                    Edit::SetSmoothUphill(A,smooth),
                ]).unwrap().compile();
                let stair=*m.traversal(LinkId::Transition(t)).unwrap();
                let status=m.smooth_uphill_status(A).unwrap();
                let grade=*m.traversal(LinkId::Neighbor(A,B)).unwrap();
                println!("interior {}->{} lift={lift} smooth(A)={smooth} status={status:?} stair={stair:?} grade={grade:?} {}",from.0,to.0,if stair==Traversal::Stair{"ok"}else{"MISMATCH"});
            }
        }
    }
    // Difference between clearing the roof and blocking depends on whether
    // (j * cell / subdivisions + body_half - cell_half) / run > k / r exactly.
    for (x,cell_mm,d,j,r,k) in [
        (-1,2000,12,5,9,1), (0,2000,12,5,9,1),
        (0,2001,65522,45639,7,6),(2147483645,2001,65522,45639,7,6)
    ] {
        let origin=i64::from(x)*i64::from(d);
        let max=origin+j;
        let h=72+k;
        let m=Dungeon::default().edited(&[
            Edit::SetDimensions(Dimensions{cell_mm,..Default::default()}),
            Edit::Paint(A,cell(x,0,0)), Edit::Paint(B,cell(x+1,0,r)), Edit::SetSmoothUphill(A,true),
            Edit::Layout(LayoutEdit::SetSubdivisions(d)),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(3),Surface{
                min:[origin,0],max:[max,i64::from(d)],level:Elevation::from_tenths(h).unwrap()
            }))
        ]).unwrap().compile();
        let gap=2*j*i64::from(cell_mm)*i64::from(r)-i64::from(d)*i64::from(cell_mm-500)*i64::from(r+k);
        assert_eq!(m.ramps().len(),1);
        assert!(m.obstructed_floors().is_empty());
        let up=*m.traversal(LinkId::Neighbor(A,B)).unwrap();
        let down=*m.traversal(LinkId::Neighbor(B,A)).unwrap();
        let ok=[up,down].iter().all(|v|(*v==Traversal::Walk)==(gap<=0));
        println!("x={x} cell={cell_mm} overlap_mm={gap}/{} up={up:?} down={down:?} expected={} {}",2*i64::from(d)*i64::from(r),if gap<=0{"walk"}else{"blocked"},if ok{"ok"}else{"MISMATCH"});
    }
}
