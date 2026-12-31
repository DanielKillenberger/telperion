//! The colliders of the bodies a cut makes, clear of each other.
use super::point;
use crate::mesh::TelperionCapsule;
use std::ops::Range;
use telperion_core::{
    colliders::{apart, off_segment, Capsule},
    surface::{Curve, Stems},
};

/// Shortens the colliders of `stands` and of what fell where the `stems` that
/// fell would push the stump or each other away. `falls` lists the thick ones
/// that fell and all of them down to the twigs: a stem takes from either.
/// Returns how wide each of the last was before.
pub(super) fn keep_apart(
    curve: &Curve,
    stems: &Stems,
    stands: &mut Vec<TelperionCapsule>,
    falls: [&mut Vec<TelperionCapsule>; 2],
) -> Vec<f32> {
    let fell = |c: &TelperionCapsule| stems.of[c.run_id as usize];
    let bodies = falls.iter().flat_map(|list| list.iter().map(fell));
    let body: Vec<_> = stands.iter().map(|_| Stems::NONE).chain(bodies).collect();
    let [thick, fine] = falls;
    let lists = [stands, thick, fine];
    let all = lists.iter().flat_map(|list| list.iter());
    let all = all.map(|c| Capsule {
        a: point(c.a),
        b: point(c.b),
        radius: c.radius.into(),
        run: c.run_id,
        parent: c.parent_capsule,
        order: c.order,
    });
    let parts = apart(curve, &all.collect::<Vec<_>>(), &body);
    let (mut from, mut wide) = (0, Vec::new());
    for list in lists {
        let held = list.len();
        (*list, wide) = parted(list, |k| parts.get(&(from + k)).map(Vec::as_slice));
        from += held;
    }
    wide
}

/// `all` with the pieces of each in its place, if it has any. The first hangs
/// from the nearest piece of what the whole hung from. Also how wide the whole
/// of each was.
fn parted<'a>(
    all: &[TelperionCapsule],
    pieces: impl Fn(usize) -> Option<&'a [Capsule]>,
) -> (Vec<TelperionCapsule>, Vec<f32>) {
    let mut out: Vec<TelperionCapsule> = Vec::with_capacity(all.len());
    let mut wide = Vec::with_capacity(all.len());
    let mut at: Vec<Range<usize>> = Vec::with_capacity(all.len());
    for (k, capsule) in all.iter().enumerate() {
        let off = |on: &usize| {
            let [foot, a, b] = [capsule.a, out[*on].a, out[*on].b].map(point);
            off_segment(foot, a, b)
        };
        let bearer = at.get(capsule.parent_capsule as usize).cloned();
        let bearer = bearer.and_then(|on| on.min_by(|a, b| off(a).total_cmp(&off(b))));
        let first = out.len();
        let parent = |place: usize| match place == first {
            true => bearer.map_or(u32::MAX, |on| on as u32),
            false => place as u32 - 1,
        };
        match pieces(k) {
            None => out.push(TelperionCapsule {
                parent_capsule: parent(first),
                ..*capsule
            }),
            Some(pieces) => out.extend(pieces.iter().zip(first..).map(|(piece, place)| {
                let [a, b] = [piece.a, piece.b].map(|p| [p.x, p.y, p.z].map(|v| v as f32));
                TelperionCapsule {
                    a,
                    b,
                    radius: piece.radius as f32,
                    parent_capsule: parent(place),
                    ..*capsule
                }
            })),
        }
        at.push(first..out.len());
        wide.resize(out.len(), capsule.radius);
    }
    (out, wide)
}
