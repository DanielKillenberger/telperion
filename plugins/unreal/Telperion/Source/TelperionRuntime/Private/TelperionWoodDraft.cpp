#include "TelperionTreeDraft.h"

#include "TelperionCoords.h"

namespace
{
    /** Where a cut face's row of the table keeps the limb's radius there, and the years the limb has. */
    constexpr int32 CutRadius = 11;
    constexpr int32 CutYears = 32;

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

    /**
     * The wood cuts laid bare at `Level` of the wood, on the bark's own vertex layout: UV0 where the face's row
     * starts and the share of the way out, UV1 which of two cuts it belongs to and the limb, UV2 the radius and
     * the sky like the bark's, UV3 the side it looks to and how much nearer it counts than a younger limb's.
     */
    FTelperionMeshLod PackCuts(const TelperionMesh* Mesh, uint32 Level)
    {
        FTelperionMeshLod Out;
        TelperionCutFacesView View{};
        if (telperion_mesh_cut_faces(Mesh, Level, &View) != TELPERION_OK)
        {
            return Out;
        }
        Out.Vertices.Reserve(static_cast<int32>(View.vertex_count));
        for (uint32 i = 0u; i < View.vertex_count; ++i)
        {
            const float* Place = View.places + 4 * i;
            const float* Color = View.colors + 4 * i;
            const float* Face = View.table + FMath::RoundToInt(Place[0]);
            FStaticMeshBuildVertex& V = Out.Vertices.AddZeroed_GetRef();
            V.Position = FVector3f(TelperionCoords::PositionToUE(View.positions + 3 * i));
            V.TangentZ = FVector3f(TelperionCoords::VectorToUE(View.normals + 3 * i).GetSafeNormal());
            FVector3f Across;
            V.TangentZ.FindBestAxisVectors(V.TangentX, Across);
            V.TangentY = FVector3f::CrossProduct(V.TangentZ, V.TangentX);
            V.Color = FLinearColor(Color[0], Color[1], Color[2], Color[3]).ToFColor(false);
            V.UVs[0] = FVector2f(Place[0], Place[1]);
            V.UVs[1] = FVector2f(Place[2], static_cast<float>(View.limb_ids[i]));
            V.UVs[2] = FVector2f(Face[CutRadius], View.sky_visibility[i]);
            // Limbs that grew into each other share one cut. The wood that was there first shows: it counts as
            // nearer by its years since, of which the outline has none left.
            V.UVs[3] = FVector2f(Place[3], (1.0f - Place[1]) * FMath::Min(Face[CutYears], 131000.0f));
        }
        Out.Indices.Append(View.indices, static_cast<int32>(View.index_count));
        return Out;
    }

    /** `Bark` and the cut wood after it, which its section draws. */
    FTelperionMeshLod WithCuts(FTelperionMeshLod Bark, const FTelperionMeshLod& Cuts)
    {
        Bark.SecondFrom = Bark.Indices.Num();
        const uint32 First = static_cast<uint32>(Bark.Vertices.Num());
        Bark.Vertices.Append(Cuts.Vertices);
        Bark.Indices.Reserve(Bark.Indices.Num() + Cuts.Indices.Num());
        for (const uint32 Index : Cuts.Indices)
        {
            Bark.Indices.Add(First + Index);
        }
        return Bark;
    }

    FTelperionMeshLod PackWood(const FWoodSource& Wood)
    {
        FTelperionMeshLod Out;
        Out.Vertices.Reserve(static_cast<int32>(Wood.View.vertex_count));
        for (uint32 i = 0u; i < Wood.View.vertex_count; ++i)
        {
            Out.Vertices.Add(PackVertex(Wood, i));
        }
        // PositionToUE mirrors, which already turns the core's faces to Unreal's winding.
        Out.Indices.Append(Wood.View.indices, static_cast<int32>(Wood.View.index_count));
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
    void AppendWoodLevels(const TelperionMesh* Mesh, bool bGrowth, TArray<FTelperionMeshLod>& Lods)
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
            FTelperionMeshLod Lod = WithCuts(PackWood(LevelWood(Level, bGrowth)), PackCuts(Mesh, l + 1u));
            if (Lod.Triangles() > 0)
            {
                Lod.ScreenSize = WoodScreenSize(RadiusM, ReachM, Level.error_m);
                Lods.Add(MoveTemp(Lod));
            }
        }
    }

    FTelperionProceduralWood PackProcedural(const FTelperionMeshLod& Mesh)
    {
        FTelperionProceduralWood Out;
        for (const FStaticMeshBuildVertex& V : Mesh.Vertices)
        {
            Out.Positions.Add(FVector(V.Position));
            Out.Normals.Add(FVector(V.TangentZ));
            Out.UV0.Add(FVector2D(V.UVs[0]));
            Out.UV1.Add(FVector2D(V.UVs[1]));
            Out.UV2.Add(FVector2D(V.UVs[2]));
            Out.Colors.Add(V.Color.ReinterpretAsLinear());
            const bool bFlip = FVector3f::DotProduct(FVector3f::CrossProduct(V.TangentZ, V.TangentX), V.TangentY) < 0.0f;
            Out.Tangents.Add(FProcMeshTangent(FVector(V.TangentX), bFlip));
        }
        Out.Indices.Append(Mesh.Indices);
        return Out;
    }

    template <typename TView>
    TArray<FTelperionWoodVertex> RestOf(const TView& View)
    {
        TArray<FTelperionWoodVertex> Out;
        Out.SetNumUninitialized(static_cast<int32>(View.vertex_count));
        for (uint32 i = 0u; i < View.vertex_count; ++i)
        {
            FMemory::Memcpy(Out[i].Pos, View.positions + 3 * i, sizeof(Out[i].Pos));
            FMemory::Memcpy(Out[i].Normal, View.normals + 3 * i, sizeof(Out[i].Normal));
            Out[i].LimbId = View.limb_ids[i];
        }
        return Out;
    }
}

void FTelperionTreeDraft::Upload()
{
    Wood.Upload();
    for (FTelperionShadowPiece& Piece : ShadowPieces)
    {
        Piece.Mesh.Upload();
    }
}

void FTelperionTreeDraft::FillWood(const TelperionMesh* Mesh, const FTelperionDraftSettings& Settings, bool bGrowth)
{
    const FWoodSource Fine = FineWood(Mesh, bGrowth);
    RestWood = RestOf(Fine.View);
    for (const FTelperionWoodVertex& Rest : RestWood)
    {
        WoodBounds += TelperionCoords::PositionToUE(Rest.Pos);
    }
    if (Settings.bTwigs)
    {
        // To the tree's foot, and half as far again where the ground falls away.
        FallRoomCm = 200.0f + 1.5f * FMath::Max(static_cast<float>(WoodBounds.Max.Z), 0.0f);
    }
    TelperionCutFacesView Cuts{};
    if (telperion_mesh_cut_faces(Mesh, 0u, &Cuts) == TELPERION_OK && Cuts.index_count > 0u)
    {
        for (uint32 i = 0u; i + 3u < Cuts.table_count; i += 4u)
        {
            CutRows.Emplace(Cuts.table[i], Cuts.table[i + 1u], Cuts.table[i + 2u], Cuts.table[i + 3u]);
        }
    }
    FTelperionMeshLod Bark = PackWood(Fine);
    const FTelperionMeshLod Faces = PackCuts(Mesh, 0u);
    if (!Settings.bStaticWood)
    {
        ProceduralWood = PackProcedural(Bark);
        ProceduralCuts = PackProcedural(Faces);
        for (const FStaticMeshBuildVertex& V : Faces.Vertices)
        {
            ProceduralCuts.UV3.Add(FVector2D(V.UVs[3]));
        }
        RestCuts = RestOf(Cuts);
        return;
    }
    if (Bark.Triangles() == 0)
    {
        return;
    }

    TArray<FTelperionMeshLod> Lods;
    Lods.Add(WithCuts(MoveTemp(Bark), Faces));
    Lods[0].ScreenSize = 100.0f;
    if (Settings.bCoarseWood)
    {
        AppendWoodLevels(Mesh, bGrowth, Lods);
    }

    FTelperionMeshOptions Options;
    Options.SecondSlotName = CutRows.Num() > 0 ? FName(TEXT("TelperionCutWood")) : NAME_None;
    Options.NumUVChannels = 7;
    Options.bVertexColors = true;
    // One level is enough for bounced light and reflections. A shadow ray leaves the bark that is drawn,
    // and a coarser level that stands out before it would darken it, so shadows keep every level.
    Options.RayTracingMaxTriangles = Settings.bRayTracedShadows ? 0 : 300000;
    Options.LeaveRoom(WoodBounds.GetExtent(), FallRoomCm);
    Wood = FTelperionMeshDraft(Lods, Options);
}
