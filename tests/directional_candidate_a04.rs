//! Test-only A04 candidate study, not a shipped directional-segment model.
//! Master §4 and ADR 0002 specify provisional base vectors on an alignment
//! subgrid. Fix density four here; do not settle density changes, shorter
//! pieces, width/joins, connectivity, storage, or editor behavior.

use std::collections::{BTreeMap, BTreeSet};

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{Anchor, AnchorId, AnchorRef, LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::navigation::{Link, LinkId, Travel, Traversal};
use bdrpg::spatial::{Cell, Elevation, Heading};

type Point = [i64; 2];

// Adopt only the current Layout endpoint domain for this centerline experiment.
// This says nothing about a corridor extending beyond its centerline.
const DENSITY: i64 = 4;
const MIN: i64 = i32::MIN as i64 * DENSITY;
const MAX: i64 = (i32::MAX as i64 + 1) * DENSITY;
const OCTANT: [Point; 5] = [[4, 0], [5, 1], [5, 2], [3, 2], [4, 4]];

// Manual expectation, clockwise from north (negative Z). The label index
// does not approximate the actual integer displacement used to place a piece.
const EXPECTED: [Point; 32] = [
    [0, -4],
    [1, -5],
    [2, -5],
    [2, -3],
    [4, -4],
    [3, -2],
    [5, -2],
    [5, -1],
    [4, 0],
    [5, 1],
    [5, 2],
    [3, 2],
    [4, 4],
    [2, 3],
    [2, 5],
    [1, 5],
    [0, 4],
    [-1, 5],
    [-2, 5],
    [-2, 3],
    [-4, 4],
    [-3, 2],
    [-5, 2],
    [-5, 1],
    [-4, 0],
    [-5, -1],
    [-5, -2],
    [-3, -2],
    [-4, -4],
    [-2, -3],
    [-2, -5],
    [-1, -5],
];

fn quarter_turn([x, z]: Point) -> Point {
    [-z, x]
}

fn mirror([x, z]: Point) -> Point {
    [-x, z]
}

fn candidate_palette() -> BTreeSet<Point> {
    let mut palette = BTreeSet::new();
    for base in OCTANT {
        let mut v = base;
        for _ in 0..4 {
            palette.insert(v);
            palette.insert(mirror(v));
            v = quarter_turn(v);
        }
    }
    palette
}

fn inside_layout_domain(p: Point) -> bool {
    p.into_iter().all(|n| (MIN..=MAX).contains(&n))
}

// Test-local admissibility calculator for the provisional palette. In
// particular, accepting every parallel integer offset would lose its base
// lengths (e.g. axes and diagonals have four-unit bases).
fn candidate_multiple(palette: &BTreeSet<Point>, from: Point, to: Point) -> Option<(Point, i128)> {
    if !inside_layout_domain(from) || !inside_layout_domain(to) {
        return None;
    }
    let delta = [
        i128::from(to[0]) - i128::from(from[0]),
        i128::from(to[1]) - i128::from(from[1]),
    ];
    for &v in palette {
        let axis = if v[0] == 0 { 1 } else { 0 };
        let unit = i128::from(v[axis]);
        if delta[axis] % unit != 0 {
            continue;
        }
        let k = delta[axis] / unit;
        if k > 0 && delta == v.map(|n| i128::from(n) * k) {
            return Some((v, k));
        }
    }
    None
}

// Assemble stated illustrative routes only; this is not a search, snap
// policy, collision test, or claim to find every possible closure.
fn candidate_path(palette: &BTreeSet<Point>, start: Point, pieces: &[Point]) -> Option<Vec<Point>> {
    if !inside_layout_domain(start) {
        return None;
    }
    let mut path = vec![start];
    for &[dx, dz] in pieces {
        let p = *path.last()?;
        let next = [p[0].checked_add(dx)?, p[1].checked_add(dz)?];
        candidate_multiple(palette, p, next)?;
        path.push(next);
    }
    Some(path)
}

#[test]
fn a04_candidate_palette_has_32_exact_vectors_and_nominal_headings() {
    let palette = candidate_palette();
    assert_eq!(palette.len(), 32);
    assert_eq!(palette, BTreeSet::from(EXPECTED));
    assert_eq!(EXPECTED[0], [0, -4]);

    for (i, v) in EXPECTED.into_iter().enumerate() {
        // Positive X/Z cross-products check clockwise compass order, including
        // the wrap. The components here are at most five in magnitude; use
        // widened integer arithmetic so no floating-angle policy is needed.
        // A complete swap of the two nearby reflected vector orbits would
        // otherwise preserve both the set and its rotation/reflection checks.
        let next = EXPECTED[(i + 1) % EXPECTED.len()];
        let cross = i128::from(v[0]) * i128::from(next[1]) - i128::from(v[1]) * i128::from(next[0]);
        assert!(cross > 0, "compass order at {i}: {v:?} then {next:?}");

        let heading = Heading::from_index(i as u8).unwrap();
        assert_eq!(heading.index() as usize, i);
        let opposite = heading.opposite().index() as usize;
        assert_eq!(EXPECTED[opposite], v.map(|n| -n));
        assert_eq!(heading.opposite().opposite(), heading);
        let right = Heading::normalized(i as i32 + 8).index() as usize;
        assert_eq!(EXPECTED[right], quarter_turn(v));
        let mirrored = Heading::normalized(-(i as i32)).index() as usize;
        assert_eq!(EXPECTED[mirrored], mirror(v));
        let mut turned = v;
        for _ in 0..4 {
            turned = quarter_turn(turned);
        }
        assert_eq!(turned, v);
        assert_eq!(mirror(mirror(v)), v);
    }
    assert_eq!(Heading::from_index(32), None);
}

#[test]
fn a04_candidate_accepts_only_exact_positive_base_multiples() {
    let palette = candidate_palette();
    let a = [33, -21];
    for v in EXPECTED {
        for k in [1_i64, 2, 3] {
            let b = [a[0] + v[0] * k, a[1] + v[1] * k];
            assert_eq!(candidate_multiple(&palette, a, b), Some((v, i128::from(k))));
            assert_eq!(
                candidate_multiple(&palette, b, a),
                Some((v.map(|n| -n), i128::from(k)))
            );
        }
    }
    for offset in [[0, 0], [1, 0], [1, 1], [4, 1], [6, 1], [10, 3], [5, 5]] {
        let b = [a[0] + offset[0], a[1] + offset[1]];
        assert_eq!(candidate_multiple(&palette, a, b), None, "{offset:?}");
    }

    // A valid long displacement on the adopted domain, followed by
    // unrepresentable endpoints. Arithmetic must not wrap into a short piece.
    assert_eq!(
        candidate_multiple(&palette, [MIN, 0], [MAX, 0]),
        Some(([4, 0], 4_294_967_296))
    );
    assert_eq!(
        candidate_multiple(&palette, [MIN - 1, 0], [MIN + 3, 0]),
        None
    );
    assert_eq!(
        candidate_multiple(&palette, [MAX - 3, 0], [MAX + 1, 0]),
        None
    );
    assert_eq!(
        candidate_multiple(&palette, [i64::MIN, 0], [i64::MAX, 0]),
        None
    );
    assert_eq!(candidate_path(&palette, [1, 0], &[[i64::MAX, 0]]), None);
}

#[test]
fn a04_candidate_loop_has_exact_residual_and_two_explicit_closing_pieces() {
    let palette = candidate_palette();
    // A -> B -> C retains a (-5,-5) residual, which is on the lattice
    // but is not a single ordinary palette multiple. C -> D -> A closes.
    let vertices = [[0, 0], [5, 1], [5, 5], [0, 4], [0, 0]];
    let pieces = [[5, 1], [0, 4], [-5, -1], [0, -4]];

    for (offset, reflect) in [([0, 0], false), ([17, -11], false), ([-9, 13], true)] {
        let transform = |p| if reflect { mirror(p) } else { p };
        let expected = vertices.map(|p| {
            let [x, z] = transform(p);
            [x + offset[0], z + offset[1]]
        });
        let pieces = pieces.map(transform);
        let [a, _, c, _, _] = expected;
        let retained = candidate_path(&palette, a, &pieces[..2]).unwrap();
        assert_eq!(retained.as_slice(), &expected[..3]);
        assert_eq!(retained.last(), Some(&c));
        assert_eq!(
            [a[0] - c[0], a[1] - c[1]],
            if reflect { [5, -5] } else { [-5, -5] }
        );
        assert_eq!(candidate_multiple(&palette, c, a), None);

        let closed = candidate_path(&palette, a, &pieces).unwrap();
        assert_eq!(closed.as_slice(), &expected);
        assert_eq!(&closed[..3], retained.as_slice());
        assert_eq!(closed.last(), Some(&a));

        // A one-unit-short cardinal piece is malformed. A different
        // perfectly valid last piece still cannot falsely close the loop.
        let mut wrong = pieces;
        wrong[3] = [0, -3];
        assert_eq!(candidate_path(&palette, a, &wrong), None);
        wrong[3] = [0, -8];
        let open = candidate_path(&palette, a, &wrong).unwrap();
        assert_eq!(&open[..3], retained.as_slice());
        assert_eq!(open.last(), Some(&[a[0], a[1] - 4]));
        assert_ne!(open.last(), Some(&a));
    }
}

#[test]
fn a04_coincident_layout_anchors_do_not_change_cardinal_links() {
    // Actual Dungeon layout edits and compiler, not the test-local candidate calculator.
    // Keep the custom surfaces well away from this same-level cardinal pair;
    // use matching numeric IDs across the *different* typed namespaces.
    let a = NodeId(11);
    let b = NodeId(37);
    let original = Dungeon::default()
        .edited(&[
            Edit::Paint(a, Cell::new(0, 0, 0)),
            Edit::Paint(b, Cell::new(1, 0, 0)),
        ])
        .unwrap();
    assert_eq!(original.layout().subdivisions(), DENSITY as u16);
    let level = Elevation::from_level(0);
    let left = SurfaceId(11);
    let right = SurfaceId(37);
    let left_anchor = AnchorId(11);
    let right_anchor = AnchorId(37);

    let extended = original
        .edited(&[
            Edit::Layout(LayoutEdit::AddSurface(
                left,
                Surface {
                    min: [40, 40],
                    max: [44, 44],
                    level,
                },
            )),
            Edit::Layout(LayoutEdit::AddSurface(
                right,
                Surface {
                    min: [44, 40],
                    max: [48, 44],
                    level,
                },
            )),
            Edit::Layout(LayoutEdit::AddAnchor(
                left_anchor,
                Anchor {
                    owner: SurfaceRef::Custom(left),
                    offset: [4, 2],
                },
            )),
            Edit::Layout(LayoutEdit::AddAnchor(
                right_anchor,
                Anchor {
                    owner: SurfaceRef::Custom(right),
                    offset: [0, 2],
                },
            )),
        ])
        .unwrap();
    let seam = [44, 42];
    let layout = extended.layout();
    assert_eq!(
        layout.surfaces_at(seam, level, extended.floors()),
        [SurfaceRef::Custom(left), SurfaceRef::Custom(right)]
    );
    assert_eq!(
        layout.anchors_at(seam, level, extended.floors()),
        [
            AnchorRef::Custom(left_anchor),
            AnchorRef::Custom(right_anchor)
        ]
    );
    for (surface, anchor) in [(left, left_anchor), (right, right_anchor)] {
        let located = layout
            .anchor(AnchorRef::Custom(anchor), extended.floors())
            .unwrap();
        assert_eq!(located.owner, SurfaceRef::Custom(surface));
        assert_eq!(located.position, seam);
        assert_eq!(located.level, level);
    }

    let expected = BTreeMap::from([
        (
            LinkId::Neighbor(a, b),
            Link {
                from: a,
                to: b,
                travel: Travel::Walk,
            },
        ),
        (
            LinkId::Neighbor(b, a),
            Link {
                from: b,
                to: a,
                travel: Travel::Walk,
            },
        ),
    ]);
    let before = original.compile();
    let after = extended.compile();
    assert_eq!(before.links(), &expected);
    assert_eq!(after.links(), &expected);
    assert_eq!(after.traversals(), before.traversals());
    for &id in expected.keys() {
        assert_eq!(after.traversal(id), Some(&Traversal::Walk));
    }
}
