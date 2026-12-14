//! One logical attempt per input. Only the camera interpolates between commits.
use bdrpg::dungeon::NodeId;
use bdrpg::navigation::{
    CompiledMap, FollowError, LinkId, Obstruction, Preview, Travel, Traversal,
};
use serde_json::{json, Value};
use std::f64::consts::FRAC_PI_2;

const SAMPLES: usize = 9;

pub(super) struct Step {
    pub(super) eye: [f64; 3],
    pub(super) yaw: f64,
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
            "kind": "boundary", "id": id, "endpoints": edge.endpoints(), "level": edge.level()
        }),
        Obstruction::GeneratedWall(edge) => json!({
            "kind": "generated_wall", "endpoints": edge.endpoints(), "level": edge.level()
        }),
        Obstruction::Surface(owner) => json!({"kind": "surface", "owner": owner}),
        Obstruction::StairTread(id) => json!({"kind": "stair_tread", "transition_id": id}),
        Obstruction::InvalidStairRun => json!({"kind": "invalid_stair_run"}),
    }
}

// The compiled flight includes its vertical segments. Cutting across their corners
// could put the camera inside a tread or on the wrong side of a low ceiling.
fn along(route: &[[f64; 3]], fraction: f64) -> [f64; 3] {
    let length = |pair: &[[f64; 3]]| {
        (0..3)
            .map(|axis| (pair[1][axis] - pair[0][axis]).abs())
            .sum::<f64>()
    };
    let mut left = route.windows(2).map(length).sum::<f64>() * fraction;
    for pair in route.windows(2) {
        let distance = length(pair);
        if left < distance {
            return std::array::from_fn(|i| {
                pair[0][i] + (pair[1][i] - pair[0][i]) * (left / distance)
            });
        }
        left -= distance;
    }
    *route
        .last()
        .expect("the foot route contains both endpoints")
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
    let dimensions = map.dimensions();
    let center = |node| dimensions.center(map.floors()[&node]);
    let mut turns = 0;
    let mut frames = Vec::with_capacity(1 + inputs.len() * SAMPLES);
    for (step, input) in std::iter::once(None)
        .chain(inputs.iter().map(Some))
        .enumerate()
    {
        let from = center(player.current());
        let old_turns = turns;
        let outcome = attempt(map, &mut player, input).map_err(|e| format!("step {step}: {e}"))?;
        turns += outcome.turn;
        let node = player.current();
        let to = center(node);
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
            let smooth = t * t * (3.0 - 2.0 * t);
            // A portal clears only its endpoints. A refusal must not animate any part of the route.
            let mut eye = match (outcome.selected, traversal) {
                _ if from == to || sample == SAMPLES => to,
                (Some(LinkId::Transition(id)), Some(Traversal::Stair)) => {
                    let flight = map.stair_flight(id).ok_or("missing compiled stair")?;
                    along(&flight.route, smooth)
                }
                (_, Some(Traversal::Walk)) if from[1] != to[1] => {
                    // Automatic Steps lift half a body width short of the upper floor.
                    let axis = if from[0] == to[0] { 2 } else { 0 };
                    let offset = f64::from(dimensions.body_width_mm) / 2000.0;
                    let uphill = (to[axis] - from[axis]).signum() * (to[1] - from[1]).signum();
                    let mut lift = from;
                    lift[axis] = (from[axis] + to[axis]) * 0.5 - uphill * offset;
                    let mut drop = lift;
                    drop[1] = to[1];
                    along(&[from, lift, drop, to], smooth)
                }
                (_, Some(Traversal::Walk)) => {
                    std::array::from_fn(|i| from[i] + (to[i] - from[i]) * smooth)
                }
                _ => to,
            };
            eye[1] += f64::from(dimensions.eye_mm) / 1000.0;
            let yaw = (f64::from(old_turns) + f64::from(outcome.turn) * smooth) * FRAC_PI_2;
            let data = json!({
                "frame": frames.len(), "step": step, "sample": sample, "seed": seed, "input": input,
                "edge": edge, "collision": collision, "cause": cause,
                "permission": outcome.permission, "verdict": outcome.verdict,
                "actor": {"node": node, "center_m": to},
                "camera": {"eye_m": eye, "yaw_rad": yaw},
            });
            frames.push(Step { eye, yaw, data });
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
            assert_eq!(a.data["camera"], json!({"eye_m": a.eye, "yaw_rad": a.yaw}));
        }
        assert_eq!(frames[0].eye, [1.0, 1.65, 3.0]);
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
            assert_eq!(frame.eye, frames[0].eye);
        }
        let moving = &frames[19];
        assert_eq!(
            moving.data["actor"],
            json!({"node":2, "center_m":[3.0,0.0,3.0]})
        );
        assert_eq!(moving.data["permission"], true);
        assert!(moving.eye[0] > 1.0 && moving.eye[0] < 3.0);
        assert_eq!(frames[27].eye, [3.0, 1.65, 3.0]);
        assert_eq!(frames[36].yaw, FRAC_PI_2);
        assert_eq!(frames[45].yaw, 0.0);
        assert_eq!(frames[63].data["actor"]["node"], 5);
        for frame in &frames[64..] {
            assert_eq!(frame.data["collision"], "portal_endpoints");
            assert_eq!(frame.eye, frames[0].eye);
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
        assert_eq!(frames[9].eye, [1., 0.30, -1.]);
        for (up, down) in frames[..=9].iter().zip(frames[9..].iter().rev()) {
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
        let refused = run(&map.compile(), script).unwrap();
        assert_eq!(refused[9].data["verdict"], "abstract_stair");
        assert_eq!(refused[9].data["actor"]["node"], 1);
        let built = map
            .edited(&[Edit::SetStairRun(stair, true)])
            .unwrap()
            .compile();
        let frames = run(&built, script).unwrap();
        assert_eq!(frames[0].eye, [1.5, 1.5, 4.5]);
        assert_eq!(frames[1].data["edge"]["transition_id"], 7);
        assert_eq!(frames[1].data["collision"], "stair");
        assert!(frames
            .windows(2)
            .all(|pair| pair[0].eye[1] <= pair[1].eye[1]));
        assert!(frames[1].eye[1] > 1.5 && frames[1].eye[1] < 1.75);
        assert_eq!(frames[1].eye[0], 1.5);
        assert_eq!(frames[8].eye[1], 2.);
        let denied = run(&built, r#"{"seed":7,"steps":[{"deny":6}]}"#).unwrap();
        assert!(denied.iter().all(|sample| sample.eye == frames[0].eye));
        assert_eq!(frames[9].eye, [-1.5, 2.0, 4.5]);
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
