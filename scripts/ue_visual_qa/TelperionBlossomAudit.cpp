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
    constexpr float CellCm = 2.0f;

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

    /** Everything drawn, in pieces: the wood is piece 0, then each inflorescence's rachis, then each flower. */
    struct FPieces
    {
        TArray<FVector3f> Points;
        TArray<int32> PointPiece;
        TArray<uint32> Triangles;
        TArray<TArray<int32>> PiecePoints;
        TMap<FIntVector, TArray<int32>> PointCells;
        TMap<FIntVector, TArray<int32>> TriangleCells;

        int32 NewPiece() { return PiecePoints.AddDefaulted(); }

        int32 AddPoint(const FVector3f& P, int32 Piece)
        {
            const int32 Index = Points.Add(P);
            PointPiece.Add(Piece);
            PiecePoints[Piece].Add(Index);
            PointCells.FindOrAdd(CellOf(P)).Add(Index);
            return Index;
        }

        void AddTriangle(uint32 A, uint32 B, uint32 C)
        {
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

        /** Joins `Piece` to every piece one of its points comes within `TouchCm` of. */
        void JoinNeighbours(int32 Piece, float TouchCm, TArray<TArray<int32>>& Joined) const
        {
            auto Join = [&](int32 Other, auto&& Near)
            {
                if (Other != Piece && !Joined[Piece].Contains(Other) && Near())
                {
                    Joined[Piece].Add(Other);
                    Joined[Other].Add(Piece);
                }
            };
            for (int32 Point : PiecePoints[Piece])
            {
                const FVector3f& P = Points[Point];
                for (int32 c = 0; c < 27; ++c)
                {
                    const FIntVector Cell = CellOf(P) + FIntVector(c % 3 - 1, c / 3 % 3 - 1, c / 9 - 1);
                    if (const TArray<int32>* Near = PointCells.Find(Cell))
                    {
                        for (int32 Q : *Near)
                        {
                            Join(PointPiece[Q], [&] { return FVector3f::Dist(P, Points[Q]) < TouchCm; });
                        }
                    }
                    if (const TArray<int32>* Near = TriangleCells.Find(Cell))
                    {
                        for (int32 T : *Near)
                        {
                            Join(PointPiece[Triangles[T]], [&] { return Distance(P, T) < TouchCm; });
                        }
                    }
                }
            }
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
            if (!bStalks || !Mesh.IsStalk(v))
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
    Pieces.NewPiece();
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
    const int32 FirstFlower = Pieces.PiecePoints.Num();
    AddInstances(Pieces, Flowers, FlowerLod, Stalk, bStalks);

    TArray<TArray<int32>> Joined;
    Joined.SetNum(Pieces.PiecePoints.Num());
    for (int32 Piece = 1; Piece < Joined.Num(); ++Piece)
    {
        Pieces.JoinNeighbours(Piece, TouchCm, Joined);
    }
    TArray<bool> Held;
    Held.Init(false, Joined.Num());
    Held[0] = true;
    TArray<int32> Queue{ 0 };
    while (Queue.Num() > 0)
    {
        for (int32 Other : Joined[Queue.Pop()])
        {
            if (!Held[Other])
            {
                Held[Other] = true;
                Queue.Add(Other);
            }
        }
    }
    Out.Flowers = Held.Num() - FirstFlower;
    for (int32 Piece = FirstFlower; Piece < Held.Num(); ++Piece)
    {
        Out.Loose += Held[Piece] ? 0 : 1;
    }
    return Out;
}
