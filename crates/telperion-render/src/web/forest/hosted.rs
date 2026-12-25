//! One device for the page's own WebGPU renderer and the forest: the forest
//! makes it, the page's renderer is created on it, and each frame the forest
//! leaves its trees' colour and depth in textures the page draws from.
use std::{cell::RefCell, rc::Rc};

use telperion_core::{math::Vec3, surface::Bounds};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::future_to_promise;

use super::{compile_programs, js_error, js_val, parsed, LiveForest, Output, WebForestRenderer};
use crate::{
    device::Gpu,
    forest::{shade, ForestRenderer, TreePlacement},
    hdr, Camera,
};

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

    /// Whether `draw` would draw now. While two frames are still on their way
    /// it only skips, so a host that asks first skips its own frame too and
    /// never lays old trees over new boxes.
    pub fn ready(&self) -> bool {
        self.borrow().is_ok_and(|live| {
            live.in_flight.load(std::sync::atomic::Ordering::Acquire) < super::MAX_IN_FLIGHT_FRAMES
        })
    }

    /// The last frame's `[colour, depth]` as the browser's `GPUTexture`s, or
    /// nothing before the first. They are others after a resize.
    pub fn picture(&self) -> std::result::Result<js_sys::Array, JsValue> {
        Ok(handles(self.borrow()?.forest.picture()))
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

    /// The box `[min x, y, z, max x, y, z]` the host's own casters stay in,
    /// so the sun's wide map holds them beside the trees.
    #[wasm_bindgen(js_name = setHostField)]
    pub fn set_host_field(&self, field: &[f64]) -> std::result::Result<(), JsValue> {
        let &[ax, ay, az, bx, by, bz] = field else {
            return Err(JsValue::from_str("a box is six numbers"));
        };
        let field = Bounds {
            min: Vec3::new(ax, ay, az),
            max: Vec3::new(bx, by, bz),
        };
        self.borrow()?.forest.set_host_field(Some(field));
        Ok(())
    }

    /// The sun the next `draw` is lit by, for the camera last set: the wide
    /// map's matrix, the near one's, whether the near one is used, and how
    /// far along its normal each moves a point it shades, in metres.
    pub fn lights(&self) -> std::result::Result<Box<[f32]>, JsValue> {
        let live = self.borrow()?;
        let lights = live.forest.lights(&live.camera);
        let near = lights.near.unwrap_or(lights.wide);
        let offset = |light: &crate::SunLight| (lights.normal_offset * light.texel_size) as f32;
        let mut told = [lights.wide.view_projection, near.view_projection].concat();
        let used = f32::from(u8::from(lights.near.is_some()));
        told.extend([used, offset(&lights.wide), offset(&near)]);
        Ok(told.into())
    }

    /// Takes the two depth maps the host draws its own casters into under
    /// `lights`, and returns the two joined with the trees', wide then near,
    /// for the host's materials to read after each `draw`.
    #[wasm_bindgen(js_name = joinShade)]
    pub fn join_shade(
        &self,
        wide: JsValue,
        near: JsValue,
    ) -> std::result::Result<js_sys::Array, JsValue> {
        let mut live = self.borrow()?;
        let device = live.forest.gpu().device.clone();
        let taken = [wide, near].map(|map| {
            let map = map.unchecked_into::<wgpu::webgpu::GpuTexture>();
            device.create_texture_from_webgpu_handle(map, &shade::descriptor("host shade"), None)
        });
        live.forest.join_shade(taken.each_ref());
        Ok(handles(live.forest.shade()))
    }

    /// `addPackedTree` in the place a removed tree left, if there is one.
    #[wasm_bindgen(js_name = plantPackedTree)]
    pub fn plant_packed_tree(
        &self,
        packed: &[u8],
        family_json: &str,
        x: f64,
        y: f64,
        z: f64,
        yaw_rad: f64,
    ) -> std::result::Result<u32, JsValue> {
        let family = parsed(family_json).map_err(JsValue::from)?;
        let placement = TreePlacement::new(Vec3::new(x, y, z), yaw_rad);
        let mut live = self.borrow()?;
        let planted = live.forest.plant_packed_tree(packed, &family, placement);
        planted.map(|index| index as u32).map_err(js_val)
    }

    /// Takes a streamed tree out of the forest; the others keep their index.
    #[wasm_bindgen(js_name = removeTree)]
    pub fn remove_tree(&self, tree_id: u32) -> std::result::Result<(), JsValue> {
        let mut live = self.borrow()?;
        live.forest.remove_tree(tree_id as usize).map_err(js_val)
    }
}

/// The browser's own handles of `textures`.
fn handles(textures: Option<[&wgpu::Texture; 2]>) -> js_sys::Array {
    let textures = textures.into_iter().flatten();
    textures
        .filter_map(|texture| texture.as_webgpu())
        .map(|texture| texture.unchecked_ref::<JsValue>().clone())
        .collect()
}
