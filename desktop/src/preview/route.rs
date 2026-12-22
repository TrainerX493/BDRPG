//! One logical attempt per input. Only the camera interpolates between commits.
use super::Pose;
use bdrpg::dungeon::NodeId;
use bdrpg::navigation::{
    CompiledMap, FollowError, LinkId, Obstruction, Preview, Travel, Traversal,
};
use serde_json::{json, Value};

const SAMPLES: usize = 9;

pub(super) struct Step {
    pub(super) pose: Pose,
    pub(super) data: Value,
}

struct Outcome {
    verdict: &'static str,
    selected: Option<LinkId>,
    permission: Option<bool>,
    turn: i32,
}

impl Outcome {
    fn without_link(verdict: &'static str) -> Self {
        Self {
            verdict,
            selected: None,
            permission: None,
            turn: 0,
        }
    }
}

fn attempt(
    map: &CompiledMap,
    player: &mut Preview<'_>,
    input: Option<&Value>,
) -> Result<Outcome, String> {
    let Some(input) = input else {
        return Ok(Outcome::without_link("start"));
    };
    if let Some(turn) = input.as_str() {
        let turn = match turn {
            "left" => -1,
            "right" => 1,
            _ => return Err("expected a camera turn (left or right)".into()),
        };
        return Ok(Outcome {
            turn,
            ..Outcome::without_link("turned")
        });
    }
    let (target, permit) = match input {
        Value::Object(o) if o.len() == 1 => (input["deny"].as_u64(), false),
        _ => (input.as_u64(), true),
    };
    let to = NodeId(target.ok_or("expected a destination ID or {\"deny\": ID}")?);
    let from = player.current();
    let mut choices = map
        .links()
        .iter()
        .filter(|(_, link)| link.from == from && link.to == to);
    let Some((&id, _)) = choices.next() else {
        return Ok(Outcome::without_link("missing"));
    };
    if choices.next().is_some() {
        return Ok(Outcome::without_link("ambiguous"));
    }
    // A blocked link never consults runtime permission, even on a scripted denial.
    let mut permission = None;
    let verdict = match player.try_follow(id, |_| {
        permission = Some(permit);
        permit
    }) {
        Ok(()) => "moved",
        Err(FollowError::Denied) => "denied",
        Err(FollowError::Blocked(_)) => "blocked",
        Err(FollowError::AbstractStair) => "abstract_stair",
        Err(e) => return Err(format!("cannot follow the selected link: {e:?}")),
    };
    Ok(Outcome {
        verdict,
        selected: Some(id),
        permission,
        turn: 0,
    })
}

fn edge(map: &CompiledMap, id: LinkId) -> Value {
    let link = map.links()[&id];
    let mut edge = match link.travel {
        Travel::Walk => json!({"kind": "walk"}),
        Travel::Door(door) => json!({"kind": "door", "door_id": door}),
        Travel::Transition(kind) => json!({"kind": kind}),
    };
    if let LinkId::Transition(transition) = id {
        edge["transition_id"] = json!(transition);
    }
    edge["from"] = json!(link.from);
    edge["to"] = json!(link.to);
    edge
}

fn obstruction(cause: Obstruction) -> Value {
    match cause {
        Obstruction::AuthoredBoundary(edge, id) => json!({
            "kind": "boundary", "id": id, "endpoints": edge.endpoints(), "level": crate::capture::elevation(edge.level())
        }),
        Obstruction::GeneratedWall(edge) => json!({
            "kind": "generated_wall", "endpoints": edge.endpoints(), "level": crate::capture::elevation(edge.level())
        }),
        Obstruction::Surface(owner) => json!({"kind": "surface", "owner": owner}),
        Obstruction::StairTread(id) => json!({"kind": "stair_tread", "transition_id": id}),
        Obstruction::InvalidStairRun => json!({"kind": "invalid_stair_run"}),
    }
}

pub(super) fn run(map: &CompiledMap, script: &str) -> Result<Vec<Step>, String> {
    if script.len() > 4096 {
        return Err("route exceeds 4096 bytes".into());
    }
    let route: Value = serde_json::from_str(script).map_err(|e| format!("invalid route: {e}"))?;
    // The seed identifies the scenario; this runtime makes no random choices.
    let seed = route["seed"].as_u64().ok_or("expected an unsigned seed")?;
    let inputs = route["steps"]
        .as_array()
        .filter(|s| (1..=32).contains(&s.len()))
        .ok_or("expected 1 to 32 steps")?;
    // No valid string in this grammar contains ':'. Value alone drops duplicate keys.
    let fields = 2 + inputs.iter().filter(|v| v.is_object()).count();
    if route.as_object().is_none_or(|o| o.len() != 2) || script.matches(':').count() != fields {
        return Err("expected only seed and steps, with no duplicate fields".into());
    }

    let mut player = map
        .try_preview()
        .map_err(|e| format!("cannot start route: {e:?}"))?;
    let mut turns = 0;
    let mut frames = Vec::with_capacity(1 + inputs.len() * SAMPLES);
    for (step, input) in std::iter::once(None)
        .chain(inputs.iter().map(Some))
        .enumerate()
    {
        let from = player.current();
        let old_turns = turns;
        let outcome = attempt(map, &mut player, input).map_err(|e| format!("step {step}: {e}"))?;
        turns += outcome.turn;
        let node = player.current();
        // The actor records the committed tile's checked standing anchor; the
        // camera interpolates. Authored levels are still in the dungeon.
        let to = map.standing_center(node).ok_or("missing preview floor")?;
        let edge = outcome.selected.map(|id| edge(map, id));
        let traversal = outcome.selected.map(|id| map.traversals()[&id]);
        let (collision, cause) = match traversal {
            None => (None, None),
            Some(Traversal::Walk) => (Some("walk"), None),
            Some(Traversal::Stair) => (Some("stair"), None),
            Some(Traversal::Portal) => (Some("portal_endpoints"), None),
            Some(Traversal::AbstractStair) => (Some("abstract_stair"), None),
            Some(Traversal::Blocked(cause)) => (Some("blocked"), Some(obstruction(cause))),
        };

        let samples = if step == 0 { 0..=0 } else { 1..=SAMPLES };
        for sample in samples {
            let t = sample as f64 / SAMPLES as f64;
            let pose = Pose::between(
                map,
                from,
                node,
                outcome.selected,
                old_turns,
                outcome.turn,
                t,
            )?;
            let data = json!({
                "frame": frames.len(), "step": step, "sample": sample, "seed": seed, "input": input,
                "edge": edge, "collision": collision, "cause": cause,
                "permission": outcome.permission, "verdict": outcome.verdict,
                "actor": {"node": node, "center_m": to},
                "camera": {"eye_m": pose.eye, "yaw_rad": pose.yaw},
            });
            frames.push(Step { pose, data });
        }
    }
    Ok(frames)
}

#[cfg(test)]
#[path = "../../../fixtures/door_and_shortcut.rs"]
mod archive;

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::{Dungeon, Edit, Transition, TransitionId, TransitionKind};
    use bdrpg::metrics::Dimensions;
    use bdrpg::spatial::Cell;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn archive_replays_the_committed_actor_and_the_presented_camera() {
        let map = archive::map().compile();
        let script = r#"{"seed":493,"steps":[5,{"deny":2},2,"right","left",4,5,1]}"#;
        let frames = run(&map, script).unwrap();
        assert_eq!(frames.len(), 73);
        for (i, (a, b)) in frames.iter().zip(run(&map, script).unwrap()).enumerate() {
            assert_eq!(a.data.to_string(), b.data.to_string());
            assert_eq!(a.data["frame"], i);
            assert_eq!(a.data["seed"], 493);
            assert_eq!(
                a.data["camera"],
                json!({"eye_m": a.pose.eye, "yaw_rad": a.pose.yaw})
            );
        }
        assert_eq!(frames[0].pose.eye, [1.0, 1.65, 3.0]);
        assert_eq!(frames[1].data["verdict"], "missing");
        assert!(frames[1].data["collision"].is_null());
        let denied = &frames[10].data;
        assert_eq!(denied["verdict"], "denied");
        assert_eq!(
            denied["edge"],
            json!({"from":1,"to":2,"kind":"door","door_id":1})
        );
        assert_eq!(denied["collision"], "walk");
        assert_eq!(denied["permission"], false);
        for frame in &frames[1..=18] {
            assert_eq!(frame.data["actor"]["node"], 1);
            assert_eq!(frame.pose.eye, frames[0].pose.eye);
        }
        let moving = &frames[19];
        assert_eq!(
            moving.data["actor"],
            json!({"node":2, "center_m":[3.0,0.0,3.0]})
        );
        assert_eq!(moving.data["permission"], true);
        assert!(moving.pose.eye[0] > 1.0 && moving.pose.eye[0] < 3.0);
        assert_eq!(frames[27].pose.eye, [3.0, 1.65, 3.0]);
        assert_eq!(frames[36].pose.yaw, FRAC_PI_2);
        assert_eq!(frames[45].pose.yaw, 0.0);
        assert_eq!(frames[63].data["actor"]["node"], 5);
        for frame in &frames[64..] {
            assert_eq!(frame.data["collision"], "portal_endpoints");
            assert_eq!(frame.pose.eye, frames[0].pose.eye);
        }
    }

    #[test]
    fn plane_camera_reports_the_upper_lintel_before_permission_and_stays_put() {
        use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};
        let high = Cell {
            x: 0,
            z: -1,
            level: "0.6".parse().unwrap(),
        };
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    // The plane is below the high Tile Space on the shared face.
                    // Use a lintel that blocks that actual approach, not just a step.
                    door_height_mm: 1650,
                    ..Dimensions::default()
                }),
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), high),
                Edit::SetStart(Some(NodeId(1))),
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetBoundary(
                    NodeId(2),
                    bdrpg::spatial::Side::South,
                    Boundary {
                        id: BoundaryId(1),
                        kind: BoundaryKind::Door,
                    },
                ),
            ])
            .unwrap()
            .compile();
        assert_eq!(map.ramps().len(), 1);
        let frames = run(&map, r#"{"seed":493,"steps":[{"deny":2},2]}"#).unwrap();
        for step in &frames[1..] {
            assert_eq!(step.data["verdict"], "blocked");
            assert_eq!(step.data["actor"]["node"], 1);
            assert!(step.data["permission"].is_null());
            assert_eq!(step.data["cause"]["id"], 1);
            assert_eq!(step.data["cause"]["level"], 0.6);
            assert_eq!(step.pose, frames[0].pose);
        }
    }

    #[test]
    fn obstruction_precedes_permission_and_parallel_links_have_no_winner() {
        let archive = archive::map();
        let low = archive
            .edited(&[Edit::SetDimensions(Dimensions {
                door_height_mm: 1799,
                ..Dimensions::default()
            })])
            .unwrap()
            .compile();
        let script = r#"{"seed":0,"steps":[{"deny":2}]}"#;
        let blocked = &run(&low, script).unwrap()[9].data;
        assert_eq!(blocked["verdict"], "blocked");
        assert_eq!(blocked["collision"], "blocked");
        assert_eq!(blocked["cause"]["id"], 1);
        assert!(blocked["permission"].is_null());
        assert_eq!(blocked["actor"]["node"], 1);

        let parallel = archive
            .edited(&[Edit::AddTransition(Transition {
                id: TransitionId(2),
                from: NodeId(1),
                to: NodeId(2),
                kind: TransitionKind::Portal,
            })])
            .unwrap()
            .compile();
        let ambiguous = &run(&parallel, script).unwrap()[9].data;
        assert_eq!(ambiguous["verdict"], "ambiguous");
        assert!(ambiguous["edge"].is_null());
        assert!(ambiguous["collision"].is_null());
        assert_eq!(ambiguous["actor"]["node"], 1);
    }

    #[test]
    fn a_low_eye_rises_before_the_upper_floor_and_descends_in_reverse() {
        let map = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    eye_mm: 50,
                    ..Dimensions::default()
                }),
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), Cell::new(0, -1, 1)),
                Edit::SetStart(Some(NodeId(1))),
            ])
            .unwrap()
            .compile();
        let frames = run(&map, r#"{"seed":1,"steps":[2,1]}"#).unwrap();
        assert_eq!(frames[9].pose.eye, [1., 0.30, -1.]);
        for (up, down) in frames[..=9].iter().zip(frames[9..].iter().rev()) {
            let (up, down) = (up.pose, down.pose);
            assert!(up
                .eye
                .iter()
                .zip(down.eye)
                .all(|(a, b)| (a - b).abs() < 1e-12));
            if up.eye[2] > 0.25 {
                assert_eq!(up.eye[1], 0.05);
            } else if up.eye[2] < 0.25 {
                assert_eq!(up.eye[1], 0.30);
            }
        }
    }

    #[test]
    fn plane_camera_matches_the_supported_position_even_when_stopped_or_turning() {
        let mut middle = Cell::new(0, -1, 0);
        middle.level = "0.6".parse().unwrap();
        let mut top = Cell::new(0, -2, 0);
        top.level = "1.2".parse().unwrap();
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), middle),
                Edit::Paint(NodeId(3), top),
                Edit::SetStart(Some(NodeId(1))),
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetSmoothUphill(NodeId(2), true),
            ])
            .unwrap()
            .compile();
        let frames = run(&map, r#"{"seed":493,"steps":[2,"left","right",3,2,1]}"#).unwrap();
        let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} != {b}");
        // A 0.5 m wide body is supported by the highest point beneath it, 0.25 m
        // north of its base center until that leading edge reaches the crest.
        let support = |z: f64| (0.075 * (1.25 - z)).clamp(0., 0.30);
        assert_eq!(frames.len(), 55);
        for (step, (node, z)) in [
            (1, 1.),
            (2, -1.),
            (2, -1.),
            (2, -1.),
            (3, -3.),
            (2, -1.),
            (1, 1.),
        ]
        .into_iter()
        .enumerate()
        {
            let first = if step == 0 {
                0
            } else {
                (step - 1) * SAMPLES + 1
            };
            let end = step * SAMPLES;
            for sample in &frames[first..=end] {
                assert_eq!(sample.data["step"], step);
                assert_eq!(sample.data["actor"]["node"], node);
                assert_eq!(sample.data["actor"]["center_m"][0], 1.);
                assert_eq!(sample.data["actor"]["center_m"][2], z);
                close(
                    sample.data["actor"]["center_m"][1].as_f64().unwrap(),
                    support(z),
                );
                assert_eq!(sample.pose.eye[0], 1.);
                close(sample.pose.eye[1], support(sample.pose.eye[2]) + 1.65);
            }
            close(frames[end].pose.eye[2], z);
            close(frames[end].pose.eye[1], support(z) + 1.65);
        }
        assert_eq!(frames[18].pose.yaw, -FRAC_PI_2);
        assert_eq!(frames[27].pose.yaw, 0.);
        assert!(frames[9..=27]
            .iter()
            .all(|frame| frame.pose.eye == frames[9].pose.eye));
        for (up, down) in [
            (&frames[..=9], &frames[45..=54]),
            (&frames[27..=36], &frames[36..=45]),
        ] {
            for (a, b) in up.iter().zip(down.iter().rev()) {
                for (a, b) in a.pose.eye.into_iter().zip(b.pose.eye) {
                    close(a, b);
                }
            }
        }
        assert_eq!(map.floors()[&NodeId(2)], middle);
        assert_eq!(map.floors()[&NodeId(3)], top);
    }

    #[test]
    fn plane_camera_reaches_a_raised_side_anchor_without_a_snap() {
        use bdrpg::spatial::Elevation;
        let middle = Cell {
            x: 0,
            z: -1,
            level: Elevation::from_tenths(6).unwrap(),
        };
        let top = Cell {
            z: -2,
            level: Elevation::from_tenths(12).unwrap(),
            ..middle
        };
        let side = Cell { x: 1, ..middle };
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), middle),
                Edit::Paint(NodeId(3), top),
                Edit::Paint(NodeId(4), side),
                Edit::SetStart(Some(NodeId(4))),
                Edit::SetSmoothUphill(NodeId(1), true),
                Edit::SetSmoothUphill(NodeId(2), true),
            ])
            .unwrap()
            .compile();
        let frames = run(&map, r#"{"seed":493,"steps":[2,"left",4]}"#).unwrap();
        let close = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} != {b}");
        let [flat, raised] = [1.65 + 0.15, 1.65 + 0.16875];
        for (approach, depart) in frames[..=9].iter().zip(frames[18..=27].iter().rev()) {
            let [x, y, z] = approach.pose.eye;
            assert_eq!(z, -1.);
            // The side entrance is still a step. Only the centerline is one plane.
            if x > 2.25 {
                close(y, flat);
            } else if x < 2.25 {
                close(y, raised);
            } else {
                assert!((flat..=raised).contains(&y));
            }
            for (a, b) in approach.pose.eye.into_iter().zip(depart.pose.eye) {
                close(a, b);
            }
        }
        assert_eq!(frames[9].data["actor"]["node"], 2);
        close(
            frames[9].data["actor"]["center_m"][1].as_f64().unwrap(),
            0.16875,
        );
        assert!(frames[9..=18]
            .iter()
            .all(|f| f.pose.eye == frames[9].pose.eye));
    }

    fn legacy_trace_hash(rows: &[Value]) -> blake3::Hash {
        let mut trace = Vec::new();
        for row in rows {
            let mut row = row.clone();
            // Dependency feature unification can change object insertion order.
            // Normalize only object keys, never sample order, arrays or values.
            row.sort_all_objects();
            serde_json::to_writer(&mut trace, &row).unwrap();
            trace.push(b'\n');
        }
        blake3::hash(&trace)
    }

    #[test]
    fn plane_camera_leaves_ordinary_step_door_and_stair_tape_bytes_unchanged() {
        use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind};
        use bdrpg::spatial::Side;
        let (start, step, door, landing) = (NodeId(1), NodeId(2), NodeId(3), NodeId(4));
        let flight = TransitionId(1);
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(start, Cell::new(0, 1, 0)),
                Edit::Paint(step, Cell::new(0, 0, 1)),
                Edit::Paint(door, Cell::new(1, 0, 1)),
                Edit::Paint(landing, Cell::new(1, -2, 5)),
                Edit::SetStart(Some(start)),
                Edit::SetBoundary(
                    step,
                    Side::East,
                    Boundary {
                        id: BoundaryId(1),
                        kind: BoundaryKind::Door,
                    },
                ),
                Edit::AddTransition(Transition {
                    id: flight,
                    from: door,
                    to: landing,
                    kind: TransitionKind::Stair,
                }),
                Edit::SetStairRun(flight, true),
                Edit::AddTransition(Transition {
                    id: TransitionId(2),
                    from: landing,
                    to: start,
                    kind: TransitionKind::Portal,
                }),
            ])
            .unwrap()
            .compile();
        let frames = run(
            &map,
            r#"{"seed":493,"steps":[2,{"deny":3},3,"left","right",4,1]}"#,
        )
        .unwrap();
        assert_eq!(frames.len(), 64);
        assert_eq!(frames[9].data["verdict"], "moved");
        assert_eq!(frames[18].data["verdict"], "denied");
        assert_eq!(frames[27].data["edge"]["kind"], "door");
        assert_eq!(frames[54].data["collision"], "stair");
        assert_eq!(frames[63].data["collision"], "portal_endpoints");
        let mut rows: Vec<_> = frames.into_iter().map(|frame| frame.data).collect();
        let baseline = legacy_trace_hash(&rows);
        assert_eq!(
            baseline.to_hex().as_str(),
            "8b5496b09c90c2335dd3ded26dd4116b9e1c2a89871a719f747fd7adc157ce85"
        );

        rows.swap(1, 2);
        assert_ne!(legacy_trace_hash(&rows), baseline, "sample order");
        rows.swap(1, 2);
        let eye = rows[4]["camera"]["eye_m"].as_array_mut().unwrap();
        eye.swap(1, 2);
        assert_ne!(legacy_trace_hash(&rows), baseline, "coordinate order");
        let eye = rows[4]["camera"]["eye_m"].as_array_mut().unwrap();
        eye.swap(1, 2);
        let y = eye[1].as_f64().unwrap();
        eye[1] = json!(y + 0.001);
        assert_ne!(legacy_trace_hash(&rows), baseline, "motion number");
    }

    #[test]
    fn plane_camera_preserves_a_step_before_a_marked_run() {
        let middle = Cell {
            x: 0,
            z: -1,
            level: "0.6".parse().unwrap(),
        };
        let top = Cell {
            x: 0,
            z: -2,
            level: "1.2".parse().unwrap(),
        };
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(NodeId(1), Cell::new(0, 0, 0)),
                Edit::Paint(NodeId(2), middle),
                Edit::Paint(NodeId(3), top),
                Edit::SetStart(Some(NodeId(1))),
                Edit::SetSmoothUphill(NodeId(2), true),
            ])
            .unwrap()
            .compile();
        let frames = run(&map, r#"{"seed":0,"steps":[2,"left","right",3,2,1]}"#).unwrap();
        assert_eq!(frames.len(), 55);
        let middle_eye = [1., 1.65 + 0.16875, -1.];
        // Keep the step over the shared face. Only the trailing approach into
        // its destination rises again, when the body reaches the ramp toe.
        for frame in &frames[1..=9] {
            let [_, eye, z] = frame.pose.eye;
            let expected = if z > 0.25 {
                1.65
            } else if z < 0.25 {
                1.65 + 0.15 + (0.075 * (-0.75 - z)).max(0.)
            } else {
                assert!((1.65..=1.80).contains(&eye));
                continue;
            };
            assert!((eye - expected).abs() < 1e-12, "{eye} != {expected} at {z}");
        }
        for frame in &frames[9..=27] {
            assert_eq!(frame.data["actor"]["node"], 2);
            assert_eq!(frame.pose.eye, middle_eye);
        }
        let first = frames[28].pose.eye;
        assert!(first[1] > middle_eye[1] && first[1] < middle_eye[1] + 0.15);
        assert!((first[1] - middle_eye[1] - (middle_eye[2] - first[2]) * 0.075).abs() < 1e-12);
        assert_eq!(frames[36].pose.eye, [1., 1.65 + 0.3, -3.]);
        for (up, down) in frames[27..=36].iter().zip(frames[36..=45].iter().rev()) {
            assert!(up
                .pose
                .eye
                .iter()
                .zip(down.pose.eye)
                .all(|(a, b)| (a - b).abs() < 1e-12));
        }
        assert_eq!(frames[54].pose.eye, frames[0].pose.eye);
    }

    #[test]
    fn stair_needs_a_flight_and_uses_the_maps_dimensions() {
        let stair = TransitionId(7);
        let map = archive::map()
            .edited(&[
                Edit::SetDimensions(Dimensions {
                    cell_mm: 3000,
                    elevation_mm: 125,
                    eye_mm: 1500,
                    ..Dimensions::default()
                }),
                Edit::Paint(NodeId(6), Cell::new(-1, 1, 4)),
                Edit::AddTransition(Transition {
                    id: stair,
                    from: NodeId(1),
                    to: NodeId(6),
                    kind: TransitionKind::Stair,
                }),
            ])
            .unwrap();
        let script = r#"{"seed":7,"steps":[6]}"#;
        let both_routes = run(&map.compile(), script).unwrap();
        assert_eq!(both_routes[9].data["verdict"], "ambiguous");
        assert_eq!(both_routes[9].data["actor"]["node"], 1);
        // This replay intentionally isolates the historical transition
        // from the extra ordinary link present under the new default.
        let refused = run(&map.compile_with_ordinary_step_mm(250), script).unwrap();
        assert_eq!(refused[9].data["verdict"], "abstract_stair");
        assert_eq!(refused[9].data["actor"]["node"], 1);
        let authored = map.edited(&[Edit::SetStairRun(stair, true)]).unwrap();
        let built = authored.compile_with_ordinary_step_mm(250);
        let ordinary = authored.compile();
        assert_eq!(ordinary.stair_flight(stair), built.stair_flight(stair));
        let current_frames = run(&ordinary, script).unwrap();
        assert_eq!(current_frames[1].data["edge"]["transition_id"], 7);
        assert_eq!(current_frames[9].data["actor"]["node"], 6);
        let frames = run(&built, script).unwrap();
        assert_eq!(frames[0].pose.eye, [1.5, 1.5, 4.5]);
        assert_eq!(frames[1].data["edge"]["transition_id"], 7);
        assert_eq!(frames[1].data["collision"], "stair");
        assert!(frames
            .windows(2)
            .all(|pair| pair[0].pose.eye[1] <= pair[1].pose.eye[1]));
        assert!(frames[1].pose.eye[1] > 1.5 && frames[1].pose.eye[1] < 1.75);
        assert_eq!(frames[1].pose.eye[0], 1.5);
        assert_eq!(frames[8].pose.eye[1], 2.);
        let denied = run(&built, r#"{"seed":7,"steps":[{"deny":6}]}"#).unwrap();
        assert!(denied
            .iter()
            .all(|sample| sample.pose.eye == frames[0].pose.eye));
        assert_eq!(frames[9].pose.eye, [-1.5, 2.0, 4.5]);
    }

    #[test]
    fn rejects_unbounded_or_invalid_scripts_and_missing_start() {
        let map = archive::map().compile();
        for bad in [
            r#"{"steps":[2]}"#,
            r#"{"seed":0,"steps":[]}"#,
            r#"{"seed":0,"steps":[2,null]}"#,
            r#"{"seed":0,"steps":[{"deny":2,"deny":4}]}"#,
            r#"{"seed":0,"steps":[2.5]}"#,
            r#"{"seed":0,"steps":[-1]}"#,
        ] {
            assert!(run(&map, bad).is_err(), "{bad}");
        }
        let script = r#"{"seed":0,"steps":[2]}"#;
        assert!(run(&map, &format!("{script}{}", " ".repeat(4096))).is_err());
        assert!(run(&map, &json!({"seed":0, "steps":vec![2;33]}).to_string()).is_err());
        assert!(run(&Dungeon::default().compile(), script).is_err());
    }
}
