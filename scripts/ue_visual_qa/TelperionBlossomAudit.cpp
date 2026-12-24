#include "TelperionBlossomAudit.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Materials/MaterialInterface.h"
#include "StaticMeshResources.h"
#include "TelperionTreeComponent.h"

#define TELPERION_STALK_USH_PATH "../../../Plugins/Telperion/Shaders/Private/TelperionStalk.ush"
#include "hlsl_vectors.h"

namespace
{
    constexpr float CellCm = 1.0f;

    FIntVector CellOf(const FVector3f& P)
    {
        return FIntVector(FMath::FloorToInt32(P.X / CellCm), FMath::FloorToInt32(P.Y / CellCm), FMath::FloorToInt32(P.Z / CellCm));
    }

    /** Tree space, where TelperionStalk.ush works: metres, Y up. */
    hlsl::float3 ToTree(const FVector& V, double Scale = 1.0)
    {
        const FVector S = V * Scale;
        return hlsl::TelperionStalkFromUE({ float(S.X), float(S.Y), float(S.Z) });
    }

    struct FMesh
    {
        TArray<FVector3f> Positions;
        TArray<FVector2f> UVs;
        TArray<uint32> Indices;

        FMesh(const UStaticMesh* Mesh, int32 Lod)
        {
            const FStaticMeshRenderData* Data = Mesh ? Mesh->GetRenderData() : nullptr;
            if (!Data || !Data->LODResources.IsValidIndex(Lod))
            {
                return;
            }
            const FStaticMeshLODResources& Level = Data->LODResources[Lod];
            for (int32 v = 0; v < Level.GetNumVertices(); ++v)
            {
                Positions.Add(Level.VertexBuffers.PositionVertexBuffer.VertexPosition(v));
                UVs.Add(Level.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(v, 0));
            }
            const FIndexArrayView View = Level.IndexBuffer.GetArrayView();
            for (int32 i = 0; i < View.Num(); ++i)
            {
                Indices.Add(View[i]);
            }
        }

        bool IsStalk(uint32 Vertex) const { return UVs[Vertex].X < -0.5f; }
    };

    /**
     * What can hold a flower, in pieces: the wood is piece 0, then each inflorescence's rachis. The flowers
     * come after them. They are in the cells only where stalks fork, and so hold each other: 66,000 of them
     * would meet in every one.
     */
    struct FPieces
    {
        TArray<FVector3f> Points;
        TArray<int32> PointPiece;
        TArray<uint32> Triangles;
        TArray<TArray<int32>> PiecePoints;
        TMap<FIntVector, TArray<int32>> PointCells;
        TMap<FIntVector, TArray<int32>> TriangleCells;
        /** Whether the wood carries the piece, by itself or through others. */
        TArray<bool> Held;
        bool bInCells = true;

        int32 NewPiece()
        {
            Held.Add(false);
            return PiecePoints.AddDefaulted();
        }

        int32 AddPoint(const FVector3f& P, int32 Piece)
        {
            const int32 Index = Points.Add(P);
            PointPiece.Add(Piece);
            PiecePoints[Piece].Add(Index);
            if (bInCells)
            {
                PointCells.FindOrAdd(CellOf(P)).Add(Index);
            }
            return Index;
        }

        void AddTriangle(uint32 A, uint32 B, uint32 C)
        {
            if (!bInCells)
            {
                return;
            }
            const int32 First = Triangles.Num();
            Triangles.Append({ A, B, C });
            FBox3f Box(ForceInit);
            Box += Points[A];
            Box += Points[B];
            Box += Points[C];
            const FIntVector Low = CellOf(Box.Min), High = CellOf(Box.Max);
            for (int32 x = Low.X; x <= High.X; ++x)
                for (int32 y = Low.Y; y <= High.Y; ++y)
                    for (int32 z = Low.Z; z <= High.Z; ++z)
                        TriangleCells.FindOrAdd(FIntVector(x, y, z)).Add(First);
        }

        float Distance(const FVector3f& P, int32 Triangle) const
        {
            const FVector Q(P);
            return float(FVector::Dist(Q, FMath::ClosestPointOnTriangleToPoint(Q, FVector(Points[Triangles[Triangle]]),
                FVector(Points[Triangles[Triangle + 1]]), FVector(Points[Triangles[Triangle + 2]]))));
        }

        /** Whether one of the piece's points comes within `TouchCm` of a piece the wood carries. */
        bool Touches(int32 Piece, float TouchCm) const
        {
            for (int32 Point : PiecePoints[Piece])
            {
                const FVector3f& P = Points[Point];
                for (int32 c = 0; c < 27; ++c)
                {
                    const FIntVector Cell = CellOf(P) + FIntVector(c % 3 - 1, c / 3 % 3 - 1, c / 9 - 1);
                    const TArray<int32>* Near = PointCells.Find(Cell);
                    if (Near && Near->ContainsByPredicate([&](int32 Q)
                        { return Held[PointPiece[Q]] && FVector3f::Dist(P, Points[Q]) < TouchCm; }))
                    {
                        return true;
                    }
                    Near = TriangleCells.Find(Cell);
                    if (Near && Near->ContainsByPredicate([&](int32 T)
                        { return Held[PointPiece[Triangles[T]]] && Distance(P, T) < TouchCm; }))
                    {
                        return true;
                    }
                }
            }
            return false;
        }

        /** Marks what the wood carries from `First` on, also what hangs on another of them. Returns how many are left. */
        int32 Hold(int32 First, float TouchCm)
        {
            int32 Loose = Held.Num() - First, Before = 0;
            do
            {
                Before = Loose;
                for (int32 Piece = First; Piece < Held.Num(); ++Piece)
                {
                    if (!Held[Piece] && Touches(Piece, TouchCm))
                    {
                        Held[Piece] = true;
                        --Loose;
                    }
                }
            } while (bInCells && Loose < Before);
            return Loose;
        }
    };

    /** One instance as FlowerPoseHlsl lays it (TelperionDefaultMaterials.cpp), fully open. */
    void AddInstance(FPieces& Out, const FMesh& Mesh, const FTransform& At, const float* Data,
        const FLinearColor& Stalk, bool bStalks)
    {
        const int32 Piece = Out.NewPiece();
        const FVector Eye = At.GetLocation() + FVector(1000.0, 400.0, -300.0);
        TArray<int32> Points;
        Points.Init(INDEX_NONE, Mesh.Positions.Num());
        for (int32 v = 0; v < Mesh.Positions.Num(); ++v)
        {
            // Without its stalks a flower is its element as it lies in the mesh, the stalks folded on its base.
            if (bStalks && !Mesh.IsStalk(v))
            {
                continue; // a flower hangs on its stalk: that its petals brush the wood does not hold it
            }
            if (!bStalks)
            {
                Points[v] = Out.AddPoint(FVector3f(At.TransformPosition(FVector(Mesh.Positions[v]))), Piece);
            }
            else
            {
                const hlsl::FTelperionStalk Laid = hlsl::TelperionStalkVertex({ Mesh.UVs[v].X, Mesh.UVs[v].Y },
                    ToTree(At.GetLocation(), 0.01), ToTree(-At.GetUnitAxis(EAxis::Y)), ToTree(At.GetUnitAxis(EAxis::Z)),
                    ToTree(At.GetUnitAxis(EAxis::X)), Data[7], Data[6], { Stalk.R, Stalk.G, Stalk.B, Stalk.A }, ToTree(Eye, 0.01));
                const hlsl::float3 P = hlsl::TelperionStalkToUE(Laid.At) * 100.0f;
                Points[v] = Out.AddPoint(FVector3f(P.x, P.y, P.z), Piece);
            }
        }
        // The petals are many and touch by their vertices; a stalk is thin, so its sides count too.
        for (int32 i = 0; bStalks && i + 2 < Mesh.Indices.Num(); i += 3)
        {
            if (Mesh.IsStalk(Mesh.Indices[i]))
            {
                Out.AddTriangle(Points[Mesh.Indices[i]], Points[Mesh.Indices[i + 1]], Points[Mesh.Indices[i + 2]]);
            }
        }
    }

    void AddInstances(FPieces& Out, const UInstancedStaticMeshComponent* Component, int32 Lod, const FLinearColor& Stalk, bool bStalks)
    {
        if (!Component)
        {
            return;
        }
        const FMesh Mesh(Component->GetStaticMesh(), Lod);
        for (int32 i = 0; i < Component->GetInstanceCount(); ++i)
        {
            FTransform At;
            Component->GetInstanceTransform(i, At, false);
            AddInstance(Out, Mesh, At, &Component->PerInstanceSMCustomData[i * Component->NumCustomDataFloats], Stalk, bStalks);
        }
    }
}

FTelperionBlossomCount AuditBlossoms(const UTelperionTreeComponent& Tree, int32 FlowerLod, bool bStalks, float TouchCm)
{
    FTelperionBlossomCount Out;
    const UInstancedStaticMeshComponent* Flowers = Tree.GetFlowerInstancesComponent();
    const UStaticMeshComponent* Wood = Tree.GetWoodStaticMeshComponent();
    FLinearColor Stalk;
    if (!Flowers || !Wood || !Flowers->GetMaterial(0) || Flowers->NumCustomDataFloats != 8 ||
        !Flowers->GetMaterial(0)->GetVectorParameterValue(FMaterialParameterInfo(TEXT("FlowerStalkParams")), Stalk))
    {
        return Out;
    }
    FPieces Pieces;
    const FMesh Trunk(Wood->GetStaticMesh(), 0);
    Pieces.Held[Pieces.NewPiece()] = true;
    for (const FVector3f& P : Trunk.Positions)
    {
        Pieces.AddPoint(P, 0);
    }
    for (int32 i = 0; i + 2 < Trunk.Indices.Num(); i += 3)
    {
        Pieces.AddTriangle(Trunk.Indices[i], Trunk.Indices[i + 1], Trunk.Indices[i + 2]);
    }
    if (bStalks)
    {
        AddInstances(Pieces, Tree.GetRachisInstancesComponent(), 0, Stalk, true);
    }
    const int32 FirstFlower = Pieces.Held.Num();
    Pieces.Hold(1, TouchCm);
    // A flower's [7] is above 0 where its stalk may stand on another's.
    Pieces.bInCells = bStalks && Flowers->GetInstanceCount() > 0 && Flowers->PerInstanceSMCustomData[7] > 0.0f;
    AddInstances(Pieces, Flowers, FlowerLod, Stalk, bStalks);

    Out.Flowers = Pieces.Held.Num() - FirstFlower;
    Out.Loose = Pieces.Hold(FirstFlower, TouchCm);
    return Out;
}
