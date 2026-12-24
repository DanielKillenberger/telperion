//! Pictures put side by side: the contact sheet, a strip and a pair. An
//! image is eight-bit RGBA, top row first, as a still is read back; a sheet
//! says where each of its tiles landed, so a reader needs no caption drawn
//! into the pixels.
use std::path::Path;

use serde_json::{json, Value};
use telperion_render::Still;

/// The longest edge a sheet is written at: what a vision model reads whole.
pub const LONG_EDGE: u32 = 1568;
/// The space between two tiles and the colour it is left in.
const GAP: u32 = 8;
const GROUND: [u8; 4] = [24, 24, 24, 255];

/// The ten digits, three dots wide and five high, a row a number.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 3, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 2, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

#[derive(Clone)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl From<Still> for Image {
    fn from(still: Still) -> Self {
        Self {
            width: still.width,
            height: still.height,
            rgba: still.rgba,
        }
    }
}

impl Image {
    fn blank(width: u32, height: u32) -> Self {
        let rgba = GROUND.repeat((width * height) as usize);
        Self {
            width,
            height,
            rgba,
        }
    }

    fn pixel(&self, x: u32, y: u32) -> &[u8] {
        let at = ((y * self.width + x) * 4) as usize;
        &self.rgba[at..at + 4]
    }

    /// Copies `tile` in with its top left corner at `(x, y)`.
    fn place(&mut self, tile: &Image, x: u32, y: u32) {
        for row in 0..tile.height {
            let from = (row * tile.width * 4) as usize;
            let to = (((y + row) * self.width + x) * 4) as usize;
            let len = (tile.width * 4) as usize;
            self.rgba[to..to + len].copy_from_slice(&tile.rgba[from..from + len]);
        }
    }

    /// The image at another size, each pixel the mean of the source pixels
    /// it covers (the nearest one where it covers less than one).
    pub fn resized(&self, width: u32, height: u32) -> Self {
        let span = |at: u32, to: u32, from: u32| {
            let low = (u64::from(at) * u64::from(from) / u64::from(to)) as u32;
            let high = (u64::from(at + 1) * u64::from(from)).div_ceil(u64::from(to)) as u32;
            low..high.max(low + 1).min(from)
        };
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for y in 0..height {
            for x in 0..width {
                let (mut sum, mut count) = ([0u32; 4], 0u32);
                for sy in span(y, height, self.height) {
                    for sx in span(x, width, self.width) {
                        let pixel = self.pixel(sx, sy);
                        (0..4).for_each(|c| sum[c] += u32::from(pixel[c]));
                        count += 1;
                    }
                }
                rgba.extend(sum.map(|s| (s / count) as u8));
            }
        }
        Self {
            width,
            height,
            rgba,
        }
    }

    /// The image scaled to `height`, its shape kept.
    pub fn tall(&self, height: u32) -> Self {
        let width = (u64::from(self.width) * u64::from(height) / u64::from(self.height)).max(1);
        self.resized(width as u32, height)
    }

    /// The image scaled to fit `width` by `height`, its shape kept, centred.
    pub fn within(&self, width: u32, height: u32) -> Self {
        let tall = self.tall(height);
        let fitted = match tall.width <= width {
            true => tall,
            false => {
                let high = u64::from(self.height) * u64::from(width) / u64::from(self.width);
                self.resized(width, high.max(1) as u32)
            }
        };
        let mut out = Self::blank(width, height);
        let (x, y) = ((width - fitted.width) / 2, (height - fitted.height) / 2);
        out.place(&fitted, x, y);
        out
    }

    /// The image with the number `n` in its top left corner.
    pub fn numbered(mut self, n: usize) -> Self {
        const DOT: usize = 10;
        let digits = n.to_string().into_bytes();
        for y in 0..7 * DOT {
            for x in 0..(4 * digits.len() + 1) * DOT {
                let (row, column) = ((y / DOT).wrapping_sub(1), (x / DOT).wrapping_sub(1));
                // Three dots a digit and one between.
                let digit = digits
                    .get(column / 4)
                    .map(|d| DIGITS[usize::from(d - b'0')]);
                let lit = row < 5
                    && column % 4 < 3
                    && digit.is_some_and(|d| d[row] >> (2 - column % 4) & 1 == 1);
                let at = (y * self.width as usize + x) * 4;
                let colour = if lit { [255; 4] } else { GROUND };
                self.rgba[at..at + 4].copy_from_slice(&colour);
            }
        }
        self
    }

    /// The mean difference a channel between two images of one size.
    pub fn apart(&self, other: &Self) -> f64 {
        let pairs = self.rgba.iter().zip(&other.rgba);
        let sum: u64 = pairs.map(|(a, b)| u64::from(a.abs_diff(*b))).sum();
        sum as f64 / self.rgba.len() as f64
    }

    pub fn write(&self, path: &Path) -> Result<(), String> {
        let still = Still {
            width: self.width,
            height: self.height,
            rgba: self.rgba.clone(),
            stats: Default::default(),
        };
        telperion_render::write_png(path, &still).map_err(|e| e.to_string())
    }
}

/// The PNG at `path` as eight-bit RGBA, or why it is not one.
pub fn read(path: &Path) -> Result<Image, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| format!("not a PNG: {e}"))?;
    let size = reader.output_buffer_size().ok_or("too large to read")?;
    let mut bytes = vec![0; size];
    let frame = reader
        .next_frame(&mut bytes)
        .map_err(|e| format!("not a PNG: {e}"))?;
    let channels = frame.color_type.samples();
    let rgba = bytes[..frame.buffer_size()]
        .chunks_exact(channels)
        .flat_map(|p| match channels {
            1 => [p[0], p[0], p[0], 255],
            2 => [p[0], p[0], p[0], p[1]],
            3 => [p[0], p[1], p[2], 255],
            _ => [p[0], p[1], p[2], p[3]],
        })
        .collect();
    Ok(Image {
        width: frame.width,
        height: frame.height,
        rgba,
    })
}

/// Rows of labelled tiles, composed top to bottom, each row left to right.
#[derive(Default)]
pub struct Sheet {
    rows: Vec<Vec<(String, Image)>>,
}

impl Sheet {
    /// Adds a row; an empty one adds nothing.
    pub fn row(mut self, tiles: Vec<(String, Image)>) -> Self {
        if !tiles.is_empty() {
            self.rows.push(tiles);
        }
        self
    }

    /// The sheet as one image no longer than `LONG_EDGE` on its long edge,
    /// and each tile's label and rectangle in it.
    pub fn compose(self) -> (Image, Value) {
        let wide =
            |row: &Vec<(String, Image)>| row.iter().map(|(_, t)| t.width + GAP).sum::<u32>() + GAP;
        let high =
            |row: &Vec<(String, Image)>| row.iter().map(|(_, t)| t.height).max().unwrap_or(0);
        let width = self.rows.iter().map(wide).max().unwrap_or(GAP);
        let height = self.rows.iter().map(|r| high(r) + GAP).sum::<u32>() + GAP;
        let mut sheet = Image::blank(width, height);
        let mut tiles = Vec::new();
        let mut y = GAP;
        for row in &self.rows {
            let mut x = GAP;
            for (label, tile) in row {
                sheet.place(tile, x, y);
                tiles.push((label.clone(), [x, y, tile.width, tile.height]));
                x += tile.width + GAP;
            }
            y += high(row) + GAP;
        }
        let long = width.max(height);
        let scale = f64::from(LONG_EDGE.min(long)) / f64::from(long);
        let scaled = |v: u32| (f64::from(v) * scale).round() as u32;
        if long > LONG_EDGE {
            sheet = sheet.resized(scaled(width).max(1), scaled(height).max(1));
        }
        let tiles: Vec<Value> = tiles
            .into_iter()
            .map(|(label, [x, y, w, h])| {
                json!({"label": label, "x": scaled(x), "y": scaled(y), "width": scaled(w), "height": scaled(h)})
            })
            .collect();
        (sheet, json!(tiles))
    }
}
