//! A fixed pair shown on a shared clock. No single-tree editing session.
use super::*;

/// Two uploaded trees sharing one canvas, depth buffer and device.
#[wasm_bindgen]
pub struct WebPair {
    live: Live,
}

#[wasm_bindgen]
impl WebPair {
    pub async fn create(
        canvas: HtmlCanvasElement,
        left: String,
        right: String,
        scene: String,
    ) -> std::result::Result<WebPair, JsError> {
        let mut live = Live::new(canvas).await.map_err(js_error)?;
        compile_programs(live.renderer.gpu())
            .await
            .map_err(js_error)?;
        let scene = SceneRow::parse(&scene).map_err(js_error)?;
        let mut second = Renderer::new(live.renderer.gpu().clone(), live.renderer.colour_format());
        second.set_figure(false);
        for (r, wire) in [(&mut live.renderer, left), (&mut second, right)] {
            let f = growing::parsed(&wire)?;
            let tree = mesh::drawn(&f).map_err(|e| js_error(e.into()))?;
            r.submit(&tree).map_err(js_error)?;
            r.set_family(&f);
            r.set_scene(scene);
        }
        live.companion = Some(second);
        Ok(Self { live })
    }

    pub fn frame(
        &mut self,
        width: u32,
        height: u32,
        seconds: f64,
    ) -> std::result::Result<(), JsError> {
        use std::sync::atomic::Ordering;
        let live = &mut self.live;
        if let Some(lost) = live.renderer.gpu().lost() {
            return Err(js_error(lost));
        }
        if live.drawing.load(Ordering::Relaxed) {
            return Ok(());
        }
        live.resize(width, height);
        for tree in [&mut live.renderer, live.companion.as_mut().unwrap()] {
            if let Some(error) = tree.frame_error() {
                return Err(JsError::new(&error));
            }
            tree.set_time(seconds);
        }
        live.draw(None).map_err(js_error)?;
        live.drawing.store(true, Ordering::Relaxed);
        let drawing = live.drawing.clone();
        live.renderer
            .gpu()
            .queue
            .on_submitted_work_done(move || drawing.store(false, Ordering::Relaxed));
        Ok(())
    }
}
