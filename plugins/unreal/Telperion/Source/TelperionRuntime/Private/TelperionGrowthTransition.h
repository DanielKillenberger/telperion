#pragma once

#include "TelperionCoords.h"
#include "TelperionFFIWrappers.h"

// Lives only across a consecutive-year mesh swap. Never snapshot the ISM:
// it can still contain the prior transition's invisible shedding instances.
struct FTelperionGrowthTransition
{
    struct FLeaf
    {
        FTransform Transform;
        uint32 Limb;
        float Sky;
        float Axis;
    };

    TMap<uint64, FLeaf> Previous;
    TelperionFoliageGrowthView Current{};

    static float AxisOf(const TelperionFoliageInstance& Inst)
    {
        if ((Inst.organ_flag & TELPERION_ORGAN_WITHERED_BIT) != 0) return -1.f;
        // The leaf's draw off the place of its petiole, as `Reference::turn` in
        // the core takes it, here from 0 to 1.
        const float* At = Inst.transform + 12;
        return FMath::Frac(12.9898f * At[0] + 78.233f * At[1] + 37.719f * At[2]);
    }

    bool Prepare(const TelperionMesh* Old, const TelperionMesh* Next)
    {
        TelperionFoliageView Leaves{};
        TelperionFoliageAttributesView Attrs{};
        TelperionFoliageGrowthView Growth{};
        if (telperion_mesh_foliage(Old, &Leaves) != TELPERION_OK ||
            telperion_mesh_foliage_attributes(Old, &Attrs) != TELPERION_OK ||
            telperion_mesh_foliage_growth(Old, &Growth) != TELPERION_OK ||
            telperion_mesh_foliage_growth(Next, &Current) != TELPERION_OK ||
            Growth.leaf_count != Leaves.leaf_count)
        {
            return false;
        }
        Previous.Reserve(Leaves.leaf_count);
        for (uint32 i = 0; i < Leaves.leaf_count; ++i)
        {
            const auto& Inst = Leaves.instances[i];
            Previous.Add(Growth.keys[i], FLeaf{TelperionCoords::MatrixToUETransform(Inst.transform),
                Inst.limb_id, Attrs.sky_visibility[i], AxisOf(Inst)});
        }
        return true;
    }

    static void Pack(TArray<float>& Data, const FLeaf& Leaf, float Cohort, const FVector& Shift)
    {
        const FVector P = Leaf.Transform.GetLocation();
        Data.Append({float(Leaf.Limb), float(P.X), float(P.Y), float(P.Z), Leaf.Sky, Leaf.Axis,
            Cohort, float(Shift.X), float(Shift.Y), float(Shift.Z)});
    }

    void Match(TArray<float>& Data, uint32 Index, const FLeaf& Leaf)
    {
        FLeaf Old;
        const bool bRetain = Previous.RemoveAndCopyValue(Current.keys[Index], Old)
            && !Current.is_new_flush[Index];
        const FVector Start = bRetain ? Old.Transform.GetLocation()
            : TelperionCoords::PositionToUE(Current.bud_origins + 3 * Index);
        const float Cohort = bRetain ? 0.f : FMath::Lerp(0.05f, 1.f, Current.emergence_order[Index]);
        Pack(Data, Leaf, Cohort, Start - Leaf.Transform.GetLocation());
    }

    void Shed(TArray<FTransform>& Transforms, TArray<float>& Data, uint32 PoseCount)
    {
        for (auto& Pair : Previous)
        {
            FLeaf& Leaf = Pair.Value;
            Leaf.Limb = FMath::Min(Leaf.Limb, FMath::Max(PoseCount, 1u) - 1u);
            const float Order = float(GetTypeHash(Pair.Key) >> 8) / 16777215.f;
            Transforms.Add(Leaf.Transform);
            Pack(Data, Leaf, -FMath::Lerp(0.05f, 1.f, Order), FVector::ZeroVector);
        }
    }
};
