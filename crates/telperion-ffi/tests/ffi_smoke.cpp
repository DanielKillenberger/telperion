// Real C++17 FFI Verification Harness for libtelperion_ffi.so
// Proves:
//   1. Tree creation, incremental year growth, and post-pruning epicormic regrowth
//   2. Multi-hit axe strikes: hit-1 shudder, hit-2 stiffness reduction, final-hit FractureEvent
//   3. Falling tree hitting sloped terrain: upward ground-plane contact bends underside
//      branches (> 5 deg) and impact deceleration whips upper branches
//   4. Clean destroy with zero crashes / UB

#include "telperion.h"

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

static float bend_deg(const TelperionLimbPose& p) {
    float rad = std::sqrt(p.bend[0] * p.bend[0] + p.bend[1] * p.bend[1] + p.bend[2] * p.bend[2]);
    return rad * (180.0f / 3.14159265358979323846f);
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
    std::printf("[1/4] Growth & Mesh OK: age=%u, wood_verts=%u, leaves=%u, capsules=%u\n",
                age, wood.vertex_count, foliage.leaf_count, colliders.count);

    // 2. Multi-hit axe strikes: hit-1 shudder, hit-2 stiffness weakening, final hit FractureEvent + pruning regrowth.
    TelperionWindSolver* solver = nullptr;
    TelperionWindSolver* intact_twin = nullptr;
    CHECK(telperion_wind_create(mesh, &solver) == TELPERION_OK, "create wind solver");
    CHECK(telperion_wind_create(mesh, &intact_twin) == TELPERION_OK, "create intact twin solver");

    const uint32_t limb_count = telperion_wind_limb_count(solver);
    CHECK(limb_count > 4u, "tree has multiple simulated limbs");

    // Find a primary bough (order == 1) with at least one child limb.
    uint32_t target_bough = TELPERION_LIMB_NONE;
    uint32_t child_limb = TELPERION_LIMB_NONE;
    TelperionLimbInfo bough_info{};
    for (uint32_t i = 1; i < limb_count; ++i) {
        TelperionLimbInfo info{};
        CHECK(telperion_wind_limb_info(solver, i, &info) == TELPERION_OK, "limb info");
        if (info.order != 1u) continue;
        for (uint32_t c = 1; c < limb_count; ++c) {
            TelperionLimbInfo cinfo{};
            CHECK(telperion_wind_limb_info(solver, c, &cinfo) == TELPERION_OK, "child info");
            if (cinfo.parent == i) {
                target_bough = i;
                child_limb = c;
                bough_info = info;
                break;
            }
        }
        if (target_bough != TELPERION_LIMB_NONE) break;
    }
    CHECK(target_bough != TELPERION_LIMB_NONE, "found primary bough with child");

    const float r_seg = std::fmax(bough_info.radius * (1.0f - 0.35f * 0.25f), 0.005f);
    const float bite = 2.0f * r_seg * 0.40f; // 3 strikes to sever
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
    std::printf("[2/4] Chopping & Regrowth OK: hit1_shudder=%.2f deg, hit2_bend=%.2f vs intact=%.2f deg, "
                "severed_limbs=%u, leaf_area %.2f -> %.2f m^2\n",
                max_shudder_deg, notched_deg, intact_deg, sev_count, post_cut.leaf_area, regrown.leaf_area);

    // 3. Falling tree hitting sloped terrain: ground-plane contact bends underside branches (> 5 deg)
    //    AND impact deceleration whips upper branches!
    TelperionWindSolver* fallen = nullptr;
    CHECK(telperion_wind_create(mesh, &fallen) == TELPERION_OK, "create fallen solver");

    const float tip_rest[3] = {
        bough_info.pivot[0] + bough_info.dir[0] * bough_info.length,
        bough_info.pivot[1] + bough_info.dir[1] * bough_info.length,
        bough_info.pivot[2] + bough_info.dir[2] * bough_info.length,
    };
    const float slope_n[3] = {-bough_info.dir[0] * 0.7f, 0.75f, -bough_info.dir[2] * 0.7f};
    TelperionGroundPlane slope_plane{};
    slope_plane.point[0] = tip_rest[0] + slope_n[0] * 0.35f;
    slope_plane.point[1] = tip_rest[1] + slope_n[1] * 0.35f;
    slope_plane.point[2] = tip_rest[2] + slope_n[2] * 0.35f;
    slope_plane.normal[0] = slope_n[0];
    slope_plane.normal[1] = slope_n[1];
    slope_plane.normal[2] = slope_n[2];
    slope_plane.stiffness = 1.5f;
    slope_plane.friction = 0.4f;
    CHECK(telperion_wind_apply_ground_planes(fallen, &slope_plane, 1u) == TELPERION_OK, "apply sloped ground plane");

    // Simultaneous 90-deg felled orientation + ground-impact deceleration spike.
    const float half_angle = 0.78539816339f; // pi/4 -> 90 deg rotation
    TelperionBodyMotion impact{};
    impact.world_to_local_quat[0] = 0.0f;
    impact.world_to_local_quat[1] = 0.0f;
    impact.world_to_local_quat[2] = std::sin(half_angle);
    impact.world_to_local_quat[3] = std::cos(half_angle);
    impact.linear_accel_local[0] = 45.0f;
    impact.linear_accel_local[1] = 0.0f;
    impact.linear_accel_local[2] = 0.0f;
    impact.angular_vel_local[0] = 0.0f;
    impact.angular_vel_local[1] = 0.0f;
    impact.angular_vel_local[2] = -1.5f;
    impact.angular_accel_local[0] = 0.0f;
    impact.angular_accel_local[1] = 0.0f;
    impact.angular_accel_local[2] = 20.0f;
    CHECK(telperion_wind_set_body_motion(fallen, &impact) == TELPERION_OK, "set impact body motion");

    float peak_underside_deg = 0.0f;
    float peak_upper_whip_deg = 0.0f;
    for (int step = 1; step <= 60; ++step) {
        CHECK(telperion_wind_step(fallen, step / 60.0f, 0.0f, 0.0f, 0.0f) == TELPERION_OK, "step fallen tree");
        const TelperionLimbPose* poses = nullptr;
        uint32_t pcount = 0;
        CHECK(telperion_wind_limb_poses(fallen, &poses, &pcount) == TELPERION_OK, "fallen poses");
        peak_underside_deg = std::fmax(peak_underside_deg, bend_deg(poses[target_bough]));
        for (uint32_t i = 1; i < pcount; ++i) {
            if (i != target_bough) {
                peak_upper_whip_deg = std::fmax(peak_upper_whip_deg, bend_deg(poses[i]));
            }
        }
    }
    CHECK(peak_underside_deg > 5.0f, "underside branch bends > 5 deg against sloped terrain");
    CHECK(peak_upper_whip_deg > 5.0f, "impact deceleration whips upper branches > 5 deg");

    // Verify telperion_wind_deform_point produces finite deformed tip.
    const TelperionLimbPose* fposes = nullptr;
    uint32_t fpcount = 0;
    CHECK(telperion_wind_limb_poses(fallen, &fposes, &fpcount) == TELPERION_OK, "final fallen poses");
    float deformed_tip[3]{};
    float deformed_quat[4]{};
    CHECK(telperion_wind_deform_point(&fposes[target_bough], tip_rest, deformed_tip, deformed_quat) == TELPERION_OK,
          "deform tip point");
    CHECK(std::isfinite(deformed_tip[0]) && std::isfinite(deformed_tip[1]) && std::isfinite(deformed_tip[2]),
          "finite deformed tip");
    std::printf("[3/4] Fallen Terrain & Impact Whip OK: underside_bend=%.2f deg, upper_whip=%.2f deg\n",
                peak_underside_deg, peak_upper_whip_deg);

    // 4. Clean teardown with zero crashes / UB.
    telperion_wind_free(fallen);
    telperion_wind_free(intact_twin);
    telperion_wind_free(solver);
    telperion_mesh_free(mesh);
    telperion_session_free(session);
    std::printf("[4/4] Teardown OK. All C++ FFI smoke assertions PASSED.\n");
    return 0;
}
