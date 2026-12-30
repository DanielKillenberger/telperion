#include "TelperionElementDraft.h"

#include "Hash/CityHash.h"
#include "TelperionCoords.h"
#include "TelperionSilhouette.h"

namespace
{
    // The core marks a rachis's levels with deviations no flower level reaches (bloom/stalk.rs).
    constexpr float RachisDeviation = 1e26f;

    uint64 HashCombine64(uint64 Seed, uint64 Value)
    {
        Seed ^= Value + 0x9e3779b97f4a7c15ULL + (Seed << 6) + (Seed >> 2);
        return Seed;
    }

    uint64 HashFloat(uint64 Seed, float Value)
    {
        uint32 Bits = 0u;
        FMemory::Memcpy(&Bits, &Value, sizeof(Bits));
        return HashCombine64(Seed, Bits);
    }

    template <typename T>
    uint64 HashArray(uint64 Seed, const T* Data, uint32 Count)
    {
        return Data && Count > 0u
            ? CityHash64WithSeed(reinterpret_cast<const char*>(Data), Count * sizeof(T), Seed)
            : HashCombine64(Seed, 0u);
    }

    /**
     * How many pixels a level may stand off the finest. A broad leaf's is the game's to set. A mask only takes away,
     * so what a coarser level cuts off the outline is gone there too.
     */
    float PixelBudget(const FTelperionElementSource& Source)
    {
        if (Source.bMasked())
        {
            return FMath::Clamp(Source.LodPixelError, 0.25f, 16.0f);
        }
        return Source.Frames ? 1.0f : 2.5f;
    }

    FVector ExtentCm(const TelperionElementView& View)
    {
        FBox Box(ForceInit);
        for (uint32 i = 0u; i < View.vertex_count; ++i)
        {
            Box += TelperionCoords::PositionToUE(View.positions + 3u * i);
        }
        return Box.GetExtent();
    }

    /** The room a leaf's or shoot's bounds leave for its movement in the wind. */
    float WindRoomCm(const FVector& Extent)
    {
        return FMath::Max(static_cast<float>(Extent.Size()) * 0.35f, 1.0f);
    }

    /** The element's vertices in Unreal's axes, shared by all its levels. */
    struct FElementVertices
    {
        TArray<FVector3f> Position;
        TArray<FVector3f> Normal;
        TArray<FVector2f> UV;
        /** What a flower's material turns a cone's scale about, or how a fruit's skin faces. */
        TArray<FVector2f> More[3];

        explicit FElementVertices(const FTelperionElementSource& Source)
        {
            const TelperionElementView& View = Source.View;
            const int32 Count = static_cast<int32>(View.vertex_count);
            Position.SetNumUninitialized(Count);
            Normal.SetNumUninitialized(Count);
            UV.SetNumUninitialized(Count);
            for (int32 i = 0; i < Count; ++i)
            {
                Position[i] = FVector3f(TelperionCoords::PositionToUE(View.positions + 3 * i));
                const FVector N = TelperionCoords::VectorToUE(View.normals + 3 * i).GetSafeNormal();
                Normal[i] = N.IsNearlyZero() ? FVector3f(0.0f, 0.0f, 1.0f) : FVector3f(N);
                UV[i] = FVector2f(View.uvs[2 * i], View.uvs[2 * i + 1]);
                // A cup's triangles alone reach past the stalk's ten rings of six sides, so moving
                // those vertices' kind off a stalk's names the whole triangle to the pixel shader.
                if (UV[i].X == -1.0f && UV[i].Y > 59.5f)
                {
                    UV[i].X = -1.25f;
                }
                // A rigid shoot sheath has axial UVs but no sheet frame.
                const float* F = Source.Frames ? Source.Frames + 4 * i : nullptr;
                if (F && Source.bSheathed && UV[i].X > 0 && F[0] == 0 && F[1] == 0 && F[2] == 0 && F[3] == 1)
                {
                    UV[i] = FVector2f::ZeroVector;
                }
            }
            if (Source.bFruit)
            {
                Hinge(View, Source.Hinges);
            }
        }

        /** A scale's foot and its turn, six floats; a fruit's skin is told as the way it faces round its axis. */
        void Hinge(const TelperionElementView& View, const float* Hinges)
        {
            for (TArray<FVector2f>& Pair : More)
            {
                Pair.SetNumZeroed(Position.Num());
            }
            for (int32 i = 0; i < Position.Num(); ++i)
            {
                if (UV[i].X == 2.0f)
                {
                    const float* P = View.positions + 3 * i;
                    const float* N = View.normals + 3 * i;
                    const float Y = UV[i].Y, Wide = FMath::Max(FMath::Sqrt(P[0] * P[0] + P[2] * P[2]), 1e-12f);
                    const FVector2f Ring(P[0] / Wide, P[2] / Wide);
                    More[0][i] = Ring * FMath::Sqrt(FMath::Max(1.0f - Y * Y, 0.0f));
                    // How deep it lies in the hollow about the stalk or the calyx.
                    UV[i].X += FMath::Abs(Y) == 1.0f ? 1.0f : FMath::Clamp(-(N[0] * Ring.X + N[2] * Ring.Y), 0.0f, 1.0f);
                }
                else if (Hinges)
                {
                    const float* H = Hinges + 6 * i;
                    More[0][i] = FVector2f(H[0], H[1]);
                    More[1][i] = FVector2f(H[2], H[3]);
                    More[2][i] = FVector2f(H[4], H[5]);
                }
            }
        }
    };

    float Silhouette(const FTelperionElementSource& Source, const TelperionElementLod& Level)
    {
        return TelperionMeanSilhouette(
            Source.View.positions, Source.View.uvs, Source.Levels.indices + Level.index_offset, Level.index_count);
    }

    /** Grows a flower's petals from its base. The stalk is the material's to lay. */
    void Grow(FTelperionMeshLod& Lod, float Scale)
    {
        for (FStaticMeshBuildVertex& V : Lod.Vertices)
        {
            V.Position *= V.UVs[0].X < 0.0f ? 1.0f : Scale;
        }
    }

    FBox BoxOf(const FTelperionMeshLod& Lod)
    {
        FBox Box(ForceInit);
        for (const FStaticMeshBuildVertex& V : Lod.Vertices)
        {
            Box += FVector(V.Position);
        }
        return Box;
    }

    /** How far a coarser level's grown petals stand outside the finest level, whose box is the mesh's. */
    float PastFinestCm(const TArray<FTelperionMeshLod>& Lods)
    {
        const FBox Finest = BoxOf(Lods[0]);
        double Past = 0.0;
        for (const FTelperionMeshLod& Lod : Lods)
        {
            const FBox Box = BoxOf(Lod);
            Past = FMath::Max3(Past, (Box.Max - Finest.Max).GetMax(), (Finest.Min - Box.Min).GetMax());
        }
        return static_cast<float>(Past);
    }

    /** The level's own vertices, in the order its triangles meet them. */
    TArray<int32> CompactIndices(const uint32* Indices, uint32 Count, uint32 VertexCount, TArray<uint32>& Out)
    {
        TArray<int32> Remap;
        Remap.Init(INDEX_NONE, static_cast<int32>(VertexCount));
        TArray<int32> Kept;
        Out.Reset(static_cast<int32>(Count));
        for (uint32 t = 0u; t + 2u < Count; t += 3u)
        {
            const uint32* Tri = Indices + t;
            if (Tri[0] >= VertexCount || Tri[1] >= VertexCount || Tri[2] >= VertexCount)
            {
                continue;
            }
            for (int32 c = 0; c < 3; ++c)
            {
                int32& New = Remap[static_cast<int32>(Tri[c])];
                if (New == INDEX_NONE)
                {
                    New = Kept.Add(static_cast<int32>(Tri[c]));
                }
                Out.Add(static_cast<uint32>(New));
            }
        }
        return Kept;
    }

    /** Texture-space tangents summed over the triangles at each vertex. */
    void SumTangents(const FElementVertices& Verts, const TArray<int32>& Kept, const TArray<uint32>& Indices,
        TArray<FVector3f>& Along, TArray<FVector3f>& Across)
    {
        Along.Init(FVector3f::ZeroVector, Kept.Num());
        Across.Init(FVector3f::ZeroVector, Kept.Num());
        for (int32 t = 0; t + 2 < Indices.Num(); t += 3)
        {
            const int32 O0 = Kept[Indices[t]];
            const int32 O1 = Kept[Indices[t + 1]];
            const int32 O2 = Kept[Indices[t + 2]];
            const FVector3f E1 = Verts.Position[O1] - Verts.Position[O0];
            const FVector3f E2 = Verts.Position[O2] - Verts.Position[O0];
            const FVector2f D1 = Verts.UV[O1] - Verts.UV[O0];
            const FVector2f D2 = Verts.UV[O2] - Verts.UV[O0];
            const float Denom = D1.X * D2.Y - D2.X * D1.Y;
            if (FMath::Abs(Denom) < 1e-8f)
            {
                continue;
            }
            const FVector3f SDir = (E1 * D2.Y - E2 * D1.Y) / Denom;
            const FVector3f TDir = (E2 * D1.X - E1 * D2.X) / Denom;
            for (int32 c = 0; c < 3; ++c)
            {
                Along[Indices[t + c]] += SDir;
                Across[Indices[t + c]] += TDir;
            }
        }
    }

    bool BuildLevel(const FTelperionElementSource& Source, const FElementVertices& Verts,
        const uint32* Indices, uint32 IndexCount, float ScreenSize, FTelperionMeshLod& Out)
    {
        const TArray<int32> Kept = CompactIndices(Indices, IndexCount, Source.View.vertex_count, Out.Indices);
        if (Out.Indices.Num() < 3)
        {
            return false;
        }
        TArray<FVector3f> Along, Across;
        SumTangents(Verts, Kept, Out.Indices, Along, Across);
        Out.ScreenSize = ScreenSize;
        Out.Vertices.SetNumZeroed(Kept.Num());
        for (int32 i = 0; i < Kept.Num(); ++i)
        {
            const int32 Orig = Kept[i];
            const FVector3f N = Verts.Normal[Orig];
            FVector3f T = Along[i] - N * FVector3f::DotProduct(N, Along[i]);
            if (!T.Normalize(1e-6f))
            {
                const FVector3f Axis = FMath::Abs(N.Z) < 0.9f ? FVector3f(0, 0, 1) : FVector3f(1, 0, 0);
                T = FVector3f::CrossProduct(Axis, N).GetSafeNormal();
            }
            const FVector3f B = FVector3f::CrossProduct(N, T);
            FStaticMeshBuildVertex& V = Out.Vertices[i];
            V.Position = Verts.Position[Orig];
            V.TangentX = T;
            V.TangentY = B.GetSafeNormal() * (FVector3f::DotProduct(B, Across[i]) < 0.0f ? -1.0f : 1.0f);
            V.TangentZ = N;
            V.Color = FColor::White;
            V.UVs[0] = Verts.UV[Orig];
            for (int32 m = 0; m < 3 && Verts.More[0].Num() > 0; ++m)
            {
                V.UVs[1 + m] = Verts.More[m][Orig];
            }
            const float* Rows[2] = { Source.Frames, Source.Pivots };
            for (int32 r = 0; r < 2 && Rows[r]; ++r)
            {
                const float* Row = Rows[r] + 4 * Orig;
                V.UVs[1 + 2 * r] = FVector2f(Row[0], Row[1]);
                V.UVs[2 + 2 * r] = FVector2f(Row[2], Row[3]);
            }
        }
        return true;
    }

    /**
     * The element's own levels, finest first. A ladder longer than a mesh has room for
     * keeps its finest and its coarsest and as many between them, evenly spread.
     */
    TArray<uint32> LevelsWithRoom(const TelperionElementLodView& Levels, float RadiusM)
    {
        TArray<uint32> Own;
        for (uint32 l = 0u; l < Levels.level_count; ++l)
        {
            const TelperionElementLod& Level = Levels.levels[l];
            if (Level.index_count >= 3u && Level.index_offset + Level.index_count <= Levels.total_index_count &&
                (Own.Num() == 0 || Level.deviation_m <= RadiusM * 2.5f))
            {
                Own.Add(l);
            }
        }
        const int32 Last = Own.Num() - 1;
        if (Last < MAX_STATIC_MESH_LODS)
        {
            return Own;
        }
        TArray<uint32> Kept;
        for (int32 k = 0; k < MAX_STATIC_MESH_LODS; ++k)
        {
            Kept.Add(Own[k * Last / (MAX_STATIC_MESH_LODS - 1)]);
        }
        return Kept;
    }

    /**
     * Three levels, the finest, the coarsest and the one nearest midway, keep an element
     * to three draws. A ladder they would leave with a step over 8x keeps every level: a
     * conifer's runs from 2,336 triangles to 6.
     */
    void KeepThree(TArray<FTelperionMeshLod>& Lods)
    {
        if (Lods.Num() <= 3)
        {
            return;
        }
        auto Log = [&Lods](int32 i) { return FMath::Loge(double(FMath::Max(1, Lods[i].Triangles()))); };
        const int32 Last = Lods.Num() - 1;
        const double Midway = 0.5 * (Log(0) + Log(Last));
        int32 Mid = 1;
        for (int32 i = 2; i < Last; ++i)
        {
            Mid = FMath::Abs(Log(i) - Midway) < FMath::Abs(Log(Mid) - Midway) ? i : Mid;
        }
        if (FMath::Max(Log(0) - Log(Mid), Log(Mid) - Log(Last)) > FMath::Loge(8.0))
        {
            return;
        }
        Lods.RemoveAt(Mid + 1, Last - Mid - 1);
        Lods.RemoveAt(1, Mid - 1);
    }

    /**
     * The coarsest level stands back until the element is small, and the one before
     * it until middle distance, so near leaves and needles keep their shape.
     */
    void HoldCoarseLevelsBack(TArray<FTelperionMeshLod>& Lods)
    {
        const int32 Last = Lods.Num() - 1;
        if (Last == 1)
        {
            Lods[1].ScreenSize = FMath::Clamp(Lods[1].ScreenSize, 0.005f, 0.16f);
        }
        else if (Last > 1)
        {
            FTelperionMeshLod& Before = Lods[Last - 1];
            Before.ScreenSize = FMath::Clamp(Before.ScreenSize, 0.02f, 0.38f);
            Lods[Last].ScreenSize = FMath::Clamp(
                Lods[Last].ScreenSize, 0.005f, FMath::Min(Before.ScreenSize * 0.65f, 0.16f));
        }
    }
}

double ElementReachCm(const TelperionElementView& View)
{
    double MaxSq = 0.0;
    for (uint32 v = 0u; v < View.vertex_count; ++v)
    {
        MaxSq = FMath::Max(MaxSq, TelperionCoords::PositionToUE(View.positions + 3 * v).SizeSquared());
    }
    return FMath::Sqrt(MaxSq);
}

uint64 FTelperionElementSource::Key() const
{
    uint64 Out = HashCombine64(0x54656c706572696fULL, MaterialHash);
    Out = HashArray(Out, View.positions, 3u * View.vertex_count);
    Out = HashArray(Out, View.normals, 3u * View.vertex_count);
    Out = HashArray(Out, View.uvs, 2u * View.vertex_count);
    Out = HashArray(Out, View.indices, View.index_count);
    Out = HashArray(Out, Hinges, 6u * View.vertex_count);
    Out = HashArray(Out, Levels.levels, Levels.level_count);
    Out = HashArray(Out, Levels.indices, Levels.total_index_count);
    Out = HashArray(Out, Frames, 4u * View.vertex_count);
    Out = HashArray(Out, Pivots, 4u * View.vertex_count);
    Out = HashCombine64(Out, (bSheathed ? 1u : 0u) | (bFruit ? 2u : 0u));
    for (float Value : { LodPixelError, AlphaCoverage, PedicelCm, StalkReachCm, FallRoomCm })
    {
        Out = HashFloat(Out, Value);
    }
    return Out == 0u ? 1u : Out;
}

float FTelperionElementSource::RadiusM() const
{
    return FMath::Max(static_cast<float>(ExtentCm(View).Size()) * TelperionCoords::CmToMeters, 0.02f);
}

float FTelperionElementSource::MeasuredRadiusM(const FTelperionMeshLod& Finest) const
{
    // A flower's bounds are allowed for where its mesh is drafted (`PadScale`).
    if (!Frames)
    {
        return RadiusM();
    }
    // A coarser leaf has wider vertices of its own, which the mesh's box does not hold.
    const FVector Extent = BoxOf(Finest).GetExtent();
    return static_cast<float>((Extent + FVector(WindRoomCm(Extent))).Size()) * TelperionCoords::CmToMeters;
}

TArray<FTelperionMeshLod> BuildElementLods(const FTelperionElementSource& Source)
{
    TArray<FTelperionMeshLod> Lods;
    if (Source.View.vertex_count == 0u || Source.View.index_count < 3u)
    {
        return Lods;
    }
    const FElementVertices Verts(Source);
    const TelperionElementLodView& Levels = Source.Levels;
    const float RadiusM = Source.RadiusM();
    float CoarsestDeviationM = 0.008f;
    float PrevScreenSize = 100.0f, Area = 0.0f;
    const float ReachM = static_cast<float>(ElementReachCm(Source.View)) * TelperionCoords::CmToMeters;
    // A level is due where its deviation spans the pixel budget: a mesh's screen size
    // is measured by its bounding sphere, per instance (InstancedStaticMesh.cpp).
    for (const uint32 l : LevelsWithRoom(Levels, RadiusM))
    {
        const TelperionElementLod& Level = Levels.levels[l];
        const bool bCoarser = Lods.Num() > 0;
        // A flower's coarser level is grown until it covers what the finest does, so a crown keeps its
        // colour. How far that carries a petal counts as deviation too.
        float Grown = 1.0f;
        if (!Source.Frames)
        {
            const float Covered = Silhouette(Source, Level);
            Area = bCoarser ? Area : Covered;
            Grown = Covered > 0.0f && Area > 0.0f ? FMath::Sqrt(Area / Covered) : 1.0f;
        }
        float ScreenSize = 100.0f;
        if (bCoarser)
        {
            CoarsestDeviationM = FMath::Max3(Level.deviation_m, FMath::Abs(Grown - 1.0f) * ReachM, 1e-4f);
            ScreenSize = FMath::Clamp(ScreenSizeAt(Source.MeasuredRadiusM(Lods[0]), CoarsestDeviationM, PixelBudget(Source)),
                0.005f, FMath::Min(PrevScreenSize * 0.85f, 2.0f));
        }
        FTelperionMeshLod Lod;
        if (BuildLevel(Source, Verts, Levels.indices + Level.index_offset, Level.index_count, ScreenSize, Lod))
        {
            PrevScreenSize = bCoarser ? ScreenSize : PrevScreenSize;
            Grow(Lod, Grown);
            Lods.Add(MoveTemp(Lod));
        }
    }
    if (Lods.Num() == 0)
    {
        FTelperionMeshLod Lod;
        if (!BuildLevel(Source, Verts, Source.View.indices, Source.View.index_count, 100.0f, Lod))
        {
            return Lods;
        }
        Lods.Add(MoveTemp(Lod));
    }
    AppendBladeQuads(Source, CoarsestDeviationM, Lods);
    KeepThree(Lods);
    // A cone's scales are petals that stay.
    if (!Source.Frames && !Source.Hinges && Lods.Num() > 1)
    {
        // It waits until what it moved spans no more pixels than what the level left out before.
        const float OffCm = ThinFarFlower(Lods.Last());
        const float WasCm = CoarsestDeviationM * TelperionCoords::MetersToCm;
        Lods.Last().ScreenSize *= WasCm / FMath::Max(WasCm, OffCm);
    }
    HoldCoarseLevelsBack(Lods);
    return Lods;
}

FTelperionMeshDraft DraftElement(const FTelperionElementSource& Source, const TArray<FTelperionMeshLod>& Lods)
{
    FTelperionMeshOptions Options;
    Options.SlotName = FName(TEXT("TelperionOrganSlot0"));
    Options.NumUVChannels = Source.Frames ? (Source.Pivots ? 5 : 3) : Source.bFruit ? 4 : 1;
    Options.RayTracingMaxTriangles = 12;
    if (Lods.Num() > 0)
    {
        const FVector Extent = BoxOf(Lods[0]).GetExtent();
        if (Source.Frames)
        {
            Options.BoundsPadCm = WindRoomCm(Extent);
        }
        else
        {
            // The bounds hold the stalk of every flower. The card also takes the detail level from them, and
            // that must follow an open flower alone, or one bud would have every flower drawn at its finest.
            const float OpenCm = FMath::Max(PastFinestCm(Lods), Source.PedicelCm);
            Options.BoundsPadCm = FMath::Max(OpenCm, Source.StalkReachCm);
            Options.PadScale = static_cast<float>(
                (Extent + FVector(Options.BoundsPadCm)).Size() / (Extent + FVector(OpenCm)).Size());
        }
        Options.LeaveRoom(Extent, Source.FallRoomCm);
    }
    return FTelperionMeshDraft(Lods, Options);
}

uint64 RachisKey(const FTelperionElementSource& Organ, const TelperionStalkParams& Stalks, float ThickestSeatM)
{
    uint64 Out = HashFloat(Organ.Key(), Stalks.rachis_m);
    Out = HashFloat(Out, Stalks.droop);
    Out = HashFloat(Out, ThickestSeatM);
    return Out == 0u ? 1u : Out;
}

FTelperionMeshDraft DraftRachis(
    const FTelperionElementSource& Organ, const TelperionStalkParams& Stalks, float ThickestSeatM)
{
    const FElementVertices Verts(Organ);
    // The farthest a chord of the ribbon's 2nd to 4th level stands off the axis, as shares of its length.
    const float Chord = FMath::Max(Stalks.rachis_m * FMath::Abs(Stalks.droop), 1e-6f);
    const float LengthM = Stalks.rachis_m;
    const float Due[] = {
        100.0f,
        ScreenSizeAt(LengthM, FMath::Max(2.0f * ThickestSeatM, 1e-6f), 6.0f),
        ScreenSizeAt(LengthM, 0.057f * Chord, 1.0f),
        ScreenSizeAt(LengthM, 0.17f * Chord, 1.0f),
    };
    TArray<FTelperionMeshLod> Lods;
    float ScreenSize = 100.0f;
    for (uint32 l = 0u; l < Organ.Levels.level_count && Lods.Num() < UE_ARRAY_COUNT(Due); ++l)
    {
        const TelperionElementLod& Level = Organ.Levels.levels[l];
        if (Level.deviation_m < RachisDeviation)
        {
            continue;
        }
        ScreenSize = FMath::Min(Due[Lods.Num()], ScreenSize * 0.95f);
        FTelperionMeshLod Lod;
        if (BuildLevel(Organ, Verts, Organ.Levels.indices + Level.index_offset, Level.index_count, ScreenSize, Lod))
        {
            Lods.Add(MoveTemp(Lod));
        }
    }
    FTelperionMeshOptions Options;
    Options.SlotName = FName(TEXT("TelperionOrganSlot0"));
    Options.UnfoldedRadiusCm = LengthM * TelperionCoords::MetersToCm;
    Options.LeaveRoom(FVector::ZeroVector, Organ.FallRoomCm);
    return FTelperionMeshDraft(Lods, Options);
}
