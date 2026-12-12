// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from Knotter, copyright (C) 2012–2020 Mattia Basaglia.
// Modified for Knotter RS on 2026-12-12.
//! The port order and cusp geometry follow Knotter's graph, edge_type and
//! node_cusp_shape implementation. Each node sorts its incident edges just once.
//! Each port then has one partner across the node and one across the edge.
use crate::model::*;
use eframe::egui::vec2;
use std::f32::consts::{FRAC_1_SQRT_2, TAU};
use tiny_skia::{Path, PathBuilder};

#[derive(Clone, Copy, Default)]
struct Port {
    p: Point,
    control: Point,
    partner: usize,
    tip: Option<Point>,
}
pub struct Weave {
    pub paths: Vec<Path>,
    pub lo: Point,
    pub hi: Point,
}

fn joint(path: &mut PathBuilder, a: Port, b: Port, c: Cusp) {
    let (p, q) = (a.p, b.p);
    let (u, v) = (a.control, b.control);
    if let Some(t) = a.tip {
        match c.shape {
            Shape::Pointed => {
                path.quad_to(u.x, u.y, t.x, t.y);
                path.quad_to(v.x, v.y, q.x, q.y);
            }
            Shape::Polygonal => {
                for pt in [u, t, v, q] {
                    path.line_to(pt.x, pt.y)
                }
            }
            Shape::Round | Shape::Ogee => {
                let (x, y) = if c.shape == Shape::Round {
                    let tangent = (q - p).normalized() * c.curve;
                    (t - tangent, t + tangent)
                } else {
                    (
                        t + (p * 0.8 + q * 0.2 - t).normalized() * c.curve,
                        t + (p * 0.2 + q * 0.8 - t).normalized() * c.curve,
                    )
                };
                path.cubic_to(u.x, u.y, x.x, x.y, t.x, t.y);
                path.cubic_to(y.x, y.y, v.x, v.y, q.x, q.y);
            }
        }
    } else {
        let chord = q - p;
        let len = chord.length();
        let (du, dv) = (u - p, v - q);
        let total = du.length() + dv.length();
        let k = if len < total && (du - dv).dot(chord).abs() >= len * len {
            len / total
        } else {
            1.0
        };
        let (x, y) = (p + du * k, q + dv * k);
        path.cubic_to(x.x, x.y, y.x, y.y, q.x, q.y);
    }
}
// Ports are TL, TR, BL, BR in the local frame of the directed edge.
// 'under' means leave a break in the stroke rather than paint over it.
fn across(kind: Kind, h: usize) -> (usize, bool) {
    let normal = h.is_multiple_of(4) || h % 4 == 3;
    match kind {
        Kind::Regular => (h ^ 3, !normal),
        Kind::Inverted => (h ^ 3, normal),
        Kind::Wall => (h ^ 1, false),
        Kind::Hole => (h ^ 2, false),
    }
}
impl Weave {
    pub fn build(g: &Graph) -> Self {
        let mut ports = vec![Port::default(); g.edges.len() * 4];
        let mut adj = vec![Vec::<(f32, usize)>::new(); g.nodes.len()];
        for (i, e) in g.edges.iter().enumerate() {
            let (a, b) = (g.nodes[e.a].p, g.nodes[e.b].p);
            let style = e.style.apply(g.style.cross);
            let delta = b - a;
            let d = if delta.length_sq() < 1e-12 {
                vec2(1., 0.)
            } else {
                delta.normalized()
            };
            let up = vec2(d.y, -d.x);
            let mid = a + delta * style.slide;
            let first = i * 4;
            adj[e.a].push(((-d.y).atan2(d.x), first));
            adj[e.b].push((d.y.atan2(-d.x), first + 3));
            for (j, (x, y)) in [(-1., 1.), (1., 1.), (-1., -1.), (1., -1.)]
                .into_iter()
                .enumerate()
            {
                let (offset, direction) = match e.kind {
                    Kind::Wall => (up * y, d * x),
                    Kind::Hole => (d * x, up * y),
                    _ => {
                        let diag = (d * x + up * y) * FRAC_1_SQRT_2;
                        (diag, diag)
                    }
                };
                let p = mid + offset * style.gap * 0.5;
                ports[first + j].p = p;
                ports[first + j].control = p + direction * style.curve;
            }
        }
        for (node, spokes) in g.nodes.iter().zip(adj.iter_mut()) {
            spokes.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let c = node.style.apply(g.style.cusp);
            for (j, &(angle, h)) in spokes.iter().enumerate() {
                let (next, other) = spokes[(j + 1) % spokes.len()];
                let k = other ^ 2;
                let delta = next - angle + if j + 1 == spokes.len() { TAU } else { 0. };
                let tip = if delta.to_degrees() > c.angle {
                    Some(node.p + Point::angled(-angle - delta * 0.5) * c.distance)
                } else {
                    None
                };
                ports[h].partner = k;
                ports[k].partner = h;
                ports[h].tip = tip;
                ports[k].tip = tip;
            }
        }
        let mut used = vec![false; ports.len()];
        let mut paths = vec![];
        let mut cycle = Vec::new();
        for start in 0..ports.len() {
            if used[start] {
                continue;
            }
            cycle.clear();
            let mut h = start;
            let mut cut = None;
            while !used[h] {
                let out = ports[h].partner;
                used[h] = true;
                used[out] = true;
                let (next, under) = across(g.edges[out / 4].kind, out);
                cycle.push((h, out, next, under));
                if under {
                    cut = Some(cycle.len())
                }
                h = next;
            }
            // Start at a gap. No endpoint search or floating-point matching is needed.
            if let Some(i) = cut {
                cycle.rotate_left(i);
            }
            let mut path = PathBuilder::new();
            let mut restart = true;
            for &(h, out, next, under) in &cycle {
                let (a, b) = (ports[h], ports[out]);
                if restart {
                    path.move_to(a.p.x, a.p.y)
                }
                let e = g.edges[h / 4];
                let node = if h.is_multiple_of(2) { e.a } else { e.b };
                joint(&mut path, a, b, g.nodes[node].style.apply(g.style.cusp));
                if !under && b.p != ports[next].p {
                    let p = ports[next].p;
                    path.line_to(p.x, p.y)
                }
                restart = under;
            }
            if cut.is_none() {
                path.close()
            }
            if let Some(p) = path.finish() {
                paths.push(p)
            }
        }
        let (lo, hi) = if paths.is_empty() {
            g.bounds()
        } else {
            bounds(paths.iter().flat_map(|path| {
                let r = path.bounds();
                [vec2(r.left(), r.top()), vec2(r.right(), r.bottom())]
            }))
        };
        let pad = Point::splat(g.style.thickness() * 0.5);
        Self {
            paths,
            lo: lo - pad,
            hi: hi + pad,
        }
    }
}
