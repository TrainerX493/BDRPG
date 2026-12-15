#[test]
fn geometry_r1f() {
    use bdrpg::spatial::Cell;
    use crate::canvas::View;
    fn setup(root:&std::path::Path, tool:Tool,w:f32,height:f32,scale:f32,zoom:f32,base:i16,text:&str) -> Harness<'static,Editor> {
        let mut editor=crate::shortcuts::tests::editor(root);
        if zoom>0. {
            editor.canvas.set_view(View::new(vec2(0.5,0.5),zoom));
        } else {
            editor.canvas.switch_map(None);
        }
        let s=&mut editor.session;
        if tool==Tool::Fill {
            s.elevation=text.parse().unwrap();
            for (x,z) in [(0.,-1.),(1.,0.),(0.,1.),(-1.,0.)] {
                s.begin_stroke((x+0.5,z+0.5));
                assert!(s.finish_stroke().unwrap());
            }
        }
        s.elevation=Elevation::from_level(base);
        s.tool=tool;
        let mut h=Harness::builder().with_size(vec2(w,height)/scale).with_pixels_per_point(scale)
            .build_ui_state(|ui,ed|{
                let ctx=ui.ctx();
                crate::shortcuts::route(ctx,ed);
                let mut root=egui::Ui::new(ctx.clone(),"root".into(),
                    egui::UiBuilder::new().layer_id(egui::LayerId::background()).max_rect(ctx.viewport_rect()));
                show(&mut root,ed);
            },editor);
        h.run();
        h
    }
    let frame=|t:&Harness<'_,Editor>| t.state().canvas.drawn.unwrap().0;
    for scale in [1.,1.5] {
        for tool in [Tool::Floor,Tool::Fill] {
            let root=tempfile::tempdir().unwrap();
            let mut g=setup(root.path(),tool,1280.,720.,scale,12.,0,"-11.7");
            let mut widths=vec![];
            for width in (1160..1270).step_by(3) {
                g.set_size(vec2(width as f32,720.));
                g.state_mut().session.elevation=Elevation::from_level(0);g.run();
                let a=frame(&g).top();
                g.state_mut().session.elevation=Elevation::from_level(-12);g.run();
                let b=frame(&g).top();
                if (b-a).abs()>5. {widths.push(width);}
            }
            println!("RANGE {scale} {tool:?} {widths:?}");
            if widths.is_empty(){continue;}
            let width=widths[widths.len()/2] as f32;
            let narrow=width-440.;
            for case in ["plain1280","plain1366","repeat","center","south","north","east","west","settled","signedzero","reverse","limit","initial","pane1280","pane1366"] {
                for split in [false,true] {
                    let (w,height)=match case{
                        "plain1280"|"pane1280"=>(1280.,720.),
                        "plain1366"|"pane1366"=>(1366.,768.),
                        _=>(width*scale,720.),
                    };
                    if case.starts_with("pane") && scale>1.{continue;}
                    let zoom=match case{"initial"=>0.,"north"|"south"|"east"|"west"=>40.,_=>12.};
                    let base=if case=="reverse"{-12}else{0};
                    let text=match case{"signedzero"|"reverse"=>"-0.0","limit"=>"-12",_=>"-11.7"};
                    let root=tempfile::tempdir().unwrap();
                    let mut t=setup(root.path(),tool,w,height,scale,zoom,base,text);
                    if case.starts_with("plain") && !split {
                        for phase in 0..2 {
                            let rect=frame(&t);
                            let vis=t.output().shapes.iter().filter_map(|shape|match &shape.shape {
                                egui::Shape::Text(x) if matches!(x.galley.text(),"Exterior walls"|"Smooth for new floors"|"Freehand"|"Line"|"Rectangle"|"Size"|"1"|"2"|"3"|"Contiguous"|"Boundary-aware"|"All matching") && x.pos.x>=rect.left() && x.pos.x<rect.right() && x.pos.y<rect.top()=>{
                                    let r=x.visual_bounding_rect();Some((x.galley.text(),r,shape.clip_rect,shape.clip_rect.expand(1.).contains_rect(r)&&!x.galley.elided))},
                                _=>None
                            }).collect::<Vec<_>>();
                            println!("VIS {scale} {tool:?} {case} {phase} {vis:?}");
                            t.step();t.run();
                        }
                    }
                    if case.starts_with("pane"){
                        let f=frame(&t);
                        let at=f.left_center()-vec2(2.,0.);
                        let end=f.left_center()+vec2(f.width()-narrow,0.);
                        t.hover_at(at);t.run();
                        t.drag_at(at);t.run();
                        t.hover_at(end);t.run();t.drop_at(end);t.run();
                        println!("DRAG {case} old={f:?} at={at:?} end={end:?} now={:?}",frame(&t));
                    }
                    t.state_mut().session.set_smooth_paint_default(true);
                    begin_elevation_input(&mut t,text);t.run();
                    if case=="settled" {
                        t.key_press(Key::Enter);t.run();
                    }
                    let before=frame(&t);
                    let at=tile_center(&t,0,0)+match case{
                        "north"=>vec2(0.,-16.),"south"=>vec2(0.,16.),"west"=>vec2(-16.,0.),"east"=>vec2(16.,0.),_=>vec2(0.,0.)};
                    t.hover_at(at);t.run();
                    let (shown,v)=t.state().canvas.drawn.unwrap();
                    let world=v.to_world(shown,at);
                    let pre=t.state().session.map().dungeon().clone();
                    let rev=t.state().session.revision();
                    assert_eq!(before,shown);
                    assert_eq!((world.x.floor() as i32,world.y.floor() as i32),(0,0));
                    elevation_button(&mut t,at,true);
                    if split{t.run();}
                    elevation_button(&mut t,at,false);t.run();
                    let (after,v2)=t.state().canvas.drawn.unwrap();
                    let post=v2.to_world(after,at);
                    let s=&mut t.state_mut().session;
                    let level=text.parse().unwrap();
                    let d=s.map().dungeon().clone();
                    let target=d.at(Cell{x:0,z:0,level});
                    let added:Vec<_>=d.floors().iter().filter(|(id,_)|!pre.floors().contains_key(*id)).map(|(id,c)|(id.0,c.x,c.z,c.level.tenths())).collect();
                    let gone:Vec<_>=pre.floors().iter().filter(|(id,_)|!d.floors().contains_key(*id)).map(|(id,c)|(id.0,c.x,c.z,c.level.tenths())).collect();
                    let agree=target.is_some_and(|id|d.smooth_uphill(id))&&gone.is_empty()&&added.len()==1;
                    println!("GEO {scale} {tool:?} {case} split={split} {w}x{height} zoom={} base={base} text={text} pos={at:?} rect={shown:?} top2={} before=({:.3},{:.3}) after=({:.3},{:.3}) rev={rev}->{} added={added:?} gone={gone:?} agree={agree}",v.zoom,after.top(),world.x,world.y,post.x,post.y,s.revision());
                    if s.revision()!=rev {
                        assert!(s.undo());assert_eq!(s.revision(),rev);assert_eq!(s.map().dungeon().floors(),pre.floors());assert_eq!(s.map().dungeon().smooth_uphill_tiles().count(),0);
                        assert!(s.redo());assert_eq!(s.map().dungeon(),&d);
                    }
                }
            }
        }
    }
}
