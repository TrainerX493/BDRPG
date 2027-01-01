//! One transient player on its own copy of a compiled revision. Only the camera interpolates.
//! Map edits never move the player: Reload carries the walk to the edited revision and plays it.
mod camera_height;
mod commands;
mod geometry;
mod look;
mod look_preferences;

use self::camera_height::CameraHeight;
pub(crate) use self::commands::Command;
use self::commands::Hints;
use self::geometry::Geometry;
use self::look::Look;
use self::look_preferences::{LookMode, LookPreferences, LookSettings, Return};
use super::live::{Blocker, Control, Player, Refusal};
use super::{Pose, View};
use crate::inspect::Target;
use crate::shortcuts::Keymap;
use bdrpg::dungeon::{BoundaryKind, Dungeon, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, LinkId};
use bdrpg::project::MapId;
use bdrpg::spatial::Side;
use bevy_egui::egui::{self, Button, Label, Ui};
use editor_model::Session;
use std::f64::consts::FRAC_PI_2;
use std::path::Path;

pub(crate) struct Playback {
    walk: Option<Walk>,
    geometry: Option<Geometry>,
    geometry_press: Option<PausedPress>,
    geometry_seen: Option<(MapId, u64)>,
    speed: f64,
    look_preferences: LookPreferences,
    camera_height: CameraHeight,
    pointer: PreviewPointer,
    native_mouse_held: Option<bool>,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            walk: None,
            geometry: None,
            geometry_press: None,
            geometry_seen: None,
            speed: 1.,
            look_preferences: LookPreferences::default(),
            camera_height: CameraHeight::default(),
            pointer: PreviewPointer::default(),
            native_mouse_held: None,
        }
    }
}

#[derive(Clone, Copy)]
struct CameraOptions {
    look: LookSettings,
    height: CameraHeight,
}

// The choices under View → Preview movement speed.
const SPEEDS: [f64; 3] = [0.5, 1., 1.5];

struct Walk {
    map: MapId,
    revision: u64,
    // The walk's own revision, kept until Reload or Teleport replaces it.
    compiled: CompiledMap,
    // The revision and Tile Space a Reload refused, and why the walk stayed on its own.
    reload_refused: Option<(u64, NodeId, String)>,
    // The open map's revision when the walk last checked it. An edit moves the paused
    // buttons, so a press that began before it never completes after it.
    seen: u64,
    player: Player,
    paused: bool,
    held: Option<Control>,
    paused_press: Option<PausedPress>,
    routes_press: Option<PausedPress>,
    routes_opened_for: Option<(NodeId, Option<Side>, bool)>,
    blocked: Option<Refusal>,
    motion: Option<Motion>,
    bump: Option<Bump>,
    look: Look,
    pose: Pose,
    view: View,
}

type TouchContact = (egui::TouchDeviceId, egui::TouchId);

#[derive(Clone, Copy, Default)]
enum PreviewPrimary {
    #[default]
    Unknown,
    Up,
    Touch(TouchContact),
    Cancelled(u64),
}

#[derive(Default)]
struct PreviewPointer {
    frame: Option<u64>,
    primary: PreviewPrimary,
}

impl PreviewPointer {
    // Bevy sends Touch(Cancel) and PointerGone without releasing its emulated primary.
    // Only forgive that latch if we observed the matching, otherwise unclaimed touch start.
    fn cancelled_primary(&mut self, frame: u64, input: &egui::InputState) -> bool {
        use egui::{
            Event,
            PointerButton::{Extra1, Extra2, Middle, Primary, Secondary},
            TouchPhase,
        };
        if self.frame != Some(frame) {
            if self.frame.and_then(|last| last.checked_add(1)) != Some(frame) {
                self.primary = PreviewPrimary::Unknown;
            }
            self.frame = Some(frame);
            let mut events = input.raw.events.iter();
            while let Some(event) = events.next() {
                match event {
                    Event::Touch {
                        device_id,
                        id,
                        phase: TouchPhase::Start,
                        pos,
                        ..
                    } if matches!(
                        self.primary,
                        PreviewPrimary::Up | PreviewPrimary::Cancelled(_)
                    ) && matches!(events.as_slice(), [Event::PointerMoved(p), primary, ..]
                                if p == pos && primary_at(Some(primary), pos, true)) =>
                    {
                        self.primary = PreviewPrimary::Touch((*device_id, *id));
                        events.nth(1);
                    }
                    Event::Touch {
                        device_id,
                        id,
                        phase: TouchPhase::Cancel,
                        ..
                    } if matches!(self.primary, PreviewPrimary::Touch(contact) if contact == (*device_id, *id))
                        && events.as_slice().first() == Some(&Event::PointerGone) =>
                    {
                        self.primary = PreviewPrimary::Cancelled(frame);
                    }
                    Event::PointerButton {
                        button: Primary, ..
                    } => self.primary = PreviewPrimary::Unknown,
                    _ => {}
                }
            }
            if !input.pointer.primary_down() {
                self.primary = PreviewPrimary::Up;
            }
        }
        matches!(self.primary, PreviewPrimary::Cancelled(at) if at != frame)
            && input.pointer.primary_down()
            && !input.any_touches()
            && ![Secondary, Middle, Extra1, Extra2]
                .into_iter()
                .any(|b| input.pointer.button_down(b))
            && !input.raw.events.iter().any(pointer_event)
    }
}

fn pointer_event(event: &egui::Event) -> bool {
    use egui::Event;
    matches!(
        event,
        Event::Touch { .. }
            | Event::PointerMoved(_)
            | Event::PointerButton { .. }
            | Event::PointerGone
            | Event::MouseMoved(_)
            | Event::MouseWheel { .. }
            | Event::Zoom(_)
            | Event::Rotate(_)
    )
}

fn primary_at(event: Option<&egui::Event>, expected_pos: &egui::Pos2, down: bool) -> bool {
    matches!(event, Some(egui::Event::PointerButton { button: egui::PointerButton::Primary, pos, pressed, .. })
        if pos == expected_pos && *pressed == down)
}

#[derive(Clone, Copy)]
struct PausedPress {
    button: egui::Id,
    touch: Option<TouchContact>,
}

enum PausedTouch {
    Held(TouchContact),
    Released,
}

// Bevy/egui sends native touch and synthesized pointer events together.
// Exempt PointerGone only at the end of a complete, single-contact pointer
// batch; a cancel or other pointer interaction never counts as a tap.
fn paused_touch(
    input: &egui::InputState,
    rect: egui::Rect,
    mut contact: Option<TouchContact>,
) -> Option<PausedTouch> {
    use egui::{Event, Key, TouchPhase};
    let mut events = input.raw.events.iter().filter(|event| {
        pointer_event(event)
            || matches!(
                event,
                Event::Key {
                    key: Key::Enter | Key::Space,
                    pressed: true,
                    ..
                } | Event::AccessKitActionRequest(_)
            )
    });
    while let Some(event) = events.next() {
        let Event::Touch {
            device_id,
            id,
            phase,
            pos,
            ..
        } = event
        else {
            return None;
        };
        if !rect.contains(*pos) {
            return None;
        }
        let id = Some((*device_id, *id));
        match phase {
            TouchPhase::Start
                if contact.is_none()
                    && matches!(events.next(), Some(Event::PointerMoved(p)) if p == pos)
                    && primary_at(events.next(), pos, true) =>
            {
                contact = id
            }
            TouchPhase::Move
                if contact == id
                    && matches!(events.next(), Some(Event::PointerMoved(p)) if p == pos) => {}
            TouchPhase::End
                if contact == id
                    && primary_at(events.next(), pos, false)
                    && matches!(events.next(), Some(Event::PointerGone))
                    && events.next().is_none()
                    && !input.any_touches() =>
            {
                return Some(PausedTouch::Released);
            }
            _ => return None,
        }
    }
    contact
        .filter(|_| input.any_touches())
        .map(PausedTouch::Held)
}

// A hint to the left of the picture, so it never covers the view.
fn beside(picture: &egui::Response, text: &str) {
    let mut hint = egui::Tooltip::for_enabled(picture);
    hint.popup = hint.popup.align(egui::RectAlign::LEFT);
    hint.show(|ui| ui.label(text));
}

// The paused picture resumes the walk on a click. It takes no keyboard focus: Resume does.
fn paused_view() -> egui::Id {
    egui::Id::new("preview_paused_view")
}

// There is only one live Walk and one Routes disclosure in the workspace.
// A fixed popup identity lets the workspace spend the closing input even
// when that walk or the entire dock disappears during layout.
fn routes_popup() -> egui::Id {
    egui::Id::new("preview_ambiguous_routes")
}

fn ctrl_click(input: &egui::InputState) -> bool {
    input.events.iter().any(|event| {
        matches!(event, egui::Event::PointerButton { modifiers, .. }
            if modifiers.ctrl || modifiers.command)
    })
}

// What the dock knows about the pointer this frame, beyond egui's own state.
#[derive(Clone, Copy)]
struct PointerFacts {
    /// Nothing else, such as a dialog, has the input.
    allowed: bool,
    allow_blocker: bool,
    cancelled_primary: bool,
    native_mouse_held: Option<bool>,
}

struct PausedCommand {
    resume: bool,
    stop: bool,
    reload: bool,
    hint: String,
    show_blocker: Option<Target>,
}

// Seconds for a quarter turn.
const TURN: f64 = 0.16;
// Seconds for one level or ramp step at 1x.
const STEP: f64 = 0.24;
// Seconds for a nudge that has the time.
const NUDGE: f64 = 0.18;

// A nudge takes the time of a step, so a held one repeats at walking or running pace.
struct Bump {
    toward: Side,
    interval: f64,
    started: Option<f64>,
}

struct Motion {
    from: Player,
    link: Option<LinkId>,
    turn: i32,
    // Where the view pointed from straight ahead when this began. It returns as the move goes on.
    look: (f64, f64),
    duration: f64,
    elapsed: f64,
    last_time: Option<f64>,
}

impl Motion {
    // The part still to come, from 1 to 0, eased as the pose is, so the view never doubles back.
    fn left(&self) -> f64 {
        let t = (self.elapsed / self.duration).min(1.);
        1. - t * t * (3. - 2. * t)
    }

    // Turn further by quarters and ease this look away too, in the time that is left. The view
    // goes on from where it is, although the pose has already made part of the longer turn.
    fn also(&mut self, turn: i32, look: (f64, f64)) {
        let left = self.left();
        let turned = f64::from(turn) * FRAC_PI_2 * (1. - left);
        self.turn += turn;
        self.look.0 += (look.0 - turned) / left;
        self.look.1 += look.1 / left;
    }
}

// Egui hit-tests the batch's final pointer position. Don't send a click
// to a different command if the pointer moved again after the release.
fn owned_click(
    held_slot: &mut Option<PausedPress>,
    buttons: &[&egui::Response],
    cancelled_primary: bool,
    native_mouse_held: Option<bool>,
) -> Option<egui::Id> {
    use egui::{Event, Key, PointerButton::Primary};
    let held = held_slot.take();
    let button = buttons
        .iter()
        .copied()
        .find(|b| b.clicked() || b.is_pointer_button_down_on())?;
    let clicked = button.clicked();
    let pointer_clicked = button.clicked_by(Primary);
    let focused = button.has_focus();
    // An emulated touch-up can clear egui's primary bit while the real mouse is still held.
    let mouse_held = native_mouse_held == Some(true);
    let accepted = button.ctx.input(|i| {
        if !button.enabled()
            || !i.focused
            || i.raw.events.iter().any(|event| {
                matches!(
                    event,
                    Event::WindowFocused(false)
                        | Event::Key {
                            key: Key::Escape | Key::Tab,
                            pressed: true,
                            ..
                        }
                )
            })
        {
            return false;
        }
        if cancelled_primary
            && native_mouse_held == Some(false)
            && held.is_none()
            && clicked
            && !pointer_clicked
        {
            return i.has_accesskit_action_request(button.id, egui::accesskit::Action::Click)
                || (focused
                    && i.raw.events.iter().any(|event| {
                        matches!(
                            event,
                            Event::Key {
                                key: Key::Enter | Key::Space,
                                pressed: true,
                                repeat: false,
                                ..
                            }
                        )
                    }));
        }
        if held.is_some_and(|p| p.touch.is_some())
            || i.any_touches()
            || i.raw
                .events
                .iter()
                .any(|e| matches!(e, Event::Touch { .. }))
        {
            if mouse_held || held.is_some_and(|p| p.button != button.id || p.touch.is_none()) {
                return false;
            }
            return match paused_touch(i, button.interact_rect, held.and_then(|p| p.touch)) {
                Some(PausedTouch::Released) => pointer_clicked && !i.pointer.any_down(),
                Some(PausedTouch::Held(contact))
                    if i.pointer.primary_down() && button.is_pointer_button_down_on() =>
                {
                    *held_slot = Some(PausedPress {
                        button: button.id,
                        touch: Some(contact),
                    });
                    false
                }
                _ => false,
            };
        }
        if i.raw.events.iter().any(|event| match event {
            Event::PointerButton {
                button: Primary,
                pos,
                ..
            } => !button.interact_rect.contains(*pos),
            Event::PointerButton { .. } | Event::PointerGone => true,
            _ => false,
        }) {
            return false;
        }
        let pressed_here =
            held.is_some_and(|p| p.button == button.id) || i.pointer.primary_pressed();
        if pressed_here && i.pointer.primary_down() && button.is_pointer_button_down_on() {
            *held_slot = Some(PausedPress {
                button: button.id,
                touch: None,
            });
        }
        clicked
            && !mouse_held
            && !i.pointer.any_down()
            && (!i.pointer.primary_released() || pressed_here)
    });
    accepted.then(|| {
        button.surrender_focus();
        button.id
    })
}

impl Walk {
    fn start(session: &Session, player: Player) -> Self {
        let compiled = session.compiled().clone();
        let pose = standing_pose(&compiled, player).expect("launch checked the floor");
        Self {
            map: session.map_id(),
            revision: session.revision(),
            compiled,
            reload_refused: None,
            seen: session.revision(),
            player,
            paused: false,
            held: None,
            paused_press: None,
            routes_press: None,
            routes_opened_for: None,
            blocked: None,
            motion: None,
            bump: None,
            look: Look::default(),
            pose,
            view: View::default(),
        }
    }

    fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.release_inputs();
        if let Some(motion) = &mut self.motion {
            motion.last_time = None;
        }
    }

    // Let go of every held input and its cue without pausing. A step or turn under way finishes.
    fn release_inputs(&mut self) {
        self.paused_press = None;
        self.routes_press = None;
        self.routes_opened_for = None;
        self.look.release();
        self.held = None;
        self.bump = None;
    }

    // A walk lives on one map. Edits to it leave the walk on its own revision.
    fn on_map(&self, session: &Session) -> bool {
        self.map == session.map_id()
    }

    fn outdated(&self, session: &Session) -> bool {
        self.revision != session.revision()
    }

    fn blocked_reason(&self) -> Option<&str> {
        self.blocked.as_ref().map(|refusal| refusal.reason.as_str())
    }

    // Only identify what was actually in the way, on the revision being walked. Unlike
    // remembered Outliner selections, a blocker does not follow a moved boundary's ID.
    fn blocking_target(&self, session: &Session) -> Result<Target, &'static str> {
        if !self.paused {
            return Err("Pause Preview first.");
        }
        if !self.on_map(session) || self.outdated(session) {
            return Err("Preview is on another map or revision. Reload and try the step again.");
        }
        let blocker = self.blocked.as_ref().and_then(|refusal| refusal.blocker);
        let map = session.map().dungeon();
        let target = match blocker {
            Some(Blocker::Boundary(edge, boundary))
                if boundary.kind != BoundaryKind::Opening
                    && map.boundaries().get(&edge) == Some(&boundary) =>
            {
                Target::Boundary(edge, boundary.id)
            }
            Some(Blocker::Floor(id)) if map.floors().contains_key(&id) => Target::Tile(id),
            Some(_) => return Err("The recorded blocker is no longer in the open map."),
            None => return Err("No selectable authored wall, door or Tile Space was identified."),
        };
        target
            .bounds(map)
            .map(|_| target)
            .ok_or("The recorded blocker is no longer in the open map.")
    }

    // Why the last Reload refused the map that is open now from where the player stands.
    // A step elsewhere makes it stale: Reload may well succeed from there.
    fn refusal(&self, session: &Session) -> Option<&str> {
        self.reload_refused
            .as_ref()
            .filter(|(revision, node, _)| {
                *revision == session.revision() && *node == self.player.node
            })
            .map(|(_, _, reason)| reason.as_str())
    }

    // Carry the player and facing to the open revision and play, landing a step or turn at
    // its committed destination because its route may be gone. Otherwise leave the walk as
    // it is on its own revision, playing or paused, and explain why.
    fn reload(&mut self, session: &Session) {
        if !self.outdated(session) {
            return;
        }
        match reload_target(session, self.player) {
            Ok(player) => {
                self.look.release();
                let look = std::mem::take(&mut self.look);
                *self = Self {
                    look,
                    ..Self::start(session, player)
                };
            }
            Err(reason) => {
                self.reload_refused = Some((session.revision(), self.player.node, reason));
            }
        }
    }

    // Teleport lands on the open revision. Keep the image cache only on the same one.
    fn teleport(&mut self, session: &Session, mut player: Player) {
        player.facing = self.player.facing;
        let view = if self.outdated(session) {
            View::default()
        } else {
            std::mem::take(&mut self.view)
        };
        *self = Self {
            paused: true,
            view,
            ..Self::start(session, player)
        };
    }

    fn advance(&mut self, now: f64) {
        let Some(motion) = &mut self.motion else {
            return;
        };
        if self.paused {
            return;
        }
        if let Some(last) = motion.last_time.replace(now) {
            motion.elapsed += (now - last).max(0.);
        }
        let t = (motion.elapsed / motion.duration).min(1.);
        self.pose = Pose::between(
            &self.compiled,
            motion.from.node,
            self.player.node,
            motion.link,
            i32::from(motion.from.facing.heading().index()) / 8,
            motion.turn,
            t,
        )
        .expect("the player already traversed this compiled route");
        if t == 1. {
            self.motion = None;
        }
    }

    // What is left, partway through a move, of the look it is returning from.
    fn returning(&self) -> (f64, f64) {
        self.motion.as_ref().map_or((0., 0.), |motion| {
            let left = motion.left();
            (motion.look.0 * left, motion.look.1 * left)
        })
    }

    // The marker follows the walk, never the nudge. Finish a step or turn before
    // nudging at its destination: its path may be narrow.
    fn camera(&mut self, now: f64) -> Pose {
        let Some(bump) = self.bump.as_mut().filter(|_| self.motion.is_none()) else {
            return self.pose;
        };
        let elapsed = now - *bump.started.get_or_insert(now);
        // Lean in for a third and return for the rest. Running shortens it to fit a step.
        let length = bump.interval.min(NUDGE);
        if elapsed >= bump.interval {
            self.bump = None;
            return self.pose;
        }
        let t = (3. * elapsed / length)
            .min(1.5 * (length - elapsed) / length)
            .clamp(0., 1.);
        // At most 3/8 of body width, inside the cleared standing footprint.
        let dims = self.compiled.dimensions();
        let reach = 1.5
            * 0.06_f64
                .min(dims.cell_meters() * 0.03)
                .min(f64::from(dims.body_width_mm) / 4000.);
        let shift = reach * t * t * (3. - 2. * t);
        let mut camera = self.pose;
        match bump.toward {
            Side::North => camera.eye[2] -= shift,
            Side::East => camera.eye[0] += shift,
            Side::South => camera.eye[2] += shift,
            Side::West => camera.eye[0] -= shift,
        }
        camera
    }

    fn paused_click(
        &mut self,
        buttons: &[&egui::Response],
        cancelled_primary: bool,
        native_mouse_held: Option<bool>,
    ) -> Option<egui::Id> {
        owned_click(
            &mut self.paused_press,
            buttons,
            cancelled_primary,
            native_mouse_held,
        )
    }

    fn blocker_button(
        &self,
        ui: &mut Ui,
        session: &Session,
        allowed: bool,
    ) -> Option<egui::Response> {
        let refusal = self.blocked.as_ref()?;
        let (label, key, details) = match refusal.blocker {
            Some(Blocker::Boundary(edge, boundary)) => {
                let (label, kind) = match boundary.kind {
                    BoundaryKind::Wall => ("Show wall", 1),
                    BoundaryKind::Door => ("Show door", 2),
                    BoundaryKind::Opening => ("Show blocker", 3),
                };
                (
                    label,
                    Some((kind, boundary.id.0, edge.endpoints(), edge.level().tenths())),
                    refusal.reason.clone(),
                )
            }
            Some(Blocker::Floor(id)) => (
                "Show tile",
                Some((4, id.0, [[0; 2]; 2], 0)),
                format!("{} · Tile Space #{}", refusal.reason, id.0),
            ),
            None => ("Show blocker", None, refusal.reason.clone()),
        };
        let target = self.blocking_target(session);
        let button = ui
            .push_id(("show-blocker", self.map.0, self.revision, key), |ui| {
                ui.add_enabled(allowed && target.is_ok(), Button::new(label))
            })
            .inner;
        Some(match target {
            Err(reason) => button.on_disabled_hover_text(format!("{details}\n{reason}")),
            Ok(_) if !allowed => button.on_disabled_hover_text(
                "Finish or cancel the other input before showing the blocker.",
            ),
            Ok(_) => button.on_hover_text(format!(
                "{details}\nSelect and frame in Map View without moving the player."
            )),
        })
    }

    fn paused_controls(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        selection: Option<Target>,
        keys: &Keymap,
        pointer: PointerFacts,
        reload: Option<&egui::Response>,
    ) -> PausedCommand {
        let target = inspected(session, selection);
        let (resume, stop, button) = ui
            .horizontal(|ui| {
                if ui.available_width() < 170. {
                    ui.spacing_mut().item_spacing.x = 4.;
                    ui.spacing_mut().button_padding.x = 3.;
                }
                let row = [
                    ("Resume", Command::Resume),
                    ("Stop", Command::Stop),
                    ("Teleport", Command::Teleport),
                ];
                let hints = Hints::new(ui, keys, &row);
                let resume = hints.button(ui, "Resume", Command::Resume, true);
                let stop = hints.button(ui, "Stop", Command::Stop, true);
                // A press for one destination must not follow a changing selection.
                let key = target.ok().map(|player| player.node.0);
                let button = ui
                    .push_id(("teleport", key), |ui| {
                        let enabled = pointer.allowed && target.is_ok();
                        hints.button(ui, "Teleport", Command::Teleport, enabled)
                    })
                    .inner;
                (resume, stop, button)
            })
            .inner;
        // Keep the existing row within a narrow dock. A blocked step adds its own row.
        let show = self.blocker_button(ui, session, pointer.allowed && pointer.allow_blocker);
        // The picture as the user last saw it: it is drawn below these buttons, later this frame.
        let view = ui.ctx().read_response(paused_view());
        let view = view.filter(|_| pointer.allowed && !ui.input(ctrl_click));
        let mut buttons = vec![&stop, &resume, &button];
        buttons.extend(reload);
        buttons.extend(&show);
        buttons.extend(&view);
        let command = self.paused_click(
            &buttons,
            pointer.allowed && pointer.cancelled_primary,
            pointer.native_mouse_held,
        );
        let hint = match target {
            Ok(player) => {
                let id = player.node.0;
                if command == Some(button.id) {
                    self.teleport(session, player);
                }
                button.on_hover_text(format!("Jump to Tile Space #{id} without walking there."));
                format!("Target #{id} · Paused")
            }
            Err(reason) => {
                button.on_disabled_hover_text(reason);
                match selection {
                    Some(Target::Tile(id)) => format!("#{}: {reason}", id.0),
                    _ => reason.into(),
                }
            }
        };
        PausedCommand {
            resume: command.is_some_and(|id| id == resume.id || id == paused_view()),
            stop: command == Some(stop.id),
            reload: command.is_some() && command == reload.map(|r| r.id),
            hint,
            // Recheck the recorded identity at acceptance, not just at widget creation.
            show_blocker: if pointer.allowed
                && pointer.allow_blocker
                && show
                    .as_ref()
                    .is_some_and(|button| command == Some(button.id))
            {
                self.blocking_target(session).ok()
            } else {
                None
            },
        }
    }

    fn draw(
        &mut self,
        ui: &mut Ui,
        keys: &Keymap,
        options: CameraOptions,
        pointer: PointerFacts,
        paused_hint: Option<&str>,
    ) -> bool {
        let now = ui.input(|i| i.time);
        self.advance(now);
        let dimensions = self.compiled.dimensions();
        let feet = self.pose.eye[1] - camera_height::eye_meters(dimensions);
        let mut camera = options.height.view(self.camera(now), dimensions);
        if !self.paused && (self.motion.is_some() || self.bump.is_some() || self.held.is_some()) {
            ui.ctx().request_repaint();
        }
        let w = ui
            .available_width()
            .min((ui.available_height() - 44.) * 16. / 9.);
        let allow_look = pointer.allowed
            && options.look.mode != LookMode::Off
            && !self.paused
            && ui.is_enabled()
            && w >= 1.;
        self.look.update(ui, options.look, allow_look);
        let (yaw, pitch) = self.look.angles(options.look);
        let (returning_yaw, returning_pitch) = self.returning();
        camera.yaw += yaw + returning_yaw;
        let pitch = pitch + returning_pitch;
        if w >= 1. {
            ui.vertical_centered(|ui| {
                let size = egui::vec2(w, w * 9. / 16.);
                let rect = self.view.show(ui, &self.compiled, camera, pitch, size);
                if allow_look {
                    self.look.show(ui, rect, options.look, keys);
                } else if self.paused {
                    let view = ui
                        .interact(rect, paused_view(), egui::Sense::CLICK)
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    beside(&view, "Click to resume.");
                }
            });
        }
        let status = format!(
            "Tile Space #{} · {:?} · r{}",
            self.player.node.0, self.player.facing, self.revision
        );
        camera_height::status_line(ui, &status, camera.eye[1], feet, dimensions);
        if self.paused {
            let hint = paused_hint.unwrap_or("Paused");
            self.ambiguity_hint(ui, pointer, Some(hint), |_| {})
                .unwrap_or_else(|| {
                    ui.add(Label::new(hint).truncate());
                    false
                })
        } else {
            self.controls_hint(ui, pointer, keys, self.look.turned(options.look))
        }
    }

    // Use the same one-line hint area while playing or paused. The disclosure
    // only reads the old compiled revision. A scrollable list works even for
    // a densely stacked column, which an unscrollable tooltip could clip.
    fn ambiguity_hint(
        &mut self,
        ui: &mut Ui,
        pointer: PointerFacts,
        paused_hint: Option<&str>,
        help: impl FnOnce(&mut Ui),
    ) -> Option<bool> {
        let popup = routes_popup();
        let was_open = egui::Popup::is_id_open(ui.ctx(), popup);
        let Some(refusal) = self.blocked.as_ref().filter(|r| r.route_count() != 0) else {
            self.routes_press = None;
            self.routes_opened_for = None;
            egui::Popup::close_id(ui.ctx(), popup);
            return None;
        };
        let owner = (self.player.node, refusal.toward, self.paused);
        let focused =
            ui.input(|i| i.focused && !i.events.contains(&egui::Event::WindowFocused(false)));
        if was_open && (self.routes_opened_for != Some(owner) || !focused) {
            egui::Popup::close_id(ui.ctx(), popup);
            self.routes_opened_for = None;
            self.routes_press = None;
        }
        let open = egui::Popup::is_id_open(ui.ctx(), popup);
        let count = refusal.route_count();
        let title = format!("{} ({count})", refusal.reason);
        let mut label = format!("Routes ({count}) · {}", refusal.reason);
        if let Some(hint) = paused_hint {
            label.push_str(" · ");
            label.push_str(hint);
        }
        let label = egui::RichText::new(label).color(ui.visuals().warn_fg_color);
        let key = (
            "ambiguous-routes",
            self.map.0,
            self.revision,
            self.player.node.0,
            refusal.toward.map(|side| side.heading().index()),
            self.paused,
        );
        let detail = ui
            .push_id(key, |ui| {
                ui.add_enabled(
                    open || pointer.allow_blocker,
                    Button::new(label).small().truncate(),
                )
            })
            .inner
            .on_hover_text("Open the actual candidate list for this refused step.");
        // A real, owned click or keyboard activation may open the popup; a
        // mixed/retargeted gesture must not. The existing menu may be dismissed.
        let accepted = if open || pointer.allow_blocker {
            owned_click(
                &mut self.routes_press,
                &[&detail],
                pointer.cancelled_primary,
                pointer.native_mouse_held,
            )
            .is_some()
        } else {
            self.routes_press = None;
            false
        };
        if accepted && !open {
            self.routes_opened_for = Some(owner);
        }
        let shown = egui::Popup::menu(&detail)
            .id(popup)
            .open_memory(accepted.then_some(egui::SetOpenCommand::Toggle))
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                ui.set_max_width(ui.spacing().tooltip_width);
                ui.label(title);
                ui.label(format!(
                    "Physical status on walking revision r{}:",
                    self.revision
                ));
                let height = (ui.ctx().content_rect().height() * 0.45).max(80.);
                ui.weak("Scroll or use Page Up / Page Down for more routes.");
                // This disclosure has no editable or selectable row. Page
                // keys belong only to the live popup and cannot move the
                // player or select an object in the underlying map.
                let pages = ui.input_mut(|i| {
                    i8::from(i.consume_key(egui::Modifiers::NONE, egui::Key::PageUp))
                        - i8::from(i.consume_key(egui::Modifiers::NONE, egui::Key::PageDown))
                });
                let scroll = egui::ScrollArea::vertical()
                    .id_salt("routes-scroll")
                    .max_height(height)
                    // Give the first and last glyphs real space from the
                    // scroll clip, including fractional-scale pixel rounding.
                    .content_margin(egui::Margin::symmetric(0, 4))
                    // A keyboard page is a discrete move, not an unfinished
                    // animation target. Wheel and touch keep egui's scrolling.
                    .animated(false);
                // Reset the whole scroll state, including any outstanding
                // animated target or touch momentum, for a fresh disclosure.
                if accepted && !open {
                    let scroll_id = ui.make_persistent_id(egui::IdSalt::new("routes-scroll"));
                    egui::scroll_area::State::default().store(ui.ctx(), scroll_id);
                }
                let _list = scroll.show_viewport(ui, |ui, viewport| {
                    if pages != 0 {
                        let page = viewport.height().min(ui.clip_rect().height()).max(0.) * 0.8;
                        ui.scroll_with_delta(egui::vec2(0., f32::from(pages) * page));
                    }
                    if let Some(routes) = refusal.route_details(&self.compiled) {
                        for route in routes {
                            ui.label(route);
                        }
                    }
                    ui.clip_rect()
                });
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        popup.with("scroll-observation"),
                        (
                            _list.state.offset.y,
                            _list.content_size.y,
                            _list.inner_rect,
                            _list.inner,
                        ),
                    );
                });
                if let Some(hint) = paused_hint {
                    ui.label(hint);
                }
                help(ui);
            })
            .is_some();
        if !egui::Popup::is_id_open(ui.ctx(), popup) {
            self.routes_opened_for = None;
        }
        // The workspace spends even the click that closes a menu on that
        // menu, never on painting or selecting in the underlying Map View.
        Some(was_open || shown)
    }

    fn controls_hint(
        &mut self,
        ui: &mut Ui,
        pointer: PointerFacts,
        keys: &Keymap,
        turned: bool,
    ) -> bool {
        let controls = keys.movement_hint();
        let controls = match keys.control_hint(Command::FaceForward) {
            Some(key) if turned => format!("{key} faces forward · {controls}"),
            _ => controls,
        };
        if let Some(menu) = self.ambiguity_hint(ui, pointer, None, |ui| {
            ui.label(&controls);
            ui.label(keys.movement_help());
        }) {
            return menu;
        }
        let label = match self.blocked_reason() {
            Some(reason) => egui::RichText::new(reason).color(ui.visuals().warn_fg_color),
            None => egui::RichText::new(&controls),
        };
        ui.add(Label::new(label).truncate()).on_hover_ui(|ui| {
            ui.label(controls);
            ui.label(keys.movement_help());
        });
        false
    }
}

impl Playback {
    pub(crate) fn routes_menu_open(ctx: &egui::Context) -> bool {
        egui::Popup::is_id_open(ctx, routes_popup())
    }

    pub(crate) fn close_routes_menu(ctx: &egui::Context) {
        egui::Popup::close_id(ctx, routes_popup());
    }

    /// Why the last Reload refused the open map, while that still holds.
    pub(crate) fn refusal(&self, session: &Session) -> Option<&str> {
        self.walk.as_ref()?.refusal(session)
    }

    pub(crate) fn set_native_mouse_held(&mut self, mouse_held: Option<bool>) {
        self.native_mouse_held = mouse_held;
    }

    // A walk stays on its own revision, so it can differ from the open map.
    fn dimensions(&self, session: &Session) -> Dimensions {
        self.walk.as_ref().map_or_else(
            || session.map().dungeon().dimensions(),
            |walk| walk.compiled.dimensions(),
        )
    }

    /// Returns whether the menu was open in this pass.
    pub(crate) fn camera_menu(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        keys: &Keymap,
        number_fields: &mut Vec<egui::Id>,
    ) -> bool {
        let dimensions = self.dimensions(session);
        self.camera_height.menu(ui, dimensions, keys, number_fields)
    }

    pub(crate) fn speed_menu(&mut self, ui: &mut Ui, keys: &Keymap) {
        let title = format!("Preview movement speed · {}×", self.speed);
        ui.menu_button(title, |ui| {
            for speed in SPEEDS {
                let choice = ui.radio_value(&mut self.speed, speed, format!("{speed}×"));
                if choice.clicked() {
                    choice.surrender_focus();
                    ui.close();
                }
            }
            next_choice(ui, keys, Command::Speed);
        });
    }

    pub(crate) fn load_look_preferences(&mut self, project: &Path) -> Option<String> {
        let (prefs, notice) = LookPreferences::load(project);
        self.look_preferences = prefs;
        notice
    }

    pub(crate) fn reset_for_project(&mut self) {
        *self = Self {
            look_preferences: std::mem::take(&mut self.look_preferences),
            ..Self::default()
        };
    }

    /// Returns whether the submenu was open in this pass, when a press outside only closes it.
    pub(crate) fn look_menu(
        &mut self,
        ui: &mut Ui,
        keys: &Keymap,
        number_fields: &mut Vec<egui::Id>,
    ) -> bool {
        let mut settings = self.look_preferences.settings;
        let open = look::menu(ui, &mut settings, keys, number_fields);
        self.set_look(settings);
        open
    }

    fn set_look(&mut self, settings: LookSettings) {
        let before = std::mem::replace(&mut self.look_preferences.settings, settings);
        // A new limit moves a view that is turned. Anything else starts again from straight
        // ahead, and never carries a held drag into another mode.
        if (settings.mode, settings.returns) != (before.mode, before.returns) {
            if let Some(walk) = &mut self.walk {
                walk.look.face_forward();
            }
        }
    }

    /// Keep free-look changes on disk, once per change. Returns a message if that failed.
    pub(crate) fn save_look(&mut self, project: &Path) -> Option<String> {
        let error = self.look_preferences.save(project).err()?;
        Some(format!(
            "Preview free-look changed for this session only: {error}"
        ))
    }

    // Switching maps ends the walk. Edits to its map keep it on its own revision.
    pub(crate) fn sync(&mut self, session: &Session) -> bool {
        let revision = (session.map_id(), session.revision());
        let previous = self.geometry_seen.replace(revision);
        let changed = previous != Some(revision);
        if changed {
            self.geometry_press = None;
            if let Some(geometry) = &mut self.geometry {
                if previous.is_none_or(|(map, _)| map != revision.0) {
                    geometry.fit();
                } else {
                    geometry.invalidate();
                    geometry.cancel_navigation();
                }
            }
        }
        let Some(walk) = &mut self.walk else {
            return changed && self.geometry.is_some();
        };
        if !walk.on_map(session) {
            self.walk = None;
        } else if walk.seen != session.revision() {
            walk.seen = session.revision();
            walk.paused_press = None;
            walk.routes_press = None;
        }
        false
    }

    pub(crate) fn geometry_direction(&self) -> Option<&'static str> {
        self.geometry.as_ref().map(|g| g.direction.label())
    }

    // Entry is in the stopped dock header, beside the ordinary Preview camera menu.
    // The workspace supplies the same exact guard used for Show blocker.
    pub(crate) fn enter_geometry(&mut self, response: &egui::Response, allowed: bool) {
        if !allowed || self.active() || self.geometry.is_some() {
            self.geometry_press = None;
            return;
        }
        // Context::input holds egui's Context lock. Read the frame number before
        // entering it, as show() does, to avoid re-entering that lock.
        let frame = response.ctx.cumulative_frame_nr();
        let cancelled = response
            .ctx
            .input(|input| self.pointer.cancelled_primary(frame, input));
        if owned_click(
            &mut self.geometry_press,
            &[response],
            cancelled,
            self.native_mouse_held,
        )
        .is_some()
        {
            self.geometry = Some(Geometry::default());
            response.ctx.request_repaint();
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.walk.is_some()
    }

    pub(crate) fn running(&self, session: &Session) -> bool {
        self.walk
            .as_ref()
            .is_some_and(|walk| walk.on_map(session) && !walk.paused)
    }

    /// The pointer left the window: its drag is over, even if the button stays down.
    pub(crate) fn release_look(&mut self) {
        if let Some(geometry) = &mut self.geometry {
            geometry.cancel_navigation();
        }
        if let Some(walk) = &mut self.walk {
            walk.look.release();
        }
    }

    pub(crate) fn begin_geometry_workspace(
        &mut self,
        ctx: &egui::Context,
        session: &Session,
        visible: bool,
        allowed: bool,
    ) {
        Geometry::begin_workspace(ctx);
        if let Some(geometry) = &mut self.geometry {
            geometry.preclaim_middle(ctx, session, visible, allowed);
        }
    }

    pub(crate) fn finish_geometry_workspace(&self, ctx: &egui::Context, visible: bool) {
        if let Some(geometry) = &self.geometry {
            geometry.finish_workspace(ctx, visible);
        } else {
            Geometry::finish_hidden_workspace(ctx);
        }
    }

    pub(crate) fn release_geometry_drag(&self, ctx: &egui::Context) {
        if let Some(geometry) = &self.geometry {
            geometry.release_drag(ctx);
        }
    }

    pub(crate) fn pause(&mut self) {
        self.geometry_press = None;
        if let Some(geometry) = &mut self.geometry {
            // Hiding the dock ends the gesture. A fresh reveal starts fitted.
            geometry.fit();
        }
        if let Some(walk) = &mut self.walk {
            walk.set_paused(true);
        }
    }

    /// The window lost focus: the walk plays on, but no key or button still counts as held.
    pub(crate) fn release_inputs(&mut self) {
        self.geometry_press = None;
        if let Some(geometry) = &mut self.geometry {
            geometry.cancel_navigation();
        }
        if let Some(walk) = &mut self.walk {
            walk.release_inputs();
        }
    }

    // Only a fresh press arms a repeat. Draw each arrival, or finish each nudge, before the next
    // try. A modifier can change the pace between steps, never the direction.
    pub(crate) fn hold(&mut self, session: &Session, held: Option<Control>) {
        if let Some(walk) = &mut self.walk {
            walk.held =
                held.filter(|to| walk.held.is_some_and(|from| from.walking() == to.walking()));
            let ready = walk.motion.is_none() && walk.bump.is_none();
            if let Some(control) = walk.held.filter(|_| ready) {
                self.command(session, control);
            }
        }
    }

    pub(crate) fn command(&mut self, session: &Session, control: Control) {
        let Some(walk) = self
            .walk
            .as_mut()
            .filter(|s| !s.paused && s.on_map(session))
        else {
            return;
        };
        if walk
            .motion
            .as_ref()
            .is_some_and(|motion| motion.link.is_some())
        {
            walk.held = None;
            return;
        }
        let from = walk.player;
        let speed = if control == control.walking() {
            self.speed
        } else {
            2. * self.speed
        };
        // With this setting any movement key faces the view forward, and Forward and Run first
        // turn to the side it shows (Master §10). A wall there still gets the turn, then the
        // nudge (owner, #133).
        let settings = self.look_preferences.settings;
        let mut look = (0., 0.);
        let mut turn = match control {
            Control::Left => -1,
            Control::Right => 1,
            _ => 0,
        };
        if settings.returns == Return::Move {
            look = walk.look.angles(settings);
            walk.look.face_forward();
            if matches!(control, Control::Forward | Control::Run) {
                turn = look::quarters(look.0);
                walk.player.turn(turn);
            }
        }
        // A new press starts at the last committed anchor; no pending action survives Pause.
        match walk.player.act(&walk.compiled, control, |_| true) {
            Ok(link) => {
                // A quick press can come while the view is still on its way back. The new move
                // starts at the last one's heading, so the view goes on from where it is drawn.
                let bending = |motion: &&Motion| motion.look != (0., 0.) || look != (0., 0.);
                if let Some(motion) = walk.motion.as_ref().filter(bending) {
                    let left = motion.left();
                    look.0 += (motion.look.0 - f64::from(motion.turn) * FRAC_PI_2) * left;
                    look.1 += motion.look.1 * left;
                }
                walk.held = link.map(|_| control);
                walk.blocked = None;
                walk.bump = None;
                walk.motion = Some(Motion {
                    from,
                    link,
                    turn,
                    look: (look::shortest(look.0, turn), look.1),
                    duration: match link {
                        None => TURN,
                        Some(_) => STEP / speed,
                    },
                    elapsed: 0.,
                    last_time: None,
                });
            }
            Err(refusal) => {
                // Finish any turn before nudging.
                match walk.motion.as_mut().filter(|motion| motion.left() > 0.) {
                    Some(motion) => motion.also(turn, look),
                    None if look != (0., 0.) => {
                        walk.motion = Some(Motion {
                            from,
                            link: None,
                            turn,
                            look,
                            duration: TURN * f64::from(turn.abs().max(1)),
                            elapsed: 0.,
                            last_time: None,
                        });
                    }
                    None => {}
                }
                walk.bump = refusal.toward.map(|toward| Bump {
                    toward,
                    interval: STEP / speed,
                    started: None,
                });
                walk.blocked = Some(refusal);
                // Without a nudge there is nothing to repeat.
                walk.held = walk.bump.is_some().then_some(control);
            }
        }
    }

    pub(crate) fn marker(&self, ui: &Ui, canvas: &crate::Canvas, session: &Session) {
        if let Some(walk) = self.walk.as_ref().filter(|w| w.on_map(session)) {
            walk.pose.marker(ui, canvas, &walk.compiled);
        }
    }

    // The workspace applies the returned selection, with its own current input guard.
    pub(crate) fn blocking_target(&self, session: &Session) -> Result<Target, &'static str> {
        self.walk
            .as_ref()
            .ok_or("Preview is stopped.")?
            .blocking_target(session)
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        selection: Option<Target>,
        keys: &Keymap,
        allow_input: bool,
        allow_blocker: bool,
    ) -> (Option<Target>, bool) {
        let frame = ui.ctx().cumulative_frame_nr();
        let native_mouse_held = self.native_mouse_held;
        let cancelled_primary = ui.input(|i| self.pointer.cancelled_primary(frame, i));
        if let Some(geometry) = &mut self.geometry {
            if geometry.show(
                ui,
                session,
                &mut self.geometry_press,
                geometry::GeometryInput {
                    selection,
                    allowed: allow_blocker,
                    cancelled_primary,
                    native_mouse_held,
                },
            ) {
                self.geometry = None;
                ui.ctx().request_repaint();
            }
            return (None, false);
        }
        let Some(walk) = &mut self.walk else {
            if let Some(player) = launch(ui, session, selection, keys) {
                self.geometry_press = None;
                self.walk = Some(Walk::start(session, player));
                ui.ctx().request_repaint();
            }
            return (None, false);
        };
        let paused = walk.paused;
        let reload = walk
            .outdated(session)
            .then(|| reload_row(ui, walk, session, keys));
        let (toggle, stop, reloaded, paused_hint, show_blocker) = if paused {
            let command = walk.paused_controls(
                ui,
                session,
                selection,
                keys,
                PointerFacts {
                    allowed: allow_input,
                    allow_blocker,
                    cancelled_primary,
                    native_mouse_held,
                },
                reload.as_ref(),
            );
            (
                command.resume,
                command.stop,
                command.reload,
                Some(command.hint),
                command.show_blocker,
            )
        } else {
            ui.horizontal(|ui| {
                let row = [("Pause", Command::Pause), ("Stop", Command::Stop)];
                let hints = Hints::new(ui, keys, &row);
                let pause = press(&hints.button(ui, "Pause", Command::Pause, true));
                let stop = press(&hints.button(ui, "Stop", Command::Stop, true));
                let (hint, details) = keys.run_hint();
                ui.add(Label::new(hint).truncate()).on_hover_text(details);
                let reloaded = reload.as_ref().is_some_and(|r| {
                    let clicked = r.clicked();
                    if clicked {
                        r.surrender_focus();
                    }
                    clicked
                });
                (pause, stop, reloaded, None, None)
            })
            .inner
        };
        if stop {
            self.walk = None;
            Self::close_routes_menu(ui.ctx());
            ui.ctx().request_repaint();
            return (None, false);
        }
        if reloaded {
            walk.reload(session);
            ui.ctx().request_repaint();
        } else if toggle {
            walk.set_paused(!paused);
        }
        let menu = walk.draw(
            ui,
            keys,
            CameraOptions {
                look: self.look_preferences.settings,
                height: self.camera_height,
            },
            PointerFacts {
                allowed: allow_input,
                allow_blocker,
                cancelled_primary,
                native_mouse_held,
            },
            paused_hint.as_deref(),
        );
        (show_blocker, menu)
    }
}

// Offer Reload while the open map differs from the walk's revision.
fn reload_row(ui: &mut Ui, walk: &Walk, session: &Session, keys: &Keymap) -> egui::Response {
    let refusal = walk.refusal(session);
    let button = ui
        .horizontal(|ui| {
            let hints = Hints::new(ui, keys, &[("Reload", Command::Reload)]);
            let button = hints.button(ui, "Reload", Command::Reload, true);
            let button = button.on_hover_text(format!(
                "Walk the edited map (r{}) from Tile Space #{}, facing {:?}.",
                session.revision(),
                walk.player.node.0,
                walk.player.facing
            ));
            let text = match refusal {
                Some(_) => format!("Kept r{}", walk.revision),
                None => format!("Map edited · showing r{}", walk.revision),
            };
            ui.add(Label::new(text).truncate());
            button
        })
        .inner;
    button
}

// How to get out of a refused Reload, shown when hovering its reason in the status bar.
pub(crate) const RECOVERY: &str = "Undo or Redo back to the map you're walking, \
                        Pause and Teleport to another Tile Space, or Stop.";

fn reload_target(session: &Session, mut player: Player) -> Result<Player, String> {
    // Defensive: Play refuses such maps and no editor edit adds a custom surface today.
    if !session
        .map()
        .dungeon()
        .layout()
        .custom_surfaces()
        .is_empty()
    {
        return Err("Custom surfaces can't be walked.".into());
    }
    let id = player.node.0;
    let facing = player.facing;
    player = Player::launch(session.compiled(), Some(player.node)).map_err(|reason| {
        if reason == "Tile Space not found" {
            format!("Tile Space #{id} Removed.")
        } else {
            format!("No room to stand on Tile Space #{id}.")
        }
    })?;
    player.facing = facing;
    Ok(player)
}

fn standing_pose(map: &CompiledMap, player: Player) -> Result<Pose, &'static str> {
    let at = player.node;
    let heading = i32::from(player.facing.heading().index()) / 8;
    Pose::between(map, at, at, None, heading, 0, 1.)
}

// How a key steps through a menu of choices.
fn next_choice(ui: &mut Ui, keys: &Keymap, command: Command) {
    if let Some(hint) = keys.control_hint(command) {
        ui.weak(format!("{hint} picks the next one"));
    }
}

fn press(response: &egui::Response) -> bool {
    if response.clicked() {
        response.surrender_focus();
        true
    } else {
        false
    }
}

fn inspected(session: &Session, selection: Option<Target>) -> Result<Player, &'static str> {
    match selection {
        Some(Target::Tile(id)) => Player::launch(session.compiled(), Some(id)),
        _ => Err("Select a Tile Space in Outliner."),
    }
}

fn face_initial_start(mut player: Player, map: &Dungeon) -> Player {
    if map.start() == Some(player.node) {
        player.facing = map.start_facing().unwrap_or(Side::North);
    }
    player
}

fn walkable(session: &Session) -> Result<(), &'static str> {
    let layout = session.map().dungeon().layout();
    if layout.custom_surfaces().is_empty() {
        Ok(())
    } else {
        Err("Preview needs a map without custom surfaces.")
    }
}

// Where Play begins, or why it can't.
fn from_start(session: &Session) -> Result<Player, &'static str> {
    walkable(session)?;
    let player = Player::launch(session.compiled(), None)?;
    Ok(face_initial_start(player, session.map().dungeon()))
}

// Where Play here begins, or why it can't.
fn from_selection(session: &Session, selection: Option<Target>) -> Result<Player, &'static str> {
    walkable(session)?;
    let player = inspected(session, selection)?;
    Ok(face_initial_start(player, session.map().dungeon()))
}

fn launch(
    ui: &mut Ui,
    session: &Session,
    selection: Option<Target>,
    keys: &Keymap,
) -> Option<Player> {
    if let Err(reason) = walkable(session) {
        ui.label(reason);
        return None;
    }
    let start = from_start(session);
    let here = from_selection(session, selection);
    let allowed = session.stroke().is_none();
    let choice = ui
        .horizontal(|ui| {
            let row = [("Play", Command::Play), ("Play here", Command::PlayHere)];
            let hints = Hints::new(ui, keys, &row);
            let enabled = allowed && start.is_ok();
            if press(&hints.button(ui, "Play", Command::Play, enabled)) {
                return start.ok();
            }
            let enabled = allowed && here.is_ok();
            if press(&hints.button(ui, "Play here", Command::PlayHere, enabled)) {
                return here.ok();
            }
            None
        })
        .inner;
    match start {
        Ok(player) => ui.label(format!("Start · Tile Space #{}", player.node.0)),
        Err(_) if session.map().dungeon().start().is_none() => ui.label("Start · Not set"),
        Err(reason) => ui.label(format!("Start: {reason}")),
    };
    match here {
        Ok(player) => ui.label(format!("Here · Tile Space #{}", player.node.0)),
        Err(reason) if matches!(selection, Some(Target::Tile(_))) => {
            ui.label(format!("Here: {reason}"))
        }
        Err(reason) => ui.label(reason),
    };
    choice
}

#[test]
fn ordinary_launch_reopens_saved_start_facing() {
    use bdrpg::dungeon::{Edit, NodeId};
    use bdrpg::project::Project;
    use bdrpg::spatial::Cell;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    fn click_launch(session: &Session, tile: Option<NodeId>, button: &str) -> Player {
        // Exercise only the stopped Preview launch controls, not the workspace or live inputs.
        let mut h = Harness::builder().build_ui_state(
            |ui, launched| {
                let keys = Keymap::for_capture();
                if let Some(player) = launch(ui, session, tile.map(Target::Tile), &keys) {
                    *launched = Some(player);
                }
            },
            None,
        );
        h.get_by_label(button).click();
        h.run();
        h.into_state().expect("the selected button starts Preview")
    }

    let start = NodeId(1);
    let elsewhere = NodeId(2);
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(start, Cell::new(0, 0, 0)),
            Edit::Paint(elsewhere, Cell::new(1, 0, 0)),
            Edit::SetStart(Some(start)),
        ])
        .unwrap();
    let directory = tempfile::tempdir().unwrap();
    let manifest = directory.path().join("project.json");
    let read_manifest = || -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap()
    };
    let mut project = Project::default();
    let map_id = project.add_map("Start facing".into(), map).unwrap();
    project.save(directory.path()).unwrap();
    let original = read_manifest();

    let mut session = Session::open(directory.path(), Some(map_id)).unwrap();
    assert_eq!(
        click_launch(&session, None, "Play"),
        Player {
            node: start,
            facing: Side::North
        }
    );
    assert!(session.set_start_facing(start, Side::West).unwrap());
    assert!(!session.set_start_facing(start, Side::West).unwrap());
    assert!(session.undo());
    assert!(!session.can_undo());
    assert_eq!(session.map().dungeon().start_facing(), Some(Side::North));
    assert!(session.redo());

    session.save().unwrap();
    let mut expected = original;
    expected["maps"][0]["records"]["start"]["facing"] = "west".into();
    assert_eq!(read_manifest(), expected);

    let mut reopened = Session::open(directory.path(), Some(map_id)).unwrap();
    assert!(!reopened.can_undo());
    let authored = Player {
        node: start,
        facing: Side::West,
    };
    assert_eq!(click_launch(&reopened, None, "Play"), authored);
    assert_eq!(click_launch(&reopened, Some(start), "Play here"), authored);
    assert_eq!(
        click_launch(&reopened, Some(elsewhere), "Play here"),
        Player {
            node: elsewhere,
            facing: Side::North
        }
    );
    assert!(reopened.set_start(elsewhere).unwrap());
    assert_eq!(
        click_launch(&reopened, None, "Play"),
        Player {
            node: elsewhere,
            facing: Side::North
        }
    );
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod look_checks;

#[cfg(test)]
mod camera_checks;
