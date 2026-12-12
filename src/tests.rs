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
fn pointer(p: Pos2, pressed: bool) -> Event {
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
