// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{
    editor::Editor,
    model::{Color, Join, Kind, Point, Shape, BLACK, GOLD, INK, TEAL},
};
use eframe::egui::*;
pub const DARK: Color32 = Color32::from_rgb(29, 49, 57);
pub const ACCENT: Color32 = Color32::from_rgb(13, 108, 100);
pub fn muted(ui: &Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(173, 194, 203)
    } else {
        Color32::from_rgb(82, 101, 106)
    }
}
pub fn setup(ctx: &Context) {
    for theme in [Theme::Light, Theme::Dark] {
        let mut style = theme.default_style();
        let dark = theme == Theme::Dark;
        let rgb = Color32::from_rgb;
        let choose = |light, night| if dark { night } else { light };
        let panel = choose(Color32::WHITE, rgb(32, 44, 54));
        let line = choose(rgb(218, 226, 225), rgb(65, 83, 97));
        let text = choose(DARK, rgb(233, 242, 244));
        let accent = choose(ACCENT, rgb(132, 228, 202));
        let tint = choose(rgb(226, 242, 237), rgb(46, 77, 81));
        let v = &mut style.visuals;
        v.panel_fill = panel;
        v.window_fill = panel;
        v.extreme_bg_color = choose(rgb(244, 248, 248), rgb(18, 28, 37));
        v.faint_bg_color = choose(rgb(242, 247, 247), rgb(40, 53, 64));
        v.window_stroke = Stroke::new(1., line);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1., line);
        v.widgets.noninteractive.fg_stroke = Stroke::new(1., text);
        v.widgets.inactive.weak_bg_fill = choose(rgb(239, 244, 243), rgb(46, 62, 74));
        v.widgets.inactive.bg_fill = choose(rgb(215, 226, 225), rgb(68, 88, 102));
        v.widgets.inactive.fg_stroke = Stroke::new(1.5, text);
        v.widgets.hovered.weak_bg_fill = tint;
        v.widgets.hovered.bg_stroke = Stroke::new(1., accent);
        v.widgets.hovered.fg_stroke = Stroke::new(1.5, accent);
        v.widgets.active.fg_stroke = Stroke::new(1.5, accent);
        v.selection.bg_fill = choose(rgb(174, 222, 212), rgb(31, 91, 86));
        v.selection.stroke = Stroke::new(1.5, accent);
        v.hyperlink_color = accent;
        v.warn_fg_color = choose(rgb(147, 81, 16), rgb(255, 194, 120));
        v.error_fg_color = choose(rgb(161, 38, 47), rgb(255, 144, 153));
        v.slider_trailing_fill = true;
        style.spacing.button_padding = vec2(9., 6.);
        style.spacing.interact_size = vec2(36., 26.);
        style.spacing.item_spacing = vec2(6., 7.);
        style.spacing.slider_width = 116.;
        style.spacing.combo_width = 124.;
        style.visuals.window_corner_radius = CornerRadius::same(12);
        style.spacing.window_margin = Margin::same(18);
        for t in [TextStyle::Body, TextStyle::Button] {
            style.text_styles.insert(t, FontId::proportional(14.));
        }
        ctx.set_style_of(theme, style);
    }
    ctx.set_theme(Theme::Light);
}
pub fn primary(ui: &mut Ui, text: &str) -> Response {
    ui.add(
        Button::new(RichText::new(text).strong().color(Color32::WHITE))
            .fill(ACCENT)
            .corner_radius(6)
            .min_size(vec2(76., 31.)),
    )
}
pub fn section(ui: &mut Ui, title: &str) {
    ui.add_space(3.);
    ui.label(
        RichText::new(title)
            .color(muted(ui))
            .size(12.)
            .strong()
            .extra_letter_spacing(1.),
    );
}
pub fn slider(ui: &mut Ui, label: &str, val: &mut f32, range: std::ops::RangeInclusive<f32>) {
    ui.horizontal(|ui| {
        ui.add_sized([77., 22.], Label::new(label).halign(Align::Min));
        ui.spacing_mut().slider_width = (ui.available_width() - 58.).max(65.);
        ui.add(
            Slider::new(val, range)
                .clamping(SliderClamping::Never)
                .max_decimals(2),
        );
    });
}
fn choice<T: Copy + PartialEq>(
    ui: &mut Ui,
    label: &str,
    value: &mut T,
    items: &[T],
    name: fn(T) -> &'static str,
) {
    ui.horizontal(|ui| {
        ui.add_sized([78., 22.], Label::new(label).halign(Align::Min));
        ComboBox::from_id_salt(label)
            .selected_text(name(*value))
            .width(ui.available_width() - 1.)
            .show_ui(ui, |ui| {
                for &v in items {
                    ui.selectable_value(value, v, name(v));
                }
            });
    });
}
fn swatch(ui: &mut Ui, c: &mut Color) {
    let size = ui.spacing().interact_size;
    ui.spacing_mut().interact_size = vec2(34., 26.);
    ui.color_edit_button_srgba_unmultiplied(c);
    ui.spacing_mut().interact_size = size;
}
fn selection(ui: &mut Ui, ed: &mut Editor) {
    if let Some(i) = ed.edge {
        section(ui, "SELECTED EDGE");
        let mut e = ed.g.edges[i];
        choice(ui, "Type", &mut e.kind, Kind::ALL, Kind::label);
        let mut c = e.style.apply(ed.g.style.cross);
        let old = c;
        slider(ui, "Gap", &mut c.gap, 0.0..=60.);
        slider(ui, "Position", &mut c.slide, 0.0..=1.);
        slider(ui, "Handle", &mut c.curve, 0.0..=70.);
        if c.gap != old.gap {
            e.style.gap = Some(c.gap.clamp(0., 10000.))
        }
        if c.slide != old.slide {
            e.style.slide = Some(c.slide.clamp(0., 1.))
        }
        if c.curve != old.curve {
            e.style.curve = Some(c.curve.clamp(0., 10000.))
        }
        ui.horizontal(|ui| {
            if ui.button("Inherit style").clicked() {
                e.style = Default::default()
            }
            if ui.button("Delete edge").clicked() {
                ed.remove()
            }
        });
        if ed.edge.is_some() && e != ed.g.edges[i] {
            ed.begin();
            ed.g.edges[i] = e;
            ed.changed()
        }
        ui.separator();
    } else if !ed.selected.is_empty() {
        section(
            ui,
            &format!(
                "{} NODE{} SELECTED",
                ed.selected.len(),
                if ed.selected.len() == 1 { "" } else { "S" }
            ),
        );
        let first = *ed.selected.iter().min().unwrap();
        let mut c = ed.g.nodes[first].style.apply(ed.g.style.cusp);
        let old = c;
        if ed.selected.len() == 1 {
            let mut point = ed.g.nodes[first].p;
            ui.horizontal(|ui| {
                ui.label("X");
                ui.add(DragValue::new(&mut point.x).speed(0.5).range(-1e7..=1e7));
                ui.label("Y");
                ui.add(DragValue::new(&mut point.y).speed(0.5).range(-1e7..=1e7));
            });
            if point != ed.g.nodes[first].p {
                ed.begin();
                ed.g.nodes[first].p = point;
                ed.changed()
            }
        }
        choice(ui, "Cusp", &mut c.shape, Shape::ALL, Shape::label);
        slider(ui, "Angle", &mut c.angle, 0.0..=360.);
        slider(ui, "Handle", &mut c.curve, 0.0..=70.);
        slider(ui, "Distance", &mut c.distance, -20.0..=70.);
        let clear = ui.button("Inherit knot style").clicked();
        if c != old || clear {
            ed.begin();
            for &i in &ed.selected {
                let s = &mut ed.g.nodes[i].style;
                if clear {
                    *s = Default::default()
                } else {
                    if c.shape != old.shape {
                        s.shape = Some(c.shape)
                    }
                    if c.angle != old.angle {
                        s.angle = Some(c.angle.clamp(0., 360.))
                    }
                    if c.curve != old.curve {
                        s.curve = Some(c.curve.clamp(0., 10000.))
                    }
                    if c.distance != old.distance {
                        s.distance = Some(c.distance.clamp(-10000., 10000.))
                    }
                }
            }
            ed.changed()
        }
        ui.horizontal_wrapped(|ui| {
            for (label, rotation, s) in [
                ("Rotate 90°", 90., Point::splat(1.)),
                ("Flip X", 0., vec2(-1., 1.)),
                ("Flip Y", 0., vec2(1., -1.)),
                ("− 10%", 0., Point::splat(0.9)),
                ("+ 10%", 0., Point::splat(1.1)),
            ] {
                if ui.button(label).clicked() {
                    ed.transform(rotation, s, Point::ZERO)
                }
            }
            if ui.button("Delete").clicked() {
                ed.remove()
            }
        });
        ui.separator();
    }
}
pub fn inspector(ui: &mut Ui, ed: &mut Editor) {
    let mut st = ed.g.style.clone();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Knot style").size(20.).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .small_button("Reset")
                .on_hover_text("Restore the default knot style")
                .clicked()
            {
                st = Default::default()
            }
        });
    });
    ui.separator();
    if ed.overlay {
        selection(ui, ed)
    }
    if ed.tool == crate::editor::Tool::Draw && ed.overlay {
        choice(ui, "New edge", &mut ed.new_kind, Kind::ALL, Kind::label);
        ui.separator();
    }
    section(ui, "STRANDS");
    slider(ui, "Width", &mut st.width, 1.0..=42.);
    choice(ui, "Join", &mut st.join, Join::ALL, Join::label);
    ui.horizontal_wrapped(|ui| {
        for (i, c) in st.colors.iter_mut().enumerate() {
            ui.push_id(("color", i), |ui| swatch(ui, c));
        }
        if ui
            .add_enabled(st.colors.len() < 256, Button::new("+"))
            .on_hover_text("Add a strand color")
            .clicked()
        {
            st.colors
                .push([INK, TEAL, GOLD, [172, 66, 53, 255]][st.colors.len() % 4]);
        }
        if ui
            .add_enabled(st.colors.len() > 1, Button::new("−"))
            .on_hover_text("Remove last color")
            .clicked()
        {
            st.colors.pop();
        }
    });
    ui.colored_label(
        muted(ui),
        format!(
            "{} loop{}  ·  Colors repeat in order",
            ed.w.paths.len(),
            if ed.w.paths.len() == 1 { "" } else { "s" }
        ),
    );
    ui.horizontal(|ui| {
        for (label, cols) in [
            ("Celtic", vec![TEAL, GOLD]),
            ("Ocean", vec![[42, 83, 151, 255], [84, 163, 195, 255], INK]),
            ("Clay", vec![[180, 77, 45, 255], [234, 168, 73, 255]]),
            ("Ink", vec![BLACK]),
        ] {
            if ui.small_button(label).clicked() {
                st.colors = cols;
            }
        }
    });
    ui.separator();
    ui.horizontal(|ui| {
        section(ui, "BORDERS");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .add_enabled(st.borders.len() < 32, Button::new("+ Add").small())
                .clicked()
            {
                st.borders.push((
                    2.,
                    if st.borders.len().is_multiple_of(2) {
                        INK
                    } else {
                        [230, 185, 106, 255]
                    },
                ))
            }
        });
    });
    let mut remove = None;
    for (i, (width, c)) in st.borders.iter_mut().enumerate() {
        ui.push_id(("border", i), |ui| {
            ui.horizontal(|ui| {
                swatch(ui, c);
                ui.spacing_mut().slider_width = (ui.available_width() - 90.).max(62.);
                ui.add(
                    Slider::new(width, 0.0..=12.)
                        .max_decimals(2)
                        .clamping(SliderClamping::Never),
                );
                *width = width.clamp(0., 10000.);
                if ui
                    .small_button("×")
                    .on_hover_text("Remove border")
                    .clicked()
                {
                    remove = Some(i)
                }
            })
        });
    }
    if let Some(i) = remove {
        st.borders.remove(i);
    }
    ui.separator();
    section(ui, "CROSSINGS");
    slider(ui, "Gap", &mut st.cross.gap, 0.0..=60.);
    slider(ui, "Position", &mut st.cross.slide, 0.0..=1.);
    slider(ui, "Handle", &mut st.cross.curve, 0.0..=70.);
    if st.cross.gap < st.thickness() {
        ui.colored_label(
            ui.visuals().warn_fg_color,
            "Increase the gap to separate strands.",
        );
    }
    ui.separator();
    section(ui, "CUSPS");
    choice(ui, "Shape", &mut st.cusp.shape, Shape::ALL, Shape::label);
    slider(ui, "Angle", &mut st.cusp.angle, 0.0..=360.);
    slider(ui, "Distance", &mut st.cusp.distance, -20.0..=80.);
    slider(ui, "Handle", &mut st.cusp.curve, 0.0..=70.);
    st.width = st.width.clamp(0.01, 10000.);
    st.cusp.angle = st.cusp.angle.clamp(0., 360.);
    st.cusp.distance = st.cusp.distance.clamp(-10000., 10000.);
    st.cusp.curve = st.cusp.curve.clamp(0., 10000.);
    st.cross.gap = st.cross.gap.clamp(0., 10000.);
    st.cross.slide = st.cross.slide.clamp(0., 1.);
    st.cross.curve = st.cross.curve.clamp(0., 10000.);
    if st != ed.g.style {
        ed.begin();
        ed.g.style = st;
        ed.changed();
    }
    ui.separator();
    section(ui, "TRACING IMAGE");
}

pub fn grid_controls(ui: &mut Ui, ed: &mut Editor) {
    use crate::grid::GridShape;
    let grid = &mut ed.view.grid;
    let before = *grid;
    ui.horizontal(|ui| {
        ui.label(RichText::new("Grid").size(20.).strong());
        if !grid.visible {
            ui.label(RichText::new("Hidden").color(muted(ui)));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui
                .small_button("Reset")
                .on_hover_text("Show a square grid with spacing 32 and turn off snapping")
                .clicked()
            {
                *grid = Default::default();
            }
        });
    });
    ui.horizontal(|ui| {
        ui.add_sized([78., 22.], Label::new("Display").halign(Align::Min));
        for (dots, label) in [(false, "Lines"), (true, "Dots")] {
            if ui
                .add_sized([82., 27.], SelectableLabel::new(grid.dots == dots, label))
                .clicked()
            {
                grid.dots = dots;
                grid.visible = true;
            }
        }
    });
    choice(
        ui,
        "Grid type",
        &mut grid.shape,
        GridShape::ALL,
        GridShape::label,
    );
    ui.horizontal(|ui| {
        ui.add_sized([78., 22.], Label::new("Spacing").halign(Align::Min));
        ui.spacing_mut().slider_width = (ui.available_width() - 58.).max(65.);
        ui.add(Slider::new(&mut grid.step, 1..=512).logarithmic(true))
            .on_hover_text(
                "Grid spacing in drawing units. Click the number to type an exact value.",
            );
    });
    ui.horizontal(|ui| {
        ui.add_sized([78., 22.], Label::new("Contrast").halign(Align::Min));
        ui.spacing_mut().slider_width = (ui.available_width() - 58.).max(65.);
        ui.add(Slider::new(&mut grid.contrast, 15..=100).suffix("%"));
    });
    if *grid != before {
        grid.visible = true;
    }
    let effective = grid.spacing(ed.zoom);
    if (grid.visible || grid.snap) && effective > grid.step as f32 {
        ui.colored_label(
            ui.visuals().hyperlink_color,
            format!("Grid step {effective:.0} at this zoom"),
        );
    }
    ui.separator();
}
