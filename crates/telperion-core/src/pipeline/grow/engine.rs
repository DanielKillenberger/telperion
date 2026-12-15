//! Wasm-safe closed-loop 5-pass annual growth cycle (`fn-384`).

use super::arena::{
    compute_arena_stocks, merge_year_cohort, Arena, ArenaStocks, Cohort, Segment, FLAG_ALIVE,
    FLAG_TERMINAL_ALIVE,
};
use super::damage::{sever, CutOutcome};
use super::deficit::{finalize_reserve_and_exude, run_deficit_branch};
use super::light::{LightField, LightScratch};
use super::mechanics::{solve_sections, solve_sections_with_scratch, AnnualSnapshot};
use super::pass2::{collect_light_deposits, run_pass2a_summer, run_pass2b_turnover};
use super::rng::{key_mix, V3};
use super::sag::{
    apply_annual_creep, sag_tree, try_sag_tree, try_sag_tree_at_load, SagScratch, SaggedPose,
};
use super::sinks::build_sink_candidates;
use super::solver::{apply_commit, solve_and_select_proposal, SolverScratch};
use super::traits::{ModelConstants, Traits};
use super::{CrownSummary, ExternalCanopy, Occluder, Solid};
use std::sync::Arc;

/// Fraction of the remaining distance to equilibrium taken in one year.
const ANNUAL_CREEP_FRAC: f64 = 0.12;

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
pub struct GrowthSession {
    traits: Traits,
    mc: ModelConstants,
    arena: Arena,
    stocks: ArenaStocks,
    c_res: f64,
    alive: bool,
    age: u32,
    max_eps_flow: f64,
    max_eps_stock: f64,
    deposits: Vec<(V3, f64)>,
    external: Vec<ExternalCanopy>,
    occluders: Arc<[Occluder]>,
    committed_external: Vec<ExternalCanopy>,
    committed_occluders: Arc<[Occluder]>,
    light_scratch: LightScratch,
    last_light: LightField,
    /// True if the last annual step updated stocks/arena but its final creep pass
    /// failed on OOM, so retries resume creep before advancing or drawing.
    pending_creep: bool,
    /// Buffers the solver's probes and the annual creep reuse from year to year.
    solver_scratch: SolverScratch,
    sag_scratch: SagScratch,
    // Delayed rotation of each section. Unlike scratch this survives a pause.
    strain: Vec<[f32; 3]>,
}

impl GrowthSession {
    /// Start a fresh seedling session at year 0.
    pub fn begin(mut traits: Traits, mc: ModelConstants, seed: u64) -> Self {
        // Correlate the seedling's apical dominance with the competition
        // inherited by its axes. Keep the perturbation inside the trait range.
        let key = key_mix(seed, 0, 0x524F_4F54, 0);
        let drive = Segment::drive_draw(key);
        let lam = traits.apical_control;
        let activity = traits.branch_activity();
        traits.apical_control += activity * (lam - 0.05) * (0.99 - lam) * 0.25 * f64::from(drive);
        let r_ls_0 = traits.r_ls(traits.shoot_max_m, &mc);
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
                tip: [0.0, 0.0, traits.shoot_max_m as f32],
                heading: [0.0, 0.0, 1.0],
                side: [1.0, 0.0, 0.0],
                length: traits.shoot_max_m,
                path_len: traits.shoot_max_m,
                section: 0.0,
                sapwood: 0.0,
                pa: 0.0,
                peak_distal_leaf: 0.0,
                dormant_buds: traits.bud_stock_per_m * traits.shoot_max_m,
                cohort_start: 0,
                cohort_len: init_list.len() as u16,
                birth_year: 0,
                bare_years: 0,
                order: 0,
                flags: FLAG_ALIVE | FLAG_TERMINAL_ALIVE,
                wound: 0,
            }],
            cohorts: init_list,
        };

        super::basal::seat_stems(&mut arena, &traits, &mc, a_f, v_f_0);

        let n = arena.segs.len();
        let leaf: Vec<f64> = (0..n).map(|i| arena.seg_leaf_area(i)).collect();
        let fine: Vec<f64> = (0..n).map(|i| arena.seg_fine_vol(i)).collect();
        let init_snap = AnnualSnapshot::zero_aging(n);
        let init_sol = solve_sections(
            &init_snap,
            &arena.segs,
            &leaf,
            &fine,
            &[],
            r_ls_0,
            mc.wind_drag_pa,
            &traits,
        );
        for (i, s) in arena.segs.iter_mut().enumerate() {
            // A stem growing in starts on its share of a stem's first wood.
            let share = f64::from(s.recruitment);
            s.section = init_sol.t_final[i] * share;
            s.sapwood = init_sol.s_final[i] * share;
        }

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
            pending_creep: false,
            solver_scratch: SolverScratch::default(),
            sag_scratch: SagScratch::default(),
            strain: Vec::new(),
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

    /// Removes every part of the tree inside `region`, tested against the
    /// summer pose it is drawn in. Wood springs back as its load goes, so the
    /// passes repeat until nothing is left inside. The stocks are restated
    /// after each pass, and a failed pass leaves the passes before it whole.
    pub fn cut(&mut self, region: &Solid) -> crate::Result<CutOutcome> {
        region.validate("cut region")?;
        let mut total = CutOutcome::default();
        let mut ended = std::collections::BTreeSet::new();
        loop {
            let pose = self.try_sag()?;
            let pass = sever(
                &mut self.arena,
                &pose,
                region,
                &mut self.c_res,
                &self.traits,
                &mut ended,
            )?;
            let Some(pass) = pass else {
                return Ok(total);
            };
            compact_dead(&mut self.arena, &mut self.strain);
            self.stocks = compute_arena_stocks(&self.arena, &self.traits);
            total.severed += pass.severed;
            total.removed_segments += pass.removed_segments;
            total.removed_carbon += pass.removed_carbon;
            total.removed_reserve += pass.removed_reserve;
        }
    }

    /// Whole years simulated so far.
    pub fn committed(&self) -> u32 {
        self.age
    }

    #[cfg(test)]
    pub(crate) fn mark_pending_creep_for_test(&mut self) {
        self.pending_creep = true;
    }

    /// Traits of this session.
    pub fn traits(&self) -> &Traits {
        &self.traits
    }

    /// Releases annual stepping scratch buffers once a session has reached its
    /// final age (`drawn` / `try_sag_at` only read `arena`, `last_light`, and `traits`).
    pub fn release_growth_scratch(&mut self) {
        self.deposits = Vec::new();
        self.light_scratch = LightScratch::default();
        self.solver_scratch = SolverScratch::default();
        self.sag_scratch = SagScratch::default();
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
        if self.pending_creep {
            return Err(crate::Error::Memory {
                store: "sag pose",
                needed: (self.arena.segs.len() as u64).saturating_mul(160),
            });
        }
        try_sag_tree_at_load(&self.arena, &self.traits, leaf_load)
    }

    /// Compute the sagged pose fallibly at full summer foliage load (`1.0`).
    pub fn try_sag(&self) -> crate::Result<SaggedPose> {
        if self.pending_creep {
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
        if self.pending_creep {
            apply_annual_creep(
                &mut self.arena,
                &self.last_light,
                &self.traits,
                ANNUAL_CREEP_FRAC,
                &mut self.strain,
                &mut self.sag_scratch,
            )?;
            self.pending_creep = false;
        }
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

    /// Advance one annual growth cycle in place.
    fn step_year(&mut self) -> crate::Result<()> {
        let y = self.age + 1;
        if !self.alive {
            self.age = y;
            return Ok(());
        }
        let mc = &self.mc;
        let year_u16 = y as u16;
        let h_tree = collect_light_deposits(&self.arena, &self.traits, mc, &mut self.deposits);
        let traits = &self.traits.matured(h_tree, mc);
        let a_f = traits.fine_shoot_leaf_m2;
        let light = LightField::try_build_with_neighbors(
            &self.deposits,
            traits.extinction_k,
            &mut self.light_scratch,
            &self.external,
            &self.occluders,
        )?;
        self.age = y;

        let r_ls = traits.r_ls(h_tree, mc);
        let n_sap = traits.n_sap(y, mc);
        let v_f = traits.fine_shoot_wood_vol(r_ls);
        let c_shoot = traits.fine_shoot_build_cost(r_ls);

        let summer = run_pass2a_summer(&mut self.arena, &light, h_tree, r_ls, n_sap, traits, mc);
        let c_in = summer.c_gross + self.c_res;

        if c_in < summer.r_maint_due {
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
                        orig_leaf_area: 0.0,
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

        let r_maint_paid = summer.r_maint_due;
        let c_pool = c_in - r_maint_paid;
        let p2b = run_pass2b_turnover(
            &mut self.arena,
            &summer,
            &light,
            h_tree,
            r_ls,
            n_sap,
            y,
            traits,
            mc,
        );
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
                    h_tree,
                    r_ls,
                    n_sap,
                    y,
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

        // A wound's release halves once the year's buds have answered it.
        for s in &mut self.arena.segs {
            s.wound >>= 1;
        }
        if p2b.live_count > 0 && p2b.detached_count * 4 > p2b.live_count {
            compact_dead(&mut self.arena, &mut self.strain);
        }

        let new_stocks = compute_arena_stocks(&self.arena, traits);
        let flow_rhs = r_maint_paid + r_growth + d_b_built + c_res_next + c_exude;
        let eps_flow = (c_in - flow_rhs).abs() / c_in.max(mc.eps_div);
        let eps_stock = (new_stocks.total - (self.stocks.total + d_b_built - p2b.l_litter)).abs()
            / self.stocks.total.max(mc.eps_div);
        self.max_eps_flow = self.max_eps_flow.max(eps_flow);
        self.max_eps_stock = self.max_eps_stock.max(eps_stock);
        self.stocks = new_stocks;
        self.c_res = c_res_next;
        self.last_light = light;
        self.committed_external = self.external.clone();
        self.committed_occluders = Arc::clone(&self.occluders);

        // Bake annual living wood biomechanics (creep, torsion, shade opening,
        // reaction-wood straightening) into live segment geometry — lengths and
        // sections stay invariant so carbon stocks conserve to machine precision.
        self.pending_creep = true;
        apply_annual_creep(
            &mut self.arena,
            &self.last_light,
            traits,
            ANNUAL_CREEP_FRAC,
            &mut self.strain,
            &mut self.sag_scratch,
        )?;
        self.pending_creep = false;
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
fn compact_dead(arena: &mut Arena, strain: &mut Vec<[f32; 3]>) {
    let mut old = arena.segs.iter();
    strain.retain(|_| old.next().unwrap().alive());
    arena.compact_dead();
}
