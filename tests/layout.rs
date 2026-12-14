use bdrpg::chunked::Chunked;
use bdrpg::dungeon::NodeId;
use bdrpg::layout::{
    Anchor, AnchorId, AnchorRef, Layout, LayoutEdit, LayoutError, Surface, SurfaceId, SurfaceRef,
};
use bdrpg::metrics::Dimensions;
use bdrpg::spatial::{Cell, Elevation};

fn rectangle(min: [i64; 2], max: [i64; 2], level: i16) -> Surface {
    Surface {
        min,
        max,
        level: Elevation::from_level(level),
    }
}

#[test]
fn coincident_owners_and_anchors_keep_separate_identities() {
    let id = NodeId(1);
    let floors = Chunked::from_iter([(id, Cell::new(0, 0, 0))]);
    let mut map = Layout::default();
    let low = rectangle([-1, 0], [6, 4], 0);
    let high = rectangle([-1, 0], [6, 4], 4);
    for (id, surface) in [(SurfaceId(1), low), (SurfaceId(2), high)] {
        map.apply(LayoutEdit::AddSurface(id, surface), &floors)
            .unwrap();
    }
    let custom = SurfaceRef::Custom(SurfaceId(1));
    let upper = SurfaceRef::Custom(SurfaceId(2));
    let floor = SurfaceRef::Floor(id);
    for (id, owner, offset) in [
        (AnchorId(1), floor, [2, 2]),
        (AnchorId(2), custom, [3, 2]),
        (AnchorId(3), upper, [3, 2]),
    ] {
        map.apply(LayoutEdit::AddAnchor(id, Anchor { owner, offset }), &floors)
            .unwrap();
    }
    assert_eq!(map.subgrid_meters(Dimensions::default()), 0.5);
    assert_eq!(
        map.surfaces_at([2, 2], Elevation::from_level(0), &floors),
        [floor, custom]
    );
    assert_eq!(
        map.surfaces_at([2, 2], Elevation::from_level(4), &floors),
        [upper]
    );
    assert_eq!(
        map.anchors_at([2, 2], Elevation::from_level(0), &floors),
        [
            AnchorRef::Floor(id),
            AnchorRef::Custom(AnchorId(1)),
            AnchorRef::Custom(AnchorId(2))
        ]
    );
    assert_eq!(
        map.anchors_at([2, 2], Elevation::from_level(4), &floors),
        [AnchorRef::Custom(AnchorId(3))]
    );

    map.apply(LayoutEdit::RemoveSurface(SurfaceId(1)), &floors)
        .unwrap();
    assert_eq!(map.next_surface_id(), Some(SurfaceId(3)));
    assert_eq!(map.next_anchor_id(), Some(AnchorId(4)));
    assert_eq!(
        map.anchors_at([2, 2], Elevation::from_level(0), &floors),
        [AnchorRef::Floor(id), AnchorRef::Custom(AnchorId(1))]
    );
    assert_eq!(Layout::from_records(&map.records(), &floors).unwrap(), map);
    let before = map.clone();
    assert!(map
        .apply(
            LayoutEdit::AddAnchor(
                AnchorId(2),
                Anchor {
                    owner: floor,
                    offset: [0, 0]
                }
            ),
            &floors
        )
        .is_err());
    assert_eq!(map, before);
}

#[test]
fn cardinal_extremes_center_exactly_and_anchors_ride_their_owner() {
    let id = NodeId(u64::MAX);
    let mut floors = Chunked::from_iter([(id, Cell::new(i32::MAX, i32::MIN, i16::MAX))]);
    let mut map = Layout::default();
    map.apply(LayoutEdit::SetSubdivisions(65534), &floors)
        .unwrap();
    let w = i64::from(map.subdivisions());
    let cell = map.surface(SurfaceRef::Floor(id), &floors).unwrap();
    assert_eq!(cell.min, [i64::from(i32::MAX) * w, i64::from(i32::MIN) * w]);
    assert_eq!(
        cell.max,
        [(i64::from(i32::MAX) + 1) * w, (i64::from(i32::MIN) + 1) * w]
    );
    let center = map.anchor(AnchorRef::Floor(id), &floors).unwrap();
    assert_eq!(center.position, [cell.min[0] + w / 2, cell.min[1] + w / 2]);
    let corner = Anchor {
        owner: SurfaceRef::Floor(id),
        offset: [w, 0],
    };
    map.apply(LayoutEdit::AddAnchor(AnchorId(1), corner), &floors)
        .unwrap();
    floors.insert(id, Cell::new(-1, 1, i16::MIN));
    let moved = map.anchor(AnchorRef::Custom(AnchorId(1)), &floors).unwrap();
    assert_eq!(moved.position, [0, w]);
    assert_eq!(moved.level, Elevation::from_level(i16::MIN));
}

#[test]
fn resizing_preserves_authored_world_positions_or_rolls_back() {
    let floors = Chunked::default();
    let mut map = Layout::default();
    let surface = SurfaceId(4);
    map.apply(
        LayoutEdit::AddSurface(surface, rectangle([-4, -4], [12, 4], 0)),
        &floors,
    )
    .unwrap();
    let ref_id = AnchorRef::Custom(AnchorId(1));
    map.apply(
        LayoutEdit::AddAnchor(
            AnchorId(1),
            Anchor {
                owner: SurfaceRef::Custom(surface),
                offset: [1, 3],
            },
        ),
        &floors,
    )
    .unwrap();
    let before = map.clone();
    assert_eq!(
        map.apply(LayoutEdit::SetSubdivisions(2), &floors),
        Err(LayoutError::UnrepresentableRescale)
    );
    assert_eq!(before, map);
    map.apply(LayoutEdit::SetSubdivisions(8), &floors).unwrap();
    assert_eq!(map.anchor(ref_id, &floors).unwrap().position, [-6, -2]);
    assert_eq!(
        map.surface(SurfaceRef::Custom(surface), &floors).unwrap(),
        rectangle([-8, -8], [24, 8], 0)
    );
    map.apply(LayoutEdit::SetSubdivisions(4), &floors).unwrap();
    assert_eq!(before, map);
}

#[test]
fn invalid_layout_records_fail_without_issuing_ids() {
    let floors = Chunked::default();
    let mut map = Layout::default();
    let id = SurfaceId(8);
    let box_ = rectangle([-2, -2], [2, 2], 0);
    for bad in [
        rectangle([0, 0], [0, 1], 0),
        rectangle([i64::MIN, 0], [0, 1], 0),
        rectangle([0, 0], [1, i64::MAX], 0),
    ] {
        assert!(map.apply(LayoutEdit::AddSurface(id, bad), &floors).is_err());
    }
    assert_eq!(map.next_surface_id(), Some(SurfaceId(1)));
    map.apply(LayoutEdit::AddSurface(id, box_), &floors)
        .unwrap();
    let anchor = Anchor {
        owner: SurfaceRef::Custom(id),
        offset: [4, 4],
    };
    let mut records = map.records();
    records.anchors.push((AnchorId(1), anchor));
    assert!(Layout::from_records(&records, &floors).is_err());
    records.last_anchor_id = u64::MAX;
    let good = Layout::from_records(&records, &floors).unwrap();
    assert!(good.next_anchor_id().is_none());
    let mut bad = records.clone();
    bad.anchors.push(bad.anchors[0]);
    assert!(Layout::from_records(&bad, &floors).is_err());
    let mut bad = records.clone();
    bad.surfaces.push(bad.surfaces[0]);
    assert!(Layout::from_records(&bad, &floors).is_err());
    let mut bad = records.clone();
    bad.anchors[0].1.offset = [i64::MAX, -1];
    assert!(Layout::from_records(&bad, &floors).is_err());
    let mut bad = records.clone();
    bad.anchors[0].1.owner = SurfaceRef::Floor(NodeId(8));
    assert!(Layout::from_records(&bad, &floors).is_err());
    for invalid in [0, 1, 5, u16::MAX] {
        records.subdivisions = invalid;
        assert!(Layout::from_records(&records, &floors).is_err());
    }
}
