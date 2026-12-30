//! A fruiting tree's year as the Unreal plugin reads it.
use super::{season_tests::Grown, *};
use std::ptr;

const CHERRY: [(&str, f64); 6] = [
    ("/bloom/fruitSet", 0.8),
    ("/bloom/ovaryExpansion", 0.5),
    ("/bloom/fruitRipening", 0.2),
    ("/bloom/fruitHang", 0.08),
    ("/bloom/rachis", 0.05),
    ("/bloom/florets", 6.),
];

/// A tree's fruit as the plugin holds it, freed with it.
struct Held(*mut TelperionFruit);

impl Held {
    fn of(mesh: &TelperionMesh) -> Self {
        let mut fruit = ptr::null_mut();
        let read = unsafe { telperion_mesh_fruit(mesh, &mut fruit) };
        assert_eq!(read, TelperionStatus::Ok);
        Self(fruit)
    }

    fn view(&self) -> TelperionFruitView {
        let mut view = std::mem::MaybeUninit::uninit();
        unsafe {
            let read = telperion_fruit_view(self.0, view.as_mut_ptr());
            assert_eq!(read, TelperionStatus::Ok);
            view.assume_init()
        }
    }

    fn organs(&self) -> &[TelperionOrganYear] {
        let view = self.view();
        if view.organs.is_null() {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(view.organs, view.organ_count as usize) }
    }

    fn places(&self, now: f64) -> Vec<TelperionOrganPlace> {
        let count = self.organs().len();
        let mut out = vec![TelperionOrganPlace::default(); count];
        let read = unsafe { telperion_fruit_places(self.0, now, out.as_mut_ptr(), count as u32) };
        assert_eq!(read, TelperionStatus::Ok);
        out
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        unsafe { telperion_fruit_free(self.0) };
    }
}

#[test]
fn a_tree_without_fruit_carries_no_more_than_its_flowers_table() {
    let mesh = Grown::new("european-beech", &[], 6).seasonal();
    assert!(Held::of(&mesh).0.is_null());
    let mesh = Grown::new("yoshino-cherry", &[], 6).seasonal();
    let fruit = Held::of(&mesh);
    let view = fruit.view();
    assert!(mesh.stalks.seats.len() > 50);
    assert_eq!((view.organ_count, view.table_count), (0, 1));
    assert!(view.organs.is_null() && view.lasts > view.spread && view.spread > 0.);
    assert!(fruit.places(0.4).is_empty());
}

#[test]
fn every_flower_has_its_year_its_table_and_its_axis() {
    let mesh = Grown::new("yoshino-cherry", &CHERRY, 7).seasonal();
    let fruit = Held::of(&mesh);
    let view = fruit.view();
    assert_eq!(view.organ_count, mesh.stalks.seats.len() as u32);
    assert_eq!((view.table_count, view.samples), (1, 17));
    let texels = (view.table_count * view.stretches * view.samples * 8) as usize;
    let stages = unsafe { std::slice::from_raw_parts(view.stages, texels) };
    // Its rows follow each other, and those past the last never begin.
    let row = |k: u32| &stages[(k * view.samples * 8) as usize..][4..8];
    let used = (0..view.stretches).take_while(|k| row(*k)[1] < 1e8);
    let used: Vec<_> = used.map(row).collect();
    assert!(used.len() > 5);
    for pair in used.windows(2) {
        assert!((pair[0][1] + pair[0][2] - pair[1][1]).abs() < 1e-5);
    }
    let organs = fruit.organs();
    let (axes, flowers): (Vec<&TelperionOrganYear>, Vec<&TelperionOrganYear>) =
        organs.iter().partition(|o| o.opening < 0.);
    assert!(axes.len() * 5 < flowers.len() && flowers.len() > 100);
    for flower in &flowers {
        let axis = organs[flower.axis as usize];
        assert!(axis.opening < 0. && axis.comes <= flower.comes && axis.gone >= flower.gone);
        assert!(flower.table == 0 && flower.before_table == -1);
        assert!((0. ..=1.).contains(&flower.sets) && flower.comes < flower.gone);
    }
    let set = flowers.iter().filter(|f| f.sets > 0.).count() as f64 / flowers.len() as f64;
    assert!((0.6..=1.).contains(&set), "{set}");
}

/// What a cone tree keeps for years is told from this year's flowering on.
#[test]
fn a_cone_names_its_own_table_and_the_one_before_it() {
    let rows = [
        ("/bloom/flowering", 1.),
        ("/bloom/fruitSet", 1.),
        ("/bloom/ovaryExpansion", 1.),
        ("/bloom/petalLength", 0.01),
        ("/bloom/lasts", 0.05),
        ("/bloom/persistence", 2.6),
        ("/bloom/stamens", 20.),
        ("/bloom/petalody", 1.),
        ("/bloom/stamenLength", 0.02),
        ("/bloom/stamenWidth", 0.015),
    ];
    let mesh = Grown::new("scots-pine", &rows, 9).seasonal();
    let fruit = Held::of(&mesh);
    let (view, tables) = (fruit.view(), fruit.view().table_count as i32);
    assert!((1..=3).contains(&tables) && view.scales_kept == 1.);
    let cones: Vec<_> = fruit.organs().iter().filter(|o| o.table > 0).collect();
    assert!(cones.len() > 20, "{}", cones.len());
    for cone in &cones {
        assert!(cone.table < tables && cone.before_table < tables);
        // Whole years, for the tree flowers once in each.
        assert!((cone.age - cone.age.round()).abs() < 1e-5 && cone.age >= 0.);
    }
    assert!(cones.iter().any(|c| c.age >= 1.));
    let mut flower = std::mem::MaybeUninit::uninit();
    let flower: TelperionElementView = unsafe {
        let read = telperion_mesh_organ_element(&*mesh, flower.as_mut_ptr());
        assert_eq!(read, TelperionStatus::Ok);
        flower.assume_init()
    };
    let hinges = unsafe {
        let first = telperion_mesh_organ_hinges(&*mesh);
        std::slice::from_raw_parts(first, 6 * flower.vertex_count as usize)
    };
    let turns = hinges.as_chunks::<6>().0.iter();
    assert!(turns.filter(|h| h[3..] != [0.; 3]).count() > 50);
}

#[test]
fn a_day_lays_the_fruit_and_a_cut_keeps_its_own() {
    let mut mesh = Grown::new("yoshino-cherry", &CHERRY, 7).seasonal();
    let whole = Held::of(&mesh);
    let (spring, summer) = (whole.places(0.3), whole.places(0.45));
    let turned = spring.iter().zip(&summer).map(|(a, b)| {
        let along = a.axis.iter().zip(b.axis).map(|(a, b)| a * b).sum::<f32>();
        along.clamp(-1., 1.).acos().to_degrees()
    });
    assert!(turned.fold(0., f32::max) > 10.);
    let some: Vec<u32> = (0..summer.len() as u32).filter(|k| k % 14 < 7).collect();
    let piece = mesh.fruit.as_ref().unwrap().sharing(&some);
    // A piece of the piece asks the whole tree still.
    let again: Vec<u32> = (0..some.len() as u32).filter(|k| k % 14 >= 7).collect();
    mesh.fruit = Some(std::sync::Arc::new(piece.sharing(&again)));
    let small = Held::of(&mesh);
    // It lays them when the tree it came from is gone.
    drop(mesh);
    let want = again.iter().map(|k| summer[some[*k as usize] as usize]);
    assert_eq!(small.places(0.45), want.collect::<Vec<_>>());
    let organs = small.organs();
    for flower in organs.iter().filter(|o| o.opening >= 0.) {
        assert!(organs[flower.axis as usize].opening < 0.);
    }
}

#[test]
fn a_null_or_a_wrong_count_is_refused() {
    let mesh = Grown::new("yoshino-cherry", &CHERRY, 4).seasonal();
    let fruit = Held::of(&mesh);
    let refused = TelperionStatus::ErrNullPtr;
    let (mut aged, mut place) = ([0f32; 2], TelperionOrganPlace::default());
    unsafe {
        let age = |fruit, aged: &mut [f32; 2]| telperion_fruit_age(fruit, 0.3, aged.as_mut_ptr());
        assert_eq!(telperion_mesh_fruit(&*mesh, ptr::null_mut()), refused);
        assert_eq!(telperion_fruit_view(fruit.0, ptr::null_mut()), refused);
        assert_eq!(age(ptr::null(), &mut aged), refused);
        let places = |to, count| telperion_fruit_places(fruit.0, 0.3, to, count);
        assert_eq!(places(ptr::null_mut(), 1), refused);
        assert_eq!(places(&mut place, 1), TelperionStatus::ErrInvalidArg);
        let never = telperion_fruit_age(fruit.0, f64::NAN, aged.as_mut_ptr());
        assert_eq!(never, TelperionStatus::ErrInvalidArg);
        assert_eq!(age(fruit.0, &mut aged), TelperionStatus::Ok);
    }
    let whole = aged[1] - aged[1].floor();
    assert!((0. ..1.).contains(&aged[0]) && (whole - aged[0]).abs() < 1e-5);
}

/// How large a fruit of the table `table` is at the age `age`, read as the
/// plugin's shader reads it.
fn fruit_at(view: &TelperionFruitView, table: i32, age: f32) -> f32 {
    let row = (view.samples * 8) as usize;
    let long = row * view.stretches as usize;
    let all = unsafe { std::slice::from_raw_parts(view.stages, long * view.table_count as usize) };
    let mut rows = all[long * table as usize..][..long].chunks(row);
    let own = rows.rfind(|r| r[5] <= age).filter(|_| age >= 0.);
    own.map_or(0., |r| {
        let x = (age - r[5]) / r[6] * (view.samples - 1) as f32;
        let k = x as usize;
        if k + 1 >= view.samples as usize {
            return 0.;
        }
        let [from, to] = [r[8 * k + 1], r[8 * k + 9]];
        from + (to - from) * x.fract()
    })
}

type At = [f64; 3];

/// How large the flower of an organ's transform is.
fn flower(m: &[f32; 16]) -> f32 {
    (m[4] * m[4] + m[5] * m[5] + m[6] * m[6]).sqrt()
}

/// Where each fruit of a kept mesh has its base on the day `now`, and how
/// large it is, by what the C functions hand out.
fn hung(mesh: &TelperionMesh, now: f64, pedicel: f64) -> Vec<(At, f32)> {
    let fruit = Held::of(mesh);
    let mut foliage = std::mem::MaybeUninit::uninit();
    let flowers = unsafe {
        let read = telperion_mesh_foliage(mesh, foliage.as_mut_ptr());
        assert_eq!(read, TelperionStatus::Ok);
        let all: TelperionFoliageView = foliage.assume_init();
        let first = all.instances.add(all.leaf_count as usize);
        std::slice::from_raw_parts(first, all.organ_count as usize)
    };
    let mut aged = [0f32; 2];
    let read = unsafe { telperion_fruit_age(fruit.0, now, aged.as_mut_ptr()) };
    assert_eq!(read, TelperionStatus::Ok);
    let view = fruit.view();
    let one = |((o, p), f): (
        (&TelperionOrganYear, &TelperionOrganPlace),
        &TelperionFoliageInstance,
    )| {
        let offset = o.opening * view.spread;
        let mut table = o.table;
        let mut age = aged[0] - offset;
        if table > 0 {
            age = o.age + aged[1] - offset;
            if age < 0. && o.before_table >= 0 {
                (table, age) = (o.before_table, age + o.before_years);
            }
        } else {
            age = age.rem_euclid(1.);
        }
        let long = pedicel * f64::from(p.share);
        let base = std::array::from_fn(|k| f64::from(p.foot[k]) + long * f64::from(p.axis[k]));
        (
            base,
            fruit_at(&view, table, age) * o.sets * flower(&f.transform),
        )
    };
    let places = fruit.places(now);
    let all = fruit.organs().iter().zip(&places).zip(flowers);
    all.filter(|((o, _), _)| o.opening >= 0.).map(one).collect()
}

/// How far the farthest fruit of `from` over a tenth of its flower's size hangs
/// from the nearest of `to`, and how much larger or smaller that is.
fn apart(from: &[(At, f32)], to: &[(At, f32)]) -> (f64, f32) {
    let gap = |a: &At, b: &At| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>();
    let near = |a: &(At, f32)| {
        let all = to
            .iter()
            .map(|b| (gap(&a.0, &b.0).sqrt(), (a.1 - b.1).abs()));
        all.min_by(|a, b| a.0.total_cmp(&b.0)).unwrap()
    };
    let large = from.iter().filter(|f| f.1 > 0.1).map(near);
    large.fold((0., 0.), |a, b| (a.0.max(b.0), a.1.max(b.1)))
}

/// Fruit that stays through the winter: as long as the buds are closed the
/// mesh kept since the summer, and one built on that day, hang it where the
/// core's own drawing does. A mesh built once they are open has this year's
/// twigs alone, a limit `docs/unreal-plugin.md` states.
#[test]
fn winter_fruit_hangs_where_the_core_draws_it() {
    let ends = [
        ("/bloom/flowering", 1.),
        ("/bloom/fruitSet", 1.),
        ("/bloom/ovaryExpansion", 0.8),
        ("/bloom/fruitRipening", 0.55),
        ("/bloom/fruitHang", 0.45),
        ("/bloom/rachis", 0.),
        ("/bloom/opens", 0.42),
        ("/bloom/lasts", 0.05),
        ("/bloom/lateralFlowering", 0.),
    ];
    let along = [&ends[..8], &[("/bloom/lateralFlowering", 0.02)]].concat();
    let cones = [&ends[..], &[("/bloom/persistence", 2.6)]].concat();
    for (name, species, rows) in [
        ("on shoots' ends", "yoshino-cherry", &ends[..]),
        ("along the wood", "yoshino-cherry", &along),
        ("on a spruce", "norway-spruce", &ends),
        ("cones of years", "norway-spruce", &cones),
    ] {
        let mut grown = Grown::seed(species, rows, 10, 7);
        grown.grow(8);
        let session = unsafe { &(*grown.0).inner };
        let bloom = session.family().applied().bloom;
        let summer = 8. + (0.6 - bloom.phase(0.)).rem_euclid(1.);
        let kept = grown.seasonal_at(summer);
        for now in [0.8, 0.95, 0.05, 0.15] {
            let at = summer + (now - 0.6_f64).rem_euclid(1.);
            let own = session.drawn(at).unwrap().organ.unwrap().instances;
            let one = |(m, state): ([f32; 16], &[u8; 4])| {
                let base = [m[12], m[13], m[14]].map(f64::from);
                (base, flower(&m) * f32::from(state[1]) / 255.)
            };
            let own: Vec<_> = own.matrices().zip(&own.development).map(one).collect();
            let built = grown.seasonal_at(at);
            for (how, mesh) in [("kept", &kept), ("built", &built)] {
                let hung = hung(mesh, now, bloom.pedicel);
                let (there, back) = (apart(&own, &hung), apart(&hung, &own));
                let (far, off) = (there.0.max(back.0), there.1.max(back.1));
                let count = |all: &[(At, f32)]| all.iter().filter(|f| f.1 > 0.1).count();
                let [drawn, hung] = [&own, &hung].map(|all| count(all));
                println!(
                    "{name} {how} at {now}: {drawn} drawn, {hung} hung, {:.3} mm and {off:.4} apart",
                    1e3 * far
                );
                assert!(drawn > 50 && drawn == hung, "{name} {how} at {now}");
                assert!(far < 1e-3 && off < 0.01, "{name} {how} at {now}: {far} m");
            }
        }
    }
}
