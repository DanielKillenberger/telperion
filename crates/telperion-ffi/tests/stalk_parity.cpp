// Lays the same stalk vertices with stalk.wgsl (STALK_WGSL_HLSL, naga's HLSL of
// it) and with the plugin's TelperionStalk.ush, and prints how far apart the
// farthest pair stands. Built and read by stalk_parity.rs.
#include <cstdint>
#include <cstdio>

#define TELPERION_STALK_USH_PATH "../../../plugins/unreal/Telperion/Shaders/Private/TelperionStalk.ush"
#include "hlsl_vectors.h"
using namespace hlsl;

using uint = uint32_t;
struct uint2 {
    uint x, y;
    uint2(uint a, uint b) : x(a), y(b) {}
    bool operator==(uint2 o) const { return x == o.x && y == o.y; }
    void operator-=(uint2 o) { x -= o.x; y -= o.y; }
};
static bool all(bool v) { return v; }
struct float3x3 {
    float3 column[3];
    float3 operator[](int i) const { return column[i]; }
};
static float lerp(float a, float b, float t) { return a + (b - a) * t; }
static float3 lerp(float3 a, float3 b, float t) { return a + (b - a) * t; }
static float max(float a, double b) { return std::max(a, float(b)); }

namespace wgsl {
#include STALK_WGSL_HLSL
}

struct Farthest {
    float at = 0, normal = 0;
    int pairs = 0;
    void hold(const wgsl::Stalk& a, const FTelperionStalk& b) {
        at = std::max(at, length(a.at - b.At));
        normal = std::max(normal, length(a.normal - b.Normal));
        ++pairs;
    }
};

int main() {
    const float3 seat{1.3f, 0.21f, -2.4f};
    Farthest far;
    // The last two headings run along the axes the rachis turns toward.
    const float3 headings[] = {{0.6f, 0.7f, -0.2f}, {-0.3f, -0.5f, 0.8f}, {1, 0, 0}, {0, 1, 0}, {0, -1, 0}};
    const float4 rows[] = {{0.035f, 0.64f, 6e-5f, 0.056f}, {0.24f, -1, 4e-4f, 0.104f}, {1, 1, 4e-4f, 0.12f}, {0, 0.3f, 2e-4f, 0.028f}};
    for (float3 h : headings) {
        const float3 heading = normalize(h);
        const float3 x = wgsl::stalk_perpendicular(heading);
        const float3x3 frame{{x, heading, cross(x, heading)}};
        for (float4 stalk : rows) {
            for (float3 eye : {float3{9, 1.7f, 4}, float3{-2, 14, -3}, seat}) {
                wgsl::u.stalk = stalk;
                wgsl::u.eye = {eye.x, eye.y, eye.z, 1};
                for (int ring = 0; ring <= 14; ++ring) {
                    for (int side = 0; side < 6; ++side) {
                        auto plugin = [&](float kind) {
                            return TelperionStalkVertex({kind, float(6 * ring + side)}, seat, frame[0], heading,
                                                        frame[2], 0.004f, 1, stalk, eye);
                        };
                        far.hold(wgsl::pedicel_vertex(seat, frame, ring, side), plugin(-1));
                        // Only a pedicel ends in a calyx.
                        if (ring > 8) continue;
                        for (bool ribbon : {false, true}) {
                            far.hold(wgsl::rachis_vertex(seat, heading, 0.004f, ring, side, ribbon),
                                     plugin(ribbon ? -3 : -2));
                        }
                    }
                }
            }
        }
    }
    std::printf("%d %g %g\n", far.pairs, double(far.at), double(far.normal));
}
