#pragma once

// The part of HLSL that TelperionStalk.ush is written in, so C++ can run it:
// stalk_parity.cpp here, and the blossom audit in scripts/ue_visual_qa.
#include <algorithm>
#include <cmath>

namespace hlsl {
struct float2 {
    float x = 0, y = 0;
};
struct float3 {
    float x = 0, y = 0, z = 0;
    float3() = default;
    float3(float a, float b, float c) : x(a), y(b), z(c) {}
    float3 operator+(float3 o) const { return {x + o.x, y + o.y, z + o.z}; }
    float3 operator-(float3 o) const { return {x - o.x, y - o.y, z - o.z}; }
    float3 operator*(float s) const { return {x * s, y * s, z * s}; }
    void operator+=(float3 o) { *this = *this + o; }
};
struct float4 {
    float x = 0, y = 0, z = 0, w = 0;
    float3 xyz() const { return {x, y, z}; }
    float2 zw() const { return {z, w}; }
};
inline float3 operator*(float s, float3 v) { return v * s; }
inline float dot(float3 a, float3 b) { return a.x * b.x + a.y * b.y + a.z * b.z; }
inline float length(float3 v) { return std::sqrt(dot(v, v)); }
inline float3 normalize(float3 v) { return v * (1.0f / length(v)); }
inline float3 abs(float3 v) { return {std::fabs(v.x), std::fabs(v.y), std::fabs(v.z)}; }
inline float3 cross(float3 a, float3 b) {
    return {a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x};
}
inline float smoothstep(float low, float high, float x) {
    const float t = std::min(std::max((x - low) / (high - low), 0.0f), 1.0f);
    return t * t * (3.0f - 2.0f * t);
}
using std::abs;
using std::cos;
using std::max;
using std::min;
using std::sin;
using std::sqrt;

#include TELPERION_STALK_USH_PATH
} // namespace hlsl
