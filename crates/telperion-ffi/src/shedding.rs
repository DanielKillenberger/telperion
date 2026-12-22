//! When each leaf falls, for a native renderer that hides whole groups of them.

use crate::{ffi_guard, mesh::ptr_or_null, TelperionMesh, TelperionStatus};
use telperion_core::foliage::{leaf_senescence, withered, Instances};

/// The colouring clock at which each leaf falls, by the law the core drops it
/// with. A leaf that outlasts the autumn never does.
pub(crate) fn fall_clocks(leaves: &Instances, retained: f32) -> Vec<f32> {
    (0..leaves.len())
        .map(|i| {
            let leaf = leaves.leaves[i];
            let (m, scale) = (
                leaves.reference.unpack(leaf),
                leaves.reference.scale(leaf) as f32,
            );
            let axis = if scale > 0. { m[4] / scale } else { 0. };
            let sky = leaves.sky_visibility_at(i);
            let fallen = |clock| leaf_senescence(clock, sky, axis, retained) >= 1.;
            if withered(leaf) || !fallen(1.) {
                return f32::INFINITY;
            }
            let (mut hangs, mut falls) = (0., 1.);
            for _ in 0..f32::MANTISSA_DIGITS {
                let clock = 0.5 * (hangs + falls);
                *(if fallen(clock) {
                    &mut falls
                } else {
                    &mut hangs
                }) = clock;
            }
            falls
        })
        .collect()
}

/// Borrows, per leaf in `telperion_mesh_foliage` order, the colouring clock
/// (`leaf_phase[0]`) at which it falls: infinity for one that stays on.
///
/// # Safety
/// `mesh` must be null or valid; `out_clocks` and `out_count` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_mesh_leaf_fall_clocks(
    mesh: *const TelperionMesh,
    out_clocks: *mut *const f32,
    out_count: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        let (Some(m), Some(clocks), Some(count)) = (
            unsafe { mesh.as_ref() },
            unsafe { out_clocks.as_mut() },
            unsafe { out_count.as_mut() },
        ) else {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh, out_clocks or out_count is null".into(),
            ));
        };
        *clocks = ptr_or_null(&m.leaf_fall_clocks);
        *count = m.leaf_fall_clocks.len() as u32;
        Ok(())
    })
}
