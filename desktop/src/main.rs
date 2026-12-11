mod bench;
mod canvas;

use bdrpg::navigation::FollowError;
use bdrpg::project::MapId;
use bdrpg::spatial::Elevation;
use bevy::prelude::*;
use bevy::window::{PresentMode, PrimaryWindow, RequestRedraw, WindowResized, WindowResolution};
use bevy::winit::WinitSettings;
use bevy_egui::{egui, EguiContexts, EguiPlugin, EguiPrimaryContextPass};
use canvas::{Canvas, View};
use editor_model::{Session, Tool};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: bdrpg-editor PROJECT_DIR [--map ID] [--elevation N] \
                     [--view X,Z,ZOOM] [--size WIDTHxHEIGHT] [--scale FACTOR] [--bench pan|paint|walls]";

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
            session,
            canvas: Canvas::new(args.view),
            message: None,
            was_focused: true,
            bench,
        })
        .add_systems(Startup, |mut commands: Commands| {
            commands.spawn(Camera2d);
        })
        .add_systems(Update, redraw_after_resize)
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

fn ui(
    mut contexts: EguiContexts,
    mut editor: ResMut<Editor>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) -> Result {
    let ctx = contexts.ctx_mut()?.clone();
    let editor = &mut *editor;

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

    shortcuts(&ctx, editor);

    let mut root = egui::Ui::new(
        ctx.clone(),
        "root".into(),
        egui::UiBuilder::new()
            .layer_id(egui::LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    egui::Panel::top("tools").show(&mut root, |ui| toolbar(ui, editor));
    egui::Panel::bottom("status").show(&mut root, |ui| status(ui, editor));
    egui::CentralPanel::no_frame().show(&mut root, |ui| {
        editor
            .canvas
            .show(ui, &mut editor.session, &mut editor.message)
    });
    Ok(())
}

fn shortcuts(ctx: &egui::Context, editor: &mut Editor) {
    use egui::{Key, KeyboardShortcut, Modifiers};
    let command = |key| KeyboardShortcut::new(Modifiers::COMMAND, key);
    let (escape, redo, undo, save) = ctx.input_mut(|i| {
        let escape = i.key_pressed(Key::Escape);
        // Shift+Z first: Ctrl+Z also matches while Shift is held.
        let redo = i.consume_shortcut(&KeyboardShortcut::new(
            Modifiers::COMMAND | Modifiers::SHIFT,
            Key::Z,
        )) || i.consume_shortcut(&command(Key::Y));
        let undo = i.consume_shortcut(&command(Key::Z));
        let save = i.consume_shortcut(&command(Key::S));
        (escape, redo, undo, save)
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
        save_project(editor);
    }
}

fn save_project(editor: &mut Editor) {
    editor.message = editor.session.save().err().map(|err| err.to_string());
}

fn toolbar(ui: &mut egui::Ui, editor: &mut Editor) {
    ui.horizontal(|ui| {
        let session = &mut editor.session;
        for (tool, name) in [
            (Tool::Floor, "Floor"),
            (Tool::Erase, "Erase"),
            (Tool::Wall, "Wall"),
            (Tool::Door, "Door"),
            (Tool::Opening, "Opening"),
            (Tool::Clear, "Clear"),
        ] {
            ui.selectable_value(&mut session.tool, tool, name);
        }
        ui.separator();
        let mut exterior = session.map().dungeon().exterior_walls();
        if ui
            .checkbox(&mut exterior, "Exterior walls")
            .on_hover_text("Generate walls along floor edges that face nothing")
            .changed()
        {
            editor.message = session
                .set_exterior_walls(exterior)
                .err()
                .map(|err| format!("Exterior walls rejected: {err}"));
        }
        ui.separator();
        ui.label("Elevation");
        let mut level = session.elevation.0;
        ui.add(egui::DragValue::new(&mut level));
        session.elevation = Elevation(level);
        ui.separator();
        if ui
            .add_enabled(session.can_undo(), egui::Button::new("Undo"))
            .on_hover_text("Ctrl+Z")
            .clicked()
        {
            session.undo();
        }
        if ui
            .add_enabled(session.can_redo(), egui::Button::new("Redo"))
            .on_hover_text("Ctrl+Shift+Z or Ctrl+Y")
            .clicked()
        {
            session.redo();
        }
        if ui
            .add_enabled(session.unsaved(), egui::Button::new("Save"))
            .on_hover_text("Ctrl+S")
            .clicked()
        {
            save_project(editor);
        }
    });
}

fn status(ui: &mut egui::Ui, editor: &Editor) {
    let session = &editor.session;
    ui.horizontal(|ui| {
        ui.label(format!(
            "Map {}: {}",
            session.map_id().0,
            session.map().name
        ));
        ui.separator();
        ui.label(format!("Revision {}", session.revision()));
        ui.separator();
        ui.label(if session.unsaved() {
            "● Unsaved"
        } else {
            "Saved"
        });
        ui.separator();
        ui.label(match session.playable() {
            Ok(()) => "Playable from the start".into(),
            Err(FollowError::MissingStart) => "Not playable: no start floor".into(),
            Err(FollowError::Blocked(cause)) => format!("Not playable: start blocked by {cause:?}"),
            Err(err) => format!("Not playable: {err:?}"),
        });
        if let Some(message) = &editor.message {
            ui.separator();
            ui.label(message);
        }
    });
}
