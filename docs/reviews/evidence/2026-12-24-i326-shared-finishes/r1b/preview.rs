use bdrpg::dungeon::{Finish, NodeId};
use bdrpg::spatial::Elevation;
use editor_model::{BrushShape, Session};
fn main() {
    let mut s = Session::open(
        std::path::Path::new(&std::env::args().nth(1).unwrap()),
        None,
    )
    .unwrap();
    let pos = (1.5, 0.5);
    s.elevation = Elevation::from_tenths(30).unwrap();
    s.set_smooth_paint_default(true);
    for shape in [
        BrushShape::Freehand,
        BrushShape::Line,
        BrushShape::Rectangle,
    ] {
        s.brush_shape = shape;
        let pred = s.would_change(pos);
        let cells = s.preview_stroke(pos).unwrap().cells().to_vec();
        let old = s.revision();
        s.begin_stroke(pos);
        let actual = s.finish_stroke().unwrap();
        let finish = s.map().dungeon().finish(NodeId(1), NodeId(3));
        println!("{shape:?} would_change={pred} preview={cells:?} finish_stroke={actual} revision {old}->{} finish={finish:?}",s.revision());
        assert_eq!(finish, Some(Finish::Ramp));
        assert!(!s.would_change(pos));
        s.begin_stroke(pos);
        assert!(!s.finish_stroke().unwrap());
        assert!(s.undo());
    }
}
