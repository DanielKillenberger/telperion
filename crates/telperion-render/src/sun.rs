//! What the sun's map was last drawn for (fn-246): the light, the view's
//! casters, the caster stride and whether the person casts (fn-310). None of
//! them depends on the camera, so a
//! frame that changes none of them reuses the map. The sun's wood is
//! surfaced into the buffers the camera's is written over in the same frame
//! (fn-258), so a map drawn again surfaces it again.
use crate::{shadow::Light, View};

/// What stands between the sun and the ground in a view: nothing in the
/// leaf view, the wood alone when it is bare, flat clay casters in clay view,
/// and curled/posed foliage casters in the whole view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Casters {
    None,
    Wood,
    Crown,
    Clay,
}

impl Casters {
    fn of(view: View) -> Self {
        match view {
            View::Leaf => Self::None,
            View::Bare => Self::Wood,
            View::Whole => Self::Crown,
            View::Clay => Self::Clay,
        }
    }
}

/// Everything the map is drawn from beside the tree, whose change forgets
/// both outright.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Key {
    light: Light,
    casters: Casters,
    stride: u32,
    prefix: u32,
    figure: bool,
    /// Active wind state (`None` when calm and no contact moves the limbs,
    /// so still frames stay 100% cached).
    wind: Option<[u32; 16]>,
    /// Camera- & material-dependent close-up bark displacement state (`None`
    /// when inactive or outside displacement range, keeping distant orbits cached).
    bark_disp: Option<[u32; 7]>,
}

impl Key {
    /// `figure` is whether the person stands in the sun's map. Where it
    /// stands is the tree's to say, and a new tree forgets the map.
    /// `posed` is whether a contact holds the limbs off rest, which moves
    /// them with the wind clock in calm as wind does.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        light: Light,
        view: View,
        stride: u32,
        prefix: u32,
        figure: bool,
        wind_uniforms: [[f32; 4]; 4],
        posed: bool,
        bark_disp: Option<[u32; 7]>,
    ) -> Self {
        let wind = (wind_uniforms[0][2] > 0.0 || posed).then(|| {
            let mut bits = [0u32; 16];
            for (r, row) in wind_uniforms.iter().enumerate() {
                for (c, &v) in row.iter().enumerate() {
                    bits[r * 4 + c] = v.to_bits();
                }
            }
            bits
        });
        Self {
            light,
            casters: Casters::of(view),
            stride,
            prefix,
            figure,
            wind,
            bark_disp,
        }
    }
}

/// The key the map on the device was drawn for, where it is current, and
/// whether the last frame reused it.
#[derive(Debug, Default)]
pub(crate) struct Sun {
    drawn: Option<Key>,
    pub(crate) reused: bool,
}

impl Sun {
    /// Whether a frame under `key` draws the map, and the sun's wood with
    /// it, again.
    pub(crate) fn plan(&self, key: &Key) -> bool {
        self.drawn.as_ref() != Some(key)
    }

    /// True when the previous map is still valid in every static term and only
    /// active wind changed (allowing shadow redraw to reuse surfaced camera wood).
    pub(crate) fn wind_only_change(&self, key: &Key) -> bool {
        self.drawn.as_ref().is_some_and(|prev| {
            prev.light == key.light
                && prev.casters == key.casters
                && prev.stride == key.stride
                && prev.prefix == key.prefix
                && prev.figure == key.figure
                && prev.bark_disp == key.bark_disp
                && prev.wind != key.wind
        })
    }

    /// The frame drew the map where `map` asked under `key`; `whole` is
    /// false where it could not surface the wood (its programs still
    /// compiling), and then the map it drew is not current.
    pub(crate) fn drew(&mut self, key: Key, map: bool, whole: bool) {
        self.reused = !map;
        self.drawn = whole.then_some(key);
    }

    /// A new tree, a released one or a failed frame: nothing is current.
    pub(crate) fn forget(&mut self) {
        self.drawn = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(azimuth: f64) -> Light {
        let row = crate::SceneRow {
            sun_azimuth: azimuth,
            ..crate::SceneRow::default()
        };
        crate::shadow::light(&row, &[])
    }

    /// Draws a frame under `key` the way the renderer does and returns
    /// whether it drew the map.
    fn frame(sun: &mut Sun, key: Key) -> bool {
        let map = sun.plan(&key);
        sun.drew(key, map, true);
        map
    }

    #[test]
    fn the_map_is_drawn_again_when_the_light_the_casters_the_stride_or_the_person_change() {
        let calm = [[0.0; 4]; 4];
        let mut sun = Sun::default();
        let whole = Key::new(light(30.0), View::Whole, 4, 1_000, true, calm, false, None);
        assert!(frame(&mut sun, whole));
        assert!(!frame(&mut sun, whole));
        assert!(sun.reused);
        assert!(frame(
            &mut sun,
            Key::new(light(30.0), View::Bare, 4, 1_000, true, calm, false, None)
        ));
        assert!(frame(&mut sun, whole));
        assert!(frame(
            &mut sun,
            Key::new(light(30.0), View::Whole, 9, 1_000, true, calm, false, None)
        ));
        assert!(frame(
            &mut sun,
            Key::new(light(30.0), View::Whole, 9, 250, true, calm, false, None)
        ));
        assert!(!frame(
            &mut sun,
            Key::new(light(30.0), View::Whole, 9, 250, true, calm, false, None)
        ));
        assert!(frame(
            &mut sun,
            Key::new(light(200.0), View::Whole, 9, 250, true, calm, false, None)
        ));
        assert!(frame(
            &mut sun,
            Key::new(light(200.0), View::Whole, 9, 250, false, calm, false, None)
        ));
        assert!(!frame(
            &mut sun,
            Key::new(light(200.0), View::Whole, 9, 250, false, calm, false, None)
        ));
        assert!(frame(
            &mut sun,
            Key::new(light(200.0), View::Whole, 9, 250, true, calm, false, None)
        ));
        // Active wind invalidates the map whenever wind phase or strength changes.
        let mut gust = calm;
        gust[0] = [1.0, 0.0, 0.6, 1.0];
        assert!(frame(
            &mut sun,
            Key::new(light(200.0), View::Whole, 9, 250, true, gust, false, None)
        ));
        gust[0][3] = 1.5;
        assert!(frame(
            &mut sun,
            Key::new(light(200.0), View::Whole, 9, 250, true, gust, false, None)
        ));
        // A contact moving the limbs in calm invalidates it as the wind
        // clock runs, and once more when they settle to rest.
        let mut clock = calm;
        clock[0][3] = 2.0;
        let pushed = |clock| Key::new(light(200.0), View::Whole, 9, 250, true, clock, true, None);
        assert!(frame(&mut sun, pushed(clock)));
        assert!(!frame(&mut sun, pushed(clock)));
        clock[0][3] = 2.5;
        assert!(frame(&mut sun, pushed(clock)));
        let settled = Key::new(light(200.0), View::Whole, 9, 250, true, clock, false, None);
        assert!(frame(&mut sun, settled));
        assert!(!frame(&mut sun, settled));
        // Close-up bark displacement invalidates the shadow map when camera moves from far to near.
        let far_disp = Some([u32::MAX, u32::MAX, u32::MAX, 1, 2, 3, 4]);
        let near_disp = Some([10, 20, 30, 1, 2, 3, 4]);
        assert!(frame(
            &mut sun,
            Key::new(
                light(200.0),
                View::Whole,
                9,
                250,
                true,
                clock,
                false,
                far_disp
            )
        ));
        assert!(!frame(
            &mut sun,
            Key::new(
                light(200.0),
                View::Whole,
                9,
                250,
                true,
                clock,
                false,
                far_disp
            )
        ));
        assert!(frame(
            &mut sun,
            Key::new(
                light(200.0),
                View::Whole,
                9,
                250,
                true,
                clock,
                false,
                near_disp
            )
        ));
        sun.forget();
        assert!(sun.plan(&whole));
    }

    #[test]
    fn clay_and_whole_views_do_not_share_cached_shadows() {
        let calm = [[0.0; 4]; 4];
        let mut sun = Sun::default();
        let whole = Key::new(light(30.0), View::Whole, 4, 1_000, true, calm, false, None);
        let clay = Key::new(light(30.0), View::Clay, 4, 1_000, true, calm, false, None);
        assert!(frame(&mut sun, whole));
        assert!(!frame(&mut sun, whole));
        assert!(frame(&mut sun, clay));
        assert!(!frame(&mut sun, clay));
        assert!(frame(&mut sun, whole));
    }

    #[test]
    fn a_frame_without_its_wood_leaves_nothing_current() {
        let mut sun = Sun::default();
        let key = Key::new(
            light(30.0),
            View::Whole,
            4,
            1_000,
            true,
            [[0.0; 4]; 4],
            false,
            None,
        );
        let map = sun.plan(&key);
        sun.drew(key, map, false);
        assert!(sun.plan(&key));
    }
}
