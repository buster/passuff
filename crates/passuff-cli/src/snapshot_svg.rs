//! Render a ratatui buffer as a deterministic SVG screen reference.

use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

const CELL: f64 = 8.0;
const FONT_SIZE: f64 = 7.0;

pub fn render(buffer: &Buffer, width: u16, height: u16) -> String {
    let pixel_width = f64::from(width) * CELL;
    let pixel_height = f64::from(height) * CELL;
    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" \
         viewBox=\"0 0 {pixel_width} {pixel_height}\" \
         style=\"width:{pixel_width}px;height:{pixel_height}px\" \
         shape-rendering=\"crispEdges\">\n"
    ));
    svg.push_str(&format!(
        "<rect x=\"0\" y=\"0\" width=\"{pixel_width}\" height=\"{pixel_height}\" fill=\"#000000\"/>\n"
    ));
    for y in 0..height {
        let mut x = 0u16;
        while x < width {
            let Some(cell) = buffer.cell((x, y)) else {
                x += 1;
                continue;
            };
            let style = CellStyle::from_cell(cell);
            let start = x;
            let mut text = String::new();
            while x < width {
                let Some(next) = buffer.cell((x, y)) else {
                    break;
                };
                if CellStyle::from_cell(next) != style {
                    break;
                }
                text.push_str(next.symbol());
                x += 1;
            }
            let trimmed_start = text.chars().take_while(|ch| *ch == ' ').count();
            let trimmed_end = text.chars().rev().take_while(|ch| *ch == ' ').count();
            let char_count = text.chars().count();
            if trimmed_start + trimmed_end >= char_count {
                continue;
            }
            let visible: String = text
                .chars()
                .skip(trimmed_start)
                .take(char_count - trimmed_start - trimmed_end)
                .collect();
            if let Some(background) = style.background {
                svg.push_str(&format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{CELL}\" fill=\"{background}\"/>\n",
                    f64::from(start) * CELL,
                    f64::from(y) * CELL,
                    char_count as f64 * CELL
                ));
            }
            let x_position = f64::from(start + trimmed_start as u16) * CELL + 0.5;
            let y_position = f64::from(y) * CELL + CELL - 1.5;
            svg.push_str(&format!(
                "<text x=\"{x_position}\" y=\"{y_position}\" font-family=\"monospace\" \
                 font-size=\"{FONT_SIZE}\" fill=\"{}\" xml:space=\"preserve\"{}{}>{}</text>\n",
                style.foreground,
                if style.bold {
                    " font-weight=\"bold\""
                } else {
                    ""
                },
                if style.italic {
                    " font-style=\"italic\""
                } else {
                    ""
                },
                escape(&visible)
            ));
        }
    }
    svg.push_str("</svg>\n");
    svg
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct CellStyle {
    foreground: String,
    background: Option<String>,
    bold: bool,
    italic: bool,
}

impl CellStyle {
    fn from_cell(cell: &ratatui::buffer::Cell) -> Self {
        let mut foreground = cell.fg;
        let mut background = cell.bg;
        if cell.modifier.contains(Modifier::REVERSED) {
            std::mem::swap(&mut foreground, &mut background);
        }
        let mut foreground = color_hex(foreground, "#d0d0d0");
        if cell.modifier.contains(Modifier::DIM) {
            foreground = dim(&foreground);
        }
        let background = if background == Color::Reset {
            None
        } else {
            Some(color_hex(background, "#000000"))
        };
        Self {
            foreground,
            background,
            bold: cell.modifier.contains(Modifier::BOLD),
            italic: cell.modifier.contains(Modifier::ITALIC),
        }
    }
}

fn color_hex(color: Color, reset: &str) -> String {
    let (red, green, blue) = match color {
        Color::Reset => return reset.to_string(),
        Color::Black => (0, 0, 0),
        Color::Red => (205, 49, 49),
        Color::Green => (13, 188, 121),
        Color::Yellow => (229, 229, 16),
        Color::Blue => (36, 114, 200),
        Color::Magenta => (188, 63, 188),
        Color::Cyan => (17, 168, 205),
        Color::Gray => (229, 229, 229),
        Color::DarkGray => (102, 102, 102),
        Color::LightRed => (241, 76, 76),
        Color::LightGreen => (35, 209, 139),
        Color::LightYellow => (245, 245, 67),
        Color::LightBlue => (59, 142, 234),
        Color::LightMagenta => (214, 112, 214),
        Color::LightCyan => (41, 184, 219),
        Color::White => (255, 255, 255),
        Color::Rgb(red, green, blue) => (red, green, blue),
        Color::Indexed(index) => indexed(index),
    };
    format!("#{red:02x}{green:02x}{blue:02x}")
}

fn indexed(index: u8) -> (u8, u8, u8) {
    const BASE: [(u8, u8, u8); 16] = [
        (0, 0, 0),
        (128, 0, 0),
        (0, 128, 0),
        (128, 128, 0),
        (0, 0, 128),
        (128, 0, 128),
        (0, 128, 128),
        (192, 192, 192),
        (128, 128, 128),
        (255, 0, 0),
        (0, 255, 0),
        (255, 255, 0),
        (0, 0, 255),
        (255, 0, 255),
        (0, 255, 255),
        (255, 255, 255),
    ];
    if index < 16 {
        return BASE[usize::from(index)];
    }
    if index < 232 {
        const LEVELS: [u8; 6] = [0, 95, 135, 175, 215, 255];
        let value = index - 16;
        let red = LEVELS[usize::from(value / 36)];
        let green = LEVELS[usize::from((value % 36) / 6)];
        let blue = LEVELS[usize::from(value % 6)];
        return (red, green, blue);
    }
    let level = 8 + (index - 232) * 10;
    (level, level, level)
}

fn dim(hex: &str) -> String {
    let digits = hex.strip_prefix('#').unwrap_or(hex);
    if digits.len() != 6 {
        return hex.to_string();
    }
    let mut channels = [0u8; 3];
    for (index, channel) in channels.iter_mut().enumerate() {
        let part = &digits[index * 2..index * 2 + 2];
        let value = u8::from_str_radix(part, 16).unwrap_or(0);
        *channel = (f64::from(value) * 0.65) as u8;
    }
    format!("#{:02x}{:02x}{:02x}", channels[0], channels[1], channels[2])
}

fn escape(text: &str) -> String {
    let mut escaped = String::new();
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            other => escaped.push(other),
        }
    }
    escaped
}
