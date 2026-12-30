//! A tree growing for the page (fn-270 R6, R7; fn-353 R1; fn-387 R2):
//! the page begins a family's growth, advances it incrementally year by year,
//! and draws it at any age within its last year (with true within-year shoot
//! elongation, leaf expansion, autumn colouring, and deciduous leaf fall),
//! through `telperion_core::mesh::GrowthSession` on the page's main thread.
use super::*;
use crate::{
    forest::wire::{PacketBytes, Reader, PIECE},
    studio_wire::read_studio_packet,
};
use telperion_core::mesh::GrowthSession;

/// A family's tree growing, held by the page between calls.
#[wasm_bindgen]
pub struct WebGrowth {
    pub(super) session: GrowthSession,
}

#[wasm_bindgen]
impl WebGrowth {
    /// The whole age the tree is seen at as it stands.
    pub fn committed(&self) -> u32 {
        self.session.age()
    }

    /// The most years it grows: the family's age.
    pub fn horizon(&self) -> u32 {
        self.session.horizon()
    }
}

#[wasm_bindgen]
impl WebRenderer {
    /// The family's tree before its first year, to grow to at most its
    /// age, as a handle the page holds (`WebGrowth`). Rejects by name for a
    /// family the core cannot grow; the tree drawn now stays.
    #[wasm_bindgen(js_name = beginGrowth)]
    pub fn begin_growth(&self, family: &str) -> std::result::Result<WebGrowth, JsError> {
        let family = parsed(family)?;
        let session = GrowthSession::begin(family).map_err(core_error)?;
        Ok(WebGrowth { session })
    }

    /// `growth` grown on to the tree that stands at `age`: a year is grown when
    /// its buds open. The tree drawn now stays on the canvas. Returns the whole
    /// age it is seen at. An age past the horizon, a
    /// year or more back, or not finite is refused by name before anything moves.
    #[wasm_bindgen(js_name = growTo)]
    pub fn grow_to(&self, growth: &mut WebGrowth, age: f64) -> std::result::Result<u32, JsError> {
        growth.session.grow_to(age).map_err(core_error)?;
        Ok(growth.session.age())
    }

    /// `growth` drawn as it stands at `at`, dressed and put
    /// on the canvas in place of the tree there, with its shoots, leaves, and
    /// autumn colouring unfolded to `at`; returns what went up as `setTree`
    /// does. A draw refused by name leaves the canvas as it was, a pair on it
    /// too. One that goes up is the way back from a pair, as `setTree` is: a
    /// tree grown through a scene has no other way onto the canvas.
    #[wasm_bindgen(js_name = drawGrowth)]
    pub fn draw_growth(
        &self,
        growth: &mut WebGrowth,
        at: f64,
    ) -> std::result::Result<String, JsError> {
        let colouring = growth.session.seasonal_tint(at).map_err(core_error)?;
        let mesh = growth.session.drawn(at).map_err(core_error)?;
        let mut live = self.borrow()?;
        let submitted = live.renderer.submit(&mesh).map_err(js_error)?;
        live.release_peer();
        live.renderer.set_family(growth.session.family());
        live.renderer.set_colouring(colouring);
        live.redraw.ask();
        Ok(submitted_json(&submitted))
    }

    /// `growth` drawn at `at` for continuous multi-year `grow in` time-lapse
    /// playback: smoothly elongates the newest year's shoots while keeping
    /// existing foliage lush (zero winter/budburst canopy blinking).
    #[wasm_bindgen(js_name = drawUnfolding)]
    pub fn draw_unfolding(
        &self,
        growth: &mut WebGrowth,
        at: f64,
    ) -> std::result::Result<String, JsError> {
        growth.session.unfold_to(at).map_err(core_error)?;
        let mesh = growth.session.drawn_growth(at).map_err(core_error)?;
        let mut live = self.borrow()?;
        let submitted = live.renderer.submit(&mesh).map_err(js_error)?;
        live.release_peer();
        live.renderer.set_family(growth.session.family());
        live.renderer.set_colouring(0.0);
        live.redraw.ask();
        Ok(submitted_json(&submitted))
    }

    /// Compiles in the background what `family`'s tree will be drawn through,
    /// while it still grows. Changes nothing on the canvas.
    pub fn expect(&self, family: &str) -> std::result::Result<(), JsError> {
        self.borrow()?.expect(&parsed(family)?);
        Ok(())
    }
    /// Uploads a pre-packed `STP1` Studio worker packet onto the GPU without
    /// running CPU growth, mass grid binning, or wind spatial mapping on the
    /// render thread.
    #[wasm_bindgen(js_name = submitStudio)]
    pub fn submit_studio(
        &self,
        family: &str,
        packet: js_sys::Uint8Array,
    ) -> std::result::Result<String, JsError> {
        let family = parsed(family)?;
        // Read from the page's own memory: here it would stand beside its tree.
        let packet = PacketBytes::Page(packet);
        let decoded = read_studio_packet(&mut Reader::pieces(&packet, PIECE)).map_err(js_error)?;
        let mut live = self.borrow()?;
        let submitted = live.renderer.submit_studio(&decoded).map_err(js_error)?;
        live.release_peer();
        live.renderer.set_family(&family);
        live.renderer.set_colouring(decoded.colouring);
        live.redraw.ask();
        Ok(submitted_json(&submitted))
    }
}

/// The parameters as the page sent them, parsed.
pub(super) fn parsed(family: &str) -> std::result::Result<telperion_core::Family, JsError> {
    let value = serde_json::from_str(family)
        .map_err(|e| JsError::new(&format!("the parameters are not JSON: {e}")))?;
    params::parse(&value).map_err(|e| js_error(e.into()))
}

/// The core's refusal in the renderer's words.
pub(super) fn core_error(error: telperion_core::Error) -> JsError {
    js_error(error.into())
}
