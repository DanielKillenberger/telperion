//! Where the valley's stones lie over its ground, that no plant is set on one.
use super::{
    floor::{STONE_RADIUS, STONE_SCALE},
    ground::mesh_height,
};
use crate::forest::{
    undergrowth::{
        blades::{Blade, Part},
        mesh::{self, GrowthMesh},
    },
    UndergrowthInstance,
};

/// The two edges of each blade of a plant where it leaves the ground, from the
/// plant's own foot.
pub(super) struct Feet(Vec<[f64; 3]>);

impl Feet {
    pub(super) fn of(blades: &[Blade]) -> Self {
        let edges = |blade: &Blade| {
            let foot = blade.at(0.0);
            [-1.0, 1.0].map(|out| {
                std::array::from_fn(|k| {
                    f64::from(foot.at[k]) + out * f64::from(foot.half * foot.side[k])
                })
            })
        };
        let rooted = |blade: &&Blade| !matches!(blade.part, Part::Leaflet { .. });
        Self(blades.iter().filter(rooted).flat_map(edges).collect())
    }

    /// Where they are for a plant that stands at a point, so large, turned and
    /// leant: `plant_place` of the shader.
    pub(super) fn at(
        &self,
        foot: [f64; 3],
        scale: f64,
        [turn, lean]: [f64; 2],
    ) -> impl Iterator<Item = [f64; 3]> + '_ {
        (self.0.iter()).map(move |&own| placed(own, foot, scale, [turn, lean]))
    }
}

/// Where a point of a plant's own shape is.
pub(in crate::forest) fn placed(
    own: [f64; 3],
    foot: [f64; 3],
    scale: f64,
    [turn, lean]: [f64; 2],
) -> [f64; 3] {
    let [x, y, z] = own.map(|v| v * scale);
    let (s, c) = lean.sin_cos();
    let (x, y) = (x * c + y * s, y * c - x * s);
    let (s, c) = turn.sin_cos();
    [
        foot[0] + x * c + z * s,
        foot[1] + y,
        foot[2] - x * s + z * c,
    ]
}

/// The stones by `z`, and the mesh they share.
pub(super) struct Stones {
    lain: Vec<UndergrowthInstance>,
    mesh: GrowthMesh,
}

impl Stones {
    pub(super) fn new(stones: &[UndergrowthInstance]) -> Self {
        let mut lain = stones.to_vec();
        lain.sort_by(|a, b| a.pos_scale[2].total_cmp(&b.pos_scale[2]));
        Self {
            lain,
            mesh: mesh::stone(),
        }
    }

    /// Whether one of them lies over the ground at any of these places.
    pub(super) fn under(&self, mut places: impl Iterator<Item = [f64; 3]>) -> bool {
        places.any(|[x, _, z]| self.over([x, z]))
    }

    fn over(&self, at: [f64; 2]) -> bool {
        let most = STONE_RADIUS * STONE_SCALE;
        let z = |stone: &UndergrowthInstance| f64::from(stone.pos_scale[2]);
        let first = self.lain.partition_point(|stone| z(stone) < at[1] - most);
        (self.lain[first..].iter())
            .take_while(|stone| z(stone) < at[1] + most)
            .any(|stone| covers(&self.mesh, stone, at))
    }
}

/// Whether a stone's surface lies over the ground at a place.
fn covers(mesh: &GrowthMesh, stone: &UndergrowthInstance, [x, z]: [f64; 2]) -> bool {
    let [sx, sy, sz, scale] = stone.pos_scale.map(f64::from);
    let (dx, dz) = (x - sx, z - sz);
    if dx.hypot(dz) > STONE_RADIUS * scale {
        return false;
    }
    // Back into the mesh's own metres.
    let (s, c) = f64::from(stone.rot_tint[0]).sin_cos();
    let own = [(dx * c - dz * s) / scale, (dx * s + dz * c) / scale];
    let ground = (mesh_height(x, z) - sy) / (scale * f64::from(stone.rot_tint[1]));
    mesh.indices.chunks(3).any(|tri| {
        let [a, b, c] = [0, 1, 2].map(|k| mesh.vertices[tri[k] as usize].pos.map(f64::from));
        let area = |o: [f64; 3], p: [f64; 3], [x, z]: [f64; 2]| {
            (p[0] - o[0]) * (z - o[2]) - (p[2] - o[2]) * (x - o[0])
        };
        let whole = area(a, b, [c[0], c[2]]);
        let (u, v) = (area(c, a, own) / whole, area(a, b, own) / whole);
        let inside = u >= 0.0 && v >= 0.0 && u + v <= 1.0;
        inside && a[1] * (1.0 - u - v) + b[1] * u + c[1] * v > ground
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forest::{
        landscape::{landscape_specs, landscape_undergrowth},
        undergrowth::fern,
    };

    /// A stone as wide as it is tall, half in the ground, covers its middle and
    /// nothing past its rim; one sunk deeper than it is tall covers nothing.
    #[test]
    fn a_stone_covers_the_ground_it_rises_from() {
        let (x, z) = (20.0, 30.0);
        let lain = |up: f64| {
            let y = mesh_height(x, z) + up;
            Stones::new(&[UndergrowthInstance {
                pos_scale: [x, y, z, 1.0].map(|v| v as f32),
                rot_tint: [0.7, 1.0, 0.5, 0.5],
            }])
        };
        assert!(lain(0.0).over([x, z]));
        assert!(lain(0.0).over([x + 0.4, z - 0.4]));
        assert!(!lain(0.0).over([x + 1.25, z]));
        assert!(!lain(-3.0).over([x, z]));
    }

    /// A frond may end in a hillside, but no piece of one lies loose before it.
    #[test]
    fn hardly_a_frond_comes_out_of_the_ground_again() {
        let ferns = landscape_undergrowth(&landscape_specs(64)).fronds;
        let mut blades = fern::fern().0;
        blades.retain(|blade| matches!(blade.part, Part::Midrib { .. }));
        let loose = |item: &UndergrowthInstance, blade: &Blade| {
            let [x, y, z, scale] = item.pos_scale.map(f64::from);
            let [turn, lean, ..] = item.rot_tint.map(f64::from);
            let over: Vec<f64> = (2..=24)
                .map(|i| {
                    let own = blade.at(i as f32 / 24.0).at.map(f64::from);
                    let [x, y, z] = placed(own, [x, y, z], scale, [turn, lean]);
                    y - mesh_height(x, z)
                })
                .collect();
            // Out only past its first third, or out, under and out again.
            let out = |over: &[f64]| over.iter().position(|&over| over > 0.01);
            out(&over).is_some_and(|first| {
                let dips = over[first..].iter().position(|&over| over < -0.005);
                first > 7 || dips.is_some_and(|dip| out(&over[first + dip..]).is_some())
            })
        };
        let pairs = || {
            ferns
                .iter()
                .flat_map(|item| blades.iter().map(move |b| (item, b)))
        };
        let count = pairs().filter(|(item, blade)| loose(item, blade)).count();
        let all = ferns.len() * blades.len();
        assert!(count * 200 < all, "{count} of {all} fronds");
    }
}
