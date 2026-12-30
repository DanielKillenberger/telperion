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
