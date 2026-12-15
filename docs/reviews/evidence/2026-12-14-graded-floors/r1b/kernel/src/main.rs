//! BDRPG PR111 R1b. Replay as a standalone executable with bdrpg as a path dependency.
use bdrpg::dungeon::{Boundary,BoundaryId,BoundaryKind,Dungeon,Edit,NodeId as N,Transition,TransitionId as T,TransitionKind};
use bdrpg::layout::{LayoutEdit as L,Surface,SurfaceId as S,SurfaceRef};
use bdrpg::metrics::Dimensions as D;
use bdrpg::navigation::{FollowError as F, LinkId as K, Obstruction as O, SmoothUphillStatus as U, Travel, Traversal as V};
use bdrpg::spatial::{Cell, Elevation as E, Side};
use std::time::Instant;
const A:N=N(1); const B:N=N(2); const C:N=N(3); const R:N=N(4);
const DIRECTIONS:[(i32,i32,Side);4]=[(1,0,Side::East),(-1,0,Side::West),(0,-1,Side::North),(0,1,Side::South)];
fn cell(x:i32,z:i32,y:i32)->Cell{Cell{x,z,level:E::from_tenths(y).unwrap()}}
fn paint(n:N,x:i32,z:i32,h:i32)->Edit{Edit::Paint(n,cell(x,z,h))}
fn surface(n:u64,min:[i64;2],max:[i64;2],h:i32)->Edit{
Edit::Layout(L::AddSurface(S(n),Surface{min,max,level:E::from_tenths(h).unwrap()}))}
fn all_levels(){
 let mut count=0;
 for i in -327_681..=327_671{
   let Some(l)=E::from_tenths(i) else{assert!(i< -327680||i>327670);continue};
   assert_eq!(l.tenths(),i);
   assert_eq!(l.to_string().parse::<E>(),Ok(l));
   assert_eq!(l.rounded_level(),(f64::from(i)/10.).round() as i16);
   if i%10==0{assert_eq!(l,E::from_level((i/10) as i16));}else{assert_eq!(l.whole_level(),None);}
   count+=1;
 }
 assert_eq!(count,655351);
 println!("{} ticks: parse/display, whole mapping, bands, out-of-range controls OK",count);
}
fn chains(){
 let mut maps=0;let mut samples=0;
 for (dx,dz,side) in DIRECTIONS{
 for width in [1,479,500,1181,1982]{
 for rises in [[6,6],[1,9],[10,2]]{
 for mask in 0..=3 {
   let [a,b]=rises;
   let dims=D{cell_mm:1983,body_width_mm:width,..D::default()};
   let edits=[Edit::SetDimensions(dims),paint(A,0,0,0),paint(B,dx,dz,a),paint(C,2*dx,2*dz,a+b),paint(R,-dx,-dz,0),Edit::SetSmoothUphill(A,mask&1!=0),Edit::SetSmoothUphill(B,mask&2!=0)];
   let d=Dungeon::default().edited(&edits).unwrap();let m=d.compile();
   assert_eq!(m.links().len(),6);
   assert_eq!(m.ramps().len(),(mask as i32).count_ones() as usize);
   if mask==3{assert_eq!(m.smooth_runs().len(),if a==b{1}else{2});assert!(m.graded_floor_flats(B).unwrap().is_empty());}
   if mask==0 {assert_eq!(m.step_risers().len(),2);}
   assert!(!m.links().contains_key(&K::Neighbor(A,C)));
   let n=[R,A,B,C];
   let mut p=m.try_preview_at(R).unwrap();
   let bound=width as f64*0.0005;
   let scale=1.983;
   let ha=a as f64*0.025;let hb=b as f64*0.025;
   let at=|x:f64|{
    if x<0.{0.}else if x<scale{
     if mask&1!=0{x/scale*ha}else if x<scale*0.5{0.}else{ha}
    } else if mask&2!=0 {ha+hb*(x/scale-1.).min(1.)}else if x<1.5*scale{ha}else{ha+hb}
   };
   for i in 0..3{
     let (s,t)=(n[i],n[i+1]);
     let k=K::Neighbor(s,t);let kr=K::Neighbor(t,s);
     let r=m.walk_route(k).unwrap(); let back=m.walk_route(kr).unwrap();
     assert!(r.points().iter().eq(back.points().iter().rev()));
     assert_eq!(r.points().first(),m.standing_center(s).as_ref());
     assert_eq!(r.points().last(),m.standing_center(t).as_ref());
     assert_eq!(p.try_follow(k,|_|false),Err(F::Denied));
     assert_eq!(p.current(),s);
     assert!(p.follow(k));assert_eq!(p.current(),t);
     for leg in r.points().windows(2){
       if leg[0][0]==leg[1][0] && leg[0][2]==leg[1][2]{assert!((leg[0][1]-leg[1][1]).abs()<=0.250000001);continue}
       for q in 0..17 {
         let t=(q as f64+0.314)/17.;
         let v=|i:usize|leg[0][i]+t*(leg[1][i]-leg[0][i]);
         let x=(v(0)-scale/2.)*dx as f64+(v(2)-scale/2.)*dz as f64;
         let want=at(x+bound);
         assert!((v(1)-want).abs()<2e-12,"{mask}, width={width} {x}, got {} want {want}",v(1));samples+=1;
       }
     }
   }
   for i in (0..3).rev(){assert!(p.follow(K::Neighbor(n[i+1],n[i])));}
   assert_eq!(p.current(),R);
   if mask==3{
    for (at,face) in [(A,side),(B,side.opposite())]{
      let block=|kind|Edit::SetBoundary(at,face,Boundary{id:BoundaryId(1),kind});
      let locked=d.edited(&[block(BoundaryKind::Wall)]).unwrap().compile();
      assert!(!locked.ramps().contains_key(&A));assert!(!locked.links().contains_key(&K::Neighbor(A,B)));
      let door=d.edited(&[block(BoundaryKind::Door)]).unwrap().compile();
      let k=K::Neighbor(A,B);assert_eq!(door.links()[&k].travel,Travel::Door(BoundaryId(1)));
      let mut pp=door.try_preview_at(A);
      if width<=1200{assert_eq!(pp.as_mut().unwrap().try_follow(k,|_|false),Err(F::Denied));}
      else{assert!(matches!(door.traversal(k),Some(V::Blocked(O::AuthoredBoundary(..)))));}
    }
    let stack=d.edited(&[paint(N(5),dx,dz,-1)]).unwrap().compile();
    assert!(!stack.ramps().contains_key(&A));
   }
   maps+=1;
 }}}}
 println!("{maps} mixed four-way chains: {samples} independent footprint samples, stops, reversal, stacks, walls and doors OK");
}
fn roof_cases(){
 let mut n=0;
 for (dx,dz,_) in DIRECTIONS{
 for (x,h) in [(i32::MIN+2,-327680),(-2,-1),(0,0),(i32::MAX-2,327560)]{
 // Support just before the back edge leaves the roof is
 // rise*(j/d + body_width/cell - 1/2), expressed in local tick units.
 let cases:[(i64,i64,i64,i64,i64,i64,i64,i64);9]=[
 (2010,603,10,7,8,84,251,2008),(2010,603,10,7,8,84,251,2009),(2010,603,10,7,8,84,251,2007),
 (2001,500,65522,25749,7,73,250,1800),(2001,500,65522,25748,7,73,250,1800),
 (2000,500,48,36,6,83,251,2008),(2000,500,48,36,6,83,251,2009),
 (2000,500,48,35,6,83,251,2008),(2000,500,48,37,6,83,251,2008)
 ]; for (cm,w,d,j,r,k,em,bh) in cases{
    let dims=D{cell_mm:cm as _,body_width_mm:w as _,elevation_mm:em as _,body_height_mm:bh as _,..D::default()};
    let o=i64::from(x)*d;
    let (mut lo,mut hi)=([o,o],[o+d,o+d]); let axis=usize::from(dx==0);
    if dx+dz>0{hi[axis]=o+j}else{lo[axis]=o+d-j}
    let m=Dungeon::default().edited(&[Edit::SetDimensions(dims),Edit::Layout(L::SetSubdivisions(d as u16)),
    paint(A,x,x,h),paint(B,x+dx,x+dz,h+r as i32),Edit::SetSmoothUphill(A,true),surface(1,lo,hi,h+k as i32),surface(2,lo,hi,h+k as i32)]).unwrap().compile();
    let penetration=r*em*(2*j*cm+2*w*d-cm*d)+(10*bh-k*em)*2*cm*d;
    for (a,b) in [(A,B),(B,A)]{
      let mut p=m.try_preview_at(a).unwrap();
      let got=p.try_follow(K::Neighbor(a,b),|_|{assert!(penetration<=0);true});
      let want=if penetration<=0{Ok(())}else{Err(F::Blocked(O::Surface(SurfaceRef::Custom(S(1)))))};
      assert_eq!(got,want); n+=1;
    }
 }}}
 println!("{n} translated and reversed roof contacts incl exact tie and small penetration OK");
}
fn flights(){
 let mut n=0;
 for (dx,dz,_) in DIRECTIONS{
 for x in [i32::MIN+4,0,i32::MAX-4]{
 for rev in [false,true]{
 // departure, arrival, added and removed patches, and three overhead controls
 for (start,end,height,to,conflict) in [(-10,20,10,B,true),(-10,20,10,R,true),(-4,23,6,R,true),(60,90,10,R,false),(70,100,10,R,false),(80,110,10,R,false)]{
  let distance=if start== -4{3}else{2};
  let (s,t)=if rev{(to,C)}else{(C,to)};
  let d=Dungeon::default().edited(&[
    paint(A,x,x,0),paint(B,x+dx,x+dz,height),paint(C,x-dx,x-dz,start),
    paint(R,x+distance*dx,x+distance*dz,end),
    Edit::AddTransition(Transition{id:T(1),from:s,to:t,kind:TransitionKind::Stair}),Edit::SetStairRun(T(1),true)
  ]).unwrap();
  let base=d.compile();let after=d.edited(&[Edit::SetSmoothUphill(A,true)]).unwrap().compile();
  assert_eq!(base.links(),after.links());
  assert_eq!(base.stair_flight(T(1)),after.stair_flight(T(1)));
  assert_eq!(after.smooth_uphill_status(A),Some(if conflict{U::LegacyFlight}else{U::Inferred}));
  let k=K::Transition(T(1));
  assert_eq!(base.traversal(k),after.traversal(k));
  if start== -4{assert_eq!(after.traversal(k),Some(&V::Blocked(O::Surface(SurfaceRef::Floor(B)))))}
  else{assert_eq!(after.traversal(k),Some(&V::Stair));}
  if !conflict{
    for (u,v) in [(A,B),(B,A)]{
     let expected=if start==60{V::Blocked(O::StairTread(T(1)))}else{V::Walk};
     assert_eq!(after.traversal(K::Neighbor(u,v)),Some(&expected));
    }
  }
  n+=1;
 }}}}
 println!("{n} flight combinations: directional, added/removed surfaces and underpasses OK");
}

fn seam(cm:i64,w:i64,d:i64,z:i32,j:i64,smooth:bool){
 // R is the first flat landing off A's profile. A rises to B; C is one square beyond R on the flat side.
 let o=i64::from(z)*d;
 let dims=D{cell_mm:cm as _,body_width_mm:w as _,..D::default()};
 let data=Dungeon::default().edited(&[
   Edit::SetDimensions(dims),Edit::Layout(L::SetSubdivisions(d as _)),
   paint(A,1,z,0),paint(B,2,z,6),paint(R,0,z,0),paint(C,-1,z,0),
   Edit::SetSmoothUphill(A,smooth),surface(3,[0,o+j],[d,o+d],70)
 ]).unwrap();
 let m=data.compile();
 let overlap=(cm+w)*d-2*cm*j;
 let should_block=overlap>0;
 let mut p=m.try_preview_at(A).unwrap();
 let mut permits=0;
 let enter=p.try_follow(K::Neighbor(A,R),|_|{permits+=1;true});
 let start=m.try_preview_at(R).err();
 let back=m.traversal(K::Neighbor(R,A)).unwrap();
 let ordinary=m.traversal(K::Neighbor(R,C)).unwrap();
 let bad=start.is_some()!=should_block || enter.is_err()!=should_block || (*ordinary!=V::Walk)!=should_block;
 println!("{} cell={} width={} sub={} z={} j={} smooth={} overlap={}/{}mm enter={:?} calls={} at={} start={:?} back={:?} next={:?}",if bad{"MISMATCH"}else{"control"},cm,w,d,z,j,smooth,overlap,2*d,enter,permits,p.current().0,start,back,ordinary);
}
fn boundary_cases(){
 for j in [26,27,28]{seam(1990,1592,30,0,j,true);}
 seam(1990,1592,30,0,27,false);
 for cm in 1998i64..2015 {
   let d=65534;
   for w in 400..=1100{
     let j=(cm+w)*d/(2*cm);
     let diff=(cm+w)*d-2*cm*j;
     if !(1..=8).contains(&diff){continue;}
     for z in [i32::MAX-1,i32::MIN+1]{
       let limit=((i64::from(z)*d+j) as f64)*(cm as f64/d as f64)-(w as f64/2.);
       if limit>=(f64::from(z)+0.5)*cm as f64{
         seam(cm,w,d,0,j,true); seam(cm,w,d,z,j,true); seam(cm,w,d,z,j+1,true);return;
       }
     }
   }
 }
}
fn scale(){
 for size in [64i32,128]{
 for stride in [0,4096,1]{
  let mut edits=vec![];
  for z in 0..size{for x in 0..size{
   let i=z*size+x;
   let id=N(i as u64+1);
   edits.push(paint(id,x,z,x));
   if x+1<size && stride>0 && i%stride==0{edits.push(Edit::SetSmoothUphill(id,true));}
  }}
  let d=Dungeon::default().edited(&edits).unwrap();
  let mut ts=vec![];let mut ramps=0;
  for _ in 0..3{
    let start=Instant::now();let m=d.compile();
    ts.push(start.elapsed().as_micros());ramps=m.ramps().len();
    assert_eq!(m.links().len(),(4*size*(size-1))as usize);
    assert_eq!(m.obstructed_floors().len(),0);
  }
  let status=std::fs::read_to_string("/proc/self/status").unwrap();
  let peak=status.lines().find(|s|s.starts_with("VmHWM:")).unwrap();
  println!("size={} ramps={} compile_us={:?} cumulative_process_{}",size,ramps,ts,peak);
 }}
}
fn main(){
 boundary_cases();all_levels();roof_cases();flights();chains();scale();
}
