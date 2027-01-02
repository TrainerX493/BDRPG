#[cfg(test)]
mod authored_fixture;
mod bench;
mod canvas;
mod capture;
mod compare;
mod diagnoses;
mod dialogs;
mod elevation;
mod focus_keys;
mod folder_picker;
mod input;
mod inspect;
mod numeric_draft;
mod palette;
mod preview;
mod remote;
mod selection;
mod settings;
mod shortcuts;
mod workspace;

use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy::input::mouse::MouseButton;
use bevy::prelude::*;
use bevy::window::{
    PresentMode, PrimaryWindow, RawHandleWrapper, RequestRedraw, WindowCloseRequested, WindowEvent,
    WindowResized, WindowResolution,
};
use bevy::winit::WinitSettings;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPostUpdateSet, EguiPrimaryContextPass};
use canvas::{Canvas, View};
use dialogs::{After, Dialog};
use editor_model::Session;
use shortcuts::Keymap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const USAGE: &str = "Usage: bdrpg-editor PROJECT_DIR [--map ID] [--elevation N] \
                     [--view X,Z,ZOOM] [--size WIDTHxHEIGHT] [--scale FACTOR] \
                     [--grid on|off] [--color-elevations on|off] \
                     [--compare ID [--compare-offset X,Z,HEIGHT] [--compare-opacity PERCENT] \
                     [--compare-band follow|N] [--compare-outline on|off]] \
                     [--capture OUT.png | --tour SCRIPT.json NEW_DIR | --bench pan|paint|walls|fill|paste] \
                     [--theme dark|light] [--select X0,Z0,X1,Z1 [--paste X,Z,TURNS,MIRROR]]";

struct Args {
    project: PathBuf,
    map: Option<MapId>,
    elevation: Option<Elevation>,
    view: Option<View>,
    size: (u32, u32),
    scale: Option<f32>,
    bench: Option<bench::Mode>,
    capture: Option<PathBuf>,
    tour: Option<(PathBuf, PathBuf)>,
    theme: Option<egui::Theme>,
    grid: bool,
    color_elevations: bool,
    /// For a capture: the cells selected on the shown map at the shown elevation.
    select: Option<[i32; 4]>,
    /// For a capture: copy the selection, turn it, mirror it when 1, and preview it at X,Z.
    paste: Option<((f32, f32), u8, bool)>,
    /// The reference map and its display settings; `reference` is the `--compare` map.
    compare: Option<compare::Settings>,
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args {
        project: PathBuf::new(),
        map: None,
        elevation: None,
        view: None,
        size: (1280, 720),
        scale: None,
        bench: None,
        capture: None,
        tour: None,
        theme: None,
        grid: true,
        color_elevations: false,
        select: None,
        paste: None,
        compare: None,
    };
    let mut project = None;
    // Comparison options may come in any order, so the reference is checked at the end.
    let mut comparing = compare::Settings::new(MapId(0));
    let mut reference = None;
    let mut tuned = false;
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        let bad = |name: &str| format!("invalid {name} value");
        match arg.as_str() {
            "--map" => parsed.map = Some(MapId(value("--map")?.parse().map_err(|_| bad("--map"))?)),
            "--elevation" => {
                parsed.elevation = Some(
                    value("--elevation")?
                        .parse()
                        .map_err(|_| bad("--elevation"))?,
                )
            }
            "--view" => {
                let numbers: Vec<f32> = value("--view")?
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<_, _>>()
                    .map_err(|_| bad("--view"))?;
                let [x, z, zoom] = numbers[..] else {
                    return Err(bad("--view"));
                };
                if !numbers.iter().all(|n| n.is_finite()) || zoom <= 0. {
                    return Err(bad("--view"));
                }
                parsed.view = Some(View::new(egui::vec2(x, z), zoom));
            }
            "--size" => {
                let size = value("--size")?;
                let (w, h) = size.split_once('x').ok_or(bad("--size"))?;
                parsed.size = (
                    w.parse().map_err(|_| bad("--size"))?,
                    h.parse().map_err(|_| bad("--size"))?,
                );
            }
            "--scale" => {
                let scale: f32 = value("--scale")?.parse().map_err(|_| bad("--scale"))?;
                if !(0.5..=4.0).contains(&scale) {
                    return Err(bad("--scale"));
                }
                parsed.scale = Some(scale);
            }
            "--capture" => parsed.capture = Some(value("--capture")?.into()),
            "--tour" => {
                parsed.tour = Some((value("--tour")?.into(), value("--tour")?.into()));
            }
            "--theme" => {
                parsed.theme = Some(match value("--theme")?.as_str() {
                    "dark" => egui::Theme::Dark,
                    "light" => egui::Theme::Light,
                    _ => return Err(bad("--theme")),
                });
            }
            "--grid" | "--color-elevations" => {
                let enabled = match value(&arg)?.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(bad(&arg)),
                };
                match arg.as_str() {
                    "--grid" => parsed.grid = enabled,
                    _ => parsed.color_elevations = enabled,
                }
            }
            "--compare" => {
                reference = Some(MapId(
                    value("--compare")?.parse().map_err(|_| bad("--compare"))?,
                ))
            }
            "--compare-offset" => {
                tuned = true;
                comparing.offset =
                    compare::parse_offset(&value(&arg)?).ok_or(bad("--compare-offset"))?;
            }
            "--compare-opacity" => {
                tuned = true;
                comparing.opacity = value(&arg)?
                    .parse()
                    .ok()
                    .filter(|&p| p <= 100)
                    .ok_or(bad("--compare-opacity"))?;
            }
            "--compare-band" => {
                tuned = true;
                comparing.band = match value(&arg)?.as_str() {
                    "follow" => compare::Band::Follow,
                    n => compare::Band::Fixed(
                        n.parse()
                            .ok()
                            .filter(|n| elevation::editable_bands().contains(n))
                            .ok_or(bad("--compare-band"))?,
                    ),
                };
            }
            "--compare-outline" => {
                tuned = true;
                comparing.outline_only = match value(&arg)?.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(bad(&arg)),
                };
            }
            "--select" => {
                let numbers: Vec<i32> = value("--select")?
                    .split(',')
                    .map(str::parse)
                    .collect::<Result<_, _>>()
                    .map_err(|_| bad("--select"))?;
                let [x0, z0, x1, z1] = numbers[..] else {
                    return Err(bad("--select"));
                };
                parsed.select = Some([x0, z0, x1, z1]);
            }
            "--paste" => {
                let text = value("--paste")?;
                let parts: Vec<&str> = text.split(',').collect();
                let [x, z, turns, mirror] = parts[..] else {
                    return Err(bad("--paste"));
                };
                let point: (f32, f32) = (
                    x.parse().map_err(|_| bad("--paste"))?,
                    z.parse().map_err(|_| bad("--paste"))?,
                );
                if !point.0.is_finite() || !point.1.is_finite() {
                    return Err(bad("--paste"));
                }
                let turns: u8 = turns.parse().map_err(|_| bad("--paste"))?;
                let mirror = match mirror {
                    "0" => false,
                    "1" => true,
                    _ => return Err(bad("--paste")),
                };
                if turns > 3 {
                    return Err(bad("--paste"));
                }
                parsed.paste = Some((point, turns, mirror));
            }
            "--bench" => {
                parsed.bench = Some(match value("--bench")?.as_str() {
                    "pan" => bench::Mode::Pan,
                    "paint" => bench::Mode::Paint,
                    "walls" => bench::Mode::Walls,
                    "fill" => bench::Mode::Fill,
                    "paste" => bench::Mode::Paste,
                    _ => return Err(bad("--bench")),
                })
            }
            _ if arg.starts_with("--") || project.is_some() => {
                return Err(format!("unexpected argument {arg}"))
            }
            _ => project = Some(PathBuf::from(arg)),
        }
    }
    parsed.project = project.ok_or("expected a project directory")?;
    match reference {
        Some(reference) => {
            comparing.reference = reference;
            parsed.compare = Some(comparing);
        }
        None if tuned => return Err("the --compare-* options need --compare ID".into()),
        None => {}
    }
    if parsed.size.0 == 0 || parsed.size.1 == 0 {
        return Err("window dimensions must be positive".into());
    }
    if parsed.capture.is_some() || parsed.tour.is_some() {
        if parsed.bench.is_some() || (parsed.capture.is_some() && parsed.tour.is_some()) {
            return Err("choose only one of --capture, --tour or --bench".into());
        }
        let scale = *parsed.scale.get_or_insert(1.);
        capture::check_size(parsed.size, scale)?;
        if parsed.tour.is_some() && parsed.size.0 * parsed.size.1 > 2_097_152 {
            return Err("tour window exceeds 2 megapixels".into());
        }
    } else if parsed.theme.is_some() {
        return Err("--theme requires --capture or --tour".into());
    }
    if (parsed.select.is_some() || parsed.paste.is_some()) && parsed.capture.is_none() {
        return Err("--select and --paste require --capture".into());
    }
    if parsed.paste.is_some() && parsed.select.is_none() {
        return Err("--paste requires --select".into());
    }
    Ok(parsed)
}

#[derive(Resource)]
struct Editor {
    session: Session,
    canvas: Canvas,
    tabs: workspace::MapTabs,
    message: Option<String>,
    was_focused: bool,
    bench: Option<bench::Bench>,
    tour: Option<preview::Tour>,
    play: preview::Playback,
    reachability: workspace::Reachability,
    /// Show a new prompt with [`Editor::ask`], so it gets its own number. Assign this
    /// directly only to keep back the prompt being drawn.
    dialog: Option<Dialog>,
    /// Counts the prompts shown, so each new one gets its own widget IDs.
    prompt: u64,
    /// The prompt current in the last frame's dialog pass, the one a press can have
    /// aimed at. Set even for a prompt that draws nothing, such as the folder picker.
    prompt_drawn: Option<u64>,
    /// The primary press that is still held.
    prompt_press: Option<dialogs::Press>,
    keymap: Keymap,
    /// Keeps Map List accessibility widget identities disjoint across opened documents.
    /// A successful Session replacement may reuse numeric MapIds, but never this generation.
    map_list_document_generation: u64,
    /// Highlighted in Map List, independently of the open map or its inspected object.
    selected: MapId,
    inventory: Option<workspace::Inventory>,
    renaming: Option<Rename>,
    number_fields: Vec<egui::Id>,
    /// Keeps the Map View options bar at its tallest brush's height.
    options_bar: workspace::OptionsBar,
    opening_keys: Option<shortcuts::OpeningKeys>,
    mixed_numeric_origin: Option<numeric_draft::MixedOriginStamp>,
    pressed_keys: Option<(egui::Id, Vec<egui::Event>)>,
    lost_press: Option<f64>,
    left_open: bool,
    right_open: bool,
    close_pending: bool,
    quit: bool,
}

struct Rename {
    id: MapId,
    text: String,
    started: bool,
}

impl Editor {
    /// The object selected in Outliner, which Play here and Teleport use.
    fn inspected(&self) -> Option<inspect::Target> {
        self.inventory
            .as_ref()
            .and_then(|_| self.canvas.inspection.current(&self.session))
    }

    fn new(
        session: Session,
        keymap: Keymap,
        view: Option<View>,
        bench: Option<bench::Bench>,
    ) -> Self {
        let mut keymap = keymap;
        let message = keymap.notice.take();
        Self {
            map_list_document_generation: 0,
            selected: session.map_id(),
            tabs: workspace::MapTabs::new(session.map_id()),
            inventory: None,
            keymap,
            session,
            canvas: Canvas::new(view),
            message,
            was_focused: true,
            bench,
            tour: None,
            play: preview::Playback::default(),
            reachability: workspace::Reachability::default(),
            dialog: None,
            prompt: 0,
            prompt_drawn: None,
            prompt_press: None,
            renaming: None,
            number_fields: Vec::new(),
            options_bar: workspace::OptionsBar::default(),
            opening_keys: None,
            mixed_numeric_origin: None,
            pressed_keys: None,
            lost_press: None,
            left_open: true,
            right_open: true,
            close_pending: false,
            quit: false,
        }
    }

    fn replace_session(&mut self, session: Session) {
        self.map_list_document_generation = self
            .map_list_document_generation
            .checked_add(1)
            .expect("Map List document generation exhausted");
        self.mixed_numeric_origin = None;
        self.selected = session.map_id();
        self.tabs = workspace::MapTabs::new(session.map_id());
        self.inventory = None;
        self.play.reset_for_project();
        self.reachability.reset_project();
        self.session = session;
        self.canvas = Canvas::new(None);
        self.renaming = None;
        self.dialog = None;
    }

    /// Show a new prompt in place of any other. A press held from an earlier prompt never
    /// confirms it.
    fn ask(&mut self, dialog: Dialog) {
        self.prompt += 1;
        self.dialog = Some(dialog);
    }
}

fn main() -> ExitCode {
    let args = match parse_args(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(err) => {
            eprintln!("{err}\n{USAGE}");
            return ExitCode::FAILURE;
        }
    };
    let mut session = match Session::open(&args.project, args.map) {
        Ok(session) => session,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::FAILURE;
        }
    };
    if let Some(level) = args.elevation {
        session.elevation = level;
    }
    let bench = match args.bench {
        Some(mode) => match Session::open(&args.project, args.map) {
            Ok(mut probe) => {
                probe.elevation = session.elevation;
                Some(bench::Bench::new(mode, probe))
            }
            Err(err) => {
                eprintln!("{err}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    let capturing = args.capture.is_some() || args.tour.is_some();
    let keymap = if capturing {
        Keymap::for_capture()
    } else {
        Keymap::load(session.directory())
    };
    let benching = bench.is_some();
    let mut resolution = WindowResolution::new(args.size.0, args.size.1);
    if let Some(scale) = args.scale {
        resolution = resolution.with_scale_factor_override(scale);
    }
    let mut editor = Editor::new(
        session,
        keymap,
        args.view.or_else(|| args.bench.map(bench::default_view)),
        bench,
    );
    let look_notice = if capturing || benching {
        None
    } else {
        editor
            .play
            .load_look_preferences(editor.session.directory())
    };
    if let Some(message) = look_notice {
        eprintln!("{message}");
        editor.message.get_or_insert(message);
    }
    editor.canvas.show_grid = args.grid;
    editor.canvas.color_elevations = args.color_elevations;
    if let Some(settings) = args.compare {
        if let Err(error) = editor.canvas.comparisons.start(&editor.session, settings) {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    }
    let capture = match capture::prepare(&args, &mut editor) {
        Ok(capture) => capture,
        Err(error) => {
            eprintln!("Capture: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut app = App::new();
    app
        // Before the plugins: remote control caps these waits when it is added.
        .insert_resource(if benching || capturing {
            WinitSettings::continuous()
        } else {
            WinitSettings::desktop_app()
        })
        .add_plugins((
            DefaultPlugins
                .set(bevy::render::RenderPlugin {
                    synchronous_pipeline_compilation: capturing,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "BDRPG Editor".into(),
                        resolution,
                        resizable: !capturing,
                        // The bench measures frame cost, which vsync would hide.
                        present_mode: if benching {
                            PresentMode::AutoNoVsync
                        } else {
                            PresentMode::AutoVsync
                        },
                        ..default()
                    }),
                    close_when_requested: false,
                    ..default()
                })
                // After the log, which it writes to, and before the renderer, so Bevy opens no
                // second, render-world port.
                .add_before::<bevy::render::RenderPlugin>(remote::plugin),
            EguiPlugin::default(),
        ))
        .insert_resource(ClearColor(canvas::BACKGROUND_BEVY))
        .insert_resource(editor)
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(EguiPrimaryContextPass, ui);
    redraw_until_pipelines_are_ready(&mut app);
    draw_new_pictures_at_once(&mut app);
    if let Some(job) = capture {
        capture::install(&mut app, job);
    } else {
        app.add_plugins((input::plugin, focus_keys::plugin))
            .add_systems(Update, (redraw_after_resize, guard_close));
    }
    if app.run().is_success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// A reactive app draws one frame per event, but egui lays out a new window size a frame late.
fn redraw_after_resize(
    mut resized: MessageReader<WindowResized>,
    mut pending: Local<u8>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    if resized.read().count() > 0 {
        *pending = 2;
    }
    if *pending > 0 {
        *pending -= 1;
        redraw.write(RequestRedraw);
    }
}

/// Whether any render pipeline is still being compiled. The render world sets it after each
/// frame; the main world reads it. It starts true, so the first frames redraw before the render
/// world has reported.
#[derive(Resource, Clone)]
struct PipelinesPending(Arc<AtomicBool>);

/// Keeps drawing while render pipelines compile in the background (#248).
///
/// The editor waits for input between frames. Bevy otherwise wakes it every 5 seconds while
/// focused and every 60 seconds while unfocused.
/// A frame drawn before a pipeline is ready can be all black. If the startup frames end before the
/// last pipeline is ready, that black frame stayed on screen until the next wake-up: several
/// seconds on slow shader compilers.
///
/// The flag is read after each main-world frame, so a pipeline first queued during the last
/// requested frame would still wait for input or the wake-up. Today every pipeline is queued in
/// the first frames, which the initial `true` covers.
fn redraw_until_pipelines_are_ready(app: &mut App) {
    let pending = PipelinesPending(Arc::new(AtomicBool::new(true)));
    app.insert_resource(pending.clone())
        .add_systems(Last, redraw_while_compiling);
    app.sub_app_mut(bevy::render::RenderApp)
        .insert_resource(pending)
        .add_systems(
            bevy::render::Render,
            note_pending_pipelines.in_set(bevy::render::RenderSystems::Cleanup),
        );
}

fn note_pending_pipelines(
    cache: Res<bevy::render::render_resource::PipelineCache>,
    pending: Res<PipelinesPending>,
) {
    // A pipeline that failed to compile leaves this set, but one whose shader or import hasn't
    // loaded stays in it and is retried every frame. Such a pipeline would keep the editor
    // redrawing; none does today, and idle CPU is part of #248's evidence.
    let waiting = cache.waiting_pipelines().next().is_some();
    pending.0.store(waiting, Ordering::Relaxed);
}

fn redraw_while_compiling(
    pending: Res<PipelinesPending>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    if pending.0.load(Ordering::Relaxed) {
        redraw.write(RequestRedraw);
    }
}

/// Hands a changed egui picture to the renderer in the frame that draws it (#408).
///
/// Each time a whole picture changes, such as Preview's while the camera moves, bevy_egui makes a
/// new image and draws that one. The renderer only learns of a new image from Bevy's asset events,
/// and bevy_egui leaves open whether they go out before or after it makes the image. When they went
/// out before, the picture was blank in every frame that changed it. Which came first depended on
/// the Bevy plugins in the build. Bevy's ambiguity check doesn't report the pair.
fn draw_new_pictures_at_once(app: &mut App) {
    app.configure_sets(
        PostUpdate,
        EguiPostUpdateSet::PostProcessOutput.before(bevy::asset::AssetEventSystems),
    );
}

fn guard_close(
    mut requests: MessageReader<WindowCloseRequested>,
    mut editor: ResMut<Editor>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    if requests.read().count() == 0 && !editor.close_pending {
        return;
    }
    // A second close must not override Cancel or Stay.
    editor.close_pending = match &mut editor.dialog {
        Some(Dialog::Unsaved(After::Quit) | Dialog::Warning { then: Some(_), .. }) => false,
        Some(Dialog::Warning {
            saved: true, then, ..
        }) => {
            *then = Some(After::Quit);
            editor.prompt += 1;
            redraw.write(RequestRedraw);
            false
        }
        Some(_) => true,
        None => {
            // The name field reads this frame's keys after this system, so ask in the next one.
            let wait = !editor.close_pending && editor.renaming.is_some();
            if !wait {
                dialogs::request(&mut editor, After::Quit);
            }
            redraw.write(RequestRedraw);
            wait
        }
    };
}

#[allow(clippy::too_many_arguments)] // Includes the optional input-integrity state.
fn ui(
    mut contexts: EguiContexts,
    mut editor: ResMut<Editor>,
    window: Single<(Entity, &Window, Option<&RawHandleWrapper>), With<PrimaryWindow>>,
    keys: Option<Res<input::HeldKeys>>,
    input_frame: Option<Res<input::FrameStart>>,
    mouse: Option<Res<ButtonInput<MouseButton>>>,
    mut window_events: MessageReader<WindowEvent>,
    mut exit: MessageWriter<AppExit>,
) -> Result {
    if editor.quit {
        exit.write(AppExit::Success);
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?.clone();
    let editor = &mut *editor;
    let (window_id, window, parent) = *window;

    // A captured pointer can report an outside position without a CursorLeft event.
    for event in window_events.read() {
        let outside = match event {
            WindowEvent::CursorLeft(left) => left.window == window_id,
            WindowEvent::CursorMoved(moved) => {
                moved.window == window_id
                    && (!(0.0..window.width()).contains(&moved.position.x)
                        || !(0.0..window.height()).contains(&moved.position.y))
            }
            _ => false,
        };
        if outside {
            editor.play.release_look();
        }
    }

    if let Some(bench) = &mut editor.bench {
        if let Some(report) = bench.step(&mut editor.session, &mut editor.canvas) {
            println!("{report}");
            exit.write(AppExit::Success);
        }
        ctx.request_repaint();
    }
    let adapter_interrupted = input_frame.is_some_and(|frame| frame.interrupted());
    editor.was_focused = window.focused && !adapter_interrupted;
    if adapter_interrupted {
        // The adapter already kept only safe releases/hover. Stale deferred
        // keys or a remembered dialog press cannot own this failed pass.
        editor.opening_keys = None;
        editor.pressed_keys = None;
        editor.prompt_press = None;
        // Popup areas stay enabled when the root is disabled and can act on a retained release.
        egui::Popup::close_all(&ctx);
    }

    // A window can lose and regain focus before Bevy draws the next frame.
    let interrupted = adapter_interrupted
        || !window.focused
        || ctx.input(|i| i.events.contains(&egui::Event::WindowFocused(false)));
    // Let Undo cancel the active gesture instead of undoing an earlier edit.
    shortcuts::route_native(&ctx, editor, keys.as_deref());
    if editor.quit {
        exit.write(AppExit::Success);
        return Ok(());
    }
    settle(&ctx, editor, interrupted);
    dialogs::poll_folder(&ctx, editor);

    let mut root = egui::Ui::new(
        ctx.clone(),
        "root".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    if adapter_interrupted
        || matches!(
            editor.dialog,
            Some(Dialog::ChooseFolder(_) | Dialog::Picking { .. })
        )
    {
        root.disable();
    }
    editor.play.set_native_mouse_held(
        mouse
            .as_deref()
            .map(|buttons| buttons.get_pressed().next().is_some()),
    );
    workspace::show(&mut root, editor);
    editor.play.set_native_mouse_held(None);
    dialogs::show(&ctx, editor, parent, adapter_interrupted);
    numeric_draft::remember_mixed_origin(&ctx, editor);
    if editor.quit {
        exit.write(AppExit::Success);
    }
    Ok(())
}

/// After shortcuts run, focus loss or an open dialog ends every gesture in progress.
fn settle(ctx: &egui::Context, editor: &mut Editor, interrupted: bool) {
    if interrupted && editor.bench.is_none() {
        editor.session.cancel_stroke();
        editor.canvas.blocked_map_press_pass = Some(ctx.cumulative_pass_nr());
    }
    if interrupted {
        editor.play.release_inputs();
    }
    if interrupted || editor.dialog.is_some() {
        editor.canvas.close_palette();
        editor.canvas.interrupt_primary();
    }
}

#[cfg(test)]
mod redraw_tests {
    use super::*;

    fn redraws(app: &mut App) -> usize {
        app.update();
        app.world_mut()
            .resource_mut::<Messages<RequestRedraw>>()
            .drain()
            .count()
    }

    #[test]
    fn the_editor_redraws_only_while_pipelines_compile() {
        let pending = PipelinesPending(Arc::new(AtomicBool::new(true)));
        let mut app = App::new();
        app.add_message::<RequestRedraw>()
            .insert_resource(pending.clone())
            .add_systems(Update, redraw_while_compiling);
        assert_eq!(redraws(&mut app), 1, "before the render world reports");
        assert_eq!(redraws(&mut app), 1, "every frame while compiling");
        pending.0.store(false, Ordering::Relaxed);
        assert_eq!(redraws(&mut app), 0, "the editor waits for input again");
        pending.0.store(true, Ordering::Relaxed);
        assert_eq!(redraws(&mut app), 1, "a pipeline needed later redraws too");
    }
}

#[cfg(test)]
mod picture_tests {
    use super::*;

    #[test]
    fn the_renderer_hears_of_a_changed_picture_in_the_frame_that_draws_it() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::input::InputPlugin,
            WindowPlugin {
                primary_window: None,
                exit_condition: bevy::window::ExitCondition::DontExit,
                ..default()
            },
        ))
        .init_asset::<Shader>()
        .init_asset::<Image>()
        .add_plugins(EguiPlugin::default());
        draw_new_pictures_at_once(&mut app);
        app.add_systems(
            EguiPrimaryContextPass,
            |mut contexts: EguiContexts, mut picture: Local<Option<egui::TextureHandle>>| {
                let ctx = contexts.ctx_mut().unwrap();
                let image = || egui::ColorImage::filled([2, 2], egui::Color32::RED);
                picture
                    .get_or_insert_with(|| ctx.load_texture("picture", image(), default()))
                    .set(image(), default());
            },
        );
        app.world_mut().spawn(Camera2d);
        for frame in 1..=3 {
            app.update();
            let textures = app.world().resource::<bevy_egui::EguiManagedTextures>();
            let drawn = textures
                .values()
                .find(|texture| texture.color_image.size == [2, 2])
                .map(|texture| texture.handle.id())
                .expect("the picture is drawn");
            let events = app.world().resource::<Messages<AssetEvent<Image>>>();
            assert!(
                events
                    .iter_current_update_messages()
                    .any(|event| matches!(event, AssetEvent::Added { id } if *id == drawn)),
                "frame {frame} draws an image that the renderer hasn't heard of"
            );
        }
    }
}

#[cfg(test)]
mod close_tests {
    use super::*;

    pub(crate) fn app(editor: Editor) -> App {
        let mut app = App::new();
        app.insert_resource(editor)
            .add_message::<WindowCloseRequested>()
            .add_message::<RequestRedraw>()
            .add_systems(Update, guard_close);
        app
    }

    pub(crate) fn close(app: &mut App) {
        app.world_mut().write_message(WindowCloseRequested {
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }

    #[test]
    fn close_waits_for_the_path_then_asks_once_about_map_edits() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = shortcuts::tests::editor(root.path());
        editor.session.add_map("Crypt").unwrap();
        editor.ask(Dialog::Path {
            purpose: dialogs::Purpose::SaveAs,
            text: "unfinished".into(),
            error: None,
            focus: false,
        });
        let mut app = app(editor);
        close(&mut app);
        close(&mut app);
        assert!(
            matches!(&app.world().resource::<Editor>().dialog, Some(Dialog::Path { text, .. }) if text == "unfinished")
        );
        app.world_mut().resource_mut::<Editor>().dialog = None;
        app.update();
        assert!(matches!(
            app.world().resource::<Editor>().dialog,
            Some(Dialog::Unsaved(After::Quit))
        ));
        close(&mut app);
        app.world_mut().resource_mut::<Editor>().dialog = None;
        app.update();
        let editor = app.world().resource::<Editor>();
        assert!(editor.dialog.is_none() && !editor.quit && editor.session.unsaved());
    }

    #[test]
    fn close_waits_for_shortcuts_even_on_a_clean_project() {
        let root = tempfile::tempdir().unwrap();
        let mut editor = shortcuts::tests::editor(root.path());
        editor.ask(Dialog::Shortcuts(editor.keymap.edit()));
        let mut app = app(editor);
        close(&mut app);
        let editor = app.world().resource::<Editor>();
        assert!(!editor.quit && matches!(editor.dialog, Some(Dialog::Shortcuts(_))));
        app.world_mut().resource_mut::<Editor>().dialog = None;
        app.update();
        assert!(app.world().resource::<Editor>().quit);
    }
}
