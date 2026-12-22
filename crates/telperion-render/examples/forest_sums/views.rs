//! The fifteen views, and the part of each 1080p frame the stand fills.
use telperion_core::{math::Vec3, surface::Bounds};
use telperion_render::Camera;

pub const FRAME: (u32, u32) = (1920, 1080);
pub const FOV_DEG: f64 = 50.0;
pub const DISTANCES_M: [f64; 5] = [200.0, 400.0, 800.0, 1600.0, 3200.0];
/// Just short of straight down, where the camera's up is not defined.
pub const DOWN_DEG: f64 = 89.9;
pub const ELEVATIONS_DEG: [f64; 3] = [5.0, 30.0, DOWN_DEG];
/// Off the planting grid's own directions.
const AZIMUTH_DEG: f64 = 20.0;
const AIM: Vec3 = Vec3::new(0.0, 8.0, 0.0);

/// A window of whole 1080p pixels round the frame's centre.
#[derive(Clone, Copy, Debug)]
pub struct Shot {
    pub distance: f64,
    pub elevation: f64,
    pub eye: Vec3,
    right: Vec3,
    up: Vec3,
    ahead: Vec3,
    /// Pixels from the centre to the window's sides and to its top.
    pub half: (u32, u32),
}

impl Shot {
    pub fn new(distance: f64, elevation: f64, stand: Bounds) -> Self {
        let (rise, run) = elevation.to_radians().sin_cos();
        let (across, along) = AZIMUTH_DEG.to_radians().sin_cos();
        let eye = AIM + Vec3::new(run * across, rise, run * along) * distance;
        let ahead = (AIM - eye).normalized();
        let right = ahead.cross(Vec3::Y).normalized();
        let up = right.cross(ahead);
        let mut shot = Self {
            distance,
            elevation,
            eye,
            right,
            up,
            ahead,
            half: (0, 0),
        };
        let (mut x, mut y) = (0.0f64, 0.0f64);
        for i in 0..8 {
            let pick = |bit: usize, a: f64, b: f64| if i >> bit & 1 == 0 { a } else { b };
            let v = Vec3::new(
                pick(0, stand.min.x, stand.max.x),
                pick(1, 0.0, stand.max.y),
                pick(2, stand.min.z, stand.max.z),
            ) - eye;
            let scale = shot.focal() / v.dot(ahead);
            x = x.max((v.dot(right) * scale).abs());
            y = y.max((v.dot(up) * scale).abs());
        }
        shot.half = (x.ceil() as u32 + 2, y.ceil() as u32 + 2);
        shot.half = (shot.half.0.min(FRAME.0 / 2), shot.half.1.min(FRAME.1 / 2));
        shot
    }

    pub fn all(stand: Bounds) -> Vec<Self> {
        let at = |d: f64| ELEVATIONS_DEG.map(|e| Self::new(d, e, stand));
        DISTANCES_M.into_iter().flat_map(at).collect()
    }

    /// Pixels a metre covers a metre from the eye.
    fn focal(&self) -> f64 {
        f64::from(FRAME.1) * 0.5 / (FOV_DEG * 0.5).to_radians().tan()
    }

    /// Metres one pixel covers at the stand.
    pub fn pixel_m(&self) -> f64 {
        self.distance / self.focal()
    }

    pub fn size(&self) -> (u32, u32) {
        (self.half.0 * 2, self.half.1 * 2)
    }

    /// The way the point `(x, y)` of the window looks, in pixels from its
    /// top left.
    pub fn ray(&self, x: f64, y: f64) -> Vec3 {
        let f = self.focal();
        let (x, y) = (x - f64::from(self.half.0), f64::from(self.half.1) - y);
        (self.ahead * f + self.right * x + self.up * y).normalized()
    }

    /// The same eye through a longer lens, on the window's pixels from
    /// `(x, y)` on, `side` of them each way. The camera is turned to them, so
    /// its samples are placed by the way each one looks. Looking down it also
    /// rolls, and takes in the square's corners.
    pub fn camera(&self, x: u32, y: u32, side: u32) -> Camera {
        let half = f64::from(side) * 0.5;
        let ahead = self.ray(f64::from(x) + half, f64::from(y) + half);
        let margin = if self.elevation > 60.0 { 1.45 } else { 1.05 };
        Camera {
            position: self.eye,
            target: self.eye + ahead * self.distance,
            field_of_view: 2.0 * (half * margin / self.focal()).atan().to_degrees(),
            near: self.distance * 0.5,
            far: self.distance * 2.0 + 500.0,
        }
    }

    /// Where in the window a direction falls, in pixels from its top left.
    pub fn place(&self, d: Vec3) -> (f64, f64) {
        let scale = self.focal() / d.dot(self.ahead);
        (
            d.dot(self.right) * scale + f64::from(self.half.0),
            f64::from(self.half.1) - d.dot(self.up) * scale,
        )
    }

    /// Whether a ray meets the box the stand stands in.
    pub fn meets(&self, d: Vec3, stand: Bounds) -> bool {
        let axis = |o: f64, d: f64, a: f64, b: f64| {
            let (t0, t1) = ((a - o) / d, (b - o) / d);
            (t0.min(t1), t0.max(t1))
        };
        let (e, a, b) = (self.eye, stand.min, stand.max);
        let spans = [
            axis(e.x, d.x, a.x, b.x),
            axis(e.y, d.y, 0.0, b.y),
            axis(e.z, d.z, a.z, b.z),
        ];
        let near = spans.iter().fold(0.0f64, |m, s| m.max(s.0));
        let far = spans.iter().fold(f64::INFINITY, |m, s| m.min(s.1));
        near < far
    }

    pub fn name(&self) -> String {
        let looks = if self.elevation > 80.0 {
            "down".into()
        } else {
            format!("{:.0}deg", self.elevation)
        };
        format!("{:.0}m-{looks}", self.distance)
    }
}
