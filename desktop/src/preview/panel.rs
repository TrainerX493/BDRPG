//! One transient player for the revision on screen. Only the camera interpolates.
use super::live::{Control, Player};
use super::{Pose, View};
use crate::inspect::Target;
use crate::shortcuts::{Action, Keymap};
use bdrpg::navigation::{CompiledMap, LinkId};
use bdrpg::project::MapId;
use bdrpg::spatial::Side;
use bevy_egui::egui::{self, Button, Label, Ui};
use editor_model::Session;

pub(crate) struct Playback {
    walk: Option<Walk>,
    speed: f64,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            walk: None,
            speed: 1.,
        }
    }
}

struct Walk {
    map: MapId,
    revision: u64,
    player: Player,
    paused: bool,
    run_held: bool,
    blocked: Option<String>,
    motion: Option<Motion>,
    bump: Option<Bump>,
    look: Look,
    pose: Pose,
    view: View,
}

#[derive(Default)]
struct Look {
    image: Option<egui::Rect>,
    held: bool,
}

impl Look {
    fn yaw(&mut self, ui: &Ui) -> f64 {
        // A batch may end far from the press. Start only on the image the user saw.
        let Some(image) = self.image else { return 0. };
        let drag = ui.input(|i| {
            use egui::PointerButton::{Extra1, Extra2, Middle, Secondary};
            let p = &i.pointer;
            if !p.primary_down()
                || !i.focused
                || i.events.contains(&egui::Event::PointerGone)
                || i.key_pressed(egui::Key::Escape)
                || i.key_pressed(egui::Key::Tab)
                || [Secondary, Middle, Extra1, Extra2]
                    .into_iter()
                    .any(|b| p.button_down(b))
            {
                return None;
            }
            let dx = if p.could_any_button_be_click() {
                0.
            } else {
                p.total_drag_delta()?.x
            };
            Some((p.primary_pressed(), p.press_origin()?, dx))
        });
        let Some((pressed, start, dx)) = drag else {
            self.held = false;
            return 0.;
        };
        if pressed {
            self.held = image.contains(start) && ui.ctx().layer_id_at(start) == Some(ui.layer_id());
        }
        if self.held {
            f64::from((2. * dx / image.width()).clamp(-1., 1.)) * std::f64::consts::FRAC_PI_3
        } else {
            0.
        }
    }

    fn show(&mut self, ui: &Ui, rect: egui::Rect) {
        let response = ui.interact(rect, ui.make_persistent_id("look"), egui::Sense::hover());
        self.image = Some(response.interact_rect);
        if self.held {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else {
            let response = response.on_hover_cursor(egui::CursorIcon::Grab);
            let mut hint = egui::Tooltip::for_enabled(&response);
            hint.popup = hint.popup.align(egui::RectAlign::LEFT);
            hint.show(|ui| ui.label("Drag left or right to look.\nRelease to face forward."));
        }
    }
}

struct Bump {
    toward: Side,
    started: Option<f64>,
}

struct Motion {
    from: Player,
    link: Option<LinkId>,
    turn: i32,
    duration: f64,
    elapsed: f64,
    last_time: Option<f64>,
}

impl Walk {
    fn start(session: &Session, player: Player) -> Self {
        let at = player.node;
        let pose = Pose::between(session.compiled(), at, at, None, 0, 0, 1.)
            .expect("launch checked the floor");
        Self {
            map: session.map_id(),
            revision: session.revision(),
            player,
            paused: false,
            run_held: false,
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
        self.look = Look::default();
        self.run_held = false;
        self.bump = None;
        if let Some(motion) = &mut self.motion {
            motion.last_time = None;
        }
    }

    fn current(&self, session: &Session) -> bool {
        self.map == session.map_id() && self.revision == session.revision()
    }

    fn advance(&mut self, map: &CompiledMap, now: f64) {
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
            map,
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

    // The marker follows the walk, never the nudge. Finish a step or turn before
    // leaning toward the wall at its destination: its path may be a narrow stair.
    fn camera(&mut self, map: &CompiledMap, now: f64) -> Pose {
        let Some(bump) = self.bump.as_mut().filter(|_| self.motion.is_none()) else {
            return self.pose;
        };
        let elapsed = now - *bump.started.get_or_insert(now);
        if elapsed >= 0.18 {
            self.bump = None;
            return self.pose;
        }
        let t = (elapsed / 0.06).min((0.18 - elapsed) / 0.12).clamp(0., 1.);
        // Stay inside the already cleared standing footprint, even in tiny cells.
        let dims = map.dimensions();
        let reach = 0.06_f64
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

    fn draw(&mut self, ui: &mut Ui, session: &Session, keys: &Keymap, allow_look: bool) {
        let now = ui.input(|i| i.time);
        self.advance(session.compiled(), now);
        let mut camera = self.camera(session.compiled(), now);
        if !self.paused && (self.motion.is_some() || self.bump.is_some() || self.run_held) {
            ui.ctx().request_repaint();
        }
        let w = ui
            .available_width()
            .min((ui.available_height() - 44.) * 16. / 9.);
        let allow_look = allow_look && !self.paused && ui.is_enabled() && w >= 1.;
        if !allow_look {
            self.look = Look::default();
        }
        if w >= 1. {
            ui.vertical_centered(|ui| {
                camera.yaw += self.look.yaw(ui);
                let rect =
                    self.view
                        .show(ui, session.compiled(), camera, egui::vec2(w, w * 9. / 16.));
                if allow_look {
                    self.look.show(ui, rect);
                }
            });
        }
        let status = format!(
            "Tile Space #{} · {:?} · r{}",
            self.player.node.0, self.player.facing, self.revision
        );
        ui.add(Label::new(&status).truncate()).on_hover_text(status);
        let hint = |c| keys.hint(Action::Preview(c));
        let controls = format!(
            "{}/{} move · {}/{} turn",
            hint(Control::Forward),
            hint(Control::Back),
            hint(Control::Left),
            hint(Control::Right)
        );
        if let Some(reason) = &self.blocked {
            let warning = egui::RichText::new(reason).color(ui.visuals().warn_fg_color);
            ui.add(Label::new(warning).truncate())
                .on_hover_text(controls);
        } else if self.paused {
            ui.weak("Paused");
        } else {
            ui.add(Label::new(&controls).truncate())
                .on_hover_text(controls);
        }
    }
}

impl Playback {
    pub(crate) fn speed_menu(&mut self, ui: &mut Ui) {
        let title = format!("Preview movement speed · {}×", self.speed);
        ui.menu_button(title, |ui| {
            for speed in [0.5, 1., 1.5] {
                let choice = ui.radio_value(&mut self.speed, speed, format!("{speed}×"));
                if choice.clicked() {
                    choice.surrender_focus();
                    ui.close();
                }
            }
        });
    }

    pub(crate) fn sync(&mut self, session: &Session) {
        if self
            .walk
            .as_ref()
            .is_some_and(|walk| !walk.current(session))
        {
            self.walk = None;
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.walk.is_some()
    }

    pub(crate) fn running(&self, session: &Session) -> bool {
        self.walk
            .as_ref()
            .is_some_and(|walk| walk.current(session) && !walk.paused)
    }

    pub(crate) fn recenter(&mut self) {
        if let Some(walk) = &mut self.walk {
            walk.look = Look::default();
        }
    }

    pub(crate) fn pause(&mut self) {
        if let Some(walk) = &mut self.walk {
            walk.set_paused(true);
        }
    }

    // Only a successful Run press arms a repeat. Draw each arrival before the next step.
    pub(crate) fn hold_run(&mut self, session: &Session, held: bool) {
        if let Some(walk) = &mut self.walk {
            walk.run_held &= held;
            if walk.run_held && walk.motion.is_none() {
                self.command(session, Control::Run);
            }
        }
    }

    pub(crate) fn command(&mut self, session: &Session, control: Control) {
        let Some(walk) = self
            .walk
            .as_mut()
            .filter(|s| !s.paused && s.current(session))
        else {
            return;
        };
        let from = walk.player;
        walk.run_held = false;
        // A new press starts at the last committed anchor; no pending action survives Pause.
        match walk.player.act(session.compiled(), control, |_| true) {
            Ok(link) => {
                walk.run_held = control == Control::Run;
                let speed = if walk.run_held {
                    2. * self.speed
                } else {
                    self.speed
                };
                walk.blocked = None;
                walk.bump = None;
                walk.motion = Some(Motion {
                    from,
                    link,
                    turn: match control {
                        Control::Left => -1,
                        Control::Right => 1,
                        _ => 0,
                    },
                    duration: match link {
                        None => 0.16,
                        Some(LinkId::Neighbor(..)) => 0.24 / speed,
                        Some(LinkId::Transition(_)) => 0.44 / speed,
                    },
                    elapsed: 0.,
                    last_time: None,
                });
            }
            Err(refusal) => {
                walk.blocked = Some(refusal.reason);
                walk.bump = refusal.wall.map(|toward| Bump {
                    toward,
                    started: None,
                });
            }
        }
    }

    pub(crate) fn marker(&self, ui: &Ui, canvas: &crate::Canvas, session: &Session) {
        if let Some(walk) = self.walk.as_ref().filter(|w| w.current(session)) {
            walk.pose.marker(ui, canvas, session.compiled());
        }
    }

    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        selection: Option<Target>,
        keys: &Keymap,
        allow_look: bool,
    ) {
        let Some(walk) = &mut self.walk else {
            if let Some(player) = launch(ui, session, selection) {
                self.walk = Some(Walk::start(session, player));
                ui.ctx().request_repaint();
            }
            return;
        };
        let paused = walk.paused;
        let (toggle, stop) = ui
            .horizontal(|ui| {
                let toggle = press(ui, if paused { "Resume" } else { "Pause" }, true);
                let stop = press(ui, "Stop", true);
                if !paused {
                    let key = keys.hint(Action::Preview(Control::Run));
                    let hint = format!("Hold {key} to run");
                    ui.add(Label::new(&hint).truncate()).on_hover_text(hint);
                }
                (toggle, stop)
            })
            .inner;
        if stop {
            self.walk = None;
            ui.ctx().request_repaint();
            return;
        }
        if toggle {
            walk.set_paused(!paused);
        }
        walk.draw(ui, session, keys, allow_look);
    }
}

fn press(ui: &mut Ui, label: &str, enabled: bool) -> bool {
    let response = ui.add_enabled(enabled, Button::new(label));
    if response.clicked() {
        response.surrender_focus();
        true
    } else {
        false
    }
}

fn launch(ui: &mut Ui, session: &Session, selection: Option<Target>) -> Option<Player> {
    if !session
        .map()
        .dungeon()
        .layout()
        .custom_surfaces()
        .is_empty()
    {
        ui.label("Preview needs a map without custom surfaces.");
        return None;
    }
    let start = Player::launch(session.compiled(), None);
    let here = match selection {
        Some(Target::Tile(id)) => Player::launch(session.compiled(), Some(id)),
        _ => Err("Select a Tile Space in Outliner."),
    };
    let allowed = session.stroke().is_none();
    let choice = ui
        .horizontal(|ui| {
            if press(ui, "Play", allowed && start.is_ok()) {
                return start.ok();
            }
            if press(ui, "Play here", allowed && here.is_ok()) {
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

#[cfg(test)]
mod tests;
