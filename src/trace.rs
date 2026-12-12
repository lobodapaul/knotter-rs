// SPDX-License-Identifier: GPL-3.0-or-later
//! Session-only drawing guide. Reference pixels never enter exported art or XML.
use crate::{
    editor::Editor,
    model::{Point, Res},
};
use eframe::egui::*;
use std::path::Path;
pub struct Trace {
    image: TextureHandle,
    pub center: Point,
    pub width: f32,
    pub opacity: f32,
}
impl Trace {
    pub fn open(ctx: &Context, path: &Path, ed: &Editor) -> Res<Self> {
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(10000);
        limits.max_image_height = Some(10000);
        limits.max_alloc = Some(192 * 1024 * 1024);
        let mut reader = image::ImageReader::open(path).map_err(|e| e.to_string())?;
        reader.limits(limits);
        let img = reader.decode().map_err(|e| e.to_string())?;
        let limit = ctx.input(|i| i.max_texture_side as u32).min(3072);
        let img = if img.width() > limit || img.height() > limit {
            img.thumbnail(limit, limit)
        } else {
            img
        };
        let img = img.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let image = ctx.load_texture(
            "Tracing image",
            ColorImage::from_rgba_unmultiplied(size, &img),
            TextureOptions::LINEAR,
        );
        let width = if ed.g.nodes.is_empty() {
            480.
        } else {
            (ed.w.hi.x - ed.w.lo.x).max(128.)
        };
        Ok(Self {
            image,
            center: ed.center,
            width,
            opacity: 0.35,
        })
    }
    pub fn paint(&self, p: &Painter, c: Pos2, zoom: f32) {
        let size = self.image.size_vec2();
        p.image(
            self.image.id(),
            Rect::from_center_size(c, size * (self.width * zoom / size.x)),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::from_white_alpha((255. * self.opacity) as u8),
        );
    }
}
