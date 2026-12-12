// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from Knotter, copyright (C) 2012–2020 Mattia Basaglia.
// Modified for Knotter RS on 2026-12-12.
use eframe::egui::{vec2, Color32, Painter, Pos2, Rect, Vec2};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum GridShape {
    Square,
    Triangular,
    Vertical,
}
impl GridShape {
    pub const ALL: &'static [Self] = &[Self::Square, Self::Triangular, Self::Vertical];
    pub fn label(self) -> &'static str {
        match self {
            Self::Square => "Square",
            Self::Triangular => "Triangle",
            Self::Vertical => "Triangle 90°",
        }
    }
    fn orient(self, v: Vec2) -> Vec2 {
        if self == Self::Vertical {
            vec2(v.y, v.x)
        } else {
            v
        }
    }
    fn height(self) -> f32 {
        if self == Self::Square {
            1.
        } else {
            3f32.sqrt() * 0.5
        }
    }
    fn offset(self, row: f32) -> f32 {
        if self == Self::Square {
            0.
        } else {
            row.rem_euclid(2.) * 0.5
        }
    }
    pub fn nearest(self, p: Vec2, step: f32) -> Vec2 {
        let p = self.orient(p) / step;
        let row = (p.y / self.height()).round();
        let mut best = Vec2::splat(f32::INFINITY);
        for r in [row, row - 1., row + 1.] {
            let dx = self.offset(r);
            let v = vec2((p.x - dx).round() + dx, r * self.height());
            if (p - v).length_sq() < (p - best).length_sq() {
                best = v
            }
        }
        self.orient(best) * step
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GridOptions {
    pub visible: bool,
    pub snap: bool,
    pub shape: GridShape,
    pub step: u16,
    pub dots: bool,
    pub contrast: u8,
}
impl Default for GridOptions {
    fn default() -> Self {
        Self {
            visible: true,
            snap: false,
            shape: GridShape::Square,
            step: 32,
            dots: false,
            contrast: 55,
        }
    }
}
impl GridOptions {
    // Keep a readable lattice even when fit-to-window zooms a long way out.
    // Drawing, snapping and keyboard nudges all use the same sublattice.
    pub fn spacing(self, zoom: f32) -> f32 {
        let mut step = f32::from(self.step.max(1));
        while step * zoom.max(0.00001) < 10. {
            step *= 2.;
        }
        step
    }
    pub fn nudge(self, dir: Vec2, zoom: f32) -> Vec2 {
        let mut delta = self.shape.orient(dir) * self.spacing(zoom);
        if self.shape != GridShape::Square {
            // Two rows form the smallest pure vertical translation.
            delta.y *= 2. * self.shape.height();
        }
        self.shape.orient(delta)
    }
    pub fn paint(self, paint: &Painter, rect: Rect, origin: Pos2, zoom: f32, dark: bool) {
        if !self.visible || !rect.is_positive() {
            return;
        }
        let step = self.spacing(zoom) * zoom;
        if !step.is_finite() || step < 1. {
            return;
        }
        let color = |major: bool| {
            let strength = f32::from(self.contrast) / 100.;
            let alpha = strength
                * match (self.dots, major) {
                    (true, true) => 310.,
                    (true, false) => 240.,
                    (false, true) => 182.,
                    (false, false) => 106.,
                };
            if dark {
                Color32::from_rgb(163, 192, 210).gamma_multiply((alpha / 255.).min(1.))
            } else {
                Color32::from_rgb(62, 96, 111).gamma_multiply((alpha / 255.).min(1.))
            }
        };
        let minor_color = color(false);
        let major_color = color(true);
        if self.dots {
            let start = self.shape.orient(rect.min - origin);
            let size = self.shape.orient(rect.size());
            let height = step * self.shape.height();
            let top = (start.y / height).ceil();
            for r in 0..=(size.y / height).ceil() as usize {
                let row = top + r as f32;
                let y = row * height - start.y;
                let offset = self.shape.offset(row);
                let left = (start.x / step - offset).ceil();
                for c in 0..=(size.x / step).ceil() as usize {
                    let col = left + c as f32;
                    let x = (col + offset) * step - start.x;
                    let major = row.rem_euclid(4.) == 0. && col.rem_euclid(4.) == 0.;
                    paint.circle_filled(
                        rect.min + self.shape.orient(vec2(x, y)),
                        if major { 2.25 } else { 1.6 },
                        if major { major_color } else { minor_color },
                    );
                }
            }
            return;
        }
        // Project the viewport onto each family of parallel lines. Anchoring
        // the projection at world zero keeps the grid still relative to nodes.
        let pitch = step * self.shape.height();
        let family = |normal: Vec2| {
            let n = self.shape.orient(normal);
            let extent = rect.size().dot(n.abs()) * 0.5;
            let offset = (rect.center() - origin).dot(n);
            let first = ((offset - extent) / pitch).ceil();
            let direction = vec2(-n.y, n.x) * rect.size().length();
            for i in 0..=(2. * extent / pitch).ceil() as usize {
                let row = first + i as f32;
                let point = rect.center() + n * (row * pitch - offset);
                let major = row.rem_euclid(4.) == 0.;
                paint.line_segment(
                    [point - direction, point + direction],
                    (
                        if major { 1.3 } else { 1. },
                        if major { major_color } else { minor_color },
                    ),
                );
            }
        };
        family(Vec2::Y);
        if self.shape == GridShape::Square {
            family(Vec2::X);
        } else {
            family(vec2(self.shape.height(), 0.5));
            family(vec2(self.shape.height(), -0.5));
        }
    }
}
