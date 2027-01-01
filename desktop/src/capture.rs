//! Read-only stills and scripted tours of the real editor.
mod output;

use super::{Args, Editor};
use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::{PrimaryWindow, WindowCloseRequested};
use bevy_egui::{egui, EguiContext, EguiInput, EguiPreUpdateSet, PrimaryEguiContext};
use output::Output;
use serde_json::{json, Value};
use std::io::Cursor;

const SETTLE: usize = 12;

#[derive(Resource)]
pub(super) struct Job {
    output: Destination,
    frames: usize,
    size: (u32, u32),
    theme: egui::Theme,
    metadata: Value,
}

enum Destination {
    Still(Output),
    Frames(std::path::PathBuf),
}

pub(super) fn check_size((width, height): (u32, u32), scale: f32) -> Result<(), String> {
    // Leave room for the panels and Map View. Also avoid an invalid fixed-size
    // request smaller than winit's minimum, which can close a Wayland connection.
    if (width as f32) < 800. * scale || (height as f32) < 450. * scale {
        return Err(
            "capture needs at least 800x450 after scaling; increase --size or reduce --scale"
                .into(),
        );
    }
    if width > 8192 || height > 8192 || width * height > 16_777_216 {
        return Err("capture exceeds 8192 per side or 16 megapixels".into());
    }
    Ok(())
}

pub(super) fn elevation(level: bdrpg::spatial::Elevation) -> Value {
    match level.whole_level() {
        Some(n) => json!(n),
        None => json!(f64::from(level.tenths()) / 10.0),
    }
}

pub(super) fn prepare(args: &Args, editor: &mut Editor) -> Result<Option<Job>, String> {
    let session = &editor.session;
    let output = if let Some((script, dir)) = &args.tour {
        let tour = super::preview::Tour::load(script, session)?;
        std::fs::create_dir(dir).map_err(|e| format!("need a new tour directory: {e}"))?;
        editor.tour = Some(tour);
        Destination::Frames(dir.clone())
    } else if let Some(path) = &args.capture {
        Destination::Still(Output::new(path.clone())?)
    } else {
        return Ok(None);
    };
    let (selection, paste) = stage(args, editor)?;
    let session = &editor.session;
    let theme = args.theme.unwrap_or(egui::Theme::Dark);
    // Fingerprint what was loaded, never a second read of a possibly replaced manifest.
    let names: Vec<_> = session
        .project()
        .maps()
        .iter()
        .map(|(id, map)| (id, &map.name))
        .collect();
    let (folder, _) = super::workspace::project_caption(session.directory());
    let records = session.map().dungeon().records();
    let comparing = editor
        .canvas
        .comparisons
        .get(session.map_id())
        .and_then(|settings| {
            let reference = session.project().maps().get(&settings.reference)?;
            Some((comparison_settings(settings), reference.dungeon().records()))
        });
    // Without a comparison, the same bytes as before comparisons existed.
    let input = match &comparing {
        None => serde_json::to_vec(&(&folder, session.map_id(), names, records)),
        Some(compared) => {
            serde_json::to_vec(&(&folder, session.map_id(), names, records, compared))
        }
    }
    .map_err(|e| e.to_string())?;
    let dirty = env!("BDRPG_DIRTY").parse::<bool>().ok();
    let metadata = json!({
        "commit": env!("BDRPG_COMMIT"),
        "dirty": dirty,
        "project": args.project,
        "project_label": folder,
        "map": session.map_id(),
        "map_label": session.map().name,
        "elevation": elevation(session.elevation),
        "display_elevation": crate::elevation::display_elevation(session.elevation),
        "visible_input_blake3": blake3::hash(&input).to_string(),
        "size": args.size,
        "scale": args.scale,
        "theme": if theme == egui::Theme::Dark { "dark" } else { "light" },
        "preset": if args.view.is_some() { "explicit" } else { "opening" },
        "settle_frames": SETTLE,
        "shortcuts": "defaults",
        "preview_3d": null,
        "simulation_steps": null,
        "seed": null,
        "selection": selection,
        "paste": paste,
    });
    Ok(Some(Job {
        output,
        frames: 0,
        size: args.size,
        theme,
        metadata,
    }))
}

/// Exact heights keep the legacy units of capture’s `--elevation`; bands use displayed whole IDs.
fn comparison_settings(settings: &crate::compare::Settings) -> Value {
    let offset = settings.offset;
    json!({
        "reference": settings.reference,
        "visible": settings.visible,
        "opacity_percent": settings.opacity,
        "floors": settings.floors,
        "boundaries": settings.boundaries,
        "outline_only": settings.outline_only,
        "legend": settings.legend,
        "offset_cells": [offset.x, offset.z],
        "elevation_units": "legacy_levels",
        "band_units": "whole_display_bands",
        "height_offset": f64::from(offset.height_tenths) / 10.,
        "band": match settings.band {
            crate::compare::Band::Follow => json!("follow"),
            crate::compare::Band::Fixed(band) => json!(band),
        },
    })
}

fn add_comparison_overlay_metadata(
    overlays: &mut Value,
    settings: Option<&crate::compare::Settings>,
    shown: Option<&crate::compare::Shown>,
) {
    // The tour matcher compares the whole object; legacy takes never had this key.
    let Some(settings) = settings else {
        return;
    };
    let mut value = comparison_settings(settings);
    value["reference_label"] = json!(shown.map(|s| &s.name));
    value["drawn_heights"] = json!(shown.map(|s| {
        // At zero opacity the comparison still has a filtered plan, but nothing draws.
        if settings.opacity == 0 {
            return Vec::new();
        }
        s.heights
            .iter()
            .map(|&t| f64::from(t) / 10.)
            .collect::<Vec<_>>()
    }));
    value["filtered_floor_runs"] = json!(shown.map(|s| s.filtered_floor_runs));
    value["filtered_boundaries"] = json!(shown.map(|s| s.filtered_boundaries));
    value["unsupported"] = json!(shown.and_then(|s| s.unsupported).map(|u| u.to_string()));
    overlays["comparison"] = value;
}

/// Put the shown map in the selection and paste state the arguments ask for.
fn stage(args: &Args, editor: &mut Editor) -> Result<(Value, Value), String> {
    use editor_model::{CellRect, Filter, Levels, Selection};
    let Some([x0, z0, x1, z1]) = args.select else {
        return Ok((Value::Null, Value::Null));
    };
    let level = editor.session.elevation;
    let selection = Selection {
        area: CellRect::spanning((x0, z0), (x1, z1)),
        levels: Levels::Range(level, level),
        filter: Filter::default(),
    };
    editor.session.tool = editor_model::Tool::Select;
    if !editor.canvas.selecting.choose(&editor.session, selection) {
        return Err("--select covers nothing at the shown elevation".into());
    }
    let contents = editor.session.selected(&selection);
    let selected = json!({
        "cells": [x0, z0, x1, z1],
        "floors": contents.floors.len(),
        "sides": contents.boundaries.len(),
    });
    let Some(((x, z), turns, mirror)) = args.paste else {
        return Ok((selected, Value::Null));
    };
    let session = &mut editor.session;
    if !session.copy(&selection) {
        return Err("--paste: the selection has nothing to copy".into());
    }
    for _ in 0..turns {
        session.rotate_clipboard();
    }
    if mirror {
        session.mirror_clipboard();
    }
    editor.canvas.selecting.copied();
    editor.canvas.selecting.start_pasting();
    editor.canvas.scripted_pointer = Some((x, z));
    let placement = session.placement(session.clipboard().expect("just copied").origin_for((x, z)));
    let paste = json!({
        "pointer": [x, z],
        "degrees": session.orientation().degrees(),
        "mirrored": session.orientation().mirrored,
        "valid": placement.as_ref().is_some_and(|p| p.valid()),
        "problems": placement.map_or(0, |p| p.problems.len()),
    });
    Ok((selected, paste))
}

pub(super) fn install(app: &mut App, job: Job) {
    app.insert_resource(job)
        .add_systems(
            PreUpdate,
            freeze_input
                .after(EguiPreUpdateSet::ProcessInput)
                .before(EguiPreUpdateSet::BeginPass),
        )
        .add_systems(Last, settle);
}

fn freeze_input(
    job: Res<Job>,
    mut primary: Single<(&mut EguiInput, &mut EguiContext), With<PrimaryEguiContext>>,
) {
    let (input, context) = &mut *primary;
    input.events.clear();
    input.hovered_files.clear();
    input.dropped_files.clear();
    input.focused = true;
    input.time = Some(0.);
    context.get_mut().set_theme(job.theme);
}

fn settle(
    mut commands: Commands,
    mut job: ResMut<Job>,
    mut close: MessageReader<WindowCloseRequested>,
    mut exit: MessageWriter<AppExit>,
) {
    // The P2 workspace uses embedded fonts and no external assets. Pipeline compilation
    // is synchronous for capture; let egui finish sizing the window and its panels.
    job.frames += 1;
    if close.read().next().is_some() || job.frames > 240 {
        eprintln!("Capture interrupted or timed out before readback");
        exit.write(AppExit::error());
    } else if job.frames == SETTLE {
        commands.spawn(Screenshot::primary_window()).observe(save);
    }
}

fn save(
    event: On<ScreenshotCaptured>,
    mut job: ResMut<Job>,
    mut editor: ResMut<Editor>,
    gpu: Res<RenderAdapterInfo>,
    window: Single<&Window, With<PrimaryWindow>>,
    mut exit: MessageWriter<AppExit>,
) {
    let result = save_image(&event.image, &job, &editor, &gpu, window.scale_factor());
    match result {
        Ok(())
            if editor
                .tour
                .as_mut()
                .is_some_and(super::preview::Tour::advance) =>
        {
            job.frames = 0;
        }
        Ok(()) => {
            exit.write(AppExit::Success);
        }
        Err(error) => {
            eprintln!("Capture: {error}");
            exit.write(AppExit::error());
        }
    }
}

fn overlay_metadata(
    canvas: &crate::canvas::Canvas,
    view: crate::canvas::View,
    active: bdrpg::project::MapId,
) -> Value {
    let mut overlays = json!({
        "grid": canvas.show_grid, "grid_visible": canvas.grid_visible(view),
        "color_elevations": canvas.color_elevations,
        "navigation": canvas.diagnostics.show_links,
        "diagnostic_markers": canvas.diagnostics.show_markers,
        "collision": null, "clearance": null,
    });
    add_comparison_overlay_metadata(
        &mut overlays,
        canvas.comparisons.get(active),
        canvas.comparisons.shown.as_ref(),
    );
    overlays
}

fn save_image(
    image: &Image,
    job: &Job,
    editor: &Editor,
    gpu: &RenderAdapterInfo,
    scale: f32,
) -> Result<(), String> {
    if (image.width(), image.height()) != job.size {
        return Err(format!(
            "expected {}x{}, got {}x{}. Use a floating window or matching display.",
            job.size.0,
            job.size.1,
            image.width(),
            image.height()
        ));
    }
    let canvas = &editor.canvas;
    let (rect, view) = canvas.drawn.ok_or("the map has not drawn")?;
    if !rect.is_positive() {
        return Err("no space for the Map View; increase --size or reduce --scale".into());
    }
    let rgb = image
        .clone()
        .try_into_dynamic()
        .map_err(|e| e.to_string())?
        .into_rgb8();
    let mut buf = Cursor::new(Vec::new());
    rgb.write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| e.to_string())?;
    let png = buf.into_inner();
    let mut meta = job.metadata.clone();
    meta["scale"] = json!(scale);
    meta["camera"] = json!({
        "center": [view.center.x, view.center.y], "zoom": view.zoom,
        "viewport_points": [rect.left(), rect.top(), rect.width(), rect.height()],
    });
    meta["overlays"] = overlay_metadata(canvas, view, editor.session.map_id());
    meta["renderer"] = json!({
        "backend": format!("{:?}", gpu.backend),
        "gpu": gpu.name, "driver": gpu.driver, "driver_info": gpu.driver_info,
    });
    meta["png_blake3"] = json!(blake3::hash(&png).to_string());
    if let Some(tour) = &editor.tour {
        meta["png_crc32"] = json!(crc32fast::hash(&png));
        tour.stamp(&mut meta)?;
    }
    let metadata = serde_json::to_vec_pretty(&meta).map_err(|e| e.to_string())?;
    match (&job.output, &editor.tour) {
        (Destination::Still(output), None) => output.save(&png, &metadata),
        (Destination::Frames(dir), Some(tour)) => {
            let path = dir.join(format!("{:04}.png", tour.index()));
            Output::new(path)?.save(&png, &metadata)?;
            if tour.is_last() {
                let mut data = Vec::new();
                tour.write_trace(&mut data).map_err(|e| e.to_string())?;
                output::complete_trace(dir, &data)?;
            }
            Ok(())
        }
        _ => Err("capture mode changed during readback".into()),
    }
}

#[test]
fn graded_capture_keeps_script_units_and_records_the_display_separately() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    let args = super::parse_args(
        [
            "fixture".into(),
            "--capture".into(),
            root.path().join("still.png").display().to_string(),
        ]
        .into_iter(),
    )
    .unwrap();
    let capture = |editor: &mut Editor| prepare(&args, editor).unwrap().unwrap().metadata;
    for (z, ticks) in [(0, 0), (-1, 6)] {
        editor.session.elevation = bdrpg::spatial::Elevation::from_tenths(ticks).unwrap();
        editor.session.begin_stroke((0.5, z as f32 + 0.5));
        editor.session.finish_stroke().unwrap();
    }
    let stepped = capture(&mut editor);
    assert_eq!(stepped["elevation"], 0.6);
    assert_eq!(stepped["display_elevation"], 0.06);
    editor
        .session
        .set_smooth_uphill(bdrpg::dungeon::NodeId(1), true)
        .unwrap();
    let ramp = capture(&mut editor);
    assert_ne!(
        stepped["visible_input_blake3"],
        ramp["visible_input_blake3"]
    );
    assert!(editor.session.undo());
    assert_eq!(capture(&mut editor), stepped);
    for (input, raw, displayed) in [
        ("12", json!(12), 1.2),
        ("+12.0", json!(12), 1.2),
        ("4", json!(4), 0.4),
        ("1.2", json!(1.2), 0.12),
        ("-0.1", json!(-0.1), -0.01),
        ("-0.0", json!(0), 0.0),
    ] {
        let args = super::parse_args(
            ["fixture", "--elevation", input]
                .into_iter()
                .map(str::to_owned),
        )
        .unwrap();
        editor.session.elevation = args.elevation.unwrap();
        let meta = capture(&mut editor);
        assert_eq!(meta["elevation"], raw);
        assert_eq!(meta["display_elevation"], displayed);
        assert_eq!(
            meta["visible_input_blake3"],
            stepped["visible_input_blake3"]
        );
    }
}

#[test]
fn capture_elevation_accepts_whole_levels_and_exact_tenths() {
    let parse = |level: &str| {
        super::parse_args(
            ["fixture", "--elevation", level]
                .into_iter()
                .map(str::to_owned),
        )
    };
    for (input, ticks) in [
        ("-32768", -327680),
        ("32767", 327670),
        ("-0.6", -6),
        ("1.2", 12),
    ] {
        assert_eq!(
            parse(input).unwrap().elevation.unwrap().tenths(),
            ticks,
            "{input}"
        );
    }
    for input in ["0.01", "32767.1", "-32768.1", "1e0", "NaN"] {
        assert!(parse(input).is_err(), "{input}");
    }
}

#[test]
fn capture_has_explicit_defaults_and_never_runs_the_benchmark() {
    use super::parse_args;
    let parse = |s: &str| parse_args(s.split_whitespace().map(str::to_owned));
    let args = parse("fixture --capture out.png").unwrap();
    assert_eq!(args.size, (1280, 720));
    assert_eq!(args.scale, Some(1.));
    assert!(args.grid && !args.color_elevations);
    let colors = parse("fixture --color-elevations on --capture out.png").unwrap();
    assert!(colors.color_elevations && colors.grid);
    let plain = parse("fixture --grid off --color-elevations off").unwrap();
    assert!(!plain.color_elevations && !plain.grid);
    // The removed placement-origin switch is no longer a capture option.
    for setting in ["on", "off"] {
        assert!(parse(&format!("fixture --generated-walls {setting}")).is_err());
    }
    assert!(parse("fixture --color-elevations all").is_err());
    assert!(parse("fixture --color-elevations").is_err());
    assert!(parse("fixture").unwrap().scale.is_none());
    assert!(parse("fixture --bench pan --capture out.png").is_err());
    assert!(parse("fixture --tour route.json").is_err());
    assert!(parse("fixture --tour route.json output --capture out.png").is_err());
    assert!(parse("fixture --tour route.json output --bench pan").is_err());
    assert!(parse("fixture --tour route.json output --size 2560x1440").is_err());
    assert_eq!(
        parse("fixture --tour route.json output --theme light")
            .unwrap()
            .scale,
        Some(1.)
    );
    assert!(parse("fixture --capture out.png --size 0x768").is_err());
    assert!(parse("fixture --capture out.png --size 1x1").is_err());
    assert!(parse("fixture --capture out.png --scale 4").is_err());
    assert!(parse("fixture --capture out.png --size 8193x480").is_err());
    assert!(parse("fixture --capture out.png --size 8192x4096").is_err());
    assert!(parse("fixture --capture out.png --size 800x450").is_ok());
    assert!(parse("fixture --capture out.png --scale 1.5").is_ok());
    assert!(parse("fixture --capture out.png --scale 4 --size 3840x2160").is_ok());
    assert!(parse("fixture --scale 4").is_ok());
    assert!(parse("fixture --capture out.png --view NaN,0,12").is_err());
    let args =
        parse("fixture --theme light --scale 1.5 --capture a.png --grid off --map 3").unwrap();
    assert_eq!(args.theme, Some(egui::Theme::Light));
    assert_eq!(args.scale, Some(1.5));
    assert!(!args.grid);
    assert_eq!(args.map.unwrap().0, 3);

    let staged = parse("fixture --capture a.png --select 0,0,4,-2 --paste 9.5,1,3,1").unwrap();
    assert_eq!(staged.select, Some([0, 0, 4, -2]));
    assert_eq!(staged.paste, Some(((9.5, 1.0), 3, true)));
    assert!(parse("fixture --select 0,0,1,1").is_err());
    assert!(parse("fixture --capture a.png --paste 1,1,0,0").is_err());
    assert!(parse("fixture --capture a.png --select 0,0,1").is_err());
    assert!(parse("fixture --capture a.png --select 0,0,1,1 --paste 1,1,4,0").is_err());
    assert!(parse("fixture --capture a.png --select 0,0,1,1 --paste 1,1,0,2").is_err());
    assert!(parse("fixture --capture a.png --select 0,0,1,1 --paste inf,1,0,0").is_err());
}

#[test]
fn a_staged_capture_shows_the_selection_and_the_turned_preview() {
    use bdrpg::dungeon::{Dungeon, Edit, NodeId};
    use bdrpg::spatial::Cell;
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("fixture");
    std::fs::create_dir(&dir).unwrap();
    let mut project = bdrpg::project::Project::default();
    let edits: Vec<_> = [(0, 0), (1, 0), (0, 1)]
        .into_iter()
        .zip(1..)
        .map(|((x, z), id)| Edit::Paint(NodeId(id), Cell::new(x, z, 0)))
        .collect();
    project
        .add_map("L".into(), Dungeon::default().edited(&edits).unwrap())
        .unwrap();
    project.save(&dir).unwrap();
    let out = root.path().join("a.png");
    let words = format!(
        "{} --capture {} --select 0,0,1,1 --paste 5,1,1,1",
        dir.display(),
        out.display()
    );
    let args = super::parse_args(words.split(' ').map(String::from)).unwrap();
    let session = editor_model::Session::open(&dir, None).unwrap();
    let keys = super::Keymap::for_capture();
    let mut editor = Editor::new(session, keys, None, None);
    let job = prepare(&args, &mut editor).unwrap().unwrap();
    assert_eq!(job.metadata["selection"]["floors"], 3);
    assert_eq!(job.metadata["paste"]["degrees"], 270);
    assert_eq!(job.metadata["paste"]["mirrored"], true);
    assert_eq!(job.metadata["paste"]["valid"], true);
    assert!(editor.canvas.selecting.pasting());
    assert_eq!(editor.canvas.scripted_pointer, Some((5.0, 1.0)));
    assert!(!editor.session.can_undo(), "staging edits nothing");

    let empty = format!(
        "{} --capture {} --select 7,7,8,8",
        dir.display(),
        out.display()
    );
    let args = super::parse_args(empty.split(' ').map(String::from)).unwrap();
    assert!(prepare(&args, &mut editor).is_err());
}

#[test]
fn comparison_metadata_preserves_the_noncomparison_overlays_shape() {
    let ordinary = json!({
        "grid": true, "grid_visible": true,
        "color_elevations": false, "navigation": false, "diagnostic_markers": true,
        "collision": null, "clearance": null,
    });
    let canvas = crate::canvas::Canvas::new(None);
    let view = crate::canvas::View::new(egui::Vec2::ZERO, 40.);
    let mut overlays = overlay_metadata(&canvas, view, bdrpg::project::MapId(1));
    // The actual capture writer omits any placement-origin visibility field.
    assert_eq!(overlays, ordinary);

    let reference = bdrpg::project::MapId(2);
    let settings = crate::compare::Settings::new(reference);
    let shown = crate::compare::Shown {
        reference,
        name: "Upper".into(),
        filter: crate::compare::Filter::Fixed(0),
        heights: vec![0, 1],
        filtered_floor_runs: 3,
        filtered_boundaries: 1,
        unsupported: None,
    };
    add_comparison_overlay_metadata(&mut overlays, Some(&settings), Some(&shown));
    let comparison = overlays
        .as_object_mut()
        .unwrap()
        .remove("comparison")
        .unwrap();
    assert_eq!(overlays, ordinary);
    let mut expected = comparison_settings(&settings);
    expected["reference_label"] = json!("Upper");
    expected["drawn_heights"] = json!([0.0, 0.1]);
    expected["filtered_floor_runs"] = json!(3);
    expected["filtered_boundaries"] = json!(1);
    expected["unsupported"] = Value::Null;
    assert_eq!(comparison, expected);

    // A comparison at 0% still has filtered geometry, but draws none of it.
    let transparent = crate::compare::Settings {
        opacity: 0,
        ..settings
    };
    add_comparison_overlay_metadata(&mut overlays, Some(&transparent), Some(&shown));
    expected["opacity_percent"] = json!(0);
    expected["drawn_heights"] = json!([]);
    assert_eq!(overlays["comparison"], expected);
}

#[test]
fn comparison_flags_need_a_reference_and_keep_exact_heights() {
    use crate::compare::{Band, Offset};
    let parse = |s: &str| super::parse_args(s.split_whitespace().map(str::to_owned));
    assert!(parse("fixture").unwrap().compare.is_none());
    let plain = parse("fixture --compare 2").unwrap().compare.unwrap();
    assert_eq!(
        plain,
        crate::compare::Settings::new(bdrpg::project::MapId(2))
    );
    let tuned = parse(
        "fixture --compare-offset 3,-2,-1.5 --compare-opacity 80 --compare-band -1 \
         --compare-outline on --compare 4",
    )
    .unwrap()
    .compare
    .unwrap();
    assert_eq!(tuned.reference, bdrpg::project::MapId(4));
    assert_eq!(
        tuned.offset,
        Offset {
            x: 3,
            z: -2,
            height_tenths: -15
        }
    );
    assert_eq!(
        (tuned.opacity, tuned.band, tuned.outline_only),
        (80, Band::Fixed(-1), true)
    );
    let meta = comparison_settings(&tuned);
    assert_eq!(meta["band"], json!(-1));
    assert_eq!(meta["band_units"], json!("whole_display_bands"));
    assert_eq!(meta["elevation_units"], json!("legacy_levels"));
    assert_eq!(meta["height_offset"], json!(-1.5));
    assert_eq!(
        parse("fixture --compare 2 --compare-band follow")
            .unwrap()
            .compare
            .unwrap()
            .band,
        Band::Follow
    );
    for bad in [
        "fixture --compare-opacity 50",
        "fixture --compare x",
        "fixture --compare 2 --compare-opacity 101",
        "fixture --compare 2 --compare-offset 1,2",
        "fixture --compare 2 --compare-offset 0,0,0.25",
        "fixture --compare 2 --compare-band 1.5",
        "fixture --compare 2 --compare-band 0.5",
        "fixture --compare 2 --compare-band 2",
        "fixture --compare 2 --compare-band -2",
        "fixture --compare 2 --compare-outline yes",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_comparison_capture_fingerprints_the_reference_and_records_its_settings() {
    let root = tempfile::tempdir().unwrap();
    let mut editor = crate::shortcuts::tests::editor(root.path());
    let args = super::parse_args(
        [
            "fixture".into(),
            "--capture".into(),
            root.path().join("still.png").display().to_string(),
        ]
        .into_iter(),
    )
    .unwrap();
    let capture = |editor: &mut Editor| prepare(&args, editor).unwrap().unwrap().metadata;
    let alone = capture(&mut editor);
    // Without a comparison the input is the one earlier captures fingerprinted.
    let session = &editor.session;
    let names: Vec<_> = session
        .project()
        .maps()
        .iter()
        .map(|(id, map)| (id, &map.name))
        .collect();
    let (folder, _) = super::workspace::project_caption(session.directory());
    let input = serde_json::to_vec(&(
        &folder,
        session.map_id(),
        names,
        session.map().dungeon().records(),
    ))
    .unwrap();
    assert_eq!(
        alone["visible_input_blake3"],
        json!(blake3::hash(&input).to_string())
    );
    let reference = editor.session.add_map("Upper").unwrap();
    let added = capture(&mut editor);
    let mut settings = crate::compare::Settings::new(reference);
    editor
        .canvas
        .comparisons
        .start(&editor.session, settings)
        .unwrap();
    let compared = capture(&mut editor);
    assert_ne!(
        compared["visible_input_blake3"],
        added["visible_input_blake3"]
    );
    // Painting the reference or moving it changes the fingerprint.
    let s = &mut editor.session;
    assert!(s.open_map(reference));
    s.begin_stroke((0.5, 0.5));
    assert!(s.finish_stroke().unwrap());
    assert!(s.open_map(bdrpg::project::MapId(1)));
    let painted = capture(&mut editor);
    assert_ne!(
        painted["visible_input_blake3"],
        compared["visible_input_blake3"]
    );
    settings.offset.height_tenths = 5;
    editor
        .canvas
        .comparisons
        .start(&editor.session, settings)
        .unwrap();
    let moved = capture(&mut editor);
    assert_ne!(
        moved["visible_input_blake3"],
        painted["visible_input_blake3"]
    );
    assert_eq!(
        comparison_settings(&settings),
        json!({
            "reference": 2, "visible": true, "opacity_percent": 45, "floors": true,
            "boundaries": true, "outline_only": false, "legend": true, "offset_cells": [0, 0],
            "elevation_units": "legacy_levels",
        "band_units": "whole_display_bands",
        "height_offset": 0.5, "band": "follow",
        })
    );
}
