// A flower's coarsest level, and the mesh a tree draws while it has no petals to show.
#include "TelperionCheckStage.h"

#include "Algo/Transform.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Materials/MaterialInterface.h"
#include "StaticMeshResources.h"

namespace
{
    /** What the card moves for one flower of a level, told apart by the surface coordinate. */
    struct FCorners
    {
        int32 All = 0;
        int32 Petals = 0;
        int32 PetalTriangles = 0;
        double PetalCm2 = 0.0;
    };

    FCorners CornersOf(const UStaticMesh& Mesh, int32 Level)
    {
        FCorners Out;
        const FStaticMeshLODResources& Lod = Mesh.GetRenderData()->LODResources[Level];
        const FPositionVertexBuffer& At = Lod.VertexBuffers.PositionVertexBuffer;
        TSet<uint32> Named, Petals;
        for (int32 t = 0; t < Lod.GetNumTriangles(); ++t)
        {
            const uint32 Tri[3] = { Lod.IndexBuffer.GetIndex(3 * t), Lod.IndexBuffer.GetIndex(3 * t + 1), Lod.IndexBuffer.GetIndex(3 * t + 2) };
            const float Kind = Lod.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(Tri[0], 0).X;
            Named.Append(MakeArrayView(Tri));
            if (Kind > -0.5f && Kind < 1.5f)
            {
                Petals.Append(MakeArrayView(Tri));
                ++Out.PetalTriangles;
                const FVector3f A = At.VertexPosition(Tri[0]);
                Out.PetalCm2 += 0.5 * FVector3f::CrossProduct(At.VertexPosition(Tri[1]) - A, At.VertexPosition(Tri[2]) - A).Size();
            }
        }
        Out.All = Named.Num();
        Out.Petals = Petals.Num();
        return Out;
    }

    const UStaticMesh* MeshOf(const UTelperionTreeComponent& Tree)
    {
        return Tree.GetFlowerInstancesComponent()->GetStaticMesh();
    }

    FCorners FarCornersOf(const UStaticMesh& Mesh)
    {
        return CornersOf(Mesh, Mesh.GetNumLODs() - 1);
    }

    /** Whether the material may draw a petal today (FTelperionFruit::Form). It keeps what it was last told while the
     *  tree shows no flower and no fruit. */
    bool PetalsCanShow(const UTelperionTreeComponent& Tree)
    {
        FLinearColor Form(0.0f, 0.0f, 1.0f, 0.0f);
        Tree.GetFlowerInstancesComponent()->GetMaterial(0)->GetVectorParameterValue(FMaterialParameterInfo(TEXT("FruitForm")), Form);
        return Form.B > 0.5f && Tree.GetFlowerInstancesComponent()->IsVisible();
    }

    UTelperionTreeComponent* PlantWith(FTelperionCheckStage& Stage, const FTelperionSpecimen& Specimen, const TMap<FString, double>& Rows)
    {
        UTelperionTreeComponent* Tree = Stage.Plant(Specimen);
        if (Rows.Num() > 0)
        {
            Tree->ChangeParameters(Rows);
            FinishBuilds(*Tree);
        }
        return Tree;
    }

    const TMap<FString, double> Fruiting{ { TEXT("/bloom/fruitSet"), 0.8 }, { TEXT("/bloom/ovaryExpansion"), 0.5 },
        { TEXT("/bloom/fruitRipening"), 0.2 }, { TEXT("/bloom/fruitHang"), 0.08 } };

    void CheckForms(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry)
    {
        const UStaticMesh& Mesh = *MeshOf(*Stage.Plant(Cherry));
        const FCorners Plain = FarCornersOf(Mesh);
        Stage.Check(Plain.PetalTriangles == 5 && Plain.Petals == 11 && Plain.All == 17, FString::Printf(
            TEXT("a far cherry flower is five petals of one triangle from one foot, on a flat stalk (%d triangles, %d corners of %d)"),
            Plain.PetalTriangles, Plain.Petals, Plain.All));
        // Flat, a petal covers as much with less surface than the finest level's curved one.
        const double Share = Plain.PetalCm2 / CornersOf(Mesh, 0).PetalCm2;
        Stage.Check(Share > 0.8 && Share < 1.0, FString::Printf(TEXT("  they have %.2f of the finest level's petal surface"), Share));
        Stage.Clear();

        const FCorners Tenth = FarCornersOf(*MeshOf(*PlantWith(Stage, Cherry, { { TEXT("/bloom/petals"), 10.0 } })));
        Stage.Check(Tenth.PetalTriangles == 10 && Tenth.Petals == 21, FString::Printf(
            TEXT("  with ten petals it is ten (%d triangles, %d corners)"), Tenth.PetalTriangles, Tenth.Petals));
        Stage.Clear();

        const FCorners Tube = FarCornersOf(*MeshOf(*PlantWith(Stage, Cherry, { { TEXT("/bloom/corollaFusion"), 0.4 } })));
        Stage.Check(Tube.PetalTriangles > 40, FString::Printf(
            TEXT("  petals grown together into a tube stay as the core draws them (%d triangles)"), Tube.PetalTriangles));
        Stage.Clear();

        const FCorners Whole = FarCornersOf(*MeshOf(*PlantWith(Stage, Cherry,
            { { TEXT("/bloom/corollaFusion"), 1.0 }, { TEXT("/bloom/stamens"), 0.0 } })));
        Stage.Check(Whole.PetalTriangles > 10, FString::Printf(
            TEXT("  so does a corolla that is all tube, without a stamen (%d triangles)"), Whole.PetalTriangles));
        Stage.Clear();

        const FCorners Brush = FarCornersOf(*MeshOf(*PlantWith(Stage, Cherry,
            { { TEXT("/bloom/stamens"), 60.0 }, { TEXT("/bloom/stamenLength"), 0.04 } })));
        Stage.Check(Brush.PetalTriangles > 5 && Brush.Petals > 11, FString::Printf(
            TEXT("  a flower that is mostly stamens keeps them (%d triangles)"), Brush.PetalTriangles));
        Stage.Clear();
    }

    /** Takes a fruiting tree through a year, and asks each day which mesh it draws. */
    void CheckYear(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry)
    {
        UTelperionTreeComponent* Tree = PlantWith(Stage, Cherry, Fruiting);
        TArray<const UStaticMesh*> Meshes;
        int32 Changes = 0, Missing = 0, DaysWithout = 0;
        constexpr int32 Days = 365;
        for (int32 d = 0; d < Days; ++d)
        {
            const UStaticMesh* Before = MeshOf(*Tree);
            Tree->SetSeason(static_cast<float>(d) / Days);
            Stage.Frame();
            const UStaticMesh* Now = MeshOf(*Tree);
            Meshes.AddUnique(Now);
            Changes += d > 0 && Now != Before ? 1 : 0;
            const bool bPetals = CornersOf(*Now, 0).PetalTriangles > 0;
            Missing += PetalsCanShow(*Tree) && !bPetals ? 1 : 0;
            DaysWithout += bPetals ? 0 : 1;
        }
        Stage.Check(Missing == 0 && Changes == 2 && DaysWithout > Days / 2, FString::Printf(
            TEXT("a cherry with fruit draws a mesh without petals for %d days of %d and never while one can show (%d days short, %d changes)"),
            DaysWithout, Days, Missing, Changes));
        if (Stage.Check(Meshes.Num() == 2, FString::Printf(TEXT("  it has two meshes (%d)"), Meshes.Num())))
        {
            const bool bFirst = CornersOf(*Meshes[0], 0).PetalTriangles > 0;
            const UStaticMesh& Whole = *Meshes[bFirst ? 0 : 1];
            const UStaticMesh& Bare = *Meshes[bFirst ? 1 : 0];
            bool bSame = Whole.GetNumLODs() == Bare.GetNumLODs() && Whole.GetBounds().BoxExtent == Bare.GetBounds().BoxExtent;
            for (int32 l = 0; bSame && l < Whole.GetNumLODs(); ++l)
            {
                bSame = Whole.GetRenderData()->ScreenSize[l].Default == Bare.GetRenderData()->ScreenSize[l].Default;
            }
            const FCorners Far = FarCornersOf(Whole), Left = FarCornersOf(Bare);
            Stage.Check(bSame && Far.All == 25 && Left.All == 14, FString::Printf(
                TEXT("  both have the same box and levels; far off a flower has %d corners, without petals %d"), Far.All, Left.All));
        }
        Stage.Clear();

        TMap<FString, double> AllYear = Fruiting;
        AllYear.Add(TEXT("/bloom/lasts"), 1.0);
        UTelperionTreeComponent* Always = PlantWith(Stage, Cherry, AllYear);
        int32 Without = 0;
        for (int32 d = 0; d < 52; ++d)
        {
            Always->SetSeason(static_cast<float>(d) / 52.0f);
            Stage.Frame();
            Without += CornersOf(*MeshOf(*Always), 0).PetalTriangles > 0 ? 0 : 1;
        }
        Stage.Check(Without == 0, FString::Printf(TEXT("  one that flowers all year keeps its petals all year (%d weeks without)"), Without));
        Stage.Clear();
    }

    /** Sets every tree to `Season` for some frames, and counts how many change their mesh in one. */
    void CheckTurn(FTelperionCheckStage& Stage, const TArray<UTelperionTreeComponent*>& Trees, float Season, const TCHAR* What)
    {
        int32 Most = 0, All = 0;
        for (int32 f = 0; f < 8; ++f)
        {
            int32 Changed = 0;
            for (UTelperionTreeComponent* Tree : Trees)
            {
                const UStaticMesh* Before = MeshOf(*Tree);
                Tree->SetSeason(Season);
                Changed += MeshOf(*Tree) != Before ? 1 : 0;
            }
            TArray<const UStaticMesh*> Before;
            Algo::Transform(Trees, Before, [](const UTelperionTreeComponent* Tree) { return MeshOf(*Tree); });
            Stage.Frame();
            for (int32 i = 0; i < Trees.Num(); ++i)
            {
                Changed += MeshOf(*Trees[i]) != Before[i] ? 1 : 0;
            }
            Most = FMath::Max(Most, Changed);
            All += Changed;
        }
        Stage.Check(Most == 1 && All == Trees.Num(), FString::Printf(
            TEXT("%s change their mesh one a frame (%d at most, %d in all)"), What, Most, All));
    }

    /** Several trees that are all past their bloom at once. */
    void CheckTurns(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry)
    {
        TArray<UTelperionTreeComponent*> Trees;
        for (int32 i = 0; i < 4; ++i)
        {
            Trees.Add(PlantWith(Stage, { Cherry.Species, Cherry.Seed + i, Cherry.Age }, Fruiting));
        }
        CheckTurn(Stage, Trees, 0.5f, TEXT("four trees past their bloom"));
        CheckTurn(Stage, Trees, 0.0f, TEXT("  the same four set back into bloom at once"));
        CheckTurn(Stage, Trees, 0.5f, TEXT("  and out of it again"));
        // Half a year back a day at a time, so past the end of the bloom from the other side.
        int32 Short = 0;
        for (int32 d = 182; d >= 0; --d)
        {
            for (UTelperionTreeComponent* Tree : Trees)
            {
                Tree->SetSeason(d / 365.0f);
            }
            Stage.Frame();
            for (const UTelperionTreeComponent* Tree : Trees)
            {
                Short += PetalsCanShow(*Tree) && CornersOf(*MeshOf(*Tree), 0).PetalTriangles == 0 ? 1 : 0;
            }
        }
        Stage.Check(Short == 0, FString::Printf(TEXT("  a season that runs backwards never waits for their petals (%d times short)"), Short));
        Stage.Clear();
    }
}

void CheckFarFlowers(FTelperionCheckStage& Stage, const FTelperionSpecimen& Cherry)
{
    CheckForms(Stage, Cherry);
    CheckYear(Stage, Cherry);
    CheckTurns(Stage, Cherry);
}
