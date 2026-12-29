from review import *
def add(file,code):
    return [(file.read_text()[-200:],file.read_text()[-200:]+'\n'+code)]
probes={
'compare/tests.rs': r'''
#[test]
fn independent_intervals() {
    let mut counts = BTreeMap::new();
    let mut shifted = 0;
    let mut fixed = 0;
    let lo = Elevation::MIN_TENTHS;
    let hi = Elevation::MAX_TENTHS;
    let mut band: i64 = -4000;
    for t in lo..=hi {
        let h = i64::from(t);
        while h > 100*band+50 {band += 1;}
        assert!(100*band-50<h);
        let level = at(t);
        assert_eq!(i64::from(view_band(level)), band);
        *counts.entry(band).or_insert(0) += 1;
        for off in [0, -1, 1, 49, 50, 51, -49, -50, -51, MAX_HEIGHT_TENTHS, -MAX_HEIGHT_TENTHS] {
            let delta = h+i64::from(off);
            let mut s = Settings::new(MapId(2));
            s.offset.height_tenths=off;
            for n in [-3277,-2,-1,0,1,2,3277] {
                let c = i64::from(n)*100;
                assert_eq!(s.filter(n).shows(level), c-50<delta && delta<=c+50, "follow {t} {off} {n}");
                shifted+=1;
                if (-1..=1).contains(&n) {
                    s.band = Band::Fixed(n);
                    assert_eq!(s.filter(-1).shows(level), c-50<h && h<=c+50,"fixed {t} {off} {n}");
                    s.band=Band::Follow;
                    fixed+=1;
                }
            }
        }
    }
    for (&n,&count) in &counts {
        assert_eq!(count, (100*n+50).min(i64::from(hi))-(100*n-51).max(i64::from(lo)-1)-1);
    }
    println!("stored [{lo},{hi}] groups {} ends {:?} {:?} follow {shifted} fixed {fixed}",counts.len(),counts.first_key_value(),counts.last_key_value());
}
'''.replace('(100*n-51).max(i64::from(lo)-1)-1','(100*n-50).max(i64::from(lo)-1)'),
'canvas.rs': r'''
#[test]
fn independent_stack() {
    use bdrpg::dungeon::NodeId;
    let root = tempfile::tempdir().unwrap();
    let heights = [-151,-150,-149,-50,-49,0,49,50,51,60,63,100,150,151];
    let mut session = authored_row(root.path(), heights.iter().enumerate().map(|(i,&t)|
        (if i==7 || i==9 {0} else {i as i32+1}, Elevation::from_tenths(t).unwrap())));
    let mut canvas = Canvas::new(None);
    let in_band = |h: i32| (-3i32..=3).find(|&n| 100*n-50<h && h<=100*n+50).unwrap();
    for brush in [-120,-51,-50,-49,0,49,50,51,55,56,63,120] {
        let level = Elevation::from_tenths(brush).unwrap();
        session.elevation=level;
        let n = in_band(brush);
        let hits=inspect::hits(session.map().dungeon(), pos2(0.5,0.5),level,24.);
        let best=if brush<=50 {50} else {60};
        assert_eq!(hits[0],Target::Tile(NodeId(if best==50 {8} else {10})));
        for color in [false,true] {
            canvas.plan.rebuild(&session,level,color,true);
            let plan=&canvas.plan;
            let mut groups=std::collections::BTreeMap::new();
            for (i,&h) in heights.iter().enumerate() {
                let x=if i==7 || i==9 {0} else {i as i32+1};
                if x==0 && h!=best {continue}
                let pos=pos2(x as f32+0.5,0.5);
                let full=plan.floors.iter().find(|(r,_)|r.contains(pos));
                let ghost=plan.ghosts.iter().find(|(r,_)|r.contains(pos));
                let m=in_band(h);
                assert_eq!(full.map(|(_,l)|l.tenths()),(n==m).then_some(h));
                assert_eq!(ghost.is_some(),m!=n && (color || n.abs_diff(m)==1));
                if color || n==m {
                    let pigment=if let Some((_,l))=full {elevation_color(*l)} else {ghost.unwrap().1};
                    assert_eq!(*groups.entry(m).or_insert(pigment),pigment);
                } else if let Some((_,c))=ghost {assert_eq!(*c,if h>brush {ABOVE} else {BELOW});}
            }
            if color {assert_eq!(groups.values().collect::<std::collections::HashSet<_>>().len(),groups.len());}
            assert!(plan.walls.iter().all(|(e,_)|in_band(e.level().tenths())==n));
            println!("brush {brush} band {n} color {color} stack {best} full {:?} ghosts {:?} groups {:?}",plan.floors,plan.ghosts,groups);
        }
    }
}
''',
'workspace/tests/pending.rs': r'''
#[test]
fn independent_identity() {
    let root = tempfile::tempdir().unwrap();
    let mut h = elevation_harness(root.path(),1.5);
    let s=&mut h.state_mut().session;
    let path=s.directory().to_owned();
    for (x,t) in [(0,50),(1,60),(2,0)] {
        s.elevation=Elevation::from_tenths(t).unwrap();
        s.begin_stroke((x as f32+0.5,0.5));
        assert!(s.finish_stroke().unwrap());
    }
    s.elevation=Elevation::from_level(0);
    h.run();
    for (x,height) in [(0,"0.51"),(1,"0.63"),(2,"1.20")] {
        begin_elevation_input(&mut h,height);
        let at=tile_center(&h,x,0);
        for pressed in [true,false] {elevation_button(&mut h,at,pressed)}
        h.run();
        println!("paint {x} {height} {:?}",h.state().session.map().dungeon().floors());
    }
    let s=&mut h.state_mut().session;
    let map=s.map().dungeon();
    for (x,t,id) in [(0,51,1),(1,63,2),(2,0,3),(2,120,4)] {
        assert_eq!(map.at(Cell{x,z:0,level:Elevation::from_tenths(t).unwrap()}),Some(NodeId(id)));
    }
    assert_eq!(map.floors().len(),4);
    let saved=map.records();
    assert!(s.undo());
    assert!(s.redo());
    s.save().unwrap();
    assert_eq!(Session::open(&path,None).unwrap().map().dungeon().records(),saved);
}
''',
'workspace/tests/compare.rs': r'''
#[test]
fn independent_cancellation() {
    use crate::compare::{Band,Settings};
    for escape in [false,true] {
        let root=tempfile::tempdir().unwrap();
        let mut e=editor(root.path());
        let mut settings=Settings::new(REFERENCE);
        settings.band=Band::Fixed(-1);
        e.canvas.comparisons.start(&e.session,settings).unwrap();
        let mut h=harness_for(e);
        let saved=files(h.state().session.directory());
        h.ctx.options_mut(|opt| opt.max_passes=1.try_into().unwrap());
        h.get_by_label("Layers").click();
        h.run();
        for i in 0..6 {
            h.get_by_label("Band elevation").click();
            h.run();
            h.key_press_modifiers(egui::Modifiers::COMMAND,egui::Key::A);
            h.get_by_label("Band elevation").type_text(if i%2==0 {"0"} else {"1"});
            h.run();
            let owner=h.ctx.memory(|m|m.focused()).unwrap();
            let pass=h.ctx.cumulative_pass_nr();
            assert!(h.get_by_label("Band elevation").is_focused());
            if escape {
                h.input_mut().events.push(egui::Event::Key{key:egui::Key::Escape, physical_key:Some(egui::Key::Escape),pressed:true,repeat:false,modifiers:egui::Modifiers::NONE});
            } else {
                let pos=h.get_by_label("Layers").rect().center();
                elevation_button(&mut h,pos,true);
                elevation_button(&mut h,pos,false);
            }
            h.step();
            assert!(!egui::Popup::is_any_open(&h.ctx));
            h.get_by_label("Layers").click_accesskit();
            h.step();
            assert_eq!(pass+2,h.ctx.cumulative_pass_nr());
            let value=h.state().canvas.comparisons.get(ACTIVE).unwrap().band;
            println!("escape {escape} pass {pass} field {owner:?} reopened {} {value:?}",pass+2);
            assert_eq!(value,Band::Fixed(-1));
            assert!(egui::Popup::is_any_open(&h.ctx));
            h.run();
        }
        assert_eq!(saved,files(h.state().session.directory()));
        assert!(!h.state().session.unsaved());
    }
}
'''
}
edits={f:add(w/'desktop/src'/f,body) for f,body in probes.items()}
specimen('probe',edits,['compare::tests::independent_intervals','canvas::independent_stack','workspace::tests::pending::independent_identity','workspace::tests::compare::independent_cancellation'],True,True)
