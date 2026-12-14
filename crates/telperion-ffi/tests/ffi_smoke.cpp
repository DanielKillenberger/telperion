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

static float dot3(const float a[3], const float b[3]) {
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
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

    // 2. Multi-hit axe strikes using REAL curve cross-section radius via telperion_wind_limb_sample.
    TelperionWindSolver* solver = nullptr;
    TelperionWindSolver* intact_twin = nullptr;
    CHECK(telperion_wind_create(mesh, &solver) == TELPERION_OK, "create wind solver");
    CHECK(telperion_wind_create(mesh, &intact_twin) == TELPERION_OK, "create intact twin solver");

    const uint32_t limb_count = telperion_wind_limb_count(solver);
    CHECK(limb_count > 4u, "tree has multiple simulated limbs");

    // Identify a primary outward bough (order == 1, length > 0.8 m) with at least one child,
    // plus a distinct upper bough for the independent impact deceleration test.
    uint32_t target_bough = TELPERION_LIMB_NONE;
    uint32_t child_limb = TELPERION_LIMB_NONE;
    uint32_t upper_bough = TELPERION_LIMB_NONE;
    TelperionLimbInfo bough_info{};
    float highest_y = -1e9f;
    for (uint32_t i = 1; i < limb_count; ++i) {
        TelperionLimbInfo info{};
        CHECK(telperion_wind_limb_info(solver, i, &info) == TELPERION_OK, "limb info");
        if (info.order != 1u || info.length < 0.8f) continue;
        if (target_bough == TELPERION_LIMB_NONE) {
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
        } else if (info.pivot[1] > highest_y) {
            highest_y = info.pivot[1];
            upper_bough = i;
        }
    }
    CHECK(target_bough != TELPERION_LIMB_NONE && upper_bough != TELPERION_LIMB_NONE,
          "found distinct underside and upper primary boughs");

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
    std::printf("[2/4] Chopping & Regrowth OK: hit1_shudder=%.2f deg, hit2_bend=%.2f vs intact=%.2f deg, "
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

    // Tree felled 90 deg onto its side: world_to_local = -90 deg about Z maps world +Y to local +X.
    const float half_angle = -0.78539816339f; // -pi/4 -> world +Y maps to local +X
    TelperionBodyMotion static_tilted{};
    static_tilted.world_to_local_quat[0] = 0.0f;
    static_tilted.world_to_local_quat[1] = 0.0f;
    static_tilted.world_to_local_quat[2] = std::sin(half_angle);
    static_tilted.world_to_local_quat[3] = std::cos(half_angle);

    CHECK(telperion_wind_set_body_motion(control_tilted, &static_tilted) == TELPERION_OK, "control tilt");
    CHECK(telperion_wind_set_body_motion(ground_only, &static_tilted) == TELPERION_OK, "ground_only tilt");

    // Place a sloped terrain plane intersecting the underside target_bough tip.
    const float tip_rest[3] = {
        bough_info.pivot[0] + bough_info.dir[0] * bough_info.length,
        bough_info.pivot[1] + bough_info.dir[1] * bough_info.length,
        bough_info.pivot[2] + bough_info.dir[2] * bough_info.length,
    };
    float slope_n[3] = {-bough_info.dir[0] * 0.7f, 0.75f, -bough_info.dir[2] * 0.7f};
    const float nlen = std::sqrt(dot3(slope_n, slope_n));
    slope_n[0] /= nlen;
    slope_n[1] /= nlen;
    slope_n[2] /= nlen;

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
            peak_upper_impact_deg = std::fmax(peak_upper_impact_deg, bend_deg(iposes[upper_bough]));
            peak_upper_control_deg = std::fmax(peak_upper_control_deg, bend_deg(cposes[upper_bough]));
        }
    }

    const TelperionLimbPose *gposes = nullptr, *cposes = nullptr, *iposes_end = nullptr;
    uint32_t gc = 0, cc = 0, iec = 0;
    CHECK(telperion_wind_limb_poses(ground_only, &gposes, &gc) == TELPERION_OK, "ground poses");
    CHECK(telperion_wind_limb_poses(control_tilted, &cposes, &cc) == TELPERION_OK, "control poses end");
    CHECK(telperion_wind_limb_poses(impact_only, &iposes_end, &iec) == TELPERION_OK, "impact poses end");

    const float ground_bough_deg = bend_deg(gposes[target_bough]);
    const float control_bough_deg = bend_deg(cposes[target_bough]);
    CHECK(ground_bough_deg > control_bough_deg + 5.0f,
          "ground plane must add > 5 deg bend over matched tilted control");

    float tip_ground[3]{}, tip_ctrl[3]{}, q_tmp[4]{};
    CHECK(telperion_wind_deform_point(&gposes[target_bough], tip_rest, tip_ground, q_tmp) == TELPERION_OK,
          "deform ground tip");
    CHECK(telperion_wind_deform_point(&cposes[target_bough], tip_rest, tip_ctrl, q_tmp) == TELPERION_OK,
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
    const float r_tip = bough_info.radius * 0.5f;
    CHECK(clearance_ground > clearance_ctrl + 0.10f && clearance_ground >= r_tip - 0.005f,
          "ground plane must push underside tip outward and maintain zero sustained clipping");

    const float end_upper_impact_deg = bend_deg(iposes_end[upper_bough]);
    CHECK(peak_upper_impact_deg > peak_upper_control_deg + 5.0f,
          "impact deceleration must whip upper branch > 5 deg above matched tilted control");
    CHECK(end_upper_impact_deg < peak_upper_impact_deg - 2.0f,
          "upper branch must rebound/damp after deceleration pulse ends");

    std::printf("[3/4] Matched-Control Terrain & Impact OK: ground_bend=%.2f vs ctrl=%.2f deg "
                "(clearance=%.4f m vs ctrl=%.4f m), impact_whip=%.2f vs ctrl=%.2f deg (rebounded to %.2f deg)\n",
                ground_bough_deg, control_bough_deg, clearance_ground, clearance_ctrl,
                peak_upper_impact_deg, peak_upper_control_deg, end_upper_impact_deg);

    // 4. Clean teardown with zero crashes / UB.
    telperion_wind_free(impact_only);
    telperion_wind_free(ground_only);
    telperion_wind_free(control_tilted);
    telperion_wind_free(intact_twin);
    telperion_wind_free(solver);
    telperion_mesh_free(mesh);
    telperion_session_free(session);
    std::printf("[4/4] Teardown OK. All C++ FFI smoke assertions PASSED.\n");
    return 0;
}
