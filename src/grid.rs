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
    pub fn dots(self, paint: &Painter, rect: Rect, origin: Pos2, mut step: f32) {
        while step < 14. {
            step *= 2.;
        }
        let start = self.orient(rect.min - origin);
        let size = self.orient(rect.size());
        let height = step * self.height();
        let top = (start.y / height).ceil();
        let y0 = top * height - start.y;
        for row in 0..=(size.y / height).ceil() as usize {
            let y = y0 + row as f32 * height;
            let mut x = (self.offset(top + row as f32) * step - start.x).rem_euclid(step);
            while x < size.x {
                paint.circle_filled(
                    rect.min + self.orient(vec2(x, y)),
                    1.,
                    Color32::from_rgb(208, 217, 215),
                );
                x += step;
            }
        }
    }
}
