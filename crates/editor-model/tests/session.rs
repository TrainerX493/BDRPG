#![cfg(not(target_family = "wasm"))]

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, Finish, NodeId,
};
use bdrpg::navigation::FollowError;
use bdrpg::project::{Found, ManifestProblem, MapEditError, MapId, Project};
use bdrpg::spatial::{Cell, Edge, Elevation, Side};
use bdrpg::storage::SaveError;
use editor_model::{
    BrushShape, BrushSize, FillError, FillMode, Point, Rejection, RejectionTarget, Session, Tool,
    EDITABLE_ELEVATIONS,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "editor-model-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A saved one-map project with floors at the given cells, IDs from 1.
fn session(dir: &TestDir, cells: &[Cell]) -> Session {
    session_with(dir, cells, &[])
}

fn session_with(dir: &TestDir, cells: &[Cell], more: &[Edit]) -> Session {
    let mut edits: Vec<_> = (1..)
        .zip(cells)
        .map(|(id, &cell)| Edit::Paint(NodeId(id), cell))
        .collect();
    edits.extend_from_slice(more);
    let mut project = Project::default();
    project
        .add_map("Test".into(), Dungeon::default().edited(&edits).unwrap())
        .unwrap();
    project.save(&dir.0).unwrap();
    Session::open(&dir.0, None).unwrap()
}

/// The centre of cell `(x, z)`.
fn at(x: i32, z: i32) -> Point {
    (x as f32 + 0.5, z as f32 + 0.5)
}

fn row(session: &Session, level: i16) -> Vec<i32> {
    let mut xs: Vec<_> = session
        .map()
        .dungeon()
        .floors()
        .values()
        .filter(|cell| cell.z == 0 && cell.level == Elevation::from_level(level))
        .map(|cell| cell.x)
        .collect();
    xs.sort();
    xs
}

#[cfg(target_os = "linux")]
#[test]
fn smooth_paint_default_is_shared_without_persisting_or_changing_dirty_state() {
    let root = TestDir::new();
    let source = root.0.join("base");
    let mut project = Project::default();
    let a = project.add_map("A".into(), Dungeon::default()).unwrap();
    let b = project.add_map("B".into(), Dungeon::default()).unwrap();
    project.create_new(&source).unwrap();
    let bytes = fs::read(source.join("project.json")).unwrap();
    let mut editor = Session::open(&source, Some(a)).unwrap();
    assert!(!editor.smooth_paint_default());
    editor.set_smooth_paint_default(true);
    assert_eq!(editor.revision(), 0);
    assert!(!editor.unsaved() && !editor.can_undo());

    let mut authored = Vec::new();
    for (map, ticks, x) in [(a, 6, 0), (b, 31, 1), (a, -6, 2)] {
        assert!(editor.open_map(map));
        editor.elevation = Elevation::from_tenths(ticks).unwrap();
        assert!(editor.smooth_paint_default(), "map {map:?}, ticks {ticks}");
        assert!(click(&mut editor, Tool::Floor, at(x, 0)));
        let cell = Cell {
            x,
            z: 0,
            level: editor.elevation,
        };
        let id = editor.map().dungeon().at(cell).unwrap();
        assert_eq!(editor.map().dungeon().finishes().count(), 0);
        authored.push((map, id, cell));
    }

    let copy = root.0.join("copy");
    editor.save_as(&copy, Found::Nothing).unwrap();
    assert!(editor.smooth_paint_default());
    editor.set_smooth_paint_default(false);
    editor.set_smooth_paint_default(true);
    assert!(!editor.unsaved());
    let opened = Session::open(&copy, None).unwrap();
    assert!(!opened.smooth_paint_default());
    for (map, id, cell) in authored {
        let dungeon = opened.project().maps()[&map].dungeon();
        assert_eq!(dungeon.at(cell), Some(id));
        assert_eq!(dungeon.finishes().count(), 0);
    }
    assert_eq!(fs::read(source.join("project.json")).unwrap(), bytes);
}

#[test]
fn inspector_skips_stacked_faces_even_if_a_wall_hides_one_route() {
    let dir = TestDir::new();
    let mut cells = vec![Cell::new(0, 0, 0), Cell::new(1, 0, 1), Cell::new(1, 0, -7)];
    let wall = [
        Edit::SetDimensions(bdrpg::metrics::Dimensions {
            wall_height_mm: 1600,
            door_height_mm: 1300,
            ..Default::default()
        }),
        Edit::SetBoundary(
            NodeId(3),
            Side::West,
            Boundary {
                id: BoundaryId(1),
                kind: BoundaryKind::Wall,
            },
        ),
    ];
    let mut editor = session_with(&dir, &cells, &wall);
    editor.set_smooth_paint_default(true);
    assert!(!editor.would_change(at(0, 0)));
    assert!(!click(&mut editor, Tool::Floor, at(0, 0)));
    assert!(!editor.set_smooth_uphill(NodeId(1), true).unwrap());
    assert!(editor.compiled().ramps().is_empty());

    cells.push(Cell::new(-1, 0, 1));
    let dir = TestDir::new();
    let mut editor = session_with(&dir, &cells, &wall);
    assert!(editor.set_smooth_uphill(NodeId(1), true).unwrap());
    assert!(editor.undo());
    assert!(editor.map().dungeon().finishes().next().is_none());
    assert!(editor.redo());
    editor.save().unwrap();
    let reopened = Session::open(&dir.0, None).unwrap();
    let map = reopened.map().dungeon();
    assert!(!map.smooth_uphill(NodeId(1)));
    assert_eq!(
        map.finishes().collect::<Vec<_>>(),
        [(NodeId(1), NodeId(4), Finish::Ramp)]
    );
    assert_eq!(reopened.compiled().ramps().len(), 1);
}

fn fractional_cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

#[test]
fn finish_only_paints_one_fractional_rise_from_either_end_with_exact_history_and_routes() {
    use bdrpg::navigation::{LinkId::Neighbor, Traversal};

    let dir = TestDir::new();
    let [center, west, east] = [NodeId(1), NodeId(2), NodeId(3)];
    let cells = [
        fractional_cell(0, 0, 13),
        fractional_cell(-1, 0, 43),
        fractional_cell(1, 0, 53),
        fractional_cell(8, 2, -17),
        fractional_cell(9, 2, -17),
    ];
    let mut editor = session_with(
        &dir,
        &cells,
        &[
            Edit::SetFinish(center, west, Finish::Step),
            Edit::SetFinish(center, east, Finish::Ramp),
            Edit::SetBoundary(
                NodeId(4),
                Side::North,
                Boundary {
                    id: BoundaryId(17),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::SetBoundary(
                NodeId(4),
                Side::East,
                Boundary {
                    id: BoundaryId(24),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::SetDimensions(bdrpg::metrics::Dimensions {
                wall_height_mm: 3750,
                door_height_mm: 2375,
                ..Default::default()
            }),
            Edit::SetStart(Some(center)),
        ],
    );
    let before = editor.map().dungeon().clone();
    let ramp = before
        .edited(&[Edit::SetFinish(center, west, Finish::Ramp)])
        .unwrap();
    let baseline = before.compile();
    let ramp_map = ramp.compile();
    assert!(!baseline.ramps().contains_key(&(center, west)));
    assert!(ramp_map.ramps().contains_key(&(center, west)));
    assert!(baseline.ramps().contains_key(&(center, east)));
    assert!(ramp_map.ramps().contains_key(&(center, east)));
    assert_eq!(baseline.links(), ramp_map.links());
    for id in [Neighbor(center, west), Neighbor(west, center)] {
        assert_ne!(
            baseline.walk_route(id).unwrap().points(),
            ramp_map.walk_route(id).unwrap().points()
        );
    }
    assert!(!editor.finish_only());
    editor.set_finish_only(true);
    assert!(!editor.unsaved() && !editor.can_undo());
    let mut previous = &before;
    for (finish, endpoint, at, side, expected) in [
        (Finish::Ramp, cells[0], (0.08, 0.5), Side::West, &ramp),
        (Finish::Step, cells[1], (-0.08, 0.5), Side::East, &before),
        (Finish::Ramp, cells[1], (-0.08, 0.5), Side::East, &ramp),
        (Finish::Step, cells[0], (0.08, 0.5), Side::West, &before),
    ] {
        editor.elevation = endpoint.level;
        editor.set_smooth_paint_default(finish == Finish::Ramp);
        let revision = editor.revision();
        let depth = editor.map().retained_undo_depth();
        assert!(editor.would_change(at));
        let preview = editor.preview_stroke(at).unwrap();
        assert_eq!(preview.edges(), [endpoint.edge(side)]);
        assert!(preview.cells().is_empty() && preview.cell_rectangle().is_none());
        editor.begin_stroke(at);
        assert_eq!(editor.stroke().unwrap().edges(), [endpoint.edge(side)]);
        assert_eq!(editor.map().dungeon(), previous);
        assert_eq!(editor.revision(), revision);
        assert!(editor.finish_stroke().unwrap());
        assert_eq!(editor.revision(), revision + 1);
        assert_eq!(editor.map().retained_undo_depth(), depth + 1);
        // Compare the complete authored map, including floor/side IDs and exact
        // heights, wall/door dimensions, allocation counters and unrelated pair.
        assert_eq!(editor.map().dungeon(), expected);
        let compiled = editor.compiled();
        assert_eq!(compiled.links(), baseline.links());
        let expected_map = if finish == Finish::Ramp {
            &ramp_map
        } else {
            &baseline
        };
        for (a, b) in [(center, west), (center, east)] {
            let out = Neighbor(a, b);
            let back = Neighbor(b, a);
            for id in [out, back] {
                assert_eq!(compiled.traversal(id), Some(&Traversal::Walk));
                assert_eq!(
                    compiled.walk_route(id).unwrap().points(),
                    expected_map.walk_route(id).unwrap().points()
                );
            }
            assert!(compiled
                .walk_route(out)
                .unwrap()
                .points()
                .iter()
                .eq(compiled.walk_route(back).unwrap().points().iter().rev()));
        }
        assert!(!editor.would_change(at));
        assert!(!click(&mut editor, Tool::Floor, at));
        assert_eq!(editor.revision(), revision + 1);
        assert!(editor.undo());
        assert_eq!(editor.map().dungeon(), previous);
        assert!(editor.redo());
        assert_eq!(editor.map().dungeon(), expected);
        editor.save().unwrap();
        let opened = Session::open(&dir.0, None).unwrap();
        assert!(!opened.finish_only());
        assert_eq!(opened.map().dungeon(), expected);
        assert_eq!(opened.compiled().links(), baseline.links());
        for id in [Neighbor(center, west), Neighbor(west, center)] {
            assert_eq!(
                opened.compiled().walk_route(id).unwrap().points(),
                expected_map.walk_route(id).unwrap().points()
            );
        }
        previous = expected;
    }
}

#[test]
fn finish_only_skips_absent_wrong_height_ambiguous_and_too_far_pairs_without_losing_redo() {
    let dir = TestDir::new();
    let mut editor = session_with(
        &dir,
        &[
            fractional_cell(0, 0, 13),
            fractional_cell(1, 0, 43),
            fractional_cell(4, 0, 13),
            fractional_cell(5, 0, 43),
            fractional_cell(5, 0, 48),
            fractional_cell(8, 0, 13),
            fractional_cell(9, 0, 84),
            fractional_cell(12, 0, 13),
            fractional_cell(13, 0, 83),
        ],
        &[Edit::SetFinish(NodeId(1), NodeId(2), Finish::Step)],
    );
    let before = editor.map().dungeon().clone();
    editor.set_finish_only(true);
    editor.set_smooth_paint_default(true);
    editor.elevation = Elevation::from_tenths(13).unwrap();
    assert!(click(&mut editor, Tool::Floor, (0.92, 0.5)));
    let changed = editor.map().dungeon().clone();
    assert!(editor.undo());
    assert_eq!(editor.map().dungeon(), &before);
    for (ticks, point) in [
        (14, (0.92, 0.5)), // No exact endpoint; don't move a nearby floor.
        (13, (0.5, 0.08)), // Missing neighbor.
        (13, (3.5, 0.5)),  // No existing endpoint or neighboring pair.
        (13, (4.92, 0.5)), // Two neighbors in the .70 window.
        (43, (5.08, 0.5)), // Opposite endpoint sees the same ambiguous pair.
        (13, (8.92, 0.5)), // Rise of .71.
        (84, (9.08, 0.5)), // Reverse .71.
    ] {
        editor.elevation = Elevation::from_tenths(ticks).unwrap();
        assert!(!editor.would_change(point), "{ticks}: {point:?}");
        let preview = editor.preview_stroke(point).unwrap();
        assert!(preview.edges().is_empty() && preview.cells().is_empty());
        assert!(editor.refusal_at(point, editor.elevation).is_none());
        assert!(!click(&mut editor, Tool::Floor, point));
        assert_eq!(editor.map().dungeon(), &before);
        assert_eq!(editor.revision(), 0);
        assert!(!editor.unsaved() && !editor.can_undo() && editor.can_redo());
    }
    editor.elevation = Elevation::from_tenths(13).unwrap();
    editor.set_smooth_paint_default(false);
    assert!(!click(&mut editor, Tool::Floor, (0.92, 0.5)));
    assert!(editor.can_redo() && editor.redo());
    assert_eq!(editor.map().dungeon(), &changed);
    editor.set_smooth_paint_default(true);
    assert!(click(&mut editor, Tool::Floor, (12.92, 0.5))); // Inclusive .70.
    let expected = changed
        .edited(&[Edit::SetFinish(NodeId(8), NodeId(9), Finish::Ramp)])
        .unwrap();
    assert_eq!(editor.map().dungeon(), &expected);
}

#[test]
fn finish_only_remembers_level_and_walled_pairs_and_respects_read_only_anchor() {
    let dir = TestDir::new();
    let mut editor = session_with(
        &dir,
        &[
            fractional_cell(0, 0, 13),
            fractional_cell(1, 0, 13),
            fractional_cell(4, 0, 13),
            fractional_cell(5, 0, 43),
            fractional_cell(8, 0, 113),
            fractional_cell(9, 0, 151),
        ],
        &[Edit::SetBoundary(
            NodeId(3),
            Side::East,
            Boundary {
                id: BoundaryId(18),
                kind: BoundaryKind::Wall,
            },
        )],
    );
    editor.set_finish_only(true);
    let before = editor.map().dungeon().clone();
    editor.elevation = Elevation::from_tenths(13).unwrap();
    // A visually level/Step connection without explicit intent still needs a record.
    assert!(click(&mut editor, Tool::Floor, (0.92, 0.5)));
    assert!(!click(&mut editor, Tool::Floor, (1.08, 0.5)));
    editor.set_smooth_paint_default(true);
    assert!(click(&mut editor, Tool::Floor, (4.92, 0.5)));
    assert!(!editor
        .compiled()
        .links()
        .contains_key(&bdrpg::navigation::LinkId::Neighbor(NodeId(3), NodeId(4))));
    assert!(!editor
        .compiled()
        .ramps()
        .contains_key(&(NodeId(3), NodeId(4))));
    // As in ordinary finish paint, an editable endpoint may author the same
    // reciprocal pair to a read-only stored floor; the read-only height cannot anchor.
    editor.elevation = Elevation::from_tenths(151).unwrap();
    assert!(editor.preview_stroke((9.08, 0.5)).is_none());
    assert!(!click(&mut editor, Tool::Floor, (9.08, 0.5)));
    assert_eq!(editor.revision(), 2);
    editor.elevation = Elevation::from_tenths(113).unwrap();
    assert!(click(&mut editor, Tool::Floor, (8.92, 0.5)));
    let expected = before
        .edited(&[
            Edit::SetFinish(NodeId(1), NodeId(2), Finish::Step),
            Edit::SetFinish(NodeId(3), NodeId(4), Finish::Ramp),
            Edit::SetFinish(NodeId(5), NodeId(6), Finish::Ramp),
        ])
        .unwrap();
    assert_eq!(editor.map().dungeon(), &expected);
    assert_eq!(editor.compiled().links(), before.compile().links());
}

#[test]
fn finish_only_keeps_door_opening_permissions_and_roof_clearance() {
    use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
    use bdrpg::navigation::{LinkId::Neighbor, Obstruction, Travel, Traversal};

    let [low, high] = [NodeId(1), NodeId(2)];
    let boundary_id = BoundaryId(18);
    let roof = SurfaceId(1);
    for kind in [Some(BoundaryKind::Door), Some(BoundaryKind::Opening), None] {
        let dir = TestDir::new();
        let top = if kind.is_none() { 70 } else { 30 };
        let mut edits = vec![
            Edit::SetExteriorWalls(true),
            Edit::SetFinish(low, high, Finish::Step),
        ];
        let (travel, verdict) = if let Some(kind) = kind {
            // A wide/tall authored doorway is traversable at either finish;
            // its ID and authorization still belong to the same ordinary link.
            edits.extend([
                Edit::SetDimensions(bdrpg::metrics::Dimensions {
                    wall_height_mm: 4000,
                    door_height_mm: 3000,
                    ..Default::default()
                }),
                Edit::SetBoundary(
                    low,
                    Side::East,
                    Boundary {
                        id: boundary_id,
                        kind,
                    },
                ),
            ]);
            let travel = if kind == BoundaryKind::Door {
                Travel::Door(boundary_id)
            } else {
                Travel::Walk
            };
            (travel, Traversal::Walk)
        } else {
            // Same obstructed ordinary pair as ordinary_elevation_routes.rs:
            // both centers are clear, but the admitted .70 route hits a roof.
            edits.extend([
                Edit::Layout(LayoutEdit::SetSubdivisions(20)),
                Edit::Layout(LayoutEdit::AddSurface(
                    roof,
                    Surface {
                        min: [19, 0],
                        max: [21, 20],
                        level: Elevation::from_tenths(80).unwrap(),
                    },
                )),
            ]);
            (
                Travel::Walk,
                Traversal::Blocked(Obstruction::Surface(SurfaceRef::Custom(roof))),
            )
        };
        let mut editor = session_with(
            &dir,
            &[fractional_cell(0, 0, 0), fractional_cell(1, 0, top)],
            &edits,
        );
        let before = editor.map().dungeon().clone();
        let baseline = before.compile();
        editor.set_finish_only(true);
        for (finish, ticks, point) in [
            (Finish::Ramp, 0, (0.92, 0.5)),
            (Finish::Step, top, (1.08, 0.5)),
        ] {
            editor.elevation = Elevation::from_tenths(ticks).unwrap();
            editor.set_smooth_paint_default(finish == Finish::Ramp);
            assert!(
                click(&mut editor, Tool::Floor, point),
                "{kind:?} {finish:?}"
            );
            let expected = before
                .edited(&[Edit::SetFinish(low, high, finish)])
                .unwrap();
            assert_eq!(editor.map().dungeon(), &expected);
            let compiled = editor.compiled();
            assert_eq!(compiled.links(), baseline.links());
            assert_eq!(
                compiled.ramps().contains_key(&(low, high)),
                finish == Finish::Ramp
            );
            for (a, b) in [(low, high), (high, low)] {
                let link = Neighbor(a, b);
                assert_eq!(compiled.links()[&link].travel, travel);
                assert_eq!(
                    compiled.traversal(link),
                    Some(&verdict),
                    "{kind:?} {finish:?} {link:?}"
                );
                let mut player = compiled.try_preview_at(a).unwrap();
                if travel == Travel::Door(boundary_id) {
                    assert_eq!(player.try_follow(link, |_| false), Err(FollowError::Denied));
                    assert_eq!(player.current(), a);
                }
                match verdict {
                    Traversal::Walk => {
                        player.try_follow(link, |_| true).unwrap();
                        assert_eq!(player.current(), b);
                    }
                    Traversal::Blocked(cause) => {
                        assert_eq!(
                            player.try_follow(link, |_| true),
                            Err(FollowError::Blocked(cause))
                        );
                        assert_eq!(player.current(), a);
                    }
                    Traversal::Portal => unreachable!(),
                }
            }
        }
        assert_eq!(editor.map().dungeon(), &before);
    }
}

#[test]
fn finish_only_axis_locked_stroke_skips_unsupported_edges_and_off_axis_pair() {
    for shape in [BrushShape::Freehand, BrushShape::Line] {
        let dir = TestDir::new();
        let mut editor = session(
            &dir,
            &[
                fractional_cell(0, 0, 13),
                fractional_cell(1, 0, 43),
                fractional_cell(0, 1, 13),
                fractional_cell(1, 1, 84), // .71, unsupported
                fractional_cell(0, 2, 13),
                fractional_cell(1, 2, 43),
                fractional_cell(2, 2, 13), // eligible off-axis edge from #6 to #7
            ],
        );
        let before = editor.map().dungeon().clone();
        editor.elevation = Elevation::from_tenths(13).unwrap();
        editor.set_finish_only(true);
        editor.set_smooth_paint_default(true);
        editor.brush_shape = shape;
        let start = (0.99, 0.08);
        let end = (2.85, 2.92);
        editor.begin_stroke_with_axis(start, true);
        editor.extend_stroke((0.99, 1.08)); // lock to Z first
        editor.extend_stroke(end); // cross far enough toward x=2 to hit an otherwise valid side
        let stroke = editor.stroke().unwrap();
        assert_eq!(
            stroke.edges(),
            [0, 2].map(|z| fractional_cell(0, z, 13).edge(Side::East)),
            "{shape:?}"
        );
        assert!(stroke.cells().is_empty());
        assert_eq!(editor.map().dungeon(), &before);
        assert!(editor.finish_stroke().unwrap());
        let expected = before
            .edited(&[
                Edit::SetFinish(NodeId(1), NodeId(2), Finish::Ramp),
                Edit::SetFinish(NodeId(5), NodeId(6), Finish::Ramp),
            ])
            .unwrap();
        assert_eq!(editor.map().dungeon(), &expected);
        assert_eq!(editor.revision(), 1);
        assert!(editor.undo());
        assert!(!editor.can_undo());
        assert_eq!(editor.map().dungeon(), &before);
        assert!(editor.redo());
        assert_eq!(editor.map().dungeon(), &expected);
        assert!(editor.undo());
        // Independently show that the off-axis pair is reachable, not an
        // invalid target hidden by the fixture. An unconstrained Freehand
        // walk travels east after the first vertical segment.
        editor.brush_shape = BrushShape::Freehand;
        editor.begin_stroke(start);
        editor.extend_stroke((0.99, 1.08));
        editor.extend_stroke(end);
        let off_axis = fractional_cell(2, 2, 13).edge(Side::West);
        assert!(editor.stroke().unwrap().edges().contains(&off_axis));
        editor.cancel_stroke();
        assert_eq!(editor.map().dungeon(), &before);
        assert!(editor.can_redo());
    }
}

#[test]
fn finish_only_side_shapes_latch_finish_and_commit_one_stroke() {
    for shape in [
        BrushShape::Freehand,
        BrushShape::Line,
        BrushShape::Rectangle,
    ] {
        let dir = TestDir::new();
        let cells: Vec<_> = (0..3)
            .flat_map(|z| [fractional_cell(0, z, 13), fractional_cell(1, z, 43)])
            .collect();
        let mut editor = session(&dir, &cells);
        let before = editor.map().dungeon().clone();
        editor.elevation = Elevation::from_tenths(13).unwrap();
        editor.set_finish_only(true);
        editor.set_smooth_paint_default(true);
        editor.brush_shape = shape;
        let (start, end) = if shape == BrushShape::Rectangle {
            ((0.5, 0.5), (0.5, 2.5))
        } else {
            ((0.99, 0.08), (0.99, 2.92))
        };
        editor.begin_stroke(start);
        editor.set_smooth_paint_default(false);
        // Preview and commit must retain the stroke's original Ramp and
        // keep the internal level pairs out of a perimeter stroke.
        editor.extend_stroke(end);
        if shape == BrushShape::Freehand {
            editor.extend_stroke(start);
            editor.extend_stroke(end);
        }
        let stroke = editor.stroke().unwrap();
        let expected_edges: BTreeSet<_> = [0, 1, 2]
            .into_iter()
            .map(|z| fractional_cell(0, z, 13).edge(Side::East))
            .collect();
        assert_eq!(
            stroke.edges().iter().copied().collect::<BTreeSet<_>>(),
            expected_edges,
            "{shape:?}"
        );
        assert_eq!(stroke.edges().len(), 3, "{shape:?}");
        assert!(stroke.cells().is_empty() && stroke.cell_rectangle().is_none());
        assert_eq!(editor.map().dungeon(), &before);
        assert!(editor.finish_stroke().unwrap());
        assert_eq!(editor.revision(), 1);
        let edits: Vec<_> = [1, 3, 5]
            .into_iter()
            .map(|id| Edit::SetFinish(NodeId(id), NodeId(id + 1), Finish::Ramp))
            .collect();
        let expected = before.edited(&edits).unwrap();
        assert_eq!(editor.map().dungeon(), &expected);
        assert!(editor.undo());
        assert_eq!(editor.map().dungeon(), &before);
        assert!(!editor.can_undo());
        assert!(editor.redo());
        assert_eq!(editor.map().dungeon(), &expected);
    }
}

#[test]
fn finish_only_wide_horizontal_side_stamps_work_from_both_ends() {
    for (size, ticks, point) in [
        (BrushSize::Two, 13, (0.5, 0.92)),
        (BrushSize::Three, 43, (1.5, 1.08)),
    ] {
        let dir = TestDir::new();
        let cells: Vec<_> = (0..size.width())
            .flat_map(|x| [fractional_cell(x, 0, 13), fractional_cell(x, 1, 43)])
            .collect();
        let mut editor = session(&dir, &cells);
        let before = editor.map().dungeon().clone();
        editor.elevation = Elevation::from_tenths(ticks).unwrap();
        editor.set_finish_only(true);
        editor.set_smooth_paint_default(true);
        editor.brush_size = size;
        let preview = editor.preview_stroke(point).unwrap();
        assert_eq!(preview.edges().len(), size.width() as usize);
        let expected_edges: BTreeSet<_> = (0..size.width())
            .map(|x| {
                fractional_cell(x, i32::from(ticks == 43), ticks).edge(if ticks == 43 {
                    Side::North
                } else {
                    Side::South
                })
            })
            .collect();
        assert_eq!(
            preview.edges().iter().copied().collect::<BTreeSet<_>>(),
            expected_edges
        );
        assert!(click(&mut editor, Tool::Floor, point));
        let edits: Vec<_> = (0..u64::try_from(size.width()).unwrap())
            .map(|n| Edit::SetFinish(NodeId(n * 2 + 1), NodeId(n * 2 + 2), Finish::Ramp))
            .collect();
        let expected = before.edited(&edits).unwrap();
        assert_eq!(editor.map().dungeon(), &expected);
        assert_eq!(editor.revision(), 1);
        assert!(!click(&mut editor, Tool::Floor, point));
        assert!(editor.undo());
        assert_eq!(editor.map().dungeon(), &before);
    }
}

#[test]
fn finish_only_leaves_ordinary_floor_and_fill_and_new_projects_unchanged() {
    let dir = TestDir::new();
    let mut editor = session(
        &dir,
        &[fractional_cell(0, 0, 13), fractional_cell(1, 0, 43)],
    );
    let before = editor.map().dungeon().clone();
    editor.elevation = Elevation::from_tenths(14).unwrap();
    editor.set_finish_only(true);
    assert!(!click(&mut editor, Tool::Floor, at(0, 0)));
    editor.set_finish_only(false);
    assert!(click(&mut editor, Tool::Floor, at(0, 0)));
    assert_eq!(
        editor.map().dungeon().at(fractional_cell(0, 0, 14)),
        Some(NodeId(1))
    );
    assert!(editor.undo());
    assert_eq!(editor.map().dungeon(), &before);
    editor.set_finish_only(true);
    editor.elevation = Elevation::from_tenths(13).unwrap();
    editor.tool = Tool::Fill;
    assert!(
        editor.fill(at(0, 0)).unwrap(),
        "Fill still erases an existing floor"
    );
    assert!(!editor.map().dungeon().floors().contains_key(&NodeId(1)));
    assert!(editor.undo());
    assert_eq!(editor.map().dungeon(), &before);
    editor.tool = Tool::Floor;
    assert!(editor.finish_only() && editor.paints_sides());
    let second = editor.add_map("Other").unwrap();
    assert!(editor.open_map(second));
    assert!(editor.finish_only());
    editor.save().unwrap();
    let reopened = Session::open(&dir.0, None).unwrap();
    assert!(!reopened.finish_only());
}

#[test]
fn exact_repaint_preview_tracks_changes_and_skips_repeats() {
    let dir = TestDir::new();
    let mut editor = session(
        &dir,
        &[Cell::new(0, 0, 0), Cell::new(1, 0, 3), Cell::new(2, 0, 3)],
    );
    editor.set_smooth_paint_default(true);
    editor.elevation = Elevation::from_level(3);
    for shape in [
        BrushShape::Freehand,
        BrushShape::Line,
        BrushShape::Rectangle,
    ] {
        editor.brush_shape = shape;
        let point = at(1, 0);
        assert!(editor.would_change(point), "{shape:?}");
        assert_eq!(editor.preview_stroke(point).unwrap().cells(), [(1, 0)]);
        editor.begin_stroke(point);
        editor.extend_stroke(at(2, 0));
        if shape != BrushShape::Rectangle {
            assert_eq!(editor.stroke().unwrap().cells(), [(1, 0), (2, 0)]);
        }
        assert!(editor.finish_stroke().unwrap());
        assert_eq!(
            editor.map().dungeon().finish(NodeId(1), NodeId(2)),
            Some(Finish::Ramp)
        );
        assert!(!editor.would_change(point));
        assert!(editor.preview_stroke(point).unwrap().cells().is_empty());
        assert!(!click(&mut editor, Tool::Floor, point));
        assert!(editor.undo());
    }
}

#[test]
fn repaint_preview_uses_the_neighbor_after_a_grouped_move() {
    let dir = TestDir::new();
    let mut editor = session(
        &dir,
        &[Cell::new(0, 0, 0), Cell::new(0, 0, 8), Cell::new(1, 0, 3)],
    );
    editor.set_smooth_paint_default(true);
    editor.begin_stroke(at(0, 0));
    assert!(editor.stroke().unwrap().cells().is_empty());
    editor.extend_stroke(at(1, 0));
    let preview = editor.stroke().unwrap().cells();
    assert_eq!(preview.len(), 2);
    assert!(preview.contains(&(0, 0)) && preview.contains(&(1, 0)));
    assert!(editor.finish_stroke().unwrap());
    let map = editor.map().dungeon();
    assert_eq!(map.at(Cell::new(1, 0, 0)), Some(NodeId(3)));
    assert_eq!(map.finish(NodeId(1), NodeId(3)), Some(Finish::Ramp));
}

#[test]
fn smooth_finish_latches_for_wide_strokes_and_reaches_existing_ids() {
    for shape in [
        BrushShape::Freehand,
        BrushShape::Line,
        BrushShape::Rectangle,
    ] {
        let dir = TestDir::new();
        let mut editor = session_with(
            &dir,
            &[Cell::new(0, 0, 0), Cell::new(1, 0, 0), Cell::new(1, 0, 8)],
            &[Edit::SetSmoothUphill(NodeId(2), true)],
        );
        let original = editor.map().dungeon().floors().clone();
        let revision = editor.revision();
        editor.brush_shape = shape;
        editor.brush_size = BrushSize::Two;
        editor.set_smooth_paint_default(true);
        editor.begin_stroke(at(0, 0));
        editor.set_smooth_paint_default(false);
        editor.extend_stroke(at(3, 1));
        assert!(editor.finish_stroke().unwrap());
        assert_eq!(editor.revision(), revision + 1);

        let map = editor.map().dungeon();
        let all = map.floors().clone();
        let added: Vec<_> = all
            .keys()
            .copied()
            .filter(|id| !original.contains_key(id))
            .collect();
        assert!(!added.is_empty(), "{shape:?}");
        let finishes = map.finishes().collect::<Vec<_>>();
        assert!(finishes.iter().all(|&(_, _, f)| f == Finish::Ramp));
        assert_eq!(map.finish(NodeId(1), NodeId(2)), Some(Finish::Ramp));
        assert!(added
            .iter()
            .all(|id| finishes.iter().any(|(a, b, _)| id == a || id == b)));
        assert!(!map.smooth_uphill(NodeId(1)));
        assert!(map.smooth_uphill(NodeId(2)));
        assert!(!map.smooth_uphill(NodeId(3)), "other exact elevation");
        assert!(editor.undo());
        assert_eq!(editor.revision(), revision);
        assert_eq!(editor.map().dungeon().floors(), &original);
        assert!(editor.redo());
        assert_eq!(editor.map().dungeon().floors(), &all);
        assert_eq!(
            editor.map().dungeon().finishes().collect::<Vec<_>>(),
            finishes
        );

        editor.brush_shape = BrushShape::Freehand;
        editor.brush_size = BrushSize::One;
        editor.begin_stroke(at(8, 0));
        editor.set_smooth_paint_default(true);
        assert!(editor.finish_stroke().unwrap());
        let posted = editor.map().dungeon().at(Cell::new(8, 0, 0)).unwrap();
        assert!(!editor.map().dungeon().smooth_uphill(posted), "{shape:?}");
        let revision = editor.revision();
        assert!(!click(&mut editor, Tool::Floor, at(0, 0)));
        assert_eq!(editor.revision(), revision);
        assert!(!editor.map().dungeon().smooth_uphill(NodeId(1)));
        assert!(click(&mut editor, Tool::Erase, at(1, 0)));
        assert!(!editor.map().dungeon().smooth_uphill(NodeId(2)));
        assert!(editor.undo());
        assert!(editor.map().dungeon().smooth_uphill(NodeId(2)));
    }
}

#[test]
fn fill_finishes_the_new_connections_in_one_revision() {
    for mode in [
        FillMode::Contiguous,
        FillMode::BoundaryAware,
        FillMode::AllMatching,
    ] {
        let dir = TestDir::new();
        let border: Vec<_> = ring(-2, -1, 2, 2, -1).collect();
        let mut editor = session_with(&dir, &border, &[Edit::SetSmoothUphill(NodeId(2), true)]);
        editor.elevation = Elevation::from_level(-1);
        editor.fill_mode = mode;
        let revision = editor.revision();
        let map = editor.map().dungeon();
        let before = map.floors().clone();
        editor.set_smooth_paint_default(true);
        assert!(editor.fill(at(-2, -1)).unwrap());
        assert_eq!(editor.revision(), revision + 1);
        let after = editor.map().dungeon().floors().clone();
        let new: Vec<_> = after
            .keys()
            .copied()
            .filter(|id| !before.contains_key(id))
            .collect();
        assert_eq!(new.len(), 4);
        let finishes = |s: &Session| s.map().dungeon().finishes().collect::<Vec<_>>();
        let expected = finishes(&editor);
        assert_eq!(expected.len(), 12, "{mode:?}");
        assert!(expected
            .iter()
            .all(|(a, b, f)| *f == Finish::Ramp && (new.contains(a) || new.contains(b))));
        editor.set_smooth_paint_default(false);
        assert!(editor.undo());
        assert_eq!(editor.revision(), revision);
        assert_eq!(editor.map().dungeon().floors(), &before);
        assert!(finishes(&editor).is_empty());
        assert!(editor.redo());
        assert_eq!(editor.map().dungeon().floors(), &after);
        assert_eq!(finishes(&editor), expected);
    }
}

#[test]
fn smooth_paint_default_leaves_no_partial_preference_after_rejection() {
    let dir = TestDir::new();
    let rim: Vec<_> = ring(2, 4, 2, 1, 0).collect();
    let mut editor = session_with(
        &dir,
        &rim,
        &[Edit::Paint(NodeId(u64::MAX - 1), Cell::new(-8, -8, 0))],
    );
    editor.set_smooth_paint_default(true);
    let before = editor.map().dungeon().clone();
    let expected = MapEditError::Edit(EditError::IdExhausted);
    assert!(matches!(editor.fill(at(2, 4)), Err(FillError::Edit(err)) if err == expected));
    editor.begin_stroke(at(10, 0));
    editor.extend_stroke(at(11, 0));
    assert_eq!(editor.finish_stroke(), Err(expected));
    assert_eq!(editor.map().dungeon(), &before);
    assert_eq!(
        editor.map().dungeon().next_node_id(),
        Some(NodeId(u64::MAX))
    );
    assert_eq!(editor.revision(), 0);
    assert!(!editor.unsaved() && !editor.can_undo());
    assert!(editor.smooth_paint_default());
}

#[test]
fn fractional_strokes_and_fill_edit_only_the_exact_level_in_the_edit_band() {
    let dir = TestDir::new();
    let tenth = Elevation::from_tenths(-6).unwrap();
    let start = Cell {
        x: 0,
        z: 0,
        level: tenth,
    };
    // Load a pre-existing close stack: ordinary Paint moves a unique nearby
    // floor instead of creating one.
    let lower = Cell {
        level: Elevation::from_level(-1),
        ..start
    };
    let mut session = session(&dir, &[lower, start]);
    session.elevation = tenth;
    session.begin_stroke(at(0, 0));
    session.extend_stroke(at(1, 0));
    assert!(session.finish_stroke().unwrap());
    assert_eq!(session.map().dungeon().at(start), Some(NodeId(2)));
    session.tool = Tool::Door;
    session.begin_stroke((0.98, 0.5));
    assert!(session.finish_stroke().unwrap());
    let edge = start.edge(Side::East);
    assert_eq!(
        session.map().dungeon().boundaries()[&edge].kind,
        BoundaryKind::Door
    );
    session.tool = Tool::Fill;
    assert!(session.fill(at(0, 0)).unwrap());
    assert_eq!(session.map().dungeon().floors().len(), 1);
    assert_eq!(row(&session, -1), [0]);
    assert!(session.undo());
    assert_eq!(session.map().dungeon().at(start), Some(NodeId(2)));
    assert!(session.map().dungeon().boundaries().contains_key(&edge));

    for tick in [-121, 121] {
        session.elevation = Elevation::from_tenths(tick).unwrap();
        assert!(matches!(session.fill(at(0, 0)), Err(FillError::Elevation)));
        session.tool = Tool::Floor;
        assert!(!session.would_change(at(0, 0)));
    }
    assert!(session.can_redo());
}

#[test]
fn a_drag_across_new_cells_commits_one_transaction_and_undoes_in_one_step() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    session.extend_stroke(at(4, 0));
    assert_eq!(row(&session, 0), [0]);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 0), [0, 1, 2, 3, 4]);
    assert_eq!(session.revision(), 1);

    assert!(session.undo());
    assert_eq!(row(&session, 0), [0]);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
    assert!(session.redo());
    assert_eq!(row(&session, 0), [0, 1, 2, 3, 4]);
    assert_eq!(session.revision(), 1);
}

#[test]
fn an_overlapping_stroke_previews_new_floors_and_repaints_once() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0), Cell::new(1, 0, 0)]);
    session.begin_stroke(at(-1, 0));
    session.extend_stroke(at(2, 0));
    session.extend_stroke(at(0, 0));
    session.extend_stroke(at(3, 0));
    let mut cells = session.stroke().unwrap().cells().to_vec();
    cells.sort();
    assert_eq!(cells, [(-1, 0), (0, 0), (1, 0), (2, 0), (3, 0)]);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 0), [-1, 0, 1, 2, 3]);
}

#[test]
fn a_diagonal_drag_paints_floors_that_join_along_their_sides() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[]);
    session.begin_stroke(at(0, 0));
    session.extend_stroke(at(2, 2));
    assert_eq!(
        session.stroke().unwrap().cells(),
        [(0, 0), (0, 1), (1, 1), (1, 2), (2, 2)]
    );
}

#[test]
fn erasing_removes_floors_at_the_active_elevation_only() {
    let dir = TestDir::new();
    let mut session = session(
        &dir,
        &[Cell::new(0, 0, 0), Cell::new(1, 0, 0), Cell::new(0, 0, 4)],
    );
    session.tool = Tool::Erase;
    session.elevation = Elevation::from_level(4);
    session.begin_stroke(at(-1, 0));
    session.extend_stroke(at(1, 0));
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 0), [0, 1]);
    assert!(row(&session, 4).is_empty());
    assert!(session.undo());
    assert_eq!(row(&session, 4), [0]);
}

#[test]
fn cancelled_and_no_op_strokes_leave_history_untouched() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    assert!(session.finish_stroke().unwrap());
    session.begin_stroke(at(2, 0));
    assert!(session.finish_stroke().unwrap());
    assert!(session.undo());

    session.begin_stroke(at(5, 0));
    session.cancel_stroke();
    assert!(!session.finish_stroke().unwrap());

    session.begin_stroke(at(5, 0));
    assert!(!session.undo(), "undo during a stroke cancels it");
    assert!(session.stroke().is_none());
    session.begin_stroke(at(5, 0));
    assert!(!session.redo(), "redo during a stroke cancels it");
    assert!(session.stroke().is_none());
    assert_eq!(row(&session, 0), [0, 1]);

    session.begin_stroke(at(0, 0));
    session.extend_stroke(at(1, 0));
    assert!(!session.finish_stroke().unwrap());

    session.tool = Tool::Erase;
    session.begin_stroke(at(7, 0));
    assert!(!session.finish_stroke().unwrap());

    assert_eq!(row(&session, 0), [0, 1]);
    assert_eq!(session.revision(), 1);
    assert!(session.can_redo());
    assert!(session.redo());
    assert_eq!(row(&session, 0), [0, 1, 2]);
}

#[test]
fn unsaved_matches_the_last_saved_copy_after_save_edit_undo_and_redo() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    assert!(!session.unsaved());
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    assert!(session.unsaved());
    // Undo keeps the paint's ID retired, so saving would still change the file.
    assert!(session.undo());
    assert!(session.unsaved());
    assert!(session.redo());
    session.save().unwrap();
    assert!(!session.unsaved());

    assert!(session.undo());
    assert!(session.unsaved());
    assert!(session.redo());
    assert!(!session.unsaved());

    session.tool = Tool::Erase;
    session.begin_stroke(at(0, 0));
    session.finish_stroke().unwrap();
    assert!(session.unsaved());
    assert!(session.undo());
    assert!(!session.unsaved());
}

#[test]
fn save_reopen_and_save_again_is_byte_identical_and_keeps_the_edit() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    session.extend_stroke(at(2, 0));
    session.finish_stroke().unwrap();
    session.save().unwrap();
    let manifest = dir.0.join("project.json");
    let first = std::fs::read_to_string(&manifest).unwrap();

    let mut reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(row(&reopened, 0), [0, 1, 2]);
    reopened.save().unwrap();
    assert_eq!(std::fs::read_to_string(&manifest).unwrap(), first);
}

#[test]
fn a_stroke_on_a_map_without_free_floor_ids_is_refused() {
    let dir = TestDir::new();
    let mut project = Project::default();
    let full = Dungeon::default()
        .edited(&[Edit::Paint(NodeId(u64::MAX), Cell::new(0, 0, 0))])
        .unwrap();
    let first = project.add_map("Full".into(), full).unwrap();
    let other = project.add_map("Other".into(), Dungeon::default()).unwrap();
    project.save(&dir.0).unwrap();
    let mut session = Session::open(&dir.0, None).unwrap();
    session.begin_stroke(at(1, 0));
    session.extend_stroke(at(3, 0));
    assert!(session.stroke().unwrap().out_of_ids());
    let error = session.finish_stroke().unwrap_err();
    assert_eq!(error, MapEditError::Edit(EditError::IdExhausted));
    assert_eq!(
        session.rejection(),
        Some(Rejection {
            error,
            target: RejectionTarget::Cell(Cell::new(1, 0, 0)),
        })
    );
    assert_eq!(row(&session, 0), [0]);
    assert!(!session.can_undo());
    assert!(session.open_map(other));
    assert_eq!(session.rejection(), None);
    assert!(session.open_map(first));
    assert_eq!(session.rejection(), None);
}

fn boundary(session: &Session, cell: Cell, side: Side) -> Option<Boundary> {
    session
        .map()
        .dungeon()
        .boundaries()
        .get(&cell.edge(side))
        .copied()
}

fn has_wall(session: &Session, cell: Cell, side: Side) -> bool {
    boundary(session, cell, side).is_some_and(|b| b.kind == BoundaryKind::Wall)
}

fn click(session: &mut Session, tool: Tool, point: Point) -> bool {
    session.tool = tool;
    session.begin_stroke(point);
    session.finish_stroke().unwrap()
}

#[test]
fn a_wall_then_a_door_on_one_edge_keep_one_id_from_either_side() {
    let dir = TestDir::new();
    let (west, east) = (Cell::new(0, 0, 0), Cell::new(1, 0, 0));
    let mut session = session(&dir, &[west, east]);
    let fresh = session.map().dungeon().next_boundary_id().unwrap();

    assert!(click(&mut session, Tool::Wall, (0.9, 0.5)));
    let wall = boundary(&session, west, Side::East).unwrap();
    assert_eq!((wall.id, wall.kind), (fresh, BoundaryKind::Wall));

    assert!(click(&mut session, Tool::Door, (1.1, 0.4)));
    assert_eq!(
        boundary(&session, east, Side::West),
        Some(Boundary {
            id: fresh,
            kind: BoundaryKind::Door
        })
    );
    assert_eq!(session.map().dungeon().boundaries().len(), 1);
    assert!(session.undo());
    assert_eq!(boundary(&session, east, Side::West), Some(wall));
}

#[test]
fn opening_and_literal_clear_remain_distinct_across_undo_and_reopen() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let mut session = Session::create(&dir.0).unwrap();
    assert!(click(&mut session, Tool::Floor, at(0, 0)));
    let wall = boundary(&session, floor, Side::North).unwrap();
    assert_eq!(wall.kind, BoundaryKind::Wall);

    assert!(click(&mut session, Tool::Opening, (0.5, 0.1)));
    let opening = boundary(&session, floor, Side::North).unwrap();
    assert_eq!((opening.id, opening.kind), (wall.id, BoundaryKind::Opening));
    assert!(!has_wall(&session, floor, Side::North));
    assert!(session.undo());
    assert_eq!(boundary(&session, floor, Side::North), Some(wall));
    assert!(session.redo());
    session.save().unwrap();

    let mut session = Session::open(&dir.0, None).unwrap();
    assert_eq!(boundary(&session, floor, Side::North), Some(opening));
    assert!(!has_wall(&session, floor, Side::North));
    // Internal literal ClearBoundary is distinct from the visible Clear brush.
    assert!(click(&mut session, Tool::Clear, (0.5, -0.1)));
    assert_eq!(boundary(&session, floor, Side::North), None);
    assert!(!has_wall(&session, floor, Side::North));
    assert!(session.undo());
    assert_eq!(boundary(&session, floor, Side::North), Some(opening));
    assert!(session.redo());
    assert_eq!(boundary(&session, floor, Side::North), None);
    session.save().unwrap();

    let mut session = Session::open(&dir.0, None).unwrap();
    assert_eq!(boundary(&session, floor, Side::North), None);
    assert!(session.map().dungeon().exterior_walls());
    assert!(!click(&mut session, Tool::Floor, at(0, 0)));
    assert_eq!(boundary(&session, floor, Side::North), None);
    assert!(click(&mut session, Tool::Opening, (0.5, 0.1)));
    assert!(boundary(&session, floor, Side::North).unwrap().id > opening.id);
}

#[test]
fn new_project_walls_follow_floor_strokes_and_their_undo() {
    let dir = TestDir::new();
    let mut session = Session::create(&dir.0).unwrap();
    let (a, b) = (Cell::new(0, 0, 0), Cell::new(1, 0, 0));
    assert!(session.map().dungeon().exterior_walls());
    assert!(click(&mut session, Tool::Floor, at(0, 0)));
    assert!(has_wall(&session, a, Side::East));
    let old_shared = boundary(&session, a, Side::East).unwrap();

    assert!(click(&mut session, Tool::Floor, at(1, 0)));
    assert!(!has_wall(&session, a, Side::East));
    assert!(has_wall(&session, b, Side::East));
    assert!(session.undo());
    assert_eq!(boundary(&session, a, Side::East), Some(old_shared));
    assert!(!has_wall(&session, b, Side::East));
    assert!(session.redo());
    assert!(!has_wall(&session, a, Side::East));

    assert!(click(&mut session, Tool::Erase, at(1, 0)));
    assert!(has_wall(&session, a, Side::East));
    assert!(boundary(&session, a, Side::East).unwrap().id > old_shared.id);
    assert!(!has_wall(&session, b, Side::East));
    assert!(session.undo());
    assert!(!has_wall(&session, a, Side::East));
    assert!(has_wall(&session, b, Side::East));
    assert_eq!(session.map().dungeon().boundaries().len(), 6);
}

#[test]
fn adding_a_map_defaults_walls_on_but_keeps_a_saved_opt_out() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let mut session = session_with(&dir, &[floor], &[Edit::SetExteriorWalls(false)]);
    let old_id = session.map_id();
    let manifest = dir.0.join("project.json");
    let old_bytes = fs::read(&manifest).unwrap();
    assert!(!session.map().dungeon().exterior_walls());
    assert!(!has_wall(&session, floor, Side::East));

    let new_id = session.add_map("New").unwrap();
    assert!(session.open_map(new_id));
    assert!(session.map().dungeon().exterior_walls());
    assert!(click(&mut session, Tool::Floor, at(0, 0)));
    assert!(has_wall(&session, floor, Side::East));

    assert!(session.open_map(old_id));
    assert!(!session.map().dungeon().exterior_walls());
    assert!(!has_wall(&session, floor, Side::East));
    assert_eq!(fs::read(&manifest).unwrap(), old_bytes);

    assert!(session.save().unwrap().kept.is_none());
    let mut reopened = Session::open(&dir.0, None).unwrap();
    for (id, name, enabled) in [(old_id, "Test", false), (new_id, "New", true)] {
        assert!(reopened.open_map(id));
        assert_eq!(reopened.map_id(), id);
        assert_eq!(reopened.map().name, name);
        assert_eq!(reopened.map().dungeon().exterior_walls(), enabled);
        assert_eq!(has_wall(&reopened, floor, Side::East), enabled);
    }
}

#[test]
fn toggling_exterior_walls_is_one_undo_step_not_a_wall_edit() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let wall = Boundary {
        id: BoundaryId(1),
        kind: BoundaryKind::Wall,
    };
    let mut session = session_with(
        &dir,
        &[floor],
        &[
            Edit::SetExteriorWalls(true),
            Edit::SetBoundary(NodeId(1), Side::North, wall),
        ],
    );
    let before = session.compiled().clone();
    assert!(!session.set_exterior_walls(true).unwrap());
    assert!(session.set_exterior_walls(false).unwrap());
    assert_eq!(session.compiled(), &before);
    assert!(!session.map().dungeon().exterior_walls());
    assert!(session.set_exterior_walls(true).unwrap());
    assert_eq!(session.compiled(), &before);
    assert!(session.undo());
    assert!(!session.map().dungeon().exterior_walls());
    assert_eq!(boundary(&session, floor, Side::North), Some(wall));
    assert!(session.undo());
    assert!(session.map().dungeon().exterior_walls());
    assert_eq!(session.compiled(), &before);
    assert!(!session.can_undo());
}

#[test]
fn setting_the_first_start_refreshes_playability_and_survives_reopen() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 4)]);
    let start = NodeId(1);
    assert_eq!(session.playable(), Err(FollowError::MissingStart));
    assert!(session.set_start(start).unwrap());
    assert!(session.playable().is_ok());
    assert_eq!(session.compiled().try_preview().unwrap().current(), start);
    assert!(session.undo());
    assert_eq!(session.playable(), Err(FollowError::MissingStart));
    assert!(session.redo());
    session.save().unwrap();

    let reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(reopened.map().dungeon().start(), Some(start));
    assert_eq!(reopened.compiled().try_preview().unwrap().current(), start);
}

#[test]
fn moving_the_start_is_one_step_and_unchanged_or_missing_floors_keep_redo() {
    let dir = TestDir::new();
    let (old, new) = (NodeId(1), NodeId(2));
    let mut session = session_with(
        &dir,
        &[Cell::new(0, 0, 0), Cell::new(0, 0, 10)],
        &[Edit::SetStart(Some(old))],
    );
    assert!(session.set_start(new).unwrap());
    assert_eq!(session.revision(), 1);
    assert!(session.unsaved());
    assert_eq!(session.compiled().try_preview().unwrap().current(), new);
    assert!(session.undo());
    assert_eq!(session.map().dungeon().start(), Some(old));
    assert!(!session.set_start(old).unwrap());
    assert_eq!(
        session.set_start(NodeId(3)),
        Err(MapEditError::Edit(EditError::MissingNode(NodeId(3))))
    );
    assert_eq!(
        session.rejection(),
        Some(Rejection {
            error: MapEditError::Edit(EditError::MissingNode(NodeId(3))),
            target: RejectionTarget::Map,
        })
    );
    assert_eq!(session.compiled().try_preview().unwrap().current(), old);
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
    assert!(!session.unsaved());
    assert!(session.redo());
    assert_eq!(session.rejection(), None);
    assert_eq!(session.map().dungeon().start(), Some(new));
}

#[test]
fn a_boundary_drag_walks_the_grid_lines_in_one_transaction_and_skips_edges_without_a_floor() {
    let dir = TestDir::new();
    let cells: Vec<_> = (0..4).map(|x| Cell::new(x, 0, 0)).collect();
    let mut session = session(&dir, &cells);
    session.tool = Tool::Wall;
    session.begin_stroke((0.1, 0.1));
    session.extend_stroke((3.4, 0.2));
    session.extend_stroke((6.4, -0.1));
    let north: Vec<_> = (0..4)
        .map(|x| Cell::new(x, 0, 0).edge(Side::North))
        .collect();
    assert_eq!(session.stroke().unwrap().edges(), north);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(session.map().dungeon().boundaries().len(), 4);
    assert_eq!(session.revision(), 1);
    assert!(session.undo());
    assert!(session.map().dungeon().boundaries().is_empty());
    assert!(!session.can_undo());
}

#[test]
fn a_boundary_drag_starts_at_the_corner_nearest_the_press() {
    let dir = TestDir::new();
    let cells: Vec<_> = (-3..3).map(|x| Cell::new(x, 0, 0)).collect();
    let mut session = session(&dir, &cells);
    session.tool = Tool::Wall;
    session.begin_stroke((0.03, 0.02));
    assert_eq!(
        session.stroke().unwrap().edges(),
        [Cell::new(0, 0, 0).edge(Side::North)],
        "a press alone paints the nearest side"
    );
    session.extend_stroke((-3.0, 0.02));
    let west: Vec<_> = (1..=3)
        .map(|x| Cell::new(-x, 0, 0).edge(Side::North))
        .collect();
    assert_eq!(session.stroke().unwrap().edges(), west);
    let first = session.map().dungeon().next_boundary_id().unwrap().0;
    assert!(session.finish_stroke().unwrap());
    let ids: Vec<_> = (1..=3)
        .map(|x| {
            boundary(&session, Cell::new(-x, 0, 0), Side::North)
                .unwrap()
                .id
                .0
        })
        .collect();
    assert_eq!(
        ids,
        [first, first + 1, first + 2],
        "the dropped side takes no ID"
    );
}

#[test]
fn a_boundary_drag_steps_only_when_clearly_nearer_the_next_corner() {
    let dir = TestDir::new();
    let cells: Vec<_> = (0..4).map(|x| Cell::new(x, 0, 0)).collect();
    let mut session = session(&dir, &cells);
    session.tool = Tool::Wall;
    session.begin_stroke((0.03, 0.02));
    session.extend_stroke((2.6, 0.02));
    assert_eq!(session.stroke().unwrap().edges().len(), 2);
    session.extend_stroke((2.65, 0.02));
    assert_eq!(session.stroke().unwrap().edges().len(), 3);
}

#[test]
fn a_pointer_wobbling_near_a_cell_centre_paints_at_most_one_side() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.tool = Tool::Wall;
    session.begin_stroke((0.5, 0.1));
    for point in [(0.45, 0.55), (0.55, 0.45), (0.45, 0.55), (0.55, 0.55)] {
        session.extend_stroke(point);
    }
    assert!(session.stroke().unwrap().edges().len() <= 1);
}

#[test]
fn a_drag_that_doubles_back_paints_each_side_once() {
    let dir = TestDir::new();
    let cells: Vec<_> = (0..6).map(|x| Cell::new(x, 0, 0)).collect();
    let mut session = session(&dir, &cells);
    session.tool = Tool::Wall;
    session.begin_stroke((0.03, 0.02));
    session.extend_stroke((3.0, 0.02));
    session.extend_stroke((0.0, 0.02));
    session.extend_stroke((5.0, 0.02));
    let north: Vec<_> = (0..5)
        .map(|x| Cell::new(x, 0, 0).edge(Side::North))
        .collect();
    assert_eq!(session.stroke().unwrap().edges(), north);
    assert!(session.finish_stroke().unwrap());
    assert_eq!(session.map().dungeon().boundaries().len(), 5);
}

#[test]
fn faces_at_different_elevations_keep_their_own_records() {
    let dir = TestDir::new();
    let (low, high) = (Cell::new(0, 0, 0), Cell::new(1, 0, 1));
    let mut session = session(&dir, &[low, high]);
    assert!(click(&mut session, Tool::Wall, (0.9, 0.5)));
    session.elevation = Elevation::from_level(1);
    assert!(click(&mut session, Tool::Door, (1.1, 0.5)));
    let wall = boundary(&session, low, Side::East).unwrap();
    let door = boundary(&session, high, Side::West).unwrap();
    assert_eq!(
        (wall.kind, door.kind),
        (BoundaryKind::Wall, BoundaryKind::Door)
    );
    assert_ne!(wall.id, door.id);
    assert!(click(&mut session, Tool::Clear, (1.1, 0.5)));
    assert_eq!(boundary(&session, high, Side::West), None);
    assert_eq!(boundary(&session, low, Side::East), Some(wall));
}

#[test]
fn boundary_strokes_that_change_nothing_leave_history_untouched() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let mut session = session(&dir, &[floor]);
    assert!(click(&mut session, Tool::Wall, (0.5, 0.1)));
    assert!(!click(&mut session, Tool::Wall, (0.5, 0.1)));
    assert!(!click(&mut session, Tool::Clear, (0.5, 0.9)));
    assert!(!click(&mut session, Tool::Opening, (3.5, 0.1)));
    session.tool = Tool::Door;
    session.begin_stroke((0.5, 0.9));
    assert!(!session.undo(), "undo during a drag cancels it");
    assert!(!session.finish_stroke().unwrap());
    assert_eq!(session.revision(), 1);
    assert!(boundary(&session, floor, Side::South).is_none());
}

#[test]
fn a_press_would_change_the_map_only_on_a_side_it_would_paint() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.tool = Tool::Wall;
    assert!(session.would_change((0.5, 0.1)));
    assert!(!session.would_change((3.5, 0.1)));
    assert!(click(&mut session, Tool::Wall, (0.5, 0.1)));
    assert!(!session.would_change((0.5, 0.1)));
}

#[test]
fn a_stroke_the_kernel_rejects_names_the_error_and_changes_nothing() {
    let dir = TestDir::new();
    let floor = Cell::new(0, 0, 0);
    let last = Boundary {
        id: BoundaryId(u64::MAX),
        kind: BoundaryKind::Wall,
    };
    let mut session = session_with(
        &dir,
        &[floor],
        &[
            Edit::SetBoundary(NodeId(1), Side::North, last),
            Edit::SetStart(Some(NodeId(1))),
        ],
    );
    assert!(session.set_exterior_walls(true).unwrap());
    assert!(session.undo());
    let compiled = session.compiled().clone();
    session.tool = Tool::Opening;
    session.begin_stroke((0.5, 0.9));
    let err = session.finish_stroke().unwrap_err();
    assert_eq!(err, MapEditError::Edit(EditError::IdExhausted));
    assert_eq!(
        err.to_string(),
        "the map has no free IDs left (IdExhausted)"
    );
    assert!(boundary(&session, floor, Side::South).is_none());
    assert_eq!(
        session.rejection(),
        Some(Rejection {
            error: err,
            target: RejectionTarget::Side(NodeId(1), Side::South),
        })
    );
    assert_eq!(session.revision(), 0);
    assert_eq!(session.compiled(), &compiled);
    assert_eq!(session.playable(), Ok(()));
    assert!(!session.unsaved());
    assert!(session.can_redo());
    assert!(!session.can_undo());

    session.tool = Tool::Wall;
    session.begin_stroke((1.1, 0.5));
    assert_eq!(
        session.finish_stroke(),
        Err(MapEditError::Edit(EditError::IdExhausted))
    );
    assert_eq!(
        session.rejection().unwrap().target,
        RejectionTarget::Side(NodeId(1), Side::East)
    );
    assert!(!click(&mut session, Tool::Wall, (0.5, 0.1)));
    assert!(session.rejection().is_some());
    assert!(!session.can_undo());
    assert!(session.can_redo());

    session.brush_shape = BrushShape::Rectangle;
    session.tool = Tool::Opening;
    session.begin_stroke(at(0, 0));
    assert_eq!(session.finish_stroke(), Err(err));
    assert_eq!(session.rejection().unwrap().target, RejectionTarget::Map);
    assert_eq!(boundary(&session, floor, Side::North), Some(last));
    session.brush_shape = BrushShape::Freehand;
    assert!(click(&mut session, Tool::Opening, (0.5, 0.1)));
    assert_eq!(session.rejection(), None);
    assert_eq!(boundary(&session, floor, Side::North).unwrap().id, last.id);
    session.begin_stroke((0.5, 0.9));
    assert_eq!(session.finish_stroke(), Err(err));
    assert!(session.undo());
    assert_eq!(session.rejection(), None);
}

fn names(session: &Session) -> Vec<(u64, &str)> {
    session
        .project()
        .maps()
        .iter()
        .map(|(id, map)| (id.0, map.name.as_str()))
        .collect()
}

#[test]
fn added_renamed_and_deleted_maps_survive_save_and_reopen_and_ids_stay_retired() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let hall = session.add_map("Second").unwrap();
    let cellar = session.add_map("Third").unwrap();
    assert_eq!((hall, cellar), (MapId(2), MapId(3)));
    assert!(session.rename_map(hall, "  Hall "));
    assert!(session.delete_map(cellar));
    session.save().unwrap();

    let mut reopened = Session::open(&dir.0, None).unwrap();
    assert_eq!(names(&reopened), [(1, "Test"), (2, "Hall")]);
    assert_eq!(reopened.add_map("Fourth").unwrap(), MapId(4));
}

#[test]
fn map_changes_stay_outside_undo_and_leave_the_project_unsaved_until_saved() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let added = session.add_map("Second").unwrap();
    assert!(session.unsaved());
    assert!(!session.can_undo());
    assert!(!session.undo());
    assert_eq!(names(&session).len(), 2);
    session.save().unwrap();
    assert!(!session.unsaved());

    assert!(!session.rename_map(added, "Second"), "an unchanged name");
    assert!(!session.rename_map(added, "  "), "a blank name");
    assert!(!session.unsaved());
    assert!(session.rename_map(added, "Hall"));
    assert!(session.unsaved());
    session.save().unwrap();

    assert!(session.delete_map(added));
    assert!(session.unsaved());
    assert!(!session.can_undo());
    session.save().unwrap();
    assert!(!session.unsaved());
}

#[test]
fn the_last_map_stays_and_deleting_the_open_map_opens_another() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let second = session.add_map("Second").unwrap();
    assert!(session.open_map(second));
    session.begin_stroke(at(0, 0));
    assert!(session.delete_map(second));
    assert_eq!(session.map_id(), MapId(1));
    assert!(session.stroke().is_none());
    assert!(!session.delete_map(MapId(1)));
    assert_eq!(names(&session), [(1, "Test")]);
}

#[test]
fn each_map_keeps_its_own_undo_history_and_revisions() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let second = session.add_map("Second").unwrap();
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    assert_eq!(session.revision(), 1);

    assert!(session.open_map(second));
    assert_eq!(session.revision(), 0);
    assert!(!session.can_undo());
    session.begin_stroke(at(5, 0));
    session.finish_stroke().unwrap();
    assert!(session.undo());
    assert_eq!(session.revision(), 0);
    assert!(row(&session, 0).is_empty());

    assert!(session.open_map(MapId(1)));
    assert_eq!(session.revision(), 1);
    assert!(session.undo());
    assert_eq!((session.revision(), row(&session, 0)), (0, vec![0]));
    assert!(session.redo());
    assert_eq!((session.revision(), row(&session, 0)), (1, vec![0, 1]));
}

#[test]
fn save_as_creates_the_folder_and_keeps_editing_there() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    let copy = dir.0.join("copy");
    assert_eq!(session.save_as(&copy, Found::Nothing).unwrap().kept, None);
    assert_eq!(session.directory(), copy);
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    session.save().unwrap();
    assert_eq!(row(&Session::open(&copy, None).unwrap(), 0), [0, 1]);
    assert_eq!(row(&Session::open(&dir.0, None).unwrap(), 0), [0]);
}

#[test]
fn a_corrupt_destination_is_refused_with_its_problem_and_recovery_keeps_it_then_saves() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    let destination = TestDir::new();
    let manifest = destination.0.join("project.json");
    let corrupt = br#"{"format": "bendy-dungeon-project", "project_ver"#;
    fs::write(&manifest, corrupt).unwrap();

    let found = Found::look(&destination.0).unwrap();
    let Found::Unreadable(_, refused) = &found else {
        panic!("the corrupt manifest was not noticed: {found:?}");
    };
    assert_eq!(refused.path, manifest);
    assert!(matches!(refused.problem, ManifestProblem::Truncated));
    let unasked = session.save_as(&destination.0, Found::Nothing);
    assert!(matches!(unasked, Err(SaveError::Changed)));
    assert_eq!(fs::read(&manifest).unwrap(), corrupt);
    assert_eq!(session.directory(), dir.0);
    assert!(
        session.unsaved(),
        "a refused save keeps the unsaved-changes prompt"
    );

    let kept = session.save_as(&destination.0, found).unwrap().kept;
    let sidecar = destination.0.join("project.unreadable-1.json");
    assert_eq!(kept.as_ref(), Some(&sidecar));
    assert_eq!(fs::read(&sidecar).unwrap(), corrupt);
    assert_eq!(session.directory(), destination.0);
    assert!(!session.unsaved());
    assert_eq!(
        row(&Session::open(&destination.0, None).unwrap(), 0),
        [0, 1]
    );
}

#[test]
fn a_save_refuses_a_file_that_something_else_changed_and_save_as_still_works() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.begin_stroke(at(1, 0));
    session.finish_stroke().unwrap();
    let mut other = Session::open(&dir.0, None).unwrap();
    assert!(other.rename_map(MapId(1), "Theirs"));
    other.save().unwrap();
    let theirs = fs::read(dir.0.join("project.json")).unwrap();

    // Save As to the open folder is a save, so it is refused the same way.
    assert!(matches!(session.save(), Err(SaveError::Changed)));
    let found = Found::look(&dir.0).unwrap();
    assert!(matches!(
        session.save_as(&dir.0, found),
        Err(SaveError::Changed)
    ));
    assert!(session.unsaved());
    assert_eq!(fs::read(dir.0.join("project.json")).unwrap(), theirs);
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(), 1);

    let parent = TestDir::new();
    let mine = parent.0.join("mine");
    session.save_as(&mine, Found::Nothing).unwrap();
    assert!(!session.unsaved());
    assert_eq!(row(&Session::open(&mine, None).unwrap(), 0), [0, 1]);
}

#[test]
fn a_project_from_an_earlier_version_neither_opens_nor_gives_up_its_folder() {
    let earlier = include_bytes!("../../../fixtures/earlier-project.json");
    let old = TestDir::new();
    let manifest = old.0.join("project.json");
    fs::write(&manifest, earlier).unwrap();
    let refused = Session::open(&old.0, None)
        .err()
        .expect("an earlier project");
    let message = refused.to_string();
    assert!(
        message.starts_with(&old.0.display().to_string()),
        "{message}"
    );
    assert!(message.contains("an earlier version of BDRPG"), "{message}");

    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    assert!(matches!(
        Found::look(&old.0),
        Err(SaveError::BeforeReplace(_))
    ));
    let refused = session.save_as(&old.0, Found::Nothing);
    assert!(matches!(refused, Err(SaveError::Changed)));
    assert_eq!(session.directory(), dir.0);
    assert_eq!(fs::read(&manifest).unwrap(), earlier);
    assert_eq!(fs::read_dir(&old.0).unwrap().count(), 1);
}

#[test]
fn a_new_project_has_one_saved_empty_map_and_refuses_a_folder_holding_a_project() {
    let parent = TestDir::new();
    let path = parent.0.join("new");
    let session = Session::create(&path).unwrap();
    assert_eq!(names(&session), [(1, "Map 1")]);
    assert!(!session.unsaved());
    assert!(session.map().dungeon().floors().is_empty());
    assert_eq!(names(&Session::open(&path, None).unwrap()), [(1, "Map 1")]);

    let refused = Session::create(&path)
        .err()
        .expect("the folder holds a project");
    assert_eq!(refused.kind(), std::io::ErrorKind::AlreadyExists);
    let empty = parent.0.join("empty");
    fs::create_dir(&empty).unwrap();
    assert!(Session::create(&empty).is_ok());

    let damaged = parent.0.join("damaged");
    fs::create_dir(&damaged).unwrap();
    fs::write(damaged.join("project.json"), b"{").unwrap();
    let refused = Session::create(&damaged).err().expect("a damaged project");
    assert_eq!(refused.kind(), std::io::ErrorKind::AlreadyExists);
    assert!(refused
        .to_string()
        .ends_with("damaged: the folder already holds a project"));
    assert_eq!(fs::read(damaged.join("project.json")).unwrap(), b"{");
    assert_eq!(fs::read_dir(&damaged).unwrap().count(), 1);
}

/// Both find the folder empty, so only the save itself can stop the second. Only Linux takes a
/// lock.
#[cfg(target_os = "linux")]
#[test]
fn only_one_of_two_new_projects_gets_an_empty_folder() {
    let root = TestDir::new();
    for round in 0..50 {
        let folder = root.0.join(round.to_string());
        fs::create_dir(&folder).unwrap();
        let start = std::sync::Barrier::new(2);
        let create = || {
            start.wait();
            Session::create(&folder)
        };
        let results = std::thread::scope(|s| {
            let (a, b) = (s.spawn(create), s.spawn(create));
            [a.join().unwrap(), b.join().unwrap()]
        });
        let made = results.iter().filter(|made| made.is_ok()).count();
        assert_eq!(made, 1, "round {round}");
        for lost in results.into_iter().filter_map(Result::err) {
            assert!(
                matches!(
                    lost.kind(),
                    std::io::ErrorKind::AlreadyExists | std::io::ErrorKind::WouldBlock
                ),
                "{lost}"
            );
        }
    }
}

#[test]
fn strokes_stay_within_the_editable_elevations_and_other_levels_still_open() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 13), Cell::new(0, 0, -13)]);
    assert_eq!(EDITABLE_ELEVATIONS, -12..=12);
    assert_eq!(session.elevation, Elevation::from_level(13));
    assert_eq!(row(&session, 13), [0]);
    for (level, tool, point) in [
        (13, Tool::Floor, at(1, 0)),
        (-13, Tool::Erase, at(0, 0)),
        (13, Tool::Wall, (0.5, 0.1)),
    ] {
        session.elevation = Elevation::from_level(level);
        session.tool = tool;
        assert!(!session.editable());
        assert!(!session.would_change(point));
        session.begin_stroke(point);
        assert!(session.stroke().is_none(), "level {level}, {tool:?}");
        assert!(!session.finish_stroke().unwrap());
    }
    assert!(!session.can_undo());

    session.elevation = Elevation::from_level(12);
    session.tool = Tool::Floor;
    assert!(session.editable());
    session.begin_stroke(at(0, 0));
    assert!(session.finish_stroke().unwrap());
    assert_eq!(row(&session, 12), [0]);
}

#[test]
fn save_as_knows_its_own_folder_and_what_another_one_holds() {
    let dir = TestDir::new();
    let session = session(&dir, &[Cell::new(0, 0, 0)]);
    assert!(session.is_open_directory(&dir.0), "the same folder");
    fs::create_dir(dir.0.join("sub")).unwrap();
    assert!(
        session.is_open_directory(&dir.0.join("sub").join("..")),
        "the same folder, spelled differently"
    );
    #[cfg(unix)]
    {
        let link = TestDir::new();
        std::os::unix::fs::symlink(&dir.0, link.0.join("own")).unwrap();
        assert!(
            session.is_open_directory(&link.0.join("own")),
            "the same folder, through a symlink"
        );
    }

    let other = TestDir::new();
    Project::default().save(&other.0).unwrap();
    assert!(!session.is_open_directory(&other.0));
    assert!(
        matches!(Found::look(&other.0), Ok(Found::Project(_))),
        "another readable project"
    );

    let unreadable = TestDir::new();
    fs::write(unreadable.0.join("project.json"), b"{").unwrap();
    assert!(!session.is_open_directory(&unreadable.0));
    assert!(
        matches!(Found::look(&unreadable.0), Ok(Found::Unreadable(..))),
        "recovery handles it"
    );

    for (nothing, case) in [
        (dir.0.join("missing"), "a missing folder"),
        (dir.0.join("sub"), "an empty folder"),
    ] {
        assert!(!session.is_open_directory(&nothing), "{case}");
        assert!(
            matches!(Found::look(&nothing), Ok(Found::Nothing)),
            "{case}"
        );
    }
}

#[test]
fn opening_the_open_map_keeps_the_elevation_and_stroke() {
    let dir = TestDir::new();
    let mut session = session(&dir, &[Cell::new(0, 0, 0)]);
    session.elevation = Elevation::from_level(3);
    session.begin_stroke(at(1, 0));
    assert!(session.open_map(MapId(1)));
    assert_eq!(session.elevation, Elevation::from_level(3));
    assert!(session.stroke().is_some());
}

fn floors(session: &Session) -> BTreeSet<Cell> {
    session.map().dungeon().floors().values().copied().collect()
}

#[test]
fn square_brushes_cover_their_selected_width_without_gaps() {
    for (size, left, width) in [
        (BrushSize::One, 0, 1),
        (BrushSize::Two, 0, 2),
        (BrushSize::Three, -1, 3),
    ] {
        let dir = TestDir::new();
        let mut editor = session(&dir, &[]);
        editor.brush_size = size;
        editor.begin_stroke(at(0, 0));
        editor.extend_stroke(at(3, 0));
        assert!(editor.finish_stroke().unwrap());
        let expected = (left..left + width)
            .flat_map(|z| (left..left + width + 3).map(move |x| Cell::new(x, z, 0)))
            .collect();
        assert_eq!(floors(&editor), expected);
        assert!(editor.undo());
        assert!(floors(&editor).is_empty());
        assert!(!editor.can_undo());
    }
}

#[test]
fn line_uses_its_endpoints_and_commits_once() {
    let dir = TestDir::new();
    let mut editor = session(&dir, &[]);
    editor.brush_shape = BrushShape::Line;
    editor.begin_stroke(at(0, 0));
    editor.extend_stroke(at(0, 5));
    editor.extend_stroke(at(2, 2));
    let expected: BTreeSet<_> = [(0, 0), (0, 1), (1, 1), (1, 2), (2, 2)]
        .into_iter()
        .collect();
    let preview: BTreeSet<_> = editor.stroke().unwrap().cells().iter().copied().collect();
    assert_eq!(preview, expected);
    assert!(floors(&editor).is_empty());
    assert!(editor.finish_stroke().unwrap());
    assert_eq!(
        floors(&editor),
        expected.iter().map(|&(x, z)| Cell::new(x, z, 0)).collect()
    );
    assert!(editor.undo());
    assert!(floors(&editor).is_empty());
    assert!(!editor.can_undo());

    editor.begin_stroke(at(2, 2));
    editor.extend_stroke(at(0, 0));
    assert_eq!(
        editor
            .stroke()
            .unwrap()
            .cells()
            .iter()
            .copied()
            .collect::<BTreeSet<_>>(),
        expected
    );
}

#[test]
fn floor_and_erase_rectangles_cover_the_inclusive_area_at_one_elevation() {
    let dir = TestDir::new();
    let stacked = Cell::new(0, 0, 1);
    let existing = Cell::new(0, 0, 0);
    let mut editor = session(&dir, &[stacked, existing]);
    editor.elevation = Elevation::from_level(0);
    editor.brush_shape = BrushShape::Rectangle;
    editor.brush_size = BrushSize::Three;
    editor.begin_stroke(at(1, 1));
    editor.extend_stroke(at(-4, -4));
    editor.extend_stroke(at(-1, 0));
    let preview = editor.stroke().unwrap();
    assert_eq!(preview.cell_rectangle(), Some([(-1, 0), (1, 1)]));
    assert!(preview.cells().is_empty());
    assert!(editor.finish_stroke().unwrap());
    let room = floors(&editor);
    assert_eq!(
        room,
        [
            Cell::new(-1, 0, 0),
            existing,
            Cell::new(1, 0, 0),
            Cell::new(-1, 1, 0),
            Cell::new(0, 1, 0),
            Cell::new(1, 1, 0),
            stacked,
        ]
        .into_iter()
        .collect()
    );
    assert!(editor.undo());
    assert_eq!(floors(&editor), [existing, stacked].into_iter().collect());
    assert!(editor.redo());

    editor.tool = Tool::Erase;
    editor.begin_stroke(at(-1, 0));
    editor.extend_stroke(at(1, 1));
    assert!(editor.finish_stroke().unwrap());
    assert_eq!(floors(&editor), [stacked].into_iter().collect());
    assert!(editor.undo());
    assert_eq!(floors(&editor), room);
}

#[test]
fn preview_at_an_exact_height_matches_the_stroke_without_changing_the_brush() {
    let dir = TestDir::new();
    let mut s = session(&dir, &[]);
    let level = "1.4".parse().unwrap();
    let brush = "0.5".parse().unwrap();
    let at = (0.5, 0.1);
    s.elevation = level;
    s.begin_stroke(at);
    assert!(s.finish_stroke().unwrap());
    s.elevation = brush;
    for tool in [Tool::Wall, Tool::Erase] {
        let before = s.map().dungeon().clone();
        s.tool = tool;
        assert!(!s.would_change(at));
        assert!(s.would_change_at(at, level));
        let preview = s.preview_stroke_at(at, level).unwrap();
        assert!(s.preview_stroke_at(at, Elevation::from_level(13)).is_none());
        assert_eq!(s.elevation, brush);
        assert!(s.stroke().is_none());
        assert_eq!(s.revision(), 1);
        assert_eq!(s.map().dungeon(), &before);
        s.elevation = level;
        s.begin_stroke(at);
        let stroke = s.stroke().unwrap();
        assert_eq!(preview.edges(), stroke.edges());
        assert_eq!(preview.cells(), stroke.cells());
        assert!(s.finish_stroke().unwrap());
        let next = s.map().dungeon().next_boundary_id();
        assert!(s.undo());
        assert_eq!(s.map().dungeon().next_boundary_id(), next);
        assert_eq!(s.map().dungeon().floors(), before.floors());
        assert_eq!(s.map().dungeon().boundaries(), before.boundaries());
        s.elevation = brush;
    }
}

#[test]
fn doors_stay_on_the_pressed_side_until_release_for_every_shape() {
    let dir = TestDir::new();
    let cells: Vec<_> = (0..4).map(|x| Cell::new(x, 0, 0)).collect();
    let mut editor = session(&dir, &cells);
    editor.tool = Tool::Door;
    editor.brush_size = BrushSize::Three;
    for (i, shape) in [
        BrushShape::Freehand,
        BrushShape::Line,
        BrushShape::Rectangle,
    ]
    .into_iter()
    .enumerate()
    {
        editor.brush_shape = shape;
        let press = (i as f32 + 0.4, 0.1);
        let edge = cells[i].edge(Side::North);
        assert_eq!(editor.preview_stroke(press).unwrap().edges(), &[edge]);
        editor.begin_stroke_with_axis(press, i == 1);
        editor.extend_stroke((3.9, 0.1));
        assert_eq!(editor.stroke().unwrap().edges(), &[edge]);
        assert!(editor.finish_stroke().unwrap());
        assert_eq!(editor.map().dungeon().boundaries().len(), i + 1);
        let door = editor.map().dungeon().boundaries()[&edge];
        assert_eq!(door.kind, BoundaryKind::Door);
        assert!(editor.undo());
        assert_eq!(editor.map().dungeon().boundaries().len(), i);
        assert!(editor.redo());
        assert_eq!(editor.map().dungeon().boundaries()[&edge], door);
    }
    editor.begin_stroke((3.5, -2.0));
    editor.extend_stroke((3.5, 0.1));
    assert!(!editor.finish_stroke().unwrap());
}

#[test]
fn boundary_rectangle_paints_only_the_perimeter_and_keeps_edge_ids() {
    let dir = TestDir::new();
    let origin = Cell::new(0, 0, 0);
    let original = Boundary {
        id: BoundaryId(50),
        kind: BoundaryKind::Opening,
    };
    let mut editor = session_with(
        &dir,
        &[
            origin,
            Cell::new(1, 0, 0),
            Cell::new(0, 1, 0),
            Cell::new(1, 1, 0),
        ],
        &[Edit::SetBoundary(NodeId(1), Side::North, original)],
    );
    editor.tool = Tool::Wall;
    editor.brush_shape = BrushShape::Rectangle;
    editor.begin_stroke(at(1, 1));
    editor.extend_stroke(at(0, 0));
    let expected: BTreeSet<Edge> = [
        origin.edge(Side::North),
        origin.edge(Side::West),
        Cell::new(1, 0, 0).edge(Side::North),
        Cell::new(1, 0, 0).edge(Side::East),
        Cell::new(0, 1, 0).edge(Side::West),
        Cell::new(0, 1, 0).edge(Side::South),
        Cell::new(1, 1, 0).edge(Side::East),
        Cell::new(1, 1, 0).edge(Side::South),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        editor
            .stroke()
            .unwrap()
            .edges()
            .iter()
            .copied()
            .collect::<BTreeSet<_>>(),
        expected
    );
    assert!(editor.finish_stroke().unwrap());
    let boundaries = editor.map().dungeon().boundaries();
    assert_eq!(
        boundaries.keys().copied().collect::<BTreeSet<_>>(),
        expected
    );
    assert!(boundaries
        .values()
        .all(|boundary| boundary.kind == BoundaryKind::Wall));
    assert_eq!(boundaries[&origin.edge(Side::North)].id, original.id);
    assert!(editor.undo());
    assert_eq!(editor.map().dungeon().boundaries().len(), 1);
    assert_eq!(boundary(&editor, origin, Side::North), Some(original));
    assert!(!editor.can_undo());
}

#[test]
fn boundary_line_stamps_parallel_sides_along_the_final_drag() {
    let dir = TestDir::new();
    let cells: Vec<_> = (0..2)
        .flat_map(|z| (0..4).map(move |x| Cell::new(x, z, 0)))
        .collect();
    let mut editor = session(&dir, &cells);
    editor.tool = Tool::Wall;
    editor.brush_shape = BrushShape::Line;
    editor.brush_size = BrushSize::Two;
    editor.begin_stroke((0.1, 0.1));
    editor.extend_stroke((0.1, 1.9));
    editor.extend_stroke((3.1, 0.1));
    assert!(editor.finish_stroke().unwrap());
    assert_eq!(
        editor
            .map()
            .dungeon()
            .boundaries()
            .keys()
            .copied()
            .collect::<BTreeSet<_>>(),
        cells.iter().map(|cell| cell.edge(Side::North)).collect(),
    );
    assert!(editor.undo());
    assert!(editor.map().dungeon().boundaries().is_empty());
}

#[test]
fn axis_lock_keeps_the_first_axis_when_the_pointer_changes_direction() {
    let dir = TestDir::new();
    let mut editor = session(&dir, &[]);
    editor.begin_stroke_with_axis(at(0, 0), true);
    editor.extend_stroke((0.5, 0.6));
    editor.extend_stroke(at(2, 1));
    editor.extend_stroke(at(3, 5));
    assert_eq!(
        editor.stroke().unwrap().cells(),
        [(0, 0), (1, 0), (2, 0), (3, 0)]
    );
    assert!(editor.finish_stroke().unwrap());

    editor.brush_shape = BrushShape::Line;
    editor.begin_stroke_with_axis(at(-1, 0), true);
    editor.extend_stroke(at(-1, 2));
    editor.extend_stroke(at(-4, 3));
    assert_eq!(
        editor.stroke().unwrap().cells(),
        [(-1, 0), (-1, 1), (-1, 2), (-1, 3)]
    );
}

#[test]
fn floor_fill_modes_distinguish_connectivity_boundaries_and_elevation() {
    let dir = TestDir::new();
    let cells = [
        Cell::new(0, 0, 0),
        Cell::new(1, 0, 0),
        Cell::new(2, 0, 0),
        Cell::new(0, 1, 0),
        Cell::new(3, 1, 0),
        Cell::new(1, 0, 1),
    ];
    let mut editor = session_with(
        &dir,
        &cells,
        &[
            Edit::Open(NodeId(1), Side::East),
            Edit::SetBoundary(
                NodeId(2),
                Side::East,
                Boundary {
                    id: BoundaryId(2),
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::SetBoundary(
                NodeId(1),
                Side::South,
                Boundary {
                    id: BoundaryId(3),
                    kind: BoundaryKind::Wall,
                },
            ),
        ],
    );
    let expected = [
        (FillMode::Contiguous, vec![cells[4], cells[5]]),
        (FillMode::BoundaryAware, cells[2..].to_vec()),
        (FillMode::AllMatching, vec![cells[5]]),
    ];
    for (mode, remaining) in expected {
        editor.fill_mode = mode;
        assert!(editor.fill(at(0, 0)).unwrap());
        assert_eq!(floors(&editor), remaining.into_iter().collect());
        assert!(editor.undo());
        assert_eq!(floors(&editor), cells.into_iter().collect());
        assert!(!editor.can_undo());
        assert!(editor.redo());
        assert!(editor.undo());
    }
}

fn ring(x: i32, z: i32, width: i32, height: i32, level: i16) -> impl Iterator<Item = Cell> {
    (x..x + width)
        .flat_map(move |x| [Cell::new(x, z - 1, level), Cell::new(x, z + height, level)])
        .chain(
            (z..z + height)
                .flat_map(move |z| [Cell::new(x - 1, z, level), Cell::new(x + width, z, level)]),
        )
}

#[test]
fn empty_fill_crosses_rows_inside_a_floor_enclosure() {
    let dir = TestDir::new();
    let rim: Vec<_> = ring(-2, -1, 2, 2, 0).collect();
    let mut editor = session(&dir, &rim);
    assert!(editor.fill(at(-2, -1)).unwrap());
    let interior = [-2, -1]
        .into_iter()
        .flat_map(|x| [-1, 0].into_iter().map(move |z| Cell::new(x, z, 0)));
    assert_eq!(
        floors(&editor),
        rim.iter().copied().chain(interior).collect()
    );
    assert!(editor.undo());
    assert_eq!(floors(&editor), rim.into_iter().collect());
    assert!(!editor.can_undo());
}

#[test]
fn empty_fill_refuses_a_leak_inside_sparse_map_bounds_and_preserves_redo() {
    let dir = TestDir::new();
    let mut cells: Vec<_> = ring(0, 0, 2, 2, 0)
        .filter(|cell| *cell != Cell::new(2, 1, 0))
        .collect();
    cells.extend([
        Cell::new(2, 1, 1),
        Cell::new(1_000_000_000, 1, 0),
        Cell::new(-1_000_000_000, 5, 0),
    ]);
    let mut editor = session(&dir, &cells);
    assert!(click(&mut editor, Tool::Floor, at(2, 1)));
    assert!(editor.undo());
    for mode in [
        FillMode::Contiguous,
        FillMode::BoundaryAware,
        FillMode::AllMatching,
    ] {
        editor.fill_mode = mode;
        assert!(matches!(editor.fill(at(0, 0)), Err(FillError::Unenclosed)));
        assert_eq!(editor.rejection(), None);
        assert_eq!(floors(&editor), cells.iter().copied().collect());
        assert_eq!(editor.revision(), 0);
        assert!(editor.can_redo());
    }
}

#[test]
fn an_exhausted_fill_reports_the_seed_and_keeps_the_uncommitted_ids_free() {
    let dir = TestDir::new();
    let rim: Vec<_> = ring(2, 4, 2, 1, -3).collect();
    let mut editor = session_with(
        &dir,
        &rim,
        &[Edit::Paint(NodeId(u64::MAX - 1), Cell::new(-8, -8, -3))],
    );
    let Err(FillError::Edit(error)) = editor.fill(at(3, 4)) else {
        panic!("two floors need two IDs");
    };
    assert_eq!(error, MapEditError::Edit(EditError::IdExhausted));
    assert_eq!(
        editor.rejection(),
        Some(Rejection {
            error,
            target: RejectionTarget::Cell(Cell::new(3, 4, -3)),
        })
    );
    assert_eq!(
        editor.map().dungeon().next_node_id(),
        Some(NodeId(u64::MAX))
    );
    assert!(!editor.unsaved());
    assert!(click(&mut editor, Tool::Floor, at(2, 4)));
    assert_eq!(editor.rejection(), None);
}

#[test]
fn all_matching_empty_fill_paints_only_enclosed_pockets() {
    let dir = TestDir::new();
    let rims: Vec<_> = ring(0, 0, 1, 1, 0)
        .chain(ring(5, 0, 2, 1, 0))
        .chain(ring(9, 0, 1, 1, 1))
        .collect();
    let mut editor = session(&dir, &rims);
    editor.fill_mode = FillMode::AllMatching;
    assert!(matches!(editor.fill(at(3, 0)), Err(FillError::Unenclosed)));
    assert!(editor.fill(at(0, 0)).unwrap());
    let pockets = [Cell::new(0, 0, 0), Cell::new(5, 0, 0), Cell::new(6, 0, 0)];
    assert_eq!(
        floors(&editor),
        rims.iter().copied().chain(pockets).collect()
    );
    assert!(editor.undo());
    assert_eq!(floors(&editor), rims.into_iter().collect());
}

#[test]
fn fill_refuses_elevations_outside_the_editor_range() {
    let dir = TestDir::new();
    let cells = [Cell::new(0, 0, -13), Cell::new(0, 0, 13)];
    let mut editor = session(&dir, &cells);
    for level in [-13, 13] {
        editor.elevation = Elevation::from_level(level);
        assert!(matches!(editor.fill(at(0, 0)), Err(FillError::Elevation)));
    }
    assert_eq!(floors(&editor), cells.into_iter().collect());
    assert!(!editor.can_undo());
}

#[test]
fn diagnostics_keep_link_order_and_report_a_blocked_floor_even_after_moving_the_start() {
    use bdrpg::layout::SurfaceRef;
    use bdrpg::navigation::{LinkId, Obstruction, Traversal};
    use editor_model::Diagnostic::*;

    let dir = TestDir::new();
    let gate = Boundary {
        id: BoundaryId(9),
        kind: BoundaryKind::Door,
    };
    let gate_edge = Cell::new(0, 0, 0).edge(Side::East);
    let via = Some((gate_edge, gate.id));
    let wall = Boundary {
        id: BoundaryId(10),
        kind: BoundaryKind::Wall,
    };
    let wall_edge = Cell::new(2, 0, 0).edge(Side::East);
    let blocked_by_wall = Obstruction::AuthoredBoundary(wall_edge, wall.id);
    let mut editor = session_with(
        &dir,
        &[
            Cell::new(0, 0, 0),
            Cell::new(1, 0, 0),
            Cell::new(0, 0, 4),
            Cell::new(2, 0, 0),
            Cell::new(2, 0, 9),
            Cell::new(3, 0, 3),
        ],
        &[
            Edit::SetBoundary(NodeId(1), Side::East, gate),
            Edit::SetBoundary(NodeId(4), Side::East, wall),
            // Nominally 1 mm too low; the own-column roof now caps the frame
            // below this lintel, leaving the ceiling as the actual blocker.
            Edit::SetDimensions(bdrpg::metrics::Dimensions {
                door_height_mm: 1799,
                ..bdrpg::metrics::Dimensions::default()
            }),
        ],
    );
    assert_eq!(editor.diagnostics().next(), Some(MissingStart));
    assert!(editor.set_start(NodeId(1)).unwrap());
    let error = editor.set_start(NodeId(99)).unwrap_err();
    let ceiling = Obstruction::Surface(SurfaceRef::Floor(NodeId(3)));
    let expected = [
        Rejected(Rejection {
            error,
            target: RejectionTarget::Map,
        }),
        BlockedStart(NodeId(1), ceiling),
        BlockedLink {
            id: LinkId::Neighbor(NodeId(1), NodeId(2)),
            cause: ceiling,
            via,
        },
        BlockedLink {
            id: LinkId::Neighbor(NodeId(2), NodeId(1)),
            cause: ceiling,
            via,
        },
        // The distinct asymmetric .30/.90 link has no door via, but clips
        // the lower Wall. The unrelated lower exit remains usable.
        BlockedLink {
            id: LinkId::Neighbor(NodeId(5), NodeId(6)),
            cause: blocked_by_wall,
            via: None,
        },
        BlockedLink {
            id: LinkId::Neighbor(NodeId(6), NodeId(5)),
            cause: blocked_by_wall,
            via: None,
        },
        ObstructedFloor(NodeId(1), ceiling),
    ];
    assert_eq!(editor.diagnostics().collect::<Vec<_>>(), expected);
    // The old upper doorway walks now clear the capped frame. Also retain
    // an ordinary distinct lower exit after moving Start.
    for (from, to) in [(2, 3), (3, 2), (2, 4), (4, 2)] {
        assert_eq!(
            editor
                .compiled()
                .traversal(LinkId::Neighbor(NodeId(from), NodeId(to))),
            Some(&Traversal::Walk),
            "{from}->{to}"
        );
    }
    for (from, to) in [(4, 6), (6, 4)] {
        assert_eq!(
            editor
                .compiled()
                .traversal(LinkId::Neighbor(NodeId(from), NodeId(to))),
            None
        );
    }
    assert!(editor.set_start(NodeId(2)).unwrap());
    assert_eq!(editor.diagnostics().collect::<Vec<_>>(), expected[2..]);
}

#[test]
fn diagnostics_distinguish_parallel_portals_from_their_blocker_across_rejections_and_undo() {
    use bdrpg::dungeon::{Transition, TransitionId, TransitionKind};
    use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
    use bdrpg::navigation::{LinkId, Obstruction};
    use editor_model::Diagnostic::*;

    let dir = TestDir::new();
    let portal = |id| {
        Edit::AddTransition(Transition {
            id: TransitionId(id),
            from: NodeId(1),
            to: NodeId(2),
            kind: TransitionKind::Portal,
        })
    };
    let ceiling = Surface {
        min: [8, 0],
        max: [12, 4],
        level: Elevation::from_level(4),
    };
    let mut editor = session_with(
        &dir,
        &[Cell::new(0, 0, 0), Cell::new(2, 0, 0)],
        &[
            Edit::SetStart(Some(NodeId(1))),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), ceiling)),
            portal(2),
            portal(1),
        ],
    );
    let cause = Obstruction::Surface(SurfaceRef::Custom(SurfaceId(1)));
    let blocked = |id| BlockedLink {
        id: LinkId::Transition(TransitionId(id)),
        cause,
        via: None,
    };
    let expected = [blocked(1), blocked(2), ObstructedFloor(NodeId(2), cause)];
    for missing in [NodeId(3), NodeId(4)] {
        let error = MapEditError::Edit(EditError::MissingNode(missing));
        assert_eq!(editor.set_start(missing), Err(error));
        assert_eq!(editor.revision(), 0);
        let mut problems = editor.diagnostics();
        assert_eq!(
            problems.next(),
            Some(Rejected(Rejection {
                error,
                target: RejectionTarget::Map,
            }))
        );
        assert_eq!(problems.collect::<Vec<_>>(), expected);
    }
    assert!(click(&mut editor, Tool::Erase, at(2, 0)));
    assert_eq!(editor.revision(), 1);
    assert_eq!(editor.diagnostics().next(), None);
    assert!(editor.undo());
    assert_eq!(editor.revision(), 0);
    assert_eq!(editor.diagnostics().collect::<Vec<_>>(), expected);
}

#[test]
fn wall_height_apply_is_map_local_undoable_and_reopens_in_v2() {
    let dir = TestDir::new();
    let mut session = session_with(
        &dir,
        &[Cell::new(0, 0, 0)],
        &[Edit::SetStart(Some(NodeId(1)))],
    );
    let edited = session.map_id();
    let other = session.add_map("Other").unwrap();
    let before = session.map().dungeon().dimensions();
    let revision = session.revision();
    assert!(!session.set_wall_height(other, 3500).unwrap());
    assert!(!session.set_wall_height(edited, 3000).unwrap());
    assert!(matches!(
        session.set_wall_height(edited, before.door_height_mm),
        Err(MapEditError::Edit(EditError::InvalidDimensions(_)))
    ));
    assert_eq!(session.revision(), revision);
    assert!(!session.can_undo());

    assert!(session.set_wall_height(edited, 3500).unwrap());
    assert_eq!(
        session.map().dungeon().dimensions(),
        bdrpg::metrics::Dimensions {
            wall_height_mm: 3500,
            ..before
        }
    );
    assert_eq!(session.map().dungeon().start(), Some(NodeId(1)));
    assert_eq!(
        session.project().maps()[&other].dungeon().dimensions(),
        before
    );
    assert!(session.undo());
    assert_eq!(session.map().dungeon().dimensions(), before);
    assert!(!session.can_undo());
    assert!(session.redo());
    session.save().unwrap();
    let reopened = Session::open(&dir.0, Some(edited)).unwrap();
    assert_eq!(reopened.map().dungeon().dimensions().wall_height_mm, 3500);
    assert_eq!(
        reopened.project().maps()[&other].dungeon().dimensions(),
        before
    );
}

#[test]
fn wall_height_recompiles_all_stored_walls_without_changing_door_aperture() {
    let dir = TestDir::new();
    let cell = Cell::new(0, 0, 0);
    let mut session = Session::create(&dir.0).unwrap();
    assert!(click(&mut session, Tool::Floor, at(cell.x, cell.z)));
    // Keep two automatically placed Walls, replace one with a manual Wall,
    // and convert another to a Door; all use the same compiled record path.
    assert!(click(&mut session, Tool::Clear, (0.9, 0.5)));
    assert!(click(&mut session, Tool::Wall, (0.9, 0.5)));
    assert!(click(&mut session, Tool::Door, (0.1, 0.5)));
    let prior = session.compiled().boundaries().to_vec();
    assert_eq!(prior.len(), 4);
    let door = prior
        .iter()
        .find(|p| p.boundary.kind == BoundaryKind::Door)
        .unwrap();
    assert_eq!(door.blocks[2].min[1], 2.2);
    assert!(session.set_wall_height(session.map_id(), 3500).unwrap());
    assert_eq!(session.compiled().boundaries().len(), prior.len());
    for (before, after) in prior.iter().zip(session.compiled().boundaries()) {
        assert_eq!((after.edge, after.boundary), (before.edge, before.boundary));
        assert_eq!(after.blocks.len(), before.blocks.len());
        for (before, after) in before.blocks.iter().zip(&after.blocks) {
            assert_eq!(after.min, before.min);
            assert_eq!(after.max, [before.max[0], 3.5, before.max[2]]);
        }
    }
}
