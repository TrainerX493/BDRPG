#[path="../../../desktop/src/preview/live.rs"] mod live;
use bdrpg::{dungeon::*,layout::{LayoutEdit,Surface,SurfaceId,SurfaceRef},metrics::Dimensions,navigation::{LinkId,Traversal,Obstruction,FollowError},spatial::{Cell,Side,Elevation}};
use live::{Player,Control};
const A:NodeId=NodeId(1);
const B:NodeId=NodeId(2);
fn main(){
    let d=Dimensions{cell_mm:2880,body_width_mm:960,..Default::default()};
    let base=Dungeon::default().edited(&[Edit::SetDimensions(d),Edit::Layout(LayoutEdit::SetSubdivisions(66)),Edit::Paint(A,Cell::new(-1,0,0)),Edit::Paint(B,Cell::new(0,0,0)),Edit::SetStart(Some(A))]).unwrap();
    let cause=Obstruction::Surface(SurfaceRef::Custom(SurfaceId(1)));
    let forward=LinkId::Neighbor(A,B);
    for min in [43,44,45] {
        let dungeon=base.edited(&[Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1),Surface{min:[min,0],max:[66,66],level:Elevation(1)}))]).unwrap();
        let map=dungeon.compile();
        let mut player=map.try_preview().unwrap();
        let next=player.try_follow(forward, |_|true);
        let here=map.try_preview_at(B).err();
        let ordinary=dungeon.edited(&[Edit::SetStart(Some(B))]).unwrap().compile().try_preview().err();
        let back=map.traversal(LinkId::Neighbor(B,A)).copied();
        println!("custom x={min}: forward {next:?} here {here:?} ordinary {ordinary:?} back {back:?}");
        assert_eq!(here,ordinary);
        assert_eq!(next.is_ok(),min>=44);
        assert_eq!(here.is_some(),min<=44);
        if min==44 {
            assert_eq!(here,Some(FollowError::Blocked(cause)));
            assert_eq!(back,Some(Traversal::Blocked(cause)));
            let mut p=Player::launch(&map,None).unwrap();
            p.act(&map,Control::Right,|_|unreachable!()).unwrap();
            p.act(&map,Control::Forward,|_|true).unwrap();
            assert_eq!(p.act(&map,Control::Left,|_|unreachable!()),Err("Restart Preview"));
            assert!(!dungeon.layout().custom_surfaces().is_empty());
        }
    }
    let mut count=0;
    let mut moves=0;
    let mut stopped=0;
    let mut refused=0;
    for (cell_mm,body_width_mm) in [(2880,960),(2000,500),(2001,499),(91000,90999)] {
      for subdivisions in [4,6,66,126,65534] {
       for n in [i32::MIN,-1,0,1,i32::MAX-3] {
        for level in [-13,0,12] {
         for side in [Side::East,Side::South] {
          for mode in 0..10 {
            let stair=mode==3;
            let delta=if stair{3}else{1};
            let x=if side==Side::East{n+delta}else{n};
            let z=if side==Side::South{n+delta}else{n};
            let high=level+match mode{1=>1,2=>-1,3=>4,_=>0};
            let dim=Dimensions{cell_mm,body_width_mm,door_height_mm:if mode==8{1799}else{1800},..Default::default()};
            let mut edits=vec![Edit::SetDimensions(dim),Edit::Layout(LayoutEdit::SetSubdivisions(subdivisions)),Edit::Paint(A,Cell::new(n,n,level)),Edit::Paint(B,Cell::new(x,z,high)),Edit::SetStart(Some(A))];
            if stair{edits.extend([Edit::AddTransition(Transition{id:TransitionId(1),from:A,to:B,kind:TransitionKind::Stair}),Edit::SetStairRun(TransitionId(1),true)])}
            if mode==4||mode==5{edits.push(Edit::Paint(NodeId(3),Cell::new(x,z,high+if mode==4{7}else{8})))}
            if (6..=8).contains(&mode){edits.push(Edit::SetBoundary(A,side,Boundary{id:BoundaryId(1),kind:if mode==6{BoundaryKind::Wall}else{BoundaryKind::Door}}))}
            if mode==9{edits.push(Edit::SetExteriorWalls(true))}
            let map=Dungeon::default().edited(&edits).unwrap().compile();
            count+=1;
            for (at,to,dir) in [(A,B,side),(B,A,side.opposite())]{
                let Ok(mut p)=Player::launch(&map,Some(at)) else {stopped+=1;continue};
                p.facing=dir;
                let orig=p;
                let mut asked=false;
                let result=p.act(&map,Control::Forward,|l|{asked=true;assert_eq!((l.from,l.to),(at,to));true});
                assert_eq!(result.is_ok(),asked);
                if result.is_err(){assert_eq!(p,orig);refused+=1;continue;}
                assert_eq!(p.node,to);
                assert!(map.try_preview_at(to).is_ok(),"{mode} {side:?} {n} {level} {subdivisions} {cell_mm}");
                moves+=1;
                p.act(&map,Control::Left,|_|unreachable!()).unwrap();
                p.act(&map,Control::Right,|_|unreachable!()).unwrap();
                let mut reverse=orig;
                reverse.facing=dir.opposite();
                assert_eq!(reverse.act(&map,Control::Back,|_|true),result);
                assert_eq!(reverse.node,to);
            }
          }
         }
        }
       }
      }
    }
    println!("cardinal: {count} maps, {moves} moved+relaunch+turn, {refused} rejected, {stopped} could not stand");
}
