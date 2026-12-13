//! A flower crown is one diffuse source. Paired views express both sources
//! in the current tree's coordinates, just like the eye and the ground.
use crate::{FrameStats, Renderer};
use bytemuck::{Pod, Zeroable};
use telperion_core::{math::Vec3, supernatural::BloomLight, surface::Bounds};

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, Pod, Zeroable)]
pub(crate) struct Emitter {
    sphere: [f32; 4],
    colour: [f32; 4],
    haze: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Default, Clone, Copy, Pod, Zeroable)]
pub(crate) struct Lighting {
    pub sources: [Emitter; 2],
    pub emission: [f32; 4],
    pub dew: [f32; 4],
}

#[derive(Default)]
pub(crate) struct Bloom {
    pub rows: BloomLight,
    pub seconds: f64,
    pub bounds: Option<Bounds>,
    pub count: u32,
}

/// How full a crown's light is at this presentation time, from one down to
/// what its cycle's depth leaves: a raised cosine of the authored period,
/// offset by the family's phase, the same at any whole number of periods.
fn cycle(p: BloomLight, seconds: f64) -> f64 {
    if p.period == 0.0 || p.depth == 0.0 {
        return 1.0;
    }
    let turn = seconds.rem_euclid(p.period) / p.period + p.phase;
    let raised = 0.5 + 0.5 * (std::f64::consts::TAU * turn).cos();
    1.0 - p.depth * p.period.min(1.0) * (1.0 - raised.powf(1.0 + p.shape))
}

impl Bloom {
    fn active(&self) -> bool {
        let p = self.rows;
        self.count > 0 && p.strength > 0.0 && p.red + p.green + p.blue > 0.0
    }

    pub fn frame(&self, offset: Vec3) -> Lighting {
        let mut out = Lighting::default();
        let Some(b) = self.bounds.filter(|_| self.active()) else {
            return out;
        };
        let p = self.rows;
        let gain = cycle(p, self.seconds);
        let centre = (b.min + b.max) * 0.5 + offset;
        let radius = ((b.max - b.min).length() / (2.0 * 3.0f64.sqrt())).max(0.01);
        let [r, g, b] = [p.red, p.green, p.blue].map(|v| (v * p.strength * gain) as f32);
        out.sources[0] = Emitter {
            sphere: [centre.x, centre.y, centre.z, radius].map(|v| v as f32),
            colour: [r, g, b, p.reach as f32],
            haze: [p.haze as f32, p.lustre as f32, p.throat as f32, 0.0],
        };
        out.emission = [r, g, b, self.count as f32];
        if p.fall_speed > 0.0 && p.drop_size > 0.0 {
            out.dew = [
                self.seconds,
                p.fall_speed,
                p.drop_size,
                self.count as f64 * p.drops * gain * p.fall_speed.min(1.0),
            ]
            .map(|v| v as f32);
        }
        out
    }
}

impl Renderer {
    /// Seconds of presentation time. Independent of the age and season
    /// chosen at build time, and safe to seek in either direction.
    pub fn set_time(&mut self, seconds: f64) {
        self.bloom.seconds = seconds;
    }

    /// Whether the picture changes with presentation time alone: a light
    /// that cycles or dew that falls, on a tree drawn whole.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn light_moves(&self) -> bool {
        let p = self.bloom.rows;
        self.view == crate::View::Whole
            && self.bloom.active()
            && ((p.depth > 0.0 && p.period > 0.0)
                || (p.drops > 0.0 && p.fall_speed > 0.0 && p.drop_size > 0.0))
    }

    pub(crate) fn dew(&self, pass: &mut wgpu::RenderPass<'_>) -> FrameStats {
        let drops = self.scene.lighting.dew[3].ceil() as u32;
        if drops == 0 {
            return FrameStats::default();
        }
        self.scene.bind_organ(pass);
        self.shadow.bind(pass);
        self.organ.draw_dew(pass, self.wind_gpu.group(), drops)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_lights_cross_twice_and_repeat() {
        let a = BloomLight {
            period: 16.0,
            depth: 1.0,
            shape: 0.5,
            ..BloomLight::NONE
        };
        let b = BloomLight { phase: 0.5, ..a };
        assert!(cycle(a, 0.0) > 0.99 && cycle(b, 0.0) < 0.05);
        assert!(cycle(b, a.period / 2.0) > 0.99 && cycle(a, a.period / 2.0) < 0.05);
        for t in [0.25, 0.75] {
            assert!((cycle(a, a.period * t) - cycle(b, a.period * t)).abs() < 1e-10);
        }
        assert_eq!(cycle(a, 0.0), cycle(a, a.period));
        assert_eq!(cycle(BloomLight { depth: 0.0, ..a }, a.period / 2.0), 1.0);
    }

    #[test]
    fn dew_falls_on_unwrapped_time_while_the_light_repeats() {
        let rows = BloomLight {
            red: 0.8,
            green: 0.9,
            blue: 1.0,
            strength: 6.0,
            period: 28.0,
            depth: 0.9,
            drops: 0.5,
            fall_speed: 1.5,
            drop_size: 0.03,
            ..Default::default()
        };
        let bounds = Bounds {
            min: Vec3::new(-10.0, 0.0, -10.0),
            max: Vec3::new(10.0, 30.0, 10.0),
        };
        let mut bloom = Bloom {
            rows,
            seconds: 3.0,
            bounds: Some(bounds),
            count: 400,
        };
        let early = bloom.frame(Vec3::ZERO);
        bloom.seconds += rows.period;
        let late = bloom.frame(Vec3::ZERO);
        // One period on, the crown is as bright and its drops as many, but
        // each drop is where a period of falling put it: a loop of the light
        // never sends the dew back to where it started.
        assert_eq!(late.sources[0].colour, early.sources[0].colour);
        assert_eq!(late.dew[3], early.dew[3]);
        assert!(early.dew[3] > 0.0);
        assert_eq!(early.dew[0], 3.0);
        assert_eq!(late.dew[0], (3.0 + rows.period) as f32);
    }
}
