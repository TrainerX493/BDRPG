#[path="base_scene.rs"] mod base;
#[path="../../desktop/src/preview/scene.rs"] mod head;
#[path="../../fixtures/bridge.rs"] mod bridge;
use bdrpg::{dungeon::{Dungeon,Edit,NodeId,TransitionId,Transition,TransitionKind},navigation::{CompiledMap,Block,LinkId,Traversal},metrics::Dimensions,spatial::Cell};
use bevy_egui::egui::Color32;
use std::{f64::consts::{PI,FRAC_PI_2},hint::black_box,time::Instant};
type Point=[f64;3];
const VOID: Color32=Color32::from_rgb(28,33,43);
fn flight(lo:Cell,hi:Cell,d:Dimensions,dir:usize,derived:bool,kind:TransitionKind)->CompiledMap{
    let mut ops=vec![Edit::SetDimensions(d),Edit::Paint(NodeId(1),lo),Edit::Paint(NodeId(2),hi)];
    for (i,a,b) in [(1,1,2),(2,2,1)]{
        if dir&i!=0 {
            let id=TransitionId(i as u64);
            ops.push(Edit::AddTransition(Transition{id,from:NodeId(a),to:NodeId(b),kind}));
            if derived {ops.push(Edit::SetStairRun(id,true));}
        }
    }
    Dungeon::default().edited(&ops).unwrap().compile()
}
// Independent ray/rectangle intersections. Tilted and parallel views exercise clipping and depth.
// Discard edge ties to avoid treating opposite boundary inclusion rules as missing faces.
fn ref_hit(rects:&[(Block,usize)],eye:Point,ray:Point)->Option<bool>{
    let mut nearest=f64::INFINITY;
    let mut riser=Some(false);
    for &(box3,axis) in rects {
        if ray[axis].abs()<1e-10{continue;}
        let dist=(box3.min[axis]-eye[axis])/ray[axis];
        if dist<=0.0 || dist>nearest+1e-9 { continue; }
        let mut margin=f64::INFINITY;
        for a in 0..3{
            if a!=axis{
                let pt=eye[a]+dist*ray[a];
                margin=margin.min((pt-box3.min[a]).min(box3.max[a]-pt));
            }
        }
        if margin < -1e-9 { continue; }
        riser=if margin < 1e-9 || (dist-nearest).abs()<1e-9 {None} else {Some(axis!=1)};
        nearest=dist;
    }
    riser
}
fn check() {
    let mut counts=[0_usize;7];
    let directions=[(0,-1,0.),(1,0,FRAC_PI_2),(0,1,PI),(-1,0,-FRAC_PI_2)];
    for (dx,dz,yaw) in directions {
        for (nr,levels,d) in [
            (2,12,Dimensions::default()),(1,1,Dimensions::default()),
            (1,4,Dimensions::default()),
            (3,11,Dimensions{cell_mm:2003,elevation_mm:173,body_width_mm:453,step_mm:201,tread_min_mm:99,..Dimensions::default()})
        ] {
            let lo=Cell::new(-3,5,-7);
            let hi=Cell::new(-3+dx*nr,5+dz*nr,-7+levels);
            let (low,high)=(d.center(lo),d.center(hi));
            let axis=if dx==0 {2}else{0};
            let up=flight(lo,hi,d,1,true,TransitionKind::Stair);
            let down=flight(lo,hi,d,2,true,TransitionKind::Stair);
            let both=flight(lo,hi,d,3,true,TransitionKind::Stair);
            assert_eq!(up.traversal(LinkId::Transition(TransitionId(1))),Some(&Traversal::Stair));
            assert!(up.stair_flight(TransitionId(2)).is_none());
            assert!(down.stair_flight(TransitionId(1)).is_none());
            let stairs=up.stair_flight(TransitionId(1)).unwrap();
            let mirror=down.stair_flight(TransitionId(2)).unwrap();
            assert!(stairs.treads.iter().eq(mirror.treads.iter().rev()));
            let mut rects=vec![];
            let half=d.cell_meters()/2.;
            for [x,y,z] in [low,high]{
                rects.push((Block{min:[x-half,y,z-half],max:[x+half,y,z+half]},1));
            }
            let mut last=low[1];
            for &surface in &stairs.treads {
                rects.push((surface,1));
                let mut r=surface;
                if dx+dz>0 {r.max[axis]=r.min[axis];}else{r.min[axis]=r.max[axis];}
                r.min[1]=last;
                last=surface.min[1];
                rects.push((r,axis));
            }
            let run=(high[axis]-low[axis]).abs();
            let rise=high[1]-low[1];
            for (i,(along,across,height,turn)) in [
                (0.,0.,1.65,0.),(-2.153,0.017,1.654,0.03),
                (run,0.,rise+1.65,PI),(run-0.35,0.05,rise+0.54,PI-0.11),
                (0.13,2.7,0.1,-FRAC_PI_2),(0.6,0.2,1.1,0.53),
                (0.71,-1.53,1.51,0.91),(run*0.5,0.3,-0.483,PI+0.092),
                (run*0.5,-0.33,-0.59,-0.173),(run*0.58,-2.12,0.693,1.087),
                (0.25,0.2,0.124,FRAC_PI_2),(0.25,0.,0.12,0.0)
            ].into_iter().enumerate(){
                let eye=[low[0]+along*dx as f64-across*dz as f64, low[1]+height,low[2]+along*dz as f64+across*dx as f64];
                let angle=yaw+turn;
                let (sn,cs)=angle.sin_cos();
                let [w,h]=if i%2==0{[93,61]}else{[148,82]};
                let f=(w as f64)/2./40_f64.to_radians().tan();
                let draw=|m|head::render(m,eye,angle,[w,h]);
                let im=draw(&up);
                assert!(im==draw(&down));
                assert!(im==draw(&both));
                let prior=base::render(&up,eye,angle,[w,h]);
                counts[0]+=1;
                for j in 0..h{
                    for col in 0..w{
                        let t=(col as f64+0.5-w as f64/2.)/f;
                        let u=(h as f64/2.-j as f64-0.5)/f;
                        let ray=[sn+cs*t,u,-cs+sn*t];
                        let pixel=im[(col,j)];
                        let old=prior[(col,j)];
                        let Some(riser)=ref_hit(&rects,eye,ray) else {counts[1]+=1;continue};
                        let ix=if riser {2}else{3};counts[ix]+=1;
                        if riser&&pixel==VOID {counts[4]+=1;}
                        if !riser&&pixel!=old {counts[5]+=1;}
                        if riser&&pixel==old {counts[6]+=1;}
                    }
                }
            }
        }
    }
    println!("poses, ties, exposed fronts, unchanged area, missing front pixels, unrelated changes, false negatives = {counts:?}");
    assert_eq!(&counts[4..],&[0,0,0]);
}
fn controls(){
    let lo=Cell::new(0,0,0); let hi=Cell::new(0,-2,12);
    let d=Dimensions::default();
    let eye=[1.,1.65,1.];
    for map in [Dungeon::default().compile(),flight(lo,hi,d,1,false,TransitionKind::Stair),
        flight(lo,hi,d,1,false,TransitionKind::Portal),
        flight(lo,Cell::new(1,-2,12),d,1,true,TransitionKind::Stair),
        flight(lo,Cell::new(0,-81,1025),d,1,true,TransitionKind::Stair)]{
        assert!(map.stair_flight(TransitionId(1)).is_none());
        for dim in [[0,0],[0,1],[1,0],[1,1],[16,9],[305,171],[768,432]]{
            assert!(base::render(&map,eye,0.,dim)==head::render(&map,eye,0.,dim));
        }
    }
    for (x,z) in [(0,0),(i32::MIN,i32::MAX),(i32::MAX,i32::MIN+2)]{
        let lo=Cell::new(x,z,-100);
        let hi=Cell::new(x,z-2,-88);
        let map=flight(lo,hi,d,1,true,TransitionKind::Stair);
        let snapshot=map.clone();
        let mut eye=d.center(lo);eye[1]+=1.65;
        for [w,h] in [[1,1],[16,9],[93,52],[427,240],[768,432]]{
            let im=head::render(&map,eye,0.,[w,h]);
            assert!((0..h).all(|j|im[(w/2,j)]!=VOID));
        }
        assert!(map==snapshot);
    }
    let boundary=flight(lo,Cell::new(0,-81,1024),d,1,true,TransitionKind::Stair);
    assert_eq!(boundary.stair_flight(TransitionId(1)).unwrap().treads.len(),1024);
    assert!(head::render(&boundary,eye,0.,[768,432])[(383,216)]!=VOID);
    println!("Empty/portal/abstract/diagonal/1025 refused, empty sizes, grid extrema, 1024-flight OK");
}
fn bench(){
    let bridge=bridge::map().compile();
    let maps=[("foot", [17.,1.65,7.],0.),("turn",[17.,1.65,7.],0.71),("under",[9.,1.65,7.],FRAC_PI_2),("deck",[9.,4.65,7.],-PI)];
    for (tag,eye,angle) in maps {
        let mut times=[vec![],vec![]];
        for i in 0..54 {
            for slot in [i%2, 1-i%2]{
                let draw=if slot==0{base::render}else{head::render};
                let start=Instant::now();
                let im=black_box(draw(black_box(&bridge),black_box(eye),angle,[768,432]));
                let elapsed=start.elapsed().as_micros();drop(im);
                if i>=4 {times[slot].push(elapsed);}
            }
        }
        for (slot,mut v) in times.into_iter().enumerate(){
            println!("{tag} {slot} us {v:?}");
            v.sort();
            println!("{tag} {slot} min/median/p95/max us = {}/{}/{}/{}",v[0],(v[24]+v[25])/2,v[47],v[49]);
        }
    }
}
fn main(){controls();check();bench();}
