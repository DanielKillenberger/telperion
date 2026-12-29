//! A built tree's motion (`outputs.motion`): the core's wind solver for it,
//! the limb each wood vertex, leaf and floret rides on, and the wind and the
//! contacts a caller sets. The solver is `telperion_core::wind`, the one the
//! reference renderer draws with; nothing here integrates or bends.
use telperion_core::{
    foliage::Instances,
    motion::{MotionHierarchy, MotionRig},
    surface::{Curve, SurfaceMesh},
    wind::{Contact, LimbPose, WindSolver},
    Error, Result,
};

/// Floats one packed pose holds: five `vec4<f32>`.
pub(crate) const POSE_FLOATS: usize = size_of::<LimbPose>() / size_of::<f32>();

pub(crate) struct Motion {
    solver: WindSolver,
    /// The wind the next `advance` blows: strength, direction in radians
    /// and gust.
    wind: [f32; 3],
    /// The limb of each wood vertex, chunk by chunk.
    pub(crate) wood: Vec<Vec<u32>>,
    /// The limb of each leaf and of each floret, in placement order.
    pub(crate) foliage: Vec<u32>,
    pub(crate) organ: Vec<u32>,
    /// The limb of each prickle: its run's.
    pub(crate) prickles: Vec<u32>,
    /// Two words a limb: its parent (`u32::MAX` at a root) and its order.
    pub(crate) links: Vec<u32>,
}

fn reserved<T>(n: usize) -> Result<Vec<T>> {
    let mut out = Vec::new();
    out.try_reserve_exact(n)
        .map_err(|_| Error::ResourceLimit("motion output"))?;
    Ok(out)
}

impl Motion {
    /// The solver for the tree `curve` traces, at rest in calm. A leaf rides
    /// the limb of the run that bears it (`hierarchy.foliage_limbs`), as the
    /// wood of that run does; a floret, which names no run, the limb nearest
    /// its seat.
    pub(crate) fn of(
        curve: &Curve,
        rig: MotionRig,
        (hierarchy, prickles): (&MotionHierarchy, &[u32]),
        wood: Option<&SurfaceMesh>,
        organ: Option<&Instances>,
    ) -> Result<Self> {
        let bounds = curve
            .bounds()
            .ok_or(Error::InvalidInput("motion needs a tree with wood"))?;
        let mut solver = WindSolver::default();
        solver.set_tree(curve, rig, bounds, None, organ);
        let limb = |run: u32| solver.run_to_limb().get(run as usize).copied().unwrap_or(0);
        let mut foliage = reserved(hierarchy.foliage_limbs.len())?;
        foliage.extend(hierarchy.foliage_limbs.iter().map(|&run| limb(run)));
        let prickles = prickles.iter().map(|&run| limb(run)).collect();
        let mut chunks = reserved(wood.map_or(0, |w| w.chunks.len()))?;
        for (k, chunk) in wood.iter().flat_map(|w| w.chunks.iter().enumerate()) {
            let mut ids = reserved(chunk.positions.len() / 3)?;
            ids.resize(chunk.positions.len() / 3, 0u32);
            let pieces = wood.iter().flat_map(|w| &w.run_table);
            for piece in pieces.filter(|p| p.chunk as usize == k) {
                let (first, count) = (piece.span.first_index, piece.span.index_count);
                let drawn = &chunk.indices[first as usize..(first + count) as usize];
                for &v in drawn {
                    ids[usize::from(v)] = limb(piece.run);
                }
            }
            chunks.push(ids);
        }
        let links = solver.links().flatten().collect();
        let organ = solver.take_lazy_maps().1.unwrap_or_default();
        Ok(Self {
            solver,
            wind: [0.0; 3],
            wood: chunks,
            foliage,
            organ,
            prickles,
            links,
        })
    }

    /// The wind from the next `advance` on: `strength` and `gust` as shares
    /// in `0..=1`, the scene row's own ranges, and `degrees` the way it
    /// blows, 0 along +X and 90 along +Z. A value outside is refused by name.
    /// They arrive as the caller's own f64, so a share a hair past its range
    /// is refused before any rounding to f32 could fold it back in.
    pub(crate) fn set_wind(&mut self, strength: f64, degrees: f64, gust: f64) -> Result<()> {
        let share = |field, v: f64| match (0.0..=1.0).contains(&v) {
            true => Ok(v as f32),
            false => Err(Error::InvalidValue {
                field,
                value: format!("{v}"),
            }),
        };
        let degrees = degrees as f32;
        if !degrees.is_finite() {
            return Err(Error::InvalidValue {
                field: "wind.direction",
                value: format!("{degrees}"),
            });
        }
        self.wind = [
            share("wind.strength", strength)?,
            degrees.to_radians(),
            share("wind.gust", gust)?,
        ];
        // Wind dropped to calm leaves no wind pose behind, unless a contact
        // is moving the limbs (`Renderer::set_scene`).
        if strength <= 0.0 {
            self.solver.calm();
        }
        Ok(())
    }

    /// Replaces the contacts with those `packed` holds, seven little-endian
    /// f32 each (`Contact::unpack`); an invalid one refuses them all and the
    /// contacts held stay.
    pub(crate) fn set_contacts(&mut self, packed: &[u8]) -> Result<()> {
        let float = |b: &[u8]| f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
        let floats: Vec<f32> = packed.chunks_exact(4).map(float).collect();
        self.solver.set_contacts(&Contact::unpack(&floats)?);
        Ok(())
    }

    /// Steps the limbs to the clock's `seconds`, as the reference renderer
    /// does (`Renderer::set_wind_time`): in wind, or while a contact holds
    /// or its motion settles, the solver advances; in calm with nothing on
    /// the tree it stands at its exact rest poses. The time is a caller's
    /// clock, so one that is not finite is refused by name.
    pub(crate) fn advance(&mut self, seconds: f32) -> Result<()> {
        if !seconds.is_finite() {
            return Err(Error::InvalidValue {
                field: "motion time",
                value: format!("{seconds}"),
            });
        }
        let [strength, direction, gust] = self.wind;
        if strength > 0.0 || self.solver.touched() {
            self.solver.advance(seconds, strength, direction, gust);
        } else {
            self.solver.reset();
        }
        Ok(())
    }

    pub(crate) fn settled(&self) -> bool {
        self.solver.settled()
    }

    pub(crate) fn poses(&self) -> &[LimbPose] {
        self.solver.poses()
    }
}

#[cfg(test)]
mod tests;
