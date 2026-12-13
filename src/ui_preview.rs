// Local QA utility. Offscreen, software preview of the egui mesh.
use crate::{
    app::App,
    inspector,
    tests::{frame, key},
};
use eframe::egui::{epaint::Primitive, *};
use std::collections::HashMap;
pub(crate) fn capture(app: &mut App, name: &str, size: Vec2, k: Option<Key>) {
    capture_input(app, name, size, k, None);
}
fn capture_input(
    app: &mut App,
    name: &str,
    size: Vec2,
    k: Option<Key>,
    mouse: Option<(Pos2, Pos2)>,
) {
    let ctx = Context::default();
    inspector::setup(&ctx);
    let mut tex = HashMap::new();
    for f in 0..14 {
        let events = if let Some((p, q)) = mouse {
            match f {
                2 => vec![Event::PointerMoved(p)],
                3 => vec![crate::tests::pointer(p, true)],
                4 => vec![crate::tests::pointer(p, false)],
                7 => vec![Event::PointerMoved(q)],
                _ => vec![],
            }
        } else if f == 3 {
            k.map(|k| vec![key(k, true), key(k, false)])
                .unwrap_or_default()
        } else {
            vec![]
        };
        let out = frame(&ctx, app, events, size);
        for (id, d) in out.textures_delta.set {
            let dims = d.image.size();
            let pixels = match d.image {
                ImageData::Color(c) => c.pixels.clone(),
                ImageData::Font(image) => image.srgba_pixels(None).collect(),
            };
            let img = ColorImage { size: dims, pixels };
            if let Some([x, y]) = d.pos {
                let old: &mut ColorImage = tex.get_mut(&id).unwrap();
                for i in 0..dims[1] {
                    for j in 0..dims[0] {
                        old[(x + j, y + i)] = img[(j, i)]
                    }
                }
            } else {
                tex.insert(id, img);
            }
        }
        if f != 13 {
            continue;
        }
        let (width, height) = (size.x as usize, size.y as usize);
        let mut img = tiny_skia::Pixmap::new(width as u32, height as u32).unwrap();
        img.fill(tiny_skia::Color::WHITE);
        for clip in ctx.tessellate(out.shapes, 1.) {
            let Primitive::Mesh(m) = clip.primitive else {
                continue;
            };
            let t = &tex[&m.texture_id];
            for idx in m.indices.chunks_exact(3) {
                let a = m.vertices[idx[0] as usize];
                let b = m.vertices[idx[1] as usize];
                let c = m.vertices[idx[2] as usize];
                let lo = a
                    .pos
                    .min(b.pos)
                    .min(c.pos)
                    .max(clip.clip_rect.min)
                    .max(Pos2::ZERO);
                let hi = a
                    .pos
                    .max(b.pos)
                    .max(c.pos)
                    .min(clip.clip_rect.max)
                    .min(size.to_pos2());
                let ab = b.pos - a.pos;
                let ac = c.pos - a.pos;
                let det = ab.x * ac.y - ab.y * ac.x;
                if det.abs() < 1e-6 {
                    continue;
                }
                let sc = vec2(t.size[0] as f32, t.size[1] as f32);
                let uv0 = a.uv.to_vec2() * sc;
                let du = (b.uv - a.uv) * sc;
                let dv = (c.uv - a.uv) * sc;
                for y in lo.y as usize..hi.y.ceil() as usize {
                    for x in lo.x as usize..hi.x.ceil() as usize {
                        let d = pos2(x as f32 + 0.5, y as f32 + 0.5) - a.pos;
                        let u = (d.x * ac.y - d.y * ac.x) / det;
                        let v = (d.y * ab.x - d.x * ab.y) / det;
                        let w = 1. - u - v;
                        if u < 0. || v < 0. || w < 0. {
                            continue;
                        }
                        let p = uv0 + u * du + v * dv;
                        let pixel = t[(
                            (p.x as usize).min(t.size[0] - 1),
                            (p.y as usize).min(t.size[1] - 1),
                        )]
                            .to_array();
                        let col = |i: usize| {
                            (w * a.color[i] as f32 + u * b.color[i] as f32 + v * c.color[i] as f32)
                                * pixel[i] as f32
                                / 255.
                        };
                        let alpha = 1. - col(3) / 255.;
                        let pt = &mut img.data_mut()[(y * width + x) * 4..][..4];
                        for (i, z) in pt.iter_mut().take(3).enumerate() {
                            *z = (col(i) + *z as f32 * alpha).round() as u8
                        }
                    }
                }
            }
        }
        let dir = std::path::Path::new("target/previews");
        std::fs::create_dir_all(dir).unwrap();
        img.save_png(dir.join(format!("{name}.png"))).unwrap();
    }
}
#[test]
fn ui_screens() {
    capture(&mut App::new(None), "window", vec2(1220., 820.), None);
    capture(&mut App::new(None), "mini", vec2(890., 560.), Some(Key::V));
    let mut dark = App::new(None);
    dark.ed.view.dark = true;
    capture(&mut dark, "dark", vec2(1220., 820.), None);
    let mut mini = App::new(None);
    mini.ed.view.dark = true;
    mini.ed.view.grid.shape = crate::grid::GridShape::Triangular;
    mini.ed.view.grid.snap = true;
    capture(&mut mini, "triangle", vec2(890., 560.), Some(Key::D));
    let mut help = App::new(None);
    help.ed.view.dark = true;
    help.ed.view.grid.dots = true;
    capture(&mut help, "help", vec2(890., 560.), Some(Key::F1));
    capture(
        &mut App::new(None),
        "pattern_dialog",
        vec2(1160., 780.),
        Some(Key::I),
    );
}

#[test]
fn mirror_preview() {
    for (name, size, dark) in [
        ("mirror", vec2(1220., 820.), false),
        ("mirror_mini", vec2(890., 560.), true),
    ] {
        let mut app = App::new(Some("examples/fourfold.knot".into()));
        assert!(app.error.is_none());
        app.ed.view.dark = dark;
        app.ed.view.grid.dots = true;
        app.ed.view.grid.snap = true;
        capture(&mut app, name, size, Some(Key::M));
    }
}

#[test]
fn icon_menu_previews() {
    for (name, x, y) in [
        ("plugins", 439., 118.),
        ("nodes", 281., 72.),
        ("view_menu", 241., 98.),
    ] {
        let mut app = App::new(Some("examples/fourfold.knot".into()));
        app.ed.select_all();
        capture_input(
            &mut app,
            name,
            vec2(890., 560.),
            None,
            Some((pos2(x, 28.), pos2(x + 50., y))),
        );
    }
}
