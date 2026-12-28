#include "Components/CapsuleComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "EngineUtils.h"
#include "HAL/IConsoleManager.h"
#include "StaticMeshResources.h"
#include "TelperionCheckStage.h"
#include "TelperionCoords.h"

namespace
{
    const FStaticMeshRenderData* WoodOf(const UTelperionTreeComponent& Tree)
    {
        const UStaticMeshComponent* Wood = Tree.GetWoodStaticMeshComponent();
        return Wood && Wood->GetStaticMesh() ? Wood->GetStaticMesh()->GetRenderData() : nullptr;
    }

    /** The box of what a level draws. */
    FBox3f BoxOf(const FStaticMeshLODResources& Level)
    {
        FBox3f Out(ForceInit);
        const FIndexArrayView Indices = Level.IndexBuffer.GetArrayView();
        for (int32 i = 0; i < Indices.Num(); ++i)
        {
            Out += Level.VertexBuffers.PositionVertexBuffer.VertexPosition(Indices[i]);
        }
        return Out;
    }

    /** How near, from whatever side, wood is still drawn at a coarser level, at 90 degrees. */
    float NearestCoarseCm(const FStaticMeshRenderData& Wood)
    {
        const FPositionVertexBuffer& Finest = Wood.LODResources[0].VertexBuffers.PositionVertexBuffer;
        const FVector3f Middle(Wood.Bounds.Origin);
        float ReachCm = 0.0f, Nearest = TNumericLimits<float>::Max();
        for (uint32 v = 0u; v < Finest.GetNumVertices(); ++v)
        {
            ReachCm = FMath::Max(ReachCm, FVector3f::Distance(Finest.VertexPosition(v), Middle));
        }
        for (int32 l = 1; l < Wood.LODResources.Num(); ++l)
        {
            const float From = 16.0f / 9.0f * static_cast<float>(Wood.Bounds.SphereRadius) / Wood.ScreenSize[l].Default;
            Nearest = FMath::Min(Nearest, From - ReachCm);
        }
        return Nearest;
    }

    /** The most any coarser level's box stands off the finest one's, and how low every level reaches. */
    void Boxes(const FStaticMeshRenderData& Wood, float& OutGapCm, float& OutLowestCm)
    {
        const FBox3f Finest = BoxOf(Wood.LODResources[0]);
        OutGapCm = 0.0f;
        OutLowestCm = Finest.Min.Z;
        for (int32 l = 1; l < Wood.LODResources.Num(); ++l)
        {
            const FBox3f Level = BoxOf(Wood.LODResources[l]);
            OutGapCm = FMath::Max3(OutGapCm, (Level.Min - Finest.Min).GetAbsMax(), (Level.Max - Finest.Max).GetAbsMax());
            OutLowestCm = FMath::Max(OutLowestCm, Level.Min.Z);
        }
    }

    /** Edges with one triangle alone that run up from the saw: the wood is split open there. */
    int32 SplitsAbove(const FStaticMeshLODResources& Level, float SawCm)
    {
        const FPositionVertexBuffer& Positions = Level.VertexBuffers.PositionVertexBuffer;
        const FIndexArrayView Indices = Level.IndexBuffer.GetArrayView();
        TMap<TPair<FIntVector, FIntVector>, int32> Triangles;
        auto At = [&](int32 i)
        {
            const FVector3f P = Positions.VertexPosition(Indices[i]) * 100.0f;
            return FIntVector(FMath::RoundToInt(P.X), FMath::RoundToInt(P.Y), FMath::RoundToInt(P.Z));
        };
        for (int32 i = 0; i < Indices.Num(); ++i)
        {
            const FIntVector A = At(i), B = At(i % 3 == 2 ? i - 2 : i + 1);
            const bool bInOrder = A.Z != B.Z ? A.Z < B.Z : A.Y != B.Y ? A.Y < B.Y : A.X < B.X;
            ++Triangles.FindOrAdd(bInOrder ? MakeTuple(A, B) : MakeTuple(B, A));
        }
        int32 Out = 0;
        for (const auto& [Edge, Count] : Triangles)
        {
            Out += Count == 1 && Edge.Key.Z < 100.0f * (SawCm + 5.0f) && Edge.Value.Z - Edge.Key.Z > 500;
        }
        return Out;
    }

    /** Saws the trunk through low down, and returns what falls of it: the heaviest piece. */
    const UTelperionTreeComponent* Fell(UTelperionTreeComponent& Tree, float& OutSawCm)
    {
        for (uint32 i = 0u; i < telperion_wind_limb_count(Tree.GetWindSolver()); ++i)
        {
            TelperionLimbInfo Info{};
            float At[3]{}, Radius = 0.0f;
            if (telperion_wind_limb_info(Tree.GetWindSolver(), i, &Info) == TELPERION_OK && Info.is_trunk &&
                telperion_wind_limb_sample(Tree.GetWindSolver(), i, 0.13f, At, nullptr, &Radius) == TELPERION_OK)
            {
                const FVector Saw = TelperionCoords::PositionToUE(At);
                OutSawCm = static_cast<float>(Saw.Z);
                Tree.PruneAtPoint(Saw, FVector::ForwardVector);
                FinishBuilds(Tree);
                break;
            }
        }
        const ATelperionTreeActor* Out = nullptr;
        for (TActorIterator<ATelperionTreeActor> It(Tree.GetWorld()); It; ++It)
        {
            if (*It != Tree.GetOwner() && It->TreeComponent &&
                (!Out || It->PhysicsRoot->GetMass() > Out->PhysicsRoot->GetMass()))
            {
                Out = *It;
            }
        }
        return Out ? Out->TreeComponent.Get() : nullptr;
    }
}

/** Every level an old tree keeps for ray tracing costs card memory; one is enough. */
static void CheckWoodRayTracing(FTelperionCheckStage& Stage)
{
    IConsoleVariable* RayTracedShadows = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing.Shadows"));
    const int32 Before = RayTracedShadows->GetInt();
    RayTracedShadows->SetWithCurrentPriority(0);
    const UTelperionTreeComponent& Tree = *Stage.Plant({ TEXT("oregon-white-oak"), 7, 40 });
    const FStaticMeshRenderData* Wood = WoodOf(Tree);
    if (Stage.Check(Wood && Wood->LODResources.Num() > 2 && Wood->RayTracingProxy, TEXT("an old oak's wood is there for ray tracing")))
    {
        const int32 Finest = Wood->LODResources[0].GetNumTriangles(), Coarsest = Wood->LODResources.Last().GetNumTriangles();
        int32 Kept = 0;
        bool bBends = true;
        for (const FStaticMeshRayTracingProxyLOD& Level : Wood->RayTracingProxy->LODs)
        {
            // Without this the engine keeps the still shape even when wind in ray tracing is asked for.
            bBends &= Level.bBuffersInlined;
            for (const FStaticMeshSection& Section : *Level.Sections)
            {
                Kept += Section.NumTriangles;
            }
        }
        Stage.Check(Finest > 300000 && Wood->RayTracingProxy->LODs.Num() == 1 && Kept <= FMath::Max(300000, Coarsest), FString::Printf(
            TEXT("  in %d of %d levels, %d triangles where the finest has %d"),
            Wood->RayTracingProxy->LODs.Num(), Wood->LODResources.Num(), Kept, Finest));
        Stage.Check(bBends, TEXT("  and the engine may bend it with the wind"));
    }
    Stage.Clear();

    RayTracedShadows->SetWithCurrentPriority(1);
    const FStaticMeshRenderData* Shading = WoodOf(*Stage.Plant({ TEXT("oregon-white-oak"), 7, 40 }));
    Stage.Check(Shading && Shading->RayTracingProxy && Shading->RayTracingProxy->LODs.Num() == Shading->LODResources.Num(),
        TEXT("  in every level where rays cast the shadows"));
    RayTracedShadows->SetWithCurrentPriority(Before);
    Stage.Clear();
}

void CheckWoodLevels(FTelperionCheckStage& Stage)
{
    CheckWoodRayTracing(Stage);
    for (const TCHAR* Species : { TEXT("oregon-white-oak"), TEXT("norway-spruce") })
    {
        UTelperionTreeComponent& Tree = *Stage.Plant({ Species, 7, 20 });
        const FStaticMeshRenderData* Wood = WoodOf(Tree);
        if (!Stage.Check(Wood && Wood->LODResources.Num() > 2, FString::Printf(TEXT("%s has coarser wood"), Species)))
        {
            Stage.Clear();
            continue;
        }
        // The finest of them is off by 3.5 mm, two pixels from 168 cm.
        const float Near = NearestCoarseCm(*Wood);
        Stage.Check(Near > 160.0f, FString::Printf(TEXT("  none is drawn nearer than %.0f cm, from above either"), Near));
        float SawCm = 0.0f, Gap = TNumericLimits<float>::Max(), Lowest = Gap;
        const UTelperionTreeComponent* Fallen = Fell(Tree, SawCm);
        const FStaticMeshRenderData* Piece = Fallen ? WoodOf(*Fallen) : nullptr;
        if (Piece)
        {
            Boxes(*Piece, Gap, Lowest);
        }
        Stage.Check(Lowest < SawCm + 5.0f,
            FString::Printf(TEXT("  felled, every level starts at the saw (%.1f cm above it)"), Lowest - SawCm));
        int32 Splits = Piece ? 0 : 1;
        for (int32 l = 0; Piece && l < Piece->LODResources.Num(); ++l)
        {
            Splits += SplitsAbove(Piece->LODResources[l], SawCm);
        }
        Stage.Check(Splits == 0, FString::Printf(TEXT("  and is closed all round there (%d open edges)"), Splits));
        // The coarsest is off by 9 cm.
        Stage.Check(Piece && Piece->LODResources.Num() > 2 && Gap < 10.0f,
            FString::Printf(TEXT("  and reaches every tip (%.1f cm off)"), Gap));
        Stage.Clear();
    }
}
