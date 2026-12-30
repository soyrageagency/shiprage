//! SHIPRAGE in block letters. Shade characters make the fade, so it looks the same on a dark or a
//! light terminal and with any number of colours.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Style, Stylize};

const LETTERS: [[&str; 5]; 8] = [
    [" #######", "###     ", " ###### ", "     ###", "####### "],
    ["###  ###", "###  ###", "########", "###  ###", "###  ###"],
    ["###", "###", "###", "###", "###"],
    ["####### ", "###  ###", "####### ", "###     ", "###     "],
    ["####### ", "###  ###", "####### ", "###  ###", "###  ###"],
    [" ###### ", "###  ###", "########", "###  ###", "###  ###"],
    [" #######", "###     ", "###  ###", "###  ###", " #######"],
    ["########", "###     ", "######  ", "###     ", "########"],
];

pub const WIDTH: u16 = 66;
/// Rows of the name in the opening, and on the board when there is room.
pub const TALL: u16 = 7;
/// Seconds from an empty screen to the finished name, with a moment to read it.
pub const OPENING: f32 = 1.1;

/// The tallest name that leaves `need` rows for the board. 0: no name.
pub fn rows(width: u16, height: u16, need: u16) -> u16 {
    if width < WIDTH {
        return 0;
    }
    [TALL, 5, 3].into_iter().find(|r| r + 1 + need <= height).unwrap_or(0)
}

/// How many rows below its place a letter still is.
fn sunk(letter: usize, rows: u16, seconds: f32) -> u16 {
    let t = ((seconds - letter as f32 * 0.06) / 0.45).clamp(0.0, 1.0);
    ((1.0 - t).powi(3) * f32::from(rows)).ceil() as u16
}

/// Draws the name in the first `rows` rows of `area`. With `seconds`, as it is at that moment of the
/// opening: each letter rises into place and fades as it climbs.
pub fn draw(buf: &mut Buffer, area: Rect, rows: u16, seconds: Option<f32>) {
    let mut left = area.x;
    for (i, letter) in LETTERS.iter().enumerate() {
        let wide = letter[0].len();
        let sunk = seconds.map_or(0, |s| sunk(i, rows, s));
        let dot = |row: usize, col: usize| letter.get(row).is_some_and(|r| r.as_bytes()[col] == b'#');
        for y in 0..rows.saturating_sub(sunk) {
            for col in 0..wide {
                let row = usize::from(y);
                let at = usize::from(y + sunk);
                let (symbol, style) = if rows == 3 {
                    // Two rows of dots in each row of text.
                    let half = match (dot(row * 2, col), dot(row * 2 + 1, col)) {
                        (true, true) => "█",
                        (true, false) => "▀",
                        (false, true) => "▄",
                        _ => continue,
                    };
                    (half, if at == 0 { Style::new().dim() } else { Style::new() })
                } else {
                    let row = if rows == TALL { [0, 1, 1, 2, 3, 3, 4][row] } else { row };
                    if !dot(row, col) {
                        continue;
                    }
                    let shade = if rows == TALL { at / 2 } else { at.min(3) };
                    (["░", "▒", "▓", "█"][shade], if at == 0 { Style::new().dim() } else { Style::new() })
                };
                if let Some(cell) = buf.cell_mut((left + col as u16, area.y + at as u16)) {
                    cell.set_symbol(symbol).set_style(style);
                }
            }
        }
        left += wide as u16 + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_opening_ends_with_the_name_the_board_shows() {
        let area = Rect::new(0, 0, WIDTH, TALL);
        let at = |seconds| {
            let mut buf = Buffer::empty(area);
            draw(&mut buf, area, TALL, seconds);
            buf
        };
        assert_eq!(at(Some(0.0)), Buffer::empty(area));
        assert_ne!(at(Some(0.4)), at(None));
        assert_eq!(at(Some(0.95)), at(None));
        const { assert!(OPENING <= 1.2) };
    }

    #[test]
    fn the_name_gives_way_to_the_clients() {
        assert_eq!((rows(96, 24, 11), rows(76, 15, 11), rows(76, 12, 11), rows(40, 40, 11)), (7, 3, 0, 0));
        let widths: usize = LETTERS.iter().map(|l| l[0].len() + 1).sum();
        assert_eq!(widths - 1, usize::from(WIDTH));
    }
}
