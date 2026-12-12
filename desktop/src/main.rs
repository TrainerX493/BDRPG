mod bench;
mod canvas;
mod dialogs;
mod folder_picker;
mod input;
mod workspace;

use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy::prelude::*;
use bevy::window::{
    PresentMode, PrimaryWindow, RawHandleWrapper, RequestRedraw, WindowCloseRequested,
    WindowResized, WindowResolution,
};
use bevy::winit::WinitSettings;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use canvas::{Canvas, View};
use dialogs::{After, Dialog, Purpose};
use editor_model::Session;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: bdrpg-editor PROJECT_DIR [--map ID] [--elevation N] \
                     [--view X,Z,ZOOM] [--size WIDTHxHEIGHT] [--scale FACTOR] [--bench pan|paint|walls|fill]";

struct Args {
    project: PathBuf,
    map: Option<MapId>,
    elevation: Option<i16>,
    view: Option<View>,
    size: (u32, u32),
    scale: Option<f32>,
    bench: Option<bench::Mode>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = std::env::args().skip(1);
    let mut parsed = Args {
        project: PathBuf::new(),
        map: None,
        elevation: None,
        view: None,
        size: (1280, 720),
        scale: None,
        bench: None,
    };
    let mut project = None;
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
    Ok(parsed)
}

#[derive(Resource)]
struct Editor {
    session: Session,
    canvas: Canvas,
    message: Option<String>,
    was_focused: bool,
    bench: Option<bench::Bench>,
    dialog: Option<Dialog>,
    /// The Map List row whose details the Inspector shows.
    selected: MapId,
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
    fn replace_session(&mut self, session: Session) {
        self.selected = session.map_id();
        self.session = session;
        self.canvas = Canvas::new(None);
        self.renaming = None;
        self.dialog = None;
    }
}

fn main() -> ExitCode {
    let args = match parse_args() {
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
        session.elevation = Elevation(level);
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
    let benching = bench.is_some();
    let mut resolution = WindowResolution::new(args.size.0, args.size.1);
    if let Some(scale) = args.scale {
        resolution = resolution.with_scale_factor_override(scale);
    }
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "BDRPG Editor".into(),
                    resolution,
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
            }),
            EguiPlugin::default(),
        ))
        .insert_resource(if benching {
            WinitSettings::continuous()
        } else {
            WinitSettings::desktop_app()
        })
        .insert_resource(ClearColor(canvas::BACKGROUND_BEVY))
        .insert_resource(Editor {
            selected: session.map_id(),
            session,
            canvas: Canvas::new(args.view.or_else(|| args.bench.map(bench::default_view))),
            message: None,
            was_focused: true,
            bench,
            dialog: None,
            renaming: None,
            left_open: true,
            right_open: true,
            quit: false,
        })
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_plugins(input::plugin)
        .add_systems(Update, (redraw_after_resize, guard_close))
        .add_systems(EguiPrimaryContextPass, ui)
        .run();
    ExitCode::SUCCESS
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
    window: Single<(&Window, Option<&RawHandleWrapper>), With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    let editor = &mut *editor;
    let (window, parent) = *window;

    if let Some(bench) = &mut editor.bench {
        if let Some(report) = bench.step(&mut editor.session, &mut editor.canvas) {
            println!("{report}");
            exit.write(AppExit::Success);
        }
        ctx.request_repaint();
    } else if editor.was_focused && !window.focused {
        editor.session.cancel_stroke();
    }
    editor.was_focused = window.focused;

    dialogs::poll_folder(&ctx, editor);
    if editor.dialog.is_none() && !ctx.egui_wants_keyboard_input() {
        shortcuts(&ctx, editor);
    }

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

fn shortcuts(ctx: &egui::Context, editor: &mut Editor) {
    use egui::{Key, KeyboardShortcut, Modifiers};
    let command = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
    let command_shift = |key| KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, key);
    let (escape, redo, undo, save_as, save, open, new, quit) = ctx.input_mut(|i| {
        // Shift first: Ctrl+Z also matches while Shift is held.
        let redo =
            i.consume_shortcut(&command_shift(Key::Z)) || i.consume_shortcut(&command(Key::Y));
        let save_as = i.consume_shortcut(&command_shift(Key::S));
        (
            i.key_pressed(Key::Escape),
            redo,
            i.consume_shortcut(&command(Key::Z)),
            save_as,
            i.consume_shortcut(&command(Key::S)),
            i.consume_shortcut(&command(Key::O)),
            i.consume_shortcut(&command(Key::N)),
            i.consume_shortcut(&command(Key::Q)),
        )
    });
    if escape {
        editor.session.cancel_stroke();
    }
    if undo {
        editor.session.undo();
    }
    if redo {
        editor.session.redo();
    }
    if save {
        let directory = editor.session.directory().to_path_buf();
        dialogs::save(editor, directory, false, None, false);
    } else if save_as {
        dialogs::ask_folder(editor, Purpose::SaveAs);
    } else if open {
        dialogs::ask_folder(editor, Purpose::Open);
    } else if new {
        dialogs::ask_folder(editor, Purpose::New);
    } else if quit {
        dialogs::request(editor, After::Quit);
    }
}
