//! The wood: the tree's curve surfaced on the device at the screen's error
//! (fn-208) and drawn with its bark.
use telperion_core::{material::MaterialParams, surface::Curve};

use crate::{device::Gpu, later::Module, FrameStats};

/// The finish a bark's own parameters ask for.
fn finish_of(material: &MaterialParams) -> Finish {
    if telperion_materials::inputs::bark_layered(material) {
        Finish::Layered
    } else if telperion_materials::inputs::peel_inputs(material, 0)[1][3] > 0.0 {
        Finish::Peeling
    } else if smooth_bark(material) {
        Finish::Smooth
    } else {
        Finish::Plain
    }
}

/// Whether a material draws any of smooth bark's terms: lichen, lenticels or
/// a peeling strip. One that draws none is drawn by the pipeline without them.
pub fn smooth_bark(m: &MaterialParams) -> bool {
    (m.lichen_strength > 0.0 && m.lichen_scale > 0.0) || telperion_materials::inputs::bark_marks(m)
}

#[derive(Clone, Copy)]
pub(crate) enum Finish {
    Plain,
    Smooth,
    Peeling,
    Layered,
}

/// The wood's one path (fn-208, host decision 20): the tree's curve on the
/// device, surfaced each frame for the camera and the sun, and the pipelines
/// it is drawn through, with smooth bark's terms and without them.
pub struct Wood {
    finish: Finish,
    /// What the wood looks like where a saw went through it.
    cut: crate::curve::faces::Look,
    /// A measurement's override: the viewport the wood is surfaced for, in
    /// place of the frame's, so two frames share one tessellation.
    pinned: Option<(u32, u32)>,
    curve: Option<crate::curve::CurveGpu>,
    draw: crate::curve::CurveDraw,
    alternate: Option<Box<crate::curve::CurveDraw>>,
}

impl Wood {
    pub fn new(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        shadow: &crate::shadow::Shadow,
        wind: &wgpu::BindGroupLayout,
        surface: crate::pass::Surface,
        output: crate::pass::Surface,
    ) -> Self {
        Self {
            finish: Finish::Plain,
            cut: Default::default(),
            pinned: None,
            curve: None,
            draw: Self::compile(gpu, layout, shadow, wind, surface, output, false),
            alternate: None,
        }
    }

    pub(crate) fn swap_inspection(
        &mut self,
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        shadow: &crate::shadow::Shadow,
        wind: &wgpu::BindGroupLayout,
        surface: crate::pass::Surface,
        output: crate::pass::Surface,
    ) {
        let alternate = self.alternate.get_or_insert_with(|| {
            Box::new(Self::compile(
                gpu, layout, shadow, wind, surface, output, true,
            ))
        });
        std::mem::swap(&mut self.draw, alternate);
    }

    fn compile(
        gpu: &Gpu,
        layout: &wgpu::BindGroupLayout,
        shadow: &crate::shadow::Shadow,
        wind: &wgpu::BindGroupLayout,
        surface: crate::pass::Surface,
        output: crate::pass::Surface,
        inspect: bool,
    ) -> crate::curve::CurveDraw {
        let module = |label, source: Box<dyn Fn() -> String + Send + Sync>| {
            let gpu = gpu.clone();
            Module::from(move || {
                crate::shaders::module(&gpu, label, crate::shaders::inspection(source(), inspect))
            })
        };
        use crate::shaders::{cut_wood, layered_wood, peeling_wood, wood_variant, Bark};
        let whole = [("wood", false), ("burls", true)].map(|(label, burls)| {
            [
                module(label, Box::new(move || wood_variant(false, burls))),
                module(label, Box::new(move || wood_variant(true, burls))),
                module(label, Box::new(move || peeling_wood(burls))),
                module(label, Box::new(move || layered_wood(burls))),
            ]
        });
        let cut = [("cut wood", false), ("cut burls", true)].map(|(label, burls)| {
            [
                (false, Bark::Kept),
                (true, Bark::Kept),
                (true, Bark::Shed),
                (true, Bark::Layered),
            ]
            .map(|(smooth, bark)| module(label, Box::new(move || cut_wood(smooth, burls, bark))))
        });
        let modules = [whole, cut];
        crate::curve::CurveDraw::new(gpu, layout, shadow, wind, surface, output, modules)
    }

    /// Uploads a tree's wood as its curve, reusing existing GPU curve buffers
    /// when capacity allows; no wood leaves nothing drawn.
    pub fn submit(&mut self, gpu: &Gpu, curve: &Curve, run_to_limb: &[u32]) {
        if curve.clusters.is_empty() {
            self.curve = None;
        } else if let Some(existing) = &mut self.curve {
            existing.update(gpu, curve, run_to_limb);
        } else {
            self.curve = Some(crate::curve::CurveGpu::new(gpu, curve, run_to_limb));
        }
        if let Some(held) = &mut self.curve {
            held.faces = crate::curve::faces::Faces::of(gpu, curve, &self.cut);
        }
    }

    /// Surfaces the wood for `viewport` whatever the frame's size, or for the
    /// frame again with `None`: a measurement override, never a production
    /// path.
    pub fn pin_viewport(&mut self, viewport: Option<(u32, u32)>) {
        self.pinned = viewport;
    }

    /// Choose the plain, smooth, exfoliating or layered finish for this material.
    pub fn set_material(&mut self, gpu: &Gpu, material: &MaterialParams) {
        self.finish = finish_of(material);
        self.cut = crate::curve::faces::look(material);
        if let Some(faces) = self.curve.as_mut().and_then(|c| c.faces.as_mut()) {
            faces.look(gpu, &self.cut);
        }
    }

    pub(crate) fn carve_band(&mut self, band: [f32; 4]) {
        if let Some(curve) = &mut self.curve {
            curve.carving = [band[1], band[2], band[3]];
        }
    }

    /// Fits the curve's views to this frame, where there is a curve:
    /// `None` while its programs compile, otherwise whether the sun's view
    /// was made again (`CurveGpu::fit`). With no curve there is nothing to
    /// wait for and nothing made.
    pub fn fit(
        &mut self,
        gpu: &Gpu,
        camera: &crate::Camera,
        viewport: (u32, u32),
        light: &crate::shadow::Light,
    ) -> Option<bool> {
        let viewport = self.pinned.unwrap_or(viewport);
        match &mut self.curve {
            Some(curve) => curve.fit(gpu, camera, viewport, light),
            None => Some(false),
        }
    }

    /// Records `side`'s passes over the curve as the last `fit` sized
    /// them. A timed frame writes its pair whether or not there is wood.
    /// False where the wood's demand goes unread, as the curve says.
    pub(crate) fn surface(
        &mut self,
        gpu: &Gpu,
        encoder: &mut wgpu::CommandEncoder,
        side: crate::curve::Side,
        timestamps: Option<wgpu::ComputePassTimestampWrites<'_>>,
    ) -> bool {
        match &mut self.curve {
            Some(curve) => return curve.surface(gpu, encoder, side, timestamps),
            None if timestamps.is_some() => {
                drop(encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                    label: Some("curve"),
                    timestamp_writes: timestamps,
                }));
            }
            None => {}
        }
        true
    }

    /// The frame that surfaced the curve is submitted: its demand is read.
    pub(crate) fn submitted(&mut self) {
        if let Some(curve) = &mut self.curve {
            curve.submitted();
        }
    }

    /// The curve's views, where there is a curve.
    pub(crate) fn curve(&self) -> Option<&crate::curve::CurveGpu> {
        self.curve.as_ref()
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn camera_grew(&mut self) -> bool {
        self.curve
            .as_mut()
            .is_some_and(crate::curve::CurveGpu::camera_grew)
    }

    /// The wood of the frame just drawn that the next has more room for.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn short(
        &mut self,
        drawn: [Option<crate::curve::CurveReport>; 2],
    ) -> Option<crate::curve::CurveReport> {
        self.curve.as_mut()?.short(drawn)
    }

    /// Whether the next frame has more of the cut faces to show.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn making_faces(&self) -> bool {
        let curve = self.curve.as_ref();
        curve.is_some_and(crate::curve::CurveGpu::making_faces)
    }

    /// Whether each frame has its cut faces whole: a still does, and a frame
    /// among others shows coarse ones until the fine are made.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn whole_faces(&mut self, whole: bool) {
        if let Some(curve) = &mut self.curve {
            curve.whole_faces(whole);
        }
    }

    /// The curve's view targets let go, to be made again at the next frame.
    pub(crate) fn forget_targets(&mut self) {
        if let Some(curve) = &mut self.curve {
            curve.forget();
        }
    }

    /// Draws the surface, or nothing when no tree has been submitted.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, wind: &wgpu::BindGroup) -> FrameStats {
        match &self.curve {
            Some(curve) => self.draw.draw(pass, curve, self.finish, wind),
            None => FrameStats::default(),
        }
    }

    /// Direct-to-output Clay draw.
    pub(crate) fn draw_clay(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        match &self.curve {
            Some(curve) => self.draw.draw_clay(pass, curve, wind),
            None => FrameStats::default(),
        }
    }

    /// Depth prepass only for the camera's wood.
    pub(crate) fn draw_depth(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        match &self.curve {
            Some(curve) => self.draw.draw_depth(pass, curve, self.finish, wind),
            None => FrameStats::default(),
        }
    }

    /// Lit pass only after an earlier `draw_depth` prepass.
    pub(crate) fn draw_lit(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        wind: &wgpu::BindGroup,
    ) -> FrameStats {
        match &self.curve {
            Some(curve) => self.draw.draw_lit(pass, curve, self.finish, wind),
            None => FrameStats::default(),
        }
    }

    /// True when the camera's surfaced wood is already intact in `Shared` and
    /// covers the entire tree's `bounds` without frustum culling.
    pub(crate) fn camera_holds_whole(
        &self,
        bounds: Option<telperion_core::surface::Bounds>,
    ) -> bool {
        self.curve
            .as_ref()
            .is_some_and(|c| c.camera_holds_whole(bounds))
    }

    /// The programs the wood is drawn through in `view`.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn needs<'a>(&'a self, view: crate::View, needs: &mut crate::later::Needs<'a>) {
        if let (Some(curve), false) = (&self.curve, view == crate::View::Leaf) {
            self.draw.needs(curve.form(), self.finish, view, needs);
        }
    }

    /// The programs a tree still to come has its wood drawn through.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn expected<'a>(
        &'a self,
        material: &MaterialParams,
        needs: &mut crate::later::Needs<'a>,
    ) {
        let finish = finish_of(material);
        self.draw
            .needs((false, false), finish, crate::View::Whole, needs);
    }

    /// The wood into the sun's map.
    pub fn draw_shadow(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        wind: &wgpu::BindGroup,
        caster: &wgpu::BindGroup,
        from_camera: bool,
    ) {
        if let Some(curve) = &self.curve {
            self.draw
                .draw_shadow(pass, curve, wind, caster, from_camera);
        }
    }
}
