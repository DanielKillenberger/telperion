//! The native offscreen target: one frame into a texture, read back with the
//! row padding the copy demands, out as a PNG. No window, no surface.
use std::path::Path;

use crate::{
    device::{Gpu, RenderError, Result},
    offscreen::{copied, tight, Frame, CHANNELS, STILL_FORMAT},
    Camera, CurveReport, FrameStats, Renderer,
};

/// One rendered frame on the host, tightly packed, top row first.
#[derive(Debug)]
pub struct Still {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub stats: FrameStats,
}

impl Still {
    /// Whether anything at all was drawn over the cleared background. A still
    /// that is entirely one colour is a failed render, not a picture.
    pub fn has_subject(&self) -> bool {
        let (pixels, _) = self.rgba.as_chunks::<CHANNELS>();
        let Some(background) = pixels.first() else {
            return false;
        };
        pixels.iter().any(|pixel| pixel != background)
    }
}

/// The most times a still is drawn: once, once more with the room its wood
/// asked for, and twice where that reading had to wait for an older one.
const MOST_DRAWS: u32 = 4;

/// Bring back a settled still: it is drawn again for as long as its wood is
/// coarser than asked, or lacks some, only because the pictures before it
/// asked for less. Reuse the same target and keep the final draw's stats.
pub fn render(renderer: &mut Renderer, camera: &Camera, width: u32, height: u32) -> Result<Still> {
    let frame = Frame::new(renderer, "still", (width, height));
    renderer.wood.whole_faces(true);
    let stats = settled(|| {
        let mut stats = renderer.draw(camera, (width, height), frame.target());
        let (triangles, short) = wood(renderer, "the frame")?;
        stats.triangles += triangles;
        Ok((stats, short))
    });
    renderer.wood.whole_faces(false);
    readback(renderer.gpu(), &frame, width, height, stats?)
}

/// What `draw` drew once no wood was short of room.
fn settled<T>(mut draw: impl FnMut() -> Result<(T, Option<CurveReport>)>) -> Result<T> {
    let mut draws = 1;
    loop {
        match draw()? {
            (drawn, None) => return Ok(drawn),
            (_, Some(wood)) if draws == MOST_DRAWS => {
                return Err(RenderError::Unsettled {
                    draws,
                    demand: wood.demand,
                    budget: wood.budget,
                })
            }
            _ => draws += 1,
        }
    }
}

/// The wood's triangles in the frame just drawn, the device's own count: a
/// still reads them back, where a frame never waits for them (fn-208). And
/// the wood that was short of room.
fn wood(renderer: &mut Renderer, frame: &str) -> Result<(u32, Option<CurveReport>)> {
    // A frame's device error is the still's: it is reported, never drawn,
    // and a lost device is named as the cause of what it failed (fn-235).
    if let Some(detail) = renderer.frame_error() {
        let requirement = frame.into();
        return Err(renderer.gpu().lost().unwrap_or(RenderError::DeviceRefused {
            requirement,
            detail,
        }));
    }
    if renderer.view() == crate::View::Leaf {
        return Ok((0, None));
    }
    let drawn = [renderer.curve_report(), renderer.curve_sun_report()];
    let triangles = drawn[0].map_or(0, |wood| wood.tube_triangles + wood.ribbon_triangles);
    Ok((triangles, renderer.wood.short(drawn)))
}

/// Copies `frame`'s resolved picture back to the host as a tightly packed `Still`.
pub(crate) fn readback(
    gpu: &Gpu,
    frame: &Frame,
    width: u32,
    height: u32,
    stats: FrameStats,
) -> Result<Still> {
    let readback = copied(gpu, frame, (width, height));
    let (sender, receiver) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|error| {
            gpu.lost().unwrap_or(RenderError::DeviceLost {
                reason: error.to_string(),
            })
        })?;
    if let Some(lost) = gpu.lost() {
        return Err(lost);
    }
    receiver
        .recv()
        .map_err(|_| RenderError::DeviceLost {
            reason: "the readback never completed".into(),
        })?
        .map_err(|error| RenderError::DeviceLost {
            reason: error.to_string(),
        })?;

    let rgba = tight(&readback, (width, height))?;
    Ok(Still {
        width,
        height,
        rgba,
        stats,
    })
}

/// Writes the still where it was asked for, naming the path when it cannot.
pub fn write_png(path: &Path, still: &Still) -> Result<()> {
    let fail = |error: std::io::Error| RenderError::Output {
        path: path.display().to_string(),
        message: error.to_string(),
    };
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(fail)?;
    }
    let file = std::fs::File::create(path).map_err(fail)?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), still.width, still.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|error| RenderError::Output {
            path: path.display().to_string(),
            message: error.to_string(),
        })?;
    writer
        .write_image_data(&still.rgba)
        .map_err(|error| RenderError::Output {
            path: path.display().to_string(),
            message: error.to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn still(rgba: Vec<u8>) -> Still {
        Still {
            width: 2,
            height: 1,
            rgba,
            stats: FrameStats::default(),
        }
    }

    #[test]
    fn a_still_is_drawn_until_its_wood_has_room_and_no_longer_than_that() {
        let short = CurveReport::default();
        let drawn_until = |last: u32| {
            let mut draws = 0;
            let still = settled(|| {
                draws += 1;
                Ok((draws, (draws < last).then_some(short)))
            });
            (still.map_err(|error| error.to_string()), draws)
        };
        assert_eq!(drawn_until(1), (Ok(1), 1));
        assert_eq!(drawn_until(MOST_DRAWS), (Ok(MOST_DRAWS), MOST_DRAWS));
        let (never, draws) = drawn_until(u32::MAX);
        assert_eq!(draws, MOST_DRAWS);
        assert!(never.unwrap_err().contains("did not settle in 4 draws"));
    }

    #[test]
    fn a_still_of_one_colour_has_no_subject() {
        assert!(!still(vec![9, 8, 7, 255, 9, 8, 7, 255]).has_subject());
        assert!(still(vec![9, 8, 7, 255, 1, 2, 3, 255]).has_subject());
        assert!(!still(Vec::new()).has_subject());
    }

    #[test]
    fn an_unwritable_path_names_itself() {
        let error = write_png(Path::new("/proc/1/telperion.png"), &still(vec![0; 8]))
            .expect_err("a write into /proc should not have succeeded");
        assert!(error.to_string().contains("telperion.png"), "{error}");
    }
}

/// Two trees on one ground, in one still: the second stands `offset` metres
/// (x, z) from the first, and both are drawn through the one paired draw the
/// browser's canvas uses. Both renderers must use [`STILL_FORMAT`], which is
/// what the readback hands a PNG.
pub fn render_pair(
    first: &mut Renderer,
    second: &mut Renderer,
    offset: [f64; 2],
    camera: &Camera,
    size: (u32, u32),
) -> Result<Still> {
    use telperion_core::math::Vec3;
    if first.colour_format() != STILL_FORMAT || second.colour_format() != STILL_FORMAT {
        return Err(RenderError::Scene(
            "a paired still is read back as RGBA8 sRGB, which both renderers must draw in".into(),
        ));
    }
    let delta = Vec3::new(offset[0], 0.0, offset[1]);
    let frame = Frame::new(first, "pair", size);
    first.wood.whole_faces(true);
    second.wood.whole_faces(true);
    let stats = settled(|| {
        let mut stats =
            crate::pair::draw(first, second, delta, camera, size, frame.target(), false)?;
        let mut short = None;
        for tree in [&mut *first, &mut *second] {
            let (triangles, wood) = wood(tree, "paired frame")?;
            stats.triangles += triangles;
            short = short.or(wood);
        }
        Ok((stats, short))
    });
    first.wood.whole_faces(false);
    second.wood.whole_faces(false);
    readback(first.gpu(), &frame, size.0, size.1, stats?)
}
