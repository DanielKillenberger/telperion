//! Trees drawn off every canvas for one who asks for the pixels: the maker's
//! looks, in a worker, which a hidden page does not hold up.
use serde_json::json;
use telperion_core::{
    mesh::{self, TreeMesh},
    surface::Bounds,
};
use wasm_bindgen::prelude::*;

use super::{
    compile_programs,
    growing::{core_error, parsed},
    js_error,
};
use crate::{
    offscreen::{Frame, STILL_FORMAT},
    shot_pose, Gpu, Place, RenderError, Renderer, Result, Shot, View, GROUND_REACH,
};

#[wasm_bindgen]
pub struct WebLook {
    renderer: Renderer,
    trees: Vec<TreeMesh>,
}

#[wasm_bindgen]
impl WebLook {
    /// Asks the platform for its hardware device.
    pub async fn open() -> std::result::Result<WebLook, JsError> {
        let gpu = Gpu::request(None).await.map_err(js_error)?;
        Ok(Self {
            renderer: Renderer::new(gpu, STILL_FORMAT),
            trees: Vec::new(),
        })
    }

    /// Lets the trees go that stood before.
    pub fn clear(&mut self) {
        self.trees.clear();
    }

    /// Grows one more tree to be drawn; whether it bears a flower or a fruit,
    /// and the height and width the first two take together, as JSON.
    pub fn stand(&mut self, family: &str) -> std::result::Result<String, JsError> {
        self.trees
            .push(mesh::drawn(&parsed(family)?).map_err(core_error)?);
        let organ = self.trees.last().and_then(|tree| tree.organ.as_ref());
        let around = self.around();
        let size = around.max - around.min;
        Ok(
            json!({"bears": organ.is_some_and(|o| !o.instances.is_empty()),
            "tall": size.y, "wide": size.x.max(size.z)})
            .to_string(),
        )
    }

    /// The box round the first two trees.
    fn around(&self) -> Bounds {
        let boxes = self.trees.iter().take(2).map(|tree| tree.bounds);
        let joined = boxes.reduce(|mut a, b| {
            let (lo, hi) = (&mut a.min, &mut a.max);
            (lo.x, lo.y, lo.z) = (lo.x.min(b.min.x), lo.y.min(b.min.y), lo.z.min(b.min.z));
            (hi.x, hi.y, hi.z) = (hi.x.max(b.max.x), hi.y.max(b.max.y), hi.z.max(b.max.z));
            a
        });
        joined.unwrap_or(super::EMPTY)
    }

    /// Tree `at` clad as `family`, `width` by `height`, in RGBA. `camera` is a
    /// shot's elevation, fill, target height and distance. A `whole` tree stands
    /// where the first two do, with a person beside it.
    #[allow(clippy::too_many_arguments)]
    pub async fn picture(
        &mut self,
        at: usize,
        family: String,
        whole: bool,
        bare: bool,
        camera: Vec<f64>,
        width: u32,
        height: u32,
    ) -> std::result::Result<Vec<u8>, JsError> {
        let family = parsed(&family)?;
        let camera =
            <[f64; 4]>::try_from(camera).map_err(|_| JsError::new("a camera is four numbers"))?;
        let [elevation, fill, target_height, distance] = camera;
        let shot = Shot {
            elevation,
            fill,
            target_height,
            distance,
            ..Shot::default()
        };
        let mesh = self
            .trees
            .get(at)
            .ok_or_else(|| JsError::new("no such tree stands"))?;
        self.renderer.submit(mesh).map_err(js_error)?;
        self.renderer.set_family(&family);
        self.renderer
            .set_view(if bare { View::Bare } else { View::Whole });
        self.renderer.set_figure(whole);
        let bounds = if whole { self.around() } else { mesh.bounds };
        let aspect = f64::from(width) / f64::from(height);
        let camera = shot_pose(bounds, aspect, GROUND_REACH, &shot);
        self.still(&camera, (width, height)).await.map_err(js_error)
    }
}

impl WebLook {
    /// As `headless::render`, awaiting what a browser does not let one wait for.
    async fn still(&mut self, camera: &crate::Camera, size: (u32, u32)) -> Result<Vec<u8>> {
        let gpu = self.renderer.gpu().clone();
        if let Some(curve) = self.renderer.wood.curve() {
            compile_programs(&gpu, curve.sites, curve.burls).await?;
        }
        while !crate::later::ready(&self.renderer.needs(Place::Solo))? {
            crate::programs::ready(&gpu).await?;
            turn(&gpu).await;
        }
        let frame = Frame::new(&self.renderer, "look", size);
        // Once more where the first shows that the wood wants more room.
        for _ in 0..3 {
            self.renderer.draw(camera, size, frame.target());
            let [wood, _] = self.renderer.curve_reports_async().await;
            if let Some(detail) = self.renderer.frame_error() {
                let requirement = "the look".into();
                return Err(gpu.lost().unwrap_or(RenderError::DeviceRefused {
                    requirement,
                    detail,
                }));
            }
            let short =
                wood.is_some_and(|wood| wood.overrun != 0) && self.renderer.wood.camera_grew();
            if self.renderer.drew_whole() && !short {
                break;
            }
        }
        crate::offscreen::pixels(&gpu, &frame, size).await
    }
}

/// Waits until the device has answered, so what it compiles goes on meanwhile.
async fn turn(gpu: &Gpu) {
    let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
    drop(scope.pop().await);
}
