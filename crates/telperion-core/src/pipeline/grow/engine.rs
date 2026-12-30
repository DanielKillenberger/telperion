//! Wasm-safe closed-loop 5-pass annual growth cycle (`fn-384`).

use super::arena::{
    compute_arena_stocks, merge_year_cohort, Arena, ArenaStocks, Cohort, Segment, FLAG_ALIVE,
    FLAG_TERMINAL_ALIVE,
};
use super::convert::{stood, summer_limbs};
use super::damage::{sever, CutOutcome, Ended};
use super::dead;
use super::deficit::{finalize_reserve_and_exude, run_deficit_branch};
use super::lean_year::{drop_darkest, shed_costliest, Lit, Turn};
use super::light::{sky_directions_tilted, LightField, LightScratch};
use super::mechanics::{solve_sections, solve_sections_with_scratch, AnnualSnapshot};
use super::pass2::{
    collect_light_deposits, run_pass2a_summer_walled, run_pass2b_turnover, SummerAssimilate,
};
use super::rings::Outline;
use super::rng::{key_mix, parallel_transport, unit_f64, V3};
use super::sag::{
    bend_year, sag_tree, try_sag_tree, try_sag_tree_at_load, Borne, SagScratch, SaggedPose,
};
use super::setting::{Placed, Setting};
use super::shorn;
use super::sinks::build_sink_candidates;
use super::solver::{apply_commit, solve_and_select_proposal, SolverScratch};
use super::trait_curves::smoothstep;
use super::traits::{ModelConstants, Traits};
use super::trim::trim;
use super::unfolded::{Leaves, Unfolded};
use super::wood::Wood;
use super::{CrownSummary, ExternalCanopy, Occluder, Solid};
use crate::math::Transcendental;
#[cfg(test)]
use crate::pipeline::foliage::CanopyParams;
use crate::tree::{CutTool, Grain};
use std::sync::Arc;

/// Fraction of the remaining distance to equilibrium taken in one year.
const TAG_GENOTYPE: u64 = 0x4745_4E4F_5459_5045;
const TAG_SITE_SKY: u64 = 0x5349_5445_534B_5931;
const TAG_TILT: u64 = 0x5449_4C54_454D_4552;
const TAG_YEAR_WEATHER: u64 = 0x5745_4154_4845_5231;

#[inline]
fn genotype_draw(seed: u64, axis: u64) -> f64 {
    // 3-locus additive polygenic draw stretched smoothly via tanh into (-1, 1):
    // zero-mean, C^infinity, bounded, with realistic stand-level spread (sd ≈ 0.57).
    let u1 = unit_f64(key_mix(seed, 0, TAG_GENOTYPE, axis * 3));
    let u2 = unit_f64(key_mix(seed, 0, TAG_GENOTYPE, axis * 3 + 1));
    let u3 = unit_f64(key_mix(seed, 0, TAG_GENOTYPE, axis * 3 + 2));
    let x = (u1 + u2 + u3) * (2.0 / 3.0) - 1.0;
    tanh_fixed(2.2 * x) / tanh_fixed(2.2)
}

#[inline]
fn tanh_fixed(x: f64) -> f64 {
    let e = (2.0 * x).exp_fixed();
    (e - 1.0) / (e + 1.0)
}

/// Smoothly perturb `val` multiplicatively inside the declared closed catalogue
/// interval `[lo, hi]`. Strictly continuous (`C^infinity`), strictly monotonic in
/// `val`, dormant at both endpoints (`val <= lo` or `val >= hi`), and guaranteed
/// bit-for-bit inside `[lo, hi]` even at IEEE-754 adjacent endpoint values.
#[inline]
fn perturb_mul_bounded(val: f64, lo: f64, hi: f64, delta: f64) -> f64 {
    if val <= lo || val >= hi || delta == 0.0 {
        return val;
    }
    let t = (val - lo) / (hi - lo);
    let num = t * delta.exp_fixed();
    (lo + (hi - lo) * (num / (num + (1.0 - t)))).clamp(lo, hi)
}

/// Smoothly perturb `val` additively inside the declared closed catalogue
/// interval `[lo, hi]` via the hyperbolic addition law `(y + u) / (1 + y * u)`.
/// Strictly continuous (`C^infinity`), strictly monotonic in `val`, dormant at
/// both endpoints, and guaranteed bit-for-bit inside `[lo, hi]` even at IEEE-754
/// adjacent endpoint values.
#[inline]
fn perturb_add_bounded(val: f64, lo: f64, hi: f64, delta: f64) -> f64 {
    if val <= lo || val >= hi || delta == 0.0 {
        return val;
    }
    let mid = 0.5 * (lo + hi);
    let half = 0.5 * (hi - lo);
    let y = (val - mid) / half;
    let u = tanh_fixed(delta / half);
    (mid + half * ((y + u) / (1.0 + y * u))).clamp(lo, hi)
}

#[derive(Debug, Clone)]
pub struct GrownTree {
    pub arena: Arena,
    pub light: LightField,
    pub sagged: SaggedPose,
    pub alive: bool,
    pub age: u32,
    pub c_res: f64,
    pub max_eps_flow: f64,
    pub max_eps_stock: f64,
}

/// Incremental annual closed-loop growth state shared by `grow_closed_loop` and
/// interactive `grow in` / `play the year` sessions (`WebGrowth`).
#[cfg_attr(test, derive(Clone))]
pub struct GrowthSession {
    pub(super) traits: Traits,
    pub(super) mc: ModelConstants,
    pub(super) arena: Arena,
    pub(super) stocks: ArenaStocks,
    pub(super) c_res: f64,
    pub(super) alive: bool,
    pub(super) age: u32,
    pub(super) max_eps_flow: f64,
    pub(super) max_eps_stock: f64,
    pub(super) deposits: Vec<(V3, f64)>,
    pub(super) external: Vec<ExternalCanopy>,
    pub(super) occluders: Arc<[Occluder]>,
    pub(super) committed_external: Vec<ExternalCanopy>,
    pub(super) committed_occluders: Arc<[Occluder]>,
    pub(super) light_scratch: LightScratch,
    pub(super) last_light: LightField,
    /// The traits of a year whose stocks and arena are committed and whose creep
    /// is not: a retry after OOM resumes it before advancing or drawing.
    pub(super) pending_creep: Option<Traits>,
    /// Buffers the solver's probes and the annual creep reuse from year to year.
    pub(super) solver_scratch: SolverScratch,
    pub(super) sag_scratch: SagScratch,
    // Delayed rotation of each section. Unlike scratch this survives a pause.
    pub(super) borne: Vec<Borne>,
    /// The wood of one fine shoot by the year it was born in.
    pub(super) shoot_wood: Vec<f64>,
    /// Seeded zero-sum microsite directional sky ray weights (sum == 1.0).
    pub(super) site_sky: [(V3, f64); 9],
    /// How near this seed's wall stands (`pass2::Wall`), apart from its height.
    pub(super) wall_nearness: f64,
    /// AR(1) inter-annual growing-season climate state (survives pause/resume).
    pub(super) climate_z: f64,
}

impl GrowthSession {
    /// Start a fresh seedling session at year 0.
    pub fn begin(mut traits: Traits, mc: ModelConstants, seed: u64) -> Self {
        // Lever 1: 4 orthogonal, zero-mean, smoothly bounded genetic & microsite
        // plasticity axes, all strictly continuous in `Traits` and dormant where zero.
        let key = key_mix(seed, 0, 0x524F_4F54, 0);
        let drive = Segment::drive_draw(key);
        let z_vigor = genotype_draw(seed, 0);
        let z_apical = genotype_draw(seed, 1);
        let z_habit = genotype_draw(seed, 2);
        let z_stand = genotype_draw(seed, 3);

        let activity = traits.branch_activity();
        // Axis 0 — Vigor / site fertility (`shoot_max_m`, `height_scale`, weak `p_max`).
        // Dormant on unbranched columnar monocots (`activity == 0`) and bounded
        // strictly inside declared catalogue ranges (`traits_form.rs`, `traits_wood.rs`).
        traits.shoot_max_m =
            perturb_mul_bounded(traits.shoot_max_m, 0.05, 5.0, 0.08 * activity * z_vigor);
        // Preserve every established seed's response above the former floor.
        let (lo, hi) = if traits.height_scale < 2. {
            (0.25, 2.)
        } else {
            (2., 200.)
        };
        traits.height_scale =
            perturb_mul_bounded(traits.height_scale, lo, hi, 0.10 * activity * z_vigor);
        if traits.crown_arrest > 0.0 && traits.apical_relax_height_m > 0.0 {
            // As with the height, seeds under the former ceiling stay as they were.
            let (lo, hi) = if traits.apical_relax_height_m <= 60. {
                (0., 60.)
            } else {
                (60., 200.)
            };
            traits.apical_relax_height_m = perturb_mul_bounded(
                traits.apical_relax_height_m,
                lo,
                hi,
                0.08 * activity * traits.crown_arrest * z_vigor,
            );
        }
        traits.p_max = perturb_mul_bounded(traits.p_max, 0.05, 5.0, 0.025 * activity * z_vigor);

        // Axis 1 — Apical dominance, sympodial propensity & branching-order plasticity.
        // Log-odds perturbation inside declared intervals keeps plasticity uniform
        // across decurrent broadleaves and excurrent conifers, dormant at endpoints.
        let lam = traits.apical_control;
        let lam_gate = smoothstep(0.05, 0.15, lam) * (1.0 - smoothstep(0.90, 0.99, lam));
        traits.apical_control =
            perturb_mul_bounded(lam, 0.05, 0.99, 0.24 * activity * lam_gate * z_apical);
        traits.pa_step_branch = perturb_mul_bounded(
            traits.pa_step_branch,
            0.01,
            1.0,
            0.18 * activity * lam_gate * z_apical,
        );
        traits.sympodial_abort = perturb_mul_bounded(
            traits.sympodial_abort,
            0.0,
            1.0,
            -0.50 * activity * z_apical,
        );

        // Axis 2 — Branching habit & posture (attenuated smoothly as `branch_activity() -> 0`).
        // Stand-level spread (~±14 deg pitch/insertion, ±26% readiness, wide spread/slenderness).
        traits.branch_readiness = perturb_mul_bounded(
            traits.branch_readiness,
            0.0,
            20.0,
            0.26 * activity * z_habit,
        );
        traits.lateral_angle_target = perturb_add_bounded(
            traits.lateral_angle_target,
            -1.5,
            1.5,
            0.25 * activity * z_habit,
        );
        traits.lateral_pitch_hi = perturb_add_bounded(
            traits.lateral_pitch_hi,
            -1.5,
            1.5,
            0.25 * activity * z_habit,
        );
        traits.insertion_rad =
            perturb_add_bounded(traits.insertion_rad, 0.05, 2.5, -0.22 * activity * z_habit);
        let wall_nearness =
            ((0.28 - 0.16 * traits.whorl_strength) * activity * z_habit).exp_fixed();

        // Axis 3: how closely this seed's neighbours stood (dormant at `0.0` and `1.0`).
        traits.neighbour_closeness = perturb_mul_bounded(
            traits.neighbour_closeness,
            0.0,
            1.0,
            0.40 * activity * z_stand,
        );

        // Lever 2a: Zero-sum microsite directional sky bias (sum == 1.0).
        // Spans balanced open-site crowns (~0.06) to forest-edge asymmetric crowns (~0.185).
        let phi_site = unit_f64(key_mix(seed, 0, TAG_SITE_SKY, 0)) * std::f64::consts::TAU;
        let a_site = 0.06 + 0.125 * unit_f64(key_mix(seed, 0, TAG_SITE_SKY, 1));
        let site_sky = sky_directions_tilted(phi_site, a_site);

        // Lever 2b: Seedling emergence tilt, damped smoothly by high tropism & whorl
        // excurrence and dormant on unbranched columnar axes (`activity == 0`).
        let phi_tilt = unit_f64(key_mix(seed, 0, TAG_TILT, 0)) * std::f64::consts::TAU;
        let u_tilt = unit_f64(key_mix(seed, 0, TAG_TILT, 1));
        let tilt = activity * (1.0 - 0.65 * traits.whorl_strength) * (0.012 + 0.026 * u_tilt)
            / (1.0 + 0.35 * traits.tropism.max(0.0));
        let tilt = tilt + traits.basal_decumbency * (Traits::emergence_tilt(u_tilt) - tilt);
        let (st, ct) = tilt.sin_cos_fixed();
        let (sp, cp) = phi_tilt.sin_cos_fixed();
        let init_heading: V3 = [st * cp, st * sp, ct];
        let init_side = parallel_transport([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], init_heading);
        let initial = traits.first_shoot_m(&mc);
        let init_tip = [
            (init_heading[0] * initial) as f32,
            (init_heading[1] * initial) as f32,
            (init_heading[2] * initial) as f32,
        ];

        let r_ls_0 = traits.r_ls(initial, &mc);
        let a_f = traits.fine_shoot_leaf_m2;
        let v_f_0 = traits.fine_shoot_wood_vol(r_ls_0);
        let mut init_list = Vec::new();
        merge_year_cohort(&mut init_list, 0, mc.seed_init_shoots, a_f, v_f_0);

        let mut arena = Arena {
            segs: vec![Segment {
                parent: u32::MAX,
                drive,
                recruitment: 1.0,
                key,
                base: [0.0, 0.0, 0.0],
                tip: init_tip,
                heading: [
                    init_heading[0] as f32,
                    init_heading[1] as f32,
                    init_heading[2] as f32,
                ],
                side: [
                    init_side[0] as f32,
                    init_side[1] as f32,
                    init_side[2] as f32,
                ],
                length: initial,
                path_len: initial,
                section: 0.0,
                sapwood: 0.0,
                pa: 0.0,
                peak_distal_leaf: 0.0,
                // A short first shoot keeps a full year's collar buds.
                dormant_buds: traits.bud_stock_per_m * traits.shoot_max_m,
                cohort_start: 0,
                cohort_len: init_list.len() as u16,
                birth_year: 0,
                debt_years: 0,
                order: 0,
                flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                wound: 0,
            }],
            cohorts: init_list,
            storage: Vec::new(),
            scars: Vec::new(),
            dead: Vec::new(),
            dead_rings: Vec::new(),
            root_frames: Vec::new(),
            reiter: Vec::new(),
            trims: Vec::new(),
            twig_ends: Vec::new(),
            saws: Vec::new(),
            rings: Default::default(),
            sawn: Vec::new(),
            stood: Default::default(),
            unfolded: None,
            autumn: None,
        };

        let init_snap = AnnualSnapshot::zero_aging(1);
        let init_sol = solve_sections(
            &init_snap,
            &arena.segs,
            &[arena.seg_leaf_area(0)],
            &[arena.seg_fine_vol(0)],
            &[],
            r_ls_0,
            mc.wind_drag_pa,
            &traits,
        );
        arena.segs[0].section = init_sol.t_final[0];
        arena.segs[0].sapwood = init_sol.s_final[0];

        let stocks = compute_arena_stocks(&arena, &traits);
        let c_res = mc.seed_init_nsc;
        let last_light = LightField::build(&[], traits.extinction_k);

        Self {
            traits,
            mc,
            arena,
            stocks,
            c_res,
            alive: true,
            age: 0,
            max_eps_flow: 0.0,
            max_eps_stock: 0.0,
            deposits: Vec::new(),
            external: Vec::new(),
            occluders: Arc::default(),
            committed_external: Vec::new(),
            committed_occluders: Arc::default(),
            light_scratch: LightScratch::default(),
            last_light,
            pending_creep: None,
            solver_scratch: SolverScratch::default(),
            sag_scratch: SagScratch::default(),
            borne: Vec::new(),
            shoot_wood: vec![v_f_0],
            site_sky,
            wall_nearness,
            climate_z: 0.0,
        }
    }

    pub fn crown_summary(&self) -> CrownSummary {
        CrownSummary::measure(&self.arena, self.traits.extinction_k)
    }

    pub fn set_external_canopies(&mut self, canopies: Vec<ExternalCanopy>) {
        self.external = canopies;
    }

    pub fn set_occluders(&mut self, occluders: Vec<Occluder>) {
        self.occluders = occluders.into();
    }

    #[cfg(feature = "geometry")]
    pub(crate) fn committed_external_canopies(&self) -> &[ExternalCanopy] {
        &self.committed_external
    }

    #[cfg(feature = "geometry")]
    pub(crate) fn committed_occluders(&self) -> &Arc<[Occluder]> {
        &self.committed_occluders
    }

    #[cfg(test)]
    pub fn cut(&mut self, region: &Solid, canopy: &CanopyParams) -> crate::Result<CutOutcome> {
        let marks = (&CutTool::default(), Grain::default());
        self.cut_with(
            region,
            Setting::plain(canopy),
            marks,
            &super::rings::Undrawn,
        )
    }

    /// Removes every part of the tree inside `region`, tested against its
    /// limbs and then its twigs where `setting` draws them in summer, until
    /// nothing is left inside. What stays hangs as it hung until the next year
    /// bends the wood by the load it lost. The stocks are restated after each
    /// pass, and a failed pass leaves the passes before it whole. `outline` says
    /// how the limbs are drawn where the cut meets them: their ends keep it.
    pub fn cut_with(
        &mut self,
        region: &Solid,
        setting: Setting,
        (tool, grain): (&CutTool, Grain),
        outline: &dyn Outline,
    ) -> crate::Result<CutOutcome> {
        region.validate("cut region")?;
        tool.validate()?;
        let mut total = CutOutcome::default();
        let c_res_before = self.c_res;
        let mut ended = Ended::default();
        let canopy = setting.canopy;
        let known = &self.arena.stood;
        let mut before = (known.year == self.age && self.age > 0).then(|| known.clone());
        let mut first = self.arena.unfolded.clone();
        let (mut dead, mut shorn) = (None, None);
        loop {
            let pose = self.try_sag()?;
            if before.is_none() {
                let (arena, light) = (&self.arena, &self.last_light);
                before = Some(stood(arena, light, &pose, self.age, &self.traits, setting)?.into());
            }
            let before = before.as_ref().expect("read above");
            let limbs = summer_limbs(&self.arena, &pose, self.age, &self.traits, canopy)?;
            let placed = Placed::of(setting, &limbs, before, &self.traits)?;
            let (light, traits) = (&self.last_light, &self.traits);
            if first.is_none() {
                let leaves = Unfolded::on(&self.arena, &limbs, &pose, light, traits)?;
                first = Some(leaves.into());
            }
            let leaves = Leaves {
                first: first.clone().expect("read above"),
                pose: &pose,
                light,
                traits,
            };
            if dead.is_none() {
                // Asked of the tree as it was shown, before any of it goes.
                let found = (&pose, &limbs, &placed, before);
                let year = (self.age, &self.traits);
                dead = Some(dead::meets(&self.arena, found, (region, outline), year)?);
                let found = (&limbs, &placed, before);
                let made = (self.age, tool, grain);
                let twigs = shorn::drawn(&self.arena, &leaves, found, (region, outline), made)?;
                shorn = Some(twigs);
            }
            let mut pass = sever(
                &mut self.arena,
                (&limbs, &placed, before, outline),
                &leaves,
                region,
                &mut self.c_res,
                &mut ended,
                (self.age, tool, grain),
            )?;
            if pass.is_none() {
                pass = trim(
                    &mut self.arena,
                    &leaves,
                    limbs,
                    &placed,
                    (region, shorn.as_ref().expect("asked above")),
                    &mut self.c_res,
                    (self.age, tool, grain),
                )?;
            }
            let Some(pass) = pass else {
                total.severed += self
                    .arena
                    .dead_cut(dead.as_ref().expect("asked above"), (self.age, tool, grain));
                if total.removed_reserve > 0.0 {
                    // Reconcile multi-pass reserve accounting under one subtraction
                    // so `self.c_res == c_res_before - total.removed_reserve` holds
                    // bit-for-bit across multi-pass cuts.
                    let removed = (c_res_before - self.c_res).max(0.0);
                    total.removed_reserve = removed;
                    self.c_res = c_res_before - removed;
                }
                if let (Some(last), true) = (&mut self.arena.autumn, self.arena.unfolded.is_some())
                {
                    Arc::make_mut(last).cut.get_or_insert(setting.keeps);
                }
                return Ok(total);
            };
            self.arena.stood = before.clone();
            first = self.arena.unfolded.clone();
            compact_dead(&mut self.arena, &mut self.borne);
            self.arena
                .keep_dead(&[], self.age, self.traits.dead_wood_years_per_cm);
            self.stocks = compute_arena_stocks(&self.arena, &self.traits);
            total.severed += pass.severed;
            total.removed_segments += pass.removed_segments;
            total.removed_carbon += pass.removed_carbon;
            total.removed_reserve += pass.removed_reserve;
        }
    }

    /// The face `tool` would leave along `plane` on the wood `segment` names
    /// (`tree_with_owners`), in the tree's own frame, Y up. The tree stays whole.
    #[cfg(feature = "geometry")]
    pub(crate) fn face_on(
        &self,
        segment: u32,
        plane: crate::tree::SawPlane,
        (tool, grain): (&CutTool, Grain),
    ) -> crate::tree::CutFace {
        let n = plane.normal;
        let plane = ([n.x, -n.z, n.y], plane.offset);
        let made = (self.age, tool, grain);
        let living = self.arena.segs.len();
        if segment as usize >= living {
            let stroke = super::trim::Stroke::made(plane, made);
            return self.arena.dead_face(segment as usize - living, &stroke, 0);
        }
        let sawn = super::damage::sawn(
            &self.arena,
            segment as usize,
            Default::default(),
            plane,
            made,
        );
        super::rings::face_of(&self.arena, &sawn, 0)
    }

    /// Whole years simulated so far.
    pub fn committed(&self) -> u32 {
        self.age
    }

    #[cfg(test)]
    pub(crate) fn mark_pending_creep_for_test(&mut self) {
        self.pending_creep = Some(self.traits);
    }

    /// All that is this tree and no buffer it works in, to compare.
    #[cfg(test)]
    pub(super) fn state(&self) -> String {
        let given = (&self.traits, &self.mc, &self.site_sky, self.wall_nearness);
        let scales = self.climate_z;
        let stocks = (&self.stocks, self.c_res, self.alive, self.age);
        let errors = (self.max_eps_flow, self.max_eps_stock);
        let near = (&self.external, &self.occluders);
        let committed = (&self.committed_external, &self.committed_occluders);
        let wood = (&self.arena, &self.borne, &self.shoot_wood);
        let light = (&self.last_light, &self.pending_creep);
        format!("{given:?}{scales:?}{stocks:?}{errors:?}{near:?}{committed:?}{wood:?}{light:?}")
    }

    #[cfg(test)]
    pub(crate) fn step_year_for_test(&mut self) -> crate::Result<()> {
        self.step_year()
    }

    /// The traits, for one year unlike the others.
    #[cfg(test)]
    pub(super) fn traits_mut(&mut self) -> &mut Traits {
        &mut self.traits
    }

    /// Traits of this session.
    pub fn traits(&self) -> &Traits {
        &self.traits
    }

    /// Lets go of the buffers a year works in, which are reused only within one
    /// call: a forest waits between years with hundreds of trees, and they are
    /// twice what the tree itself holds.
    fn release_growth_scratch(&mut self) {
        self.deposits = Vec::new();
        self.light_scratch = LightScratch::default();
        self.solver_scratch = SolverScratch::default();
        self.sag_scratch = SagScratch::default();
    }

    /// Bytes of what is the tree here, without the buffers a year works in.
    pub(crate) fn held(&self) -> usize {
        let a = &self.arena;
        let wood = size_of_val(&*a.segs) + size_of_val(&*a.cohorts) + size_of_val(&*self.borne);
        let wood = wood + size_of_val(&*a.dead) + a.dead_rings.len();
        let organs = size_of_val(&*a.storage) + size_of_val(&*a.scars) + size_of_val(&*a.reiter);
        let stood = a.stood.a_cut();
        let stood = stood.map_or(0, |s| size_of_val(s) + size_of_val(&*s.coats));
        let leaves = a.unfolded.as_ref();
        let leaves = leaves.map_or(0, |l| size_of_val(&**l) + l.held());
        let leaves = leaves + a.autumn.as_ref().map_or(0, |last| last.held());
        let sawn = size_of_val(&*a.sawn) + stood + leaves;
        let cuts =
            size_of_val(&*a.trims) + size_of_val(&*a.twig_ends) + size_of_val(&*a.saws) + sawn;
        let light = size_of_val(&*self.last_light.light) + size_of_val(&*self.last_light.density);
        wood + organs + cuts + light + a.rings.bytes() + size_of_val(&*a.root_frames)
    }

    /// Borrow the committed segment arena without cloning.
    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    /// Borrow the most recent light field without cloning.
    pub fn last_light(&self) -> &LightField {
        &self.last_light
    }

    /// Compute the sagged pose fallibly at seasonal foliage load (`leaf_load` in `[0, 1]`).
    /// Refuses to expose an incompletely committed year whose annual creep is still pending.
    pub fn try_sag_at(&self, leaf_load: f64) -> crate::Result<SaggedPose> {
        if self.pending_creep.is_some() {
            return Err(crate::Error::Memory {
                store: "sag pose",
                needed: (self.arena.segs.len() as u64).saturating_mul(160),
            });
        }
        try_sag_tree_at_load(&self.arena, &self.traits, leaf_load)
    }

    /// Compute the sagged pose fallibly at full summer foliage load (`1.0`).
    pub fn try_sag(&self) -> crate::Result<SaggedPose> {
        if self.pending_creep.is_some() {
            return Err(crate::Error::Memory {
                store: "sag pose",
                needed: (self.arena.segs.len() as u64).saturating_mul(160),
            });
        }
        try_sag_tree(&self.arena, &self.traits)
    }

    /// Advance the session incrementally up to `target_age` whole years, returning
    /// `Error::Memory` if a required annual allocation fails. If a prior call failed
    /// during annual creep, retries resume and complete that creep before advancing.
    /// An unsound occluder is refused first, whatever the age asked for.
    pub fn try_grow_to(&mut self, target_age: u32) -> crate::Result<()> {
        let collar = self.arena.segs[0].base_v3();
        for solid in self.occluders.iter() {
            solid.check(collar)?;
        }
        for neighbor in &self.external {
            neighbor.validate()?;
        }
        let grown = self.grow_years(target_age);
        self.release_growth_scratch(); // above all where memory ran out
        grown
    }

    fn grow_years(&mut self, target_age: u32) -> crate::Result<()> {
        self.creep()?;
        for _ in self.age..target_age {
            self.step_year()?;
        }
        self.committed_external = self.external.clone();
        self.committed_occluders = Arc::clone(&self.occluders);
        Ok(())
    }

    /// Advance the session incrementally up to `target_age` whole years (native helper).
    pub fn grow_to(&mut self, target_age: u32) {
        self.try_grow_to(target_age)
            .expect("native growth allocation");
    }

    /// Bake annual living wood biomechanics (creep, torsion, shade opening,
    /// reaction-wood straightening) into live segment geometry — lengths and
    /// sections stay invariant so carbon stocks conserve to machine precision.
    fn creep(&mut self) -> crate::Result<()> {
        if let Some(traits) = &self.pending_creep {
            bend_year(
                &mut self.arena,
                traits,
                &mut self.borne,
                &mut self.sag_scratch,
            )?;
            self.pending_creep = None;
        }
        Ok(())
    }

    /// Advance one annual growth cycle in place.
    fn step_year(&mut self) -> crate::Result<()> {
        self.commit_year()?;
        self.creep()
    }

    /// The year's carbon, wood and shoots. Its creep is left pending, so that
    /// all it worked with is gone when creep takes its own buffers.
    fn commit_year(&mut self) -> crate::Result<()> {
        let y = self.age + 1;
        if !self.alive {
            self.age = y;
            (self.arena.unfolded, self.arena.autumn) = (None, None);
            return Ok(());
        }
        let mc = &self.mc;
        let year_u16 = y as u16;
        let h_tree = collect_light_deposits(&self.arena, &self.traits, mc, &mut self.deposits);
        let traits = &self.traits.matured(h_tree, mc);

        // Lever 4: AR(1)-correlated inter-annual growing-season weather multiplier
        // (unit-mean log-space, smoothly bounded inside [0.87, 1.15], independent of traits).
        // Compute `next_climate_z` locally and commit it alongside `self.age` ONLY after
        // the fallible light-field allocation succeeds, so retrying an OOM year is bit-exact.
        let root_key = self.arena.segs[0].key;
        let eps = 2.0 * unit_f64(key_mix(root_key, u64::from(y), TAG_YEAR_WEATHER, 0)) - 1.0;
        const AR1_PHI: f64 = 0.45;
        const AR1_INNOV: f64 = 0.893_028_554_974_587_6; // sqrt(1 - 0.45^2)
        let next_climate_z = AR1_PHI * self.climate_z + AR1_INNOV * eps;
        let clim = tanh_fixed(0.95 * next_climate_z);
        let yr_mod = ((0.14 * clim - 0.0025) * traits.branch_activity()).exp_fixed();
        let a_f = traits.fine_shoot_leaf_m2;
        let light = LightField::try_build_with_neighbors_and_sky(
            &self.deposits,
            traits.extinction_k,
            &mut self.light_scratch,
            &self.external,
            &self.occluders,
            Wood::around(h_tree, traits.neighbours(), traits.extinction_k),
            &self.site_sky,
        )?;
        let column = self.arena.rings.column(self.arena.segs.len())?;
        // Shade from the side strengthens the leader, and what stands there
        // keeps the wind off as well.
        let taken = light.taken_from_stem(h_tree);
        let apical_control = traits.apical_control;
        let (lit_by, lit_in) = (traits, mc);
        let traits = &traits.shaded(taken, mc);
        let mc = &mc.sheltered(taken);

        let r_ls = traits.r_ls(h_tree, mc);
        let n_sap = traits.n_sap(y, mc);
        let v_f = traits.fine_shoot_wood_vol(r_ls);
        let c_shoot = traits.fine_shoot_build_cost(r_ls);
        self.shoot_wood.push(v_f);

        let summed = |arena: &mut Arena, light: &LightField| {
            run_pass2a_summer_walled(
                arena,
                light,
                r_ls,
                n_sap,
                self.wall_nearness,
                apical_control,
                traits,
                mc,
            )
        };
        let mut light = light;
        let peaks: Vec<f64> = self.arena.segs.iter().map(|s| s.peak_distal_leaf).collect();
        let mut summer = summed(&mut self.arena, &light);
        let reserve = self.c_res;
        let pays = |arena: &Arena, summer: &mut SummerAssimilate| {
            summer.c_gross + reserve >= summer.r_maint_due
                || shed_costliest(arena, summer, reserve, traits)
        };
        let turn = Turn {
            year: y,
            r_ls,
            n_sap,
            traits,
            mc,
        };
        let mut alive = pays(&self.arena, &mut summer);
        // The leaves dropped before the year's own turn, as carbon.
        let mut l_dropped = 0.0;
        if !alive || !turn.leaves_a_leaf(&self.arena, &light, &summer) {
            // All of its leaves would go at once, judged in each other's shade.
            let mut relit = |mut arena: Arena| {
                collect_light_deposits(&arena, lit_by, lit_in, &mut self.deposits);
                let light = LightField::try_build_with_neighbors_and_sky(
                    &self.deposits,
                    traits.extinction_k,
                    &mut self.light_scratch,
                    &self.external,
                    &self.occluders,
                    Wood::around(h_tree, traits.neighbours(), traits.extinction_k),
                    &self.site_sky,
                )?;
                let summer = summed(&mut arena, &light);
                Ok(Lit {
                    arena,
                    light,
                    summer,
                })
            };
            let search = drop_darkest(&self.arena, &summer, &mut relit, |lit| {
                pays(&lit.arena, &mut lit.summer)
                    && turn.leaves_a_leaf(&lit.arena, &lit.light, &lit.summer)
            })
            .and_then(|left| match left {
                None if !alive => drop_darkest(&self.arena, &summer, &mut relit, |lit| {
                    pays(&lit.arena, &mut lit.summer)
                }),
                left => Ok(left),
            });
            // The summer raised these; a year that fails leaves no trace.
            let left = search.inspect_err(|_| {
                for (s, peak) in self.arena.segs.iter_mut().zip(&peaks) {
                    s.peak_distal_leaf = *peak;
                }
            })?;
            if let Some(lit) = left {
                let kept = compute_arena_stocks(&lit.arena, traits);
                l_dropped = self.stocks.total - kept.total;
                (self.arena, light, summer, alive) = (lit.arena, lit.light, lit.summer, true);
            }
        }
        // Every fallible step is behind: the year counts.
        self.age = y;
        (self.arena.unfolded, self.arena.autumn) = (None, None);
        self.climate_z = next_climate_z;
        if !alive {
            let n = self.arena.segs.len();
            let mut l_litter = 0.0f64;
            let mut empty_cohorts = vec![Vec::new(); n];
            for i in 0..n {
                if !self.arena.segs[i].alive() {
                    continue;
                }
                let a = self.arena.seg_leaf_area(i);
                let fv = self.arena.seg_fine_vol(i);
                l_litter += a * traits.lma_c * (1.0 + traits.fine_root_ratio);
                if fv > 0.0 {
                    empty_cohorts[i].push(Cohort {
                        birth_year: year_u16,
                        shoot_count: 0,
                        leaf_area: 0.0,
                        wood_vol: fv,
                    });
                }
            }
            self.arena.replace_all_cohorts(empty_cohorts);
            self.alive = false;
            self.c_res = 0.0;
            let new_stocks = compute_arena_stocks(&self.arena, traits);
            let eps_stock = (new_stocks.total - (self.stocks.total - l_litter)).abs()
                / self.stocks.total.max(mc.eps_div);
            self.max_eps_stock = self.max_eps_stock.max(eps_stock);
            self.last_light = light;
            self.committed_external = self.external.clone();
            self.committed_occluders = Arc::clone(&self.occluders);
            return Ok(());
        }

        let c_in = summer.c_gross + self.c_res;
        let r_maint_paid = summer.r_maint_due;
        let c_pool = c_in - r_maint_paid;
        let years_per_cm = traits.dead_wood_years_per_cm;
        let ended = (years_per_cm > 0.0).then(|| self.arena.ended_early(y));
        let p2b = run_pass2b_turnover(&mut self.arena, &summer, &light, r_ls, n_sap, y, traits, mc);
        let n = self.arena.segs.len();

        let base_full = solve_sections_with_scratch(
            &p2b.snapshot,
            &self.arena.segs,
            &p2b.rep_leaf,
            &p2b.rep_fvol,
            &[],
            r_ls,
            mc.wind_drag_pa,
            traits,
            &mut self.solver_scratch.sections,
        );
        let c_fol_rep = (p2b.total_rep_shoots as f64) * c_shoot;
        let c_base_full = c_fol_rep + base_full.c_wood;

        let (d_b_built, r_growth, c_exude, c_res_next) = if c_pool < c_base_full {
            let dc = run_deficit_branch(
                &mut self.arena,
                &p2b.snapshot,
                &p2b.cohorts,
                &p2b.surv_leaf,
                &p2b.surv_fvol,
                &p2b.n_rep,
                p2b.total_rep_shoots,
                &summer.p_mid,
                &summer.c_be_mid,
                c_pool,
                r_ls,
                year_u16,
                traits,
                mc,
            );
            (dc.d_b_built, dc.r_growth, dc.c_exude, dc.c_res_next)
        } else {
            let add_shoots = p2b.n_rep;
            let mut shoots_after_p2 = vec![0u32; n];
            for i in 0..n {
                if !self.arena.segs[i].alive() {
                    continue;
                }
                shoots_after_p2[i] = p2b.surv_shoots[i].saturating_add(add_shoots[i]);
            }
            let c_avail = (c_pool - c_base_full).max(0.0);
            let cands = if c_avail > mc.eps_div {
                build_sink_candidates(
                    &self.arena,
                    &summer,
                    &p2b.n_cap_by_seg,
                    &shoots_after_p2,
                    &light,
                    r_ls,
                    n_sap,
                    y,
                    yr_mod,
                    c_avail,
                    traits,
                    mc,
                )
            } else {
                Vec::new()
            };

            if cands.is_empty() {
                for i in 0..n {
                    if self.arena.segs[i].alive() {
                        self.arena.segs[i].section = base_full.t_final[i];
                        self.arena.segs[i].sapwood = base_full.s_final[i];
                    }
                }
                self.arena.commit_storage(&base_full.st_final);
                self.arena
                    .commit_flat_cohorts(&p2b.cohorts, &add_shoots, year_u16, a_f, v_f);
                let d_b = base_full.d_b_wood * (1.0 + traits.coarse_root_ratio)
                    + c_fol_rep / (1.0 + traits.growth_resp);
                let r_g = d_b * traits.growth_resp;
                let (rn, ex) = finalize_reserve_and_exude(c_avail, &self.arena, traits);
                (d_b, r_g, ex, rn)
            } else {
                let c_wood_base = base_full.c_wood;
                let outcome = solve_and_select_proposal(
                    &p2b.snapshot,
                    &self.arena.segs,
                    &self.arena.reiter,
                    &p2b.rep_leaf,
                    &p2b.rep_fvol,
                    base_full,
                    c_wood_base,
                    &cands,
                    c_avail,
                    r_ls,
                    y,
                    traits,
                    mc,
                    &mut self.solver_scratch,
                );
                let d_b = outcome.sections.d_b_wood * (1.0 + traits.coarse_root_ratio)
                    + (c_fol_rep + outcome.proposal.c_fol_fine_new) / (1.0 + traits.growth_resp);
                let r_g = d_b * traits.growth_resp;
                let spent = c_base_full + outcome.cost_growth;
                apply_commit(
                    &mut self.arena,
                    p2b.cohorts,
                    add_shoots,
                    outcome,
                    r_ls,
                    year_u16,
                    traits,
                );
                let c_left = (c_pool - spent).max(0.0);
                let (rn, ex) = finalize_reserve_and_exude(c_left, &self.arena, traits);
                (d_b, r_g, ex, rn)
            }
        };

        if traits.roots.adventitious_rooting > 0. && traits.coarse_root_ratio > 0. {
            let frames = &mut self.arena.root_frames;
            let new_wood = &self.arena.segs[frames.len()..];
            frames.extend(new_wood.iter().map(|s| [s.base, s.tip]));
        }
        // A wound's release halves once the year's buds have answered it.
        for s in &mut self.arena.segs {
            s.wound >>= 1;
        }
        self.arena
            .rings
            .record(column, &self.arena.segs, &p2b.snapshot.t_prev);
        if let Some(ended) = ended {
            self.arena.keep_dead(&ended, y, years_per_cm);
        }
        if p2b.detached_count > 0 {
            compact_dead(&mut self.arena, &mut self.borne);
        }

        let new_stocks = compute_arena_stocks(&self.arena, traits);
        let flow_rhs = r_maint_paid + r_growth + d_b_built + c_res_next + c_exude;
        let eps_flow = (c_in - flow_rhs).abs() / c_in.max(mc.eps_div);
        let eps_stock =
            (new_stocks.total - (self.stocks.total + d_b_built - p2b.l_litter - l_dropped)).abs()
                / self.stocks.total.max(mc.eps_div);
        self.max_eps_flow = self.max_eps_flow.max(eps_flow);
        self.max_eps_stock = self.max_eps_stock.max(eps_stock);
        self.stocks = new_stocks;
        self.c_res = c_res_next;
        self.last_light = light;
        self.committed_external = self.external.clone();
        self.committed_occluders = Arc::clone(&self.occluders);

        self.pending_creep = Some(*traits);
        Ok(())
    }

    /// Snapshot the current committed year as a `GrownTree` for rendering/conversion.
    pub fn snapshot(&self) -> GrownTree {
        let sagged = sag_tree(&self.arena, &self.traits);
        GrownTree {
            arena: self.arena.clone(),
            light: self.last_light.clone(),
            sagged,
            alive: self.alive,
            age: self.age,
            c_res: self.c_res,
            max_eps_flow: self.max_eps_flow,
            max_eps_stock: self.max_eps_stock,
        }
    }

    /// Consume the session into its final `GrownTree` without cloning the arena.
    pub fn into_grown(self) -> GrownTree {
        let sagged = sag_tree(&self.arena, &self.traits);
        GrownTree {
            arena: self.arena,
            light: self.last_light,
            sagged,
            alive: self.alive,
            age: self.age,
            c_res: self.c_res,
            max_eps_flow: self.max_eps_flow,
            max_eps_stock: self.max_eps_stock,
        }
    }
}

/// Grow one tree for `age` years under the closed-loop carbon, hydraulic, and mechanical model.
pub fn grow_closed_loop(traits: &Traits, mc: &ModelConstants, seed: u64, age: u32) -> GrownTree {
    let mut session = GrowthSession::begin(*traits, *mc, seed);
    session.grow_to(age);
    session.into_grown()
}

/// Drops dead segments and their wood strain together, in the arena's stable
/// order. New segments form a suffix whose initial strain is zero and is
/// appended by the creep pass.
fn compact_dead(arena: &mut Arena, borne: &mut Vec<Borne>) {
    let mut old = arena.segs.iter();
    borne.retain(|_| old.next().unwrap().alive());
    arena.compact_dead();
}

#[cfg(test)]
#[path = "engine_tests.rs"]
mod tests;
