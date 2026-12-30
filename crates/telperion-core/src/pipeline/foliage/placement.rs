//! Leaf placement: every station on every bearing run, as a transform.
use super::{
    canopy::validate,
    clumping, cluster, organs,
    plan::{bearing_runs, cauline, kept, station_at_for, station_count, walk},
    rest::Wedge,
    rosette,
    station::{self, place_run, reserve_all, Run},
    CanopyParams, Instances, Reference, TwigPlacement,
};
use crate::{
    envelope::Envelope, pipeline::surface::AttachmentSurface, rng::Rng, tree::Tree, Error, Result,
};
#[cfg(test)]
/// Leaves sit on the runs the twig layer marks, and on any wood slender enough
/// for shoot_radius. Without a twig layer the terminal runs under that same
/// radius carry them, on height-relative spacing and a tip clump.
pub fn place(
    tree: &Tree,
    envelope: Envelope,
    seed: u32,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
    reference: Reference,
) -> Result<Instances> {
    place_on(
        tree,
        envelope,
        seed,
        p,
        twig,
        None,
        reference,
        &suite_element()?,
    )
}

#[cfg(test)]
/// The leaf the suite's placement draws: the default (`ElementParams`). A
/// family's own is its element, which the pipeline passes.
fn suite_element() -> Result<super::Element> {
    super::build_element(Default::default())
}

#[cfg(test)]
/// Seat the foliage on the actual swept polygon, including fork sockets, as far
/// as surface contact asks; at zero contact no surface is built.
pub fn place_on_surface(
    tree: &Tree,
    envelope: Envelope,
    seed: u32,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
    surface: &crate::pipeline::surface::SurfaceParams,
    reference: Reference,
) -> Result<Instances> {
    if p.surface_contact <= 0. {
        return place(tree, envelope, seed, p, twig, reference);
    }
    let contacts = AttachmentSurface::new(tree, envelope.height, surface)?;
    place_on(
        tree,
        envelope,
        seed,
        p,
        twig,
        Some(&contacts),
        reference,
        &suite_element()?,
    )
}
/// Everything both the builder and the count check before a leaf is placed,
/// and whether this tree and this family bear any at all.
fn bearing(
    tree: &Tree,
    envelope: Envelope,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
) -> Result<bool> {
    validate(tree, envelope, p, twig)?;
    // Retention reads stations on the twig layer's grid (fn-248).
    if twig.is_none() && !tree.leafing.is_empty() {
        return Err(Error::InvalidInput("leaf retention without a twig layer"));
    }
    if tree.nodes.len() < 2 || p.size == 0. {
        return Ok(false);
    }
    // Bound geometry before length arithmetic and float32 conversion.
    if tree.nodes.iter().any(|n| {
        [
            n.position.x,
            n.position.y,
            n.position.z,
            n.radius,
            n.start_radius,
        ]
        .iter()
        .any(|v| v.abs() > f32::MAX as f64 / 4.)
    }) {
        return Err(Error::ResourceLimit("foliage coordinate range"));
    }
    Ok(true)
}

/// Every unbranched run of leaf-bearing wood this family clothes: what the
/// twig layer marked, or the terminal shoots slender enough for `shoot_radius`
/// where there is no twig layer.
fn runs(tree: &Tree, p: CanopyParams, twig: Option<TwigPlacement>) -> Vec<Vec<usize>> {
    match twig {
        Some(_) => bearing_runs(tree, p),
        None => {
            let slender = tree.stem_radius(|i| tree.nodes[i].radius) * p.shoot_radius;
            let shoots = shoots(tree, slender);
            shoots
                .into_iter()
                .filter(|run| !tree.in_clothing(run[1]) && cauline(tree, p, run))
                .collect()
        }
    }
}

/// Leaves these runs and this family's clusters place, before the
/// clumping's cull: the stations that keep their leaves (fn-248).
fn leaves_on(
    tree: &Tree,
    envelope: Envelope,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
    runs: &[Vec<usize>],
) -> Result<usize> {
    let overflow = || Error::ResourceLimit("foliage count overflow");
    let (mut points, mut chord, mut along) = (Vec::new(), Vec::new(), Vec::new());
    let mut total = rosette::count(tree, &p)?
        .checked_add(cluster::count(tree, &p)?)
        .ok_or_else(overflow)?;
    for nodes in runs {
        let length = walk(tree, nodes, twig, &mut points, (&mut chord, &mut along));
        let count = station_count(length, envelope, p, twig)?;
        let key = tree.key(nodes[1]);
        for k in 0..count as u32 {
            let kept = match twig {
                Some(t) if !tree.leafing.is_empty() || p.basal_shedding > 0. => kept(
                    tree,
                    (nodes, &along),
                    station_at_for(k as usize, count, length, t, p.opposite_leaves),
                    k,
                    p.basal_shedding * envelope.height,
                )
                .is_some(),
                _ => true,
            };
            if kept {
                let leaves = organs::station_blades(&station::placement(&p, key, k));
                total = total.checked_add(leaves).ok_or_else(overflow)?;
            }
        }
    }
    Ok(total)
}

#[cfg(test)]
/// How many leaves this family places on this tree, before any cull. `place`
/// reserves exactly this many, so a finished crown's capacity is this count,
/// and a prediction reads it without placing a leaf or building a matrix.
pub(crate) fn leaf_count(
    tree: &Tree,
    envelope: Envelope,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
) -> Result<usize> {
    if !bearing(tree, envelope, p, twig)? {
        return Ok(0);
    }
    leaves_on(tree, envelope, p, twig, &runs(tree, p, twig))
}

/// Places on the contact surface given, swept or read from a built wood;
/// `None` where the family seats no leaf on the wood. The leaf `element`
/// gives the reach a young frond's segments are measured against
/// (`crown::blade`) and the wedge a leaf rests on the ground by
/// (`rest::Wedge`).
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
fn place_on(
    tree: &Tree,
    envelope: Envelope,
    seed: u32,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
    contacts: Option<&AttachmentSurface<'_>>,
    reference: Reference,
    element: &super::Element,
) -> Result<Instances> {
    place_on_tracked(
        tree, envelope, seed, p, twig, contacts, reference, element, false,
    )
    .map(|(instances, _)| instances)
}

#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn place_on_tracked(
    tree: &Tree,
    envelope: Envelope,
    seed: u32,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
    contacts: Option<&AttachmentSurface<'_>>,
    reference: Reference,
    element: &super::Element,
    record_owners: bool,
) -> Result<(Instances, Vec<u32>)> {
    let row = (reference, element);
    place_laid(
        tree,
        envelope,
        seed,
        p,
        twig,
        contacts,
        row,
        record_owners,
        None,
    )
}

/// The same, with where each leaf was `laid` before it was stored: a station's
/// with the station, a cluster's and a frond's with the tip that bears it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn place_laid(
    tree: &Tree,
    envelope: Envelope,
    seed: u32,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
    contacts: Option<&AttachmentSurface<'_>>,
    (reference, element): (Reference, &super::Element),
    record_owners: bool,
    mut laid: Option<&mut Vec<[f32; 3]>>,
) -> Result<(Instances, Vec<u32>)> {
    if !bearing(tree, envelope, p, twig)? {
        return Ok((Instances::new(reference), Vec::new()));
    }
    let mut out = Instances::new(reference);
    let runs = runs(tree, p, twig);
    let (blade, wedge) = (super::blade(element), Wedge::of(element));
    // One reservation for the whole crown, to the count the prediction reads:
    // every later reserve finds the room already there, so the vector's
    // capacity is that count and nothing the cull or the clumping retains
    // holds a block larger than the specimen was said to cost.
    let predicted = leaves_on(tree, envelope, p, twig, &runs)?;
    reserve_all(&mut out, predicted, p, tree.has_sky_visibility())?;
    // Which wood bears each leaf: `clump_owners` keeps the run-level node for
    // limb-system clumping (preserving clumping behaviour bit-for-bit);
    // `motion_owners` keeps each station's exact distal segment node when
    // `Request::motion` asks for per-leaf limb provenance.
    let mut clump_owners = (p.limb_clumping > 0.).then(Vec::new);
    let mut motion_owners = if record_owners {
        let mut v = Vec::new();
        v.try_reserve_exact(predicted)
            .map_err(|_| crate::Error::Memory {
                store: "foliage motion owners",
                needed: (predicted as u64).saturating_mul(std::mem::size_of::<u32>() as u64),
            })?;
        Some(v)
    } else {
        None
    };
    for nodes in runs {
        // Each run draws from its own stream, keyed by its first node, so a
        // leaf's draws never depend on the order the runs are walked in
        // (fn-212, host decision 2026-10-07).
        let mut rng = Rng::new(crate::tree::leaf_stream(seed, tree.key(nodes[1])));
        place_run(
            &Run {
                tree,
                seed,
                nodes: &nodes,
                envelope,
                params: p,
                twig,
                contacts,
                wedge: &wedge,
            },
            &mut rng,
            &mut out,
            motion_owners.as_mut(),
            laid.as_deref_mut(),
        )?;
        if let Some(owners) = clump_owners.as_mut() {
            owners.resize(out.leaves.len(), nodes[1] as u32);
        }
    }
    let sync = |clump: &mut Option<Vec<u32>>, motion: &Option<Vec<u32>>, from: usize| {
        if let (Some(c), Some(m)) = (clump.as_mut(), motion.as_ref()) {
            c.extend_from_slice(&m[from..]);
        }
    };
    let before_cluster = out.leaves.len();
    // The short shoots' clusters at their tips (fn-223), on their own
    // streams.
    if motion_owners.is_some() {
        cluster::clothe(tree, seed, p, &wedge, &mut out, motion_owners.as_mut())?;
        sync(&mut clump_owners, &motion_owners, before_cluster);
    } else {
        cluster::clothe(tree, seed, p, &wedge, &mut out, clump_owners.as_mut())?;
    }
    let before_rosette = out.leaves.len();
    // A rosette at every eligible apex where the rows state one, on its own
    // wood's stream, so the leaves above keep every byte.
    if motion_owners.is_some() {
        rosette::clothe(
            tree,
            seed,
            &p,
            (blade, &wedge),
            &mut out,
            motion_owners.as_mut(),
        )?;
        sync(&mut clump_owners, &motion_owners, before_rosette);
    } else {
        rosette::clothe(
            tree,
            seed,
            &p,
            (blade, &wedge),
            &mut out,
            clump_owners.as_mut(),
        )?;
    }
    if let (Some(laid), Some(owners)) = (laid.as_deref_mut(), &motion_owners) {
        crate::memory::reserve(laid, owners.len(), "foliage places")?;
        let tip = |&node: &u32| super::laid_at(tree.nodes[node as usize].position);
        laid.extend(owners[laid.len()..].iter().map(tip));
    }
    if tree.has_sky_visibility() && !out.leaves.is_empty() {
        crate::memory::reserve(
            &mut out.sky_visibility,
            out.leaves.len(),
            "foliage sky visibility",
        )?;
        for i in 0..out.leaves.len() {
            out.sky_visibility
                .push(tree.quantized_sky_visibility(out.position(i)));
        }
    }
    if let Some(owners) = clump_owners {
        clumping::thin(
            tree,
            &owners,
            (motion_owners.as_mut(), laid),
            seed,
            p,
            &mut out,
        );
    }
    Ok((out, motion_owners.unwrap_or_default()))
}
fn shoots(tree: &Tree, max_radius: f64) -> Vec<Vec<usize>> {
    let n = tree.nodes.len();
    let mut stands = vec![0; n];
    let mut children = vec![Vec::new(); n];
    for i in 1..n {
        let at = stands[tree.nodes[i].parent.unwrap() as usize];
        if tree.nodes[i].dead {
            continue;
        }
        if tree.nodes[i].position.distance(tree.nodes[at].position) > 1e-9 {
            stands[i] = i;
            children[at].push(i)
        } else {
            stands[i] = at
        }
    }
    let leader = |at: usize| {
        let mut best = children[at][0];
        for &c in &children[at][1..] {
            if tree.nodes[c].start_radius > tree.nodes[best].start_radius {
                best = c;
            }
        }
        best
    };
    let mut seeds = Vec::new();
    if !children[0].is_empty() {
        let first = leader(0);
        seeds.push((0, first));
        for &c in &children[0] {
            if c != first {
                seeds.push((0, c));
            }
        }
    }
    let mut found = Vec::new();
    let mut s = 0;
    while s < seeds.len() {
        let (attach, first) = seeds[s];
        s += 1;
        let mut run = vec![attach, first];
        let mut at = first;
        while !children[at].is_empty() {
            let next = leader(at);
            for &c in &children[at] {
                if c != next {
                    seeds.push((at, c));
                }
            }
            run.push(next);
            at = next;
        }
        if tree.nodes[at].radius > max_radius {
            continue;
        }
        let last = run.len() - 1;
        let mut first = last;
        while first > 0 && tree.nodes[run[first - 1]].radius <= max_radius {
            first -= 1;
        }
        if first == last {
            first -= 1;
        }
        found.push(run.split_off(first));
    }
    found
}
