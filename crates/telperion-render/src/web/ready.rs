//! What the next frame draws through, compiled while the last one stays up.
//! The browser compiles in the background and side by side, so a page asks
//! for a frame's programs together and draws it once they are all there: the
//! empty room first, then the tree that went up.
use super::{compile_programs, Live};
use crate::Place;
use std::{cell::OnceCell, rc::Rc};
use wasm_bindgen::JsError;

/// One variant of the wood's surfacing programs, once something asked for it.
pub(super) type Compilation = Option<Rc<OnceCell<crate::Result<()>>>>;

/// The surfacing variant nearly every grown tree takes: branch seats, and no
/// burls.
const GROWN: usize = 1;

impl Live {
    /// Whether every program the next frame draws through is there; asks for
    /// the ones that are not.
    pub(super) fn programs_ready(&mut self) -> Result<bool, JsError> {
        let mut surfacing = [false; 3];
        for curve in self.trees().filter_map(|tree| tree.wood.curve()) {
            surfacing[usize::from(curve.sites) + usize::from(curve.burls)] = true;
        }
        let mut ready = true;
        for variant in (0..3).filter(|&variant| surfacing[variant]) {
            ready &= self.surfacing_ready(variant)?;
        }
        let mut asks = vec![(&self.renderer, Place::Solo)];
        if let Some(peer) = &self.peer {
            asks = vec![
                (&self.renderer, Place::First),
                (&peer.renderer, Place::Last),
            ];
        }
        for (tree, place) in asks {
            ready &= crate::later::ready(&tree.needs(place)).map_err(super::js_error)?;
        }
        Ok(ready)
    }

    /// Asks for what `family`'s tree will be drawn through while it grows.
    /// Nothing waits for it: a program refused here is named by the frame
    /// that needs it.
    pub(super) fn expect(&mut self, family: &telperion_core::Family) {
        let _ = self.surfacing_ready(GROWN);
        let _ = crate::later::ready(&self.renderer.expected(family));
    }

    fn surfacing_ready(&mut self, variant: usize) -> Result<bool, JsError> {
        let compiled = self.surfacing[variant].get_or_insert_with(|| {
            let gpu = self.renderer.gpu().clone();
            let cell = Rc::new(OnceCell::new());
            let pending = cell.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = pending.set(compile_programs(&gpu, variant > 0, variant > 1).await);
            });
            cell
        });
        match compiled.get() {
            None => Ok(false),
            Some(Ok(())) => Ok(true),
            Some(Err(error)) => Err(JsError::new(&error.to_string())),
        }
    }
}
