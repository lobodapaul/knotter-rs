// SPDX-License-Identifier: GPL-3.0-or-later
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
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq)]
enum Job {
    Trace,
    Open,
    Save,
    Png,
    Svg,
}
enum Command {
    New,
    Open,
    Load(PathBuf),
    Close,
}
pub struct App {
    pub ed: Editor,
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
        self.job.is_some()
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
                _ => ("Knotter project", "knot"),
            };
            let stem = self
                .ed
                .file
                .as_deref()
                .and_then(|f| f.file_stem())
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled");
            dlg = dlg
                .default_file_name(&format!("{stem}.{ext}"))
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
                self.notify(ctx, "Tracing image added. Adjust it under Canvas.".into());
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
            Job::Png | Job::Svg => {
                let ext = if job == Job::Png { "png" } else { "svg" };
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
            self.ed.deselect();
        }
        if hit(Key::F1) {
            self.help = true
        }
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        if mods.command {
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
            if hit(Key::F) {
                self.ed.fit = true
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
    fn header(&mut self, ctx: &Context, enabled: bool) {
        TopBottomPanel::top("header")
            .exact_height(55.)
            .frame(
                Frame::new()
                    .inner_margin(Margin::symmetric(16, 9))
                    .fill(if self.ed.view.dark {
                        Color32::from_rgb(13, 21, 29)
                    } else {
                        DARK
                    }),
            )
            .show(ctx, |ui| {
                if !enabled {
                    ui.disable()
                }
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    ui.image((self.logo(ctx), vec2(36., 36.)));
                    let (title, _) = ui.allocate_exact_size(vec2(112., 37.), Sense::hover());
                    ui.painter().text(
                        title.left_top() - vec2(0., 2.),
                        Align2::LEFT_TOP,
                        "Knotter RS",
                        FontId::proportional(20.),
                        Color32::WHITE,
                    );
                    ui.painter().text(
                        title.left_bottom(),
                        Align2::LEFT_BOTTOM,
                        "by Paul Loboda",
                        FontId::proportional(12.),
                        Color32::from_rgb(161, 222, 206),
                    );
                    if ui.available_width() < 770. {
                        ui.spacing_mut().button_padding.x = 6.;
                        ui.spacing_mut().item_spacing.x = 4.;
                    }
                    let top = |ui: &mut Ui, label: &str, enabled: bool| {
                        ui.add_enabled(
                            enabled,
                            Button::new(RichText::new(label).color(Color32::WHITE))
                                .fill(Color32::from_rgb(48, 71, 80))
                                .corner_radius(5),
                        )
                    };
                    if top(ui, "New", true).on_hover_text("Ctrl+N").clicked() {
                        self.command(ctx, Command::New)
                    }
                    if top(ui, "Open", true).on_hover_text("Ctrl+O").clicked() {
                        self.command(ctx, Command::Open)
                    }
                    if top(ui, "Save", true).on_hover_text("Ctrl+S").clicked() {
                        self.save(ctx, false)
                    }
                    if top(ui, "Save as…", true)
                        .on_hover_text("Ctrl+Shift+S")
                        .clicked()
                    {
                        self.save(ctx, true)
                    }
                    ui.add_space(8.);
                    let (undo, redo) = self.ed.history();
                    if top(ui, "Undo", undo).on_hover_text("Ctrl+Z").clicked() {
                        self.ed.undo(false)
                    }
                    if top(ui, "Redo", redo).on_hover_text("Ctrl+Y").clicked() {
                        self.ed.undo(true)
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if top(ui, "?", true)
                            .on_hover_text("Help and shortcuts  ·  F1")
                            .clicked()
                        {
                            self.help = true
                        }
                        if ui
                            .add(
                                Button::new(RichText::new("Export…").color(DARK).strong())
                                    .fill(Color32::from_rgb(139, 225, 198))
                                    .min_size(vec2(85., 31.)),
                            )
                            .on_hover_text("SVG or PNG  ·  Ctrl+E")
                            .clicked()
                        {
                            self.export_open = true
                        }
                        if top(ui, "+  Pattern", true)
                            .on_hover_text("Generate knotwork or lettering  ·  I")
                            .clicked()
                        {
                            self.patterns_open = true
                        }
                        let next = if self.ed.view.dark {
                            "Light mode"
                        } else {
                            "Dark mode"
                        };
                        if top(ui, next, true)
                            .on_hover_text("Switch between dark and light themes")
                            .clicked()
                        {
                            self.ed.view.dark = !self.ed.view.dark;
                            ctx.request_repaint();
                        }
                    });
                });
            });
        TopBottomPanel::top("tools")
            .exact_height(48.)
            .frame(
                Frame::new()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(Margin::symmetric(15, 8)),
            )
            .show(ctx, |ui| {
                if !enabled {
                    ui.disable()
                }
                ui.horizontal_centered(|ui| {
                    for (t, title, hint) in Tool::TOOLS {
                        let current = self.ed.overlay && self.ed.tool == t;
                        if ui
                            .add(
                                Button::new(RichText::new(title).color(if current {
                                    Color32::WHITE
                                } else {
                                    ui.visuals().text_color()
                                }))
                                .fill(if current {
                                    ACCENT
                                } else {
                                    ui.visuals().widgets.inactive.weak_bg_fill
                                }),
                            )
                            .on_hover_text(hint)
                            .clicked()
                        {
                            self.ed.tool(t)
                        }
                    }
                    ui.separator();
                    if ui
                        .selectable_label(!self.ed.overlay, "Preview")
                        .on_hover_text("Hide or show graph  ·  P")
                        .clicked()
                    {
                        self.preview()
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .button("Fit")
                            .on_hover_text("Fit to window  ·  F")
                            .clicked()
                        {
                            self.ed.fit = true
                        }
                        if ui.small_button("+").clicked() {
                            self.ed.zoom = (self.ed.zoom * 1.25).min(32.)
                        }
                        if ui
                            .button(format!("{:.0}%", self.ed.zoom * 100.))
                            .on_hover_text("Actual size")
                            .clicked()
                        {
                            self.ed.zoom = 1.
                        }
                        if ui.small_button("−").clicked() {
                            self.ed.zoom = (self.ed.zoom * 0.8).max(0.00001)
                        }
                        ui.add_space(6.);
                        ui.checkbox(&mut self.ed.view.grid.snap, "Snap")
                            .on_hover_text("Snap to grid  ·  S");
                        ui.checkbox(&mut self.ed.view.grid.visible, "Grid")
                            .on_hover_text("Show grid  ·  G");
                        if self.ed.view.dark {
                            ui.checkbox(&mut self.ed.view.light_canvas, "Light canvas")
                                .on_hover_text(
                                "Use light paper for dark designs. Export colors stay the same.",
                            );
                        }
                    });
                });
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
            self.file_dialog.update(ctx);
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
            }
        } else if self.export_open {
            let resp = Modal::new("export".into()).show(ctx, |ui| {
                ui.set_width(380.);
                ui.heading("Export artwork");
                ui.add_space(5.);
                ui.checkbox(&mut self.output.white, "White background");
                ui.checkbox(&mut self.output.graph, "Include construction graph");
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
                ui.weak("SVG preserves editable curves at any scale.");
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
                                    ("V", "Select, drag a box or Shift-click more nodes."),
                                    ("Double-click", "Split an edge in Select mode."),
                                    ("Drag onto node", "Merge two nodes in Select mode."),
                                    ("C", "Cycle regular, inverted, wall and hole."),
                                    ("E / Delete", "Erase an item or delete the selection."),
                                    ("H / Space + drag", "Pan. Use the wheel to zoom."),
                                    ("P / F / G / S", "Preview, fit, toggle grid or snap."),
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
        self.status(ctx);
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
                        ui.add_space(12.);
                    });
            });
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let enabled = enabled && !self.modal();
            if let Some(msg) = self.canvas.show(ui, &mut self.ed, enabled) {
                self.error = Some(msg)
            }
        });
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
