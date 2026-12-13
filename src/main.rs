#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
// SPDX-License-Identifier: GPL-3.0-or-later
mod actions;
mod app;
mod canvas;
mod editor;
mod format;
mod grid;
mod inspector;
mod mirror;
mod model;
mod patterns;
mod preferences;
mod render;
mod trace;
mod weave;
use eframe::egui::{self, vec2};
use model::*;
use std::path::PathBuf;
use weave::Weave;

const HELP: &str = concat!(
    "Knotter RS ",
    env!("CARGO_PKG_VERSION"),
    " — Celtic knot editor by Paul Loboda
  knotter-rs [drawing.knot]
  knotter-rs -b input.knot [-o out.svg] [-o out.eps] [-o out.png]
  knotter-rs --pattern lattice|polygon|ring|star|spiral|text [-o out.knot]
  -b, --no-gui          run without opening a window
  -g, --graph           add graph to subsequent exports (-ng to disable)
  -a, --antialias       antialias PNG (-na to disable)
  --stroke-to-path      turn SVG strokes into filled paths (--strokes to reset)
  --white               solid white background (default transparent)
  --scale NUMBER        PNG scale, default 2
  --bench N PASSES      time geometry for a square grid of N by N nodes
  -v, --version         version
  -l, --license         GPL license"
);
fn bench(size: usize, passes: usize) -> Res<()> {
    if !(2..=200).contains(&size) || !(1..=100_000).contains(&passes) {
        return Err("Use sizes 2 to 200 and 1 to 100000 passes.".into());
    }
    let g = Graph {
        style: Style::classic(),
        ..Graph::lattice(size, size, 64.)
    };
    let mut w = Weave::build(&g);
    let start = std::time::Instant::now();
    for _ in 0..passes {
        w = std::hint::black_box(Weave::build(std::hint::black_box(&g)))
    }
    let ms = start.elapsed().as_secs_f64() * 1000. / passes as f64;
    println!(
        "{size} x {size}, {passes} passes, {ms:.4} ms/pass, bounds {:.1} x {:.1}",
        w.hi.x - w.lo.x,
        w.hi.y - w.lo.y
    );
    Ok(())
}
fn start() -> Res<()> {
    use patterns::{Pattern, Settings};
    let mut args = std::env::args_os().skip(1);
    let mut path = None;
    let mut graph = None;
    let mut headless = false;
    let mut opt = render::Output::default();
    let mut result: Res<()> = Ok(());
    while let Some(arg) = args.next() {
        let mut next = || {
            args.next()
                .ok_or_else(|| format!("Missing argument after {}", arg.to_string_lossy()))
        };
        match arg.to_string_lossy().as_ref() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(());
            }
            "-l" | "--license" => {
                print!("{}", include_str!("../COPYING"));
                return Ok(());
            }
            "-v" | "--version" => {
                println!("Knotter RS {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "-b" | "--no-gui" => headless = true,
            "-g" | "--graph" => opt.graph = true,
            "-ng" | "--no-graph" => opt.graph = false,
            "-a" | "--antialias" => opt.aa = true,
            "-na" | "--no-antialias" => opt.aa = false,
            "--stroke-to-path" => opt.outlined = true,
            "--strokes" => opt.outlined = false,
            "--white" => opt.white = true,
            "--scale" => {
                opt.scale = next()?
                    .to_string_lossy()
                    .parse()
                    .map_err(|_| "Invalid PNG scale")?;
                if !(0.01..=128.).contains(&opt.scale) {
                    return Err("Scale must be between 0.01 and 128.".into());
                }
            }
            "--bench" => {
                let a = next()?
                    .to_string_lossy()
                    .parse()
                    .map_err(|_| "Invalid side length")?;
                let b = next()?
                    .to_string_lossy()
                    .parse()
                    .map_err(|_| "Invalid pass count")?;
                return bench(a, b);
            }
            "--pattern" => {
                let mut settings = Settings::default();
                settings.kind = match next()?.to_string_lossy().as_ref() {
                    "lattice" => Pattern::Lattice,
                    "ring" => Pattern::Ring,
                    "polygon" => Pattern::Polygon,
                    "spiral" => Pattern::Spiral,
                    "star" => Pattern::Star,
                    "text" => Pattern::Text,
                    _ => return Err("Unknown pattern".into()),
                };
                graph = Some(settings.generate()?);
                path = None;
                result = Ok(());
            }
            "-o" | "--output" => {
                let dst = PathBuf::from(next()?);
                if let Err(e) = &result {
                    return Err(e.clone());
                }
                let g = graph
                    .as_ref()
                    .ok_or("Specify an input file or --pattern before -o.")?;
                if dst
                    .extension()
                    .is_some_and(|s| s.eq_ignore_ascii_case("knot"))
                {
                    format::save(&dst, g)?
                } else {
                    render::export(&dst, g, opt)?
                }
            }
            s if s.starts_with('-') => return Err(format!("Unknown option {s}")),
            _ => {
                let p = PathBuf::from(arg);
                graph = None;
                result = match format::load(&p) {
                    Ok(g) => {
                        graph = Some(g);
                        Ok(())
                    }
                    Err(e) => Err(format!("{}: {e}", p.display())),
                };
                path = Some(p);
            }
        }
    }
    if headless {
        return result;
    }
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/knotter.png"))
        .map_err(|e| e.to_string())?;
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(vec2(1220., 820.))
            .with_min_inner_size(vec2(890., 560.))
            .with_icon(icon)
            .with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native(
        "Knotter RS",
        native,
        Box::new(move |cc| {
            inspector::setup(&cc.egui_ctx);
            let mut application = app::App::new(None);
            if let Some(g) = graph {
                application.ed.load(g, path)
            }
            if let Err(e) = result {
                application.error = Some(e)
            }
            if let Some(path) = preferences::Preferences::path() {
                application.restore_preferences(path);
            }
            Ok(Box::new(application))
        }),
    )
    .map_err(|e| e.to_string())
}
fn main() {
    if let Err(e) = start() {
        eprintln!("Knotter RS: {e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod ui_preview;
