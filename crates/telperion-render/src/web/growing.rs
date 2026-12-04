//! A tree growing for the page (fn-270 R6, R7; fn-353 R1): the page begins
//! a family's growth, grows it on to an age and draws it at an age within
//! its last year, through the closed-loop grower (`telperion_core::mesh::drawn`),
//! on the page's main thread. The growth state crosses the binding as a handle
//! the page holds (`WebGrowth`); a draw dresses the tree as `mesh::drawn` does
//! and puts it up through `Renderer::submit`, the tree drawn before staying on
//! the canvas until it does.
use super::*;
use telperion_core::mesh::TreeMesh;

/// A family's tree growing, held by the page between calls.
#[wasm_bindgen]
pub struct WebGrowth {
    family: telperion_core::Family,
    committed: u32,
    horizon: u32,
    cached: Option<(u32, TreeMesh)>,
}

#[wasm_bindgen]
impl WebGrowth {
    /// The whole years grown.
    pub fn committed(&self) -> u32 {
        self.committed
    }

    /// The most years it grows: the family's age.
    pub fn horizon(&self) -> u32 {
        self.horizon
    }
}

/// Seasonal leaf colouring share for a draw at `at` years: full-year draws match
/// `setTree` (`1.0`); within-year steps ramp smoothly from green through autumn.
fn year_colouring(at: f64) -> f64 {
    let frac = at - at.floor();
    if frac == 0.0 {
        1.0
    } else {
        ((frac - 0.55) / 0.35).clamp(0.0, 1.0)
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
        family.validate().map_err(core_error)?;
        let age = family.age;
        if !age.is_finite() || age.fract() != 0.0 || age < 1.0 || age > f64::from(u32::MAX) {
            return Err(core_error(telperion_core::Error::InvalidValue {
                field: "age",
                value: format!("{age}"),
            }));
        }
        Ok(WebGrowth {
            family,
            committed: 0,
            horizon: age as u32,
            cached: None,
        })
    }

    /// `growth` grown on to `age` years; the tree drawn now stays on the
    /// canvas. Returns the whole years grown. An age past the horizon, a
    /// year or more back, or not finite is refused by name before anything
    /// moves.
    #[wasm_bindgen(js_name = growTo)]
    pub fn grow_to(&self, growth: &mut WebGrowth, age: f64) -> std::result::Result<u32, JsError> {
        let floor = f64::from(growth.committed.saturating_sub(1));
        if !age.is_finite() || age <= 0.0 || age < floor || age > f64::from(growth.horizon) {
            return Err(core_error(telperion_core::Error::InvalidValue {
                field: "age",
                value: format!("{age}"),
            }));
        }
        let target = age.ceil() as u32;
        if target > growth.committed {
            growth.committed = target;
        }
        Ok(growth.committed)
    }

    /// `growth` drawn at `at`, within its last year grown, dressed and put
    /// on the canvas in place of the tree there, with its leaves coloured
    /// as far as `at` has turned them; returns what went up as `setTree`
    /// does. A draw refused by name leaves the tree on the canvas.
    #[wasm_bindgen(js_name = drawGrowth)]
    pub fn draw_growth(
        &self,
        growth: &mut WebGrowth,
        at: f64,
    ) -> std::result::Result<String, JsError> {
        let committed = growth.committed;
        if committed == 0
            || !at.is_finite()
            || at <= f64::from(committed - 1)
            || at > f64::from(committed)
        {
            return Err(core_error(telperion_core::Error::InvalidValue {
                field: "age",
                value: format!("{at}"),
            }));
        }
        let year = at.ceil().max(1.0) as u32;
        let mut family_at = growth.family.clone();
        family_at.age = f64::from(year);
        let needs_build = growth.cached.as_ref().map(|(y, _)| *y) != Some(year);
        if needs_build {
            let mesh = telperion_core::mesh::drawn(&family_at).map_err(core_error)?;
            growth.cached = Some((year, mesh));
        }
        let mesh = &growth.cached.as_ref().expect("cached mesh").1;
        let colouring = year_colouring(at);
        let mut live = self.borrow()?;
        let submitted = live.renderer.submit(mesh).map_err(js_error)?;
        live.renderer.set_family(&family_at);
        live.renderer.set_colouring(colouring);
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
fn core_error(error: telperion_core::Error) -> JsError {
    js_error(error.into())
}
