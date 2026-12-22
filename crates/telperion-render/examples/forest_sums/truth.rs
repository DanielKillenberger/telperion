//! The stand drawn in full by the renderer: every tree at its nearest tier,
//! through a long lens from the same eye, many samples to a 1080p pixel, then
//! averaged down. Cover comes from depth, so no light can enter it. The
//! renderer never draws a twig thinner than about a sample, so the sample has
//! to be small beside a twig, and a view takes many frames.
use super::{march::Sun, views::Shot};
use telperion_core::math::Vec3;
use telperion_render::{Camera, ForestRenderer, ForestTier, Gpu, SceneRow, Target, TierPolicy};

const COLOUR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The side of one frame asked of the card.
const WIDEST: u32 = 4096;
/// A sample is of a tree where it lies this far above the ground.
const ABOVE_M: f64 = 0.05;
const SETTLE_FRAMES: usize = 6;
const SUN_COLOUR: [f64; 3] = [3.0, 3.0, 3.0];

/// A window's pictures at 1080p pixels: cover, and the trees' own radiance
/// over black.
#[derive(Clone, Debug, Default)]
pub struct Picture {
    pub size: (u32, u32),
    pub cover: Vec<f32>,
    pub light: Vec<[f32; 3]>,
}

/// One sun, a dark sky and a dark ground: the light both sides can state.
pub fn row() -> SceneRow {
    SceneRow {
        sun_azimuth: 75.0,
        sun_elevation: 40.0,
        sun_red: SUN_COLOUR[0],
        sun_green: SUN_COLOUR[1],
        sun_blue: SUN_COLOUR[2],
        sky_zenith_red: 0.0,
        sky_zenith_green: 0.0,
        sky_zenith_blue: 0.0,
        sky_horizon_red: 0.0,
        sky_horizon_green: 0.0,
        sky_horizon_blue: 0.0,
        sky_glow: 0.0,
        ground_red: 0.0,
        ground_green: 0.0,
        ground_blue: 0.0,
        ground_dry_red: 0.0,
        ground_dry_green: 0.0,
        ground_dry_blue: 0.0,
        ground_variation: 0.0,
        haze_distance: 0.0,
        ..SceneRow::default()
    }
}

pub fn sun() -> Sun {
    let row = row();
    let (rise, run) = row.sun_elevation.to_radians().sin_cos();
    let (across, along) = row.sun_azimuth.to_radians().sin_cos();
    Sun {
        to: Vec3::new(run * across, rise, run * along),
        colour: SUN_COLOUR,
    }
}

pub fn renderer(trees: usize) -> Result<ForestRenderer, String> {
    let gpu = pollster::block_on(Gpu::request(None)).map_err(|e| e.to_string())?;
    let mut forest = ForestRenderer::with_samples(gpu, COLOUR, 1);
    forest.set_scene(row());
    forest.set_tier_policy(TierPolicy {
        forced: Some(ForestTier::Hero),
        max_heroes: trees,
        ..TierPolicy::default()
    });
    Ok(forest)
}

struct Raw {
    colour: Vec<[f32; 3]>,
    depth: Vec<f32>,
}

fn texture(gpu: &Gpu, format: wgpu::TextureFormat, size: (u32, u32)) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("forest sums truth"),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// Copies a texture of `bytes` a pixel back to the host, rows packed.
fn read(
    gpu: &Gpu,
    texture: &wgpu::Texture,
    size: (u32, u32),
    bytes: u32,
) -> Result<Vec<u8>, String> {
    let tight = size.0 * bytes;
    let padded = tight.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("forest sums readback"),
        size: u64::from(padded) * u64::from(size.1),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(size.1),
            },
        },
        wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| ());
    gpu.device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|e| e.to_string())?;
    let view = buffer
        .slice(..)
        .get_mapped_range()
        .map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity((tight * size.1) as usize);
    for y in 0..size.1 as usize {
        let start = y * padded as usize;
        out.extend_from_slice(&view[start..start + tight as usize]);
    }
    Ok(out)
}

fn draw(forest: &mut ForestRenderer, camera: &Camera, size: (u32, u32)) -> Result<Raw, String> {
    let gpu = forest.gpu().clone();
    let (colour, depth) = (texture(&gpu, COLOUR, size), texture(&gpu, DEPTH, size));
    let view = |t: &wgpu::Texture| t.create_view(&Default::default());
    let (colour_view, depth_view) = (view(&colour), view(&depth));
    // A frame whose buffers were too small grows them for the next one.
    for _ in 0..SETTLE_FRAMES {
        let target = Target {
            colour: &colour_view,
            depth: &depth_view,
            resolve: None,
        };
        forest.draw(camera, size, target);
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
    }
    if let Some(error) = forest.frame_error() {
        return Err(error);
    }
    let half = |b: &[u8]| half_to_f32(u16::from_le_bytes([b[0], b[1]]));
    let colour = read(&gpu, &colour, size, 8)?
        .chunks_exact(8)
        .map(|p| [half(&p[0..2]), half(&p[2..4]), half(&p[4..6])])
        .collect();
    let depth = read(&gpu, &depth, size, 4)?
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect();
    Ok(Raw { colour, depth })
}

/// The stand from one shot, with samples of about `sample_m` at the stand.
pub fn picture(forest: &mut ForestRenderer, shot: &Shot, sample_m: f64) -> Result<Picture, String> {
    let (w, h) = shot.size();
    let k = (shot.pixel_m() / sample_m).round().max(1.0) as u32;
    let side = (WIDEST / k).clamp(1, w.max(h));
    let n = (w * h) as usize;
    let mut count = vec![0u32; n];
    let mut out = Picture {
        size: (w, h),
        cover: vec![0.0; n],
        light: vec![[0.0; 3]; n],
    };
    let curve = Untone::new();
    for (tile_x, tile_y) in
        (0..h.div_ceil(side)).flat_map(|y| (0..w.div_ceil(side)).map(move |x| (x * side, y * side)))
    {
        let camera = shot.camera(tile_x, tile_y, side);
        let across = side * k;
        let raw = draw(forest, &camera, (across, across))?;
        let ahead = (camera.target - camera.position).normalized();
        let right = ahead.cross(Vec3::Y).normalized();
        let up = right.cross(ahead);
        let wide = (camera.field_of_view * 0.5).to_radians().tan();
        let step = |i: u32| (f64::from(i) + 0.5) / f64::from(across) * 2.0 - 1.0;
        for (i, &z) in raw.depth.iter().enumerate() {
            let (x, y) = (i as u32 % across, i as u32 / across);
            let d = ahead + right * (step(x) * wide) - up * (step(y) * wide);
            let (px, py) = shot.place(d);
            let (px, py) = (px.floor() as i64, py.floor() as i64);
            let inside = |v: i64, from: u32, to: u32| {
                v >= i64::from(from) && v < i64::from((from + side).min(to))
            };
            if !inside(px, tile_x, w) || !inside(py, tile_y, h) {
                continue;
            }
            let o = px as usize + py as usize * w as usize;
            count[o] += 1;
            let far = camera.far;
            let away = camera.near * far / (far - f64::from(z) * (far - camera.near));
            if z < 1.0 && camera.position.y + d.y * away > ABOVE_M {
                out.cover[o] += 1.0;
                let light = curve.radiance(raw.colour[i]);
                (0..3).for_each(|c| out.light[o][c] += light[c]);
            }
        }
    }
    for ((cover, light), n) in out.cover.iter_mut().zip(&mut out.light).zip(count) {
        let share = 1.0 / n.max(1) as f32;
        *cover *= share;
        light.iter_mut().for_each(|v| *v *= share);
    }
    Ok(out)
}

fn half_to_f32(h: u16) -> f32 {
    let sign = if h >> 15 == 1 { -1.0 } else { 1.0 };
    let (e, m) = (i32::from(h >> 10 & 31), f32::from(h & 1023));
    match e {
        0 => sign * m * 2f32.powi(-24),
        31 => f32::INFINITY * sign,
        _ => sign * (1.0 + m / 1024.0) * 2f32.powi(e - 15),
    }
}

/// The renderer's exposure (`hdr.rs`, private).
const EXPOSURE: f32 = 0.86;
const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// The AgX tone curve of `hdr_post.wgsl` run backwards, so that light is
/// compared before the display's curve. The glow is left in: nothing here
/// passes its threshold.
struct Untone {
    /// Linear light before the curve, by the level the display was given.
    levels: Vec<f32>,
}

const INSET: [[f32; 3]; 3] = [
    [0.842_479_06, 0.042_328_242, 0.042_375_655],
    [0.078_433_6, 0.878_468_64, 0.078_433_6],
    [0.079_223_745, 0.079_166_13, 0.879_142_97],
];
const OUTSET: [[f32; 3]; 3] = [
    [1.196_879, -0.052_896_85, -0.052_971_635],
    [-0.098_020_88, 1.151_903_1, -0.098_043_45],
    [-0.098_961_18, -0.098_961_18, 1.151_073_7],
];

impl Untone {
    const STEPS: usize = 4096;

    fn new() -> Self {
        let level = |i: usize| {
            let shaped = i as f32 / Self::STEPS as f32;
            let stops = uncurved(shaped.powf(1.0 / 1.08)) * (4.026_069 + 12.473_93);
            (stops - 12.473_93).exp2()
        };
        Self {
            levels: (0..=Self::STEPS).map(level).collect(),
        }
    }

    fn radiance(&self, display: [f32; 3]) -> [f32; 3] {
        if display.iter().all(|&v| v <= 0.0) {
            return [0.0; 3];
        }
        let look = solve(&OUTSET, display.map(|v| v.max(0.0).powf(1.0 / 2.2)));
        let grey: f32 = (0..3).map(|c| look[c] * LUMA[c]).sum();
        let inset = look.map(|v| {
            let shaped = (grey + (v - grey) / 1.03).clamp(0.0, 1.0) * Self::STEPS as f32;
            let i = (shaped as usize).min(Self::STEPS - 1);
            let t = shaped - i as f32;
            self.levels[i] * (1.0 - t) + self.levels[i + 1] * t
        });
        solve(&INSET, inset).map(|v| (v / EXPOSURE).max(0.0))
    }
}

fn uncurved(y: f32) -> f32 {
    let curve = |x: f32| {
        let (x2, x4) = (x * x, x * x * x * x);
        15.5 * x4 * x2 - 40.14 * x4 * x + 31.96 * x4 - 6.868 * x2 * x + 0.4298 * x2 + 0.1191 * x
            - 0.00232
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if curve(mid) < y {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// `m x = b` for a matrix held by columns.
fn solve(m: &[[f32; 3]; 3], b: [f32; 3]) -> [f32; 3] {
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let det = dot(m[0], cross(m[1], m[2]));
    [
        dot(b, cross(m[1], m[2])) / det,
        dot(m[0], cross(b, m[2])) / det,
        dot(m[0], cross(m[1], b)) / det,
    ]
}
