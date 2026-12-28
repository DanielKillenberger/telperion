//! Adventitious initials on woody internodes. The grower supplies one span per
//! biological segment, independent of the number of subdivisions in its pose.
use super::*;
use crate::tree::RootBearer;

pub(crate) struct Span {
    pub frame: Option<[Vec3; 2]>,
    pub first: u32,
    pub last: u32,
    pub key: u64,
    pub order: u8,
    pub years: f64,
}

pub(crate) fn grow(
    tree: &Tree,
    roots: &RootTraits,
    ratio: f64,
    collar: &Collar,
    seed: u32,
    spans: impl Iterator<Item = Span>,
    ground: impl Fn(f64, f64) -> f64 + Copy,
) -> Result<Vec<RootRun>> {
    let mut aerial = Vec::new();
    for span in spans {
        initiate(tree, roots, seed, span, &ground, &mut aerial)?;
    }
    let demand = roots_volume(&aerial, &ground);
    // The surface plate belongs to the original stem's ground plane.
    // Only aerial tips seek the local soil below the canes.
    if demand == 0. {
        return layout_roots(tree, roots, ratio, collar, seed);
    }
    let volume = rooted_volume(tree) * collar.volume;
    let budget = ratio * volume;
    // Preserve the collar modulus. Reserve only what is available after
    // funding the collar inset of every primary. Retracting the inset
    // forces the lateral solver to retract the whole distal sweep first,
    // erasing every buttress even with ample carbon for its socket.
    let mut lateral = layout_roots(tree, roots, ratio, collar, seed)?;
    let surface = roots_volume(&lateral, &flat_ground);
    if demand + surface > budget && surface > 0. {
        let origin = tree.nodes[0].position;
        let r = tree.nodes[0].radius;
        let wood = r * collar.wood_radius;
        let height = tree
            .nodes
            .iter()
            .map(|n| n.position.y - origin.y)
            .fold(r.max(tree.stood.height - origin.y), f64::max);
        let sections = collar_sections(wood, roots, seed);
        let minimal = build_with_reach_scale(
            origin,
            r,
            wood,
            height,
            &sections,
            roots,
            seed,
            1e-4,
            1.,
            &flat_ground,
        )?;
        // A plate short of wood already spends the whole budget on less than
        // `minimal`, so what it got is the floor.
        let floor = roots_volume(&minimal, &flat_ground).min(surface);
        let available = (budget - floor).max(0.);
        let reserve = demand.min(available * (demand / (demand + surface - floor)).clamp(0., 1.));
        if reserve > 0. {
            lateral = layout_roots(tree, roots, (budget - reserve) / volume, collar, seed)?;
        }
    }
    let funded = (budget - roots_volume(&lateral, &flat_ground)).max(0.);
    let scale = (funded / demand).min(1.).sqrt();
    if scale > 0. {
        for mut run in aerial {
            for s in &mut run.samples {
                s.radius *= scale;
            }
            lateral.push(run);
        }
    }
    Ok(lateral)
}

fn initiate(
    tree: &Tree,
    roots: &RootTraits,
    seed: u32,
    span: Span,
    ground: &impl Fn(f64, f64) -> f64,
    runs: &mut Vec<RootRun>,
) -> Result<()> {
    let nodes = &tree.nodes;
    let first = &nodes[span.first as usize];
    let start = tree
        .cane_foot(span.first as usize)
        .unwrap_or(nodes[first.parent.unwrap() as usize].position);
    let [base, tip] = span
        .frame
        .unwrap_or([start, nodes[span.last as usize].position]);
    let axis = tip - base;
    let length = axis.length();
    if length <= STATION_EPS_M || first.start_radius <= 0.005 || span.years <= 0. {
        return Ok(());
    }
    let t = axis / length;
    let tolerance = roots.aerial_persistence;
    let order = f64::from(span.order);
    // Stochastic spacing along each internode. A partial last slot grows
    // in from zero when the internode length reaches the keyed location.
    let spacing = 0.16;
    for i in 0..(length / spacing).ceil() as u64 {
        let random = |n| root_unit(seed, span.key ^ 0x4145_5249_414c, i * 8 + n);
        let distance = (i as f64 + 0.06 + 0.88 * random(0)) * spacing;
        if distance >= length {
            continue;
        }
        let mut node = span.first;
        let mut prev = start;
        let mut d = distance * (nodes[span.last as usize].position - start).length() / length;
        while node < span.last {
            let p = nodes[node as usize].position;
            let step = p.distance(prev);
            if d <= step {
                break;
            }
            d -= step;
            prev = p;
            node += 1;
        }
        let edge = &nodes[node as usize];
        let step = edge.position.distance(prev);
        if step <= STATION_EPS_M {
            continue;
        }
        let fraction = (d / step).clamp(0., 1.);
        let centre = prev + (edge.position - prev) * fraction;
        let r = lerp(edge.start_radius, edge.radius, fraction);
        let origin = base + t * distance;
        let height = origin.y - ground(origin.x, origin.z);
        let exposure = (-height.max(0.) / (0.55 + 9. * tolerance * tolerance)
            - order / (0.32 + 3.2 * tolerance))
            .exp_fixed();
        let maturity = smoothstep(0.005, 0.043, r) * smoothstep(0., 2., span.years);
        // Persistently humid sites let initials survive on the sheltered
        // undersides of limbs. Exposed vertical bark drains more readily.
        let shelter = 1. - 0.86 * tolerance.powi(3) * t.y * t.y;
        let eligibility = roots.adventitious_rooting
            * shelter
            * exposure
            * maturity
            * smoothstep(0., 0.2, height)
            * smoothstep(0., 0.035, length - distance);
        let presence = smoothstep(0., 0.13, eligibility - random(1));
        if presence == 0. {
            continue;
        }
        let azimuth = random(2) * std::f64::consts::TAU;
        let horizontal = Vec3::new(azimuth.cos_fixed(), 0., azimuth.sin_fixed());
        let radial = horizontal - t * horizontal.dot(t);
        let underside = t * t.y - Vec3::Y;
        let outward = (radial * (0.14 + t.y * t.y) + underside).normalized();
        let elongation = 0.36 + 0.48 * random(3);
        let speed = elongation * presence;
        let initial = Initial {
            centre,
            origin,
            outward,
            r,
            presence,
            speed,
            time: span.years * presence,
            // The initial, radial fraction of one extension season clears
            // upright wood. It is independent of later cambial thickening.
            clearance: elongation * (0.15 + 0.75 * t.y * t.y),
            response: (0.32 + 6. * roots.root_gravitropism.powi(2)) * (0.8 + 0.4 * random(4)),
            strength: 0.29 + 0.34 * random(5),
            phase: random(6) * std::f64::consts::TAU,
            support: tree.nodes[0].radius,
        };
        if let Some(run) = initial.extend(RootBearer { node, fraction }, ground)? {
            runs.push(run);
        }
    }
    Ok(())
}

struct Initial {
    centre: Vec3,
    origin: Vec3,
    outward: Vec3,
    r: f64,
    presence: f64,
    speed: f64,
    time: f64,
    clearance: f64,
    response: f64,
    strength: f64,
    phase: f64,
    support: f64,
}

impl Initial {
    fn extend(
        &self,
        bearer: RootBearer,
        ground: &impl Fn(f64, f64) -> f64,
    ) -> Result<Option<RootRun>> {
        let length = self.speed * self.time;
        if length <= STATION_EPS_M {
            return Ok(None);
        }
        let lateral = Vec3::new(self.outward.x, 0., self.outward.z);
        let theta = lateral.length().atan2_fixed(-self.outward.y);
        let heading = lateral.normalized();
        let mut samples = vec![RootSample {
            position: self.centre,
            radius: 0.,
            along: 0.,
        }];
        let mut p = self.origin;
        let mut s = 0.;
        let mut contact = None;
        let altitude = |p: Vec3| p.y - ground(p.x, p.z);
        // Follow the bearer at the socket, fading its displacement out
        // above the foot. Neither cambial expansion nor annual creep moves
        // the station where the original trajectory entered the soil.
        let height = altitude(self.origin);
        let socket_height = altitude(self.centre);
        if socket_height <= 0. || height <= 0. {
            return Ok(None);
        }
        let burial = 0.06 + 0.16 * self.strength;
        while s < length {
            let step = grid_step(s);
            let angle =
                theta * (-self.response * (s + step * 0.5 - self.clearance).max(0.)).exp_fixed();
            // Small lateral differences in extension turn the growing tip
            // smoothly about the gravity vector. Keep the initial socket straight.
            let wander = 0.055
                * smoothstep(0., 0.45, s)
                * ((s * 2.3 + self.phase).sin_fixed() + 0.38 * (s * 6.1 + self.phase).sin_fixed());
            let tangent = (heading * angle.sin_fixed() - Vec3::Y * angle.cos_fixed()
                + heading.cross(Vec3::Y) * wander)
                .normalized();
            let mut ds = step.min(length - s);
            if contact.is_none() && altitude(p + tangent * ds) <= 0. {
                let (mut lo, mut hi) = (0., ds);
                for _ in 0..32 {
                    let mid = (lo + hi) * 0.5;
                    if altitude(p + tangent * mid) > 0. {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                contact = Some(s + hi);
                if hi > STATION_EPS_M {
                    ds = hi;
                }
            }
            if let Some(hit) = contact {
                ds = ds.min(hit + burial - s);
            }
            if ds <= 1e-8 {
                break;
            }
            p += tangent * ds;
            s += ds;
            let h = altitude(p);
            let mut position = p;
            if h > 0. {
                position += (self.centre - self.origin) * smoothstep(0., height * 0.75, h);
                // Scale height above soil monotonically even when a bough
                // has sagged far below its original heading.
                position.y = ground(position.x, position.z) + h * socket_height / height;
            }
            samples.push(RootSample {
                position,
                radius: 0.,
                along: s,
            });
            if contact.is_some_and(|hit| s >= hit + burial - 1e-8) {
                break;
            }
        }
        if samples.len() < 2 {
            return Ok(None);
        }
        let years = contact.map_or(0., |hit| (self.time - hit / self.speed).max(0.));
        let thickening = 1. - (-0.24 * years).exp_fixed();
        let fine = (0.075 * self.r).min(0.004);
        let radius =
            self.presence * lerp(fine * fine, (self.r * self.strength).powi(2), thickening).sqrt();
        for sample in &mut samples {
            let taper = smoothstep(0., burial, s - sample.along);
            // Local girth constrains the socket. Farther down, the new
            // support shares load with the stem and widens toward its foot.
            let butt = (self.support / self.r).max(1.).sqrt();
            let share = thickening * smoothstep(0., 0.32 + 2. * self.r, sample.along);
            let foot = 1. + 0.25 * thickening * smoothstep(0.75, 1., sample.along / s);
            sample.radius = radius * lerp(1., butt, share) * foot * (0.05 + 0.95 * taper);
        }
        Ok(Some(RootRun {
            bearer: Some(bearer),
            parent: None,
            collar: None,
            samples,
        }))
    }
}

#[cfg(test)]
mod tests;
