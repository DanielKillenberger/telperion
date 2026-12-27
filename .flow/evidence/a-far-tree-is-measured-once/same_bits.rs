
// Appended to `forest/far_cover/shown.rs` for one run: what the tests worked out
// before, word for word, held against what they work out now.
mod before {
    use super::{sky, Picture, Seen, Still};
    pub fn linear(still: &Still) -> Picture {
        let one = |byte: u8| match f64::from(byte) / 255.0 {
            v if v <= 0.04045 => v / 12.92,
            v => ((v + 0.055) / 1.055).powf(2.4),
        };
        let pixels = still.rgba.chunks_exact(4);
        pixels.map(|p| [one(p[0]), one(p[1]), one(p[2])]).collect()
    }
    pub fn hides(empty: &Seen, seen: &Seen) -> f64 {
        let lost = |i: usize| (1.0 - seen.black[i][1] / empty.black[i][1]).max(0.0);
        sky(empty).map(lost).sum()
    }
    pub fn spread(empty: &Seen, seen: &Seen, distance: f64) -> f64 {
        hides(empty, seen) * distance * distance
    }
    pub fn hidden(empty: &Seen, full: &Seen, seen: &Seen) -> [f64; 2] {
        let light = |of: &Seen| {
            let inside = sky(empty).filter(|&i| of.lost(empty, i) > 0.8);
            let (sum, n) = inside.fold((0.0, 0), |(s, n), i| {
                (s + of.lit[i].iter().sum::<f64>(), n + 1)
            });
            sum / f64::from(n.max(1))
        };
        [
            hides(empty, seen) / hides(empty, full),
            light(seen) / light(full),
        ]
    }
    pub fn colour(empty: &Seen, full: &Seen, seen: &Seen) -> [f64; 3] {
        let mean = |of: &Seen| {
            let (mut sum, mut hides) = ([0.0; 3], 0.0);
            for i in sky(empty) {
                let lost = of.lost(empty, i);
                hides += lost;
                for c in 0..3 {
                    sum[c] += of.lit[i][c] - empty.lit[i][c] * (1.0 - lost);
                }
            }
            sum.map(|sum| sum / hides)
        };
        let (seen, full) = (mean(seen), mean(full));
        [0, 1, 2].map(|c| seen[c] / full[c])
    }
}

#[test]
fn zz_same_bits() {
    use super::SCREEN;
    // A made-up view: sky above, ground below, and a crown that hides each
    // pixel of its middle by a share of its own.
    let mut state = 1_u64;
    let mut roll = move || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) as f64 / f64::from(1_u32 << 31)
    };
    let mut picture = |crown: f64, black: bool| {
        let mut rgba = Vec::new();
        for i in 0..SCREEN[0] * SCREEN[1] {
            let (x, y) = (i % SCREEN[0], i / SCREEN[0]);
            let ground = y > 900;
            let inside = x.abs_diff(960) < 400 && y.abs_diff(500) < 350;
            let hid = if inside && roll() < crown { roll().sqrt() } else { 0.0 };
            let back: [f64; 3] = if ground { [90.0, 100.0, 60.0] } else { [120.0, 160.0, 230.0] };
            let own: [f64; 3] = if black { [0.0; 3] } else { [40.0 + 90.0 * roll(), 80.0, 30.0] };
            rgba.extend([0, 1, 2].map(|c| (back[c] * (1.0 - hid) + own[c] * hid) as u8));
            rgba.push(255);
        }
        Still { width: SCREEN[0], height: SCREEN[1], rgba, stats: Default::default() }
    };
    let same = |a: &[f64], b: &[f64]| {
        // Neither is a number where nothing is hidden.
        let bits = |v: &f64| if v.is_nan() { 0 } else { v.to_bits() };
        assert_eq!(a.iter().map(bits).collect::<Vec<_>>(), b.iter().map(bits).collect::<Vec<_>>(), "{a:?} {b:?}");
    };
    let mut all = Still { width: 64, height: 1, rgba: (0..=255).collect(), stats: Default::default() };
    for _ in 0..4 {
        same(before::linear(&all).as_flattened(), linear(&all).as_flattened());
        all.rgba.rotate_left(1);
    }
    let mut view = |crown: f64, petals: bool| {
        let [lit, black, other] = [false, true, true].map(|black| picture(crown, black));
        for still in [&lit, &black] {
            same(before::linear(still).as_flattened(), linear(still).as_flattened());
        }
        Seen { lit: linear(&lit), black: linear(&black), petals: petals.then(|| linear(&other)) }
    };
    let (empty, full) = (view(0.0, false), view(0.9, true));
    let whole = Shown::of(&empty, &full);
    same(&[whole.hides], &[before::hides(&empty, &full)]);
    same(&[whole.spread(50.0)], &[before::spread(&empty, &full, 50.0)]);
    for (crown, petals) in [(0.8, false), (0.8, true), (0.3, false), (0.01, true), (0.0, false)] {
        let seen = view(crown, petals);
        let shown = Shown::of(&empty, &seen);
        same(&[shown.spread(100.0)], &[before::spread(&empty, &seen, 100.0)]);
        let shown = shown.beside(&whole);
        same(&[shown.hides, shown.light], &before::hidden(&empty, &full, &seen));
        same(&shown.colour, &before::colour(&empty, &full, &seen));
        println!("{crown}: {:.4} {:.4} {:.3?}", shown.hides, shown.light, shown.colour);
    }
    let took = |name: &str, f: &mut dyn FnMut()| {
        let from = std::time::Instant::now();
        (0..10).for_each(|_| f());
        println!("{name}: {:.3} s", from.elapsed().as_secs_f64() / 10.0);
    };
    let still = picture(0.8, false);
    let hold = std::hint::black_box::<f64>;
    took("linear before", &mut || { hold(before::linear(&still)[9][1]); });
    took("linear now", &mut || { hold(linear(&still)[9][1]); });
    took("hidden and colour before", &mut || {
        hold(before::hidden(&empty, &full, &full)[0] + before::colour(&empty, &full, &full)[0]);
    });
    took("Shown::of", &mut || { hold(Shown::of(&empty, &full).hides); });
}
