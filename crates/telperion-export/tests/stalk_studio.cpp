// Lays stalks with Studio's own vertex stage (STALK_WGSL_HLSL, naga's HLSL of
// organ.wgsl) and prints, for each organ on stdin, the middle and the half
// width of the rings the export stands for. Built and read by stalks.rs.
#include <cstdint>
#include <cstdio>

#define TELPERION_STALK_USH_PATH "../../../plugins/unreal/Telperion/Shaders/Private/TelperionStalk.ush"
#include "../../telperion-ffi/tests/hlsl_vectors.h"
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
static float3 operator*(float s, float3 v) { return v * s; }
static float lerp(float a, float b, float t) { return a + (b - a) * t; }
static float3 lerp(float3 a, float3 b, float t) { return a + (b - a) * t; }
static float max(float a, double b) { return std::max(a, float(b)); }
static float min(double a, float b) { return std::min(float(a), b); }
static float clamp(float v, double a, double b) { return std::min(std::max(v, float(a)), float(b)); }
static float rsqrt(float v) { return 1.0f / std::sqrt(v); }
static float smoothstep(double a, double b, float v) {
    const float t = clamp((v - float(a)) / float(b - a), 0, 1);
    return t * t * (3 - 2 * t);
}

namespace wgsl {
#include STALK_WGSL_HLSL
}

int main() {
    float load, scale, share, fruit;
    int rachis;
    float3 seat, frame[3];
    auto vector = [](float3& v) { return std::scanf("%f %f %f", &v.x, &v.y, &v.z) == 3; };
    float4& rows = wgsl::u.stalk;
    if (std::scanf("%f %f %f %f %f", &rows.x, &rows.y, &rows.z, &rows.w, &load) != 5) return 1;
    while (std::scanf("%d %f %f %f", &rachis, &scale, &share, &fruit) == 4) {
        if (!vector(seat) || !vector(frame[0]) || !vector(frame[1]) || !vector(frame[2])) return 1;
        const int rings[2][9] = {{0, 2, 4, 6, 9, 12, -1, -1, -1}, {0, 1, 2, 3, 4, 5, 6, 7, 8}};
        for (int ring : rings[rachis]) {
            if (ring < 0) continue;
            float3 vertex[6], middle;
            for (int side = 0; side < 6; ++side) {
                const float2 coord{rachis ? -2.0f : -1.0f, float(6 * ring + side)};
                vertex[side] = wgsl::stalk_vertex(coord, seat, {{frame[0], frame[1], frame[2]}}, scale, share, fruit, load).at;
                middle += vertex[side] * (1.0f / 6);
            }
            std::printf("%.9g %.9g %.9g %.9g\n", double(middle.x), double(middle.y), double(middle.z),
                        double(length(vertex[0] - middle)));
        }
    }
}
