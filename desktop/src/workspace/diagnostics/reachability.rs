//! An explicitly requested report on the active compiled snapshot. Nothing in
//! this view edits the map or drives the live Preview actor.
use crate::inspect::Target;
use crate::Editor;
use bdrpg::dungeon::NodeId;
use bdrpg::navigation::FollowError;
use bdrpg::project::MapId;
use bdrpg::reachability::{analyze_cancellable, Report};
use bevy_egui::egui::{self, Button, ScrollArea, Ui};
use editor_model::Session;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

type Source = (MapId, u64);

#[derive(Debug)]
struct Rows {
    start: NodeId,
    reachable: usize,
    unreachable: Vec<NodeId>,
    no_way_back: Vec<NodeId>,
}

impl From<Report> for Rows {
    fn from(report: Report) -> Self {
        Self {
            start: report.start,
            reachable: report.reachable.len(),
            unreachable: report.unreachable.into_iter().collect(),
            no_way_back: report.no_way_back.into_iter().collect(),
        }
    }
}

#[derive(Debug)]
enum Outcome {
    Report(Rows),
    InvalidStart(FollowError),
    WorkerFailed,
}

struct Job {
    cancel: Arc<AtomicBool>,
    thread: JoinHandle<Option<Outcome>>,
}

#[derive(Default)]
pub(crate) struct Reachability {
    visible: bool,
    source: Option<Source>,
    observed: Option<Source>,
    // Distinct widget and scroll ownership for each explicit request, even
    // after undo/reopen to identical map and revision numbers.
    serial: u64,
    outcome: Option<Outcome>,
    // Kept until it actually exits, even after cancellation or project replacement.
    // There is never more than one analysis worker for an Editor.
    job: Option<Job>,
}

fn source(session: &Session) -> Source {
    (session.map_id(), session.revision())
}

impl Reachability {
    pub(super) fn visible(&self) -> bool {
        self.visible
    }

    pub(crate) fn invalidate(&mut self) {
        self.serial = self.serial.wrapping_add(1);
        self.source = None;
        self.outcome = None;
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Relaxed);
        }
    }

    // Editor::replace_session is an identity boundary even when map ID and revision
    // happen to match. Retain a cancelling worker, but never its result.
    pub(crate) fn reset_project(&mut self) {
        self.invalidate();
        self.observed = None;
        self.visible = false;
    }

    pub(crate) fn refresh(&mut self, ctx: &egui::Context, session: &Session) {
        let current = source(session);
        if self.observed != Some(current) {
            self.invalidate();
            self.observed = Some(current);
            ctx.request_repaint();
        }
        if self
            .job
            .as_ref()
            .is_some_and(|job| job.thread.is_finished())
        {
            let job = self.job.take().expect("finished job exists");
            let outcome = job.thread.join().unwrap_or(Some(Outcome::WorkerFailed));
            if !job.cancel.load(Ordering::Relaxed) && self.source == Some(source(session)) {
                self.outcome = outcome.or(Some(Outcome::WorkerFailed));
            }
            ctx.request_repaint();
        }
        if self.job.is_some() {
            // Also poll the worker's exit after its completion repaint, including
            // while the dock is hidden. Never join a work-in-progress thread.
            ctx.request_repaint_after(Duration::from_millis(60));
        }
    }

    fn start(&mut self, ctx: &egui::Context, session: &Session) {
        self.refresh(ctx, session);
        if self.job.is_some() {
            return;
        }
        self.visible = true;
        self.serial = self.serial.wrapping_add(1);
        self.source = Some(source(session));
        self.outcome = None;
        // This verdict is already cached by Session on the same compiled map.
        if let Err(error) = session.playable() {
            self.outcome = Some(Outcome::InvalidStart(error));
            return;
        }
        let snapshot = session.compiled().clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        let ctx = ctx.clone();
        match thread::Builder::new()
            .name("reachability".into())
            .spawn(move || {
                let outcome = match analyze_cancellable(&snapshot, || {
                    worker_cancel.load(Ordering::Relaxed)
                }) {
                    Ok(Some(report)) => Some(Outcome::Report(report.into())),
                    Ok(None) => None,
                    Err(error) => Some(Outcome::InvalidStart(error)),
                };
                ctx.request_repaint();
                outcome
            }) {
            Ok(thread) => self.job = Some(Job { cancel, thread }),
            Err(_) => self.outcome = Some(Outcome::WorkerFailed),
        }
    }

    fn close(&mut self) {
        self.invalidate();
        self.visible = false;
    }

    fn ready(&self) -> bool {
        self.job.is_none()
    }

    fn running(&self) -> bool {
        self.job.is_some() && self.source.is_some()
    }

    fn contains_problem(&self, session: &Session, id: NodeId) -> bool {
        self.source == Some(source(session))
            && matches!(&self.outcome, Some(Outcome::Report(rows))
                if rows.unreachable.binary_search(&id).is_ok()
                    || rows.no_way_back.binary_search(&id).is_ok())
    }
}

impl Drop for Reachability {
    fn drop(&mut self) {
        self.invalidate();
    }
}

// Every action uses the same conservative ownership gate as Preview's Show
// blocker button; the report never interrupts a held stroke or claims text.
fn allowed(ctx: &egui::Context, editor: &Editor) -> bool {
    super::super::blocker_input_allowed(ctx, editor)
}

fn claim(ctx: &egui::Context, editor: &mut Editor) {
    editor.canvas.blocked_map_press_pass = Some(ctx.cumulative_pass_nr());
    ctx.request_repaint();
}

pub(super) fn analyze_button(ui: &mut Ui, enabled: bool, serial: u64) -> bool {
    // Keep the Diagnostics header compact, including at fractional UI scales.
    let text = if ui.available_width() >= 148.0 {
        "Analyze reachability"
    } else {
        "Analyze"
    };
    let response = ui
        .push_id(("reachability_analyze", serial), |ui| {
            ui.add_enabled(enabled, Button::new(text).truncate())
        })
        .inner;
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            response.enabled(),
            "Analyze reachability",
        )
    });
    super::clicked(&response.on_hover_text("Analyze reachability from this map's Start"))
}

pub(super) fn serial(editor: &Editor) -> u64 {
    editor.reachability.serial
}

pub(super) fn can_start(ui: &Ui, editor: &Editor) -> bool {
    editor.reachability.ready() && allowed(ui.ctx(), editor)
}

pub(super) fn analyze(ctx: &egui::Context, editor: &mut Editor) {
    if allowed(ctx, editor) && editor.reachability.ready() {
        claim(ctx, editor);
        editor.reachability.start(ctx, &editor.session);
    }
}

fn select(ctx: &egui::Context, editor: &mut Editor, id: NodeId) {
    if !allowed(ctx, editor) || !editor.reachability.contains_problem(&editor.session, id) {
        return;
    }
    let target = Target::Tile(id);
    let Some(bounds) = target.bounds(editor.session.map().dungeon()) else {
        return;
    };
    claim(ctx, editor);
    editor.inventory.get_or_insert_default();
    editor
        .canvas
        .inspection
        .reveal_target(editor.session.map_id(), target);
    editor.canvas.frame_selection(bounds);
}

fn tile_label(session: &Session, id: NodeId) -> String {
    let cell = session.compiled().floors()[&id];
    let elevation = crate::elevation::display_elevation(cell.level);
    format!(
        "Tile Space #{} · ({}, {}) · elev. {elevation}",
        id.0, cell.x, cell.z
    )
}

/// A separate view of Diagnostics; existing problem filters, badges and Links
/// keep their state while this view is open.
pub(super) fn show(ui: &mut Ui, editor: &mut Editor) {
    let permitted = allowed(ui.ctx(), editor);
    let running = editor.reachability.running();
    let mut back = false;
    let mut start = false;
    let mut cancel = false;
    let serial = editor.reachability.serial;
    super::diagnostic_header(ui, |ui| {
        back = ui
            .push_id(("reachability_problems", serial), |ui| {
                super::clicked(&ui.add_enabled(permitted, Button::new("Problems").truncate()))
            })
            .inner;
        if running {
            cancel = ui
                .push_id(("reachability_cancel", serial), |ui| {
                    super::clicked(&ui.add_enabled(permitted, Button::new("Cancel").truncate()))
                })
                .inner;
        } else {
            start = analyze_button(ui, permitted && editor.reachability.ready(), serial);
        }
    });
    if back && allowed(ui.ctx(), editor) {
        claim(ui.ctx(), editor);
        editor.reachability.close();
        return;
    }
    if cancel && allowed(ui.ctx(), editor) {
        claim(ui.ctx(), editor);
        editor.reachability.invalidate();
    }
    if start {
        analyze(ui.ctx(), editor);
    }
    let running = editor.reachability.running();
    let mut selected = None;
    match &editor.reachability.outcome {
        Some(Outcome::Report(rows)) => {
            // Fixed-height virtual rows: large reports do not create thousands
            // of widgets, and every problem carries its exact typed NodeId.
            let summary = [
                "Runtime permissions granted".into(),
                format!(
                    "Reachable: {} of {}",
                    rows.reachable,
                    rows.reachable + rows.unreachable.len()
                ),
                format!("Unreachable: {}", rows.unreachable.len()),
                format!("No way back: {}", rows.no_way_back.len()),
                "Current tile-only verdicts; not future stateful routes".into(),
            ];
            let notes = [format!(
                "Start: {}",
                tile_label(&editor.session, rows.start)
            )];
            let prefix = summary.len();
            let end_problems = prefix + rows.unreachable.len() + rows.no_way_back.len();
            let n = end_problems + notes.len();
            let key = editor.reachability.serial;
            let height = ui.spacing().interact_size.y;
            ScrollArea::vertical()
                .id_salt(("reachability_report", key))
                .auto_shrink(false)
                .min_scrolled_height(0.)
                .show_rows(ui, height, n, |ui, range| {
                    for i in range {
                        if i < prefix || i >= end_problems {
                            let label = if i < prefix {
                                &summary[i]
                            } else {
                                &notes[i - end_problems]
                            };
                            ui.add_sized(
                                [ui.available_width(), height],
                                egui::Label::new(label).truncate(),
                            )
                            .on_hover_text(label);
                        } else {
                            let j = i - prefix;
                            let (kind, id) = if let Some(&id) = rows.unreachable.get(j) {
                                ("Unreachable", id)
                            } else {
                                ("No way back", rows.no_way_back[j - rows.unreachable.len()])
                            };
                            let label = format!("{kind}: {}", tile_label(&editor.session, id));
                            let cell = editor.session.compiled().floors()[&id];
                            let elevation = crate::elevation::display_elevation(cell.level);
                            // At narrow widths keep kind, identity and exact elevation
                            // first; the accessible name and tooltip always carry the
                            // full typed ID and coordinates.
                            let caption = if ui.available_width() < 260. {
                                format!("{kind} · #{} · {elevation}", id.0)
                            } else {
                                label.clone()
                            };
                            let response = ui
                                .push_id((key, id.0), |ui| {
                                    ui.add_enabled(
                                        permitted,
                                        Button::new(caption)
                                            .min_size(egui::vec2(ui.available_width(), height))
                                            .truncate(),
                                    )
                                })
                                .inner;
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    response.enabled(),
                                    &label,
                                )
                            });
                            let response = response.on_hover_text(format!(
                                "{label}\nInspect and frame this exact Tile Space"
                            ));
                            if super::clicked(&response) {
                                selected = Some(id);
                            }
                        }
                    }
                });
        }
        outcome => {
            ScrollArea::vertical()
                .id_salt("reachability_status")
                .show(ui, |ui| {
                    ui.label("Reachability · runtime permissions granted");
                    ui.weak("Current tile-only verdicts; not future stateful routes.");
                    match outcome {
                        Some(Outcome::InvalidStart(FollowError::MissingStart)) => {
                            ui.label("Cannot analyze: missing Start.");
                        }
                        Some(Outcome::InvalidStart(FollowError::Blocked(cause))) => {
                            let reason =
                                crate::diagnoses::obstacle(editor.session.map().dungeon(), *cause);
                            ui.label(format!("Cannot analyze: Start blocked by {reason}."));
                        }
                        Some(Outcome::InvalidStart(error)) => {
                            ui.label(format!("Cannot analyze from Start: {error:?}"));
                        }
                        Some(Outcome::WorkerFailed) => {
                            ui.label("Analysis failed. Analyze again.");
                        }
                        Some(Outcome::Report(_)) => unreachable!(),
                        None if running => {
                            ui.spinner();
                            ui.label("Analyzing reachability…");
                        }
                        None if !editor.reachability.ready() => {
                            ui.label("Cancelling old analysis…");
                        }
                        None => {
                            ui.label("No current report. Analyze again.");
                        }
                    }
                });
        }
    }
    if let Some(id) = selected {
        select(ui.ctx(), editor, id);
    }
}

#[cfg(test)]
mod tests;
