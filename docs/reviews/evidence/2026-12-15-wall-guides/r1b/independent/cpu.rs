// Independent controls. Include only unmodified renderer, pose and view from pinned sources.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::CompiledMap;
use bdrpg::spatial::{Cell,Elevation,Side};
use bevy_egui::egui::{self,vec2,pos2,Rect,TextureHandle};
use std::f64::consts::{FRAC_PI_4,PI};
mod old;
mod scene;
mod pose;
use pose::Pose;
include!("view.rs");
fn cell(x:i32,z:i32,n:i32)->Cell {Cell{x,z,level:Elevation::from_tenths(n).unwrap()}}
fn boundary(side:Side,kind:BoundaryKind)->Edit {
    Edit::SetBoundary(NodeId(1),side,Boundary{id:BoundaryId(1),kind})
}
fn map(e:&[Edit])->CompiledMap{Dungeon::default().edited(e).unwrap().compile()}
fn main() {
    let focal=384./40f64.to_radians().tan();
    let sz=[768,432];
    let dims=Dimensions{elevation_mm:271,..Default::default()};
    let n=NodeId(1);
    let corner=map(&[
        Edit::SetDimensions(dims),Edit::SetExteriorWalls(true),Edit::Paint(n,cell(0,0,-60)),
        boundary(Side::North,BoundaryKind::Wall)]);
    let grade=map(&[
        Edit::SetDimensions(dims),Edit::SetExteriorWalls(true),Edit::Paint(n,cell(0,0,-60)),
        Edit::Paint(NodeId(2),cell(1,0,-52)),Edit::Paint(NodeId(3),cell(2,0,-44)),
        Edit::SetSmoothUphill(n,true),Edit::SetSmoothUphill(NodeId(2),true)]);
    assert_eq!(grade.smooth_runs().len(),1);
    let mut total=0;
    let mut least=i32::MAX;
    let mut verify=|img:&egui::ColorImage,col:usize,depth:f64,eye:f64,lo:i32,hi:i32|{
        for tick in lo..=hi {
            let r=|n:f64| {
                let y=(216.+(eye-n*0.0271)*focal/depth).floor() as usize;
                img[(col,y)].r() as i32
            };
            let line=r(tick as f64); let gap=r(tick as f64+0.5);
            assert!(gap>80 && gap-line>=6,"x={col} n={tick} y={eye} line={line} gap={gap}");
            least=least.min(gap-line); total+=1;
        }
    };
    for k in 0..13{
        let ey=-0.125+0.00207*k as f64;
        let img=scene::render_sampled(&corner,[1.,ey,1.],FRAC_PI_4,sz,[393,221]);
        for c in [30,102,275,371,383,384,396,492,665,737]{
            let d=0.9*2f64.sqrt()/(1.+((c as f64-383.5)/focal).abs());
            verify(&img,c,d,ey,-15,6);
        }
        // At x=2.01 both faces meet a plane at -55.96 ticks. -55..-53 are
        // on the contact fill; -51 and above are on the rectangular wall.
        let ey=-1.411+0.00207*k as f64;
        for yaw in [0.,PI]{
            let img=scene::render_sampled(&grade,[2.01,ey,1.],yaw,sz,[393,221]);
            for c in [382,383,384,385]{verify(&img,c,0.9,ey,-55,-44);}
        }
    }
    println!("271 mm, 13 phases, signed corner and both graded contacts: {total} marks, minimum red contrast {least}");
    let mut pixels=0;
    let step=[Edit::Paint(n,cell(0,0,-5)),Edit::Paint(NodeId(2),cell(0,-1,3))];
    for m in [
        map(&[Edit::Paint(n,cell(0,0,-5)),boundary(Side::North,BoundaryKind::Door)]),
        map(&[Edit::Paint(n,cell(0,0,-5)),boundary(Side::North,BoundaryKind::Opening)]),
        map(&step),
        map(&[step[0].clone(),step[1].clone(),Edit::SetSmoothUphill(n,true)]),
        map(&[Edit::Paint(n,cell(0,0,-5)),Edit::Paint(NodeId(2),cell(0,-2,35)),
           Edit::AddTransition(Transition{id:TransitionId(1),from:n,to:NodeId(2),kind:TransitionKind::Stair}),
           Edit::SetStairRun(TransitionId(1),true)])
    ] {
        for i in 0..13{
            let eye=[0.923,i as f64*0.218-0.074,1.61];
            let yaw=(i as f64-6.)*0.082;
            let a=old::render(&m,eye,yaw,[515,289]);
            let b=scene::render_sampled(&m,eye,yaw,[515,289],[258,145]);
            assert!(a.pixels==b.pixels);pixels+=b.pixels.len();
        }
    }
    println!("65 views of door, opening, step, smooth and flight: {pixels} non-wall pixels unchanged");
    for mm in [250,25] {
        let m=map(&[Edit::SetDimensions(Dimensions{elevation_mm:mm,..Default::default()}),
            Edit::Paint(n,cell(0,-1,-20)),boundary(Side::South,BoundaryKind::Wall)]);
        let ctx=egui::Context::default();
        let pose=Pose{eye:[1.,0.743,4.],yaw:0.};
        let mut view=View::default(); let mut id=None;
        for (scale,upload) in [(1.,true),(1.,false),(1.25,true),(1.25,false),(1.9541985,true),(2.4,false),(1.,true)] {
            let mut input=egui::RawInput{screen_rect:Some(Rect::from_min_size(pos2(0.,0.),vec2(1100.,800.))),..Default::default()};
            input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().native_pixels_per_point=Some(scale);
            let out=ctx.run_ui(input,|ui|{
                let rect=view.show(ui,&m,pose,vec2(393.,393.*9./16.));
                assert!((rect.width()*ui.pixels_per_point()-393.*scale).abs()<0.1);
            });
            let handle=&view.image.as_ref().unwrap().1;
            assert_eq!(handle.size(),sz);
            assert_eq!(*id.get_or_insert(handle.id()),handle.id());
            let delta=out.textures_delta.set.get(&handle.id());
            assert_eq!(delta.is_some(),upload);
            if let Some(delta)=delta {
                let egui::ImageData::Color(img)=&delta[0].image;
                let red=|y:usize|img[(384,y)].r();
                let row=|tick:f64|(216.+(0.743-tick*0.025)*focal/3.9).floor() as usize;
                let dips:Vec<_>=(row(10.)-1..=row(0.)+1).filter(|&r|red(r-1)>red(r)&&red(r)<=red(r+1)).collect();
                let n=if scale>1.9 {11} else if mm==25 {0} else {2};
                println!("static cap {mm} mm/level {scale}x: raw minima {dips:?}");
                assert_eq!(dips.len(),n);
            }
            out.drop_without_applying_deltas();
        }
        // Vertical and oblique samples of the same face; check for either tier surviving below Nyquist.
        let mut cases=0;
        for (size,samples) in [([127,609],[64,307]),([768,432],[386,217]),([768,432],[960,540]),([455,259],[230,130])]{
            let f=size[0] as f64/2./40f64.to_radians().tan();
            for angle in [-68f64,0.,68.] {
                let yaw=angle.to_radians();
                let center=size[0]/2;
                let height=size[1] as f64/2.;
                // Offset to put a constant-Z point at the center sampled column.
                let q=(center as f64+0.5-size[0] as f64/2.)/f;
                let normal=yaw.cos()-q*yaw.sin();
                let span_mm=0.025;
                let dp=span_mm*f*(samples[1] as f64/size[1] as f64).min(1.)/1.79;
                let row=(height+0.22*f).floor() as usize;
                let y=(row as f64+0.5-height)*dp/f;
                let mut r=None;
                for phase in 0..11 {
                    let eye=[1.-(yaw.sin()+q*yaw.cos())*dp,y+0.1+phase as f64*0.0025,0.1+normal*dp];
                    let img=scene::render_sampled(&m,eye,yaw,size,samples);
                    let red=img[(center,row)].r();
                    assert!(red>55);
                    assert_eq!(*r.get_or_insert(red),red,"mm={mm} size={size:?} angle={angle} phase={phase}");
                    cases+=1;
                }
            }
        }
        println!("{mm} mm/level suppressed tier, tall/narrow, enlarged and oblique: {cases} phase checks");
    }
}
