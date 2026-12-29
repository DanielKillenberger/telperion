//! The digest of a saved tree made to fruit. Copy into crates/telperion-core/examples/ to run.
use std::hash::{DefaultHasher, Hash, Hasher};
fn main() {
    for path in std::env::args().skip(1) {
        let mut f = telperion_core::params::saved::read(&std::fs::read(&path).unwrap()).unwrap();
        f.age = f.age.min(15.);
        f.bloom.fruit_set = f.bloom.fruit_set.max(0.5);
        f.bloom.lateral_flowering = f.bloom.lateral_flowering.max(0.5);
        f.bloom.display_phase = (f.bloom.opens + f.bloom.ripens()).rem_euclid(1.);
        let m = telperion_core::mesh::drawn(&f).unwrap();
        let mut h = DefaultHasher::new();
        format!("{m:?}").hash(&mut h);
        let o = m.organ.expect("organ");
        println!(
            "{} {:016x} fruit {}",
            path.rsplit('/').next().unwrap(),
            h.finish(),
            o.instances.leaves.len()
        );
    }
}
