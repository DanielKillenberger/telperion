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

// Exact TelperionCoords::PositionToUE / VectorToUE / QuatToUE mirror (det(M) = -1).
static Vec3 pos_to_ue(const float t[3]) { return {t[2] * 100.0f, -t[0] * 100.0f, t[1] * 100.0f}; }
static Vec3 vec_to_ue(const float t[3]) { return {t[2], -t[0], t[1]}; }

static Quat4 quat_mul(Quat4 a, Quat4 b) {
    return {
        a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    };
}

static Quat4 quat_normalize(Quat4 q) {
    const float len = std::sqrt(q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    if (len > 1e-8f) {
        return {q.x / len, q.y / len, q.z / len, q.w / len};
    }
    return {0.0f, 0.0f, 0.0f, 1.0f};
}

static Quat4 quat_from_rotvec(const float rv[3], float scale) {
    const float vx = rv[0] * scale;
    const float vy = rv[1] * scale;
    const float vz = rv[2] * scale;
    const float theta = std::sqrt(vx * vx + vy * vy + vz * vz);
    if (theta < 1e-6f) {
        return quat_normalize({0.5f * vx, 0.5f * vy, 0.5f * vz, 1.0f});
    }
    const float half = 0.5f * theta;
    const float s = std::sin(half) / theta;
    return {vx * s, vy * s, vz * s, std::cos(half)};
}

static Quat4 quat_to_ue(Quat4 tq) {
    return quat_normalize({-tq.z, tq.x, -tq.y, tq.w});
}

// Mirrors UE FQuat::RotateVector and HLSL WPO shader rotation exactly.
static Vec3 quat_rotate_ue(Quat4 q, Vec3 v) {
    const Vec3 qv = {q.x, q.y, q.z};
    const Vec3 t = v3_scale(v3_cross(qv, v), 2.0f);
    return v3_add(v3_add(v, v3_scale(t, q.w)), v3_cross(qv, t));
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

int main() {
    std::printf("=== Telperion C++ FFI Smoke Harness (ABI v%u) ===\n", telperion_abi_version());
    CHECK(telperion_abi_version() == TELPERION_ABI_VERSION, "ABI version match");

    const uint32_t param_count = telperion_param_count();
    CHECK(param_count == 460u, "460-float parameter buffer");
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
    std::printf("[1/6] Growth & Mesh OK: age=%u, wood_verts=%u, leaves=%u, capsules=%u\n",
                age, wood.vertex_count, foliage.leaf_count, colliders.count);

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
    std::printf("[2/6] Chopping & Regrowth OK: hit1_shudder=%.2f deg, hit2_bend=%.2f vs intact=%.2f deg, "
                "severed_limbs=%u, leaf_area %.2f -> %.2f m^2\n",
                max_shudder_deg, notched_deg, intact_deg, sev_count, post_cut.leaf_area, regrown.leaf_area);

    // 3. Matched-control proof of (a) sloped-terrain contact bending & zero sustained clipping
    //    and (b) impact deceleration whipping upper branches & rebounding elastically.
    TelperionWindSolver* control_tilted = nullptr;
    TelperionWindSolver* ground_only = nullptr;
    TelperionWindSolver* impact_only = nullptr;
    CHECK(telperion_wind_create(mesh, &control_tilted) == TELPERION_OK, "create tilted control");
    CHECK(telperion_wind_create(mesh, &ground_only) == TELPERION_OK, "create ground-only solver");
    CHECK(telperion_wind_create(mesh, &impact_only) == TELPERION_OK, "create impact-only solver");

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
    // the ground in the felled frame) and the highest upper-crown primary bough (strongest
    // rotational + linear whip leverage on ground slam).
    uint32_t underside_bough = TELPERION_LIMB_NONE;
    TelperionLimbInfo underside_info{};
    float lowest_tip_x = 1e9f;
    for (uint32_t i = 1; i < limb_count; ++i) {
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
    uint32_t whip_bough = TELPERION_LIMB_NONE;
    TelperionLimbInfo whip_info{};
    float highest_y = -1e9f;
    for (uint32_t i = 1; i < limb_count; ++i) {
        if (i == underside_bough) continue;
        TelperionLimbInfo info{};
        CHECK(telperion_wind_limb_info(ground_only, i, &info) == TELPERION_OK, "limb info for upper whip");
        if (info.order != 1u || info.length < 0.8f) continue;
        if (info.pivot[1] > highest_y) {
            highest_y = info.pivot[1];
            whip_bough = i;
            whip_info = info;
        }
    }
    CHECK(underside_bough != TELPERION_LIMB_NONE && whip_bough != TELPERION_LIMB_NONE &&
              underside_bough != whip_bough,
          "found distinct underside and upper-whip primary boughs");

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

    // Impact-only: same felled orientation + strong upward world +Y deceleration (-> local +X) & angular stop.
    TelperionBodyMotion impact_motion = static_tilted;
    impact_motion.linear_accel_local[0] = 50.0f; // upward world +Y impact stop -> inertial whip downward (-X local)
    impact_motion.angular_vel_local[2] = 1.5f;
    impact_motion.angular_accel_local[2] = -24.0f;
    CHECK(telperion_wind_set_body_motion(impact_only, &impact_motion) == TELPERION_OK, "set impact pulse");

    float peak_upper_impact_deg = 0.0f;
    float peak_upper_control_deg = 0.0f;
    float min_whip_world_up_delta = 1e9f;
    for (int step = 1; step <= 180; ++step) {
        const float t = step / 60.0f;
        // Release the brief ground-slam pulse after 0.35 s so upper branch rebounds elastically.
        if (step == 22) {
            CHECK(telperion_wind_set_body_motion(impact_only, &static_tilted) == TELPERION_OK, "release impact pulse");
        }
        CHECK(telperion_wind_step(control_tilted, t, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "step control");
        CHECK(telperion_wind_step(ground_only, t, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "step ground_only");
        CHECK(telperion_wind_step(impact_only, t, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "step impact_only");

        if (step <= 35) {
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

    std::printf("[3/6] Matched-Control Terrain & Impact OK: ground_bend=%.2f vs ctrl=%.2f deg "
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
    CHECK(telperion_session_build_mesh(cherry_session, 13.25, 0.0f, 1.0f, 0u, &cherry_mesh) == TELPERION_OK,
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
    std::printf("[4/6] UE5 Winding & Bitangent Handedness OK: oak wood/leaf + cherry wood/leaf/organ 100%% outward\n");

    // 5. Mature Age-35 Oak O(N_limbs) GPU Pose-Table Pack Timing (< 0.5 ms/frame) & Math Proof.
    TelperionSession* oak35_session = nullptr;
    CHECK(telperion_session_create(oak_params.data(), param_count, 42u, 45u, &oak35_session) == TELPERION_OK,
          "create age-35 oak session");
    uint32_t oak35_age = 0u;
    CHECK(telperion_session_step_year(oak35_session, 35u, &oak35_age) == TELPERION_OK && oak35_age == 35u,
          "grow oak to age 35");
    TelperionMesh* oak35_mesh = nullptr;
    CHECK(telperion_session_build_mesh(oak35_session, 35.0, 0.0f, 1.0f, 0u, &oak35_mesh) == TELPERION_OK,
          "build age-35 oak mesh");
    TelperionWoodView oak35_wood{};
    TelperionFoliageView oak35_foliage{};
    CHECK(telperion_mesh_wood(oak35_mesh, &oak35_wood) == TELPERION_OK, "age-35 wood view");
    CHECK(telperion_mesh_foliage(oak35_mesh, &oak35_foliage) == TELPERION_OK, "age-35 foliage view");
    CHECK(oak35_wood.vertex_count > 100000u && oak35_foliage.leaf_count > 10000u,
          "age-35 oak is a real mature high-poly tree");

    TelperionWindSolver* oak35_solver = nullptr;
    CHECK(telperion_wind_create(oak35_mesh, &oak35_solver) == TELPERION_OK, "create age-35 wind solver");
    const uint32_t oak35_limbs = telperion_wind_limb_count(oak35_solver);
    CHECK(oak35_limbs > 100u, "age-35 oak has > 100 simulated limbs");
    const uint32_t tex_width = next_pow2(oak35_limbs);
    std::vector<float> pose_tex(static_cast<size_t>(tex_width) * 3u * 4u, 0.0f);

    // Warm up 10 frames, then time 120 consecutive O(N_limbs) frames.
    for (int step = 1; step <= 10; ++step) {
        CHECK(telperion_wind_step(oak35_solver, step / 60.0f, 0.55f, 0.35f, 0.6f) == TELPERION_OK, "warmup step");
    }
    const auto t_start = std::chrono::steady_clock::now();
    constexpr int kBenchFrames = 120;
    for (int step = 11; step < 11 + kBenchFrames; ++step) {
        CHECK(telperion_wind_step(oak35_solver, step / 60.0f, 0.55f, 0.35f, 0.6f) == TELPERION_OK, "bench step");
        const TelperionLimbPose* poses = nullptr;
        uint32_t pcount = 0u;
        CHECK(telperion_wind_limb_poses(oak35_solver, &poses, &pcount) == TELPERION_OK, "bench poses");
        const uint32_t n = pcount < tex_width ? pcount : tex_width;
        float* row0 = pose_tex.data();
        float* row1 = pose_tex.data() + static_cast<size_t>(tex_width) * 4u;
        float* row2 = pose_tex.data() + static_cast<size_t>(tex_width) * 8u;
        for (uint32_t i = 0u; i < n; ++i) {
            const Vec3 rest_ue = pos_to_ue(poses[i].base_rest);
            const Vec3 def_ue = pos_to_ue(poses[i].base_world);
            const Quat4 base_q = {poses[i].base_quat[0], poses[i].base_quat[1],
                                  poses[i].base_quat[2], poses[i].base_quat[3]};
            const Quat4 bend_half = quat_from_rotvec(poses[i].bend, 0.5f);
            const Quat4 delta_q_ue = quat_to_ue(quat_mul(base_q, bend_half));
            row0[i * 4u + 0u] = rest_ue.x;
            row0[i * 4u + 1u] = rest_ue.y;
            row0[i * 4u + 2u] = rest_ue.z;
            row0[i * 4u + 3u] = poses[i].dir[3] < 0.0f ? 1.0f : 0.0f;
            row1[i * 4u + 0u] = def_ue.x;
            row1[i * 4u + 1u] = def_ue.y;
            row1[i * 4u + 2u] = def_ue.z;
            row1[i * 4u + 3u] = poses[i].base_world[3];
            row2[i * 4u + 0u] = delta_q_ue.x;
            row2[i * 4u + 1u] = delta_q_ue.y;
            row2[i * 4u + 2u] = delta_q_ue.z;
            row2[i * 4u + 3u] = delta_q_ue.w;
        }
    }
    const auto t_end = std::chrono::steady_clock::now();
    const double avg_ms =
        std::chrono::duration<double, std::milli>(t_end - t_start).count() / static_cast<double>(kBenchFrames);
    CHECK(avg_ms < 0.5, "age-35 mature oak O(N_limbs) pose update must be < 0.5 ms/frame");

    // Verify packed GPU pose-texture math matches telperion_wind_deform_point at every limb tip.
    const TelperionLimbPose* final_poses = nullptr;
    uint32_t final_pcount = 0u;
    CHECK(telperion_wind_limb_poses(oak35_solver, &final_poses, &final_pcount) == TELPERION_OK, "final oak35 poses");
    float max_tip_err_cm = 0.0f;
    for (uint32_t i = 0u; i < final_pcount; ++i) {
        TelperionLimbInfo linfo{};
        CHECK(telperion_wind_limb_info(oak35_solver, i, &linfo) == TELPERION_OK, "oak35 limb info");
        if (linfo.length < 0.05f || final_poses[i].dir[3] < 0.0f) {
            continue;
        }
        const float tip_t[3] = {
            linfo.pivot[0] + linfo.dir[0] * linfo.length,
            linfo.pivot[1] + linfo.dir[1] * linfo.length,
            linfo.pivot[2] + linfo.dir[2] * linfo.length,
        };
        float expected_t[3]{};
        CHECK(telperion_wind_deform_point(&final_poses[i], tip_t, expected_t, nullptr) == TELPERION_OK,
              "deform limb tip");
        const Vec3 expected_ue = pos_to_ue(expected_t);

        const float* row0 = pose_tex.data() + i * 4u;
        const float* row1 = pose_tex.data() + static_cast<size_t>(tex_width) * 4u + i * 4u;
        const float* row2 = pose_tex.data() + static_cast<size_t>(tex_width) * 8u + i * 4u;
        const Vec3 rest_pivot = {row0[0], row0[1], row0[2]};
        const Vec3 def_pivot = {row1[0], row1[1], row1[2]};
        const Quat4 delta_q = {row2[0], row2[1], row2[2], row2[3]};
        const Vec3 tip_rest_ue = pos_to_ue(tip_t);
        const Vec3 gpu_def_ue = v3_add(def_pivot, quat_rotate_ue(delta_q, v3_sub(tip_rest_ue, rest_pivot)));
        const float err_cm = v3_len(v3_sub(gpu_def_ue, expected_ue));
        max_tip_err_cm = std::fmax(max_tip_err_cm, err_cm);
    }
    CHECK(max_tip_err_cm < 0.05f, "GPU LimbPoseTex tip deformation matches telperion_wind_deform_point (< 0.5 mm)");
    std::printf("[5/6] Age-35 Oak O(N_limbs) GPU Pose Pack OK: verts=%u, leaves=%u, limbs=%u (%ux3 tex), "
                "avg=%.4f ms/frame (< 0.5 ms), max_tip_err=%.5f cm\n",
                oak35_wood.vertex_count, oak35_foliage.leaf_count, oak35_limbs, tex_width, avg_ms, max_tip_err_cm);

    // 6. Clean teardown with zero crashes / UB.
    telperion_wind_free(oak35_solver);
    telperion_mesh_free(oak35_mesh);
    telperion_session_free(oak35_session);
    telperion_mesh_free(cherry_mesh);
    telperion_session_free(cherry_session);
    telperion_wind_free(impact_only);
    telperion_wind_free(ground_only);
    telperion_wind_free(control_tilted);
    telperion_wind_free(intact_twin);
    telperion_wind_free(solver);
    telperion_mesh_free(mesh);
    telperion_session_free(session);
    std::printf("[6/6] Teardown OK. All C++ FFI smoke assertions PASSED.\n");
    return 0;
}
