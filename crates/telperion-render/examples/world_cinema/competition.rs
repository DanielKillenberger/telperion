//! Controlled +15 yr Beer-Lambert neighbor competition for the hillside clearing
//! (reusing `GrowthSession` + `ExternalCanopy::from_world`).
use telperion_core::{
    math::Vec3,
    mesh::{GrowthSession, TreeMesh},
    presets::by_identity,
    CrownSummary, Detail, ExternalCanopy, Family,
};
use telperion_render::{
    landscape::{terrain_height, ROOT_SINK},
    TreePlacement,
};

pub const FELL_YEAR: u32 = 20;
pub const REGROWTH_YEARS: u32 = 15;

#[derive(Clone)]
pub struct ClearingSeed {
    pub species: &'static str,
    pub seed: u32,
    pub planted: u32,
    pub horizon: u32,
    pub placement: TreePlacement,
}

pub struct CompetingRun {
    pub families: Vec<Family>,
    pub at_fell: Vec<TreeMesh>,
    pub after_regrowth: Vec<TreeMesh>,
    pub neighbor_crown: CrownSummary,
}

pub struct RegrowthComparison {
    pub released: CompetingRun,
    pub leaf_area_gain_pct: f64,
    pub control_leaf_area_m2: f64,
    pub released_leaf_area_m2: f64,
    pub crown_shift_m: f64,
}

/// Finds the first hillside along the valley's flank with a 0.14..0.30 downhill
/// grade (same site as `forest::felling::tests::gpu::stills`).
pub fn hillside_site() -> (Vec3, Vec3, Vec3) {
    let grade = |x: f64, z: f64| {
        let dx = terrain_height(x + 1.0, z) - terrain_height(x - 1.0, z);
        let dz = terrain_height(x, z + 1.0) - terrain_height(x, z - 1.0);
        (-0.5 * dx, -0.5 * dz)
    };
    let (x, z) = (0..200)
        .map(|k| (30.0 + f64::from(k), 20.0))
        .find(|&(x, z)| (0.14..0.30).contains(&grade(x, z).0.hypot(grade(x, z).1)))
        .expect("valley hillside with 0.14..0.30 grade");
    let (gx, gz) = grade(x, z);
    let down = Vec3::new(gx, 0.0, gz).normalized();
    let across = Vec3::new(-down.z, 0.0, down.x);
    (Vec3::new(x, 0.0, z), down, across)
}

pub fn seated(p: Vec3, yaw: f64) -> TreePlacement {
    TreePlacement::new(
        Vec3::new(p.x, terrain_height(p.x, p.z) - ROOT_SINK, p.z),
        yaw,
    )
}

fn make_family(seed: &ClearingSeed) -> Result<Family, String> {
    let mut family = by_identity(seed.species).map_err(|e| e.to_string())?;
    family.skeleton.seed = seed.seed;
    family.age = f64::from(seed.horizon);
    Ok(family)
}

fn world_crown_center(placement: TreePlacement, crown: CrownSummary) -> Vec3 {
    let [x, y, z] = crown.center;
    // Grower coords [x, y, z] (Z up) draw at renderer local [x, z, -y] (Y up).
    placement.world_point(Vec3::new(x, z, -y))
}

pub fn build_clearing_seeds(
    foot: Vec3,
    down: Vec3,
    across: Vec3,
) -> Result<Vec<ClearingSeed>, String> {
    // Measure dominant tree height at FELL_YEAR so the domino partner sits at
    // the exact G2 contact offset (0.62 h downhill, 0.22 h across).
    let mut dom = by_identity("oregon-white-oak").map_err(|e| e.to_string())?;
    dom.skeleton.seed = 9101;
    dom.age = f64::from(FELL_YEAR);
    let dom_mesh = telperion_core::mesh::drawn(&dom).map_err(|e| e.to_string())?;
    let h = dom_mesh.bounds.max.y;

    Ok(vec![
        // 0: Dominant oak felled at FELL_YEAR.
        ClearingSeed {
            species: "oregon-white-oak",
            seed: 9101,
            planted: 0,
            horizon: FELL_YEAR + REGROWTH_YEARS,
            placement: seated(foot, 0.7),
        },
        // 1: Domino partner oak positioned in the fall corridor.
        ClearingSeed {
            species: "oregon-white-oak",
            seed: 9102,
            planted: 0,
            horizon: FELL_YEAR + REGROWTH_YEARS,
            placement: seated(foot + down * (0.62 * h) + across * (0.22 * h), 1.1),
        },
        // 2: Measured understorey birch 2.56 m behind/beside stump (clear sightline).
        ClearingSeed {
            species: "silver-birch",
            seed: 9103,
            planted: 8,
            horizon: FELL_YEAR + REGROWTH_YEARS - 8,
            placement: seated(foot + down * 0.9 - across * 2.4, 2.3),
        },
        // 3: Surging understory Japanese maple uphill-behind stump.
        ClearingSeed {
            species: "japanese-maple",
            seed: 9104,
            planted: 11,
            horizon: FELL_YEAR + REGROWTH_YEARS - 11,
            placement: seated(foot - down * 2.5 - across * 1.8, 4.1),
        },
        // 4: Surging Yoshino cherry sapling beside the clearing edge.
        ClearingSeed {
            species: "yoshino-cherry",
            seed: 9105,
            planted: 12,
            horizon: FELL_YEAR + REGROWTH_YEARS - 12,
            placement: seated(foot + down * 3.1 - across * 3.5, 5.2),
        },
    ])
}

fn simulate_clearing(seeds: &[ClearingSeed], fell_dominant: bool) -> Result<CompetingRun, String> {
    let end_year = FELL_YEAR + REGROWTH_YEARS;
    let mut families = Vec::with_capacity(seeds.len());
    let mut sessions = Vec::with_capacity(seeds.len());
    for s in seeds {
        let fam = make_family(s)?;
        let sess = GrowthSession::begin(fam.clone()).map_err(|e| e.to_string())?;
        families.push(fam);
        sessions.push(sess);
    }

    let mut crowns: Vec<Option<CrownSummary>> = vec![None; seeds.len()];
    let mut at_fell = Vec::new();

    for year in 1..=end_year {
        if fell_dominant && year > FELL_YEAR {
            crowns[0] = None;
        }
        for i in 0..seeds.len() {
            if (fell_dominant && i == 0 && year > FELL_YEAR) || year <= seeds[i].planted {
                continue;
            }
            let age = (year - seeds[i].planted).min(seeds[i].horizon);
            let self_p = seeds[i].placement;
            let self_pos = [self_p.position.x, self_p.position.y, self_p.position.z];
            let mut ext = Vec::new();
            for j in 0..seeds.len() {
                if i == j {
                    continue;
                }
                if let Some(summary) = crowns[j] {
                    let nb_p = seeds[j].placement;
                    let nb_pos = [nb_p.position.x, nb_p.position.y, nb_p.position.z];
                    ext.push(ExternalCanopy::from_world(
                        self_pos,
                        self_p.yaw_rad,
                        nb_pos,
                        nb_p.yaw_rad,
                        summary,
                    ));
                }
            }
            sessions[i].set_external_canopies(ext);
            sessions[i]
                .grow_to(f64::from(age))
                .map_err(|e| format!("clearing tree {i} year {year}: {e}"))?;
        }
        for i in 0..seeds.len() {
            if fell_dominant && i == 0 && year > FELL_YEAR {
                crowns[i] = None;
            } else if year > seeds[i].planted {
                crowns[i] = Some(sessions[i].crown_summary());
            }
        }
        if year == FELL_YEAR && fell_dominant {
            at_fell.reserve(seeds.len());
            for (i, sess) in sessions.iter().enumerate() {
                let age = f64::from((year - seeds[i].planted).min(seeds[i].horizon));
                at_fell.push(
                    sess.drawn_with_detail(age, Detail::FULL)
                        .map_err(|e| format!("fell snapshot tree {i}: {e}"))?,
                );
            }
        }
    }

    let mut after_regrowth = Vec::new();
    if fell_dominant {
        after_regrowth.reserve(seeds.len());
        for (i, sess) in sessions.iter().enumerate() {
            let age = if i == 0 {
                f64::from(FELL_YEAR)
            } else {
                f64::from((end_year - seeds[i].planted).min(seeds[i].horizon))
            };
            after_regrowth.push(
                sess.drawn_with_detail(age, Detail::FULL)
                    .map_err(|e| format!("regrowth snapshot tree {i}: {e}"))?,
            );
        }
    }

    let neighbor_crown = crowns[2].ok_or("measured understorey neighbor has no crown summary")?;
    Ok(CompetingRun {
        families,
        at_fell,
        after_regrowth,
        neighbor_crown,
    })
}

/// Runs both the released (Tree 0 felled at `FELL_YEAR`) and unfelled control
/// simulations over `FELL_YEAR + REGROWTH_YEARS` and computes exact leaf-area
/// gain (%) and crown center shift (m) into the clearing.
pub fn run_regrowth_comparison(
    foot: Vec3,
    seeds: &[ClearingSeed],
) -> Result<RegrowthComparison, String> {
    let released = simulate_clearing(seeds, true)?;
    let control = simulate_clearing(seeds, false)?;
    let leaf_area_gain_pct =
        100.0 * (released.neighbor_crown.leaf_area / control.neighbor_crown.leaf_area - 1.0);
    let ctrl_w = world_crown_center(seeds[2].placement, control.neighbor_crown);
    let rel_w = world_crown_center(seeds[2].placement, released.neighbor_crown);
    let dist = |p: Vec3| (p.x - foot.x).hypot(p.z - foot.z);
    let crown_shift_m = dist(ctrl_w) - dist(rel_w);
    Ok(RegrowthComparison {
        released,
        leaf_area_gain_pct,
        control_leaf_area_m2: control.neighbor_crown.leaf_area,
        released_leaf_area_m2: control.neighbor_crown.leaf_area
            * (1.0 + leaf_area_gain_pct / 100.0),
        crown_shift_m,
    })
}
