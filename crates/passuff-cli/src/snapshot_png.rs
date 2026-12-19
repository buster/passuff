//! Render a ratatui buffer as a deterministic PNG screen reference.
//!
//! One terminal cell maps to one pixel of the declared capture size. Non-empty
//! cells take their foreground color (with DIM applied), empty cells take
//! their background color, and the remaining backdrop is black.

use ratatui::buffer::Buffer;
use ratatui::style::{Color, Modifier};

pub fn render(buffer: &Buffer, width: u16, height: u16) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(usize::from(width) * usize::from(height) * 3);
    for y in 0..height {
        for x in 0..width {
            let Some(cell) = buffer.cell((x, y)) else {
                pixels.extend_from_slice(&[0, 0, 0]);
                continue;
            };
            let mut foreground = cell.fg;
            let mut background = cell.bg;
            if cell.modifier.contains(Modifier::REVERSED) {
                std::mem::swap(&mut foreground, &mut background);
            }
            let mut color = if cell.symbol().trim().is_empty() {
                color_rgb(background, [0, 0, 0])
            } else {
                color_rgb(foreground, [208, 208, 208])
            };
            if cell.modifier.contains(Modifier::DIM) && !cell.symbol().trim().is_empty() {
                for channel in &mut color {
                    *channel = (f64::from(*channel) * 0.65) as u8;
                }
            }
            pixels.extend_from_slice(&color);
        }
    }
    encode_png(width, height, &pixels)
}

fn color_rgb(color: Color, reset: [u8; 3]) -> [u8; 3] {
    match color {
        Color::Reset => reset,
        Color::Black => [0, 0, 0],
        Color::Red => [205, 49, 49],
        Color::Green => [13, 188, 121],
        Color::Yellow => [229, 229, 16],
        Color::Blue => [36, 114, 200],
        Color::Magenta => [188, 63, 188],
        Color::Cyan => [17, 168, 205],
        Color::Gray => [229, 229, 229],
        Color::DarkGray => [102, 102, 102],
        Color::LightRed => [241, 76, 76],
        Color::LightGreen => [35, 209, 139],
        Color::LightYellow => [245, 245, 67],
        Color::LightBlue => [59, 142, 234],
        Color::LightMagenta => [214, 112, 214],
        Color::LightCyan => [41, 184, 219],
        Color::White => [255, 255, 255],
        Color::Rgb(red, green, blue) => [red, green, blue],
        Color::Indexed(index) => indexed(index),
    }
}

fn indexed(index: u8) -> [u8; 3] {
    const BASE: [[u8; 3]; 16] = [
        [0, 0, 0],
        [128, 0, 0],
        [0, 128, 0],
        [128, 128, 0],
        [0, 0, 128],
        [128, 0, 128],
        [0, 128, 128],
        [192, 192, 192],
        [128, 128, 128],
        [255, 0, 0],
        [0, 255, 0],
        [255, 255, 0],
        [0, 0, 255],
        [255, 0, 255],
        [0, 255, 255],
        [255, 255, 255],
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
        return [red, green, blue];
    }
    let level = 8 + (index - 232) * 10;
    [level, level, level]
}

fn encode_png(width: u16, height: u16, pixels: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity(usize::from(height) * (1 + usize::from(width) * 3));
    for y in 0..height {
        raw.push(0);
        let start = usize::from(y) * usize::from(width) * 3;
        let end = start + usize::from(width) * 3;
        raw.extend_from_slice(&pixels[start..end]);
    }

    let mut png = Vec::new();
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&u32::from(width).to_be_bytes());
    ihdr.extend_from_slice(&u32::from(height).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    write_chunk(&mut png, b"IHDR", &ihdr);

    let mut zlib = Vec::new();
    zlib.extend_from_slice(&[0x78, 0x01]);
    let mut offset = 0;
    while offset < raw.len() {
        let chunk_len = (raw.len() - offset).min(65_535);
        let final_block = offset + chunk_len == raw.len();
        zlib.push(if final_block { 0x01 } else { 0x00 });
        let length = chunk_len as u16;
        zlib.extend_from_slice(&length.to_le_bytes());
        zlib.extend_from_slice(&(!length).to_le_bytes());
        zlib.extend_from_slice(&raw[offset..offset + chunk_len]);
        offset += chunk_len;
    }
    zlib.extend_from_slice(&adler32(&raw).to_be_bytes());
    write_chunk(&mut png, b"IDAT", &zlib);
    write_chunk(&mut png, b"IEND", &[]);
    png
}

fn write_chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend_from_slice(&(data.len() as u32).to_be_bytes());
    png.extend_from_slice(kind);
    png.extend_from_slice(data);
    let mut crc = Crc32::new();
    crc.update(kind);
    crc.update(data);
    png.extend_from_slice(&crc.finish().to_be_bytes());
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut a = 1u32;
    let mut b = 0u32;
    for byte in data {
        a = (a + u32::from(*byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

struct Crc32(u32);

impl Crc32 {
    fn new() -> Self {
        Self(0xffff_ffff)
    }

    fn update(&mut self, data: &[u8]) {
        for byte in data {
            self.0 ^= u32::from(*byte);
            for _ in 0..8 {
                if self.0 & 1 == 1 {
                    self.0 = (self.0 >> 1) ^ 0xedb8_8320;
                } else {
                    self.0 >>= 1;
                }
            }
        }
    }

    fn finish(self) -> u32 {
        !self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::widgets::Paragraph;
    use ratatui::{Frame, Terminal};

    fn render_text(width: u16, height: u16, text: &str) -> Vec<u8> {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame: &mut Frame| {
                frame.render_widget(Paragraph::new(text), frame.area());
            })
            .unwrap();
        render(terminal.backend().buffer(), width, height)
    }

    #[test]
    fn png_header_carries_the_exact_capture_size() {
        let bytes = render_text(80, 24, "hello");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&bytes[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes(bytes[16..20].try_into().unwrap()), 80);
        assert_eq!(u32::from_be_bytes(bytes[20..24].try_into().unwrap()), 24);
    }

    #[test]
    fn rendering_is_deterministic() {
        assert_eq!(
            render_text(120, 40, "passuff visual reference"),
            render_text(120, 40, "passuff visual reference")
        );
    }
}
