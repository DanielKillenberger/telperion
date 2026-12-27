//! The one device a process draws on, and the views a tree is looked at
//! through. A view is the renderer's own (`View`) under the hero pose, or an
//! authored `Shot` of the whole tree; nothing here draws a tree any other
//! way than the headless still does.
use telperion_core::{
    mesh::{self, TreeMesh},
    surface::Bounds,
    Family,
};
use telperion_render::{
    hero_pose, render, shot_pose, Camera, Gpu, RenderError, Renderer, Shot, Still, View,
    GROUND_REACH, STILL_FORMAT,
};

use crate::reply::Refusal;

/// The size one tree is drawn at, in pixels: upright, as a tree stands.
pub const TILE: (u32, u32) = (480, 600);
/// The views `eval` draws of one tree.
pub const SINGLE: [&str; 6] = ["whole", "bare", "leaf", "clay", "bark", "crown"];
/// The views that put several trees side by side.
pub const COMPOSED: [&str; 3] = ["strip", "ages", "sheet"];

pub struct Stage {
    renderer: Renderer,
}

fn refusal(error: RenderError) -> Refusal {
    match error {
        RenderError::WebGpuUnavailable(_) | RenderError::FallbackOnly { .. } => Refusal::new(
            "no-adapter",
            format!("{error}; --metrics-only measures without drawing"),
        ),
        other => Refusal::new("render-failed", other.to_string()),
    }
}

/// The tree a renderer draws of `family`.
pub fn grown(family: &Family) -> Result<TreeMesh, Refusal> {
    mesh::drawn(family).map_err(|e| Refusal::new("build-refused", e.to_string()))
}

/// The box round both boxes.
pub fn union(a: Bounds, b: Bounds) -> Bounds {
    let (lo, hi) = (|a: f64, b: f64| a.min(b), |a: f64, b: f64| a.max(b));
    let mut out = a;
    (out.min.x, out.min.y, out.min.z) = (
        lo(a.min.x, b.min.x),
        lo(a.min.y, b.min.y),
        lo(a.min.z, b.min.z),
    );
    (out.max.x, out.max.y, out.max.z) = (
        hi(a.max.x, b.max.x),
        hi(a.max.y, b.max.y),
        hi(a.max.z, b.max.z),
    );
    out
}

/// The pose that judges whatever fills `bounds`, at a tile's shape.
pub fn hero(bounds: Bounds) -> Camera {
    hero_pose(bounds, aspect(), GROUND_REACH)
}

/// Where a photograph's camera stands before the tree within `bounds`.
pub fn shot(bounds: Bounds, shot: &Shot) -> Camera {
    shot_pose(bounds, aspect(), GROUND_REACH, shot)
}

fn aspect() -> f64 {
    f64::from(TILE.0) / f64::from(TILE.1)
}

/// The bark at breast height from two metres, and the upper crown filling
/// the frame twice over: the two close shots of the whole tree.
fn close(view: &str, bounds: Bounds) -> Option<Shot> {
    let height = (bounds.max.y - bounds.min.y).max(f64::MIN_POSITIVE);
    match view {
        "bark" => Some(Shot {
            elevation: 0.0,
            fill: 1.0,
            target_height: (1.3 / height).min(1.0),
            distance: 2.0,
            ..Shot::default()
        }),
        "crown" => Some(Shot {
            fill: 2.0,
            target_height: 0.7,
            ..Shot::default()
        }),
        _ => None,
    }
}

impl Stage {
    /// Asks the platform for its hardware device; with none, the refusal
    /// every drawing command answers with.
    pub fn open() -> Result<Self, Refusal> {
        let gpu = pollster::block_on(Gpu::request(None)).map_err(refusal)?;
        Ok(Self {
            renderer: Renderer::new(gpu, STILL_FORMAT),
        })
    }

    /// Puts `tree` on stage under `view`; the bounds that view frames.
    pub fn show(
        &mut self,
        tree: &TreeMesh,
        family: &Family,
        view: View,
    ) -> Result<Bounds, Refusal> {
        self.renderer.submit(tree).map_err(refusal)?;
        self.renderer.set_family(family);
        self.renderer.set_view(view);
        let bare = Refusal::new("render-failed", "nothing was submitted to frame");
        self.renderer.bounds().ok_or(bare)
    }

    /// One tile of what is on stage, seen from `camera`.
    pub fn still(&mut self, camera: &Camera) -> Result<Still, Refusal> {
        render(&mut self.renderer, camera, TILE.0, TILE.1).map_err(refusal)
    }

    /// What is on stage within `bounds` from as near as `shot` says, with no
    /// person beside it.
    pub fn close(&mut self, bounds: Bounds, shot: &Shot) -> Result<Still, Refusal> {
        self.renderer.set_figure(false);
        let still = self.still(&self::shot(bounds, shot));
        self.renderer.set_figure(true);
        still
    }

    /// `close` with no leaf before the wood; the view it leaves is the bare one.
    pub fn wood(&mut self, bounds: Bounds, shot: &Shot) -> Result<Still, Refusal> {
        self.renderer.set_view(View::Bare);
        self.close(bounds, shot)
    }

    /// One of the `SINGLE` views of `tree`. The person stands in every
    /// view but the two close shots, which imitate a photograph.
    pub fn view(&mut self, tree: &TreeMesh, family: &Family, view: &str) -> Result<Still, Refusal> {
        let shown = View::from_id(view).unwrap_or(View::Whole);
        let bounds = self.show(tree, family, shown)?;
        let shot = close(view, bounds);
        self.renderer.set_figure(shot.is_none());
        let camera = match &shot {
            Some(close) => self::shot(bounds, close),
            None => hero(bounds),
        };
        let still = self.still(&camera);
        self.renderer.set_figure(true);
        still
    }
}
