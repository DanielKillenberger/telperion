#pragma once

// No Unreal types: crates/telperion-ffi/tests/ffi_smoke.cpp compiles this too.
#include <algorithm>

/**
 * How far a flower's own stalk reaches from its base, in the flower mesh's metres.
 * A bud is small and so is what has emerged of its stalk, so a bud at a five-hundredth
 * of its size reaches no farther here than an open flower does.
 */
inline float TelperionStalkReach(float PedicelM, float EmergedShare, float FlowerScale)
{
    return PedicelM * EmergedShare / std::max(FlowerScale, 1e-4f);
}
