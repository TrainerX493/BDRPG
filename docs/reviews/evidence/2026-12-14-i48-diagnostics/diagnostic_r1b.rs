// Run as a test binary from a scratch copy of desktop/Cargo.toml and Cargo.lock.
// Repoint its two local dependencies at the reviewed checkout. Set CHECKOUT to
// that root, RUNS to the synthetic gallery, BDRPG_DIRTY and BDRPG_COMMIT to unknown.
include!(concat!(env!("CHECKOUT"), "/desktop/src/main.rs"));

#[cfg(test)]
mod independent_r1b {
    use super::{diagnoses, inspect::Target, workspace, Editor, Keymap, MapId, Session};
    use bdrpg::{
        dungeon::{
            Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
            TransitionKind,
        },
        layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef},
        navigation::{LinkId, Obstruction},
        project::Project,
        spatial::{Cell, Elevation, Side},
    };
    use bevy_egui::egui::{
        accesskit::{Role, Toggled},
        vec2,
    };
    use editor_model::{Diagnostic, Tool};
    use egui_kittest::{
        kittest::{By, NodeT, Queryable},
        Harness,
    };
    use std::{fs, path::PathBuf};

    fn runs() -> PathBuf {
        std::env::var_os("RUNS").unwrap().into()
    }
    fn fixture(id: u64) -> Session {
        Session::open(&runs().join("checks"), Some(MapId(id))).unwrap()
    }

    #[test]
    fn projection_on_named_gallery_and_native_openings() {
        let mut repaired = Session::open(&runs().join("repaired"), None).unwrap();
        for id in 1..=5 {
            assert!(repaired.open_map(MapId(id)));
            assert!(repaired.diagnostics().next().is_none());
            assert!(diagnoses::rows(&repaired).is_empty());
        }
        let hall = fixture(1);
        let rows = diagnoses::rows(&hall);
        assert_eq!(hall.diagnostics().count(), 12);
        assert_eq!(rows.len(), 12);
        for (a, b, door) in [
            (35, 58, 2),
            (73, 96, 3),
            (89, 112, 4),
            (147, 170, 6),
            (153, 176, 9),
            (219, 242, 1),
        ] {
            let edge = hall.map().dungeon().floors()[&NodeId(a)].edge(Side::South);
            for (from, to) in [(NodeId(a), NodeId(b)), (NodeId(b), NodeId(a))] {
                let id = LinkId::Neighbor(from, to);
                let cause = Obstruction::AuthoredBoundary(edge, BoundaryId(door));
                assert!(hall.diagnostics().any(|x| x
                    == Diagnostic::BlockedLink {
                        id,
                        cause,
                        via: None
                    }));
                let r = rows.iter().find(|r| r.link == Some(id)).unwrap();
                assert_eq!(r.target, Some(Target::Tile(from)));
                assert_eq!(
                    r.related,
                    [Target::Tile(to), Target::Boundary(edge, BoundaryId(door))]
                );
                assert_eq!(r.label, format!("Blocked #{} to #{}", from.0, to.0));
                assert!(r.detail.starts_with(&format!("Blocked by Door #{door} ·")));
                assert!(r
                    .context
                    .starts_with(&format!("From Tile Space #{} ·", from.0)));
                assert!(r.context.contains(&format!("\nTo Tile Space #{} ·", to.0)));
            }
        }
        let mut deck = fixture(2);
        let roof = Obstruction::Surface(SurfaceRef::Floor(NodeId(201)));
        let floor = Diagnostic::ObstructedFloor(NodeId(101), roof);
        let pair = [Diagnostic::BlockedStart(NodeId(101), roof), floor];
        assert_eq!(deck.diagnostics().collect::<Vec<_>>(), pair);
        assert!(deck.set_start(NodeId(102)).unwrap());
        assert_eq!(deck.diagnostics().collect::<Vec<_>>(), [floor]);
        assert!(deck.undo());
        assert_eq!(deck.diagnostics().collect::<Vec<_>>(), pair);
        assert!(deck.redo());
        assert_eq!(deck.diagnostics().collect::<Vec<_>>(), [floor]);
        let stairs = fixture(3);
        assert_eq!(
            stairs.diagnostics().collect::<Vec<_>>(),
            [
                Diagnostic::AbstractStair(LinkId::Transition(TransitionId(17))),
                Diagnostic::InvalidStairRun(LinkId::Transition(TransitionId(23))),
            ]
        );
        let mut yard = fixture(5);
        yard.tool = Tool::Opening;
        for (p, side) in [
            ((0.1, 0.5), "West"),
            ((0.9, 0.5), "East"),
            ((0.5, 0.9), "South"),
        ] {
            yard.begin_stroke(p);
            assert!(yard.finish_stroke().is_err());
            let r = &diagnoses::rows(&yard)[0];
            assert!(r.context.ends_with(&format!("{side} side")));
            assert!(r.detail.contains("boundary IDs"));
            assert_eq!(yard.revision(), 0);
            assert!(!yard.unsaved());
        }
        assert!(yard.open_map(MapId(4)));
        assert_eq!(
            yard.diagnostics().collect::<Vec<_>>(),
            [Diagnostic::MissingStart]
        );
        assert!(yard.open_map(MapId(5)));
        assert!(yard.diagnostics().next().is_none());
        for (prefix, sha) in [
            ("s7-", "4113d55d22b678cce79e9b80cc8481711ae172d4"),
            ("s8b-", "77fbe495c259ddc257e45d3b8cffc9423ed96845"),
        ] {
            let mut count = 0;
            for p in fs::read_dir(runs()).unwrap().map(|r| r.unwrap().path()) {
                let name = p.file_name().unwrap().to_str().unwrap();
                if !name.starts_with(prefix) || !name.ends_with(".json") {
                    continue;
                }
                let data: serde_json::Value =
                    serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
                assert_eq!(data["commit"], sha);
                assert_eq!(data["dirty"], false);
                assert_eq!(
                    data["png_blake3"],
                    blake3::hash(&fs::read(p.with_extension("png")).unwrap())
                        .to_hex()
                        .to_string()
                );
                count += 1;
            }
            assert_eq!(count, 17);
        }
    }

    #[test]
    fn step_direction_gate_owner_and_via_are_not_the_obstruction() {
        let a = NodeId(u64::MAX);
        let b = NodeId(4);
        let x = Cell::new(-1, 0, 0);
        let y = Cell::new(0, 0, 1);
        let lo = Boundary {
            id: BoundaryId(91),
            kind: BoundaryKind::Door,
        };
        let hi = Boundary {
            id: BoundaryId(1),
            kind: BoundaryKind::Door,
        };
        let surface = SurfaceId(u64::MAX);
        for low in [true, false] {
            for high in [true, false] {
                let mut edits = vec![
                    Edit::Paint(a, x),
                    Edit::Paint(b, y),
                    Edit::SetStart(Some(a)),
                    Edit::Layout(LayoutEdit::AddSurface(
                        surface,
                        Surface {
                            min: [-1, 1],
                            max: [1, 3],
                            level: Elevation(6),
                        },
                    )),
                ];
                if low {
                    edits.push(Edit::SetBoundary(a, Side::East, lo));
                }
                if high {
                    edits.push(Edit::SetBoundary(b, Side::West, hi));
                }
                let map = Dungeon::default().edited(&edits).unwrap();
                let mut project = Project::default();
                project.add_map("Step".into(), map).unwrap();
                let dir = tempfile::tempdir().unwrap();
                project.save(dir.path()).unwrap();
                let s = Session::open(dir.path(), None).unwrap();
                let via = if low {
                    Some((x.edge(Side::East), lo.id))
                } else if high {
                    Some((y.edge(Side::West), hi.id))
                } else {
                    None
                };
                let rows = diagnoses::rows(&s);
                assert_eq!(rows.len(), 2);
                for (from, to) in [(a, b), (b, a)] {
                    let id = LinkId::Neighbor(from, to);
                    let cause = Obstruction::Surface(SurfaceRef::Custom(surface));
                    assert!(s
                        .diagnostics()
                        .any(|d| d == Diagnostic::BlockedLink { id, via, cause }));
                    let row = rows.iter().find(|r| r.link == Some(id)).unwrap();
                    assert_eq!(row.target, Some(Target::Tile(from)));
                    let mut related = vec![Target::Tile(to)];
                    if let Some((edge, door)) = via {
                        related.push(Target::Boundary(edge, door));
                    }
                    assert_eq!(row.related, related);
                    assert_eq!(row.detail,"Blocked by Custom surface #18446744073709551615 · subgrid (-1, 1) to (1, 3), elev. 6");
                }
            }
        }
    }

    type App = Harness<'static, Editor>;
    fn app(s: Session, scale: f32) -> App {
        let mut h = Harness::builder()
            .with_size(vec2(1366., 768.) / scale)
            .with_pixels_per_point(scale)
            .build_ui_state(
                |ui, e| workspace::show(ui, e),
                Editor::new(s, Keymap::for_capture(), None, None),
            );
        h.run();
        h
    }
    fn filter(h: &mut App, label: &str) {
        h.get_by_role(Role::ComboBox).click();
        h.run();
        h.get_by_label(label).click();
        h.run();
    }
    fn selected(h: &App, label: &str) {
        assert_eq!(
            h.get_by_role_and_label(Role::Button, label)
                .accesskit_node()
                .toggled(),
            Some(Toggled::True),
            "{label}"
        );
    }
    #[test]
    fn filter_row_stability_and_same_revision_replacement() {
        for scale in [1., 1.5] {
            let mut h = app(fixture(1), scale);
            let name = "Blocked #35 to #58";
            h.get_by_role_and_label(Role::Button, name)
                .click_secondary();
            h.run();
            h.get_by_label("Inspect Tile Space #58").click();
            h.run();
            for kind in ["Blocked link", "All kinds"] {
                filter(&mut h, kind);
                selected(&h, name);
                let e = h.state();
                assert_eq!(
                    e.canvas.inspection.current(&e.session),
                    Some(Target::Tile(NodeId(58)))
                );
            }
            assert!(h.state_mut().session.open_map(MapId(4)));
            h.run();
            h.get_by_role_and_label(Role::Button, "Missing start")
                .click();
            h.run();
            for kind in ["Start", "All kinds"] {
                filter(&mut h, kind);
                selected(&h, "Missing start");
                h.get(By::new().role(Role::Label).value(
                    "Map #4 · Select a clear Tile Space in the Outliner and choose Set start here.",
                ));
            }
            for n in [96, 97] {
                assert!(h.state_mut().session.set_start(NodeId(n)).is_err());
                h.run();
                assert_eq!(h.state().session.revision(), 0);
                let row = h.get_by_role_and_label(Role::Button, "Edit rejected");
                assert_ne!(row.accesskit_node().toggled(), Some(Toggled::True));
                row.click();
                h.run();
                selected(&h, "Edit rejected");
                let reason = format!("Map #4 · No Tile Space #{n} exists.");
                h.get(By::new().role(Role::Label).value(&reason));
                filter(&mut h, "Rejected edit");
                selected(&h, "Edit rejected");
                filter(&mut h, "All kinds");
                selected(&h, "Edit rejected");
            }
            assert!(!h.state().session.unsaved());
            assert!(h.state_mut().session.set_start(NodeId(12)).unwrap());
            h.run();
            h.get_by_label("No problems found.");
            assert!(h.state_mut().session.undo());
            h.run();
            assert_ne!(
                h.get_by_role_and_label(Role::Button, "Missing start")
                    .accesskit_node()
                    .toggled(),
                Some(Toggled::True)
            );
        }
    }

    #[test]
    fn reverse_parallel_links_with_coincident_ids() {
        let mut entries = vec![
            Edit::Paint(NodeId(9), Cell::new(0, 0, 0)),
            Edit::Paint(NodeId(10), Cell::new(4, 4, 0)),
            Edit::Paint(NodeId(11), Cell::new(4, 4, 7)),
            Edit::SetStart(Some(NodeId(9))),
        ];
        let triples = [(9, 9, 10), (10, 9, 10), (11, 10, 9)];
        for (id, from, to) in triples {
            entries.push(Edit::AddTransition(Transition {
                id: TransitionId(id),
                from: NodeId(from),
                to: NodeId(to),
                kind: TransitionKind::Portal,
            }));
        }
        let mut p = Project::default();
        p.add_map(
            "Portals".into(),
            Dungeon::default().edited(&entries).unwrap(),
        )
        .unwrap();
        let td = tempfile::tempdir().unwrap();
        p.save(td.path()).unwrap();
        let s = Session::open(td.path(), None).unwrap();
        let rows = diagnoses::rows(&s);
        assert_eq!(rows.len(), 4);
        let cause = Obstruction::Surface(SurfaceRef::Floor(NodeId(11)));
        for (i, (p, from, to)) in triples.iter().copied().enumerate() {
            let id = LinkId::Transition(TransitionId(p));
            assert_eq!(
                s.diagnostics().nth(i),
                Some(Diagnostic::BlockedLink {
                    id,
                    cause,
                    via: None
                })
            );
            assert_eq!(rows[i].link, Some(id));
            assert_eq!(rows[i].target, Some(Target::Link(TransitionId(p))));
            assert_eq!(
                rows[i].related,
                [
                    Target::Tile(NodeId(from)),
                    Target::Tile(NodeId(to)),
                    Target::Tile(NodeId(11))
                ]
            );
        }
    }
}
