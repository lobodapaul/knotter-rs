// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from Knotter, copyright (C) 2012–2020 Mattia Basaglia.
// Modified for Knotter RS on 2026-12-12.
use eframe::egui::{vec2, Vec2};
use std::collections::HashSet;
pub type Point = Vec2;
pub type Color = [u8; 4];
pub const BLACK: Color = [0, 0, 0, 255];
pub const TEAL: Color = [16, 113, 107, 255];
pub const GOLD: Color = [204, 138, 44, 255];
pub const INK: Color = [32, 52, 68, 255];
pub const MAX_NODES: usize = 50_000;
pub const MAX_EDGES: usize = 100_000;
pub type Res<T> = Result<T, String>;

macro_rules! choices {
    ($t:ident, $($v:ident => $s:literal),+) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq)]
        pub enum $t { $($v),+ }
        impl $t {
            pub const ALL:&'static [Self]=&[$(Self::$v),+];
            pub fn key(self)->&'static str {match self {$(Self::$v=>$s),+}}
            pub fn label(self)->&'static str {match self {$(Self::$v=>stringify!($v)),+}}
            pub fn parse(s: &str) -> Res<Self> {
                Self::ALL.iter().copied()
                    .find(|a| a.key().eq_ignore_ascii_case(s) || a.label().eq_ignore_ascii_case(s))
                    .ok_or_else(|| format!("Unsupported {}: {}", stringify!($t), s))
            }
        }
    }
}
choices!(Kind,Regular=>"regular",Inverted=>"inverted",Wall=>"wall",Hole=>"hole");
choices!(Shape,Pointed=>"pointed",Round=>"round",Ogee=>"ogee",Polygonal=>"polygonal");
choices!(Join,Round=>"RoundJoin",Bevel=>"BevelJoin",Miter=>"MiterJoin");
impl Kind {
    pub fn next(self) -> Self {
        match self {
            Self::Regular => Self::Inverted,
            Self::Inverted => Self::Wall,
            Self::Wall => Self::Hole,
            Self::Hole => Self::Regular,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cusp {
    pub shape: Shape,
    pub angle: f32,
    pub distance: f32,
    pub curve: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crossing {
    pub gap: f32,
    pub slide: f32,
    pub curve: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeStyle {
    pub shape: Option<Shape>,
    pub angle: Option<f32>,
    pub distance: Option<f32>,
    pub curve: Option<f32>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeStyle {
    pub gap: Option<f32>,
    pub slide: Option<f32>,
    pub curve: Option<f32>,
}
impl NodeStyle {
    pub fn apply(self, c: Cusp) -> Cusp {
        Cusp {
            shape: self.shape.unwrap_or(c.shape),
            angle: self.angle.unwrap_or(c.angle),
            distance: self.distance.unwrap_or(c.distance),
            curve: self.curve.unwrap_or(c.curve),
        }
    }
}
impl EdgeStyle {
    pub fn apply(self, c: Crossing) -> Crossing {
        Crossing {
            gap: self.gap.unwrap_or(c.gap),
            slide: self.slide.unwrap_or(c.slide),
            curve: self.curve.unwrap_or(c.curve),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub cusp: Cusp,
    pub cross: Crossing,
    pub colors: Vec<Color>,
    pub borders: Vec<(f32, Color)>,
    pub width: f32,
    pub join: Join,
}
impl Style {
    pub fn classic() -> Self {
        Self {
            cusp: Cusp {
                shape: Shape::Pointed,
                angle: 225.,
                distance: 32.,
                curve: 24.,
            },
            cross: Crossing {
                gap: 10.,
                slide: 0.5,
                curve: 24.,
            },
            colors: vec![BLACK],
            borders: vec![],
            width: 5.,
            join: Join::Round,
        }
    }
    pub fn thickness(&self) -> f32 {
        self.width + 2. * self.borders.iter().map(|b| b.0).sum::<f32>()
    }
}
impl Default for Style {
    fn default() -> Self {
        Self {
            cusp: Cusp {
                shape: Shape::Round,
                angle: 225.,
                distance: 25.,
                curve: 18.,
            },
            cross: Crossing {
                gap: 20.,
                slide: 0.5,
                curve: 24.,
            },
            colors: vec![TEAL, GOLD],
            borders: vec![(1.5, INK)],
            width: 12.,
            join: Join::Round,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub p: Point,
    pub style: NodeStyle,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    pub a: usize,
    pub b: usize,
    pub kind: Kind,
    pub style: EdgeStyle,
}
impl Edge {
    pub fn new(a: usize, b: usize, kind: Kind) -> Self {
        Self {
            a,
            b,
            kind,
            style: EdgeStyle::default(),
        }
    }
    pub fn ends(self) -> (usize, usize) {
        (self.a.min(self.b), self.a.max(self.b))
    }
}
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Graph {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub style: Style,
}
impl Graph {
    pub fn push(&mut self, p: Point) -> usize {
        let i = self.nodes.len();
        self.nodes.push(Node {
            p,
            style: NodeStyle::default(),
        });
        i
    }
    pub fn link(&mut self, a: usize, b: usize) {
        self.edges.push(Edge::new(a, b, Kind::Regular))
    }
    pub fn connect(&mut self, a: usize, b: usize, k: Kind) -> Option<usize> {
        let edge = Edge::new(a, b, k);
        if a == b
            || self.edges.len() >= MAX_EDGES
            || self.edges.iter().any(|e| e.ends() == edge.ends())
        {
            return None;
        }
        self.edges.push(edge);
        Some(self.edges.len() - 1)
    }
    pub fn remove(&mut self, sel: &HashSet<usize>, edge: Option<usize>) {
        if let Some(i) = edge {
            self.edges.remove(i);
        }
        if sel.is_empty() {
            return;
        }
        let mut map = vec![0; self.nodes.len()];
        let mut id = 0;
        for (i, n) in map.iter_mut().enumerate() {
            *n = id;
            if !sel.contains(&i) {
                id += 1
            }
        }
        self.edges.retain_mut(|e| {
            if sel.contains(&e.a) || sel.contains(&e.b) {
                return false;
            }
            e.a = map[e.a];
            e.b = map[e.b];
            true
        });
        let mut i = 0;
        self.nodes.retain(|_| {
            i += 1;
            !sel.contains(&(i - 1))
        });
    }
    pub fn weld(&mut self, from: usize, to: usize) {
        let mut pairs = HashSet::new();
        self.edges.retain_mut(|e| {
            if e.a == from {
                e.a = to
            }
            if e.b == from {
                e.b = to
            }
            e.a != e.b && pairs.insert(e.ends())
        });
        self.remove(&HashSet::from([from]), None);
    }
    pub fn subset(&self, sel: &HashSet<usize>) -> Self {
        let mut g = self.clone();
        g.remove(
            &(0..self.nodes.len()).filter(|i| !sel.contains(i)).collect(),
            None,
        );
        g
    }
    pub fn append(&mut self, other: &Graph, delta: Point) -> Res<HashSet<usize>> {
        let base = self.nodes.len();
        if base + other.nodes.len() > MAX_NODES || self.edges.len() + other.edges.len() > MAX_EDGES
        {
            return Err("This would exceed the document size limit.".into());
        }
        self.nodes.extend(other.nodes.iter().map(|&n| Node {
            p: n.p + delta,
            ..n
        }));
        self.edges.extend(other.edges.iter().map(|&e| Edge {
            a: e.a + base,
            b: e.b + base,
            ..e
        }));
        Ok((base..self.nodes.len()).collect())
    }
    pub fn bounds(&self) -> (Point, Point) {
        bounds(self.nodes.iter().map(|n| n.p))
    }
    pub fn center(&self) -> Point {
        let (lo, hi) = self.bounds();
        (lo + hi) * 0.5
    }
    pub fn lattice(w: usize, h: usize, s: f32) -> Self {
        let mut g = Self::default();
        for y in 0..h {
            for x in 0..w {
                let i = g.push(vec2(x as f32 * s, y as f32 * s));
                if x > 0 {
                    g.link(i - 1, i)
                }
                if y > 0 {
                    g.link(i - w, i)
                }
            }
        }
        g
    }
    pub fn radial(n: usize, rings: usize, star: bool, s: f32) -> Self {
        use std::f32::consts::{PI, TAU};
        let mut g = Self::default();
        let count = if star { n * 2 } else { n };
        for j in 0..rings {
            for i in 0..count {
                let t = TAU * (i as f32) / (count as f32) - PI * 0.5;
                let r = s
                    * (0.5 / (PI / n as f32).sin()
                        + j as f32
                        + if star && i.is_multiple_of(2) {
                            0.55
                        } else {
                            0.
                        });
                let k = g.push(Vec2::angled(t) * r);
                if i > 0 {
                    g.link(k - 1, k)
                }
                if i + 1 == count {
                    g.link(k, k + 1 - count)
                }
                if j > 0 {
                    g.link(k - count, k)
                }
            }
        }
        g
    }
}
pub fn bounds(mut points: impl Iterator<Item = Point>) -> (Point, Point) {
    let p = points.next().unwrap_or_default();
    points.fold((p, p), |(lo, hi), p| (lo.min(p), hi.max(p)))
}
