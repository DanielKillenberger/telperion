// Real C++17 FFI Verification Harness for libtelperion_ffi.so
// Proves:
//   1. Tree creation, incremental year growth, and post-pruning epicormic regrowth
//   2. Multi-hit axe strikes: hit-1 shudder, hit-2 stiffness reduction, final-hit FractureEvent
//      (using real curve cross-section radius queried via telperion_wind_limb_sample)
//   3. Matched-control terrain contact & impact deceleration:
//      (a) ground_only vs tilted_control: underside branch bends > 5 deg more, displaces
//          outward along slope normal, and resolves signed clearance with zero clipping
//      (b) impact_only vs tilted_control: non-contacting upper branch whips > 5 deg more
//          under properly rotated ground-slam deceleration and rebounds elastically
//   4. Clean destroy with zero crashes / UB

#include "telperion.h"
#include "../../../plugins/unreal/Telperion/Source/TelperionRuntime/Private/TelperionStalkReach.h"
#include "../../../plugins/unreal/Telperion/Source/TelperionRuntime/Private/TelperionSilhouette.h"

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

#define CHECK(cond, msg)                                                        \
    do {                                                                        \
        if (!(cond)) {                                                          \
            std::fprintf(stderr, "FAIL [%s:%d]: %s (last_error=%s)\n",          \
                         __FILE__, __LINE__, (msg), telperion_last_error());    \
            std::exit(1);                                                       \
        }                                                                       \
    } while (0)

struct Vec3 {
    float x, y, z;
};

struct Quat4 {
    float x, y, z, w;
};

static Vec3 v3_sub(Vec3 a, Vec3 b) { return {a.x - b.x, a.y - b.y, a.z - b.z}; }
static Vec3 v3_add(Vec3 a, Vec3 b) { return {a.x + b.x, a.y + b.y, a.z + b.z}; }
static Vec3 v3_scale(Vec3 a, float s) { return {a.x * s, a.y * s, a.z * s}; }
static Vec3 v3_cross(Vec3 a, Vec3 b) {
    return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x};
}
static float v3_dot(Vec3 a, Vec3 b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static float v3_len(Vec3 a) { return std::sqrt(v3_dot(a, a)); }

// Exact TelperionCoords::PositionToUE / VectorToUE / AxialToUE / QuatToUE mirror (det(M) = -1).
static Vec3 pos_to_ue(const float t[3]) { return {t[2] * 100.0f, -t[0] * 100.0f, t[1] * 100.0f}; }
static Vec3 vec_to_ue(const float t[3]) { return {t[2], -t[0], t[1]}; }
static Vec3 axial_to_ue(const float t[3]) { return {-t[2], t[0], -t[1]}; }

static Quat4 quat_normalize(Quat4 q) {
    const float len = std::sqrt(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    if (len > 1e-8f) {
        return {q.x / len, q.y / len, q.z / len, q.w / len};
    }
    return {0.0f, 0.0f, 0.0f, 1.0f};
}

static Quat4 quat_from_rotvec_ue(Vec3 rv) {
    const float theta = v3_len(rv);
    if (theta < 1e-6f) {
        return quat_normalize({0.5f * rv.x, 0.5f * rv.y, 0.5f * rv.z, 1.0f});
    }
    const float half = 0.5f * theta;
    const float s = std::sin(half) / theta;
    return {rv.x * s, rv.y * s, rv.z * s, std::cos(half)};
}

static Quat4 quat_to_ue(const float tq[4]) {
    return quat_normalize({-tq[2], tq[0], -tq[1], tq[3]});
}

// Mirrors UE FQuat::RotateVector and HLSL WPO shader rotation exactly.
static Vec3 quat_rotate_ue(Quat4 q, Vec3 v) {
    const Vec3 qv = {q.x, q.y, q.z};
    const Vec3 t = v3_scale(v3_cross(qv, v), 2.0f);
    return v3_add(v3_add(v, v3_scale(t, q.w)), v3_cross(qv, t));
}

// Exact C++ mirror of the 5-row HLSL wood WPO shader in TelperionDefaultMaterials.cpp.
static Vec3 eval_gpu_wood_wpo_ue(const float* pose_tex, uint32_t tex_width, uint32_t limb_id, Vec3 local_pos) {
    const float* r0 = pose_tex + limb_id * 4u;
    const float* r1 = pose_tex + static_cast<size_t>(tex_width) * 4u + limb_id * 4u;
    const float* r2 = pose_tex + static_cast<size_t>(tex_width) * 8u + limb_id * 4u;
    const float* r3 = pose_tex + static_cast<size_t>(tex_width) * 12u + limb_id * 4u;
    const float* r4 = pose_tex + static_cast<size_t>(tex_width) * 16u + limb_id * 4u;

    const Vec3 rest_pivot = {r0[0], r0[1], r0[2]};
    const float inv_len_cm = r0[3];
    const Vec3 def_pivot = {r1[0], r1[1], r1[2]};
    const Quat4 base_q = {r2[0], r2[1], r2[2], r2[3]};
    const Vec3 dir = {r3[0], r3[1], r3[2]};
    const float flex_w = r3[3];
    const Vec3 bend = {r4[0], r4[1], r4[2]};

    const Vec3 rel = v3_sub(local_pos, rest_pivot);
    const float proj = v3_dot(rel, dir);
    float s = ((flex_w < 0.0f) ? local_pos.z : proj) * inv_len_cm;
    s = std::fmax(0.0f, std::fmin(1.0f, s));
    const Vec3 axial = v3_scale(dir, proj);
    const Vec3 off = v3_sub(rel, axial);

    const Quat4 q_chord = quat_from_rotvec_ue(v3_scale(bend, 0.5f * s));
    const Quat4 q_tan = quat_from_rotvec_ue(v3_scale(bend, s));
    const Vec3 local_def = v3_add(quat_rotate_ue(q_chord, axial), quat_rotate_ue(q_tan, off));
    return v3_add(def_pivot, quat_rotate_ue(base_q, local_def));
}

// Exact C++ mirror of the 5-row HLSL foliage WPO shader in TelperionDefaultMaterials.cpp.
static Vec3 eval_gpu_foliage_wpo_ue(const float* pose_tex,
                                    uint32_t tex_width,
                                    uint32_t limb_id,
                                    Vec3 local_pos,
                                    Vec3 leaf_pivot) {
    const float* r0 = pose_tex + limb_id * 4u;
    const float* r1 = pose_tex + static_cast<size_t>(tex_width) * 4u + limb_id * 4u;
    const float* r2 = pose_tex + static_cast<size_t>(tex_width) * 8u + limb_id * 4u;
    const float* r3 = pose_tex + static_cast<size_t>(tex_width) * 12u + limb_id * 4u;
    const float* r4 = pose_tex + static_cast<size_t>(tex_width) * 16u + limb_id * 4u;

    const Vec3 rest_pivot = {r0[0], r0[1], r0[2]};
    const float inv_len_cm = r0[3];
    const Vec3 def_pivot = {r1[0], r1[1], r1[2]};
    const Quat4 base_q = {r2[0], r2[1], r2[2], r2[3]};
    const Vec3 dir = {r3[0], r3[1], r3[2]};
    const float flex_w = r3[3];
    const Vec3 bend = {r4[0], r4[1], r4[2]};

    const Vec3 rel = v3_sub(leaf_pivot, rest_pivot);
    const float proj = v3_dot(rel, dir);
    float s = ((flex_w < 0.0f) ? leaf_pivot.z : proj) * inv_len_cm;
    s = std::fmax(0.0f, std::fmin(1.0f, s));
    const Vec3 axial = v3_scale(dir, proj);
    const Vec3 off = v3_sub(rel, axial);

    const Quat4 q_chord = quat_from_rotvec_ue(v3_scale(bend, 0.5f * s));
    const Quat4 q_tan = quat_from_rotvec_ue(v3_scale(bend, s));
    const Vec3 local_def = v3_add(quat_rotate_ue(q_chord, axial), quat_rotate_ue(q_tan, off));
    const Vec3 def_leaf_pivot = v3_add(def_pivot, quat_rotate_ue(base_q, local_def));

    const Vec3 blade_off = v3_sub(local_pos, leaf_pivot);
    const Vec3 rot_blade = quat_rotate_ue(base_q, quat_rotate_ue(q_tan, blade_off));
    return v3_add(def_leaf_pivot, rot_blade);
}

// Exact C++ mirror of the 10-row HLSL wood WPO + GPU twig brush-flex shader in TelperionDefaultMaterials.cpp.
static Vec3 eval_gpu_wood_twig_wpo_ue(
    const float* pose_tex,
    uint32_t tex_width,
    uint32_t limb_id,
    uint32_t slot_count,
    Vec3 local_pos) {
    const float* r0 = pose_tex + static_cast<size_t>(tex_width) * 0u + limb_id * 4u;
    const float* r1 = pose_tex + static_cast<size_t>(tex_width) * 4u + limb_id * 4u;
    const float* r2 = pose_tex + static_cast<size_t>(tex_width) * 8u + limb_id * 4u;
    const float* r3 = pose_tex + static_cast<size_t>(tex_width) * 12u + limb_id * 4u;
    const float* r4 = pose_tex + static_cast<size_t>(tex_width) * 16u + limb_id * 4u;
    const float* r5 = pose_tex + static_cast<size_t>(tex_width) * 20u + limb_id * 4u;
    const float* r6 = pose_tex + static_cast<size_t>(tex_width) * 24u + limb_id * 4u;

    const Vec3 rest_pivot = {r0[0], r0[1], r0[2]};
    const float inv_len_cm = r0[3];
    const Vec3 def_pivot = {r1[0], r1[1], r1[2]};
    const Quat4 base_q = {r2[0], r2[1], r2[2], r2[3]};
    const Vec3 dir = {r3[0], r3[1], r3[2]};
    const float flex_w = r3[3];
    const Vec3 bend = {r4[0], r4[1], r4[2]};
    const Vec3 whip = {r5[0], r5[1], r5[2]};
    const float core_cm = r5[3];
    const float reach_cm = r6[0];
    const float root_cm = r6[1];

    const Vec3 rel = v3_sub(local_pos, rest_pivot);
    const float proj = v3_dot(rel, dir);
    float s = ((flex_w < 0.0f) ? local_pos.z : proj) * inv_len_cm;
    s = std::fmax(0.0f, std::fmin(1.0f, s));
    const Vec3 axial = v3_scale(dir, proj);
    const Vec3 off = v3_sub(rel, axial);

    const Quat4 q_chord = quat_from_rotvec_ue(v3_scale(bend, 0.5f * s));
    const Quat4 q_tan = quat_from_rotvec_ue(v3_scale(bend, s));
    const Vec3 local_def = v3_add(quat_rotate_ue(q_chord, axial), quat_rotate_ue(q_tan, off));
    Vec3 def_pt = v3_add(def_pivot, quat_rotate_ue(base_q, local_def));
    const Quat4 posed_rot = {
        base_q.w * q_tan.x + base_q.x * q_tan.w + base_q.y * q_tan.z - base_q.z * q_tan.y,
        base_q.w * q_tan.y - base_q.x * q_tan.z + base_q.y * q_tan.w + base_q.z * q_tan.x,
        base_q.w * q_tan.z + base_q.x * q_tan.y - base_q.y * q_tan.x + base_q.z * q_tan.w,
        base_q.w * q_tan.w - base_q.x * q_tan.x - base_q.y * q_tan.y - base_q.z * q_tan.z,
    };

    const uint32_t active_slots = slot_count > 8u ? 8u : slot_count;
    if (active_slots > 0u || v3_dot(whip, whip) > 0.0f) {
        const float limb_len = 1.0f / std::fmax(inv_len_cm, 1e-6f);
        const float stands = std::fmax(0.0f, std::fmin(limb_len, proj));
        const Vec3 lever_rest = v3_sub(rel, v3_scale(dir, stands));
        const float far = v3_len(lever_rest);
        const float lever_len = far - core_cm;
        const float free_w = root_cm > 0.0f
            ? std::fmax(0.0f, std::fmin(1.0f, (stands - root_cm) / std::fmax(core_cm, 1e-4f)))
            : 1.0f;
        if (lever_len > 0.0f && free_w > 0.0f) {
            const Vec3 dir_l = v3_scale(lever_rest, 1.0f / far);
            const Vec3 along = quat_rotate_ue(posed_rot, dir_l);
            const Vec3 lever = v3_scale(along, lever_len);
            const Vec3 foot = v3_sub(def_pt, lever);
            const float reach = std::fmax(reach_cm, lever_len);
            Vec3 turn = quat_rotate_ue(posed_rot, whip);
            const Vec3 seg_u = v3_scale(along, reach);
            const float seg_a = v3_dot(seg_u, seg_u);
            const float inv_seg_a = seg_a > 0.0f ? (1.0f / seg_a) : 0.0f;
            for (uint32_t k = 0u; k < active_slots; ++k) {
                const float* sl7 = pose_tex + static_cast<size_t>(tex_width) * 28u + k * 4u;
                const float* sl8 = pose_tex + static_cast<size_t>(tex_width) * 32u + k * 4u;
                const float* sl9 = pose_tex + static_cast<size_t>(tex_width) * 36u + k * 4u;
                if (sl7[3] <= 0.0f) continue;
                const Vec3 sl_start = {sl7[0], sl7[1], sl7[2]};
                const Vec3 sl_span = {sl8[0], sl8[1], sl8[2]};
                const Vec3 sl_flex = {sl9[0], sl9[1], sl9[2]};
                const Vec3 r_seg = v3_sub(foot, sl_start);
                const float b_seg = v3_dot(seg_u, sl_span);
                const float c_seg = v3_dot(seg_u, r_seg);
                const float f_seg = v3_dot(sl_span, r_seg);
                const float denom = seg_a - b_seg * b_seg * sl8[3];
                float ss = denom > 1e-9f
                    ? std::fmax(0.0f, std::fmin(1.0f, (b_seg * f_seg * sl8[3] - c_seg) / denom))
                    : 0.0f;
                float tt = (b_seg * ss + f_seg) * sl8[3];
                if (tt < 0.0f) { tt = 0.0f; ss = std::fmax(0.0f, std::fmin(1.0f, -c_seg * inv_seg_a)); }
                else if (tt > 1.0f) { tt = 1.0f; ss = std::fmax(0.0f, std::fmin(1.0f, (b_seg - c_seg) * inv_seg_a)); }
                const Vec3 gap_v = v3_sub(v3_add(r_seg, v3_scale(seg_u, ss)), v3_scale(sl_span, tt));
                const float w_slot = 1.0f - (v3_dot(gap_v, gap_v) / sl7[3]) / sl7[3];
                if (w_slot > 0.0f) {
                    turn = v3_add(turn, v3_scale(v3_cross(along, sl_flex), w_slot * w_slot));
                }
            }
            turn = v3_sub(turn, v3_scale(along, v3_dot(turn, along)));
            const float t_ang = v3_len(turn);
            if (t_ang > 1e-6f) {
                const float scale_t = free_w * std::fmin(1.0f, 0.6f / t_ang);
                turn = v3_scale(turn, scale_t);
                const float bend_len = 0.5f * reach;
                const float arc_len = std::fmin(lever_len, bend_len);
                const Vec3 here = v3_scale(turn, arc_len / std::fmax(bend_len, 1e-4f));
                const float half_a = 0.5f * v3_len(here);
                const float chord_f = half_a > 1e-3f ? (std::sin(half_a) / half_a) : 1.0f;
                const Quat4 q_half = quat_from_rotvec_ue(v3_scale(here, 0.5f));
                const Quat4 q_full = quat_from_rotvec_ue(here);
                const Vec3 elbow_dir = quat_rotate_ue(q_half, along);
                const Vec3 beyond_dir = quat_rotate_ue(q_full, along);
                const Vec3 end_pt = v3_add(v3_scale(elbow_dir, arc_len * chord_f),
                                           v3_scale(beyond_dir, lever_len - arc_len));
                def_pt = v3_add(def_pt, v3_sub(end_pt, lever));
            }
        }
    }
    return def_pt;
}

static uint32_t next_pow2(uint32_t v) {
    uint32_t p = 1u;
    while (p < v) {
        p <<= 1u;
    }
    return p;
}

static float bend_deg(const TelperionLimbPose& p) {
    float rad = std::sqrt(p.bend[0] * p.bend[0] + p.bend[1] * p.bend[1] + p.bend[2] * p.bend[2]);
    return rad * (180.0f / 3.14159265358979323846f);
}

static float dot3(const float a[3], const float b[3]) {
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

// Verifies UE5 outward front-face winding dot((B_ue - A_ue) x (C_ue - A_ue), N_ue) < 0
// under TelperionCoords::PositionToUE + VectorToUE (det(M) = -1, preserving (i0, i1, i2)).
static void verify_ue5_winding(const char* label,
                               uint32_t vcount,
                               uint32_t icount,
                               const float* pos,
                               const float* norm,
                               const uint32_t* idx,
                               bool require_all_tris) {
    CHECK(vcount > 0u && icount >= 3u && (icount % 3u) == 0u, label);
    uint32_t total = 0u;
    uint32_t outward_ue = 0u;
    uint32_t telp_outward = 0u;
    uint32_t telp_to_ue_outward = 0u;
    double total_area = 0.0;
    double outward_area = 0.0;

    for (uint32_t t = 0u; t + 2u < icount; t += 3u) {
        const uint32_t i0 = idx[t + 0u];
        const uint32_t i1 = idx[t + 1u];
        const uint32_t i2 = idx[t + 2u];
        CHECK(i0 < vcount && i1 < vcount && i2 < vcount, "index in range");

        const Vec3 ta = {pos[i0 * 3u], pos[i0 * 3u + 1u], pos[i0 * 3u + 2u]};
        const Vec3 tb = {pos[i1 * 3u], pos[i1 * 3u + 1u], pos[i1 * 3u + 2u]};
        const Vec3 tc = {pos[i2 * 3u], pos[i2 * 3u + 1u], pos[i2 * 3u + 2u]};
        const Vec3 tn = {
            norm[i0 * 3u] + norm[i1 * 3u] + norm[i2 * 3u],
            norm[i0 * 3u + 1u] + norm[i1 * 3u + 1u] + norm[i2 * 3u + 1u],
            norm[i0 * 3u + 2u] + norm[i1 * 3u + 2u] + norm[i2 * 3u + 2u],
        };
        const Vec3 tcross = v3_cross(v3_sub(tb, ta), v3_sub(tc, ta));
        const float dot_t = v3_dot(tcross, tn);

        const Vec3 ua = pos_to_ue(&pos[i0 * 3u]);
        const Vec3 ub = pos_to_ue(&pos[i1 * 3u]);
        const Vec3 uc = pos_to_ue(&pos[i2 * 3u]);
        const Vec3 un = v3_add(v3_add(vec_to_ue(&norm[i0 * 3u]), vec_to_ue(&norm[i1 * 3u])),
                               vec_to_ue(&norm[i2 * 3u]));
        const Vec3 ucross = v3_cross(v3_sub(ub, ua), v3_sub(uc, ua));
        const float dot_ue = v3_dot(ucross, un);

        // Reflection det(M) = -1 + 100 cm/m scale => dot_ue == -10000 * dot_t exactly.
        const float expected_ue = -10000.0f * dot_t;
        const float tol = 1e-4f + 1e-3f * std::fabs(expected_ue);
        CHECK(std::fabs(dot_ue - expected_ue) <= tol, "det(M)=-1 reflection identity on winding");

        const double area = 0.5 * static_cast<double>(v3_len(tcross));
        if (area < 1e-12) {
            continue;
        }
        ++total;
        total_area += area;
        if (dot_t > 0.0f) {
            ++telp_outward;
            if (dot_ue < 0.0f) {
                ++telp_to_ue_outward;
            }
        }
        if (dot_ue < 0.0f) {
            ++outward_ue;
            outward_area += area;
        }
    }

    CHECK(total > 0u, "non-degenerate triangles present");
    CHECK(telp_outward > 0u && telp_to_ue_outward == telp_outward,
          "100% of Telperion outward triangles convert to UE5 outward (dot_ue < 0) without swapping indices");
    if (require_all_tris) {
        CHECK(outward_ue == total, "100% outward UE5 winding on element mesh");
    } else {
        CHECK(static_cast<double>(outward_ue) / static_cast<double>(total) > 0.995,
              "99.5%+ wood triangles outward in UE5");
        CHECK(outward_area / total_area > 0.999, "99.9%+ wood surface area outward in UE5");
    }
}

static void verify_ue5_wood_bitangent(const TelperionWoodView& wood) {
    CHECK(wood.vertex_count > 0u && wood.tangents != nullptr, "wood tangents present");
    for (uint32_t i = 0u; i < wood.vertex_count; ++i) {
        const Vec3 n_t = {wood.normals[i * 3u], wood.normals[i * 3u + 1u], wood.normals[i * 3u + 2u]};
        const Vec3 t_t = {wood.tangents[i * 4u], wood.tangents[i * 4u + 1u], wood.tangents[i * 4u + 2u]};
        const float h_t = wood.tangents[i * 4u + 3u];
        // In Telperion space: B_t = h_t * cross(N_t, T_t).
        const Vec3 b_t = v3_scale(v3_cross(n_t, t_t), h_t);
        const Vec3 b_ue_expected = vec_to_ue(&b_t.x);

        // In UE5 LocalVertexFactory.ush: TangentY = cross(TangentZ, TangentX) * (bFlipBitangent ? -1 : +1).
        const Vec3 n_ue = vec_to_ue(&n_t.x);
        const Vec3 t_ue = vec_to_ue(&t_t.x);
        const bool b_flip_bitangent = h_t > 0.0f;
        const Vec3 b_ue_actual = v3_scale(v3_cross(n_ue, t_ue), b_flip_bitangent ? -1.0f : 1.0f);

        const float blen = v3_len(b_ue_expected);
        if (blen > 0.5f) {
            CHECK(v3_dot(b_ue_expected, b_ue_actual) > 0.99f * blen * blen,
                  "UE5 wood bitangent handedness matches reflected Telperion bitangent");
        }
    }
}

// The Unreal plugin sizes a flower's bounds by the farthest reach of a stalk, and the card picks
// the flower's detail by those bounds: a bud's scale must not blow them up for every flower.
static void verify_stalk_reach(TelperionSession* session, double at) {
    TelperionMesh* mesh = nullptr;
    CHECK(telperion_session_build_seasonal_mesh(session, at, 0.0f, 1.0f, 0u, &mesh) == TELPERION_OK,
          "build the cherry with its buds");
    TelperionFoliageView foliage{};
    TelperionOrganSeatView seats{};
    TelperionStalkParams stalks{};
    const float* draws = nullptr;
    uint32_t draw_count = 0u;
    CHECK(telperion_mesh_foliage(mesh, &foliage) == TELPERION_OK &&
              telperion_mesh_organ_seats(mesh, &seats) == TELPERION_OK &&
              telperion_mesh_stalk_params(mesh, &stalks) == TELPERION_OK &&
              telperion_mesh_organ_opening_draws(mesh, &draws, &draw_count) == TELPERION_OK &&
              draw_count == seats.organ_count,
          "the cherry's flowers, seats and draws");
    float smallest = 1.0f, reach = 0.0f;
    for (uint32_t o = 0u; o < seats.organ_count; ++o) {
        if (draws[o] >= -1.5f && draws[o] < -0.5f) continue;  // a rachis
        const float* m = foliage.instances[foliage.leaf_count + o].transform;
        float scale = 1e9f;
        for (int k = 0; k < 12; k += 4)
            scale = std::min(scale, std::sqrt(m[k] * m[k] + m[k + 1] * m[k + 1] + m[k + 2] * m[k + 2]));
        smallest = std::min(smallest, scale);
        reach = std::max(reach, TelperionStalkReach(stalks.pedicel_m, seats.seats[4 * o + 3], scale));
    }
    std::printf("      Stalks: longest %.1f mm, smallest bud 1/%.0f, farthest reach %.1f mm\n",
                stalks.pedicel_m * 1000.0f, 1.0f / smallest, reach * 1000.0f);
    CHECK(smallest < 0.02f, "the cherry bears buds a fiftieth of a flower's size");
    CHECK(reach >= 0.8f * stalks.pedicel_m, "the bounds cover an open flower's stalk");
    CHECK(reach < 4.0f * stalks.pedicel_m, "a bud does not stretch every flower's bounds");
    telperion_mesh_free(mesh);
}

// The plugin grows each coarser flower until it covers what the finest does, by these areas.
static void verify_flower_area(const TelperionMesh* mesh, const TelperionElementView& flower) {
    const float square[] = {-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0}, uv[] = {0, 0, 1, 0, 1, 1, 0, 1};
    const uint32_t twice[] = {0, 1, 2, 0, 2, 3, 0, 1, 2, 0, 2, 3};
    // A flat sheet covers half its area on average, however often it is laid.
    CHECK(std::fabs(TelperionMeanSilhouette(square, uv, twice, 12u) - 2.0f) < 0.05f, "a sheet's mean silhouette");
    TelperionElementLodView lods{};
    CHECK(telperion_mesh_organ_element_lods(mesh, &lods) == TELPERION_OK, "the flower's levels");
    std::vector<float> grown(flower.positions, flower.positions + 3 * flower.vertex_count);
    float finest = 0.0f, least = 1.0f;
    for (uint32_t l = 0u; l < lods.level_count && lods.levels[l].deviation_m < 1.0f; ++l) {
        const uint32_t* indices = lods.indices + lods.levels[l].index_offset;
        const uint32_t count = lods.levels[l].index_count;
        const float covered = TelperionMeanSilhouette(flower.positions, flower.uvs, indices, count);
        finest = l == 0u ? covered : finest;
        least = std::min(least, covered / finest);
        const float scale = std::sqrt(finest / covered);
        for (size_t i = 0; i < grown.size(); ++i) grown[i] = flower.positions[i] * scale;
        const float kept = TelperionMeanSilhouette(grown.data(), flower.uvs, indices, count) / finest;
        CHECK(std::fabs(kept - 1.0f) < 0.02f, "a grown level covers what the finest does");
    }
    std::printf("      Flower: %.0f mm2 seen on average, %.0f %% of it at the coarsest level before it is grown\n",
                finest * 1e6f, least * 100.0f);
    CHECK(least < 0.9f, "the coarsest flower loses area, or this test proves nothing");
}

int main() {
    std::printf("=== Telperion C++ FFI Smoke Harness (ABI v%u) ===\n", telperion_abi_version());
    CHECK(telperion_abi_version() == TELPERION_ABI_VERSION, "ABI version match");

    const uint32_t param_count = telperion_param_count();
    CHECK(param_count >= 400u, "catalogue parameter buffer populated");
    CHECK(telperion_preset_count() >= 8u, "preset catalogue populated");

    // 1. Tree creation & incremental year growth + continuous preset blending check.
    std::vector<float> oak_params(param_count);
    std::vector<float> spruce_params(param_count);
    std::vector<float> blend_params(param_count);
    CHECK(telperion_preset_params_by_id("oregon-white-oak", oak_params.data(), param_count) == TELPERION_OK,
          "load oak params");
    CHECK(telperion_preset_params_by_id("norway-spruce", spruce_params.data(), param_count) == TELPERION_OK,
          "load spruce params");
    CHECK(telperion_params_blend(oak_params.data(), spruce_params.data(), param_count, 0.35f, blend_params.data()) ==
              TELPERION_OK,
          "blend oak-spruce params");

    TelperionSession* session = nullptr;
    CHECK(telperion_session_create(oak_params.data(), param_count, 42u, 22u, &session) == TELPERION_OK,
          "create session");
    uint32_t age = 0;
    CHECK(telperion_session_step_year(session, 10u, &age) == TELPERION_OK && age == 10u, "step to age 10");
    CHECK(telperion_session_step_year(session, 4u, &age) == TELPERION_OK && age == 14u, "step to age 14");

    TelperionCrownSummary crown14{};
    CHECK(telperion_session_crown_summary(session, &crown14) == TELPERION_OK, "crown summary at 14");
    CHECK(crown14.leaf_area > 0.0 && crown14.radius > 0.0, "non-empty grown crown");

    TelperionMesh* mesh = nullptr;
    CHECK(telperion_session_build_mesh(session, 14.0, 0.0f, 1.0f, 0u, &mesh) == TELPERION_OK, "build mesh at 14");

    TelperionWoodView wood{};
    TelperionElementView leaf_elem{};
    TelperionFoliageView foliage{};
    TelperionColliderView colliders{};
    CHECK(telperion_mesh_wood(mesh, &wood) == TELPERION_OK, "wood view");
    CHECK(telperion_mesh_leaf_element(mesh, &leaf_elem) == TELPERION_OK, "leaf element view");
    CHECK(telperion_mesh_foliage(mesh, &foliage) == TELPERION_OK, "foliage view");
    CHECK(telperion_mesh_colliders(mesh, &colliders) == TELPERION_OK, "colliders view");
    CHECK(wood.vertex_count > 100u && wood.index_count > 100u, "valid wood buffers");
    CHECK(leaf_elem.vertex_count > 0u && foliage.leaf_count > 0u, "valid 3D foliage");
    CHECK(colliders.count > 0u, "valid TreeColliders capsules");
    std::printf("[1/7] Growth & Mesh OK: age=%u, wood_verts=%u, leaves=%u, capsules=%u\n",
                age, wood.vertex_count, foliage.leaf_count, colliders.count);

    TelperionMesh* seasonal = nullptr;
    CHECK(telperion_session_build_seasonal_mesh(session, 14.0, 0.f, 1.f, 0u, &seasonal) == TELPERION_OK,
          "build full summer cohorts");
    TelperionWoodGrowthView shoots{};
    TelperionFoliageGrowthView leaves{};
    TelperionWoodView sw{};
    TelperionFoliageView sf{};
    CHECK(telperion_mesh_wood(seasonal, &sw) == TELPERION_OK &&
          telperion_mesh_wood_growth(seasonal, &shoots) == TELPERION_OK &&
          shoots.vertex_count == sw.vertex_count && shoots.vertex_count, "one delta per wood vertex");
    CHECK(telperion_mesh_foliage(seasonal, &sf) == TELPERION_OK &&
          telperion_mesh_foliage_growth(seasonal, &leaves) == TELPERION_OK &&
          leaves.leaf_count == sf.leaf_count && leaves.leaf_count, "one botanical key per summer leaf");
    for (uint32_t i = 0; i < shoots.vertex_count * 3; ++i)
        CHECK(std::isfinite(shoots.collapse_deltas[i]), "finite shoot delta");
    for (uint32_t i = 0; i < leaves.leaf_count; ++i) {
        CHECK(leaves.keys && leaves.is_new_flush[i] <= 1 && leaves.emergence_order[i] >= 0.f &&
              leaves.emergence_order[i] <= 1.f, "valid flush metadata");
        for (uint32_t j = 0; j < 3; ++j)
            CHECK(std::isfinite(leaves.bud_origins[3*i+j]), "finite bud origin");
    }
    telperion_mesh_free(seasonal);

    // 1b. A custom family no preset ships, from its JSON export to a grown, flowering tree.
    {
        const char* custom_json = R"({
            "schema_revision": 1, "core_version": "0.1.0", "seed": 4000000007, "age": 12,
            "family": {
                "age": 12,
                "skeleton": { "seed": 4000000007 },
                "traits": { "form": { "apicalControl": 0.31, "lateralAngleTarget": 0.87 } },
                "bloom": { "flowering": 0.8, "florets": 3, "petalLength": 0.021 },
                "material": { "leafFrontRed": 0.13 }
            },
            "metrics": { "height": 5.1 }, "provenance": { "rows": {} }
        })";
        std::vector<float> custom_params(param_count);
        std::vector<float> ordinary_params(param_count);
        uint32_t json_seed = 0u;
        uint32_t json_age = 0u;
        CHECK(telperion_params_from_json(custom_json, custom_params.data(), param_count, &json_seed, &json_age) ==
                  TELPERION_OK,
              "parse custom family JSON");
        CHECK(json_seed == 4000000007u && json_age == 12u, "exact JSON seed and age");
        CHECK(telperion_preset_params_by_id("ordinary", ordinary_params.data(), param_count) == TELPERION_OK,
              "load ordinary params");
        uint32_t moved_rows = 0u;
        for (uint32_t i = 0u; i < param_count; ++i) {
            const bool both_unset = std::isnan(custom_params[i]) && std::isnan(ordinary_params[i]);
            if (!both_unset && custom_params[i] != ordinary_params[i]) {
                ++moved_rows;
            }
        }
        CHECK(moved_rows == 8u, "exactly the JSON's rows differ from the ordinary family");

        TelperionSession* custom_session = nullptr;
        TelperionMesh* custom_mesh = nullptr;
        TelperionWoodView custom_wood{};
        TelperionFoliageView custom_foliage{};
        CHECK(telperion_session_create(custom_params.data(), param_count, json_seed, json_age, &custom_session) ==
                  TELPERION_OK,
              "create custom-parameter session");
        CHECK(telperion_session_step_year(custom_session, json_age, nullptr) == TELPERION_OK, "grow custom tree");
        CHECK(telperion_session_build_mesh(custom_session, 12.0, 0.0f, 1.0f, 0u, &custom_mesh) == TELPERION_OK,
              "build custom mesh");
        CHECK(telperion_mesh_wood(custom_mesh, &custom_wood) == TELPERION_OK, "custom wood view");
        CHECK(telperion_mesh_foliage(custom_mesh, &custom_foliage) == TELPERION_OK, "custom foliage view");
        CHECK(custom_wood.vertex_count > 100u && custom_foliage.leaf_count > 0u && custom_foliage.organ_count > 0u,
              "custom tree has wood, leaves and flowers");

        const std::vector<float> loaded = custom_params;
        CHECK(telperion_params_validate(loaded.data(), param_count) == TELPERION_OK, "loaded parameters are valid");
        CHECK(telperion_params_from_json(R"({"canopy": {"scater": 12}})", custom_params.data(), param_count,
                                         nullptr, nullptr) == TELPERION_ERR_INVALID_ARG,
              "refuse an unknown parameter");
        CHECK(std::strstr(telperion_last_error(), "/canopy/scater") != nullptr, "refusal names the parameter");
        CHECK(std::memcmp(custom_params.data(), loaded.data(), param_count * sizeof(float)) == 0,
              "refusal leaves the parameters alone");
        TelperionStalkParams stalk{};
        TelperionOrganSeatView seats{};
        const float* falls = nullptr;
        uint32_t fall_count = 0u;
        CHECK(telperion_mesh_stalk_params(custom_mesh, &stalk) == TELPERION_OK && stalk.radius_m > 0.0f &&
                  stalk.pedicel_m > 0.0f,
              "the flowers have stalks");
        CHECK(telperion_mesh_organ_seats(custom_mesh, &seats) == TELPERION_OK &&
                  seats.organ_count == custom_foliage.organ_count,
              "one seat per flower organ");
        for (uint32_t i = 0; i < seats.organ_count; ++i)
            CHECK(std::isfinite(seats.seats[4 * i]) && seats.seats[4 * i + 3] >= 0.f && seats.seats[4 * i + 3] <= 1.f,
                  "finite seat, emerged share in [0, 1]");
        CHECK(telperion_mesh_leaf_fall_clocks(custom_mesh, &falls, &fall_count) == TELPERION_OK &&
                  fall_count == custom_foliage.leaf_count,
              "one fall clock per leaf");
        for (uint32_t i = 0; i < fall_count; ++i) CHECK(falls[i] > 0.f, "no leaf falls before the autumn");
        std::printf("[1b] Family JSON OK: seed=%u, age=%u, wood_verts=%u, leaves=%u, flowers=%u\n",
                    json_seed, json_age, custom_wood.vertex_count, custom_foliage.leaf_count,
                    custom_foliage.organ_count);
        telperion_mesh_free(custom_mesh);
        telperion_session_free(custom_session);
    }

    // 2. Multi-hit axe strikes using REAL curve cross-section radius via telperion_wind_limb_sample.
    TelperionWindSolver* solver = nullptr;
    TelperionWindSolver* intact_twin = nullptr;
    CHECK(telperion_wind_create(mesh, &solver) == TELPERION_OK, "create wind solver");
    CHECK(telperion_wind_create(mesh, &intact_twin) == TELPERION_OK, "create intact twin solver");

    const uint32_t limb_count = telperion_wind_limb_count(solver);
    CHECK(limb_count > 4u, "tree has multiple simulated limbs");

    // Identify a primary outward bough (order == 1, length > 0.8 m) with at least one child.
    uint32_t target_bough = TELPERION_LIMB_NONE;
    uint32_t child_limb = TELPERION_LIMB_NONE;
    for (uint32_t i = 1; i < limb_count && target_bough == TELPERION_LIMB_NONE; ++i) {
        TelperionLimbInfo info{};
        CHECK(telperion_wind_limb_info(solver, i, &info) == TELPERION_OK, "limb info");
        if (info.order != 1u || info.length < 0.8f) continue;
        for (uint32_t c = 1; c < limb_count; ++c) {
            TelperionLimbInfo cinfo{};
            CHECK(telperion_wind_limb_info(solver, c, &cinfo) == TELPERION_OK, "child info");
            if (cinfo.parent == i) {
                target_bough = i;
                child_limb = c;
                break;
            }
        }
    }
    CHECK(target_bough != TELPERION_LIMB_NONE && child_limb != TELPERION_LIMB_NONE,
          "found primary bough with child");

    float real_radius = 0.0f;
    CHECK(telperion_wind_limb_sample(solver, target_bough, 0.25f, nullptr, nullptr, &real_radius) == TELPERION_OK,
          "sample real curve radius");
    CHECK(real_radius > 0.005f, "positive real radius");
    const float bite = 2.0f * real_radius * 0.40f; // 3 strikes to sever (>= 1.0)
    const float strike_dir[3] = {0.0f, -1.0f, 0.0f};

    // Hit 1: shudders branch & child in calm, does not fracture yet.
    TelperionStrikeResult hit1{};
    CHECK(telperion_wind_apply_strike(solver, target_bough, 0.25f, strike_dir, 40.0f, bite, &hit1) == TELPERION_OK,
          "strike hit 1");
    CHECK(hit1.fractured == 0u && hit1.cut_depth > 0.35f && hit1.stiffness_factor < 0.5f,
          "hit 1 accumulates damage without fracturing");

    float max_shudder_deg = 0.0f;
    for (int step = 1; step <= 20; ++step) {
        CHECK(telperion_wind_step(solver, step / 60.0f, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "step after hit 1");
        const TelperionLimbPose* poses = nullptr;
        uint32_t pcount = 0;
        CHECK(telperion_wind_limb_poses(solver, &poses, &pcount) == TELPERION_OK, "read poses");
        max_shudder_deg = std::fmax(max_shudder_deg, bend_deg(poses[target_bough]));
        max_shudder_deg = std::fmax(max_shudder_deg, bend_deg(poses[child_limb]));
    }
    CHECK(max_shudder_deg > 0.5f, "hit 1 produces non-zero branch shudder in calm");

    // Hit 2: progressive stiffness reduction -> greater bend than intact twin.
    TelperionStrikeResult hit2{};
    CHECK(telperion_wind_apply_strike(solver, target_bough, 0.25f, strike_dir, 25.0f, bite, &hit2) == TELPERION_OK,
          "strike hit 2");
    CHECK(hit2.fractured == 0u && hit2.stiffness_factor < hit1.stiffness_factor,
          "hit 2 lowers stiffness_factor further");

    for (int step = 21; step <= 140; ++step) {
        const float t = step / 60.0f;
        CHECK(telperion_wind_step(solver, t, 0.4f, 0.0f, 0.0f) == TELPERION_OK, "step notched");
        CHECK(telperion_wind_step(intact_twin, t, 0.4f, 0.0f, 0.0f) == TELPERION_OK, "step intact");
    }
    const TelperionLimbPose* notched_poses = nullptr;
    const TelperionLimbPose* intact_poses = nullptr;
    uint32_t np = 0, ip = 0;
    CHECK(telperion_wind_limb_poses(solver, &notched_poses, &np) == TELPERION_OK, "notched poses");
    CHECK(telperion_wind_limb_poses(intact_twin, &intact_poses, &ip) == TELPERION_OK, "intact poses");
    const float notched_deg = bend_deg(notched_poses[target_bough]);
    const float intact_deg = bend_deg(intact_poses[target_bough]);
    CHECK(notched_deg > intact_deg * 1.25f, "hit 2 notched bough bends more than intact twin");

    // Hit 3: final strike emits FractureEvent.
    TelperionStrikeResult hit3{};
    CHECK(telperion_wind_apply_strike(solver, target_bough, 0.25f, strike_dir, 40.0f, bite, &hit3) == TELPERION_OK,
          "strike hit 3");
    CHECK(hit3.fractured == 1u && hit3.cut_depth >= 1.0f, "hit 3 fractures limb");

    uint32_t ev_count = 0, sev_count = 0;
    CHECK(telperion_wind_take_fractures(solver, nullptr, 0, &ev_count, nullptr, 0, &sev_count) == TELPERION_OK,
          "query fracture counts");
    CHECK(ev_count == 1u && sev_count >= 2u, "1 fracture event with severed subtree");
    std::vector<TelperionFractureEvent> events(ev_count);
    std::vector<uint32_t> severed_limbs(sev_count);
    CHECK(telperion_wind_take_fractures(solver, events.data(), ev_count, &ev_count, severed_limbs.data(), sev_count,
                                        &sev_count) == TELPERION_OK,
          "drain fracture event");
    CHECK(events[0].kind == TELPERION_FRACTURE_BRANCH_SEVER && events[0].limb_id == target_bough,
          "exact BranchSever FractureEvent");

    // Apply exact emitted cut region back to GrowthSession and verify regrowth.
    TelperionCutOutcome cut_out{};
    CHECK(telperion_session_add_cut(session, &events[0].cut_region, &cut_out) == TELPERION_OK,
          "apply emitted cut region to GrowthSession");
    CHECK(cut_out.severed >= 1u, "session cut severed real wood");
    TelperionCrownSummary post_cut{};
    CHECK(telperion_session_crown_summary(session, &post_cut) == TELPERION_OK, "post-cut summary");
    CHECK(telperion_session_step_year(session, 3u, &age) == TELPERION_OK && age == 17u, "regrow 3 years");
    TelperionCrownSummary regrown{};
    CHECK(telperion_session_crown_summary(session, &regrown) == TELPERION_OK, "regrown summary");
    CHECK(regrown.leaf_area > post_cut.leaf_area, "epicormic/crown regrowth after pruning");
    std::printf("[2/7] Chopping & Regrowth OK: hit1_shudder=%.2f deg, hit2_bend=%.2f vs intact=%.2f deg, "
                "severed_limbs=%u, leaf_area %.2f -> %.2f m^2\n",
                max_shudder_deg, notched_deg, intact_deg, sev_count, post_cut.leaf_area, regrown.leaf_area);

    // 3. Matched-control proof of (a) sloped-terrain contact bending & zero sustained clipping
    //    and (b) impact deceleration whipping upper branches & rebounding elastically.
    //    Uses a dedicated mature felled oak (age 28) whose primary and upper-crown secondary
    //    scaffolds have full mature lever arms.
    TelperionSession* felled_session = nullptr;
    CHECK(telperion_session_create(oak_params.data(), param_count, 42u, 28u, &felled_session) == TELPERION_OK,
          "create felled oak session");
    uint32_t felled_age = 0u;
    CHECK(telperion_session_step_year(felled_session, 28u, &felled_age) == TELPERION_OK && felled_age == 28u,
          "grow felled oak");
    TelperionMesh* felled_mesh = nullptr;
    CHECK(telperion_session_build_mesh(felled_session, 28.0, 0.0f, 1.0f, 0u, &felled_mesh) == TELPERION_OK,
          "build felled oak mesh");
    TelperionWindSolver* control_tilted = nullptr;
    TelperionWindSolver* ground_only = nullptr;
    TelperionWindSolver* impact_only = nullptr;
    CHECK(telperion_wind_create(felled_mesh, &control_tilted) == TELPERION_OK, "create tilted control");
    CHECK(telperion_wind_create(felled_mesh, &ground_only) == TELPERION_OK, "create ground-only solver");
    CHECK(telperion_wind_create(felled_mesh, &impact_only) == TELPERION_OK, "create impact-only solver");
    telperion_mesh_free(felled_mesh);
    telperion_session_free(felled_session);
    const uint32_t felled_limb_count = telperion_wind_limb_count(ground_only);
    CHECK(felled_limb_count > 3u, "felled oak limb count");

    // Tree felled 90 deg onto its side: world_to_local = -90 deg about Z maps world +Y (up) to local +X.
    const float half_angle = -0.78539816339f; // -pi/4 -> world +Y maps to local +X
    TelperionBodyMotion static_tilted{};
    static_tilted.world_to_local_quat[0] = 0.0f;
    static_tilted.world_to_local_quat[1] = 0.0f;
    static_tilted.world_to_local_quat[2] = std::sin(half_angle);
    static_tilted.world_to_local_quat[3] = std::cos(half_angle);

    CHECK(telperion_wind_set_body_motion(control_tilted, &static_tilted) == TELPERION_OK, "control tilt");
    CHECK(telperion_wind_set_body_motion(ground_only, &static_tilted) == TELPERION_OK, "ground_only tilt");

    // Select the lowest underside primary bough (most-negative local X tip -> pointing into
    // the ground in the felled frame) and the upper-crown secondary branch the ground slam should
    // bend furthest past what its own weight already does, which is what the whip check measures.
    uint32_t underside_bough = TELPERION_LIMB_NONE;
    TelperionLimbInfo underside_info{};
    float lowest_tip_x = 1e9f;
    for (uint32_t i = 1; i < felled_limb_count; ++i) {
        TelperionLimbInfo info{};
        CHECK(telperion_wind_limb_info(ground_only, i, &info) == TELPERION_OK, "limb info for underside");
        if (info.order != 1u || info.length < 0.8f) continue;
        const float tx = info.pivot[0] + info.dir[0] * info.length;
        if (tx < lowest_tip_x) {
            lowest_tip_x = tx;
            underside_bough = i;
            underside_info = info;
        }
    }
    TelperionBodyMotion impact_motion = static_tilted;
    impact_motion.linear_accel_local[0] = 50.0f; // upward world +Y impact stop -> inertial whip downward (-X local)
    impact_motion.angular_vel_local[2] = 1.5f;
    impact_motion.angular_accel_local[2] = -24.0f;
    uint32_t whip_bough = TELPERION_LIMB_NONE;
    TelperionLimbInfo whip_info{};
    float best_whip = -1e9f;
    for (uint32_t i = 1; i < felled_limb_count; ++i) {
        if (i == underside_bough) continue;
        TelperionLimbInfo info{};
        CHECK(telperion_wind_limb_info(ground_only, i, &info) == TELPERION_OK, "limb info for upper whip");
        if (info.order != 2u || info.length < 0.8f) continue;
        // The solver applies acceleration at the midpoint and scales
        // secondary-limb compliance by L/r. The slam's load includes
        // angular and centripetal acceleration; the standing load is
        // gravity's shift from upright (world down is local -X).
        const float x = info.pivot[0] + info.dir[0] * info.length * 0.5f;
        const float y = info.pivot[1] + info.dir[1] * info.length * 0.5f;
        const float alpha = impact_motion.angular_accel_local[2];
        const float omega = impact_motion.angular_vel_local[2];
        const float ax = impact_motion.linear_accel_local[0] - alpha * y - omega * omega * x;
        const float ay = alpha * x - omega * omega * y;
        // A bend eases into its limit, half of it at L/r * load = 1100, so a
        // bough that already sags has less left to whip.
        const auto bend_share = [&info](float fx, float fy) {
            const float dot = fx * info.dir[0] + fy * info.dir[1];
            const float perp = std::sqrt(std::fmax(0.0f, fx * fx + fy * fy - dot * dot));
            const float load = info.length / info.radius * perp;
            return load / (load + 1100.0f);
        };
        const float whip = bend_share(-9.81f - ax, 9.81f - ay) - bend_share(-9.81f, 9.81f);
        if (whip > best_whip) {
            best_whip = whip;
            whip_bough = i;
            whip_info = info;
        }
    }
    CHECK(underside_bough != TELPERION_LIMB_NONE && whip_bough != TELPERION_LIMB_NONE &&
              underside_bough != whip_bough,
          "found distinct underside primary and upper-whip secondary branches");

    // Upward-facing ~25 deg sloped hillside normal in the felled tree's local space:
    // world +Y is local +X, so slope_n[0] > 0.85 guarantees a strictly upward terrain normal.
    const float tip_rest[3] = {
        underside_info.pivot[0] + underside_info.dir[0] * underside_info.length,
        underside_info.pivot[1] + underside_info.dir[1] * underside_info.length,
        underside_info.pivot[2] + underside_info.dir[2] * underside_info.length,
    };
    const float whip_tip_rest[3] = {
        whip_info.pivot[0] + whip_info.dir[0] * whip_info.length,
        whip_info.pivot[1] + whip_info.dir[1] * whip_info.length,
        whip_info.pivot[2] + whip_info.dir[2] * whip_info.length,
    };
    float slope_n[3] = {0.90f, 0.35f, 0.25f};
    const float nlen = std::sqrt(dot3(slope_n, slope_n));
    slope_n[0] /= nlen;
    slope_n[1] /= nlen;
    slope_n[2] /= nlen;
    CHECK(slope_n[0] > 0.85f, "terrain normal must face strictly upward in world space");

    TelperionGroundPlane slope_plane{};
    slope_plane.point[0] = tip_rest[0] + slope_n[0] * 0.35f;
    slope_plane.point[1] = tip_rest[1] + slope_n[1] * 0.35f;
    slope_plane.point[2] = tip_rest[2] + slope_n[2] * 0.35f;
    slope_plane.normal[0] = slope_n[0];
    slope_plane.normal[1] = slope_n[1];
    slope_plane.normal[2] = slope_n[2];
    slope_plane.stiffness = 1.5f;
    slope_plane.friction = 0.4f;
    CHECK(telperion_wind_apply_ground_planes(ground_only, &slope_plane, 1u) == TELPERION_OK, "apply slope plane");

    // Settle all three trees under the same tilt. Otherwise changing gravity
    // at the first impact frame makes the unstruck control swing as well.
    constexpr int settle_steps = 360;
    CHECK(telperion_wind_set_body_motion(impact_only, &static_tilted) == TELPERION_OK, "initial tilt");
    for (int step = 1; step <= settle_steps; ++step) {
        for (auto* solver : {control_tilted, ground_only, impact_only}) {
            CHECK(telperion_wind_step(solver, step / 60.0f, 0.0f, 0.0f, 0.0f) == TELPERION_OK,
                  "settle tilted tree");
        }
    }

    // Impact-only: same felled orientation + strong upward world +Y deceleration (-> local +X) & angular stop.
    CHECK(telperion_wind_set_body_motion(impact_only, &impact_motion) == TELPERION_OK, "set impact pulse");

    float peak_upper_impact_deg = 0.0f;
    float peak_upper_control_deg = 0.0f;
    float min_whip_world_up_delta = 1e9f;
    for (int step = 1; step <= 180; ++step) {
        const float t = settle_steps / 60.0f + step / 60.0f;
        // Release the brief ground-slam pulse after 0.35 s so upper branch rebounds elastically.
        if (step == 22) {
            CHECK(telperion_wind_set_body_motion(impact_only, &static_tilted) == TELPERION_OK, "release impact pulse");
        }
        CHECK(telperion_wind_step(control_tilted, t, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "step control");
        CHECK(telperion_wind_step(ground_only, t, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "step ground_only");
        CHECK(telperion_wind_step(impact_only, t, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "step impact_only");

        {
            const TelperionLimbPose *iposes = nullptr, *cposes = nullptr;
            uint32_t ic = 0, cc = 0;
            CHECK(telperion_wind_limb_poses(impact_only, &iposes, &ic) == TELPERION_OK, "impact poses");
            CHECK(telperion_wind_limb_poses(control_tilted, &cposes, &cc) == TELPERION_OK, "control poses");
            peak_upper_impact_deg = std::fmax(peak_upper_impact_deg, bend_deg(iposes[whip_bough]));
            peak_upper_control_deg = std::fmax(peak_upper_control_deg, bend_deg(cposes[whip_bough]));

            float wtip_imp[3]{}, wtip_ctrl[3]{};
            CHECK(telperion_wind_deform_point(&iposes[whip_bough], whip_tip_rest, wtip_imp, nullptr) == TELPERION_OK,
                  "deform whip impact tip");
            CHECK(telperion_wind_deform_point(&cposes[whip_bough], whip_tip_rest, wtip_ctrl, nullptr) == TELPERION_OK,
                  "deform whip control tip");
            // World-up is local +X; downward whip gives negative (wtip_imp[0] - wtip_ctrl[0]).
            min_whip_world_up_delta = std::fmin(min_whip_world_up_delta, wtip_imp[0] - wtip_ctrl[0]);
        }
    }

    const TelperionLimbPose *gposes = nullptr, *cposes = nullptr, *iposes_end = nullptr;
    uint32_t gc = 0, cc = 0, iec = 0;
    CHECK(telperion_wind_limb_poses(ground_only, &gposes, &gc) == TELPERION_OK, "ground poses");
    CHECK(telperion_wind_limb_poses(control_tilted, &cposes, &cc) == TELPERION_OK, "control poses end");
    CHECK(telperion_wind_limb_poses(impact_only, &iposes_end, &iec) == TELPERION_OK, "impact poses end");

    const float ground_bough_deg = bend_deg(gposes[underside_bough]);
    const float control_bough_deg = bend_deg(cposes[underside_bough]);
    CHECK(ground_bough_deg > control_bough_deg + 5.0f,
          "ground plane must add > 5 deg bend over matched tilted control");

    float tip_ground[3]{}, tip_ctrl[3]{}, q_tmp[4]{};
    CHECK(telperion_wind_deform_point(&gposes[underside_bough], tip_rest, tip_ground, q_tmp) == TELPERION_OK,
          "deform ground tip");
    CHECK(telperion_wind_deform_point(&cposes[underside_bough], tip_rest, tip_ctrl, q_tmp) == TELPERION_OK,
          "deform control tip");
    const float rel_g[3] = {
        tip_ground[0] - slope_plane.point[0],
        tip_ground[1] - slope_plane.point[1],
        tip_ground[2] - slope_plane.point[2],
    };
    const float rel_c[3] = {
        tip_ctrl[0] - slope_plane.point[0],
        tip_ctrl[1] - slope_plane.point[1],
        tip_ctrl[2] - slope_plane.point[2],
    };
    const float clearance_ground = dot3(rel_g, slope_n);
    const float clearance_ctrl = dot3(rel_c, slope_n);
    const float r_tip = underside_info.radius * 0.5f;
    const float ground_world_up_lift = tip_ground[0] - tip_ctrl[0];
    CHECK(clearance_ground > clearance_ctrl + 0.10f && clearance_ground >= r_tip - 0.005f,
          "ground plane must push underside tip outward and maintain zero sustained clipping");
    CHECK(ground_world_up_lift > 0.05f,
          "ground plane must lift underside branch strictly UPWARD in world space (> +5 cm)");

    const float end_upper_impact_deg = bend_deg(iposes_end[whip_bough]);
    CHECK(peak_upper_impact_deg > peak_upper_control_deg + 5.0f,
          "impact deceleration must whip upper branch > 5 deg above matched tilted control");
    CHECK(min_whip_world_up_delta < -0.05f,
          "impact deceleration must whip upper branch strictly DOWNWARD in world space (< -5 cm)");
    CHECK(end_upper_impact_deg < peak_upper_impact_deg - 2.0f,
          "upper branch must rebound/damp after deceleration pulse ends");

    std::printf("[3/7] Matched-Control Terrain & Impact OK: ground_bend=%.2f vs ctrl=%.2f deg "
                "(world_up_lift=+%.3f m, clearance=%.4f vs %.4f m), "
                "impact_whip=%.2f vs ctrl=%.2f deg (downward_whip=%.3f m, rebounded to %.2f deg)\n",
                ground_bough_deg, control_bough_deg, ground_world_up_lift, clearance_ground, clearance_ctrl,
                peak_upper_impact_deg, peak_upper_control_deg, min_whip_world_up_delta, end_upper_impact_deg);

    // 4. Deterministic UE5 outward winding & bitangent handedness verification
    //    across Wood + LeafElem (Oak) and Wood + LeafElem + OrganElem (Yoshino Cherry).
    verify_ue5_winding("oak-wood", wood.vertex_count, wood.index_count, wood.positions, wood.normals, wood.indices,
                       false);
    verify_ue5_winding("oak-leaf", leaf_elem.vertex_count, leaf_elem.index_count, leaf_elem.positions,
                       leaf_elem.normals, leaf_elem.indices, true);
    verify_ue5_wood_bitangent(wood);

    std::vector<float> cherry_params(param_count);
    CHECK(telperion_preset_params_by_id("yoshino-cherry", cherry_params.data(), param_count) == TELPERION_OK,
          "load cherry params");
    TelperionSession* cherry_session = nullptr;
    CHECK(telperion_session_create(cherry_params.data(), param_count, 42u, 20u, &cherry_session) == TELPERION_OK,
          "create cherry session");
    uint32_t cherry_age = 0u;
    CHECK(telperion_session_step_year(cherry_session, 14u, &cherry_age) == TELPERION_OK && cherry_age == 14u,
          "grow cherry to age 14");
    TelperionMesh* cherry_mesh = nullptr;
    CHECK(telperion_session_build_mesh(cherry_session, 14.0, 0.0f, 1.0f, 0u, &cherry_mesh) == TELPERION_OK,
          "build blooming cherry mesh");
    TelperionWoodView cherry_wood{};
    TelperionElementView cherry_leaf{}, cherry_organ{};
    CHECK(telperion_mesh_wood(cherry_mesh, &cherry_wood) == TELPERION_OK, "cherry wood view");
    CHECK(telperion_mesh_leaf_element(cherry_mesh, &cherry_leaf) == TELPERION_OK, "cherry leaf view");
    CHECK(telperion_mesh_organ_element(cherry_mesh, &cherry_organ) == TELPERION_OK, "cherry organ view");
    CHECK(cherry_organ.vertex_count > 0u && cherry_organ.index_count >= 3u, "cherry flower organ present");
    verify_ue5_winding("cherry-wood", cherry_wood.vertex_count, cherry_wood.index_count, cherry_wood.positions,
                       cherry_wood.normals, cherry_wood.indices, false);
    verify_ue5_winding("cherry-leaf", cherry_leaf.vertex_count, cherry_leaf.index_count, cherry_leaf.positions,
                       cherry_leaf.normals, cherry_leaf.indices, true);
    verify_ue5_winding("cherry-organ", cherry_organ.vertex_count, cherry_organ.index_count, cherry_organ.positions,
                       cherry_organ.normals, cherry_organ.indices, true);
    verify_ue5_wood_bitangent(cherry_wood);
    verify_stalk_reach(cherry_session, 14.0);
    verify_flower_area(cherry_mesh, cherry_organ);
    std::printf("[4/7] UE5 Winding & Bitangent Handedness OK: oak wood/leaf + cherry wood/leaf/organ 100%% outward\n");

    // 5. Mature Age-40 Oak O(N_limbs) 5-Row GPU Pose-Table Pack Timing (< 0.5 ms/frame)
    //    & Exact Cantilever Math Proof (collar, midpoint, off-axis bark, child attachment,
    //    tip, underground root anchor, and rigid leaf blade).
    TelperionSession* oak40_session = nullptr;
    CHECK(telperion_session_create(oak_params.data(), param_count, 42u, 45u, &oak40_session) == TELPERION_OK,
          "create age-40 oak session");
    uint32_t oak40_age = 0u;
    CHECK(telperion_session_step_year(oak40_session, 40u, &oak40_age) == TELPERION_OK && oak40_age == 40u,
          "grow oak to age 40");
    TelperionMesh* oak40_mesh = nullptr;
    CHECK(telperion_session_build_mesh(oak40_session, 40.0, 0.0f, 1.0f, 0u, &oak40_mesh) == TELPERION_OK,
          "build age-40 oak mesh");
    TelperionWoodView oak40_wood{};
    TelperionFoliageView oak40_foliage{};
    CHECK(telperion_mesh_wood(oak40_mesh, &oak40_wood) == TELPERION_OK, "age-40 wood view");
    CHECK(telperion_mesh_foliage(oak40_mesh, &oak40_foliage) == TELPERION_OK, "age-40 foliage view");
    CHECK(oak40_wood.vertex_count > 100000u && oak40_foliage.leaf_count > 10000u,
          "age-40 oak is a real mature high-poly tree");

    TelperionWindSolver* oak40_solver = nullptr;
    CHECK(telperion_wind_create(oak40_mesh, &oak40_solver) == TELPERION_OK, "create age-40 wind solver");
    const uint32_t oak40_limbs = telperion_wind_limb_count(oak40_solver);
    CHECK(oak40_limbs > 100u, "age-40 oak has > 100 simulated limbs");
    const uint32_t tex_width = next_pow2(oak40_limbs);
    std::vector<float> pose_tex(static_cast<size_t>(tex_width) * 5u * 4u, 0.0f);

    // Inject a strong strike on a primary bough so bend angles are large (> 15 deg) during proof.
    for (uint32_t i = 1u; i < oak40_limbs; ++i) {
        TelperionLimbInfo linfo{};
        if (telperion_wind_limb_info(oak40_solver, i, &linfo) == TELPERION_OK && linfo.order == 1u &&
            linfo.length > 1.2f) {
            const float hit_dir[3] = {0.0f, -1.0f, 0.0f};
            telperion_wind_apply_strike(oak40_solver, i, 0.3f, hit_dir, 80.0f, 0.01f, nullptr);
            break;
        }
    }

    auto pack_5row = [&](const TelperionLimbPose* poses, uint32_t pcount) {
        const uint32_t n = pcount < tex_width ? pcount : tex_width;
        float* row0 = pose_tex.data();
        float* row1 = pose_tex.data() + static_cast<size_t>(tex_width) * 4u;
        float* row2 = pose_tex.data() + static_cast<size_t>(tex_width) * 8u;
        float* row3 = pose_tex.data() + static_cast<size_t>(tex_width) * 12u;
        float* row4 = pose_tex.data() + static_cast<size_t>(tex_width) * 16u;
        for (uint32_t i = 0u; i < n; ++i) {
            const Vec3 rest_ue = pos_to_ue(poses[i].base_rest);
            const Vec3 def_ue = pos_to_ue(poses[i].base_world);
            const Quat4 base_q = quat_to_ue(poses[i].base_quat);
            const Vec3 dir_ue = vec_to_ue(poses[i].dir);
            const Vec3 bend_ue = axial_to_ue(poses[i].bend);
            row0[i * 4u + 0u] = rest_ue.x;
            row0[i * 4u + 1u] = rest_ue.y;
            row0[i * 4u + 2u] = rest_ue.z;
            row0[i * 4u + 3u] = poses[i].base_rest[3] * 0.01f;
            row1[i * 4u + 0u] = def_ue.x;
            row1[i * 4u + 1u] = def_ue.y;
            row1[i * 4u + 2u] = def_ue.z;
            row1[i * 4u + 3u] = poses[i].base_world[3];
            row2[i * 4u + 0u] = base_q.x;
            row2[i * 4u + 1u] = base_q.y;
            row2[i * 4u + 2u] = base_q.z;
            row2[i * 4u + 3u] = base_q.w;
            row3[i * 4u + 0u] = dir_ue.x;
            row3[i * 4u + 1u] = dir_ue.y;
            row3[i * 4u + 2u] = dir_ue.z;
            row3[i * 4u + 3u] = poses[i].dir[3];
            row4[i * 4u + 0u] = bend_ue.x;
            row4[i * 4u + 1u] = bend_ue.y;
            row4[i * 4u + 2u] = bend_ue.z;
            row4[i * 4u + 3u] = 0.0f;
        }
    };

    // Warm up 10 frames, then time 120 consecutive O(N_limbs) frames.
    for (int step = 1; step <= 10; ++step) {
        CHECK(telperion_wind_step(oak40_solver, step / 60.0f, 0.75f, 0.35f, 0.7f) == TELPERION_OK, "warmup step");
    }
    const auto t_start = std::chrono::steady_clock::now();
    constexpr int kBenchFrames = 120;
    for (int step = 11; step < 11 + kBenchFrames; ++step) {
        CHECK(telperion_wind_step(oak40_solver, step / 60.0f, 0.75f, 0.35f, 0.7f) == TELPERION_OK, "bench step");
        const TelperionLimbPose* poses = nullptr;
        uint32_t pcount = 0u;
        CHECK(telperion_wind_limb_poses(oak40_solver, &poses, &pcount) == TELPERION_OK, "bench poses");
        pack_5row(poses, pcount);
    }
    const auto t_end = std::chrono::steady_clock::now();
    const double avg_ms =
        std::chrono::duration<double, std::milli>(t_end - t_start).count() / static_cast<double>(kBenchFrames);
    CHECK(avg_ms < 0.5, "age-40 mature oak O(N_limbs) 5-row pose update must be < 0.5 ms/frame");

    // Verify 5-row GPU WPO shader matches telperion_wind_deform_point at collar, midpoint,
    // off-axis bark surface, child attachments, tip, underground root, AND rigid leaf blade!
    const TelperionLimbPose* final_poses = nullptr;
    uint32_t final_pcount = 0u;
    CHECK(telperion_wind_limb_poses(oak40_solver, &final_poses, &final_pcount) == TELPERION_OK, "final oak40 poses");
    float max_wood_err_cm = 0.0f;
    float max_leaf_err_cm = 0.0f;
    float max_bend_seen_deg = 0.0f;
    for (uint32_t i = 0u; i < final_pcount; ++i) {
        TelperionLimbInfo linfo{};
        CHECK(telperion_wind_limb_info(oak40_solver, i, &linfo) == TELPERION_OK, "oak40 limb info");
        max_bend_seen_deg = std::fmax(max_bend_seen_deg, bend_deg(final_poses[i]));
        if (linfo.length < 0.05f) {
            continue;
        }
        // Build an orthogonal radial offset vector in Telperion space.
        const Vec3 d = {linfo.dir[0], linfo.dir[1], linfo.dir[2]};
        const Vec3 up_ref = (std::fabs(d.y) < 0.9f) ? Vec3{0.0f, 1.0f, 0.0f} : Vec3{1.0f, 0.0f, 0.0f};
        Vec3 perp = v3_cross(d, up_ref);
        const float plen = v3_len(perp);
        if (plen > 1e-5f) {
            perp = v3_scale(perp, 1.0f / plen);
        }

        const float stations[5] = {0.0f, 0.35f, 0.5f, 0.70f, 1.0f};
        const float radial_offsets_m[2] = {0.0f, 0.22f};
        for (float s : stations) {
            for (float roff : radial_offsets_m) {
                const float pt_t[3] = {
                    linfo.pivot[0] + d.x * (s * linfo.length) + perp.x * roff,
                    linfo.pivot[1] + d.y * (s * linfo.length) + perp.y * roff,
                    linfo.pivot[2] + d.z * (s * linfo.length) + perp.z * roff,
                };
                float expected_t[3]{};
                CHECK(telperion_wind_deform_point(&final_poses[i], pt_t, expected_t, nullptr) == TELPERION_OK,
                      "deform wood sample point");
                const Vec3 expected_ue = pos_to_ue(expected_t);
                const Vec3 gpu_ue = eval_gpu_wood_wpo_ue(pose_tex.data(), tex_width, i, pos_to_ue(pt_t));
                max_wood_err_cm = std::fmax(max_wood_err_cm, v3_len(v3_sub(gpu_ue, expected_ue)));
            }
        }

        // Also test an underground root vertex (y = -0.15 m) on ground-anchored trunk.
        if (final_poses[i].dir[3] < 0.0f) {
            const float root_t[3] = {0.18f, -0.15f, -0.12f};
            float expected_t[3]{};
            CHECK(telperion_wind_deform_point(&final_poses[i], root_t, expected_t, nullptr) == TELPERION_OK,
                  "deform underground root");
            const Vec3 expected_ue = pos_to_ue(expected_t);
            const Vec3 gpu_ue = eval_gpu_wood_wpo_ue(pose_tex.data(), tex_width, i, pos_to_ue(root_t));
            max_wood_err_cm = std::fmax(max_wood_err_cm, v3_len(v3_sub(gpu_ue, expected_ue)));
        }

        // Test rigid leaf blade attached at s = 0.65 with an 8 cm blade offset.
        const float leaf_piv_t[3] = {
            linfo.pivot[0] + d.x * (0.65f * linfo.length) + perp.x * 0.04f,
            linfo.pivot[1] + d.y * (0.65f * linfo.length) + perp.y * 0.04f,
            linfo.pivot[2] + d.z * (0.65f * linfo.length) + perp.z * 0.04f,
        };
        float exp_piv_t[3]{}, exp_q_t[4]{};
        CHECK(telperion_wind_deform_point(&final_poses[i], leaf_piv_t, exp_piv_t, exp_q_t) == TELPERION_OK,
              "deform leaf pivot");
        const Vec3 leaf_piv_ue = pos_to_ue(leaf_piv_t);
        const Vec3 blade_off_ue = {5.5f, -4.2f, 3.8f};
        const Vec3 leaf_vert_rest_ue = v3_add(leaf_piv_ue, blade_off_ue);
        const Vec3 expected_leaf_ue =
            v3_add(pos_to_ue(exp_piv_t), quat_rotate_ue(quat_to_ue(exp_q_t), blade_off_ue));
        const Vec3 gpu_leaf_ue =
            eval_gpu_foliage_wpo_ue(pose_tex.data(), tex_width, i, leaf_vert_rest_ue, leaf_piv_ue);
        max_leaf_err_cm = std::fmax(max_leaf_err_cm, v3_len(v3_sub(gpu_leaf_ue, expected_leaf_ue)));
    }
    CHECK(max_bend_seen_deg > 5.0f, "limbs visibly bent during GPU equivalence proof");
    CHECK(max_wood_err_cm < 0.01f,
          "5-row GPU wood WPO matches telperion_wind_deform_point (< 0.1 mm across collar/mid/off-axis/tip/root)");
    CHECK(max_leaf_err_cm < 0.01f,
          "5-row GPU foliage WPO matches rigid leaf-on-cantilever deformation (< 0.1 mm)");
    std::printf("[5/7] Age-40 Oak O(N_limbs) 5-Row GPU Pose Pack OK: verts=%u, leaves=%u, limbs=%u (%ux5 tex), "
                "avg=%.4f ms/frame (< 0.5 ms), max_bend=%.1f deg, max_wood_err=%.5f cm, max_leaf_err=%.5f cm\n",
                oak40_wood.vertex_count, oak40_foliage.leaf_count, oak40_limbs, tex_width, avg_ms,
                max_bend_seen_deg, max_wood_err_cm, max_leaf_err_cm);

    // 6. Unified Path B Procedural Map Synthesis (4-pass fracture bark + 1024^2 SDF palmate/lobed
    //    leaf) + volumetric sky_visibility & girth-gated trunk displacement attributes.
    TelperionWoodAttributesView oak40_wood_attrs{};
    TelperionFoliageAttributesView oak40_foliage_attrs{};
    TelperionUnifiedMaterialParams oak40_mat_v2{};
    CHECK(telperion_mesh_wood_attributes(oak40_mesh, &oak40_wood_attrs) == TELPERION_OK, "oak40 wood attributes");
    CHECK(telperion_mesh_foliage_attributes(oak40_mesh, &oak40_foliage_attrs) == TELPERION_OK,
          "oak40 foliage attributes");
    CHECK(telperion_mesh_material_params_v2(oak40_mesh, &oak40_mat_v2) == TELPERION_OK, "oak40 material params v2");
    CHECK(telperion_mesh_leaf_frames(oak40_mesh) != nullptr && telperion_mesh_leaf_frames(nullptr) == nullptr,
          "leaf sheet frames belong to the shared element");
    CHECK(telperion_mesh_leaf_pivots(oak40_mesh) != nullptr && telperion_mesh_leaf_pivots(nullptr) == nullptr,
          "leaf petiole pivots belong to the shared element");
    float pose_params[4]{};
    CHECK(telperion_mesh_leaf_pose_params(oak40_mesh, nullptr) == TELPERION_ERR_NULL_PTR, "null pose params");
    CHECK(telperion_mesh_leaf_pose_params(oak40_mesh, pose_params) == TELPERION_OK &&
              pose_params[0] >= 0.0f && pose_params[0] <= 1.0f &&
              pose_params[1] >= 0.0f && pose_params[1] <= 1.0f,
          "oak40 leaf pose params in [0, 1]");
    float pubescence = -1.0f;
    CHECK(telperion_mesh_leaf_back_pubescence(oak40_mesh, nullptr) == TELPERION_ERR_NULL_PTR, "null pubescence");
    CHECK(telperion_mesh_leaf_back_pubescence(oak40_mesh, &pubescence) == TELPERION_OK && pubescence == 0.0f,
          "oak40 has no felt");
    float variation[2]{};
    CHECK(telperion_mesh_blade_variation(oak40_mesh, nullptr) == TELPERION_ERR_NULL_PTR, "null variation");
    CHECK(telperion_mesh_blade_variation(oak40_mesh, variation) == TELPERION_OK &&
              variation[0] == 0.83f && variation[1] == 0.64f,
          "oak40 form and chroma variation");
    CHECK(oak40_wood_attrs.vertex_count == oak40_wood.vertex_count && oak40_wood_attrs.radii != nullptr &&
              oak40_wood_attrs.sky_visibility != nullptr,
          "wood attributes align 1:1 with seam-split wood vertices");
    CHECK(oak40_foliage_attrs.total_count == oak40_foliage.total_count &&
              oak40_foliage_attrs.sky_visibility != nullptr,
          "foliage attributes align 1:1 with foliage instances");
    CHECK(oak40_mat_v2.bark_param_hash != 0ull && oak40_mat_v2.leaf_param_hash != 0ull,
          "deterministic Path B parameter hashes are non-zero");

    float min_wood_sky = 1.0f, max_wood_sky = 0.0f, max_wood_r = 0.0f;
    for (uint32_t i = 0u; i < oak40_wood_attrs.vertex_count; ++i) {
        const float sv = oak40_wood_attrs.sky_visibility[i];
        const float r = oak40_wood_attrs.radii[i];
        CHECK(sv >= 0.0f && sv <= 1.0f && std::isfinite(sv), "wood sky_visibility in [0, 1]");
        CHECK(r >= 0.0f && std::isfinite(r), "wood radius finite non-negative");
        min_wood_sky = std::fmin(min_wood_sky, sv);
        max_wood_sky = std::fmax(max_wood_sky, sv);
        max_wood_r = std::fmax(max_wood_r, r);
    }
    CHECK(max_wood_r > 0.10f, "mature age-40 oak trunk radius > 10 cm for girth-gated displacement");
    CHECK(max_wood_sky - min_wood_sky > 0.15f, "wood volumetric sky_visibility spans crown interior to exterior");

    float min_leaf_sky = 1.0f, max_leaf_sky = 0.0f;
    for (uint32_t i = 0u; i < oak40_foliage_attrs.total_count; ++i) {
        const float sv = oak40_foliage_attrs.sky_visibility[i];
        CHECK(sv >= 0.0f && sv <= 1.0f && std::isfinite(sv), "leaf sky_visibility in [0, 1]");
        min_leaf_sky = std::fmin(min_leaf_sky, sv);
        max_leaf_sky = std::fmax(max_leaf_sky, sv);
    }
    CHECK(max_leaf_sky - min_leaf_sky > 0.20f, "foliage volumetric sky_visibility spans crown shade");

    // Bake canonical 1024^2 + full mip chain Path B bark and leaf atlases for Oak.
    TelperionBakedMaps* oak_bark_maps = nullptr;
    TelperionBakedMaps* oak_leaf_maps = nullptr;
    CHECK(telperion_bake_bark_maps(oak40_mesh, 0u, 1u, &oak_bark_maps) == TELPERION_OK, "bake oak 1024 bark maps");
    CHECK(telperion_bake_leaf_maps(oak40_mesh, 0u, 1u, &oak_leaf_maps) == TELPERION_OK, "bake oak 1024 leaf maps");
    TelperionBakedMapsView bark_v{}, oak_leaf_v{};
    CHECK(telperion_baked_maps_view(oak_bark_maps, &bark_v) == TELPERION_OK, "view oak bark maps");
    CHECK(telperion_baked_maps_view(oak_leaf_maps, &oak_leaf_v) == TELPERION_OK, "view oak leaf maps");
    CHECK(bark_v.edge == 1024u && bark_v.mip_count == 11u && bark_v.param_hash == oak40_mat_v2.bark_param_hash,
          "canonical 1024^2 bark atlas with 11 mips and matching hash");
    CHECK(bark_v.total_bytes == 5592404u && bark_v.atlas_a != nullptr && bark_v.atlas_b != nullptr,
          "exact packed RGBA8 mip chain layout");
    uint8_t min_h = 255u, max_h = 0u;
    for (uint32_t px = 0u; px < 1024u * 1024u; px += 17u) {
        const uint8_t h = bark_v.atlas_a[px * 4u + 2u];
        if (h < min_h) min_h = h;
        if (h > max_h) max_h = h;
    }
    CHECK(max_h > min_h + 40u, "baked 4-pass fracture bark has rich ridge/fissure height relief");

    // Verify Oak 1024^2 5-lobe silhouette sweep directly through the exported C ABI view.
    auto count_sdf_islands = [](const TelperionBakedMapsView& view, bool radial_palmate) -> uint32_t {
        const uint32_t edge = view.edge;
        auto sample_inside = [&](float ux, float uy) -> bool {
            const uint32_t x = std::min(edge - 1u, static_cast<uint32_t>(std::max(0.0f, ux * static_cast<float>(edge))));
            const uint32_t y = std::min(edge - 1u, static_cast<uint32_t>(std::max(0.0f, uy * static_cast<float>(edge))));
            return view.atlas_b[(y * edge + x) * 4u + 2u] > 128u;
        };
        uint32_t islands = 0u;
        bool prev = false;
        for (uint32_t i = 0u; i < 64u; ++i) {
            bool cur = false;
            if (radial_palmate) {
                const float index = ((static_cast<float>(i) * 12.0f / 63.0f) - 6.0f) * 0.5f;
                const float angle = index * 0.47f;
                const float radius = 0.67f - 0.032f * index * index;
                cur = sample_inside(
                    0.085f + radius * std::cos(angle),
                    0.5f + radius * std::sin(angle) / 1.22f);
            } else {
                cur = sample_inside((static_cast<float>(i) + 0.5f) / 64.0f, 0.765f);
            }
            if (cur && !prev) {
                ++islands;
            }
            prev = cur;
        }
        return islands;
    };
    const uint32_t oak_lobes = count_sdf_islands(oak_leaf_v, false);
    CHECK(oak_lobes == 5u, "oregon-white-oak 1024^2 FFI SDF atlas resolves exact 5-lobe blade outline");

    // Bake Japanese Maple (age 20) 1024^2 SDF palmate leaf atlas and verify 7-ray blade cutout.
    std::vector<float> maple_params(param_count);
    CHECK(telperion_preset_params_by_id("japanese-maple", maple_params.data(), param_count) == TELPERION_OK,
          "load japanese-maple params");
    TelperionSession* maple_session = nullptr;
    CHECK(telperion_session_create(maple_params.data(), param_count, 42u, 20u, &maple_session) == TELPERION_OK,
          "create maple session");
    uint32_t maple_age = 0u;
    CHECK(telperion_session_step_year(maple_session, 20u, &maple_age) == TELPERION_OK && maple_age == 20u,
          "grow maple to age 20");
    TelperionMesh* maple_mesh = nullptr;
    CHECK(telperion_session_build_mesh(maple_session, 20.0, 0.0f, 1.0f, 0u, &maple_mesh) == TELPERION_OK,
          "build maple mesh");
    TelperionBakedMaps* maple_leaf_maps = nullptr;
    CHECK(telperion_bake_leaf_maps(maple_mesh, 0u, 1u, &maple_leaf_maps) == TELPERION_OK,
          "bake japanese-maple 1024 SDF leaf maps");
    TelperionBakedMapsView maple_leaf_v{};
    CHECK(telperion_baked_maps_view(maple_leaf_maps, &maple_leaf_v) == TELPERION_OK, "view maple leaf maps");
    CHECK(maple_leaf_v.edge == 1024u && maple_leaf_v.mip_count == 11u &&
              maple_leaf_v.param_hash != oak_leaf_v.param_hash,
          "maple 1024^2 leaf atlas has distinct hash from oak");
    const uint32_t maple_rays = count_sdf_islands(maple_leaf_v, true);
    CHECK(maple_rays == 7u, "japanese-maple 1024^2 FFI SDF atlas resolves exact 7-ray palmate blade outline");
    uint32_t maple_inside = 0u, maple_outside = 0u;
    for (uint32_t px = 0u; px < 1024u * 1024u; px += 13u) {
        const uint8_t sdf = maple_leaf_v.atlas_b[px * 4u + 2u];
        if (sdf > 140u) ++maple_inside;
        if (sdf < 115u) ++maple_outside;
    }
    CHECK(maple_inside > 10000u && maple_outside > 10000u,
          "japanese-maple 1024^2 SDF atlas cleanly partitions palmate blade interior vs cutout background");
    std::printf("[6/7] Path B Procedural Maps & Sky Visibility OK: wood_sky=[%.2f,%.2f] max_r=%.2fm, "
                "leaf_sky=[%.2f,%.2f], bark_h=[%u,%u], oak_lobes=%u, maple_rays=%u, maple_sdf_io=%u/%u\n",
                min_wood_sky, max_wood_sky, max_wood_r, min_leaf_sky, max_leaf_sky, min_h, max_h,
                oak_lobes, maple_rays, maple_inside, maple_outside);

    // Twig brush-flex & secondary whip (gpu-twig-brush-flex): the wood too fine to be a limb
    // turns about its foot under a brush, rings on after release and comes back to exact rest.
    {
        TelperionWindSolver* twig_solver = nullptr;
        CHECK(telperion_wind_create(oak40_mesh, &twig_solver) == TELPERION_OK, "create twig solver");
        const TelperionLimbPose* tposes = nullptr;
        const TelperionTwigPose* twigs = nullptr;
        const TelperionTwigImpulseSlot* slots = nullptr;
        uint32_t tpose_count = 0u, twig_count = 0u, active = 99u;
        CHECK(telperion_wind_twig_poses(nullptr, &twigs, &twig_count) == TELPERION_ERR_NULL_PTR,
              "twig poses reject a null solver");
        CHECK(telperion_wind_twig_slots(twig_solver, nullptr, &active) == TELPERION_ERR_NULL_PTR,
              "twig slots reject a null output");
        CHECK(telperion_wind_limb_poses(twig_solver, &tposes, &tpose_count) == TELPERION_OK, "twig solver poses");
        CHECK(telperion_wind_twig_poses(twig_solver, &twigs, &twig_count) == TELPERION_OK, "twig poses");
        CHECK(telperion_wind_twig_slots(twig_solver, &slots, &active) == TELPERION_OK, "twig slots");
        CHECK(twig_count == tpose_count && active == 0u, "a twig pose per limb and no impulse at rest");

        // What the twigs add to their limb's pose at wood vertex `v`, in metres.
        const auto flex_at = [&](uint32_t v) {
            const float* rest = oak40_wood.positions + 3u * v;
            const uint32_t limb = oak40_wood.limb_ids[v];
            float posed[3]{}, flexed[3]{};
            CHECK(telperion_wind_deform_point(&tposes[limb], rest, posed, nullptr) == TELPERION_OK, "posed vertex");
            CHECK(telperion_wind_deform_twig_point(twig_solver, limb, rest, flexed, nullptr) == TELPERION_OK,
                  "flexed vertex");
            return v3_len({flexed[0] - posed[0], flexed[1] - posed[1], flexed[2] - posed[2]});
        };
        const auto max_flex = [&](uint32_t* out_moved) {
            float most = 0.0f;
            uint32_t moved = 0u;
            for (uint32_t v = 0u; v < oak40_wood.vertex_count; v += 7u) {
                const float flex = flex_at(v);
                most = std::fmax(most, flex);
                moved += flex > 0.002f ? 1u : 0u;
            }
            if (out_moved != nullptr) *out_moved = moved;
            return most;
        };
        CHECK(max_flex(nullptr) == 0.0f, "twig flex adds exactly nothing at rest");
        float q_tmp4[4]{}, p_tmp3[3]{};
        CHECK(telperion_wind_deform_twig_point(twig_solver, tpose_count, oak40_wood.positions, p_tmp3, q_tmp4) ==
                  TELPERION_ERR_OUT_OF_RANGE,
              "twig deform rejects a limb the solver does not have");

        // Brush the crown's outermost wood across its edge, as Studio's brush does.
        uint32_t tip = 0u;
        float tip_out = 0.0f;
        for (uint32_t v = 0u; v < oak40_wood.vertex_count; ++v) {
            const float* p = oak40_wood.positions + 3u * v;
            const float out = std::hypot(p[0], p[2]);
            if (out > tip_out) {
                tip_out = out;
                tip = v;
            }
        }
        const float* tp = oak40_wood.positions + 3u * tip;
        TelperionContact brush{};
        brush.center[0] = tp[0];
        brush.center[1] = tp[1];
        brush.center[2] = tp[2];
        brush.radius = 0.5f;
        brush.push[0] = -8.0f * tp[2] / tip_out;
        brush.push[2] = 8.0f * tp[0] / tip_out;
        CHECK(telperion_wind_set_contacts(twig_solver, &brush, 1u) == TELPERION_OK, "brush the twigs");
        int frame = 0;
        for (int k = 0; k < 30; ++k) {
            CHECK(telperion_wind_step(twig_solver, ++frame / 60.0f, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "brush step");
        }
        CHECK(telperion_wind_twig_slots(twig_solver, &slots, &active) == TELPERION_OK, "held slots");
        CHECK(active == 1u && slots[0].start[3] == brush.radius, "the brush holds one impulse of its radius");
        uint32_t moved = 0u;
        const float held = max_flex(&moved);
        CHECK(held > 0.02f && moved > 10u, "the brush flexes the twigs it reaches");

        // [6c] Verify 10-row GPU LimbPoseTex + HLSL flex_twig matches telperion_wind_deform_twig_point to < 1 mm!
        {
            CHECK(telperion_wind_limb_poses(twig_solver, &tposes, &tpose_count) == TELPERION_OK, "poses for gpu parity");
            CHECK(telperion_wind_twig_poses(twig_solver, &twigs, &twig_count) == TELPERION_OK, "twigs for gpu parity");
            const uint32_t tex_w = std::max(8u, next_pow2(tpose_count));
            std::vector<float> tex10(static_cast<size_t>(tex_w) * 10u * 4u, 0.0f);
            for (uint32_t i = 0u; i < tpose_count; ++i) {
                const Vec3 r0 = pos_to_ue(tposes[i].base_rest);
                const Vec3 r1 = pos_to_ue(tposes[i].base_world);
                const Quat4 r2 = quat_to_ue(tposes[i].base_quat);
                const Vec3 r3 = vec_to_ue(tposes[i].dir);
                const Vec3 r4 = axial_to_ue(tposes[i].bend);
                const Vec3 r5 = axial_to_ue(twigs[i].whip);
                float* p0 = tex10.data() + static_cast<size_t>(tex_w) * 0u + i * 4u;
                float* p1 = tex10.data() + static_cast<size_t>(tex_w) * 4u + i * 4u;
                float* p2 = tex10.data() + static_cast<size_t>(tex_w) * 8u + i * 4u;
                float* p3 = tex10.data() + static_cast<size_t>(tex_w) * 12u + i * 4u;
                float* p4 = tex10.data() + static_cast<size_t>(tex_w) * 16u + i * 4u;
                float* p5 = tex10.data() + static_cast<size_t>(tex_w) * 20u + i * 4u;
                float* p6 = tex10.data() + static_cast<size_t>(tex_w) * 24u + i * 4u;
                p0[0] = r0.x; p0[1] = r0.y; p0[2] = r0.z; p0[3] = tposes[i].base_rest[3] * 0.01f;
                p1[0] = r1.x; p1[1] = r1.y; p1[2] = r1.z; p1[3] = tposes[i].base_world[3];
                p2[0] = r2.x; p2[1] = r2.y; p2[2] = r2.z; p2[3] = r2.w;
                p3[0] = r3.x; p3[1] = r3.y; p3[2] = r3.z; p3[3] = tposes[i].dir[3];
                p4[0] = r4.x; p4[1] = r4.y; p4[2] = r4.z; p4[3] = tposes[i].bend[3] * 100.0f;
                p5[0] = r5.x; p5[1] = r5.y; p5[2] = r5.z; p5[3] = twigs[i].core * 100.0f;
                p6[0] = twigs[i].reach * 100.0f; p6[1] = twigs[i].root * 100.0f;
            }
            uint32_t packed_slots = 0u;
            for (uint32_t s = 0u; s < active && s < 8u; ++s) {
                if (slots[s].start[3] <= 0.0f) continue;
                const Vec3 st = pos_to_ue(slots[s].start);
                const Vec3 sp = v3_scale(vec_to_ue(slots[s].span), 100.0f);
                const Vec3 fl = vec_to_ue(slots[s].flex);
                float* p7 = tex10.data() + static_cast<size_t>(tex_w) * 28u + packed_slots * 4u;
                float* p8 = tex10.data() + static_cast<size_t>(tex_w) * 32u + packed_slots * 4u;
                float* p9 = tex10.data() + static_cast<size_t>(tex_w) * 36u + packed_slots * 4u;
                p7[0] = st.x; p7[1] = st.y; p7[2] = st.z; p7[3] = slots[s].start[3] * 100.0f;
                p8[0] = sp.x; p8[1] = sp.y; p8[2] = sp.z; p8[3] = slots[s].span[3] * 1e-4f;
                p9[0] = fl.x; p9[1] = fl.y; p9[2] = fl.z; p9[3] = slots[s].flex[3];
                ++packed_slots;
            }
            float max_err_cm = 0.0f;
            const uint32_t step_v = std::max(1u, oak40_wood.vertex_count / 2000u);
            for (uint32_t v = 0u; v < oak40_wood.vertex_count; v += step_v) {
                const uint32_t lid = oak40_wood.limb_ids[v];
                const float* rp = oak40_wood.positions + 3u * v;
                float cpu_out[3]{};
                CHECK(telperion_wind_deform_twig_point(twig_solver, lid, rp, cpu_out, nullptr) == TELPERION_OK,
                      "cpu twig ref");
                const Vec3 cpu_ue = pos_to_ue(cpu_out);
                const Vec3 gpu_ue = eval_gpu_wood_twig_wpo_ue(tex10.data(), tex_w, lid, packed_slots, pos_to_ue(rp));
                max_err_cm = std::fmax(max_err_cm, v3_len(v3_sub(cpu_ue, gpu_ue)));
            }
            CHECK(max_err_cm < 0.05f, "10-row GPU HLSL flex_twig matches Rust CPU twig deform within 0.5 mm");
            std::printf("[6c] 10-row GPU LimbPoseTex flex_twig parity OK: max_err=%.5f cm\n", max_err_cm);
        }

        // Released, the impulse rings on in its slot, then frees it: exact rest again.
        CHECK(telperion_wind_set_contacts(twig_solver, nullptr, 0u) == TELPERION_OK, "release the brush");
        CHECK(telperion_wind_step(twig_solver, ++frame / 60.0f, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "release step");
        CHECK(telperion_wind_twig_slots(twig_solver, &slots, &active) == TELPERION_OK, "ringing slots");
        CHECK(active == 1u, "a released impulse rings on");
        int settle = 0;
        for (; settle < 900 && active > 0u; ++settle) {
            CHECK(telperion_wind_step(twig_solver, ++frame / 60.0f, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "settle step");
            CHECK(telperion_wind_twig_slots(twig_solver, &slots, &active) == TELPERION_OK, "settling slots");
        }
        CHECK(active == 0u, "the impulse frees its slot");
        for (int k = 0; k < 600; ++k) {
            CHECK(telperion_wind_step(twig_solver, ++frame / 60.0f, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "rest step");
        }
        CHECK(telperion_wind_limb_poses(twig_solver, &tposes, &tpose_count) == TELPERION_OK, "rest poses");
        CHECK(max_flex(nullptr) == 0.0f, "the twigs come back to exact rest");

        // Wind lags the twigs behind their limbs. A caller that then only steps, at no
        // strength and with no reset, has them still at once.
        const auto whipped = [&] {
            uint32_t n = 0u;
            CHECK(telperion_wind_limb_poses(twig_solver, &tposes, &tpose_count) == TELPERION_OK, "stepped poses");
            CHECK(telperion_wind_twig_poses(twig_solver, &twigs, &twig_count) == TELPERION_OK, "stepped twigs");
            for (uint32_t i = 0u; i < twig_count; ++i) {
                const float* w = twigs[i].whip;
                n += (w[0] != 0.0f || w[1] != 0.0f || w[2] != 0.0f) ? 1u : 0u;
            }
            return n;
        };
        for (int k = 0; k < 120; ++k) {
            CHECK(telperion_wind_step(twig_solver, ++frame / 60.0f, 0.8f, 0.6f, 0.5f) == TELPERION_OK, "wind step");
        }
        const uint32_t in_wind = whipped();
        CHECK(in_wind > 0u && max_flex(nullptr) > 0.0f, "wind whips the twigs");
        CHECK(telperion_wind_step(twig_solver, ++frame / 60.0f, 0.0f, 0.6f, 0.5f) == TELPERION_OK, "calm step");
        CHECK(whipped() == 0u && max_flex(nullptr) == 0.0f, "a calm step stills the twigs with no reset");
        std::printf("[6b] Twig brush-flex OK: limbs=%u, held flex=%.1f cm over %u sampled vertices, "
                    "slot freed after %d frames, %u limbs' twigs whipped in wind and still a calm step later\n",
                    twig_count, held * 100.0f, moved, settle, in_wind);
        telperion_wind_free(twig_solver);
    }

    // 7. Clean teardown with zero crashes / UB.
    telperion_baked_maps_free(maple_leaf_maps);
    telperion_mesh_free(maple_mesh);
    telperion_session_free(maple_session);
    telperion_baked_maps_free(oak_leaf_maps);
    telperion_baked_maps_free(oak_bark_maps);
    telperion_wind_free(oak40_solver);
    telperion_mesh_free(oak40_mesh);
    telperion_session_free(oak40_session);
    telperion_mesh_free(cherry_mesh);
    telperion_session_free(cherry_session);
    telperion_wind_free(impact_only);
    telperion_wind_free(ground_only);
    telperion_wind_free(control_tilted);
    telperion_wind_free(intact_twin);
    telperion_wind_free(solver);
    telperion_mesh_free(mesh);
    telperion_session_free(session);
    std::printf("[7/7] Teardown OK. All C++ FFI smoke assertions PASSED.\n");
    return 0;
}
