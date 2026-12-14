//! The forest's optional cinema grade (fn-393): a stronger glow, a gentle
//! filmic curve, a little warmth and a faint vignette, laid over the frame
//! by the one post pass every frame leaves through (`hdr.rs`). Off by
//! default; while off the frame takes the plain tone curve and nothing else.
use crate::{forest::ForestRenderer, hdr::Grade};

impl ForestRenderer {
    /// Turns the cinema grade on or off; off by default.
    pub fn set_cinema_grade(&mut self, enabled: bool) {
        self.cinema_grade = enabled;
    }

    /// Whether frames are drawn through the cinema grade.
    pub fn cinema_grade(&self) -> bool {
        self.cinema_grade
    }

    /// How the next frame is finished on its way out.
    pub(super) fn grade(&self) -> Grade {
        Grade {
            exact: false,
            cinema: self.cinema_grade,
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn graded_landscape_clears_terrain_and_mirror_together() {
    use crate::landscape::{landscape_camera_at, landscape_scene_row, landscape_terrain};
    let Ok(gpu) = pollster::block_on(crate::Gpu::request(None)) else {
        return;
    };
    let mut forest = ForestRenderer::new(gpu, crate::STILL_FORMAT);
    forest.set_scene(landscape_scene_row());
    forest.set_cinema_grade(true);
    let camera = landscape_camera_at(17.5);
    let flat = forest.render(&camera, 160, 90).unwrap();
    forest.set_terrain(Some(&landscape_terrain(&[]))).unwrap();
    let valley = forest.render(&camera, 160, 90).unwrap();
    assert!(forest.reflection.as_ref().unwrap().active());
    assert_ne!(flat.rgba, valley.rgba);
    forest.set_terrain(None).unwrap();
    assert!(!forest.reflection.as_ref().unwrap().active());
    assert_eq!(forest.gpu_bytes().terrain, 0);
    let restored = forest.render(&camera, 160, 90).unwrap();
    assert_eq!(flat.rgba, restored.rgba);
}
