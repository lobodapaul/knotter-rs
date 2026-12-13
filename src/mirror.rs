// SPDX-License-Identifier: GPL-3.0-or-later
//! Mirror drawing in document coordinates. A preview and its click use the
//! same set of transformed endpoints. Only ordinary nodes and edges are saved.
use crate::model::{Edge, Graph, Kind, Point, Res, MAX_EDGES, MAX_NODES};
use std::f64::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mirror {
    pub center: Point,
    pub count: u8,
    pub reflect: bool,
    pub join: bool,
    pub angle: i16,
    pub picking: bool,
}
impl Mirror {
    pub const MAX: u8 = 64;
    pub fn new(center: Point) -> Self {
        Self {
            center,
            count: 4,
            reflect: true,
            join: true,
            angle: 0,
            picking: false,
        }
    }
    pub fn guides(self) -> impl Iterator<Item = Point> {
        let rays = usize::from(self.count) * if self.reflect { 2 } else { 1 };
        let angle = if self.reflect { self.angle } else { 0 };
        (0..rays).map(move |i| {
            let (s, c) =
                (f64::from(angle - 90).to_radians() + TAU * i as f64 / rays as f64).sin_cos();
            Point::new(c as f32, s as f32)
        })
    }
    // A small magnetic area lets the two sides meet on a guide precisely.
    pub fn snap(self, p: Point, zoom: f32) -> Point {
        let delta = p - self.center;
        if delta.length() * zoom < 7. {
            return self.center;
        }
        if !self.reflect {
            return p;
        }
        let tolerance = (5. / zoom).min(delta.length() * 0.4 / f32::from(self.count));
        self.guides()
            .find_map(|v| {
                let projected = v * v.dot(delta);
                let distance = (projected - delta).length();
                (distance <= tolerance).then_some(if distance < 0.0001 {
                    p
                } else {
                    self.center + projected
                })
            })
            .unwrap_or(p)
    }
    pub fn plan(self, start: Option<Point>, end: Point, kind: Kind) -> Plan {
        let mut plan = Plan::default();
        let mut tips = vec![];
        for i in 0..self.count {
            let angle = TAU * f64::from(i) / f64::from(self.count);
            for reflected in [false, true] {
                if reflected && !self.reflect {
                    continue;
                }
                // Reflection about the vertical, followed by a rotation
                // through twice the guide angle, and the sector rotation.
                let theta = if reflected {
                    angle + 2. * f64::from(self.angle).to_radians()
                } else {
                    angle
                };
                let (s, c) = theta.sin_cos();
                // Quarter turns should land exactly on the original lattice.
                let zero = |v: f64| if v.abs() < 1e-12 { 0. } else { v };
                let (s, c) = (zero(s), zero(c));
                let transform = |p: Point| {
                    if !reflected && i == 0 {
                        return p;
                    }
                    let x = f64::from(p.x) - f64::from(self.center.x);
                    let y = f64::from(p.y) - f64::from(self.center.y);
                    let x = if reflected { -x } else { x };
                    Point::new(
                        (f64::from(self.center.x) + c * x - s * y) as f32,
                        (f64::from(self.center.y) + s * x + c * y) as f32,
                    )
                };
                let to = plan.point(transform(end));
                if let Some(p) = start {
                    let from = plan.point(transform(p));
                    // Reflection reverses a crossing's handedness.
                    let mirrored = match (reflected, kind) {
                        (true, Kind::Regular) => Kind::Inverted,
                        (true, Kind::Inverted) => Kind::Regular,
                        _ => kind,
                    };
                    plan.connect(from, to, mirrored);
                } else if !tips.contains(&to) {
                    tips.push(to);
                }
            }
        }
        if self.join && tips.len() > 1 {
            // Join neighboring starts around the pivot, never in transform
            // order (which would draw chords through the middle).
            tips.sort_by(|&a, &b| {
                let angle = |i: usize| (plan.points[i] - self.center).angle();
                angle(a).total_cmp(&angle(b))
            });
            for i in 0..tips.len() {
                plan.connect(tips[i], tips[(i + 1) % tips.len()], kind);
            }
        }
        plan
    }
}

#[derive(Default)]
pub struct Plan {
    pub points: Vec<Point>,
    pub edges: Vec<Edge>,
}
fn coincident(a: Point, b: Point) -> bool {
    let scale = a.abs().max(b.abs()).max_elem();
    (a - b).length() <= (2. * f32::EPSILON * scale).max(0.001)
}
impl Plan {
    fn point(&mut self, p: Point) -> usize {
        if let Some(i) = self.points.iter().position(|&q| coincident(p, q)) {
            return i;
        }
        self.points.push(p);
        self.points.len() - 1
    }
    fn connect(&mut self, a: usize, b: usize, kind: Kind) {
        let edge = Edge::new(a, b, kind);
        if a != b && !self.edges.iter().any(|e| e.ends() == edge.ends()) {
            self.edges.push(edge);
        }
    }
    pub fn insert(&self, graph: &mut Graph) -> Res<usize> {
        let mut ids = Vec::with_capacity(self.points.len());
        let mut new = vec![];
        for &p in &self.points {
            if !p.is_finite() || p.abs().max_elem() > 1e7 {
                return Err("A mirrored point is outside the project bounds.".into());
            }
            let id = graph
                .nodes
                .iter()
                .position(|n| coincident(n.p, p))
                .unwrap_or_else(|| {
                    new.push(p);
                    graph.nodes.len() + new.len() - 1
                });
            ids.push(id);
        }
        let mut edges = vec![];
        for e in &self.edges {
            let edge = Edge::new(ids[e.a], ids[e.b], e.kind);
            if edge.a != edge.b
                && !graph
                    .edges
                    .iter()
                    .chain(&edges)
                    .any(|old| old.ends() == edge.ends())
            {
                edges.push(edge);
            }
        }
        if graph.nodes.len() + new.len() > MAX_NODES || graph.edges.len() + edges.len() > MAX_EDGES
        {
            return Err(
                "These mirrors would exceed the project size limit. Reduce the count.".into(),
            );
        }
        for p in new {
            graph.push(p);
        }
        graph.edges.extend(edges);
        Ok(ids[0])
    }
}
