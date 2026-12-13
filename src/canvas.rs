// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{
    editor::{Editor, Tool},
    model::{Kind, Point},
    render,
};
use eframe::egui::*;
use std::collections::HashSet;
#[derive(Clone, PartialEq)]
struct View {
    revision: u64,
    size: Vec2,
    center: Point,
    zoom: f32,
}
enum Drag {
    Toggle(usize),
    Transform {
        center: Point,
        start: Point,
        rotate: bool,
        base: Vec<(usize, Point)>,
    },
    Move {
        start: Point,
        anchor: usize,
        base: Vec<(usize, Point)>,
    },
    Box {
        from: Pos2,
        original: HashSet<usize>,
    },
    Pan {
        from: Pos2,
        base: Point,
    },
}
#[derive(Default)]
pub struct Canvas {
    view: Option<View>,
    texture: Option<TextureHandle>,
    drag: Option<Drag>,
    pub trace: Option<crate::trace::Trace>,
}
impl Canvas {
    pub fn cancel(&mut self) {
        self.drag = None;
    }
    pub fn show(&mut self, ui: &mut Ui, ed: &mut Editor, enabled: bool) -> Option<String> {
        let (rect, r) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let ctx = ui.ctx();
        let paint = ui.painter_at(rect);
        let dark = ed.view.dark && !ed.view.light_canvas;
        let (paper, blue, mark) = if dark {
            (
                Color32::from_rgb(18, 27, 36),
                Color32::from_rgb(122, 194, 255),
                Color32::from_rgb(255, 153, 92),
            )
        } else {
            (
                Color32::from_rgb(248, 249, 247),
                Color32::from_rgb(30, 104, 199),
                Color32::from_rgb(190, 71, 29),
            )
        };
        paint.rect_filled(rect, 0, paper);
        if ed.fit {
            ed.fit_to(rect.size())
        }
        let (pos, press, mid, down, middle_down, shift, space, scroll, zoom) = ui.input(|i| {
            (
                i.pointer.interact_pos().unwrap_or(rect.center()),
                i.pointer.primary_pressed(),
                i.pointer.button_pressed(PointerButton::Middle),
                i.pointer.primary_down(),
                i.pointer.button_down(PointerButton::Middle),
                i.modifiers.shift,
                i.key_down(Key::Space),
                i.raw_scroll_delta.y,
                i.zoom_delta(),
            )
        });
        let active = enabled && r.hovered() && rect.contains(pos);
        if active && (scroll != 0. || zoom != 1.) {
            let before = (pos - rect.center()) / ed.zoom;
            let factor = if zoom != 1. {
                zoom
            } else {
                (scroll * 0.0036).exp()
            };
            ed.zoom = (ed.zoom * factor).clamp(0.00001, 32.);
            ed.center += before - (pos - rect.center()) / ed.zoom;
        }
        let p = ed.center + (pos - rect.center()) / ed.zoom;

        let mut node = None;
        let mut edge = None;
        let mut err = None;
        if active && ed.overlay {
            node = ed.node_at(p);
            if node.is_none() {
                edge = ed.edge_at(p)
            }
        }
        let corners = |e: &Editor| {
            let (a, b) = crate::model::bounds(e.selected.iter().map(|&i| e.g.nodes[i].p));
            let offset = Point::splat(13. / e.zoom);
            let (a, b) = (a - offset, b + offset);
            [a, b, vec2(a.x, b.y), vec2(b.x, a.y)]
        };
        let handles = ed.overlay && ed.tool == Tool::Select && ed.selected.len() > 1;
        let handle = if active && handles {
            corners(ed)
                .into_iter()
                .find(|&q| (q - p).length() * ed.zoom < 9.)
        } else {
            None
        };
        if active && (mid || press && (space || ed.tool == Tool::Pan)) {
            self.drag = Some(Drag::Pan {
                from: pos,
                base: ed.center,
            });
        } else if let (true, Some(_)) = (press, handle) {
            let [lo, hi, _, _] = corners(ed);
            self.drag = Some(Drag::Transform {
                center: (lo + hi) * 0.5,
                start: p,
                rotate: ed.rotate_handles,
                base: ed.selected.iter().map(|&i| (i, ed.g.nodes[i].p)).collect(),
            });
        } else if active && press {
            if !ed.overlay {
                ed.overlay = true;
                ed.tool = Tool::Select;
            } else {
                match ed.tool {
                    Tool::Draw | Tool::Mirror => {
                        err = ed.draw(node, p).err();
                    }
                    Tool::Toggle => {
                        ed.deselect();
                        if let Some(i) = node {
                            self.drag = Some(Drag::Toggle(i));
                        } else if let Some(i) = edge {
                            let e = ed.g.edges[i];
                            err = ed.toggle_link(e.a, e.b).err();
                        } else if let Some((a, b)) = ed.nearest_pair(p) {
                            err = ed.toggle_link(a, b).err();
                        }
                    }
                    Tool::Crossing => {
                        ed.deselect();
                        if let Some(i) = edge {
                            ed.edge = Some(i);
                            ed.begin_named("Change crossing");
                            ed.g.edges[i].kind = ed.g.edges[i].kind.next();
                            ed.changed();
                        }
                    }
                    Tool::Erase => {
                        ed.deselect();
                        ed.edge = edge;
                        if let Some(i) = node {
                            ed.selected.insert(i);
                        }
                        ed.remove();
                    }
                    Tool::Select => {
                        ed.edge = None;
                        if let Some(i) = node {
                            if shift && ed.selected.contains(&i) {
                                ed.selected.remove(&i);
                            } else {
                                if !shift && !ed.selected.contains(&i) {
                                    ed.selected.clear()
                                }
                                ed.selected.insert(i);
                                self.drag = Some(Drag::Move {
                                    start: p,
                                    anchor: i,
                                    base: ed
                                        .selected
                                        .iter()
                                        .map(|&i| (i, ed.g.nodes[i].p))
                                        .collect(),
                                });
                            }
                        } else if let Some(i) = edge {
                            ed.deselect();
                            ed.edge = Some(i)
                        } else {
                            if !shift {
                                ed.deselect()
                            }
                            self.drag = Some(Drag::Box {
                                from: pos,
                                original: ed.selected.clone(),
                            });
                        }
                    }
                    Tool::Pan => (),
                }
            }
        }
        if active && r.secondary_clicked() {
            if matches!(ed.tool, Tool::Draw | Tool::Mirror) {
                ed.mirror.picking = false;
                ed.deselect()
            } else {
                ed.deselect();
                ed.edge = edge;
                if let Some(i) = node {
                    ed.selected.insert(i);
                }
            }
        }
        if active && r.double_clicked() && ed.tool == Tool::Select {
            if let Some(i) = edge {
                ed.split(i, p)
            }
        }
        let mut selection = None;
        let mut merge = None;
        if !enabled {
            self.cancel()
        }
        match self.drag.as_ref() {
            Some(Drag::Toggle(a)) if !down && active => {
                if let Some(b) = node {
                    err = ed.toggle_link(*a, b).err();
                }
            }
            Some(Drag::Transform {
                center,
                start,
                rotate,
                base,
            }) if base.iter().all(|(i, _)| *i < ed.g.nodes.len()) => {
                let (from, to) = (*start - *center, p - *center);
                if (to - from).length() * ed.zoom > 1. || ed.edited {
                    let mut angle = to.angle() - from.angle();
                    if shift {
                        let step = 15f32.to_radians();
                        angle = (angle / step).round() * step;
                    }
                    let (s, c) = angle.sin_cos();
                    let scale = if shift {
                        Point::splat(to.length() / from.length())
                    } else {
                        to / from
                    };
                    ed.begin_named(if *rotate {
                        "Rotate selection"
                    } else {
                        "Scale selection"
                    });
                    for &(i, initial) in base {
                        let v = initial - *center;
                        let v = if *rotate {
                            vec2(c * v.x - s * v.y, s * v.x + c * v.y)
                        } else {
                            v * scale
                        };
                        ed.g.nodes[i].p =
                            (*center + v).clamp(Point::splat(-1e7), Point::splat(1e7));
                    }
                    ed.changed();
                }
            }

            Some(Drag::Move {
                start,
                anchor,
                base,
            }) if *anchor < ed.g.nodes.len() && base.iter().all(|(i, _)| *i < ed.g.nodes.len()) => {
                let first = base.iter().find(|(i, _)| i == anchor).unwrap().1;
                if (p - *start).length() * ed.zoom > 1. || ed.edited {
                    let delta = ed.snap(first + (p - *start)) - first;
                    if ed.g.nodes[*anchor].p != first + delta {
                        ed.begin_named("Move nodes");
                        for &(i, q) in base {
                            ed.g.nodes[i].p = q + delta
                        }
                        ed.changed();
                    }
                    if base.len() == 1 {
                        merge =
                            ed.g.nodes
                                .iter()
                                .enumerate()
                                .find(|(i, n)| {
                                    *i != *anchor
                                        && (n.p - ed.g.nodes[*anchor].p).length() * ed.zoom < 8.
                                })
                                .map(|(i, _)| i);
                        if let Some(to) = merge {
                            if !down {
                                ed.begin();
                                ed.g.weld(*anchor, to);
                                ed.deselect();
                                ed.changed();
                                merge = None;
                            }
                        }
                    }
                }
            }
            Some(Drag::Pan { from, base }) => ed.center = *base - (pos - *from) / ed.zoom,
            Some(Drag::Box { from, original }) => {
                let area = Rect::from_two_pos(*from, pos);
                ed.selected.clone_from(original);
                for (i, n) in ed.g.nodes.iter().enumerate() {
                    if area.contains(rect.center() + (n.p - ed.center) * ed.zoom) {
                        ed.selected.insert(i);
                    }
                }
                selection = Some(area);
            }
            _ => {}
        }
        if !down && !middle_down {
            self.cancel()
        }
        if active {
            ctx.set_cursor_icon(match ed.tool {
                _ if matches!(self.drag, Some(Drag::Pan { .. })) => CursorIcon::Grabbing,
                _ if space || ed.tool == Tool::Pan => CursorIcon::Grab,
                Tool::Select if node.is_some() => CursorIcon::Move,
                _ if handle.is_some() || matches!(self.drag, Some(Drag::Transform { .. })) => {
                    CursorIcon::Grab
                }
                Tool::Toggle | Tool::Draw | Tool::Mirror | Tool::Erase => CursorIcon::Crosshair,
                _ if edge.is_some() || !ed.overlay => CursorIcon::PointingHand,
                _ => CursorIcon::Default,
            })
        }
        let screen = |v: Point| rect.center() + (v - ed.center) * ed.zoom;
        if let Some(trace) = &self.trace {
            trace.paint(&paint, screen(trace.center), ed.zoom);
        }
        ed.view
            .grid
            .paint(&paint, rect, screen(Vec2::ZERO), ed.zoom, dark);
        let mirror = ed.overlay && ed.tool == Tool::Mirror;
        let rose = if dark {
            Color32::from_rgb(255, 138, 179)
        } else {
            Color32::from_rgb(188, 31, 85)
        };
        if mirror {
            let pivot = screen(ed.mirror.center);
            let reach = rect.size().length() + pivot.distance(rect.center());
            for v in ed.mirror.guides() {
                paint.line_segment(
                    [pivot, pivot + v * reach],
                    Stroke::new(1.3, rose.gamma_multiply(0.58)),
                );
            }
        }
        let px = ctx
            .pixels_per_point()
            .min((8_000_000. / rect.area().max(1.)).sqrt());
        let key = View {
            revision: ed.revision,
            size: rect.size() * px,
            center: ed.center,
            zoom: ed.zoom * px,
        };
        if !ed.w.paths.is_empty() {
            if self.view.as_ref() != Some(&key) {
                if let Some(image) =
                    render::render_view(&ed.w, &ed.g.style, key.size, key.center, key.zoom)
                {
                    match self.texture.as_mut() {
                        None => {
                            self.texture =
                                Some(ctx.load_texture("Knot", image, TextureOptions::LINEAR))
                        }
                        Some(t) => t.set(image, TextureOptions::LINEAR),
                    }
                    self.view = Some(key);
                }
            }
            if let Some(t) = &self.texture {
                paint.image(
                    t.id(),
                    rect,
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
            }
        } else if ed.g.nodes.is_empty() {
            paint.text(
                rect.center() - vec2(0., 14.),
                Align2::CENTER_CENTER,
                "Draw your first knot",
                FontId::proportional(23.),
                if dark {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(30, 61, 63)
                },
            );
            paint.text(
                rect.center() + vec2(0., 18.),
                Align2::CENTER_CENTER,
                "Choose Draw and click two points, or start with a pattern.",
                FontId::proportional(15.),
                if dark {
                    Color32::from_gray(207)
                } else {
                    Color32::from_gray(90)
                },
            );
        }
        if ed.overlay {
            for (i, e) in ed.g.edges.iter().enumerate() {
                let a = screen(ed.g.nodes[e.a].p);
                let b = screen(ed.g.nodes[e.b].p);
                if !rect.intersects(Rect::from_two_pos(a, b)) {
                    continue;
                }
                let selected = ed.edge == Some(i);
                let hovered = edge == Some(i);
                let color = if selected || hovered {
                    mark
                } else {
                    blue.gamma_multiply(0.73)
                };
                let s = Stroke::new(if selected || hovered { 2.5 } else { 1.2 }, color);
                let c = a + (b - a) * e.style.apply(ed.g.style.cross).slide;
                let d = (b - a).normalized();
                let n = vec2(-d.y, d.x);
                paint.line_segment([a, b], s);
                match e.kind {
                    Kind::Wall => {
                        for v in [-2.5, 2.5] {
                            paint.line_segment([a + n * v, b + n * v], s);
                        }
                    }
                    Kind::Hole => {
                        paint.line_segment([c - n * 6., c + n * 6.], s);
                    }
                    Kind::Inverted => {
                        paint.circle(c, 4., paper, s);
                    }
                    Kind::Regular => (),
                }
            }
            for (i, n) in ed.g.nodes.iter().enumerate() {
                let p = screen(n.p);
                if !rect.expand(10.).contains(p) {
                    continue;
                }
                let marked = ed.selected.contains(&i) || ed.anchor == Some(i);
                let color = if marked { mark } else { blue };
                if merge == Some(i) || node == Some(i) {
                    paint.circle_stroke(p, 9., Stroke::new(1.5, color));
                }
                paint.circle(
                    p,
                    if marked { 5.5 } else { 4. },
                    if marked { color } else { paper },
                    Stroke::new(1.8, color),
                );
            }
            if mirror {
                let pivot = screen(ed.mirror.center);
                paint.circle(pivot, 6., paper, Stroke::new(1.8, rose));
                paint.circle_filled(pivot, 2.5, rose);
                if active && !space && self.drag.is_none() {
                    if ed.mirror.picking {
                        let target = screen(node.map_or_else(|| ed.snap(p), |i| ed.g.nodes[i].p));
                        paint.circle_stroke(target, 9., Stroke::new(2., rose));
                    } else {
                        let plan = ed.mirror_plan(node, p);
                        for e in &plan.edges {
                            let ends = [screen(plan.points[e.a]), screen(plan.points[e.b])];
                            paint.line_segment(ends, Stroke::new(2., rose));
                        }
                        for (i, &pt) in plan.points.iter().enumerate() {
                            paint.circle_stroke(
                                screen(pt),
                                if i == 0 { 7. } else { 4.5 },
                                Stroke::new(1.8, if i == 0 { blue } else { rose }),
                            );
                        }
                    }
                }
            }
            if let Some(Drag::Toggle(i)) = self.drag.as_ref() {
                if let Some(n) = ed.g.nodes.get(*i) {
                    paint.line_segment([screen(n.p), pos], Stroke::new(2., blue));
                }
            }
            if ed.tool == Tool::Select && ed.selected.len() > 1 {
                let [a, b, _, _] = corners(ed);
                paint.rect_stroke(
                    Rect::from_two_pos(screen(a), screen(b)),
                    0,
                    Stroke::new(1., blue.gamma_multiply(0.6)),
                    StrokeKind::Inside,
                );
                for q in corners(ed) {
                    let at = screen(q);
                    let fill = if handle == Some(q) { mark } else { paper };
                    if ed.rotate_handles {
                        paint.circle(at, 5., fill, Stroke::new(2., blue));
                    } else {
                        paint.rect(
                            Rect::from_center_size(at, vec2(10., 10.)),
                            2.,
                            fill,
                            Stroke::new(1.8, blue),
                            StrokeKind::Inside,
                        );
                    }
                }
            }
            if ed.tool == Tool::Draw && active {
                let end = screen(node.map_or_else(|| ed.snap(p), |i| ed.g.nodes[i].p));
                if let Some(i) = ed.anchor {
                    paint.line_segment([screen(ed.g.nodes[i].p), end], Stroke::new(1.8, blue));
                }
                paint.circle_stroke(end, 6., Stroke::new(1.5, blue));
            }
        }
        if let Some(area) = selection {
            paint.rect_filled(area, 0, Color32::from_rgba_unmultiplied(42, 118, 202, 24));
            paint.rect_stroke(area, 0, Stroke::new(1., blue), StrokeKind::Inside);
        }
        err
    }
}
