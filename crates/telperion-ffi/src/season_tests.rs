//! What the Unreal plugin draws the seasons from, held to the core: where the
//! flowers' stalks stand on the wood, when each leaf falls, and that a season
//! is a function of the parameters alone.
use super::*;
use std::ptr;

/// A session grown to `age`, freed with it.
pub(crate) struct Grown(pub(crate) *mut TelperionSession, u32);

impl Grown {
    pub(crate) fn new(species: &str, changes: &[(&str, f64)], age: u32) -> Self {
        Self::seeded(species, changes, age, 7)
    }

    pub(crate) fn seeded(species: &str, changes: &[(&str, f64)], age: u32, seed: u32) -> Self {
        let mut grown = Self::seed(species, changes, age, seed);
        grown.grow(age);
        grown
    }

    /// Not grown yet, of a family of that age.
    pub(crate) fn seed(species: &str, changes: &[(&str, f64)], age: u32, seed: u32) -> Self {
        Self(test_support::session(species, changes, seed, age), 0)
    }

    /// `session`, which is grown to `age`.
    pub(crate) fn of(session: *mut TelperionSession, age: u32) -> Self {
        Self(session, age)
    }

    pub(crate) fn grow(&mut self, years: u32) {
        let stepped = unsafe { telperion_session_step_year(self.0, years, &mut self.1) };
        assert_eq!(stepped, TelperionStatus::Ok);
    }

    /// The year's own age at `fraction` through it.
    fn at(&self, fraction: f64) -> f64 {
        f64::from(self.1 - 1) + fraction
    }

    pub(crate) fn seasonal(&self) -> Box<TelperionMesh> {
        self.seasonal_at(0.0)
    }

    /// The whole year's mesh, its twigs as they stand at `at`.
    pub(crate) fn seasonal_at(&self, at: f64) -> Box<TelperionMesh> {
        let mut mesh = ptr::null_mut();
        unsafe {
            let built = telperion_session_build_seasonal_mesh(self.0, at, 0.0, 1.0, 0, &mut mesh);
            assert_eq!(built, TelperionStatus::Ok);
            Box::from_raw(mesh)
        }
    }

    /// The leaves the core itself keeps at that moment.
    fn standing(&self, at: f64) -> usize {
        let mut mesh = ptr::null_mut();
        unsafe {
            let built = telperion_session_build_mesh(self.0, at, 0.0, 1.0, 0, &mut mesh);
            assert_eq!(built, TelperionStatus::Ok);
            let mut foliage = std::mem::MaybeUninit::uninit();
            telperion_mesh_foliage(mesh, foliage.as_mut_ptr());
            let foliage: TelperionFoliageView = foliage.assume_init();
            telperion_mesh_free(mesh);
            foliage.leaf_count as usize
        }
    }

    fn season(&self, at: f64) -> TelperionSeasonState {
        let mut state = std::mem::MaybeUninit::uninit();
        unsafe {
            let read = telperion_session_season_state(self.0, at, state.as_mut_ptr());
            assert_eq!(read, TelperionStatus::Ok);
            state.assume_init()
        }
    }
}

impl Drop for Grown {
    fn drop(&mut self) {
        unsafe { telperion_session_free(self.0) };
    }
}

/// How far outside the wood a point stands, in metres.
fn off_the_wood(mesh: &TelperionMesh, p: [f32; 3]) -> f64 {
    let p = p.map(f64::from);
    let mut nearest = f64::INFINITY;
    for run in &mesh.curve.runs {
        let points = &mesh.curve.points[run.first as usize..][..run.count as usize];
        for pair in points.windows(2) {
            let (a, b) = (pair[0].centre, pair[1].centre);
            let (d, v) = (
                [b.x - a.x, b.y - a.y, b.z - a.z],
                [p[0] - a.x, p[1] - a.y, p[2] - a.z],
            );
            let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let t = (dot(v, d) / dot(d, d).max(1e-18)).clamp(0., 1.);
            let gap = [v[0] - d[0] * t, v[1] - d[1] * t, v[2] - d[2] * t];
            let radius = pair[0].radius + (pair[1].radius - pair[0].radius) * t;
            nearest = nearest.min(dot(gap, gap).sqrt() - radius);
        }
    }
    nearest
}

#[test]
fn every_flowers_stalks_reach_the_wood_its_petals_do_not() {
    for (rachis, forks, name) in [
        (0.035, 0., "on a rachis"),
        (0.0, 0., "on its own pedicel"),
        (0.0, 0.8, "on forking stalks"),
    ] {
        // The curve's rings leave out the buttresses, whose bark stands proud
        // of them and bears flowers too, so this foot has none.
        let rows = [
            ("/bloom/rachis", rachis),
            ("/bloom/stalkBranching", forks),
            ("/traits/roots/plate", 0.),
        ];
        let mesh = Grown::new("yoshino-cherry", &rows, 9).seasonal();
        let mut params = TelperionStalkParams::default();
        let mut view = std::mem::MaybeUninit::uninit();
        let view: TelperionOrganSeatView = unsafe {
            let read = telperion_mesh_stalk_params(&*mesh, &mut params);
            assert_eq!(read, TelperionStatus::Ok);
            let read = telperion_mesh_organ_seats(&*mesh, view.as_mut_ptr());
            assert_eq!(read, TelperionStatus::Ok);
            view.assume_init()
        };
        assert_eq!(params.rachis_m, rachis as f32);
        assert_eq!(params.forked, if forks > 0. { 1. } else { 0. });
        assert!(params.pedicel_m > 0. && params.radius_m > 0. && params.stalk_rgb[0] > 0.);
        let count = view.organ_count as usize;
        assert!(count > 40, "{name}: {count} organs");
        let seats = unsafe { std::slice::from_raw_parts(view.seats.cast::<[f32; 4]>(), count) };
        let limbs = unsafe { std::slice::from_raw_parts(view.limb_ids, count) };
        assert!(limbs.iter().any(|l| *l != limbs[0]));
        let mut foliage = std::mem::MaybeUninit::uninit();
        let organs = unsafe {
            telperion_mesh_foliage(&*mesh, foliage.as_mut_ptr());
            let all: TelperionFoliageView = foliage.assume_init();
            assert_eq!(all.organ_count, view.organ_count);
            std::slice::from_raw_parts(all.instances.add(all.leaf_count as usize), count)
        };
        let (mut loose, mut farthest) = (0, 0f64);
        for (seat, organ) in seats.iter().zip(organs) {
            assert!((0. ..=1.).contains(&seat[3]));
            let base = [
                organ.transform[12],
                organ.transform[13],
                organ.transform[14],
            ];
            loose += usize::from(off_the_wood(&mesh, base) > 0.004);
            farthest = farthest.max(off_the_wood(&mesh, [seat[0], seat[1], seat[2]]));
        }
        println!("{name}: {loose} of {count} bases hang loose, seats at most {farthest} m off");
        assert!(loose * 4 > count, "{name}: the petals alone float");
        assert!(
            farthest < 0.001,
            "{name}: a seat stands {farthest} m off the wood"
        );
    }
}

/// The turn of the clock at which each leaf of `mesh` falls.
fn falls(mesh: &TelperionMesh) -> &[f32] {
    let (mut clocks, mut count) = (ptr::null(), 0);
    unsafe {
        let read = telperion_mesh_leaf_fall_clocks(mesh, &mut clocks, &mut count);
        assert_eq!(read, TelperionStatus::Ok);
        std::slice::from_raw_parts(clocks, count as usize)
    }
}

/// The share of leaves that a tree still bears once the clock reads `clock`.
fn left(clocks: &[f32], clock: f32) -> f32 {
    clocks.iter().filter(|&&falls| falls > clock).count() as f32 / clocks.len() as f32
}

#[test]
fn leaves_fall_when_the_core_drops_them() {
    // A leaf life of 1.4 years carries two leaves in five through the winter.
    let half_evergreen = [("/traits/wood/leafYears", 1.4)];
    for (species, changes, kept) in [
        ("yoshino-cherry", &[][..], 0.),
        ("japanese-maple", &[][..], 0.),
        ("yoshino-cherry", &half_evergreen[..], 0.4),
        ("norway-spruce", &[][..], 1.),
    ] {
        let grown = Grown::new(species, changes, 8);
        // From midsummer, when shoots and leaves are full grown, to midwinter.
        let mut year: Vec<_> = (1..=100)
            .map(|k| grown.at(f64::from(k) / 100.))
            .map(|at| (grown.season(at), at))
            .filter(|(season, _)| season.season_now >= 0.5)
            .collect();
        year.sort_by(|a, b| a.0.season_now.total_cmp(&b.0.season_now));
        let winter = year.last().unwrap().0.leaf_phase[0];
        // The tree of a summer stands through the autumn after it.
        let after = |at: f64| if at.fract() == 0. { at } else { at + 1. };
        // The mesh is asked for at midsummer, where the comparison starts, for in
        // spring a tree still has last summer's twigs.
        let mesh = grown.seasonal_at(after(year[0].1));
        let clocks = falls(&mesh);
        let mut shares = Vec::new();
        for (season, at) in year {
            let clock = season.leaf_phase[0];
            let standing = clocks.iter().filter(|&&falls| falls > clock).count();
            assert_eq!(
                standing,
                grown.standing(after(at)),
                "{species} at clock {clock}"
            );
            shares.push(standing as f32 / clocks.len() as f32);
        }
        let last = *shares.last().unwrap();
        let falling = shares.iter().filter(|&&s| s > last && s < 1.).count();
        println!(
            "{species}: {} leaves, {falling} phases while they fall, {last} left",
            clocks.len()
        );
        // A half-evergreen tree this young keeps a third to three fifths by
        // chance, so sixteen are asked. All or none is every tree's own.
        let borne = match kept {
            0. | 1. => last,
            _ => {
                let trees = (1..=16).map(|seed| Grown::seeded(species, changes, 8, seed));
                let shares = trees.map(|t| left(falls(&t.seasonal()), winter));
                shares.sum::<f32>() / 16.
            }
        };
        assert!(
            (borne - kept).abs() < 0.1,
            "{species} keeps {borne}, not {kept}"
        );
        assert!(kept == 1. || falling >= 5, "{species}: {falling} phases");
    }
}

/// The cherry's birthday is in spring, so a mesh asked for then has last
/// summer's twigs, and they may change how many leaves it bears by no more than
/// one in a hundred.
#[test]
fn a_birthday_in_spring_changes_few_leaves() {
    let grown = Grown::new("yoshino-cherry", &[], 8);
    let [spring, summer] = [8.0, 8.4].map(|at| falls(&grown.seasonal_at(at)).len());
    println!("{spring} leaves in spring, {summer} in summer");
    assert!(spring != summer, "both have the same twigs");
    assert!(spring.abs_diff(summer) * 100 <= summer);
}

/// The plugin reads the season from a one-year session while a worker holds
/// the tree's own.
#[test]
fn a_season_is_the_parameters_and_the_fraction_of_the_year_alone() {
    for species in ["yoshino-cherry", "norway-spruce", "laurelin"] {
        let (old, young) = (Grown::new(species, &[], 7), Grown::new(species, &[], 1));
        for step in 1..=16 {
            let fraction = f64::from(step) / 16.;
            let read = |g: &Grown| format!("{:?}", g.season(g.at(fraction)));
            assert_eq!(read(&old), read(&young), "{species} at {fraction}");
        }
    }
}

#[test]
fn a_null_mesh_or_result_is_refused() {
    let mesh = Grown::new("yoshino-cherry", &[], 1).seasonal();
    let (mut params, mut seats) = (
        TelperionStalkParams::default(),
        std::mem::MaybeUninit::uninit(),
    );
    let (mut clocks, mut count) = (ptr::null(), 0);
    let refused = TelperionStatus::ErrNullPtr;
    unsafe {
        assert_eq!(
            telperion_mesh_stalk_params(ptr::null(), &mut params),
            refused
        );
        assert_eq!(
            telperion_mesh_stalk_params(&*mesh, ptr::null_mut()),
            refused
        );
        assert_eq!(
            telperion_mesh_organ_seats(ptr::null(), seats.as_mut_ptr()),
            refused
        );
        assert_eq!(telperion_mesh_organ_seats(&*mesh, ptr::null_mut()), refused);
        assert_eq!(
            telperion_mesh_leaf_fall_clocks(ptr::null(), &mut clocks, &mut count),
            refused
        );
        assert_eq!(
            telperion_mesh_leaf_fall_clocks(&*mesh, &mut clocks, ptr::null_mut()),
            refused
        );
    }
}
