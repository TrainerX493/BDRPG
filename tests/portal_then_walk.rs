use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{Link, LinkId, Travel, Traversal};
use bdrpg::spatial::{Cell, Side};
use std::collections::BTreeMap;

const START: NodeId = NodeId(23);
const LANDING: NodeId = NodeId(7);
const EXIT: NodeId = NodeId(61);
const PORTAL: TransitionId = TransitionId(19);

fn authored() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                elevation_mm: 250,
                body_width_mm: 500,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(START, Cell::new(-2, 1, 0)),
            Edit::Paint(LANDING, Cell::new(3, -2, 4)),
            Edit::Paint(EXIT, Cell::new(4, -2, 4)),
            Edit::AddTransition(Transition {
                id: PORTAL,
                from: START,
                to: LANDING,
                kind: TransitionKind::Portal,
            }),
            Edit::SetStart(Some(START)),
        ])
        .expect("valid authored portal and flat landing wing")
}

#[test]
fn cross_elevation_portal_then_walk_reaches_expected_landings() {
    let map = authored().compile();

    let portal = LinkId::Transition(PORTAL);
    let walk = LinkId::Neighbor(LANDING, EXIT);
    // The authored transition is one-way. Only the two wing cells share
    // a cardinal edge, so only their Walk has a reciprocal link.
    let expected_links = BTreeMap::from([
        (
            portal,
            Link {
                from: START,
                to: LANDING,
                travel: Travel::Transition(TransitionKind::Portal),
            },
        ),
        (
            walk,
            Link {
                from: LANDING,
                to: EXIT,
                travel: Travel::Walk,
            },
        ),
        (
            LinkId::Neighbor(EXIT, LANDING),
            Link {
                from: EXIT,
                to: LANDING,
                travel: Travel::Walk,
            },
        ),
    ]);
    assert_eq!(map.links(), &expected_links);

    let mut preview = map.try_preview().expect("clear authored Start");
    assert_eq!(preview.current(), START);
    assert_eq!(map.standing_center(START), Some([-3.0, 0.0, 3.0]));
    // One Preview commits both steps. Centre literals follow from the
    // authored 2 m grid and 0.25 m levels, not from a compiled readback.
    for (link, verdict, expected_id, expected_center) in [
        (portal, Traversal::Portal, LANDING, [7.0, 1.0, -3.0]),
        (walk, Traversal::Walk, EXIT, [9.0, 1.0, -3.0]),
    ] {
        assert_eq!(map.traversal(link), Some(&verdict), "{link:?}");
        assert!(preview.follow(link), "{link:?} should commit");
        let arrived = preview.current();
        assert_eq!(arrived, expected_id, "{link:?}");
        assert_eq!(
            map.standing_center(arrived),
            Some(expected_center),
            "{link:?}"
        );
        // A separate standing query does not move or replace the Preview
        // that just committed the step.
        assert_eq!(
            map.try_preview_at(arrived)
                .map(|standing| standing.current()),
            Ok(expected_id),
            "{link:?} landing should admit standing"
        );
    }
}

// The formal model uses biased u32 sites and abstract level labels. Read
// the values off the authored Dungeon, not its compiled navigation links.
fn authored_projection(map: &Dungeon) -> String {
    assert_eq!(map.start(), Some(START));
    assert_eq!(map.floors().len(), 3);
    let floors = [START, LANDING, EXIT].map(|id| {
        let cell = map.floors().get(&id).unwrap();
        let axis = |i: i32| i64::from(i) + (1_i64 << 31);
        format!(
            "{}:{},{},{}",
            id.0,
            axis(cell.x),
            axis(cell.z),
            cell.level.whole_level().unwrap()
        )
    });
    let entry = map.floors().get(&LANDING).unwrap();
    let exit = map.floors().get(&EXIT).unwrap();
    assert_eq!(entry.neighbor(Side::East), Some(*exit));
    assert!(!map.exterior_walls());
    assert!(!map.boundaries().contains_key(&entry.edge(Side::East)));
    assert_eq!(map.transitions().len(), 1);
    let transition = &map.transitions()[&PORTAL];
    assert_eq!(transition.kind, TransitionKind::Portal);
    format!(
        "{} {} {} portal:{}:{}>{} no-boundary",
        floors[0], floors[1], floors[2], transition.id.0, transition.from.0, transition.to.0
    )
}

#[derive(Clone, Copy)]
struct Landed {
    key: LinkId,
    selected: Link,
    current: NodeId,
}

fn trace_rows(steps: [Landed; 2]) -> [String; 2] {
    steps.map(|step| {
        let key = match step.key {
            LinkId::Transition(id) => format!("transition:{}", id.0),
            LinkId::Neighbor(a, b) => format!("neighbor:{}>{}", a.0, b.0),
        };
        let travel = match step.selected.travel {
            Travel::Transition(TransitionKind::Portal) => "portal",
            Travel::Walk => "walk",
            other => panic!("unexpected selected travel: {other:?}"),
        };
        format!(
            "landed {key} {}>{} {travel} {}",
            step.selected.from.0, step.selected.to.0, step.current.0
        )
    })
}

#[test]
#[ignore = "opt in with the pinned Bend 2.0.40 toolchain; see verification/portal-walk-readback.md"]
fn borrowed_portal_walk_fixture_agrees_with_bend() {
    let authored = authored();
    let projection = authored_projection(&authored);
    let bend =
        std::env::var_os("BDRPG_BEND").expect("set BDRPG_BEND to the pinned Bend executable");
    // The adapter rejects unequal authored data before it runs the subject.
    let output = std::process::Command::new(bend)
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/verification/portal-walk-readback.bend"
        ))
        .arg(&projection)
        .output()
        .expect("start pinned Bend");
    assert!(
        output.status.success(),
        "Bend readback failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("Bend readback must be UTF-8");
    let [model_portal, model_walk, reference_portal, reference_walk] =
        <[&str; 4]>::try_from(stdout.lines().collect::<Vec<_>>()).expect("four Bend trace rows");
    let subject = [model_portal, model_walk];
    let reference = [reference_portal, reference_walk];
    assert_eq!(subject, reference, "Bend subject vs independent reference");

    let compiled = authored.compile();
    let mut preview = compiled.try_preview().expect("authored Start can stand");
    assert_eq!(preview.current(), START);
    let actual = [LinkId::Transition(PORTAL), LinkId::Neighbor(LANDING, EXIT)].map(|key| {
        let mut selected = None;
        preview
            .try_follow(key, |link| {
                selected = Some(*link);
                true
            })
            .unwrap_or_else(|outcome| panic!("{key:?} failed: {outcome:?}"));
        Landed {
            key,
            selected: selected.expect("successful follow must pass the selected link"),
            current: preview.current(),
        }
    });

    let matches = |steps| trace_rows(steps).each_ref().map(String::as_str) == subject;
    assert!(
        matches(actual),
        "Rust {:?} vs Bend {subject:?}",
        trace_rows(actual)
    );
    // Countercheck: keep the successful result and selected link but replace
    // the second committed state with the pre-Walk tile. The same comparison
    // must reject the stale state.
    let mut stale = actual;
    stale[1].current = stale[0].current;
    assert!(!matches(stale), "comparison accepted stale post-Walk state");
    println!("{projection}\n{}\n{}", subject[0], subject[1]);
}
