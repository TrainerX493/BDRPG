
#[cfg(test)]
#[test]
fn independent_east_door_oblique_ray_grid() {
    use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
    use bdrpg::spatial::{Cell, Side};
    let map = Dungeon::default().edited(&[
        Edit::SetExteriorWalls(false),
        Edit::Paint(NodeId(11), Cell::new(-2, 3, 0)),
        Edit::SetBoundary(NodeId(11), Side::East, Boundary {
            id: BoundaryId(42), kind: BoundaryKind::Door,
        }),
    ]).unwrap().compile();
    let view = OrthographicView::Isometric;
    let size = [121, 101];
    let fit = rasterize(&map, view, size).unwrap().fit;
    // Independent extrema of x-z and x+z-2h across the slab, two jambs and lintel.
    let low = [-12. / 2_f64.sqrt(), -2.1 / 6_f64.sqrt()];
    let high = [-7.9 / 2_f64.sqrt(), 7.1 / 6_f64.sqrt()];
    for a in 0..2 {
        assert!((fit.min[a] - low[a]).abs() < 1e-10);
        assert!((fit.min[a] + fit.extent[a] - high[a]).abs() < 1e-10);
    }
    let ppm = (0.88 * 121. / (high[0]-low[0])).min(0.88 * 101. / (high[1]-low[1]));
    assert!((fit.pixels_per_meter - ppm).abs() < 1e-10);
    let span = 2.35;
    let camera = OrthographicCamera {
        center: [-9.12 / 2_f64.sqrt(), 2.48 / 6_f64.sqrt()],
        span, min_span: 0.1, max_span: 10.,
    };
    let raster = rasterize_camera(&map, view, size, Some(camera)).unwrap();
    let mut counts = [0; 6];
    let mut error: f64 = 0.;
    for row in 0..101 {
        for col in 0..121 {
            // At the near face x=-1.9, move away from the eye by (-t,-t,-t).
            let dz = -(col as f64 - 60.) * span / 101. * 2_f64.sqrt();
            let z = 7.22 + dz;
            let h = 1.42 + (dz - (row as f64 - 50.) * span / 101. * 6_f64.sqrt()) / 2.;
            let mut hit = None;
            for (kind, lo, hi, foot) in [(0,6.,6.4,0.),(1,7.6,8.,0.),(2,6.4,7.6,2.2)] {
                let enter = 0_f64.max(z-hi).max(h-3.);
                let leave = 0.2_f64.min(z-lo).min(h-foot);
                if enter <= leave && hit.is_none_or(|(_, t)| enter < t) {
                    hit = Some((kind, enter));
                }
            }
            if (0.1..=2.1).contains(&h) && (6. ..=8.).contains(&(z-h)) && hit.is_none_or(|(_, t)| h < t) {
                hit = Some((4, h));
            }
            let i = row * 121 + col;
            let (kind, color) = match hit {
                Some((kind, t)) => {
                    let depth = (-1.9 + h + z - 3. * t) / 3_f64.sqrt();
                    let diff = (raster.depth[i] - depth).abs();
                    assert!(diff < 1e-9, "depth at {col},{row} {hit:?} {diff}");
                    error = error.max(diff);
                    if kind == 4 { (4, [103,123,145]) }
                    else { (if t > 0. {3} else {kind}, [236,185,91]) }
                }
                None => {
                    assert_eq!(raster.depth[i], f64::NEG_INFINITY);
                    (5, [28,33,43])
                }
            };
            assert_eq!(&raster.image.pixels[i].to_array()[..3], &color, "color at {col},{row}");
            counts[kind] += 1;
        }
    }
    println!("min={:?} max={:?} ppm={ppm} counts near jambs/lintel, returns, floor, void={counts:?} max_error={error}",fit.min,high);
    assert!(counts.iter().all(|&n| n > 0));

    let project = bdrpg::project::Project::open(std::path::Path::new("<review-cache>/review-i397-5c75337d-full/project")).unwrap();
    let hall = project.maps().values().find(|m| m.name == "Hall").unwrap().dungeon().compile();
    let mut range = [[f64::INFINITY, f64::NEG_INFINITY]; 2];
    let mut parts=0;
    visit_scene(&hall,[0.;3],f64::INFINITY,|b,_,_| {
        parts+=1;
        let [x,y,z]=b.min;
        let [a,h,c]=b.max;
        let ends = [[(x-c)/2_f64.sqrt(), (a-z)/2_f64.sqrt()],
                    [(x+z-2.*h)/6_f64.sqrt(),(a+c-2.*y)/6_f64.sqrt()]];
        for i in 0..2 {
            range[i][0]=range[i][0].min(ends[i][0]);
            range[i][1]=range[i][1].max(ends[i][1]);
        }
    });
    println!("Hall parts={parts} bounds={range:?}");
    for size in [[344,286],[516,247],[344,310],[516,271]] {
        let raster=rasterize(&hall,view,size).unwrap();
        for i in 0..2 {
            assert!((range[i][0]-raster.fit.min[i]).abs()<1e-10);
            assert!((range[i][1]-raster.fit.min[i]-raster.fit.extent[i]).abs()<1e-10);
        }
        let mut bounds=[size[0],size[1],0,0];
        for (n,c) in raster.image.pixels.iter().enumerate() {
            if *c != VOID {
                let (x,y)=(n%size[0],n/size[0]);
                bounds=[bounds[0].min(x),bounds[1].min(y),bounds[2].max(x),bounds[3].max(y)];
            }
        }
        println!("Hall size={size:?} ppm={} image bounds={bounds:?}",raster.fit.pixels_per_meter);
    }
}
