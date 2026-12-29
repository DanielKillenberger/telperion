//! Always-Physical `WindSolver` FFI: arbitrary body motion, sphere & ground
//! plane contacts, axe strikes with progressive stiffness weakening, fracture
//! event draining, and exact cantilever point deformation.

use crate::{
    ffi_guard, ffi_value, map_core_error, mesh::TelperionMesh, session::TelperionCutRegion,
    TelperionStatus, TELPERION_CUT_MAX_PLANES, TELPERION_CUT_PLANES,
    TELPERION_FRACTURE_BRANCH_SEVER, TELPERION_FRACTURE_TRUNK_FELL,
};
use std::ptr;
use telperion_core::wind::{
    Contact, FractureEvent, FractureKind, GroundPlane, LimbPose, TwigImpulseSlot, TwigPose,
    WindSolver, TWIG_SLOTS,
};

pub struct TelperionWindSolver {
    inner: WindSolver,
    /// Reused validation buffer. Invalid batches leave the solver contacts intact.
    contact_scratch: Vec<Contact>,
    /// Pending fractures kept until `telperion_wind_take_fractures` succeeds with enough capacity.
    fracture_queue: Vec<FractureEvent>,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionLimbInfo {
    pub limb_id: u32,
    pub parent: u32,
    pub order: u32,
    pub is_trunk: u32,
    pub pivot: [f32; 3],
    pub dir: [f32; 3],
    pub length: f32,
    pub radius: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionLimbPose {
    pub base_rest: [f32; 4],
    pub base_world: [f32; 4],
    pub base_quat: [f32; 4],
    pub dir: [f32; 4],
    pub bend: [f32; 4],
}

const _: () = {
    assert!(std::mem::size_of::<TelperionLimbPose>() == std::mem::size_of::<LimbPose>());
    assert!(std::mem::align_of::<TelperionLimbPose>() == std::mem::align_of::<LimbPose>());
};

/// One limb's twigs beside its `TelperionLimbPose` (`telperion_core::wind::TwigPose`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionTwigPose {
    pub whip: [f32; 3],
    pub core: f32,
    pub reach: f32,
    pub root: f32,
    pub reserved: [f32; 2],
}

/// One contact impulse ringing in the twigs (`telperion_core::wind::TwigImpulseSlot`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionTwigImpulseSlot {
    pub start: [f32; 4],
    pub span: [f32; 4],
    pub flex: [f32; 4],
}

const _: () = {
    assert!(std::mem::size_of::<TelperionTwigPose>() == std::mem::size_of::<TwigPose>());
    assert!(std::mem::align_of::<TelperionTwigPose>() == std::mem::align_of::<TwigPose>());
    assert!(
        std::mem::size_of::<TelperionTwigImpulseSlot>() == std::mem::size_of::<TwigImpulseSlot>()
    );
    assert!(
        std::mem::align_of::<TelperionTwigImpulseSlot>() == std::mem::align_of::<TwigImpulseSlot>()
    );
    assert!(TWIG_SLOTS == crate::TELPERION_TWIG_SLOTS);
};

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionBodyMotion {
    pub world_to_local_quat: [f32; 4],
    pub linear_accel_local: [f32; 3],
    pub angular_vel_local: [f32; 3],
    pub angular_accel_local: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionContact {
    pub center: [f32; 3],
    pub radius: f32,
    pub push: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionGroundPlane {
    pub point: [f32; 3],
    pub normal: [f32; 3],
    pub stiffness: f32,
    pub friction: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionStrikeResult {
    pub limb_id: u32,
    pub cut_depth: f32,
    pub stiffness_factor: f32,
    pub fractured: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionLimbDamage {
    pub limb_id: u32,
    pub cut_depth: f32,
    pub cut_chord_s: f32,
    pub stiffness_factor: f32,
    pub severed: u32,
    pub notch_dir: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionFractureEvent {
    pub kind: u32,
    pub limb_id: u32,
    pub chord_s: f32,
    pub cut_point: [f32; 3],
    pub cut_normal: [f32; 3],
    pub cut_radius: f32,
    pub impulse_dir: [f32; 3],
    pub severed_limbs_offset: u32,
    pub severed_limbs_count: u32,
    pub cut_region: TelperionCutRegion,
}

fn fracture_cut_region(ev: &FractureEvent) -> TelperionCutRegion {
    let core_planes = ev.cut_region.local_world_planes();
    let count = core_planes.len().min(TELPERION_CUT_MAX_PLANES);
    let mut plane_points = [[0.0f32; 3]; TELPERION_CUT_MAX_PLANES];
    let mut plane_normals = [[0.0f32; 3]; TELPERION_CUT_MAX_PLANES];
    for (k, &(pt, nm)) in core_planes.iter().take(count).enumerate() {
        plane_points[k] = [pt[0] as f32, pt[1] as f32, pt[2] as f32];
        plane_normals[k] = [nm[0] as f32, nm[1] as f32, nm[2] as f32];
    }
    TelperionCutRegion {
        kind: TELPERION_CUT_PLANES,
        origin: ev.cut_point,
        normal: ev.cut_normal,
        half_extents: [ev.cut_radius; 3],
        plane_count: count as u32,
        plane_points,
        plane_normals,
    }
}

/// # Safety
/// `mesh` must be null or a valid handle; `out_solver` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_create(
    mesh: *const TelperionMesh,
    out_solver: *mut *mut TelperionWindSolver,
) -> TelperionStatus {
    ffi_guard(|| {
        if mesh.is_null() || out_solver.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "mesh or out_solver is null".into(),
            ));
        }
        let m = unsafe { &*mesh };
        let mut solver = WindSolver::default();
        solver.set_tree(&m.curve, m.motion_rig, m.bounds, None, None);
        if let Some(cut) = &m.cut {
            solver = cut.solver(solver).map_err(map_core_error)?;
        }
        let boxed = Box::new(TelperionWindSolver {
            inner: solver,
            contact_scratch: Vec::new(),
            fracture_queue: Vec::new(),
        });
        unsafe {
            *out_solver = Box::into_raw(boxed);
        }
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or a live handle returned by `telperion_wind_create`, freed at most once.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_free(solver: *mut TelperionWindSolver) {
    let _ = ffi_value((), || {
        if !solver.is_null() {
            unsafe {
                drop(Box::from_raw(solver));
            }
        }
    });
}

/// # Safety
/// `solver` must be null or a valid `TelperionWindSolver` handle.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_limb_count(solver: *const TelperionWindSolver) -> u32 {
    ffi_value(0, || {
        if solver.is_null() {
            0
        } else {
            unsafe { (&*solver).inner.limb_count() as u32 }
        }
    })
}

/// 1 once every twig of a solver of loose ones lies still, and for any other.
///
/// # Safety
/// `solver` must be null or a valid `TelperionWindSolver` handle.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_lies(solver: *const TelperionWindSolver) -> u32 {
    ffi_value(1, || {
        let solver = unsafe { solver.as_ref() };
        solver.map_or(1, |solver| u32::from(solver.inner.lies()))
    })
}

/// # Safety
/// `solver` must be null or valid; `out_info` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_limb_info(
    solver: *const TelperionWindSolver,
    limb_id: u32,
    out_info: *mut TelperionLimbInfo,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || out_info.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver or out_info is null".into(),
            ));
        }
        let s = unsafe { &*solver };
        let Some(info) = s.inner.limb_info(limb_id) else {
            return Err((
                TelperionStatus::ErrOutOfRange,
                format!("limb_id {limb_id} out of range"),
            ));
        };
        unsafe {
            *out_info = TelperionLimbInfo {
                limb_id: info.limb_id,
                parent: info.parent,
                order: info.order,
                is_trunk: u32::from(info.is_trunk),
                pivot: info.pivot,
                dir: info.dir,
                length: info.length,
                radius: info.radius,
            };
        }
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or valid; non-null output pointers must be writable (`out_pos`/`out_dir` 3 floats, `out_radius` 1 float).
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_limb_sample(
    solver: *const TelperionWindSolver,
    limb_id: u32,
    s: f32,
    out_pos: *mut f32,
    out_dir: *mut f32,
    out_radius: *mut f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "solver is null".into()));
        }
        if !s.is_finite() || !(0.0..=1.0).contains(&s) {
            return Err((
                TelperionStatus::ErrInvalidArg,
                format!("limb sample fraction {s} out of [0, 1]"),
            ));
        }
        let solver_ref = unsafe { &*solver };
        let Some(sec) = solver_ref.inner.limb_section(limb_id, s) else {
            return Err((
                TelperionStatus::ErrOutOfRange,
                format!("limb_id {limb_id} out of range"),
            ));
        };
        unsafe {
            if !out_pos.is_null() {
                *out_pos = sec.position[0];
                *out_pos.add(1) = sec.position[1];
                *out_pos.add(2) = sec.position[2];
            }
            if !out_dir.is_null() {
                *out_dir = sec.tangent[0];
                *out_dir.add(1) = sec.tangent[1];
                *out_dir.add(2) = sec.tangent[2];
            }
            if !out_radius.is_null() {
                *out_radius = sec.radius;
            }
        }
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or live mutable; `motion` must be null or readable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_set_body_motion(
    solver: *mut TelperionWindSolver,
    motion: *const TelperionBodyMotion,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || motion.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver or motion is null".into(),
            ));
        }
        let s = unsafe { &mut *solver };
        let m = unsafe { *motion };
        s.inner
            .set_body_motion(
                m.world_to_local_quat,
                m.linear_accel_local,
                m.angular_vel_local,
                m.angular_accel_local,
            )
            .map_err(map_core_error)
    })
}

/// # Safety
/// `solver` must be null or live mutable; `contacts` must point to `count` readable items when `count > 0`.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_set_contacts(
    solver: *mut TelperionWindSolver,
    contacts: *const TelperionContact,
    count: u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "solver is null".into()));
        }
        if count > 0 && contacts.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "contacts is null with count > 0".into(),
            ));
        }
        let s = unsafe { &mut *solver };
        let slice = if count == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(contacts, count as usize) }
        };
        let parsed = &mut s.contact_scratch;
        parsed.clear();
        for c in slice {
            parsed.push(Contact::new(c.center, c.radius, c.push).map_err(map_core_error)?);
        }
        s.inner.set_contacts(parsed);
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or live mutable; `planes` must point to `count` readable items when `count > 0`.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_apply_ground_planes(
    solver: *mut TelperionWindSolver,
    planes: *const TelperionGroundPlane,
    count: u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "solver is null".into()));
        }
        if count > 0 && planes.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "planes is null with count > 0".into(),
            ));
        }
        let s = unsafe { &mut *solver };
        let slice = if count == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(planes, count as usize) }
        };
        let mut parsed = Vec::with_capacity(slice.len());
        for p in slice {
            parsed.push(
                GroundPlane::new(p.point, p.normal, p.stiffness, p.friction)
                    .map_err(map_core_error)?,
            );
        }
        s.inner.apply_ground_planes(&parsed);
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or live mutable; `local_dir` must point to 3 readable floats; `out_result` null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_apply_strike(
    solver: *mut TelperionWindSolver,
    limb_id: u32,
    chord_s: f32,
    local_dir: *const f32,
    impulse_ns: f32,
    cut_depth_m: f32,
    out_result: *mut TelperionStrikeResult,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || local_dir.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver or local_dir is null".into(),
            ));
        }
        let s = unsafe { &mut *solver };
        let dir = unsafe { [*(local_dir), *(local_dir.add(1)), *(local_dir.add(2))] };
        let res = s
            .inner
            .apply_strike(limb_id, chord_s, dir, impulse_ns, cut_depth_m)
            .map_err(map_core_error)?;
        s.fracture_queue.extend(s.inner.take_fractures());
        if !out_result.is_null() {
            unsafe {
                *out_result = TelperionStrikeResult {
                    limb_id: res.limb_id,
                    cut_depth: res.cut_depth,
                    stiffness_factor: res.stiffness_factor,
                    fractured: u32::from(res.fractured),
                };
            }
        }
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or live mutable, `whole` null or another live handle;
/// `out_shift` must be null or 3 writable floats, `out_turn` null or 4.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_go_on_from(
    solver: *mut TelperionWindSolver,
    whole: *const TelperionWindSolver,
    out_shift: *mut f32,
    out_turn: *mut f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || whole.is_null() || ptr::eq(solver, whole) {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver or whole is null, or both are one".into(),
            ));
        }
        let (part, whole) = unsafe { (&mut (*solver).inner, &(*whole).inner) };
        let stance = part.go_on_from(whole).map_err(map_core_error)?;
        unsafe {
            if !out_shift.is_null() {
                out_shift.cast::<[f32; 3]>().write_unaligned(stance.shift);
            }
            if !out_turn.is_null() {
                out_turn.cast::<[f32; 4]>().write_unaligned(stance.turn);
            }
        }
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or live mutable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_step(
    solver: *mut TelperionWindSolver,
    seconds: f32,
    strength: f32,
    direction_degrees: f32,
    gust: f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "solver is null".into()));
        }
        if ![seconds, strength, direction_degrees, gust]
            .iter()
            .all(|v| v.is_finite())
            || strength < 0.0
            || gust < 0.0
        {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "invalid non-finite or negative wind step argument".into(),
            ));
        }
        let s = unsafe { &mut *solver };
        s.inner
            .advance(seconds, strength, direction_degrees.to_radians(), gust);
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or valid; `out_poses` and `out_count` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_limb_poses(
    solver: *const TelperionWindSolver,
    out_poses: *mut *const TelperionLimbPose,
    out_count: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || out_poses.is_null() || out_count.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver, out_poses, or out_count is null".into(),
            ));
        }
        let s = unsafe { &*solver };
        let poses = s.inner.poses();
        unsafe {
            *out_poses = poses.as_ptr().cast::<TelperionLimbPose>();
            *out_count = poses.len() as u32;
        }
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or live mutable; output buffers must have at least the stated capacities when non-null.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_take_fractures(
    solver: *mut TelperionWindSolver,
    out_events: *mut TelperionFractureEvent,
    event_capacity: u32,
    out_event_count: *mut u32,
    out_severed_limbs: *mut u32,
    limb_capacity: u32,
    out_limb_count: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || out_event_count.is_null() || out_limb_count.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver, out_event_count, or out_limb_count is null".into(),
            ));
        }
        let s = unsafe { &mut *solver };
        s.fracture_queue.extend(s.inner.take_fractures());
        let ev_count = s.fracture_queue.len() as u32;
        let total_limbs: u32 = s
            .fracture_queue
            .iter()
            .map(|e| e.severed_limbs.len() as u32)
            .sum();

        unsafe {
            *out_event_count = ev_count;
            *out_limb_count = total_limbs;
        }

        // Query mode: caller passed NULL to discover required buffer sizes without draining.
        if out_events.is_null() {
            return Ok(());
        }
        if ev_count == 0 {
            return Ok(());
        }
        if event_capacity < ev_count || limb_capacity < total_limbs {
            return Err((
                TelperionStatus::ErrOutOfRange,
                format!("fracture buffer too small: need {ev_count} events / {total_limbs} limbs"),
            ));
        }
        if total_limbs > 0 && out_severed_limbs.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "out_severed_limbs is null when severed limbs are present".into(),
            ));
        }

        let events = std::mem::take(&mut s.fracture_queue);
        let ev_out = unsafe { std::slice::from_raw_parts_mut(out_events, ev_count as usize) };
        let limb_out = if total_limbs == 0 {
            &mut [][..]
        } else {
            unsafe { std::slice::from_raw_parts_mut(out_severed_limbs, total_limbs as usize) }
        };

        let mut offset = 0usize;
        for (slot, ev) in ev_out.iter_mut().zip(events.iter()) {
            let count = ev.severed_limbs.len();
            limb_out[offset..offset + count].copy_from_slice(&ev.severed_limbs);
            *slot = TelperionFractureEvent {
                kind: match ev.kind {
                    FractureKind::BranchSever => TELPERION_FRACTURE_BRANCH_SEVER,
                    FractureKind::TrunkFell => TELPERION_FRACTURE_TRUNK_FELL,
                },
                limb_id: ev.limb_id,
                chord_s: ev.chord_s,
                cut_point: ev.cut_point,
                cut_normal: ev.cut_normal,
                cut_radius: ev.cut_radius,
                impulse_dir: ev.impulse_dir,
                severed_limbs_offset: offset as u32,
                severed_limbs_count: count as u32,
                cut_region: fracture_cut_region(ev),
            };
            offset += count;
        }
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or valid; `out_damage` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_limb_damage(
    solver: *const TelperionWindSolver,
    limb_id: u32,
    out_damage: *mut TelperionLimbDamage,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || out_damage.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver or out_damage is null".into(),
            ));
        }
        let s = unsafe { &*solver };
        let Some(d) = s.inner.damage_state().limb_damage(limb_id) else {
            return Err((
                TelperionStatus::ErrOutOfRange,
                format!("limb_id {limb_id} out of range"),
            ));
        };
        unsafe {
            *out_damage = TelperionLimbDamage {
                limb_id: d.limb_id,
                cut_depth: d.cut_depth,
                cut_chord_s: d.cut_chord_s,
                stiffness_factor: d.stiffness_factor,
                severed: u32::from(d.severed),
                notch_dir: d.notch_dir,
            };
        }
        Ok(())
    })
}

/// # Safety
/// `pose` and `rest_point` must be readable; `out_pos` (3 floats) and optional `out_quat` (4 floats) writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_deform_point(
    pose: *const TelperionLimbPose,
    rest_point: *const f32,
    out_pos: *mut f32,
    out_quat: *mut f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if pose.is_null() || rest_point.is_null() || out_pos.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "pose, rest_point, or out_pos is null".into(),
            ));
        }
        let p = unsafe { *pose };
        let pt = unsafe { [*rest_point, *rest_point.add(1), *rest_point.add(2)] };
        if !pt.iter().all(|v| v.is_finite()) {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "rest_point contains non-finite value".into(),
            ));
        }
        let core_pose = LimbPose {
            base_rest: p.base_rest,
            base_world: p.base_world,
            base_quat: p.base_quat,
            dir: p.dir,
            bend: p.bend,
        };
        let (pos, quat) = core_pose.deform(pt);
        unsafe {
            *out_pos = pos[0];
            *out_pos.add(1) = pos[1];
            *out_pos.add(2) = pos[2];
            if !out_quat.is_null() {
                *out_quat = quat[0];
                *out_quat.add(1) = quat[1];
                *out_quat.add(2) = quat[2];
                *out_quat.add(3) = quat[3];
            }
        }
        Ok(())
    })
}

/// Each limb's twigs, in limb order beside `telperion_wind_limb_poses`.
///
/// # Safety
/// `solver` must be null or valid; `out_twigs` and `out_count` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_twig_poses(
    solver: *const TelperionWindSolver,
    out_twigs: *mut *const TelperionTwigPose,
    out_count: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || out_twigs.is_null() || out_count.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver, out_twigs, or out_count is null".into(),
            ));
        }
        let twigs = unsafe { &*solver }.inner.twigs();
        unsafe {
            *out_twigs = twigs.as_ptr().cast::<TelperionTwigPose>();
            *out_count = twigs.len() as u32;
        }
        Ok(())
    })
}

/// The `TELPERION_TWIG_SLOTS` contact impulses ringing in the twigs, and how
/// many of them, from the first, can hold one: zero on a tree nothing brushed.
///
/// # Safety
/// `solver` must be null or valid; `out_slots` and `out_active` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_twig_slots(
    solver: *const TelperionWindSolver,
    out_slots: *mut *const TelperionTwigImpulseSlot,
    out_active: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || out_slots.is_null() || out_active.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver, out_slots, or out_active is null".into(),
            ));
        }
        let ring = unsafe { &*solver }.inner.twig_contacts();
        unsafe {
            *out_slots = ring.slots().as_ptr().cast::<TelperionTwigImpulseSlot>();
            *out_active = ring.count() as u32;
        }
        Ok(())
    })
}

/// Where limb `limb_id` draws the rest point with its twigs' flex on top of
/// its pose: `telperion_wind_deform_point`, then the lag and the impulses.
///
/// # Safety
/// `solver` must be null or valid; `rest_point` readable; `out_pos` (3 floats)
/// and optional `out_quat` (4 floats) writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_deform_twig_point(
    solver: *const TelperionWindSolver,
    limb_id: u32,
    rest_point: *const f32,
    out_pos: *mut f32,
    out_quat: *mut f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || rest_point.is_null() || out_pos.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver, rest_point, or out_pos is null".into(),
            ));
        }
        let pt = unsafe { [*rest_point, *rest_point.add(1), *rest_point.add(2)] };
        if !pt.iter().all(|v| v.is_finite()) {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "rest_point contains non-finite value".into(),
            ));
        }
        let Some((pos, quat)) = unsafe { &*solver }.inner.deform(limb_id, pt) else {
            return Err((
                TelperionStatus::ErrOutOfRange,
                format!("limb_id {limb_id} is not a limb of the solver"),
            ));
        };
        unsafe {
            std::ptr::copy_nonoverlapping(pos.as_ptr(), out_pos, 3);
            if !out_quat.is_null() {
                std::ptr::copy_nonoverlapping(quat.as_ptr(), out_quat, 4);
            }
        }
        Ok(())
    })
}

/// # Safety
/// `solver` must be null or live mutable; `limb_ids` must point to `count` readable `u32` IDs.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_isolate_limbs(
    solver: *mut TelperionWindSolver,
    limb_ids: *const u32,
    count: u32,
    cut_limb_id: u32,
    cut_s: f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null() || limb_ids.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver or limb_ids is null".into(),
            ));
        }
        let s = unsafe { &mut *solver };
        let slice = unsafe { std::slice::from_raw_parts(limb_ids, count as usize) };
        let cut_root = if cut_limb_id == crate::TELPERION_LIMB_NONE {
            None
        } else {
            Some((cut_limb_id, cut_s))
        };
        s.inner
            .isolate_limbs(slice, cut_root)
            .map_err(map_core_error)?;
        Ok(())
    })
}

/// # Safety
/// `solver`, `local_point` (3 floats), `out_limb_id`, and `out_chord_s` must be valid when non-null;
/// `allowed_limbs` must point to `allowed_count` readable `u32` IDs when non-null.
#[no_mangle]
pub unsafe extern "C" fn telperion_wind_pick_limb(
    solver: *const TelperionWindSolver,
    local_point: *const f32,
    allowed_limbs: *const u32,
    allowed_count: u32,
    out_limb_id: *mut u32,
    out_chord_s: *mut f32,
) -> TelperionStatus {
    ffi_guard(|| {
        if solver.is_null()
            || local_point.is_null()
            || out_limb_id.is_null()
            || out_chord_s.is_null()
        {
            return Err((
                TelperionStatus::ErrNullPtr,
                "solver, local_point, out_limb_id, or out_chord_s is null".into(),
            ));
        }
        let pt = unsafe { [*local_point, *local_point.add(1), *local_point.add(2)] };
        if !pt.iter().all(|v| v.is_finite()) {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "local_point contains non-finite value".into(),
            ));
        }
        let allowed = if allowed_limbs.is_null() || allowed_count == 0 {
            None
        } else {
            Some(unsafe { std::slice::from_raw_parts(allowed_limbs, allowed_count as usize) })
        };
        let s = unsafe { &*solver };
        let Some((lid, frac)) = s.inner.pick_limb(pt, allowed) else {
            return Err((
                TelperionStatus::ErrOutOfRange,
                "no simulated limb available to pick".into(),
            ));
        };
        unsafe {
            *out_limb_id = lid;
            *out_chord_s = frac;
        }
        Ok(())
    })
}
