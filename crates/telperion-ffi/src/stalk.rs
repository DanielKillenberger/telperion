//! The flowers' stalks for a native renderer: the rows `stalk.wgsl` lays them
//! from, and where each organ's inflorescence is seated on the wood.

use crate::{ffi_guard, mesh::ptr_or_null, TelperionMesh, TelperionStatus};
use telperion_core::{
    foliage::{withered, BloomParams, Instances, Reference},
    material::MaterialParams,
    math::Vec3,
    surface::{Bounds, Curve},
    wind::WindSolver,
};

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct TelperionStalkParams {
    pub rachis_m: f32,
    pub droop: f32,
    pub radius_m: f32,
    pub pedicel_m: f32,
    pub stalk_rgb: [f32; 3],
    pub cup_rgb: [f32; 3],
    pub forked: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionOrganSeatView {
    pub organ_count: u32,
    pub seats: *const f32,
    pub limb_ids: *const u32,
}

pub(crate) struct Stalks {
    params: TelperionStalkParams,
    pub(crate) seats: Vec<[f32; 4]>,
    pub(crate) limb_ids: Vec<u32>,
}

impl Stalks {
    /// Those of `organs` alone.
    pub(crate) fn sharing(&self, organs: &[u32]) -> Self {
        let each = || organs.iter().map(|&k| k as usize);
        Self {
            params: self.params,
            seats: each().map(|k| self.seats[k]).collect(),
            limb_ids: each().map(|k| self.limb_ids[k]).collect(),
        }
    }

    pub(crate) fn of(
        organs: Option<&Instances>,
        bloom: &BloomParams,
        material: &MaterialParams,
        (curve, bounds, run_to_limb): (&Curve, Bounds, &[u32]),
    ) -> Self {
        let [stalk_rgb, cup_rgb] = material.stalk_colours().map(|c| c.map(|v| v as f32));
        let params = TelperionStalkParams {
            rachis_m: bloom.rachis as f32,
            droop: bloom.droop as f32,
            radius_m: (0.5 * bloom.pedicel_width) as f32,
            pedicel_m: bloom.pedicel as f32,
            stalk_rgb,
            cup_rgb,
            forked: f32::from(u8::from(bloom.forks())),
        };
        let seats = organs.map_or_else(Vec::new, |o| seats(o, bloom));
        let limb_ids = seat_limbs(&seats, curve, bounds, run_to_limb);
        Self {
            params,
            seats,
            limb_ids,
        }
    }
}

/// Each organ's inflorescence seat and the share of its stalks that has
/// emerged. A rachis follows the florets it bears, so the walk runs backwards;
/// without one, a floret's own pedicel reaches the wood.
fn seats(organs: &Instances, bloom: &BloomParams) -> Vec<[f32; 4]> {
    let mut rachis = None;
    let mut seats: Vec<_> = (0..organs.len())
        .rev()
        .map(|i| {
            let share = organs
                .development
                .get(i)
                .map_or(1.0, |d| f64::from(d[3]) / 255.0);
            let at = organs.position(i);
            if withered(organs.leaves[i]) {
                rachis = Some(at);
            }
            let seat = rachis.unwrap_or_else(|| {
                let m = organs.matrix(i);
                let axis = Vec3::new(m[4].into(), m[5].into(), m[6].into()).normalized();
                at - axis * (bloom.pedicel * share)
            });
            [seat.x as f32, seat.y as f32, seat.z as f32, share as f32]
        })
        .collect();
    seats.reverse();
    seats
}

/// The limb that carries each seat. A floret can hang nearer to a neighbouring
/// twig than to its own, so its base does not name the limb it moves with.
fn seat_limbs(seats: &[[f32; 4]], curve: &Curve, bounds: Bounds, run_to_limb: &[u32]) -> Vec<u32> {
    let point = |s: &[f32; 4]| Vec3::new(s[0].into(), s[1].into(), s[2].into());
    let Some(first) = seats.first().map(point) else {
        return Vec::new();
    };
    let (low, high) = seats
        .iter()
        .map(point)
        .fold((first, first), |(a, b), p| (min(a, p), max(b, p)));
    let mut placed = Instances::new(Reference::spanning(low, high));
    for [x, y, z, _] in seats {
        #[rustfmt::skip]
        placed.push(&[
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            *x, *y, *z, 1.0,
        ]);
    }
    WindSolver::leaf_limb_map(curve, bounds, &placed, seats.len(), run_to_limb)
}

fn min(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z))
}

fn max(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z))
}

/// # Safety
/// `mesh` must be null or valid; `out_params` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_stalk_params(
    mesh: *const TelperionMesh,
    out_params: *mut TelperionStalkParams,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(m), Some(out)) = (unsafe { mesh.as_ref() }, unsafe { out_params.as_mut() })
        else {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_params is null".into(),
            ));
        };
        *out = m.stalks.params;
        Ok(())
    })
}

/// Borrows, per organ in `telperion_mesh_foliage` order, where its
/// inflorescence is seated on the wood and the limb that carries the seat.
///
/// # Safety
/// `mesh` must be null or valid; `out_seats` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_organ_seats(
    mesh: *const TelperionMesh,
    out_seats: *mut TelperionOrganSeatView,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(m), Some(out)) = (unsafe { mesh.as_ref() }, unsafe { out_seats.as_mut() }) else {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_seats is null".into(),
            ));
        };
        *out = TelperionOrganSeatView {
            organ_count: m.stalks.seats.len() as u32,
            seats: ptr_or_null(&m.stalks.seats).cast(),
            limb_ids: ptr_or_null(&m.stalks.limb_ids),
        };
        Ok(())
    })
}
