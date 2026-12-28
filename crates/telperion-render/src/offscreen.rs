//! A frame drawn off every window and canvas, and its way back to the host,
//! natively and in a page alike.
use crate::{
    device::{Gpu, RenderError, Result},
    pass::{attachment, Surface, Target},
    scene::DEPTH_FORMAT,
    ForestRenderer, Renderer,
};

/// The colour format the still is rendered and read back in. Reading an sRGB
/// target back gives exactly the bytes a PNG wants.
pub const STILL_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
pub(crate) const CHANNELS: usize = 4;

/// An offscreen frame of this size: the colour and depth the passes write at
/// the renderer's own sample count, and, where that is more than one sample,
/// the single-sample picture they resolve into. The timing session draws into
/// the same textures the still is taken from, so what is measured is the frame
/// that was judged.
pub struct Frame {
    /// The texture a reader copies out of: the resolve where the frame is
    /// multisampled, and the colour attachment itself where it is not.
    picture: wgpu::Texture,
    colour: wgpu::TextureView,
    depth: wgpu::TextureView,
    resolve: Option<wgpu::TextureView>,
}

impl Frame {
    /// The textures for one frame of this renderer, at this size.
    pub fn new(renderer: &Renderer, label: &str, size: (u32, u32)) -> Self {
        Self::from_surface(
            renderer.gpu(),
            Surface {
                format: renderer.colour_format(),
                samples: renderer.samples(),
            },
            label,
            size,
        )
    }

    /// The textures for one frame of a `ForestRenderer`, at this size.
    pub fn for_forest(forest: &ForestRenderer, label: &str, size: (u32, u32)) -> Self {
        Self::from_surface(forest.gpu(), forest.surface(), label, size)
    }

    pub(crate) fn from_surface(gpu: &Gpu, surface: Surface, label: &str, size: (u32, u32)) -> Self {
        let (format, samples) = (surface.format, surface.samples);
        let colour = attachment(gpu, label, format, size, samples);
        let depth = attachment(gpu, &format!("{label} depth"), DEPTH_FORMAT, size, samples);
        let resolved =
            (samples > 1).then(|| attachment(gpu, &format!("{label} resolve"), format, size, 1));
        let view = |texture: &wgpu::Texture| texture.create_view(&Default::default());
        Self {
            colour: view(&colour),
            depth: view(&depth),
            resolve: resolved.as_ref().map(view),
            picture: resolved.unwrap_or(colour),
        }
    }

    /// Where a frame is drawn, as the renderer takes it.
    pub fn target(&self) -> Target<'_> {
        Target {
            colour: &self.colour,
            depth: &self.depth,
            resolve: self.resolve.as_ref(),
        }
    }

    /// The single-sample picture a reader copies out of, for a caller that
    /// streams many frames through one staging buffer of its own.
    pub fn picture(&self) -> &wgpu::Texture {
        &self.picture
    }
}

/// `frame`'s resolved picture on its way to the host, in rows padded to the
/// copy alignment.
pub(crate) fn copied(
    gpu: &Gpu,
    frame: &Frame,
    (width, height): (u32, u32),
) -> crate::buffer::Owned {
    let padded = padded(width);
    let readback = crate::buffer::Owned::create(
        gpu,
        &wgpu::BufferDescriptor {
            label: Some("still readback"),
            size: u64::from(padded) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        },
    );
    let mut encoder = gpu.encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("readback"),
    });
    encoder.copy_texture_to_buffer(
        frame.picture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    gpu.submit([encoder.finish()]);
    readback
}

/// The bytes of a row of `width` pixels as the copy wants them.
fn padded(width: u32) -> u32 {
    let tight = width * CHANNELS as u32;
    tight.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
}

/// What a mapped `readback` holds, without its rows' padding.
pub(crate) fn tight(readback: &wgpu::Buffer, (width, height): (u32, u32)) -> Result<Vec<u8>> {
    let view = readback
        .slice(..)
        .get_mapped_range()
        .map_err(|error| RenderError::DeviceLost {
            reason: error.to_string(),
        })?;
    let (tight, padded) = (width as usize * CHANNELS, padded(width) as usize);
    let mut rgba = Vec::with_capacity(tight * height as usize);
    for row in 0..height as usize {
        rgba.extend_from_slice(&view[row * padded..][..tight]);
    }
    drop(view);
    readback.unmap();
    Ok(rgba)
}

/// `frame`'s picture in the page, which waits for the device rather than
/// polling it.
#[cfg(target_arch = "wasm32")]
pub(crate) async fn pixels(gpu: &Gpu, frame: &Frame, size: (u32, u32)) -> Result<Vec<u8>> {
    let readback = copied(gpu, frame, size);
    let (sender, receiver) = futures_channel::oneshot::channel();
    let sent = move |mapped| drop(sender.send(mapped));
    readback.slice(..).map_async(wgpu::MapMode::Read, sent);
    let mapped = receiver.await;
    if let Some(lost) = gpu.lost() {
        return Err(lost);
    }
    let failed = |reason: String| RenderError::DeviceLost { reason };
    mapped
        .map_err(|_| failed("the readback never completed".into()))?
        .map_err(|error| failed(error.to_string()))?;
    tight(&readback, size)
}
