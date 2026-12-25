//! One device for the page's own WebGPU renderer and the forest: the forest
//! makes it, the page's renderer is created on it, and each frame the forest
//! leaves its trees' colour and depth in textures the page draws from.
use std::{cell::RefCell, rc::Rc};

use telperion_core::math::Vec3;
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::future_to_promise;

use super::{compile_programs, js_error, LiveForest, Output, WebForestRenderer};
use crate::{device::Gpu, forest::ForestRenderer, hdr, Camera};

#[wasm_bindgen]
impl WebForestRenderer {
    /// A forest that draws for the page's own renderer at `samples` samples a
    /// pixel, on a device of its own making (`device`).
    #[wasm_bindgen(js_name = createHosted)]
    pub fn create_hosted(samples: u32) -> js_sys::Promise {
        future_to_promise(async move {
            let gpu = Gpu::request_shared().await.map_err(js_error)?;
            let forest = ForestRenderer::with_samples(gpu, hdr::FORMAT, samples);
            compile_programs(forest.gpu(), false, false)
                .await
                .map_err(js_error)?;
            let live = LiveForest::with_output(forest, Output::Host { size: (1, 1) });
            Ok(JsValue::from(Self {
                live: Rc::new(RefCell::new(Some(live))),
            }))
        })
    }

    /// The browser's own `GPUDevice` under this forest.
    pub fn device(&self) -> std::result::Result<JsValue, JsValue> {
        let live = self.borrow()?;
        let device = live.forest.gpu().device.as_webgpu();
        Ok(device.map_or(JsValue::NULL, |d| d.unchecked_ref::<JsValue>().clone()))
    }

    /// The last frame's `[colour, depth]` as the browser's `GPUTexture`s, or
    /// nothing before the first. They are others after a resize.
    pub fn picture(&self) -> std::result::Result<js_sys::Array, JsValue> {
        let live = self.borrow()?;
        let textures = live.forest.picture().into_iter().flatten();
        Ok(textures
            .filter_map(|texture| texture.as_webgpu())
            .map(|texture| texture.unchecked_ref::<JsValue>().clone())
            .collect())
    }

    /// The camera with its whole lens: vertical field of view in degrees and
    /// the clip planes in metres, so depths agree with the host's.
    #[wasm_bindgen(js_name = setLens)]
    #[allow(clippy::too_many_arguments)]
    pub fn set_lens(
        &self,
        position: &[f64],
        target: &[f64],
        field_of_view: f64,
        near: f64,
        far: f64,
    ) -> std::result::Result<(), JsValue> {
        let (&[px, py, pz], &[tx, ty, tz]) = (position, target) else {
            return Err(JsValue::from_str("a place is three numbers"));
        };
        self.borrow()?.camera = Camera {
            position: Vec3::new(px, py, pz),
            target: Vec3::new(tx, ty, tz),
            field_of_view,
            near,
            far,
        };
        Ok(())
    }
}
