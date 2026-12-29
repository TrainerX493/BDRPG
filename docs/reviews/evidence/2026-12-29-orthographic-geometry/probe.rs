use super::*;
use bdrpg::project::{MapId, Project};

#[test]
fn surveyed_hall() {
    let directory = tempfile::tempdir().unwrap();
    let data = include_bytes!("survey.json");
    std::fs::write(directory.path().join("project.json"), data).unwrap();
    let project = Project::open(directory.path()).unwrap();
    let map = project.maps()[&MapId(1)].dungeon().compile();
    let width = 728;
    let height = 590;

    // Independent survey from the cells and dimensions, in metres.
    // x = -8.1..10.1, z = -8.1..8.1, y = 0..7.
    let wall = Color32::from_rgb(166,180,200);
    let outer = Color32::from_rgb(143,159,178);
    let brass = Color32::from_rgb(236,185,91);
    let step = Color32::from_rgb(76,164,161);
    let sky = Color32::from_rgb(28,33,43);
    let light = Color32::from_rgb(103,123,145);
    let dark = Color32::from_rgb(86,105,126);
    for (view,span,points) in [
        (OrthographicView::Front, 18.2, vec![
            (8.2,1.1,brass,4.1), (9.8,1.1,brass,4.1),
            (9.,2.53,brass,4.1), (9.,1.1,wall,2.1),
            (-3.,0.38,step,4.), (1.45,3.6,sky,f64::NEG_INFINITY),
            (4.5,3.6,outer,2.1), (-7.,6.1,outer,-1.9)]),
        (OrthographicView::Side, 16.2, vec![
            (6.2,1.1,brass,8.1), (7.8,1.1,brass,8.1),
            (7.,2.54,brass,8.1), (7.,1.1,wall,5.9),
            (-3.,6.1,outer,8.1), (-7.,1.1,outer,0.1)]),
        (OrthographicView::Top, 18.2, vec![
            (9.,4.,brass,3.), (9.,2.,wall,3.),
            (-7.,-3.,dark,4.), (-3.,3.,light,0.75),
            (-3.,5.,dark,0.), (1.,-7.,dark,0.)]),
    ] {
        let result=rasterize(&map, view, [width,height]).unwrap();
        let (ox,oy,scale) = match view {
            OrthographicView::Front => (1., 3.5, 0.88 * width as f64 / span),
            OrthographicView::Side => (0., 3.5, 0.88 * width as f64 / span),
            OrthographicView::Top => (1., 0., 0.88 * height as f64 / 16.2),
        };
        let pixel=|x:f64,y:f64| {
            let col = (width as f64 / 2. + (x-ox)*scale).floor() as usize;
            let row = (height as f64 / 2. + (y-oy)*scale*if view==OrthographicView::Top {1.} else {-1.}).floor() as usize;
            (col, row)
        };
        for (x,y,color,depth) in points {
            let (col,row)=pixel(x,y);
            let observed=result.image[(col,row)];
            let measured=result.depth[row*width+col];
            println!("{view:?} at {x},{y} -> {col},{row} {observed:?} {measured}");
            assert_eq!(observed,color);
            assert!((measured-depth).abs()<1e-7 || measured==depth);
        }
        if view==OrthographicView::Top {
            for x in [1.7,2.3,3.9,4.7] {
                let (col,row)=pixel(x,1.);
                let center=ox+(col as f64+0.5-width as f64/2.)/scale;
                let measured=result.depth[row*width+col];
                println!("ramp at {center} -> {measured}");
                assert!((measured-(center-1.)/4.).abs()<1e-7);
            }
        }
    }
    assert_eq!(std::fs::read(directory.path().join("project.json")).unwrap(),data.as_slice());
}
