//! Scripted input for `--bench`, driven through the same session and canvas as real input.
use crate::canvas::{Canvas, View};
use bevy_egui::egui::vec2;
use editor_model::{Point, Session, Tool};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

/// Counts requested heap bytes, excluding allocator headers and fragmentation.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        let moved = unsafe { System.realloc(ptr, layout, size) };
        if !moved.is_null() {
            LIVE.fetch_add(size, Ordering::Relaxed);
            LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        }
        moved
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Pan,
    Paint,
    /// Paint walls along grid lines, then clear them.
    Walls,
    Fill,
    /// Copy a 64 by 64 block, move its preview across empty ground, paste it, then undo.
    Paste,
}

pub fn default_view(mode: Mode) -> View {
    let center = match mode {
        Mode::Walls | Mode::Paint => vec2(48.0, 28.0),
        Mode::Pan | Mode::Fill => vec2(64.0, 64.0),
        Mode::Paste => vec2(128.0, 64.0),
    };
    View::new(center, 4.0)
}

const WARMUP_FRAMES: usize = 30;
const PAN_FRAMES: usize = 600;
const STROKES: usize = 40;
const STROKE_FRAMES: usize = 8;
const CELLS_PER_FRAME: i32 = 8;
const HISTORY_STROKES: usize = 50;
/// The copied block's far corner. The dense fixture fills 0..SIZE on both axes.
const BLOCK: i32 = 63;
const PASTE_FRAMES: usize = 12;

pub struct Bench {
    mode: Mode,
    frame: usize,
    last: Option<Instant>,
    /// Frame intervals in ms and whether an edit is still reaching the view.
    frames: Vec<(f64, bool)>,
    commits: Vec<f64>,
    /// When the last commit started; it is in view once the frame after its frame begins.
    pending: Option<(Instant, usize)>,
    undo_frame: Option<usize>,
    rejected: usize,
    /// Cells or sides changed by the last edit.
    stroke_size: usize,
    history_bytes: usize,
    copy_ms: f64,
}

impl Bench {
    /// Call before the app starts, while no other thread allocates. `probe` is a second
    /// session on the same map, used up to measure history.
    pub fn new(mode: Mode, probe: Session) -> Self {
        Self {
            history_bytes: history_bytes(mode, probe),
            mode,
            frame: 0,
            last: None,
            frames: Vec::new(),
            commits: Vec::new(),
            pending: None,
            undo_frame: None,
            rejected: 0,
            stroke_size: 0,
            copy_ms: f64::NAN,
        }
    }

    /// Advance one frame of the script. Returns the report when the script ends.
    pub fn step(&mut self, session: &mut Session, canvas: &mut Canvas) -> Option<String> {
        let now = Instant::now();
        let frame = self.frame;
        self.frame += 1;
        if let Some(last) = self.last.replace(now) {
            if frame > WARMUP_FRAMES {
                let near_commit = self.pending.is_some_and(|(_, at)| frame <= at + 2)
                    || self.undo_frame.is_some_and(|at| frame <= at + 2);
                self.frames.push((ms(now - last), near_commit));
            }
        }
        // With pipelined rendering, a frame is on screen once the second frame after it starts.
        if let Some((started, at)) = self.pending {
            if frame == at + 2 {
                self.commits.push(ms(now - started));
                self.pending = None;
            }
        }
        if frame < WARMUP_FRAMES {
            return None;
        }
        let step = frame - WARMUP_FRAMES;
        match self.mode {
            Mode::Pan => {
                if step == PAN_FRAMES {
                    return Some(self.report());
                }
                let t = step as f32 / PAN_FRAMES as f32 * std::f32::consts::TAU;
                canvas.set_view(View::new(
                    vec2(64.0 + 40.0 * t.cos(), 64.0 + 40.0 * (2.0 * t).sin()),
                    4.0 + 10.0 * (1.0 + (3.0 * t).sin()),
                ));
            }
            Mode::Fill => {
                let (fill, phase) = (step / 12, step % 12);
                if fill == STROKES {
                    return Some(self.report());
                }
                match phase {
                    0 => {
                        session.tool = Tool::Fill;
                        let before = session.map().dungeon().floors().len();
                        self.pending = Some((Instant::now(), frame));
                        if !matches!(session.fill((64.5, 64.5)), Ok(true)) {
                            self.rejected += 1;
                        }
                        self.stroke_size = before.abs_diff(session.map().dungeon().floors().len());
                    }
                    4 => {
                        self.undo_frame = Some(frame);
                        session.undo();
                    }
                    _ => {}
                }
            }
            Mode::Paste => {
                if step == 0 {
                    let started = Instant::now();
                    let block = block();
                    if !canvas.selecting.choose(session, block) || !session.copy(&block) {
                        self.rejected += 1;
                    }
                    self.copy_ms = ms(started.elapsed());
                    canvas.selecting.copied();
                    canvas.selecting.start_pasting();
                }
                let (paste, phase) = (step / PASTE_FRAMES, step % PASTE_FRAMES);
                if paste == STROKES {
                    canvas.scripted_pointer = None;
                    return Some(self.report());
                }
                // The preview follows the pointer for eight frames, one cell a frame.
                let at = (160.5 + phase.min(8) as f32, 32.5 + (paste % 4) as f32);
                canvas.scripted_pointer = Some(at);
                match phase {
                    8 => {
                        let before = session.map().dungeon().floors().len();
                        self.pending = Some((Instant::now(), frame));
                        if crate::selection::place(session, &mut canvas.selecting, at).is_some() {
                            self.rejected += 1;
                        }
                        self.stroke_size = before.abs_diff(session.map().dungeon().floors().len());
                    }
                    10 => {
                        self.undo_frame = Some(frame);
                        session.undo();
                    }
                    _ => {}
                }
            }
            Mode::Paint | Mode::Walls => {
                let cycle = STROKE_FRAMES + 3;
                let (stroke, phase) = (step / cycle, step % cycle);
                if stroke == STROKES {
                    return Some(self.report());
                }
                let (tool, at) = script(self.mode, stroke, phase);
                session.tool = tool;
                match phase {
                    0 => session.begin_stroke(at),
                    p if p < STROKE_FRAMES => session.extend_stroke(at),
                    p if p == STROKE_FRAMES => {
                        self.stroke_size = session
                            .stroke()
                            .map_or(0, |s| s.cells().len() + s.edges().len());
                        self.pending = Some((Instant::now(), frame));
                        match session.finish_stroke() {
                            Ok(true) => {}
                            _ => self.rejected += 1,
                        }
                    }
                    _ => {}
                }
            }
        }
        None
    }

    fn report(&self) -> String {
        let all: Vec<f64> = self.frames.iter().map(|&(t, _)| t).collect();
        let mut lines = Vec::new();
        match self.mode {
            Mode::Pan => lines.push(format!(
                "bench pan: {} frames, frame time p50 {:.2} ms, p95 {:.2} ms, max {:.2} ms",
                all.len(),
                percentile(&all, 50.0),
                percentile(&all, 95.0),
                percentile(&all, 100.0),
            )),
            Mode::Paint | Mode::Walls | Mode::Fill | Mode::Paste => {
                let drag: Vec<f64> = self
                    .frames
                    .iter()
                    .filter(|&&(_, near)| !near)
                    .map(|&(t, _)| t)
                    .collect();
                lines.push(format!(
                    "bench {}: {} edits ({} rejected or incomplete), {} {} each",
                    match self.mode {
                        Mode::Walls => "walls",
                        Mode::Fill => "fill",
                        Mode::Paste => "paste",
                        _ => "paint",
                    },
                    self.commits.len(),
                    self.rejected,
                    self.stroke_size,
                    if matches!(self.mode, Mode::Walls) {
                        "sides"
                    } else {
                        "cells"
                    },
                ));
                lines.push(format!(
                    "  frame time {}: {} frames, p50 {:.2} ms, p95 {:.2} ms, max {:.2} ms",
                    if matches!(self.mode, Mode::Fill) {
                        "between edits"
                    } else if matches!(self.mode, Mode::Paste) {
                        "while the preview moves"
                    } else {
                        "while dragging"
                    },
                    drag.len(),
                    percentile(&drag, 50.0),
                    percentile(&drag, 95.0),
                    percentile(&drag, 100.0),
                ));
                lines.push(format!(
                    "  frame time, all frames: {} frames, p50 {:.2} ms, p95 {:.2} ms, max {:.2} ms",
                    all.len(),
                    percentile(&all, 50.0),
                    percentile(&all, 95.0),
                    percentile(&all, 100.0),
                ));
                lines.push(format!(
                    "  commit-to-view: p50 {:.2} ms, p95 {:.2} ms, max {:.2} ms",
                    percentile(&self.commits, 50.0),
                    percentile(&self.commits, 95.0),
                    percentile(&self.commits, 100.0),
                ));
            }
        }
        if matches!(self.mode, Mode::Paste) {
            lines.push(format!("  copy of the block: {:.2} ms", self.copy_ms));
            lines.push(format!(
                "history after {HISTORY_STROKES} pastes: {:.1} MiB heap growth (undo log and edited map)",
                self.history_bytes as f64 / (1024.0 * 1024.0),
            ));
            return lines.join("\n");
        }
        lines.push(format!(
            "history after {HISTORY_STROKES} {} strokes: {:.1} MiB heap growth (undo log and edited map)",
            if matches!(self.mode, Mode::Walls) {
                "walls"
            } else {
                "paint"
            },
            self.history_bytes as f64 / (1024.0 * 1024.0),
        ));
        lines.join("\n")
    }
}

fn ms(duration: std::time::Duration) -> f64 {
    duration.as_secs_f64() * 1000.0
}

fn percentile(samples: &[f64], p: f64) -> f64 {
    if samples.is_empty() {
        return f64::NAN;
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = ((p / 100.0) * (sorted.len() - 1) as f64).round() as usize;
    sorted[rank]
}

/// The block the paste bench copies, at the active elevation.
fn block() -> editor_model::Selection {
    editor_model::Selection {
        area: editor_model::CellRect::spanning((0, 0), (BLOCK, BLOCK)),
        levels: editor_model::Levels::Active,
        filter: editor_model::Filter::default(),
    }
}

/// Each stroke is followed by one that undoes its effect on the same cells or lines.
fn script(mode: Mode, stroke: usize, phase: usize) -> (Tool, Point) {
    let row = 8 + (stroke / 2) as i32 * 2;
    let x = 16 + phase as i32 * CELLS_PER_FRAME;
    let (tools, at) = match mode {
        Mode::Walls => ([Tool::Wall, Tool::Clear], (x as f32, row as f32 + 0.1)),
        _ => (
            [Tool::Erase, Tool::Floor],
            (x as f32 + 0.5, row as f32 + 0.5),
        ),
    };
    (tools[stroke % 2], at)
}

/// The heap a session gains over the bench's strokes. They leave the map as it was, so the
/// gain is the undo log plus the map buckets the last strokes copied.
fn history_bytes(mode: Mode, mut probe: Session) -> usize {
    let before = LIVE.load(Ordering::Relaxed);
    if matches!(mode, Mode::Paste) {
        // Fifty pastes that stay on the map, each beside the last, east of the fixture.
        probe.copy(&block());
        for paste in 0..HISTORY_STROKES as i64 {
            let origin = (140 + (paste % 5) * 70, (paste / 5) * 70);
            let _ = probe.paste(origin);
        }
        return LIVE.load(Ordering::Relaxed).saturating_sub(before);
    }
    for stroke in 0..HISTORY_STROKES {
        for phase in 0..=STROKE_FRAMES {
            let (tool, at) = script(mode, stroke, phase);
            probe.tool = tool;
            match phase {
                0 => probe.begin_stroke(at),
                p if p < STROKE_FRAMES => probe.extend_stroke(at),
                _ => {
                    let _ = probe.finish_stroke();
                }
            }
        }
    }
    LIVE.load(Ordering::Relaxed).saturating_sub(before)
}

#[test]
fn benchmark_strokes_stay_visible_at_the_smallest_supported_size() {
    let half_viewport = vec2(200.0, 150.0);
    for mode in [Mode::Paint, Mode::Walls] {
        let view = default_view(mode);
        for stroke in 0..STROKES {
            for phase in 0..=STROKE_FRAMES {
                let (_, (x, z)) = script(mode, stroke, phase);
                let offset = (vec2(x, z) - view.center).abs() * view.zoom;
                assert!(offset.x < half_viewport.x && offset.y < half_viewport.y);
            }
        }
    }
}
