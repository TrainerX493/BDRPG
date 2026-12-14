
mod baseline { include!(concat!(env!("CARGO_MANIFEST_DIR"),"/../prior.rs")); }

#[test]
fn probe_parity_and_obstruction() {
    use super::{Player,Control};
    use bdrpg::{dungeon::{Boundary,BoundaryId,BoundaryKind::{Door, Wall, Opening}}, spatial::Side,
        metrics::Dimensions, navigation::{Traversal,Obstruction,Travel}};
    let origin = NodeId(81);
    let home = Cell::new(-10,-12,0);
    let mut attempts = 0;
    let mut cases = std::collections::BTreeMap::<String,usize>::new();
    let mut nominal_diff = 0;
    for dir in Side::ALL {
        for ext in [true,false] {
            for middle in [true,false] {
                for lower in 0..5 {
                    for upper in 0..5 {
                        for own in 1..5 {
                            for height in [1799,2200] {
                                let mut edits = vec![Edit::Paint(origin,home),Edit::SetExteriorWalls(ext),
                                    Edit::SetDimensions(Dimensions{door_height_mm:height,..Dimensions::default()})];
                                let n = home.neighbor(dir).unwrap();
                                if middle { edits.push(Edit::Paint(NodeId(82),n)); }
                                for (code,level,id) in [(lower,-1,83),(upper,1,84),(own,0,81)] {
                                    if code == 0 {continue}
                                    if level != 0 { edits.push(Edit::Paint(NodeId(id),Cell::new(n.x,n.z,level))); }
                                    let kind = match code {1=>continue,2=>Opening,3=>Wall,_=>Door};
                                    let side = if level==0 {dir} else {dir.opposite()};
                                    edits.push(Edit::SetBoundary(NodeId(id),side, Boundary{id:BoundaryId(1000+id),kind}));
                                }
                                let map = Dungeon::default().edited(&edits).unwrap().compile();
                                let outgoing: Vec<_> = map.links().iter().filter(|(_,l)|l.from==origin).collect();
                                for back in [true,false] {
                                    for permit in [true,false] {
                                        let facing = if back {dir.opposite()} else {dir};
                                        let mut prior=baseline::Player{node:origin,facing};
                                        let mut player=Player{node:origin,facing};
                                        let initial=player;
                                        let (mut seen,mut prior_seen)=(None,None);
                                        let first=prior.act(&map, if back{baseline::Control::Back}else{baseline::Control::Forward},
                                            |l|{prior_seen=Some(*l); permit});
                                        let second=player.act(&map,if back{Control::Back}else{Control::Forward},
                                            |l|{seen=Some(*l);permit});
                                        assert_eq!(seen,prior_seen);
                                        assert_eq!((prior.node,prior.facing),(player.node,player.facing));
                                        assert_eq!(first.as_ref().map_err(|e|e.wall),second.as_ref().map_err(|e|e.wall));
                                        let why = match outgoing.as_slice() {
                                            [] if own==3 => "blocked by Wall #1081".into(),
                                            [] if lower==3 && upper!=3 => "blocked by Wall #1083".into(),
                                            [] if upper==3 && lower!=3 => "blocked by Wall #1084".into(),
                                            [] if ext && own==1 && lower==0 && upper==0 && !middle => "exterior wall".into(),
                                            [] => "no path this way".into(),
                                            [(id,link)] => match *map.traversal(**id).unwrap() {
                                                Traversal::Walk if permit => "moved".into(),
                                                Traversal::Walk => "access denied".into(),
                                                Traversal::Blocked(Obstruction::Surface(_))=>"no clearance".into(),
                                                Traversal::Blocked(Obstruction::AuthoredBoundary(edge,id)) => {
                                                    let b=map.boundaries().iter().find(|p|p.edge==edge).unwrap().boundary;
                                                    assert_eq!(b.id,id);
                                                    if matches!(link.travel,Travel::Door(d) if d!=b.id) {nominal_diff+=1;}
                                                    format!("blocked by {:?} #{}",b.kind,id.0)
                                                }
                                                other => panic!("Unexpected {other:?}"),
                                            },
                                            _=>"multiple routes this way".into(),
                                        };
                                        assert_eq!(seen.is_some(), matches!(why.as_str(),"moved"|"access denied"));
                                        if why=="moved" {assert!(second.unwrap().is_some());} else {
                                            let e=second.unwrap_err();
                                            assert_eq!(player,initial);
                                            assert_eq!(e.reason,format!("{dir:?}: {why}"),"{edits:?}");
                                            assert_eq!(e.wall,(why=="exterior wall"||why.contains("Wall")).then_some(dir));
                                        }
                                        *cases.entry(why).or_default()+=1;
                                        attempts+=1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(attempts,12800);
    println!("attempts={attempts}, mismatched nominal door IDs={nominal_diff}, outcomes={cases:?}");
}
#[test]
fn probe_abbey() {
    use super::{Control::*,Player};
    use super::super::Tour;
    use bdrpg::spatial::Side::*;
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for low in [false,true] {
        let dir = root.join(if low {"low"} else {"abbey"});
        let original = std::fs::read(dir.join("project.json")).unwrap();
        let session = Session::open(&dir,None).unwrap();
        let tour = Tour::load(&root.join("fixtures/abbey-tour.json"),&session).unwrap();
        let mut trace = vec![];
        tour.write_trace(&mut trace).unwrap();
        assert_eq!(trace.iter().filter(|&&b|b==b'\n').count(),82);
        std::fs::write(root.join(if low {"low.jsonl"} else {"trace.jsonl"}),trace).unwrap();
        let map=session.compiled();
        let mut p=Player::launch(map,None).unwrap();
        let mut action=|control,node,facing,why:Option<(&str,Option<bdrpg::spatial::Side>)>| {
            let mut asked=false;
            let result=p.act(map,control,|_|{asked=true; true});
            assert_eq!(p,Player{node:NodeId(node),facing});
            assert_eq!(asked, why.is_none() && matches!(control,Forward|Back));
            assert_eq!(result.as_ref().err().map(|r|(r.reason.as_str(),r.wall)),why);
        };
        action(Back,288,North,Some(("South: exterior wall",Some(South))));
        action(Forward,265,North,None);
        action(Forward,242,North,None);
        if low {
            action(Forward,242,North,Some(("North: blocked by Door #1",None)));
        } else {
            action(Forward,219,North,None);
            action(Left,219,West,None);
            action(Forward,218,West,None);
            action(Forward,217,West,None);
            action(Right,217,North,None);
            action(Forward,194,North,None);
            action(Forward,171,North,None);
            action(Forward,171,North,Some(("North: blocked by Wall #7",Some(North))));
            action(Back,194,North,None);
        }
        assert_eq!(original,std::fs::read(dir.join("project.json")).unwrap());
        assert!(!session.unsaved() && !session.can_undo() && !session.can_redo());
    }
}
#[test]
fn probe_stair_and_ceiling() {
    use super::{Player,Control::Back};
    use bdrpg::{dungeon::{Transition,TransitionId,TransitionKind},spatial::Side::*,metrics::Dimensions};
    let one=NodeId(1);
    let two=NodeId(2);
    let t=|k,a,b| Edit::AddTransition(Transition{id:TransitionId(k),from:NodeId(a),to:NodeId(b),kind:TransitionKind::Stair});
    let (r1,r2)=(Edit::SetStairRun(TransitionId(1),true),Edit::SetStairRun(TransitionId(2),true));
    let flight=Dungeon::default().edited(&[
        Edit::Paint(one,Cell::new(0,0,0)),Edit::Paint(two,Cell::new(11,0,7)),
        Edit::Paint(NodeId(3),Cell::new(1,-1,18)),Edit::Paint(NodeId(4),Cell::new(1,6,25)),
        t(1,1,2),r1,t(2,3,4),r2
    ]).unwrap();
    let ceiling=Dungeon::default().edited(&[
        Edit::Paint(one,Cell::new(0,0,0)),Edit::Paint(two,Cell::new(1,0,0)),
        Edit::Paint(NodeId(3),Cell::new(1,0,4))
    ]).unwrap().compile();
    let stairs=|body_height_mm|flight.edited(&[Edit::SetDimensions(Dimensions{body_height_mm,elevation_mm:100,..Dimensions::default()})]).unwrap().compile();
    for (map,why) in [(ceiling,"East: no clearance"),(stairs(1801),"East: stair tread in the way")] {
        let mut p=Player{node:one,facing:West};
        let prev=p;
        let err=p.act(&map,Back,|_|panic!("unexpected permission")).unwrap_err();
        assert_eq!(err.reason,why);
        assert!(err.wall.is_none());
        assert_eq!(p,prev);
    }
    let mut p=Player{node:one,facing:West};
    p.act(&stairs(1800),Back,|_|true).unwrap();
    assert_eq!(p,Player{node:two,facing:West});
}
#[test]
fn probe_remapped_hover() {
    use bdrpg::{dungeon::{Boundary,BoundaryId,BoundaryKind::*},spatial::Side::*,metrics::Dimensions};
    use crate::shortcuts::{Action,Keymap};
    use super::Control::*;
    let wall="South: blocked by Wall #18446744073709551615";
    let door="North: blocked by Door #18446744073709551614";
    let tile=NodeId(8);
    let east=NodeId(10);
    let dungeon=Dungeon::default().edited(&[
        Edit::Paint(tile,Cell::new(3,2,0)),Edit::Paint(east,Cell::new(4,2,0)),Edit::Paint(NodeId(9),Cell::new(3,1,0)),
        Edit::SetBoundary(tile,South,Boundary{id:BoundaryId(u64::MAX),kind:Wall}),
        Edit::SetBoundary(tile,North,Boundary{id:BoundaryId(u64::MAX-1),kind:Door}),
        Edit::SetStart(Some(east)),Edit::SetDimensions(Dimensions{door_height_mm:1799,..Dimensions::default()})
    ]).unwrap();
    for (width,height) in [(1366.,768.),(1280.,720.)] {
        for scale in [1.,1.5] {
            for theme in [egui::Theme::Light,egui::Theme::Dark] {
                let root=tempfile::tempdir().unwrap();
                let dir=tempfile::tempdir().unwrap();
                let path=dir.path().join("bindings");
                std::fs::write(&path,"Preview forward=Ctrl+Alt+Shift+F12\nPreview back=Ctrl+Alt+Shift+F13\nPreview turn left=Ctrl+Alt+Shift+F14\nPreview turn right=Ctrl+Alt+Shift+F15\n").unwrap();
                let mut e=editor(root.path(),dungeon.clone());
                let file=root.path().join("project.json");
                let before=std::fs::read(&file).unwrap();
                e.keymap=Keymap::from_path(Ok(path),e.session.directory());
                let hint=|action|e.keymap.hint(Action::Preview(action));
                let controls=format!("{}/{} move · {}/{} turn",hint(Forward),hint(Back),hint(Left),hint(Right));
                assert!(controls.contains("F13") && controls.contains("F15"));
                e.inventory=Some(Default::default());
                e.canvas.inspection.select(e.session.map_id(),Target::Tile(tile));
                let size=egui::vec2(width,height)/scale;
                let mut h=Harness::builder().with_size(size).with_pixels_per_point(scale).with_step_dt(1./30.).with_max_steps(60)
                    .build_ui_state(|ui,e|{crate::shortcuts::route(ui.ctx(),e);crate::workspace::show(ui,e);},e);
                h.ctx.set_theme(theme);
                h.run();
                h.get_by_label("Play here").click();h.run();
                h.get_by_label("Tile Space #8 · North · r0");
                let mods=egui::Modifiers::COMMAND | egui::Modifiers::ALT | egui::Modifiers::SHIFT;
                let dock=|h:&Harness<'_,Editor>|egui::containers::panel::PanelState::load(&h.ctx,"preview_playing".into()).unwrap().outer_rect;
                let dock0=dock(&h);
                let visible=|h:&Harness<'_,Editor>,label:&str| h.output().shapes.iter().find_map(|sh| {
                    if let egui::Shape::Text(t)=&sh.shape {
                        let r=t.visual_bounding_rect();
                        if t.galley.text()==label && !t.galley.elided && sh.clip_rect.contains_rect(r)
                            && egui::Rect::from_min_size(egui::Pos2::ZERO,size).contains_rect(r) {return Some(r)}
                    }
                    None
                });
                h.key_press(Key::ArrowDown);h.run();
                assert!(h.state().play.0.as_ref().unwrap().blocked.is_none());
                for (key,reason) in [(Key::F13,wall),(Key::F12,door)] {
                    h.key_press_modifiers(mods,key);h.run();
                    h.get_by_label("Tile Space #8 · North · r0");
                    assert_eq!(dock(&h),dock0);
                    h.get_by_label(reason).hover();h.run_steps(24);
                    let warning=visible(&h,reason).expect("full hovered reason");
                    let keys=visible(&h,&controls).expect("full remapped keys");
                    assert!(!warning.intersects(keys),"{warning:?} {keys:?}");
                    assert_eq!(h.state().play.0.as_ref().unwrap().blocked.as_deref(),Some(reason));
                    assert!(visible(&h,if key==Key::F13 {door}else{wall}).is_none());
                    h.get_by_label("Stop").hover();h.run_steps(20);
                }
                h.key_press_modifiers(mods,Key::F15);h.run();
                assert!(h.state().play.0.as_ref().unwrap().blocked.is_none());
                h.get_by_label("Tile Space #8 · East · r0");
                h.key_press_modifiers(mods,Key::F12);h.run();
                h.get_by_label("Tile Space #10 · East · r0");
                h.get_by_label("Stop").click();h.run();
                let e=h.state_mut();
                assert!(!e.play.active());
                assert_eq!(e.canvas.inspection.current(&e.session),Some(Target::Tile(tile)));
                assert_eq!(e.session.map().dungeon().start(),Some(east));
                assert!(!e.session.unsaved() && !e.session.can_undo() && !e.session.can_redo());
                e.session.save().unwrap();
                assert_eq!(std::fs::read(&file).unwrap(),before);
                println!("{width}x{height} @{scale} {theme:?}: both IDs + {controls}");
            }
        }
    }
}
