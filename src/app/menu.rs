// SPDX-License-Identifier: GPL-3.0-or-later
use super::{icons::Icon, muted, App, Command, Editor, Job, Point, Res, Tool, ACCENT, DARK};
use crate::{
    actions::{Effect, Options},
    patterns::Pattern,
};
use eframe::egui::{
    self, vec2, Align, Align2, Button, Color32, Context, FontId, Frame, Layout, Margin, RichText,
    Sense, SidePanel, TopBottomPanel, Ui, Vec2,
};
use Icon as I;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Panel {
    Edges,
    Nodes,
    Appearance,
    Border,
    Style,
    Background,
    Grid,
    History,
    Console,
    Settings,
    Plugins,
    Transform,
}
impl Panel {
    const DIALOGS: [Self; 9] = [
        Self::Edges,
        Self::Nodes,
        Self::Appearance,
        Self::Border,
        Self::Style,
        Self::Background,
        Self::Grid,
        Self::History,
        Self::Console,
    ];
    pub fn title(self) -> (Icon, &'static str) {
        match self {
            Self::Edges => (I::Crossing, "Selected Edges"),
            Self::Nodes => (I::Cusp, "Selected Nodes"),
            Self::Appearance => (I::Paint, "Appearance"),
            Self::Border => (I::Border, "Border"),
            Self::Style => (I::Cusp, "Default Style"),
            Self::Background => (I::Background, "Background"),
            Self::Grid => (I::Grid, "Configure Grid"),
            Self::History => (I::History, "Action History"),
            Self::Console => (I::Console, "Script Console"),
            Self::Settings => (I::Config, "Preferences"),
            Self::Plugins => (I::Plugin, "Configure Plugins"),
            Self::Transform => (I::Scale, "Transform Selection"),
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Act {
    New,
    Example,
    Open,
    Save,
    SaveAs,
    Export,
    Close,
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    All,
    Clear,
    ZoomIn,
    ZoomOut,
    Actual,
    Reset,
    Fit,
    Display,
    Connect,
    Disconnect,
    Merge,
    Delete,
    Linked,
    FlipX,
    FlipY,
    Rotate,
    Scale,
    Grid,
    Snap,
    Refresh,
    Manual,
    Bugs,
    About,
    Shortcuts,
    Trace,
    Mode(Tool),
    Show(Panel),
    Insert(Pattern),
    Run(Effect),
    External(usize),
    Bar(usize),
    Theme,
}
use Act::*;
const FILE: &[Act] = &[New, Open, Example, Save, SaveAs, Export, Trace, Close, Exit];
const EDIT: &[Act] = &[
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    All,
    Clear,
    Show(Panel::Settings),
];
const NODES: &[Act] = &[
    Connect, Disconnect, Merge, Delete, Linked, FlipX, FlipY, Rotate, Scale,
];
const TOOLS: &[Act] = &[
    Mode(Tool::Select),
    Mode(Tool::Draw),
    Mode(Tool::Toggle),
    Mode(Tool::Mirror),
    Mode(Tool::Crossing),
    Mode(Tool::Pan),
    Mode(Tool::Erase),
    Refresh,
];
const QUICK: &[Act] = &[
    New, Open, Save, SaveAs, Export, Undo, Redo, Cut, Copy, Paste,
];
const HELP: &[Act] = &[Shortcuts, Manual, Bugs, About];
impl Act {
    fn details(self) -> (Icon, &'static str, &'static str) {
        match self {
            Example => (I::Mirror, "Fourfold example", ""),
            New => (I::New, "New", "Ctrl+N"),
            Open => (I::Open, "Open…", "Ctrl+O"),
            Save => (I::Save, "Save", "Ctrl+S"),
            SaveAs => (I::SaveAs, "Save As…", "Ctrl+Shift+S"),
            Export => (I::Export, "Export…", "Ctrl+E"),
            Trace => (I::Background, "Add tracing image…", ""),
            Close => (I::Close, "Close drawing", "Ctrl+W"),
            Exit => (I::Close, "Exit", "Alt+F4"),
            Undo => (I::Undo, "Undo", "Ctrl+Z"),
            Redo => (I::Redo, "Redo", "Ctrl+Y"),
            Cut => (I::Cut, "Cut", "Ctrl+X"),
            Copy => (I::Copy, "Copy", "Ctrl+C"),
            Paste => (I::Paste, "Paste", "Ctrl+V"),
            All => (I::SelectAll, "Select All", "Ctrl+A"),
            Clear => (I::Close, "Deselect", "Esc"),
            ZoomIn => (I::ZoomIn, "Zoom In", "+"),
            ZoomOut => (I::ZoomOut, "Zoom Out", "−"),
            Actual => (I::Reset, "Reset Zoom", "1"),
            Reset => (I::Reset, "Reset View", "0"),
            Fit => (I::Fit, "Fit View", "Home"),
            Display => (I::Graph, "Display Graph", "P"),
            Connect => (I::Connect, "Connect", "F"),
            Disconnect => (I::Disconnect, "Disconnect", ""),
            Merge => (I::Merge, "Merge", "Ctrl+M"),
            Delete => (I::Delete, "Erase", "Del"),
            Linked => (I::Linked, "Select Connected", "Ctrl+L"),
            FlipX => (I::FlipX, "Horizontal Flip", ""),
            FlipY => (I::FlipY, "Vertical Flip", ""),
            Rotate => (I::Rotate, "Rotate", ""),
            Scale => (I::Scale, "Scale", ""),
            Grid => (I::Grid, "Enable Grid", "G"),
            Snap => (I::Magnet, "Snap to Grid", "S"),
            Refresh => (I::Refresh, "Refresh Path", "F5"),
            Manual => (I::Help, "Manual", ""),
            Bugs => (I::External, "Report Bugs", ""),
            Shortcuts => (I::Help, "Keyboard Shortcuts", "F1"),
            About => (I::Info, "About Knotter RS", ""),
            Theme => (I::Eye, "Dark mode", ""),
            Show(p) => {
                let (icon, label) = p.title();
                (icon, label, "")
            }
            Bar(i) => (
                I::Panel,
                [
                    "Main toolbar",
                    "Drawing tools",
                    "Transform tools",
                    "Inspector",
                ][i],
                "",
            ),
            Mode(t) => match t {
                Tool::Select => (I::Select, "Select", "Alt+Shift+E"),
                Tool::Draw => (I::Chain, "Edge Chain", "Alt+Shift+L"),
                Tool::Toggle => (I::Toggle, "Toggle Edges", "T"),
                Tool::Mirror => (I::Mirror, "Mirror", "M"),
                Tool::Crossing => (I::Crossing, "Crossing", "C"),
                Tool::Pan => (I::Pan, "Pan", "H"),
                Tool::Erase => (I::Erase, "Eraser", "E"),
            },
            Insert(p) => match p {
                Pattern::Lattice => (I::Grid, "Insert Lattice", ""),
                Pattern::Polygon => (I::Polygon, "Insert Polygon", ""),
                Pattern::Spiral => (I::Spiral, "Spiral", ""),
                Pattern::Star => (I::Star, "Star", ""),
                Pattern::Text => (I::Text, "Insert Text", ""),
                Pattern::Ring => (I::Frame, "Ring", ""),
            },
            Run(kind) => (
                match kind {
                    Effect::Frame => I::Frame,
                    Effect::Fill => I::Fill,
                    Effect::Mirror => I::Mirror,
                    Effect::Random => I::Random,
                    Effect::Duplicates => I::Dedupe,
                },
                kind.name(),
                "",
            ),
            External(i) => (
                I::External,
                ["Open in Inkscape", "Open in GIMP", "Other program…"][i],
                "",
            ),
        }
    }
    fn checked(self, app: &App) -> bool {
        match self {
            Display => app.ed.overlay,
            Grid => app.ed.view.grid.visible,
            Snap => app.ed.view.grid.snap,
            Theme => app.ed.view.dark,
            Show(p) => app.desk.panel == Some(p),
            Bar(i) => app.desk.bars[i],
            Mode(t) => app.ed.overlay && app.ed.tool == t,
            _ => false,
        }
    }
    fn available(self, ed: &Editor) -> bool {
        let n = ed.selected.len();
        match self {
            Undo => ed.history().0,
            Redo => ed.history().1,
            Connect | Disconnect | Merge | FlipX | FlipY | Rotate | Scale => n >= 2,
            Copy | Cut | Delete | Linked => n > 0 || ed.edge.is_some(),
            All => !ed.g.nodes.is_empty(),
            Paste => ed.has_clipboard(),
            _ => true,
        }
    }
}

fn icon_button(ui: &mut Ui, action: Act, app: &App, side: f32) -> bool {
    let (icon, title, key) = action.details();
    let enabled = action.available(&app.ed);
    let selected = action.checked(app);
    let (r, response) = ui.allocate_exact_size(
        Vec2::splat(side),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let bg = if selected {
        ACCENT
    } else if response.hovered() && enabled {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(r, 5., bg);
    icon.draw(ui, r.center(), (side - 6.).min(21.), enabled, selected);
    let tip = if !enabled
        && matches!(
            action,
            Connect | Disconnect | Merge | FlipX | FlipY | Rotate | Scale
        ) {
        format!("{title} · Select two or more nodes")
    } else if key.is_empty() {
        title.into()
    } else {
        format!("{title}   {key}")
    };
    response.clone().on_hover_text(tip);
    enabled && response.clicked()
}
fn row(ui: &mut Ui, app: &App, action: Act, out: &mut Option<Act>) {
    let (icon, label, key) = action.details();
    let enabled = action.available(&app.ed);
    let width = if key.is_empty() { 230. } else { 246. };
    let (r, resp) = ui.allocate_exact_size(
        vec2(width, 26.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let painter = ui.painter();
    if enabled && resp.hovered() {
        painter.rect_filled(r, 4., ui.visuals().widgets.hovered.weak_bg_fill);
    }
    icon.draw(ui, r.left_center() + vec2(13., 0.), 17., enabled, false);
    let fg = if enabled {
        ui.visuals().text_color()
    } else {
        muted(ui).gamma_multiply(0.7)
    };
    painter.text(
        r.left_center() + vec2(30., 0.),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.),
        fg,
    );
    if action.checked(app) {
        I::Check.draw(
            ui,
            r.right_center() - vec2(if key.is_empty() { 13. } else { 41. }, 0.),
            15.,
            true,
            false,
        );
    }
    painter.text(
        r.right_center() - vec2(8., 0.),
        Align2::RIGHT_CENTER,
        key,
        FontId::proportional(12.),
        muted(ui),
    );
    if enabled && resp.clicked() {
        *out = Some(action);
        ui.close_menu();
    }
}
fn rows(ui: &mut Ui, app: &App, actions: &[Act], out: &mut Option<Act>) {
    ui.spacing_mut().item_spacing.y = 2.;
    for &action in actions {
        if matches!(
            action,
            Save | Cut
                | All
                | Linked
                | FlipX
                | Rotate
                | Refresh
                | About
                | Close
                | Show(Panel::Plugins)
                | Show(Panel::Settings)
        ) {
            ui.separator();
        }
        row(ui, app, action, out);
    }
}
fn sub(ui: &mut Ui, icon: Icon, label: &str, add: impl FnOnce(&mut Ui)) {
    ui.set_min_width(228.);
    let menu = ui.menu_button(format!("         {label}"), add);
    icon.draw(
        ui,
        menu.response.rect.left_center() + vec2(13., 0.),
        17.,
        true,
        false,
    );
}
impl App {
    fn run_action(&mut self, ctx: &Context, act: Act) -> Res<()> {
        self.canvas.cancel();
        match act {
            Example => self.command(ctx, Command::Example),
            New | Close => self.command(ctx, Command::New),
            Open => self.command(ctx, Command::Open),
            Save | SaveAs => self.save(ctx, act == SaveAs),
            Export => self.export_open = true,
            Trace => self.pick(Job::Trace),
            Exit => self.command(ctx, Command::Close),
            Undo | Redo => self.ed.undo(act == Redo),
            Cut | Copy => {
                self.ed.copy();
                if act == Cut {
                    self.ed.remove();
                }
            }
            Paste => self.ed.paste()?,
            All => self.ed.select_all(),
            Clear => self.ed.deselect(),
            ZoomIn | ZoomOut => {
                self.ed.zoom =
                    (self.ed.zoom * if act == ZoomIn { 1.25 } else { 0.8 }).clamp(0.00001, 32.)
            }
            Actual => self.ed.zoom = 1.,
            Reset => {
                self.ed.zoom = 1.;
                self.ed.center = Point::ZERO;
                self.ed.fit = false;
            }
            Fit => self.ed.fit = true,
            Display => self.preview(),
            Grid => self.ed.view.grid.visible ^= true,
            Snap => self.ed.view.grid.snap ^= true,
            Theme => {
                self.ed.view.dark ^= true;
                ctx.request_repaint();
            }
            Connect | Disconnect => self.ed.link_selected(act == Connect)?,
            Merge => self.ed.merge_selected()?,
            Delete => self.ed.remove(),
            Linked => self.ed.select_connected(),
            FlipX | FlipY => self.ed.transform(
                0.,
                if act == FlipX {
                    vec2(-1., 1.)
                } else {
                    vec2(1., -1.)
                },
                Point::ZERO,
            ),
            Rotate | Scale => {
                self.ed.tool(Tool::Select);
                self.ed.rotate_handles = act == Rotate;
                self.desk.panel = Some(Panel::Transform);
            }
            Mode(t) => self.ed.tool(t),
            Refresh => {
                self.ed.changed();
                self.notify(ctx, "Knot path refreshed.".into());
            }
            Show(p) => {
                self.desk.panel = if self.desk.panel == Some(p) {
                    None
                } else {
                    Some(p)
                };
                if matches!(p, Panel::Nodes | Panel::Edges) {
                    self.ed.tool(Tool::Select);
                }
            }
            Bar(i) => self.desk.bars[i] ^= true,
            Insert(p) => {
                self.patterns.settings.kind = p;
                self.patterns_open = true;
            }
            Run(k) => self.desk.effect = Some((k, Options::new(k, self.ed.view.grid.step as f32))),
            External(i) => self.open_external(ctx, i)?,
            Manual | Bugs => {
                let url = if act == Manual {
                    "https://github.com/lobodapaul/knotter-rs#readme"
                } else {
                    "https://github.com/lobodapaul/knotter-rs/issues/new"
                };
                ctx.open_url(egui::OpenUrl::new_tab(url));
            }
            About | Shortcuts => self.help = true,
        }
        Ok(())
    }
    fn menus(&self, ui: &mut Ui, out: &mut Option<Act>) {
        ui.scope(|ui| {
            let widgets = &mut ui.visuals_mut().widgets;
            widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
            widgets.inactive.bg_stroke = egui::Stroke::NONE;
            for state in [&mut widgets.hovered, &mut widgets.active, &mut widgets.open] {
                state.weak_bg_fill = Color32::from_rgb(54, 81, 92);
                state.bg_stroke = egui::Stroke::NONE;
            }
            ui.spacing_mut().item_spacing.x = 2.;
            ui.spacing_mut().button_padding =
                vec2(if ui.available_width() < 800. { 5. } else { 9. }, 6.);
            for name in [
                "File", "Edit", "View", "Nodes", "Grid", "Tools", "Plugins", "Help",
            ] {
                ui.menu_button(RichText::new(name).color(Color32::WHITE), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    match name {
                        "File" => rows(ui, self, FILE, out),
                        "Edit" => rows(ui, self, EDIT, out),
                        "Nodes" => rows(ui, self, NODES, out),
                        "View" => {
                            sub(ui, I::Panel, "Toolbars", |ui| {
                                rows(ui, self, &[Bar(0), Bar(1), Bar(2), Bar(3)], out)
                            });
                            sub(ui, I::Panel, "Dialogs", |ui| {
                                rows(ui, self, &Panel::DIALOGS.map(Show), out)
                            });
                            sub(ui, I::ZoomIn, "Zoom", |ui| {
                                rows(ui, self, &[ZoomIn, ZoomOut, Actual], out)
                            });
                            ui.separator();
                            rows(ui, self, &[Reset, Fit, Display, Theme], out);
                        }
                        "Grid" => rows(ui, self, &[Grid, Snap, Show(Panel::Grid)], out),
                        "Tools" => rows(ui, self, TOOLS, out),
                        "Plugins" => {
                            if self.desk.plugins[0] {
                                sub(ui, I::Plugin, "Other", |ui| {
                                    rows(ui, self, &Effect::ALL.map(Run), out)
                                });
                            }
                            if self.desk.plugins[1] {
                                sub(ui, I::External, "External", |ui| {
                                    rows(ui, self, &[External(0), External(1), External(2)], out)
                                });
                            }
                            if self.desk.plugins[2] {
                                sub(ui, I::Play, "Insert", |ui| {
                                    rows(
                                        ui,
                                        self,
                                        &[
                                            Pattern::Lattice,
                                            Pattern::Polygon,
                                            Pattern::Spiral,
                                            Pattern::Star,
                                            Pattern::Text,
                                            Pattern::Ring,
                                        ]
                                        .map(Insert),
                                        out,
                                    )
                                });
                            }
                            rows(ui, self, &[Show(Panel::Plugins)], out);
                        }
                        _ => rows(ui, self, HELP, out),
                    }
                });
            }
        });
    }
    pub(super) fn header(&mut self, ctx: &Context, enabled: bool) {
        let mut out = None;
        TopBottomPanel::top("header")
            .exact_height(55.)
            .frame(
                Frame::new()
                    .inner_margin(Margin::symmetric(14, 9))
                    .fill(if self.ed.view.dark {
                        Color32::from_rgb(13, 21, 29)
                    } else {
                        DARK
                    }),
            )
            .show(ctx, |ui| {
                if !enabled {
                    ui.disable();
                }
                ui.horizontal_centered(|ui| {
                    ui.image((self.logo(ctx), vec2(36., 36.)));
                    let (r, _) = ui.allocate_exact_size(vec2(103., 37.), Sense::hover());
                    ui.painter().text(
                        r.left_top() - vec2(0., 2.),
                        Align2::LEFT_TOP,
                        "Knotter RS",
                        FontId::proportional(20.),
                        Color32::WHITE,
                    );
                    ui.painter().text(
                        r.left_bottom(),
                        Align2::LEFT_BOTTOM,
                        "by Paul Loboda",
                        FontId::proportional(12.),
                        Color32::from_rgb(161, 222, 206),
                    );
                    self.menus(ui, &mut out);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.available_width() < 290. {
                            ui.spacing_mut().button_padding.x = 6.;
                        }
                        let top = |ui: &mut Ui, name: &str| {
                            ui.add(
                                Button::new(RichText::new(name).color(Color32::WHITE))
                                    .fill(Color32::from_rgb(48, 71, 80))
                                    .corner_radius(5),
                            )
                        };
                        if ui
                            .add(
                                Button::new(RichText::new("Export…").color(DARK).strong())
                                    .fill(Color32::from_rgb(139, 225, 198))
                                    .min_size(vec2(80., 31.)),
                            )
                            .on_hover_text("SVG, EPS or PNG  ·  Ctrl+E")
                            .clicked()
                        {
                            out = Some(Export);
                        }
                        if top(ui, "+ Pattern")
                            .on_hover_text("New pattern  ·  I")
                            .clicked()
                        {
                            self.patterns_open = true;
                        }
                        if top(
                            ui,
                            if self.ed.view.dark {
                                "Light mode"
                            } else {
                                "Dark mode"
                            },
                        )
                        .clicked()
                        {
                            out = Some(Theme);
                        }
                    });
                });
            });
        if self.desk.bars[0] {
            TopBottomPanel::top("tools")
                .exact_height(48.)
                .frame(
                    Frame::new()
                        .fill(ctx.style().visuals.panel_fill)
                        .inner_margin(Margin::symmetric(10, 8)),
                )
                .show(ctx, |ui| {
                    if !enabled {
                        ui.disable();
                    }
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 3.;
                        for &a in QUICK {
                            if matches!(a, Undo | Cut) {
                                ui.separator();
                            }
                            if icon_button(ui, a, self, 29.) {
                                out = Some(a);
                            }
                        }
                        ui.separator();
                        if ui
                            .selectable_label(!self.ed.overlay, "Preview")
                            .on_hover_text("Show or hide the graph  ·  P")
                            .clicked()
                        {
                            out = Some(Display);
                        }
                        if ui.available_width() > 565. {
                            ui.add_space(10.);
                            ui.label(
                                RichText::new(if self.ed.overlay {
                                    Mode(self.ed.tool).details().1
                                } else {
                                    "Artwork"
                                })
                                .color(muted(ui)),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if icon_button(ui, Fit, self, 28.) {
                                out = Some(Fit);
                            }
                            if icon_button(ui, ZoomIn, self, 27.) {
                                out = Some(ZoomIn);
                            }
                            if ui
                                .button(format!("{:.0}%", self.ed.zoom * 100.))
                                .on_hover_text("Actual size")
                                .clicked()
                            {
                                out = Some(Actual);
                            }
                            if icon_button(ui, ZoomOut, self, 27.) {
                                out = Some(ZoomOut);
                            }
                            ui.separator();
                            ui.checkbox(&mut self.ed.view.grid.snap, "Snap")
                                .on_hover_text("Snap to grid  ·  S");
                            ui.checkbox(&mut self.ed.view.grid.visible, "Grid")
                                .on_hover_text("Show grid  ·  G");
                            if self.ed.view.dark {
                                ui.checkbox(&mut self.ed.view.light_canvas, "Light canvas")
                                    .on_hover_text("Use light paper for dark strands");
                            }
                        });
                    });
                });
        }
        if let Some(act) = out {
            self.dispatch(ctx, act);
        }
    }
    pub(super) fn left_bar(&mut self, ctx: &Context, enabled: bool) {
        let mut out = None;
        if self.desk.bars[1] || self.desk.bars[2] {
            SidePanel::left("drawing")
                .exact_width(44.)
                .resizable(false)
                .frame(
                    Frame::new()
                        .inner_margin(Margin::symmetric(4, 6))
                        .fill(ctx.style().visuals.panel_fill),
                )
                .show(ctx, |ui| {
                    if !enabled {
                        ui.disable();
                    }
                    let count = if self.desk.bars[1] { 12. } else { 0. }
                        + if self.desk.bars[2] { 4. } else { 0. };
                    let step = ((ui.available_height() - 20.) / count).clamp(20., 36.);
                    ui.spacing_mut().item_spacing.y = 0.;
                    ui.vertical_centered(|ui| {
                        for group in [&TOOLS[..7], &NODES[..5], &NODES[5..]] {
                            if !self.desk.bars[if group.first() == Some(&FlipX) { 2 } else { 1 }] {
                                continue;
                            }
                            for &a in group {
                                if icon_button(ui, a, self, step) {
                                    out = Some(a);
                                }
                            }
                            ui.add_space(2.);
                            ui.separator();
                        }
                    });
                });
        }
        if let Some(a) = out {
            self.dispatch(ctx, a);
        }
    }
    fn dispatch(&mut self, ctx: &Context, act: Act) {
        if let Err(e) = self.run_action(ctx, act) {
            self.error = Some(e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        inspector,
        tests::{frame, pointer},
    };
    use egui::{pos2, Event, Pos2};
    #[test]
    fn polygon_submenu_and_nodes_menu_use_real_clicks() {
        let mut app = App::new(None);
        let ctx = Context::default();
        inspector::setup(&ctx);
        let size = vec2(890., 560.);
        let press = |app: &mut App, p: Pos2| {
            frame(&ctx, app, vec![Event::PointerMoved(p)], size);
            frame(&ctx, app, vec![pointer(p, true)], size);
            frame(&ctx, app, vec![pointer(p, false)], size);
            for _ in 0..3 {
                frame(&ctx, app, vec![], size);
            }
        };
        for _ in 0..3 {
            frame(&ctx, &mut app, vec![], size);
        }
        press(&mut app, pos2(439., 28.));
        frame(
            &ctx,
            &mut app,
            vec![Event::PointerMoved(pos2(490., 118.))],
            size,
        );
        for _ in 0..5 {
            frame(&ctx, &mut app, vec![], size);
        }
        press(&mut app, pos2(730., 147.));
        assert!(app.patterns_open);
        assert_eq!(app.patterns.settings.kind, Pattern::Polygon);
        app.patterns.settings.middle = true;
        let g = app.patterns.settings.generate().unwrap();
        assert_eq!((g.nodes.len(), g.edges.len()), (6, 10));
        app.patterns.settings.middle = false;
        let g = app.patterns.settings.generate().unwrap();
        assert_eq!((g.nodes.len(), g.edges.len()), (5, 5));
        app.patterns_open = false;
        app.ed.load(g, None);
        app.ed.select_all();
        for _ in 0..3 {
            frame(&ctx, &mut app, vec![], size);
        }
        press(&mut app, pos2(301., 28.));
        press(&mut app, pos2(337., 64.));
        assert_eq!(app.ed.g.edges.len(), 10);
        assert!(app.error.is_none());
    }
    #[test]
    fn view_dialogs_and_effects_open() {
        let ctx = Context::default();
        inspector::setup(&ctx);
        let mut app = App::new(None);
        app.ed.select_all();
        let size = vec2(1040., 760.);
        for p in
            Panel::DIALOGS
                .into_iter()
                .chain([Panel::Settings, Panel::Plugins, Panel::Transform])
        {
            app.run_action(&ctx, Show(p)).unwrap();
            for _ in 0..3 {
                frame(&ctx, &mut app, vec![], size);
            }
            assert_eq!(app.desk.panel, Some(p));
        }
        app.desk.panel = None;
        for kind in Effect::ALL {
            app.run_action(&ctx, Run(kind)).unwrap();
            for _ in 0..3 {
                frame(&ctx, &mut app, vec![], size);
            }
            assert!(app.desk.effect.is_some());
            app.desk.effect = None;
        }
    }
}

#[cfg(test)]
#[test]
fn built_in_example_and_node_overrides() {
    use crate::{
        inspector,
        tests::{frame, pointer},
    };
    use egui::{pos2, Event};
    let ctx = Context::default();
    inspector::setup(&ctx);
    let mut app = App::new(None);
    app.run_action(&ctx, Example).unwrap();
    assert_eq!(app.ed.g.nodes.len(), 20);
    assert_eq!(app.ed.tool, Tool::Mirror);
    assert!(app.ed.file.is_none());
    app.ed.select_all();
    let size = vec2(890., 560.);
    for _ in 0..4 {
        frame(&ctx, &mut app, vec![], size);
    }
    let p = pos2(623., 422.);
    for on in [true, false] {
        frame(
            &ctx,
            &mut app,
            vec![Event::PointerMoved(p), pointer(p, true)],
            size,
        );
        frame(&ctx, &mut app, vec![pointer(p, false)], size);
        for node in &app.ed.g.nodes {
            assert_eq!(node.style.curve.is_some(), on);
            assert!(
                node.style.distance.is_none()
                    && node.style.angle.is_none()
                    && node.style.shape.is_none()
            );
        }
    }
}
