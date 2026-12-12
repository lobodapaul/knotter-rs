// SPDX-License-Identifier: GPL-3.0-or-later
// Adapted from Knotter, copyright (C) 2012–2020 Mattia Basaglia.
// Modified for Knotter RS on 2026-12-12.
//! Read the three historical layouts and write Knotter's v4 XML.
//! Unknown plugin geometry is rejected so saving cannot silently erase it.
use crate::model::*;
use eframe::egui::vec2;
use roxmltree::{Document, Node as Xml, ParsingOptions};
use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
    fs,
    io::{Read, Write as IoWrite},
    path::Path,
};
const MAX_BYTES: u64 = 32 * 1024 * 1024;
fn child<'a, 'b>(x: Xml<'a, 'b>, name: &str) -> Option<Xml<'a, 'b>> {
    x.children().find(|n| n.has_tag_name(name))
}
fn value<'a, 'b>(x: Xml<'a, 'b>, name: &str) -> Option<&'a str> {
    child(x, name)?.text().map(str::trim)
}
fn num(s: &str, min: f32, max: f32) -> Res<f32> {
    s.parse::<f32>()
        .ok()
        .filter(|x| (min..=max).contains(x))
        .ok_or_else(|| format!("Invalid number or value outside {min} to {max}: {s}"))
}
fn param(x: Xml, name: &str, old: &str, max: f32) -> Res<Option<f32>> {
    value(x, name)
        .or_else(|| value(x, old))
        .map(|s| num(s, 0., max))
        .transpose()
}
fn node_style(x: Xml) -> Res<NodeStyle> {
    Ok(NodeStyle {
        shape: value(x, "shape")
            .or_else(|| value(x, "style"))
            .map(Shape::parse)
            .transpose()?,
        angle: param(x, "angle", "min-angle", 360.)?,
        distance: value(x, "distance")
            .map(|s| num(s, -10000., 10000.))
            .transpose()?,
        curve: param(x, "curve", "handle-length", 10000.)?,
    })
}
fn edge_style(x: Xml) -> Res<EdgeStyle> {
    Ok(EdgeStyle {
        gap: param(x, "gap", "gap", 10000.)?,
        slide: param(x, "slide", "slide", 1.)?,
        curve: param(x, "curve", "handle-length", 10000.)?,
    })
}
pub fn hex(c: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
fn color(x: Xml) -> Res<Color> {
    let text = x
        .attribute("color")
        .or_else(|| x.text())
        .unwrap_or("#000000")
        .trim();
    let a = x
        .attribute("alpha")
        .unwrap_or("255")
        .parse::<u8>()
        .map_err(|_| "Invalid opacity")?;
    let rgb = text.trim_start_matches('#');
    if rgb.len() != 6 || !rgb.is_ascii() {
        return Err(format!("Invalid color: {text}"));
    }
    let n = u32::from_str_radix(rgb, 16).map_err(|_| format!("Invalid color: {text}"))?;
    Ok([(n >> 16) as u8, (n >> 8) as u8, n as u8, a])
}
fn parse_style(x: Xml, v: u8) -> Res<Style> {
    let mut st = Style::classic();
    if let Some(c) = child(x, "cusp") {
        st.cusp = node_style(c)?.apply(st.cusp);
        if let Some(gap) = value(c, "gap") {
            st.cross.gap = num(gap, 0., 10000.)?
        }
    }
    if let Some(c) = child(x, "crossing") {
        st.cross = edge_style(c)?.apply(st.cross)
    }
    if let Some(s) = child(x, "stroke") {
        if v < 3 {
            st.colors = vec![color(s)?];
            st.width = num(s.attribute("width").unwrap_or("5"), 0.01, 10000.)?;
            if let Some(j) = value(s, "point") {
                st.join = Join::parse(j)?
            }
            if let Some(o) = child(x, "outline") {
                if o.attribute("style") != Some("none") {
                    st.borders.push((
                        num(o.attribute("width").unwrap_or("1"), 0., 10000.)?,
                        color(o)?,
                    ));
                }
            }
        } else {
            if let Some(w) = value(s, "width") {
                st.width = num(w, 0.01, 10000.)?
            }
            if let Some(j) = value(s, "join") {
                st.join = Join::parse(j)?
            }
            if let Some(brush) = value(s, "style") {
                if brush != "SolidPattern" {
                    return Err(format!("Unsupported Qt brush pattern: {brush}"));
                }
            }
        }
    }
    if let Some(colors) = child(x, "colors") {
        let list = colors
            .children()
            .filter(|n| n.has_tag_name("color"))
            .map(color)
            .collect::<Res<Vec<_>>>()?;
        if !list.is_empty() {
            st.colors = list;
        }
    }
    if let Some(borders) = child(x, "borders") {
        for b in borders.children().filter(|n| n.has_tag_name("border")) {
            st.borders.push((
                num(b.attribute("width").unwrap_or("1"), 0., 10000.)?,
                color(b)?,
            ));
        }
    }
    if st.borders.len() > 32 || st.colors.len() > 4096 {
        return Err("Too many colors or borders.".into());
    }
    Ok(st)
}
pub fn parse(s: &str) -> Res<Graph> {
    let doc = Document::parse_with_options(
        s,
        ParsingOptions {
            allow_dtd: false,
            nodes_limit: 600_000,
        },
    )
    .map_err(|e| e.to_string())?;
    let root = doc.root_element();
    if !root.has_tag_name("knot") {
        return Err("Expected a Knotter .knot document.".into());
    }
    let v = root
        .attribute("version")
        .unwrap_or("1")
        .parse::<u8>()
        .map_err(|_| "Invalid .knot version")?;
    if !(1..=4).contains(&v) {
        return Err(format!("Unsupported .knot version {v}"));
    }
    let graph = child(root, "graph").ok_or("Missing graph")?;
    let mut g = Graph {
        style: child(root, "style")
            .map(|n| parse_style(n, v))
            .transpose()?
            .unwrap_or_else(Style::classic),
        ..Graph::default()
    };
    let nodes = if v < 3 {
        graph
    } else {
        child(graph, "nodes").ok_or("Missing nodes")?
    };
    let mut ids = HashMap::new();
    for n in nodes.children().filter(|n| n.has_tag_name("node")) {
        let id = n
            .attribute("id")
            .filter(|s| !s.is_empty())
            .ok_or("Node without an id")?;
        if ids.insert(id, g.nodes.len()).is_some() {
            return Err(format!("Duplicate node id {id}"));
        }
        let pos = |key: &str| num(n.attribute(key).unwrap_or("0"), -1e7, 1e7);
        let p = vec2(pos("x")?, pos("y")?);
        let style = child(n, if v < 3 { "custom-style" } else { "style" })
            .map(node_style)
            .transpose()?
            .unwrap_or_default();
        g.nodes.push(Node { p, style });
        if g.nodes.len() > MAX_NODES {
            return Err("Too many nodes.".into());
        }
    }
    let mut seen = HashSet::new();
    for e in graph.descendants().filter(|n| n.has_tag_name("edge")) {
        let left = if v < 3 {
            e.parent().and_then(|n| n.attribute("id"))
        } else {
            e.attribute("v1")
        };
        let right = e.attribute(if v < 3 { "target" } else { "v2" });
        let lookup = |s: Option<&str>| {
            ids.get(s.unwrap_or(""))
                .copied()
                .ok_or("An edge references a missing node")
        };
        let (a, b) = (lookup(left)?, lookup(right)?);
        if a == b {
            return Err("Self-connected edges cannot be woven.".into());
        }
        if !seen.insert((a.min(b), a.max(b))) {
            if v < 3 {
                continue;
            }
            return Err("Duplicate edge.".into());
        }
        let kind = Kind::parse(
            e.attribute("type")
                .or_else(|| e.attribute("style"))
                .unwrap_or("regular"),
        )?;
        let style = child(e, "style")
            .map(edge_style)
            .transpose()?
            .unwrap_or_default();
        g.edges.push(Edge { a, b, kind, style });
        if g.edges.len() > MAX_EDGES {
            return Err("Too many edges.".into());
        }
    }
    Ok(g)
}
fn tag(buf: &mut String, key: &str, v: Option<f32>) {
    if let Some(x) = v {
        write!(buf, "<{key}>{x}</{key}>").unwrap()
    }
}
pub fn encode(g: &Graph) -> String {
    let st = &g.style;
    let mut s = String::from(concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<knot version=\"4\" generator=\"Knotter RS ",
        env!("CARGO_PKG_VERSION"),
        "\">\n  <style>\n    <colors>\n"
    ));
    for &c in &st.colors {
        writeln!(s, "      <color alpha=\"{}\">{}</color>", c[3], hex(c)).unwrap()
    }
    s.push_str("    </colors>\n    <borders>\n");
    for &(w, c) in &st.borders {
        writeln!(
            s,
            "      <border width=\"{w}\" alpha=\"{}\">{}</border>",
            c[3],
            hex(c)
        )
        .unwrap()
    }
    s.push_str("    </borders>\n");
    let c = st.cusp;
    writeln!(s,"    <cusp><shape>{}</shape><angle>{}</angle><distance>{}</distance><curve>{}</curve></cusp>",c.shape.key(),c.angle,c.distance,c.curve).unwrap();
    let x = st.cross;
    writeln!(
        s,
        "    <crossing><gap>{}</gap><slide>{}</slide><curve>{}</curve></crossing>",
        x.gap, x.slide, x.curve
    )
    .unwrap();
    writeln!(
        s,
        "    <stroke><width>{}</width><style>SolidPattern</style><join>{}</join></stroke>",
        st.width,
        st.join.key()
    )
    .unwrap();
    s.push_str("  </style>\n  <graph>\n    <nodes>\n");
    for (i, n) in g.nodes.iter().enumerate() {
        write!(
            s,
            "      <node id=\"node_{i}\" x=\"{}\" y=\"{}\"",
            n.p.x, n.p.y
        )
        .unwrap();
        let z = n.style;
        if z == NodeStyle::default() {
            s.push_str("/>\n")
        } else {
            s.push_str("><style>");
            if let Some(sh) = z.shape {
                write!(s, "<shape>{}</shape>", sh.key()).unwrap()
            }
            tag(&mut s, "angle", z.angle);
            tag(&mut s, "distance", z.distance);
            tag(&mut s, "curve", z.curve);
            s.push_str("</style></node>\n");
        }
    }
    s.push_str("    </nodes>\n    <edges>\n");
    for e in &g.edges {
        write!(
            s,
            "      <edge type=\"{}\" v1=\"node_{}\" v2=\"node_{}\"",
            e.kind.key(),
            e.a,
            e.b
        )
        .unwrap();
        let z = e.style;
        if z == EdgeStyle::default() {
            s.push_str("/>\n")
        } else {
            s.push_str("><style>");
            tag(&mut s, "gap", z.gap);
            tag(&mut s, "slide", z.slide);
            tag(&mut s, "curve", z.curve);
            s.push_str("</style></edge>\n");
        }
    }
    s.push_str("    </edges>\n  </graph>\n</knot>\n");
    s
}
pub fn load(path: &Path) -> Res<Graph> {
    let mut s = String::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_BYTES + 1)
        .read_to_string(&mut s)
        .map_err(|e| e.to_string())?;
    if s.len() as u64 > MAX_BYTES {
        return Err("Project exceeds 32 MiB.".into());
    }
    parse(&s)
}
// Write beside the destination and rename only after the complete file has flushed.
pub fn write_file(path: &Path, data: &[u8]) -> Res<()> {
    let parent = path.parent().ok_or("Expected a filename")?;
    let tmp = parent.join(format!(
        ".knotter-{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let result = out.write_all(data).and_then(|_| out.sync_all());
    drop(out);
    let result = result.and_then(|_| fs::rename(&tmp, path));
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(|e| e.to_string())
}
pub fn save(path: &Path, g: &Graph) -> Res<()> {
    let xml = encode(g);
    if xml.len() as u64 > MAX_BYTES || parse(&xml)? != *g {
        return Err("The project could not be verified. Original file kept.".into());
    }
    write_file(path, xml.as_bytes())
}
include!(concat!(env!("OUT_DIR"), "/letters.rs"));
pub fn lettering(text: &str) -> Res<Graph> {
    let mut g = Graph::default();
    let mut offset = 0.;
    for c in text.chars().take(128) {
        if c == ' ' {
            offset += 160.;
            continue;
        }
        let s = GLYPHS
            .iter()
            .find(|(k, _)| *k == c)
            .ok_or_else(|| format!("The Knotter alphabet does not contain '{c}'."))?
            .1;
        let letter = parse(s)?;
        let (_, hi) = letter.bounds();
        g.append(&letter, vec2(offset, 0.))?;
        g.style = letter.style;
        g.style.colors = vec![TEAL, GOLD];
        offset += hi.x + 48.;
    }
    if text.chars().count() > 128 || g.nodes.is_empty() {
        return Err("Enter up to 128 characters.".into());
    }
    Ok(g)
}
