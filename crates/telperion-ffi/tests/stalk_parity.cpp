// Lays the same stalk vertices with stalk.wgsl (STALK_WGSL_HLSL, naga's HLSL of
// it) and with the plugin's TelperionStalk.ush, and prints how far apart the
// farthest pair stands. Built and read by stalk_parity.rs.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <cstdio>

using uint = uint32_t;
struct uint2 {
    uint x, y;
    uint2(uint a, uint b) : x(a), y(b) {}
    bool operator==(uint2 o) const { return x == o.x && y == o.y; }
    void operator-=(uint2 o) { x -= o.x; y -= o.y; }
};
static bool all(bool v) { return v; }

struct float3 {
    float x = 0, y = 0, z = 0;
    float3() = default;
    float3(float a, float b, float c) : x(a), y(b), z(c) {}
    float3 operator+(float3 o) const { return {x + o.x, y + o.y, z + o.z}; }
    float3 operator-(float3 o) const { return {x - o.x, y - o.y, z - o.z}; }
    float3 operator*(float s) const { return {x * s, y * s, z * s}; }
    void operator+=(float3 o) { *this = *this + o; }
};
struct float2 {
    float x = 0, y = 0;
};
struct float4 {
    float x = 0, y = 0, z = 0, w = 0;
    float3 xyz() const { return {x, y, z}; }
};
struct float3x3 {
    float3 column[3];
    float3 operator[](int i) const { return column[i]; }
};
static float dot(float3 a, float3 b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
static float length(float3 v) { return std::sqrt(dot(v, v)); }
static float3 normalize(float3 v) { return v * (1.0f / length(v)); }
static float3 abs(float3 v) { return {std::fabs(v.x), std::fabs(v.y), std::fabs(v.z)}; }
static float3 cross(float3 a, float3 b) {
    return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x};
}
static float lerp(float a, float b, float t) { return a + (b - a) * t; }
static float max(float a, double b) { return std::max(a, float(b)); }
using std::abs;
using std::cos;
using std::max;
using std::min;
using std::sin;

namespace wgsl {
#include STALK_WGSL_HLSL
}
#include "../../../plugins/unreal/Telperion/Shaders/Private/TelperionStalk.ush"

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
                for (int ring = 0; ring <= 8; ++ring) {
                    for (int side = 0; side < 3; ++side) {
                        auto plugin = [&](float kind) {
                            return TelperionStalkVertex({kind, float(3 * ring + side)}, seat, frame[0], heading,
                                                        frame[2], 0.004f, 1, stalk, eye);
                        };
                        far.hold(wgsl::pedicel_vertex(seat, frame, ring, side), plugin(-1));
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
