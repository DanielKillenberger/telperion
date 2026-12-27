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

    FWoodSource LevelWood(const TelperionWoodLevel& Level, bool bGrowth)
    {
        FWoodSource Out;
        Out.View = Level.wood;
        Out.Attrs = Level.attributes;
        Out.Growth = bGrowth ? Level.growth : TelperionWoodGrowthView{};
        return Out;
    }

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

    /** The vertex where the edge from a kept vertex to one below the saw meets the saw's plane. */
    FStaticMeshBuildVertex AtSaw(const FStaticMeshBuildVertex& Above, const FStaticMeshBuildVertex& Below, float Down)
    {
        FStaticMeshBuildVertex Out = Below;
        Out.Position = FMath::Lerp(Above.Position, Below.Position, Down);
        Out.TangentX = FMath::Lerp(Above.TangentX, Below.TangentX, Down).GetSafeNormal();
        Out.TangentY = FMath::Lerp(Above.TangentY, Below.TangentY, Down).GetSafeNormal();
        Out.TangentZ = FMath::Lerp(Above.TangentZ, Below.TangentZ, Down).GetSafeNormal();
        for (int32 c = 0; c < UE_ARRAY_COUNT(Out.UVs); ++c)
        {
            Out.UVs[c] = FMath::Lerp(Above.UVs[c], Below.UVs[c], Down);
        }
        Out.UVs[1].Y = Below.UVs[1].Y; // names the limb
        return Out;
    }

    /**
     * Cuts the triangles that cross the saw's plane off at it. The rings of a straight trunk stand too far apart to
     * drop such a triangle whole: the piece would lose its wood up to the next ring.
     */
    void ClipAtSaw(const FWoodSource& Wood, const FTelperionCutFilter& Filter, const TArray<int32>& Numbers, FTelperionMeshLod& Out)
    {
        const TelperionWoodView& View = Wood.View;
        auto Height = [&](uint32 v)
        {
            const float* P = View.positions + 3 * v;
            return static_cast<float>(FVector::DotProduct(FVector(P[0], P[1], P[2]) - Filter.PointT, Filter.NormalT));
        };
        TMap<uint64, uint32> Cuts;
        auto Cut = [&](uint32 Above, uint32 Below)
        {
            uint32& At = Cuts.FindOrAdd((uint64(Above) << 32) | Below, MAX_uint32);
            if (At == MAX_uint32)
            {
                const float High = FMath::Max(Height(Above), 0.0f);
                const FStaticMeshBuildVertex Top = Out.Vertices[Numbers[Above]];
                At = Out.Vertices.Add(AtSaw(Top, PackVertex(Wood, Below), High / (High - Height(Below))));
            }
            return At;
        };
        for (uint32 t = 0u; t + 2u < View.index_count; t += 3u)
        {
            const uint32* Corners = View.indices + t;
            TArray<uint32, TInlineAllocator<4>> Rest;
            bool bBelow = false, bElsewhere = false;
            for (int32 k = 0; k < 3; ++k)
            {
                const uint32 A = Corners[k], B = Corners[(k + 1) % 3];
                const bool bA = Numbers[A] != INDEX_NONE, bB = Numbers[B] != INDEX_NONE;
                bBelow |= !bA;
                bElsewhere |= !bA && View.limb_ids[A] != Filter.CutLimb;
                if (bElsewhere || (!bB && View.limb_ids[B] != Filter.CutLimb))
                {
                    bElsewhere = true;
                    break;
                }
                if (bA)
                {
                    Rest.Add(Numbers[A]);
                }
                if (bA != bB)
                {
                    Rest.Add(bA ? Cut(A, B) : Cut(B, A));
                }
            }
            for (int32 k = 2; bBelow && !bElsewhere && k < Rest.Num(); ++k)
            {
                Out.Indices.Append({ Rest[0], Rest[k - 1], Rest[k] });
            }
        }
    }

    /** The vertices the filter keeps and the triangles between them, cut off at the saw's plane. */
    FTelperionMeshLod PackWood(const FWoodSource& Wood, const FTelperionCutFilter& Filter)
    {
        const TArray<int32> Numbers = Renumber(Wood.View, Filter);
        FTelperionMeshLod Out;
        Out.Vertices.Reserve(Numbers.Num());
        for (int32 i = 0; i < Numbers.Num(); ++i)
        {
            if (Numbers[i] != INDEX_NONE)
            {
                Out.Vertices.Add(PackVertex(Wood, static_cast<uint32>(i)));
            }
        }
        KeepTriangles(Wood.View, Numbers, Out.Indices);
        if (Filter.bCut)
        {
            ClipAtSaw(Wood, Filter, Numbers, Out);
        }
        return Out;
    }

    /**
     * The screen size below which `ErrorM` spans less than two pixels at 1080p and 90 degrees, from whatever side,
     * on wood `RadiusM` in radius whose farthest point is `ReachM` from its middle. Half the error is for a ring's
     * sides and half for its bends, so each stays under a pixel. A longer lens sees the level from farther away, by
     * more than it magnifies.
     */
    float WoodScreenSize(float RadiusM, float ReachM, float ErrorM)
    {
        const float Lens = 16.0f / 9.0f;
        return Lens * RadiusM / (ReachM + 270.0f * Lens * ErrorM);
    }

    /** The core's coarser wood, the twig under every leaf in each level. */
    void AppendWoodLevels(
        const TelperionMesh* Mesh, const FTelperionCutFilter& Filter, bool bGrowth, TArray<FTelperionMeshLod>& Lods)
    {
        FBox Box(ForceInit);
        for (const FStaticMeshBuildVertex& V : Lods[0].Vertices)
        {
            Box += FVector(V.Position);
        }
        const FVector3f Middle(Box.GetCenter());
        float ReachM = 0.0f;
        for (const FStaticMeshBuildVertex& V : Lods[0].Vertices)
        {
            ReachM = FMath::Max(ReachM, FVector3f::Distance(V.Position, Middle) * static_cast<float>(TelperionCoords::CmToMeters));
        }
        const float RadiusM = static_cast<float>(Box.GetExtent().Size() * TelperionCoords::CmToMeters);
        const uint32 Count = FMath::Min<uint32>(telperion_mesh_wood_level_count(Mesh), MAX_STATIC_MESH_LODS - 1);
        for (uint32 l = 0u; l < Count; ++l)
        {
            TelperionWoodLevel Level{};
            if (telperion_mesh_wood_level(Mesh, l, &Level) != TELPERION_OK)
            {
                return;
            }
            FTelperionMeshLod Lod = PackWood(LevelWood(Level, bGrowth), Filter);
            if (Lod.Triangles() > 0)
            {
                Lod.ScreenSize = WoodScreenSize(RadiusM, ReachM, Level.error_m);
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

    TArray<FTelperionMeshLod> Lods;
    Lods.Add(PackWood(Fine, Settings.Filter));
    if (Lods[0].Triangles() == 0)
    {
        return;
    }
    Lods[0].ScreenSize = 100.0f;
    if (Settings.bCoarseWood)
    {
        AppendWoodLevels(Mesh, Settings.Filter, bGrowth, Lods);
    }

    FTelperionMeshOptions Options;
    Options.NumUVChannels = 7;
    Options.bVertexColors = true;
    // One level is enough for bounced light and reflections. A shadow ray leaves the bark that is drawn,
    // and a coarser level that stands out before it would darken it, so shadows keep every level.
    Options.RayTracingMaxTriangles = Settings.bRayTracedShadows ? 0 : 300000;
    Wood = FTelperionMeshDraft(Lods, Options);
}
