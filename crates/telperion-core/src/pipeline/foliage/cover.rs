//! A coarse level's own corners. Chords cut a round outline short, so a
//! level of few of them would hide less than the flower it stands for.
use super::{
    levels::{distance_to_triangle, farthest},
    margin::Cut,
    steps::sky::Sky,
    Element, Vec3,
};
use crate::math::mapped;
use std::collections::{BTreeMap, BTreeSet};

/// The share of a surface that may stand farther off than its error says: a
/// spike on a fruit does not speak for its skin.
const STRAY: f64 = 0.1;

fn area(e: &Element, triangles: &[u32]) -> f64 {
    let each = triangles.as_chunks::<3>().0.iter();
    each.map(|t| 0.5 * face(e, t).length()).sum()
}

fn face(e: &Element, t: &[u32; 3]) -> Vec3 {
    let [a, b, c] = t.map(|i| e.positions[i as usize]);
    (b - a).cross(c - a)
}

/// Gives `coarse` corners of its own, as much farther from `centre` than the
/// ones it was given as hides the sky `whole` does, and as far up the surface
/// on the mean, which sets its colour. Returns the farthest any moved.
pub(super) fn over(e: &mut Element, coarse: &mut [u32], whole: &[u32], centre: Vec3) -> f64 {
    // A fruit's skin is named by that coordinate and keeps it.
    // So does a cone's scale, whose own say what shows of it (`double.rs`).
    let skin = whole.iter().all(|i| e.coords[2 * *i as usize] == 2.);
    let up = match skin || !e.hinges.is_empty() {
        true => 1.,
        false => (along(e, whole) / along(e, coarse)).min(1.) as f32,
    };
    let sky = Sky::over(&e.positions, whole);
    let hidden = sky.hidden(&e.positions, whole);
    let seen = (&sky, None, hidden);
    // A scale grows about its own foot.
    let feet = e.hinges.clone();
    let foot = |i: usize| match feet.get(i) {
        Some(&[[x, y, z], turn]) if turn != [0.; 3] => Vec3::new(x.into(), y.into(), z.into()),
        _ => centre,
    };
    // Eleven scales stand for all 64 of a cone, and reach farther for it.
    let most = if feet.is_empty() { 1.5 } else { 3. };
    let first = e.positions.len();
    let moved = own(e, coarse, seen, (up, most, up != 1.), foot);
    shut(e, coarse, whole, first);
    moved
}

/// Turns the scales of `coarse` whose corners stand from `first` on as far
/// shut as hides the sky `whole` does with its own shut.
fn shut(e: &mut Element, coarse: &[u32], whole: &[u32], first: usize) {
    if e.hinges[first.min(e.hinges.len())..]
        .iter()
        .all(|h| h[1] == [0.; 3])
    {
        return;
    }
    let mut at: Vec<_> = (0..e.positions.len()).map(|i| e.posed(i, 0.)).collect();
    let sky = Sky::over(&at, whole);
    let hidden = sky.hidden_aside(&at, whole);
    let (mut low, mut high) = (0.5_f64, 3.);
    for _ in 0..9 {
        let turn = 0.5 * (low + high);
        (first..at.len()).for_each(|i| at[i] = e.posed(i, 1. - turn));
        match sky.hidden_aside(&at, coarse) > hidden {
            true => low = turn,
            false => high = turn,
        }
    }
    let turn = (0.5 * (low + high)) as f32;
    for hinge in &mut e.hinges[first..] {
        hinge[1] = hinge[1].map(|v| v * turn);
    }
}

/// Gives `coarse` corners of its own, as much farther from where `middle`
/// puts each one's centre as hides `hidden` of `sky` inside the outline that
/// may `cut` them, their first surface
/// coordinate `up` times what it was. A corner that stays is shared, unless
/// `alone`. Returns the farthest any moved.
fn own(
    e: &mut Element,
    coarse: &mut [u32],
    (sky, cut, hidden): (&Sky, Option<&Cut>, f64),
    (up, most, alone): (f32, f64, bool),
    middle: impl Fn(usize) -> Vec3,
) -> f64 {
    let grown = |i: usize, p: Vec3, size: f64| {
        let centre = middle(i);
        // What lies in line with the centre stays to the bit.
        let from = |p: f64, centre: f64| match (p - centre).abs() < 1e-9 {
            true => p,
            false => f64::from((centre + (p - centre) * size) as f32),
        };
        Vec3::new(
            from(p.x, centre.x),
            from(p.y, centre.y),
            from(p.z, centre.z),
        )
    };
    let (mut low, mut high) = (0.7_f64, most);
    let mut moved = e.positions.clone();
    for _ in 0..9 {
        let size = (low * high).sqrt();
        for i in coarse.iter().map(|i| *i as usize) {
            moved[i] = grown(i, e.positions[i], size);
        }
        match sky.hidden_by(&moved, coarse, (cut, &e.coords)) < hidden {
            true => low = size,
            false => high = size,
        }
    }
    let size = (low * high).sqrt();
    let mut own: Vec<_> = (0..e.positions.len() as u32).map(Some).collect();
    for i in coarse.iter().map(|i| *i as usize) {
        if alone || grown(i, e.positions[i], size) != grown(i, e.positions[i], 1.) {
            own[i] = None;
        }
    }
    let mut farthest = 0.0_f64;
    for corner in coarse {
        let i = *corner as usize;
        *corner = *own[i].get_or_insert_with(|| {
            let to = grown(i, e.positions[i], size);
            farthest = farthest.max((to - e.positions[i]).length());
            e.positions.push(to);
            if let Some(&hinge) = e.hinges.get(i) {
                e.hinges.resize(e.positions.len() - 1, Default::default());
                e.hinges.push(hinge);
            }
            e.coords.extend([e.coords[2 * i] * up, e.coords[2 * i + 1]]);
            e.positions.len() as u32 - 1
        });
    }
    farthest
}

/// How many times as far from its place on a rib each corner of `own` stands
/// where `coarse` hides the sky the whole of `e` does.
pub(super) fn out(e: &Element, coarse: &[u32], own: &[(u32, Vec3)]) -> f64 {
    let sky = Sky::over(&e.positions, &e.indices);
    let hidden = sky.hidden_by(&e.positions, &e.indices, (None, &e.coords));
    let (mut low, mut high) = (0.5_f64, 3.);
    let mut moved = e.positions.clone();
    for _ in 0..9 {
        let size = (low * high).sqrt();
        for &(i, rib) in own {
            moved[i as usize] = rib + (e.positions[i as usize] - rib) * size;
        }
        match sky.hidden_by(&moved, coarse, (None, &e.coords)) < hidden {
            true => low = size,
            false => high = size,
        }
    }
    (low * high).sqrt()
}

/// How far the sky a level hides may stand from the finest level's before it
/// is given corners of its own.
const SAME: f64 = 0.02;

/// Gives every coarse level of a leaf or a shoot that hides less or more sky
/// than the finest corners of its own: each row across a blade as much wider
/// as makes that up. The petiole, the tip and the length stay. So does the
/// distance it is drawn from: it stands for the leaf better than the level it
/// was, which was drawn from there. A joined leaf's rows run across all its
/// blades, so its corners may move far: where the leaflets are one `sheet`, it is
/// drawn from as far as they do.
pub(super) fn keep(e: &mut Element, sheet: bool) {
    if e.coords.is_empty() {
        return;
    }
    let sky = Sky::over(&e.positions, &e.indices);
    let cut = Cut::of(e);
    let hides = |e: &Element, drawn: &[u32]| {
        let cut = (cut.as_ref(), &e.coords[..]);
        sky.hidden_by(&e.positions, drawn, cut)
    };
    let hidden = hides(e, &e.indices);
    // Its notched blades need not touch where the join ends behind their stalks.
    let alone = (sheet && e.basal() > 0.) || joined(e);
    for k in 0..e.levels.len() {
        let range = e.levels[k].indices.start as usize..e.levels[k].indices.end as usize;
        let mut coarse = e.level_indices[range.clone()].to_vec();
        let share = hides(e, &coarse) / hidden;
        if e.levels[k].deviation == 0. || (share - 1.).abs() < SAME {
            continue;
        }
        let middle = middles(e, &coarse);
        own(
            e,
            &mut coarse,
            (&sky, cut.as_ref(), hidden),
            (1., 3., alone),
            |i| middle[&i],
        );
        e.level_indices[range].copy_from_slice(&coarse);
    }
    if sheet {
        reached(e);
    }
}

/// Lets each level of `e` say at least how far its own corners stand off the
/// finest, and more than the next finer one says.
fn reached(e: &mut Element) {
    let leaf = e.indices.iter().max().map_or(0, |last| last + 1);
    let finest = e.indices.as_chunks::<3>().0.iter();
    let mut finer = 0.;
    for level in e.levels.iter_mut().rev().filter(|l| l.deviation > 0.) {
        let drawn = level.indices.start as usize..level.indices.end as usize;
        let own = e.level_indices[drawn].iter().filter(|i| **i >= leaf);
        let off = farthest(&e.positions, own, finest.clone());
        level.deviation = level.deviation.max(off).max(finer * 1.001);
        finer = level.deviation;
    }
}

/// The blade each corner belongs to, by the least corner of it.
fn blades(triangles: &[u32]) -> BTreeMap<u32, u32> {
    let mut blade = mapped(triangles.iter().map(|&i| (i, i)));
    fn first(blade: &BTreeMap<u32, u32>, mut i: u32) -> u32 {
        while blade[&i] != i {
            i = blade[&i];
        }
        i
    }
    for t in triangles.as_chunks::<3>().0 {
        let [a, b, c] = t.map(|i| first(&blade, i));
        let least = a.min(b).min(c);
        for i in [a, b, c] {
            blade.insert(i, least);
        }
    }
    mapped(blade.keys().map(|&i| (i, first(&blade, i))))
}

/// A petiole's corners all have the base's coordinates.
fn petiole(e: &Element, i: u32) -> bool {
    e.coords[2 * i as usize..][..2] == [0., 0.]
}

/// Whether two corners of one blade have the same coordinates, as the fingers
/// of a joined leaf do: a corner of a level's own then cannot say which it
/// stands for, so the level shares none and is handed over whole.
fn joined(e: &Element) -> bool {
    let mut seen = BTreeSet::new();
    let sheet = blades(&e.indices).into_iter();
    let mut sheet = sheet.filter(|&(i, _)| !petiole(e, i));
    sheet.any(|(i, blade)| {
        let at = [0, 1].map(|k| e.coords[2 * i as usize + k].to_bits());
        !seen.insert((blade, at))
    })
}

/// The middle of the row across its own blade that each corner stands in, and
/// of a petiole's, each itself.
fn middles(e: &Element, triangles: &[u32]) -> BTreeMap<usize, Vec3> {
    let blade = blades(triangles);
    let row = |i: u32| (blade[&i], e.coords[2 * i as usize].to_bits());
    let mut rows: BTreeMap<(u32, u32), (Vec3, f64)> = BTreeMap::new();
    for &i in blade.keys().filter(|&&i| !petiole(e, i)) {
        let sum = rows.entry(row(i)).or_insert((Vec3::ZERO, 0.));
        *sum = (sum.0 + e.positions[i as usize], sum.1 + 1.);
    }
    let at = |i: u32| match petiole(e, i) {
        true => e.positions[i as usize],
        false => rows[&row(i)].0 / rows[&row(i)].1,
    };
    mapped(blade.keys().map(|&i| (i as usize, at(i))))
}

/// How far along itself the mean of a surface stands.
fn along(e: &Element, triangles: &[u32]) -> f64 {
    let each = triangles.as_chunks::<3>().0.iter().map(|t| {
        let sum: f32 = t.iter().map(|i| e.coords[2 * *i as usize]).sum();
        f64::from(sum) / 3. * 0.5 * face(e, t).length()
    });
    each.sum::<f64>() / area(e, triangles)
}

/// How far all but `STRAY` of the surface of `whole` stands off `coarse`.
pub(super) fn off(e: &Element, coarse: &[u32], whole: &[u32]) -> f64 {
    let from = |p: Vec3| {
        let faces = coarse.as_chunks::<3>().0.iter().map(|t| {
            let [a, b, c] = t.map(|i| e.positions[i as usize]);
            distance_to_triangle(p, a, b, c)
        });
        faces.fold(f64::INFINITY, f64::min)
    };
    let each = whole.as_chunks::<3>().0.iter().map(|t| {
        let middle = t
            .iter()
            .fold(Vec3::ZERO, |m, &i| m + e.positions[i as usize])
            / 3.;
        (from(middle), 0.5 * face(e, t).length())
    });
    super::steps::usual(each.collect(), STRAY)
}
