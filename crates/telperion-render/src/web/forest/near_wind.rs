//! The near trees' sway, stepped on a worker's thread: `WebForestRenderer`
//! asks and draws, `WebNearWind` in the worker answers.
use wasm_bindgen::prelude::*;

use super::{js_val, WebForestRenderer};
use crate::NearWindSolvers;

#[wasm_bindgen]
impl WebForestRenderer {
    /// From here on the sway of each tree that comes near is stepped where
    /// `nearWindRequest`'s bytes are answered (`WebNearWind`).
    #[wasm_bindgen(js_name = sendNearWindAway)]
    pub fn send_near_wind_away(&self) -> Result<(), JsValue> {
        self.borrow()?.forest.send_near_wind_away();
        Ok(())
    }

    /// What the wind's new time asks of the near trees, after `setWindTime`;
    /// nothing while an answer is out or no near tree sways.
    #[wasm_bindgen(js_name = nearWindRequest)]
    pub fn near_wind_request(&self) -> Result<Option<Box<[u8]>>, JsValue> {
        let request = self.borrow()?.forest.near_wind_request();
        let request = request.map_err(js_val)?;
        Ok(request.map(Vec::into_boxed_slice))
    }

    /// Takes the answer; the next picture draws it.
    #[wasm_bindgen(js_name = nearWindReply)]
    pub fn near_wind_reply(&self, answer: Box<[u8]>) -> Result<(), JsValue> {
        let answer = answer.into_vec();
        self.borrow()?
            .forest
            .near_wind_reply(answer)
            .map_err(js_val)
    }

    /// Whether the next picture draws each near tree at exactly the wind's
    /// time, for a still that must repeat.
    #[wasm_bindgen(js_name = nearWindSettled)]
    pub fn near_wind_settled(&self) -> Result<bool, JsValue> {
        Ok(self.borrow()?.forest.near_wind_settled())
    }
}

/// The solvers of one renderer's near trees, in a Web Worker.
#[wasm_bindgen]
#[derive(Default)]
pub struct WebNearWind {
    solvers: NearWindSolvers,
}

#[wasm_bindgen]
impl WebNearWind {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Steps every tree the request names and answers with their poses.
    pub fn answer(&mut self, request: &[u8]) -> Result<Box<[u8]>, JsValue> {
        let answer = self.solvers.answer(request).map_err(js_val)?;
        Ok(answer.into_boxed_slice())
    }
}
