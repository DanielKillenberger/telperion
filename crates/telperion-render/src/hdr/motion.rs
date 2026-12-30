//! Resolve the canvas's four graded samples over a wider footprint while
//! walking or in wind. Keep timing and pose, never an earlier colour.
use super::open;
use crate::{buffer::Owned, later::Later};
#[cfg(any(test, target_arch = "wasm32"))]
use crate::{device::Gpu, Camera};

#[derive(Default)]
struct Ramp {
    #[cfg(any(test, target_arch = "wasm32"))]
    last: Option<([f32; 16], f32, f64)>,
    #[cfg(any(test, target_arch = "wasm32"))]
    camera_change: Option<f64>,
    #[cfg(any(test, target_arch = "wasm32"))]
    wind_change: Option<f64>,
    from: f64,
    target: f64,
    phase: f64,
}

impl Ramp {
    fn weight(&self) -> f64 {
        let t = self.phase * self.phase * (3. - 2. * self.phase);
        self.from * (1. - t) + self.target * t
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    fn advance(&mut self, camera: Camera, wind: (f32, bool), ms: f64) -> Option<f32> {
        // A longer look-at vector alone doesn't change the projected picture.
        // Use the same aspect each time so resizing alone isn't a turn.
        let view = camera.view_projection(1.);
        let (time, active) = wind;
        let (previous, clock, then) = self.last.replace((view, time, ms))?;
        if previous != view {
            self.camera_change = Some(ms);
        }
        // A pulse armed on a paused clock has not yet moved a leaf.
        if !active {
            self.wind_change = None;
        } else if time != clock {
            self.wind_change = Some(ms);
        }
        // Bridge the gap between 30 Hz updates on faster displays.
        let recent = |change: Option<f64>| change.is_some_and(|t| ms - t < 34.);
        let target = if recent(self.camera_change) {
            1.
        } else if recent(self.wind_change) {
            // The shader multiplies this by 1/4 on each side of the centre.
            0.184 * 4.
        } else {
            0.
        };
        let old = self.weight();
        if self.target != target {
            self.from = old;
            self.target = target;
            self.phase = 0.;
        }
        // A long pause in a background tab must not jump the whole ramp.
        self.phase = (self.phase + (ms - then).clamp(0., 50.) * 0.003).min(1.);
        let weight = self.weight();
        (weight != old).then_some(weight as f32)
    }
}

pub(super) struct Moving {
    ramp: Ramp,
    shifted: bool,
    pub(super) weight: Owned,
    group: wgpu::BindGroup,
    pipeline: Later<wgpu::RenderPipeline>,
}

#[cfg(any(test, target_arch = "wasm32"))]
impl super::Hdr {
    pub(crate) fn bind_canvas_samples(&mut self, gpu: &Gpu, view: &wgpu::TextureView) {
        // Larger backing pictures already use the Mitchell reconstruction.
        if self.output.samples != 4 || self.backing.is_some() {
            self.moving = None;
            return;
        }
        let (layout, pipeline) = &*self.edge_filter;
        let (ramp, weight) = match self.moving.take() {
            Some(m) => (m.ramp, m.weight),
            None => (
                Ramp::default(),
                Owned::create(
                    gpu,
                    &wgpu::BufferDescriptor {
                        label: Some("edge weight"),
                        size: 4,
                        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    },
                ),
            ),
        };
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("moving forest"),
            layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 4,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 7,
                    resource: weight.as_entire_binding(),
                },
            ],
        });
        self.moving = Some(Moving {
            ramp,
            shifted: false,
            weight,
            group,
            pipeline: pipeline.clone(),
        });
    }

    pub(crate) fn track_view(
        &mut self,
        gpu: &Gpu,
        camera: Camera,
        wind: (f32, bool),
        ms: f64,
        shifted: bool,
    ) {
        if let Some(m) = &mut self.moving {
            // Offset draws take their own samples and do not tick the live clock.
            m.shifted = shifted;
            if shifted {
                return;
            }
            if let Some(amount) = m.ramp.advance(camera, wind, ms) {
                gpu.queue.write_buffer(&m.weight, 0, &amount.to_le_bytes());
            }
        }
    }
}

impl Moving {
    pub(super) fn active(&self) -> bool {
        !self.shifted && self.ramp.weight() > 0.
    }

    pub(super) fn finish(&self, encoder: &mut wgpu::CommandEncoder, canvas: &wgpu::TextureView) {
        let mut pass = open(
            encoder,
            "moving forest",
            canvas,
            None,
            wgpu::LoadOp::Clear(wgpu::Color::BLACK),
            None,
            wgpu::StoreOp::Store,
            None,
        );
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_resolve_tracks_the_view_across_intermittent_updates() {
        let mut camera = crate::landscape::landscape_camera_at(0.);
        let mut ramp = Ramp::default();
        for i in 0..24 {
            camera.target = camera.position;
            camera.target.z -= if i % 2 == 0 { 10. } else { 20. };
            assert_eq!(ramp.advance(camera, (0., false), f64::from(i) * 16.), None);
        }
        for i in 24..76 {
            camera.position.x = f64::from(i / 4);
            ramp.advance(camera, (0., false), 400. + f64::from(i - 24) * 1000. / 120.);
        }
        assert_eq!(ramp.weight(), 1.);
    }

    #[test]
    fn motion_resolve_eases_both_ways_and_survives_a_pause() {
        let pose = |x: f64| {
            let mut camera = crate::landscape::landscape_camera_at(0.);
            camera.position.x += x;
            camera
        };
        for hz in [30, 60, 120] {
            let mut ramp = Ramp::default();
            let time = |n| f64::from(n) * 1000. / f64::from(hz);
            assert_eq!(ramp.advance(pose(0.), (0., false), 0.), None);
            let steps = hz / 3;
            for i in 1..=steps {
                let value = ramp
                    .advance(pose(f64::from(i)), (0., false), time(i))
                    .unwrap();
                if i == steps / 2 {
                    assert!((value - 0.5).abs() < 1e-5);
                }
            }
            assert!((ramp.weight() - 1.).abs() < 1e-6);
            let last = pose(f64::from(steps));
            let held = hz / 30;
            for i in 1..=held {
                ramp.advance(last, (0., false), time(steps + i));
                assert!((ramp.weight() - 1.).abs() < 1e-6);
            }
            for i in 1..=steps + 1 {
                ramp.advance(last, (0., false), time(steps + held + i));
            }
            assert_eq!(ramp.weight(), 0.);
            assert!(ramp.advance(pose(0.), (0., false), 60_000.).unwrap() < 0.07);
        }
    }

    #[test]
    fn motion_resolve_wind_and_camera_share_one_fade() {
        let mut ramp = Ramp::default();
        let mut camera = crate::landscape::landscape_camera_at(0.);
        for i in 0..=12 {
            ramp.advance(camera, (i as f32, true), 40. * f64::from(i));
        }
        assert_eq!(ramp.weight(), 0.184 * 4.);
        for i in 13..=24 {
            camera.position.x += 0.01;
            ramp.advance(camera, (i as f32, true), 40. * f64::from(i));
        }
        assert_eq!(ramp.weight(), 1.);
        for i in 25..=36 {
            ramp.advance(camera, (i as f32, true), 40. * f64::from(i));
            assert!(ramp.weight() >= 0.184 * 4.);
        }
        assert_eq!(ramp.weight(), 0.184 * 4.);
        // Pause the wind clock without changing its strength.
        for i in 37..=48 {
            ramp.advance(camera, (36., true), 40. * f64::from(i));
        }
        assert_eq!(ramp.weight(), 0.);
        ramp.advance(camera, (37., true), 1940.);
        let partial = ramp.weight();
        ramp.advance(camera, (37., false), 1960.);
        assert!(ramp.weight() > 0. && ramp.weight() < partial);
    }

    #[test]
    fn motion_resolve_arming_a_gust_on_a_paused_clock_keeps_exact_edges() {
        let mut ramp = Ramp::default();
        let camera = crate::landscape::landscape_camera_at(0.);
        ramp.advance(camera, (4., false), 0.);
        assert_eq!(ramp.advance(camera, (4., true), 16.), None);
        assert_eq!(ramp.weight(), 0.);
        assert!(ramp.advance(camera, (4.016, true), 32.).unwrap() > 0.);
    }
}
