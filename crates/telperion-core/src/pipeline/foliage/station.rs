//! One shoot's stations: where each leaf sits along the run, how far it leans
//! off the wood, and the frame the renderer receives.
use super::plan::{kept, spacing, station_at_for, station_count, walk};
use super::{CanopyParams, Instances, TwigPlacement};
use crate::math::Transcendental;
use crate::{
    envelope::Envelope, math::Vec3, pipeline::surface::AttachmentSurface, rng::Rng, tree::Tree,
    Error, Result,
};
use std::f64::consts::{PI, TAU};

/// One shoot the canopy clothes, and everything a station on it reads.
#[derive(Clone, Copy)]
pub(super) struct Run<'a> {
    pub tree: &'a Tree,
    /// The family's seed, which keys a station's own leaflets' stream.
    pub seed: u32,
    /// Node indices, attachment first, along one unbranched shoot.
    pub nodes: &'a [usize],
    pub envelope: Envelope,
    pub params: CanopyParams,
    /// Present when the twig layer marks the run; absent on a bare shoot.
    pub twig: Option<TwigPlacement>,
    /// The wood's contact surface, built whenever surface contact is positive.
    pub contacts: Option<&'a AttachmentSurface<'a>>,
    /// The leaf element's bounds, which rest a leaf on the ground.
    pub wedge: &'a super::rest::Wedge,
}

pub(super) fn place_run(
    run: &Run,
    rng: &mut Rng,
    out: &mut Instances,
    mut owners: Option<&mut Vec<u32>>,
    mut laid: Option<&mut Vec<[f32; 3]>>,
) -> Result<()> {
    let Run {
        tree,
        seed,
        nodes,
        envelope,
        params: p,
        twig,
        contacts,
        wedge,
    } = *run;
    let (mut points, mut chord, mut along) = (Vec::new(), Vec::new(), Vec::new());
    let length = walk(tree, nodes, twig, &mut points, (&mut chord, &mut along));
    let stations = stations(length, envelope, p, twig, rng)?;
    if stations.is_empty() {
        return Ok(());
    }
    let frames = station_frames(&points, &chord, tree.seed_side(nodes[0]));
    let key = tree.key(nodes[1]);
    // Which stations keep their leaves (fn-248), now or a year before;
    // one that does not still takes its draws, into a sink, so every
    // other leaf keeps its own.
    let zone = if twig.is_some() {
        p.basal_shedding * envelope.height
    } else {
        0.
    };
    let kept: Vec<Option<bool>> = (stations.iter().enumerate())
        .map(|(k, &d)| match twig {
            None => Some(true),
            Some(_) => kept(tree, (nodes, &along), d, k as u32, zone),
        })
        .collect();
    let mut sink = Instances::new(out.reference);
    let leaves = (kept.iter().enumerate())
        .filter(|(_, k)| k.is_some())
        .try_fold(0usize, |n, (k, _)| {
            n.checked_add(super::organs::station_blades(&placement(&p, key, k as u32)))
        })
        .ok_or(Error::ResourceLimit("foliage count overflow"))?;
    reserve(out, leaves, p)?;
    for (k, distance) in stations.into_iter().enumerate() {
        let mut segment = points.len() - 2;
        while segment > 0 && along[segment] > distance {
            segment -= 1;
        }
        let span = along[segment + 1] - along[segment];
        let t = if span > 1e-12 {
            (distance - along[segment]) / span
        } else {
            0.
        };
        let centre = points[segment].lerp(points[segment + 1], t);
        let distal = &tree.nodes[nodes[segment + 1]];
        let base = if twig.is_some() {
            distal.start_radius
        } else {
            tree.nodes[nodes[segment]].radius
        };
        let wood = base * (1. - t) + distal.radius * t;
        let (tangent, normal, binormal) = frames[segment];
        let turn_alt = if let Some(a) = twig {
            (k / a.stations_per_internode as usize) as f64 * a.turn
                + (k % a.stations_per_internode as usize) as f64 * TAU
                    / a.stations_per_internode as f64
        } else {
            k as f64 * super::canopy::GOLDEN_TURN
        };
        let (sin_alt, cos_alt) = turn_alt.sin_cos_fixed();
        let dir_alt = normal * cos_alt + binormal * sin_alt;
        let mut radial_alt = dir_alt;
        if p.spray_flatten > 0.0 {
            let (shoot_lat, _) = shoot_plane(tangent, normal);
            let r_lat = radial_alt.dot(shoot_lat);
            let side = if r_lat.abs() > 1e-6 {
                r_lat.signum()
            } else if k % 2 == 0 {
                1.0
            } else {
                -1.0
            };
            let flat_radial = shoot_lat * side;
            let mixed = radial_alt * (1.0 - p.spray_flatten) + flat_radial * p.spray_flatten;
            radial_alt = if mixed.length_squared() > 1e-12 {
                mixed.normalized()
            } else {
                flat_radial
            };
        }
        // Blend the flattened alternate azimuth continuously toward the opposite-decussate
        // target so walking `oppositeLeaves` at nonzero `sprayFlatten` never crosses
        // `shoot_lat`'s sign flip (`r_lat == 0`) discontinuously.
        let opp = if p.opposite_leaves <= 0.0 {
            0.0
        } else if p.opposite_leaves >= 1.0 {
            1.0
        } else {
            p.opposite_leaves
        };
        let radial = if opp > 0.0 {
            let d_flat = if p.spray_flatten > 0.0 {
                let perp_alt = binormal * cos_alt - normal * sin_alt;
                radial_alt
                    .dot(perp_alt)
                    .atan2_fixed(radial_alt.dot(dir_alt))
            } else {
                0.0
            };
            let turn_opp = (k / 2) as f64 * std::f64::consts::FRAC_PI_2 + (k % 2) as f64 * PI;
            let mut d_opp = (turn_opp - turn_alt).rem_euclid(TAU);
            if d_opp > PI {
                d_opp -= TAU;
            }
            let turn = turn_alt + (1.0 - opp) * d_flat + opp * d_opp;
            let (sin, cos) = turn.sin_cos_fixed();
            normal * cos + binormal * sin
        } else {
            radial_alt
        };
        // The station sits on the shoot axis at contact 0 and on the wood's
        // own surface at 1; between them it walks out along the same radial.
        let mut point = centre + radial * wood;
        if let Some(contacts) = contacts {
            let seat = contacts
                .point(nodes[segment + 1], centre, radial, wood)
                .ok_or(Error::InvalidInput(
                    "foliage surface contact projection missed",
                ))?;
            point = point * (1. - p.surface_contact) + seat * p.surface_contact;
        }
        let into = if kept[k].is_some() {
            &mut *out
        } else {
            &mut sink
        };
        // A leaf still expanding is drawn at its share, a falling one
        // whole until its abscission day (fn-270 R5, R5c).
        let unfolded = tree.unfolding(nodes[segment + 1]);
        let (share, colour) = unfolded.leaf(kept[k].unwrap_or(true), tree.key(nodes[1]), k as u32);
        let tuft = super::shoot::tuft(tree, nodes[segment + 1], p.apical_tuft, t);
        let basal = super::shoot::basal(zone, centre.y, key, k as u32);
        let table = placement(
            &CanopyParams {
                size: p.size * share * basal * (1. - 0.55 * tuft),
                spray_flatten: if opp > 0.0 {
                    p.spray_flatten * (1.0 - opp)
                } else {
                    p.spray_flatten
                },
                ..p
            },
            key,
            k as u32,
        );
        let count = super::organs::leaflets(&table);
        let from = into.leaves.len();
        // Leaflets past a station's first draw on its own stream, so its
        // count moves no other station's leaves (fn-277).
        let mut more = (count > 1).then(|| Rng::new(leaflet_stream(seed, key, k as u32)));
        let mut heading = axis_for(point, radial, radial_alt, tangent, p);
        if tuft > 0. {
            let tucked = heading + tangent * (2. * tuft);
            heading = if tucked.length_squared() > 1e-12 {
                tucked.normalized()
            } else {
                tangent
            };
        }
        super::rosette::fan(
            point,
            heading,
            tangent,
            normal,
            (table, count, None, None),
            (rng, more.as_mut()),
            (wedge, into),
        )?;
        let flush = super::organs::flush(&table);
        if flush > 0. && kept[k].is_some() {
            let mut bud = Rng::new(leaflet_stream(seed ^ 0x4255_4421, key, k as u32));
            let (lift, side) = super::leaflet::leaf_frame(heading, tangent, radial, normal);
            let size = if count == 1 {
                into.reference.scale(into.leaves[from])
            } else {
                table.size
            };
            for (dir, scale) in super::fascicle::blades(flush, &mut bud) {
                let axis = (side * dir.x + heading + lift * dir.z).normalized();
                let blade = CanopyParams {
                    size: size * scale,
                    size_variation: 0.,
                    scatter: 0.,
                    ..table
                };
                super::rosette::fan(
                    point,
                    axis,
                    tangent,
                    normal,
                    (blade, 1, None, None),
                    (&mut bud, None),
                    (wedge, into),
                )?;
            }
        }
        into.key(from, crate::support::placement_key(key, k as u32));
        // A colouring leaf is drawn as one withering (fn-270 R5c).
        if colour > 0.0 {
            into.wither(from);
        }
        if kept[k].is_some() {
            if let Some(ref mut v) = owners {
                v.resize(out.leaves.len(), nodes[segment + 1] as u32);
            }
            if let Some(v) = &mut laid {
                v.resize(out.leaves.len(), super::laid_at(point));
            }
        }
        sink.leaves.clear();
    }
    Ok(())
}

/// The table station `k` of the run keyed `key` is drawn by: its whole
/// leaflets and spines (fn-277).
pub(super) fn placement(p: &CanopyParams, key: u32, k: u32) -> CanopyParams {
    super::organs::placed(p, key, k)
}

/// The stream the leaflets past the first of station `k` of the run keyed
/// `key` draw on.
fn leaflet_stream(seed: u32, key: u32, k: u32) -> u32 {
    crate::tree::leaf_stream(
        seed,
        crate::tree::mix32(key ^ k.wrapping_add(1).wrapping_mul(0x9e37_79b9)),
    )
}

/// Distances along the run at which those leaves sit, in `walk`'s units.
fn stations(
    length: f64,
    envelope: Envelope,
    p: CanopyParams,
    twig: Option<TwigPlacement>,
    rng: &mut Rng,
) -> Result<Vec<f64>> {
    let total = station_count(length, envelope, p, twig)?;
    let mut stations = Vec::new();
    if total == 0 {
        return Ok(stations);
    }
    // The count is the builder's and the prediction's alike, and the block it
    // asks for is asked for once and may be refused.
    stations
        .try_reserve_exact(total)
        .map_err(|_| Error::ResourceLimit("foliage allocation"))?;
    if let Some(t) = twig {
        stations.extend((0..total).map(|k| station_at_for(k, total, length, t, p.opposite_leaves)));
        return Ok(stations);
    }
    let spacing = spacing(envelope, p)?;
    for i in 0..total - p.clump as usize {
        stations.push(i as f64 * spacing);
    }
    for _ in 0..p.clump {
        stations.push(length * (1. - p.clump_span * rng.next_f64()));
    }
    if p.opposite_leaves > 0.0 {
        let opp = if p.opposite_leaves > 1.0 {
            1.0
        } else {
            p.opposite_leaves
        };
        for k in 0..stations.len() {
            let paired = stations[k & !1];
            let base = stations[k];
            stations[k] = base + opp * (paired - base);
        }
    }
    Ok(stations)
}

/// The row's hard total, and the block the leaves would need: a crown past
/// either is refused rather than half built.
fn budget(out: &Instances, more: usize, p: CanopyParams) -> Result<()> {
    let total = out
        .leaves
        .len()
        .checked_add(more)
        .ok_or(Error::ResourceLimit("foliage count overflow"))?;
    if total
        .checked_mul(size_of::<super::Leaf>())
        .is_none_or(|bytes| bytes > isize::MAX as usize)
        || total > p.max_instances
    {
        return Err(Error::ResourceLimit("foliage instance budget"));
    }
    Ok(())
}

/// Room for `stations` more leaves. A crown `place` has already sized finds
/// the room there and grows nothing; a caller placing into a crown of its own,
/// a shoot at a time, grows it as a vector grows.
pub(super) fn reserve(out: &mut Instances, stations: usize, p: CanopyParams) -> Result<()> {
    budget(out, stations, p)?;
    out.leaves
        .try_reserve(stations)
        .map_err(|_| Error::ResourceLimit("foliage allocation"))
}

/// The whole crown in one block, exactly the count the prediction reads: the
/// capacity a finished specimen keeps is then that count, whatever the cull
/// and the clumping later retain inside it.
pub(super) fn reserve_all(
    out: &mut Instances,
    leaves: usize,
    p: CanopyParams,
    with_sky: bool,
) -> Result<()> {
    budget(out, leaves, p)?;
    out.leaves
        .try_reserve_exact(leaves)
        .map_err(|_| Error::ResourceLimit("foliage allocation"))?;
    if with_sky {
        out.sky_visibility
            .try_reserve_exact(leaves)
            .map_err(|_| Error::ResourceLimit("foliage allocation"))?;
    }
    Ok(())
}

/// Lateral shoot plane `(lateral, plane_normal)` for a shoot running along
/// `tangent`: horizontal lateral on angled/horizontal shoots (plagiotropic
/// flat fans), smoothly using `normal` on vertical ascending shoots.
pub(super) fn shoot_plane(tangent: Vec3, normal: Vec3) -> (Vec3, Vec3) {
    let raw = Vec3::Y.cross(tangent);
    let lateral = if raw.length_squared() > 1e-12 {
        raw.normalized()
    } else {
        normal
    };
    let up = tangent.cross(lateral).normalized();
    (lateral, up)
}

/// The leaf's own axis: the radial off the wood, leaned along the shoot by
/// forward lean and by lean rise where the radial faces up, then carried
/// outward from the trunk and upward by the canopy's own terms. As
/// `spray_flatten` rises from 0 to 1, the axis collapses smoothly into the
/// lateral shoot plane at a forward-imbricated angle.
pub(crate) fn axis(point: Vec3, radial: Vec3, tangent: Vec3, p: CanopyParams) -> Vec3 {
    axis_for(point, radial, radial, tangent, p)
}

/// Leaf axis with explicit alternate radial `radial_alt`: when both
/// `spray_flatten` and `opposite_leaves` are active, anchors the flattening
/// side to `radial_alt` and fades flattening smoothly to zero as
/// `opposite_leaves` reaches 1 so walking either control never flips sides.
fn axis_for(point: Vec3, radial: Vec3, radial_alt: Vec3, tangent: Vec3, p: CanopyParams) -> Vec3 {
    let outward = Vec3::new(point.x, 0., point.z);
    let mut axis = radial + tangent * (p.forward_lean + p.lean_rise * radial.y.max(0.));
    if outward.length_squared() > 1e-12 {
        axis += outward.normalized() * p.outward;
    }
    axis.y += p.upward;
    if axis.length_squared() <= 1e-12 {
        axis = radial;
    }
    let base = axis.normalized();
    if p.spray_flatten == 0.0 {
        return base;
    }
    let opp = if p.opposite_leaves <= 0.0 {
        0.0
    } else if p.opposite_leaves >= 1.0 {
        1.0
    } else {
        p.opposite_leaves
    };
    let sf = p.spray_flatten * (1.0 - opp);
    if sf == 0.0 {
        return base;
    }
    let (shoot_lat, _) = shoot_plane(tangent, radial_alt);
    let side = if radial_alt.dot(shoot_lat) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let imbricate = (tangent * 0.85 + shoot_lat * (side * 0.52)).normalized();
    let mixed = base * (1.0 - sf) + imbricate * sf;
    if mixed.length_squared() > 1e-12 {
        mixed.normalized()
    } else {
        imbricate
    }
}

/// The matrix of the leaf at `point` along `axis`, its face turned toward
/// the first of `toward` and failing that the next (`leaflet::leaf_frame`).
pub(super) fn matrix(
    point: Vec3,
    axis: Vec3,
    toward: [Vec3; 3],
    p: CanopyParams,
    rng: &mut Rng,
) -> Result<[f32; 16]> {
    let ([side, axis, face], scale) = super::leaflet::drawn(axis, toward, &p, rng);
    let matrix = [
        side.x * scale,
        side.y * scale,
        side.z * scale,
        0.,
        axis.x * scale,
        axis.y * scale,
        axis.z * scale,
        0.,
        face.x * scale,
        face.y * scale,
        face.z * scale,
        0.,
        point.x,
        point.y,
        point.z,
        1.,
    ]
    .map(|v| v as f32);
    if !matrix.iter().all(|v| v.is_finite()) {
        return Err(Error::ResourceLimit("foliage transform overflow"));
    }
    Ok(matrix)
}

pub(super) fn station_frames(
    points: &[Vec3],
    along: &[f64],
    seed: Option<Vec3>,
) -> Vec<(Vec3, Vec3, Vec3)> {
    station_frame_iter(points, along, seed).collect()
}

/// A run's station frames, transported along it from its first normal:
/// `seed` laid across the first tangent where given (a fine root's run:
/// its attachment's laid side, fn-212 host decision 2026-10-07), else the
/// first tangent's `perpendicular`.
pub(super) fn station_frame_iter<'a>(
    points: &'a [Vec3],
    along: &'a [f64],
    seed: Option<Vec3>,
) -> impl Iterator<Item = (Vec3, Vec3, Vec3)> + 'a {
    let mut previous_segment = None;
    let mut previous_tangent = None;
    let mut carried_normal = Vec3::ZERO;
    points.windows(2).enumerate().map(move |(i, pair)| {
        let delta = pair[1] - pair[0];
        let segment = if delta.length_squared() > 0. {
            delta.normalized()
        } else {
            previous_segment.unwrap_or(Vec3::Y)
        };
        let tangent = previous_segment.map_or(segment, |previous: Vec3| {
            let sum = previous + segment;
            if sum.length_squared() > 1e-9 {
                sum.normalized()
            } else {
                segment
            }
        });
        carried_normal = previous_tangent.map_or_else(
            || seed.unwrap_or_else(|| tangent.perpendicular()),
            |previous| transport_normal(carried_normal, previous, tangent),
        );
        carried_normal -= tangent * carried_normal.dot(tangent);
        if carried_normal.length_squared() <= 1e-9 {
            carried_normal = tangent.perpendicular();
        }
        carried_normal = carried_normal.normalized();
        previous_segment = Some(segment);
        previous_tangent = Some(tangent);
        let mut output = (
            tangent,
            carried_normal,
            tangent.cross(carried_normal).normalized(),
        );
        let span = along[i + 1] - along[i];
        if span > 1e-12 {
            output.0 = delta / span;
            output.1 -= output.0 * output.1.dot(output.0);
            if output.1.length_squared() <= 1e-12 {
                output.1 = output.0.perpendicular();
            }
            output.1 = output.1.normalized();
            output.2 = output.0.cross(output.1).normalized();
        }
        output
    })
}

fn transport_normal(normal: Vec3, previous: Vec3, tangent: Vec3) -> Vec3 {
    let cross = previous.cross(tangent);
    let dot = previous.dot(tangent).clamp(-1., 1.);
    if dot < -1. + f64::EPSILON {
        let axis = if previous.x.abs() > previous.z.abs() {
            Vec3::new(-previous.y, previous.x, 0.)
        } else {
            Vec3::new(0., -previous.z, previous.y)
        };
        normal.rotate(axis.normalized(), PI)
    } else if cross.length_squared() > 0. {
        let sin = cross.length();
        let axis = cross / sin;
        let norm = (sin * sin + dot * dot).sqrt();
        if dot < -0.999999 || !norm.is_finite() || norm == 0. {
            normal.rotate(axis, sin.atan2_fixed(dot))
        } else {
            normal.rotate_sin_cos(axis, (sin / norm, dot / norm))
        }
    } else {
        normal
    }
}

#[cfg(test)]
/// A rotation-minimising frame at every point of the run.
fn frames(points: &[Vec3]) -> Vec<(Vec3, Vec3, Vec3)> {
    let mut segments = Vec::new();
    for w in points.windows(2) {
        let d = w[1] - w[0];
        segments.push(if d.length_squared() > 0. {
            d.normalized()
        } else {
            *segments.last().unwrap_or(&Vec3::Y)
        });
    }
    let mut tangents = vec![segments[0]];
    for w in segments.windows(2) {
        let d = w[0] + w[1];
        tangents.push(if d.length_squared() > 1e-9 {
            d.normalized()
        } else {
            w[1]
        });
    }
    tangents.push(*segments.last().unwrap());
    let mut normal = tangents[0].perpendicular();
    let mut result = Vec::new();
    for (i, &t) in tangents.iter().enumerate() {
        if i > 0 {
            let prev = tangents[i - 1];
            let cross = prev.cross(t);
            let dot = prev.dot(t).clamp(-1., 1.);
            if dot < -1. + f64::EPSILON {
                let a = if prev.x.abs() > prev.z.abs() {
                    Vec3::new(-prev.y, prev.x, 0.)
                } else {
                    Vec3::new(0., -prev.z, prev.y)
                };
                normal = normal.rotate(a.normalized(), PI);
            } else if cross.length_squared() > 0. {
                normal = normal.rotate(cross.normalized(), cross.length().atan2_fixed(dot));
            }
        }
        normal -= t * normal.dot(t);
        if normal.length_squared() <= 1e-9 {
            normal = t.perpendicular();
        }
        normal = normal.normalized();
        result.push((t, normal, t.cross(normal).normalized()));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streamed_frames_match_canonical_transport_and_projection() {
        for points in [
            vec![Vec3::ZERO, Vec3::Y, Vec3::Y, Vec3::ZERO, Vec3::X],
            vec![Vec3::ZERO, Vec3::new(1e-14, 0., 0.), Vec3::new(1., 2., -3.)],
            (0..128)
                .map(|i| {
                    let t = i as f64 * 0.17;
                    Vec3::new(t.cos_fixed(), t * 0.2, t.sin_fixed())
                })
                .collect(),
            vec![
                Vec3::ZERO,
                Vec3::new(1e30, 0., 0.),
                Vec3::new(1e30, 1e30, 0.),
            ],
            vec![Vec3::ZERO, Vec3::Y, Vec3::new(1e-8, 0., 0.), Vec3::X],
        ] {
            let mut along = vec![0.];
            for p in points.windows(2) {
                along.push(along.last().unwrap() + p[1].distance(p[0]));
            }
            let actual = station_frames(&points, &along, None);
            assert_eq!(actual.len(), points.len() - 1);
            let original = frames(&points);
            for segment in 0..points.len() - 1 {
                let (mut tangent, mut normal, mut binormal) = original[segment];
                let span = along[segment + 1] - along[segment];
                if span > 1e-12 {
                    tangent = (points[segment + 1] - points[segment]) / span;
                    normal -= tangent * normal.dot(tangent);
                    if normal.length_squared() <= 1e-12 {
                        normal = tangent.perpendicular();
                    }
                    normal = normal.normalized();
                    binormal = tangent.cross(normal).normalized();
                }
                assert_eq!(actual[segment].0, tangent);
                assert!((actual[segment].1 - normal).length() < 1e-12);
                assert!((actual[segment].2 - binormal).length() < 1e-12);
                let (t, n, b) = actual[segment];
                for axis in [t, n, b] {
                    assert!((axis.length() - 1.).abs() < 1e-12);
                }
                assert!(t.dot(n).abs() < 1e-12);
                assert!((t.cross(n) - b).length() < 1e-12);
            }
        }
    }

    #[test]
    fn algebraic_transport_handles_parallel_antiparallel_and_near_turns() {
        for t in [
            Vec3::Y,
            -Vec3::Y,
            Vec3::new(1e-9, -1., 0.).normalized(),
            Vec3::new(0.3, 0.8, -0.2).normalized(),
        ] {
            let n = transport_normal(Vec3::X, Vec3::Y, t);
            assert!(n.is_finite());
            assert!((n.length() - 1.).abs() < 1e-12);
            assert!(n.dot(t).abs() < 1e-8);
        }
    }
}
