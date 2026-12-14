use super::super::{Playback, Player, Walk, Control};
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::spatial::{Cell, Side};
use bdrpg::project::{Project, MapId};
use editor_model::Session;
use bevy_egui::egui::{self, Key};
use std::fs;

const A: NodeId=NodeId(1);
const B: NodeId=NodeId(2);
const C: NodeId=NodeId(3);
const D: NodeId=NodeId(4);

fn barrier(at:NodeId, face:Side, id:u64, kind:BoundaryKind) -> Edit{
    Edit::SetBoundary(at,face, Boundary{id:BoundaryId(id),kind})
}

#[test]
fn independent_route_matrix() {
    use BoundaryKind::{Door,Wall};
    let mut checked=0;
    let mut contacts=0;
    let mut denials=0;
    let mut successful=0;
    let mut conservative=0;
    for face in Side::ALL {
        for y in [-87,0,21] {
            let h=Cell::new(-31,9,y);
            let n=h.neighbor(face).unwrap();
            let source=|k| Cell::new(h.x,h.z,y+k);
            let dest=|k| Cell::new(n.x,n.z,y+k);
            let wall=|id, side, i| barrier(id,side,i,Wall);
            let opposite=face.opposite();
            for mode in 0..21 {
                let mut edits=vec![Edit::Paint(A,h),Edit::SetStart(Some(A))];
                let pair=Edit::Paint(B,n);
                match mode {
                    0=>{},
                    1=>edits.push(Edit::SetExteriorWalls(true)),
                    2=>edits.extend([Edit::SetExteriorWalls(true),Edit::Open(A,face)]),
                    3=>edits.extend([pair,wall(A,face,7)]),
                    4=>edits.extend([pair,barrier(A,face,7,Door),Edit::SetDimensions(Dimensions{door_height_mm:1799,..Default::default()})]),
                    5=>edits.extend([pair,barrier(A,face,7,Door)]),
                    6=>edits.extend([pair,Edit::Paint(C,dest(1))]),
                    7=>edits.extend([pair,Edit::Paint(C,dest(4))]),
                    8=>edits.extend([Edit::Paint(B,dest(1)), wall(B,opposite,7)]),
                    9=>edits.extend([Edit::Paint(B,dest(-1)), wall(B,opposite,7)]),
                    10=>edits.extend([Edit::Paint(B,dest(-2)), wall(B,opposite,7)]),
                    11=>edits.extend([Edit::Paint(C,source(-1)),wall(C,face,7)]),
                    12=>edits.extend([pair,Edit::Paint(C,source(-4)),wall(C,face,7)]),
                    13=>edits.extend([pair,Edit::Paint(C,source(-4)),Edit::SetExteriorWalls(true)]),
                    14=>edits.extend([Edit::Paint(B,dest(1)), Edit::Paint(C,dest(-1)),wall(B,opposite,7),wall(C,opposite,8)]),
                    15=>edits.extend([Edit::Paint(B,dest(4)),Edit::AddTransition(Transition{id:TransitionId(1),from:A,to:B,kind:TransitionKind::Stair})]),
                    16=>edits.extend([Edit::Paint(B,dest(4)),Edit::AddTransition(Transition{id:TransitionId(1),from:A,to:B,kind:TransitionKind::Portal})]),
                    17=>edits.extend([wall(A,opposite,7),Edit::Open(A,face)]),
                    18=>edits.extend([pair,Edit::Paint(C,source(-4)),Edit::SetExteriorWalls(true),Edit::Paint(D,dest(1))]),
                    19=>edits.extend([Edit::Paint(B,dest(1)),Edit::Paint(C,source(-1)),wall(B,opposite,7),wall(C,face,8)]),
                    20=>edits.extend([Edit::Paint(B,dest(1)),wall(B,opposite,7),Edit::Open(A,face)]),
                    _=>unreachable!(),
                }
                let map=Dungeon::default().edited(&edits).unwrap().compile();
                for (control,facing) in [(Control::Forward,face),(Control::Back,opposite)] {
                    for grant in [false,true] {
                        let mut p=Player::launch(&map,None).unwrap();
                        p.facing=facing;
                        let original=p;
                        let mut asked=false;
                        let request=p.act(&map,control,|_|{asked=true;grant});
                        assert_eq!(asked,mode==5);
                        if mode==5 && grant {
                            assert!(request.unwrap().is_some());
                            assert_eq!(p,Player{node:B,facing});
                            successful+=1;
                        }else{
                            let rejected=request.unwrap_err();
                            assert_eq!(p,original);
                            if !grant && mode==5 {assert_eq!(rejected.reason,"Access denied"); denials+=1;}
                            if mode==6||mode==18 {assert_eq!(rejected.reason,"Multiple routes this way");}
                            if mode==7 {assert_eq!(rejected.reason,"No clearance");}
                            if mode==19 {
                                assert_eq!(map.floors().values().filter(|c|c.x==n.x && c.z==n.z).count(),1);
                                assert_eq!(map.boundaries().len(),2);
                                if rejected.wall.is_none(){ conservative+=1; }
                            }else{
                                let expect=matches!(mode,1|3|8|9|12|13|20).then_some(face);
                                assert_eq!(rejected.wall,expect,"mode={mode} y={y} face={face:?}");
                            }
                            if rejected.wall.is_some(){contacts+=1;}
                        }
                        checked+=1;
                    }
                }
            }
        }
    }
    println!("route matrix: attempts={checked}, wall={contacts}, denied={denials}, traversed={successful}, two wall records/one opposite tile conservative omissions={conservative}");
}

#[test]
fn independent_camera_matrix() {
    let mut probes=0;
    let mut samples=0;
    for (cell,body,thickness,door) in [(2000,500,200,1200),(700,500,200,350),(2000,4,1996,1000),(4,1,3,2),(100000,1,99999,50000)] {
        for (x,z) in [(3,9),(i32::MIN,i32::MAX)] {
            for authored in [true,false] {
                let dims=Dimensions{cell_mm:cell,body_width_mm:body,wall_thickness_mm:thickness,door_width_mm:door,..Default::default()};
                let h=Cell::new(x,z,0);
                let mut edits=vec![Edit::Paint(A,h),Edit::SetStart(Some(A)),Edit::SetDimensions(dims),Edit::SetExteriorWalls(true)];
                if authored {for (i,face) in Side::ALL.into_iter().enumerate(){edits.push(barrier(A,face,i as u64+1,BoundaryKind::Wall));}}
                let d=Dungeon::default().edited(&edits).unwrap();
                let dir=tempfile::tempdir().unwrap();
                let file=dir.path().join("project.json");
                let mut project=Project::default();
                project.add_map("Synthetic".into(),d.clone()).unwrap();
                project.add_map("B".into(),d.clone()).unwrap();
                project.save(dir.path()).unwrap();
                let before=fs::read(&file).unwrap();
                let mut s=Session::open(dir.path(),None).unwrap();
                let map=s.compiled();
                for turns in 0..4 {
                    for ctrl in [Control::Forward,Control::Back]{
                        let mut play=Playback(Some(Walk::start(&s,Player::launch(map,None).unwrap())));
                        for _ in 0..turns {
                            play.command(&s,Control::Right);
                            let w=play.0.as_mut().unwrap();
                            w.advance(map,0.);w.advance(map,0.2);
                        }
                        let w=play.0.as_ref().unwrap();
                        let base=w.pose;
                        let actor=w.player;
                        let face=if ctrl==Control::Forward{actor.facing}else{actor.facing.opposite()};
                        let (axis,sign)=match face{Side::North=>(2,-1.),Side::South=>(2,1.),Side::East=>(0,1.),Side::West=>(0,-1.)};
                        play.command(&s,ctrl);
                        let w=play.0.as_mut().unwrap();
                        let limit=0.06_f64.min(f64::from(cell)*0.00003).min(f64::from(body)*0.00025);
                        let tol=2.*f64::EPSILON*base.eye[axis].abs().max(1.);
                        let mut last=0.;
                        for t in 0..=200 {
                            let at=w.camera(map,10.+f64::from(t)*0.001);
                            let dist=sign*(at.eye[axis]-base.eye[axis]);
                            assert_eq!((w.pose,w.player,w.blocked),(base,actor,Some("No path this way")));
                            assert_eq!((at.yaw,at.eye[1],at.eye[2-axis]),(base.yaw,base.eye[1],base.eye[2-axis]));
                            assert!(dist>=0. && dist<=limit+tol && dist<f64::from(cell-thickness)*0.0005);
                            if t<=60 {assert!(dist>=last);}else{assert!(dist<=last);}
                            if t==60 {assert!(dist>0. && (dist-limit).abs()<tol);}
                            if t==0||t>=180 {assert_eq!(at,base);}
                            last=dist;
                            samples+=1;
                        }
                        assert!(w.bump.is_none());
                        play.command(&s,ctrl);
                        let w=play.0.as_mut().unwrap();
                        assert_eq!(w.camera(map,15.),base);
                        assert_ne!(w.camera(map,15.06),base);
                        play.command(&s,Control::Left);
                        let w=play.0.as_mut().unwrap();
                        w.advance(map,15.07);
                        assert_eq!(w.camera(map,15.07),base);
                        assert!(w.bump.is_none()&&w.blocked.is_none());
                        probes+=1;
                    }
                }
                assert_eq!(s.revision(),0);assert!(!s.unsaved()&&!s.can_undo()&&!s.can_redo());
                assert_eq!(s.map().dungeon(),&d);
                s.save().unwrap();
                assert_eq!(fs::read(file).unwrap(),before);
            }
        }
    }
    println!("camera matrix: {probes} contacts, {samples} pose samples; exact settle, bounds, legal interruption, project isolation");
}

#[test]
fn independent_held_and_interrupts() {
    let dir=tempfile::tempdir().unwrap();
    let mut editor=super::corridor(dir.path(),Some(NodeId(8)));
    editor.session.set_exterior_walls(true).unwrap();
    let s=&editor.session;
    editor.play=Playback(Some(Walk::start(s,Player::launch(s.compiled(),None).unwrap())));
    let mut h=super::harness(editor);
    let key=|repeat| egui::Event::Key{key:Key::ArrowDown,physical_key:Some(Key::ArrowDown),pressed:true,repeat,modifiers:egui::Modifiers::NONE};
    h.event(key(false));h.step();
    assert!(h.state().play.0.as_ref().unwrap().bump.is_some());
    for i in 1..=30 {
        h.event(key(true));h.step();
        if i>=8{assert!(h.state().play.0.as_ref().unwrap().bump.is_none());}
    }
    let e=h.state_mut();
    let prime=|e:&mut crate::Editor|{
        e.play.command(&e.session,Control::Back);
        let w=e.play.0.as_mut().unwrap();
        w.camera(e.session.compiled(),0.);
        assert_ne!(w.camera(e.session.compiled(),0.06),w.pose);
    };
    prime(e);e.play.pause();
    let w=e.play.0.as_mut().unwrap();
    w.set_paused(false);
    assert_eq!(w.camera(e.session.compiled(),0.08),w.pose);
    prime(e);
    e.right_open=false;
    h.run();
    let e=h.state_mut();
    assert!(e.play.0.as_ref().unwrap().bump.is_none());
    assert!(!e.play.running(&e.session));
    e.play.0.as_mut().unwrap().set_paused(false);
    prime(e);e.session.open_map(MapId(2));e.play.sync(&e.session);
    assert!(!e.play.active());
    e.session.open_map(MapId(1));
    let s=&e.session;
    e.play=Playback(Some(Walk::start(s,Player::launch(s.compiled(),None).unwrap())));
    prime(e);e.session.set_start(NodeId(10)).unwrap();e.play.sync(&e.session);
    assert!(!e.play.active());
    println!("30 repeats, Pause/Resume, hiding dock, map switch and revision change passed");
}

#[test]
fn independent_abbey(){
    use Control::*;
    let dir=std::env::temp_dir().join("abbey");
    let file=dir.join("project.json");
    let before=fs::read(&file).unwrap();
    let mut s=Session::open(&dir,None).unwrap();
    let tour=crate::preview::Tour::load(std::path::Path::new("fixtures/abbey-tour.json"),&s).unwrap();
    let mut trace=Vec::new();
    tour.write_trace(&mut trace).unwrap();
    assert!(trace==fs::read("docs/reviews/evidence/2026-12-14-i22-motion/trace.jsonl").unwrap());
    let map=s.compiled();
    let mut play=Playback(Some(Walk::start(&s,Player::launch(map,None).unwrap())));
    for (cmd,at,bump) in [(Back,288,1),(Forward,265,0),(Forward,242,0),(Forward,219,0),(Left,219,0),(Forward,218,0),(Forward,217,0),(Right,217,0),(Forward,194,0),(Forward,171,0),(Forward,171,-1),(Back,194,0)] {
        play.command(&s,cmd);
        let w=play.0.as_mut().unwrap();
        assert_eq!(w.player.node, NodeId(at));
        w.advance(map,0.);
        w.advance(map,1.);
        let initial=w.pose;
        assert_eq!(w.camera(map,1.),initial);
        let dist=w.camera(map,1.06).eye[2]-initial.eye[2];
        assert!((dist-f64::from(bump)*0.06).abs()<1e-9);
        assert_eq!(w.camera(map,1.21),initial);
        assert_eq!(w.blocked.is_some(),bump!=0);
    }
    assert!(!s.unsaved()&&!s.can_undo()&&!s.can_redo());
    assert_eq!(s.revision(),0);
    s.save().unwrap();
    assert_eq!(fs::read(file).unwrap(),before);
    println!("Abbey: independent 12-command live sequence, exact 82-line scripted trace, identical saved bytes");
}
