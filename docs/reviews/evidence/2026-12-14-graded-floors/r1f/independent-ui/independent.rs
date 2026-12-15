#[test]
fn ux_probe_keys() {
    for scale in [1., 1.5] {
        for (initial, keys, expected) in [
            ("3.1", "Sp T", 31), ("3.1", "Enter T", 31),
            ("3.1", "U Enter T", 32), ("3.1", "A 6 Enter T", 60),
            ("3.1", "U Enter ST", 32), ("3.1", "U A - 0 . 6 Enter ST", -6),
            ("3.1", "A 6 U Enter T", 61),
            ("3.1", "A - 0 . 6 U Enter T", -5),
            ("3.1", "U U Enter T", 33),
            ("3.1", "U A 6 T T", 60),
            ("3.1", "T Sp", 31), ("3.1", "U Enter T Sp", 32),
            ("3.1", "A 6 ST", 60), ("3.1", "A 6 T", 60),
            ("3.1", "A 6 T U", 60), ("3.1", "A x T", 0),
            ("3.1", "A - Enter T", 0), ("3.1", "A - Esc", 0),
            ("3.1", "A 6 Esc", 0),
            ("3.1", "U A 6 Enter T Enter", 60),
        ] {
            let tokens:Vec<_> = keys.split(' ').collect();
            let mut plans=std::collections::BTreeSet::new();
            plans.insert(0);
            plans.insert((1usize<<(tokens.len()-1))-1);
            for j in 0..tokens.len()-1 {plans.insert(1usize<<j);}
            for mask in plans {
                let root=tempfile::tempdir().unwrap();
                let mut h=elevation_harness(root.path(),scale);
                h.get_by_label(NEW_FLOORS).click(); h.run();
                assert!(h.state().session.smooth_paint_default());
                begin_elevation_input(&mut h,initial); h.run();
                let initial_walls=h.state().session.map().dungeon().exterior_walls();
                let mut next=0;
                for j in 0..tokens.len() {
                    if j==tokens.len()-1 || mask & (1usize<<j) != 0 {
                        let seq=tokens[next..=j].join(" ");
                        h.input_mut().events.extend(crate::input::raw_keys(&seq)); h.run();
                        next=j+1;
                    }
                }
                let s=&h.state().session;
                let walls=s.map().dungeon().exterior_walls()!=initial_walls;
                let focused=h.get_by_label("Exterior walls").is_focused();
                let smooth=s.smooth_paint_default();
                let rev=s.revision();
                assert_eq!(rev, u64::from(walls));
                let ticks=s.elevation.tenths();
                let first=tile_center(&h,0,0);
                let mut floor=None;
                if expected!=0 {
                    elevation_button(&mut h,first,true); h.step();
                    elevation_button(&mut h,first,false); h.run();
                    let s=&mut h.state_mut().session;
                    let d=s.map().dungeon();
                    let (&id,cell)=d.floors().iter().next().unwrap();
                    floor=Some((id.0, cell.x, cell.z, cell.level.tenths(), d.smooth_uphill(id)));
                    assert_eq!(s.revision(),rev+1);
                    assert!(s.undo());assert_eq!(s.revision(),rev);
                    assert!(s.map().dungeon().floors().is_empty());
                    assert!(s.redo());assert_eq!(s.revision(),rev+1);
                    assert_eq!(s.map().dungeon().smooth_uphill(id),smooth);
                }
                println!("UXKEY {scale} [{keys}] mask={mask} want={expected} got={ticks} exterior_focus={focused} changed={walls} smooth={smooth} rev={rev} cell={floor:?}");
            }
        }
    }
}

#[test]
fn ux_probe_width() {
    for scale in [1., 1.5] {
        let root=tempfile::tempdir().unwrap();
        let mut h=elevation_harness(root.path(),scale);
        let mut widths=vec![1280./scale,1366./scale, 1440./scale, 1536./scale, 1600./scale];
        widths.extend((800..1340).step_by(5).map(|x|x as f32));
        let mut changes=0;
        for width in widths {
            let height=720./scale;
            h.set_size(vec2(width,height));
            h.state_mut().session.elevation=Elevation::from_level(0);
            h.run();
            let frame=h.state().canvas.drawn.unwrap().0;
            let a=frame.top();
            h.state_mut().session.elevation=Elevation::from_level(-12);
            h.run();
            let b=h.state().canvas.drawn.unwrap().0.top();
            if (b-a).abs()<5. {continue;}
            changes+=1;
            println!("UXWRAP {scale} width={width} 0={a} -12={b}");
            for split in [false,true] {
                let root=tempfile::tempdir().unwrap();
                let mut t=elevation_harness(root.path(),scale);
                t.set_size(vec2(width,height)); t.run();
                begin_elevation_input(&mut t,"-11.7"); t.run();
                let before=t.state().canvas.drawn.unwrap().0;
                let pos=tile_center(&t,0,0)-vec2(0.,16.);
                t.hover_at(pos);t.run();
                elevation_button(&mut t,pos,true); if split {t.run();}
                let middle=t.state().canvas.drawn.unwrap().0;
                elevation_button(&mut t,pos,false); t.run();
                let after=t.state().canvas.drawn.unwrap().0;
                let actual:Vec<_>=t.state().session.map().dungeon().floors().values()
                    .map(|c|(c.x,c.z,c.level.tenths())).collect();
                let agree=actual==[(0,0,-117)];
                println!("UXBLUR {scale} width={width} split={split} before={before:?} mid={middle:?} after={after:?} pos={pos:?} actual={actual:?} agree={agree}");
            }
            if changes==6 {break;}
        }
    }
}

#[test]
fn ux_probe_stack() {
    use bdrpg::spatial::Cell;
    use crate::inspect::Target;
    for scale in [1.,1.5] {
        let root=tempfile::tempdir().unwrap();
        let mut h=elevation_harness(root.path(),scale);
        let s=&mut h.state_mut().session;
        let values=[-15,-14,-5,-4,0,4,5,7,13,14,15];
        for (i,tick) in values.into_iter().enumerate() {
            s.elevation=Elevation::from_tenths(tick).unwrap();
            s.set_smooth_paint_default(i%2==0);
            s.begin_stroke((0.5,0.5));assert!(s.finish_stroke().unwrap());
        }
        let rank=|e:i32| e.signum()*((e.abs()+5)/10);
        for height in -21..=21 {
            let s=&mut h.state_mut().session;
            s.elevation=Elevation::from_tenths(height).unwrap();
            let mut order=values.to_vec();
            order.sort_by_key(|t| ((rank(*t)-rank(height)).abs(),(*t-height).abs(),*t));
            let d=s.map().dungeon();
            let pos=egui::pos2(0.5,0.5);
            let expected:Vec<_>=order.iter().map(|t|Target::Tile(d.at(Cell{x:0,z:0,level:Elevation::from_tenths(*t).unwrap()}).unwrap())).collect();
            for zoom in [2.,9.,40.,160.] {
                let got:Vec<_>=crate::inspect::hits(d,pos,s.elevation,zoom).into_iter().filter(|t| matches!(t, Target::Tile(_))).collect();
                assert_eq!(got, expected, "{height}@{zoom}");
            }
            let prior=d.clone();
            s.tool=Tool::Erase;
            let cell=Cell{x:0,z:0,level:s.elevation};
            let erased=prior.at(cell);
            s.begin_stroke((0.5,0.5));
            assert_eq!(s.finish_stroke().unwrap(),erased.is_some());
            if let Some(id)=erased {
                let d=s.map().dungeon();
                assert!(!d.smooth_uphill(id));
                assert_eq!(d.floors().len(),prior.floors().len()-1);
                for &i in d.floors().keys(){assert_eq!(d.smooth_uphill(i),prior.smooth_uphill(i));}
                assert!(s.undo());assert_eq!(s.map().dungeon(),&prior);
            }
        }
        println!("UXSTACK {scale} 43 heights x 4 zooms x 11 ordered IDs and 43 exact erase checks");
    }
}

#[test]
fn ux_probe_sizes() {
    use bdrpg::spatial::Cell;
    for (w,height) in [(1280.,720.),(1366.,768.)] {
        for scale in [1.,1.5] {
            for tool in [Tool::Floor,Tool::Fill] {
                let root=tempfile::tempdir().unwrap();
                let mut h=elevation_harness(root.path(),scale);
                h.set_size(vec2(w,height)/scale);
                let s=&mut h.state_mut().session;
                let level="-11.7".parse().unwrap();
                if tool==Tool::Fill {
                    s.elevation=level;
                    for (x,z) in [(0.,1.), (1.,0.),(-1.,0.),(0.,-1.)] {
                        s.begin_stroke((x+0.5,z+0.5));assert!(s.finish_stroke().unwrap());
                    }
                    s.elevation=Elevation::from_level(0);
                    s.tool=tool;
                }
                h.run();
                let revision=h.state().session.revision();
                for phase in ["initial","focused","settled"] {
                    if phase=="focused" {
                        h.get_by_label(NEW_FLOORS).click();h.run();
                        assert!(h.state().session.smooth_paint_default());
                        assert_eq!(h.state().session.revision(),revision);
                        begin_elevation_input(&mut h,"-11.7");h.run();
                    } else if phase=="settled" {
                        let at=tile_center(&h,0,0)-vec2(0.,15.);
                        elevation_button(&mut h,at,true);h.run();elevation_button(&mut h,at,false);h.run();
                        let s=&h.state().session;
                        let actual:Vec<_>=s.map().dungeon().floors().iter()
                            .filter(|(id,_)|s.map().dungeon().smooth_uphill(**id)).map(|(id,c)|(id.0,c.x,c.z,c.level.tenths())).collect();
                        let ok=s.revision()==revision+1 && s.map().dungeon().at(Cell{x:0,z:0,level}).is_some_and(|id|s.map().dungeon().smooth_uphill(id));
                        println!("UXFIRST {w}x{height} {scale} {tool:?} rev={revision} -> {} actual={actual:?} expected=(0,0,-117) agree={ok}",s.revision());
                    }
                    let frame=h.state().canvas.drawn.unwrap().0;
                    let exterior=h.get_by_label("Exterior walls").rect();
                    let smooth=h.get_by_label(NEW_FLOORS).rect();
                    let field=h.get_by_role(Role::SpinButton).rect();
                    let list=h.output().shapes.iter().filter_map(|s|match &s.shape {
                        egui::Shape::Text(t) if matches!(t.galley.text(),"Map View"|"Elevation"|"Exterior walls"|"Smooth for new floors"|"Freehand"|"Line"|"Rectangle"|"Size"|"1"|"2"|"3"|"Contiguous"|"Boundary-aware"|"All matching"|"Band 0"|"Band -12") && t.pos.x>=frame.left() && t.pos.x<frame.right() && t.pos.y<frame.top()=>{
                            let r=t.visual_bounding_rect();
                            Some((t.galley.text(),r,s.clip_rect.expand(1.).contains_rect(r)&&!t.galley.elided))
                        },
                        _=>None
                    }).collect::<Vec<_>>();
                    println!("UXSIZE {w}x{height} {scale} {tool:?} {phase} map={frame:?} field={field:?} exterior={exterior:?} smooth={smooth:?} visible={list:?}");
                }
            }
        }
    }
}
