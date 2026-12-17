//! The first active tree may arrive long after renderer startup. Keep the
//! previous canvas visible until the browser has settled the site pipelines.
use super::{compile_programs, Live};
use std::{cell::OnceCell, rc::Rc};
use wasm_bindgen::JsError;

pub(super) type Compilation = Option<Rc<OnceCell<crate::Result<()>>>>;

impl Live {
    pub(super) fn wood_ready(&mut self) -> Result<bool, JsError> {
        let mut required = [false; 2];
        for curve in self
            .trees()
            .filter_map(|tree| tree.wood.curve())
            .filter(|c| c.sites)
        {
            required[curve.burls as usize] = true;
        }
        for (i, needed) in required.into_iter().enumerate() {
            if !needed {
                continue;
            }
            let result = self.site_programs[i].get_or_insert_with(|| {
                let gpu = self.renderer.gpu().clone();
                let cell = Rc::new(OnceCell::new());
                let pending = cell.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let _ = pending.set(compile_programs(&gpu, true, i == 1).await);
                });
                cell
            });
            match result.get() {
                None => return Ok(false),
                Some(Ok(())) => (),
                Some(Err(error)) => return Err(JsError::new(&error.to_string())),
            }
        }
        Ok(true)
    }
}
