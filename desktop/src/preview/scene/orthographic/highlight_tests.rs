use super::*;
use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface};
use bdrpg::spatial::{Cell, Elevation};
use OrthographicView::{Front, Isometric, Side, Top};

fn custom(id: u64, min: [i64; 2], max: [i64; 2], ticks: i32) -> Edit {
    Edit::Layout(LayoutEdit::AddSurface(
        SurfaceId(id),
        Surface {
            min,
            max,
            level: Elevation::from_tenths(ticks).unwrap(),
        },
    ))
}

// No depth, projection, fitting, silhouette or ordinary color may change.
fn assert_only_highlight_changes(ordinary: &Raster, selected: &Raster) -> usize {
    assert_eq!(ordinary.depth, selected.depth);
    assert_eq!(ordinary.fit.min, selected.fit.min);
    assert_eq!(ordinary.fit.extent, selected.fit.extent);
    assert_eq!(ordinary.fit.pixels_per_meter, selected.fit.pixels_per_meter);
    assert_eq!(ordinary.image.size, selected.image.size);
    let mut changed = 0;
    for (&before, &after) in ordinary.image.pixels.iter().zip(&selected.image.pixels) {
        if before != after {
            assert_eq!(before, CUSTOM_SURFACE);
            assert_eq!(after, HIGHLIGHTED_SURFACE);
            changed += 1;
        }
    }
    changed
}

#[test]
fn selected_custom_part_recolors_existing_samples_all_axes_and_subpixel_edges() {
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 3001,
                ..Dimensions::default()
            }),
            Edit::Layout(LayoutEdit::SetSubdivisions(6)),
            custom(7, [-2, -1], [-1, 0], 7),
        ])
        .unwrap();
    let map = dungeon.compile();
    let layout = dungeon.layout();
    let block = custom_rectangle(
        layout.custom_surfaces()[&SurfaceId(7)],
        layout.subdivisions(),
        map.dimensions(),
    );
    for view in [Front, Side, Top, Isometric] {
        // Fitted, then a projection less than one pixel wide at a raster
        // corner between sample centers. The existing edge fallback must
        // highlight only its own visible samples, never thicken the model.
        let size = [241, 161];
        let (ordinary, camera) = render_orthographic(&map, layout, view, size, None).unwrap();
        let (selected, new_camera) =
            render_orthographic_highlighted(&map, layout, view, size, None, Some(SurfaceId(7)))
                .unwrap();
        assert_eq!(camera, new_camera);
        assert_ne!(ordinary, selected);
        let size = [51, 39];
        let world = std::array::from_fn(|axis| (block.min[axis] + block.max[axis]) * 0.5);
        let [u, v, _] = view.axes(world);
        let span = 100.;
        let ppm = 39. / span;
        let tiny = OrthographicCamera {
            center: [u - 0.5 / ppm, v - 0.5 / ppm],
            span,
            min_span: 1e-6,
            max_span: 1e6,
        };
        for (size, camera) in [([241, 161], None), (size, Some(tiny))] {
            let ordinary = rasterize_camera(&map, layout, view, size, camera).unwrap();
            let selected =
                rasterize_camera_highlighted(&map, layout, view, size, camera, Some(SurfaceId(7)))
                    .unwrap();
            let colored = ordinary
                .image
                .pixels
                .iter()
                .filter(|&&p| p == CUSTOM_SURFACE)
                .count();
            assert!(colored > 0, "{view:?}, {size:?}");
            assert_eq!(assert_only_highlight_changes(&ordinary, &selected), colored);
            assert_eq!(
                selected
                    .image
                    .pixels
                    .iter()
                    .filter(|&&p| p == HIGHLIGHTED_SURFACE)
                    .count(),
                colored
            );
            if camera.is_some() {
                assert!(colored <= 4, "subpixel {view:?}: {colored}");
            }
        }
        // A selected but fully offscreen part cannot create a highlight at
        // the clipped border or influence the manual camera.
        let offscreen = OrthographicCamera {
            center: [u + 1000., v + 1000.],
            ..tiny
        };
        let ordinary = rasterize_camera(&map, layout, view, size, Some(offscreen)).unwrap();
        let selected = rasterize_camera_highlighted(
            &map,
            layout,
            view,
            size,
            Some(offscreen),
            Some(SurfaceId(7)),
        )
        .unwrap();
        assert!(ordinary.image.pixels.iter().all(|&p| p == VOID));
        assert_eq!(assert_only_highlight_changes(&ordinary, &selected), 0);
    }
}

#[test]
fn coincident_selection_respects_the_existing_equal_depth_winner_and_unknown_ids() {
    let dungeon = Dungeon::default()
        .edited(&[
            // Both surfaces are genuinely identical, not just a projected
            // bounding-box coincidence. Ordinary ID order is the draw order.
            custom(9, [-4, -1], [1, 5], 7),
            custom(7, [-4, -1], [1, 5], 7),
        ])
        .unwrap();
    let map = dungeon.compile();
    let layout = dungeon.layout();
    let size = [241, 161];
    for view in [Front, Side, Top, Isometric] {
        let ordinary = rasterize_camera(&map, layout, view, size, None).unwrap();
        let winner =
            rasterize_camera_highlighted(&map, layout, view, size, None, Some(SurfaceId(7)))
                .unwrap();
        let count = ordinary
            .image
            .pixels
            .iter()
            .filter(|&&pixel| pixel == CUSTOM_SURFACE)
            .count();
        assert!(count > 0);
        assert_eq!(assert_only_highlight_changes(&ordinary, &winner), count);
        for id in [SurfaceId(9), SurfaceId(700)] {
            let unchanged =
                rasterize_camera_highlighted(&map, layout, view, size, None, Some(id)).unwrap();
            assert_eq!(assert_only_highlight_changes(&ordinary, &unchanged), 0);
        }
    }
}

fn sample(raster: &Raster, point: [f64; 3]) -> Color32 {
    let [x, y] = raster
        .fit
        .point(point, Paint::Solid(VOID))
        .xy
        .map(|p| p as usize);
    raster.image[(x, y)]
}

#[test]
fn selected_surface_never_recolors_nearer_ordinary_or_custom_geometry() {
    // Swap ID order independently of depth. The lower surface is partly
    // visible beside an ordinary floor but never through it or the upper
    // rectangle. A third rectangle, exactly coincident with the ordinary
    // floor, loses to that floor at equal depth.
    for (lower, upper) in [(7, 8), (8, 7)] {
        let dungeon = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(7), Cell::new(0, 0, 0)),
                custom(lower, [-2, 0], [4, 4], -10),
                custom(upper, [1, 1], [3, 3], 40),
                custom(9, [0, 0], [4, 4], 0),
            ])
            .unwrap();
        let map = dungeon.compile();
        let layout = dungeon.layout();
        let size = [768, 432];
        let view = Top;
        let ordinary = rasterize_camera(&map, layout, view, size, None).unwrap();
        let lower_image =
            rasterize_camera_highlighted(&map, layout, view, size, None, Some(SurfaceId(lower)))
                .unwrap();
        let upper_image =
            rasterize_camera_highlighted(&map, layout, view, size, None, Some(SurfaceId(upper)))
                .unwrap();
        assert!(assert_only_highlight_changes(&ordinary, &lower_image) > 0);
        assert!(assert_only_highlight_changes(&ordinary, &upper_image) > 0);
        for (point, expected_lower, expected_upper) in [
            ([-0.5, 0., 1.], HIGHLIGHTED_SURFACE, CUSTOM_SURFACE),
            (
                [0.25, 0., 1.],
                super::super::FLOOR[0],
                super::super::FLOOR[0],
            ),
            ([1., 0., 1.], CUSTOM_SURFACE, HIGHLIGHTED_SURFACE),
        ] {
            assert_eq!(sample(&lower_image, point), expected_lower);
            assert_eq!(sample(&upper_image, point), expected_upper);
        }
        let hidden =
            rasterize_camera_highlighted(&map, layout, view, size, None, Some(SurfaceId(9)))
                .unwrap();
        assert_eq!(assert_only_highlight_changes(&ordinary, &hidden), 0);
    }
}
