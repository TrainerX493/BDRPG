use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{Link, LinkId, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};

fn assert_pose(actual: [f64; 3], expected_mm: [f64; 3], label: &str) {
    let expected = expected_mm.map(|mm| mm / 1000.0);
    // This only allows representation error in the public metre readback.
    // Tile identities, topology, and clearance verdicts are compared exactly.
    for (actual_axis, expected_axis) in actual.into_iter().zip(expected) {
        assert!(
            (actual_axis - expected_axis).abs() <= 1e-12,
            "{label}: expected {expected:?} m, got {actual:?} m"
        );
    }
}

#[test]
fn a_pitch_change_keeps_supported_arrival_through_a_side_landing_round_trip() {
    const TOE: NodeId = NodeId(11);
    const TURN: NodeId = NodeId(27);
    const CREST: NodeId = NodeId(43);
    const LANDING: NodeId = NodeId(61);
    const CELL_MM: u32 = 2_000;
    const LEVEL_MM: u32 = 250;
    const BODY_MM: u32 = 500;

    // A straight pair of pitches shares TURN. LANDING has the same authored
    // height as TURN but is flat, so the supported feet are not level.
    let authored = [
        (TOE, 0, 0, 0),
        (TURN, 1, 0, 6),
        (CREST, 2, 0, 10),
        (LANDING, 1, 1, 6),
    ];
    let cell = f64::from(CELL_MM);
    let half_cell = cell / 2.0;
    let half_body = f64::from(BODY_MM) / 2.0;
    let [toe_center, turn_center, crest, landing] = authored.map(|(_, x, z, tenths)| {
        [
            f64::from(x) * cell + half_cell,
            f64::from(tenths) * f64::from(LEVEL_MM) / 10.0,
            f64::from(z) * cell + half_cell,
        ]
    });
    let first_pitch = (turn_center[1] - toe_center[1]) / cell;
    let second_pitch = (crest[1] - turn_center[1]) / cell;
    // On an east-rising plane the front edge sets the support. The standing
    // footprint at TURN reaches into the second pitch, not a continuation of
    // the first one. At the crest the front edge reaches the level half.
    let toe = [
        toe_center[0],
        toe_center[1] + first_pitch * half_body,
        toe_center[2],
    ];
    let turn = [
        turn_center[0],
        turn_center[1] + second_pitch * half_body,
        turn_center[2],
    ];
    let east_break = [turn_center[0] - half_body, turn_center[1], turn_center[2]];
    let crest_level = [crest[0] - half_body, crest[1], crest[2]];
    // The sideways route keeps TURN's higher support until the trailing
    // footprint clears its south edge, then drops onto the authored slab.
    let seam = turn_center[2] + half_cell + half_body;
    let seam_high = [turn[0], turn[1], seam];
    let seam_low = [landing[0], landing[1], seam];
    let entering = [toe, east_break, turn];
    let leaving = [turn, seam_high, seam_low, landing];
    let returning = [landing, seam_low, seam_high, turn];
    let climbing = [turn, crest_level, crest];
    // These two downhill legs follow the same footprint-support geometry
    // in reverse: the uphill edge still carries the standing body.
    let descending_to_turn = [crest, crest_level, turn];
    let descending_to_toe = [turn, east_break, toe];

    let mut edits = vec![
        Edit::SetDimensions(Dimensions {
            cell_mm: CELL_MM,
            elevation_mm: LEVEL_MM,
            body_width_mm: BODY_MM,
            ..Dimensions::default()
        }),
        Edit::SetExteriorWalls(false),
    ];
    edits.extend(authored.map(|(id, x, z, tenths)| {
        Edit::Paint(
            id,
            Cell {
                x,
                z,
                level: Elevation::from_tenths(tenths).unwrap(),
            },
        )
    }));
    edits.extend([
        Edit::SetSmoothUphill(TOE, true),
        Edit::SetSmoothUphill(TURN, true),
    ]);
    let map = Dungeon::default().edited(&edits).unwrap().compile();
    assert_eq!(map.smooth_runs().len(), 2);
    for (from, to) in [(TOE, TURN), (TURN, CREST)] {
        let ramp = &map.ramps()[&(from, to)];
        assert_eq!((ramp.from, ramp.to, ramp.ascent), (from, to, Side::East));
    }
    assert!(map.graded_floor_flats(LANDING).is_none());

    let mut preview = map.try_preview_at(TOE).expect("toe is standable");
    assert_pose(map.standing_center(TOE).unwrap(), toe, "toe standing");
    let sequence = [
        (TOE, TURN, entering.as_slice()),
        (TURN, LANDING, leaving.as_slice()),
        (LANDING, TURN, returning.as_slice()),
        (TURN, CREST, climbing.as_slice()),
        (CREST, TURN, descending_to_turn.as_slice()),
        (TURN, TOE, descending_to_toe.as_slice()),
    ];
    for (from, to, expected) in sequence {
        let id = LinkId::Neighbor(from, to);
        assert_eq!(
            map.links()[&id],
            Link {
                from,
                to,
                travel: Travel::Walk
            }
        );
        assert_eq!(map.traversal(id), Some(&Traversal::Walk), "{id:?}");
        let route = map
            .walk_route(id)
            .expect("ordinary Walk has a support route");
        assert_eq!(route.points().len(), expected.len(), "{id:?}: {route:?}");
        for (i, (&actual, &point)) in route.points().iter().zip(expected).enumerate() {
            assert_pose(actual, point, &format!("{id:?} route point {i}"));
        }
        assert_eq!(preview.current(), from);
        assert!(preview.follow(id), "{id:?} must commit on the same Preview");
        assert_eq!(preview.current(), to);
        assert_pose(
            map.standing_center(to).unwrap(),
            *expected.last().unwrap(),
            &format!("{id:?} standing at arrival"),
        );
        assert!(
            map.try_preview_at(to).is_ok(),
            "{id:?}: arrival is standable"
        );
    }
}
