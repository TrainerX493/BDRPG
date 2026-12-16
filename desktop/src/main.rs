mod bench;
mod canvas;
mod capture;
mod compare;
mod diagnoses;
mod dialogs;
mod elevation;
mod folder_picker;
mod input;
mod inspect;
mod palette;
mod preview;
mod remote;
mod shortcuts;
mod workspace;

use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy::prelude::*;
use bevy::window::{
    PresentMode, PrimaryWindow, RawHandleWrapper, RequestRedraw, WindowCloseRequested, WindowEvent,
    WindowResized, WindowResolution,
};
use bevy::winit::WinitSettings;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use canvas::{Canvas, View};
use dialogs::{After, Dialog};
use editor_model::Session;
use shortcuts::Keymap;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: bdrpg-editor PROJECT_DIR [--map ID] [--elevation N] \
                     [--view X,Z,ZOOM] [--size WIDTHxHEIGHT] [--scale FACTOR] \
                     [--grid on|off] [--generated-walls on|off] [--color-elevations on|off] \
                     [--compare ID [--compare-offset X,Z,HEIGHT] [--compare-opacity PERCENT] \
                     [--compare-band follow|N] [--compare-outline on|off]] \
                     [--capture OUT.png | --tour SCRIPT.json NEW_DIR | --bench pan|paint|walls|fill] \
                     [--theme dark|light]";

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
    generated_walls: bool,
    color_elevations: bool,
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
        generated_walls: true,
        color_elevations: false,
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
            "--grid" | "--generated-walls" | "--color-elevations" => {
                let enabled = match value(&arg)?.as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(bad(&arg)),
                };
                match arg.as_str() {
                    "--grid" => parsed.grid = enabled,
                    "--generated-walls" => parsed.generated_walls = enabled,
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
                            .filter(|n| editor_model::EDITABLE_ELEVATIONS.contains(n))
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
            "--bench" => {
                parsed.bench = Some(match value("--bench")?.as_str() {
                    "pan" => bench::Mode::Pan,
                    "paint" => bench::Mode::Paint,
                    "walls" => bench::Mode::Walls,
                    "fill" => bench::Mode::Fill,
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
    dialog: Option<Dialog>,
    keymap: Keymap,
    /// Highlighted in Map List, independently of the open map or its inspected object.
    selected: MapId,
    inventory: Option<workspace::Inventory>,
    renaming: Option<Rename>,
    left_open: bool,
    right_open: bool,
    quit: bool,
}

struct Rename {
    id: MapId,
    text: String,
    started: bool,
}

impl Editor {
    fn new(
        session: Session,
        keymap: Keymap,
        view: Option<View>,
        bench: Option<bench::Bench>,
    ) -> Self {
        Self {
            selected: session.map_id(),
            tabs: workspace::MapTabs::new(session.map_id()),
            inventory: None,
            keymap,
            session,
            canvas: Canvas::new(view),
            message: None,
            was_focused: true,
            bench,
            tour: None,
            play: preview::Playback::default(),
            dialog: None,
            renaming: None,
            left_open: true,
            right_open: true,
            quit: false,
        }
    }

    fn replace_session(&mut self, session: Session) {
        self.selected = session.map_id();
        self.tabs = workspace::MapTabs::new(session.map_id());
        self.inventory = None;
        self.play = preview::Playback::default();
        self.session = session;
        self.canvas = Canvas::new(None);
        self.renaming = None;
        self.dialog = None;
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
    editor.canvas.show_grid = args.grid;
    editor.canvas.show_generated = args.generated_walls;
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
    if let Some(job) = capture {
        capture::install(&mut app, job);
    } else {
        app.add_plugins(input::plugin)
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

/// Closing the window with unsaved changes asks first.
fn guard_close(
    mut requests: MessageReader<WindowCloseRequested>,
    mut editor: ResMut<Editor>,
    mut redraw: MessageWriter<RequestRedraw>,
) {
    if requests.read().count() > 0 {
        dialogs::request(&mut editor, After::Quit);
        redraw.write(RequestRedraw);
    }
}

fn ui(
    mut contexts: EguiContexts,
    mut editor: ResMut<Editor>,
    window: Single<(Entity, &Window, Option<&RawHandleWrapper>), With<PrimaryWindow>>,
    keys: Option<Res<input::HeldKeys>>,
    mut window_events: MessageReader<WindowEvent>,
    mut exit: MessageWriter<AppExit>,
) -> Result {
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
            editor.play.recenter();
        }
    }

    if let Some(bench) = &mut editor.bench {
        if let Some(report) = bench.step(&mut editor.session, &mut editor.canvas) {
            println!("{report}");
            exit.write(AppExit::Success);
        }
        ctx.request_repaint();
    }
    editor.was_focused = window.focused;

    // A window can lose and regain focus before Bevy draws the next frame.
    let interrupted =
        !window.focused || ctx.input(|i| i.events.contains(&egui::Event::WindowFocused(false)));
    // Let Undo cancel the active gesture instead of undoing an earlier edit.
    shortcuts::route_native(&ctx, editor, keys.as_deref());
    if interrupted && editor.bench.is_none() {
        editor.session.cancel_stroke();
        editor.canvas.blocked_map_press_pass = Some(ctx.cumulative_pass_nr());
    }
    if interrupted {
        editor.play.pause();
    }
    if interrupted || editor.dialog.is_some() {
        editor.canvas.close_palette();
    }
    dialogs::poll_folder(&ctx, editor);

    let mut root = egui::Ui::new(
        ctx.clone(),
        "root".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    if matches!(
        editor.dialog,
        Some(Dialog::ChooseFolder(_) | Dialog::Picking { .. })
    ) {
        root.disable();
    }
    workspace::show(&mut root, editor);
    dialogs::show(&ctx, editor, parent);
    if editor.quit {
        exit.write(AppExit::Success);
    }
    Ok(())
}
