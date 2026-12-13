//! Two trees in one picture: two renderers, each in its own coordinates,
//! drawn into one colour and depth target under one camera. The native still
//! (`render_pair`) and the browser's live canvas both draw a pair through
//! `draw`, so neither can order the layers or cross the lights its own way.
use crate::{
    camera::fitted_pose,
    device::{RenderError, Result},
    Camera, FrameStats, Layer, Renderer, Shot, Target, View, GROUND_REACH,
};
use telperion_core::{math::Vec3, surface::Bounds};

/// How far apart the two stand, as a share of their crowns' widths added:
/// just under a half each, so the crowns meet without one hiding the other.
const SPACING: f64 = 0.47;

/// Where the second tree stands from the first, in metres: along +X, which
/// the opening camera looks across, so the first is on the left.
pub fn pair_offset(first: Bounds, second: Bounds) -> Vec3 {
    let width = |b: Bounds| b.max.x - b.min.x;
    Vec3::new((width(first) + width(second)) * SPACING, 0.0, 0.0)
}

/// The near-level pose that holds both crowns at this aspect, the second
/// standing `offset` from the first: fitted to each crown against all four
/// edges of the frame, so a tall screen pulls back until neither is cut.
pub fn pair_pose(first: Bounds, second: Bounds, offset: Vec3, aspect: f64) -> Camera {
    let second = Bounds {
        min: second.min + offset,
        max: second.max + offset,
    };
    let shot = Shot {
        azimuth: 0.0,
        elevation: 4.0,
        ..Default::default()
    };
    fitted_pose(&[first, second], aspect, GROUND_REACH, &shot)
}

/// Draws `first`, then `second` standing `offset` from it, into one target
/// from one camera stated in the first tree's coordinates. The first layer
/// clears and keeps its samples; the second draws over the same depth and
/// resolves, so both crowns have written depth before either tree's dew is
/// added and each crown's light falls on the other. Two renderers that
/// cannot share a picture are refused by name before anything is drawn.
pub(crate) fn draw(
    first: &mut Renderer,
    second: &mut Renderer,
    offset: Vec3,
    camera: &Camera,
    size: (u32, u32),
    target: Target<'_>,
) -> Result<FrameStats> {
    if first.gpu.device != second.gpu.device
        || first.colour_format() != second.colour_format()
        || first.samples() != second.samples()
        || first.scene() != second.scene()
        || first.view() != View::Whole
        || second.view() != View::Whole
    {
        return Err(RenderError::Scene(
            "paired trees need one device, one colour format, equal samples, one scene and whole views"
                .into(),
        ));
    }
    let other_eye = Camera {
        position: camera.position - offset,
        target: camera.target - offset,
        ..*camera
    };
    let from_first = first.bloom.frame(offset * -1.0).sources[0];
    let from_second = second.bloom.frame(offset).sources[0];
    Ok(
        first.draw_with(camera, size, target.kept(), None, Layer::First(from_second))
            + second.draw_with(
                &other_eye,
                size,
                target,
                None,
                Layer::Last(first, from_first),
            ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use telperion_core::{presets::Preset, supernatural::BloomLight};

    fn tree(width: f64, height: f64) -> Bounds {
        Bounds {
            min: Vec3::new(-width / 2.0, 0.0, -width / 2.0),
            max: Vec3::new(width / 2.0, height, width / 2.0),
        }
    }

    /// The crown the bounds inscribe, as points over its surface.
    fn crown(bounds: Bounds, at: Vec3) -> Vec<Vec3> {
        let centre = (bounds.min + bounds.max) * 0.5 + at;
        let half = (bounds.max - bounds.min) * 0.5;
        let mut points = Vec::new();
        for i in 0..=18 {
            let polar = std::f64::consts::PI * f64::from(i) / 18.0;
            for j in 0..36 {
                let turn = std::f64::consts::TAU * f64::from(j) / 36.0;
                points.push(Vec3::new(
                    centre.x + half.x * polar.sin() * turn.cos(),
                    centre.y + half.y * polar.cos(),
                    centre.z + half.z * polar.sin() * turn.sin(),
                ));
            }
        }
        points
    }

    /// The largest clip-space |x| and |y| the pair's crowns reach.
    fn extent(first: Bounds, second: Bounds, aspect: f64) -> (f64, f64) {
        let offset = pair_offset(first, second);
        let matrix = pair_pose(first, second, offset, aspect).view_projection(aspect);
        let points = crown(first, Vec3::ZERO)
            .into_iter()
            .chain(crown(second, offset));
        points.fold((0.0f64, 0.0f64), |(wide, tall), p| {
            let v = [p.x as f32, p.y as f32, p.z as f32, 1.0];
            let row = |r: usize| (0..4).map(|k| matrix[k * 4 + r] * v[k]).sum::<f32>() as f64;
            (
                wide.max((row(0) / row(3)).abs()),
                tall.max((row(1) / row(3)).abs()),
            )
        })
    }

    #[test]
    fn the_pair_pose_holds_both_crowns_on_every_screen() {
        let unequal = [
            (tree(20.0, 20.0), tree(20.0, 20.0)),
            (tree(26.0, 34.0), tree(31.0, 29.0)),
            (tree(6.0, 38.0), tree(30.0, 12.0)),
            (tree(30.0, 12.0), tree(6.0, 38.0)),
        ];
        let screens = [
            390.0 / 844.0,
            375.0 / 812.0,
            1.0,
            1280.0 / 900.0,
            16.0 / 9.0,
        ];
        for (first, second) in unequal {
            for aspect in screens {
                let (wide, tall) = extent(first, second, aspect);
                assert!(
                    wide <= 1.0 && tall <= 1.0,
                    "a crown left the frame at aspect {aspect}: {wide}, {tall}"
                );
                // The tighter axis is filled to the margin, so the pair is
                // as large as the screen lets it be and no larger.
                let fill = 1.0 / crate::FRAME_MARGIN;
                assert!(
                    wide.max(tall) > fill - 0.02,
                    "the pair stands too far back at aspect {aspect}: {wide}, {tall}"
                );
            }
        }
    }

    #[test]
    fn a_tall_screen_frames_the_pair_by_its_width() {
        let (first, second) = (tree(26.0, 34.0), tree(31.0, 29.0));
        let (wide, tall) = extent(first, second, 390.0 / 844.0);
        assert!(
            wide > tall,
            "portrait is bound by the sides: {wide}, {tall}"
        );
        let (wide, tall) = extent(tree(8.0, 40.0), tree(8.0, 40.0), 16.0 / 9.0);
        assert!(
            tall > wide,
            "tall trees on a wide screen are bound by height"
        );
    }

    #[test]
    fn the_pair_stands_apart_by_its_crowns_and_the_first_on_the_left() {
        let (first, second) = (tree(26.0, 34.0), tree(31.0, 29.0));
        let offset = pair_offset(first, second);
        assert_eq!((offset.y, offset.z), (0.0, 0.0));
        assert!((offset.x - 57.0 * SPACING).abs() < 1e-12);
        let aspect = 16.0 / 9.0;
        let matrix = pair_pose(first, second, offset, aspect).view_projection(aspect);
        let clip_x = |x: f64| {
            (matrix[0] * x as f32 + matrix[4] * 15.0 + matrix[12])
                / (matrix[3] * x as f32 + matrix[7] * 15.0 + matrix[15])
        };
        assert!(clip_x(0.0) < 0.0 && clip_x(offset.x) > 0.0);
    }

    fn gain(rows: BloomLight, seconds: f64) -> f64 {
        crate::light::cycle(rows, seconds)
    }

    /// When a family's light is fullest, from its authored period and phase.
    fn peak(rows: BloomLight) -> f64 {
        (1.0 - rows.phase).rem_euclid(1.0) * rows.period
    }

    #[test]
    fn the_shipped_pair_mingles_at_the_quarters_between_its_peaks() {
        let silver = Preset::Telperion.parameters().supernatural.applied().light;
        let gold = Preset::Laurelin.parameters().supernatural.applied().light;
        let period = silver.period;
        let (first, second) = (peak(silver), peak(gold));
        assert_eq!((second - first).abs(), period / 2.0);
        assert!(gain(silver, first) > 0.99 && gain(gold, first) < gain(silver, first));
        assert!(gain(gold, second) > 0.99 && gain(silver, second) < gain(gold, second));
        for mingling in [first + period / 4.0, second + period / 4.0] {
            let (a, b) = (gain(silver, mingling), gain(gold, mingling));
            assert!((a - b).abs() < 1e-12, "the gains cross at {mingling} s");
            assert!(a > gain(gold, first) && a < 1.0);
        }
        // Past the period the light is where it was, and before zero too.
        for seconds in [3.0, 7.0, 19.5] {
            for rows in [silver, gold] {
                let at = gain(rows, seconds);
                assert!((gain(rows, seconds + 2.0 * period) - at).abs() < 1e-12);
                assert!((gain(rows, seconds - period) - at).abs() < 1e-12);
            }
        }
    }
}
