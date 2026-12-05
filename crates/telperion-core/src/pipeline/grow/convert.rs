//! Stage 2 conversion from closed-loop `GrownTree` into the pipeline's `Tree` (`fn-384`).
//! Subdivides structural runs smoothly, sets codominant fork weights (`fn-360`), appends
//! light-guided meso-twigs + `CarriedCrown`, and applies `/supernatural` scale, flowering,
//! and `/skeleton/bias/supernatural` writhe/spiral displacement. Zero species branches.

use super::arena::mark_main_stem;
use super::engine::{grow_closed_loop, GrownTree};
use super::rng::V3;
use super::traits::{ModelConstants, Traits};
use super::twigs::{append_carried_twigs, SegSpan};
use crate::math::{Transcendental, Vec3};
use crate::pipeline::bias::SupernaturalParams;
use crate::pipeline::foliage::{establishment, waited, CanopyParams};
use crate::pipeline::GrowInput;
use crate::tree::{BudFate, Node, NodeIdentity, NodeKind, ShootState, Tree, Year};
use crate::{Error, Result};

const FORK_FROM: f64 = 0.4;
const FORK_AT: f64 = 0.7;

#[inline]
fn to_yup(p: V3) -> Vec3 {
    Vec3::new(p[0], p[2], -p[1])
}

#[inline]
fn to_zup(v: Vec3) -> V3 {
    [v.x, -v.z, v.y]
}

fn codominance(radius: f64, parent: f64) -> Option<f64> {
    if parent <= 1e-9 {
        return None;
    }
    let w = ((radius / parent - FORK_FROM) / (FORK_AT - FORK_FROM)).clamp(0.0, 1.0);
    (w > 0.0).then_some(w)
}

/// Effective wood/crown scale from `/supernatural`: uses explicit `scale` when set,
/// or derives the coarse internode enlargement ratio (e.g. Telperion/Laurelin 2.6x) when
/// `/supernatural/enabled` is true and `/supernatural/internode/age2` overrides natural wood.
fn effective_scale(input: &GrowInput<'_>) -> f64 {
    let explicit = input.supernatural.scale();
    if !input.supernatural.enabled || (explicit - 1.0).abs() > 1e-9 {
        return explicit;
    }
    if let Some(over_in) = input.supernatural.internode.get(2) {
        let natural = input.natural_internode.unwrap_or(0.07);
        return (over_in / natural).clamp(1.0, 4.0);
    }
    1.0
}

/// Active flowering share across `/supernatural/flowering` (when enabled) or `/space`.
fn flowering_share(input: &GrowInput<'_>) -> f64 {
    let mut best = 0.0_f64;
    if input.supernatural.enabled {
        for (_, share) in input.supernatural.flowering.shares() {
            if let Some(v) = share {
                best = best.max(v);
            }
        }
    }
    #[cfg(feature = "legacy-space")]
    if best <= 0.0 {
        if let Some(sp) = &input.space.species {
            for st in &sp.states {
                best = best.max(st.flowering);
            }
        }
    }
    best.clamp(0.0, 1.0)
}

/// Apply smooth `/skeleton/bias/supernatural` writhe and spiral displacement (dormant when off).
fn apply_writhe_bias(tree: &mut Tree, bias: SupernaturalParams, seed: u32) {
    if !bias.enabled || bias.writhe_amplitude <= 0.0 {
        return;
    }
    let height = tree
        .nodes
        .iter()
        .map(|n| n.position.y)
        .fold(0.0_f64, f64::max)
        .max(1.0);
    let amp = (bias.writhe_amplitude * height).min(bias.max_writhe_magnitude * height * 0.25);
    let wl = (bias.writhe_wavelength * height).max(0.5);
    let spiral = bias.spiral_rate;
    let phase0 = (seed as f64) * 1.618_033_988_75;
    for n in tree.nodes.iter_mut().skip(1) {
        let y = n.position.y.max(0.0);
        let hf = (y / height).clamp(0.0, 1.0);
        let env = hf * hf * (3.0 - 2.0 * hf);
        let phase = std::f64::consts::TAU * (y / wl + spiral * hf) + phase0;
        let dx = amp * env * phase.sin_fixed();
        let dz = amp * env * phase.cos_fixed();
        n.position = Vec3::new(n.position.x + dx, n.position.y, n.position.z + dz);
    }
}

/// Scale all wood positions, radii, and lengths by `scale` (dormant at 1.0).
fn apply_scale(tree: &mut Tree, scale: f64) {
    if (scale - 1.0).abs() <= 1e-12 {
        return;
    }
    for n in &mut tree.nodes {
        n.position = n.position * scale;
        n.radius *= scale;
        n.start_radius *= scale;
        n.base_radius *= scale;
    }
    for g in &mut tree.grown {
        *g *= scale;
    }
}

/// Lower and narrow an establishing apical-rosette stem (dormant when off).
fn apply_rosette_establishment(tree: &mut Tree, canopy: &CanopyParams, traits: &Traits) {
    if canopy.rosette_fronds <= 0.0 || canopy.frond_establishment <= 0.0 || tree.nodes.len() <= 1 {
        return;
    }
    let (years, early) = (canopy.frond_establishment, canopy.frond_early_share);
    let rise = traits.shoot_max_m.max(1e-3);
    let mut lowering = vec![0.0_f64; tree.nodes.len()];
    for i in 1..tree.nodes.len() {
        if tree.nodes[i].stem {
            let h = tree.nodes[i].position.y.max(0.0);
            let t = h / rise;
            let drop = rise * waited(years, t);
            let f = establishment(early, years, t);
            let (r, sr) = (tree.nodes[i].radius, tree.nodes[i].start_radius);
            tree.nodes[i].radius = (r * f).max(r.min(2e-4));
            tree.nodes[i].start_radius = (sr * f).max(sr.min(2e-4));
            let y_new = (h - drop).max(0.0);
            lowering[i] = h - y_new;
            tree.nodes[i].position.y = y_new;
        } else {
            let drop = tree.nodes[i].parent.map_or(0.0, |p| lowering[p as usize]);
            tree.nodes[i].position.y -= drop;
            lowering[i] = drop;
        }
    }
    if tree.nodes[1].stem {
        let r0 = tree.nodes[0].radius;
        let g0 = (r0 * establishment(early, years, 0.0)).max(r0.min(2e-4));
        tree.nodes[0].radius = g0;
        tree.nodes[0].start_radius = g0;
    }
    if let Some(carried) = tree.carried.as_mut() {
        for b in &mut carried.bearers {
            let drop = lowering.get(b.node_idx).copied().unwrap_or(0.0);
            for sp in &mut b.spans {
                sp.a[2] -= drop;
                sp.b[2] -= drop;
            }
        }
    }
}

/// Convert `GrownTree` into the pipeline's `Tree` with smooth structural runs, meso-twigs,
/// carried foliage metadata, blooms, supernatural scale, and writhe bias.
pub fn convert_to_tree(
    grown: &GrownTree,
    traits: &Traits,
    canopy: &CanopyParams,
    has_rosette_or_bases: bool,
    flowering: f64,
    scale: f64,
    bias: SupernaturalParams,
    seed: u32,
) -> Result<Tree> {
    let segs = &grown.arena.segs;
    let pose = &grown.sagged;
    let n = segs.len();
    let is_main = mark_main_stem(segs);

    let cap = n * 4 + 1;
    let per_node = std::mem::size_of::<Node>()
        + std::mem::size_of::<[f32; 6]>()
        + std::mem::size_of::<u32>()
        + std::mem::size_of::<f64>();
    let refused = |_| Error::Memory {
        store: "skeleton",
        needed: (cap as u64) * (per_node as u64),
    };
    let mut nodes: Vec<Node> = Vec::new();
    let mut frames: Vec<[f32; 6]> = Vec::new();
    let mut keys: Vec<u32> = Vec::new();
    let mut lengths: Vec<f64> = Vec::new();
    nodes.try_reserve(cap).map_err(refused)?;
    frames.try_reserve(cap).map_err(refused)?;
    keys.try_reserve(cap).map_err(refused)?;
    lengths.try_reserve(cap).map_err(refused)?;

    let root_r = segs
        .first()
        .filter(|s| s.alive())
        .map(|s| {
            (s.section / std::f64::consts::PI)
                .sqrt()
                .max(traits.primary_radius_m.min(0.005))
        })
        .unwrap_or(0.01);
    let mut root = Node::root();
    root.position = segs.first().map(|_| to_yup(pose.bases[0])).unwrap_or(Vec3::ZERO);
    root.radius = root_r;
    root.start_radius = root_r;
    root.base_radius = root_r;
    root.kind = NodeKind::Structural;
    root.stem = false;
    nodes.push(root);
    frames.push([0.0, 1.0, 0.0, 1.0, 0.0, 0.0]);
    keys.push(segs.first().map(|s| (s.key as u32) ^ 0x524F_4F54).unwrap_or(0));
    lengths.push(0.0);

    // Precompute widest-child continuation chains so branch runs stay continuous.
    let mut first_child = vec![u32::MAX; n];
    let mut next_sibling = vec![u32::MAX; n];
    for i in 0..n {
        if !segs[i].alive() {
            continue;
        }
        let p = segs[i].parent;
        if p != u32::MAX {
            let pu = p as usize;
            next_sibling[i] = first_child[pu];
            first_child[pu] = i as u32;
        }
    }
    let mut best_child = vec![u32::MAX; n];
    for i in 0..n {
        if !segs[i].alive() {
            continue;
        }
        let mut best_sec = -1.0_f64;
        let mut c = first_child[i];
        while c != u32::MAX {
            let ci = c as usize;
            if segs[ci].section > best_sec {
                best_sec = segs[ci].section;
                best_child[i] = c;
            }
            c = next_sibling[ci];
        }
    }

    let mut seg_tip_node = vec![u32::MAX; n];
    let mut seg_run_id = vec![0u32; n];
    let mut seg_spans: Vec<Option<SegSpan>> = vec![None; n];

    // Emit segments in parent-before-child topological order (arena invariant: parent < child).
    for i in 0..n {
        let s = &segs[i];
        if !s.alive() {
            continue;
        }
        let (mut par_node, is_lateral) = if s.parent == u32::MAX {
            (0u32, false)
        } else {
            let pu = s.parent as usize;
            let pn = seg_tip_node[pu];
            if pn == u32::MAX {
                continue;
            }
            (pn, best_child[pu] != i as u32)
        };
        let r = (s.section / std::f64::consts::PI).sqrt().max(0.0015);
        let par_r = nodes[par_node as usize].radius;
        let tip_r = if best_child[i] == u32::MAX {
            (r * 0.72).max(0.001)
        } else {
            r
        };
        let p0 = to_yup(pose.bases[i]);
        let p1 = to_yup(pose.tips[i]);
        let h_y = to_yup(pose.headings[i]);
        let s_y = to_yup(pose.sides[i]);
        let steps = if has_rosette_or_bases && is_main[i] {
            ((s.length / 0.10).ceil() as usize).clamp(1, 8)
        } else if s.length > 0.25 {
            2
        } else {
            1
        };
        let run_branch = if is_lateral || par_node == 0 {
            nodes.len() as u32
        } else {
            seg_run_id[s.parent as usize]
        };
        seg_run_id[i] = run_branch;
        let run_base_r = if is_lateral || par_node == 0 {
            r
        } else {
            nodes[run_branch as usize].base_radius
        };

        let mut mid_pt = Vec3::new(0.5 * (p0.x + p1.x), 0.5 * (p0.y + p1.y), 0.5 * (p0.z + p1.z));
        for st in 1..=steps {
            let f = (st as f64) / (steps as f64);
            let pos = Vec3::new(
                p0.x + f * (p1.x - p0.x),
                p0.y + f * (p1.y - p0.y),
                p0.z + f * (p1.z - p0.z),
            );
            if st * 2 == steps {
                mid_pt = pos;
            }
            let r_st = r + (tip_r - r) * f;
            let first_of_lateral = is_lateral && st == 1;
            let idx = nodes.len() as u32;
            let mut node = Node::root();
            node.identity = NodeIdentity::lineage(s.key.wrapping_add(st as u64));
            node.shoot = ShootState {
                bud_fate: if first_of_lateral {
                    BudFate::Lateral
                } else {
                    BudFate::Terminal
                },
            };
            node.position = pos;
            node.parent = Some(par_node);
            node.radius = r_st;
            node.start_radius = if first_of_lateral {
                r
            } else {
                nodes[par_node as usize].radius.max(r_st)
            };
            node.base_radius = run_base_r;
            node.branch = run_branch;
            node.stem = is_main[i];
            node.kind = if is_main[i] || r_st >= 0.05 * root_r {
                NodeKind::Structural
            } else {
                NodeKind::Branch
            };
            if first_of_lateral {
                node.codominant = codominance(r, par_r);
            }
            nodes.push(node);
            frames.push([
                h_y.x as f32, h_y.y as f32, h_y.z as f32,
                s_y.x as f32, s_y.y as f32, s_y.z as f32,
            ]);
            keys.push((s.key as u32).wrapping_add(st as u32));
            lengths.push((s.length / (steps as f64)).max(0.002));
            par_node = idx;
        }
        seg_tip_node[i] = par_node;
        seg_spans[i] = Some(SegSpan {
            p0: to_zup(p0),
            pm: to_zup(mid_pt),
            p1: to_zup(p1),
        });
    }

    let crossover = nodes.len();
    let mut tree = Tree {
        nodes,
        crossover,
        frames,
        keys,
        grown: lengths,
        year: Some(Year {
            age: f64::from(grown.age),
            budburst: 0.0,
            elongation: 226.0,
            expansion: 139.0,
        }),
        ..Tree::default()
    };

    if traits.cauline_frac > 0.0 {
        let carried = append_carried_twigs(
            &grown.arena,
            &grown.sagged,
            &seg_spans,
            &seg_tip_node,
            &grown.light,
            traits,
            flowering,
            scale,
            &mut tree,
        )?;
        tree.carried = carried;
    }

    apply_rosette_establishment(&mut tree, canopy, traits);
    apply_scale(&mut tree, scale);
    apply_writhe_bias(&mut tree, bias, seed);
    Ok(tree)
}

/// Stage 2 entry point: validate inputs, run closed-loop growth, and convert into `Tree`.
pub fn grow(input: GrowInput<'_>) -> Result<Tree> {
    input.supernatural.validate()?;
    input.traits.validate()?;
    let age = input.age;
    if !age.is_finite() || age.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&age) {
        return Err(Error::InvalidValue {
            field: "age",
            value: format!("{age}"),
        });
    }
    if age == 0.0 {
        return Err(Error::InvalidInput("a tree grows at least one cycle"));
    }
    let traits = input.traits.to_traits();
    let mc = ModelConstants::default();
    let grown = grow_closed_loop(&traits, &mc, u64::from(input.seed), age as u32);
    let has_rosette_or_bases = input.canopy.rosette_fronds > 0.0
        || (input.canopy.leaf_bases > 0.0 && input.canopy.leaf_base_length > 0.0);
    let scale = effective_scale(&input);
    let flowering = flowering_share(&input);
    convert_to_tree(
        &grown,
        &traits,
        &input.canopy,
        has_rosette_or_bases,
        flowering,
        scale,
        input.bias_supernatural,
        input.seed,
    )
}
