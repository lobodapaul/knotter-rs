// SPDX-License-Identifier: GPL-3.0-or-later
//! Expand the same paths, joins, caps and layer order used on the canvas.
//! A single compound path per layer preserves holes and crossing gaps.
use super::{frame, layers, stroke, svg_data, Output};
use crate::{format::hex, model::*, weave::Weave};
use std::fmt::Write;
use tiny_skia::{Path, PathBuilder, PathSegment as Seg, Rect};

fn shapes(w: &Weave, g: &Graph, o: Output, mut emit: impl FnMut(&Path, Color)) -> Res<()> {
    if o.white {
        let (lo, size) = frame(w, g, o.graph);
        let rect = Rect::from_xywh(lo.x, lo.y, size.x, size.y).ok_or("Invalid drawing bounds.")?;
        emit(&PathBuilder::from_rect(rect), [255; 4]);
    }
    for (i, width, color) in layers(&g.style, w.paths.len()) {
        if color[3] == 0 || width <= 0. {
            continue;
        }
        let path = w.paths[i]
            .stroke(&stroke(width, g.style.join), 4.)
            .ok_or_else(|| {
                format!(
                    "Unable to outline strand {}. Check its width and control points.",
                    i + 1
                )
            })?;
        emit(&path, color);
    }
    if o.graph {
        let blue = [38, 126, 217, 255];
        let mut lines = PathBuilder::new();
        for edge in &g.edges {
            let (a, b) = (g.nodes[edge.a].p, g.nodes[edge.b].p);
            if a != b {
                lines.move_to(a.x, a.y);
                lines.line_to(b.x, b.y);
            }
        }
        if let Some(lines) = lines.finish() {
            let outlines = lines
                .stroke(&stroke(1.5, Join::Miter), 4.)
                .ok_or("Unable to outline the construction graph.")?;
            emit(&outlines, blue);
        }
        for node in &g.nodes {
            let dot = PathBuilder::from_circle(node.p.x, node.p.y, 3.75)
                .ok_or("Unable to outline a construction node.")?;
            emit(&dot, blue);
        }
    }
    Ok(())
}

pub fn svg(w: &Weave, g: &Graph, o: Output) -> Res<String> {
    let mut out = super::svg_header(w, g, o);
    shapes(w, g, o, |path, color| {
        writeln!(
            out,
            r#"<path fill="{}" fill-opacity="{:.5}" fill-rule="nonzero" d="{}"/>"#,
            hex(color),
            f32::from(color[3]) / 255.,
            svg_data(path)
        )
        .unwrap();
    })?;
    out.push_str("</svg>\n");
    Ok(out)
}

fn write_eps_path(out: &mut String, path: &Path, color: Color) {
    // EPS has no alpha channel. Composite translucent inks against white.
    let alpha = f32::from(color[3]) / 255.;
    let ink = |channel: u8| 1. - alpha * (1. - f32::from(channel) / 255.);
    writeln!(
        out,
        "{:.6} {:.6} {:.6} setrgbcolor\nnewpath",
        ink(color[0]),
        ink(color[1]),
        ink(color[2])
    )
    .unwrap();
    let mut start = Point::ZERO;
    let mut current = Point::ZERO;
    for segment in path.segments() {
        match segment {
            Seg::MoveTo(p) => {
                start = Point::new(p.x, p.y);
                current = start;
                writeln!(out, "{} {} moveto", p.x, p.y)
            }
            Seg::LineTo(p) => {
                current = Point::new(p.x, p.y);
                writeln!(out, "{} {} lineto", p.x, p.y)
            }
            Seg::QuadTo(q, p) => {
                // Elevate each quadratic exactly to a PostScript cubic.
                let q = Point::new(q.x, q.y);
                let a = current + (q - current) * (2. / 3.);
                current = Point::new(p.x, p.y);
                let b = current + (q - current) * (2. / 3.);
                writeln!(
                    out,
                    "{} {} {} {} {} {} curveto",
                    a.x, a.y, b.x, b.y, p.x, p.y
                )
            }
            Seg::CubicTo(a, b, p) => {
                current = Point::new(p.x, p.y);
                writeln!(
                    out,
                    "{} {} {} {} {} {} curveto",
                    a.x, a.y, b.x, b.y, p.x, p.y
                )
            }
            Seg::Close => {
                current = start;
                writeln!(out, "closepath")
            }
        }
        .unwrap();
    }
    out.push_str("fill\n");
}

pub fn eps(w: &Weave, g: &Graph, o: Output) -> Res<String> {
    let (lo, size) = frame(w, g, o.graph);
    let mut out=format!("%!PS-Adobe-3.0 EPSF-3.0\n%%Creator: Knotter RS {}\n%%Title: Knotter RS artwork\n%%BoundingBox: 0 0 {} {}\n%%HiResBoundingBox: 0 0 {} {}\n%%LanguageLevel: 2\n%%Pages: 1\n%%EndComments\n%%Page: 1 1\ngsave\n{} {} translate\n1 -1 scale\n",
        env!("CARGO_PKG_VERSION"),size.x.ceil(),size.y.ceil(),size.x,size.y,-lo.x,lo.y+size.y);
    shapes(w, g, o, |path, color| write_eps_path(&mut out, path, color))?;
    out.push_str("grestore\nshowpage\n%%EOF\n");
    Ok(out)
}
