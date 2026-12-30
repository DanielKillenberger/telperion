//! The twigs drawn for all of a tree's twigs hang together, bend as they do
//! and are not much wider: what holds for one holds for every tree.
use telperion_core::{
    math::Vec3,
    mesh,
    presets::Preset,
    steps::{twig_levels, TwigLevel},
    surface::Curve,
};

/// The radius in metres under which a far tree's wood is gathered.
const THIN: f64 = 0.014;
/// How wide a box is on screen, in pixels, when its size is first drawn: the
/// finest where a tree of 13 metres is 14 metres off in a picture of 1440
/// lines, the others where the finer ones have given way (`forest_twig.wgsl`).
const FIRST_DRAWN: [f64; 2] = [32.0, 15.0];
/// How far a twig, and so the foot of one that grows from it, may stray there,
/// in pixels.
const ASTRAY: [f64; 2] = [1.0, 1.25];

fn off(p: Vec3, [a, b]: [Vec3; 2]) -> f64 {
    let along = b - a;
    let t = (p - a).dot(along) / along.length_squared().max(1e-18);
    p.distance(a + along * t.clamp(0.0, 1.0))
}

fn nearest(p: Vec3, lines: impl IntoIterator<Item = [Vec3; 2]>) -> f64 {
    lines
        .into_iter()
        .map(|l| off(p, l))
        .fold(f64::MAX, f64::min)
}

/// The centres of a run of `curve`, stretch by stretch.
fn stretches(curve: &Curve, run: usize) -> impl Iterator<Item = [Vec3; 2]> + '_ {
    let points = curve.run_points(&curve.runs[run]);
    points.windows(2).map(|p| [p[0].centre, p[1].centre])
}

fn trees() -> impl Iterator<Item = (Preset, Curve, Vec<TwigLevel>)> {
    let kinds = [
        (Preset::SilverBirch, 25.0),
        (Preset::OregonWhiteOak, 25.0),
        (Preset::WeepingWillow, 15.0),
        (Preset::NorwaySpruce, 20.0),
        (Preset::JapaneseMaple, 20.0),
    ];
    kinds.into_iter().map(|(preset, age)| {
        let mut family = preset.parameters();
        family.age = age;
        let curve = mesh::drawn(&family).unwrap().curve;
        let levels = twig_levels(&curve, THIN, 50.0, true, &[]);
        (preset, curve, levels)
    })
}

/// How far, in pixels where its size is first drawn, the worst foot of `level`
/// is from the wood it grows from as that is drawn, past what it is in the
/// tree, and the worst bend of a twig from the straight parts drawn for it.
fn astray(curve: &Curve, level: &TwigLevel, first: f64) -> [f64; 2] {
    let mut drawn = vec![Vec::new(); curve.runs.len()];
    for stick in &level.sticks {
        drawn[stick.run as usize].push(stick.ends);
    }
    let (mut loose, mut bent) = (0.0f64, 0.0f64);
    for (run, sticks) in drawn.iter().enumerate() {
        let parent = curve.runs[run].parent as usize;
        for (k, stick) in sticks.iter().enumerate().filter(|(_, s)| s[0].y > 0.0) {
            let others = sticks.iter().enumerate().filter(|&(j, _)| j != k);
            let mut gap = nearest(stick[0], others.map(|(_, s)| *s));
            if curve.runs.get(parent).is_some() {
                let thick = curve.runs[parent].largest_radius >= THIN;
                let real = nearest(stick[0], stretches(curve, parent));
                let bearer = match thick {
                    true => real,
                    false => nearest(stick[0], drawn[parent].iter().copied()),
                };
                gap = gap.min(bearer - real);
            }
            loose = loose.max(gap);
        }
        // Each point of the twig between the ends of a part of it.
        let points = curve.run_points(&curve.runs[run]);
        let at = |p: Vec3| points.iter().position(|q| q.centre == p);
        for stick in sticks {
            let [from, to] = stick.map(at);
            let from = from.expect("a part begins on its twig");
            let to = to.unwrap_or(points.len() - 1);
            for point in &points[from..=to.max(from)] {
                bent = bent.max(off(point.centre, *stick));
            }
        }
    }
    [loose, bent].map(|metres| metres / level.size * first)
}

#[test]
fn no_twig_hangs_loose_or_strays_far_at_any_size() {
    for (preset, curve, levels) in trees() {
        for (k, level) in levels.iter().enumerate() {
            let [loose, bent] = astray(&curve, level, FIRST_DRAWN[k.min(1)]);
            let count = level.sticks.len();
            println!(
                "{preset:?} size {k}: {count} parts, {loose:.2} px loose, {bent:.2} px astray"
            );
            let most = ASTRAY[k.min(1)] + 1e-3;
            assert!(
                loose <= most,
                "{preset:?} size {k}: a foot is {loose:.2} px loose"
            );
            assert!(
                bent <= most,
                "{preset:?} size {k}: a twig strays {bent:.2} px"
            );
        }
    }
}
