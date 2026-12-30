//! The board as an SVG picture, for the README. Blocks are drawn as rectangles and every letter has
//! its own position, so it looks the same whatever monospace font the reader has.

use std::fmt::Write as _;

use ratatui::buffer::{Buffer, Cell};
use ratatui::style::{Color, Modifier};

const BACK: [u8; 3] = [13, 16, 23];
const TEXT: [u8; 3] = [230, 232, 235];
const CELL: (usize, usize) = (10, 20);
const PAD: usize = 12;
const BAR: usize = 34;

fn rgb(color: Color, default: [u8; 3]) -> [u8; 3] {
    match color {
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Black => [0, 0, 0],
        _ => default,
    }
}

fn mix(a: [u8; 3], b: [u8; 3], part: f32) -> [u8; 3] {
    std::array::from_fn(|i| (f32::from(a[i]) * part + f32::from(b[i]) * (1.0 - part)).round() as u8)
}

fn colours(cell: &Cell) -> ([u8; 3], [u8; 3]) {
    let (mut fg, mut bg) = (rgb(cell.fg, TEXT), rgb(cell.bg, BACK));
    if cell.modifier.contains(Modifier::REVERSED) {
        std::mem::swap(&mut fg, &mut bg);
    }
    if cell.modifier.contains(Modifier::DIM) {
        fg = mix(fg, bg, 0.6);
    }
    (fg, bg)
}

/// The part of the cell a block character fills, as x, y, width, height, and how much of its colour.
fn block(symbol: &str) -> Option<((usize, usize, usize, usize), f32)> {
    let (w, h) = CELL;
    Some(match symbol {
        "█" => ((0, 0, w, h), 1.0),
        "▓" => ((0, 0, w, h), 0.75),
        "▒" => ((0, 0, w, h), 0.5),
        "░" => ((0, 0, w, h), 0.25),
        "▀" => ((0, 0, w, h / 2), 1.0),
        "▄" => ((0, h / 2, w, h / 2), 1.0),
        "▌" => ((0, 0, w / 2, h), 1.0),
        "│" => ((w / 2, 0, 1, h), 1.0),
        _ => return None,
    })
}

pub fn svg(buf: &Buffer) -> String {
    let area = buf.area;
    let (w, h) = (usize::from(area.width) * CELL.0 + PAD * 2, usize::from(area.height) * CELL.1 + PAD * 2 + BAR);
    let hex = |c: [u8; 3]| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]);
    let mut o = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" role=\"img\" \
         aria-label=\"The shiprage studio in a terminal\">\n\
         <style>text{{font:16px ui-monospace,'Cascadia Mono','SF Mono',Menlo,Consolas,'DejaVu Sans Mono',monospace;\
         white-space:pre}}.b{{font-weight:700}}</style>\n\
         <rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"8\" fill=\"{}\" stroke=\"#30353d\"/>\n\
         <path d=\"M1 {BAR}.5H{}\" stroke=\"#30353d\"/>\n\
         <text x=\"{}\" y=\"23\" text-anchor=\"middle\" style=\"font-size:13px\" fill=\"#8b9099\">shiprage</text>\n",
        w - 1,
        h - 1,
        hex(BACK),
        w - 1,
        w / 2,
    );
    let mut rects = String::new();
    let mut texts = String::new();
    for y in 0..area.height {
        let top = PAD + BAR + usize::from(y) * CELL.1;
        // Neighbours that share a shape and a colour are one rectangle; letters that share a style, one text.
        let mut bars: Vec<(usize, usize, usize, usize, [u8; 3])> = Vec::new();
        let mut runs: Vec<(bool, [u8; 3], Vec<usize>, String)> = Vec::new();
        let mut covered = 0;
        for x in 0..area.width {
            let cell = &buf[(area.x + x, area.y + y)];
            // The second half of a wide character.
            if covered > 0 {
                covered -= 1;
                continue;
            }
            covered = ratatui::text::Span::raw(cell.symbol()).width().saturating_sub(1);
            let left = PAD + usize::from(x) * CELL.0;
            let (fg, bg) = colours(cell);
            let mut fill = |(dx, dy, w, h): (usize, usize, usize, usize), colour| match bars.last_mut() {
                Some(b) if b.0 + b.2 == left + dx && (b.1, b.3, b.4) == (top + dy, h, colour) => b.2 += w,
                _ => bars.push((left + dx, top + dy, w, h, colour)),
            };
            if bg != BACK {
                fill((0, 0, CELL.0, CELL.1), bg);
            }
            if let Some((shape, part)) = block(cell.symbol()) {
                fill(shape, mix(fg, bg, part));
            } else if cell.symbol() != " " {
                let bold = cell.modifier.contains(Modifier::BOLD);
                let symbol = cell.symbol().replace('&', "&amp;").replace('<', "&lt;");
                match runs.last_mut() {
                    Some(r) if (r.0, r.1) == (bold, fg) => {
                        r.2.push(left);
                        r.3.push_str(&symbol);
                    }
                    _ => runs.push((bold, fg, vec![left], symbol)),
                }
            }
        }
        for (x, y, w, h, c) in bars {
            let _ = writeln!(rects, "<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\" fill=\"{}\"/>", hex(c));
        }
        for (bold, c, xs, text) in runs {
            let xs = xs.iter().map(usize::to_string).collect::<Vec<_>>().join(" ");
            let class = if bold { " class=\"b\"" } else { "" };
            let _ = writeln!(texts, "<text x=\"{xs}\" y=\"{}\" fill=\"{}\"{class}>{text}</text>", top + 15, hex(c));
        }
    }
    let _ = write!(o, "<g shape-rendering=\"crispEdges\">\n{rects}</g>\n{texts}</svg>");
    o
}
