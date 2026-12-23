#pragma once

// No Unreal types: crates/telperion-ffi/tests/ffi_smoke.cpp compiles this too.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <vector>

/** Marks the cells of a square grid whose centres a triangle covers. */
inline void TelperionCover(const float (&X)[3], const float (&Y)[3], int Cells, std::vector<uint8_t>& Hit)
{
    const float Area = (X[1] - X[0]) * (Y[2] - Y[0]) - (X[2] - X[0]) * (Y[1] - Y[0]);
    if (std::fabs(Area) < 1e-9f)
    {
        return;
    }
    const auto Cell = [Cells](float V) { return std::clamp(static_cast<int>(V), 0, Cells - 1); };
    const int Right = Cell(std::max({ X[0], X[1], X[2] })), Top = Cell(std::max({ Y[0], Y[1], Y[2] }));
    for (int y = Cell(std::min({ Y[0], Y[1], Y[2] })); y <= Top; ++y)
    {
        for (int x = Cell(std::min({ X[0], X[1], X[2] })); x <= Right; ++x)
        {
            bool bIn = true;
            for (int a = 0; a < 3 && bIn; ++a)
            {
                const int b = (a + 1) % 3;
                bIn = ((X[b] - X[a]) * (y + 0.5f - Y[a]) - (Y[b] - Y[a]) * (x + 0.5f - X[a])) * Area >= 0.0f;
            }
            Hit[y * Cells + x] |= bIn;
        }
    }
}

/**
 * The area a flower covers on average, seen from everywhere, in the square of its positions'
 * unit. Its stalk is left out: the material lays it, and here it stands folded at the base.
 */
inline float TelperionMeanSilhouette(const float* Positions, const float* UVs, const uint32_t* Indices, uint32_t IndexCount)
{
    constexpr int Cells = 128, Views = 48;
    float Reach = 0.0f;
    for (uint32_t i = 0u; i < IndexCount; ++i)
    {
        const float* P = Positions + 3u * Indices[i];
        Reach = std::max(Reach, std::sqrt(P[0] * P[0] + P[1] * P[1] + P[2] * P[2]));
    }
    if (!(Reach > 0.0f))
    {
        return 0.0f;
    }
    size_t Covered = 0u;
    std::vector<uint8_t> Hit(Cells * Cells);
    for (int View = 0; View < Views; ++View)
    {
        // Directions evenly over the sphere, each with two axes across it.
        const float Z = 1.0f - (2.0f * View + 1.0f) / Views, Turn = 2.3999632f * View;
        const float C = std::cos(Turn), S = std::sin(Turn), Across = std::sqrt(1.0f - Z * Z);
        const float U[3] = { -S, C, 0.0f }, V[3] = { -Z * C, -Z * S, Across };
        std::fill(Hit.begin(), Hit.end(), uint8_t(0));
        for (uint32_t i = 0u; i + 2u < IndexCount; i += 3u)
        {
            if (UVs[2u * Indices[i]] < 0.0f)
            {
                continue;
            }
            float X[3], Y[3];
            for (uint32_t c = 0u; c < 3u; ++c)
            {
                const float* P = Positions + 3u * Indices[i + c];
                X[c] = ((P[0] * U[0] + P[1] * U[1] + P[2] * U[2]) / Reach + 1.0f) * 0.5f * Cells;
                Y[c] = ((P[0] * V[0] + P[1] * V[1] + P[2] * V[2]) / Reach + 1.0f) * 0.5f * Cells;
            }
            TelperionCover(X, Y, Cells, Hit);
        }
        Covered += std::count(Hit.begin(), Hit.end(), uint8_t(1));
    }
    const float Side = 2.0f * Reach / Cells;
    return static_cast<float>(Covered) / Views * Side * Side;
}
