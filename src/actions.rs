// SPDX-License-Identifier: GPL-3.0-or-later
// Rust implementations of graph operations and bundled tools in Knotter
// by Mattia Basaglia (2012–2020). Modified for Knotter RS in December 2026.
use crate::{
    editor::{Editor, Tool},
    model::*,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Effect {
    Frame,
    Fill,
    Mirror,
    Random,
    Duplicates,
}
impl Effect {
    pub const ALL: [Self; 5] = [
        Self::Frame,
        Self::Fill,
        Self::Mirror,
        Self::Random,
        Self::Duplicates,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Frame => "Concentric Frame",
            Self::Fill => "Fill Area",
            Self::Mirror => "Mirror",
            Self::Random => "Randomize",
            Self::Duplicates => "Remove Duplicates",
        }
    }
}
pub struct Options {
    pub size: f32,
    pub steps: usize,
    pub join: bool,
    pub replace: bool,
    pub x: bool,
    pub y: bool,
    pub outline: bool,
    pub outset: bool,
    pub thickness: f32,
    pub follow_loop: bool,
}
impl Options {
    pub fn new(kind: Effect, grid: f32) -> Self {
        let size = match kind {
            Effect::Duplicates => 0.1,
            Effect::Random => grid * 0.5,
            _ => grid,
        };
        Self {
            size,
            steps: 2,
            join: true,
            replace: false,
            x: true,
            y: false,
            outline: false,
            outset: false,
            thickness: grid,
            follow_loop: false,
        }
    }
}

fn check_size(g: &Graph) -> Res<()> {
    if g.nodes.len() > MAX_NODES || g.edges.len() > MAX_EDGES {
        return Err("The result exceeds the project size limit.".into());
    }
    if g.nodes
        .iter()
        .any(|n| !n.p.is_finite() || n.p.abs().max_elem() > 1e7)
    {
        return Err("The result extends beyond the project bounds.".into());
    }
    Ok(())
}
fn compact(g: &mut Graph, targets: &[usize]) -> Vec<usize> {
    // Every removed node points directly at a surviving representative.
    let mut new_ids = vec![0; targets.len()];
    let mut nodes = vec![];
    for (i, &keep) in targets.iter().enumerate() {
        if i == keep {
            new_ids[i] = nodes.len();
            nodes.push(g.nodes[i]);
        }
    }
    for (i, &keep) in targets.iter().enumerate() {
        new_ids[i] = new_ids[keep];
    }
    let mut pairs = HashSet::new();
    g.edges.retain_mut(|e| {
        e.a = new_ids[e.a];
        e.b = new_ids[e.b];
        e.a != e.b && pairs.insert(e.ends())
    });
    g.nodes = nodes;
    new_ids
}
fn deduplicate(g: &mut Graph, radius: f32, preserve: usize) -> Vec<usize> {
    let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let mut targets = Vec::with_capacity(g.nodes.len());
    let cell = radius.max(0.000001);
    for (i, node) in g.nodes.iter().enumerate() {
        let p = node.p;
        let (x, y) = (
            (f64::from(p.x) / f64::from(cell)).floor() as i64,
            (f64::from(p.y) / f64::from(cell)).floor() as i64,
        );
        let mut keep = i;
        for a in x - 1..=x + 1 {
            for b in y - 1..=y + 1 {
                if let Some(ids) = buckets.get(&(a, b)) {
                    for &j in ids {
                        if (p - g.nodes[j].p).length_sq() <= radius * radius {
                            keep = keep.min(j);
                        }
                    }
                }
            }
        }
        if i < preserve {
            keep = i;
        }
        if keep == i {
            buckets.entry((x, y)).or_default().push(i);
        }
        targets.push(keep);
    }
    compact(g, &targets)
}
impl Editor {
    pub fn apply_graph(
        &mut self,
        g: Graph,
        selected: HashSet<usize>,
        name: &'static str,
    ) -> Res<()> {
        check_size(&g)?;
        if g != self.g {
            self.begin_named(name);
            self.g = g;
            self.changed();
        }
        self.deselect();
        self.selected = selected;
        self.tool(Tool::Select);
        Ok(())
    }
    pub fn sorted_nodes(&self) -> Vec<usize> {
        let mut ids = self.selected.iter().copied().collect::<Vec<_>>();
        ids.sort_unstable();
        ids
    }
    pub fn link_selected(&mut self, connect: bool) -> Res<()> {
        let ids = self.sorted_nodes();
        if ids.len() < 2 {
            return Err("Select at least two nodes.".into());
        }
        let mut g = self.g.clone();
        if connect {
            if ids.len().saturating_mul(ids.len() - 1) / 2 > MAX_EDGES {
                return Err("Too many pairs. Select fewer nodes.".into());
            }
            let mut pairs: HashSet<_> = g.edges.iter().map(|e| e.ends()).collect();
            for (index, &a) in ids.iter().enumerate() {
                for &b in &ids[index + 1..] {
                    if pairs.insert((a, b)) {
                        g.edges.push(Edge::new(a, b, self.new_kind));
                    }
                }
            }
        } else {
            g.edges
                .retain(|e| !self.selected.contains(&e.a) || !self.selected.contains(&e.b));
        }
        self.apply_graph(
            g,
            self.selected.clone(),
            if connect {
                "Connect nodes"
            } else {
                "Disconnect nodes"
            },
        )
    }
    pub fn merge_selected(&mut self) -> Res<()> {
        let ids = self.sorted_nodes();
        if ids.len() < 2 {
            return Err("Select two or more nodes to merge.".into());
        }
        let mut g = self.g.clone();
        let mut map: Vec<_> = (0..g.nodes.len()).collect();
        let first = ids[0];
        let mut center = Point::ZERO;
        for &id in &ids {
            center += g.nodes[id].p / ids.len() as f32;
            map[id] = first;
        }
        g.nodes[first].p = center;
        let new = compact(&mut g, &map);
        self.apply_graph(g, HashSet::from([new[first]]), "Merge nodes")
    }
    pub fn select_connected(&mut self) {
        if let Some(i) = self.edge.take() {
            let e = self.g.edges[i];
            self.selected.extend([e.a, e.b]);
        }
        let mut adjacent = vec![vec![]; self.g.nodes.len()];
        for e in &self.g.edges {
            adjacent[e.a].push(e.b);
            adjacent[e.b].push(e.a);
        }
        let mut stack = self.sorted_nodes();
        while let Some(i) = stack.pop() {
            for &j in &adjacent[i] {
                if self.selected.insert(j) {
                    stack.push(j);
                }
            }
        }
        self.tool(Tool::Select);
    }
    pub fn toggle_link(&mut self, a: usize, b: usize) -> Res<()> {
        if a == b || a >= self.g.nodes.len() || b >= self.g.nodes.len() {
            return Ok(());
        }
        let edge = Edge::new(a, b, self.new_kind);
        let old = self.g.edges.iter().position(|e| e.ends() == edge.ends());
        if old.is_none() && self.g.edges.len() >= MAX_EDGES {
            return Err("Too many edges.".into());
        }
        self.begin_named("Toggle edge");
        if let Some(i) = old {
            self.g.edges.remove(i);
        } else {
            self.g.edges.push(edge);
        }
        self.deselect();
        self.changed();
        Ok(())
    }
    pub fn nearest_pair(&self, p: Point) -> Option<(usize, usize)> {
        let limit = (3. * self.view.grid.spacing(self.zoom)).powi(2);
        let mut best = [(limit, usize::MAX); 2];
        for (i, node) in self.g.nodes.iter().enumerate() {
            let d = (p - node.p).length_sq();
            if d < best[0].0 {
                best[1] = best[0];
                best[0] = (d, i);
            } else if d < best[1].0 {
                best[1] = (d, i);
            }
        }
        (best[1].1 != usize::MAX).then_some((best[0].1, best[1].1))
    }
    pub fn effect(&mut self, kind: Effect, opt: &Options) -> Res<()> {
        let ids = self.sorted_nodes();
        if ids.is_empty() && kind != Effect::Duplicates {
            return Err("Choose nodes with Select first.".into());
        }
        let mut g = self.g.clone();
        let mut selection = self.selected.clone();
        match kind {
            Effect::Duplicates => {
                let map = deduplicate(&mut g, opt.size, 0);
                selection = ids.iter().map(|&id| map[id]).collect();
            }
            Effect::Random => {
                let mut seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos() as u64;
                let mut random = || {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    (seed >> 32) as f32 / u32::MAX as f32
                };
                for i in ids {
                    g.nodes[i].p +=
                        Point::angled(random() * std::f32::consts::TAU) * (random() * opt.size);
                }
            }
            Effect::Mirror => {
                if !opt.x && !opt.y {
                    return Err("Choose a reflection axis.".into());
                }
                let preserve = g.nodes.len();
                let mut part = self.g.subset(&self.selected);
                for scale in [Point::new(-1., 1.), Point::new(1., -1.), Point::splat(-1.)] {
                    if scale.x < 0. && !opt.x || scale.y < 0. && !opt.y {
                        continue;
                    }
                    for n in &mut part.nodes {
                        n.p = n.p * scale;
                    }
                    selection.extend(g.append(&part, Point::ZERO)?);
                    for n in &mut part.nodes {
                        n.p = n.p * scale;
                    }
                }
                let map = deduplicate(&mut g, 0.0001, preserve);
                selection = selection.iter().map(|&id| map[id]).collect();
            }
            Effect::Frame | Effect::Fill => {
                if ids.len() < 3 {
                    return Err("Select at least three nodes around the area.".into());
                }
                let boundary = if opt.follow_loop || kind == Effect::Frame {
                    match selected_loop(&g, &self.selected) {
                        Some(points) => points,
                        None if kind == Effect::Frame => hull(&g, &ids),
                        None => return Err("Select one closed loop, or choose Convex hull.".into()),
                    }
                } else {
                    hull(&g, &ids)
                };
                if boundary.len() < 3 {
                    return Err("Choose an area with non-collinear nodes.".into());
                }
                let mut part = if kind == Effect::Frame {
                    frames(&boundary, opt)?
                } else {
                    fill(&boundary, opt)?
                };
                if part.nodes.is_empty() {
                    return Err("No nodes fit in the area. Reduce the spacing.".into());
                }
                if opt.replace {
                    g.remove(&self.selected, None);
                }
                let preserve = g.nodes.len();
                part.style = g.style.clone();
                selection = g.append(&part, Point::ZERO)?;
                let map = deduplicate(&mut g, 0.0001, preserve);
                selection = selection.iter().map(|&id| map[id]).collect();
            }
        }
        self.apply_graph(g, selection, kind.name())
    }
}

fn hull(g: &Graph, ids: &[usize]) -> Vec<Point> {
    let mut p: Vec<_> = ids.iter().map(|&i| g.nodes[i].p).collect();
    p.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    p.dedup();
    let mut out: Vec<Point> = vec![];
    for _ in 0..2 {
        let start = out.len();
        for &v in &p {
            while out.len() >= start + 2 {
                let a = out[out.len() - 2];
                let b = out[out.len() - 1];
                if (b - a).rot90().dot(v - a) < 0. {
                    break;
                }
                out.pop();
            }
            out.push(v);
        }
        out.pop();
        p.reverse();
    }
    out
}
fn selected_loop(g: &Graph, ids: &HashSet<usize>) -> Option<Vec<Point>> {
    let mut adj = vec![vec![]; g.nodes.len()];
    for e in &g.edges {
        if ids.contains(&e.a) && ids.contains(&e.b) {
            adj[e.a].push(e.b);
            adj[e.b].push(e.a);
        }
    }
    let start = *ids.iter().min()?;
    let mut i = start;
    let mut prev = usize::MAX;
    let mut out = vec![];
    loop {
        if adj[i].len() != 2 || out.len() >= ids.len() {
            return None;
        }
        out.push(g.nodes[i].p);
        let next = if adj[i][0] != prev {
            adj[i][0]
        } else {
            adj[i][1]
        };
        prev = i;
        i = next;
        if i == start {
            break;
        }
    }
    (out.len() == ids.len()).then_some(out)
}
fn frames(points: &[Point], o: &Options) -> Res<Graph> {
    if points.len() * (o.steps + 1) > MAX_NODES {
        return Err("Too many frame nodes.".into());
    }
    let center = points.iter().copied().fold(Point::ZERO, |a, b| a + b) / points.len() as f32;
    let distance = points.iter().map(|&p| (p - center).length()).sum::<f32>() / points.len() as f32;
    if distance <= 0.001 || o.size >= distance {
        return Err(format!("Use a frame width below {distance:.1}."));
    }
    let mut g = Graph::default();
    for j in 0..=o.steps {
        let k = 1. - (o.size * j as f32) / (distance * o.steps as f32);
        let base = g.nodes.len();
        for &p in points {
            let i = g.push(center + (p - center) * k);
            if i > base {
                g.link(i - 1, i);
            }
            if o.join && j > 0 {
                g.link(i - points.len(), i);
            }
        }
        g.link(g.nodes.len() - 1, base);
    }
    Ok(g)
}
fn fill(poly: &[Point], o: &Options) -> Res<Graph> {
    let (mut lo, mut hi) = bounds(poly.iter().copied());
    if o.outline && o.outset {
        lo -= Point::splat(o.thickness);
        hi += Point::splat(o.thickness);
    }
    let dims = (hi - lo) / o.size;
    let cells = (dims.x.floor() + 1.) * (dims.y.floor() + 1.);
    if !cells.is_finite() || cells > 250000. || cells * poly.len() as f32 > 40_000_000. {
        return Err("This fill is too dense. Increase the spacing.".into());
    }
    let mut graph = Graph::default();
    let mut above = vec![None; dims.x as usize + 1];
    for y in 0..=dims.y as usize {
        let mut left = None;
        for (x, up) in above.iter_mut().enumerate() {
            let p = lo + Point::new(x as f32, y as f32) * o.size;
            let mut inside = false;
            let mut distance = f32::INFINITY;
            for (a, b) in poly
                .iter()
                .copied()
                .zip(poly.iter().copied().cycle().skip(1))
            {
                let d = b - a;
                if (a.y > p.y) != (b.y > p.y) && p.x < a.x + d.x * (p.y - a.y) / d.y {
                    inside = !inside;
                }
                let q = a + d * ((p - a).dot(d) / d.length_sq().max(1e-12)).clamp(0., 1.);
                distance = distance.min((p - q).length_sq());
            }
            let border = distance < 0.000001;
            let keep = if o.outline {
                border || (inside != o.outset && distance <= o.thickness * o.thickness)
            } else {
                inside || border
            };
            let next = if keep {
                if graph.nodes.len() >= MAX_NODES {
                    return Err("Too many nodes. Increase the spacing.".into());
                }
                let i = graph.push(p);
                if let Some(j) = left {
                    graph.link(j, i);
                }
                if let Some(j) = *up {
                    graph.link(j, i);
                }
                Some(i)
            } else {
                None
            };
            *up = next;
            left = next;
        }
    }
    Ok(graph)
}

// Deliberately restricted to drawing operations. A failed script never mutates the original.
pub fn script(editor: &mut Editor, input: &str) -> Res<String> {
    let mut ed = Editor::new(editor.g.clone(), None);
    ed.selected = editor.selected.clone();
    let number = |s: &str| {
        s.parse::<f32>()
            .ok()
            .filter(|v| v.is_finite() && v.abs() <= 1e7)
            .ok_or_else(|| format!("Invalid number {s}"))
    };
    for (line_no, line) in input.lines().enumerate() {
        if line_no >= 1000 {
            return Err("Use at most 1,000 commands.".into());
        }
        let words = line.split_whitespace().collect::<Vec<_>>();
        let index = |s: &str| {
            s.parse::<usize>()
                .ok()
                .filter(|&i| i > 0 && i <= ed.g.nodes.len())
                .map(|i| i - 1)
                .ok_or_else(|| format!("No node {s}"))
        };
        match words.as_slice() {
            [] => continue,
            ["node", x, y] => {
                let i = ed.g.push(Point::new(number(x)?, number(y)?));
                ed.selected.insert(i);
            }
            ["edge", i, j] => {
                let (a, b) = (index(i)?, index(j)?);
                ed.g.connect(a, b, Kind::Regular)
                    .ok_or("Cannot create that edge.")?;
            }
            ["select", items @ ..] => {
                ed.selected = items.iter().map(|s| index(s)).collect::<Res<_>>()?;
            }
            ["all"] => ed.select_all(),
            ["linked"] => ed.select_connected(),
            ["merge"] => ed.merge_selected()?,
            ["connect"] => ed.link_selected(true)?,
            ["disconnect"] => ed.link_selected(false)?,
            ["move", x, y] => {
                ed.transform(0., Point::splat(1.), Point::new(number(x)?, number(y)?))
            }
            ["rotate", a] => ed.transform(number(a)?, Point::splat(1.), Point::ZERO),
            ["scale", s] => ed.transform(0., Point::splat(number(s)? / 100.), Point::ZERO),
            _ => {
                return Err(format!(
                    "Unknown command or missing argument on line {}.",
                    line_no + 1
                ))
            }
        }
        check_size(&ed.g)?;
    }
    editor.apply_graph(ed.g, ed.selected, "Script commands")?;
    Ok(format!(
        "{} nodes, {} edges, {} selected",
        editor.g.nodes.len(),
        editor.g.edges.len(),
        editor.selected.len()
    ))
}
