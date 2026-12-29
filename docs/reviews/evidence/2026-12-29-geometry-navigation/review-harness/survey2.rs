pub fn survey() {
    use bdrpg::dungeon::{Boundary,BoundaryId,BoundaryKind::*,Dungeon,Edit,NodeId};
    use bdrpg::spatial::{Cell,Side};
    use OrthographicView::*;
    let floor=|n,x,z,y| Edit::Paint(NodeId(n),Cell::new(x,z,y));
    let wall=|n,side,kind| Edit::SetBoundary(NodeId(n),side,Boundary{id:BoundaryId(n),kind});
    let compiled=Dungeon::default().edited(&[
        Edit::SetExteriorWalls(false),
        floor(1,-2,1,-1),floor(2,-1,1,0),floor(3,0,1,1),
        Edit::SetSmoothUphill(NodeId(1),true),Edit::SetSmoothUphill(NodeId(2),true),
        floor(4,4,-3,0),wall(4,Side::South,Door),
        floor(5,4,-4,0),wall(5,Side::North,Wall),
        floor(6,8,0,1),floor(7,8,1,0),
    ]).unwrap().compile();
    let size=[192,128];
    let render=|v,c| rasterize_camera(&compiled,v,size,Some(c)).unwrap();
    let camera=|center| OrthographicCamera{center,span:2.,min_span:0.1,max_span:100.};
    let sample=|r:&Raster,x:usize,y:usize,rgb:[u8;3],depth:f64|{
        let i=y*192+x;
        let color=r.image.pixels[i];
        println!("{x} {y} {color:?} {:.9} expected {rgb:?} {depth}",r.depth[i]);
        assert_eq!(color,Color32::from_rgb(rgb[0],rgb[1],rgb[2]));
        assert!((r.depth[i]-depth).abs()<1e-7);
    };
    // The 4m run spans x=-3..1 z=2..4. Its grade is 1/8.
    // At x=-1.5,z=3, 64 px/m puts checker x=-2 at column 64.
    let mut c=camera([-1.5,3.]);
    let r=render(Top,c);
    for (x,y) in [(0,0),(63,127),(64,0),(95,80),(191,127)] {
        let d=(x as f64+0.5-128.)/512.;
        sample(&r,x,y,if x<64 {[103,123,145]} else {[86,105,126]},d);
    }
    // Cursor lies 0.5m left and 0.25m below center. At 2x the
    // checker edge stays at pixel 64 and the floor still fills the view.
    assert!(c.zoom_about(size,[64.,80.],2.));
    assert_eq!(c.center,[-1.75,3.125]);
    let r=render(Top,c);
    sample(&r,63,0,[103,123,145],-0.125-0.5/1024.);
    sample(&r,64,127,[86,105,126],-0.125+0.5/1024.);
    assert!(c.pan(size,[13.,-21.]));
    let r=render(Top,c);
    sample(&r,76,127,[103,123,145],-0.125-0.5/1024.);
    sample(&r,77,0,[86,105,126],-0.125+0.5/1024.);
    for (view,center) in [(Front,[9.,-1.4]),(Side,[-5.,-1.4]),(Top,[9.,-5.])] {
        let mut c=camera(center);
        assert!(c.zoom_about(size,[144.,32.],4.));
        assert_eq!(c.center,[center[0]+0.5625,center[1]-0.375]);
        assert!(c.pan(size,[-16.,8.]));
        assert_eq!(c.center,[center[0]+0.625,center[1]-0.40625]);
    }
    let door=render(Front,camera([9.,-1.8]));
    sample(&door,42,97,[236,185,91],-3.9);
    sample(&door,148,97,[236,185,91],-3.9);
    sample(&door,96,12,[236,185,91],-3.9);
    sample(&door,96,97,[166,180,200],-7.9);
    let step=render(Front,camera([17.,-0.125]));
    sample(&step,92,65,[76,164,161],2.);
    // Independently scan a triangle cutting every side of a 19 x 13 raster.
    let size=[19,13];
    let v=|x:f64,y:f64| Vertex{xy:[x,y],depth:17.-x/4.+y/2.,along:(x-5.)/3.};
    for order in [false,true] {
        let mut r=Raster{fit:Fit::new(Top,size,[0.,0.],[1.,1.]).unwrap(),image:ColorImage::filled(size,VOID),depth:vec![f64::NEG_INFINITY;247]};
        let p=[v(-9.,-4.),v(28.,-4.),v(9.5,17.)];
        let q=p.map(|v| Vertex{depth:v.depth-0.125,..v});
        for near in [order,!order] {
            if near {r.triangle(p,Paint::Ramp(0,FloorColors{cell_m:2.,transverse:1}));}
            else {r.triangle(q,Paint::Solid(Color32::RED));}
        }
        for y in 0..13 {
            for x in 0..19 {
                let i=y*19+x;
                let (u,w)=(x as f64+0.5,y as f64+0.5);
                if (u-9.5).abs()*42. <= 37.*(17.-w) {
                    let rgb=if x<5 || (11..17).contains(&x) {[86,105,126]} else {[103,123,145]};
                    assert_eq!(r.image.pixels[i],Color32::from_rgb(rgb[0],rgb[1],rgb[2]));
                    assert!((r.depth[i]-(17.-u/4.+w/2.)).abs()<1e-8);
                } else {assert_eq!(r.depth[i],f64::NEG_INFINITY);}
            }
        }
        let before=r.image.pixels.clone();
        for (a,b) in [(v(-1.,-1.),v(-1.,22.)),(v(19.,-8.),v(19.,24.)),(v(-7.,13.),v(29.,13.)),(v(-9.,-0.1),v(27.,-0.1))] {
            r.line(a,b,Paint::Solid(Color32::RED));
        }
        assert_eq!(before,r.image.pixels);
        println!("247 pixels + four outside edges order={order}");
    }
}
