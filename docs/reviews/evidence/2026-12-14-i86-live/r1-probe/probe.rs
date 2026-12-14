#[path="../../../desktop/src/preview/live.rs"] mod live;
#[path="../../../desktop/src/preview/pose.rs"] mod pose;
use bdrpg::{dungeon::{Boundary,BoundaryId,BoundaryKind,Dungeon,Edit,NodeId,Transition,TransitionId,TransitionKind},metrics::Dimensions,navigation::{LinkId,Traversal},spatial::{Cell,Side}};
use live::{Control,Player};
use pose::Pose;
fn main() {
    let [a,b,c]=[NodeId(0),NodeId(u64::MAX),NodeId(5)];
    let dirs=[Side::North,Side::East,Side::South,Side::West];
    let mut attempts=0;
    let mut poses=0;
    let mut grants=0;
    let mut denials=0;
    let mut blocked=0;
    for (i,(dx,dz)) in [(0,-1),(1,0),(0,1),(-1,0)].into_iter().enumerate() {
      for mode in 0..13 {
        for baseline in [-3,0,4] {
            let db=match mode {1|8|9=>1, 2=>-1, 6|7|10|11|12=>4, _=>0 };
            let n=if mode>=10 {3} else {1};
            let cell=Cell::new(-8,4,baseline);let dest=Cell::new(-8+dx*n,4+dz*n,baseline+db);
            let dimensions=Dimensions{door_height_mm:if mode==3{1799}else{1800},..Dimensions::default()};
            let mut edits=vec![Edit::Paint(a,cell),Edit::Paint(b,dest),Edit::SetDimensions(dimensions)];
            if baseline==0{edits.push(Edit::SetStart(Some(a)))}
            let barrier=match mode{3|4=>Some(BoundaryKind::Door),5=>Some(BoundaryKind::Wall),_=>None};
            if let Some(kind)=barrier {edits.push(Edit::SetBoundary(a,dirs[i],Boundary{id:BoundaryId(42),kind}));}
            if mode==8||mode==9 {edits.push(Edit::Paint(c,Cell::new(dest.x,dest.z,baseline))); }
            if mode==7||mode==9||mode>=10 {
              let kind=if mode==7 {TransitionKind::Portal}else{TransitionKind::Stair};
              edits.push(Edit::AddTransition(Transition{id:TransitionId(0),from:a,to:b,kind}));
              if mode==9||mode==10||mode==12 { edits.push(Edit::SetStairRun(TransitionId(0),true)); }
              if mode==12 {
                edits.push(Edit::AddTransition(Transition{id:TransitionId(u64::MAX),from:a,to:b,kind}));
                edits.push(Edit::SetStairRun(TransitionId(u64::MAX),true));
              }
            }
            let dungeon=Dungeon::default().edited(&edits).unwrap();
            let map=dungeon.compile();
            let start=Player::launch(&map,Some(a)).unwrap();
            assert_eq!(start.facing,Side::North);
            assert_eq!(Player::launch(&map,None).is_ok(),baseline==0);
            assert!(Player::launch(&map,Some(NodeId(777))).is_err());
            if mode==8||mode==9{assert!(Player::launch(&map,Some(c)).is_err());}
            for turn in [Control::Left,Control::Right] {
              let mut p=start;
              for k in 0..4{
                assert_eq!(p.facing,dirs[if turn==Control::Right{k}else{(4-k)%4}]);
                p.act(&map,turn,|_|unreachable!()).unwrap();
              }
              assert_eq!(p,start);
            }
            let can_traverse=matches!(mode,0|1|2|4|10);
            for (j,facing) in dirs.into_iter().enumerate() {
              for (offset,cmd) in [(0,Control::Forward),(2,Control::Back)] {
                for permit in [false,true] {
                    let mut p=Player{node:a,facing};
                    let mut asked=false;
                    let result=p.act(&map,cmd,|l|{asked=true;assert_eq!((l.from,l.to),(a,b));permit});
                    let intended=(j+offset)%4==i;
                    let allowed=intended&&can_traverse;
                    attempts+=1;
                    assert_eq!(asked,allowed,"{mode} {i} {j} {cmd:?}: {result:?}");
                    assert_eq!(result.is_ok(),allowed&&permit);
                    assert_eq!(p.facing,facing);
                    assert_eq!(p.node,if allowed&&permit{b}else{a});
                    if intended&&matches!(mode,8|9|12){assert_eq!(result,Err("Multiple routes this way"));}
                    if allowed&&!permit{assert_eq!(result,Err("Access denied"));denials+=1;}
                    if !allowed {blocked+=1;}
                    if let Ok(Some(link))=result {
                        grants+=1;
                        assert_eq!(link,if mode==10{LinkId::Transition(TransitionId(0))}else{LinkId::Neighbor(a,b)});
                        assert_eq!(map.traversal(link),Some(if mode==10{&Traversal::Stair}else{&Traversal::Walk}));
                        let from=dimensions.center(cell);
                        let to=dimensions.center(dest);
                        let mut last=0.;
                        for q in 0..=64{
                            let pose=Pose::between(&map,a,b,Some(link),j as i32,0,q as f64/64.).unwrap();
                            let foot=[pose.eye[0],pose.eye[1]-1.65,pose.eye[2]];
                            let d=(foot[0]-from[0])*dx as f64+(foot[2]-from[2])*dz as f64;
                            assert!(d>=last-1e-10&&d<=2.*n as f64+1e-10);
                            last=d;
                            assert!((foot[1]-from[1].min(to[1]))>=-1e-10&&(foot[1]-from[1].max(to[1]))<=1e-10);
                            if mode==1&&foot[1]>from[1]+1e-10&&foot[1]<to[1]-1e-10{assert!((d-0.75).abs()<1e-10);}
                            if mode==2&&foot[1]<from[1]-1e-10&&foot[1]>to[1]+1e-10{assert!((d-1.25).abs()<1e-10);}
                            if mode==10 {
                              let route=&map.stair_flight(TransitionId(0)).unwrap().route;
                              assert!(route.windows(2).any(|r|(0..3).all(|k| foot[k]+1e-10>=r[0][k].min(r[1][k])&&foot[k]-1e-10<=r[0][k].max(r[1][k]))));
                            }
                            if q==0||q==64{
                                let endpoint=if q==0{from}else{to};
                                for k in 0..3{assert!((foot[k]-endpoint[k]).abs()<1e-10);}
                            }
                            poses+=1;
                        }
                        if mode==10{assert!(p.act(&map,if offset==0{Control::Back}else{Control::Forward},|_|unreachable!()).is_err());}
                    }
                }
              }
            }
        }
      }
    }
    println!("{attempts} attempts, {grants} moved, {denials} denied after geometry, {blocked} never reached permission, {poses} eye samples");
}
