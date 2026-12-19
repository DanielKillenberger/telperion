//! Two trees on the one canvas (studio-two-trees-live-view): the second on a
//! renderer of its own, on the device, the surface, the camera and the frame
//! loop the first already has, and the clock a page holds, plays and seeks
//! their light at. No second canvas and no second device.
use super::*;

/// The second tree of a pair, and what the single tree gets back when it goes.
pub(super) struct Peer {
    pub(super) renderer: Renderer,
    /// Where it stands from the first, fixed when the pair went up: an orbit
    /// moves the camera round two trees that stay where they are.
    pub(super) offset: Vec3,
    /// The view the single tree was looked at in, put back when the pair goes.
    view: View,
    /// Whether the single tree showed its scale figure, put back when the pair goes.
    pub(super) figure: bool,
    /// The camera it was looked at with. Its planes are solved from that
    /// subject, and a pair's would cut a leaf looked at from centimetres away.
    camera: Camera,
}

impl Live {
    /// The trees on the canvas: one, or a pair's two.
    pub(super) fn trees(&mut self) -> impl Iterator<Item = &mut Renderer> {
        let peer = self.peer.as_mut().map(|peer| &mut peer.renderer);
        std::iter::once(&mut self.renderer).chain(peer)
    }

    /// Refuses by name a call that would move or measure one tree of a pair.
    pub(super) fn single(&self, what: &str) -> std::result::Result<(), JsError> {
        match self.peer {
            Some(_) => Err(JsError::new(&format!(
                "{what} belongs to one tree, and a pair is on the canvas: set a tree first"
            ))),
            None => Ok(()),
        }
    }

    /// Lets a pair's second tree go, device memory and all. The canvas is one
    /// tree's again: in the view it was looked at in, beside its scale figure,
    /// its light on the page's own clock.
    pub(super) fn release_peer(&mut self) {
        if let Some(peer) = self.peer.take() {
            self.renderer.lod.reframe();
            self.renderer.set_view(peer.view);
            self.renderer.set_figure(peer.figure);
            self.camera = peer.camera;
            self.clock = Clock::Automatic;
        }
    }
}

#[wasm_bindgen]
impl WebRenderer {
    /// Generates both families' trees and stands them on the canvas side by
    /// side, the first on the left, under the scene that is up; returns what
    /// went up of each. Both are read before anything is generated, and the
    /// second goes up on a renderer of its own before the first replaces the
    /// tree that is up, so a family the generator or the device refuses
    /// leaves the canvas, one tree or an earlier pair, exactly as it was.
    #[wasm_bindgen(js_name = setPair)]
    pub fn set_pair(&self, first: &str, second: &str) -> std::result::Result<String, JsError> {
        let (first, second) = (growing::parsed(first)?, growing::parsed(second)?);
        let mut live = self.borrow()?;
        let live = &mut *live;
        let gpu = live.renderer.gpu().clone();
        let mut renderer = Renderer::new(gpu, live.renderer.colour_format());
        renderer.set_diagnostic_mode(live.renderer.scene.diagnostic);
        renderer.set_lod_frozen(live.renderer.lod.frozen);
        let right = upload(&mut renderer, &second).map_err(js_error)?;
        let left = upload(&mut live.renderer, &first).map_err(js_error)?;
        // A pair is drawn whole under one sky, with no person for scale:
        // the two trees are each other's.
        let (view, figure, camera) = match &live.peer {
            Some(peer) => (peer.view, peer.figure, peer.camera),
            None => (live.renderer.view(), live.renderer.figure(), live.camera),
        };
        // The pair has a new subject and frame. Both halves take the same first pose.
        live.renderer.lod.reframe();
        live.renderer.set_view(View::Whole);
        live.renderer.set_figure(false);
        renderer.set_figure(false);
        renderer.set_scene(*live.renderer.scene());
        renderer.set_wind_field(live.renderer.shadow.grid.enabled());
        live.peer = Some(Peer {
            renderer,
            offset: pair_offset(left.bounds, right.bounds),
            view,
            figure,
            camera,
        });
        live.redraw.ask();
        Ok(
            json!({ "first": submitted_value(&left), "second": submitted_value(&right) })
                .to_string(),
        )
    }

    /// Holds the light's and the dew's time at `seconds` and draws it, on
    /// every tree that is up, until the page states another or hands the
    /// clock back (`useAutomaticTime`, or `setTree` over a pair). Any finite
    /// time can be sought, earlier or later; wind keeps moving on its own.
    #[wasm_bindgen(js_name = setTime)]
    pub fn set_time(&self, seconds: f64) -> std::result::Result<(), JsError> {
        if !seconds.is_finite() {
            return Err(JsError::new(&format!(
                "presentation time wants finite seconds, not {seconds}"
            )));
        }
        let mut live = self.borrow()?;
        if live.clock != Clock::Controlled(seconds) {
            live.clock = Clock::Controlled(seconds);
            live.redraw.ask();
        }
        Ok(())
    }

    /// Hands the light's time back to the page's own clock.
    #[wasm_bindgen(js_name = useAutomaticTime)]
    pub fn use_automatic_time(&self) -> std::result::Result<(), JsError> {
        let mut live = self.borrow()?;
        live.clock = Clock::Automatic;
        live.redraw.ask();
        Ok(())
    }
}
