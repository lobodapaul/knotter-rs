// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from Knotter, copyright (C) 2012–2020 Mattia Basaglia.
// Modified for Knotter RS on 2026-12-12.
use crate::{
    format::lettering,
    inspector::{primary, section},
    model::{Graph, Point, Res},
    render::render_view,
    weave::Weave,
};
use eframe::egui::*;
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pattern {
    Lattice,
    Ring,
    Polygon,
    Star,
    Spiral,
    Text,
}
#[derive(Clone, PartialEq)]
pub struct Settings {
    pub kind: Pattern,
    cols: usize,
    rows: usize,
    sides: usize,
    pub polygon_sides: usize,
    pub middle: bool,
    rings: usize,
    spacing: f32,
    text: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            kind: Pattern::Ring,
            cols: 6,
            rows: 4,
            sides: 12,
            polygon_sides: 5,
            middle: true,
            rings: 3,
            spacing: 64.,
            text: "Knotter".into(),
        }
    }
}
impl Settings {
    pub fn generate(&self) -> Res<Graph> {
        use std::f32::consts::TAU;
        let s = self.spacing;
        let mut g = match self.kind {
            Pattern::Polygon => {
                let mut g = Graph::default();
                let n = self.polygon_sides;
                if !(3..=256).contains(&n) {
                    return Err("Use 3 to 256 sides.".into());
                }
                for i in 0..n {
                    g.push(Point::angled(-TAU * i as f32 / n as f32) * (s * 1.5));
                }
                for i in 0..n {
                    g.link(i, (i + 1) % n);
                }
                if self.middle {
                    let center = g.push(Point::ZERO);
                    for i in 0..n {
                        g.link(center, i);
                    }
                }
                g
            }
            Pattern::Lattice => Graph::lattice(self.cols, self.rows, s),
            Pattern::Ring | Pattern::Star => {
                Graph::radial(self.sides, self.rings, self.kind == Pattern::Star, s)
            }
            Pattern::Spiral => {
                let mut g = Graph::default();
                for i in 0..=self.rings * self.sides {
                    let t = i as f32 / self.sides as f32;
                    let k = g.push(Point::angled(TAU * t) * (s * (t + 0.65)));
                    if k > 0 {
                        g.link(k - 1, k)
                    }
                    if k >= self.sides {
                        g.link(k - self.sides, k)
                    }
                }
                g
            }
            Pattern::Text => return lettering(&self.text),
        };
        let scale = s / 64.;
        g.style.width *= scale;
        g.style.borders[0].0 *= scale;
        g.style.cusp.distance *= scale;
        g.style.cusp.curve *= scale;
        g.style.cross.gap *= scale;
        g.style.cross.curve *= scale;
        if self.kind == Pattern::Ring {
            g.style.cross.curve = 18. * scale;
        }
        if self.kind == Pattern::Star {
            g.style.cross.curve = 16. * scale;
            g.style.cusp.distance = 16. * scale;
            g.style.cusp.curve = 12. * scale
        }
        Ok(g)
    }
}
#[derive(Default)]
pub struct Patterns {
    pub settings: Settings,
    cache: Option<(Settings, Res<Graph>, Option<TextureHandle>)>,
}
impl Patterns {
    fn update_preview(&mut self, ctx: &Context) {
        if self
            .cache
            .as_ref()
            .is_some_and(|(old, _, _)| old == &self.settings)
        {
            return;
        }
        let graph = self.settings.generate();
        let image = graph.as_ref().ok().and_then(|g| {
            let w = Weave::build(g);
            let size = vec2(920., 420.);
            let z = (size / (w.hi - w.lo).max(Point::splat(1.))).min_elem() * 0.95;
            render_view(&w, &g.style, size, (w.lo + w.hi) * 0.5, z)
                .map(|img| ctx.load_texture("Pattern", img, TextureOptions::LINEAR))
        });
        self.cache = Some((self.settings.clone(), graph, image));
    }
    pub fn show(&mut self, ctx: &Context, empty: bool, open: &mut bool) -> Option<(Graph, bool)> {
        let mut apply = None;
        let mut close = false;
        let resp = Modal::new("patterns".into()).show(ctx, |ui| {
            ui.set_width(490.);
            ui.heading("Create a pattern");
            ui.add_space(4.);
            ui.horizontal(|ui| {
                for (p, label) in [
                    (Pattern::Lattice, "Lattice"),
                    (Pattern::Ring, "Ring"),
                    (Pattern::Polygon, "Polygon"),
                    (Pattern::Star, "Star"),
                    (Pattern::Spiral, "Spiral"),
                    (Pattern::Text, "Text"),
                ] {
                    ui.selectable_value(&mut self.settings.kind, p, label);
                }
            });
            let s = &mut self.settings;
            ui.spacing_mut().slider_width = 220.;
            match s.kind {
                Pattern::Polygon => {
                    ui.checkbox(&mut s.middle, "Node at Center");
                    ui.add(Slider::new(&mut s.polygon_sides, 3..=256).text("Sides"));
                }
                Pattern::Lattice => {
                    ui.add(Slider::new(&mut s.cols, 2..=60).text("Columns"));
                    ui.add(Slider::new(&mut s.rows, 2..=60).text("Rows"));
                }
                Pattern::Ring | Pattern::Star | Pattern::Spiral => {
                    ui.add(
                        Slider::new(&mut s.sides, 3..=40).text(if s.kind == Pattern::Star {
                            "Points"
                        } else {
                            "Sides"
                        }),
                    );
                    ui.add(
                        Slider::new(&mut s.rings, 1..=10).text(if s.kind == Pattern::Spiral {
                            "Turns"
                        } else {
                            "Rings"
                        }),
                    );
                }
                Pattern::Text => {
                    ui.add(
                        TextEdit::singleline(&mut s.text)
                            .desired_width(470.)
                            .char_limit(128),
                    );
                    ui.weak("Original Knotter alphabet  ·  A–Z, a–z, 0–9 and common punctuation");
                }
            }
            if s.kind != Pattern::Text {
                ui.add(Slider::new(&mut s.spacing, 24.0..=144.).text("Spacing"));
            }
            section(ui, "PREVIEW");
            self.update_preview(ctx);
            if let Some((_, graph, texture)) = self.cache.as_ref() {
                if let Some(t) = texture {
                    ui.image((t.id(), vec2(460., 210.)));
                } else if let Err(msg) = graph {
                    ui.colored_label(ui.visuals().error_fg_color, msg);
                }
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                    if let Ok(g) = graph {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary(ui, if empty { "Create" } else { "Replace design" })
                                .clicked()
                            {
                                apply = Some((g.clone(), true))
                            }
                            let hint = "Place selected nodes in the center with the current style";
                            if !empty
                                && ui
                                    .button("Insert into design")
                                    .on_hover_text(hint)
                                    .clicked()
                            {
                                apply = Some((g.clone(), false));
                            }
                        });
                    }
                });
            }
        });
        if close || resp.should_close() || apply.is_some() {
            *open = false;
        }
        apply
    }
}
