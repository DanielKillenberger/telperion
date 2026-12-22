#include "TelperionTreeDraft.h"

#include "Engine/StaticMesh.h"

namespace
{
    constexpr int32 MaxShadowPieces = 8;

    void SetTangents(FStaticMeshBuildVertex& V, const FVector3f& Normal)
    {
        V.TangentZ = Normal.IsNearlyZero() ? FVector3f(0.0f, 0.0f, 1.0f) : Normal;
        const FVector3f Axis = FMath::Abs(V.TangentZ.Z) < 0.9f ? FVector3f(0, 0, 1) : FVector3f(1, 0, 0);
        V.TangentX = FVector3f::CrossProduct(Axis, V.TangentZ).GetSafeNormal();
        V.TangentY = FVector3f::CrossProduct(V.TangentZ, V.TangentX).GetSafeNormal();
    }

    /** The card's vertices scaled about its middle by `Scale`. */
    TArray<FVector3f> ScaledCard(const FTelperionLeafCard& Card, float Scale)
    {
        FVector3f Middle = FVector3f::ZeroVector;
        for (const FVector3f& P : Card.Position)
        {
            Middle += P / static_cast<float>(Card.Position.Num());
        }
        TArray<FVector3f> Out;
        for (const FVector3f& P : Card.Position)
        {
            Out.Add(Middle + (P - Middle) * Scale);
        }
        return Out;
    }

    /** One opaque mesh of the card repeated at every leaf in `Kept`. */
    FTelperionMeshDraft MergeCards(const FTelperionLeafCard& Card, const TArray<FVector3f>& Positions,
        const TArray<FTransform>& Leaves, TConstArrayView<int32> Kept)
    {
        TArray<FTelperionMeshLod> Lods;
        FTelperionMeshLod& Lod = Lods.AddDefaulted_GetRef();
        Lod.Vertices.SetNumZeroed(Kept.Num() * Positions.Num());
        Lod.Indices.SetNumUninitialized(Kept.Num() * Card.Indices.Num());
        for (int32 k = 0; k < Kept.Num(); ++k)
        {
            const FMatrix44f M(Leaves[Kept[k]].ToMatrixWithScale());
            const int32 VBase = k * Positions.Num();
            for (int32 v = 0; v < Positions.Num(); ++v)
            {
                FStaticMeshBuildVertex& V = Lod.Vertices[VBase + v];
                V.Position = M.TransformPosition(Positions[v]);
                SetTangents(V, FVector3f(M.TransformVector(Card.Normal[v])).GetSafeNormal());
                V.Color = FColor::White;
                V.UVs[0] = Card.UV[v];
            }
            for (int32 i = 0; i < Card.Indices.Num(); ++i)
            {
                Lod.Indices[k * Card.Indices.Num() + i] = static_cast<uint32>(VBase) + Card.Indices[i];
            }
        }
        FTelperionMeshOptions Options;
        Options.bForceOpaqueRt = true;
        return FTelperionMeshDraft(Lods, Options);
    }
}

TSharedPtr<const FTelperionLeafCard, ESPMode::ThreadSafe> FTelperionLeafCard::FromLod(const FTelperionMeshLod& Lod)
{
    auto Card = MakeShared<FTelperionLeafCard, ESPMode::ThreadSafe>();
    for (const FStaticMeshBuildVertex& V : Lod.Vertices)
    {
        Card->Position.Add(V.Position);
        Card->Normal.Add(V.TangentZ);
        Card->UV.Add(V.UVs[0]);
    }
    Card->Indices = Lod.Indices;
    return Card;
}

TSharedPtr<const FTelperionLeafCard, ESPMode::ThreadSafe> FTelperionLeafCard::FromMesh(const UStaticMesh* Mesh)
{
    const FStaticMeshRenderData* RenderData = Mesh ? Mesh->GetRenderData() : nullptr;
    if (!RenderData || RenderData->LODResources.Num() == 0)
    {
        return nullptr;
    }
    const FStaticMeshLODResources& Lod = RenderData->LODResources.Last();
    auto Card = MakeShared<FTelperionLeafCard, ESPMode::ThreadSafe>();
    for (int32 v = 0; v < Lod.GetNumVertices(); ++v)
    {
        Card->Position.Add(Lod.VertexBuffers.PositionVertexBuffer.VertexPosition(v));
        Card->Normal.Add(Lod.VertexBuffers.StaticMeshVertexBuffer.VertexTangentZ(v));
        Card->UV.Add(Lod.VertexBuffers.StaticMeshVertexBuffer.GetVertexUV(v, 0));
    }
    const FIndexArrayView Indices = Lod.IndexBuffer.GetArrayView();
    for (int32 i = 0; i < Indices.Num(); ++i)
    {
        Card->Indices.Add(Indices[i]);
    }
    return Card;
}

TArray<FTelperionShadowPiece> BuildShadowPieces(
    const FTelperionLeafCard& Card, const TArray<FTransform>& Leaves, const TArray<float>& FallClocks,
    float AlphaCoverage)
{
    TArray<FTelperionShadowPiece> Pieces;
    if (Card.Position.Num() == 0 || Card.Indices.Num() < 3)
    {
        return Pieces;
    }
    // A dense crown keeps every nth leaf, grown so the opaque cards cover what the masked blades do.
    const int32 Triangles = Leaves.Num() * (Card.Indices.Num() / 3);
    const int32 Stride = Triangles > 10000 ? FMath::Clamp((Triangles + 7999) / 8000, 1, 8) : 1;
    const bool bBladed = Card.UV.ContainsByPredicate([](const FVector2f& UV) { return !UV.IsNearlyZero(1e-4f); });
    const float Coverage = bBladed ? FMath::Clamp(AlphaCoverage, 0.25f, 1.0f) : 1.0f;
    const TArray<FVector3f> Positions = ScaledCard(Card, FMath::Sqrt(Coverage * static_cast<float>(Stride)));

    TArray<int32> Kept;
    for (int32 i = 0; i < Leaves.Num(); i += Stride)
    {
        Kept.Add(i);
    }
    // The last to fall first, so the leaves that stay on lead.
    Kept.StableSort([&FallClocks](int32 A, int32 B) { return FallClocks[A] > FallClocks[B]; });
    int32 Staying = 0;
    while (Staying < Kept.Num() && !FMath::IsFinite(FallClocks[Kept[Staying]]))
    {
        ++Staying;
    }
    auto Add = [&](int32 From, int32 To)
    {
        FTelperionShadowPiece& Piece = Pieces.AddDefaulted_GetRef();
        Piece.HidesAt = FallClocks[Kept[(From + To) / 2]];
        Piece.Mesh = MergeCards(Card, Positions, Leaves, TConstArrayView<int32>(Kept).Slice(From, To - From));
    };
    if (Staying > 0)
    {
        Add(0, Staying);
    }
    const int32 Falling = Kept.Num() - Staying;
    const int32 Parts = FMath::Min(Falling, MaxShadowPieces - Pieces.Num());
    for (int32 p = 0; p < Parts; ++p)
    {
        Add(Staying + int32(int64(Falling) * p / Parts), Staying + int32(int64(Falling) * (p + 1) / Parts));
    }
    return Pieces;
}
