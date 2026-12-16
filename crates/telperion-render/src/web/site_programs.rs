//! The first active tree may arrive long after renderer startup. Keep the
//! previous canvas visible until the browser has settled the site pipelines.
use super::{compile_programs, Live};
use std::{cell::OnceCell, rc::Rc};
use wasm_bindgen::JsError;

pub(super) type Compilation = Option<Rc<OnceCell<crate::Result<()>>>>;

impl Live {
    pub(super) fn wood_ready(&mut self) -> Result<bool, JsError> {
        if !self
            .trees()
            .any(|tree| tree.wood.curve().is_some_and(|c| c.sites))
        {
            return Ok(true);
        }
        let result = self.site_programs.get_or_insert_with(|| {
            let gpu = self.renderer.gpu().clone();
            let cell = Rc::new(OnceCell::new());
            let pending = cell.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let _ = pending.set(compile_programs(&gpu, true).await);
            });
            cell
        });
        match result.get() {
            None => Ok(false),
            Some(Ok(())) => Ok(true),
            Some(Err(error)) => Err(JsError::new(&error.to_string())),
        }
    }
}
