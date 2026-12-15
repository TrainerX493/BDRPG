    #[test]
    fn review_r1c_ordered_replacement() {
        let mut totals = [0,0];
        for scale in [1., 1.5] {
          for paste in [false, true] {
            for (arrow, sign) in [(Key::ArrowUp, 1), (Key::ArrowDown, -1)] {
              for order in ["first", "last", "both"] {
                for split in [true, false] {
                  for delayed in [false, true] {
                    let root = tempfile::tempdir().unwrap();
                    let mut h = elevation_harness(root.path(), scale);
                    begin_elevation_input(&mut h,"3.1");
                    h.run();
                    // A nudge before Ctrl+A is superseded by the subsequent replacement.
                    if order != "last" {
                        elevation_keys(&mut h,&[arrow]);
                        if split { h.run(); }
                    }
                    for pressed in [true, false] {
                        h.input_mut().events.push(egui::Event::Key {
                            key: Key::A, physical_key: None, pressed, repeat: false,
                            modifiers: egui::Modifiers::COMMAND,
                        });
                    }
                    if split { h.run(); }
                    if paste {
                        h.input_mut().events.push(egui::Event::Paste("6.0".into()));
                    } else {
                        for c in ["6", ".", "0"] {
                            h.input_mut().events.push(egui::Event::Text(c.into()));
                        }
                    }
                    if order != "first" {
                        if split { h.run(); }
                        elevation_keys(&mut h,&[arrow]);
                    }
                    let shown = if delayed {
                        h.run();
                        let spin = h.get_by_role(Role::SpinButton);
                        let value = spin.accesskit_node().value().unwrap();
                        Some(value.replace('−', "-").parse::<Elevation>().unwrap().tenths())
                    } else {
                        None
                    };
                    let pos = tile_center(&h,0,0);
                    elevation_button(&mut h,pos,true);
                    elevation_button(&mut h,pos,false);
                    h.run();
                    let s = &h.state().session;
                    let painted = s.map().dungeon().floors().values().next().unwrap().level.tenths();
                    assert_eq!(s.revision(), 1);
                    assert_eq!(s.elevation.tenths(), painted);
                    let expected = if order == "first" {60} else {60 + sign};
                    let matches = painted == expected && shown.is_none_or(|value| value == expected);
                    println!("case scale={scale} paste={paste} arrow={arrow:?} order={order} split={split} delayed={delayed} shown={shown:?} painted={painted} expected={expected} matches={matches}");
                    assert!(h.state_mut().session.undo());
                    assert!(h.state().session.map().dungeon().floors().is_empty());
                    assert!(h.state_mut().session.redo());
                    assert_eq!(h.state().session.map().dungeon().floors().values().next().unwrap().level.tenths(), painted);
                    totals[usize::from(!matches)] += 1;
                  }
                }
              }
            }
          }
        }
        println!("R1c order matrix: {} matched, {} mismatched",totals[0],totals[1]);
        assert_eq!(totals[1],0,"a superseded arrow was applied to the replacement");
    }
