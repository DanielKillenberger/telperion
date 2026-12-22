//! How boughs that a count would hold as one share what comes after.
use super::NAMES;
use telperion_core::pipeline::counted::{self, race, Counting};

const YEARS: [u32; 4] = [10, 20, 30, 40];
const SIZES: [f64; 3] = [1.0, 2.0, 4.0];

/// Per year and size: groups, boughs, boughs alive at 50, the largest one's
/// share of the group's leaf then and at 50, whether it is the same one, and
/// the share of the leaf at 50 in boughs that outgrew the cell.
pub fn run(species: usize, seeds: u32) {
    println!(
        "{seeds} seeds of {}, boughs of one axis and one cell, from then to 50 years",
        NAMES[species]
    );
    println!("year | cell m | groups a tree | boughs a group | alive at 50 % | largest's share then, at 50 % | same one % | leaf at 50 in boughs that outgrew the cell %");
    let mut sums = [[[0.0f64; 8]; 3]; 4];
    for seed in 1..=seeds {
        let mut session = counted::session(&super::family(species, seed), Counting::default());
        let seen = YEARS.map(|year| {
            session.grow_to(year);
            (
                race::boughs(&session),
                SIZES.map(|s| race::rivals(&session, s)),
            )
        });
        session.grow_to(50);
        let last = race::boughs(&session);
        let at = |all: &race::Boughs, k: &u64| all.get(k).copied().unwrap_or((0.0, 0.0));
        for (y, (then, groups)) in seen.iter().enumerate() {
            for (s, groups) in groups.iter().enumerate() {
                let sum = &mut sums[y][s];
                for g in groups {
                    let top = |all: &race::Boughs| {
                        let best = |a: &&u64, b: &&u64| at(all, a).0.total_cmp(&at(all, b).0);
                        let k = g.iter().max_by(best).expect("two boughs");
                        (
                            *k,
                            at(all, k).0,
                            g.iter().map(|k| at(all, k).0).sum::<f64>(),
                        )
                    };
                    let (a, b) = (top(then), top(&last));
                    let grown = g.iter().map(|k| at(&last, k)).filter(|b| b.1 >= SIZES[s]);
                    sum[0] += 1.0;
                    sum[1] += g.len() as f64;
                    sum[2] += g.iter().filter(|k| at(&last, k).0 > 0.0).count() as f64;
                    if b.2 > 0.0 {
                        // Shares weigh each group by the leaf it ends with.
                        sum[3] += b.2 * a.1 / a.2;
                        sum[4] += b.1;
                        sum[5] += if a.0 == b.0 { b.2 } else { 0.0 };
                        sum[6] += grown.map(|b| b.0).sum::<f64>();
                        sum[7] += b.2;
                    }
                }
            }
        }
    }
    for (y, year) in YEARS.iter().enumerate() {
        for (s, size) in SIZES.iter().enumerate() {
            let v = sums[y][s];
            let of = |k: usize| 100.0 * v[k] / v[7];
            println!(
                "{year} | {size} | {:.0} | {:.1} | {:.0} | {:.0}, {:.0} | {:.0} | {:.0}",
                v[0] / f64::from(seeds),
                v[1] / v[0],
                100.0 * v[2] / v[1],
                of(3),
                of(4),
                of(5),
                of(6)
            );
        }
    }
}
