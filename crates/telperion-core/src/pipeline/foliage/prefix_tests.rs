//! The prefix order (fn-389 R2): the same leaves, in step with their owners,
//! the same every run, and every prefix spread over the whole crown.
use super::{morton3d, order_prefix, stride};
use crate::pipeline::foliage::{Element, Instances, Leaf, Reference, RECORD_UNQUANTISED};
use crate::pipeline::{self, Request};
use crate::presets::Preset;
use crate::Family;

fn family(preset: Preset, age: Option<f64>) -> Family {
    let mut f = preset.parameters();
    if let Some(age) = age {
        f.age = age;
    }
    f
}

/// The species the prefix is held on, at ages that build in seconds.
fn crowns() -> Vec<(Preset, Option<f64>)> {
    vec![
        (Preset::OregonWhiteOak, Some(40.0)),
        (Preset::EuropeanBeech, Some(40.0)),
        (Preset::SilverBirch, Some(40.0)),
        (Preset::NorwaySpruce, Some(40.0)),
        (Preset::DatePalm, None),
        (Preset::Laurelin, Some(20.0)),
    ]
}

fn placed(f: &Family, record: bool) -> Instances {
    let request = Request {
        leaves: true,
        ..Request::default()
    };
    RECORD_UNQUANTISED.with(|r| r.set(record));
    let built = pipeline::build(f, request);
    RECORD_UNQUANTISED.with(|r| r.set(false));
    built.unwrap().outputs.leaves.unwrap().instances
}

fn position(leaf: Leaf) -> [u32; 3] {
    [leaf[1] & 0xffff, leaf[1] >> 16, leaf[2] & 0xffff]
}

#[test]
fn the_morton_code_interleaves_every_axis() {
    assert_eq!(morton3d(1, 0, 0), 1);
    assert_eq!(morton3d(0, 1, 0), 2);
    assert_eq!(morton3d(0, 0, 1), 4);
    assert_eq!(morton3d(0xffff, 0xffff, 0xffff), (1u64 << 48) - 1);
    assert_eq!(morton3d(0x8000, 0, 0), 1u64 << 45);
    assert_eq!(morton3d(0, 0, 0x8000), 1u64 << 47);
}

#[test]
fn the_stride_is_coprime_and_near_the_golden_share() {
    for n in [3usize, 4, 10, 1000, 1024, 45_103, 117_000] {
        let s = stride(n);
        assert!((1..n).contains(&s), "{n}: {s}");
        assert_eq!(super::gcd(s, n), 1, "{n}: {s}");
        assert!((s as f64 - n as f64 * super::GOLDEN).abs() <= 2.0 + 0.01 * n as f64);
    }
}

#[test]
fn a_crown_of_two_or_fewer_keeps_its_order() {
    let mut i = Instances::new(Reference::default());
    i.leaves = vec![[1, 2, 3], [0, 0, 0]];
    let mut owners = vec![7, 9];
    order_prefix(&mut i, &Element::default(), Some(&mut owners)).unwrap();
    assert_eq!((i.leaves, owners), (vec![[1, 2, 3], [0, 0, 0]], vec![7, 9]));
}

#[test]
fn owners_out_of_step_are_refused() {
    let mut i = Instances::new(Reference::default());
    i.leaves = vec![[0, 1, 2], [0, 3, 4], [0, 5, 6]];
    let refused = order_prefix(&mut i, &Element::default(), Some(&mut vec![0, 1]));
    assert!(matches!(refused, Err(crate::Error::InvalidInput(_))));
}

/// Every leaf kept once, its recorded transform and its owner moved with
/// it, and the same order from the same leaves every run.
#[test]
fn the_order_keeps_every_leaf_and_its_owner_in_step() {
    for (preset, age) in crowns() {
        let f = family(preset, age);
        let first = placed(&f, true);
        assert_eq!(first.leaves, placed(&f, false).leaves, "{preset:?}");
        let mut again = first.clone();
        let mut owners: Vec<u32> = (0..again.leaves.len() as u32).collect();
        order_prefix(&mut again, &Element::default(), Some(&mut owners)).unwrap();
        for (j, &o) in owners.iter().enumerate() {
            assert_eq!(again.leaves[j], first.leaves[o as usize], "{preset:?}");
            assert_eq!(again.unquantised[j], first.unquantised[o as usize]);
        }
        let mut sorted = owners.clone();
        sorted.sort_unstable();
        assert!(sorted.iter().enumerate().all(|(i, &o)| i as u32 == o));
        let mut twice = first.clone();
        order_prefix(&mut twice, &Element::default(), None).unwrap();
        assert_eq!(twice.leaves, again.leaves, "{preset:?}");
    }
}

/// Each octant of the crown about its median, holding at least 5% of its
/// leaves, keeps its share within 35% at a 6% prefix and is never empty at
/// 2%.
#[test]
fn every_prefix_covers_the_whole_crown() {
    for (preset, age) in crowns() {
        let leaves = placed(&family(preset, age), false).leaves;
        let n = leaves.len();
        assert!(n > 1000, "{preset:?}: {n} leaves");
        let median = |axis: usize| {
            let mut v: Vec<u32> = leaves.iter().map(|&l| position(l)[axis]).collect();
            v.sort_unstable();
            v[n / 2]
        };
        let m = [median(0), median(1), median(2)];
        let octant = |l: Leaf| {
            let p = position(l);
            (0..3).fold(0, |o, a| o | (usize::from(p[a] >= m[a]) << a))
        };
        let shares = |k: usize| {
            let mut c = [0usize; 8];
            leaves[..k].iter().for_each(|&l| c[octant(l)] += 1);
            c.map(|c| c as f64 / k as f64)
        };
        let full = shares(n);
        let mut report = format!("{preset:?} {n} leaves:");
        for p in [0.25, 0.06, 0.02] {
            let k = ((p * n as f64).ceil() as usize).max(1);
            let part = shares(k);
            let mut worst = 0.0f64;
            for o in 0..8 {
                if full[o] < 0.05 {
                    continue;
                }
                let error = (part[o] - full[o]).abs() / full[o];
                worst = worst.max(error);
                assert!(part[o] > 0.0, "{preset:?} {p}: octant {o} empty");
                if p >= 0.06 {
                    assert!(error <= 0.35, "{preset:?} {p}: octant {o} off {error}");
                }
            }
            report += &format!(" {:.0}% worst {:.1}%", 100.0 * p, 100.0 * worst);
        }
        println!("{report}");
    }
}
