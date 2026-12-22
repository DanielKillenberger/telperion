//! `GrowthSession` FFI lifecycle: creation, annual stepping, obstacles, cuts,
//! crown summary, and single-pipeline mesh construction.

use crate::{
    ffi_guard, ffi_value, map_core_error, mesh::TelperionMesh, params::family_from_params,
    FfiResult, TelperionStatus, TELPERION_CUT_HALF_SPACE, TELPERION_CUT_MAX_PLANES,
    TELPERION_CUT_ORIENTED_BOX, TELPERION_CUT_PLANES,
};
use telperion_core::{
    environment::{Cut, Occluder, Solid},
    mesh::GrowthSession,
    Detail,
};

pub struct TelperionSession {
    inner: GrowthSession,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionObstacle {
    pub center: [f32; 3],
    pub half_extents: [f32; 3],
    pub yaw_rad: f32,
    pub attenuation: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionCutRegion {
    pub kind: u32,
    pub origin: [f32; 3],
    pub normal: [f32; 3],
    pub half_extents: [f32; 3],
    pub plane_count: u32,
    pub plane_points: [[f32; 3]; TELPERION_CUT_MAX_PLANES],
    pub plane_normals: [[f32; 3]; TELPERION_CUT_MAX_PLANES],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionCutOutcome {
    pub severed: u32,
    pub removed_segments: u32,
    pub removed_carbon: f64,
    pub removed_reserve: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionCrownSummary {
    pub center: [f64; 3],
    pub radius: f64,
    pub half_height: f64,
    pub leaf_area: f64,
    pub extinction_k: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TelperionSeasonState {
    pub leaf_phase: [f32; 4],
    pub leaf_scale: f32,
    pub leaf_keep: f32,
    pub season_now: f32,
    pub bloom_opens: f32,
    pub bloom_lasts: f32,
    pub bloom_stagger: f32,
    pub flower_presence: f32,
}

impl TelperionCutRegion {
    pub(crate) fn to_solid(self) -> FfiResult<Cut> {
        if self.kind == TELPERION_CUT_PLANES {
            let count = self.plane_count as usize;
            if count == 0 || count > TELPERION_CUT_MAX_PLANES {
                return Err((
                    TelperionStatus::ErrInvalidArg,
                    format!("cut plane_count {count} out of 1..={TELPERION_CUT_MAX_PLANES}"),
                ));
            }
            let mut planes = Vec::with_capacity(count);
            for k in 0..count {
                let pt = self.plane_points[k];
                let nm = self.plane_normals[k];
                if !pt.iter().all(|v| v.is_finite()) || !nm.iter().all(|v| v.is_finite()) {
                    return Err((
                        TelperionStatus::ErrInvalidArg,
                        "cut plane contains non-finite value".into(),
                    ));
                }
                let n = [f64::from(nm[0]), f64::from(nm[1]), f64::from(nm[2])];
                let nlen = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                if nlen <= 1e-12 {
                    return Err((
                        TelperionStatus::ErrInvalidArg,
                        "cut plane normal is zero".into(),
                    ));
                }
                planes.push((
                    [f64::from(pt[0]), f64::from(pt[1]), f64::from(pt[2])],
                    [n[0] / nlen, n[1] / nlen, n[2] / nlen],
                ));
            }
            return Ok(Solid::from_world([0.0; 3], 0.0, &planes));
        }
        if !self.origin.iter().all(|v| v.is_finite())
            || !self.normal.iter().all(|v| v.is_finite())
            || !self.half_extents.iter().all(|v| v.is_finite())
        {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "cut region contains non-finite value".into(),
            ));
        }
        let n = [
            f64::from(self.normal[0]),
            f64::from(self.normal[1]),
            f64::from(self.normal[2]),
        ];
        let nlen = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if nlen <= 1e-12 {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "cut region normal is zero".into(),
            ));
        }
        let u = [n[0] / nlen, n[1] / nlen, n[2] / nlen];
        let o = [
            f64::from(self.origin[0]),
            f64::from(self.origin[1]),
            f64::from(self.origin[2]),
        ];
        match self.kind {
            TELPERION_CUT_HALF_SPACE => Ok(Solid::from_world([0.0; 3], 0.0, &[(o, u)])),
            TELPERION_CUT_ORIENTED_BOX => {
                if self.half_extents.iter().any(|&h| h <= 0.0) {
                    return Err((
                        TelperionStatus::ErrInvalidArg,
                        "oriented box cut half_extents must be positive".into(),
                    ));
                }
                let up = if u[1].abs() < 0.9 {
                    [0.0, 1.0, 0.0]
                } else {
                    [1.0, 0.0, 0.0]
                };
                let cross = |p: [f64; 3], q: [f64; 3]| {
                    [
                        p[1] * q[2] - p[2] * q[1],
                        p[2] * q[0] - p[0] * q[2],
                        p[0] * q[1] - p[1] * q[0],
                    ]
                };
                let norm = |v: [f64; 3]| {
                    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-12);
                    [v[0] / l, v[1] / l, v[2] / l]
                };
                let v = norm(cross(u, up));
                let w = norm(cross(u, v));
                let h = [
                    f64::from(self.half_extents[0]),
                    f64::from(self.half_extents[1]),
                    f64::from(self.half_extents[2]),
                ];
                let plane = |ax: [f64; 3], ext: f64, sign: f64| {
                    let pn = [ax[0] * sign, ax[1] * sign, ax[2] * sign];
                    let pt = [o[0] + pn[0] * ext, o[1] + pn[1] * ext, o[2] + pn[2] * ext];
                    (pt, pn)
                };
                let planes = [
                    plane(u, h[0], 1.0),
                    plane(u, h[0], -1.0),
                    plane(v, h[1], 1.0),
                    plane(v, h[1], -1.0),
                    plane(w, h[2], 1.0),
                    plane(w, h[2], -1.0),
                ];
                Ok(Solid::from_world([0.0; 3], 0.0, &planes))
            }
            other => Err((
                TelperionStatus::ErrInvalidArg,
                format!("unknown cut region kind {other}"),
            )),
        }
    }
}

/// # Safety
/// `params` must point to `param_len` readable floats; `out_session` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_create(
    params: *const f32,
    param_len: u32,
    seed: u32,
    max_age: u32,
    out_session: *mut *mut TelperionSession,
) -> TelperionStatus {
    ffi_guard(|| {
        if params.is_null() || out_session.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "params or out_session is null".into(),
            ));
        }
        let slice = unsafe { std::slice::from_raw_parts(params, param_len as usize) };
        let mut family = family_from_params(slice)?;
        family.skeleton.seed = seed;
        if max_age > 0 {
            family.age = f64::from(max_age);
        } else {
            family.age = family.age.round().max(1.0);
        }
        let inner = GrowthSession::begin(family).map_err(map_core_error)?;
        let boxed = Box::new(TelperionSession { inner });
        unsafe {
            *out_session = Box::into_raw(boxed);
        }
        Ok(())
    })
}

/// # Safety
/// `session` must be null or a live handle returned by `telperion_session_create`, freed at most once.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_free(session: *mut TelperionSession) {
    let _ = ffi_value((), || {
        if !session.is_null() {
            unsafe {
                drop(Box::from_raw(session));
            }
        }
    });
}

/// # Safety
/// `session` must be null or a live mutable handle; `out_committed_age` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_step_year(
    session: *mut TelperionSession,
    years: u32,
    out_committed_age: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if session.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "session is null".into()));
        }
        let s = unsafe { &mut *session };
        let current = s.inner.committed();
        let target = current.saturating_add(years);
        let committed = if years == 0 {
            current
        } else {
            s.inner.grow_to(f64::from(target)).map_err(map_core_error)?
        };
        if !out_committed_age.is_null() {
            unsafe {
                *out_committed_age = committed;
            }
        }
        Ok(())
    })
}

/// # Safety
/// `session` must be null or a live mutable handle; `out_committed_age` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_grow_to(
    session: *mut TelperionSession,
    age: f64,
    out_committed_age: *mut u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if session.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "session is null".into()));
        }
        let s = unsafe { &mut *session };
        let committed = s.inner.grow_to(age).map_err(map_core_error)?;
        if !out_committed_age.is_null() {
            unsafe {
                *out_committed_age = committed;
            }
        }
        Ok(())
    })
}

/// # Safety
/// `session` must be null or a valid `TelperionSession` handle.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_age(session: *const TelperionSession) -> u32 {
    ffi_value(0, || {
        if session.is_null() {
            0
        } else {
            unsafe { (&*session).inner.committed() }
        }
    })
}

/// # Safety
/// `session` must be null or a valid mutable handle; `obstacles` must point to `count` readable items when `count > 0`.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_set_obstacles(
    session: *mut TelperionSession,
    obstacles: *const TelperionObstacle,
    count: u32,
) -> TelperionStatus {
    ffi_guard(|| {
        if session.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "session is null".into()));
        }
        if count > 0 && obstacles.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "obstacles is null with count > 0".into(),
            ));
        }
        let s = unsafe { &mut *session };
        let slice = if count == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(obstacles, count as usize) }
        };
        let mut occluders = Vec::with_capacity(slice.len());
        for obs in slice {
            if !obs.center.iter().all(|v| v.is_finite())
                || !obs.half_extents.iter().all(|v| v.is_finite() && *v > 0.0)
                || !obs.yaw_rad.is_finite()
                || obs.attenuation.is_nan()
            {
                return Err((
                    TelperionStatus::ErrInvalidArg,
                    "invalid obstacle geometry or attenuation".into(),
                ));
            }
            let solid = Solid::cuboid(
                [0.0; 3],
                0.0,
                obs.center.map(f64::from),
                obs.half_extents.map(f64::from),
                f64::from(obs.yaw_rad),
            );
            let attenuation = if obs.attenuation < 0.0 || !obs.attenuation.is_finite() {
                f64::INFINITY
            } else {
                f64::from(obs.attenuation)
            };
            occluders.push(Occluder { solid, attenuation });
        }
        s.inner.set_occluders(occluders);
        Ok(())
    })
}

/// # Safety
/// `session` must be null or a live mutable handle; `cut` must be null or readable; `out_outcome` null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_add_cut(
    session: *mut TelperionSession,
    cut: *const TelperionCutRegion,
    out_outcome: *mut TelperionCutOutcome,
) -> TelperionStatus {
    ffi_guard(|| {
        if session.is_null() || cut.is_null() {
            return Err((TelperionStatus::ErrNullPtr, "session or cut is null".into()));
        }
        let s = unsafe { &mut *session };
        let region = unsafe { *cut }.to_solid()?;
        let outcome = s.inner.cut(&region).map_err(map_core_error)?;
        if !out_outcome.is_null() {
            unsafe {
                *out_outcome = TelperionCutOutcome {
                    severed: outcome.severed,
                    removed_segments: outcome.removed_segments,
                    removed_carbon: outcome.removed_carbon,
                    removed_reserve: outcome.removed_reserve,
                };
            }
        }
        Ok(())
    })
}

/// # Safety
/// `session` must be null or valid; `out_summary` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_crown_summary(
    session: *const TelperionSession,
    out_summary: *mut TelperionCrownSummary,
) -> TelperionStatus {
    ffi_guard(|| {
        if session.is_null() || out_summary.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "session or out_summary is null".into(),
            ));
        }
        let s = unsafe { &*session };
        let cs = s.inner.crown_summary();
        unsafe {
            *out_summary = TelperionCrownSummary {
                center: cs.center,
                radius: cs.radius,
                half_height: cs.half_height,
                leaf_area: cs.leaf_area,
                extinction_k: cs.extinction_k,
            };
        }
        Ok(())
    })
}

/// # Safety
/// `session` must be null or valid; `out_mesh` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_build_mesh(
    session: *const TelperionSession,
    season_age: f64,
    min_wood_radius: f32,
    foliage_prefix: f32,
    wood_radial_cap: u32,
    out_mesh: *mut *mut TelperionMesh,
) -> TelperionStatus {
    ffi_guard(|| {
        if session.is_null() || out_mesh.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "session or out_mesh is null".into(),
            ));
        }
        let s = unsafe { &*session };
        let committed = s.inner.committed();
        if committed == 0 {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "session must grow at least 1 year before building a mesh".into(),
            ));
        }
        let at = if season_age <= 0.0 {
            f64::from(committed)
        } else {
            season_age
        };
        let detail = Detail {
            min_wood_radius: f64::from(min_wood_radius),
            foliage_prefix: if foliage_prefix <= 0.0 {
                1.0
            } else {
                f64::from(foliage_prefix)
            },
        };
        let cap = (wood_radial_cap > 0).then_some(wood_radial_cap);
        let (built, hierarchy) = s
            .inner
            .mesh_with_detail(at, detail, cap)
            .map_err(map_core_error)?;
        let applied = s.inner.family().applied();
        let leaf_pose_params = telperion_materials::inputs::leaf_pose_params(
            applied.canopy.scatter,
            applied.element.connector_length,
            applied.element.length,
        );
        let mesh = TelperionMesh::build(
            built,
            hierarchy,
            &s.inner.family().material,
            &applied.bloom,
            s.inner.family().skeleton.seed,
            s.inner.family().leaf_phase(at),
            leaf_pose_params,
            &[],
            None,
        )?;
        unsafe {
            *out_mesh = Box::into_raw(Box::new(mesh));
        }
        Ok(())
    })
}

/// Evaluates continuous botanical seasonal phenology (leaf phase, expansion/retention,
/// and flowering window) at `season_age` in O(1) without rebuilding any mesh.
///
/// # Safety
/// `session` must be null or valid; `out_state` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_season_state(
    session: *const TelperionSession,
    season_age: f64,
    out_state: *mut TelperionSeasonState,
) -> TelperionStatus {
    ffi_guard(|| {
        if session.is_null() || out_state.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "session or out_state is null".into(),
            ));
        }
        let s = unsafe { &*session };
        let committed = s.inner.committed();
        if committed == 0 {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "session must grow at least 1 year before querying season state".into(),
            ));
        }
        let at = if season_age <= 0.0 {
            f64::from(committed)
        } else {
            season_age
        };
        let pose = s.inner.season_pose(at).map_err(map_core_error)?;
        let fam = s.inner.family();
        let leaf_phase = fam.leaf_phase(at);
        let b = &fam.bloom;
        let now = b.phase(at);
        let has_bloom = b.lasts > 0.0
            && (b.flowering > 0.0
                || b.lateral_flowering > 0.0
                || b.old_wood_flowering > 0.0
                || (fam.supernatural.enabled
                    && fam
                        .supernatural
                        .flowering
                        .shares()
                        .any(|(_, share)| share.unwrap_or(0.0) > 0.0)));
        let flower_presence = if has_bloom {
            let dist = (now - b.opens).rem_euclid(1.0);
            if dist >= b.lasts {
                0.0
            } else {
                let life = b.lasts * (1.0 - 0.5 * b.stagger);
                if life <= 0.0 {
                    0.0
                } else {
                    let smooth = |v: f64| {
                        let c = v.clamp(0.0, 1.0);
                        c * c * (3.0 - 2.0 * c)
                    };
                    let peak_edge = 0.25 * life;
                    let enter = smooth(dist / peak_edge.max(1e-6));
                    let exit = smooth((b.lasts - dist) / peak_edge.max(1e-6));
                    enter.min(exit) as f32
                }
            }
        } else {
            0.0
        };
        unsafe {
            *out_state = TelperionSeasonState {
                leaf_phase,
                leaf_scale: pose.leaf_scale as f32,
                leaf_keep: pose.leaf_keep as f32,
                season_now: now as f32,
                bloom_opens: if has_bloom { b.opens as f32 } else { 0.0 },
                bloom_lasts: if has_bloom { b.lasts as f32 } else { 0.0 },
                bloom_stagger: if has_bloom { b.stagger as f32 } else { 0.0 },
                flower_presence,
            };
        }
        Ok(())
    })
}

/// Builds a full-phenology rigged mesh (full summer leaf set + peak-bloom flower set)
/// for zero-rebuild GPU seasonal sweeps, while initializing `leaf_phase` at `season_age`.
///
/// # Safety
/// `session` must be null or valid; `out_mesh` must be null or writable.
#[no_mangle]
pub unsafe extern "C" fn telperion_session_build_seasonal_mesh(
    session: *const TelperionSession,
    season_age: f64,
    min_wood_radius: f32,
    foliage_prefix: f32,
    wood_radial_cap: u32,
    out_mesh: *mut *mut TelperionMesh,
) -> TelperionStatus {
    ffi_guard(|| {
        if session.is_null() || out_mesh.is_null() {
            return Err((
                TelperionStatus::ErrNullPtr,
                "session or out_mesh is null".into(),
            ));
        }
        let s = unsafe { &*session };
        let committed = s.inner.committed();
        if committed == 0 {
            return Err((
                TelperionStatus::ErrInvalidArg,
                "session must grow at least 1 year before building a mesh".into(),
            ));
        }
        let at = if season_age <= 0.0 {
            f64::from(committed)
        } else {
            season_age
        };
        let detail = Detail {
            min_wood_radius: f64::from(min_wood_radius),
            foliage_prefix: if foliage_prefix <= 0.0 {
                1.0
            } else {
                f64::from(foliage_prefix)
            },
        };
        let cap = (wood_radial_cap > 0).then_some(wood_radial_cap);
        let (built, hierarchy, opening_draws, growth) = s
            .inner
            .mesh_with_growth(at, detail, cap)
            .map_err(map_core_error)?;
        let applied = s.inner.family().applied();
        let leaf_pose_params = telperion_materials::inputs::leaf_pose_params(
            applied.canopy.scatter,
            applied.element.connector_length,
            applied.element.length,
        );
        let mesh = TelperionMesh::build(
            built,
            hierarchy,
            &s.inner.family().material,
            &applied.bloom,
            s.inner.family().skeleton.seed,
            s.inner.family().leaf_phase(at),
            leaf_pose_params,
            &opening_draws,
            Some(growth),
        )?;
        unsafe {
            *out_mesh = Box::into_raw(Box::new(mesh));
        }
        Ok(())
    })
}
