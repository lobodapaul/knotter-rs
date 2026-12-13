// SPDX-License-Identifier: GPL-3.0-or-later
mod outline;
use crate::{
    format::{hex, write_file},
    model::*,
    weave::Weave,
};
use eframe::egui::vec2;
use std::{fmt::Write, path::Path};
use tiny_skia::{Color as Ink, LineJoin, Paint, PathSegment as Seg, Pixmap, Stroke, Transform};

#[derive(Clone, Copy)]
pub struct Output {
    pub white: bool,
    pub graph: bool,
    pub outlined: bool,
    pub aa: bool,
    pub scale: f32,
}
impl Default for Output {
    fn default() -> Self {
        Self {
            white: false,
            graph: false,
            outlined: false,
            aa: true,
            scale: 2.,
        }
    }
}
fn layers(st: &Style, count: usize) -> impl Iterator<Item = (usize, f32, Color)> + '_ {
    let mut width = st.thickness();
    let borders = st.borders.iter().rev().flat_map(move |&(w, c)| {
        let current = width;
        width -= w * 2.;
        (0..count).map(move |i| (i, current, c))
    });
    borders.chain((0..count).map(move |i| (i, st.width, st.colors[i % st.colors.len()])))
}
fn stroke(width: f32, join: Join) -> Stroke {
    Stroke {
        width,
        line_join: match join {
            Join::Round => LineJoin::Round,
            Join::Bevel => LineJoin::Bevel,
            Join::Miter => LineJoin::Miter,
        },
        ..Stroke::default()
    }
}
fn paint(c: Color, aa: bool) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c[0], c[1], c[2], c[3]);
    p.anti_alias = aa;
    p
}
pub fn raster(w: &Weave, st: &Style, pix: &mut Pixmap, zoom: f32, offset: Point, aa: bool) {
    let xf = Transform::from_row(zoom, 0., 0., zoom, offset.x, offset.y);
    for (i, width, color) in layers(st, w.paths.len()) {
        let path = &w.paths[i];
        let r = path.bounds();
        let m = width * zoom * 2.;
        if r.right() * zoom + offset.x < -m
            || r.bottom() * zoom + offset.y < -m
            || r.left() * zoom + offset.x > pix.width() as f32 + m
            || r.top() * zoom + offset.y > pix.height() as f32 + m
        {
            continue;
        }
        pix.stroke_path(path, &paint(color, aa), &stroke(width, st.join), xf, None);
    }
}
fn frame(w: &Weave, g: &Graph, graph: bool) -> (Point, Point) {
    let pad = Point::splat(if g.style.join == Join::Miter {
        2. * g.style.thickness() + 2.
    } else {
        2.
    });
    let (mut lo, mut hi) = (w.lo - pad, w.hi + pad);
    if graph {
        let (a, b) = g.bounds();
        lo = lo.min(a - Point::splat(6.));
        hi = hi.max(b + Point::splat(6.));
    }
    (lo, hi - lo)
}
pub fn dimensions(w: &Weave, g: &Graph, o: Output) -> (u32, u32) {
    let (_, size) = frame(w, g, o.graph);
    (
        (size.x * o.scale).ceil() as u32,
        (size.y * o.scale).ceil() as u32,
    )
}
pub fn png(w: &Weave, g: &Graph, o: Output) -> Res<Vec<u8>> {
    let (lo, _) = frame(w, g, o.graph);
    let (x, y) = dimensions(w, g, o);
    if x > 32768 || y > 32768 || u64::from(x) * u64::from(y) > 48_000_000 {
        return Err(format!(
            "{x} × {y} is too large. Reduce PNG scale or export SVG."
        ));
    }
    let mut pix = Pixmap::new(x, y).ok_or("Invalid bitmap size")?;
    if o.white {
        pix.fill(Ink::WHITE)
    }
    raster(w, &g.style, &mut pix, o.scale, -lo * o.scale, o.aa);
    if o.graph {
        let pen = paint([38, 126, 217, 220], o.aa);
        let xf = Transform::from_row(o.scale, 0., 0., o.scale, -lo.x * o.scale, -lo.y * o.scale);
        let mut pb = tiny_skia::PathBuilder::new();
        for e in &g.edges {
            let (a, b) = (g.nodes[e.a].p, g.nodes[e.b].p);
            pb.move_to(a.x, a.y);
            pb.line_to(b.x, b.y);
        }
        if let Some(p) = pb.finish() {
            pix.stroke_path(
                &p,
                &pen,
                &Stroke {
                    width: 1.5,
                    ..Stroke::default()
                },
                xf,
                None,
            )
        }
        for n in &g.nodes {
            if let Some(p) = tiny_skia::PathBuilder::from_circle(n.p.x, n.p.y, 3.5) {
                pix.fill_path(&p, &pen, tiny_skia::FillRule::Winding, xf, None)
            }
        }
    }
    pix.encode_png().map_err(|e| e.to_string())
}
fn svg_header(w: &Weave, g: &Graph, o: Output) -> String {
    let (lo, size) = frame(w, g, o.graph);
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"{} {} {} {}\">\n<title>Knotter RS</title>\n",size.x,size.y,lo.x,lo.y,size.x,size.y)
}
fn svg_data(path: &tiny_skia::Path) -> String {
    let mut d = String::new();
    for seg in path.segments() {
        match seg {
            Seg::MoveTo(p) => write!(d, "M{} {} ", p.x, p.y),
            Seg::LineTo(p) => write!(d, "L{} {} ", p.x, p.y),
            Seg::QuadTo(p, q) => write!(d, "Q{} {} {} {} ", p.x, p.y, q.x, q.y),
            Seg::CubicTo(p, q, r) => {
                write!(d, "C{} {} {} {} {} {} ", p.x, p.y, q.x, q.y, r.x, r.y)
            }
            Seg::Close => write!(d, "Z "),
        }
        .unwrap();
    }
    d
}
pub fn svg(w: &Weave, g: &Graph, o: Output) -> String {
    let (lo, size) = frame(w, g, o.graph);
    let mut s = svg_header(w, g, o);
    if o.white {
        writeln!(
            s,
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"white\"/>",
            lo.x, lo.y, size.x, size.y
        )
        .unwrap()
    }
    let join = match g.style.join {
        Join::Round => "round",
        Join::Miter => "miter",
        Join::Bevel => "bevel",
    };
    writeln!(
        s,
        "<g fill=\"none\" stroke-linecap=\"butt\" stroke-linejoin=\"{join}\">"
    )
    .unwrap();
    let paths = w.paths.iter().map(svg_data).collect::<Vec<_>>();
    for (i, width, c) in layers(&g.style, w.paths.len()) {
        writeln!(
            s,
            "<path stroke=\"{}\" stroke-width=\"{}\" stroke-opacity=\"{:.5}\" d=\"{}\"/>",
            hex(c),
            width,
            c[3] as f32 / 255.,
            paths[i]
        )
        .unwrap()
    }
    s.push_str("</g>\n");
    if o.graph {
        s.push_str("<g stroke=\"#267ed9\" stroke-width=\"1.5\" fill=\"#267ed9\">\n");
        for e in &g.edges {
            let (a, b) = (g.nodes[e.a].p, g.nodes[e.b].p);
            writeln!(s, "<path d=\"M{} {} L{} {}\"/>", a.x, a.y, b.x, b.y).unwrap()
        }
        for n in &g.nodes {
            writeln!(s, "<circle cx=\"{}\" cy=\"{}\" r=\"3\"/>", n.p.x, n.p.y).unwrap()
        }
        s.push_str("</g>\n");
    }
    s.push_str("</svg>\n");
    s
}
pub fn export(file: &Path, g: &Graph, o: Output) -> Res<()> {
    let w = Weave::build(g);
    if w.paths.is_empty() && (!o.graph || g.nodes.is_empty()) {
        return Err("Draw a connected edge first.".into());
    }
    match file
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_lowercase()
        .as_str()
    {
        "png" => write_file(file, &png(&w, g, o)?),
        "eps" => write_file(file, outline::eps(&w, g, o)?.as_bytes()),
        "svg" if o.outlined => write_file(file, outline::svg(&w, g, o)?.as_bytes()),
        "svg" => write_file(file, svg(&w, g, o).as_bytes()),
        _ => Err("Choose an .svg, .eps or .png filename.".into()),
    }
}
pub fn render_view(
    w: &Weave,
    st: &Style,
    size: Point,
    center: Point,
    zoom: f32,
) -> Option<eframe::egui::ColorImage> {
    let (x, y) = (size.x.ceil() as u32, size.y.ceil() as u32);
    let mut pix = Pixmap::new(x, y)?;
    raster(
        w,
        st,
        &mut pix,
        zoom,
        vec2(x as f32, y as f32) * 0.5 - center * zoom,
        true,
    );
    Some(eframe::egui::ColorImage::from_rgba_premultiplied(
        [x as usize, y as usize],
        pix.data(),
    ))
}
