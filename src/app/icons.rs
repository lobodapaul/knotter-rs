// SPDX-License-Identifier: GPL-3.0-or-later
//! Small stroke icons drawn in logical pixels for light and dark controls.
use eframe::egui::*;
#[derive(Clone, Copy, PartialEq)]
pub enum Icon {
    New,
    Open,
    Save,
    SaveAs,
    Export,
    Close,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    ZoomIn,
    ZoomOut,
    Reset,
    Fit,
    Graph,
    Grid,
    Magnet,
    Config,
    History,
    Console,
    Panel,
    Select,
    Chain,
    Toggle,
    Crossing,
    Pan,
    Erase,
    Mirror,
    Connect,
    Disconnect,
    Merge,
    Delete,
    Linked,
    FlipX,
    FlipY,
    Rotate,
    Scale,
    Refresh,
    Polygon,
    Star,
    Spiral,
    Text,
    Frame,
    Fill,
    Random,
    Dedupe,
    Paint,
    Border,
    Cusp,
    Background,
    Plugin,
    Help,
    Info,
    External,
    Check,
    Eye,
    Play,
}
impl Icon {
    pub fn draw(self, ui: &Ui, center: Pos2, size: f32, enabled: bool, selected: bool) {
        use Icon::*;
        let scale = size / 20.;
        let p = ui.painter();
        let dark = ui.visuals().dark_mode;
        let ink = if selected {
            Color32::WHITE
        } else {
            ui.visuals().text_color()
        };
        let blue = if selected {
            Color32::WHITE
        } else if dark {
            Color32::from_rgb(118, 197, 255)
        } else {
            Color32::from_rgb(33, 106, 172)
        };
        let rose = if dark || selected {
            Color32::from_rgb(255, 142, 151)
        } else {
            Color32::from_rgb(205, 51, 83)
        };
        let green = if selected {
            Color32::from_rgb(173, 255, 228)
        } else {
            ui.visuals().hyperlink_color
        };
        let c = |color: Color32| {
            if enabled {
                color
            } else {
                color.gamma_multiply(0.34)
            }
        };
        let xy = |x: f32, y: f32| center + vec2(x - 10., y - 10.) * scale;
        let line = |pts: &[(i32, i32)], color| {
            p.add(Shape::line(
                pts.iter().map(|&(x, y)| xy(x as f32, y as f32)).collect(),
                Stroke::new(1.6 * scale, c(color)),
            ));
        };
        let dot = |x: f32, y: f32, color| {
            p.circle_filled(xy(x, y), 2.15 * scale, c(color));
        };
        let circle = |x: f32, y: f32, r: f32, color| {
            p.circle_stroke(xy(x, y), r * scale, Stroke::new(1.6 * scale, c(color)));
        };
        let rect = |a: f32, b: f32, d: f32, e: f32, color| {
            p.rect_stroke(
                Rect::from_two_pos(xy(a, b), xy(d, e)),
                scale,
                Stroke::new(1.5 * scale, c(color)),
                StrokeKind::Middle,
            );
        };
        let regular = |n: usize, r: f32, offset: f32, star: bool, color| {
            let points = (0..n)
                .map(|i| {
                    let k = if star && i % 2 != 0 { 0.48 } else { 1. };
                    center
                        + Vec2::angled(i as f32 * std::f32::consts::TAU / n as f32 + offset)
                            * r
                            * scale
                            * k
                })
                .collect();
            p.add(Shape::closed_line(
                points,
                Stroke::new(1.6 * scale, c(color)),
            ));
        };
        match self {
            New => {
                line(&[(15, 9), (15, 18), (3, 18), (3, 2), (10, 2)], blue);
                line(&[(14, 0), (14, 8)], green);
                line(&[(10, 4), (18, 4)], green);
            }
            Open => {
                line(&[(2, 15), (2, 4), (8, 4), (10, 6), (17, 6), (17, 9)], green);
                line(&[(2, 17), (5, 9), (19, 9), (16, 17), (2, 17)], blue);
            }
            Save | SaveAs => {
                line(
                    &[
                        (17, if self == Save { 18 } else { 9 }),
                        (17, 6),
                        (13, 2),
                        (3, 2),
                        (3, 18),
                        (if self == Save { 18 } else { 8 }, 18),
                    ],
                    blue,
                );
                rect(6., 2., 12., 7., blue);
                line(&[(6, 17), (6, 11), (13, 11)], ink);
                if self == SaveAs {
                    line(&[(10, 18), (18, 10), (19, 11), (11, 19)], rose);
                } else {
                    line(&[(14, 10), (14, 18)], ink);
                }
            }
            Export | External => {
                line(&[(9, 4), (3, 4), (3, 17), (16, 17), (16, 11)], blue);
                line(&[(8, 12), (18, 2), (18, 9)], green);
                line(&[(11, 2), (18, 2)], green);
            }
            Close | Delete => {
                line(&[(4, 4), (16, 16)], rose);
                line(&[(4, 16), (16, 4)], rose);
            }
            Undo | Redo => {
                let f = |x| if self == Undo { x } else { 20 - x };
                line(&[(f(8), 2), (f(2), 8), (f(8), 14)], blue);
                line(&[(f(2), 8), (f(13), 8), (f(17), 11), (f(17), 17)], blue);
            }
            Cut => {
                circle(5., 15., 3., blue);
                circle(15., 15., 3., blue);
                line(&[(7, 13), (16, 2)], ink);
                line(&[(13, 13), (4, 2)], ink);
            }
            Copy => {
                line(&[(5, 14), (2, 14), (2, 2), (13, 2), (13, 5)], ink);
                rect(6., 6., 17., 18., blue);
            }
            Paste => {
                rect(3., 4., 17., 18., green);
                rect(7., 2., 13., 6., ink);
                line(&[(6, 10), (14, 10)], ink);
                line(&[(6, 14), (11, 14)], ink);
            }
            SelectAll | Scale | Fit => {
                for (x, y) in [(1, 1), (-1, 1), (-1, -1), (1, -1)] {
                    line(
                        &[
                            (10 + 3 * x, 10 + 8 * y),
                            (10 + 8 * x, 10 + 8 * y),
                            (10 + 8 * x, 10 + 3 * y),
                        ],
                        blue,
                    );
                }
                if self == Scale {
                    line(&[(3, 17), (17, 3)], green);
                } else if self == SelectAll {
                    rect(6., 6., 14., 14., green);
                } else {
                    circle(10., 10., 3., green);
                }
            }
            ZoomIn | ZoomOut | Reset => {
                circle(8., 8., 6., blue);
                line(&[(13, 13), (18, 18)], ink);
                if self != Reset {
                    line(&[(5, 8), (11, 8)], green);
                }
                if self == ZoomIn {
                    line(&[(8, 5), (8, 11)], green);
                }
            }
            Select => {
                line(
                    &[
                        (3, 2),
                        (4, 17),
                        (8, 13),
                        (12, 19),
                        (15, 17),
                        (11, 11),
                        (17, 10),
                        (3, 2),
                    ],
                    blue,
                );
            }
            Chain | Toggle | Graph => {
                let pts = if self == Chain {
                    vec![(2, 16), (7, 4), (17, 10)]
                } else if self == Toggle {
                    vec![(3, 16), (17, 4)]
                } else {
                    vec![(3, 15), (10, 3), (17, 15), (3, 15)]
                };
                line(&pts, blue);
                for (x, y) in pts {
                    dot(x as f32, y as f32, rose);
                }
            }
            Crossing => {
                line(&[(2, 3), (18, 17)], blue);
                line(&[(2, 17), (8, 12)], rose);
                line(&[(12, 8), (18, 3)], rose);
            }
            Pan => {
                line(
                    &[
                        (4, 14),
                        (1, 9),
                        (3, 8),
                        (6, 10),
                        (6, 3),
                        (8, 2),
                        (9, 9),
                        (10, 1),
                        (12, 2),
                        (12, 9),
                        (14, 3),
                        (16, 4),
                        (16, 10),
                        (18, 7),
                        (17, 14),
                        (14, 18),
                        (7, 18),
                        (4, 14),
                    ],
                    blue,
                );
            }
            Erase => {
                line(&[(2, 12), (12, 2), (18, 8), (8, 18), (2, 12)], rose);
                line(&[(6, 8), (12, 14)], ink);
                line(&[(11, 18), (19, 18)], ink);
            }
            Connect | Disconnect | Merge | Linked => {
                if self == Merge {
                    line(&[(2, 3), (10, 15), (18, 3)], blue);
                    dot(10., 15., green);
                    dot(2., 3., rose);
                    dot(18., 3., rose);
                } else {
                    let pts = if self == Linked {
                        vec![(3, 14), (9, 5), (17, 14)]
                    } else {
                        vec![(2, 10), (18, 10)]
                    };
                    if self == Disconnect {
                        line(&[(2, 10), (7, 10)], blue);
                        line(&[(13, 10), (18, 10)], blue);
                        line(&[(7, 5), (13, 5)], rose);
                    } else {
                        line(&pts, blue);
                    }
                    for (x, y) in pts {
                        dot(x as f32, y as f32, rose);
                    }
                    if self == Connect {
                        line(&[(10, 0), (10, 7)], green);
                        line(&[(6, 4), (14, 4)], green);
                    }
                }
            }
            FlipX | FlipY | Mirror => {
                let f = |x, y| if self == FlipY { (y, x) } else { (x, y) };
                line(&[f(10, 1), f(10, 19)], ink);
                for sign in [-1, 1] {
                    line(
                        &[
                            f(10 + sign * 3, 3),
                            f(10 + sign * 8, 16),
                            f(10 + sign * 3, 16),
                            f(10 + sign * 3, 3),
                        ],
                        if sign == 1 && self == Mirror {
                            rose
                        } else {
                            blue
                        },
                    );
                }
            }
            Rotate | Refresh => {
                line(
                    &[
                        (3, 9),
                        (5, 5),
                        (9, 3),
                        (14, 4),
                        (17, 8),
                        (17, 12),
                        (14, 16),
                        (9, 17),
                        (5, 15),
                    ],
                    green,
                );
                line(&[(2, 3), (3, 9), (9, 8)], green);
                if self == Refresh {
                    line(&[(18, 17), (17, 11), (11, 12)], blue);
                }
            }
            Grid | Fill => {
                for i in [4, 10, 16] {
                    line(&[(i, 1), (i, 19)], blue);
                    line(&[(1, i), (19, i)], blue);
                }
                if self == Fill {
                    dot(10., 10., rose);
                }
            }
            Magnet => {
                line(
                    &[
                        (3, 3),
                        (3, 13),
                        (6, 17),
                        (14, 17),
                        (17, 13),
                        (17, 3),
                        (13, 3),
                        (13, 12),
                        (11, 14),
                        (9, 14),
                        (7, 12),
                        (7, 3),
                        (3, 3),
                    ],
                    rose,
                );
                line(&[(3, 7), (7, 7)], blue);
                line(&[(13, 7), (17, 7)], blue);
            }
            Config => {
                for (x, y) in [(6, 4), (14, 10), (9, 16)] {
                    line(&[(2, y), (18, y)], blue);
                    dot(x as f32, y as f32, green);
                }
            }
            History => {
                circle(10., 10., 8., green);
                line(&[(10, 4), (10, 10), (14, 13)], ink);
            }
            Panel | Console => {
                rect(2., 3., 18., 17., blue);
                if self == Console {
                    line(&[(5, 7), (8, 10), (5, 13)], green);
                    line(&[(10, 13), (15, 13)], green);
                } else {
                    line(&[(11, 3), (11, 17)], green);
                }
            }
            Polygon => regular(5, 8.5, -1.57, false, blue),
            Star => regular(10, 9., -1.57, true, blue),
            Spiral => {
                let pts = (0..=48)
                    .map(|i| center + Vec2::angled(i as f32 * 0.28) * scale * i as f32 * 0.19)
                    .collect();
                p.add(Shape::line(pts, Stroke::new(1.5 * scale, c(blue))));
            }
            Text => {
                line(&[(3, 7), (3, 3), (17, 3), (17, 7)], blue);
                line(&[(10, 3), (10, 17)], blue);
                line(&[(6, 17), (14, 17)], blue);
            }
            Frame | Border => {
                rect(2., 2., 18., 18., blue);
                rect(6., 6., 14., 14., green);
            }
            Random => {
                for (x, y) in [(3., 4.), (16., 6.), (8., 11.), (14., 17.), (2., 16.)] {
                    dot(x, y, green);
                }
            }
            Dedupe => {
                circle(7., 9., 5., blue);
                circle(12., 12., 5., rose);
            }
            Paint => {
                circle(10., 10., 8., blue);
                dot(7., 7., rose);
                dot(13., 8., green);
                dot(9., 13., blue);
            }
            Cusp => line(&[(2, 17), (5, 9), (10, 3), (15, 9), (18, 17)], blue),
            Background => {
                rect(1., 3., 19., 17., blue);
                dot(6., 7., rose);
                line(&[(2, 15), (8, 11), (11, 13), (15, 8), (18, 13)], green);
            }
            Plugin => {
                regular(6, 9., 0., false, blue);
                circle(10., 10., 3., green);
            }
            Help | Info => {
                circle(10., 10., 8., blue);
                p.text(
                    center,
                    Align2::CENTER_CENTER,
                    if self == Help { "?" } else { "i" },
                    FontId::proportional(14. * scale),
                    c(ink),
                );
            }
            Check => line(&[(3, 10), (8, 15), (18, 4)], green),
            Eye => {
                line(
                    &[
                        (1, 10),
                        (5, 5),
                        (10, 4),
                        (15, 5),
                        (19, 10),
                        (15, 15),
                        (10, 16),
                        (5, 15),
                        (1, 10),
                    ],
                    blue,
                );
                dot(10., 10., green);
            }
            Play => line(&[(5, 2), (17, 10), (5, 18), (5, 2)], green),
        }
    }
}
