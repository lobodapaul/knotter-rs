// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{app::App, editor::Editor, format, inspector, model::*, render, weave::Weave};
use eframe::egui::{self, pos2, vec2, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect};
#[test]
fn upstream_alphabet() {
    assert_eq!(format::GLYPHS.len(), 72);
    let mut edges = 0;
    for &(key, s) in format::GLYPHS {
        let g = format::parse(s).unwrap_or_else(|err| panic!("{key}: {err}"));
        edges += g.edges.len();
        let saved = format::encode(&g);
        let loaded = format::parse(&saved).unwrap();
        assert_eq!(loaded, g, "letter {key}");
        let w = Weave::build(&g);
        assert!(!w.paths.is_empty());
        let svg = render::svg(&w, &g, Default::default());
        roxmltree::Document::parse(&svg).unwrap();
        assert!(!svg.contains("NaN"));
    }
    assert_eq!(edges, 2576);
}
#[test]
fn legacy_format_and_local_styles() {
    let g=format::parse(r##"<knot version="2"><style><cusp><min-angle>200</min-angle><style>ogee</style><gap>8</gap></cusp><stroke color="#0c1234" alpha="123" width="6"><point>round</point></stroke><outline color="#222222" width="2"/></style><graph>
    <node id="a" x="-8" y="1"><custom-style><distance>4</distance></custom-style><edge type="wall" target="b"/></node><node id="b" x="50" y="73"><edge target="a"/></node></graph></knot>"##).unwrap();
    assert_eq!(g.style.colors, vec![[12, 18, 52, 123]]);
    assert_eq!(g.edges.len(), 1);
    assert_eq!(g.edges[0].kind, Kind::Wall);
    assert_eq!(g.style.cusp.shape, Shape::Ogee);
    assert_eq!(g.nodes[0].style.distance, Some(4.));
    assert_eq!(format::parse(&format::encode(&g)).unwrap(), g);
}
#[test]
fn style_roundtrip_and_mixed_topologies() {
    let mut g = Graph::lattice(8, 7, 64.);
    for (i, n) in g.nodes.iter_mut().enumerate() {
        n.style.shape = Some(Shape::ALL[i % 4]);
        n.style.angle = Some(120.);
    }
    for (i, e) in g.edges.iter_mut().enumerate() {
        e.kind = Kind::ALL[i % 4];
        e.style = EdgeStyle {
            slide: Some(0.38),
            gap: Some(12.),
            curve: Some(14.),
        };
    }
    g.style.borders.push((0.75, [130, 158, 181, 93]));
    g.style.join = Join::Bevel;
    assert_eq!(format::parse(&format::encode(&g)).unwrap(), g);
    let w = Weave::build(&g);
    assert!(w.paths.len() > 1);
    assert!(w.hi.is_finite());
    for p in w.paths {
        assert!(p
            .points()
            .iter()
            .all(|p| p.x.is_finite() && p.y.is_finite()));
    }
}
#[test]
fn malformed_graphs_fail() {
    let g = Graph::lattice(3, 2, 64.);
    let s = format::encode(&g);
    for x in [
        s.replace("version=\"4\"", "version=\"99\""),
        s.replace("x=\"0\"", "x=\"NaN\""),
        s.replace("id=\"node_0\"", "id=\"node_1\""),
        s.replace("v1=\"node_0\"", "v1=\"missing\""),
        s.replace("regular", "custom_plugin"),
        s.replace("SolidPattern", "Dense4Pattern"),
    ] {
        assert!(format::parse(&x).is_err());
    }
}
#[test]
fn original_reference_dimensions_and_pixels() {
    let g = Graph {
        style: Style::classic(),
        ..Graph::lattice(5, 5, 64.)
    };
    let w = Weave::build(&g);
    assert_eq!(w.paths.len(), 5);
    let size = w.hi - w.lo;
    assert!((size.x - 306.255).abs() < 0.02);
    assert!((size.y - 306.255).abs() < 0.02);
    let mut px = tiny_skia::Pixmap::new(306, 306).unwrap();
    render::raster(&w, &g.style, &mut px, 1., -w.lo, true);
    let reference =
        tiny_skia::Pixmap::decode_png(include_bytes!("../benchmark/qt-reference.png")).unwrap();
    let mae = px
        .pixels()
        .iter()
        .zip(reference.pixels())
        .map(|(a, b)| f64::from(a.alpha().abs_diff(b.alpha())))
        .sum::<f64>()
        / 306.
        / 306.
        / 255.;
    assert!(mae < 0.015, "mean alpha error {mae}");
}
#[test]
fn png_sizes_and_transparency() {
    let g = Graph::radial(12, 3, false, 64.);
    let w = Weave::build(&g);
    for white in [false, true] {
        let opt = render::Output {
            white,
            graph: true,
            scale: 1.5,
            ..Default::default()
        };
        let png = render::png(&w, &g, opt).unwrap();
        let img = tiny_skia::Pixmap::decode_png(&png).unwrap();
        assert_eq!((img.width(), img.height()), render::dimensions(&w, &g, opt));
        assert_eq!(img.pixels()[0].alpha(), if white { 255 } else { 0 });
    }
    assert!(render::png(
        &w,
        &g,
        render::Output {
            scale: 90.,
            ..Default::default()
        }
    )
    .is_err());
}
#[test]
fn draw_split_copy_delete_undo() {
    let mut e = Editor::new(Graph::default(), None);
    for i in 0..3 {
        e.draw(None, vec2(64. * i as f32, 0.)).unwrap();
        e.finish_gesture();
    }
    e.split(0, vec2(32., 0.));
    e.finish_gesture();
    assert_eq!(e.g.nodes.len(), 4);
    assert_eq!(e.g.edges.len(), 3);
    e.select_all();
    e.copy();
    e.paste().unwrap();
    e.finish_gesture();
    assert_eq!(e.g.edges.len(), 6);
    e.remove();
    e.finish_gesture();
    assert_eq!(e.g.nodes.len(), 4);
    e.undo(false);
    assert_eq!(e.g.nodes.len(), 8);
    e.undo(true);
    assert_eq!(e.g.nodes.len(), 4);
    e.g.weld(3, 0);
    assert_eq!(e.g.edges.len(), 2);
    assert_eq!(e.g, format::parse(&format::encode(&e.g)).unwrap());
}
pub(crate) fn frame(
    ctx: &egui::Context,
    app: &mut App,
    events: Vec<Event>,
    size: Point,
) -> egui::FullOutput {
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        events,
        ..Default::default()
    };
    ctx.run(input, |ctx| app.frame(ctx))
}
pub(crate) fn pointer(p: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}
fn click(ctx: &egui::Context, app: &mut App, p: Pos2, size: Point) {
    frame(
        ctx,
        app,
        vec![Event::PointerMoved(p), pointer(p, true)],
        size,
    );
    frame(ctx, app, vec![pointer(p, false)], size);
}
pub(crate) fn key(k: Key, pressed: bool) -> Event {
    Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}
#[test]
fn simulated_canvas_clicks_and_keys() {
    let ctx = egui::Context::default();
    inspector::setup(&ctx);
    let mut app = App::new(None);
    app.ed.load(Graph::default(), None);
    let size = vec2(1100., 770.);
    frame(&ctx, &mut app, vec![], size);
    frame(&ctx, &mut app, vec![], size);
    for p in [pos2(180., 225.), pos2(310., 225.), pos2(310., 340.)] {
        click(&ctx, &mut app, p, size);
    }
    assert_eq!(app.ed.g.nodes.len(), 3);
    assert_eq!(app.ed.g.edges.len(), 2);
    frame(
        &ctx,
        &mut app,
        vec![key(Key::C, true), key(Key::C, false)],
        size,
    );
    click(&ctx, &mut app, pos2(242., 225.), size);
    assert_eq!(app.ed.g.edges[0].kind, Kind::Inverted);
    frame(
        &ctx,
        &mut app,
        vec![key(Key::V, true), key(Key::V, false)],
        size,
    );
    let p = pos2(180., 225.);
    let q = pos2(150., 265.);
    let before = app.ed.g.nodes[0].p;
    frame(
        &ctx,
        &mut app,
        vec![Event::PointerMoved(p), pointer(p, true)],
        size,
    );
    frame(&ctx, &mut app, vec![Event::PointerMoved(q)], size);
    frame(&ctx, &mut app, vec![pointer(q, false)], size);
    assert_eq!(app.ed.g.nodes[0].p - before, q - p);
    app.ed.undo(false);
    assert_eq!(app.ed.g.nodes[0].p, before);
    assert!(app.error.is_none());
}
#[test]
fn three_grids_match_expected_points() {
    use crate::grid::GridShape::*;
    assert_eq!(Square.nearest(vec2(-17., 63.), 32.), vec2(-32., 64.));
    let h = 16. * 3f32.sqrt();
    assert_eq!(Triangular.nearest(vec2(16., 29.), 32.), vec2(16., h));
    assert_eq!(Vertical.nearest(vec2(-27., 15.), 32.), vec2(-h, 16.));
    for grid in [Square, Triangular, Vertical] {
        for i in -99..99 {
            let q = grid.nearest(vec2(1.6 * i as f32, -0.7 * i as f32), 20.);
            assert!((q - grid.nearest(q, 20.)).length() < 0.001);
        }
    }
}
#[test]
fn safe_file_replacement_and_unicode_names() {
    let path = std::env::temp_dir().join(format!("Knotter-Кельт-{}.knot", std::process::id()));
    let mut g = format::lettering("Knotter!").unwrap();
    format::save(&path, &g).unwrap();
    let original = format::load(&path).unwrap();
    g.nodes[2].p.x = f32::NAN;
    assert!(format::save(&path, &g).is_err());
    assert_eq!(format::load(&path).unwrap(), original);
    let fresh = Graph::radial(9, 2, true, 82.);
    format::save(&path, &fresh).unwrap();
    assert_eq!(format::load(&path).unwrap(), fresh);
    std::fs::remove_file(path).unwrap();
}
#[test]
fn background_guide_leaves_document_unchanged() {
    let mut app = App::new(None);
    let ctx = egui::Context::default();
    let original = app.ed.g.clone();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("benchmark/qt-reference.png");
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1050., 760.))),
        dropped_files: vec![egui::DroppedFile {
            path: Some(path),
            ..Default::default()
        }],
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| app.frame(ctx));
    assert!(app.error.is_none());
    assert!(!app.ed.dirty);
    assert_eq!(app.ed.g, original);
}
#[test]
fn generator_output_roundtrips() {
    use crate::patterns::{Pattern, Settings};
    let mut settings = Settings::default();
    for kind in [
        Pattern::Ring,
        Pattern::Star,
        Pattern::Lattice,
        Pattern::Text,
        Pattern::Spiral,
    ] {
        settings.kind = kind;
        let g = settings.generate().unwrap();
        assert!(!g.nodes.is_empty());
        let s = format::encode(&g);
        assert_eq!(format::parse(&s).unwrap(), g);
        assert!(!Weave::build(&g).paths.is_empty())
    }
}

#[test]
fn grid_toolbar_and_theme_at_minimum_window_size() {
    let ctx = egui::Context::default();
    inspector::setup(&ctx);
    let mut app = App::new(None);
    let size = vec2(890., 560.);
    let svg = render::svg(&app.ed.w, &app.ed.g, Default::default());
    for _ in 0..3 {
        frame(&ctx, &mut app, vec![], size);
    }
    click(&ctx, &mut app, pos2(643., 28.), size);
    for _ in 0..2 {
        frame(&ctx, &mut app, vec![], size);
    }
    assert!(ctx.style().visuals.dark_mode);
    click(&ctx, &mut app, pos2(538., 78.), size);
    assert!(app.ed.view.light_canvas);
    click(&ctx, &mut app, pos2(637., 78.), size);
    assert!(!app.ed.view.grid.visible);
    click(&ctx, &mut app, pos2(683., 78.), size);
    assert!(app.ed.view.grid.snap);
    click(&ctx, &mut app, pos2(834., 162.), size);
    assert!(app.ed.view.grid.dots && app.ed.view.grid.visible);
    click(&ctx, &mut app, pos2(725., 234.), size);
    assert_ne!(app.ed.view.grid.step, 32);
    click(&ctx, &mut app, pos2(800., 269.), size);
    assert!(app.ed.view.grid.contrast > 55);
    click(&ctx, &mut app, pos2(842., 131.), size);
    assert_eq!(app.ed.view.grid, Default::default());
    for k in [Key::G, Key::S] {
        frame(&ctx, &mut app, vec![key(k, true), key(k, false)], size);
    }
    assert!(!app.ed.view.grid.visible);
    assert!(app.ed.view.grid.snap);
    click(&ctx, &mut app, pos2(643., 28.), size);
    for _ in 0..2 {
        frame(&ctx, &mut app, vec![], size);
    }
    assert!(!ctx.style().visuals.dark_mode);
    assert!(!app.ed.dirty);
    assert_eq!(svg, render::svg(&app.ed.w, &app.ed.g, Default::default()));
}

#[test]
fn view_settings_survive_open_and_restart() {
    use crate::{grid::GridShape, preferences::Preferences};
    let folder = std::env::temp_dir().join(format!("knotter-rs-view-{}", std::process::id()));
    let path = folder.join("view.conf");
    let mut app = App::new(None);
    app.restore_preferences(path.clone());
    assert_eq!(app.ed.view, Preferences::default());
    let ctx = egui::Context::default();
    inspector::setup(&ctx);
    let p = &mut app.ed.view;
    p.dark = true;
    p.light_canvas = true;
    p.grid.snap = true;
    p.grid.visible = false;
    p.grid.shape = GridShape::Vertical;
    p.grid.step = 89;
    p.grid.contrast = 79;
    p.grid.dots = true;
    let expected = *p;
    frame(&ctx, &mut app, vec![], vec2(1000., 700.));
    app.ed.load(Graph::default(), None);
    assert_eq!(app.ed.view, expected);
    let mut reopened = App::new(None);
    reopened.restore_preferences(path.clone());
    assert_eq!(reopened.ed.view, expected);
    std::fs::write(
        &path,
        "spacing=0\ncontrast=0\nshape=xyz\ngrid=bad\nsnap=true\n",
    )
    .unwrap();
    let safe = Preferences::read(&path);
    assert_eq!(safe.grid.step, 32);
    assert_eq!(safe.grid.contrast, 55);
    assert_eq!(safe.grid.shape, GridShape::Square);
    assert!(safe.grid.visible && safe.grid.snap);
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(folder).unwrap();
}

#[test]
fn grid_intersections_and_snap_agree_after_pan_and_zoom() {
    use crate::grid::GridShape;
    use egui::Shape;
    let mut ed = Editor::new(Graph::default(), None);
    let origin = pos2(-91.7, 102.5);
    let rect = Rect::from_min_max(pos2(12., 24.), pos2(375., 320.));
    let ctx = egui::Context::default();
    ed.view.grid.snap = true;
    for &shape in GridShape::ALL {
        ed.view.grid.shape = shape;
        for zoom in [0.03125, 0.25, 1.35, 2.] {
            ed.zoom = zoom;
            let spacing = ed.view.grid.spacing(zoom);
            assert!(spacing * zoom >= 10.);
            for delta in [vec2(1., 0.), vec2(0., -1.)] {
                let nudge = ed.view.grid.nudge(delta, zoom);
                assert!((ed.snap(nudge) - nudge).length() < 0.01);
            }
            let q = origin + ed.snap((rect.center() - origin) / zoom) * zoom;
            assert!(rect.contains(q));
            for dots in [true, false] {
                ed.view.grid.dots = dots;
                let output = ctx.run(Default::default(), |ctx| {
                    ed.view
                        .grid
                        .paint(&ctx.debug_painter(), rect, origin, zoom, false);
                });
                let mut hits = 0;
                for item in output.shapes {
                    match item.shape {
                        Shape::Circle(c) => {
                            assert!(dots);
                            let p = (c.center - origin) / zoom;
                            assert!((p - ed.snap(p)).length() * zoom < 0.002);
                            if (c.center - q).length() < 0.002 {
                                hits += 1;
                            }
                        }
                        Shape::LineSegment { points: [a, b], .. } => {
                            assert!(!dots);
                            let distance = (q - a).dot((b - a).normalized().rot90()).abs();
                            if distance < 0.002 {
                                hits += 1;
                            }
                        }
                        _ => {}
                    }
                }
                assert_eq!(
                    hits,
                    if dots {
                        1
                    } else if shape == GridShape::Square {
                        2
                    } else {
                        3
                    },
                    "{shape:?} at zoom {zoom} with dots={dots}"
                );
            }
        }
    }
}

#[test]
fn grid_contrast_and_visibility_in_both_themes() {
    use crate::grid::GridOptions;
    let ctx = egui::Context::default();
    for dark in [false, true] {
        for dots in [false, true] {
            let render = |visible, contrast| {
                let grid = GridOptions {
                    visible,
                    contrast,
                    dots,
                    ..Default::default()
                };
                let output = ctx.run(Default::default(), |ctx| {
                    grid.paint(
                        &ctx.debug_painter(),
                        Rect::from_min_size(Pos2::ZERO, vec2(280., 210.)),
                        pos2(0., 0.),
                        1.,
                        dark,
                    );
                });
                output
                    .shapes
                    .iter()
                    .filter_map(|item| match &item.shape {
                        egui::Shape::Circle(c) => Some(c.fill.a()),
                        egui::Shape::LineSegment { stroke, .. } => Some(stroke.color.a()),
                        _ => None,
                    })
                    .min()
            };
            assert_eq!(render(false, 55), None);
            assert!(render(true, 55).unwrap() >= 50);
            assert!(render(true, 100) > render(true, 55));
            assert!(render(true, 55) > render(true, 15));
        }
    }
}

#[test]
fn mirror_repeats_weld_and_undo_as_a_single_click() {
    use crate::editor::Tool;
    use std::collections::HashSet;
    for count in [1, 2, 3, 4, 5, 6, 7, 12, 32, 64] {
        let mut ed = Editor::new(Graph::default(), None);
        ed.tool(Tool::Mirror);
        let pivot = vec2(-35., 71.);
        ed.mirror.center = pivot;
        ed.mirror.count = count;
        ed.mirror.angle = 13;
        // Use a point halfway between the first two guides at every count.
        let mid = Point::angled((-77.0 + 90. / f32::from(count)).to_radians()) * 128.;
        ed.draw(None, pivot + mid).unwrap();
        ed.finish_gesture();
        let ring = ed.g.clone();
        assert_eq!(ring.nodes.len(), 2 * count as usize);
        assert_eq!(
            ring.edges.len(),
            if count == 1 { 1 } else { ring.nodes.len() }
        );
        ed.draw(None, pivot).unwrap();
        ed.finish_gesture();
        let full = ed.g.clone();
        assert_eq!(full.nodes.len(), ring.nodes.len() + 1);
        assert_eq!(full.edges.len(), ring.edges.len() + ring.nodes.len());
        assert_eq!(
            full.edges
                .iter()
                .filter(|e| e.kind == Kind::Inverted)
                .count(),
            count as usize
        );
        let mut unique = HashSet::new();
        assert!(full
            .edges
            .iter()
            .all(|e| e.a != e.b && unique.insert(e.ends())));
        assert_eq!(full, format::parse(&format::encode(&full)).unwrap());
        ed.undo(false);
        assert_eq!(ed.g, ring);
        ed.undo(true);
        assert_eq!(ed.g, full);
    }
}

#[test]
fn mirror_counts_axes_rotation_and_rejected_points() {
    use crate::editor::Tool;
    let mut ed = Editor::new(Default::default(), None);
    ed.tool(Tool::Mirror);
    ed.mirror.join = false;
    ed.draw(None, vec2(1., -100.)).unwrap();
    assert_eq!(ed.g.nodes.len(), 4);
    assert!(ed.g.edges.is_empty());
    ed.draw(None, vec2(33., -130.)).unwrap();
    assert_eq!((ed.g.nodes.len(), ed.g.edges.len()), (12, 8));
    ed.draw(Some(0), vec2(0., -100.)).unwrap();
    assert_eq!((ed.g.nodes.len(), ed.g.edges.len()), (12, 8));
    ed.deselect();
    ed.mirror.reflect = false;
    ed.mirror.count = 5;
    ed.mirror.join = true;
    ed.draw(None, vec2(120., 220.)).unwrap();
    assert_eq!((ed.g.nodes.len(), ed.g.edges.len()), (17, 13));
    let before = ed.g.clone();
    assert!(ed.draw(None, vec2(2e7, 0.)).is_err());
    assert_eq!(before, ed.g);
}

#[test]
fn fourfold_example_in_five_clicks() {
    use crate::editor::Tool;
    let mut ed = Editor::new(Graph::default(), None);
    ed.tool(Tool::Mirror);
    ed.view.grid.snap = true;
    for (x, y) in [(0., -4.), (2., -4.), (2., -2.), (0., -2.), (0., -4.)] {
        let p = vec2(x, y) * 32.;
        ed.draw(ed.node_at(p), p).unwrap();
        ed.finish_gesture();
    }
    let sample = format::parse(include_str!("../examples/fourfold.knot")).unwrap();
    assert_eq!(ed.g.nodes, sample.nodes);
    assert_eq!(ed.g.edges, sample.edges);
    assert_eq!(ed.g.nodes.len(), 20);
    assert_eq!(ed.g.edges.len(), 32);
}

#[test]
fn simulated_mirror_controls_and_pivot() {
    use crate::editor::Tool;
    let ctx = egui::Context::default();
    inspector::setup(&ctx);
    let mut app = App::new(None);
    app.ed.load(Default::default(), None);
    let size = vec2(890., 560.);
    frame(&ctx, &mut app, vec![], size);
    frame(
        &ctx,
        &mut app,
        vec![key(Key::M, true), key(Key::M, false)],
        size,
    );
    frame(&ctx, &mut app, vec![], size);
    assert_eq!(app.ed.tool, Tool::Mirror);
    click(&ctx, &mut app, pos2(305., 126.), size);
    assert_eq!(app.ed.mirror.count, 5);
    click(&ctx, &mut app, pos2(730., 126.), size);
    assert!(app.ed.mirror.picking);
    click(&ctx, &mut app, pos2(230., 350.), size);
    assert!(!app.ed.mirror.picking && app.ed.g.nodes.is_empty());
    assert!(!app.ed.dirty);
    click(&ctx, &mut app, pos2(230., 245.), size);
    assert_eq!((app.ed.g.nodes.len(), app.ed.g.edges.len()), (5, 5));
    click(&ctx, &mut app, pos2(270., 237.), size);
    assert_eq!((app.ed.g.nodes.len(), app.ed.g.edges.len()), (15, 15));
    click(&ctx, &mut app, pos2(110., 126.), size);
    assert!(!app.ed.mirror.reflect && app.ed.anchor.is_none());
    click(&ctx, &mut app, pos2(420., 250.), size);
    assert_eq!(app.ed.g.nodes.len(), 20);
}

#[test]
fn every_mirror_guide_welds_shared_endpoints() {
    use crate::mirror::Mirror;
    let center = vec2(12., 53.);
    let mut m = Mirror::new(center);
    for count in 1..=Mirror::MAX {
        m.count = count;
        m.angle = 27;
        let axis = m.guides().nth(1).unwrap();
        let p = m.snap(center + axis * 320. + axis.rot90() * 0.1, 1.);
        let plan = m.plan(Some(center), p, Kind::Wall);
        assert_eq!(plan.points.len(), count as usize + 1, "{count} mirrors");
        assert_eq!(plan.edges.len(), count as usize);
        assert!(plan.edges.iter().all(|e| e.kind == Kind::Wall));
    }
}

#[test]
fn traced_svg_and_eps_have_only_vector_outlines() {
    let dir = std::env::temp_dir().join(format!("knotter-rs-vectors-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = format::parse(include_str!("../examples/fourfold.knot")).unwrap();
    g.style.colors[0][3] = 128;
    g.style.borders = vec![(2., BLACK), (4., GOLD)];
    let opt = render::Output {
        outlined: true,
        graph: true,
        white: true,
        ..Default::default()
    };
    let svg = dir.join("outline.SVG");
    let eps = dir.join("outline.EPS");
    for &join in Join::ALL {
        g.style.join = join;
        let w = Weave::build(&g);
        let expected = w.paths.len() * 3 + g.nodes.len() + 2;
        render::export(&svg, &g, opt).unwrap();
        let text = std::fs::read_to_string(&svg).unwrap();
        let doc = roxmltree::Document::parse(&text).unwrap();
        assert!(!text.contains("stroke") && !text.contains("<image"));
        assert!(text.contains(r#"fill-opacity="0.50196""#));
        let paths = doc
            .descendants()
            .filter(|n| n.has_tag_name("path"))
            .collect::<Vec<_>>();
        assert_eq!(paths.len(), expected);
        for path in paths {
            let d = path.attribute("d").unwrap();
            assert!(d.ends_with("Z ") && d.matches('M').count() == d.matches('Z').count());
            assert!(path.attribute("fill").is_some());
        }
        render::export(&eps, &g, opt).unwrap();
        let text = std::fs::read_to_string(&eps).unwrap();
        let (x, y) = render::dimensions(&w, &g, render::Output { scale: 1., ..opt });
        assert!(text.starts_with("%!PS-Adobe-3.0 EPSF-3.0"));
        assert!(text.contains(&format!("%%BoundingBox: 0 0 {x} {y}\n")));
        assert!(text.ends_with("%%EOF\n"));
        assert_eq!(text.matches("\nfill\n").count(), expected);
        assert!(text.contains("curveto") && !text.contains("image"));
        assert!(!text.contains("NaN") && !text.contains("inf"));
    }
    render::export(&svg, &g, Default::default()).unwrap();
    assert!(std::fs::read_to_string(&svg)
        .unwrap()
        .contains("stroke-width"));
    std::fs::remove_file(svg).unwrap();
    std::fs::remove_file(eps).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn node_menu_links_and_history() {
    let mut ed = Editor::new(Graph::lattice(3, 2, 64.), None);
    let initial = ed.g.clone();
    ed.selected.extend([0, 1, 2]);
    ed.link_selected(true).unwrap();
    ed.finish_gesture();
    assert_eq!(ed.g.edges.len(), 8);
    ed.link_selected(false).unwrap();
    ed.finish_gesture();
    assert_eq!(ed.g.edges.len(), 5);
    ed.merge_selected().unwrap();
    ed.finish_gesture();
    assert_eq!(ed.g.nodes.len(), 4);
    assert_eq!(ed.g.nodes[0].p, vec2(64., 0.));
    assert_eq!(ed.g.edges.len(), 5);
    ed.select_connected();
    assert_eq!(ed.selected.len(), 4);
    assert_eq!(
        ed.history_entries(),
        (3, vec!["Connect nodes", "Disconnect nodes", "Merge nodes"])
    );
    ed.go_to(0);
    assert_eq!(ed.g, initial);
    ed.go_to(2);
    assert_eq!(ed.g.edges.len(), 5);
    ed.toggle_link(0, 1).unwrap();
    ed.finish_gesture();
    assert_eq!(ed.g.edges.len(), 6);
    assert!(!ed.history().1);
    ed.toggle_link(1, 0).unwrap();
    ed.finish_gesture();
    assert_eq!(ed.g.edges.len(), 5);
}

#[test]
fn bundled_tools_build_connected_graphs() {
    use crate::actions::{Effect::*, Options};
    let mut ed = Editor::new(Graph::lattice(2, 2, 96.), None);
    let original = ed.g.clone();
    ed.select_all();
    ed.effect(Frame, &Options::new(Frame, 32.)).unwrap();
    assert_eq!((ed.g.nodes.len(), ed.g.edges.len()), (12, 20));
    ed.undo(false);
    assert_eq!(ed.g, original);
    for follow_loop in [false, true] {
        let mut opt = Options::new(Fill, 32.);
        opt.follow_loop = follow_loop;
        opt.replace = true;
        ed.select_all();
        ed.effect(Fill, &opt).unwrap();
        assert_eq!((ed.g.nodes.len(), ed.g.edges.len()), (16, 24));
        ed.undo(false);
    }
    ed.select_all();
    let mut m = Options::new(Mirror, 32.);
    m.y = true;
    ed.effect(Mirror, &m).unwrap();
    assert_eq!((ed.g.nodes.len(), ed.g.edges.len()), (9, 12));
    ed.undo(false);
    ed.select_all();
    ed.effect(Random, &Options::new(Random, 12.)).unwrap();
    for (a, b) in ed.g.nodes.iter().zip(original.nodes.iter()) {
        assert!((a.p - b.p).length() <= 6.001);
    }
    ed.undo(false);
    let i = ed.g.push(vec2(0.03, -0.05));
    ed.g.connect(i, 1, Kind::Regular);
    ed.effect(Duplicates, &Options::new(Duplicates, 10.))
        .unwrap();
    assert_eq!(ed.g, original);
}
#[test]
fn script_batch_commits_once_and_errors_are_atomic() {
    let mut ed = Editor::new(Graph::default(), None);
    let s = "node 0 0\nnode 64 0\nnode 64 64\nall\nconnect\nscale 50";
    crate::actions::script(&mut ed, s).unwrap();
    ed.finish_gesture();
    assert_eq!(ed.g.edges.len(), 3);
    let g = ed.g.clone();
    assert!(crate::actions::script(&mut ed, "disconnect\nedge 1 100").is_err());
    assert_eq!(ed.g, g);
    assert_eq!(ed.history_entries().0, 1);
    ed.undo(false);
    assert!(ed.g.nodes.is_empty());
}
#[test]
fn toggle_edges_by_drag_and_click() {
    let ctx = egui::Context::default();
    inspector::setup(&ctx);
    let mut app = App::new(None);
    app.ed.load(Default::default(), None);
    let size = vec2(1024., 670.);
    frame(&ctx, &mut app, vec![], size);
    frame(&ctx, &mut app, vec![], size);
    let (a, b) = (pos2(205., 240.), pos2(315., 240.));
    click(&ctx, &mut app, a, size);
    click(&ctx, &mut app, b, size);
    assert_eq!(app.ed.g.edges.len(), 1);
    frame(
        &ctx,
        &mut app,
        vec![key(Key::T, true), key(Key::T, false)],
        size,
    );
    click(&ctx, &mut app, a.lerp(b, 0.5), size);
    assert!(app.ed.g.edges.is_empty());
    frame(
        &ctx,
        &mut app,
        vec![Event::PointerMoved(a), pointer(a, true)],
        size,
    );
    frame(&ctx, &mut app, vec![Event::PointerMoved(b)], size);
    frame(&ctx, &mut app, vec![pointer(b, false)], size);
    assert_eq!(app.ed.g.edges.len(), 1);
}
