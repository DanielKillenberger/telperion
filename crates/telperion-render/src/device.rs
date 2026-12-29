//! Device acquisition and the renderer's typed failures. Every condition that
//! can stop a frame before it is drawn is named here, never inferred by the caller.
use std::sync::{Arc, Mutex};

use crate::encoder::{Encoder, Recorded};

/// Why the renderer could not do what was asked. Each variant names the
/// condition and carries what a reader needs to act on it.
#[derive(Debug)]
pub enum RenderError {
    /// No WebGPU at all: no instance, or no adapter of any kind.
    WebGpuUnavailable(String),
    /// Only a software adapter was offered; drawing a tree on it is not honest.
    FallbackOnly { adapter: String },
    /// The device request was refused, naming the limit or feature that failed.
    DeviceRefused { requirement: String, detail: String },
    /// The device went away mid-render.
    DeviceLost { reason: String },
    /// The browser refused to compile a GPU program, in its own words.
    ProgramRefused { program: String, reason: String },
    /// The canvas surface could not give the frame that was asked for.
    Surface(String),
    /// A buffer this tree needs is larger than the device granted.
    Oversize {
        buffer: &'static str,
        bytes: u64,
        limit: u64,
    },
    /// The element carries more levels than selection can tally at once.
    TooManyLevels { levels: usize, limit: usize },
    /// The generator rejected the parameters.
    Generation(telperion_core::Error),
    /// The scene row states something the renderer will not draw under: a
    /// value off its range, a name the row does not have, or text that is not
    /// the row's JSON at all. Carries the words a caller shows its owner.
    Scene(String),
    /// A caller supplied an invalid non-finite or out-of-range input (such as a placement).
    InvalidInput(String),
    /// A still's wood was coarser than asked in every one of its `draws`.
    Unsettled {
        draws: u32,
        demand: [u32; 4],
        budget: [u32; 4],
    },
    /// The still could not be written where it was asked for.
    Output { path: String, message: String },
}

impl std::fmt::Display for RenderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::WebGpuUnavailable(detail) => write!(f, "WebGPU is unavailable: {detail}"),
            Self::FallbackOnly { adapter } => write!(
                f,
                "no hardware GPU adapter; the only one offered was the software fallback \"{adapter}\""
            ),
            Self::DeviceRefused {
                requirement,
                detail,
            } => write!(f, "the GPU device was refused on {requirement}: {detail}"),
            Self::DeviceLost { reason } => write!(f, "the GPU device was lost: {reason}"),
            Self::ProgramRefused { program, reason } => {
                write!(f, "the browser refused the GPU program `{program}`: {reason}")
            }
            Self::Surface(detail) => write!(f, "the canvas gave no frame: {detail}"),
            Self::Oversize {
                buffer,
                bytes,
                limit,
            } => write!(
                f,
                "the {buffer} buffer needs {bytes} bytes, above the device's limit of {limit}"
            ),
            Self::TooManyLevels { levels, limit } => write!(
                f,
                "the foliage element carries {levels} levels, more than the {limit} selection can choose between"
            ),
            Self::Generation(error) => write!(f, "the generator rejected the tree: {error}"),
            Self::Scene(detail) => write!(f, "the scene row: {detail}"),
            Self::InvalidInput(detail) => write!(f, "invalid input: {detail}"),
            Self::Unsettled {
                draws,
                demand,
                budget,
            } => write!(
                f,
                "the still's wood did not settle in {draws} draws: it asks for {demand:?} rings, \
                 vertices, tube and ribbon indices and has room for {budget:?}"
            ),
            Self::Output { path, message } => write!(f, "cannot write {path}: {message}"),
        }
    }
}

impl std::error::Error for RenderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Generation(error) => Some(error),
            _ => None,
        }
    }
}

impl From<telperion_core::Error> for RenderError {
    fn from(error: telperion_core::Error) -> Self {
        Self::Generation(error)
    }
}

pub type Result<T> = std::result::Result<T, RenderError>;

/// The platform's instance. A native process makes one and keeps it, and
/// opens no OpenGL beside it unless `WGPU_BACKEND` asks: NVIDIA's driver
/// (620.85.02) locks up, or offers no card, when threads each make and close
/// their own (`.flow/evidence/two-devices-closing-at-once-hang-the-driver/`).
fn instance() -> wgpu::Instance {
    let descriptor = wgpu::InstanceDescriptor::new_without_display_handle_from_env();
    #[cfg(target_arch = "wasm32")]
    return wgpu::Instance::new(descriptor);
    #[cfg(not(target_arch = "wasm32"))]
    {
        static INSTANCE: std::sync::OnceLock<wgpu::Instance> = std::sync::OnceLock::new();
        let backends = wgpu::Backends::from_env().unwrap_or(wgpu::Backends::PRIMARY);
        INSTANCE
            .get_or_init(|| {
                wgpu::Instance::new(wgpu::InstanceDescriptor {
                    backends,
                    ..descriptor
                })
            })
            .clone()
    }
}

/// The last hold on a native device, let go by one thread at a time. Two
/// threads closing their devices at once lock NVIDIA's driver up for good:
/// each waits on a lock the other's ending thread holds.
#[cfg(not(target_arch = "wasm32"))]
struct Closing(Option<(wgpu::Device, wgpu::Queue)>);

#[cfg(not(target_arch = "wasm32"))]
impl Drop for Closing {
    fn drop(&mut self) {
        static TURN: Mutex<()> = Mutex::new(());
        let _turn = TURN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        drop(self.0.take());
    }
}

/// A live GPU device with the adapter it came from. One per canvas, one per
/// headless render; it owns nothing about trees.
#[derive(Clone)]
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub adapter: wgpu::AdapterInfo,
    /// Whether the adapter granted timestamp queries; the timing session reads it.
    pub timestamps: bool,
    /// The adapter the device came from, kept so a surface can be asked what it
    /// prefers on it, and the instance it came from, so the canvas surface and
    /// the device are the same platform's. A canvas is the only caller.
    source: wgpu::Adapter,
    instance: wgpu::Instance,
    lost: Arc<Mutex<Option<String>>>,
    /// The owned buffers, each let go destroyed once the encoders open
    /// when it was let go have closed (`buffer::Owned`, `Encoder`).
    pub(crate) ledger: Arc<crate::buffer::Ledger>,
    /// The wood surfacing passes' programs, one lazy cache per site specialization.
    pub(crate) curve:
        Arc<[std::sync::OnceLock<Vec<crate::programs::Program>>; crate::curve::VARIANTS]>,
    /// Whether programs are made where they are stated rather than when a
    /// frame first needs them (`later.rs`): the forest's, whose trees come
    /// into view between two frames. A browser is asked for them there, and
    /// `programs::ready` waits for them.
    pub(crate) up_front: bool,
    /// The programs made so far, each by its name and its place (`later.rs`).
    #[cfg(test)]
    pub(crate) made: Arc<Mutex<std::collections::BTreeSet<(&'static str, usize)>>>,
    /// The programs the browser is compiling, until `programs::ready`.
    #[cfg(target_arch = "wasm32")]
    pub(crate) programs: std::rc::Rc<crate::programs::Pending>,
    /// What the browser is still to be asked for.
    #[cfg(target_arch = "wasm32")]
    pub(crate) asks: std::rc::Rc<crate::programs::Asks>,
    /// Declared last, so every hold above is let go before the turn is taken.
    #[cfg(not(target_arch = "wasm32"))]
    _closing: Arc<Closing>,
}

/// The canvas keeps its preferred storage format. Its view encodes the
/// shaders' linear output on write, just like the native still target.
pub(crate) fn canvas_format(config: &wgpu::SurfaceConfiguration) -> wgpu::TextureFormat {
    config.format.add_srgb_suffix()
}

impl Gpu {
    /// A frame's two error scopes, out of memory and validation.
    pub(crate) fn scopes(&self) -> [wgpu::ErrorScopeGuard; 2] {
        [
            self.device.push_error_scope(wgpu::ErrorFilter::Validation),
            self.device.push_error_scope(wgpu::ErrorFilter::OutOfMemory),
        ]
    }

    /// Pops a frame's `scopes`, the error either caught kept in `failed`:
    /// natively at once, in a browser when the device answers.
    pub(crate) fn watch(
        &self,
        scopes: [wgpu::ErrorScopeGuard; 2],
        failed: Arc<Mutex<Option<String>>>,
    ) {
        let [validation, memory] = scopes;
        let (memory, validation) = (memory.pop(), validation.pop());
        let seen = async move {
            if let Some(error) = memory.await.or(validation.await) {
                *failed.lock().unwrap_or_else(|e| e.into_inner()) = Some(error.to_string());
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        pollster::block_on(seen);
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(seen);
    }

    /// An encoder open on this device: a buffer let go while it is open
    /// lives until it is submitted or dropped.
    pub fn encoder(&self, descriptor: &wgpu::CommandEncoderDescriptor<'_>) -> Encoder {
        Encoder::new(self.device.create_command_encoder(descriptor), &self.ledger)
    }

    /// Submits `recorded`, then closes their encoders. A buffer a recorded
    /// pass binds may be let go before its encoder is submitted; its
    /// destroy waits for that encoder, and a destroy after the submit is
    /// deferred by the device until the work is done.
    pub fn submit<I: IntoIterator<Item = Recorded>>(&self, recorded: I) {
        let (commands, open): (Vec<_>, Vec<_>) = recorded.into_iter().map(Recorded::split).unzip();
        #[cfg(test)]
        crate::trace::submit();
        self.queue.submit(commands);
        #[cfg(test)]
        crate::trace::ran(&self.device);
        drop(open);
    }

    /// Asks the platform for a hardware device, with the adapter's own maximum
    /// buffer size so a full-detail tree fits, and timestamps when offered.
    pub async fn request(compatible_surface: Option<&wgpu::Surface<'_>>) -> Result<Self> {
        // The adapter's own maximum buffer size, so a full-detail tree fits,
        // and its storage binding size with it: the crown's placements are
        // read by the selection pass and the vertex shader out of one storage
        // buffer, and a spruce's needles are half a gigabyte of them.
        Self::request_within(compatible_surface, |available| wgpu::Limits {
            max_buffer_size: available.max_buffer_size,
            max_storage_buffer_binding_size: available.max_storage_buffer_binding_size,
            ..wgpu::Limits::default()
        })
        .await
    }

    /// A device held to `limits`, given what the adapter offers.
    pub(crate) async fn request_within(
        compatible_surface: Option<&wgpu::Surface<'_>>,
        limits: impl FnOnce(&wgpu::Limits) -> wgpu::Limits,
    ) -> Result<Self> {
        let instance = instance();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface,
                force_fallback_adapter: false,
                ..Default::default()
            })
            .await
            .map_err(|error| RenderError::WebGpuUnavailable(error.to_string()))?;

        let info = adapter.get_info();
        if info.device_type == wgpu::DeviceType::Cpu {
            return Err(RenderError::FallbackOnly { adapter: info.name });
        }

        let available = adapter.limits();
        let limits = limits(&available);
        // Ask before requesting, so a refusal names the limit rather than
        // arriving as a panic out of the validation layer.
        let mut short: Option<String> = None;
        limits.check_limits_with_fail_fn(&available, false, |name, wanted, allowed| {
            short.get_or_insert(format!("{name}: {wanted} wanted, {allowed} available"));
        });
        if let Some(detail) = short {
            return Err(RenderError::DeviceRefused {
                requirement: "limits".into(),
                detail,
            });
        }

        let timestamps = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        let mut wanted = wgpu::Features::TIMESTAMP_QUERY;
        if cfg!(test) {
            // The forest's cost check counts with it (`forest/tally.rs`).
            wanted |= wgpu::Features::PIPELINE_STATISTICS_QUERY;
        }
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("telperion"),
                required_features: adapter.features() & wanted,
                required_limits: limits,
                ..Default::default()
            })
            .await
            .map_err(|error| RenderError::DeviceRefused {
                requirement: "the device request".into(),
                detail: error.to_string(),
            })?;

        let lost = Arc::new(Mutex::new(None));
        let sink = Arc::clone(&lost);
        device.set_device_lost_callback(move |reason, message| {
            if let Ok(mut slot) = sink.lock() {
                slot.get_or_insert(format!("{reason:?}: {message}"));
            }
        });

        let ledger = Arc::new(crate::buffer::Ledger::default());
        Ok(Self {
            #[cfg(not(target_arch = "wasm32"))]
            _closing: Arc::new(Closing(Some((device.clone(), queue.clone())))),
            device,
            queue,
            adapter: info,
            timestamps,
            source: adapter,
            instance,
            lost,
            ledger,
            curve: Arc::default(),
            up_front: false,
            #[cfg(test)]
            made: Arc::default(),
            #[cfg(target_arch = "wasm32")]
            programs: Default::default(),
            #[cfg(target_arch = "wasm32")]
            asks: Default::default(),
        })
    }

    /// A drawing surface on this platform's own instance: a page canvas, and
    /// nothing else today.
    pub fn create_surface<'target>(
        &self,
        target: impl Into<wgpu::SurfaceTarget<'target>>,
    ) -> Result<wgpu::Surface<'target>> {
        self.instance
            .create_surface(target)
            .map_err(|error| RenderError::Surface(error.to_string()))
    }

    /// How this surface wants to be configured on this device at this size:
    /// the adapter's own preferred format, and opaque compositing, which is
    /// the only mode the web backend offers.
    pub fn surface_config(
        &self,
        surface: &wgpu::Surface<'_>,
        width: u32,
        height: u32,
    ) -> Result<wgpu::SurfaceConfiguration> {
        let mut config = surface
            .get_default_config(&self.source, width, height)
            .ok_or_else(|| {
                RenderError::Surface(format!(
                    "\"{}\" does not support this drawing surface",
                    self.adapter.name
                ))
            })?;
        config.alpha_mode = wgpu::CompositeAlphaMode::Opaque;
        let format = canvas_format(&config);
        if format != config.format {
            config.view_formats.push(format);
        }
        Ok(config)
    }

    /// Whether this adapter renders this format at this many samples per
    /// pixel. Asked of the adapter rather than assumed: multisampling is
    /// optional per format, and a device without it draws the same picture
    /// with harder edges.
    pub fn supports_samples(&self, format: wgpu::TextureFormat, samples: u32) -> bool {
        let adapter = self.source.get_texture_format_features(format).flags;
        sample_count_granted(adapter, self.device.features(), format, samples)
    }

    pub(crate) fn shadow_filter(&self) -> wgpu::FilterMode {
        // WebGPU does not expose native format filtering flags. Its comparison
        // sampler implements the requested mode, with backend fallback.
        #[cfg(target_arch = "wasm32")]
        {
            wgpu::FilterMode::Linear
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self
                .source
                .get_texture_format_features(crate::scene::DEPTH_FORMAT)
                .flags
                .contains(wgpu::TextureFormatFeatureFlags::FILTERABLE)
            {
                wgpu::FilterMode::Linear
            } else {
                wgpu::FilterMode::Nearest
            }
        }
    }

    /// The device-lost error if the device has gone away. Natively the loss
    /// is delivered on a poll, so one that does not wait is taken first; a
    /// browser delivers it on its own event loop.
    pub fn lost(&self) -> Option<RenderError> {
        #[cfg(not(target_arch = "wasm32"))]
        let _ = self.device.poll(wgpu::PollType::Poll);
        let reason = self.lost.lock().ok()?.clone()?;
        Some(RenderError::DeviceLost { reason })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_condition_names_itself() {
        let messages = [
            RenderError::WebGpuUnavailable("no adapter".into()).to_string(),
            RenderError::FallbackOnly {
                adapter: "llvmpipe".into(),
            }
            .to_string(),
            RenderError::DeviceRefused {
                requirement: "limits".into(),
                detail: "max_buffer_size: 9 wanted, 4 available".into(),
            }
            .to_string(),
            RenderError::DeviceLost {
                reason: "Destroyed: dropped".into(),
            }
            .to_string(),
            RenderError::Oversize {
                buffer: "foliage instances",
                bytes: 507_000_000,
                limit: 268_435_456,
            }
            .to_string(),
            RenderError::Output {
                path: "/nope/x.png".into(),
                message: "permission denied".into(),
            }
            .to_string(),
        ];
        assert!(messages[0].contains("WebGPU is unavailable"));
        assert!(messages[1].contains("llvmpipe") && messages[1].contains("fallback"));
        assert!(messages[2].contains("max_buffer_size") && messages[2].contains("refused"));
        assert!(messages[3].contains("lost") && messages[3].contains("Destroyed"));
        assert!(
            messages[4].contains("foliage instances")
                && messages[4].contains("507000000")
                && messages[4].contains("268435456"),
            "an oversize buffer must name itself and both sizes: {}",
            messages[4]
        );
        assert!(messages[5].contains("/nope/x.png") && messages[5].contains("permission denied"));
    }

    #[test]
    fn a_generator_rejection_keeps_its_own_words() {
        let error = RenderError::from(telperion_core::Error::InvalidInput("surface parameters"));
        assert!(error.to_string().contains("surface parameters"));
        assert!(std::error::Error::source(&error).is_some());
    }
}

/// Whether a device with these features may draw `format` at `samples`: the
/// adapter's own counts only where the device was granted the adapter's
/// format features, and WebGPU's guaranteed ones otherwise (fn-208: the
/// adapter offered 8 and the device refused it).
fn sample_count_granted(
    adapter: wgpu::TextureFormatFeatureFlags,
    device: wgpu::Features,
    format: wgpu::TextureFormat,
    samples: u32,
) -> bool {
    let flags = if device.contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES) {
        adapter
    } else {
        format.guaranteed_format_features(device).flags
    };
    flags.sample_count_supported(samples)
}

#[cfg(test)]
mod sample_tests {
    use super::sample_count_granted;
    use wgpu::{Features, TextureFormat, TextureFormatFeatureFlags as Flags};

    #[test]
    fn an_adapters_eight_samples_are_not_the_devices_without_its_format_features() {
        let adapter = Flags::MULTISAMPLE_X2 | Flags::MULTISAMPLE_X4 | Flags::MULTISAMPLE_X8;
        let format = TextureFormat::Rgba8UnormSrgb;
        assert!(!sample_count_granted(adapter, Features::empty(), format, 8));
        assert!(sample_count_granted(adapter, Features::empty(), format, 4));
        let granted = Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES;
        assert!(sample_count_granted(adapter, granted, format, 8));
    }
}
