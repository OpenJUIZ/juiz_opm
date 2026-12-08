// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) ysuga

//! The SVG of a placed [`Scene`] (spec/diagram.md §3).

use std::collections::HashMap;
use std::fmt::Write;

use opm_model::LinkKind;

use crate::abbrev::{Edge, EdgeKind, EndRef, Head, Node, Note, Proc, Scene, Shape, StateSym};
use crate::dot::Status;
use crate::layout::{Placement, Sizes};

const FONT: &str = "Helvetica, Arial, sans-serif";
/// Port radius.
const PR: f64 = 5.0;
const PORT_STEP: f64 = 26.0;
const BLUE: &str = "#2b5fa8";
const MARGIN_X: f64 = 20.0;
const MARGIN_TOP: f64 = 44.0;

/// Text width estimate: ASCII is narrow, the rest (kana, kanji, symbols) is square.
pub fn tw(s: &str, size: impl Into<f64>) -> f64 {
    s.chars()
        .map(|c| if (c as u32) < 128 { 0.6 } else { 1.0 })
        .sum::<f64>()
        * size.into()
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn note_text(n: &Note) -> String {
    match n {
        Note::Default(v) => format!("= {}", v),
        Note::Applied(v) => format!("← {} (p_apply)", v),
    }
}

fn proc_name(p: &Proc) -> String {
    match p.mark {
        Some(m) => format!("{} {}", m, p.name),
        None => p.name.clone(),
    }
}

/// (ellipse width, ellipse height, room for notes on the left).
fn proc_size(p: &Proc) -> (f64, f64, f64) {
    // the name fits with a margin; ports widen it below
    let w = tw(&proc_name(p), 13).max(tw(p.sub.as_deref().unwrap_or(""), 9)) * 1.1 + 44.0;
    let h = (PORT_STEP * p.args.len() as f64 + 22.0).max(50.0);
    // widen until no port name runs into the name or the type in the middle
    let texts = [
        (
            if p.sub.is_some() { -7.0 } else { 0.0 },
            tw(&proc_name(p), 13) / 2.0,
            7.5,
        ),
        (10.0, tw(p.sub.as_deref().unwrap_or(""), 9) / 2.0, 5.0),
    ];
    let n = p.args.len() as f64;
    let mut w = w;
    while w < 2000.0
        && p.args.iter().enumerate().any(|(i, a)| {
            let dy = (i as f64 - (n - 1.0) / 2.0) * PORT_STEP;
            let off = w / 2.0 * (1.0 - (dy / (h / 2.0)).powi(2)).max(0.0).sqrt();
            let end = -off + 9.0 + tw(&a.name, 9) + 6.0;
            texts
                .iter()
                .any(|&(ty, half, hh)| half > 0.0 && (dy - ty).abs() < hh + 5.0 && end > -half)
        })
    {
        w += 6.0;
    }
    let notes = p
        .args
        .iter()
        .filter_map(|a| a.note.as_ref())
        .map(|n| tw(&note_text(n), 9) + 22.0)
        .fold(0.0, f64::max);
    (w, h, notes)
}

fn states_width(states: &[StateSym]) -> f64 {
    states.iter().map(|s| tw(&s.name, 11) + 26.0).sum::<f64>() + 10.0 * (states.len() as f64 + 1.0)
}

/// Room on the right of an ellipse for the return port and its type.
fn out_size(p: &Proc) -> f64 {
    match &p.out {
        Some(l) => tw(l, 9) + 14.0,
        None => 0.0,
    }
}

/// The size of a node for the layout: (width, height), notes included.
pub fn size(n: &Node) -> (f64, f64) {
    match &n.shape {
        Shape::Process(p) => {
            let (w, h, notes) = proc_size(p);
            (w + notes + out_size(p), h)
        }
        Shape::Container {
            name,
            detail,
            procs,
        } => {
            let head = (tw(name, 13) * 1.1).max(detail_width(detail)) + 30.0;
            let extra = detail_extra(detail);
            let rows: Vec<_> = procs
                .iter()
                .map(|p| {
                    let (w, h, n) = proc_size(p);
                    (w + out_size(p), h, n)
                })
                .collect();
            let w = rows
                .iter()
                .map(|(w, _, n)| w + n + 30.0)
                .fold(head, f64::max);
            let h = extra
                + if rows.is_empty() {
                    48.0
                } else {
                    46.0 + rows.iter().map(|(_, h, _)| h + 12.0).sum::<f64>() + 6.0
                };
            (w, h)
        }
        Shape::Ec {
            name,
            detail,
            states,
        } => {
            let w = (tw(name, 13) + 20.0)
                .max(detail_width(detail))
                .max(states_width(states))
                + 30.0;
            let h = if states.is_empty() { 50.0 } else { 84.0 };
            (w, h + detail_extra(detail))
        }
        Shape::Object {
            name, sub, states, ..
        } => {
            let w = tw(name, 13)
                .max(tw(sub.as_deref().unwrap_or(""), 9))
                .max(states_width(states))
                + 36.0;
            let h = match (states.is_empty(), sub.is_some()) {
                (true, false) => 40.0,
                (true, true) => 50.0,
                (false, false) => 72.0,
                (false, true) => 84.0,
            };
            (w, h)
        }
    }
}

pub fn sizes(scene: &Scene) -> Sizes {
    scene
        .nodes
        .iter()
        .map(|n| (n.id.clone(), size(n)))
        .collect()
}

/// The label Graphviz reserves room for at the top of a frame.
pub fn frame_label(scene: &Scene, id: &str) -> String {
    let f = scene.frame(id).expect("frame");
    match &f.sub {
        Some(s) => format!("{}  {}", f.label, s),
        None => f.label.clone(),
    }
}

#[derive(Debug, Clone, Copy)]
enum Geo {
    Ellipse(f64, f64, f64, f64),
    Rect(f64, f64, f64, f64),
}

impl Geo {
    fn center(self) -> (f64, f64) {
        match self {
            Geo::Ellipse(cx, cy, ..) => (cx, cy),
            Geo::Rect(x0, y0, x1, y1) => ((x0 + x1) / 2.0, (y0 + y1) / 2.0),
        }
    }

    /// The point on the outline facing `to`, and the outward direction there.
    fn toward(self, to: (f64, f64)) -> ((f64, f64), (f64, f64)) {
        let (cx, cy) = self.center();
        let (dx, dy) = (to.0 - cx, to.1 - cy);
        let (hw, hh) = match self {
            Geo::Ellipse(_, _, rx, ry) => (rx, ry),
            Geo::Rect(x0, y0, x1, y1) => ((x1 - x0) / 2.0, (y1 - y0) / 2.0),
        };
        if dx.abs() / hw.max(1.0) >= dy.abs() / hh.max(1.0) {
            let s = dx.signum();
            ((cx + s * hw, cy), (s, 0.0))
        } else {
            let s = dy.signum();
            ((cx, cy + s * hh), (0.0, s))
        }
    }
}

#[derive(Default)]
struct Svg {
    frames: String,
    shapes: String,
    /// Backgrounds of edge labels, under the lines.
    label_bg: String,
    edges: String,
    text: String,
    geo: HashMap<String, Geo>,
    ports: HashMap<(String, usize), (f64, f64)>,
    outs: HashMap<String, (f64, f64)>,
    states: HashMap<(String, String), Geo>,
    /// What a line label must keep clear of: text, ports, symbols, labels placed so far.
    boxes: Vec<Rect>,
    /// Every line drawn, as points along it.
    curves: Vec<Vec<(f64, f64)>>,
    /// Frame borders, as points along them.
    borders: Vec<Vec<(f64, f64)>>,
    /// The Processes drawn inside a Container.
    boxed: std::collections::HashSet<String>,
    /// Port notes, placed after all lines are drawn.
    notes: Vec<PendingNote>,
    /// Line labels, placed after all lines are drawn.
    labels: Vec<Pending>,
}

/// (x0, y0, x1, y1).
type Rect = (f64, f64, f64, f64);

/// Where a text goes.
#[derive(Clone, Copy)]
enum L {
    Frames,
    Text,
}

/// A line label waiting for its place.
struct Pending {
    /// The line's points, from its start to its end.
    curve: usize,
    text: String,
    color: String,
    /// Places tried first, along the line (0..1).
    order: Vec<f64>,
}

/// A port note waiting for its side.
struct PendingNote {
    port: (f64, f64),
    /// Hang below the port if nothing is in the way (above otherwise).
    down: bool,
    text: String,
    color: &'static str,
}

/// Height of one line of 9 pt text.
const LINE: f64 = 11.0;

/// The box a text takes.
fn text_box(x: f64, y: f64, s: &str, size: f64, bold: bool, anchor: &str) -> Rect {
    let w = tw(s, size) * if bold { 1.1 } else { 1.0 };
    let x0 = match anchor {
        "middle" => x - w / 2.0,
        "end" => x - w,
        _ => x,
    };
    (x0, y - size * 0.55, x0 + w, y + size * 0.55)
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

/// Split a long text into lines of at most `max` characters, breaking after `, ` / `,` or at
/// spaces.
pub fn wrap(s: &str, max: usize) -> Vec<String> {
    let mut lines = vec![];
    let mut cur = String::new();
    // pieces that end where a break may come
    let mut pieces = vec![];
    let mut piece = String::new();
    for c in s.chars() {
        piece.push(c);
        if c == ',' || c == ' ' {
            pieces.push(std::mem::take(&mut piece));
        }
    }
    if !piece.is_empty() {
        pieces.push(piece);
    }
    for p in pieces {
        if !cur.is_empty() && cur.chars().count() + p.trim_end().chars().count() > max {
            lines.push(cur.trim_end().to_string());
            cur.clear();
        }
        cur.push_str(&p);
    }
    if !cur.trim().is_empty() || lines.is_empty() {
        lines.push(cur.trim_end().to_string());
    }
    lines
}

/// The lines of a line label: parts joined by ` · ` go on lines of their own.
pub fn label_lines(s: &str) -> Vec<String> {
    s.split(" · ").map(str::to_string).collect()
}

/// The lines of a symbol's detail (type and creation values).
pub fn detail_lines(s: &str) -> Vec<String> {
    wrap(s, DETAIL_MAX)
}

fn detail_width(s: &str) -> f64 {
    detail_lines(s).iter().map(|l| tw(l, 9)).fold(0.0, f64::max)
}

/// The height a detail takes beyond its first line.
fn detail_extra(s: &str) -> f64 {
    (detail_lines(s).len() as f64 - 1.0) * LINE
}

/// The longest line of a symbol's detail, in characters.
const DETAIL_MAX: usize = 48;

#[allow(clippy::too_many_arguments)]
fn text(
    out: &mut String,
    x: f64,
    y: f64,
    s: &str,
    size: f64,
    color: &str,
    bold: bool,
    anchor: &str,
) {
    let _ = writeln!(
        out,
        r#"<text x="{x:.1}" y="{y:.1}" font-size="{size}" fill="{color}"{w} text-anchor="{anchor}" dominant-baseline="middle" font-family="{FONT}">{s}</text>"#,
        w = if bold { r#" font-weight="bold""# } else { "" },
        s = esc(s)
    );
}

fn fill(status: Status) -> &'static str {
    status.fill().unwrap_or("#ffffff")
}

/// Draw a placed scene.
pub fn to_svg(scene: &Scene, place: &Placement) -> String {
    let mut s = Svg::default();
    let ox = MARGIN_X;
    let oy = MARGIN_TOP;
    // frames, outermost first (bigger first)
    let mut frames: Vec<_> = scene
        .frames
        .iter()
        .filter_map(|f| place.frames.get(&f.id).map(|b| (f, *b)))
        .collect();
    frames.sort_by(|a, b| {
        let area = |r: (f64, f64, f64, f64)| (r.2 - r.0) * (r.3 - r.1);
        area(b.1).total_cmp(&area(a.1))
    });
    for (f, (x0, y0, x1, y1)) in frames {
        let (x0, y0, x1, y1) = (x0 + ox, y0 + oy, x1 + ox, y1 + oy);
        let (stroke, rx, width) = if f.zoom {
            ("#111", 26.0, 1.3)
        } else {
            ("#999", 12.0, 1.2)
        };
        let _ = writeln!(
            s.frames,
            r##"<rect x="{x0:.1}" y="{y0:.1}" width="{:.1}" height="{:.1}" rx="{rx}" fill="{}" stroke="{stroke}" stroke-width="{width}"/>"##,
            x1 - x0,
            y1 - y0,
            f.status.fill().unwrap_or("none")
        );
        let lx = x0 + if f.zoom { 20.0 } else { 12.0 };
        s.put(
            L::Frames,
            lx,
            y0 + 14.0,
            &f.label,
            12.0,
            f.status.text(),
            true,
            "start",
        );
        if let Some(sub) = &f.sub {
            s.put(
                L::Frames,
                lx + tw(&f.label, 12.0) + 10.0,
                y0 + 14.0,
                sub,
                10.0,
                "#888",
                false,
                "start",
            );
        }
        s.geo.insert(f.id.clone(), Geo::Rect(x0, y0, x1, y1));
        // the border, for line labels to keep off
        let side = |a: (f64, f64), b: (f64, f64)| -> Vec<(f64, f64)> {
            (0..=40)
                .map(|i| {
                    let t = i as f64 / 40.0;
                    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
                })
                .collect()
        };
        s.borders.push(side((x0, y0), (x1, y0)));
        s.borders.push(side((x0, y1), (x1, y1)));
        s.borders.push(side((x0, y0), (x0, y1)));
        s.borders.push(side((x1, y0), (x1, y1)));
        s.boxes.push(text_box(
            lx,
            y0 + 14.0,
            &frame_label(scene, &f.id),
            12.0,
            true,
            "start",
        ));
    }

    for n in &scene.nodes {
        let Some(&(x, y)) = place.nodes.get(&n.id) else {
            continue;
        };
        let (x, y) = (x + ox, y + oy);
        let (w, h) = size(n);
        match &n.shape {
            Shape::Process(p) => {
                let (pw, _, notes) = proc_size(p);
                let cx = x - w / 2.0 + notes + pw / 2.0;
                s.process(p, cx, y, n.status);
            }
            Shape::Container {
                name,
                detail,
                procs,
            } => {
                let (x0, y0) = (x - w / 2.0, y - h / 2.0);
                let _ = writeln!(
                    s.shapes,
                    r##"<rect x="{x0:.1}" y="{y0:.1}" width="{w:.1}" height="{h:.1}" fill="{}" stroke="#111" stroke-width="2.2"/>"##,
                    fill(n.status)
                );
                let _ = writeln!(
                    s.shapes,
                    r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#e8eef7"/>"##,
                    x0 + 1.1,
                    y0 + 1.1,
                    w - 2.2,
                    (h - 2.2).min(40.0 + detail_extra(detail))
                );
                s.put(
                    L::Text,
                    x,
                    y0 + 14.0,
                    name,
                    13.0,
                    n.status.text(),
                    true,
                    "middle",
                );
                s.detail(x, y0 + 30.0, detail);
                s.geo
                    .insert(n.id.clone(), Geo::Rect(x0, y0, x0 + w, y0 + h));
                s.boxes.push((x0, y0, x0 + w, y0 + h));
                let mut yy = y0 + 46.0 + detail_extra(detail);
                for p in procs {
                    let (pw, ph, notes) = proc_size(p);
                    let cx = x0 + (w - pw - notes - out_size(p)) / 2.0 + notes + pw / 2.0;
                    s.process(p, cx, yy + ph / 2.0 + 6.0, p.status);
                    s.boxed.insert(p.id.clone());
                    yy += ph + 12.0;
                }
            }
            Shape::Ec {
                name,
                detail,
                states,
            } => {
                let (x0, y0) = (x - w / 2.0, y - h / 2.0);
                let _ = writeln!(
                    s.shapes,
                    r##"<rect x="{x0:.1}" y="{y0:.1}" width="{w:.1}" height="{h:.1}" rx="10" fill="{}" stroke="#111" stroke-width="1.3"/>"##,
                    fill(n.status)
                );
                if states.is_empty() {
                    let e = detail_extra(detail) / 2.0;
                    s.put(
                        L::Text,
                        x,
                        y - 8.0 - e,
                        &format!("⏱ {}", name),
                        13.0,
                        n.status.text(),
                        true,
                        "middle",
                    );
                    s.detail(x, y + 11.0 - e, detail);
                } else {
                    s.put(
                        L::Text,
                        x,
                        y0 + 14.0,
                        name,
                        13.0,
                        n.status.text(),
                        true,
                        "middle",
                    );
                    s.detail(x, y0 + 30.0, detail);
                    s.state_row(&n.id, states, x, y0 + h - 34.0);
                }
                s.geo
                    .insert(n.id.clone(), Geo::Rect(x0, y0, x0 + w, y0 + h));
                s.boxes.push((x0, y0, x0 + w, y0 + h));
            }
            Shape::Object {
                name,
                sub,
                states,
                physical,
                environmental,
            } => {
                let (x0, y0) = (x - w / 2.0, y - h / 2.0);
                let _ = writeln!(
                    s.shapes,
                    r##"<rect x="{x0:.1}" y="{y0:.1}" width="{w:.1}" height="{h:.1}" fill="{}" stroke="#111" stroke-width="{}"{}/>"##,
                    fill(n.status),
                    if *physical { 2.4 } else { 1.2 },
                    if *environmental {
                        r#" stroke-dasharray="5,4""#
                    } else {
                        ""
                    }
                );
                let mut ty = if states.is_empty() { y } else { y0 + 16.0 };
                if sub.is_some() {
                    ty -= 7.0;
                }
                s.put(L::Text, x, ty, name, 13.0, n.status.text(), false, "middle");
                if let Some(sub) = sub {
                    s.put(L::Text, x, ty + 16.0, sub, 9.0, "#777", false, "middle");
                }
                if !states.is_empty() {
                    s.state_row(&n.id, states, x, y0 + h - 34.0);
                }
                s.geo
                    .insert(n.id.clone(), Geo::Rect(x0, y0, x0 + w, y0 + h));
                s.boxes.push((x0, y0, x0 + w, y0 + h));
            }
        }
    }

    for e in &scene.edges {
        s.edge(e);
    }
    s.place_notes();
    s.place_labels();

    let width = place.width + 2.0 * MARGIN_X;
    let height = place.height + MARGIN_TOP + 26.0;
    let mut o = String::new();
    let _ = writeln!(
        o,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width:.0}" height="{height:.0}" viewBox="0 0 {width:.0} {height:.0}">"#
    );
    o.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>\n");
    text(
        &mut o,
        width / 2.0,
        20.0,
        &scene.title,
        14.0,
        "#111",
        true,
        "middle",
    );
    o.push_str(&s.frames);
    o.push_str(&s.shapes);
    o.push_str(&s.label_bg);
    o.push_str(&s.edges);
    o.push_str(&s.text);
    o.push_str("</svg>\n");
    o
}

impl Svg {
    #[allow(clippy::too_many_arguments)]
    fn put(
        &mut self,
        layer: L,
        x: f64,
        y: f64,
        s: &str,
        size: f64,
        color: &str,
        bold: bool,
        anchor: &str,
    ) {
        let out = match layer {
            L::Frames => &mut self.frames,
            L::Text => &mut self.text,
        };
        text(out, x, y, s, size, color, bold, anchor);
        self.boxes.push(text_box(x, y, s, size, bold, anchor));
    }

    /// A symbol's detail, one line under the other from `y`.
    fn detail(&mut self, x: f64, y: f64, s: &str) {
        for (i, l) in detail_lines(s).iter().enumerate() {
            self.put(
                L::Text,
                x,
                y + i as f64 * LINE,
                l,
                9.0,
                "#555",
                false,
                "middle",
            );
        }
    }

    fn process(&mut self, p: &Proc, cx: f64, cy: f64, status: Status) {
        let (w, h, _) = proc_size(p);
        let (rx, ry) = (w / 2.0, h / 2.0);
        let mut extra = String::new();
        if p.dashed {
            extra.push_str(r#" stroke-dasharray="5,4""#);
        }
        let _ = writeln!(
            self.shapes,
            r##"<ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}" fill="{}" stroke="#111" stroke-width="{}"{extra}/>"##,
            fill(status),
            if p.physical { 2.4 } else { 1.3 }
        );
        let name = proc_name(p);
        let ty = if p.sub.is_some() { cy - 7.0 } else { cy };
        self.put(L::Text, cx, ty, &name, 13.0, status.text(), false, "middle");
        if let Some(sub) = &p.sub {
            self.put(L::Text, cx, cy + 10.0, sub, 9.0, "#777", false, "middle");
        }
        let n = p.args.len();
        for (i, a) in p.args.iter().enumerate() {
            let dy = (i as f64 - (n as f64 - 1.0) / 2.0) * PORT_STEP;
            let px = cx - rx * (1.0 - (dy / ry).powi(2)).max(0.0).sqrt();
            let py = cy + dy;
            self.ports.insert((p.id.clone(), i), (px, py));
            let _ = writeln!(
                self.text,
                r##"<circle cx="{px:.1}" cy="{py:.1}" r="{PR}" fill="{}" stroke="#111" stroke-width="1.2"/>"##,
                if a.connected { "#111" } else { "#fff" }
            );
            self.put(L::Text, px + 9.0, py, &a.name, 9.0, "#444", false, "start");
            if let Some(note) = &a.note {
                self.notes.push(PendingNote {
                    port: (px, py),
                    down: dy >= 0.0,
                    text: note_text(note),
                    color: match note {
                        Note::Applied(_) => "#8a5a00",
                        Note::Default(_) => "#666",
                    },
                });
            }
        }
        if let Some(label) = &p.out {
            let (px, py) = (cx + rx, cy);
            self.outs.insert(p.id.clone(), (px + PR + 1.0, py));
            let _ = writeln!(
                self.text,
                r##"<path d="M{:.1},{:.1} L{:.1},{py:.1} L{:.1},{:.1} Z" fill="#111"/>"##,
                px - PR,
                py - PR,
                px + PR + 1.0,
                px - PR,
                py + PR
            );
            if !label.is_empty() {
                self.put(
                    L::Text,
                    px + 6.0,
                    py - 12.0,
                    label,
                    9.0,
                    "#444",
                    false,
                    "start",
                );
            }
        }
        self.geo.insert(p.id.clone(), Geo::Ellipse(cx, cy, rx, ry));
        self.boxes
            .push((cx - rx, cy - ry, cx + rx + PR + 1.0, cy + ry));
    }

    fn state_row(&mut self, owner: &str, states: &[StateSym], cx: f64, y0: f64) {
        let total = states_width(states);
        let mut x = cx - total / 2.0 + 10.0;
        for st in states {
            let sw = tw(&st.name, 11) + 26.0;
            let _ = writeln!(
                self.shapes,
                r##"<rect x="{x:.1}" y="{y0:.1}" width="{sw:.1}" height="24" rx="10" fill="#fff" stroke="#111" stroke-width="{}"/>"##,
                if st.initial { 2.2 } else { 1.0 }
            );
            if st.final_ {
                let _ = writeln!(
                    self.shapes,
                    r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="18" rx="8" fill="none" stroke="#111" stroke-width="0.8"/>"##,
                    x + 3.0,
                    y0 + 3.0,
                    sw - 6.0
                );
            }
            let label = if st.default {
                format!("{} ↙", st.name)
            } else {
                st.name.clone()
            };
            self.put(
                L::Text,
                x + sw / 2.0,
                y0 + 12.0,
                &label,
                11.0,
                "#111",
                false,
                "middle",
            );
            self.states.insert(
                (owner.to_string(), st.id.clone()),
                Geo::Rect(x, y0, x + sw, y0 + 24.0),
            );
            x += sw + 10.0;
        }
    }

    /// Centre of an end, to aim the other end at.
    fn center(&self, e: &EndRef) -> Option<(f64, f64)> {
        Some(match e {
            EndRef::Thing(t) => self.geo.get(t)?.center(),
            EndRef::Port(t, i) => *self.ports.get(&(t.clone(), *i))?,
            EndRef::Out(t) => match self.outs.get(t) {
                Some(&p) => p,
                None => self.geo.get(t)?.center(),
            },
            EndRef::State(t, s) => self
                .states
                .get(&(t.clone(), s.clone()))
                .or_else(|| self.geo.get(t))?
                .center(),
        })
    }

    /// The point of an end, and the direction the line leaves it in.
    fn point(&self, e: &EndRef, other: (f64, f64)) -> Option<((f64, f64), (f64, f64))> {
        Some(match e {
            EndRef::Thing(t) => {
                let g = *self.geo.get(t)?;
                let (p, n) = g.toward(other);
                match g {
                    // keep clear of the input ports on the left of a Process
                    Geo::Ellipse(cx, cy, rx, ry)
                        if n.0 < 0.0 && self.ports.contains_key(&(t.clone(), 0)) =>
                    {
                        let _ = other;
                        if self.boxed.contains(t) {
                            // the upper left, above the ports (the top may touch the
                            // ContainerProcess above)
                            ((cx - rx * 0.6, cy - ry * 0.8), (-0.6, -0.8))
                        } else {
                            // the top, left of the middle: clear of the ports and their notes
                            ((cx - rx * 0.35, cy - ry * 0.937), (-0.35, -0.937))
                        }
                    }
                    _ => (p, n),
                }
            }
            EndRef::Port(t, i) => {
                let (x, y) = *self.ports.get(&(t.clone(), *i))?;
                ((x - PR, y), (-1.0, 0.0))
            }
            EndRef::Out(t) => match self.outs.get(t) {
                Some(&p) => (p, (1.0, 0.0)),
                None => self.geo.get(t)?.toward(other),
            },
            EndRef::State(t, s) => self
                .states
                .get(&(t.clone(), s.clone()))
                .or_else(|| self.geo.get(t))?
                .toward(other),
        })
    }

    fn edge(&mut self, e: &Edge) {
        let (Some(c0), Some(c1)) = (self.center(&e.from), self.center(&e.to)) else {
            return;
        };
        let (Some((p0, n0)), Some((p3, n3))) = (self.point(&e.from, c1), self.point(&e.to, c0))
        else {
            return;
        };
        let color = match e.kind {
            EdgeKind::Transform if e.status == Status::Released => BLUE,
            _ => e.status.line(),
        };
        let (width, dashed) = match e.kind {
            EdgeKind::Push => (2.6, false),
            EdgeKind::Transform => (3.2, false),
            EdgeKind::EcInvokes | EdgeKind::Call | EdgeKind::Pose | EdgeKind::Subscribe => {
                (1.2, true)
            }
            _ => (1.2, false),
        };
        let dash = if e.kind == EdgeKind::Apply {
            // dotted, as juiz's web UI draws an apply connection
            r#" stroke-dasharray="2,3""#
        } else if dashed {
            r#" stroke-dasharray="6,4""#
        } else {
            ""
        };

        // a line from a Thing to itself: a loop above it
        if e.from == e.to {
            let y = p0.1;
            let (cx, cy) = c0;
            let top = match self.geo.get(e.from.thing()) {
                Some(Geo::Ellipse(_, cy, _, ry)) => cy - ry,
                Some(Geo::Rect(_, y0, ..)) => *y0,
                None => y,
            };
            let (a, b) = ((cx + 18.0, top + 2.0), (cx - 18.0, top + 2.0));
            let _ = writeln!(
                self.edges,
                r#"<path d="M{:.1},{:.1} C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="none" stroke="{color}" stroke-width="{width}"{dash}/>"#,
                a.0,
                a.1,
                a.0 + 20.0,
                a.1 - 40.0,
                b.0 - 20.0,
                b.1 - 40.0,
                b.0,
                b.1
            );
            self.head(e.head, b, (b.0 - 20.0, b.1 - 40.0), color);
            if let Some(l) = &e.label {
                let lines = label_lines(l);
                let y = top - 36.0 - (lines.len() as f64 - 1.0) * LINE;
                self.label(cx, y, &lines, color);
            }
            let _ = cy;
            return;
        }

        let d = (((p3.0 - p0.0).powi(2) + (p3.1 - p0.1).powi(2)).sqrt() / 2.5).max(30.0);
        // end the line where the head starts
        let back = match e.head {
            Head::Arrow => 8.0,
            Head::WhiteDot | Head::BlackDot => 9.0,
            _ => 0.0,
        };
        let front = match e.tail {
            Head::Arrow => 8.0,
            Head::Triangle(_) => 13.0,
            Head::WhiteDot | Head::BlackDot => 9.0,
            _ => 0.0,
        };
        let q0 = (p0.0 + n0.0 * front, p0.1 + n0.1 * front);
        let q3 = (p3.0 + n3.0 * back, p3.1 + n3.1 * back);
        // An end pulls the line out along its direction no further than the other end lies
        // that way, so the line does not swing past it; a slanted end (the upper left or top
        // of a Process with ports) pulls only a little.
        let pull = |q: (f64, f64), n: (f64, f64), other: (f64, f64)| {
            let ahead = (other.0 - q.0) * n.0 + (other.1 - q.1) * n.1;
            let d = if ahead > 0.0 {
                d.min(ahead.max(30.0))
            } else {
                d
            };
            if n.0 != 0.0 && n.1 != 0.0 {
                d.min(40.0)
            } else {
                d
            }
        };
        let (k0, k3) = (pull(q0, n0, q3), pull(q3, n3, q0));
        let c1p = (q0.0 + n0.0 * k0, q0.1 + n0.1 * k0);
        let c2p = (q3.0 + n3.0 * k3, q3.1 + n3.1 * k3);
        let _ = writeln!(
            self.edges,
            r#"<path d="M{:.1},{:.1} C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="none" stroke="{color}" stroke-width="{width}"{dash}/>"#,
            q0.0, q0.1, c1p.0, c1p.1, c2p.0, c2p.1, q3.0, q3.1
        );
        self.head(e.head, p3, q3, color);
        self.head(e.tail, p0, q0, color);

        let bez = |t: f64| {
            let u = 1.0 - t;
            let f = |a: f64, b: f64, c: f64, d: f64| {
                u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
            };
            (f(q0.0, c1p.0, c2p.0, q3.0), f(q0.1, c1p.1, c2p.1, q3.1))
        };
        let (mx, my) = bez(0.5);
        self.curves
            .push((0..=40).map(|i| bez(i as f64 / 40.0)).collect());
        if e.kind == EdgeKind::Transform {
            let (ax, ay) = bez(0.47);
            let (bx, by) = bez(0.53);
            let a = (by - ay).atan2(bx - ax);
            let (l, w) = (16.0, 9.0);
            let tip = (mx + l / 2.0 * a.cos(), my + l / 2.0 * a.sin());
            let b1 = (
                mx - l / 2.0 * a.cos() - w * a.sin(),
                my - l / 2.0 * a.sin() + w * a.cos(),
            );
            let b2 = (
                mx - l / 2.0 * a.cos() + w * a.sin(),
                my - l / 2.0 * a.sin() - w * a.cos(),
            );
            let _ = writeln!(
                self.edges,
                r##"<path d="M{:.1},{:.1} L{:.1},{:.1} L{:.1},{:.1} Z" fill="#fff" stroke="{color}" stroke-width="1.6"/>"##,
                tip.0, tip.1, b1.0, b1.1, b2.0, b2.1
            );
            let xs = [tip.0, b1.0, b2.0];
            let ys = [tip.1, b1.1, b2.1];
            let min = |v: [f64; 3]| v.iter().copied().fold(f64::INFINITY, f64::min);
            let max = |v: [f64; 3]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            self.boxes.push((min(xs), min(ys), max(xs), max(ys)));
        }
        if let Some(l) = &e.label {
            self.labels.push(Pending {
                curve: self.curves.len() - 1,
                text: l.clone(),
                color: color.to_string(),
                order: vec![0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8],
            });
        }
    }

    /// Hang each port note below or above its port, on the side that crosses fewer lines
    /// and texts.
    fn place_notes(&mut self) {
        let pending = std::mem::take(&mut self.notes);
        for n in pending {
            let (px, py) = n.port;
            let side = |down: bool| -> (f64, f64, Rect) {
                let (nx, ny) = (px - 14.0, py + if down { 16.0 } else { -16.0 });
                let r = text_box(nx - 2.0, ny + 2.0, &n.text, 9.0, false, "end");
                (nx, ny, r)
            };
            let cost = |r: Rect| {
                let mut c = 4.0 * self.boxes.iter().filter(|b| overlaps(r, **b)).count() as f64;
                for cv in self.curves.iter().chain(self.borders.iter()) {
                    if cv
                        .iter()
                        .any(|q| q.0 > r.0 && q.0 < r.2 && q.1 > r.1 && q.1 < r.3)
                    {
                        c += 3.0;
                    }
                }
                c
            };
            let first = side(n.down);
            let second = side(!n.down);
            let down = if cost(second.2) + 0.5 < cost(first.2) {
                !n.down
            } else {
                n.down
            };
            let (nx, ny, _) = side(down);
            let _ = writeln!(
                self.shapes,
                r##"<path d="M{:.1},{:.1} L{nx:.1},{ny:.1}" stroke="#999" stroke-width="0.8" fill="none"/>"##,
                px - 3.0,
                py + if down { 3.0 } else { -3.0 }
            );
            self.put(
                L::Text,
                nx - 2.0,
                ny + 2.0,
                &n.text,
                9.0,
                n.color,
                false,
                "end",
            );
        }
    }

    /// Put each line label where it crosses the fewest lines, texts and symbols: above or
    /// below its line, or beside it, at one of several places along it.
    fn place_labels(&mut self) {
        let pending = std::mem::take(&mut self.labels);
        for p in pending {
            let lines = label_lines(&p.text);
            let w = lines.iter().map(|l| tw(l, 9.0)).fold(0.0, f64::max) + 6.0;
            let h = lines.len() as f64 * LINE + 1.0;
            let curve = self.curves[p.curve].clone();
            let mut best: Option<(f64, (f64, f64))> = None;
            for (k, &t) in p.order.iter().enumerate() {
                let i = ((curve.len() - 1) as f64 * t).round() as usize;
                let (mx, my) = curve[i];
                // the line's extent under the label
                let under: Vec<f64> = curve
                    .iter()
                    .filter(|q| (q.0 - mx).abs() <= w / 2.0)
                    .map(|q| q.1)
                    .collect();
                let top = under.iter().copied().fold(my, f64::min);
                let bottom = under.iter().copied().fold(my, f64::max);
                let beside: Vec<f64> = curve
                    .iter()
                    .filter(|q| (q.1 - my).abs() <= h / 2.0)
                    .map(|q| q.0)
                    .collect();
                let left = beside.iter().copied().fold(mx, f64::min);
                let right = beside.iter().copied().fold(mx, f64::max);
                let spots = [
                    (mx, top - 3.0 - h / 2.0),
                    (mx, bottom + 3.0 + h / 2.0),
                    (right + 4.0 + w / 2.0, my),
                    (left - 4.0 - w / 2.0, my),
                ];
                for (j, &c) in spots.iter().enumerate() {
                    let r = (c.0 - w / 2.0, c.1 - h / 2.0, c.0 + w / 2.0, c.1 + h / 2.0);
                    let mut cost = k as f64 * 0.3 + j as f64 * 0.1;
                    cost += 4.0 * self.boxes.iter().filter(|b| overlaps(r, **b)).count() as f64;
                    for (ci, cv) in self.curves.iter().enumerate() {
                        if cv
                            .iter()
                            .any(|q| q.0 > r.0 && q.0 < r.2 && q.1 > r.1 && q.1 < r.3)
                        {
                            cost += if ci == p.curve { 6.0 } else { 3.0 };
                        }
                    }
                    for cv in &self.borders {
                        if cv
                            .iter()
                            .any(|q| q.0 > r.0 && q.0 < r.2 && q.1 > r.1 && q.1 < r.3)
                        {
                            cost += 3.0;
                        }
                    }
                    if r.1 < 0.0 {
                        cost += 10.0;
                    }
                    if best.is_none_or(|b| cost < b.0) {
                        best = Some((cost, c));
                    }
                }
            }
            let Some((_, (x, y))) = best else { continue };
            let y0 = y - h / 2.0 + LINE / 2.0 + 0.5;
            self.label(x, y0, &lines, &p.color);
        }
    }

    /// A label of one or more lines; `y` is the middle of the first line.
    fn label(&mut self, x: f64, y: f64, lines: &[String], color: &str) {
        let w = lines.iter().map(|l| tw(l, 9.0)).fold(0.0, f64::max);
        let h = lines.len() as f64 * LINE + 1.0;
        let _ = writeln!(
            self.label_bg,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#fff" opacity="0.85"/>"##,
            x - w / 2.0 - 3.0,
            y - LINE / 2.0 - 0.5,
            w + 6.0,
            h
        );
        for (i, l) in lines.iter().enumerate() {
            self.put(
                L::Text,
                x,
                y + i as f64 * LINE,
                l,
                9.0,
                color,
                false,
                "middle",
            );
        }
    }

    /// A mark whose point is at `at`, coming from `from`.
    fn head(&mut self, h: Head, at: (f64, f64), from: (f64, f64), color: &str) {
        let a = (at.1 - from.1).atan2(at.0 - from.0);
        let (c, s) = (a.cos(), a.sin());
        let pt = |back: f64, side: f64| (at.0 - back * c - side * s, at.1 - back * s + side * c);
        let poly = |pts: &[(f64, f64)], f: &str| {
            let d: Vec<String> = pts
                .iter()
                .map(|p| format!("{:.1},{:.1}", p.0, p.1))
                .collect();
            format!(
                r#"<path d="M{} Z" fill="{f}" stroke="{color}" stroke-width="1.2"/>"#,
                d.join(" L")
            )
        };
        let out = match h {
            Head::None => return,
            Head::Arrow => poly(&[at, pt(8.0, 4.0), pt(8.0, -4.0)], color),
            Head::OpenArrow => {
                let (a1, a2) = (pt(9.0, 5.0), pt(9.0, -5.0));
                format!(
                    r#"<path d="M{:.1},{:.1} L{:.1},{:.1} L{:.1},{:.1}" fill="none" stroke="{color}" stroke-width="1.2"/>"#,
                    a1.0, a1.1, at.0, at.1, a2.0, a2.1
                )
            }
            Head::WhiteDot | Head::BlackDot => {
                let (x, y) = pt(4.5, 0.0);
                format!(
                    r#"<circle cx="{x:.1}" cy="{y:.1}" r="4.5" fill="{}" stroke="{color}" stroke-width="1.2"/>"#,
                    if h == Head::BlackDot { color } else { "#fff" }
                )
            }
            Head::Triangle(k) => {
                // the apex touches the whole
                let tri = [at, pt(13.0, 7.0), pt(13.0, -7.0)];
                let mut o = poly(
                    &tri,
                    if k == LinkKind::Aggregation {
                        color
                    } else {
                        "#fff"
                    },
                );
                match k {
                    LinkKind::Exhibition => {
                        o.push_str(&poly(&[pt(5.0, 0.0), pt(10.5, 3.0), pt(10.5, -3.0)], color))
                    }
                    LinkKind::Classification => {
                        let (x, y) = pt(9.0, 0.0);
                        let _ = write!(
                            o,
                            r#"<circle cx="{x:.1}" cy="{y:.1}" r="2.2" fill="{color}"/>"#
                        );
                    }
                    _ => {}
                }
                o
            }
        };
        self.edges.push_str(&out);
        self.edges.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::{label_lines, wrap};

    #[test]
    fn wrap_breaks_after_commas_and_spaces() {
        assert_eq!(
            wrap("counter · {\"initial_value\":0}", 48),
            vec!["counter · {\"initial_value\":0}"]
        );
        let lines = wrap(
            "camera_python · {\"model\":{\"path\":\"models/camera.stl\",\"scale\":0.001}}",
            30,
        );
        assert_eq!(
            lines,
            vec![
                "camera_python ·",
                "{\"model\":{\"path\":\"models/camera.stl\",",
                "\"scale\":0.001}}"
            ]
        );
        assert_eq!(wrap("", 10), vec![""]);
    }

    #[test]
    fn label_parts_go_on_lines() {
        assert_eq!(
            label_lines("periodically invokes · 1 Hz"),
            vec!["periodically invokes", "1 Hz"]
        );
        assert_eq!(label_lines("push (con0)"), vec!["push (con0)"]);
    }
}
