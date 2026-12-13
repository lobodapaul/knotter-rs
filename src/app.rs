// SPDX-License-Identifier: GPL-3.0-or-later
mod icons;
mod menu;
mod panels;
use crate::{
    canvas::Canvas,
    editor::{Editor, Tool},
    format,
    inspector::*,
    model::{Graph, Point, Res},
    patterns::Patterns,
    preferences::Preferences,
    render::{self, Output},
};
use eframe::egui::*;
use egui_file_dialog::{DialogState, FileDialog};
use panels::Desk;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
enum Job {
    Trace,
    Open,
    Save,
    Png,
    Svg,
    Eps,
}
enum Command {
    New,
    Example,
    Open,
    Load(PathBuf),
    Close,
}
pub struct App {
    pub ed: Editor,
    desk: Desk,
    canvas: Canvas,
    logo: Option<TextureHandle>,
    preferences: Option<(PathBuf, Preferences)>,
    patterns: Patterns,
    patterns_open: bool,
    file_dialog: FileDialog,
    job: Option<Job>,
    directory: Option<PathBuf>,
    pending: Option<Command>,
    after_save: Option<Command>,
    closing: bool,
    export_open: bool,
    output: Output,
    help: bool,
    pub error: Option<String>,
    status: Option<(String, f64)>,
    last_title: String,
}
impl App {
    pub fn new(path: Option<PathBuf>) -> Self {
        let mut ed = Editor::new(Patterns::default().settings.generate().unwrap(), None);
        let mut error = None;
        if let Some(file) = path {
            match format::load(&file) {
                Ok(g) => ed.load(g, Some(file)),
                Err(e) => error = Some(format!("Could not open {}. {e}", file.display())),
            }
        }
        let directory = ed
            .file
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_owned);
        Self {
            ed,
            desk: Desk::default(),
            canvas: Canvas::default(),
            logo: None,
            preferences: None,
            patterns: Patterns::default(),
            patterns_open: false,
            file_dialog: FileDialog::default(),
            job: None,
            directory,
            pending: None,
            after_save: None,
            closing: false,
            export_open: false,
            output: Output::default(),
            help: false,
            error,
            status: None,
            last_title: String::new(),
        }
    }
    pub fn restore_preferences(&mut self, path: PathBuf) {
        self.desk.restore(&path.with_file_name("tools.conf"));
        self.ed.view = Preferences::read(&path);
        self.preferences = Some((path, self.ed.view));
    }
    fn store_preferences(&mut self, ctx: &Context) {
        if let Some((path, saved)) = &mut self.preferences {
            if *saved != self.ed.view {
                *saved = self.ed.view;
                if let Err(e) = self.ed.view.save(path) {
                    self.notify(ctx, format!("Could not save view settings. {e}"));
                }
            }
        }
    }
    fn logo(&mut self, ctx: &Context) -> TextureId {
        self.logo
            .get_or_insert_with(|| {
                let png = image::load_from_memory(include_bytes!("../assets/knotter-64.png"))
                    .expect("valid built-in logo")
                    .into_rgba8();
                let image = ColorImage::from_rgba_unmultiplied([64, 64], png.as_raw());
                ctx.load_texture("Knotter RS", image, TextureOptions::LINEAR)
            })
            .id()
    }
    fn modal(&self) -> bool {
        self.desk.effect.is_some()
            || self.job.is_some()
            || self.pending.is_some()
            || self.export_open
            || self.help
            || self.patterns_open
            || self.error.is_some()
    }
    fn notify(&mut self, ctx: &Context, s: String) {
        self.status = Some((s, ctx.input(|i| i.time) + 4.));
        ctx.request_repaint_after(std::time::Duration::from_secs(4));
    }
    fn pick(&mut self, j: Job) {
        let mut dlg = FileDialog::new().as_modal(true).allow_file_overwrite(true);
        let dir = self
            .directory
            .clone()
            .or_else(|| {
                self.ed
                    .file
                    .as_ref()
                    .and_then(|f| f.parent())
                    .map(Path::to_owned)
            })
            .filter(|d| !d.as_os_str().is_empty())
            .or_else(|| {
                std::env::home_dir().map(|p| {
                    let documents = p.join("Documents");
                    if documents.is_dir() {
                        documents
                    } else {
                        p
                    }
                })
            });
        if let Some(dir) = dir {
            dlg = dlg.initial_directory(dir);
        }
        if j == Job::Trace {
            dlg = dlg
                .add_file_filter_extensions(
                    "Image",
                    vec!["png", "jpg", "jpeg", "PNG", "JPG", "JPEG"],
                )
                .default_file_filter("Image");
            dlg.pick_file();
        } else if j == Job::Open {
            dlg = dlg
                .add_file_filter_extensions("Knotter", vec!["knot", "KNOT"])
                .default_file_filter("Knotter");
            dlg.pick_file();
        } else {
            let (label, ext) = match j {
                Job::Png => ("PNG image", "png"),
                Job::Svg => ("SVG drawing", "svg"),
                Job::Eps => ("EPS drawing", "eps"),
                _ => ("Knotter project", "knot"),
            };
            let stem = self
                .ed
                .file
                .as_deref()
                .and_then(|f| f.file_stem())
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled");
            let suffix = if j == Job::Svg && self.output.outlined {
                "-outlined"
            } else {
                ""
            };
            dlg = dlg
                .default_file_name(&format!("{stem}{suffix}.{ext}"))
                .add_save_extension(label, ext)
                .default_save_extension(label);
            dlg.save_file();
        }
        self.file_dialog = dlg;
        self.job = Some(j);
    }
    fn command(&mut self, ctx: &Context, cmd: Command) {
        if self.ed.dirty {
            self.pending = Some(cmd)
        } else {
            self.execute(ctx, cmd)
        }
    }
    fn execute(&mut self, ctx: &Context, cmd: Command) {
        self.canvas.cancel();
        match cmd {
            Command::New => {
                self.ed.load(Graph::default(), None);
                self.canvas.trace = None;
            }
            Command::Example => match format::parse(include_str!("../examples/fourfold.knot")) {
                Ok(g) => {
                    self.ed.load(g, None);
                    self.ed.tool(Tool::Mirror);
                    self.canvas.trace = None;
                    self.notify(
                        ctx,
                        "Fourfold example · Choose Save As to keep your own copy.".into(),
                    );
                }
                Err(msg) => self.error = Some(msg),
            },
            Command::Open => self.pick(Job::Open),
            Command::Load(path) => {
                if let Err(e) = self.process(ctx, Job::Open, path) {
                    self.error = Some(e)
                }
            }
            Command::Close => {
                self.closing = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
    fn process(&mut self, ctx: &Context, job: Job, p: PathBuf) -> Res<()> {
        let name = p
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        self.directory = p.parent().map(Path::to_owned);
        match job {
            Job::Trace => {
                self.canvas.trace = Some(crate::trace::Trace::open(ctx, &p, &self.ed)?);
                self.notify(
                    ctx,
                    "Tracing image added. Adjust it in View → Dialogs → Background.".into(),
                );
            }
            Job::Open => {
                let g = format::load(&p)?;
                self.ed.load(g, Some(p));
                self.canvas.trace = None;
                self.notify(ctx, format!("Opened {name}"));
            }
            Job::Save => {
                if !p
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("knot"))
                {
                    return Err("Use a .knot filename for your project.".into());
                }
                format::save(&p, &self.ed.g)?;
                self.ed.mark_saved(p);
                self.notify(ctx, format!("Saved {name}"));
                if let Some(cmd) = self.after_save.take() {
                    self.execute(ctx, cmd)
                }
            }
            Job::Png | Job::Svg | Job::Eps => {
                let ext = match job {
                    Job::Png => "png",
                    Job::Svg => "svg",
                    _ => "eps",
                };
                if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case(ext)) {
                    return Err(format!("Use a .{ext} filename."));
                }
                render::export(&p, &self.ed.g, self.output)?;
                self.notify(ctx, format!("Exported {name}"));
            }
        }
        Ok(())
    }
    fn save(&mut self, ctx: &Context, as_copy: bool) {
        if !as_copy {
            if let Some(file) = self.ed.file.clone() {
                if let Err(e) = self.process(ctx, Job::Save, file) {
                    self.error = Some(e);
                    self.after_save = None;
                }
                return;
            }
        }
        self.pick(Job::Save)
    }
    fn keys(&mut self, ctx: &Context) {
        if let Some(path) = ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
        {
            if path.extension().is_some_and(|ext| {
                ["png", "jpg", "jpeg"]
                    .iter()
                    .any(|suffix| ext.eq_ignore_ascii_case(suffix))
            }) {
                if let Err(e) = self.process(ctx, Job::Trace, path) {
                    self.error = Some(e)
                }
            } else {
                self.command(ctx, Command::Load(path));
            }
            return;
        }
        if ctx.wants_keyboard_input() || ctx.memory(|m| m.any_popup_open()) {
            return;
        }
        let hit = |k| ctx.input(|i| i.key_pressed(k));
        let mods = ctx.input(|i| i.modifiers);
        if hit(Key::Escape) {
            self.canvas.cancel();
            self.ed.mirror.picking = false;
            self.ed.deselect();
        }
        if hit(Key::F1) {
            self.help = true
        }
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        if mods.alt && mods.shift {
            if hit(Key::E) {
                self.ed.tool(Tool::Select);
            }
            if hit(Key::L) {
                self.ed.tool(Tool::Draw);
            }
            return;
        }
        if mods.command {
            if hit(Key::W) {
                self.command(ctx, Command::New);
            }
            if hit(Key::M) {
                self.error = self.ed.merge_selected().err();
            }
            if hit(Key::L) {
                self.ed.select_connected();
            }
            if hit(Key::S) {
                self.save(ctx, mods.shift)
            }
            if hit(Key::O) {
                self.command(ctx, Command::Open)
            }
            if hit(Key::N) {
                self.command(ctx, Command::New)
            }
            if hit(Key::Z) {
                self.ed.undo(mods.shift)
            }
            if hit(Key::Y) {
                self.ed.undo(true)
            }
            if hit(Key::A) {
                self.ed.select_all()
            }
            if hit(Key::E) {
                self.export_open = true
            }
            if hit(Key::D) {
                self.ed.copy();
                self.error = self.ed.paste().err();
            }
        } else {
            for (key, tool) in [
                (Key::V, Tool::Select),
                (Key::D, Tool::Draw),
                (Key::M, Tool::Mirror),
                (Key::T, Tool::Toggle),
                (Key::C, Tool::Crossing),
                (Key::H, Tool::Pan),
                (Key::E, Tool::Erase),
            ] {
                if hit(key) {
                    self.ed.tool(tool)
                }
            }
            if hit(Key::I) {
                self.patterns_open = true
            }
            if hit(Key::F) && self.ed.selected.len() >= 2 {
                self.error = self.ed.link_selected(true).err();
            } else if hit(Key::F) || hit(Key::Home) {
                self.ed.fit = true;
            }
            if hit(Key::F5) {
                self.ed.changed();
                self.notify(ctx, "Knot path refreshed.".into());
            }
            if hit(Key::Num0) {
                self.ed.center = Point::ZERO;
                self.ed.zoom = 1.;
                self.ed.fit = false;
            }
            if hit(Key::Num1) {
                self.ed.zoom = 1.;
            }
            if hit(Key::Plus) || hit(Key::Equals) {
                self.ed.zoom = (self.ed.zoom * 1.25).min(32.);
            }
            if hit(Key::Minus) {
                self.ed.zoom = (self.ed.zoom * 0.8).max(0.00001);
            }
            if hit(Key::G) {
                self.ed.view.grid.visible = !self.ed.view.grid.visible
            }
            if hit(Key::S) {
                self.ed.view.grid.snap = !self.ed.view.grid.snap
            }
            if hit(Key::P) {
                self.preview()
            }
            if hit(Key::Delete) || hit(Key::Backspace) {
                self.ed.remove()
            }
            for (k, d) in [
                (Key::ArrowLeft, vec2(-1., 0.)),
                (Key::ArrowRight, vec2(1., 0.)),
                (Key::ArrowUp, vec2(0., -1.)),
                (Key::ArrowDown, vec2(0., 1.)),
            ] {
                if hit(k) {
                    self.ed.transform(
                        0.,
                        Point::splat(1.),
                        if mods.shift || self.ed.view.grid.snap {
                            self.ed.view.grid.nudge(d, self.ed.zoom)
                        } else {
                            d
                        },
                    )
                }
            }
        }
        let (copy, cut, paste) = ctx.input(|i| {
            (
                i.events.iter().any(|e| matches!(e, Event::Copy)),
                i.events.iter().any(|e| matches!(e, Event::Cut)),
                i.events.iter().any(|e| matches!(e, Event::Paste(_))),
            )
        });
        if copy || cut || mods.command && (hit(Key::C) || hit(Key::X)) {
            self.ed.copy();
            if cut || hit(Key::X) {
                self.ed.remove()
            }
        }
        if paste || mods.command && hit(Key::V) {
            self.error = self.ed.paste().err();
        }
    }
    fn preview(&mut self) {
        self.ed.overlay = !self.ed.overlay;
        self.ed.deselect();
        self.canvas.cancel();
    }
    fn title(&self) -> String {
        let title = self
            .ed
            .file
            .as_deref()
            .and_then(Path::file_name)
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled");
        format!(
            "{}{}  ·  Knotter RS",
            if self.ed.dirty { "* " } else { "" },
            title
        )
    }
    fn mirror_bar(&mut self, ctx: &Context, enabled: bool) {
        if !(self.ed.overlay && self.ed.tool == Tool::Mirror) {
            return;
        }
        let bar = TopBottomPanel::top("mirror_controls")
            .exact_height(46.)
            .frame(
                Frame::new()
                    .fill(ctx.style().visuals.faint_bg_color)
                    .inner_margin(Margin::symmetric(15, 7)),
            );
        bar.show(ctx, |ui| {
            if !enabled {
                ui.disable();
            }
            let before = self.ed.mirror;
            ui.horizontal_centered(|ui| mirror_controls(ui, &mut self.ed.mirror, self.ed.center));
            if self.ed.mirror != before {
                self.ed.deselect();
            }
        });
    }
    fn status(&mut self, ctx: &Context) {
        TopBottomPanel::bottom("status")
            .exact_height(32.)
            .frame(
                Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(Margin::symmetric(14, 3)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let e = &self.ed;
                    let label = format!(
                        "{} nodes    {} edges    {} loops",
                        e.g.nodes.len(),
                        e.g.edges.len(),
                        e.w.paths.len()
                    );
                    ui.label(
                        RichText::new(label)
                            .size(13.)
                            .color(ui.visuals().hyperlink_color)
                            .strong(),
                    );
                    ui.separator();
                    let msg = match &self.status {
                        Some((msg, end)) if ctx.input(|i| i.time) < *end => msg.clone(),
                        _ if e.overlay && e.tool == Tool::Mirror && e.mirror.picking => {
                            "Click the canvas to place the mirror center. Esc cancels.".into()
                        }
                        _ if !e.overlay => {
                            "Click the canvas to edit the graph. Scroll to zoom.".into()
                        }
                        _ => Tool::TOOLS
                            .iter()
                            .find(|(t, _, _)| *t == e.tool)
                            .unwrap()
                            .2
                            .into(),
                    };
                    ui.add(Label::new(RichText::new(msg).color(muted(ui)).size(13.)).truncate());
                });
            });
    }
    fn dialogs(&mut self, ctx: &Context) {
        if let Some(job) = self.job {
            // The file picker subtracts one item gap when sizing the filename
            // editor, then adds two 4-point margins. Our normal 6-point gap
            // otherwise widens the window by 2 points on every frame.
            let style = ctx.style();
            ctx.style_mut(|s| s.spacing.item_spacing.x = 10.);
            self.file_dialog.config_mut().max_size =
                Some((ctx.screen_rect().size() - vec2(96., 188.)).max(vec2(480., 220.)));
            self.file_dialog.update(ctx);
            ctx.set_style(style);
            if let Some(p) = self.file_dialog.take_picked() {
                self.job = None;
                if let Err(e) = self.process(ctx, job, p) {
                    self.error = Some(e);
                    self.after_save = None;
                }
            } else if matches!(
                self.file_dialog.state(),
                DialogState::Closed | DialogState::Cancelled
            ) {
                self.job = None;
                self.after_save = None;
            }
            return;
        }
        if let Some(msg) = self.error.clone() {
            let modal = Modal::new("error".into()).show(ctx, |ui| {
                ui.set_width(380.);
                ui.heading("Knotter RS");
                ui.label(msg);
                primary(ui, "OK").clicked()
            });
            if modal.should_close() || modal.inner {
                self.error = None
            }
        } else if self.pending.is_some() {
            let modal = Modal::new("unsaved".into()).show(ctx, |ui| {
                ui.set_width(354.);
                ui.heading("Save your changes?");
                ui.label("Your latest edits have not been saved.");
                ui.horizontal(|ui| {
                    if primary(ui, "Save").clicked() {
                        self.after_save = self.pending.take();
                        self.save(ctx, false)
                    }
                    if ui.button("Discard").clicked() {
                        if let Some(cmd) = self.pending.take() {
                            self.execute(ctx, cmd)
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        self.pending = None
                    }
                });
            });
            if modal.should_close() {
                self.pending = None
            }
        } else if self.patterns_open {
            if let Some((g, replace)) =
                self.patterns
                    .show(ctx, self.ed.g.nodes.is_empty(), &mut self.patterns_open)
            {
                self.error = self.ed.insert(g, replace).err();
                if self.error.is_none() && replace {
                    self.ed.select_all();
                }
            }
        } else if self.export_open {
            let resp = Modal::new("export".into()).show(ctx, |ui| {
                ui.set_width(436.);
                ui.heading("Export artwork");
                ui.add_space(5.);
                ui.checkbox(&mut self.output.white, "White background");
                ui.checkbox(&mut self.output.graph, "Include construction graph");
                ui.separator();
                section(ui, "VECTOR FORMATS");
                ui.checkbox(&mut self.output.outlined, "SVG stroke to path");
                let explanation = if self.output.outlined {
                    "SVG turns strands, borders and graph lines into filled paths."
                } else {
                    "SVG keeps editable strokes. Enable stroke to path for outlines."
                };
                ui.colored_label(muted(ui), explanation);
                ui.colored_label(
                    muted(ui),
                    "EPS uses filled paths and blends translucent colors with white.",
                );
                ui.separator();
                section(ui, "PNG OPTIONS");
                ui.checkbox(&mut self.output.aa, "Antialias edges");
                ui.add(
                    Slider::new(&mut self.output.scale, 0.1..=12.)
                        .text("Scale")
                        .suffix("×"),
                );
                let (x, y) = render::dimensions(&self.ed.w, &self.ed.g, self.output);
                let ok = x <= 32768 && y <= 32768 && x as u64 * y as u64 <= 48_000_000;
                ui.label(format!(
                    "{x} × {y} px  ·  {}",
                    if ok {
                        "PNG"
                    } else {
                        "Reduce scale to export PNG"
                    }
                ));
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.export_open = false;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if primary(ui, "Save SVG").clicked() {
                            self.export_open = false;
                            self.pick(Job::Svg)
                        }
                        if ui.button("Save EPS").clicked() {
                            self.export_open = false;
                            self.pick(Job::Eps)
                        }
                        if ui.add_enabled(ok, Button::new("Save PNG")).clicked() {
                            self.export_open = false;
                            self.pick(Job::Png)
                        }
                    });
                });
            });
            if resp.should_close() {
                self.export_open = false;
            }
        } else if self.help {
            let resp = Modal::new("help".into()).show(ctx, |ui| {
                ui.set_width(465.);
                ui.horizontal(|ui| {
                    ui.image((self.logo(ctx), vec2(44., 44.)));
                    ui.vertical(|ui| {
                        ui.heading(concat!("Knotter RS   ", env!("CARGO_PKG_VERSION")));
                        ui.label("Rust edition created by Paul Loboda");
                    });
                });
                let intro = "Each edge creates a crossing. Move a node to reshape the knot.";
                ui.label(intro);
                ui.separator();
                ScrollArea::vertical()
                    .max_height(ctx.screen_rect().height() * 0.55)
                    .show(ui, |ui| {
                        Grid::new("help-keys")
                            .spacing(vec2(18., 8.))
                            .show(ui, |ui| {
                                for (keys, what) in [
                                    ("D", "Draw a chain. Right-click or Esc to finish."),
                                    ("M", "Mirror or rotate a chain around a center."),
                                    ("T", "Toggle edges by clicking or dragging."),
                                    ("F / Ctrl+M", "Connect or merge selected nodes."),
                                    ("Ctrl+L", "Select connected nodes."),
                                    ("F5", "Rebuild the knot path."),
                                    ("V", "Select, drag a box or Shift-click more nodes."),
                                    ("Double-click", "Split an edge in Select mode."),
                                    ("Drag onto node", "Merge two nodes in Select mode."),
                                    ("C", "Cycle regular, inverted, wall and hole."),
                                    ("E / Delete", "Erase an item or delete the selection."),
                                    ("H / Space + drag", "Pan. Use the wheel to zoom."),
                                    ("P / Home / G / S", "Preview, fit, toggle grid or snap."),
                                    ("I / Ctrl+E", "Insert a pattern or export artwork."),
                                    ("Ctrl+A / Ctrl+D", "Select all or duplicate selection."),
                                    ("Ctrl+C, X, V", "Copy, cut and paste inside Knotter RS."),
                                    ("Ctrl+Z / Ctrl+Y", "Undo or redo."),
                                    ("Ctrl+N, O, S", "New, open or save a project."),
                                ] {
                                    ui.colored_label(ui.visuals().hyperlink_color, keys);
                                    ui.label(what);
                                    ui.end_row();
                                }
                            });
                    });
                ui.separator();
                ui.colored_label(
                    muted(ui),
                    "Based on Knotter by Mattia Basaglia. GPL v3 or later.",
                );
                primary(ui, "Close").clicked()
            });
            if resp.inner || resp.should_close() {
                self.help = false
            }
        }
    }
    fn trace_controls(&mut self, ui: &mut Ui) {
        if ui
            .button("Add tracing image…")
            .on_hover_text("PNG or JPEG. Use as a temporary drawing guide.")
            .clicked()
        {
            self.pick(Job::Trace)
        }
        if let Some(t) = self.canvas.trace.as_mut() {
            ui.weak("For tracing only. Excluded from saves and exports.");
            slider(ui, "Opacity", &mut t.opacity, 0.0..=1.);
            t.opacity = t.opacity.clamp(0., 1.);
            ui.horizontal(|ui| {
                ui.label("Width");
                ui.add(DragValue::new(&mut t.width).range(1.0..=1e6));
                if ui.button("Center").clicked() {
                    t.center = self.ed.center;
                }
            });
            ui.horizontal(|ui| {
                ui.label("X");
                ui.add(DragValue::new(&mut t.center.x).range(-1e7..=1e7));
                ui.label("Y");
                ui.add(DragValue::new(&mut t.center.y).range(-1e7..=1e7));
            });
            if ui.button("Remove image").clicked() {
                self.canvas.trace = None;
            }
        }
    }
    pub fn frame(&mut self, ctx: &Context) {
        let theme = Theme::from_dark_mode(self.ed.view.dark);
        if ctx.theme() != theme {
            ctx.set_theme(theme);
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing && self.ed.dirty {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if !self.modal() {
                self.command(ctx, Command::Close);
            }
        }
        if !self.modal() {
            self.keys(ctx)
        }
        let enabled = !self.modal();
        self.header(ctx, enabled);
        self.mirror_bar(ctx, enabled);
        self.status(ctx);
        self.left_bar(ctx, enabled);
        if self.desk.bars[3] {
            SidePanel::right("inspector")
                .exact_width(288.)
                .resizable(false)
                .frame(
                    Frame::new()
                        .inner_margin(Margin::symmetric(14, 14))
                        .fill(ctx.style().visuals.panel_fill),
                )
                .show(ctx, |ui| {
                    if !enabled {
                        ui.disable()
                    }
                    grid_controls(ui, &mut self.ed);
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            inspector(ui, &mut self.ed);
                            self.trace_controls(ui);
                            ui.add_space(12.);
                        });
                });
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let enabled = enabled && !self.modal();
            if let Some(msg) = self.canvas.show(ui, &mut self.ed, enabled) {
                self.error = Some(msg)
            }
        });
        self.panels(ctx);
        self.dialogs(ctx);
        if !ctx.input(|i| i.pointer.any_down()) {
            self.ed.finish_gesture();
            self.store_preferences(ctx);
        }
        let title = self.title();
        if title != self.last_title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.last_title = title;
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.frame(ctx)
    }
}

#[cfg(test)]
mod dialog_tests {
    use super::*;
    #[test]
    fn export_preview() {
        let mut app = App::new(None);
        app.export_open = true;
        app.output.outlined = true;
        crate::ui_preview::capture(&mut app, "export", vec2(890., 560.), None);
        let mut app = App::new(None);
        app.directory = Some(std::env::current_dir().unwrap().join("examples"));
        app.pick(Job::Save);
        crate::ui_preview::capture(&mut app, "picker", vec2(890., 560.), None);
    }
    #[test]
    fn save_dialog_submits_real_files() {
        let dir = std::env::temp_dir().join(format!("knotter-rs-dialog-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (job, name) in [
            (Job::Save, "Untitled.knot"),
            (Job::Svg, "Untitled-outlined.svg"),
            (Job::Eps, "Untitled.eps"),
        ] {
            let ctx = Context::default();
            crate::inspector::setup(&ctx);
            let mut app = App::new(None);
            app.output.outlined = true;
            app.directory = Some(dir.clone());
            app.pick(job);
            let size = vec2(890., 560.);
            for _ in 0..8 {
                crate::tests::frame(&ctx, &mut app, vec![], size);
            }
            let events = vec![
                crate::tests::key(Key::Enter, true),
                crate::tests::key(Key::Enter, false),
            ];
            crate::tests::frame(&ctx, &mut app, events, size);
            crate::tests::frame(&ctx, &mut app, vec![], size);
            assert!(app.error.is_none(), "{:?}", app.error);
            assert!(app.job.is_none(), "Still open after submitting {name}");
            let path = dir.join(name);
            assert!(path.exists(), "Missing {name}");
            if job == Job::Save {
                assert_eq!(crate::format::load(&path).unwrap(), app.ed.g);
            }
            if job == Job::Svg {
                assert!(!std::fs::read_to_string(&path).unwrap().contains("stroke="));
            }
            if job == Job::Eps {
                assert!(std::fs::read_to_string(&path)
                    .unwrap()
                    .starts_with("%!PS-Adobe-3.0 EPSF-3.0"));
            }
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn file_picker_stays_within_window() {
        for job in [
            Job::Save,
            Job::Svg,
            Job::Png,
            Job::Eps,
            Job::Open,
            Job::Trace,
        ] {
            for (size, scale) in [
                (vec2(1250., 820.), 1.),
                (vec2(890., 560.), 1.25),
                (vec2(1000., 680.), 1.5),
            ] {
                let ctx = Context::default();
                crate::inspector::setup(&ctx);
                ctx.set_pixels_per_point(scale);
                let mut app = App::new(None);
                app.directory = Some(std::env::current_dir().unwrap().join("examples"));
                app.pick(job);
                let id = app.file_dialog.get_window_id();
                let mut initial = None;
                for i in 0..65 {
                    crate::tests::frame(&ctx, &mut app, vec![], size);
                    let rect = ctx.memory(|m| m.area_rect(id)).unwrap();
                    if i > 5 {
                        let first = *initial.get_or_insert(rect.size());
                        assert!(
                            (rect.size() - first).abs().max_elem() < 1.1,
                            "{rect:?} vs {first:?}"
                        );
                        assert!(
                            Rect::from_min_size(Pos2::ZERO, size)
                                .expand(1.)
                                .contains_rect(rect),
                            "{rect:?} at {size:?}"
                        );
                    }
                    assert_eq!(ctx.style().spacing.item_spacing.x, 6.);
                }
            }
        }
    }
}
