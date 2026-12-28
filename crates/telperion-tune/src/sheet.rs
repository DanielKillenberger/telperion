//! Pictures as files and as the card's stills; what is made of them is the
//! maker's (`telperion_maker::sheet`).
use std::path::Path;

pub use telperion_maker::sheet::{Image, Sheet, Tile};
use telperion_render::Still;

/// The still as an image.
pub fn image(still: Still) -> Image {
    Image {
        width: still.width,
        height: still.height,
        rgba: still.rgba,
    }
}

pub fn write(image: &Image, path: &Path) -> Result<(), String> {
    let still = Still {
        width: image.width,
        height: image.height,
        rgba: image.rgba.clone(),
        stats: Default::default(),
    };
    telperion_render::write_png(path, &still).map_err(|e| e.to_string())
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
