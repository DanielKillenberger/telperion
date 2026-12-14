//! Presentation of a grown forest. The sun, air and wind use ordinary scene
//! rows. Leaf loss changes projected area without rebuilding tree geometry.
use super::landscape_mood_row;

use crate::{
    device::{RenderError, Result},
    ForestRenderer, SceneRow,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForestMood {
    pub scene: SceneRow,
    /// Green at zero, full autumn colour at one half, winter at one.
    pub season: f32,
    /// Fraction of rain-wetted surface.
    pub wetness: f32,
}

impl ForestMood {
    pub fn preset(name: &str) -> Result<Self> {
        Ok(Self {
            scene: landscape_mood_row(name)?,
            season: match name {
                "autumn" => 0.5,
                "winter" => 1.0,
                _ => 0.0,
            },
            wetness: if name == "storm" { 1.0 } else { 0.0 },
        })
    }

    fn validate(&self) -> Result<()> {
        self.scene.validate()?;
        for (name, value) in [("season", self.season), ("wetness", self.wetness)] {
            if !(0.0..=1.0).contains(&value) {
                return Err(RenderError::Scene(format!("{name} must be in 0..1")));
            }
        }
        Ok(())
    }
}

impl ForestRenderer {
    /// Changes light, wind and seasonal presentation together on the next draw.
    pub fn set_mood(&mut self, mood: ForestMood) -> Result<()> {
        mood.validate()?;
        self.set_scene(mood.scene);
        let smooth = |x: f32| {
            let t = x.clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        let frost = smooth(2. * mood.season - 1.);
        if self.scene.weather[2] != frost {
            self.shadow_state.invalidate();
            self.near_shadow_state.invalidate();
        }
        self.scene.weather = [smooth(2. * mood.season), mood.wetness, frost];
        Ok(())
    }
}

/// Match the grower's linear evergreen retention from one to four years.
pub(in crate::forest) fn deciduous(leaf_years: f64) -> f32 {
    ((4.0 - leaf_years) / 3.0).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moods_are_distinct_and_reject_out_of_range_controls() {
        let mut previous = Vec::new();
        for name in ["spring", "summer", "autumn", "winter", "storm"] {
            let mut m = ForestMood::preset(name).unwrap();
            m.validate().unwrap();
            assert!(!previous.contains(&m.scene));
            previous.push(m.scene);
            m.season = f32::NAN;
            assert!(m.validate().is_err());
            m.season = 0.5;
            m.wetness = 1.1;
            assert!(m.validate().is_err());
        }
        assert_eq!(ForestMood::preset("winter").unwrap().season, 1.0);
        assert_eq!(ForestMood::preset("storm").unwrap().wetness, 1.0);
        assert!(ForestMood::preset("unknown").is_err());
        assert_eq!(
            [0.5, 1.0, 2.5, 4.0, 6.0].map(deciduous),
            [1., 1., 0.5, 0., 0.]
        );
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn streamed_mood_changes_are_reversible_and_follow_lifespan() {
    use crate::{Camera, ForestTier, Gpu, TreePlacement, STILL_FORMAT};
    use telperion_core::{math::Vec3, mesh, Family};

    let gpu = match pollster::block_on(Gpu::request(None)) {
        Ok(gpu) => gpu,
        Err(RenderError::WebGpuUnavailable(_) | RenderError::FallbackOnly { .. }) => return,
        Err(err) => panic!("{err}"),
    };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.policy.forced = Some(ForestTier::Mid);
    let camera = Camera {
        position: Vec3::new(0., 4., 14.),
        target: Vec3::new(0., 3., 0.),
        field_of_view: 48.,
        near: 0.1,
        far: 200.,
    };
    let mut family = Family::default();
    family.age = 12.;
    let mut mood = ForestMood::preset("summer").unwrap();
    mood.scene.wind_strength = 0.;
    for years in [1., 5.] {
        family.traits.wood.leaf_years = years;
        let tree = mesh::drawn(&family).unwrap();
        forest
            .add_tree_streaming(&tree, &family, TreePlacement::new(Vec3::ZERO, 0.))
            .unwrap();
        // A tree inserted after a previous draw fades in over 13 frames.
        // Test only the season transition once that independent fade ends.
        for _ in 0..13 {
            if forest.trees[0].spawn_blend == 1. {
                break;
            }
            forest.render(&camera, 512, 288).unwrap();
        }
        assert_eq!(forest.trees[0].spawn_blend, 1.);
        let mut draw = |season| {
            mood.season = season;
            forest.set_mood(mood).unwrap();
            forest.render(&camera, 512, 288).unwrap().rgba
        };
        let green = draw(0.);
        let amber = draw(0.5);
        let partial = draw(0.75);
        let bare = draw(1.);
        assert!(green == draw(0.));
        if years == 1. {
            assert!(green != amber && amber != partial && partial != bare && green != bare);
        } else {
            assert!(green == amber && green == partial && green == bare);
        }
        forest.clear();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn streamed_hero_petals_disappear_in_winter() {
    use crate::{Camera, ForestTier, Gpu, TreePlacement, STILL_FORMAT};
    use telperion_core::{math::Vec3, mesh, presets::by_identity};
    let gpu = match pollster::block_on(Gpu::request(None)) {
        Ok(gpu) => gpu,
        Err(RenderError::WebGpuUnavailable(_) | RenderError::FallbackOnly { .. }) => return,
        Err(err) => panic!("{err}"),
    };
    let mut forest = ForestRenderer::new(gpu, STILL_FORMAT);
    forest.policy.forced = Some(ForestTier::Hero);
    let camera = Camera {
        position: Vec3::new(0., 4., 10.),
        target: Vec3::new(0., 4., 0.),
        field_of_view: 48.,
        near: 0.1,
        far: 200.,
    };
    let mut family = by_identity("yoshino-cherry").unwrap();
    family.age = 20.;
    family.skeleton.seed = 42;
    let mut tree = mesh::drawn(&family).unwrap();
    assert!(tree.organ.is_some());
    let mut draw = |mesh: &mesh::TreeMesh| {
        forest.clear();
        forest
            .add_tree_streaming(mesh, &family, TreePlacement::new(Vec3::ZERO, 0.))
            .unwrap();
        forest
            .submit_hero_mesh(0, std::sync::Arc::new(mesh.clone()))
            .unwrap();
        let mut mood = ForestMood::preset("spring").unwrap();
        mood.scene.wind_strength = 0.;
        forest.set_mood(mood).unwrap();
        let frame = forest.frame("blossom test", (512, 288));
        for _ in 0..20 {
            forest.draw(&camera, (512, 288), frame.target());
        }
        let spring = forest.render(&camera, 512, 288).unwrap().rgba;
        mood.season = 1.;
        forest.set_mood(mood).unwrap();
        let winter = forest.render(&camera, 512, 288).unwrap().rgba;
        (spring, winter)
    };
    let (spring, winter) = draw(&tree);
    tree.organ = None;
    let (bare_spring, bare_winter) = draw(&tree);
    assert!(spring != bare_spring, "the Hero never drew flowers");
    assert!(winter == bare_winter, "flowers survived frost");
}
