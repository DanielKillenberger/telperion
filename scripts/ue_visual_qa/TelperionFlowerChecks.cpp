// The box a tree's flowers or shoots share: the card culls each of them and picks its detail level by it.
#include "TelperionCheckStage.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "StaticMeshResources.h"
#include "TelperionFFIWrappers.h"

namespace
{
    struct FFlowerBox
    {
        /** How far the stalk that stands out the farthest does, in cm of the world; 0 when all are inside. */
        double StalkOutsideCm = 0.0;
        double SmallestFlower = 1.0;
        double PadCm = 0.0;
        /** Where a flower at full size takes its coarsest level: that distance grows with this. */
        double CoarsestFromCm = 0.0;
        bool bRead = false;
    };

    FFlowerBox ReadFlowerBox(const UTelperionTreeComponent& Tree)
    {
        FFlowerBox Out;
        TelperionFoliageView Foliage{};
        TelperionOrganSeatView Seats{};
        TelperionStalkParams Stalks{};
        const float* Draws = nullptr;
        uint32 Count = 0u;
        const TelperionMesh* Core = Tree.GetTelperionMesh();
        const UStaticMesh* Mesh = Tree.GetFlowerInstancesComponent()->GetStaticMesh();
        if (!Core || !Mesh || telperion_mesh_foliage(Core, &Foliage) != TELPERION_OK ||
            telperion_mesh_organ_seats(Core, &Seats) != TELPERION_OK || telperion_mesh_stalk_params(Core, &Stalks) != TELPERION_OK ||
            telperion_mesh_organ_opening_draws(Core, &Draws, &Count) != TELPERION_OK || Count != Seats.organ_count)
        {
            return Out;
        }
        Out.PadCm = Mesh->GetPositiveBoundsExtension().GetMin();
        for (uint32 o = 0u; o < Seats.organ_count; ++o)
        {
            if (Draws[o] >= -1.5f && Draws[o] < -0.5f)
            {
                continue; // a shared stalk
            }
            const float* M = Foliage.instances[Foliage.leaf_count + o].transform;
            const double Scale = FVector(M[0], M[1], M[2]).Size();
            Out.SmallestFlower = FMath::Min(Out.SmallestFlower, Scale);
            Out.StalkOutsideCm = FMath::Max(Out.StalkOutsideCm, 100.0 * Stalks.pedicel_m * Seats.seats[4 * o + 3] - Scale * Out.PadCm);
        }
        const FStaticMeshRenderData* Data = Mesh->GetRenderData();
        Out.CoarsestFromCm = Mesh->GetBounds().BoxExtent.Size() / Data->ScreenSize[Data->LODResources.Num() - 1].Default;
        Out.bRead = true;
        return Out;
    }

    /**
     * How many pixels at 1080p a leaf or a conifer's shoot is off by, at the least and the most, where a coarser level begins.
     * Counts those levels.
     */
    FFloatInterval ShootStepPixels(const UTelperionTreeComponent& Tree, int32& OutLevels)
    {
        OutLevels = 0;
        FFloatInterval Out(TNumericLimits<float>::Max(), 0.0f);
        TelperionElementLodView Steps{};
        const TelperionMesh* Core = Tree.GetTelperionMesh();
        const UStaticMesh* Mesh = Tree.GetLeafInstancesComponent()->GetStaticMesh();
        if (!Core || !Mesh || telperion_mesh_leaf_element_lods(Core, &Steps) != TELPERION_OK)
        {
            return Out;
        }
        const FStaticMeshRenderData* Data = Mesh->GetRenderData();
        for (int32 l = 1; l < Data->LODResources.Num(); ++l)
        {
            const uint32 Indices = 3u * static_cast<uint32>(Data->LODResources[l].GetNumTriangles());
            for (uint32 k = 0u; k < Steps.level_count; ++k)
            {
                if (Steps.levels[k].index_count == Indices)
                {
                    ++OutLevels;
                    Out.Include(54000.0f * Steps.levels[k].deviation_m * Data->ScreenSize[l].Default /
                        static_cast<float>(Mesh->GetBounds().BoxExtent.Size()));
                }
            }
        }
        return Out;
    }
}

void CheckFlowerBounds(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry)
{
    // The two trees of light hang small buds on full stalks; a cherry's bud is as small as its stalk.
    for (const FTelperionSpecimen& Specimen : { Cherry, FTelperionSpecimen{ TEXT("telperion"), 7, 20 }, FTelperionSpecimen{ TEXT("laurelin"), 7, 20 } })
    {
        const FFlowerBox Box = ReadFlowerBox(*Stage.Plant(Specimen));
        Stage.Check(Box.bRead && Box.SmallestFlower < 0.1 && Box.StalkOutsideCm < 0.01, FString::Printf(
            TEXT("%s: with a bud 1/%.0f of a flower's size, no stalk leaves its flower's bounds (%.2f cm outside a pad of %.0f)"),
            *Specimen.Species, 1.0 / Box.SmallestFlower, FMath::Max(Box.StalkOutsideCm, 0.0), Box.PadCm));
        Stage.Clear();
    }

    // A hundredth of a floret more on each cluster is a tiny flower on a full stalk.
    UTelperionTreeComponent* Tree = Stage.Plant(Cherry);
    const FFlowerBox Before = ReadFlowerBox(*Tree);
    Tree->ChangeParameters({ { TEXT("/bloom/florets"), 2.01 } });
    const FFlowerBox Tiny = ReadFlowerBox(*Tree);
    Stage.Check(Before.bRead && Tiny.bRead && Tiny.PadCm > 2.0 * Before.PadCm && Tiny.StalkOutsideCm < 0.01 &&
            FMath::IsNearlyEqual(Tiny.CoarsestFromCm, Before.CoarsestFromCm, 0.001 * Before.CoarsestFromCm),
        FString::Printf(TEXT("  a floret 1/%.0f of that size pads them by %.0f cm, and flowers keep their detail (%.1f, before %.1f)"),
            1.0 / Tiny.SmallestFlower, Tiny.PadCm, Tiny.CoarsestFromCm, Before.CoarsestFromCm));
    Stage.Clear();
}

void CheckShootLevels(FTelperionCheckStage& Stage)
{
    for (const TCHAR* Species : { TEXT("scots-pine"), TEXT("norway-spruce") })
    {
        int32 Levels = 0;
        const FFloatInterval Pixels = ShootStepPixels(*Stage.Plant({ Species, 7, 12 }), Levels);
        Stage.Check(Levels > 2 && Pixels.Min > 0.9f && Pixels.Max < 1.1f, FString::Printf(
            TEXT("%s: a shoot changes its detail where the step is one pixel (%.2f to %.2f, %d steps)"),
            Species, Pixels.Min, Pixels.Max, Levels));
        Stage.Clear();
    }
    // A broad leaf's coarser levels cut its outline, which no mask puts back: seen, they are angular.
    for (const TCHAR* Species : { TEXT("european-beech"), TEXT("oregon-white-oak"), TEXT("japanese-maple") })
    {
        int32 Levels = 0;
        const FFloatInterval Pixels = ShootStepPixels(*Stage.Plant({ Species, 7, 8 }), Levels);
        Stage.Check(Levels > 0 && Pixels.Max < 1.1f, FString::Printf(
            TEXT("%s: a leaf keeps its outline to a pixel (%.2f at most, %d steps)"), Species, Pixels.Max, Levels));
        Stage.Clear();
    }
}
