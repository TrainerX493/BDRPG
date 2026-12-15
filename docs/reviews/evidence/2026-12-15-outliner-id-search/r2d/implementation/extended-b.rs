    #[test]
    fn extra91_held_idles() {
        use egui::{Event,Key,PointerButton::Primary};
        let root = find_fixture();
        let mut failures = Vec::new();
        for scale in [1.,1.5] {
            for (shape, ticker) in [("split",0),("split",1),("split",3),("complete",1),("deferred",1),("deferred",2),("combined-release",1),("more",2)] {
                let mut h=workspace(Session::open(root.path(), None).unwrap(),scale);
                h.get_by_label("Tile Space #2   (1, 0)").click();h.run();
                let c=h.get_by_role(Role::TextInput).rect().center();
                let [moved,down,up]=click_events(c,Primary);
                let t=h.ctx.input(|i|i.time)+1.;
                h.input_mut().time=Some(t);
                h.input_mut().events.extend([moved,down.clone()]);
                if shape=="complete" {h.input_mut().events.push(up.clone());}
                h.step();
                h.input_mut().time=Some(t+0.080);
                if shape!="complete" {h.input_mut().events.push(up.clone());}
                h.input_mut().events.push(down);
                if shape!="deferred" {h.input_mut().events.extend(key_events(Key::Num1,"1"));}
                h.step();
                for i in 0..ticker {
                    h.input_mut().time=Some(t+0.100+0.015*f64::from(i));
                    if shape=="deferred" && i==0 {h.input_mut().events.extend(key_events(Key::Num1,"1"));}
                    if shape=="more" && i==1 {h.input_mut().events.extend(key_events(Key::Num2,"2"));}
                    h.step();
                }
                let interim=find(&h);
                h.input_mut().time=Some(t+0.160);
                h.input_mut().events.push(up.clone());
                if shape=="combined-release" {h.input_mut().events.extend(key_events(Key::Num2,"2"));}
                h.step();
                let released=find(&h);
                h.input_mut().time=Some(t+0.230);
                if !matches!(shape,"combined-release"|"more") {h.input_mut().events.extend(key_events(Key::Num2,"2"));}
                h.run();
                let final_q=find(&h);
                println!("extra91 scale={scale} shape={shape} ticker={ticker}: interim={interim:?}, released={released:?}, q={final_q:?}");
                if final_q!="12" || !listed(&h,"Tile Space #12   (3, 0)") || released!=if matches!(shape,"combined-release"|"more") {"12"} else {"1"} {
                    failures.push((scale,shape,ticker,released,final_q));
                }
                assert_eq!(h.state().session.tool,Tool::Floor);
                assert_eq!(current(&h),Some(Target::Tile(NodeId(2))));
                assert_eq!(h.state().session.revision(),0);
                let _=Event::PointerGone;
            }
        }
        assert!(failures.is_empty(),"{failures:?}");
    }
    #[test]
    fn extra91_budget() {
        use egui::{Key,PointerButton::Primary};
        let root=find_fixture();
        for scale in [1.,1.5] {
            for action in ["idle","digit","caption","focus","click"] {
                let mut h=workspace(Session::open(root.path(),None).unwrap(),scale);
                h.ctx.options_mut(|o|o.max_passes=1.try_into().unwrap());
                h.get_by_label("Tile Space #2   (1, 0)").click();h.run();
                let c=h.get_by_role(Role::TextInput).rect().center();
                h.input_mut().events.extend(click_events(c,Primary).into_iter().chain(key_events(Key::Num1,"1")));
                h.step();
                let interim=find(&h);
                let requested=h.ctx.has_requested_repaint();
                match action {
                    "idle"=>h.step(),
                    "digit"=>batch(&mut h,key_events(Key::Num2,"2")),
                    "caption"=>{let p=h.get_by_label("Open map 1 · Archive").rect().center();batch(&mut h,click_events(p,Primary));}
                    "focus"=>{h.input_mut().focused=false;batch(&mut h,[egui::Event::WindowFocused(false)]);}
                    "click"=>batch(&mut h,click_events(c,Primary)),
                    _=>unreachable!()
                }
                let q=find(&h);
                assert!(requested);
                assert_eq!(q,if action=="digit" {"12"} else {"1"});
                println!("extra91 budget scale={scale} next={action} interim={interim:?} requested={requested} final={q:?}, focus={}",h.ctx.text_edit_focused());
                assert_eq!(current(&h),Some(Target::Tile(NodeId(2))));
                assert_eq!(h.state().session.revision(),0);
            }
        }
    }
