# probes.py

R1 input. SHA-256: `da30cc780bf8321af3076e318af8b1a9ac58fcfbbd61a257ff3d1d8cfab46b92`. Read the [replay instructions](README.md).

```python
#!/usr/bin/env python3
# Run from HEAD's clean checkout with one empty disposable directory as argument.
import os, pathlib, subprocess, sys
assert subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()=='555b4f08702daa04cc64f09493e2ca348c986448'
work=pathlib.Path(sys.argv[1]).resolve()
assert work.is_dir() and all(x.name=='target' for x in work.iterdir())
src=work/'src-copy'
src.mkdir()
cmd=['git','archive','HEAD','Cargo.toml','Cargo.lock','rust-toolchain.toml','src','crates/editor-model','desktop','fixtures']
with subprocess.Popen(cmd,stdout=subprocess.PIPE) as git:
 subprocess.run(['tar','xf','-','-C',src],stdin=git.stdout,check=True)
 assert not git.wait()
def append(path,text):
 with open(src/'desktop/src'/path,'a') as f:
  f.write(text)
def inside(path,text):
 p=src/'desktop/src'/path
 s=p.read_text().rstrip()
 assert s.endswith('}')
 p.write_text(s[:-1]+text+'}\n')
append('workspace/tests/pending.rs',r'''
#[test]
fn r1_signed_field_and_first_press() {
    for scale in [1.0, 1.5] {
        for ticks in [-120i32,-115,-105,-15,-14,-5,-4,-1,0,1,4,5,14,15,105,115,120] {
            for split in [false,true] {
                let dir = tempfile::tempdir().unwrap();
                let mut h = elevation_harness(dir.path(),scale);
                h.set_size(vec2(1280.,720.)/scale);
                h.state_mut().canvas.color_elevations = split;
                h.run();
                let text = format!("{:+.2}",ticks as f64/100.);
                begin_elevation_input(&mut h,&text);
                if split {
                    h.run();
                    let expected = ticks.signum()*((ticks.abs()+5)/10);
                    assert!(caption(&h,&format!("Band {}",expected as f64/10.)));
                }
                let pos=tile_center(&h,0,0)+vec2(17.,-17.);
                elevation_button(&mut h,pos,true); elevation_button(&mut h,pos,false); h.run();
                let s=&mut h.state_mut().session;
                let cell=Cell{x:0,z:0,level:Elevation::from_tenths(ticks).unwrap()};
                assert_eq!(s.map().dungeon().at(cell),Some(NodeId(1)),"{scale} {ticks} {split}");
                assert_eq!(s.revision(),1);
                assert!(s.undo()); assert!(s.map().dungeon().floors().is_empty());
                assert!(s.redo()); assert_eq!(s.map().dungeon().at(cell),Some(NodeId(1)));
            }
        }
    }
}

#[test]
fn r1_late_digit_on_focus() {
    for scale in [1.0, 1.5] {
        for split in [0,1,2] {
            let dir=tempfile::tempdir().unwrap();
            let mut h=elevation_harness(dir.path(),scale);
            let field=h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(field);h.run();
            elevation_button(&mut h,field,true);
            if split>=1 { h.run(); }
            elevation_button(&mut h,field,false);
            if split==2 { h.run(); }
            for c in "0.15".chars(){
                h.input_mut().events.push(egui::Event::Text(c.to_string()));
                if let Some(key)=Key::from_name(&c.to_string()) { elevation_keys(&mut h,&[key]); }
                h.run();
            }
            let spin=h.get_by_role(Role::SpinButton);
            println!("scale {scale} split {split} text {:?} numeric {:?} focus {}",spin.accesskit_node().value(),spin.accesskit_node().numeric_value(),spin.is_focused());
            let pos=tile_center(&h,0,0);
            elevation_button(&mut h,pos,true);elevation_button(&mut h,pos,false);h.run();
            let s=&h.state().session;
            println!("painted {:?}, message {:?}",s.map().dungeon().floors(),h.state().message);
        }
    }
}
#[test]
fn r1_rapid_typing_first_click() {
    for scale in [1.0, 1.5] {
        for split in [0,1,2] {
            let dir=tempfile::tempdir().unwrap();
            let mut h=elevation_harness(dir.path(),scale);
            let field=h.get_by_role(Role::SpinButton).rect().center();
            h.hover_at(field);h.run();
            elevation_button(&mut h,field,true);
            if split>=1 { h.run(); }
            elevation_button(&mut h,field,false);
            if split==2 { h.run(); }
            for c in "1.15".chars(){
                h.input_mut().events.push(egui::Event::Text(c.to_string()));
                if let Some(key)=Key::from_name(&c.to_string()) { elevation_keys(&mut h,&[key]); }
                h.run();
            }
            let spin=h.get_by_role(Role::SpinButton);
            println!("scale {scale} split {split} text {:?} numeric {:?} focus {}",spin.accesskit_node().value(),spin.accesskit_node().numeric_value(),spin.is_focused());
            let pos=tile_center(&h,0,0);
            elevation_button(&mut h,pos,true);elevation_button(&mut h,pos,false);h.run();
            let s=&h.state().session;
            println!("painted {:?}, message {:?}",s.map().dungeon().floors(),h.state().message);
        }
    }
}
#[test]
fn r1_readonly() {
    for scale in [1.,1.5] {
        let dir=tempfile::tempdir().unwrap();
        let mut h=elevation_harness(dir.path(),scale);
        h.set_size(vec2(1280.,720.)/scale);
        for n in [-327680,-327679,-121,121,327669,327670] {
            h.state_mut().session.elevation=Elevation::from_tenths(n).unwrap();h.run();
            let value=n as f64/100.;
            let text=format!("Elevation {value} is read-only (edit -1.2 to 1.2)");
            assert!(caption(&h,&text),"{scale} {n}");
            let node=h.get_by_role(Role::SpinButton);
            let repr=node.accesskit_node().value().unwrap().replace('−',"-");
            assert_eq!(repr.parse::<f64>().unwrap(),value,"{scale} {n}");
            let pos=tile_center(&h,0,0);
            elevation_button(&mut h,pos,true);elevation_button(&mut h,pos,false);h.run();
            assert_eq!(h.state().session.revision(),0);
        }
    }
}
#[test]
fn r1_negative_stack() {
    for scale in [1.,1.5] {
        for colors in [false,true] {
            let dir=tempfile::tempdir().unwrap();
            let mut h=elevation_harness(dir.path(),scale);
            h.set_size(vec2(1280.,720.)/scale);
            h.state_mut().canvas.color_elevations=colors;
            for t in [-14,-10,-6,-4] {
                let s=&mut h.state_mut().session;
                s.elevation=Elevation::from_tenths(t).unwrap();
                s.begin_stroke((0.5,0.5));assert!(s.finish_stroke().unwrap());
            }
            h.run();
            h.get_by_label("Outliner").click();h.run();
            begin_elevation_input(&mut h,"-0.08");h.run();
            let pos=tile_center(&h,0,0);
            for id in [2,3,1,4] {
                elevation_button(&mut h,pos,true);h.run();elevation_button(&mut h,pos,false);h.run();
                let e=h.state();
                assert_eq!(e.canvas.inspection.current(&e.session),Some(crate::inspect::Target::Tile(NodeId(id))));
                assert_eq!(e.session.revision(),4);
                assert_eq!(e.session.elevation.tenths(),-8);
            }
        }
    }
}

#[test]
fn r1_key_low_latency() {
    for scale in [1.,1.5] {
        for native_order in [false,true] {
            for tab in [false,true] {
                let dir=tempfile::tempdir().unwrap();
                let mut h=elevation_harness(dir.path(),scale);
                begin_elevation_input(&mut h,"-0.1");h.run();
                let pos=tile_center(&h,0,0);
                if native_order {elevation_button(&mut h,pos,true);elevation_button(&mut h,pos,false);}
                h.input_mut().events.push(egui::Event::Text("5".into()));
                elevation_keys(&mut h,&[Key::Num5,Key::ArrowUp]);
                if tab {elevation_keys(&mut h,&[Key::Tab]);}
                if !native_order {elevation_button(&mut h,pos,true);elevation_button(&mut h,pos,false);}
                h.run();
                let s=&h.state().session;
                println!("scale {scale}, pointer first {native_order}, tab {tab}, painted {:?}, message {:?}",s.map().dungeon().floors(),h.state().message);
            }
        }
    }
}
''')
append('workspace/elevation.rs',r'''
#[cfg(test)]
#[test]
fn r1_all_numbers() {
    let style=egui::Style::default();
    for ticks in Elevation::MIN_TENTHS..=Elevation::MAX_TENTHS {
        let level=Elevation::from_tenths(ticks).unwrap();
        let text=style.number_formatter.format(number(level),1..=2).replace('−',"-");
        assert_eq!(text.parse::<f64>().unwrap(), ticks as f64/100.);
        assert_eq!(parse(&text), (ticks.abs()<=120).then_some(level));
        let band=ticks.signum()*((ticks.abs()+5)/10);
        assert_eq!(band_label(level),format!("Band {}",band as f64/10.));
        if ticks.abs()<=120 {
            for dir in [-1,1] {
                assert_eq!(step(level,dir).unwrap().tenths(),(ticks+dir*10).clamp(-120,120));
            }
        }
    }
}
#[cfg(test)]
#[test]
fn r1_access() {
    use egui::accesskit::{Action,ActionData,ActionRequest,Role,TreeId};
    use egui_kittest::{kittest::{NodeT,Queryable},Harness};
    for focused in [false,true] {
        let mut h=Harness::builder().build_ui_state(|ui,(id,level,msg,enabled)| {
            if !*enabled {ui.disable();}
            *id=ui.next_auto_id();
            field(ui,level,msg,false);
        },(Id::NULL,Elevation::from_level(0),None,true));
        h.run();
        if focused {h.get_by_role(Role::SpinButton).click();h.run();}
        let id=h.state().0.accesskit_id();
        let action=|action,n:Option<f64>| Event::AccessKitActionRequest(ActionRequest{action,target_node:id,target_tree:TreeId::ROOT,data:n.map(ActionData::NumericValue)});
        for ticks in -120..=120 {
            h.input_mut().events.extend([action(Action::SetValue,Some(ticks as f64/100.)),action(Action::Increment,None),action(Action::Decrement,None)]);
            h.run();
            assert_eq!(h.state().1.tenths(),ticks.min(110),"{ticks} {focused}");
        }
        h.state_mut().3=false;h.run();
        let old=h.state().1;
        let info=h.get_by_role(Role::SpinButton);
        println!("disabled node {:?} {old:?}",info.accesskit_node().is_disabled());
        h.input_mut().events.push(action(Action::Decrement,None));
        h.run();
        println!("disabled after decrement {:?}",h.state().1);
        h.input_mut().events.push(action(Action::SetValue,Some(-0.18)));
        h.run();
        println!("disabled after set {:?}",h.state().1);
    }
}
''')
append('preview/scene.rs',r'''
#[cfg(test)]
#[test]
fn r1_guide_phase() {
    use bdrpg::{dungeon::{Dungeon,Edit,Boundary,BoundaryKind,BoundaryId,NodeId},metrics::Dimensions,spatial::{Cell,Elevation,Side}};
    for mm in [251,300] {
        let lvl=Elevation::from_tenths(-126).unwrap();
        let cell=Cell{x:0,z:-1,level:lvl};
        let d=Dungeon::default().edited(&[
            Edit::SetDimensions(Dimensions{wall_height_mm:9000,elevation_mm:mm,..Dimensions::default()}),
            Edit::Paint(NodeId(1),cell),
            Edit::SetBoundary(NodeId(1),Side::South,Boundary{id:BoundaryId(1),kind:BoundaryKind::Wall})
        ]).unwrap().compile();
        let pitch=mm as f64/1000.;
        for degrees in [0f64,53.,-53.,77.,-77.] {
            let yaw=degrees.to_radians();
            let (sin,cos)=yaw.sin_cos();
            let depth=3.;
            let focal=190.5/40f64.to_radians().tan();
            let sample=|n:f64| {
                let eye=[1.-sin*depth,n*pitch+depth*32./focal,0.1+cos*depth];
                let image=render(&d,eye,yaw,[381,111]);
                let c=image[(190,87)];
                assert_ne!(c,VOID);
                c.r() as i32
            };
            for n in [-11,-10,-9,-1,0,1,9,10,11] {
                let contrast=sample(n as f64+0.5)-sample(n as f64);
                assert!(contrast>10,"mm={mm} degrees={degrees} n={n} contrast={contrast}");
                if n%10==0 { assert!(contrast>sample(n as f64+0.5)-sample((n+1) as f64)+5); }
            }
        }
    }
}
''')
append('diagnoses.rs',r'''
#[cfg(test)]
#[test]
fn r1_collision_message() {
    let cell=Cell{x:-8,z:7,level:bdrpg::spatial::Elevation::from_tenths(-115).unwrap()};
    for culprit in [EditError::Occupied(cell), EditError::EdgeOccupied(cell.edge(Side::North))] {
        let text=edit_reason(MapEditError::Edit(culprit));
        assert!(text.contains("elev. -1.15"),"{text}");
    }
}
''')
inside('workspace/inventory.rs',r'''
#[test]
fn r1_outliner() {
    for scale in [1.,1.5] {
        let dir=tempfile::tempdir().unwrap();
        let mut s=Session::create(dir.path()).unwrap();
        for tick in [-115,-104,0,113,119] {
            s.elevation=Elevation::from_tenths(tick).unwrap();
            s.begin_stroke((0.5,0.5));assert!(s.finish_stroke().unwrap());
        }
        let mut h=workspace(s,scale);
        h.set_size(egui::vec2(1280.,720.)/scale);h.run();
        h.get_by_role(Role::TextInput).click();h.run();type_keys(&mut h,"1");
        assert!(shown(&h,"Elev. -1.15 · 1 of 1 Tile Space"));
        h.get_by_label("Tile Space #1   (0, 0)").click();h.run();
        h.get_by_value("Cell (0, 0)\nElevation -1.15 · -2.875 m");
        assert_eq!(h.state().session.elevation.tenths(),119);
        assert_eq!(h.state().session.revision(),5);
    }
}
''')
env=dict(os.environ,CARGO_TARGET_DIR=str(work/'target'),CARGO_BUILD_JOBS='2',CARGO_NET_OFFLINE='true',CARGO_PROFILE_DEV_DEBUG='0')
subprocess.run(['cargo','test','--manifest-path','desktop/Cargo.toml','--locked','--offline','--bin','bdrpg-editor','--','r1_','--test-threads=1','--nocapture'],cwd=src,env=env,check=True)

```
