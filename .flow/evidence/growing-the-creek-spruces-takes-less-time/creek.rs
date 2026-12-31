// Linux. Run with an output directory to compare carried growth bytes outside the timer.
use std::time::Instant;
use telperion_core::{
    mesh::{GrowthSession, RestingSession},
    presets::Preset,
};
use telperion_render::landscape::{landscape_specs, Stand};

fn cpu() -> f64 {
    extern "C" {
        fn clock_gettime(id: i32, at: *mut [i64; 2]) -> i32;
    }
    let mut t = [0; 2];
    assert_eq!(unsafe { clock_gettime(3, &mut t) }, 0);
    t[0] as f64 + t[1] as f64 * 1e-9
}
fn main() {
    let trees = landscape_specs(153);
    assert_eq!(trees.iter().filter(|t| t.stand == Stand::Ridge).count(), 74);
    let start = Instant::now();
    std::thread::scope(|scope| {
        for k in 0..4 {
            let chunk = trees.iter().skip(k).step_by(4);
            scope.spawn(move || {
                for tree in chunk {
                    let mut f = match tree.stand {
                        Stand::Knoll => Preset::OregonWhiteOak,
                        Stand::Glade => Preset::SilverBirch,
                        Stand::Shade => Preset::EuropeanBeech,
                        Stand::Ridge => Preset::NorwaySpruce,
                    }
                    .parameters();
                    f.skeleton.seed = tree.seed;
                    f.age = tree.age;
                    tree.apply_slope_root_retraction(&mut f);
                    let at = cpu();
                    let mut session = GrowthSession::begin(f).unwrap();
                    session.grow_to(tree.age).unwrap();
                    let seconds = cpu() - at;
                    println!("{:?} {} {} {:.8}", tree.stand, tree.seed, tree.age, seconds);
                    if let Some(dir) = std::env::args().nth(1) {
                        let bytes = RestingSession::new(session).carried().unwrap();
                        std::fs::write(format!("{dir}/{}", tree.seed), bytes).unwrap();
                    }
                }
            });
        }
    });
    println!("wall {}", start.elapsed().as_secs_f64());
}
