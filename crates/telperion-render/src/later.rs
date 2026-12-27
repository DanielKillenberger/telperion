//! Programs made when a frame first needs them. A renderer states some
//! seventy; one tree in one view draws through about thirty. Making all of
//! them up front kept a first visit waiting 16 s, most of it one after
//! another on the browser's device process. Here a program is only stated:
//! natively it is made where it is first set. A page asks the browser for the
//! ones its next frame needs (`Needs`), in the background (`programs::ask`),
//! and draws that frame when they are there.
use std::{
    ops::Deref,
    sync::{Arc, LazyLock, OnceLock},
};

use crate::Gpu;

/// A value made at its first use. Browser devices, unlike native ones, are
/// bound to the page's thread.
#[cfg(target_arch = "wasm32")]
pub(crate) type OnDemand<T> = LazyLock<T, Box<dyn FnOnce() -> T>>;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type OnDemand<T> = LazyLock<T, Box<dyn FnOnce() -> T + Send + Sync>>;

/// A shader several programs share, handed to the device with the first.
#[derive(Clone)]
pub(crate) struct Module(Arc<OnDemand<wgpu::ShaderModule>>);

impl Module {
    pub(crate) fn new(gpu: &Gpu, label: &'static str, source: fn() -> String) -> Self {
        let gpu = gpu.clone();
        Self::from(move || crate::shaders::module(&gpu, label, source()))
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn from(make: impl FnOnce() -> wgpu::ShaderModule + 'static) -> Self {
        Self(Arc::new(LazyLock::new(Box::new(make))))
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn from(make: impl FnOnce() -> wgpu::ShaderModule + Send + Sync + 'static) -> Self {
        Self(Arc::new(LazyLock::new(Box::new(make))))
    }
}

impl Deref for Module {
    type Target = wgpu::ShaderModule;
    fn deref(&self) -> &wgpu::ShaderModule {
        &self.0
    }
}

/// The two kinds of program, and how a device makes one from its statement.
pub(crate) trait Kind: Sized + 'static {
    type Stated<'a>;
    fn make(device: &wgpu::Device, stated: &Self::Stated<'_>) -> Self;
    #[cfg(target_arch = "wasm32")]
    fn ask(device: &wgpu::Device, stated: &Self::Stated<'_>) -> Asked<Self>;
}

#[cfg(target_arch = "wasm32")]
type Asked<P> =
    std::pin::Pin<Box<dyn std::future::Future<Output = std::result::Result<P, wgpu::Error>>>>;

impl Kind for wgpu::RenderPipeline {
    type Stated<'a> = wgpu::RenderPipelineDescriptor<'a>;
    fn make(device: &wgpu::Device, stated: &Self::Stated<'_>) -> Self {
        device.create_render_pipeline(stated)
    }
    #[cfg(target_arch = "wasm32")]
    fn ask(device: &wgpu::Device, stated: &Self::Stated<'_>) -> Asked<Self> {
        Box::pin(device.create_render_pipeline_async(stated))
    }
}

impl Kind for wgpu::ComputePipeline {
    type Stated<'a> = wgpu::ComputePipelineDescriptor<'a>;
    fn make(device: &wgpu::Device, stated: &Self::Stated<'_>) -> Self {
        device.create_compute_pipeline(stated)
    }
    #[cfg(target_arch = "wasm32")]
    fn ask(device: &wgpu::Device, stated: &Self::Stated<'_>) -> Asked<Self> {
        Box::pin(device.create_compute_pipeline_async(stated))
    }
}

type Told<'a, P> = &'a mut dyn FnMut(&<P as Kind>::Stated<'_>);
#[cfg(target_arch = "wasm32")]
type State<P> = Box<dyn Fn(Told<'_, P>)>;
#[cfg(not(target_arch = "wasm32"))]
type State<P> = Box<dyn Fn(Told<'_, P>) + Send + Sync>;

/// One program, stated now and made later, shared by its clones. Setting it
/// in a pass makes it there if nothing made it before.
pub(crate) struct Later<P: Kind>(Arc<Stated<P>>);

struct Stated<P: Kind> {
    gpu: Gpu,
    label: &'static str,
    /// Tells its descriptor to whoever makes it.
    state: State<P>,
    made: OnceLock<P>,
    /// Set once the browser was asked: to its refusal, if it refused.
    #[cfg(target_arch = "wasm32")]
    asked: OnceLock<std::rc::Rc<OnceLock<String>>>,
}

impl<P: Kind> Clone for Later<P> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl Later<wgpu::RenderPipeline> {
    pub(crate) fn render(
        gpu: &Gpu,
        label: &'static str,
        state: State<wgpu::RenderPipeline>,
    ) -> Self {
        Self::new(gpu, label, state)
    }
}

impl Later<wgpu::ComputePipeline> {
    pub(crate) fn compute(
        gpu: &Gpu,
        label: &'static str,
        state: State<wgpu::ComputePipeline>,
    ) -> Self {
        Self::new(gpu, label, state)
    }

    /// `entry` of `module`, under `layout` or the one its shader states.
    pub(crate) fn entry(
        gpu: &Gpu,
        label: &'static str,
        layout: Option<wgpu::PipelineLayout>,
        module: &Module,
        entry: &'static str,
    ) -> Self {
        let module = module.clone();
        Self::compute(
            gpu,
            label,
            Box::new(move |told| {
                told(&wgpu::ComputePipelineDescriptor {
                    label: Some(label),
                    layout: layout.as_ref(),
                    module: &module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    cache: None,
                })
            }),
        )
    }
}

#[cfg(target_arch = "wasm32")]
impl<P: Kind> Stated<P> {
    /// Asks the browser for it now; what is returned fills it in, or says
    /// why the browser refused.
    fn ask(self: Arc<Self>) -> impl std::future::Future<Output = std::result::Result<(), String>> {
        let mut asked = None;
        (self.state)(&mut |stated| asked = Some(P::ask(&self.gpu.device, stated)));
        let asked = asked.expect("a program states itself");
        async move {
            let made = asked.await.map_err(crate::programs::rejection)?;
            let _ = self.made.set(made);
            Ok(())
        }
    }
}

impl<P: Kind> Later<P> {
    fn new(gpu: &Gpu, label: &'static str, state: State<P>) -> Self {
        let later = Self(Arc::new(Stated {
            gpu: gpu.clone(),
            label,
            state,
            made: OnceLock::new(),
            #[cfg(target_arch = "wasm32")]
            asked: OnceLock::new(),
        }));
        if gpu.up_front {
            #[cfg(not(target_arch = "wasm32"))]
            later.get();
            #[cfg(target_arch = "wasm32")]
            {
                let stated = later.0.clone();
                crate::programs::request(gpu, label, move || stated.ask());
            }
        }
        later
    }

    fn get(&self) -> &P {
        self.0.made.get_or_init(|| {
            #[cfg(test)]
            self.0.gpu.made.lock().unwrap().insert(self.program());
            let mut made = None;
            (self.0.state)(&mut |stated| made = Some(P::make(&self.0.gpu.device, stated)));
            made.unwrap_or_else(|| panic!("{} states itself", self.0.label))
        })
    }
}

impl<P: Kind> Deref for Later<P> {
    type Target = P;
    fn deref(&self) -> &P {
        self.get()
    }
}

/// What a frame draws through, whichever kind it is.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) trait Needed {
    /// Its name, and which of that name it is.
    #[cfg(test)]
    fn program(&self) -> (&'static str, usize);
    /// Whether it is made; asks the browser for it, in the background, where
    /// nothing did yet. A program the browser refused is an error by name.
    #[cfg(target_arch = "wasm32")]
    fn ready(&self) -> crate::Result<bool>;
}

#[cfg(any(test, target_arch = "wasm32"))]
impl<P: Kind> Needed for Later<P> {
    #[cfg(test)]
    fn program(&self) -> (&'static str, usize) {
        (self.0.label, Arc::as_ptr(&self.0) as usize)
    }

    #[cfg(target_arch = "wasm32")]
    fn ready(&self) -> crate::Result<bool> {
        if self.0.made.get().is_some() {
            return Ok(true);
        }
        let refusal = self.0.asked.get_or_init(|| {
            let refusal = std::rc::Rc::<OnceLock<String>>::default();
            let (stated, told) = (self.0.clone(), refusal.clone());
            crate::programs::ask(&self.0.gpu, move || {
                let asked = stated.ask();
                wasm_bindgen_futures::spawn_local(async move {
                    if let Err(reason) = asked.await {
                        let _ = told.set(reason);
                    }
                });
            });
            refusal
        });
        match refusal.get() {
            Some(reason) => Err(crate::RenderError::ProgramRefused {
                program: self.0.label.into(),
                reason: reason.clone(),
            }),
            None => Ok(false),
        }
    }
}

/// The programs a frame draws through, as each part of it lists its own.
#[cfg(any(test, target_arch = "wasm32"))]
pub(crate) type Needs<'a> = Vec<&'a dyn Needed>;

/// Whether every one of `needs` is made, each asked for where none did yet.
#[cfg(target_arch = "wasm32")]
pub(crate) fn ready(needs: &Needs<'_>) -> crate::Result<bool> {
    let mut all = true;
    for need in needs {
        all &= need.ready()?;
    }
    Ok(all)
}

#[cfg(test)]
mod tests;
