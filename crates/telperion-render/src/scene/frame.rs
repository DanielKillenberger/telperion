//! Fill the shared frame uniform from the scene row, material and fitted light.
use super::*;

/// Per-subject parameters needed to pack the shared `Uniforms` block.
pub(crate) struct FrameInput<'a> {
    pub row: &'a SceneRow,
    pub lighting: crate::light::Lighting,
    pub atlas_layers: crate::material_atlas::Layers,
    pub material: &'a MaterialParams,
    pub bark_seed: u32,
    pub reflection: &'a Reflection,
    pub stalk: [f32; 4],
    pub fruit_load: f32,
    pub phase: [f32; 4],
    pub leaf_pose: [f32; 4],
    pub mask: bool,
    pub section_roundness: f64,
    pub leaf_radius: f32,
    /// `Instances::overlap` of the leaves.
    pub leaf_overlap: f32,
    pub band_shares: &'a BandShares,
    pub crown: Option<Bounds>,
    pub stood_crown: f32,
    pub volumetric_sky: bool,
    pub leaf_reference: telperion_core::foliage::Reference,
    pub motion: telperion_core::motion::MotionRig,
    pub wind_time: f32,
    /// A contact holds the limbs off rest, opening their sway in calm.
    pub contact_posed: bool,
    /// The contact impulses ringing in the subject's twigs; none in a forest,
    /// whose passes share one block across trees.
    pub forest_range: [f32; 2],
    pub wind_frame: [f32; 4],
    pub twig_slots: crate::wind::TwigSlots,
    pub foliage_prefix: f32,
    /// The low sun's forward scatter share, `atmosphere.w` (fn-393).
    pub scatter: f32,
    pub bank_side: f32,
    pub diagnostic: crate::DiagnosticMode,
    pub sample_phase: Option<u8>,
    pub pixel_offset: [f32; 2],
    /// Hero Bayer 4x4 screen-door crossfade threshold in (0, 1); 0 when dormant.
    pub hero_fade: f32,
    /// How much of a forest tree's flowers their groups far off still stand
    /// for; 0 draws them whole.
    pub organ_hidden: f32,
    /// Far-wind 1-cantilever pose `[bend_x, bend_z, inv_height]` used during
    /// Mid <-> Hero wind alignment (`[0; 3]` when dormant).
    pub far_wind_sway: [f32; 3],
    /// Hero wind blend weight in `[0, 1]` (`0` = FarWindState pose, `1` = full
    /// hierarchical WindSolver displacement).
    pub wind_blend: f32,
    /// Smooth leaf-emergence rank band coefficient (`0` dormant for standalone
    /// `Renderer`, `0.45` for forest Hero crowns).
    pub emerge_coeff: f32,
}

impl Scene {
    /// Writes the frame's one uniform block: where the eye stands and what it
    /// looks along, where the sun stands with the map it threw, and the two
    /// rows the frame is drawn from - the scene's and the subject's.
    pub fn set_frame(
        &self,
        gpu: &Gpu,
        camera: &crate::Camera,
        viewport: (u32, u32),
        light: &Light,
        view: View,
    ) {
        self.set_frame_with_row(gpu, &self.row, camera, viewport, light, view);
    }

    /// Writes the frame's uniform block using an explicit `SceneRow` override
    /// (e.g. wide-forest shadow filter cap without mutating the stored row).
    pub(crate) fn set_frame_with_row(
        &self,
        gpu: &Gpu,
        row: &crate::SceneRow,
        camera: &crate::Camera,
        viewport: (u32, u32),
        light: &Light,
        view: View,
    ) {
        let input = self.frame_input(row);
        let organ_dst =
            self.organ_reference
                .filter(|_| view != View::Leaf)
                .map(|(reference, radius, skin)| {
                    (
                        &*self.organ_uniforms,
                        reference,
                        radius,
                        self.organ_prefix,
                        skin,
                    )
                });
        let sky = write_tree_uniforms(
            gpu,
            Some(&self.uniforms),
            organ_dst,
            &input,
            camera,
            viewport,
            light,
            view,
        );
        self.ibl.refresh(gpu, sky);
    }

    /// Writes the same frame's block into another buffer, from another eye
    /// and at another size, with no flowers' block: the creek's mirror's
    /// view of a forest frame (fn-393).
    pub(crate) fn write_frame_into(
        &self,
        gpu: &Gpu,
        buffer: &wgpu::Buffer,
        row: &crate::SceneRow,
        camera: &crate::Camera,
        viewport: (u32, u32),
        light: &Light,
    ) {
        let mut input = self.frame_input(row);
        // Sample the same fraction of a mirror texel. The water reads it
        // upside down, so a displacement up the frame goes down the mirror.
        input.sample_phase = None;
        input.pixel_offset[1] = -input.pixel_offset[1];
        input.wind_frame = [0.; 4]; // mirror wood comes from the static arena
        write_tree_uniforms(
            gpu,
            Some(buffer),
            None,
            &input,
            camera,
            viewport,
            light,
            View::Whole,
        );
    }

    fn frame_input<'a>(&'a self, row: &'a crate::SceneRow) -> FrameInput<'a> {
        FrameInput {
            atlas_layers: [0; 2],
            lighting: self.lighting,
            row,
            material: &self.material,
            bark_seed: self.bark_seed,
            reflection: &self.reflection,
            stalk: self.stalk,
            fruit_load: self.fruit_load,
            phase: self.phase,
            leaf_pose: self.leaf_pose,
            mask: self.mask,
            section_roundness: self.section_roundness,
            leaf_radius: self.leaf_radius,
            leaf_overlap: self.leaf_overlap,
            band_shares: &self.band_shares,
            crown: self.crown,
            stood_crown: self.stood_crown,
            volumetric_sky: self.volumetric_sky,
            leaf_reference: self.leaf_reference,
            motion: self.motion,
            wind_time: self.wind_time,
            contact_posed: self.contact_posed,
            forest_range: [0.; 2],
            wind_frame: [0., 0., 0., 1.],
            twig_slots: self.twig_slots,
            foliage_prefix: self.foliage_prefix,
            scatter: self.scatter,
            bank_side: self.bank_side,
            diagnostic: self.diagnostic,
            sample_phase: self.sample_phase,
            pixel_offset: self.pixel_offset,
            hero_fade: 0.0,
            organ_hidden: 0.0,
            far_wind_sway: [0.0; 3],
            wind_blend: 1.0,
            emerge_coeff: 0.0,
        }
    }

    /// The four wind/motion uniform rows shared identically by camera passes and
    /// the sun's shadow pass. Strength is zeroed in `View::Leaf`.
    pub fn wind_uniforms(&self, view: View) -> [[f32; 4]; 4] {
        wind_uniforms(&self.row, self.motion, self.wind_time, view)
    }
}

/// Translate clip coordinates by the requested fraction of a pixel (+Y up).
/// Rays travel the opposite way through the shifted image plane. Leave the
/// camera itself, light maps, and decisions about detail at the same pose.
fn offset_projection(u: &mut Uniforms, offset: [f32; 2]) {
    if offset == [0.; 2] {
        return;
    }
    let x = 2. * offset[0] * u.shadow_offset[1];
    let y = 2. * offset[1] * u.shadow_offset[2];
    // Each quarter-pixel projection samples a different fourth of a fog
    // step. A stationary camera always sees the same stratification.
    u.shadow_offset[3] = 0.5 * offset[0] + offset[1];
    for column in u.view_projection.chunks_exact_mut(4) {
        column[0] += x * column[3];
        column[1] += y * column[3];
    }
    for i in 0..3 {
        u.ray_forward[i] -= x * u.ray_right[i] + y * u.ray_up[i];
    }
}

/// Write the requested scene blocks. Promoted Forest trees only need the
/// organ block because the forest batches wood and leaves separately.
#[allow(clippy::too_many_arguments)]
pub(crate) fn write_tree_uniforms(
    gpu: &Gpu,
    buffer: Option<&wgpu::Buffer>,
    organ_target: Option<(
        &wgpu::Buffer,
        telperion_core::foliage::Reference,
        f32,
        f32,
        bool,
    )>,
    input: &FrameInput<'_>,
    camera: &crate::Camera,
    viewport: (u32, u32),
    light: &Light,
    view: View,
) -> crate::ibl::Key {
    let mut uniforms = build_uniforms(input, camera, viewport, light, view);
    if let Some(phase) = input.sample_phase {
        // A centred eight-position Halton cycle. Keep the fog stratification
        // independent of the live offset. Explicit stills set their own.
        let i = usize::from(phase);
        let x = [8., 4., 12., 2., 10., 6., 14., 1.][i] / 16. - 57. / 128.;
        let y = [3., 6., 1., 4., 7., 2., 5., 8.][i] / 9. - 0.5;
        offset_projection(&mut uniforms, [x, y]);
        uniforms.shadow_offset[3] = 0.;
        uniforms.sky[3] = -1. - f32::from(phase);
    } else {
        offset_projection(&mut uniforms, input.pixel_offset);
    }
    // Of the air the bake reads the glow and the valley's sky; the haze's
    // distance and the ground's reach are the frame's alone.
    let [glow, _, _, valley] = uniforms.atmosphere;
    let sky = [
        uniforms.sky_zenith,
        uniforms.sky_horizon,
        uniforms.ground_colour,
        uniforms.sun,
        uniforms.sun_direction,
        [glow, 0.0, 0.0, valley],
    ];
    if input.mask {
        // The clay room unlit and black: nothing but the flowers shows. In
        // any other view leaves and flowers show in the form they are lit in.
        let clay = uniforms.clay[3] > 0.0;
        uniforms.clay = [0.0, 0.0, 0.0, if clay { 1.0 } else { -1.0 }];
        (uniforms.sky, uniforms.ground) = ([0.0; 4], [0.0; 4]);
    }
    if let Some(buffer) = buffer {
        gpu.queue
            .write_buffer(buffer, 0, bytemuck::bytes_of(&uniforms));
    }
    if let Some((organ_buf, reference, radius, prefix, skin)) = organ_target {
        let mut organ = organ(uniforms, input.material, reference, radius, prefix);
        organ.phenology[3] = input.organ_hidden;
        // Developing organs reuse the dead-leaf slot. Keep the ordinary
        // flower block byte-identical when no skin is drawn.
        if skin {
            let m = input.material;
            // Only the back-face RGB channels carry pigment.
            organ.leaf_back[3] = input.fruit_load;
            // Organ draws do not use leaf roughness. Flag the white
            // coverage mask explicitly so clay colour remains independent.
            organ.leaf_detail[1] = f32::from(u8::from(input.mask));
            organ.leaf_dead = [
                m.fruit_red as f32,
                m.fruit_green as f32,
                m.fruit_blue as f32,
                m.fruit_roughness as f32,
            ];
        }
        organ.stalk = input.stalk;
        organ.lighting = input.lighting;
        if input.mask {
            organ.clay = [1.0, 1.0, 1.0, organ.clay[3]];
            (organ.sky, organ.ground) = ([1.0; 4], [1.0; 4]);
        }
        gpu.queue
            .write_buffer(organ_buf, 0, bytemuck::bytes_of(&organ));
    }
    sky
}

fn build_uniforms(
    input: &FrameInput<'_>,
    camera: &crate::Camera,
    viewport: (u32, u32),
    light: &Light,
    view: View,
) -> Uniforms {
    let aspect = crate::pass::aspect_of(viewport);
    // The pixels a metre spans at a metre, which thinning sizes a leaf
    // on screen by, as selection does (fn-246).
    let pixels =
        crate::select::frame::pixels_per_metre(f64::from(viewport.1.max(1)), camera.field_of_view);
    let (row, m, r) = (input.row, input.material, input.reflection);
    let colour = |r: f64, g: f64, b: f64, w: f64| [r as f32, g as f32, b as f32, w as f32];
    let clay = linear(CLAY);
    let [turn, rise] = telperion_materials::inputs::bark_place(input.bark_seed);
    let (right, up, forward) = axes(camera, aspect);
    // A leaf on its own has no crown to stand deep inside, and the clay
    // room takes no material term at all.
    let stands = view == View::Whole || view == View::Bare;
    let inside = input.crown.filter(|_| stands);
    let centre = inside.map_or([0.0; 4], |b| {
        let c = (b.min + b.max) * 0.5;
        colour(c.x, c.y, c.z, 1.0)
    });
    // The leaf view binds one placement at identity, packed against a box
    // of no extent, so it has to be decoded against that same box: the
    // crown's own would carry the leaf off to wherever its words land in
    // a box thirty metres wide.
    let leaf_prefix = if view == View::Leaf {
        1.0
    } else {
        f64::from(input.foliage_prefix)
    };
    let leaf_box = if view == View::Leaf {
        telperion_core::foliage::Reference::default()
    } else {
        input.leaf_reference
    };
    // Bare wood keeps the crown's ellipsoid, which its own shading stands
    // in, and none of its shade on the floor: no leaf is drawn over it.
    let drawn = if view == View::Whole { 1.0 } else { 0.0 };
    let radii = inside.map_or([0.0; 4], |b| {
        let half = (b.max - b.min) * 0.5;
        colour(half.x, half.y, half.z, drawn)
    });
    let [wind, motion_trunk, motion_branch, mut motion_gust] =
        wind_uniforms(row, input.motion, input.wind_time, view);
    motion_gust[1] = input.far_wind_sway[0];
    motion_gust[2] = input.far_wind_sway[1];
    motion_gust[3] = input.far_wind_sway[2];
    Uniforms {
        view_projection: camera.view_projection(aspect),
        sky: linear(SKY_LIGHT),
        ground: linear(GROUND_LIGHT),
        clay: [
            clay[0],
            clay[1],
            clay[2],
            f32::from(u8::from(view == View::Clay)),
        ],
        light_view_projection: light.view_projection,
        shadow_filter: [
            row.shadow_filter_texels as f32,
            1.0 / crate::shadow::RESOLUTION as f32,
            0.015,
            input.leaf_overlap,
        ],
        shadow_offset: [
            (row.shadow_normal_offset * light.texel_size) as f32,
            1.0 / viewport.0.max(1) as f32,
            1.0 / viewport.1.max(1) as f32,
            0.0,
        ],
        sun: colour(row.sun_red, row.sun_green, row.sun_blue, 1.0),
        sun_direction: light.direction,
        eye: colour(
            camera.position.x,
            camera.position.y,
            camera.position.z,
            pixels,
        ),
        ray_right: colour(right.x, right.y, right.z, camera.near),
        ray_up: colour(up.x, up.y, up.z, camera.far),
        ray_forward: colour(
            forward.x,
            forward.y,
            forward.z,
            input.diagnostic as u32 as f64,
        ),
        sky_zenith: colour(
            row.sky_zenith_red,
            row.sky_zenith_green,
            row.sky_zenith_blue,
            1.0,
        ),
        sky_horizon: colour(
            row.sky_horizon_red,
            row.sky_horizon_green,
            row.sky_horizon_blue,
            1.0,
        ),
        ground_colour: colour(
            row.ground_red,
            row.ground_green,
            row.ground_blue,
            f64::from(input.bank_side),
        ),
        bark: colour(m.bark_red, m.bark_green, m.bark_blue, m.bark_roughness),
        bark_detail: colour(
            m.ridge_scale,
            m.plate_scale,
            m.roughness_detail,
            m.furrow_strength,
        ),
        leaf_detail: colour(
            m.vein_scale,
            m.vein_contrast,
            input.section_roundness,
            m.thickness,
        ),
        transmission: colour(
            m.transmission_red,
            m.transmission_green,
            m.transmission_blue,
            m.transmission_strength,
        ),
        leaf_front: colour(
            m.leaf_front_red,
            m.leaf_front_green,
            m.leaf_front_blue,
            m.interior_darkening,
        ),
        leaf_back: colour(m.leaf_back_red, m.leaf_back_green, m.leaf_back_blue, 1.0),
        leaf_variation: [
            m.hue_range_low as f32,
            m.hue_range_high as f32,
            m.brightness_range_low as f32,
            m.brightness_range_high as f32,
        ],
        crown_centre: centre,
        crown_radii: radii,
        leaf_box_min: colour(
            leaf_box.min.x,
            leaf_box.min.y,
            leaf_box.min.z,
            f64::from(input.leaf_radius),
        ),
        leaf_box_extent: colour(
            leaf_box.extent.x,
            leaf_box.extent.y,
            leaf_box.extent.z,
            leaf_prefix,
        ),
        fissure: colour(
            m.fissure_red,
            m.fissure_green,
            m.fissure_blue,
            m.fissure_strength,
        ),
        crest: colour(m.crest_red, m.crest_green, m.crest_blue, m.crest_strength),
        bark_colour_detail: colour(
            m.bark_mottle_scale,
            m.bark_mottle_strength,
            m.cavity_strength,
            m.sky_occlusion_strength,
        ),
        leaf_colour_detail: colour(
            m.blade_mottle_scale,
            m.blade_mottle_strength,
            m.cuticle_gloss,
            f64::from(input.band_shares.at(m.margin_width)),
        ),
        margin: colour(m.margin_red, m.margin_green, m.margin_blue, m.margin_width),
        plate: colour(
            m.plate_cell_scale,
            m.plate_stretch,
            m.plate_dome,
            m.plate_edge_lift,
        ),
        bark_structure: colour(
            m.plate_identity,
            m.directional_occlusion,
            m.depth_strength,
            m.plate_furrow_width,
        ),
        weathering: colour(
            m.weathering_red,
            m.weathering_green,
            m.weathering_blue,
            m.weathering_strength,
        ),
        orientation: colour(
            m.orientation_red,
            m.orientation_green,
            m.orientation_blue,
            m.orientation_strength,
        ),
        shoot: colour(m.shoot_red, m.shoot_green, m.shoot_blue, m.shoot_radius),
        canopy: colour(
            m.canopy_normal,
            m.light_wrap,
            m.diffuse_transmission,
            m.leaf_sheen,
        ),
        crown_shade: colour(
            m.crown_shade,
            m.lobe_shade,
            0.0,
            if input.volumetric_sky && view == View::Whole {
                1.0
            } else {
                0.0
            },
        ),
        lichen: colour(
            m.lichen_red,
            m.lichen_green,
            m.lichen_blue,
            m.lichen_strength,
        ),
        lichen_detail: colour(
            m.lichen_scale,
            m.lichen_coverage,
            m.leaf_form_variation,
            m.leaf_chroma_variation,
        ),
        lenticel: colour(
            m.lenticel_density,
            m.lenticel_length,
            m.lenticel_strength,
            m.lenticel_tint,
        ),
        peel: colour(m.peel_red, m.peel_green, m.peel_blue, m.peel_curl),
        reflectance: colour(
            m.bark_reflectance,
            m.leaf_reflectance,
            r.margin,
            r.roughness,
        ),
        grain: colour(
            m.bark_grain_scale,
            m.bark_grain_strength,
            m.blade_grain_scale,
            m.blade_grain_strength,
        ),
        plate_profile: colour(
            m.plate_edge_shape,
            f64::from(input.emerge_coeff.clamp(0.0, 1.0)),
            f64::from(input.wind_blend),
            f64::from(input.hero_fade),
        ),
        phenology: input.phase,
        leaf_dead: colour(m.leaf_dead_red, m.leaf_dead_green, m.leaf_dead_blue, 1.0),
        mature: colour(
            m.mature_red,
            m.mature_green,
            m.mature_blue,
            m.mature_furrow_strength,
        ),
        mature_radius: colour(
            m.mature_radius,
            m.mature_span,
            m.upper_bark_height,
            m.upper_bark_span,
        ),
        leaf_reflection: colour(r.back_tint[0], r.back_tint[1], r.back_tint[2], r.back),
        bloom_eye: [0.0; 4],
        stalk: [0.0; 4],
        volumetric: colour(
            row.volumetric_fog,
            row.volumetric_height,
            row.volumetric_anisotropy,
            m.leaf_back_pubescence,
        ),
        atmosphere: colour(
            row.sky_glow,
            row.haze_distance,
            super::GROUND_REACH,
            f64::from(input.scatter),
        ),
        ground_dry: colour(
            row.ground_dry_red,
            row.ground_dry_green,
            row.ground_dry_blue,
            row.ground_variation,
        ),
        wind,
        motion_trunk,
        motion_branch,
        motion_gust,
        lighting: crate::light::Lighting {
            sources: input.lighting.sources,
            ..Default::default()
        },
        shedding: telperion_materials::inputs::peel_inputs(m, input.bark_seed),
        atlas_layers: [
            input.atlas_layers[0],
            input.atlas_layers[1],
            if stands {
                input.stood_crown.to_bits()
            } else {
                0
            },
            // Its dead leaves lie only where leaves are drawn.
            if view == View::Whole {
                input.stood_crown.to_bits()
            } else {
                0
            },
        ],
        contact: [
            f32::from(u8::from(input.contact_posed)),
            input.twig_slots.count as f32,
            input.forest_range[0],
            input.forest_range[1],
        ],
        twig: input.twig_slots.slots,
        wind_frame: input.wind_frame,
        leaf_pose: input.leaf_pose,
        inner_bark: colour(
            m.inner_bark_red,
            m.inner_bark_green,
            m.inner_bark_blue,
            m.inner_bark_exposure,
        ),
        moss: [
            m.bark_moss as f32,
            turn,
            rise,
            telperion_materials::BarkBakeInputs::from_material(m).long_fibres(),
        ],
    }
}

/// The four wind/motion uniform rows shared identically by camera passes and
/// the sun's shadow pass. Strength is zeroed in `View::Leaf`.
pub(crate) fn wind_uniforms(
    row: &SceneRow,
    motion: telperion_core::motion::MotionRig,
    wind_time: f32,
    view: View,
) -> [[f32; 4]; 4] {
    let rad = row.wind_direction.to_radians();
    let strength = if view == View::Leaf {
        0.0
    } else {
        row.wind_strength as f32
    };
    [
        [rad.cos() as f32, rad.sin() as f32, strength, wind_time],
        [
            motion.height,
            motion.trunk_compliance,
            motion.trunk_freq,
            row.wind_gust as f32,
        ],
        [
            motion.branch_compliance,
            motion.branch_freq,
            motion.flutter_amp,
            motion.flex_radius,
        ],
        [motion.gust_wavelength, 0.0, 0.0, 0.0],
    ]
}

/// The flowers' block (fn-216): the frame's, drawn by the same leaf shader,
/// with the petals' two colours, the front one also what they pass, no
/// veins, no margin, no mottle, none of the leaf's mirrors and no canopy
/// normal, their eye, and their florets' own box.
fn organ(
    mut u: Uniforms,
    m: &telperion_core::material::MaterialParams,
    reference: telperion_core::foliage::Reference,
    radius: f32,
    prefix: f32,
) -> Uniforms {
    let colour = |r: f64, g: f64, b: f64, w: f32| [r as f32, g as f32, b as f32, w];
    u.leaf_front = colour(
        m.bloom_front_red,
        m.bloom_front_green,
        m.bloom_front_blue,
        u.leaf_front[3],
    );
    u.leaf_back = colour(m.bloom_back_red, m.bloom_back_green, m.bloom_back_blue, 1.0);
    // A petal passes its own colour, not the leaf's (fn-234 R2).
    u.transmission = colour(
        m.bloom_front_red,
        m.bloom_front_green,
        m.bloom_front_blue,
        u.transmission[3],
    );
    // Organ draws can arrive before the family supplies any stalk dimensions.
    u.crown_shade[2] = 1.0;
    u.phenology = [0.0; 4];
    u.leaf_detail[1] = 0.0;
    u.leaf_colour_detail[1] = 0.0;
    u.margin[3] = 0.0;
    // The leaf's mirrors are the leaf's: no petal takes a silver underside
    // or a metallic rim (fn-217 E2).
    u.leaf_reflection[3] = 0.0;
    u.reflectance[2] = 0.0;
    // A petal is lit as its own surface: the normal a leaf bends toward the
    // crown's mass would shade a flower as part of it (fn-217 F3).
    u.canopy[0] = 0.0;
    u.bloom_eye = colour(
        m.bloom_eye_red,
        m.bloom_eye_green,
        m.bloom_eye_blue,
        m.bloom_eye_share as f32,
    );
    // An organ draws no wood, so the wood's rows carry its stalk's colour,
    // with how far it has left the shoot's, and its cup's.
    // A prickle's foot is the bark's colour, which its own rows then hold.
    (u.fissure, u.crest) = (u.bark, u.shoot);
    let [stalk, cup] = m.stalk_colours();
    u.shoot = colour(stalk[0], stalk[1], stalk[2], m.stalk_share as f32);
    u.bark = colour(cup[0], cup[1], cup[2], u.bark[3]);
    // Flowers are thinned by the area they show alone.
    u.shadow_filter[3] = 0.0;
    u.leaf_box_min = colour(reference.min.x, reference.min.y, reference.min.z, radius);
    u.leaf_box_extent = colour(
        reference.extent.x,
        reference.extent.y,
        reference.extent.z,
        prefix.clamp(1e-4, 1.0),
    );
    u
}

/// The picture's axes from the pose it was taken at: where the eye looks, and
/// how far a pixel at the edge of the frame leans off that in each direction.
/// A ray through the frame is the forward axis plus the two, so the sky can be
/// read per pixel without the projection being inverted.
pub(crate) fn axes(camera: &crate::Camera, aspect: f64) -> (Vec3, Vec3, Vec3) {
    let forward = (camera.target - camera.position).normalized();
    let right = forward.cross(Vec3::Y).normalized();
    let up = right.cross(forward);
    let tangent = (camera.field_of_view.to_radians() / 2.0).tan();
    (right * (tangent * aspect), up * tangent, forward)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No petal takes the leaf's mirrors: the organ's block zeroes the
    /// underside's and the margin's reflectance whatever the leaves carry.
    #[test]
    fn the_flowers_take_none_of_the_leaf_s_mirrors() {
        let mut leaves = Uniforms::zeroed();
        leaves.leaf_reflection = [0.9, 0.9, 0.9, 0.8];
        leaves.reflectance = [0.1, 0.2, 0.7, 0.3];
        let m = telperion_core::material::MaterialParams::default();
        let o = organ(
            leaves,
            &m,
            telperion_core::foliage::Reference::default(),
            0.0,
            1.0,
        );
        assert_eq!((o.leaf_reflection[3], o.reflectance[2]), (0.0, 0.0));
        assert_eq!((o.reflectance[0], o.reflectance[1]), (0.1, 0.2));
    }

    /// A petal is lit as its own surface, not bent toward the crown's mass
    /// as a leaf is (fn-217 F3): the organ's block takes no canopy normal
    /// and keeps the leaves' wrap, transmission and sheen.
    #[test]
    fn a_petal_is_lit_as_a_surface_not_as_the_crown_s_mass() {
        let mut leaves = Uniforms::zeroed();
        leaves.canopy = [0.6, 0.3, 0.4, 0.2];
        let m = telperion_core::material::MaterialParams::default();
        let o = organ(
            leaves,
            &m,
            telperion_core::foliage::Reference::default(),
            0.0,
            1.0,
        );
        assert_eq!(o.canopy, [0.0, 0.3, 0.4, 0.2]);
        assert_eq!(o.stalk, [0.0; 4]);
        assert_eq!((leaves.crown_shade[2], o.crown_shade[2]), (0.0, 1.0));
    }

    /// The eye is the flowers' alone (fn-217 F1): the organ's block carries
    /// the material's eye colour and share, the leaves' none.
    #[test]
    fn the_eye_is_the_flowers_alone() {
        let m = telperion_core::material::MaterialParams {
            bloom_eye_red: 0.2,
            bloom_eye_green: 0.15,
            bloom_eye_blue: 0.05,
            bloom_eye_share: 0.3,
            ..Default::default()
        };
        let leaves = Uniforms::zeroed();
        let o = organ(
            leaves,
            &m,
            telperion_core::foliage::Reference::default(),
            0.0,
            1.0,
        );
        assert_eq!(o.bloom_eye, [0.2, 0.15, 0.05, 0.3]);
        assert_eq!(leaves.bloom_eye, [0.0; 4]);
    }

    /// A stalk and its cup leave the shoot's colour by degree, each for its
    /// own; at no share both are the shoot's, as they were before the rows.
    #[test]
    fn a_stalk_and_its_cup_leave_the_shoot_s_colour_by_degree() {
        let drawn = |stalk_share| {
            let m = telperion_core::material::MaterialParams {
                shoot_red: 0.0,
                shoot_green: 0.5,
                shoot_blue: 0.25,
                stalk_red: 1.0,
                stalk_green: 0.5,
                stalk_blue: 0.75,
                cup_red: 0.5,
                cup_green: 0.0,
                cup_blue: 0.25,
                stalk_share,
                ..Default::default()
            };
            let mut leaves = Uniforms::zeroed();
            leaves.bark[3] = 0.8;
            let o = organ(leaves, &m, Default::default(), 0.0, 1.0);
            (o.shoot, o.bark)
        };
        let shoot = |w| [0.0, 0.5, 0.25, w];
        assert_eq!(drawn(0.0), (shoot(0.0), shoot(0.8)));
        assert_eq!(drawn(0.5), ([0.5, 0.5, 0.5, 0.5], [0.25, 0.25, 0.25, 0.8]));
        assert_eq!(drawn(1.0), ([1.0, 0.5, 0.75, 1.0], [0.5, 0.0, 0.25, 0.8]));
    }

    #[test]
    fn pixel_offset_moves_projection_and_rays_together_and_is_exact_at_zero() {
        let mut u = Uniforms::zeroed();
        u.shadow_offset = [0., 1. / 512., 1. / 256., 0.];
        u.view_projection[0] = -0.;
        u.view_projection[11] = -1.;
        u.view_projection[15] = 2.;
        u.ray_right = [2., 0., 0., 0.5];
        u.ray_up = [0., 1., 0., 100.];
        u.ray_forward = [-0., 0., -1., 3.];
        let before = u;
        offset_projection(&mut u, [0., 0.]);
        assert_eq!(bytemuck::bytes_of(&u), bytemuck::bytes_of(&before));
        offset_projection(&mut u, [0.25, -0.25]);
        assert_eq!(u.view_projection[8..10], [-1. / 1024., 1. / 512.]);
        assert_eq!(u.view_projection[12..14], [1. / 512., -1. / 256.]);
        assert_eq!(u.ray_forward, [-1. / 512., 1. / 512., -1., 3.]);
        let phases = [[-0.25, -0.25], [0.25, -0.25], [-0.25, 0.25], [0.25, 0.25]].map(|offset| {
            let mut shifted = before;
            offset_projection(&mut shifted, offset);
            shifted.shadow_offset[3]
        });
        assert_eq!(phases, [-0.375, -0.125, 0.125, 0.375]);
    }

    #[test]
    fn mature_radius_uniform_packs_height_maturation_and_matches_wgsl_layout() {
        let row = SceneRow::default();
        let band_shares = BandShares::default();
        let camera = crate::Camera {
            position: Vec3::new(0.0, 2.0, 5.0),
            target: Vec3::new(0.0, 2.0, 0.0),
            field_of_view: 30.0,
            near: 0.1,
            far: 100.0,
        };
        let light = crate::sun_light(&row, &[]);
        let pack = |material: &MaterialParams, crown: Option<Bounds>, view: View| {
            let stood_crown = if crown.is_none() { 2.5 } else { 0.0 };
            let input = FrameInput {
                row: &row,
                lighting: Default::default(),
                atlas_layers: [0; 2],
                material,
                bark_seed: 0,
                reflection: &Reflection::NONE,
                stalk: [0.0; 4],
                fruit_load: 0.,
                phase: [0.; 4],
                leaf_pose: [0.; 4],
                mask: false,
                section_roundness: 0.0,
                leaf_radius: 0.0,
                leaf_overlap: 0.0,
                band_shares: &band_shares,
                crown,
                stood_crown,
                volumetric_sky: false,
                leaf_reference: Default::default(),
                motion: Default::default(),
                wind_time: 0.0,
                contact_posed: false,
                forest_range: [0.; 2],
                wind_frame: [0., 0., 0., 1.],
                twig_slots: Default::default(),
                foliage_prefix: 1.0,
                scatter: 0.0,
                bank_side: 0.0,
                diagnostic: Default::default(),
                sample_phase: None,
                pixel_offset: [0.; 2],
                hero_fade: 0.0,
                organ_hidden: 0.0,
                far_wind_sway: [0.0; 3],
                wind_blend: 1.0,
                emerge_coeff: 0.0,
            };
            build_uniforms(&input, &camera, (320, 160), &light, view)
        };
        let dormant = pack(&MaterialParams::default(), None, View::Whole);
        assert_eq!(dormant.mature_radius, [0.0, 0.0, 0.0, 0.0]);
        let active = pack(
            &MaterialParams {
                mature_radius: 0.12,
                mature_span: 0.08,
                upper_bark_height: 4.5,
                upper_bark_span: 2.5,
                ..Default::default()
            },
            None,
            View::Whole,
        );
        assert_eq!(active.mature_radius, [0.12, 0.08, 4.5, 2.5]);

        // A crown shades the floor where it is drawn over it. Bare wood
        // keeps the ellipsoid it stands in and none of that shade.
        let crown = Some(Bounds {
            min: Vec3::new(-2.0, 3.0, -2.0),
            max: Vec3::new(2.0, 9.0, 2.0),
        });
        let whole = pack(&MaterialParams::default(), crown, View::Whole);
        let bare = pack(&MaterialParams::default(), crown, View::Bare);
        assert_eq!(whole.crown_radii, [2.0, 3.0, 2.0, 1.0]);
        assert_eq!(bare.crown_radii, [2.0, 3.0, 2.0, 0.0]);
        assert_eq!(dormant.crown_radii, [0.0; 4]);
        // A stump's soil lies as it did under the crown the cut took.
        assert_eq!(dormant.atlas_layers[2..], [2.5_f32.to_bits(); 2]);
        let stump = pack(&MaterialParams::default(), None, View::Bare);
        assert_eq!(stump.atlas_layers[2..], [2.5_f32.to_bits(), 0]);
        assert_eq!(whole.atlas_layers[2..], [0; 2]);
        let leaf = pack(&MaterialParams::default(), None, View::Leaf);
        assert_eq!(leaf.atlas_layers[2..], [0; 2]);

        let module = naga::front::wgsl::parse_str(&crate::shaders::wood(false)).unwrap();
        let (_, ty) = module
            .types
            .iter()
            .find(|(_, ty)| ty.name.as_deref() == Some("Uniforms"))
            .unwrap();
        let naga::TypeInner::Struct { members, span } = &ty.inner else {
            panic!()
        };
        assert_eq!(*span as usize, std::mem::size_of::<Uniforms>());
        assert!(members.iter().any(|m| {
            m.name.as_deref() == Some("mature_radius")
                && m.offset as usize == std::mem::offset_of!(Uniforms, mature_radius)
        }));
    }
}
