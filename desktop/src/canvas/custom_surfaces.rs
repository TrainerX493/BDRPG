//! Read-only Map View footprints. The same clipped screen rectangle is
//! painted and retained for picking; neither path rounds it to Tile Spaces.
use super::{
    inspect, view_band, Color32, Dungeon, Elevation, MapId, Mesh, Pos2, Rect, Session, SurfaceId,
    Target, View,
};
use bevy_egui::egui::pos2;
use std::cmp::Reverse;

const PURPLE: [u8; 3] = [193, 161, 255];
// Do not paint or pick a collapsed, nonfinite or sub-point sliver. The
// Inspector continues to report the original authored subgrid integers.
const MIN_FOOTPRINT: f32 = 1.0;

#[derive(Clone, Copy, PartialEq)]
pub(super) struct PictureKey {
    map: MapId,
    revision: u64,
    committed_level: Elevation,
    level: Elevation,
    color_elevations: bool,
    frame: Rect,
    clip: Rect,
    view: View,
}

impl PictureKey {
    pub(super) fn new(
        session: &Session,
        frame: Rect,
        view: View,
        clip: Rect,
        level: Elevation,
        color_elevations: bool,
    ) -> Self {
        Self {
            map: session.map_id(),
            revision: session.revision(),
            committed_level: session.elevation,
            level,
            color_elevations,
            frame,
            clip: if clip.any_nan() {
                clip
            } else {
                frame.intersect(clip)
            },
            view,
        }
    }

    fn valid(self) -> bool {
        self.frame.is_finite()
            && self.frame.is_positive()
            && self.clip.is_finite()
            && self.clip.is_positive()
            && self.view.center.is_finite()
            && self.view.zoom.is_finite()
            && self.view.zoom > 0.
            && self.view.min_zoom.is_finite()
            && self.view.min_zoom > 0.
    }

    fn visible(self, level: Elevation) -> bool {
        self.color_elevations || view_band(self.level).abs_diff(view_band(level)) <= 1
    }

    fn project(self, world: Rect) -> Option<(Rect, Rect)> {
        if !world.is_finite() || !world.is_positive() || !self.valid() {
            return None;
        }
        let screen = self.view.rect_to_screen(self.frame, world);
        if !screen.is_finite() {
            return None;
        }
        let clipped = screen.intersect(self.clip);
        (clipped.width() >= MIN_FOOTPRINT && clipped.height() >= MIN_FOOTPRINT)
            .then_some((screen, clipped))
    }
}

fn world_rect(map: &Dungeon, id: SurfaceId) -> Option<Rect> {
    Target::CustomSurface(id)
        .bounds(map)
        .filter(|rect| rect.is_finite() && rect.is_positive())
}

/// Keep the existing committed-band framing of ordinary floors; include
/// independent surfaces on that same band, never adjacent or draft bands.
pub(super) fn frame_bounds(map: &Dungeon, level: Elevation, floors: Option<Rect>) -> Option<Rect> {
    map.layout()
        .custom_surfaces()
        .iter()
        .filter(|(_, surface)| view_band(surface.level) == view_band(level))
        .filter_map(|(&id, _)| world_rect(map, id))
        .chain(floors)
        .reduce(Rect::union)
}

struct Footprint {
    id: SurfaceId,
    level: Elevation,
    screen: Rect,
    clipped: Rect,
}

impl Footprint {
    fn paint(&self, mesh: &mut Mesh, key: PictureKey) {
        let [r, g, b] = PURPLE;
        let (fill, edge) = match view_band(key.level).abs_diff(view_band(self.level)) {
            0 => (46, 156),
            1 => (23, 90),
            _ => (15, 60),
        };
        mesh.add_colored_rect(self.clipped, Color32::from_rgba_unmultiplied(r, g, b, fill));
        let color = Color32::from_rgba_unmultiplied(r, g, b, edge);
        // Draw the real edges within the footprint. Clipping at the viewport
        // does not invent an edge there or extend the pickable region.
        let a = self.screen.min;
        let b = self.screen.max;
        let w = (self.screen.width() * 0.5).min(1.);
        let h = (self.screen.height() * 0.5).min(1.);
        for edge in [
            Rect::from_min_max(a, pos2(a.x + w, b.y)),
            Rect::from_min_max(pos2(b.x - w, a.y), b),
            Rect::from_min_max(pos2(a.x + w, a.y), pos2(b.x - w, a.y + h)),
            Rect::from_min_max(pos2(a.x + w, b.y - h), pos2(b.x - w, b.y)),
        ] {
            let rect = edge.intersect(self.clipped);
            if rect.is_positive() {
                mesh.add_colored_rect(rect, color);
            }
        }
    }
}

/// The last drawn picture, not a newly reconstructed hit list. Presses keep
/// its context and may pick custom surfaces only while it still agrees with
/// the current Map View. Ordinary inspection retains its existing ownership.
#[derive(Default)]
pub(super) struct Picture {
    key: Option<PictureKey>,
    footprints: Vec<Footprint>,
}

impl Picture {
    pub(super) fn draw(mesh: &mut Mesh, map: &Dungeon, key: PictureKey) -> Self {
        // Never retain a nonfinite picture: egui's Pos2/Vec2 equality can
        // reject a NaN before the usual stale-context check.
        if !key.valid() {
            return Self::default();
        }
        let mut footprints: Vec<_> = map
            .layout()
            .custom_surfaces()
            .iter()
            .filter(|(_, surface)| key.visible(surface.level))
            .filter_map(|(&id, surface)| {
                let (screen, clipped) = key.project(world_rect(map, id)?)?;
                Some(Footprint {
                    id,
                    level: surface.level,
                    screen,
                    clipped,
                })
            })
            .collect();
        // Nearer surfaces are drawn last. Coincident equal-ranked surfaces
        // are painted in reverse ID order and picked in ascending ID order.
        footprints
            .sort_by_key(|part| Reverse((inspect::view_rank(key.level, part.level), part.id)));
        for part in &footprints {
            part.paint(mesh, key);
        }
        Self {
            key: Some(key),
            footprints,
        }
    }

    pub(super) fn capture(&self, current: PictureKey) -> Option<PictureKey> {
        // An unfinished elevation draft can preview a different band. It
        // cannot give a custom target a rank against the old committed height.
        if !current.valid() {
            return None;
        }
        self.key
            .filter(|&key| key == current && key.level == key.committed_level)
    }

    pub(super) fn hits(
        &self,
        current: PictureKey,
        pressed: Option<PictureKey>,
        at: Pos2,
    ) -> Vec<SurfaceId> {
        let Some(pressed) = pressed else {
            return Vec::new();
        };
        if !at.is_finite()
            || !current.valid()
            || !pressed.valid()
            || pressed != current
            || self.capture(current) != Some(pressed)
        {
            return Vec::new();
        }
        self.footprints
            .iter()
            .rev()
            .filter(|part| part.clipped.contains(at))
            .map(|part| part.id)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdrpg::dungeon::{BoundaryId, Edit, NodeId, Transition, TransitionId, TransitionKind};
    use bdrpg::layout::{LayoutEdit, Surface};
    use bdrpg::spatial::{Cell, Side};
    use bevy_egui::egui::{vec2, Vec2};

    fn elev(ticks: i32) -> Elevation {
        Elevation::from_tenths(ticks).unwrap()
    }

    fn add(id: u64, min: [i64; 2], max: [i64; 2], ticks: i32) -> Edit {
        Edit::Layout(LayoutEdit::AddSurface(
            SurfaceId(id),
            Surface {
                min,
                max,
                level: elev(ticks),
            },
        ))
    }

    fn key(center: Vec2, zoom: f32) -> PictureKey {
        let frame = Rect::from_min_max(Pos2::ZERO, pos2(100., 100.));
        PictureKey {
            map: MapId(1),
            revision: 0,
            committed_level: elev(0),
            level: elev(0),
            color_elevations: false,
            frame,
            clip: frame,
            view: View {
                center,
                zoom,
                min_zoom: zoom,
            },
        }
    }

    #[test]
    fn the_clipped_subgrid_footprint_is_both_the_paint_and_the_hit_region() {
        let map = Dungeon::default()
            .edited(&[
                Edit::Layout(LayoutEdit::SetSubdivisions(8)),
                add(7, [-7, -3], [-1, 5], 0),
            ])
            .unwrap();
        let mut picture_key = key(vec2(-0.5, 0.125), 80.);
        picture_key.clip = Rect::from_min_max(pos2(30., 20.), pos2(75., 80.));
        let mut mesh = Mesh::default();
        let picture = Picture::draw(&mut mesh, &map, picture_key);
        // Raw world rectangle (-.875,-.375)..(-.125,.625) projects to
        // (20,10)..(80,90); only the clipped interior has visible paint.
        assert_eq!(mesh.vertices.len(), 4);
        assert!(mesh
            .vertices
            .iter()
            .all(|v| picture_key.clip.contains(v.pos)));
        assert!(mesh.vertices.iter().any(|v| v.pos == picture_key.clip.min));
        assert!(mesh.vertices.iter().any(|v| v.pos == picture_key.clip.max));
        let captured = picture.capture(picture_key);
        for at in [
            picture_key.clip.min,
            picture_key.clip.center(),
            picture_key.clip.max,
        ] {
            assert_eq!(picture.hits(picture_key, captured, at), [SurfaceId(7)]);
        }
        for at in [pos2(29.99, 50.), pos2(75.01, 50.), pos2(50., 80.01)] {
            assert!(picture.hits(picture_key, captured, at).is_empty());
        }

        // A tiny projection, not a nearby or enlarged selectable cell.
        for projection in [key(vec2(-0.5, 0.125), 0.5), key(vec2(f32::NAN, 0.), 80.)] {
            let mut mesh = Mesh::default();
            let picture = Picture::draw(&mut mesh, &map, projection);
            assert!(mesh.vertices.is_empty());
            assert!(picture
                .hits(
                    projection,
                    picture.capture(projection),
                    projection.frame.center()
                )
                .is_empty());
        }
        let n = i64::from(i32::MAX) * 8;
        let far = Dungeon::default()
            .edited(&[
                Edit::Layout(LayoutEdit::SetSubdivisions(8)),
                add(8, [n, n], [n + 1, n + 1], 0),
            ])
            .unwrap();
        assert_eq!(
            far.layout().custom_surfaces()[&SurfaceId(8)].max,
            [n + 1, n + 1]
        );
        let projection = key(Vec2::splat(i32::MAX as f32), 160.);
        let mut mesh = Mesh::default();
        let picture = Picture::draw(&mut mesh, &far, projection);
        assert!(mesh.vertices.is_empty());
        assert!(picture
            .hits(
                projection,
                picture.capture(projection),
                projection.frame.center()
            )
            .is_empty());
        assert_eq!(frame_bounds(&far, elev(0), None), None);
    }

    #[test]
    fn visible_custom_candidates_keep_ordinary_rank_ties_and_exact_band_order() {
        use Target::{Boundary, CustomSurface, Link, Start, Tile};
        let floor = NodeId(1);
        let cell = Cell::new(0, 0, 0);
        let map = Dungeon::default()
            .edited(&[
                Edit::Paint(floor, cell),
                Edit::Paint(NodeId(2), Cell::new(1, 0, 0)),
                Edit::Open(floor, Side::East),
                Edit::SetStart(Some(floor)),
                Edit::AddTransition(Transition {
                    id: TransitionId(1),
                    from: floor,
                    to: NodeId(2),
                    kind: TransitionKind::Portal,
                }),
                add(1, [0, 0], [4, 4], 0),
                add(2, [0, 0], [4, 4], 0),
                add(3, [0, 0], [4, 4], 51),
                add(4, [0, 0], [4, 4], -50),
                add(5, [0, 0], [4, 4], 151),
                add(6, [0, 0], [4, 4], 50),
            ])
            .unwrap();
        let mut picture_key = key(vec2(0.5, 0.5), 40.);
        let at = pos2(0.99, 0.5);
        let mut expected = vec![
            Boundary(cell.edge(Side::East), BoundaryId(1)),
            Tile(floor),
            Start(floor),
            Link(TransitionId(1)),
            CustomSurface(SurfaceId(1)),
            CustomSurface(SurfaceId(2)),
            CustomSurface(SurfaceId(6)),
            CustomSurface(SurfaceId(4)),
            CustomSurface(SurfaceId(3)),
        ];
        for colored in [false, true] {
            picture_key.color_elevations = colored;
            if colored {
                expected.push(CustomSurface(SurfaceId(5)));
            }
            let mut mesh = Mesh::default();
            let picture = Picture::draw(&mut mesh, &map, picture_key);
            let custom = picture.hits(
                picture_key,
                picture.capture(picture_key),
                picture_key.view.to_screen(picture_key.frame, at),
            );
            assert_eq!(inspect::hits(&map, at, elev(0), 40., &custom), expected,);
            // The ordinary boundary/floor/start/portal ordering is unchanged.
            assert_eq!(
                inspect::hits(&map, at, elev(0), 40., &[]).as_slice(),
                &expected[..4]
            );
            assert!(!mesh.vertices.is_empty());
        }
    }

    #[test]
    fn a_held_picture_cannot_pick_a_changed_layer_view_map_or_revision() {
        let map = Dungeon::default()
            .edited(&[add(1, [0, 0], [4, 4], 0)])
            .unwrap();
        let original = key(vec2(0.5, 0.5), 40.);
        let old = Picture::draw(&mut Mesh::default(), &map, original);
        let press = old.capture(original);
        let at = original.frame.center();
        assert_eq!(old.hits(original, press, at), [SurfaceId(1)]);
        for current in [
            PictureKey {
                color_elevations: true,
                ..original
            },
            PictureKey {
                level: elev(51),
                committed_level: elev(51),
                ..original
            },
            PictureKey {
                map: MapId(2),
                ..original
            },
            PictureKey {
                revision: 1,
                ..original
            },
            PictureKey {
                view: View::new(vec2(0.6, 0.5), 40.),
                ..original
            },
            PictureKey {
                clip: original.clip.shrink(1.),
                ..original
            },
        ] {
            assert!(old.capture(current).is_none());
            assert!(old.hits(current, press, at).is_empty());
            let fresh = Picture::draw(&mut Mesh::default(), &map, current);
            assert!(fresh.hits(current, press, at).is_empty());
            assert_eq!(
                fresh.hits(current, fresh.capture(current), at),
                [SurfaceId(1)]
            );
        }
        let draft = PictureKey {
            level: elev(51),
            ..original
        };
        let preview = Picture::draw(&mut Mesh::default(), &map, draft);
        // The adjacent rectangle is drawn, but an unsettled rank cannot pick.
        assert!(!preview.footprints.is_empty());
        assert!(preview.capture(draft).is_none());
        assert!(preview.hits(draft, press, at).is_empty());
    }

    #[test]
    fn custom_only_initial_and_frame_map_use_the_committed_band() {
        use super::super::Canvas;
        use bdrpg::project::Project;
        use bevy_egui::egui;

        let root = tempfile::tempdir().unwrap();
        let active = Surface {
            min: [80, -36],
            max: [100, -20],
            level: Elevation::from_tenths(40).unwrap(),
        };
        let adjacent = Surface {
            min: [-400, 0],
            max: [-396, 4],
            level: Elevation::from_tenths(51).unwrap(),
        };
        let map = Dungeon::default()
            .edited(&[
                Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), active)),
                Edit::Layout(LayoutEdit::AddSurface(SurfaceId(2), adjacent)),
                Edit::Layout(LayoutEdit::AddSurface(SurfaceId(3), active)),
            ])
            .unwrap();
        let mut project = Project::default();
        project.add_map("Surface only".into(), map.clone()).unwrap();
        project.save(root.path()).unwrap();
        let mut session = Session::open(root.path(), None).unwrap();
        session.elevation = Elevation::from_level(0);
        let bounds = Rect::from_min_max(pos2(20., -9.), pos2(25., -5.));
        let ordinary = Rect::from_min_max(pos2(-1., 0.), pos2(0., 1.));
        assert_eq!(
            frame_bounds(&map, session.elevation, Some(ordinary)),
            Some(bounds.union(ordinary))
        );
        assert_eq!(
            frame_bounds(&Dungeon::default(), session.elevation, Some(ordinary)),
            Some(ordinary)
        );

        let mut canvas = Canvas::new(None);
        let keys = crate::shortcuts::Keymap::for_capture();
        let ctx = egui::Context::default();
        let draw = |canvas: &mut Canvas, session: &mut Session, draft| {
            ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(640., 320.))),
                    ..Default::default()
                },
                |ui| {
                    canvas.show(ui, session, &mut None, &keys, false, draft);
                },
            )
            .drop_without_applying_deltas();
            canvas.drawn.unwrap()
        };
        let (_, initial) = draw(&mut canvas, &mut session, None);
        assert_eq!(initial.center, bounds.center().to_vec2());
        canvas.set_view(View::new(vec2(0., 0.), 80.));
        canvas.frame_map();
        // Color by elevation and a shown draft in the adjacent band must not
        // extend Frame map to that far rectangle.
        canvas.color_elevations = true;
        let (frame, fitted) = draw(&mut canvas, &mut session, Some(adjacent.level));
        assert_eq!(fitted.center, bounds.center().to_vec2());
        for corner in [bounds.min, bounds.max] {
            assert!(frame.contains(fitted.to_screen(frame, corner)));
        }

        // A settled, actually painted pair supplies the exact overlap cycle.
        // Invalid positions/zoom clear only the current pick and never retain
        // a NaN cycle key; fresh valid input starts at the first typed ID.
        draw(&mut canvas, &mut session, None);
        let key = canvas.surface_picture.key.unwrap();
        let at = bounds.center();
        let custom = canvas.surface_picture.hits(
            key,
            canvas.surface_picture.capture(key),
            key.view.to_screen(key.frame, at),
        );
        assert_eq!(custom, [SurfaceId(1), SurfaceId(3)]);
        let mut inspection = super::super::Inspection::default();
        for (bad_at, bad_zoom) in [
            (pos2(f32::NAN, at.y), key.view.zoom),
            (pos2(at.x, f32::INFINITY), key.view.zoom),
            (at, f32::NAN),
            (at, f32::INFINITY),
            (at, 0.),
            (at, -1.),
        ] {
            for expected in [SurfaceId(1), SurfaceId(3)] {
                inspection.pick(&session, at, key.view.zoom, custom.clone());
                assert_eq!(
                    inspection.current(&session),
                    Some(Target::CustomSurface(expected))
                );
            }
            for _ in 0..2 {
                inspection.pick(&session, bad_at, bad_zoom, custom.clone());
                assert_eq!(inspection.current(&session), None);
                assert!(inspection.previous.is_none());
            }
        }
        inspection.pick(&session, at, key.view.zoom, custom);
        assert_eq!(
            inspection.current(&session),
            Some(Target::CustomSurface(SurfaceId(1)))
        );
        assert_eq!(session.map().dungeon(), &map);
        assert_eq!(session.revision(), 0);
        assert!(!session.unsaved());
    }
}
