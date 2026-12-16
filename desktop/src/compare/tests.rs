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
fn bands_round_half_away_from_zero_like_elevations_even_out_of_range() {
    for tenths in Elevation::MIN_TENTHS..=Elevation::MAX_TENTHS {
        assert_eq!(
            band(tenths),
            i32::from(at(tenths).rounded_level()),
            "{tenths}"
        );
    }
    assert_eq!(
        band(Elevation::MAX_TENTHS + 15),
        band(Elevation::MAX_TENTHS) + 2
    );
    assert_eq!(
        band(Elevation::MIN_TENTHS - 15),
        band(Elevation::MIN_TENTHS) - 2
    );
}

#[test]
fn following_draws_the_exact_heights_that_land_on_the_active_band() {
    let mut settings = Settings::new(MapId(2));
    // Without an offset, band 4 is 3.5 up to 4.4.
    let shown = |s: &Settings| {
        (25..=55)
            .filter(|&t| s.filter(4).shows(at(t)))
            .collect::<Vec<_>>()
    };
    assert_eq!(shown(&settings), (35..=44).collect::<Vec<_>>());
    // Lifted by 2.5, the reference's 1.0 to 1.9 lands on 3.5 to 4.4.
    settings.offset.height_tenths = 25;
    assert_eq!(shown(&settings), Vec::<i32>::new());
    assert_eq!(
        (0..=30)
            .filter(|&t| settings.filter(4).shows(at(t)))
            .collect::<Vec<_>>(),
        (10..=19).collect::<Vec<_>>()
    );
    // Lowered: the reference's 6.5 to 7.4 lands on band 4.
    settings.offset.height_tenths = -30;
    assert_eq!(
        (50..=80)
            .filter(|&t| settings.filter(4).shows(at(t)))
            .collect::<Vec<_>>(),
        (65..=74).collect::<Vec<_>>()
    );
}

#[test]
fn a_fixed_band_ignores_the_active_band_and_the_height_offset() {
    let mut settings = Settings::new(MapId(2));
    settings.band = Band::Fixed(-1);
    settings.offset.height_tenths = 37;
    for active in [-3, 0, 9] {
        let filter = settings.filter(active);
        assert_eq!(
            (-30..=10)
                .filter(|&t| filter.shows(at(t)))
                .collect::<Vec<_>>(),
            (-14..=-5).collect::<Vec<_>>()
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
    s.band = Band::Fixed(2);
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

#[test]
fn floors_merge_into_row_runs_with_one_outline_around_the_footprint() {
    // An L: three across, then one below the west end.
    let map = map(
        &[cell(0, 0, 0), cell(1, 0, 0), cell(2, 0, 0), cell(0, 1, 0)],
        &[],
    );
    let plan = plan(&map, Settings::new(MapId(2)).filter(0), false);
    assert_eq!(
        plan.floors,
        [
            Rect::from_min_max(pos2(0., 0.), pos2(3., 1.)),
            Rect::from_min_max(pos2(0., 1.), pos2(1., 2.)),
        ]
    );
    let mut outline: Vec<_> = plan
        .outline
        .iter()
        .map(|(a, b)| [a.x, a.y, b.x, b.y])
        .collect();
    outline.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(
        outline,
        [
            [0., 0., 0., 2.],
            [0., 0., 3., 0.],
            [0., 2., 1., 2.],
            [1., 1., 1., 2.],
            [1., 1., 3., 1.],
            [3., 0., 3., 1.],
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
            cell(0, 0, 40),
            cell(1, 0, 45),
            cell(2, 0, 30),
        ],
        &[
            Edit::SetBoundary(NodeId(1), Side::North, wall(1)),
            Edit::SetBoundary(NodeId(2), Side::North, wall(2)),
        ],
    );
    let filter = Settings::new(MapId(2)).filter(4);
    let plan = plan(&map, filter, false);
    // 4.0 and 4.5 are band 4 and 5; only the floor at 4.0 is drawn, over the one below it.
    assert_eq!(plan.exact, BTreeSet::from([40]));
    assert_eq!(
        plan.floors,
        [Rect::from_min_max(pos2(0., 0.), pos2(1., 1.))]
    );
    assert_eq!(plan.lines, [(cell(0, 0, 40).edge(Side::North), Line::Wall)]);
    // Lowered by 3.5, 4.0 lands on 0.5, which is band 1, and 4.5 lands on 1.0.
    let mut lowered = Settings::new(MapId(2));
    lowered.offset.height_tenths = -35;
    let plan = self::plan(&map, lowered.filter(1), false);
    assert_eq!(plan.exact, BTreeSet::from([40, 45]));
    assert_eq!(
        plan.floors,
        [Rect::from_min_max(pos2(0., 0.), pos2(2., 1.))]
    );
    // Lowered by 4.0, only 3.6 to 4.4 land on band 0, so not 3.0 or 4.5.
    lowered.offset.height_tenths = -40;
    assert_eq!(
        self::plan(&map, lowered.filter(0), false).exact,
        BTreeSet::from([40])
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
        &[cell(0, 0, 0), cell(1, 0, 0), cell(2, 0, 10), cell(0, 1, 0)],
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
    assert_eq!(plan.floors[0].width(), 1.);
    plan.rebuild((MapId(2), 8, Some(Filter::Fixed(0)), false), &two);
    assert_eq!(plan.floors[0].width(), 2.);
    // Unsupported units leave nothing to draw.
    plan.rebuild((MapId(2), 8, None, false), &two);
    assert!(plan.floors.is_empty() && plan.outline.is_empty() && plan.exact.is_empty());
}

#[test]
fn heights_and_numbers_print_the_way_the_controls_show_them() {
    assert_eq!(tenths(0), "0");
    assert_eq!(tenths(25), "+2.5");
    assert_eq!(tenths(-40), "-4");
    assert_eq!(tenths(-5), "-0.5");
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
    assert_eq!(Band::Fixed(99).clamped(), Band::Fixed(12));
    assert_eq!(Band::Fixed(-40).clamped(), Band::Fixed(-12));
    assert_eq!(Band::Fixed(3).clamped(), Band::Fixed(3));
    assert_eq!(Band::Follow.clamped(), Band::Follow);
}
