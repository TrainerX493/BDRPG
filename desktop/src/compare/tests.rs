use super::*;
use bdrpg::dungeon::NodeId;
use bdrpg::dungeon::{Boundary, BoundaryId, Edit};

fn at(tenths: i32) -> Elevation {
    Elevation::from_tenths(tenths).unwrap()
}

fn cell(x: i32, z: i32, tenths: i32) -> Cell {
    Cell {
        x,
        z,
        level: at(tenths),
    }
}

/// Floors at the given cells, numbered in order, with exterior walls on.
fn map(cells: &[Cell], more: &[Edit]) -> Dungeon {
    let mut edits = vec![Edit::SetExteriorWalls(true)];
    edits.extend(
        cells
            .iter()
            .enumerate()
            .map(|(i, &c)| Edit::Paint(NodeId(i as u64 + 1), c)),
    );
    edits.extend_from_slice(more);
    Dungeon::default().edited(&edits).unwrap()
}

fn plan(map: &Dungeon, filter: Filter, generated: bool) -> Plan {
    let mut plan = Plan::default();
    plan.rebuild((MapId(2), 1, Some(filter), generated), map);
    plan
}

#[test]
fn whole_bands_obey_the_signed_half_open_interval_even_out_of_range() {
    for (ticks, expected) in [
        (-151, -2),
        (-150, -2),
        (-149, -1),
        (-60, -1),
        (-51, -1),
        (-50, -1),
        (-49, 0),
        (0, 0),
        (49, 0),
        (50, 0),
        (51, 1),
        (60, 1),
        (149, 1),
        (150, 1),
        (151, 2),
    ] {
        assert_eq!(view_band(at(ticks)), expected, "{ticks}");
    }
    let interval = |ticks: i64, band: i64| {
        // An independent oracle based on the interval, not the division that
        // implements it. Widen so testing a signed extreme cannot overflow.
        let center = i128::from(band) * 100;
        let h = i128::from(ticks);
        assert!(center - 50 < h && h <= center + 50, "{ticks} in {band}");
    };
    for ticks in Elevation::MIN_TENTHS..=Elevation::MAX_TENTHS {
        let band = i64::from(view_band(at(ticks)));
        interval(i64::from(ticks), band);
    }
    for ticks in [
        i64::MIN,
        i64::MAX,
        i64::from(Elevation::MAX_TENTHS) + i64::from(MAX_HEIGHT_TENTHS),
        i64::from(Elevation::MIN_TENTHS) - i64::from(MAX_HEIGHT_TENTHS),
    ] {
        interval(ticks, band_at_ticks(ticks));
    }
    assert_eq!(editable_bands(), -1..=1);
}

#[test]
fn following_draws_the_exact_heights_that_land_on_the_active_band() {
    let mut settings = Settings::new(MapId(2));
    let shown = |s: &Settings, active, from, to| {
        (from..=to)
            .filter(|&t| s.filter(active).shows(at(t)))
            .collect::<Vec<_>>()
    };
    // Band 1 is 0.51 through 1.50, including read-only heights.
    assert_eq!(shown(&settings, 1, 25, 175), (51..=150).collect::<Vec<_>>());
    // An exact fractional offset can split a reference's own band.
    settings.offset.height_tenths = 25;
    assert_eq!(shown(&settings, 1, 0, 150), (26..=125).collect::<Vec<_>>());
    // The same half-boundary convention on the negative side, after lowering.
    settings.offset.height_tenths = -30;
    assert_eq!(
        shown(&settings, -1, -150, 0),
        (-119..=-20).collect::<Vec<_>>()
    );

    // A translated height may be beyond stored Elevation; do not clamp or
    // wrap it before testing the active band's exact interval.
    settings.offset.height_tenths = MAX_HEIGHT_TENTHS;
    assert!(!settings
        .filter(view_band(at(Elevation::MAX_TENTHS)))
        .shows(at(Elevation::MAX_TENTHS)));
    assert!(settings
        .filter(view_band(at(Elevation::MAX_TENTHS)))
        .shows(at(Elevation::MIN_TENTHS)));
}

#[test]
fn a_fixed_band_ignores_the_active_band_and_the_height_offset() {
    let mut settings = Settings::new(MapId(2));
    settings.band = Band::Fixed(-1);
    settings.offset.height_tenths = 37;
    for active in [-3, 0, 9] {
        let filter = settings.filter(active);
        assert_eq!(
            (-180..=10)
                .filter(|&t| filter.shows(at(t)))
                .collect::<Vec<_>>(),
            (-149..=-50).collect::<Vec<_>>()
        );
    }
}

#[test]
fn different_cell_widths_or_elevation_steps_are_reported_not_drawn() {
    let base = Dimensions::default();
    assert_eq!(units(base, base), Ok(()));
    // Only the two that place geometry on the plan matter.
    let taller = Dimensions {
        wall_height_mm: base.wall_height_mm + 500,
        door_width_mm: base.door_width_mm + 100,
        ..base
    };
    assert_eq!(units(base, taller), Ok(()));
    let wide = Dimensions {
        cell_mm: 3000,
        ..base
    };
    assert_eq!(units(base, wide), Err(Unsupported::CellWidth(2000, 3000)));
    let steep = Dimensions {
        elevation_mm: 300,
        ..base
    };
    assert_eq!(
        units(steep, base),
        Err(Unsupported::ElevationStep(300, 250))
    );
    assert_eq!(
        Unsupported::CellWidth(2000, 3000).to_string(),
        "its cells are 3000 mm wide and this map's are 2000 mm"
    );
}

#[test]
fn choosing_a_new_reference_resets_alignment_but_keeps_display_choices() {
    let mut comparisons = Comparisons::default();
    assert!(!comparisons.set_reference(MapId(1), MapId(1)));
    assert_eq!(comparisons.get(MapId(1)), None);
    assert!(comparisons.set_reference(MapId(1), MapId(2)));
    assert_eq!(comparisons.get(MapId(1)), Some(&Settings::new(MapId(2))));
    let s = comparisons.get_mut(MapId(1)).unwrap();
    s.opacity = 80;
    s.outline_only = true;
    s.visible = false;
    s.offset = Offset {
        x: 3,
        z: -2,
        height_tenths: 5,
    };
    s.band = Band::Fixed(1);
    let kept = *s;
    // Choosing the same reference again changes nothing.
    assert!(comparisons.set_reference(MapId(1), MapId(2)));
    assert_eq!(comparisons.get(MapId(1)), Some(&kept));
    assert!(comparisons.set_reference(MapId(1), MapId(3)));
    assert_eq!(
        comparisons.get(MapId(1)),
        Some(&Settings {
            reference: MapId(3),
            visible: true,
            offset: Offset::default(),
            band: Band::Follow,
            ..kept
        })
    );
    // Each active map has its own.
    assert_eq!(comparisons.get(MapId(3)), None);
    assert_eq!(
        comparisons.remove(MapId(1)).map(|s| s.reference),
        Some(MapId(3))
    );
    assert_eq!(comparisons.get(MapId(1)), None);
}

#[test]
fn offsets_clamp_to_the_drawable_range() {
    let far = Offset {
        x: i32::MAX,
        z: i32::MIN,
        height_tenths: i32::MIN,
    };
    assert_eq!(
        far.clamped(),
        Offset {
            x: MAX_OFFSET_CELLS,
            z: -MAX_OFFSET_CELLS,
            height_tenths: -MAX_HEIGHT_TENTHS,
        }
    );
}

#[test]
fn pruning_forgets_comparisons_with_a_deleted_map_and_names_the_active_ones() {
    let mut project = Project::default();
    let a = project.add_map("A".into(), Dungeon::default()).unwrap();
    let b = project.add_map("B".into(), Dungeon::default()).unwrap();
    let c = project.add_map("C".into(), Dungeon::default()).unwrap();
    let mut comparisons = Comparisons::default();
    comparisons.set_reference(a, b);
    comparisons.set_reference(b, c);
    comparisons.set_reference(c, a);
    assert_eq!(comparisons.prune(&project, a), None);
    project.remove_map(b).unwrap();
    // A compared with B, and B compared with C: both go. C's reference is still here.
    assert_eq!(comparisons.prune(&project, a), Some(b));
    assert_eq!(comparisons.get(a), None);
    assert_eq!(comparisons.get(b), None);
    assert_eq!(comparisons.get(c).map(|s| s.reference), Some(a));
    // Reported once: the next frame has nothing left to prune.
    assert_eq!(comparisons.prune(&project, a), None);
}

fn draw_capacity(plan: &Plan) -> [usize; 3] {
    [
        plan.floors.capacity(),
        plan.outline.capacity(),
        plan.lines.capacity(),
    ]
}

#[test]
fn stopping_the_last_comparison_releases_the_cache_but_a_hidden_sharer_keeps_it() {
    let (first, hidden, reference) = (MapId(1), MapId(2), MapId(3));
    let mut comparisons = Comparisons::default();
    assert!(comparisons.set_reference(first, reference));
    assert!(comparisons.set_reference(hidden, reference));
    comparisons.get_mut(hidden).unwrap().visible = false;
    let dungeon = map(&[cell(0, 0, 0)], &[]);
    let key = (reference, 7, Some(Filter::Fixed(0)), true);
    comparisons.plan.rebuild(key, &dungeon);
    let capacity = draw_capacity(&comparisons.plan);
    assert!(capacity.into_iter().all(|size| size > 0));
    let walls = comparisons.plan.generated.as_ref().unwrap().edges.clone();
    assert!(!walls.is_empty());

    assert_eq!(comparisons.remove(first).unwrap().reference, reference);
    assert_eq!(comparisons.plan.key, Some(key));
    assert_eq!(draw_capacity(&comparisons.plan), capacity);
    assert_eq!(comparisons.plan.generated.as_ref().unwrap().edges, walls);

    assert!(!comparisons.remove(hidden).unwrap().visible);
    assert!(comparisons.plan.key.is_none());
    assert_eq!(draw_capacity(&comparisons.plan), [0; 3]);
    assert!(comparisons.plan.exact.is_empty());
    assert!(comparisons.plan.generated.is_none());
}

#[test]
fn replacement_and_pruning_release_only_the_unreferenced_cache() {
    let mut project = Project::default();
    let [a, b, c, d] = ["A", "B", "C", "D"].map(|name| {
        project
            .add_map(name.into(), map(&[cell(0, 0, 0)], &[]))
            .unwrap()
    });
    let mut comparisons = Comparisons::default();
    assert!(comparisons.set_reference(a, b));
    assert!(comparisons.set_reference(d, c));
    let band = Some(Filter::Fixed(0));
    comparisons
        .plan
        .rebuild((b, 1, band, true), project.maps()[&b].dungeon());
    comparisons
        .plan
        .rebuild((c, 1, band, false), project.maps()[&c].dungeon());
    assert_eq!(comparisons.plan.key.map(|key| key.0), Some(c));
    assert_eq!(comparisons.plan.generated.as_ref().unwrap().key, (b, 1));

    assert!(comparisons.set_reference(d, a));
    assert!(comparisons.plan.key.is_none());
    assert_eq!(draw_capacity(&comparisons.plan), [0; 3]);
    assert_eq!(comparisons.plan.generated.as_ref().unwrap().key, (b, 1));

    let key = (a, 1, band, false);
    comparisons.plan.rebuild(key, project.maps()[&a].dungeon());
    assert!(!comparisons.plan.floors.is_empty());
    project.remove_map(b).unwrap();
    // A's settings are pruned even though the active comparison (D's) remains.
    assert_eq!(comparisons.prune(&project, d), None);
    assert!(comparisons.get(a).is_none());
    assert_eq!(
        comparisons.get(d).map(|settings| settings.reference),
        Some(a)
    );
    assert!(comparisons.plan.generated.is_none());
    assert_eq!(comparisons.plan.key, Some(key));
    assert!(!comparisons.plan.floors.is_empty());
}

#[test]
fn floors_merge_into_row_runs_with_one_outline_around_the_footprint() {
    // An L: three across, then one below the west end.
    let map = map(
        &[cell(0, 0, 0), cell(1, 0, 0), cell(2, 0, 0), cell(0, 1, 0)],
        &[],
    );
    let plan = plan(&map, Settings::new(MapId(2)).filter(0), false);
    assert_eq!(plan.floors, [[[0, 0], [3, 1]], [[0, 1], [1, 2]],]);
    let mut outline = plan.outline;
    outline.sort_unstable();
    assert_eq!(
        outline,
        [
            [[0, 0], [0, 2]],
            [[0, 0], [3, 0]],
            [[0, 2], [1, 2]],
            [[1, 1], [1, 2]],
            [[1, 1], [3, 1]],
            [[3, 0], [3, 1]],
        ]
    );
    assert_eq!(plan.exact, BTreeSet::from([0]));
}

#[test]
fn only_floors_and_boundaries_at_the_filtered_heights_are_drawn() {
    let wall = |id| Boundary {
        id: BoundaryId(id),
        kind: BoundaryKind::Wall,
    };
    let map = map(
        &[
            cell(0, 0, 0),
            cell(0, 0, 100),
            cell(1, 0, 150),
            cell(2, 0, 151),
            cell(3, 0, 50),
        ],
        &[
            Edit::SetBoundary(NodeId(1), Side::North, wall(1)),
            Edit::SetBoundary(NodeId(2), Side::North, wall(2)),
            Edit::SetBoundary(NodeId(4), Side::North, wall(3)),
        ],
    );
    let filter = Settings::new(MapId(2)).filter(1);
    let plan = plan(&map, filter, false);
    // 1.00 and 1.50 share band 1, but 1.51 and 0.50 do not.
    assert_eq!(plan.exact, BTreeSet::from([100, 150]));
    assert_eq!(plan.floors, [[[0, 0], [2, 1]]]);
    assert_eq!(
        plan.lines,
        [(cell(0, 0, 100).edge(Side::North), Line::Wall)]
    );
    // Lowering by 0.50 puts 1.00 in band 0, but 1.50 and 1.51 in band 1.
    let mut lowered = Settings::new(MapId(2));
    lowered.offset.height_tenths = -50;
    let plan = self::plan(&map, lowered.filter(1), false);
    assert_eq!(plan.exact, BTreeSet::from([150, 151]));
    assert_eq!(plan.floors, [[[1, 0], [3, 1]]]);
    assert_eq!(
        plan.lines,
        [(cell(2, 0, 151).edge(Side::North), Line::Wall)]
    );
    // Lowering by 1.00 puts 1.00 and 1.50 in band 0, not 1.51 or 0.50.
    lowered.offset.height_tenths = -100;
    assert_eq!(
        self::plan(&map, lowered.filter(0), false).exact,
        BTreeSet::from([100, 150])
    );
}

#[test]
fn generated_walls_match_compile_and_give_way_to_authored_boundaries() {
    let door = Boundary {
        id: BoundaryId(1),
        kind: BoundaryKind::Door,
    };
    let opening = Boundary {
        id: BoundaryId(2),
        kind: BoundaryKind::Opening,
    };
    // Two rooms a step apart, with a door on one outer side and an opening between them.
    let map = map(
        &[cell(0, 0, 0), cell(1, 0, 0), cell(2, 0, 51), cell(0, 1, 0)],
        &[
            Edit::SetBoundary(NodeId(1), Side::West, door),
            Edit::SetBoundary(NodeId(2), Side::East, opening),
        ],
    );
    let filter = Filter::Fixed(0);
    let with = plan(&map, filter, true);
    let generated: Vec<Edge> = with
        .lines
        .iter()
        .filter(|(_, line)| *line == Line::Generated)
        .map(|&(edge, _)| edge)
        .collect();
    let mut compiled: Vec<Edge> = map
        .compile()
        .generated_walls()
        .keys()
        .copied()
        .filter(|edge| filter.shows(edge.level()))
        .collect();
    compiled.sort_unstable();
    let mut sorted = generated.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, compiled);
    assert!(!generated.is_empty());
    assert!(with
        .lines
        .contains(&(cell(0, 0, 0).edge(Side::West), Line::Door)));
    assert!(!generated.contains(&cell(0, 0, 0).edge(Side::West)));
    // Each drawn side once.
    let mut ends: Vec<_> = with.lines.iter().map(|(e, _)| e.endpoints()).collect();
    let all = ends.len();
    ends.sort_unstable();
    ends.dedup();
    assert_eq!(ends.len(), all);
    // Hidden generated walls, or exterior walls off, draw none.
    let without = plan(&map, filter, false);
    assert!(without.lines.iter().all(|(_, l)| *l != Line::Generated));
    let off = map.edited(&[Edit::SetExteriorWalls(false)]).unwrap();
    assert!(plan(&off, filter, true)
        .lines
        .iter()
        .all(|(_, l)| *l != Line::Generated));
}

#[test]
fn the_plan_rebuilds_only_when_its_key_changes() {
    let one = map(&[cell(0, 0, 0)], &[]);
    let two = map(&[cell(0, 0, 0), cell(1, 0, 0)], &[]);
    let mut plan = Plan::default();
    let key = (MapId(2), 7, Some(Filter::Fixed(0)), false);
    plan.rebuild(key, &one);
    assert_eq!(plan.floors.len(), 1);
    // Same key: the cache stands, even though the map passed in differs.
    plan.rebuild(key, &two);
    assert_eq!(plan.floors[0], [[0, 0], [1, 1]]);
    plan.rebuild((MapId(2), 8, Some(Filter::Fixed(0)), false), &two);
    assert_eq!(plan.floors[0], [[0, 0], [2, 1]]);
    // Unsupported units leave nothing to draw.
    plan.rebuild((MapId(2), 8, None, false), &two);
    assert!(plan.floors.is_empty() && plan.outline.is_empty() && plan.exact.is_empty());
}

#[test]
fn heights_and_numbers_print_the_way_the_controls_show_them() {
    assert_eq!(display_ticks(0), "0");
    assert_eq!(display_ticks(25), "+0.25");
    assert_eq!(display_ticks(-40), "-0.4");
    assert_eq!(display_ticks(-5), "-0.05");
}

#[test]
fn offsets_parse_whole_cells_and_heights_with_one_decimal_place() {
    let offset = |x, z, height_tenths| Offset {
        x,
        z,
        height_tenths,
    };
    assert_eq!(parse_offset("3,-2,2.5"), Some(offset(3, -2, 25)));
    assert_eq!(parse_offset("0,0,-4"), Some(offset(0, 0, -40)));
    assert_eq!(parse_offset(" -1 , 7 , +0.5 "), Some(offset(-1, 7, 5)));
    assert_eq!(parse_offset("0,0,-0.5"), Some(offset(0, 0, -5)));
    for bad in [
        "",
        "1,2",
        "1,2,3,4",
        "1.5,0,0",
        "0,0,0.25",
        "0,0,.5",
        "0,0,1.",
        "0,0,1e1",
        "0,0,NaN",
        "100001,0,0",
        "0,0,99999999",
    ] {
        assert_eq!(parse_offset(bad), None, "{bad}");
    }
}

#[test]
fn a_fixed_band_is_kept_to_the_editable_levels() {
    assert_eq!(Band::Fixed(99).clamped(), Band::Fixed(1));
    assert_eq!(Band::Fixed(-40).clamped(), Band::Fixed(-1));
    assert_eq!(Band::Fixed(0).clamped(), Band::Fixed(0));
    assert_eq!(Band::Follow.clamped(), Band::Follow);
}

#[test]
fn outlines_keep_canonical_endpoints_and_hatch_parity_at_map_extent() {
    let hi = i32::MAX;
    let cell = cell(hi, hi, 0);
    let built = plan(&map(&[cell], &[]), Settings::new(MapId(2)).filter(0), false);
    let mut found = built.outline;
    found.sort_unstable();
    let mut expected = Side::ALL.map(|side| cell.edge(side).endpoints());
    expected.sort_unstable();
    assert_eq!(found, expected);
    let hi = i64::from(hi);
    assert_eq!(
        hatch_columns(hi - 4, hi + 1, hi).collect::<Vec<_>>(),
        [hi - 4, hi - 2, hi]
    );
}

#[test]
fn visible_outline_dashes_keep_their_phase_when_clipped() {
    let (a, b) = (pos2(0., 0.), pos2(80., 0.));
    let clip = Rect::from_min_max(pos2(21., -2.), pos2(43., 2.));
    let mut full = Mesh::default();
    let mut partial = Mesh::default();
    dashed(&mut full, a, b, 2., INK, 32.);
    dashed_in(&mut partial, a, b, 2., INK, 32., Some(clip));
    let inside = |mesh: &Mesh| {
        mesh.vertices
            .iter()
            .map(|v| v.pos.x)
            .filter(|x| (21. ..=43.).contains(x))
            .collect::<Vec<_>>()
    };
    assert_eq!(inside(&partial), inside(&full));
    assert!(!inside(&partial).is_empty());
    assert!(partial.vertices.len() < full.vertices.len());
}

#[test]
fn translated_reference_uses_active_projection_without_changing_hatch_phase() {
    let source_x = (1 << 24) + 1;
    let source = cell(source_x, 1, 0);
    let active = cell(source_x - 3, 1, 0);
    let mut settings = Settings::new(MapId(2));
    settings.offset.x = -3;
    let map = map(
        &[source],
        &[Edit::SetBoundary(
            NodeId(1),
            Side::North,
            Boundary {
                id: BoundaryId(1),
                kind: BoundaryKind::Wall,
            },
        )],
    );
    let plan = plan(&map, settings.filter(0), false);
    let frame = Rect::from_min_size(Pos2::ZERO, vec2(320., 240.));
    let view = crate::canvas::View::new(vec2(active.x as f32, 1.), 40.);
    let visible = Rect::from_min_max(
        pos2((active.x - 2) as f32, 0.),
        pos2((active.x + 2) as f32, 3.),
    );
    let place = Placement::new(&settings, frame, view, visible);
    let screen = |points: [[i64; 2]; 2]| points.map(|p| place.to_screen(place.world(p)));
    let active_screen = |points: [[i64; 2]; 2]| {
        points.map(|[x, z]| view.to_screen(frame, pos2(x as f32, z as f32)))
    };
    let [run] = plan.floors.as_slice() else {
        panic!("expected one floor run")
    };
    let active_x = i64::from(active.x);
    let [[left, top], [right, bottom]] = [[active_x, 1], [active_x + 1, 2]];
    assert_eq!(screen(*run), active_screen([[left, top], [right, bottom]]));
    assert_eq!(screen(*run)[1].x - screen(*run)[0].x, 40.);
    for side in Side::ALL {
        assert!(plan
            .outline
            .iter()
            .any(|&run| screen(run) == active_screen(active.edge(side).endpoints())));
    }
    assert_eq!(
        screen(plan.lines[0].0.endpoints()),
        active_screen(active.edge(Side::North).endpoints())
    );
    assert_eq!(
        place.visible_hatches(*run).collect::<Vec<_>>(),
        [i64::from(source_x)]
    );
}
