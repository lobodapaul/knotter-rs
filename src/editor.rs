// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{model::*, weave::Weave};
use eframe::egui::{vec2, Vec2};
use std::{
    collections::{HashSet, VecDeque},
    path::PathBuf,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    Select,
    Draw,
    Toggle,
    Mirror,
    Crossing,
    Erase,
    Pan,
}
impl Tool {
    pub const TOOLS: [(Self, &'static str, &'static str); 7] = [
        (
            Self::Select,
            "Select",
            "V   Drag nodes or a selection box. Double-click an edge to split it.",
        ),
        (
            Self::Draw,
            "Edge Chain",
            "D   Click to add nodes and connect them. Right-click or Esc ends the line.",
        ),
        (
            Self::Toggle,
            "Toggle Edges",
            "T   Drag between two nodes, click a link, or click a gap to toggle an edge.",
        ),
        (
            Self::Mirror,
            "Mirror",
            "M   Draw mirrored strands. Right-click or Esc ends the chain.",
        ),
        (
            Self::Crossing,
            "Crossing",
            "C   Click an edge to cycle its type. Right-click to inspect.",
        ),
        (
            Self::Erase,
            "Erase",
            "E   Click a node or edge to remove it.",
        ),
        (Self::Pan, "Pan", "H   Drag to pan. Scroll to zoom."),
    ];
}
pub struct Editor {
    pub g: Graph,
    pub w: Weave,
    pub revision: u64,
    pub file: Option<PathBuf>,
    pub selected: HashSet<usize>,
    pub edge: Option<usize>,
    pub anchor: Option<usize>,
    pub tool: Tool,
    pub view: crate::preferences::Preferences,
    pub overlay: bool,
    pub fit: bool,
    pub zoom: f32,
    pub center: Point,
    pub new_kind: Kind,
    pub mirror: crate::mirror::Mirror,
    past: VecDeque<(Graph, &'static str)>,
    future: Vec<(Graph, &'static str)>,
    pub rotate_handles: bool,
    saved: Graph,
    pub dirty: bool,
    clipboard: Option<Graph>,
    pub edited: bool,
}
impl Editor {
    pub fn new(g: Graph, file: Option<PathBuf>) -> Self {
        let empty = g.nodes.is_empty();
        Self {
            w: Weave::build(&g),
            revision: 1,
            saved: g.clone(),
            mirror: crate::mirror::Mirror::new(g.center()),
            g,
            file,
            selected: HashSet::new(),
            edge: None,
            anchor: None,
            tool: if empty { Tool::Draw } else { Tool::Select },
            view: Default::default(),
            overlay: empty,
            fit: true,
            zoom: 1.,
            center: Point::ZERO,
            new_kind: Kind::Regular,
            past: VecDeque::new(),
            rotate_handles: false,
            future: vec![],
            dirty: false,
            clipboard: None,
            edited: false,
        }
    }
    pub fn load(&mut self, g: Graph, path: Option<PathBuf>) {
        let view = self.view;
        let clipboard = self.clipboard.take();
        let revision = self.revision;
        *self = Self::new(g, path);
        self.revision = revision + 1;
        self.view = view;
        self.clipboard = clipboard;
    }
    pub fn mark_saved(&mut self, path: PathBuf) {
        self.saved = self.g.clone();
        self.file = Some(path);
        self.dirty = false;
    }
    pub fn deselect(&mut self) {
        self.selected.clear();
        self.edge = None;
        self.anchor = None
    }
    pub fn tool(&mut self, t: Tool) {
        self.mirror.picking = false;
        self.tool = t;
        self.anchor = None;
        self.overlay = true;
    }
    pub fn history(&self) -> (bool, bool) {
        (!self.past.is_empty(), !self.future.is_empty())
    }
    // One snapshot per gesture. Bound memory for high node counts.
    pub fn history_entries(&self) -> (usize, Vec<&'static str>) {
        (
            self.past.len(),
            self.past
                .iter()
                .chain(self.future.iter().rev())
                .map(|(_, name)| *name)
                .collect(),
        )
    }
    pub fn go_to(&mut self, step: usize) {
        self.finish_gesture();
        if step > self.past.len() + self.future.len() {
            return;
        }
        while self.past.len() != step {
            self.undo(self.past.len() < step);
        }
    }
    pub fn begin(&mut self) {
        self.begin_named("Edit design");
    }
    pub fn begin_named(&mut self, name: &'static str) {
        if !self.edited {
            self.past.push_back((self.g.clone(), name));
            let bytes =
                |g: &Graph| g.nodes.len() * size_of::<Node>() + g.edges.len() * size_of::<Edge>();
            let mut used: usize = self.past.iter().map(|(g, _)| bytes(g)).sum();
            while self.past.len() > 1 && (self.past.len() > 100 || used > 64 * 1024 * 1024) {
                used -= bytes(&self.past.pop_front().unwrap().0);
            }
            self.future.clear();
            self.edited = true;
        }
    }
    pub fn finish_gesture(&mut self) {
        if self.edited && self.past.back().is_some_and(|(g, _)| g == &self.g) {
            self.past.pop_back();
        }
        self.edited = false;
    }
    pub fn changed(&mut self) {
        self.w = Weave::build(&self.g);
        self.revision += 1;
        self.dirty = self.g != self.saved;
    }
    pub fn undo(&mut self, redo: bool) {
        self.finish_gesture();
        let state = if redo {
            self.future.pop()
        } else {
            self.past.pop_back()
        };
        if let Some((mut g, name)) = state {
            std::mem::swap(&mut self.g, &mut g);
            if redo {
                self.past.push_back((g, name))
            } else {
                self.future.push((g, name))
            }
            self.deselect();
            self.changed();
        }
    }
    pub fn select_all(&mut self) {
        self.deselect();
        self.selected.extend(0..self.g.nodes.len());
        self.tool(Tool::Select)
    }
    pub fn snap(&self, p: Point) -> Point {
        let grid = self.view.grid;
        if grid.snap {
            grid.shape.nearest(p, grid.spacing(self.zoom))
        } else {
            p
        }
    }
    pub fn mirror_target(&self, node: Option<usize>, p: Point) -> Point {
        if let Some(i) = node {
            self.g.nodes[i].p
        } else if self.view.grid.snap {
            self.snap(p)
        } else {
            self.mirror.snap(p, self.zoom)
        }
    }
    pub fn mirror_plan(&self, node: Option<usize>, p: Point) -> crate::mirror::Plan {
        let target = self.mirror_target(node, p);
        self.mirror.plan(
            self.anchor.map(|i| self.g.nodes[i].p),
            target,
            self.new_kind,
        )
    }
    fn draw_mirror(&mut self, node: Option<usize>, p: Point) -> Res<()> {
        if self.mirror.picking {
            self.mirror.center = node.map_or_else(|| self.snap(p), |i| self.g.nodes[i].p);
            self.mirror.picking = false;
            self.deselect();
            return Ok(());
        }
        let plan = self.mirror_plan(node, p);
        if self
            .anchor
            .is_some_and(|i| (self.g.nodes[i].p - plan.points[0]).length() < 0.001)
        {
            self.deselect();
            return Ok(());
        }
        let mut next = self.g.clone();
        let index = plan.insert(&mut next)?;
        if next != self.g {
            self.begin_named("Mirror drawing");
            self.g = next;
            self.changed();
        }
        self.deselect();
        self.anchor = Some(index);
        self.selected.insert(index);
        Ok(())
    }
    pub fn draw(&mut self, node: Option<usize>, p: Point) -> Res<()> {
        if self.tool == Tool::Mirror {
            return self.draw_mirror(node, p);
        }
        let previous = self.anchor;
        let p = self.snap(p);
        let node = node.or_else(|| {
            self.g
                .nodes
                .iter()
                .position(|n| (n.p - p).length_sq() < 1e-6)
        });
        if previous.is_some() && previous == node {
            self.deselect();
            return Ok(());
        }
        if previous.is_some() && self.g.edges.len() >= MAX_EDGES {
            return Err("Too many edges.".into());
        }
        if node.is_none() && self.g.nodes.len() >= MAX_NODES {
            return Err("Too many nodes.".into());
        }
        let index = if let Some(i) = node {
            i
        } else {
            self.begin_named("Edge chain");
            self.g.push(p)
        };
        if let Some(a) = previous {
            self.begin_named("Edge chain");
            self.g.connect(a, index, self.new_kind);
        }
        self.deselect();
        self.selected.insert(index);
        self.anchor = Some(index);
        self.changed();
        Ok(())
    }
    pub fn remove(&mut self) {
        if !self.selected.is_empty() || self.edge.is_some() {
            self.begin_named("Erase");
            self.g.remove(&self.selected, self.edge);
            self.deselect();
            self.changed();
        }
    }
    pub fn split(&mut self, i: usize, p: Point) {
        if self.g.nodes.len() >= MAX_NODES || self.g.edges.len() >= MAX_EDGES {
            return;
        }
        let e = self.g.edges[i];
        let p = self.snap(p);
        if [e.a, e.b]
            .iter()
            .any(|&k| (p - self.g.nodes[k].p).length() < 0.01)
        {
            return;
        }
        self.begin_named("Split edge");
        let k = self.g.push(p);
        self.g.edges[i].b = k;
        self.g.edges.push(Edge { a: k, ..e });
        self.deselect();
        self.selected.insert(k);
        self.changed();
    }
    pub fn has_clipboard(&self) -> bool {
        self.clipboard.is_some()
    }
    pub fn copy(&mut self) {
        if !self.selected.is_empty() {
            self.clipboard = Some(self.g.subset(&self.selected))
        } else if let Some(i) = self.edge {
            let e = self.g.edges[i];
            self.clipboard = Some(self.g.subset(&HashSet::from([e.a, e.b])))
        }
    }
    pub fn paste(&mut self) -> Res<()> {
        if let Some(g) = self.clipboard.clone() {
            self.begin_named("Paste");
            let list = self
                .g
                .append(&g, Vec2::splat(self.view.grid.spacing(self.zoom)))?;
            self.deselect();
            self.selected = list;
            self.tool(Tool::Select);
            self.changed();
            self.copy();
        }
        Ok(())
    }
    pub fn insert(&mut self, g: Graph, replace: bool) -> Res<()> {
        self.begin_named("Insert pattern");
        if replace || self.g.nodes.is_empty() {
            self.g = g;
            self.mirror.center = self.g.center();
            self.deselect();
            self.overlay = false;
            self.tool = Tool::Select;
        } else {
            let sel = self.g.append(&g, self.center - g.center())?;
            self.deselect();
            self.selected = sel;
            self.tool(Tool::Select);
        }
        self.fit = true;
        self.changed();
        Ok(())
    }
    pub fn transform(&mut self, angle: f32, scale: Point, translation: Point) {
        if self.selected.is_empty() {
            return;
        }
        let (lo, hi) = bounds(self.selected.iter().map(|&i| self.g.nodes[i].p));
        let center = (lo + hi) * 0.5;
        self.begin_named("Transform nodes");
        let (s, c) = angle.to_radians().sin_cos();
        for &i in &self.selected {
            let p = &mut self.g.nodes[i].p;
            let d = (*p - center) * scale;
            *p = (center + vec2(d.x * c - d.y * s, d.y * c + d.x * s) + translation)
                .clamp(Point::splat(-1e7), Point::splat(1e7));
        }
        self.changed();
    }
    pub fn fit_to(&mut self, size: Point) {
        let (a, b) = self.g.bounds();
        let lo = self.w.lo.min(a);
        let hi = self.w.hi.max(b);
        self.center = (lo + hi) * 0.5;
        self.zoom = if self.g.nodes.is_empty() {
            1.
        } else {
            (size * 0.84 / (hi - lo).max(Vec2::splat(48.)))
                .min_elem()
                .clamp(0.00001, 8.)
        };
        self.fit = false;
    }
    pub fn node_at(&self, p: Point) -> Option<usize> {
        self.g
            .nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (i, (n.p - p).length_sq()))
            .filter(|(_, d)| *d <= (10. / self.zoom).powi(2))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    }
    pub fn edge_at(&self, p: Point) -> Option<usize> {
        self.g
            .edges
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let a = self.g.nodes[e.a].p;
                let d = self.g.nodes[e.b].p - a;
                let t = ((p - a).dot(d) / d.length_sq().max(0.00001)).clamp(0., 1.);
                let dist = (a + t * d - p).length() * self.zoom;
                (dist <= 8.).then_some((i, dist))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|v| v.0)
    }
}
