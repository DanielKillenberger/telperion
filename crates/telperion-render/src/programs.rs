//! The GPU programs a pass dispatches (fn-243), and how a browser is asked
//! for any program. Natively a pipeline is made where it is asked for. A
//! browser compiles it in the background instead: Chrome makes a synchronous
//! pipeline on its GPU process's main thread, which every tab and window
//! draws through, and where its watchdog ended the process 19 s into the
//! first cold build (fn-243 R1).
//!
//! The background is not all of it. A shader is read on that same thread,
//! and nothing asynchronous exists for it, so a page that hands over its
//! shaders together holds every window until the last is read. So a page
//! asks for one program at a time and hands over the next once the device
//! answered (`ask`); what it has asked for compiles side by side, through
//! the forked wgpu's `create_*_pipeline_async` (docs/wgpu-fork.md), and
//! `ready` settles it before anything draws through it.
use crate::{later::Module, Gpu};
#[cfg(any(test, target_arch = "wasm32"))]
use crate::{RenderError, Result};
#[cfg(any(test, target_arch = "wasm32"))]
use std::future::Future;

/// One compute pipeline. Natively it is made at once; in a browser it is
/// filled when `ready` settles it.
pub(crate) struct Program {
    #[cfg(not(target_arch = "wasm32"))]
    made: wgpu::ComputePipeline,
    #[cfg(target_arch = "wasm32")]
    made: std::rc::Rc<std::cell::OnceCell<wgpu::ComputePipeline>>,
}

impl Program {
    /// `entry` of `module`, under the layout its shader states.
    pub fn make(gpu: &Gpu, module: &Module, entry: &'static str) -> Self {
        // Natively a refusal is caught by scopes of its own, not by wgpu's
        // uncaptured-error handler, which panics; the frame that
        // dispatches the refused pipeline fails by its own scopes.
        #[cfg(not(target_arch = "wasm32"))]
        {
            let validation = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
            let memory = gpu.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
            let made = gpu.device.create_compute_pipeline(&stated(module, entry));
            drop(pollster::block_on(memory.pop()));
            drop(pollster::block_on(validation.pop()));
            Self { made }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let made = std::rc::Rc::<std::cell::OnceCell<_>>::default();
            let (slot, module, device) = (made.clone(), module.clone(), gpu.device.clone());
            request(gpu, entry, move || {
                let asked = device.create_compute_pipeline_async(&stated(&module, entry));
                async move {
                    let _ = slot.set(asked.await.map_err(rejection)?);
                    Ok(())
                }
            });
            Self { made }
        }
    }

    /// The pipeline, where it is compiled: always natively, in a browser
    /// once `ready` settled it.
    pub fn compiled(&self) -> Option<&wgpu::ComputePipeline> {
        #[cfg(not(target_arch = "wasm32"))]
        return Some(&self.made);
        #[cfg(target_arch = "wasm32")]
        self.made.get()
    }
}

fn stated<'a>(module: &'a Module, entry: &'static str) -> wgpu::ComputePipelineDescriptor<'a> {
    wgpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: None,
        module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    }
}

/// The programs the browser is compiling, by name, each resolving once
/// its pipeline is filled in.
#[cfg(target_arch = "wasm32")]
pub(crate) type Pending = std::cell::RefCell<
    Vec<(
        String,
        std::pin::Pin<Box<dyn Future<Output = std::result::Result<(), String>>>>,
    )>,
>;

/// What a device is still to be asked for, first come first served.
#[cfg(target_arch = "wasm32")]
#[derive(Default)]
pub(crate) struct Asks {
    waiting: std::cell::RefCell<std::collections::VecDeque<Box<dyn FnOnce()>>>,
    asking: std::cell::Cell<bool>,
}

/// Runs `next`, which hands the device one program and at most the shader it
/// is of, once the device has answered for everything asked before it.
/// Between two of them the browser's other work on that thread has its turn.
#[cfg(target_arch = "wasm32")]
pub(crate) fn ask(gpu: &Gpu, next: impl FnOnce() + 'static) {
    gpu.asks.waiting.borrow_mut().push_back(Box::new(next));
    if gpu.asks.asking.replace(true) {
        return;
    }
    let gpu = gpu.clone();
    wasm_bindgen_futures::spawn_local(async move {
        loop {
            let next = gpu.asks.waiting.borrow_mut().pop_front();
            let Some(next) = next else { break };
            // The scope is the question the device answers. An error it
            // catches is a shader's, which its program is refused for by
            // name.
            let scope = gpu.device.push_error_scope(wgpu::ErrorFilter::Validation);
            next();
            drop(scope.pop().await);
        }
        gpu.asks.asking.set(false);
    });
}

/// `ask` for the program `name`, which `ready` then waits for.
#[cfg(target_arch = "wasm32")]
pub(crate) fn request<F>(gpu: &Gpu, name: &str, asked: impl FnOnce() -> F + 'static)
where
    F: Future<Output = std::result::Result<(), String>> + 'static,
{
    let (answer, answered) = futures_channel::oneshot::channel();
    ask(gpu, move || {
        let compiled = asked();
        wasm_bindgen_futures::spawn_local(async move { drop(answer.send(compiled.await)) });
    });
    gpu.programs.borrow_mut().push((
        name.to_string(),
        Box::pin(async move {
            answered
                .await
                .unwrap_or_else(|_| Err("internal: it was never asked for".into()))
        }),
    ));
}

/// A refused compile as `ProgramRefused` states it: the browser's reason
/// and its message, `validation: …` or `internal: …`.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) fn rejection(error: wgpu::Error) -> String {
    match error {
        wgpu::Error::Validation { description, .. } => format!("validation: {description}"),
        wgpu::Error::Internal { description, .. } => format!("internal: {description}"),
        wgpu::Error::OutOfMemory { .. } => error.to_string(),
    }
}

/// Every program the browser was asked for so far, settled: each compile
/// awaited, all of them asked for by then or soon after.
#[cfg(target_arch = "wasm32")]
pub(crate) async fn ready(gpu: &Gpu) -> Result<()> {
    let pending = std::mem::take(&mut *gpu.programs.borrow_mut());
    settle(pending, || gpu.lost()).await
}

/// Each compile awaited in turn. A device lost meanwhile is the error
/// reported, by name, whatever the compile said; otherwise the first
/// program the browser refused is, and nothing after it is awaited.
#[cfg(any(test, target_arch = "wasm32"))]
async fn settle<F>(pending: Vec<(String, F)>, lost: impl Fn() -> Option<RenderError>) -> Result<()>
where
    F: Future<Output = std::result::Result<(), String>>,
{
    for (program, compile) in pending {
        let compiled = compile.await;
        if let Some(lost) = lost() {
            return Err(lost);
        }
        compiled.map_err(|reason| RenderError::ProgramRefused { program, reason })?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
