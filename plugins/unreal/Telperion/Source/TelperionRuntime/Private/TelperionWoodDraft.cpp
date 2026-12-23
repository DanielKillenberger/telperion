#include "TelperionTreeDraft.h"

#include "TelperionCoords.h"

namespace
{
    /** One wood mesh of the core with its sidecars, null where the core has none. */
    struct FWoodSource
    {
        TelperionWoodView View{};
        TelperionWoodAttributesView Attrs{};
        TelperionWoodGrowthView Growth{};
        const float* Contacts = nullptr;
        const float* ReliefShares = nullptr;

        bool HasAttrs() const
        {
            return Attrs.vertex_count == View.vertex_count && Attrs.radii && Attrs.sky_visibility;
        }
        float RadiusM(uint32 i) const { return HasAttrs() ? Attrs.radii[i] : 0.05f; }
        float Sky(uint32 i) const { return HasAttrs() ? Attrs.sky_visibility[i] : 1.0f; }
    };

    FWoodSource FineWood(const TelperionMesh* Mesh, bool bGrowth)
    {
        FWoodSource Out;
        telperion_mesh_wood(Mesh, &Out.View);
        telperion_mesh_wood_attributes(Mesh, &Out.Attrs);
        uint32 Count = 0u;
        if (telperion_mesh_wood_contacts(Mesh, &Out.Contacts, &Count) != TELPERION_OK || Count != Out.View.vertex_count)
        {
            Out.Contacts = nullptr;
        }
        if (telperion_mesh_wood_relief_shares(Mesh, &Out.ReliefShares, &Count) != TELPERION_OK || Count != Out.View.vertex_count)
        {
            Out.ReliefShares = nullptr;
        }
        if (bGrowth)
        {
            telperion_mesh_wood_growth(Mesh, &Out.Growth);
        }
        return Out;
    }

    FWoodSource CoarseWood(const TelperionMesh* Mesh, bool bGrowth)
    {
        FWoodSource Out;
        if (telperion_mesh_wood_coarse(Mesh, &Out.View) != TELPERION_OK ||
            telperion_mesh_wood_coarse_attributes(Mesh, &Out.Attrs) != TELPERION_OK || !Out.HasAttrs())
        {
            Out.View = {};
        }
        if (bGrowth)
        {
            telperion_mesh_wood_coarse_growth(Mesh, &Out.Growth);
        }
        return Out;
    }

    /** The wood a level is cut from: the vertices the filter keeps, and their radii. */
    struct FPackedWood
    {
        TArray<FStaticMeshBuildVertex> Vertices;
        TArray<float> RadiiM;
        TArray<uint32> Indices;
    };

    /** The core's vertex numbers after the filter, INDEX_NONE for a vertex left out. */
    TArray<int32> Renumber(const TelperionWoodView& View, const FTelperionCutFilter& Filter)
    {
        TArray<int32> Out;
        Out.SetNumUninitialized(static_cast<int32>(View.vertex_count));
        int32 Kept = 0;
        for (uint32 i = 0u; i < View.vertex_count; ++i)
        {
            Out[i] = Filter.Passes(View.limb_ids[i], View.positions + 3 * i) ? Kept++ : INDEX_NONE;
        }
        return Out;
    }

    /** PositionToUE mirrors, which already turns the core's faces to Unreal's winding. */
    template <typename TIndex>
    void KeepTriangles(const TelperionWoodView& View, const TArray<int32>& Numbers, TArray<TIndex>& Out)
    {
        Out.Reserve(static_cast<int32>(View.index_count));
        for (uint32 t = 0u; t + 2u < View.index_count; t += 3u)
        {
            const int32 A = Numbers[View.indices[t]];
            const int32 B = Numbers[View.indices[t + 1u]];
            const int32 C = Numbers[View.indices[t + 2u]];
            if (A >= 0 && B >= 0 && C >= 0)
            {
                Out.Add(static_cast<TIndex>(A));
                Out.Add(static_cast<TIndex>(B));
                Out.Add(static_cast<TIndex>(C));
            }
        }
    }

    FStaticMeshBuildVertex PackVertex(const FWoodSource& Wood, uint32 i)
    {
        const TelperionWoodView& View = Wood.View;
        FStaticMeshBuildVertex V;
        FMemory::Memzero(V);
        V.Position = FVector3f(TelperionCoords::PositionToUE(View.positions + 3 * i));
        V.TangentX = FVector3f(TelperionCoords::VectorToUE(View.tangents + 4 * i).GetSafeNormal());
        V.TangentZ = FVector3f(TelperionCoords::VectorToUE(View.normals + 3 * i).GetSafeNormal());
        // The mirror turns cross(N, T) round too, so the sign is the core's, reversed.
        V.TangentY = FVector3f::CrossProduct(V.TangentZ, V.TangentX).GetSafeNormal()
            * (View.tangents[4 * i + 3] > 0.0f ? -1.0f : 1.0f);
        const float* Color = View.colors + 4 * i;
        V.Color = FLinearColor(Color[0], Color[1], Color[2], Color[3]).ToFColor(false);
        V.UVs[0] = FVector2f(View.uvs[2 * i], View.uvs[2 * i + 1]);
        // The limb is whole, and a fifth of the relief's share past it still rounds to it, in half precision too.
        const float Carried = Wood.ReliefShares ? 0.2f * Wood.ReliefShares[i] : 0.0f;
        V.UVs[1] = FVector2f(View.bark_maturation[i], static_cast<float>(View.limb_ids[i]) + Carried);
        V.UVs[2] = FVector2f(Wood.RadiusM(i), Wood.Sky(i));
        if (Wood.Contacts)
        {
            // A chart weighted by its share, so a fading triangle never pulls the parent's coordinates to zero.
            const float* C = Wood.Contacts + 4 * i;
            const float Share = FMath::Clamp(C[3], 0.0f, 1.0f);
            float Sin = 0.0f, Cos = 1.0f;
            FMath::SinCos(&Sin, &Cos, C[1]);
            V.UVs[3] = FVector2f(C[0], C[2]) * Share;
            V.UVs[4] = FVector2f(Cos, Sin) * Share;
            V.UVs[5].X = Share;
        }
        if (i < Wood.Growth.vertex_count)
        {
            const FVector Shift = TelperionCoords::PositionToUE(Wood.Growth.collapse_deltas + 3 * i);
            V.UVs[5].Y = static_cast<float>(Shift.X);
            V.UVs[6] = FVector2f(static_cast<float>(Shift.Y), static_cast<float>(Shift.Z));
        }
        return V;
    }

    FPackedWood PackWood(const FWoodSource& Wood, const FTelperionCutFilter& Filter)
    {
        const TArray<int32> Numbers = Renumber(Wood.View, Filter);
        FPackedWood Out;
        Out.Vertices.Reserve(Numbers.Num());
        Out.RadiiM.Reserve(Numbers.Num());
        for (int32 i = 0; i < Numbers.Num(); ++i)
        {
            if (Numbers[i] != INDEX_NONE)
            {
                Out.Vertices.Add(PackVertex(Wood, static_cast<uint32>(i)));
                Out.RadiiM.Add(Wood.RadiusM(static_cast<uint32>(i)));
            }
        }
        KeepTriangles(Wood.View, Numbers, Out.Indices);
        return Out;
    }

    /** The triangles with a corner at least `MinRadiusM` thick. */
    TArray<uint32> ThickerThan(const FPackedWood& Wood, float MinRadiusM)
    {
        TArray<uint32> Out;
        Out.Reserve(Wood.Indices.Num());
        for (int32 t = 0; t + 2 < Wood.Indices.Num(); t += 3)
        {
            const uint32* Tri = &Wood.Indices[t];
            if (FMath::Max3(Wood.RadiiM[Tri[0]], Wood.RadiiM[Tri[1]], Wood.RadiiM[Tri[2]]) >= MinRadiusM)
            {
                Out.Append(Tri, 3);
            }
        }
        return Out;
    }

    /** Two levels without the thin wood, each only where it saves a seventh of the `Finer` level's indices. */
    void AppendCoarseLevels(const FPackedWood& Source, int32 Finer, TArray<FTelperionMeshLod>& Lods)
    {
        const float MinRadiusM[2] = { 0.010f, 0.026f };
        const float Screens[2] = { 2.6f, 1.3f };
        for (int32 Step = 0; Step < 2; ++Step)
        {
            const TArray<uint32> Thick = ThickerThan(Source, MinRadiusM[Step]);
            FTelperionMeshLod Lod;
            if (Thick.Num() >= 36 && Thick.Num() < (Finer * 85) / 100 &&
                CompactLod(Source.Vertices, Thick, Screens[Step], Lod))
            {
                Finer = Lod.Indices.Num();
                Lods.Add(MoveTemp(Lod));
            }
        }
    }

    FTelperionProceduralWood PackProcedural(const FWoodSource& Wood, const FTelperionCutFilter& Filter)
    {
        const TArray<int32> Numbers = Renumber(Wood.View, Filter);
        FTelperionProceduralWood Out;
        for (int32 i = 0; i < Numbers.Num(); ++i)
        {
            if (Numbers[i] == INDEX_NONE)
            {
                continue;
            }
            const FStaticMeshBuildVertex V = PackVertex(Wood, static_cast<uint32>(i));
            const float* Color = Wood.View.colors + 4 * i;
            Out.Positions.Add(FVector(V.Position));
            Out.Normals.Add(FVector(V.TangentZ));
            Out.UV0.Add(FVector2D(V.UVs[0]));
            Out.UV1.Add(FVector2D(V.UVs[1]));
            Out.UV2.Add(FVector2D(V.UVs[2]));
            Out.Colors.Add(FLinearColor(Color[0], Color[1], Color[2], Color[3]));
            Out.Tangents.Add(FProcMeshTangent(FVector(V.TangentX), Wood.View.tangents[4 * i + 3] > 0.0f));
        }
        KeepTriangles(Wood.View, Numbers, Out.Indices);
        return Out;
    }
}

void FTelperionTreeDraft::FillWood(const TelperionMesh* Mesh, const FTelperionDraftSettings& Settings, bool bGrowth)
{
    const FWoodSource Fine = FineWood(Mesh, bGrowth);
    const TelperionWoodView& View = Fine.View;
    RestWood.Reserve(static_cast<int32>(View.vertex_count));
    for (uint32 i = 0u; i < View.vertex_count; ++i)
    {
        if (Settings.Filter.Passes(View.limb_ids[i], View.positions + 3 * i))
        {
            FTelperionWoodVertex& Rest = RestWood.AddDefaulted_GetRef();
            FMemory::Memcpy(Rest.Pos, View.positions + 3 * i, sizeof(Rest.Pos));
            FMemory::Memcpy(Rest.Normal, View.normals + 3 * i, sizeof(Rest.Normal));
            Rest.LimbId = View.limb_ids[i];
            WoodBounds += TelperionCoords::PositionToUE(Rest.Pos);
        }
    }
    if (!Settings.bStaticWood)
    {
        ProceduralWood = PackProcedural(Fine, Settings.Filter);
        return;
    }

    FPackedWood Packed = PackWood(Fine, Settings.Filter);
    if (Packed.Vertices.Num() == 0 || Packed.Indices.Num() < 3)
    {
        return;
    }
    TArray<FTelperionMeshLod> Lods;
    Lods.AddDefaulted_GetRef().ScreenSize = 100.0f;
    if (Settings.bCoarseWood && Fine.HasAttrs())
    {
        // The finest level carries the bark's relief in its vertices; the coarser two are cut from the wood without it.
        FPackedWood Coarse = PackWood(CoarseWood(Mesh, bGrowth), Settings.Filter);
        const bool bOwn = Coarse.Vertices.Num() > 0 && Coarse.Indices.Num() >= 3;
        AppendCoarseLevels(bOwn ? Coarse : Packed, Packed.Indices.Num(), Lods);
    }
    Lods[0].Vertices = MoveTemp(Packed.Vertices);
    Lods[0].Indices = MoveTemp(Packed.Indices);

    FTelperionMeshOptions Options;
    Options.NumUVChannels = 7;
    Options.bVertexColors = true;
    Wood = FTelperionMeshDraft(Lods, Options);
}
