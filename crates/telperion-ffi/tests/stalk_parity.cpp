// Lays the same stalk vertices with stalk.wgsl (STALK_WGSL_HLSL, naga's HLSL of
// it) and with the plugin's TelperionStalk.ush, and prints how far apart the
// farthest pair stands, how far a pedicel doubles back on itself, and its
// thinnest root. Built and read by stalk_parity.rs.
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
static float clamp(float v, double low, double high) { return std::clamp(v, float(low), float(high)); }
static float max(float a, double b) { return std::max(a, float(b)); }
static float min(double a, float b) { return std::min(float(a), b); }
// Newer C libraries have one of their own, for doubles.
static float rsqrt(float v) { return 1.0f / std::sqrt(v); }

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
    const float4 rows[] = {{0.035f, 0.64f, 6e-5f, 0.056f}, {0.24f, -1, 4e-4f, 0.104f}, {1, 1, 4e-4f, 0.12f}, {0, 0.3f, 2e-4f, 0.028f},
                           {0, 0, 5e-4f, 0.025f}};
    float back = 0, thinnest = 1;
    for (float3 h : headings) {
        const float3 heading = normalize(h);
        const float3 x = wgsl::stalk_perpendicular(heading);
        const float3x3 frame{{x, heading, cross(x, heading)}};
        for (float4 stalk : rows) {
            for (float3 eye : {float3{9, 1.7f, 4}, float3{-2, 14, -3}, seat}) {
                wgsl::u.stalk = stalk;
                wgsl::u.eye = {eye.x, eye.y, eye.z, 1};
                for (float share : {1.f, 0.8f, 0.1f}) {
                    // A fruiting pedicel's rings, from its root to its flower.
                    float before = -1;
                    for (int ring : {0, 2, 4, 6, 9, 10, 11, 12}) {
                        const float3 at = wgsl::pedicel_vertex(seat, frame, ring, 0, share).at - seat;
                        back = std::max(back, before - dot(at, heading));
                        before = dot(at, heading);
                        if (ring == 0) thinnest = std::min(thinnest, dot(at, x) / stalk.z);
                    }
                }
                for (int ring = 0; ring <= 14; ++ring) {
                    for (int side = 0; side < 6; ++side) {
                        auto plugin = [&](float kind, float share) {
                            return TelperionStalkVertex({kind, float(6 * ring + side)}, seat, frame[0], heading,
                                                        frame[2], 0.004f, share, stalk, eye);
                        };
                        for (float share : {1.f, 0.7f, 0.04f}) {
                            far.hold(wgsl::pedicel_vertex(seat, frame, ring, side, share), plugin(-1, share));
                            // One that bears a fruit, a light one and a heavy one, and one that bears a cone.
                            const float2 name{-1, float(6 * ring + side)};
                            const float along = TelperionPedicelRing(ring, stalk.z * std::min(10 * share, 1.f), stalk.w * share).x;
                            for (float load : {0.4f, 30.f}) {
                                auto own = plugin(-1, share);
                                own.At = own.At + TelperionFruitStalk(heading, own.Normal, along, stalk, load, 0.8f) * share;
                                far.hold(wgsl::stalk_vertex(name, seat, frame, 1, share, 0.8f, load), own);
                            }
                            auto own = plugin(-1, share);
                            auto theirs = wgsl::pedicel_vertex(seat, frame, ring, side, share);
                            theirs.at = theirs.at + wgsl::cone_stalk(frame, ring, side, share);
                            own.At = own.At + TelperionConeStalk(frame[0], heading, frame[2], ring, side, share, stalk);
                            far.hold(theirs, own);
                        }
                        // Only a pedicel ends in a calyx.
                        if (ring > 8) continue;
                        for (bool ribbon : {false, true}) {
                            far.hold(wgsl::rachis_vertex(seat, heading, 0.004f, ring, side, ribbon),
                                     plugin(ribbon ? -3 : -2, 1));
                        }
                    }
                }
            }
        }
    }
    std::printf("%d %g %g %g %g\n", far.pairs, double(far.at), double(far.normal), double(back), double(thinnest));
}
